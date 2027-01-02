//! New releases, and what the page may do about them.

use jiff::tz::TimeZone;
use rules::shop::{Event, File, Shop};
use rules::time::{DAY, HOUR, Moment, Time};
use rules::updates::{Checked, Here, Installed, Progress, Updates, published};
use serde_json::{Value, json};

const NOW: f64 = 1_800_000_000.0;

fn release(version: &str) -> Value {
    json!({
        "tag_name": format!("v{version}"),
        "draft": false,
        "prerelease": false,
        "published_at": "2027-01-04T10:00:00Z",
        "body": "Notes",
        "html_url": format!("https://github.com/daviscollins/printshop/releases/tag/v{version}"),
    })
}

fn installed(version: &str, is_release: bool) -> Installed {
    Installed::read(&json!({"version": version, "release": is_release}))
}

struct Desk {
    shop: Shop,
    here: Here,
    now: f64,
}

impl Desk {
    fn new(releases: &[Value]) -> Self {
        let here = Here { installed: installed("1.5.0", true), is_on: true, ..Here::default() };
        let mut desk = Self { shop: Shop::default(), here, now: NOW };
        desk.check(releases);
        desk
    }

    fn tell(&mut self, event: Event) -> Result<(), String> {
        let mut moment = Moment { now: Time(self.now), zone: &TimeZone::UTC, random: &mut |bytes| bytes.fill(7) };
        self.shop.apply(event, &mut moment).map(|effects| assert_eq!(effects.save, [File::Updates].into()))
    }

    fn found(&mut self, found: Checked) {
        self.now += 60.0;
        self.tell(Event::UpdatesChecked { found, at: Time(self.now) }).unwrap();
    }

    fn check(&mut self, releases: &[Value]) {
        let releases = published(&releases.into()).unwrap();
        self.found(Checked::Found { etag: "\"one\"".to_owned(), releases });
    }

    fn see(&mut self, version: &str) -> Result<(), String> {
        self.tell(Event::ReleaseSeen { body: json!({"version": version}).as_object().unwrap().clone() })
    }

    fn updates(&self) -> &Updates {
        &self.shop.updates
    }

    fn view(&self) -> Value {
        json!(self.updates().view(&self.here))
    }

    fn state(&self) -> Value {
        json!(self.updates().state(&self.here))
    }

    fn listed(&self) -> Vec<String> {
        let view = self.view();
        view["releases"].as_array().unwrap().iter().map(|release| release["version"].as_str().unwrap().into()).collect()
    }

    fn is_due(&self) -> bool {
        self.updates().is_due(Time(self.now))
    }
}

fn said(changes: &Value) -> Value {
    let mut said =
        json!({"id": "3f9a01bc", "from": "1.5.0", "to": "1.6.0", "step": "checking", "reason": "", "at": NOW as i64});
    for (name, value) in changes.as_object().unwrap() {
        said[name] = value.clone();
    }
    said
}

// ── what counts ──

#[test]
fn a_release_and_a_build_by_hand() {
    assert_eq!(installed("1.6.0", true), Installed { version: "1.6.0".to_owned(), is_release: true });
    assert_eq!(installed("1.5.0", false), Installed { version: "1.5.0".to_owned(), is_release: false });
    let odd = [
        json!(null),
        json!([]),
        json!({"version": "newest", "release": true}),
        json!({"version": 16, "release": true}),
    ];
    for broken in odd {
        assert_eq!(Installed::read(&broken), Installed::default(), "{broken}");
    }
}

#[test]
fn every_release_since_this_one_newest_first_by_number() {
    let desk = Desk::new(&["1.9.0", "1.10.0", "1.5.0", "1.4.1", "1.5.1"].map(release));
    assert_eq!(desk.listed(), ["1.10.0", "1.9.0", "1.5.1"]);
    assert_eq!(desk.state()["newest"], "1.10.0");
}

#[test]
fn drafts_trials_and_odd_tags_dont_count() {
    let mut listed = vec![release("1.6.0"), release("1.7.0")];
    (listed[0]["draft"], listed[1]["prerelease"]) = (json!(true), json!(true));
    for tag in [json!("nightly"), json!("v2"), json!("v1.6.0-beta"), json!("1.6.0"), json!("v1.6.0\n"), json!(null)] {
        let mut odd = release("0");
        odd["tag_name"] = tag;
        listed.push(odd);
    }
    let desk = Desk::new(&listed);
    assert!(desk.listed().is_empty());
    assert_eq!(desk.view()["install"], "current");
}

#[test]
fn only_a_list_of_releases_is_one() {
    for odd in [json!({"message": "Not here"}), json!("x"), json!(["x"]), json!(null)] {
        assert_eq!(published(&odd), None, "{odd}");
    }
}

#[test]
fn a_newer_version_than_any_release_is_up_to_date() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    desk.here.installed = installed("2.0.0", true);
    assert_eq!((desk.listed().len(), &desk.state()["newest"]), (0, &json!("")));
}

#[test]
fn a_withdrawn_release_is_forgotten() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    assert_eq!(desk.state()["notice"], true);
    desk.check(&[release("1.5.0")]);
    assert_eq!((desk.listed().len(), &desk.state()["notice"]), (0, &json!(false)));
}

#[test]
fn a_big_release_says_so() {
    let view = Desk::new(&[release("2.0.0"), release("1.6.0")]).view();
    assert_eq!((&view["releases"][0]["big"], &view["releases"][1]["big"]), (&json!(true), &json!(false)));
    assert_eq!(view["install"], "big");
}

#[test]
fn not_on_a_release() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    desk.here.installed = installed("1.5.0", false);
    assert_eq!((&desk.view()["install"], &desk.view()["commands"]), (&json!("not-a-release"), &json!([])));
    assert_eq!(desk.state()["newest"], "1.6.0");
    desk.here.installed = installed("", false); // not even close to one
    assert_eq!((desk.listed().len(), &desk.state()["version"]), (0, &json!("")));
}

#[test]
fn only_links_to_the_projects_own_releases() {
    let mut listed = [release("1.6.0"), release("1.7.0")];
    (listed[0]["html_url"], listed[1]["body"]) = (json!("javascript:alert(1)"), json!(null));
    let view = Desk::new(&listed).view();
    assert_eq!((&view["releases"][0]["notes"], &view["releases"][1]["url"]), (&json!(""), &json!("")));
}

// ── installing ──

#[test]
fn what_cant_be_installed() {
    let mut desk = Desk::new(&[]);
    let refuses = |desk: &Desk, install: &str, version: Value| {
        assert_eq!(desk.view()["install"], install);
        assert!(desk.updates().to_install(Some(&version), &desk.here).is_err(), "{version}");
    };
    refuses(&desk, "current", json!("1.5.0"));
    desk.check(&[release("1.7.0"), release("1.6.0")]);
    for version in [json!("1.6.0"), json!("1.8.0"), json!("1.7.0\n"), json!(""), json!(null), json!(["1.7.0"])] {
        refuses(&desk, "yes", version);
    }
    assert_eq!(desk.updates().to_install(Some(&json!("1.7.0")), &desk.here).unwrap(), "1.7.0");
    desk.here.is_on = false;
    refuses(&desk, "off", json!("1.7.0"));
    desk.check(&[release("2.0.0")]);
    refuses(&desk, "big", json!("2.0.0"));
    desk.here.installed = installed("1.5.0", false);
    refuses(&desk, "not-a-release", json!("2.0.0"));
}

#[test]
fn progress_thats_damaged_or_missing() {
    let odd = [
        json!({"step": "dancing"}),
        json!({"id": "x"}),
        json!({"to": "new"}),
        json!({"at": "now"}),
        json!({"reason": "<b>"}),
        json!({"reason": null}),
    ];
    for fields in odd {
        assert_eq!(Progress::read(&said(&fields), Time(NOW)), None, "{fields}");
    }
    for whole in [json!(null), json!([]), json!({}), json!("x")] {
        assert_eq!(Progress::read(&whole, Time(NOW)), None, "{whole}");
    }
}

#[test]
fn progress_from_another_version_of_the_helper() {
    let newer = json!({"step": "failed", "reason": "something-new"});
    let mut with_more = said(&newer);
    with_more["extra"] = json!("field");
    assert_eq!(json!(Progress::read(&with_more, Time(NOW))), said(&newer));
    assert_eq!(Progress::read(&said(&json!({"from": ""})), Time(NOW)).unwrap().from, "");
}

#[test]
fn an_update_that_went_silent_doesnt_block_the_next() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    let said = said(&json!({"step": "preparing"}));
    desk.here.progress = Progress::read(&said, Time(NOW));
    assert_eq!(desk.view()["install"], "running");
    let refused = desk.updates().to_install(Some(&json!("1.6.0")), &desk.here).unwrap_err();
    assert!(refused.contains("already"));
    let later = Progress::read(&said, Time(NOW + 2.0 * HOUR)).unwrap();
    assert_eq!((&*later.step, &*later.reason), ("failed", "cut-off"));
    desk.here.progress = Some(later);
    assert_eq!(desk.view()["install"], "yes");
}

// ── the notice ──

#[test]
fn the_notice_goes_once_its_been_looked_at_and_comes_back_for_the_next() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    desk.see("1.6.0").unwrap();
    assert_eq!((&desk.state()["notice"], &desk.state()["newest"]), (&json!(false), &json!("1.6.0")));
    let mut restarted = Shop::default();
    restarted.put(File::Updates, Some(desk.shop.contents(File::Updates)), &mut Vec::new());
    assert_eq!(json!(restarted.updates.state(&desk.here))["notice"], false);
    desk.check(&[release("1.6.0"), release("1.6.1")]);
    assert_eq!(desk.state()["notice"], true);
    assert!(desk.see("9.9.9").is_err());
}

// ── asking GitHub ──

#[test]
fn a_failed_check_keeps_the_last_answer_and_its_date() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    let worked = desk.now;
    for _ in 0..3 {
        desk.found(Checked::Failed);
        let view = desk.view();
        assert_eq!((view["worked"].as_f64(), view["tried"].as_f64()), (Some(worked), Some(desk.now)));
        assert_eq!(desk.listed(), ["1.6.0"]);
    }
}

#[test]
fn an_unchanged_list_is_kept() {
    let mut desk = Desk::new(&[release("1.6.0")]);
    desk.see("1.6.0").unwrap();
    desk.found(Checked::Unchanged);
    assert_eq!(desk.listed(), ["1.6.0"]);
    assert_eq!((desk.view()["worked"].as_f64(), desk.updates().etag.as_str()), (Some(desk.now), "\"one\""));
}

#[test]
fn once_a_day_also_after_sleeping() {
    assert!(Updates::default().is_due(Time(NOW)));
    let mut desk = Desk::new(&[]);
    assert!(!desk.is_due());
    desk.now += DAY - 1.0;
    assert!(!desk.is_due());
    desk.now += 5.0 * DAY;
    assert!(desk.is_due());
    desk.now -= 30.0 * DAY; // the clock was wrong before
    assert!(desk.is_due());
}

#[test]
fn it_waits_longer_after_each_failure() {
    let mut desk = Desk::new(&[]);
    for hours in [1.0, 2.0, 4.0, 8.0, 16.0, 24.0, 24.0] {
        desk.found(Checked::Failed);
        desk.now += hours * HOUR - 1.0;
        assert!(!desk.is_due(), "{hours}");
        desk.now += 1.0;
        assert!(desk.is_due(), "{hours}");
    }
    desk.check(&[]);
    desk.now += HOUR;
    assert!(!desk.is_due());
}

// ── the commands ──

#[test]
fn commands_work_for_any_folder() {
    let mut desk = Desk::new(&[]);
    let mut commands = |folder: &str| {
        desk.here.folder = folder.to_owned();
        desk.view()["commands"].clone()
    };
    assert_eq!(commands("/Users/me/printshop"), json!(["cd /Users/me/printshop", "git pull", "./setup.sh"]));
    assert_eq!(commands("/Users/me/Pat's shop")[0], "cd '/Users/me/Pat'\"'\"'s shop'");
    assert_eq!(commands(""), json!(["git pull", "./setup.sh"]));
}

#[test]
fn the_mac_app_has_no_commands() {
    let mut desk = Desk::new(&[release("1.6.0"), release("1.5.0")]);
    assert_eq!(desk.view()["app"], false);
    desk.here.is_app = true;
    assert_eq!((&desk.view()["app"], &desk.view()["commands"]), (&json!(true), &json!([])));
    assert_eq!(desk.view()["install"], "yes");
}
