//! Whether it's the owner's printer that answers.
//!
//! A printer made its certificate itself, so there's nobody to ask about it. Its fingerprint is saved the first time
//! instead. Any other certificate ends the handshake, so the access code is never sent to another device.

use crate::der::{INTEGER, KeyKind, OBJECT_ID, PublicKey, SEQUENCE, expect, take};
use crate::secrets::fingerprint;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{WebPkiSupportedAlgorithms, verify_tls12_signature, verify_tls13_signature};
use rustls::crypto::{aws_lc_rs, verify_tls13_signature_with_raw_key};
use rustls::pki_types::{CertificateDer, ServerName, SubjectPublicKeyInfoDer, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, Error, SignatureScheme};
use std::sync::{Arc, OnceLock};

/// What to encrypt with, and what checks the printer. `expected` is the saved fingerprint, or "" the first time.
pub fn configure(expected: &str) -> (Arc<ClientConfig>, Arc<Checked>) {
    let provider = Arc::new(aws_lc_rs::default_provider());
    let checked = Arc::new(Checked {
        expected: expected.to_owned(),
        shown: OnceLock::new(),
        algorithms: provider.signature_verification_algorithms,
    });
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("it has what TLS 1.2 and 1.3 need")
        .dangerous()
        .with_custom_certificate_verifier(checked.clone())
        .with_no_client_auth();
    config.enable_sni = false; // a printer has no name
    (Arc::new(config), checked)
}

#[derive(Debug)]
pub struct Checked {
    expected: String,
    /// What the printer showed.
    shown: OnceLock<Vec<u8>>,
    algorithms: WebPkiSupportedAlgorithms,
}

impl Checked {
    pub fn fingerprint(&self) -> Option<String> {
        self.shown.get().map(fingerprint)
    }

    /// Whether it showed another certificate than the one that was saved.
    pub fn is_another(&self) -> bool {
        !self.expected.is_empty() && self.fingerprint().is_some_and(|shown| shown != self.expected)
    }

    /// Which kind of certificate it showed, for the log.
    pub fn describe(&self) -> String {
        self.shown.get().map_or_else(|| "it showed no certificate".to_owned(), |certificate| describe(certificate))
    }
}

impl ServerCertVerifier for Checked {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.shown.get_or_init(|| certificate.to_vec());
        if self.is_another() {
            return Err(CertificateError::ApplicationVerificationFailure.into());
        }
        Ok(ServerCertVerified::assertion())
    }

    // Whoever shows the certificate still has to prove that it's theirs

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        match key_of_version_1(certificate) {
            Some(key) => verify_with(&key, message, signed, &self.algorithms),
            None => verify_tls12_signature(message, certificate, signed, &self.algorithms),
        }
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        match key_of_version_1(certificate) {
            Some(key) => {
                let key = SubjectPublicKeyInfoDer::from(key.whole);
                verify_tls13_signature_with_raw_key(message, &key, signed, &self.algorithms)
            }
            None => verify_tls13_signature(message, certificate, signed, &self.algorithms),
        }
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

// ── version 1 ──
//
// The oldest kind of certificate, which rustls can't read. Some printers may still have one.

fn key_of_version_1<'a>(certificate: &'a CertificateDer<'_>) -> Option<PublicKey<'a>> {
    Parts::read(certificate).filter(|parts| parts.version == 1).map(|parts| parts.key)
}

/// As rustls does for others: the key has to be of the kind that the signature says.
fn verify_with(
    key: &PublicKey,
    message: &[u8],
    signed: &DigitallySignedStruct,
    algorithms: &WebPkiSupportedAlgorithms,
) -> Result<HandshakeSignatureValid, Error> {
    let for_scheme = algorithms.mapping.iter().filter(|(scheme, _)| *scheme == signed.scheme);
    let mut fitting =
        for_scheme.flat_map(|(_, all)| all.iter()).filter(|one| one.public_key_alg_id().as_ref() == key.algorithm);
    if fitting.any(|algorithm| algorithm.verify_signature(key.bits, message, signed.signature()).is_ok()) {
        return Ok(HandshakeSignatureValid::assertion());
    }
    Err(CertificateError::BadSignature.into())
}

/// The parts of a certificate that matter here.
struct Parts<'a> {
    version: u8,
    key: PublicKey<'a>,
    /// What it was signed with, as an object identifier.
    signed_with: &'a [u8],
}

/// Where a certificate that's not version 1 says so.
const VERSION: u8 = 0xA0;

impl<'a> Parts<'a> {
    fn read(certificate: &'a [u8]) -> Option<Self> {
        let (mut outer, _) = expect(certificate, SEQUENCE)?;
        let mut about = take(&mut outer, SEQUENCE)?;
        let signed_with = take(&mut take(&mut outer, SEQUENCE)?, OBJECT_ID)?;
        let version = match about.first()? {
            // One that's not version 1 says so, counted from 0
            &VERSION => take(&mut take(&mut about, VERSION)?, INTEGER)?.last()?.checked_add(1)?,
            _ => 1,
        };
        take(&mut about, INTEGER)?; // its number
        for _signature_issuer_dates_subject in 0..4 {
            take(&mut about, SEQUENCE)?;
        }
        Some(Self { version, key: PublicKey::read(about)?, signed_with })
    }
}

/// Object identifiers of what certificates are signed with.
const SIGNATURES: [(&[u8], &str); 6] = [
    (b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x04", "RSA and MD5"),
    (b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x05", "RSA and SHA-1"),
    (b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x0b", "RSA and SHA-256"),
    (b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x0c", "RSA and SHA-384"),
    (b"\x2a\x86\x48\x86\xf7\x0d\x01\x01\x0d", "RSA and SHA-512"),
    (b"\x2a\x86\x48\xce\x3d\x04\x03\x02", "ECDSA and SHA-256"),
];

/// Its version, kind of key and signature. Nothing in this tells one printer from another.
pub fn describe(certificate: &[u8]) -> String {
    let Some(parts) = Parts::read(certificate) else { return "its certificate can't be read".to_owned() };
    let key = match parts.key.kind() {
        KeyKind::Rsa(bits) => format!("an RSA key of {bits} bits"),
        KeyKind::P256 => "an elliptic key of 256 bits".to_owned(),
        KeyKind::Elliptic(bits) => format!("an elliptic key of {bits} bits"),
        KeyKind::Ed25519 | KeyKind::Unknown => "another kind of key".to_owned(),
    };
    let signature =
        SIGNATURES.iter().find(|(id, _)| *id == parts.signed_with).map_or("something else", |(_, name)| name);
    format!("its certificate is version {}, with {key}, signed with {signature}", parts.version)
}
