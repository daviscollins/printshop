"""Passkeys that sign like Face ID would. The same ones each time, so both servers get the same."""

import base64
import hashlib
import json
from functools import cache

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, ed25519, padding, rsa

KINDS = ("elliptic", "ed25519", "rsa")
PRESENT_AND_VERIFIED, HAS_CREDENTIAL = 0b101, 64


def encode(raw):
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


@cache
def key_of(kind):
    if kind == "elliptic":
        return ec.derive_private_key(20261230, ec.SECP256R1())
    if kind == "ed25519":
        return ed25519.Ed25519PrivateKey.from_private_bytes(b"a made-up key that has 32 bytes.")
    return rsa.generate_private_key(65537, 2048)


def sign(kind, message):
    key = key_of(kind)
    if kind == "elliptic":
        return key.sign(message, ec.ECDSA(hashes.SHA256()))
    return key.sign(message) if kind == "ed25519" else key.sign(message, padding.PKCS1v15(), hashes.SHA256())


def answer(host, passkey, challenge, uses=0, invite=None, flags=PRESENT_AND_VERIFIED, origin=None):
    """What the browser sends to sign in with a passkey, or with an `invite` to add it."""
    adds = invite is not None
    client = {"type": "webauthn.create" if adds else "webauthn.get", "challenge": challenge, "origin": origin or f"https://{host}"}
    client, credential = json.dumps(client).encode(), f"made-up {passkey}".encode()
    data = hashlib.sha256(host.encode()).digest() + bytes([flags | (HAS_CREDENTIAL if adds else 0)]) + uses.to_bytes(4)
    body = {"id": encode(credential), "client": encode(client)}
    if adds:
        public = key_of(passkey).public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
        data += bytes(16) + len(credential).to_bytes(2) + credential
        return body | {"invite": invite, "data": encode(data), "public": encode(public)}
    return body | {"data": encode(data), "sig": encode(sign(passkey, data + hashlib.sha256(client).digest()))}
