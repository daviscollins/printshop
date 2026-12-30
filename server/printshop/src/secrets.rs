//! Codes that nobody can guess, and their fingerprints. Only fingerprints are saved.

use crate::clock::random;
use aws_lc_rs::digest::{SHA256, digest};
use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};

/// SHA-256, in hexadecimal digits.
pub fn fingerprint(of: impl AsRef<[u8]>) -> String {
    hex(digest(&SHA256, of.as_ref()).as_ref())
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A code made of so many random bytes, that can be part of a link.
pub fn new_code(length: usize) -> String {
    let mut bytes = vec![0; length];
    random(&mut bytes);
    encode(&bytes)
}

/// Base64 the way WebAuthn writes it: safe in links and without padding.
pub fn encode(bytes: &[u8]) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(bytes)
}
