//! Asking GitHub and update.sh, with a stand-in for each.

mod support;

use printshop::clock::now;
use printshop::config::Config;
use printshop::shared::Shared;
use printshop::updates::UpdateDesk;
use printshop::web::{Limits, Refuse, Reply};
use rules::json::Object;
use rules::shop::Event;
use rules::time::Time;
use rules::updates::Installed;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use support::{TestFolder, start};

const RELEASE: &str = "https://github.com/daviscollins/printshop/releases/tag/";

/// What GitHub answers next, and what it was sent.
struct GitHub {
    status: u16,
    list: Value,
    asked: Vec<String>,
}

struct Desk {
    folder: TestFolder,
    shared: Arc<Shared>,
    updates: UpdateDesk,
    github: Arc<Mutex<GitHub>>,
    now: f64,
}

fn listed(version: &str) -> Value {
    json!([{"tag_name": format!("v{version}"), "body": "Notes", "html_url": format!("{RELEASE}v{version}")}])
}

impl Desk {
    fn new() -> Self {
        let folder = TestFolder::new();
        folder.write("app/dist/version.json", "{\"version\": \"1.5.0\", \"release\": true}");
        folder.write("updates/status/notes.txt", "");
        fs::create_dir(folder.path().join("updates/ask")).unwrap();
        let github = Arc::new(Mutex::new(GitHub { status: 200, list: listed("1.6.0"), asked: Vec::new() }));
        let theirs = github.clone();
        let address = start(
            Limits::default(),
            Arc::new(move |request| {
                let mut github = theirs.lock().unwrap();
                let sent = |name| request.header(name).unwrap_or_default().to_owned();
                let (agent, tag) = (sent("User-Agent"), sent("If-None-Match"));
                let all = ["Accept", "Authorization", "Cookie", "From", "Referer"].map(sent).join("|");
                github.asked.push(format!("{} as {agent}, {tag}, {all}", request.target));
                let list = github.list.to_string();
                let etag = format!("\"{}\"", list.len());
                if github.status != 200 {
                    return Err(Refuse::new(github.status, "no"));
                }
                let is_known = tag == etag;
                let reply =
                    if is_known { Reply::new("", "text/plain").with_status(304) } else { Reply::json(&github.list) };
                Ok(reply.with("ETag", etag))
            }),
        );
        let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
        let config = Config::read(|name| match name {
            "APP_DIR" => Some(path("app")),
            "DATA_DIR" => Some(path("data")),
            "UPDATES_DIR" => Some(path("updates")),
            "UPDATES" => Some("1".to_owned()),
            "INSTALL_DIR" => Some("/Users/me/printshop".to_owned()),
            "RELEASES_API" => Some(format!("http://{address}")),
            _ => None,
        });
        let config = config.unwrap();
        let shared = Arc::new(Shared::open(&config.data, drop).unwrap());
        let updates = UpdateDesk::new(&config, shared.clone());
        Self { folder, shared, updates, github, now: now().0 }
    }

    fn check(&mut self) -> Result<(), String> {
        self.now += 60.0;
        self.updates.check(Time(self.now))
    }

    fn view(&self) -> Value {
        json!(self.shared.read(|shop| shop.updates.view(&self.updates.here(now()))))
    }

    fn asked(&self) -> Vec<String> {
        self.github.lock().unwrap().asked.clone()
    }

    fn answer(&self, status: u16, list: Value) {
        let mut github = self.github.lock().unwrap();
        (github.status, github.list) = (status, list);
    }

    /// Stands in for update.sh: takes one request, and answers after a while. Returns what it was asked.
    fn helper(&self, after: Duration) -> JoinHandle<String> {
        let file = |name: &str| -> PathBuf { self.folder.path().join("updates").join(name) };
        let (request, status) = (file("ask/request"), file("status/update.json"));
        thread::spawn(move || {
            let end = Instant::now() + Duration::from_secs(5);
            while Instant::now() < end {
                if let Ok(asked) = fs::read_to_string(&request) {
                    fs::remove_file(&request).unwrap();
                    thread::sleep(after);
                    let (id, version) = asked.trim_end().split_once('\n').unwrap();
                    let at = now().0 as i64;
                    let said =
                        json!({"id": id, "from": "1.5.0", "to": version, "step": "checking", "reason": "", "at": at});
                    fs::write(status, said.to_string()).unwrap();
                    return asked;
                }
                thread::sleep(Duration::from_millis(5));
            }
            String::new()
        })
    }

    fn install(&self) -> Result<String, Refuse> {
        self.updates.install(&asked_for("1.6.0"))
    }
}

fn asked_for(version: &str) -> Object {
    json!({"version": version}).as_object().unwrap().clone()
}

#[test]
fn nothing_about_the_installation_is_sent() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    let only = "/repos/daviscollins/printshop/releases?per_page=100 as printshop, , application/vnd.github+json||||";
    assert_eq!(desk.asked(), [only]);
}

#[test]
fn an_unchanged_list_isnt_sent_again() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    desk.shared.change(Event::ReleaseSeen { body: asked_for("1.6.0") }).unwrap();
    desk.check().unwrap();
    assert!(desk.asked()[1].contains("as printshop, \""), "{:?}", desk.asked());
    let view = desk.view();
    assert_eq!((&view["releases"][0]["version"], view["worked"].as_f64()), (&json!("1.6.0"), Some(desk.now)));
}

#[test]
fn a_failed_check_keeps_the_last_answer() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    let worked = desk.now;
    for (status, list) in [(403, json!([])), (429, json!([])), (500, json!([])), (200, json!({"message": "Not here"}))]
    {
        desk.answer(status, list);
        assert!(desk.check().is_err(), "{status}");
        let view = desk.view();
        assert_eq!((view["worked"].as_f64(), view["tried"].as_f64()), (Some(worked), Some(desk.now)));
        assert_eq!(view["releases"][0]["version"], "1.6.0");
    }
}

#[test]
fn two_checks_right_after_each_other_are_one() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    desk.updates.check(Time(desk.now + 9.0)).unwrap();
    assert_eq!(desk.asked().len(), 1);
    desk.answer(500, json!([]));
    assert!(desk.check().is_err());
    assert!(desk.updates.check(Time(desk.now)).is_err(), "the same answer, not \"up to date\"");
    assert_eq!(desk.asked().len(), 2);
}

#[test]
fn asking_for_the_newest_release() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    let helper = desk.helper(Duration::ZERO);
    let id = desk.install().unwrap();
    assert_eq!(helper.join().unwrap(), format!("{id}\n1.6.0\n"));
    assert!(id.len() == 8 && desk.folder.names("updates/ask").is_empty());
    let progress = desk.updates.here(now()).progress.unwrap();
    assert_eq!((progress.id, &*progress.step, &*progress.from), (id, "checking", "1.5.0"));
    let refused = desk.install().unwrap_err();
    assert!(refused.status == 409 && refused.message.contains("already"));
}

#[test]
fn a_request_nobody_answers_is_taken_back() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    desk.updates.patience = Duration::from_millis(500);
    assert_eq!(desk.install().unwrap_err().status, 503);
    assert!(desk.folder.names("updates/ask").is_empty());
    let helper = desk.helper(Duration::from_millis(700)); // it takes it, but answers late
    assert!(desk.install().is_ok());
    helper.join().unwrap();
    fs::remove_dir(desk.folder.path().join("updates/ask")).unwrap(); // setup.sh hasn't been run since
    fs::remove_file(desk.folder.path().join("updates/status/update.json")).unwrap();
    assert_eq!(desk.install().unwrap_err().status, 503);
}

#[test]
fn two_at_once() {
    let mut desk = Desk::new();
    desk.check().unwrap();
    desk.updates.patience = Duration::from_secs(1);
    let results = thread::scope(|scope| {
        let both = [scope.spawn(|| desk.install()), scope.spawn(|| desk.install())];
        both.map(|install| install.join().unwrap().unwrap_err().status)
    });
    assert!(results.contains(&409) && results.contains(&503), "{results:?}");
}

#[test]
fn a_missing_version_file_is_no_release() {
    let desk = Desk::new();
    let version = desk.folder.path().join("app/dist/version.json");
    for broken in ["{", "[]", ""] {
        fs::write(&version, broken).unwrap();
        assert_eq!(desk.updates.here(now()).installed, Installed::default());
    }
    fs::remove_file(version).unwrap();
    assert_eq!(desk.updates.here(now()).installed, Installed::default());
}
