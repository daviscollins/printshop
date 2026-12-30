import hashlib
import json
import time
from unittest import mock

import support
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from printshop.auth import Auth, Denied, encode


class Passkey:
    """Signs like Face ID would."""

    def __init__(self, host=support.PUBLIC, flags=0b101):
        self.host, self.flags, self.uses = host, flags, 0
        self.key, self.id = ec.generate_private_key(ec.SECP256R1()), b"credential"

    def client(self, kind, challenge):
        client = {"type": kind, "challenge": challenge, "origin": f"https://{self.host}"}
        return json.dumps(client).encode()

    def authenticator(self, flags):
        return hashlib.sha256(self.host.encode()).digest() + bytes([flags]) + self.uses.to_bytes(4)

    def create(self, challenge, invite):
        credential = bytes(16) + len(self.id).to_bytes(2) + self.id
        public = self.key.public_key().public_bytes(
            serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo
        )
        return {
            "invite": invite,
            "id": encode(self.id),
            "client": encode(self.client("webauthn.create", challenge)),
            "data": encode(self.authenticator(self.flags | 64) + credential),
            "public": encode(public),
        }

    def sign(self, challenge):
        self.uses += 1
        client, data = self.client("webauthn.get", challenge), self.authenticator(self.flags)
        signature = self.key.sign(data + hashlib.sha256(client).digest(), ec.ECDSA(hashes.SHA256()))
        return {"id": encode(self.id), "client": encode(client), "data": encode(data), "sig": encode(signature)}


class AuthTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.auth = Auth(self.folder, support.PUBLIC)
        self.passkey = Passkey()

    def add(self, passkey):
        invite = self.auth.new_invite().split("#add=")[1]
        return self.auth.add_passkey(passkey.create(self.auth.new_challenge("add"), invite))

    def sign_in(self):
        return self.auth.sign_in(self.passkey.sign(self.auth.new_challenge("login")))

    def role(self, cookie):
        return self.auth.role("other=1; " + cookie.split(";")[0])

    def test_adding_a_passkey_and_signing_in(self):
        self.assertEqual(self.role(self.add(self.passkey)), "owner")
        cookie = self.sign_in()
        self.assertEqual(self.role(cookie), "owner")
        for rule in ("Secure", "HttpOnly", "SameSite=Lax"):
            self.assertIn(rule, cookie)
        self.auth.sign_out(cookie.split(";")[0])
        self.assertIsNone(self.role(cookie))

    def test_strangers(self):
        for cookies in (None, "", "__Host-printshop=", "__Host-printshop=" + "x" * 43):
            self.assertIsNone(self.auth.role(cookies))
        with self.assertRaises(Denied):
            self.sign_in()

    def test_an_invite_works_once_and_is_required(self):
        invite = self.auth.new_invite().split("#add=")[1]
        self.auth.add_passkey(self.passkey.create(self.auth.new_challenge("add"), invite))
        for code in (invite, "wrong", None):
            with self.assertRaises(Denied):
                self.auth.add_passkey(self.passkey.create(self.auth.new_challenge("add"), code))

    def test_an_expired_invite(self):
        self.auth.new_invite()
        invite = json.loads(self.auth.invite_file.read_text())
        self.auth.invite_file.write_text(json.dumps(invite | {"until": time.time() - 1}))
        with self.assertRaises(Denied):
            self.auth.check_invite("any")

    def test_a_damaged_file_is_set_aside_by_the_next_change(self):
        for broken in ('{"keys": [', '{"keys": {}, "sessions": {}}'):
            self.auth.file.write_text(broken)
            self.assertIsNone(self.auth.role(""))
            self.assertEqual(self.auth.file.read_text(), broken)  # looking changes nothing
            self.auth.add_guest("Pat")
            self.auth.add_guest("Lee")
            self.assertEqual([guest["name"] for guest in self.auth.guests()], ["Pat", "Lee"])
            (aside,) = self.folder.glob("auth.unreadable-*.json")
            self.assertEqual(aside.read_text(), broken)
            aside.unlink()

    def test_strangers_cannot_block_signing_in(self):
        self.add(self.passkey)
        for _ in range(2000):
            self.auth.new_challenge("login")
        for _ in range(50):
            with self.assertRaises(Denied):
                self.auth.check_invite("wrong")
        self.assertTrue(self.sign_in())
        invite = self.auth.new_invite().split("#add=")[1]
        self.auth.check_invite(invite)

    def test_an_old_or_changed_challenge_is_refused(self):
        self.add(self.passkey)
        with mock.patch("printshop.auth.time.time", return_value=time.time() - 301):
            old = self.auth.new_challenge("login")
        fresh = self.auth.new_challenge("login")
        changed = ("A" if fresh[0] != "A" else "B") + fresh[1:]
        for challenge in (old, changed, "", "AAAA"):
            with self.subTest(challenge), self.assertRaises(Denied):
                self.auth.sign_in(self.passkey.sign(challenge))

    def test_a_challenge_works_once(self):
        self.add(self.passkey)
        challenge = self.auth.new_challenge("login")
        self.auth.sign_in(self.passkey.sign(challenge))
        for used in (challenge, self.auth.new_challenge("add"), "made up"):
            with self.assertRaises(Denied):
                self.auth.sign_in(self.passkey.sign(used))

    def test_signatures_that_do_not_count(self):
        self.add(self.passkey)

        def attempt(**changes):
            body = self.passkey.sign(self.auth.new_challenge("login"))
            with self.assertRaises(Denied):
                self.auth.sign_in(body | changes)

        other = Passkey()
        attempt(sig=other.sign("x")["sig"])
        attempt(id="unknown")
        attempt(client=encode(other.client("webauthn.get", "x")))
        self.passkey.uses = 5
        self.sign_in()
        self.passkey.uses = 3  # a copy that has fallen behind
        attempt()

    def test_only_this_site_and_only_with_face_id(self):
        for passkey in (Passkey(host="evil.example"), Passkey(flags=0b001)):
            with self.assertRaises(Denied):
                self.add(passkey)

    def test_a_guest_is_out_when_the_link_is_removed(self):
        code = self.auth.add_guest("  Pat   Doe ").split("#guest=")[1]
        cookie = self.auth.sign_in_guest(code)
        self.assertEqual(self.role(cookie), "guest")
        guest = self.auth.guests()[0]
        self.assertEqual(guest["name"], "Pat Doe")
        self.assertNotIn(code, self.auth.file.read_text())
        self.auth.remove_guest(guest["id"])
        self.assertIsNone(self.role(cookie))
        with self.assertRaises(Denied):
            self.auth.sign_in_guest(code)

    def test_guests_cannot_push_the_owner_out(self):
        owner = self.add(self.passkey)
        code = self.auth.add_guest("Pat").split("#guest=")[1]
        for _ in range(60):
            self.auth.sign_in_guest(code)
        self.assertEqual(self.role(owner), "owner")
        self.assertEqual(len(self.auth.load()["sessions"]), 51)
