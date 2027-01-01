//! Signing in at the public address, as a browser does it, with passkeys that sign like Face ID would.

mod support;

use aws_lc_rs::encoding::{AsDer, PublicKeyX509Der};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeyPair as RsaKeyPair, KeySize};
use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_ASN1_SIGNING, ECDSA_P384_SHA384_ASN1_SIGNING, EcdsaKeyPair, Ed25519KeyPair, KeyPair,
    RSA_PKCS1_SHA256,
};
use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};
use printshop::app::App;
use printshop::clock::now;
use printshop::config::Config;
use printshop::routes;
use printshop::secrets::{encode, fingerprint};
use printshop::shared::Shared;
use printshop::sign_in::run_command;
use printshop::web::Limits;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use support::{TestFolder, body, header, send, start, status};

const PUBLIC: &str = "shop.example.test";
const TOO_LATE: &str = "That took too long. Try again.";
const FAILED: &str = "That sign-in didn't check out";
const BAD_PASSKEY: &str = "That passkey didn't check out";
const NO_INVITE: &str =
    "That link has expired or was already used. Run ~/printshop/passkey.sh on the server for a new one.";
const NOT_SUPPORTED: &str = "That kind of passkey isn't supported";

enum Key {
    Elliptic(EcdsaKeyPair),
    Ed25519(Ed25519KeyPair),
    Rsa(RsaKeyPair),
}

struct Passkey {
    key: Key,
    id: &'static str,
    host: &'static str,
    flags: u8,
    uses: u32,
}

impl Passkey {
    fn new(key: Key) -> Self {
        Self { key, id: "credential", host: PUBLIC, flags: 0b101, uses: 0 }
    }

    fn usual() -> Self {
        Self::new(Key::Elliptic(EcdsaKeyPair::generate(&ECDSA_P256_SHA256_ASN1_SIGNING).unwrap()))
    }

    fn public(&self) -> String {
        let der: PublicKeyX509Der = match &self.key {
            Key::Elliptic(key) => key.public_key().as_der(),
            Key::Ed25519(key) => key.public_key().as_der(),
            Key::Rsa(key) => key.public_key().as_der(),
        }
        .unwrap();
        encode(der.as_ref())
    }

    fn sign(&self, message: &[u8]) -> String {
        encode(&match &self.key {
            Key::Elliptic(key) => key.sign(&SystemRandom::new(), message).unwrap().as_ref().to_vec(),
            Key::Ed25519(key) => key.sign(message).as_ref().to_vec(),
            Key::Rsa(key) => {
                let mut signature = vec![0; key.public_modulus_len()];
                key.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), message, &mut signature).unwrap();
                signature
            }
        })
    }

    fn client(&self, kind: &str, challenge: &str) -> Vec<u8> {
        let origin = format!("https://{}", self.host);
        json!({"type": kind, "challenge": challenge, "origin": origin}).to_string().into()
    }

    fn authenticator(&self, flags: u8) -> Vec<u8> {
        [&sha256(self.host.as_bytes())[..], &[flags], &self.uses.to_be_bytes()].concat()
    }

    /// What the browser sends to add it.
    fn created(&self, challenge: &str, invite: &str) -> Value {
        let id = self.id.as_bytes();
        let credential = [&[0; 16][..], &(id.len() as u16).to_be_bytes(), id].concat();
        let data = [self.authenticator(self.flags | 64), credential].concat();
        let client = self.client("webauthn.create", challenge);
        json!({"invite": invite, "id": encode(id), "client": encode(&client), "data": encode(&data),
            "public": self.public()})
    }

    /// What the browser sends to sign in with it.
    fn used(&mut self, challenge: &str) -> Value {
        self.uses += 1;
        let (client, data) = (self.client("webauthn.get", challenge), self.authenticator(self.flags));
        let signature = self.sign(&[&data[..], &sha256(&client)].concat());
        json!({"id": encode(self.id.as_bytes()), "client": encode(&client), "data": encode(&data), "sig": signature})
    }
}

fn sha256(of: &[u8]) -> Vec<u8> {
    aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, of).as_ref().to_vec()
}

struct Site {
    folder: TestFolder,
    config: Config,
    address: SocketAddr,
}

/// What came back: the status, the cookie, and either what was replied or why not.
struct Answer {
    status: u16,
    cookie: String,
    body: Value,
}

impl Answer {
    fn why(&self) -> &str {
        self.body["error"].as_str().unwrap_or("it worked")
    }

    fn session(&self) -> &str {
        self.cookie.split(';').next().unwrap()
    }
}

impl Site {
    fn new() -> Self {
        let folder = TestFolder::new();
        let data = folder.path().to_str().unwrap().to_owned();
        let config = Config::read(|name| match name {
            "DATA_DIR" => Some(data.clone()),
            "PUBLIC_HOST" => Some(PUBLIC.to_owned()),
            _ => None,
        })
        .unwrap();
        let app = App::new(config.clone(), Arc::new(Shared::open(&config.data, |_| {}).unwrap()));
        let address = start(Limits::default(), Arc::new(move |request| routes::answer(&app, request)));
        Self { folder, config, address }
    }

    fn ask(&self, line: &str, cookie: &str, body_: &Value) -> Answer {
        let sent = body_.to_string();
        let raw = format!(
            "{line} HTTP/1.1\r\nHost: {PUBLIC}\r\nX-Printshop: 1\r\nOrigin: https://{PUBLIC}\r\nCookie: other=1; {cookie}\r\nContent-Length: {}\r\n\r\n{sent}",
            sent.len()
        );
        let answer = send(self.address, raw);
        let cookie = header(&answer, "Set-Cookie").unwrap_or_default().to_owned();
        Answer { status: status(&answer), cookie, body: serde_json::from_str(body(&answer)).unwrap_or_default() }
    }

    fn post(&self, step: &str, body: &Value) -> Answer {
        self.ask(&format!("POST /api/auth/{step}"), "", body)
    }

    /// Whether someone with this cookie gets in, as owner or guest.
    fn role(&self, cookie: &str) -> Option<&'static str> {
        let state = self.ask("GET /api/state", cookie, &json!({}));
        (state.status == 200).then(|| if state.body["guest"] == true { "guest" } else { "owner" })
    }

    fn challenge(&self) -> String {
        self.post("start", &json!({})).body["challenge"].as_str().unwrap().to_owned()
    }

    /// Saves one as passkey.sh does, and returns its code.
    fn invite(&self) -> String {
        run_command(&self.config, false).unwrap();
        // It only prints the code, and saves its fingerprint. So this puts one there that's known
        let code = printshop::secrets::new_code(24);
        let mut saved: Value = serde_json::from_str(&self.folder.read("invite.json")).unwrap();
        saved["hash"] = fingerprint(&code).into();
        self.folder.write("invite.json", saved.to_string());
        code
    }

    fn add_with(&self, invite: &str, passkey: &Passkey) -> Answer {
        let start = self.post("add-start", &json!({"invite": invite}));
        let Some(challenge) = start.body["challenge"].as_str() else { return start };
        self.post("add", &passkey.created(challenge, invite))
    }

    fn add(&self, passkey: &Passkey) -> Answer {
        self.add_with(&self.invite(), passkey)
    }

    fn sign_in(&self, passkey: &mut Passkey) -> Answer {
        self.post("login", &passkey.used(&self.challenge()))
    }

    fn saved(&self) -> Value {
        serde_json::from_str(&self.folder.read("auth.json")).unwrap()
    }
}

#[test]
fn adding_a_passkey_and_signing_in() {
    let kinds = [
        Passkey::usual(),
        Passkey::new(Key::Ed25519(Ed25519KeyPair::generate().unwrap())),
        Passkey::new(Key::Rsa(RsaKeyPair::generate(KeySize::Rsa2048).unwrap())),
    ];
    for mut passkey in kinds {
        let site = Site::new();
        let added = site.add(&passkey);
        assert_eq!((added.why(), site.role(added.session())), ("it worked", Some("owner")));
        assert!(!site.folder.names("").contains(&"invite.json".to_owned()));
        let signed_in = site.sign_in(&mut passkey);
        assert_eq!((signed_in.why(), site.role(signed_in.session())), ("it worked", Some("owner")));
        assert!(signed_in.cookie.ends_with("; Max-Age=5184000; Path=/; Secure; HttpOnly; SameSite=Lax"));
        assert_eq!(site.saved()["keys"][0]["count"], 1);
        assert!(!site.folder.read("auth.json").contains(signed_in.session().split_once('=').unwrap().1));
        let out = site.ask("POST /api/auth/out", signed_in.session(), &json!({}));
        assert_eq!(out.cookie, "__Host-printshop=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax");
        assert_eq!((site.role(signed_in.session()), site.role(added.session())), (None, Some("owner")));
    }
}

#[test]
fn strangers() {
    let site = Site::new();
    for cookie in ["", "__Host-printshop=", &format!("__Host-printshop={}", "x".repeat(43))] {
        assert_eq!(site.role(cookie), None);
    }
    assert_eq!(site.sign_in(&mut Passkey::usual()).why(), "That passkey isn't set up for printshop");
    // Nor by asking at home, where there's no signing in
    let raw = "POST /api/auth/start HTTP/1.1\r\nHost: localhost\r\nX-Printshop: 1\r\n\r\n";
    assert_eq!(status(&send(site.address, raw)), 403);
}

#[test]
fn an_invite_works_once_and_is_required() {
    let site = Site::new();
    let invite = site.invite();
    assert_eq!(site.add_with(&invite, &Passkey::usual()).status, 200);
    for code in [&invite, "wrong", ""] {
        assert_eq!(site.add_with(code, &Passkey::usual()).why(), NO_INVITE);
    }
    // The second step checks it too
    let challenge = site.post("add-start", &json!({"invite": site.invite()})).body["challenge"].clone();
    let created = Passkey::usual().created(challenge.as_str().unwrap(), "wrong");
    assert_eq!(site.post("add", &created).why(), NO_INVITE);
}

#[test]
fn an_expired_invite() {
    let site = Site::new();
    let code = site.invite();
    site.folder.write("invite.json", json!({"hash": fingerprint(&code), "until": now().0 - 1.0}).to_string());
    assert_eq!(site.add_with(&code, &Passkey::usual()).why(), NO_INVITE);
}

#[test]
fn a_challenge_works_once() {
    let site = Site::new();
    let mut passkey = Passkey::usual();
    site.add(&passkey);
    let challenge = site.challenge();
    assert_eq!(site.post("login", &passkey.used(&challenge)).status, 200);
    assert_eq!(site.post("login", &passkey.used(&challenge)).why(), TOO_LATE);
}

#[test]
fn an_old_or_changed_challenge_is_refused() {
    let site = Site::new();
    let mut passkey = Passkey::usual();
    site.add(&passkey);
    let challenge = site.challenge();
    let mut changed = BASE64_URL_SAFE_NO_PAD.decode(&challenge).unwrap();
    changed[25] ^= 1; // it says that it lasts longer
    let for_adding = site.post("add-start", &json!({"invite": site.invite()})).body["challenge"].clone();
    for challenge in [&encode(&changed), &challenge[..20], "", for_adding.as_str().unwrap()] {
        assert_eq!(site.post("login", &passkey.used(challenge)).why(), TOO_LATE, "{challenge}");
    }
    let desk = printshop::sign_in::SignInDesk::new(PUBLIC);
    let from_another_server = desk.new_challenge(printshop::sign_in::Purpose::SignIn, now());
    assert_eq!(site.post("login", &passkey.used(&from_another_server)).why(), TOO_LATE);
}

#[test]
fn only_this_site_and_only_with_face_id() {
    let site = Site::new();
    let mut passkey = Passkey::usual();
    site.add(&passkey);
    passkey.host = "elsewhere.example.test";
    assert_eq!(site.sign_in(&mut passkey).why(), TOO_LATE);
    // The page may be on this site and the passkey still be for another
    passkey.host = PUBLIC;
    let mut used = passkey.used(&site.challenge());
    used["data"] = encode(&[&sha256(b"elsewhere.example.test")[..], &[5, 0, 0, 0, 9]].concat()).into();
    assert_eq!(site.post("login", &used).why(), FAILED);
    for flags in [0b001, 0b100, 0] {
        passkey.flags = flags;
        assert_eq!(site.sign_in(&mut passkey).why(), FAILED);
    }
    passkey.flags = 0b101;
    assert_eq!(site.sign_in(&mut passkey).status, 200);
}

#[test]
fn signatures_that_dont_count() {
    let site = Site::new();
    let mut passkey = Passkey::usual();
    site.add(&passkey);
    let mut another = Passkey::usual();
    assert_eq!(site.sign_in(&mut another).why(), FAILED, "it only says it's the same one");
    for (part, value) in [("sig", ""), ("sig", "AAAA"), ("sig", "a"), ("data", ""), ("sig", &"A".repeat(20_001))] {
        let mut used = passkey.used(&site.challenge());
        used[part] = value.into();
        assert_eq!(site.post("login", &used).why(), FAILED, "{part} {value}");
    }
    assert_eq!(site.sign_in(&mut passkey).status, 200);
    passkey.uses -= 1; // as a copy of it would say
    assert_eq!(site.sign_in(&mut passkey).why(), FAILED);
}

#[test]
fn passkeys_that_cant_be_added() {
    let site = Site::new();
    let invite = site.invite();
    let add = |change: &dyn Fn(&mut Value)| {
        let start = site.post("add-start", &json!({"invite": invite}));
        let mut created = Passkey::usual().created(start.body["challenge"].as_str().unwrap(), &invite);
        change(&mut created);
        site.post("add", &created).why().to_owned()
    };
    assert_eq!(add(&|created| created["id"] = "AAAA".into()), BAD_PASSKEY);
    assert_eq!(add(&|created| created["public"] = "AAAA".into()), BAD_PASSKEY);
    assert_eq!(add(&|created| created["public"] = "".into()), BAD_PASSKEY);
    let other_curve = Key::Elliptic(EcdsaKeyPair::generate(&ECDSA_P384_SHA384_ASN1_SIGNING).unwrap());
    assert_eq!(site.add_with(&invite, &Passkey::new(other_curve)).why(), NOT_SUPPORTED);
    assert_eq!(site.add_with(&invite, &Passkey::usual()).status, 200, "none of that used up the invite");
}

#[test]
fn strangers_cannot_block_signing_in() {
    let site = Site::new();
    let mut passkey = Passkey::usual();
    site.add(&passkey);
    for _ in 0..300 {
        site.challenge();
    }
    assert_eq!(site.sign_in(&mut passkey).status, 200);
}

fn guest_link(site: &Site, owner: &str, name: &str) -> String {
    let made = site.ask("POST /api/guest/new", owner, &json!({"name": name}));
    let url = made.body["url"].as_str().unwrap_or_else(|| panic!("{}", made.why()));
    url.strip_prefix(&format!("https://{PUBLIC}/#guest=")).unwrap().to_owned()
}

#[test]
fn a_guest_is_out_when_the_link_is_removed() {
    let site = Site::new();
    let added = site.add(&Passkey::usual());
    let owner = added.session();
    let code = guest_link(&site, owner, "  Sam \n Lee ");
    let guest = site.post("guest", &json!({"code": code}));
    assert_eq!(site.role(guest.session()), Some("guest"));
    assert!(guest.cookie.contains("Max-Age=2592000;"));
    let listed = site.ask("GET /api/guests", owner, &json!({})).body;
    assert_eq!((&listed[0]["name"], listed[0]["seen"].is_f64()), (&json!("Sam Lee"), true));
    assert!(listed[0].get("hash").is_none());
    assert_eq!(site.ask("GET /api/guests", guest.session(), &json!({})).status, 403);
    assert_eq!(site.ask("POST /api/guest/remove", guest.session(), &json!({"id": listed[0]["id"]})).status, 403);
    site.ask("POST /api/guest/remove", owner, &json!({"id": listed[0]["id"]}));
    assert_eq!((site.role(guest.session()), site.role(owner)), (None, Some("owner")));
    let refused = site.post("guest", &json!({"code": code}));
    assert_eq!(refused.why(), "That guest link doesn't work anymore. Ask for a new one.");
    let nameless = site.ask("POST /api/guest/new", owner, &json!({"name": "  "}));
    assert_eq!(nameless.why(), "Enter a name so you can tell the links apart");
}

#[test]
fn guests_cannot_push_the_owner_out() {
    let site = Site::new();
    let added = site.add(&Passkey::usual());
    let code = guest_link(&site, added.session(), "Sam");
    let guests: Vec<Answer> = (0..51).map(|_| site.post("guest", &json!({"code": code}))).collect();
    assert_eq!(site.role(added.session()), Some("owner"));
    assert_eq!(site.role(guests[0].session()), None, "the oldest made room");
    assert_eq!(site.role(guests[1].session()), Some("guest"));
    assert_eq!(site.saved()["sessions"].as_object().unwrap().len(), 51);
}

#[test]
fn a_reset_while_the_server_runs_counts_at_once() {
    let site = Site::new();
    let added = site.add(&Passkey::usual());
    assert_eq!(site.role(added.session()), Some("owner"));
    run_command(&site.config, true).unwrap();
    assert_eq!(site.role(added.session()), None);
    assert_eq!(site.saved(), json!({"keys": [], "sessions": {}}));
}
