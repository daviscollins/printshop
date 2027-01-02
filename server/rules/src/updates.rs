//! Which version this is, and whether there's a newer release on GitHub. See specs/012-in-app-updates/.
//!
//! Nothing is installed from here: update.sh, on the computer itself, does that when it's asked to, and says how it's
//! going.

use crate::json::Object;
use crate::pattern::{Look, group};
use crate::record::Field;
use crate::time::{DAY, HOUR, Time};
use crate::values::{cut, is_something, is_true};
use serde::Serialize;
use serde_json::{Value, json};
use std::cmp::Reverse;

const RELEASE_PAGE: &str = "https://github.com/daviscollins/printshop/releases/";
const LONGEST_NOTES: usize = 50_000;
/// Within so many seconds, two checks are one.
const AT_ONCE: f64 = 10.0;
const RUNNING: [&str; 6] = ["checking", "downloading", "preparing", "switching", "starting", "going-back"];
const ENDED: [&str; 5] = ["installed", "refused", "failed", "put-back", "stuck"];
/// update.sh gives up on every step long before that.
const LONGEST_STEP: f64 = HOUR;

crate::patterns! {
    VERSION = r"\A(\d{1,6})\.(\d{1,6})\.(\d{1,6})\z";
    UPDATE_ID = r"\A[0-9a-f]{8}\z";
    REASON = r"\A[a-z-]{0,40}\z";
    /// What a command line doesn't take as it is.
    TO_QUOTE = r"[^A-Za-z0-9_@%+=:,./-]";
}

/// "1.10.0" as [1, 10, 0], or None if it isn't a version.
pub fn number(version: &str) -> Option<[u32; 3]> {
    let found = VERSION.first_in(version).filter(|_| version.is_ascii())?;
    let part = |at| group(&found, at).parse().ok();
    Some([part(1)?, part(2)?, part(3)?])
}

/// Its first number went up, so it needs something from the owner.
pub fn is_big(version: &str, installed: &str) -> bool {
    number(version).map(|number| number[0]) > number(installed).map(|number| number[0])
}

crate::record! {
    pub struct Release {
        pub version: String = "version" or String::new(),
        /// 2027-01-04, or "".
        pub date: String = "date" or String::new(),
        pub notes: String = "notes" or String::new(),
        pub url: String = "url" or String::new(),
    }
}

/// The releases that count in GitHub's list, newest first, or None if it isn't a list of releases.
pub fn published(listed: &Value) -> Option<Vec<Release>> {
    let mut found: Vec<Release> = Vec::new();
    for entry in listed.as_array()? {
        let entry = entry.as_object()?;
        let version = entry.get("tag_name").and_then(Value::as_str).and_then(|tag| tag.strip_prefix('v'));
        let Some(version) = version.filter(|version| number(version).is_some()) else { continue };
        if is_something(entry.get("draft")) || is_something(entry.get("prerelease")) {
            continue;
        }
        let url = entry.get("html_url").and_then(Value::as_str).filter(|link| link.starts_with(RELEASE_PAGE));
        let notes = entry.get("body").and_then(Value::as_str).unwrap_or_default().replace("\r\n", "\n");
        let release = Release::field(&json!({
            "version": version,
            "date": cut(entry.get("published_at"), 10),
            "notes": crate::values::start_of(&notes, LONGEST_NOTES),
            "url": url.unwrap_or_default(),
        }));
        match found.iter_mut().find(|known| known.version == version) {
            Some(known) => *known = release,
            None => found.push(release),
        }
    }
    found.sort_by_key(|release| Reverse(number(&release.version)));
    Some(found)
}

impl Release {
    fn field(fields: &Value) -> Self {
        <Self as Field>::read(fields).expect("it's an object")
    }
}

/// What's in version.json, which comes with the built page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed {
    /// Or "" if it can't be told.
    pub version: String,
    /// Whether it's exactly that release, and not something made after it.
    pub is_release: bool,
}

impl Installed {
    pub fn read(file: &Value) -> Self {
        match file["version"].as_str().filter(|version| number(version).is_some()) {
            Some(version) => Self { version: version.to_owned(), is_release: is_true(file.get("release")) },
            None => Self::default(),
        }
    }
}

/// What update.sh last said about an update.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub id: String,
    pub to: String,
    pub step: String,
    /// Why it ended badly, or "".
    pub reason: String,
    pub at: i64,
    /// The version it began with, or "".
    pub from: String,
}

impl Progress {
    /// None if it makes no sense. It may be from an older or a newer update.sh than this server.
    pub fn read(said: &Value, now: Time) -> Option<Self> {
        let field = |name: &str| said.get(name).and_then(Value::as_str);
        let version = |name: &str| field(name).filter(|version| number(version).is_some());
        let mut progress = Self {
            id: field("id").filter(|id| UPDATE_ID.is_in(id))?.to_owned(),
            to: version("to")?.to_owned(),
            step: field("step").filter(|step| RUNNING.contains(step) || ENDED.contains(step))?.to_owned(),
            reason: field("reason").filter(|reason| REASON.is_in(reason))?.to_owned(),
            at: said.get("at")?.as_i64()?,
            from: said.get("from").map(|_| version("from").unwrap_or_default())?.to_owned(),
        };
        if progress.is_running() && now.0 - progress.at as f64 > LONGEST_STEP {
            (progress.step, progress.reason) = ("failed".to_owned(), "cut-off".to_owned());
        }
        Some(progress)
    }

    fn is_running(&self) -> bool {
        RUNNING.contains(&&*self.step)
    }
}

/// What only the program knows about updating here.
#[derive(Clone, Debug, Default)]
pub struct Here {
    pub installed: Installed,
    pub progress: Option<Progress>,
    /// The folder printshop is installed in, or "".
    pub folder: String,
    /// Whether update.sh installs what the page asks for.
    pub is_on: bool,
    /// Whether it's the Mac app, which is replaced by hand and not with commands.
    pub is_app: bool,
}

crate::record! {
    /// What's known of the releases, in updates.json.
    pub struct Updates {
        /// When GitHub was last asked.
        pub tried: Time = "tried" or Time(0.0),
        /// When it last answered.
        pub worked: Time = "worked" or Time(0.0),
        /// How often it hasn't since.
        pub failures: i64 = "failures" or 0,
        /// Which version of the list GitHub sent.
        pub etag: String = "etag" or String::new(),
        pub releases: Vec<Release> = "releases" or Vec::new(),
        /// The newest release that the owner has looked at.
        pub seen: String = "seen" or String::new(),
    }
}

/// Takes over the file. It's always written with every field, in this order.
pub(crate) fn read(file: Object, wrong: &mut Vec<String>) -> Updates {
    let nothing = json!({"tried": 0, "worked": 0, "failures": 0, "etag": "", "releases": [], "seen": ""});
    let mut whole = nothing.as_object().cloned().unwrap_or_default();
    whole.extend(file);
    Updates::read(whole, "", wrong)
}

/// What came of asking GitHub.
#[derive(Clone, Debug, PartialEq)]
pub enum Checked {
    Failed,
    /// It's the list that's known already.
    Unchanged,
    Found {
        etag: String,
        releases: Vec<Release>,
    },
}

/// Whether the newest release can be installed from the page, or why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Install {
    Yes,
    Off,
    Big,
    NotARelease,
    Current,
    Running,
}

/// The part of /api/state about updates.
#[derive(Debug, Serialize)]
pub struct Update {
    version: String,
    release: bool,
    /// The newest release, or "" if there's nothing newer.
    newest: String,
    /// The owner hasn't looked at the newest one yet.
    notice: bool,
    progress: Option<Progress>,
}

/// What /api/updates answers.
#[derive(Debug, Serialize)]
pub struct View {
    tried: Time,
    worked: Time,
    /// Everything after the installed version, newest first.
    releases: Vec<Object>,
    install: Install,
    app: bool,
    /// What to run to update by hand. Nothing for the Mac app.
    commands: Vec<String>,
}

impl Updates {
    /// Whether it's time to ask GitHub: once a day, and sooner after a failure.
    pub fn is_due(&self, now: Time) -> bool {
        let after_failure = |failures: i64| (HOUR * f64::from(1 << (failures - 1).clamp(0, 10))).min(DAY);
        let wait = if self.failures > 0 { after_failure(self.failures) } else { DAY };
        let since = now.0 - self.tried.0;
        since < 0.0 || since >= wait
    }

    /// Whether GitHub was asked only just now, and then whether it answered.
    pub fn just_checked(&self, now: Time) -> Option<bool> {
        (0.0..AT_ONCE).contains(&(now.0 - self.tried.0)).then_some(self.failures == 0)
    }

    pub(crate) fn note(&mut self, checked: Checked, at: Time) {
        self.tried = at;
        if checked == Checked::Failed {
            self.failures += 1;
            return;
        }
        (self.worked, self.failures) = (at, 0);
        if let Checked::Found { etag, releases } = checked {
            (self.etag, self.releases) = (etag, releases);
        }
    }

    /// The owner has looked at this release, so the notice can go.
    pub(crate) fn see(&mut self, version: Option<&Value>) -> Result<(), String> {
        let known = self.releases.iter().find(|release| version == Some(&Value::from(&*release.version)));
        self.seen = known.ok_or("There's no such release")?.version.clone();
        Ok(())
    }

    fn newer(&self, installed: &Installed) -> Vec<&Release> {
        let Some(installed) = number(&installed.version) else { return Vec::new() };
        self.releases.iter().filter(|release| number(&release.version) > Some(installed)).collect()
    }

    fn install(&self, here: &Here) -> Install {
        let newer = self.newer(&here.installed);
        if here.progress.as_ref().is_some_and(Progress::is_running) {
            return Install::Running;
        }
        if !here.installed.is_release {
            return Install::NotARelease;
        }
        match newer.first() {
            None => Install::Current,
            Some(newest) if is_big(&newest.version, &here.installed.version) => Install::Big,
            Some(_) if here.is_on => Install::Yes,
            Some(_) => Install::Off,
        }
    }

    /// The release to install, if it's this one that the page asks for.
    pub fn to_install(&self, asked: Option<&Value>, here: &Here) -> Result<String, String> {
        match self.install(here) {
            Install::Yes => {}
            Install::Running => return Err(ALREADY.to_owned()),
            _ => return Err("This can't be installed from the page".to_owned()),
        }
        let newest = self.newer(&here.installed)[0];
        if asked != Some(&Value::from(&*newest.version)) {
            return Err("There's a newer release by now. Close this and open it again.".to_owned());
        }
        Ok(newest.version.clone())
    }

    /// The part of /api/state that only the owner gets.
    pub fn state(&self, here: &Here) -> Update {
        let newest = self.newer(&here.installed).first().map(|release| release.version.clone()).unwrap_or_default();
        Update {
            version: here.installed.version.clone(),
            release: here.installed.is_release,
            notice: !newest.is_empty() && newest != self.seen,
            newest,
            progress: here.progress.clone(),
        }
    }

    pub fn view(&self, here: &Here) -> View {
        let with_size = |release: &&Release| {
            let mut shown = release.write_all();
            shown.insert("big".to_owned(), is_big(&release.version, &here.installed.version).into());
            shown
        };
        let go = (!here.folder.is_empty()).then(|| format!("cd {}", quoted(&here.folder)));
        let update = ["git pull", "./setup.sh"].map(str::to_owned);
        View {
            tried: self.tried,
            worked: self.worked,
            releases: self.newer(&here.installed).iter().map(with_size).collect(),
            install: self.install(here),
            app: here.is_app,
            commands: if here.installed.is_release && !here.is_app {
                go.into_iter().chain(update).collect()
            } else {
                Vec::new()
            },
        }
    }
}

pub const ALREADY: &str = "An update is already being installed";

/// A folder's name the way a command line needs it.
fn quoted(folder: &str) -> String {
    if TO_QUOTE.is_in(folder) { format!("'{}'", folder.replace('\'', "'\"'\"'")) } else { folder.to_owned() }
}
