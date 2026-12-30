//! Reads the Bambu account: its filament library, past prints and Ideas collection. Bambu doesn't document how, and
//! apart from signing in, nothing is ever sent.

use crate::access::Owner;
use crate::app::App;
use crate::client::Client;
use crate::clock::{log, now};
use crate::config::Config;
use crate::ideas::{Collector, Source};
use crate::projects::ProjectDesk;
use crate::routes::LARGEST_BODY;
use crate::shared::{NotChanged, Shared};
use crate::web::{Refuse, Reply, Request, said};
use jiff::tz::TimeZone;
use rules::account::{self, News};
use rules::care::account::{NewPrints, tasks_in};
use rules::json::Object;
use rules::loose::objects;
use rules::shop::Event;
use rules::values::is_something;
use serde_json::{Value, json};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const READ_EVERY: Duration = Duration::from_secs(15 * 60);
const LOOK_AGAIN: Duration = Duration::from_secs(3); // for an account that was signed in to
const PATIENCE: Duration = Duration::from_secs(25);
const LARGEST_REPLY: u64 = 8_000_000;
const LONGEST_COMPLAINT: u64 = 4000;
const PAGE_SIZE: usize = 100;
const MOST_PAGES: usize = 50;

/// Why there's no answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    /// The owner has to sign in again.
    Expired,
    /// What to tell the owner.
    Failed(String),
}

impl std::fmt::Display for Problem {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str(match self {
            Self::Expired => "Your Bambu login expired. Sign in again under Settings, Bambu account.",
            Self::Failed(problem) => problem,
        })
    }
}

/// Bambu's servers, for somebody who signed in or is about to.
pub struct Bambu {
    client: Client,
    address: String,
    token: Option<String>,
}

impl Bambu {
    pub fn new(address: &str, token: Option<&str>) -> Self {
        let client = Client::new("printshop/1.0", PATIENCE);
        Self { client, address: address.to_owned(), token: token.map(|token| format!("Bearer {token}")) }
    }

    pub fn get(&self, path: &str) -> Result<Value, Problem> {
        self.ask(path, None)
    }

    fn ask(&self, path: &str, body: Option<&Value>) -> Result<Value, Problem> {
        let mut headers = vec![("Content-Type", "application/json"), ("Accept", "application/json")];
        headers.extend(self.token.as_deref().map(|token| ("Authorization", token)));
        let address = format!("{}{path}", self.address);
        let answer = match body {
            Some(body) => self.client.post(&address, &headers, body.to_string().as_bytes()),
            None => self.client.get(&address, &headers),
        };
        let unreachable = |why| Problem::Failed(format!("Couldn't reach Bambu's servers ({why})"));
        let answer = answer.map_err(unreachable)?;
        if !answer.is_good() {
            let status = answer.status;
            let complaint = answer.read(LONGEST_COMPLAINT).unwrap_or_default();
            return Err(explain(status, &String::from_utf8_lossy(&complaint), self.token.is_some()));
        }
        let reply = answer.read(LARGEST_REPLY).map_err(unreachable)?;
        if reply.trim_ascii().is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_slice(&reply).map_err(|_| odd())
    }

    /// Everything in the filament library.
    fn spools(&self) -> Result<Vec<Object>, Problem> {
        let mut spools: Vec<Object> = Vec::new();
        for _ in 0..MOST_PAGES {
            let path = format!("/v1/design-user-service/my/filament/v2?offset={}&limit={PAGE_SIZE}", spools.len());
            let reply = self.get(&path)?;
            let page = reply.as_object().filter(|reply| reply.contains_key("hits") || reply.contains_key("total"));
            let page = page.ok_or_else(odd)?;
            if page.get("hits").is_some_and(|hits| !hits.is_array() && !hits.is_null()) {
                return Err(odd());
            }
            let before = spools.len();
            spools.extend(objects(page.get("hits")).cloned());
            let total = page.get("total").and_then(Value::as_u64);
            if spools.len() == before || total.is_none_or(|total| spools.len() as u64 >= total) {
                break;
            }
        }
        Ok(spools)
    }
}

impl Source for &Bambu {
    fn ask(&self, path: &str) -> Result<Value, Problem> {
        self.get(path)
    }
}

fn odd() -> Problem {
    Problem::Failed("Bambu's reply wasn't in the expected format".to_owned())
}

/// Turns a complaint into one that says what to do.
fn explain(status: u16, complaint: &str, is_signed_in: bool) -> Problem {
    if status == 401 && is_signed_in {
        return Problem::Expired;
    }
    if matches!(status, 403 | 429) && complaint.to_lowercase().contains("cloudflare") {
        let problem = "Bambu's servers turned the request away for now. It retries by itself.";
        return Problem::Failed(problem.to_owned());
    }
    let details: Value = serde_json::from_str(complaint).unwrap_or_default();
    let message = ["message", "error"].into_iter().map(|name| &details[name]).find(|said| is_something(Some(said)));
    let message = message.map(|said| format!(": {}", rules::loose::id(said))).unwrap_or_default();
    Problem::Failed(format!("Bambu answered with an error ({status}{message})"))
}

/// Reads the account every 15 minutes, when somebody signs in, and when it's `asked` for.
pub fn start(app: &App, asked: Receiver<()>) {
    let mut reader = Reader {
        shared: app.shared.clone(),
        projects: app.projects.clone(),
        config: app.config.clone(),
        has_told_spools: false,
        has_told_prints: false,
    };
    thread::spawn(move || {
        let (mut read_as, mut due) = (None, Instant::now());
        loop {
            let (token, is_asked) = reader.shared.read(|shop| {
                let token = shop.account.as_ref().and_then(|account| account.get("token")?.as_str().map(str::to_owned));
                (token, shop.cloud.is_asked)
            });
            match token {
                None => reader.tell(News::SignedOut),
                Some(token) if is_asked || read_as.as_ref() != Some(&token) || Instant::now() >= due => {
                    reader.read(&token);
                    (read_as, due) = (Some(token), Instant::now() + READ_EVERY);
                }
                Some(_) => {}
            }
            let _ = asked.recv_timeout(LOOK_AGAIN);
        }
    });
}

struct Reader {
    shared: Arc<Shared>,
    projects: Arc<ProjectDesk>,
    config: Config,
    // What Bambu calls things is logged once
    has_told_spools: bool,
    has_told_prints: bool,
}

impl Reader {
    fn tell(&self, news: News) {
        if let Err(problem) = self.change(news) {
            log(format!("cloud: {problem}"));
        }
    }

    fn change(&self, news: News) -> Result<(), Problem> {
        self.shared.change(Event::Account(news)).map(drop).map_err(|error| {
            let why = match error {
                NotChanged::Refused(why) => why,
                NotChanged::NotSaved(error) => said(&error),
            };
            Problem::Failed(format!("Couldn't read Bambu's library ({why})"))
        })
    }

    fn read(&mut self, token: &str) {
        self.tell(News::Asking);
        let bambu = Bambu::new(&self.config.bambu_api, Some(token));
        // A change in what Bambu sends must not end it for good
        let result = catch_unwind(AssertUnwindSafe(|| self.read_all(&bambu)));
        let confused = |_| Err(Problem::Failed("Couldn't read Bambu's library".to_owned()));
        if let Err(problem) = result.unwrap_or_else(confused) {
            self.tell(News::Failed { problem: problem.to_string(), is_expired: problem == Problem::Expired });
        }
    }

    fn read_all(&mut self, bambu: &Bambu) -> Result<(), Problem> {
        let spools = bambu.spools()?;
        self.tell_fields_of_spools(&spools);
        self.change(News::Spools(spools))?;
        // The spools matter more than what follows
        let prints = self.read_prints(bambu);
        self.extra("history", prints)?;
        self.tell(News::PrintsRead);
        let (from, shared, projects) = (bambu, &*self.shared, &*self.projects);
        let ideas = Collector { from, shared, projects, data: &self.config.data }.collect();
        self.extra("ideas", ideas)
    }

    fn extra(&self, name: &str, result: Result<(), Problem>) -> Result<(), Problem> {
        match result {
            Err(Problem::Failed(problem)) => log(format!("{name}: {problem}")),
            Err(Problem::Expired) => return Err(Problem::Expired),
            Ok(()) => {}
        }
        Ok(())
    }

    fn read_prints(&mut self, bambu: &Bambu) -> Result<(), Problem> {
        let mut new = NewPrints::default();
        loop {
            let reply = bambu.get(&new.path())?;
            self.tell_fields_of_prints(&reply);
            if !self.shared.read(|shop| new.take(&reply, &shop.history, &TimeZone::system())) {
                break;
            }
        }
        if new.found.is_empty() { Ok(()) } else { self.change(News::Prints(new.found)) }
    }

    /// What Bambu calls the fields of a spool that's in a printer, never what's in them, to see if one is the printer.
    fn tell_fields_of_spools(&mut self, spools: &[Object]) {
        let has_several = || self.shared.read(|shop| shop.printers.all().len() > 1);
        if self.has_told_spools || !has_several() {
            return;
        }
        if let Some(entry) = spools.iter().find(|entry| is_something(entry.get("inPrinter"))) {
            self.has_told_spools = true;
            log(format!("cloud: a spool in a printer has {}", names(entry)));
        }
    }

    /// The same of a print's filaments, so `split_of` can be checked.
    fn tell_fields_of_prints(&mut self, reply: &Value) {
        if self.has_told_prints {
            return;
        }
        if let Some((_, task)) = tasks_in(reply).first() {
            self.has_told_prints = true;
            let fields = objects(task.get("amsDetailMapping")).next().map_or("no details".to_owned(), names);
            log(format!("history: a print's filaments have {fields}"));
        }
    }
}

fn names(object: &Object) -> String {
    let mut names: Vec<&str> = object.keys().map(String::as_str).collect();
    names.sort_unstable();
    names.join(", ")
}

fn refuse(problem: impl ToString) -> Refuse {
    Refuse::new(400, problem.to_string())
}

/// Has Bambu email a code for signing in.
pub fn send_code(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let email = account::email(&request.json(LARGEST_BODY)?).map_err(refuse)?;
    {
        let mut sent = app.code_sent.lock().unwrap_or_else(PoisonError::into_inner);
        account::may_send_code(*sent, now()).map_err(refuse)?;
        *sent = Some(now());
    }
    let body = json!({"email": email, "type": "codeLogin"});
    let bambu = Bambu::new(&app.config.bambu_api, None);
    bambu.ask("/v1/user-service/user/sendemail/code", Some(&body)).map_err(refuse)?;
    Ok(Reply::json(&json!({"ok": true})))
}

/// Signs in with the code from the email. Only the token is kept.
pub fn sign_in(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let (email, code) = account::email_and_code(&request.json(LARGEST_BODY)?).map_err(refuse)?;
    let body = json!({"account": email, "code": code});
    let address = &app.config.bambu_api;
    let reply = Bambu::new(address, None).ask("/v1/user-service/user/login", Some(&body)).map_err(refuse)?;
    let (token, days) = account::token_in(&reply).map_err(refuse)?;
    app.shared.change(Event::AccountSignedIn { token: token.clone() })?;
    // If this fails, they're signed in all the same, and it's tried again later
    let count = Bambu::new(address, Some(&token)).spools().ok().map(|spools| spools.len());
    Ok(Reply::json(&json!({"spools": count, "days": days})))
}
