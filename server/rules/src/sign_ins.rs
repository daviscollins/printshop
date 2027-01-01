//! Who can sign in at the public address, in data/auth.json: passkeys, sessions and guest links.
//!
//! It only has public keys, and fingerprints of the codes that visitors have, so nothing in it can be used to sign in.
//! The program makes the codes and checks the signatures, in sign_in.rs.

use crate::json::Object;
use crate::record::Field;
use crate::time::{DAY, MINUTE, Moment, Time};
use crate::values::{is_something, is_space};
use serde::Serialize;
use serde_json::{Value, json};

pub const OWNER_STAYS: f64 = 60.0 * DAY;
pub const GUEST_STAYS: f64 = 30.0 * DAY;
pub const INVITE_LASTS: f64 = 15.0 * MINUTE;
const MOST_SESSIONS: usize = 50;
const MOST_GUESTS: usize = 30;

pub const FAILED: &str = "That sign-in didn't check out";
const NO_INVITE: &str =
    "That link has expired or was already used. Run ~/printshop/passkey.sh on the server for a new one.";

crate::record! {
    pub struct Key {
        /// What the browser calls it.
        pub id: String = "id" or String::new(),
        /// The public key.
        pub public: String = "public" or String::new(),
        /// How often it was used, going by itself. Most don't count, and always say 0.
        pub count: i64 = "count" or 0,
        pub added: String = "added" or String::new(),
    }
}

crate::record! {
    pub struct Guest {
        pub id: String = "id" or String::new(),
        pub name: String = "name" or String::new(),
        pub hash: String = "hash" or String::new(),
        pub made: f64 = "made" or 0.0,
        pub seen: Option<f64> = "seen" or None,
    }
}

crate::record! {
    pub struct SignIns {
        pub keys: Vec<Key> = "keys" or Vec::new(),
        /// {fingerprint of its cookie: {until, and whose it is as `key` or `guest`}}
        pub sessions: Object = "sessions" or Object::new(),
        pub guests: Vec<Guest> = "guests" or Vec::new(),
    }
}

crate::record! {
    /// The one-time link for adding a passkey.
    pub struct Invite {
        pub hash: String = "hash" or String::new(),
        pub until: f64 = "until" or 0.0,
    }
}

/// Whose session a visitor has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Owner,
    Guest,
}

/// What the owner sees of a guest link.
#[derive(Debug, Serialize)]
pub struct GuestShown {
    id: String,
    name: String,
    made: f64,
    seen: Option<f64>,
}

/// A change to who's signed in or can be. `session` is always the fingerprint of a cookie, and `code` that of a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// A passkey's signature checked out.
    ByKey {
        key: String,
        uses: u32,
        session: String,
    },
    ByGuestLink {
        code: String,
        session: String,
    },
    /// A new passkey checked out.
    KeyAdded {
        invite: String,
        key: String,
        public: String,
        uses: u32,
        session: String,
    },
    Out {
        session: String,
    },
    GuestAdded {
        name: String,
        code: String,
    },
    GuestRemoved {
        id: String,
    },
}

impl Invite {
    pub fn new(code: String, now: Time) -> Self {
        Self { hash: code, until: now.0 + INVITE_LASTS, ..Self::default() }
    }

    /// Wrong codes aren't counted: they're too long to guess, and a limit would let strangers block a right one.
    pub fn check(invite: Option<&Self>, code: &str, now: Time) -> Result<(), String> {
        let is_right = invite.is_some_and(|invite| is_same(&invite.hash, code) && invite.until > now.0);
        if is_right { Ok(()) } else { Err(NO_INVITE.to_owned()) }
    }
}

/// Whether two fingerprints are the same, in a time that doesn't tell how much of them is.
fn is_same(a: &str, b: &str) -> bool {
    !a.is_empty() && a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
}

fn until(session: &Value) -> f64 {
    session.get("until").and_then(Value::as_f64).unwrap_or(0.0)
}

impl SignIns {
    /// One without both of these isn't used at all.
    pub fn from_file(file: Object, wrong: &mut Vec<String>) -> Self {
        let is_whole =
            file.get("keys").is_some_and(Value::is_array) && file.get("sessions").is_some_and(Value::is_object);
        Self::read(if is_whole { file } else { Object::new() }, "", wrong)
    }

    /// Whose session it is. A guest is out the moment their link is removed.
    pub fn whose(&self, session: &str, now: Time) -> Option<Session> {
        let session = self.sessions.get(session).filter(|session| until(session) > now.0)?;
        if let Some(guest) = session.get("guest") {
            let is_known = self.guests.iter().any(|known| *guest == *known.id);
            return is_known.then_some(Session::Guest);
        }
        is_something(session.get("key")).then_some(Session::Owner)
    }

    pub fn view_guests(&self) -> Vec<GuestShown> {
        let show = |guest: &Guest| GuestShown {
            id: guest.id.clone(),
            name: guest.name.clone(),
            made: guest.made,
            seen: guest.seen,
        };
        self.guests.iter().map(show).collect()
    }

    pub fn key(&self, id: &str) -> Result<&Key, String> {
        self.keys.iter().find(|key| key.id == id).ok_or_else(|| "That passkey isn't set up for printshop".to_owned())
    }

    /// Returns whether anything changed.
    pub fn apply(&mut self, what: SignIn, invite: &mut Option<Invite>, moment: &mut Moment) -> Result<bool, String> {
        let now = moment.now;
        match what {
            SignIn::ByKey { key, uses, session } => {
                self.key(&key)?.check_count(uses)?;
                for known in self.keys.iter_mut().filter(|known| known.id == key) {
                    known.count = i64::from(uses);
                }
                self.begin(session, ("key", key), OWNER_STAYS, now);
            }
            SignIn::ByGuestLink { code, session } => {
                let guest = self.guests.iter_mut().find(|guest| is_same(&guest.hash, &code));
                let guest = guest.ok_or("That guest link doesn't work anymore. Ask for a new one.")?;
                guest.seen = Some(now.0);
                let id = guest.id.clone();
                self.begin(session, ("guest", id), GUEST_STAYS, now);
            }
            SignIn::KeyAdded { invite: code, key: id, public, uses, session } => {
                Invite::check(invite.as_ref(), &code, now)?;
                *invite = None;
                self.keys.retain(|key| key.id != id);
                let (count, added) = (i64::from(uses), moment.today());
                self.keys.push(Key { id: id.clone(), public, count, added, ..Key::default() });
                self.begin(session, ("key", id), OWNER_STAYS, now);
            }
            SignIn::Out { session } => return Ok(self.sessions.shift_remove(&session).is_some()),
            SignIn::GuestAdded { name, code } => {
                let name: Vec<&str> = name.split(is_space).filter(|word| !word.is_empty()).collect();
                let name: String = name.join(" ").chars().take(60).collect();
                if name.is_empty() {
                    return Err("Enter a name so you can tell the links apart".to_owned());
                }
                if self.guests.len() >= MOST_GUESTS {
                    return Err("That's the most guest links there can be. Remove one first.".to_owned());
                }
                let id = moment.new_id(8);
                let guest = json!({"id": id, "name": name, "hash": code, "made": now.0, "seen": null});
                self.guests.extend(<Guest as Field>::read(&guest));
            }
            SignIn::GuestRemoved { id } => {
                self.guests.retain(|guest| guest.id != id);
                self.sessions.retain(|_, session| session.get("guest").is_none_or(|guest| *guest != *id));
            }
        }
        Ok(true)
    }

    /// Lets somebody in. The oldest sessions make room, but guests can never push the owner out.
    fn begin(&mut self, session: String, (kind, who): (&str, String), stays: f64, now: Time) {
        self.sessions.retain(|_, session| until(session) > now.0);
        let is_guest = |session: &Value| session.get("guest").is_some();
        let same = self.sessions.iter().filter(|(_, session)| is_guest(session) == (kind == "guest"));
        let mut same: Vec<(f64, String)> = same.map(|(session, about)| (until(about), session.clone())).collect();
        same.sort_by(|a, b| a.0.total_cmp(&b.0));
        let too_many = (same.len() + 1).saturating_sub(MOST_SESSIONS);
        for (_, old) in same.into_iter().take(too_many) {
            self.sessions.shift_remove(&old);
        }
        self.sessions.insert(session, json!({"until": now.0 + stays, kind: who}));
    }
}

impl Key {
    /// A copied passkey would fall behind.
    pub fn check_count(&self, uses: u32) -> Result<(), String> {
        let is_behind = (uses != 0 || self.count != 0) && i64::from(uses) <= self.count;
        if is_behind { Err(FAILED.to_owned()) } else { Ok(()) }
    }
}
