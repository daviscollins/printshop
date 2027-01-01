//! The "3D Prints" folder: what's read from it, and what's changed in it.

mod support;

use printshop::config::Config;
use printshop::folder::{ProjectFolder, put_in};
use printshop::projects::ProjectDesk;
use printshop::shared::Shared;
use printshop::web::Refuse;
use rules::json::Object;
use rules::shop::Next;
use rules::time::Time;
use rules::view::projects::{GuestFiles, for_guests};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Barrier};
use std::thread;
use support::{TestFolder, make_3mf, png, write_old};

const ROLLER: &str = "Roller/roller_v1.3mf";
const FLAT: &str = "Roller/roller_flat_side.3mf";

struct Desk {
    folder: TestFolder,
    shared: Arc<Shared>,
    projects: ProjectDesk,
    next: Receiver<Next>,
}

fn open(folder: &TestFolder) -> (Arc<Shared>, ProjectDesk, Receiver<Next>) {
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
    let config = Config::read(|name| match name {
        "DATA_DIR" => Some(path("data")),
        "PRINTS_DIR" => Some(path("prints")),
        "PRINTS_ON" => Some("1".to_owned()),
        _ => None,
    });
    let config = config.unwrap();
    let (tell, next) = channel();
    let shared = Arc::new(Shared::open(&config.data, move |what| drop(tell.send(what))).unwrap());
    let projects = ProjectDesk::new(&config, shared.clone());
    projects.look();
    (shared, projects, next)
}

fn body(value: &Value) -> Object {
    value.as_object().unwrap().clone()
}

fn names(files: &Value) -> Vec<String> {
    files.as_array().unwrap().iter().map(|file| file["name"].as_str().unwrap().to_owned()).collect()
}

impl Desk {
    fn new() -> Self {
        let folder = TestFolder::new();
        let root = folder.path().join("prints");
        write_old(&root.join(ROLLER), make_3mf("a", &[]), 200);
        write_old(&root.join(FLAT), make_3mf("b", &[]), 100);
        write_old(&root.join("Hidden/thing.stl"), "solid", 0);
        write_old(&root.join("Hidden/project.json"), r#"{"secret": true}"#, 0);
        write_old(&root.join("loose.stl"), "solid loose", 0);
        let (shared, projects, next) = open(&folder);
        Self { folder, shared, projects, next }
    }

    /// As after a restart.
    fn reopen(&mut self) {
        (self.shared, self.projects, self.next) = open(&self.folder);
    }

    /// Restarts with this as the print log.
    fn with_prints(&mut self, prints: &Value) {
        self.folder.write("data/prints.json", prints.to_string());
        self.reopen();
    }

    fn path(&self, path: &str) -> PathBuf {
        self.folder.path().join("prints").join(path)
    }

    fn write(&self, path: &str, contents: impl AsRef<[u8]>, age: i64) {
        write_old(&self.path(path), contents, age);
    }

    fn add(&self, paths: &[&str], age: i64) {
        paths.iter().for_each(|path| self.write(path, path, age));
        self.projects.look();
    }

    fn all(&self) -> Value {
        json!(self.shared.read(|shop| shop.view_projects(&[])).unwrap())
    }

    fn view(&self, project: &str) -> Value {
        let all = self.all();
        all["projects"].as_array().unwrap().iter().find(|view| view["id"] == project).cloned().unwrap()
    }

    fn files(&self, project: &str) -> BTreeMap<String, Value> {
        let view = self.view(project);
        let pieces = view["pieces"].as_array().unwrap().iter();
        let files = pieces.flat_map(|piece| piece["files"].as_array().unwrap());
        files.map(|file| (file["path"].as_str().unwrap().to_owned(), file.clone())).collect()
    }

    /// Each piece with the names of its files, the newest first.
    fn pieces(&self, project: &str) -> BTreeMap<String, Vec<String>> {
        let view = self.view(project);
        let pieces = view["pieces"].as_array().unwrap().iter();
        pieces.map(|piece| (piece["name"].as_str().unwrap().to_owned(), names(&piece["files"]))).collect()
    }

    fn marked(&self) -> Vec<String> {
        let files = self.files("Roller").into_values().filter(|file| file["current"] == true);
        files.map(|file| file["name"].as_str().unwrap().to_owned()).collect()
    }

    fn notes(&self, project: &str) -> Value {
        serde_json::from_str(&self.folder.read(&format!("prints/{project}/project.json"))).unwrap()
    }

    fn has_notes(&self) -> bool {
        self.path("Roller/project.json").exists()
    }

    fn piece(&self, change: Value) -> Result<(), Refuse> {
        self.projects.set_piece(&body(&change))
    }

    fn file(&self, change: Value) {
        self.projects.edit_file(&body(&change)).unwrap();
    }

    fn copies(&self) -> BTreeSet<String> {
        self.folder.names("data/saves").into_iter().collect()
    }

    fn history(&self) -> Value {
        serde_json::from_str(&self.folder.read("data/saves.json")).unwrap()
    }
}

fn pieces<const N: usize>(expected: [(&str, &[&str]); N]) -> BTreeMap<String, Vec<String>> {
    let owned = |files: &[&str]| files.iter().map(|file| (*file).to_owned()).collect();
    expected.into_iter().map(|(piece, files)| (piece.to_owned(), owned(files))).collect()
}

// ── the one to print ──

#[test]
fn without_a_mark_the_newest_file_that_worked_stands_for_its_piece() {
    let desk = Desk::new();
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    assert_eq!(desk.view("Roller")["pieces"][0]["front"], FLAT);
    desk.file(json!({"path": FLAT, "result": "failed"}));
    assert_eq!(desk.view("Roller")["pieces"][0]["front"], ROLLER);
    assert_eq!(desk.pieces("Roller"), pieces([("roller v1", &["roller_flat_side.3mf", "roller_v1.3mf"])]));
    assert!(desk.marked().is_empty(), "only the owner marks one");
}

#[test]
fn marking_the_one_to_print() {
    let desk = Desk::new();
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    desk.file(json!({"path": FLAT, "current": true}));
    desk.file(json!({"path": ROLLER, "current": true}));
    assert_eq!(desk.marked(), ["roller_v1.3mf"]);
    desk.add(&["Roller/roller_v3.3mf"], 1);
    desk.piece(json!({"path": "Roller/roller_v3.3mf", "join": ROLLER})).unwrap();
    desk.file(json!({"path": ROLLER, "result": "failed"}));
    let piece = desk.view("Roller")["pieces"][0].clone();
    assert_eq!(piece["front"], ROLLER);
    assert_eq!(names(&piece["files"]), ["roller_v1.3mf", "roller_v3.3mf", "roller_flat_side.3mf"]);
    desk.file(json!({"path": ROLLER, "current": false}));
    assert!(desk.marked().is_empty());
}

#[test]
fn marks_in_other_pieces_stay() {
    let desk = Desk::new();
    desk.add(&["Roller/roller_v2.3mf", "Roller/roller_flat_side_v2.3mf"], 50);
    desk.file(json!({"path": ROLLER, "current": true}));
    desk.file(json!({"path": FLAT, "current": true}));
    assert_eq!(desk.marked(), ["roller_flat_side.3mf", "roller_v1.3mf"]);
}

/// Written by hand, or left from two pieces that got the same name: the newer file has it.
#[test]
fn two_marks_in_one_piece() {
    let desk = Desk::new();
    let mut both = json!({"files": {
        "roller_v1.3mf": {"current": true, "part": "a"}, "roller_flat_side.3mf": {"current": true, "part": "b"},
    }});
    desk.write("Roller/project.json", both.to_string(), 0);
    desk.projects.look();
    assert!(desk.marked().is_empty(), "the only file of a piece needs none");
    desk.piece(json!({"path": ROLLER, "name": "b"})).unwrap();
    assert_eq!(desk.marked(), ["roller_flat_side.3mf"]);
    assert_eq!(desk.notes("Roller")["files"]["roller_v1.3mf"], json!({"part": "b"}));
    both["files"]["roller_v1.3mf"]["part"] = "b".into();
    desk.write("Roller/project.json", both.to_string(), -5);
    desk.projects.look();
    assert_eq!(desk.marked(), ["roller_flat_side.3mf"]);
    desk.file(json!({"path": FLAT, "current": false}));
    assert!(desk.marked().is_empty());
}

#[test]
fn a_marked_file_takes_its_mark_to_a_piece_without_one() {
    let desk = Desk::new();
    desk.add(&["Roller/roller_v2.3mf"], 50);
    desk.file(json!({"path": ROLLER, "current": true}));
    desk.piece(json!({"path": ROLLER, "join": FLAT})).unwrap();
    assert_eq!(desk.marked(), ["roller_v1.3mf"]);
}

#[test]
fn the_piece_that_changed_last_is_first_whatever_is_marked() {
    let desk = Desk::new();
    desk.add(&["Roller/roller_v2.3mf"], 10);
    desk.file(json!({"path": ROLLER, "current": true}));
    assert_eq!(names(&desk.view("Roller")["pieces"]), ["roller", "roller flat side"]);
}

#[test]
fn differences_name_the_file_they_are_with() {
    let desk = Desk::new();
    assert!(desk.files("Roller").values().all(|file| file["changes"].is_null()));
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    // The one before it by date, wherever it's listed
    desk.file(json!({"path": ROLLER, "current": true}));
    let files = desk.files("Roller");
    let changes = json!({"than": files[ROLLER]["label"], "list": [["Model data", "", "changed"]]});
    assert_eq!((&files[FLAT]["changes"], &files[ROLLER]["changes"]), (&changes, &Value::Null));
}

// ── pieces ──

#[test]
fn looking_writes_nothing() {
    let desk = Desk::new();
    let expected = pieces([("roller flat side", &["roller_flat_side.3mf"]), ("roller v1", &["roller_v1.3mf"])]);
    assert_eq!(desk.pieces("Roller"), expected);
    assert!(!desk.has_notes());
}

#[test]
fn together_and_apart_again() {
    let desk = Desk::new();
    let contents = || [ROLLER, FLAT].map(|path| fs::read(desk.path(path)).unwrap());
    let before = contents();
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    assert_eq!(desk.pieces("Roller"), pieces([("roller v1", &["roller_flat_side.3mf", "roller_v1.3mf"])]));
    desk.piece(json!({"path": FLAT, "alone": true})).unwrap();
    let expected = pieces([("roller flat side", &["roller_flat_side.3mf"]), ("roller v1", &["roller_v1.3mf"])]);
    assert_eq!(desk.pieces("Roller"), expected);
    assert_eq!(contents(), before);
}

#[test]
fn one_of_its_own_though_its_name_says_otherwise() {
    let desk = Desk::new();
    desk.add(&["Roller/roller_v2.3mf"], 50);
    assert_eq!(desk.pieces("Roller")["roller"], ["roller_v2.3mf", "roller_v1.3mf"]);
    desk.piece(json!({"path": "Roller/roller_v2.3mf", "alone": true})).unwrap();
    assert_eq!(desk.pieces("Roller")["roller v2"], ["roller_v2.3mf"]);
    assert_eq!(desk.pieces("Roller")["roller"], ["roller_v1.3mf"]);
}

#[test]
fn taking_out_the_file_that_ties_the_others_together() {
    let desk = Desk::new();
    desk.add(&["Cap/cap.3mf", "Cap/cap_slow.3mf", "Cap/cap_redesign.3mf"], 50);
    assert_eq!(desk.pieces("Cap").len(), 1);
    desk.piece(json!({"path": "Cap/cap.3mf", "alone": true})).unwrap();
    assert_eq!(desk.pieces("Cap")["cap 2"], ["cap.3mf"], "its name was taken by the piece it left");
    assert_eq!(desk.pieces("Cap")["cap"].len(), 2);
}

#[test]
fn a_choice_holds_as_files_come_and_go() {
    let desk = Desk::new();
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    desk.add(&["Roller/roller_v3.3mf", "Roller/roller.3mf"], 10);
    assert_eq!(desk.pieces("Roller")["roller v1"].len(), 4);
    fs::remove_file(desk.path(ROLLER)).unwrap();
    fs::rename(desk.path(FLAT), desk.path("Roller/other.3mf")).unwrap();
    desk.projects.look();
    assert!(desk.pieces("Roller")["roller v1"].contains(&"other.3mf".to_owned()));
}

#[test]
fn renaming_a_piece() {
    let desk = Desk::new();
    desk.piece(json!({"path": FLAT, "name": "  Lid   one "})).unwrap();
    assert!(desk.pieces("Roller").contains_key("Lid one"));
    // The name of another: they become one
    desk.piece(json!({"path": ROLLER, "name": "lid ONE"})).unwrap();
    assert_eq!(desk.pieces("Roller")["lid ONE"].len(), 2);
    desk.piece(json!({"path": ROLLER, "name": "x".repeat(200)})).unwrap();
    assert_eq!(desk.pieces("Roller").into_keys().collect::<Vec<_>>(), ["x".repeat(80)]);
}

#[test]
fn a_piece_keeps_its_own_mark() {
    let desk = Desk::new();
    let notes = json!({"files": {
        "roller_v1.3mf": {"current": true}, "roller_flat_side.3mf": {"current": true, "odd": 1},
    }, "mine": 2});
    desk.write("Roller/project.json", notes.to_string(), 0);
    desk.projects.look();
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    let expected = json!({"files": {
        "roller_v1.3mf": {"current": true, "part": "roller v1"},
        "roller_flat_side.3mf": {"odd": 1, "part": "roller v1"},
    }, "mine": 2});
    assert_eq!(desk.notes("Roller"), expected);
    desk.piece(json!({"path": ROLLER, "alone": true})).unwrap();
    assert!(desk.notes("Roller")["files"]["roller_v1.3mf"].get("current").is_none());
}

#[test]
fn what_a_piece_refuses() {
    let desk = Desk::new();
    desk.write("Roller/photo.jpg", "x", 0);
    desk.projects.look();
    for change in [
        json!({"path": FLAT}),
        json!({"path": FLAT, "alone": true, "name": "x"}),
        json!({"path": FLAT, "name": "  "}),
        json!({"path": FLAT, "join": "Hidden/thing.stl"}),
        json!({"path": FLAT, "join": "Roller/gone.3mf"}),
        json!({"path": "Roller/gone.3mf", "alone": true}),
        json!({"path": "Roller/photo.jpg", "alone": true}),
        json!({"path": "loose.stl", "alone": true}),
    ] {
        assert!(desk.piece(change.clone()).is_err(), "{change}");
    }
    desk.piece(json!({"path": FLAT, "alone": true})).unwrap(); // it already is
    desk.piece(json!({"path": FLAT, "join": FLAT})).unwrap();
    assert!(!desk.has_notes());
    desk.write("Roller/project.json", "{ typo", 0);
    assert!(desk.piece(json!({"path": FLAT, "join": ROLLER})).is_err());
    assert_eq!(desk.folder.read("prints/Roller/project.json"), "{ typo");
}

#[test]
fn a_piece_stays_behind_when_its_file_moves_to_another_project() {
    let desk = Desk::new();
    desk.add(&["Cap/cap.3mf"], 50);
    desk.file(json!({"path": FLAT, "note": "Good", "current": true}));
    desk.piece(json!({"path": FLAT, "join": ROLLER})).unwrap();
    desk.projects.move_file(&body(&json!({"path": FLAT, "project": "Cap"}))).unwrap();
    assert_eq!(desk.notes("Cap")["files"], json!({"roller_flat_side.3mf": {"note": "Good"}}));
}

// ── files ──

#[test]
fn saving_over_a_file_keeps_the_old_one() {
    let desk = Desk::new();
    let old = fs::read(desk.path(ROLLER)).unwrap();
    desk.write(ROLLER, make_3mf("c", &[]), 0);
    desk.projects.look();
    let saved = desk.files("Roller")[ROLLER]["saves"][0]["sha"].clone();
    let restored = desk.projects.restore(&body(&json!({"path": ROLLER, "sha": saved}))).unwrap();
    let name = restored["name"].as_str().unwrap();
    assert!(name.starts_with("roller_v1 (from ") && name.ends_with("M).3mf"), "{name}");
    assert_eq!(fs::read(desk.path("Roller").join(name)).unwrap(), old);
    assert_eq!(desk.pieces("Roller")["roller"].len(), 2, "in the piece it came from");
}

#[test]
fn a_renamed_file_keeps_its_notes_and_history() {
    let desk = Desk::new();
    desk.file(json!({"path": ROLLER, "note": "Too loose"}));
    fs::rename(desk.path(ROLLER), desk.path("Roller/roller_v2.3mf")).unwrap();
    desk.projects.look();
    assert_eq!(desk.files("Roller")["Roller/roller_v2.3mf"]["note"], "Too loose");
    assert_eq!(desk.view("Roller")["removed"], json!([]));
    assert_eq!(desk.notes("Roller")["files"], json!({"roller_v2.3mf": {"note": "Too loose"}}));
}

#[test]
fn a_removed_file_can_be_put_back() {
    let desk = Desk::new();
    let contents = fs::read(desk.path(ROLLER)).unwrap();
    fs::remove_file(desk.path(ROLLER)).unwrap();
    desk.projects.look();
    let removed = desk.view("Roller")["removed"][0]["sha"].clone();
    desk.projects.restore(&body(&json!({"path": ROLLER, "sha": removed}))).unwrap();
    assert_eq!(fs::read(desk.path(ROLLER)).unwrap(), contents);
    for (path, sha) in [(ROLLER, "../saves.json"), (ROLLER, ""), ("Roller/other.3mf", removed.as_str().unwrap())] {
        assert!(desk.projects.restore(&body(&json!({"path": path, "sha": sha}))).is_err(), "{path} {sha}");
    }
}

#[test]
fn added_files_never_replace_one() {
    let desk = Desk::new();
    desk.folder.write("upload", "new");
    let added = desk.projects.add_file(&desk.folder.path().join("upload"), "Roller", "ROLLER_v1.3mf").unwrap();
    assert_eq!(added, json!({"name": "ROLLER_v1 2.3mf"}));
}

/// Another program can take the name between looking for one and using it.
#[test]
fn files_that_come_in_together_each_get_a_name() {
    let desk = Desk::new();
    let (folder, count) = (desk.path("Roller"), 12);
    let start = Barrier::new(count);
    thread::scope(|scope| {
        for number in 0..count {
            let (folder, start, from) = (&folder, &start, desk.folder.path().join(format!("in-{number}")));
            scope.spawn(move || {
                fs::write(&from, number.to_string()).unwrap();
                start.wait();
                put_in(&from, folder, "new.stl").unwrap();
            });
        }
    });
    let names = desk.folder.names("prints/Roller").into_iter().filter(|name| name.starts_with("new"));
    let contents: BTreeSet<String> = names.map(|name| fs::read_to_string(folder.join(name)).unwrap()).collect();
    assert_eq!(contents.len(), count);
}

#[test]
fn losing_the_history_never_deletes_copies() {
    let mut desk = Desk::new();
    for damage in [Some("{ typo"), Some("[]"), None] {
        let copies = desk.copies();
        assert!(!copies.is_empty());
        match damage {
            Some(damage) => desk.folder.write("data/saves.json", damage),
            None => fs::remove_file(desk.folder.path().join("data/saves.json")).unwrap(),
        }
        for time in 1..=2 {
            // The second time, the new history is one that loads
            desk.write(ROLLER, format!("save {damage:?} {time}"), -10 * time);
            desk.reopen();
        }
        assert!(copies.is_subset(&desk.copies()), "{damage:?}");
        let aside = desk.folder.names("data").into_iter().filter(|name| name.starts_with("saves.unreadable-"));
        let kept: Vec<String> = aside.map(|name| desk.folder.read(&format!("data/{name}"))).collect();
        assert!(damage.is_none_or(|damage| kept.iter().any(|kept| kept == damage)), "{damage:?} {kept:?}");
    }
}

/// One that looks could otherwise delete a copy that another just made and hasn't listed yet.
#[test]
fn looking_from_many_sides_at_once() {
    let desk = Desk::new();
    thread::scope(|scope| {
        for number in 0..6 {
            let desk = &desk.projects;
            let path = desk.folder().unwrap().root.join(format!("Roller/new_{number}.stl"));
            scope.spawn(move || {
                write_old(&path, format!("solid {number}"), number);
                desk.look();
            });
        }
    });
    let listed: BTreeSet<String> = desk.shared.read(|shop| shop.projects.copies.listed());
    assert_eq!((desk.copies(), listed.len()), (listed, 10));
}

#[test]
fn old_copies_are_still_cleared_out() {
    let desk = Desk::new();
    for time in 1..=18 {
        desk.write(ROLLER, format!("save {time}"), -10 * time);
        desk.projects.look();
    }
    assert_eq!(desk.history()["files"][ROLLER].as_array().unwrap().len(), 15);
    assert_eq!(desk.copies(), desk.shared.read(|shop| shop.projects.copies.listed()));
}

#[test]
fn a_file_thats_still_being_saved_waits() {
    let desk = Desk::new();
    fs::write(desk.path(ROLLER), "half of i").unwrap();
    desk.projects.look();
    assert_eq!(desk.history()["files"][ROLLER].as_array().unwrap().len(), 1);
}

#[test]
fn renaming_a_project_keeps_its_history() {
    let mut desk = Desk::new();
    desk.with_prints(&json!([{"id": "p", "name": "x", "started": 1, "ended": 2, "file": ROLLER}]));
    let change = json!({"project": "Roller", "name": "Squeezer", "notes": "Works"});
    assert_eq!(desk.projects.edit(&body(&change)).unwrap(), json!({"id": "Squeezer"}));
    assert_eq!(desk.view("Squeezer")["notes"], "Works");
    assert!(desk.history()["files"].get("Squeezer/roller_v1.3mf").is_some());
    assert_eq!(names(&desk.files("Squeezer")["Squeezer/roller_v1.3mf"]["prints"]), ["x"]);
    assert!(desk.projects.edit(&body(&json!({"project": "Squeezer", "name": "hidden"}))).is_err());
    let same = json!({"project": "Squeezer", "name": "squeezer"});
    assert!(desk.projects.edit(&body(&same)).is_ok(), "its own name can be written another way");
}

#[test]
fn a_mistyped_project_json_is_never_overwritten() {
    let desk = Desk::new();
    let written = r#"{"notes": "precious",}"#;
    desk.write("Roller/project.json", written, 0);
    assert!(desk.projects.edit(&body(&json!({"project": "Roller", "notes": "x"}))).is_err());
    assert_eq!(desk.folder.read("prints/Roller/project.json"), written);
    desk.projects.look();
    assert_ne!(desk.view("Roller")["bad"], "");
}

#[test]
fn paths_stay_inside_the_folder() {
    let desk = Desk::new();
    std::os::unix::fs::symlink("/etc/hosts", desk.path("Roller/link.stl")).unwrap();
    std::os::unix::fs::symlink("/etc", desk.path("Out")).unwrap();
    let folder = ProjectFolder::new(&desk.path(""));
    for path in [
        "../data",
        "Roller/../../data",
        "/etc/hosts",
        "Roller/link.stl",
        "Out/hosts",
        ".hidden",
        "",
        "Roller//x",
        "a/b/c/d/e/f/g",
        "a\0b",
    ] {
        assert!(folder.find(path).is_err(), "{path:?}");
    }
    assert!(folder.find(ROLLER).is_ok());
    desk.projects.look();
    assert!(!desk.all().to_string().contains("link.stl") && !desk.all().to_string().contains("Out"));
}

/// macOS can store é in two ways, and the page sends it in one.
#[test]
fn accents_can_be_written_two_ways() {
    let desk = Desk::new();
    desk.write("Cafe\u{301}/te\u{301}.stl", "solid", 0);
    desk.projects.look();
    desk.file(json!({"path": "Caf\u{e9}/t\u{e9}.stl", "note": "Hot"}));
    assert_eq!(desk.notes("Cafe\u{301}")["files"], json!({"t\u{e9}.stl": {"note": "Hot"}}));
    assert!(desk.projects.create(&body(&json!({"name": "CAF\u{c9}"}))).is_err());
}

#[test]
fn a_favorite_follows_a_file_into_a_project() {
    let desk = Desk::new();
    let favorite = |path: &str, on: bool| desk.projects.set_favorite(&body(&json!({"path": path, "on": on}))).unwrap();
    favorite("loose.stl", true);
    assert_eq!(desk.all()["loose"][0]["favorite"], true);
    desk.projects.move_file(&body(&json!({"path": "loose.stl", "project": "Roller"}))).unwrap();
    assert_eq!(desk.notes("Roller")["files"], json!({"loose.stl": {"favorite": true}}));
    assert_eq!(desk.folder.read("data/favorites.json").trim(), "{}");
    favorite("Roller/loose.stl", false);
    assert_eq!(desk.files("Roller")["Roller/loose.stl"]["favorite"], false);
}

#[test]
fn guests_see_nothing_secret() {
    let desk = Desk::new();
    desk.write("Broken/thing.stl", "solid broken", 0);
    desk.write("Broken/project.json", "{", 0);
    desk.projects.look();
    assert_eq!(for_guests(&desk.all())["projects"].as_array().unwrap().len(), 1);
    let allowed = desk.shared.read(|shop| GuestFiles::new(shop.view_projects(&[]).as_ref()));
    assert!([ROLLER, FLAT, "loose.stl"].iter().all(|path| allowed.may_open(path)));
    for path in ["Hidden/thing.stl", "Broken/thing.stl", "Hidden/project.json", "Roller/project.json", ""] {
        assert!(!allowed.may_open(path), "{path}");
    }
}

// ── prints ──

fn print(id: &str, name: &str, started: i64, ended: Value) -> Value {
    let result = if ended.is_null() { "" } else { "finished" };
    json!({"id": id, "name": name, "job": id, "started": started, "ended": ended, "result": result, "used": {"s": 38}})
}

#[test]
fn a_print_moves_an_idea_to_in_progress() {
    let mut desk = Desk::new();
    let make_it_an_idea = json!({"project": "Roller", "status": "idea"});
    desk.projects.edit(&body(&make_it_an_idea)).unwrap();
    assert_eq!(desk.view("Roller")["status"], "idea");
    let soon = printshop::clock::now().0 as i64 + 100;
    let first = print("1", "roller_flat_side", soon, Value::Null);
    desk.with_prints(&json!([first]));
    assert_eq!((&desk.view("Roller")["status"], &desk.notes("Roller")["status"]), (&"active".into(), &"active".into()));

    // By hand, so that print doesn't count anymore
    let first = print("1", "roller_flat_side", soon - 200, Value::Null);
    desk.with_prints(&json!([first]));
    desk.projects.edit(&body(&make_it_an_idea)).unwrap();
    assert_eq!(desk.view("Roller")["status"], "idea");
    desk.with_prints(&json!([first, print("2", "roller_flat_side", soon, Value::Null)]));
    assert_eq!(desk.view("Roller")["status"], "active");
    assert!(desk.notes("Roller").get("idea_again").is_none());
}

#[test]
fn an_idea_printed_before_moves_too_and_nothing_else_does() {
    let mut desk = Desk::new();
    desk.with_prints(&json!([print("1", "roller_flat_side", 100, Value::Null)]));
    for (status, expected) in [("idea", "active"), ("paused", "paused"), ("done", "done")] {
        desk.write("Roller/project.json", json!({"status": status}).to_string(), 0);
        desk.projects.look();
        assert_eq!(desk.view("Roller")["status"], expected);
    }
    desk.write("Other/thing.stl", "solid", 0);
    desk.write("Other/project.json", r#"{"status": "idea"}"#, 0);
    desk.projects.look();
    assert_eq!(desk.view("Other")["status"], "idea");
}

#[test]
fn prints_are_matched_to_files() {
    let mut desk = Desk::new();
    let mut entry = print("7", "roller_flat_side_plate_1", 100, Value::Null);
    desk.with_prints(&json!([entry]));
    assert_eq!(desk.view("Roller")["printing"], true);
    entry = print("7", "roller_flat_side_plate_1", 100, 200.into());
    for (wins, empty, won) in [
        (json!([]), json!([]), false),
        (json!(["s"]), json!([]), false), // nearly empty isn't magic
        (json!(["s"]), json!(["other"]), false),
        (json!(["s"]), json!(["s"]), true),
    ] {
        (entry["wins"], entry["empty"]) = (wins, empty);
        desk.with_prints(&json!([entry]));
        assert_eq!(desk.view("Roller")["won"], won, "{entry}");
    }
    let shown = desk.files("Roller")[FLAT]["prints"][0].clone();
    assert_eq!((&shown["result"], shown["used"]["s"].as_f64()), (&"finished".into(), Some(38.0)));
    assert_eq!(shown["printer"], "first");
    while desk.next.try_recv().is_ok() {}
    desk.projects.assign_print(&body(&json!({"id": "7", "path": ROLLER}))).unwrap();
    assert_eq!(desk.files("Roller")[ROLLER]["prints"].as_array().unwrap().len(), 1);
    assert_eq!(desk.next.try_recv(), Ok(Next::ReadFolder), "it may have been an idea");
}

#[test]
fn a_link_is_for_one_file_and_five_minutes() {
    let desk = Desk::new();
    let code = desk.projects.new_link(ROLLER).unwrap();
    let after = |seconds: f64| Time(printshop::clock::now().0 + seconds);
    assert_eq!(desk.projects.linked(&code, after(290.0)).as_deref(), Some(ROLLER));
    assert_eq!(desk.projects.linked(&code, after(301.0)), None);
    assert_eq!(desk.projects.linked("", after(0.0)), None);
    assert!(desk.projects.new_link("../data/auth.json").is_err());
}

// ── pictures ──

#[test]
fn small_pictures_and_previews() {
    use base64::prelude::{BASE64_STANDARD, Engine};
    let desk = Desk::new();
    desk.write("Roller/photo.jpg", "x", 0);
    desk.projects.look();
    let small = |contents: &[u8]| json!({"path": "Roller/photo.jpg", "small": BASE64_STANDARD.encode(contents)});
    for wrong in [b"GIF89a".to_vec(), [b"\xff\xd8\xff".as_slice(), &[0; 90_000]].concat()] {
        assert!(desk.projects.save_small_picture(&body(&small(&wrong))).is_err());
    }
    let rev = desk.all()["rev"].as_u64().unwrap();
    desk.projects.save_small_picture(&body(&small(b"\xff\xd8\xff1234"))).unwrap();
    let shot = desk.view("Roller")["files"][0]["shot"].clone();
    assert_eq!((&shot["small"], desk.all()["rev"].as_u64().unwrap()), (&true.into(), rev + 1));
    let file = desk.projects.pictures.file(shot["key"].as_str().unwrap());
    assert_eq!(fs::read(file).unwrap(), b"\xff\xd8\xff1234");

    let sha = desk.files("Hidden")["Hidden/thing.stl"]["sha"].clone();
    let preview = |sha: &Value, png: &[u8]| body(&json!({"sha": sha, "png": BASE64_STANDARD.encode(png)}));
    assert!(desk.projects.save_preview(&preview(&"0".repeat(32).into(), &png())).is_err());
    assert!(desk.projects.save_preview(&preview(&sha, b"\x89PNG\r\n\x1a\n")).is_err());
    desk.projects.save_preview(&preview(&sha, &png())).unwrap();
    assert_eq!(desk.files("Hidden")["Hidden/thing.stl"]["thumb"], true);
    let mut other = png();
    other.push(1);
    desk.projects.save_preview(&preview(&sha, &other)).unwrap();
    let kept = fs::read(desk.projects.store.picture_of(sha.as_str().unwrap())).unwrap();
    assert_eq!(kept, png(), "it had one already");
}

#[test]
fn a_folder_thats_gone_is_said_and_forgotten_once_its_back() {
    let desk = Desk::new();
    let (there, away) = (desk.path(""), desk.folder.path().join("away"));
    fs::rename(&there, &away).unwrap();
    desk.projects.look();
    let view = desk.all();
    assert_eq!(view["error"], "The 3D Prints folder can't be found in iCloud Drive.");
    assert_eq!(view["projects"].as_array().unwrap().len(), 2, "what was there still shows");
    fs::rename(&away, &there).unwrap();
    desk.projects.look();
    assert_eq!(desk.all()["error"], "");
}
