//! Saving: what's in a file is never lost, whatever happens and whoever wrote it.

mod support;

use printshop::config::Config;
use printshop::files::{Folder, Save, write};
use printshop::shared::{NotChanged, Shared};
use printshop::sign_in::run_command;
use rules::json::to_file;
use rules::shop::{Event, File, SpoolChange};
use rules::sign_ins::SignIn;
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use support::TestFolder;

fn settings(shared: &Shared, body: Value) -> Result<Option<Value>, NotChanged> {
    shared.change(Event::SettingsChosen { body: body.as_object().unwrap().clone() })
}

fn open(folder: &TestFolder) -> Shared {
    Shared::open(folder.path(), |_| {}).unwrap()
}

#[test]
fn a_file_from_todays_server_is_written_back_byte_for_byte() {
    for (name, saved) in [
        ("library", include_bytes!("today/library.json").as_slice()),
        ("prints", include_bytes!("today/prints.json")),
        ("empty", include_bytes!("today/empty.json")),
    ] {
        let value: Value = serde_json::from_slice(saved).unwrap();
        assert_eq!(String::from_utf8(to_file(&value)).unwrap(), String::from_utf8_lossy(saved), "{name}");
    }
}

#[test]
fn a_power_cut_at_any_point_leaves_the_file_as_it_was() {
    let folder = TestFolder::new();
    let path = folder.path().join("library.json");
    let (before, after) = (json!({"spools": [1, 2]}), json!({"spools": []}));
    for step in 0..4 {
        write(&path, &before, false).unwrap();
        let mut save = Save::begin(&path, false).unwrap();
        if step > 0 {
            let contents = to_file(&after);
            save.fill(if step == 1 { &contents[..5] } else { &contents }).unwrap();
        }
        if step > 2 {
            save.settle().unwrap();
        }
        std::mem::forget(save); // nothing tidies up when the power is gone
        assert_eq!(Folder::new(folder.path()).read(File::Library).unwrap(), Some(before.clone()), "step {step}");
    }
    write(&path, &after, false).unwrap(); // what was left behind isn't in the way
    assert_eq!(Folder::new(folder.path()).read(File::Library).unwrap(), Some(after));
}

#[test]
fn a_save_that_fails_leaves_nothing_behind() {
    let folder = TestFolder::new();
    folder.write("library.json/in the way", "");
    assert!(write(&folder.path().join("library.json"), &json!({}), false).is_err());
    assert_eq!(folder.names(""), ["library.json"]);
}

#[test]
fn only_printshop_may_read_what_is_private() {
    let folder = TestFolder::new();
    let mut files = Folder::new(folder.path());
    for file in File::ALL {
        files.save(file, &json!({})).unwrap();
        let mode = std::fs::metadata(files.path(file)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, if file.is_private() { 0o600 } else { 0o644 }, "{}", file.name());
    }
}

#[test]
fn a_damaged_file_is_never_written_over() {
    let folder = TestFolder::new();
    for broken in ["{", "[1]", "{} x", "\u{feff}{}"] {
        folder.write("library.json", broken);
        assert!(Folder::new(folder.path()).read(File::Library).is_err(), "it doesn't start with {broken}");
        assert_eq!(folder.read("library.json"), broken);
    }

    folder.write("care.json", "{");
    assert_eq!(Folder::new(folder.path()).read(File::Care).unwrap(), None);
    let aside = folder.names("").into_iter().find(|name| name.starts_with("care.unreadable-")).unwrap();
    assert_eq!(folder.read(&aside), "{");

    folder.write("ideas.json", "{");
    let mut files = Folder::new(folder.path());
    assert_eq!(files.read(File::Ideas).unwrap(), None);
    assert!(files.save(File::Ideas, &json!({})).is_err());
    assert_eq!(folder.read("ideas.json"), "{");
}

#[test]
fn damaged_settings_count_as_none_and_are_set_aside_by_the_next_change() {
    let folder = TestFolder::new();
    folder.write("settings.json", "{\"cost\": true");
    let shared = open(&folder);
    assert!(!shared.read(|shop| shop.settings.cost));
    assert_eq!(folder.names(""), ["settings.json"]);
    settings(&shared, json!({"edge_g": 50})).unwrap();
    let names = folder.names("");
    assert_eq!((names.len(), names[0].as_str()), (2, "settings.json"));
    assert_eq!(folder.read(&names[1]), "{\"cost\": true");
    settings(&shared, json!({"edge_g": 60})).unwrap();
    assert_eq!(folder.names("").len(), 2, "only once");
}

#[test]
fn a_file_that_makes_no_sense_in_places_is_copied_before_its_written() {
    let folder = TestFolder::new();
    let odd = "{\"edge_g\": \"a bit\", \"from later\": [18.0]}";
    folder.write("settings.json", odd);
    let shared = open(&folder);
    settings(&shared, json!({"cost": true})).unwrap();
    settings(&shared, json!({"cost": false})).unwrap();
    let copies = folder.names("backups");
    assert_eq!(copies.len(), 1);
    assert_eq!(folder.read(&format!("backups/{}", copies[0])), odd);
    assert!(folder.read("settings.json").contains("\"from later\": [\n  18.0\n ]"));
}

#[test]
fn a_change_by_hand_counts_at_once() {
    let folder = TestFolder::new();
    let shared = open(&folder);
    settings(&shared, json!({"edge_g": 40})).unwrap();
    folder.write("settings.json", "{\"cost\": true, \"edge_g\": 41}");
    assert_eq!(shared.read(|shop| (shop.settings.cost, shop.settings.edge_g)), (true, 41.0));
    std::fs::remove_file(folder.path().join("settings.json")).unwrap();
    assert!(!shared.read(|shop| shop.settings.cost));
}

#[test]
fn a_damaged_list_of_ideas_is_left_alone() {
    let folder = TestFolder::new();
    folder.write("ideas.json", "{");
    settings(&open(&folder), json!({"cost": true})).unwrap();
    assert_eq!(folder.read("ideas.json"), "{");
}

#[test]
fn what_couldnt_be_saved_is_saved_with_the_next_change() {
    let folder = TestFolder::new();
    let shared = open(&folder);
    let away = folder.path().with_extension("away");
    std::fs::rename(folder.path(), &away).unwrap();
    assert!(matches!(settings(&shared, json!({"cost": true})), Err(NotChanged::NotSaved(_))));
    std::fs::rename(&away, folder.path()).unwrap();
    settings(&shared, json!({"edge_g": 12})).unwrap();
    let saved: Value = serde_json::from_str(&folder.read("settings.json")).unwrap();
    assert_eq!((&saved["cost"], &saved["edge_g"]), (&json!(true), &json!(12.0)));
}

/// Or passkey.sh would say that everyone's signed out, guests included, and the next change would let them in again.
#[test]
fn starting_over_counts_even_after_a_save_that_failed() {
    let folder = TestFolder::new();
    let shared = open(&folder);
    let away = folder.path().with_extension("away");
    std::fs::rename(folder.path(), &away).unwrap();
    let add =
        |name: &str| shared.change(Event::SignIn(SignIn::GuestAdded { name: name.to_owned(), code: name.to_owned() }));
    assert!(matches!(add("Sam"), Err(NotChanged::NotSaved(_))));
    std::fs::rename(&away, folder.path()).unwrap();
    let data = folder.path().to_str().unwrap().to_owned();
    let config = Config::read(|name| (name == "DATA_DIR").then(|| data.clone())).unwrap();
    run_command(&config, true).unwrap();
    add("Robin").unwrap();
    let saved: Value = serde_json::from_str(&folder.read("auth.json")).unwrap();
    let names: Vec<_> = saved["guests"].as_array().unwrap().iter().map(|guest| &guest["name"]).collect();
    assert_eq!(names, ["Robin"]);
}

#[test]
fn changes_at_the_same_moment_all_count() {
    let folder = TestFolder::new();
    let shared = Arc::new(open(&folder));
    let threads: Vec<_> = (0..8)
        .map(|number| {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                for turn in 0..10 {
                    let body = if number % 2 == 0 {
                        json!({"edge_g": number * 100 + turn})
                    } else {
                        json!({"kg_price": turn})
                    };
                    let reply = settings(&shared, body.clone()).unwrap().unwrap();
                    for (field, value) in body.as_object().unwrap() {
                        assert_eq!(reply[field].as_f64(), value.as_f64());
                    }
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|thread| thread.join().unwrap());
    let saved: Value = serde_json::from_str(&folder.read("settings.json")).unwrap();
    assert_eq!(saved, shared.read(|shop| shop.settings.view()));
    assert_eq!(folder.names(""), ["settings.json"]);
}

#[test]
fn the_library_is_kept_as_it_was_before_the_first_change_of_a_day() {
    let folder = TestFolder::new();
    let before = json!({"version": 2, "low": 200, "slots": {}, "spools": []}).to_string();
    folder.write("library.json", &before);
    for day in 0..31 {
        folder.write(&format!("backups/library-2026-01-{day:02}.json"), "{}");
    }
    folder.write("backups/notes.txt", "mine");
    let shared = open(&folder);
    let set_low = |low: u32| {
        let body = json!({"low": low}).as_object().unwrap().clone();
        shared.change(Event::SpoolChanged { change: SpoolChange::SetLow, body }).unwrap();
    };
    set_low(100);
    set_low(150);
    let names = folder.names("backups");
    assert_eq!((names.len(), names[0].as_str()), (31, "library-2026-01-02.json"), "30 days, and what isn't ours");
    assert_eq!(folder.read(&format!("backups/{}", names[29])), before);
    assert!(folder.read("library.json").contains("150"));
}

#[test]
fn an_installation_from_before_there_was_a_setup_gets_its_printer() {
    let folder = TestFolder::new();
    open(&folder);
    assert_eq!(folder.names(""), [""; 0], "a new one has none");
    folder.write("care.json", "{}");
    open(&folder);
    assert!(folder.names("").contains(&"printer.json".to_owned()));
}
