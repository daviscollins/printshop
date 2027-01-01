//! Which printers printshop can connect to: every row of the table in specs/016-rust-server/research.md, section 1.
//!
//! `openssl s_server` is the printer. Its certificates are made here, and thrown away.

use printshop::certificate::describe;
use printshop::connection::{Problem, shake_hands};
use printshop::secrets::fingerprint;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use support::TestFolder;

mod support;

struct Printer {
    process: Child,
    port: u16,
    /// Closed only when the printer goes, or it stops at its next word.
    _says: BufReader<ChildStdout>,
}

impl Drop for Printer {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn openssl(folder: &Path, arguments: &str) {
    let done = Command::new("openssl").args(arguments.split(' ')).current_dir(folder).output().unwrap();
    assert!(done.status.success(), "{arguments}: {}", String::from_utf8_lossy(&done.stderr));
}

/// A certificate that a printer made itself.
fn certificate(folder: &Path, name: &str, key: &str, options: &str) -> PathBuf {
    openssl(folder, &format!("req -x509 {key} -nodes -subj /CN={name} -keyout {name}.key -out {name}.crt {options}"));
    folder.join(name)
}

const RSA: &str = "-newkey rsa:2048";
const P256: &str = "-newkey ec -pkeyopt ec_paramgen_curve:prime256v1";

/// The oldest kind, which can't say anything beside the key and the name.
fn version_1(folder: &Path, name: &str, key: &str) -> PathBuf {
    // openssl's own settings would add things that need a newer version
    std::fs::write(folder.join("plain.cnf"), "[req]\ndistinguished_name = name\n[name]\n").unwrap();
    certificate(folder, name, &format!("-config plain.cnf -x509v1 {key}"), "-days 30")
}

fn printer(certificate: &Path, options: &str) -> Printer {
    let mut process = Command::new("openssl")
        .args(["s_server", "-accept", "127.0.0.1:0", "-cert"])
        .arg(certificate.with_extension("crt"))
        .arg("-key")
        .arg(certificate.with_extension("key"))
        .args(options.split_whitespace())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut says = BufReader::new(process.stdout.take().unwrap());
    let port = loop {
        let mut line = String::new();
        assert_ne!(says.read_line(&mut line).unwrap(), 0, "it stopped");
        if let Some(address) = line.strip_prefix("ACCEPT ") {
            break address.trim().rsplit(':').next().unwrap().parse().unwrap();
        }
    };
    Printer { process, port, _says: says }
}

fn connect(certificate: &Path, options: &str, pin: &str) -> Result<String, Problem> {
    let printer = printer(certificate, options);
    shake_hands(("127.0.0.1", printer.port), pin).map(|(_, checked)| checked.fingerprint().unwrap())
}

/// What's in the certificate, as it's sent.
fn contents(certificate: &Path) -> Vec<u8> {
    let name = certificate.file_name().unwrap().to_string_lossy();
    openssl(certificate.parent().unwrap(), &format!("x509 -in {name}.crt -outform der -out {name}.der"));
    std::fs::read(certificate.with_extension("der")).unwrap()
}

fn connects(certificate: &Path, options: &str) {
    let expected = fingerprint(contents(certificate));
    assert_eq!(connect(certificate, options, "").unwrap(), expected, "the first time");
    assert_eq!(connect(certificate, options, &expected).unwrap(), expected, "with its own fingerprint");
    let another = connect(certificate, options, &"0".repeat(64));
    assert!(matches!(another, Err(Problem::AnotherDevice)), "with another's: {another:?}");
}

fn is_refused(certificate: &Path, options: &str) -> String {
    match connect(certificate, options, "") {
        Err(Problem::NotSecure(why)) => why,
        other => panic!("{other:?}"),
    }
}

const TLS_1_2: &str = "-tls1_2";
const TLS_1_3: &str = "-tls1_3";

#[test]
fn ones_that_connect() {
    let folder = TestFolder::new();
    let usual = certificate(folder.path(), "usual", RSA, "-days 30");
    connects(&usual, TLS_1_2);
    connects(&usual, TLS_1_3);
    connects(
        &certificate(folder.path(), "expired", RSA, "-not_before 20200101000000Z -not_after 20210101000000Z"),
        TLS_1_2,
    );
    connects(&certificate(folder.path(), "sha1", RSA, "-days 30 -sha1"), TLS_1_2);
    let elliptic = certificate(folder.path(), "elliptic", P256, "-days 30");
    connects(&elliptic, TLS_1_2);
    connects(&elliptic, TLS_1_3);
}

#[test]
fn version_1_connects_too() {
    let folder = TestFolder::new();
    for (name, key) in [("rsa", RSA), ("elliptic", P256)] {
        let old = version_1(folder.path(), name, key);
        assert!(describe(&contents(&old)).contains("version 1,"));
        connects(&old, TLS_1_2);
        connects(&old, TLS_1_3);
    }
}

/// Showing a certificate isn't enough: whoever does has to have its key.
#[test]
fn a_copied_certificate_is_refused() {
    let folder = TestFolder::new();
    for (name, version) in [("own", 1), ("other", 1), ("own-new", 3), ("other-new", 3)] {
        match version {
            1 => version_1(folder.path(), name, RSA),
            _ => certificate(folder.path(), name, RSA, "-days 30"),
        };
    }
    for (own, other) in [("own", "other"), ("own-new", "other-new")] {
        let [own, other] = [own, other].map(|name| folder.path().join(name));
        // openssl won't serve a certificate with another's key, so this asks what printshop makes of the signature
        let checked = signed_by_another(&contents(&own), &other);
        assert!(checked, "{own:?}");
    }
}

/// Whether a signature made with another's key is turned down.
fn signed_by_another(certificate: &[u8], other: &Path) -> bool {
    use rustls::client::danger::ServerCertVerifier;
    use rustls::internal::msgs::codec::{Codec, Reader};
    use rustls::{DigitallySignedStruct, SignatureScheme};
    let folder = other.parent().unwrap();
    let name = other.file_name().unwrap().to_string_lossy();
    std::fs::write(folder.join("message"), b"what was said so far").unwrap();
    openssl(folder, &format!("dgst -sha256 -sign {name}.key -out signature message"));
    let signature = std::fs::read(folder.join("signature")).unwrap();
    let mut written = u16::from(SignatureScheme::RSA_PKCS1_SHA256).to_be_bytes().to_vec();
    written.extend((signature.len() as u16).to_be_bytes());
    written.extend(signature);
    let signed = DigitallySignedStruct::read(&mut Reader::init(&written)).unwrap();
    let (_, checked) = printshop::certificate::configure("");
    let verify = |certificate: Vec<u8>| {
        checked.verify_tls12_signature(b"what was said so far", &certificate.into(), &signed).is_ok()
    };
    assert!(verify(contents(other)), "its own is fine");
    !verify(certificate.to_vec())
}

/// Too weak for anyone to rely on. Today's server refuses them too.
#[test]
fn ones_that_dont_connect() {
    let folder = TestFolder::new();
    let short = certificate(folder.path(), "short", "-newkey rsa:1024", "-days 30");
    let why = is_refused(&short, "-tls1_2 -cipher DEFAULT@SECLEVEL=0");
    assert!(why.contains("an RSA key of 1024 bits, signed with RSA and SHA-256"), "{why}");
    let usual = certificate(folder.path(), "usual", RSA, "-days 30");
    for old in ["AES128-SHA", "ECDHE-RSA-AES128-SHA"] {
        let why = is_refused(&usual, &format!("-tls1_2 -cipher {old}:@SECLEVEL=0"));
        assert!(why.contains("it showed no certificate"), "{why}");
    }
}

#[test]
fn what_a_certificate_is_can_be_told() {
    let folder = TestFolder::new();
    let told = |certificate: PathBuf| describe(&contents(&certificate));
    let expected = "its certificate is version 3, with an RSA key of 2048 bits, signed with RSA and SHA-1";
    assert_eq!(told(certificate(folder.path(), "a", RSA, "-days 30 -sha1")), expected);
    let expected = "its certificate is version 1, with an elliptic key of 256 bits, signed with ECDSA and SHA-256";
    assert_eq!(told(version_1(folder.path(), "b", P256)), expected);
    // Nonsense, and one that's cut off anywhere
    let whole = contents(&folder.path().join("a"));
    for end in 0..whole.len() {
        assert_eq!(describe(&whole[..end]), "its certificate can't be read");
    }
}
