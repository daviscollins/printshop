//! Signing in at the public address, with a passkey or a guest link.
//!
//! * A passkey can only be added with a one-time link made on the server, by passkey.sh. There's no sign-up page.
//! * Signing in is a WebAuthn check: the browser signs a fresh challenge after Face ID or Touch ID.
//! * What's saved, and who's let in, is up to rules/sign_ins.rs. This file checks signatures and makes codes.

use crate::access::Owner;
use crate::app::App;
use crate::clock::{log, now, random};
use crate::config::Config;
use crate::der::{KeyKind, PublicKey};
use crate::files::Folder;
use crate::routes::LARGEST_BODY;
use crate::secrets::{encode, fingerprint, new_code};
use crate::web::{Refuse, Reply, Request};
use aws_lc_rs::constant_time::verify_slices_are_equal;
use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::hmac;
use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_ASN1, ED25519, ParsedPublicKey, RSA_PKCS1_2048_8192_SHA256, VerificationAlgorithm,
};
use base64::alphabet::URL_SAFE;
use base64::engine::{DecodePaddingMode, Engine, GeneralPurpose, GeneralPurposeConfig};
use rules::json::Object;
use rules::loose::text;
use rules::shop::{Event, File};
use rules::sign_ins::{FAILED, GUEST_STAYS, Invite, OWNER_STAYS, SignIn};
use rules::time::{MINUTE, Time};
use rules::values::is_something;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

const LARGEST_SIGN_IN: u64 = 40_000;
const LARGEST_PART: usize = 20_000;
const CHALLENGE_LASTS: f64 = 5.0 * MINUTE;

const COOKIE: &str = "__Host-printshop";
const COOKIE_RULES: &str = "Path=/; Secure; HttpOnly; SameSite=Lax";

// Bits in WebAuthn's authenticator data, and where its parts are
const USER_PRESENT: u8 = 1;
const USER_VERIFIED: u8 = 4;
const HAS_CREDENTIAL: u8 = 64;
const HASH: usize = 32;
const HEADER: usize = 37;
const CREDENTIAL_LENGTH: usize = 53;
const CREDENTIAL: usize = 55;

const TOO_LATE: &str = "That took too long. Try again.";
const BAD_PASSKEY: &str = "That passkey didn't check out";
const NOT_SUPPORTED: &str = "That kind of passkey isn't supported";

/// What a challenge is for. One for signing in can't be used to add a passkey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    SignIn,
    Add,
}

/// Makes challenges, and checks what comes back.
pub struct SignInDesk {
    host: String,
    origin: String,
    /// Marks the challenges made here. Another one after a restart only means that somebody has to try again.
    secret: hmac::Key,
    /// Challenges that were used, until when they'd count.
    used: Mutex<BTreeMap<Vec<u8>, f64>>,
}

/// What the browser sent, once its own part checks out.
struct Answer {
    /// What the browser says it did, as it was signed.
    client: Vec<u8>,
    challenge: Vec<u8>,
    authenticator: Vec<u8>,
    flags: u8,
    /// How often the passkey was used, going by itself.
    uses: u32,
}

impl SignInDesk {
    pub fn new(host: &str) -> Self {
        let mut secret = [0; 32];
        random(&mut secret);
        Self {
            host: host.to_owned(),
            origin: format!("https://{host}"),
            secret: hmac::Key::new(hmac::HMAC_SHA256, &secret),
            used: Mutex::default(),
        }
    }

    /// Signed instead of remembered, so a flood of strangers asking for them can't use anything up.
    pub fn new_challenge(&self, purpose: Purpose, now: Time) -> String {
        let mut made = vec![0; 24];
        random(&mut made);
        made.extend(((now.0 + CHALLENGE_LASTS) as u64).to_be_bytes());
        let mark = hmac::sign(&self.secret, &marked(&made, purpose));
        made.extend(mark.as_ref());
        encode(&made)
    }

    fn is_fresh(&self, challenge: &[u8], purpose: Purpose, now: Time) -> bool {
        let Some((made, mark)) = challenge.split_at_checked(32) else { return false };
        let until = made.last_chunk().map_or(0, |until| u64::from_be_bytes(*until));
        until as f64 > now.0 && hmac::verify(&self.secret, &marked(made, purpose), mark).is_ok()
    }

    /// Each works once. Only called when the rest checks out, so strangers can't fill the list either.
    fn use_up(&self, challenge: Vec<u8>, now: Time) -> Result<(), String> {
        let mut used = self.used.lock().unwrap_or_else(PoisonError::into_inner);
        used.retain(|_, until| *until > now.0);
        match used.insert(challenge, now.0 + CHALLENGE_LASTS) {
            Some(_) => Err(TOO_LATE.to_owned()),
            None => Ok(()),
        }
    }

    /// Checks everything but the signature: it was on this site, it answers a challenge from here, the passkey is for
    /// this site, and the device checked Face ID, Touch ID or the passcode.
    fn check(&self, body: &Object, purpose: Purpose, now: Time) -> Result<Answer, String> {
        let client = decode(body.get("client"))?;
        let said: Value = serde_json::from_slice(&client).unwrap_or_default();
        let kind = match purpose {
            Purpose::SignIn => "webauthn.get",
            Purpose::Add => "webauthn.create",
        };
        let is_genuine =
            said["type"] == kind && said["origin"] == *self.origin && !is_something(said.get("crossOrigin"));
        let challenge = decode(said.get("challenge"))?;
        if !is_genuine || !self.is_fresh(&challenge, purpose, now) {
            return Err(TOO_LATE.to_owned());
        }
        let authenticator = decode(body.get("data"))?;
        let header = authenticator.first_chunk::<HEADER>().ok_or(FAILED)?;
        let for_this_site = digest(&SHA256, self.host.as_bytes());
        verify_slices_are_equal(&header[..HASH], for_this_site.as_ref()).map_err(|_| FAILED)?;
        let flags = header[HASH];
        if flags & USER_PRESENT == 0 || flags & USER_VERIFIED == 0 {
            return Err(FAILED.to_owned());
        }
        let uses = header.last_chunk().map_or(0, |uses| u32::from_be_bytes(*uses));
        Ok(Answer { client, challenge, authenticator, flags, uses })
    }
}

fn marked(made: &[u8], purpose: Purpose) -> Vec<u8> {
    let purpose: &[u8] = match purpose {
        Purpose::SignIn => b"login",
        Purpose::Add => b"add",
    };
    [made, purpose].concat()
}

/// Reads it as leniently as today's server does: with or without padding, in either alphabet.
fn decode(value: Option<&Value>) -> Result<Vec<u8>, String> {
    const LENIENT: GeneralPurpose = GeneralPurpose::new(
        &URL_SAFE,
        GeneralPurposeConfig::new()
            .with_decode_padding_mode(DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    let written = text(value);
    if written.chars().count() > LARGEST_PART {
        return Err(FAILED.to_owned());
    }
    let written = written.replace('+', "-").replace('/', "_");
    LENIENT.decode(written.trim_end_matches('=')).map_err(|_| FAILED.to_owned())
}

/// A public key of one of the three kinds that the sign-in page asks for.
fn load_key(written: &[u8]) -> Result<ParsedPublicKey, String> {
    let key = PublicKey::read(written).filter(|key| key.whole.len() == written.len()).ok_or(BAD_PASSKEY)?;
    let algorithm: &'static dyn VerificationAlgorithm = match key.kind() {
        KeyKind::P256 => &ECDSA_P256_SHA256_ASN1,
        KeyKind::Ed25519 => &ED25519,
        KeyKind::Rsa(bits) if bits >= 2048 => &RSA_PKCS1_2048_8192_SHA256,
        _ => return Err(NOT_SUPPORTED.to_owned()),
    };
    ParsedPublicKey::new(algorithm, written).map_err(|_| BAD_PASSKEY.to_owned())
}

/// The fingerprint of the session that's in these cookies.
pub fn session_in(cookies: &str) -> String {
    let token = cookies.split("; ").filter_map(|cookie| cookie.split_once('=')).find(|(name, _)| *name == COOKIE);
    fingerprint(token.map_or("", |(_, token)| token))
}

/// A new session's cookie, and its fingerprint.
fn new_session(stays: f64) -> (String, String) {
    let token = new_code(32);
    (format!("{COOKIE}={token}; Max-Age={stays}; {COOKIE_RULES}"), fingerprint(&token))
}

// ── what the page asks ──

pub fn start(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    request.json(LARGEST_SIGN_IN)?;
    Ok(Reply::json(&json!({"challenge": app.sign_in.new_challenge(Purpose::SignIn, now())})))
}

pub fn start_adding(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_SIGN_IN)?;
    check_invite(app, &body)?;
    Ok(Reply::json(&json!({"challenge": app.sign_in.new_challenge(Purpose::Add, now())})))
}

/// Before the challenge is used up, so a wrong link can be told from a slow one. It's checked again when it's used.
fn check_invite(app: &App, body: &Object) -> Result<String, String> {
    let code = fingerprint(text(body.get("invite")));
    app.shared.read(|shop| Invite::check(shop.invite.as_ref(), &code, now()))?;
    Ok(code)
}

pub fn by_key(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_SIGN_IN)?;
    let answer = app.sign_in.check(&body, Purpose::SignIn, now())?;
    let id = text(body.get("id"));
    let key = app.shared.read(|shop| shop.sign_ins.key(&id).cloned())?;
    let signed = [&answer.authenticator, digest(&SHA256, &answer.client).as_ref()].concat();
    let public = load_key(&decode(Some(&key.public.clone().into()))?)?;
    public.verify_sig(&signed, &decode(body.get("sig"))?).map_err(|_| FAILED.to_owned())?;
    key.check_count(answer.uses)?;
    app.sign_in.use_up(answer.challenge, now())?;
    let (cookie, session) = new_session(OWNER_STAYS);
    let_in(app, "login", SignIn::ByKey { key: id, uses: answer.uses, session }, cookie)
}

pub fn add_key(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_SIGN_IN)?;
    let answer = app.sign_in.check(&body, Purpose::Add, now())?;
    let key = text(body.get("id"));
    let length = answer
        .authenticator
        .get(CREDENTIAL_LENGTH..CREDENTIAL)
        .map_or(0, |length| length.iter().fold(0, |length, byte| length << 8 | usize::from(*byte)));
    let credential = answer.authenticator.get(CREDENTIAL..CREDENTIAL + length).unwrap_or_default();
    if answer.flags & HAS_CREDENTIAL == 0 || credential.is_empty() || encode(credential) != key {
        return Err(BAD_PASSKEY.to_owned().into());
    }
    let public = decode(body.get("public"))?;
    load_key(&public)?;
    let invite = check_invite(app, &body)?;
    app.sign_in.use_up(answer.challenge, now())?;
    let (cookie, session) = new_session(OWNER_STAYS);
    let added = SignIn::KeyAdded { invite, key, public: encode(&public), uses: answer.uses, session };
    let_in(app, "add", added, cookie)
}

pub fn by_guest_link(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_SIGN_IN)?;
    let (cookie, session) = new_session(GUEST_STAYS);
    let_in(app, "guest", SignIn::ByGuestLink { code: fingerprint(text(body.get("code"))), session }, cookie)
}

pub fn out(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    request.json(LARGEST_SIGN_IN)?;
    let session = session_in(request.header("Cookie").unwrap_or_default());
    let_in(app, "out", SignIn::Out { session }, format!("{COOKIE}=; Max-Age=0; {COOKIE_RULES}"))
}

/// Saves it, and only then hands out the cookie.
fn let_in(app: &App, step: &str, what: SignIn, cookie: String) -> Result<Reply, Refuse> {
    let reply = app.change(Event::SignIn(what))?;
    log(format!("sign-in: {step} ok"));
    Ok(reply.with("Set-Cookie", cookie))
}

pub fn new_guest(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_BODY)?;
    if app.config.public_host.is_none() {
        return Err("Guests need the web address, which isn't set up".to_owned().into());
    }
    let code = new_code(24);
    let added = SignIn::GuestAdded { name: text(body.get("name")), code: fingerprint(&code) };
    app.change(Event::SignIn(added))?;
    Ok(Reply::json(&json!({"url": format!("{}/#guest={code}", app.sign_in.origin)})))
}

// ── passkey.sh ──

/// Makes a one-time link for adding a passkey, or removes them all. The server may be running, and sees the change.
pub fn run_command(config: &Config, is_reset: bool) -> Result<(), String> {
    std::fs::create_dir_all(&config.data).map_err(|error| error.to_string())?;
    let mut folder = Folder::new(&config.data);
    if is_reset {
        let saved = folder.read(File::SignIns).map_err(|error| error.to_string())?.unwrap_or_default();
        let count = saved["keys"].as_array().map_or(0, Vec::len);
        let empty = json!({"keys": [], "sessions": {}});
        folder.save(File::SignIns, &empty).map_err(|error| error.to_string())?;
        let keys = if count == 1 { "1 passkey".to_owned() } else { format!("{count} passkeys") };
        println!("Removed {keys} and signed every device out, guests included.");
        return Ok(());
    }
    let host = config.public_host.as_ref().ok_or("Passkeys need the web address, which isn't set up")?;
    let code = new_code(24);
    let invite = Invite::new(fingerprint(&code), now());
    folder.save(File::Invite, &Value::Object(invite.write_all())).map_err(|error| error.to_string())?;
    println!(
        "\nOpen this on your iPhone or Mac within 15 minutes. It works once:\n\n  https://{host}/#add={code}\n\n\
         iCloud Keychain then shares the passkey with your other Apple devices.\n"
    );
    Ok(())
}
