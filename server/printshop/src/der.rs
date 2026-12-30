//! Reading certificates and public keys, which are written in DER: things in things, each with its kind and length.

pub const SEQUENCE: u8 = 0x30;
pub const OBJECT_ID: u8 = 0x06;
pub const INTEGER: u8 = 0x02;
const BIT_STRING: u8 = 0x03;

const RSA: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01";
const ELLIPTIC: &[u8] = b"\x2a\x86\x48\xce\x3d\x02\x01";
const P256: &[u8] = b"\x2a\x86\x48\xce\x3d\x03\x01\x07";
const ED25519: &[u8] = b"\x2b\x65\x70";

/// A public key, as in a certificate.
pub struct PublicKey<'a> {
    pub whole: &'a [u8],
    /// Which kind it is: the contents of its AlgorithmIdentifier.
    pub algorithm: &'a [u8],
    pub bits: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    /// With so many bits.
    Rsa(usize),
    P256,
    /// Another curve, with so many bits.
    Elliptic(usize),
    Ed25519,
    Unknown,
}

impl<'a> PublicKey<'a> {
    /// Reads one from the start of this.
    pub fn read(from: &'a [u8]) -> Option<Self> {
        let (mut key, after) = expect(from, SEQUENCE)?;
        let whole = &from[..from.len() - after.len()];
        let algorithm = take(&mut key, SEQUENCE)?;
        let bits = take(&mut key, BIT_STRING)?.split_first().filter(|(unused, _)| **unused == 0)?.1;
        Some(Self { whole, algorithm, bits })
    }

    pub fn kind(&self) -> KeyKind {
        let mut algorithm = self.algorithm;
        match take(&mut algorithm, OBJECT_ID) {
            Some(RSA) => {
                // The first number in it is as long as the key, after a zero that keeps it positive
                let number = expect(self.bits, SEQUENCE).and_then(|(mut key, _)| take(&mut key, INTEGER));
                let number = number.map(|number| number.strip_prefix(&[0]).unwrap_or(number)).unwrap_or_default();
                KeyKind::Rsa(number.len() * 8 - number.first().map_or(0, |first| first.leading_zeros() as usize))
            }
            Some(ELLIPTIC) if take(&mut algorithm, OBJECT_ID) == Some(P256) => KeyKind::P256,
            Some(ELLIPTIC) => KeyKind::Elliptic(self.bits.len().saturating_sub(1) / 2 * 8),
            Some(ED25519) => KeyKind::Ed25519,
            _ => KeyKind::Unknown,
        }
    }
}

/// Reads one thing of a kind from its start. -> (what's in it, what comes after it)
pub fn expect(from: &[u8], kind: u8) -> Option<(&[u8], &[u8])> {
    let (&[found, size], rest) = from.split_first_chunk::<2>()?;
    let (size, rest) = if size < 0x80 {
        (usize::from(size), rest)
    } else {
        // A long one: that many bytes of length
        let (length, rest) = rest.split_at_checked(usize::from(size & 0x7F)).filter(|(length, _)| length.len() <= 3)?;
        (length.iter().fold(0, |size, byte| size << 8 | usize::from(*byte)), rest)
    };
    rest.split_at_checked(size).filter(|_| found == kind)
}

pub fn take<'a>(from: &mut &'a [u8], kind: u8) -> Option<&'a [u8]> {
    let (inside, after) = expect(from, kind)?;
    *from = after;
    Some(inside)
}
