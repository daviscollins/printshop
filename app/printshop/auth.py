"""
Passkey sign-in for the public address. printshop.local only redirects there.

* A passkey can only be added with a one-time link made on the server (passkey.sh). There's no sign-up page.
* Guests get a named link made on the page. It signs them in to look, never to change anything, until it's removed.
* Signing in is a WebAuthn check: the browser signs a fresh challenge after Face ID or Touch ID.
* data/auth.json holds public keys and fingerprints of session tokens, so nothing in it can be used to sign in.
"""

import base64
import hashlib
import hmac
import json
import secrets
import threading
import time

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, ed25519, padding, rsa

from .common import new_id, plural, read_json, today, write_json, write_over

MINUTE, DAY = 60, 86400
OWNER_SESSION, GUEST_SESSION = 60 * DAY, 30 * DAY
INVITE_LASTS = 15 * MINUTE
CHALLENGE_LASTS = 5 * MINUTE
FILE_LINK_LASTS = 5 * MINUTE
MOST_SESSIONS, MOST_GUESTS = 50, 30

COOKIE = "__Host-printshop"
COOKIE_RULES = "Path=/; Secure; HttpOnly; SameSite=Lax"

# Bits in WebAuthn's authenticator data, and how long its parts are
USER_PRESENT, USER_VERIFIED, HAS_CREDENTIAL = 1, 4, 64
HASH_BYTES, HEADER_BYTES = 32, 37
CREDENTIAL_LENGTH_AT, CREDENTIAL_AT = 53, 55

TOO_LATE = "That took too long. Try again."
FAILED = "That sign-in didn't check out"
BAD_PASSKEY = "That passkey didn't check out"


class Denied(ValueError):
    pass


def encode(raw):
    """Base64 the way WebAuthn writes it: safe in links and without padding."""
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


def decode(text):
    text = str(text or "")
    if len(text) > 20000:
        raise Denied(FAILED)
    try:
        return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))
    except ValueError:
        raise Denied(FAILED) from None


def fingerprint(text):
    return hashlib.sha256(text.encode()).hexdigest()


def load_key(public_key):
    """Only the three kinds the sign-in page asks for."""
    try:
        key = serialization.load_der_public_key(public_key)
    except Exception:
        raise Denied(BAD_PASSKEY) from None
    supported = (
        (isinstance(key, ec.EllipticCurvePublicKey) and key.curve.name == "secp256r1")
        or isinstance(key, ed25519.Ed25519PublicKey)
        or (isinstance(key, rsa.RSAPublicKey) and key.key_size >= 2048)
    )
    if not supported:
        raise Denied("That kind of passkey isn't supported")
    return key


def check_signature(public_key, signature, message):
    key = load_key(public_key)
    try:
        if isinstance(key, ec.EllipticCurvePublicKey):
            key.verify(signature, message, ec.ECDSA(hashes.SHA256()))
        elif isinstance(key, rsa.RSAPublicKey):
            key.verify(signature, message, padding.PKCS1v15(), hashes.SHA256())
        else:
            key.verify(signature, message)
    except InvalidSignature:
        raise Denied(FAILED) from None


def token_in(cookies):
    for cookie in (cookies or "").split("; "):
        name, _, value = cookie.partition("=")
        if name == COOKIE:
            return value
    return ""


class Auth:
    def __init__(self, folder, host):
        self.file, self.invite_file = folder / "auth.json", folder / "invite.json"
        self.host, self.origin = host, "https://" + host
        self.lock = threading.RLock()
        self.challenge_key = secrets.token_bytes(32)
        self.used_challenges = {}  # challenge: until
        self.file_links = {}  # token: (path, until)

    def load(self):
        """Read every time, so a reset from Terminal takes effect at once."""
        try:
            data = read_json(self.file)
        except ValueError:
            data = None
        return data if self.is_fine(data) else {"keys": [], "sessions": {}}

    @staticmethod
    def is_fine(data):
        return isinstance(data, dict) and isinstance(data.get("keys"), list) and isinstance(data.get("sessions"), dict)

    def store(self, data):
        write_over(self.file, data, 0o600, self.is_fine)

    # ── sessions ──

    def role(self, cookies):
        """Who is visiting: "owner", "guest" or None."""
        data = self.load()
        session = data["sessions"].get(fingerprint(token_in(cookies)))
        if not session or session["until"] <= time.time():
            return None
        if "guest" in session:  # a guest is out the moment their link is removed
            known = any(g["id"] == session["guest"] for g in data.get("guests") or [])
            return "guest" if known else None
        return "owner" if session.get("key") else None

    @staticmethod
    def new_session(data, lasts, **who):
        """`who` is key=… for the owner or guest=…. Returns the cookie."""
        now = time.time()
        sessions = data["sessions"] = {h: s for h, s in data["sessions"].items() if s["until"] > now}
        # The oldest make room, but guests can never push the owner out
        same_kind = [h for h, s in sessions.items() if ("guest" in s) == ("guest" in who)]
        same_kind.sort(key=lambda h: sessions[h]["until"])
        for old in same_kind[: max(0, len(same_kind) - MOST_SESSIONS + 1)]:
            del sessions[old]
        token = secrets.token_urlsafe(32)
        sessions[fingerprint(token)] = {"until": now + lasts, **who}
        return f"{COOKIE}={token}; Max-Age={lasts}; {COOKIE_RULES}"

    def sign_out(self, cookies):
        with self.lock:
            data = self.load()
            if data["sessions"].pop(fingerprint(token_in(cookies)), None):
                self.store(data)
        return f"{COOKIE}=; Max-Age=0; {COOKIE_RULES}"

    # ── guests ──

    def guests(self):
        shown = ("id", "name", "made", "seen")
        return [{field: guest.get(field) for field in shown} for guest in self.load().get("guests") or []]

    def add_guest(self, name):
        name = " ".join(str(name or "").split())[:60]
        if not name:
            raise Denied("Enter a name so you can tell the links apart")
        code = secrets.token_urlsafe(24)
        with self.lock:
            data = self.load()
            guests = data.setdefault("guests", [])
            if len(guests) >= MOST_GUESTS:
                raise Denied("That's the most guest links there can be. Remove one first.")
            guest = {
                "id": new_id(),
                "name": name,
                "hash": fingerprint(code),
                "made": time.time(),
                "seen": None,
            }
            guests.append(guest)
            self.store(data)
        return f"{self.origin}/#guest={code}"

    def remove_guest(self, guest_id):
        with self.lock:
            data = self.load()
            data["guests"] = [g for g in data.get("guests") or [] if g["id"] != guest_id]
            data["sessions"] = {h: s for h, s in data["sessions"].items() if s.get("guest") != guest_id}
            self.store(data)

    def sign_in_guest(self, code):
        given = fingerprint(str(code or ""))
        with self.lock:
            data = self.load()
            for guest in data.get("guests") or []:
                if hmac.compare_digest(guest["hash"], given):
                    guest["seen"] = time.time()
                    cookie = self.new_session(data, GUEST_SESSION, guest=guest["id"])
                    self.store(data)
                    return cookie
        raise Denied("That guest link doesn't work anymore. Ask for a new one.")

    # ── WebAuthn ──

    def new_challenge(self, purpose):
        """Signed instead of remembered, so a flood of strangers asking for them can't use anything up."""
        until = int(time.time() + CHALLENGE_LASTS)
        made = secrets.token_bytes(24) + until.to_bytes(8)
        return encode(made + self.mark(made, purpose))

    def mark(self, made, purpose):
        return hmac.digest(self.challenge_key, made + purpose.encode(), "sha256")

    def is_fresh(self, challenge, purpose):
        raw = decode(challenge)
        made, mark = raw[:32], raw[32:]
        in_time = int.from_bytes(made[24:]) > time.time()
        return in_time and hmac.compare_digest(mark, self.mark(made, purpose))

    def use_up(self, challenge):
        """Each works once. Only called when the rest checks out, so strangers can't fill the list either."""
        now = time.time()
        self.used_challenges = {c: until for c, until in self.used_challenges.items() if until > now}
        raw = decode(challenge)
        if raw in self.used_challenges:
            raise Denied(TOO_LATE)
        self.used_challenges[raw] = now + CHALLENGE_LASTS

    def check_client(self, body, purpose, kind):
        """The browser's part: it was on this site, and it answers a challenge from here. Returns the raw data and
        the challenge, for use_up()."""
        raw = decode(body.get("client"))
        try:
            client = json.loads(raw)
            challenge = str(client["challenge"])
            genuine = client["type"] == kind and client["origin"] == self.origin and not client.get("crossOrigin")
        except (ValueError, KeyError, TypeError):
            genuine = False
        if not genuine or not self.is_fresh(challenge, purpose):
            raise Denied(TOO_LATE)
        return raw, challenge

    def check_authenticator(self, data):
        """The device's part: the passkey is for this site, and it checked Face ID, Touch ID or the passcode."""
        for_this_site = hmac.compare_digest(data[:HASH_BYTES], hashlib.sha256(self.host.encode()).digest())
        if len(data) < HEADER_BYTES or not for_this_site:
            raise Denied(FAILED)
        flags, uses = data[HASH_BYTES], int.from_bytes(data[HASH_BYTES + 1 : HEADER_BYTES])
        if not (flags & USER_PRESENT and flags & USER_VERIFIED):
            raise Denied(FAILED)
        return flags, uses

    def sign_in(self, body):
        client, challenge = self.check_client(body, "login", "webauthn.get")
        authenticator = decode(body.get("data"))
        _, uses = self.check_authenticator(authenticator)
        with self.lock:
            data = self.load()
            key = next((k for k in data["keys"] if k["id"] == str(body.get("id"))), None)
            if not key:
                raise Denied("That passkey isn't set up for printshop")
            signed = authenticator + hashlib.sha256(client).digest()
            check_signature(decode(key["public"]), decode(body.get("sig")), signed)
            if (uses or key["count"]) and uses <= key["count"]:  # a copied passkey would fall behind
                raise Denied(FAILED)
            self.use_up(challenge)
            key["count"] = uses
            cookie = self.new_session(data, OWNER_SESSION, key=key["id"])
            self.store(data)
        return cookie

    # ── adding a passkey ──

    def new_invite(self):
        code = secrets.token_urlsafe(24)
        invite = {"hash": fingerprint(code), "until": time.time() + INVITE_LASTS}
        write_json(self.invite_file, invite, 0o600)
        return f"{self.origin}/#add={code}"

    def check_invite(self, code):
        """Wrong codes aren't counted: they're too long to guess, and a limit would let strangers block a right one."""
        try:
            invite = read_json(self.invite_file, {})
            right = hmac.compare_digest(invite["hash"], fingerprint(str(code or "")))
            if right and invite["until"] > time.time():
                return
        except (ValueError, KeyError):
            pass
        raise Denied(
            "That link has expired or was already used. Run ~/printshop/passkey.sh on the server for a new one."
        )

    def add_passkey(self, body):
        _, challenge = self.check_client(body, "add", "webauthn.create")
        authenticator = decode(body.get("data"))
        flags, uses = self.check_authenticator(authenticator)
        key_id = str(body.get("id"))
        length = int.from_bytes(authenticator[CREDENTIAL_LENGTH_AT:CREDENTIAL_AT])
        credential = authenticator[CREDENTIAL_AT : CREDENTIAL_AT + length]
        if not flags & HAS_CREDENTIAL or not credential or encode(credential) != key_id:
            raise Denied(BAD_PASSKEY)
        public_key = decode(body.get("public"))
        load_key(public_key)
        with self.lock:
            self.check_invite(body.get("invite"))
            self.use_up(challenge)
            data = self.load()
            data["keys"] = [k for k in data["keys"] if k["id"] != key_id]
            data["keys"].append({"id": key_id, "public": encode(public_key), "count": uses, "added": today()})
            cookie = self.new_session(data, OWNER_SESSION, key=key_id)
            self.store(data)
            self.invite_file.unlink()
        return cookie

    # ── one file, five minutes, no cookie: lets Bambu Studio fetch a file ──

    def new_file_link(self, path):
        now = time.time()
        token = secrets.token_urlsafe(24)
        with self.lock:
            self.file_links = {t: link for t, link in self.file_links.items() if link[1] > now}
            self.file_links[token] = (path, now + FILE_LINK_LASTS)
        return token

    def linked_file(self, token):
        with self.lock:
            path, until = self.file_links.get(token, (None, 0))
        return path if until > time.time() else None


def run_command(auth, arguments):
    """What passkey.sh does."""
    if "reset" in arguments:
        keys = auth.load()["keys"]
        auth.store({"keys": [], "sessions": {}})
        print(f"Removed {plural(len(keys), 'passkey')} and signed every device out, guests included.")
        return
    print(
        "\nOpen this on your iPhone or Mac within 15 minutes. It works once:\n\n"
        f"  {auth.new_invite()}\n\n"
        "iCloud Keychain then shares the passkey with your other Apple devices.\n"
    )
