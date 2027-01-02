//! Asks GitHub for new releases, once a day or when the owner wants to know, and asks update.sh to install one.
//!
//! GitHub is told nothing about this installation. This container can't change its own files, so it leaves a request in
//! a folder, and update.sh on the computer looks the release up by itself, installs it, and says in another folder how
//! that's going. In the Mac app, mac/Update.swift does the same as update.sh.

use crate::access::Owner;
use crate::app::App;
use crate::client::Client;
use crate::clock::{log, new_id, now};
use crate::config::Config;
use crate::routes::LARGEST_BODY;
use crate::saves::Temporary;
use crate::shared::Shared;
use crate::web::{Refuse, Reply, Request, said};
use rules::json::Object;
use rules::shop::Event;
use rules::time::Time;
use rules::updates::{ALREADY, Checked, Here, Installed, Progress, published};
use serde_json::{Value, json};
use std::fs;
use std::io::{ErrorKind, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

const RELEASES: &str = "/repos/daviscollins/printshop/releases?per_page=100";
const PATIENCE: Duration = Duration::from_secs(15);
const LARGEST_LIST: u64 = 10_000_000;
/// It goes by the clock and not one long wait, as the computer may sleep.
const LOOK_EVERY: Duration = Duration::from_secs(60);
const LOOK_FOR_ANSWER: Duration = Duration::from_millis(200);
const NO_ANSWER: &str = "The computer that runs printshop didn't answer. Update it by hand this time.";

pub struct UpdateDesk {
    shared: Arc<Shared>,
    /// The file that comes with the built page.
    version: PathBuf,
    address: String,
    folder: String,
    is_on: bool,
    is_app: bool,
    request: PathBuf,
    status: PathBuf,
    /// How long update.sh gets to take a request.
    pub patience: Duration,
    checking: Mutex<()>,
    asking: Mutex<()>,
}

/// What's in a file, or nothing if that can't be told.
fn read(path: &Path) -> Value {
    fs::read(path).ok().and_then(|file| serde_json::from_slice(&file).ok()).unwrap_or_default()
}

impl UpdateDesk {
    pub fn new(config: &Config, shared: Arc<Shared>) -> Self {
        Self {
            shared,
            version: config.built_page.join("version.json"),
            address: format!("{}{RELEASES}", config.releases_api),
            folder: config.install_dir.clone(),
            is_on: config.updates_on,
            is_app: config.mac_app,
            request: config.updates.join("ask/request"),
            status: config.updates.join("status/update.json"),
            patience: Duration::from_secs(10),
            checking: Mutex::default(),
            asking: Mutex::default(),
        }
    }

    pub fn here(&self, now: Time) -> Here {
        Here {
            installed: Installed::read(&read(&self.version)),
            progress: self.progress(now),
            folder: self.folder.clone(),
            is_on: self.is_on,
            is_app: self.is_app,
        }
    }

    fn progress(&self, now: Time) -> Option<Progress> {
        Progress::read(&read(&self.status), now)
    }

    // ── checking ──

    /// Asks once a day, if the owner wants that.
    pub fn watch(self: Arc<Self>) {
        thread::spawn(move || {
            loop {
                let is_due = self.shared.read(|shop| shop.settings.check_updates && shop.updates.is_due(now()));
                let checked = catch_unwind(AssertUnwindSafe(|| if is_due { self.check(now()) } else { Ok(()) }));
                match checked {
                    Ok(Ok(())) => {}
                    Ok(Err(problem)) => log(format!("updates: couldn't check: {problem}")),
                    Err(_) => log("updates: couldn't check"), // what went wrong was logged already
                }
                thread::sleep(LOOK_EVERY);
            }
        });
    }

    /// Asks GitHub, unless that was only just done.
    pub fn check(&self, now: Time) -> Result<(), String> {
        let _checking = self.checking.lock().unwrap_or_else(PoisonError::into_inner);
        let (just_checked, etag) = self.shared.read(|shop| (shop.updates.just_checked(now), shop.updates.etag.clone()));
        if let Some(worked) = just_checked {
            return if worked { Ok(()) } else { Err("it failed just now".to_owned()) };
        }
        let answer = self.ask(&etag);
        let (found, answer) = match answer {
            Ok(found) => (found, Ok(())),
            Err(problem) => (Checked::Failed, Err(problem)),
        };
        self.shared.change(Event::UpdatesChecked { found, at: now }).map_err(|error| Refuse::from(error).message)?;
        answer
    }

    /// What's changed since the answer with that etag.
    fn ask(&self, etag: &str) -> Result<Checked, String> {
        let mut headers = vec![("Accept", "application/vnd.github+json")];
        if !etag.is_empty() {
            headers.push(("If-None-Match", etag));
        }
        let answer = Client::new("printshop", PATIENCE).get(&self.address, &headers)?;
        if answer.status == 304 {
            return Ok(Checked::Unchanged);
        }
        if !answer.is_good() {
            return Err(format!("error {}", answer.status));
        }
        let etag = answer.tag.clone();
        let listed = serde_json::from_slice(&answer.read(LARGEST_LIST)?).ok();
        let releases = listed.as_ref().and_then(published).ok_or("not a list of releases")?;
        Ok(Checked::Found { etag, releases })
    }

    // ── installing ──

    /// Asks update.sh for the newest release, and waits until it has started on it. Returns the request's id.
    pub fn install(&self, body: &Object) -> Result<String, Refuse> {
        let _asking = match self.asking.try_lock() {
            Ok(asking) => asking,
            Err(TryLockError::Poisoned(asking)) => asking.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(Refuse::new(409, ALREADY)),
        };
        let here = self.here(now());
        let version = self.shared.read(|shop| shop.updates.to_install(body.get("version"), &here));
        let version = version.map_err(|problem| Refuse::new(409, problem))?;
        self.hand_over(&version).ok_or_else(|| Refuse::new(503, NO_ANSWER))
    }

    fn hand_over(&self, version: &str) -> Option<String> {
        let asked = new_id(8);
        let leave = || {
            let mut request = Temporary::begin(self.request.parent().unwrap_or(&self.request))?;
            write!(request.file, "{asked}\n{version}\n")?;
            request.become_file(&self.request)
        };
        leave().map_err(|error| log(format!("updates: couldn't ask: {}", said(&error)))).ok()?;
        if self.is_answered(&asked) {
            return Some(asked);
        }
        // So it isn't installed later, when nobody expects it. If it's gone, it was only just taken.
        let taken_back = fs::remove_file(&self.request);
        let is_taken = taken_back.is_err_and(|error| error.kind() == ErrorKind::NotFound);
        (is_taken && self.is_answered(&asked)).then_some(asked)
    }

    fn is_answered(&self, asked: &str) -> bool {
        let end = Instant::now() + self.patience;
        loop {
            if self.progress(now()).is_some_and(|progress| progress.id == asked) {
                return true;
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            thread::sleep(LOOK_FOR_ANSWER.min(left));
        }
    }
}

pub fn view(app: &App, _: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let here = app.updates.here(now());
    Ok(Reply::json(&app.shared.read(|shop| shop.updates.view(&here))))
}

pub fn check(app: &App, request: &mut Request, owner: &Owner) -> Result<Reply, Refuse> {
    request.json(LARGEST_BODY)?;
    let unreachable = "Couldn't reach GitHub to check. Try again in a few minutes.";
    app.updates.check(now()).map_err(|_| Refuse::new(502, unreachable))?;
    view(app, request, owner)
}

pub fn install(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_BODY)?;
    Ok(Reply::json(&json!({"id": app.updates.install(&body)?})))
}
