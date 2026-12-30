//! The Bambu account: signing in to it, and how reading it goes. It's only ever read.

use crate::care::History;
use crate::json::Object;
use crate::loose::text;
use crate::pattern::Look;
use crate::time::{MINUTE, Moment, Time};
use crate::values::number;
use serde::Serialize;
use serde_json::{Value, json};

crate::patterns! {
    EMAIL = r"^[^@\s]+@[^@\s]+\.[^@\s]+\z";
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Nobody signed in.
    #[default]
    Off,
    Syncing,
    Ok,
    /// Somebody has to sign in again.
    Expired,
    Error,
}

/// How reading the account goes, as the page shows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Cloud {
    pub status: Status,
    pub error: String,
    /// When it last worked.
    pub last: Time,
    /// How many spools are in it.
    pub count: Option<usize>,
    /// Whether past prints may still come in.
    pub reading: bool,
    /// Whether to read it now, without waiting for the next time.
    #[serde(skip)]
    pub is_asked: bool,
}

/// What came of asking Bambu.
#[derive(Clone, Debug)]
pub enum News {
    /// There's nobody to ask for.
    SignedOut,
    Asking,
    /// Everything in the filament library.
    Spools(Vec<Object>),
    /// Those that weren't known yet, or are different now.
    Prints(History),
    /// There are no more past prints to come. The ideas are next, which can take a while.
    PrintsRead,
    /// What to tell the owner, and whether signing in again helps.
    Failed {
        problem: String,
        is_expired: bool,
    },
}

impl Cloud {
    /// Reads it soon.
    pub(crate) fn ask(&mut self) {
        (self.is_asked, self.reading) = (true, true);
    }

    pub(crate) fn follow(&mut self, news: &News, now: Time) {
        match news {
            News::SignedOut => (self.status, self.is_asked, self.reading) = (Status::Off, false, false),
            News::Asking => (self.status, self.is_asked) = (Status::Syncing, false),
            News::Spools(entries) => {
                (self.status, self.error) = (Status::Ok, String::new());
                (self.last, self.count) = (now, Some(entries.len()));
            }
            News::Prints(_) => {}
            // Unless it was asked for again in the meantime
            News::PrintsRead => self.reading = self.is_asked,
            News::Failed { problem, is_expired } => {
                self.status = if *is_expired { Status::Expired } else { Status::Error };
                (self.error, self.reading) = (problem.clone(), self.is_asked);
            }
        }
    }
}

/// The account's email address, for having a code sent to it.
pub fn email(body: &Object) -> Result<String, String> {
    Some(text(body.get("email")))
        .filter(|email| EMAIL.is_in(email))
        .ok_or_else(|| "Enter your Bambu account's email address".to_owned())
}

/// One code a minute. `sent` is when the last one was asked for.
pub fn may_send_code(sent: Option<Time>, now: Time) -> Result<(), String> {
    if sent.is_some_and(|sent| now.since(sent) < MINUTE) {
        return Err("A code was just sent. Wait a minute before asking for another.".to_owned());
    }
    Ok(())
}

/// The address and the code from the email.
pub fn email_and_code(body: &Object) -> Result<(String, String), String> {
    let (email, code) = (text(body.get("email")), text(body.get("code")));
    if email.is_empty() || code.is_empty() {
        return Err("Enter the code from the email".to_owned());
    }
    Ok((email, code))
}

/// What Bambu answered to a code: the token to read the account with, and for how many days it's good.
pub fn token_in(reply: &Value) -> Result<(String, Option<u64>), String> {
    let token = text(reply.get("accessToken"));
    if token.is_empty() {
        let uses_an_app = reply["loginType"] == "tfa";
        return Err(if uses_an_app {
            "This account uses an authenticator app, which printshop doesn't support yet"
        } else {
            "Bambu didn't accept that code"
        }
        .to_owned());
    }
    let days = (number(reply.get("expiresIn")).unwrap_or(0.0) / 86400.0).floor();
    Ok((token, Some(days as u64).filter(|days| *days > 0)))
}

/// What's kept of signing in: only the token.
pub(crate) fn signed_in(token: &str, moment: &Moment) -> Object {
    let kept = json!({"token": token, "saved": moment.today()});
    kept.as_object().cloned().unwrap_or_default()
}
