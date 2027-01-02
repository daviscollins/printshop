//! Opening 3MF files, which come from anywhere.

mod support;

use base64::prelude::{BASE64_STANDARD, Engine};
use printshop::threemf;
use rules::projects::inside::{Inside, changes, read_objects};
use rules::record::Field;
use serde_json::{Value, json};
use support::{TestFolder, make_3mf, png, zipped};

fn read(contents: &[u8]) -> Result<(Inside, Option<Vec<u8>>), String> {
    let folder = TestFolder::new();
    folder.write("model.3mf", contents);
    threemf::read(&folder.path().join("model.3mf"))
}

fn from_base64(value: &Value) -> Vec<u8> {
    BASE64_STANDARD.decode(value["base64"].as_str().unwrap()).unwrap()
}

/// What today's server made of the same files.
#[test]
fn as_todays_server_reads_them() {
    let recorded: Value =
        serde_json::from_str(include_str!("../../rules/tests/recorded/projects.json")).expect("it's JSON");
    let (mut files, mut objects) = (0, 0);
    for case in recorded["cases"].as_array().unwrap() {
        if case["call"] == "threemf.read_objects" {
            let (parts, plates) = read_objects(str::from_utf8(&from_base64(&case["given"][0])).unwrap()).unwrap();
            let parts = parts.iter().map(|part| json!({"name": part.name, "filaments": part.filaments}));
            assert_eq!(case["gives"], json!([parts.collect::<Value>(), plates]));
            objects += 1;
        }
        if case["call"] != "threemf.read" {
            continue;
        }
        let found = read(&from_base64(&case["given"][0]));
        // Without an answer, it couldn't be read then either
        assert_eq!(found.is_ok(), case.get("gives").is_some(), "{found:?}");
        if let Ok((inside, picture)) = found {
            let mut theirs = case["gives"].as_object().unwrap().clone();
            let thumb = theirs.shift_remove("thumb").unwrap();
            assert_eq!(picture, (!thumb.is_null()).then(|| from_base64(&thumb)));
            assert_eq!(inside.write(), theirs);
        }
        files += 1;
    }
    assert!(files > 30 && objects > 0, "{files} {objects}");
}

#[test]
fn what_it_shows() {
    let (inside, picture) = read(&make_3mf("a", &[])).unwrap();
    let filaments = json!([{"line": "PLA Basic", "bambu": true, "hex": "#FF0000", "clear": false}]);
    assert_eq!(inside.write()["filaments"], filaments);
    assert_eq!((inside.plates, inside.names, picture), (1, vec!["ears".to_owned()], Some(png())));
    assert_eq!(inside.meta.write(), json!({"title": "Puppy & co"}));
    let (painted, _) = read(&make_3mf("<triangle paint_color=\"4\"/>", &[])).unwrap();
    assert_eq!(painted.filaments.len(), 2, "painting doesn't say which it uses");
}

#[test]
fn what_differs_between_two() {
    let of = |shape, layer, support| {
        read(&make_3mf(shape, &[("layer_height", layer), ("enable_support", support)])).unwrap().0
    };
    let list = changes(&of("a", "0.2", "0"), &of("b", "0.16", "1"));
    let expected = [["Model data", "", "changed"], ["Layer height", "0.2 mm", "0.16 mm"], ["Supports", "off", "on"]];
    assert_eq!(list, expected.map(|change| change.map(str::to_owned)));
}

#[test]
fn a_damaged_one_is_refused_and_nothing_else_happens() {
    let whole = make_3mf("a", &[]);
    for contents in [b"solid".to_vec(), Vec::new(), whole[..whole.len() / 2].to_vec(), whole[40..].to_vec()] {
        assert!(read(&contents).is_err());
    }
    // One wrong byte at a time, all through it. Whatever comes of it, it comes back
    for at in 0..whole.len() {
        let mut damaged = whole.clone();
        damaged[at] ^= 0x55;
        let _ = read(&damaged);
    }
    for (name, contents) in [
        ("Metadata/project_settings.config", b"{ typo".as_slice()),
        ("Metadata/project_settings.config", b"[1]"),
        ("Metadata/model_settings.config", b"<config><object>"),
        ("Metadata/model_settings.config", b""),
    ] {
        assert!(read(&zipped(&[(name, contents)])).is_err(), "{name} {contents:?}");
    }
    assert!(read(&zipped(&[])).is_ok(), "an empty one says nothing, but it's sound");
}

#[test]
fn whats_far_bigger_inside_is_left_out() {
    let big = vec![b' '; 41 << 20];
    let packed = zipped(&[
        ("Metadata/project_settings.config", &big[..21 << 20]),
        ("Metadata/model_settings.config", &big),
        ("Metadata/plate_1.png", &big[..9 << 20]),
        ("Metadata/custom_gcode_per_layer.xml", &big[..6 << 20]),
        ("3D/3dmodel.model", &big),
    ]);
    assert!(packed.len() < 1 << 20);
    let (inside, picture) = read(&packed).unwrap();
    assert_eq!((inside.plates, inside.filaments.len(), picture), (0, 0, None));
}

/// Each is small enough, but there's no end to them. Holding them all would take more memory than there is.
#[test]
fn many_small_files_dont_add_up() {
    let switch = b"<layer extruder=\"2\"/>".as_slice();
    let mut filled = switch.to_vec();
    filled.resize((5 << 20) - 1, b' ');
    let names: Vec<String> =
        (0..100).map(|number| format!("Metadata/{number:03}/custom_gcode_per_layer.xml")).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|name| (name.as_str(), filled.as_slice())).collect();
    let packed = zipped(&files);
    let (answer, more) = memory_taken(|| read(&packed));
    assert!(answer.is_ok());
    assert!(more < 250, "{more} MB");
}

/// How much more memory this program needed, in MB, while doing something.
#[cfg(not(target_os = "macos"))]
fn memory_taken<T>(work: impl FnOnce() -> T) -> (T, u64) {
    let before = most_memory();
    let answer = work();
    (answer, most_memory() - before)
}

/// The most this program ever used, in MB.
#[cfg(not(target_os = "macos"))]
fn most_memory() -> u64 {
    let about = std::fs::read_to_string("/proc/self/status").unwrap();
    let most = about.lines().find_map(|line| line.strip_prefix("VmHWM:")).unwrap();
    most.trim().trim_end_matches(" kB").parse::<u64>().unwrap() / 1024
}

/// macOS doesn't keep the most a program used where it can be read, so it's looked at all along.
#[cfg(target_os = "macos")]
fn memory_taken<T>(work: impl FnOnce() -> T) -> (T, u64) {
    use std::sync::mpsc::{self, TryRecvError};

    fn now() -> u64 {
        let pid = std::process::id().to_string();
        let said = std::process::Command::new("ps").args(["-o", "rss=", "-p", &pid]).output().unwrap().stdout;
        String::from_utf8(said).unwrap().trim().parse::<u64>().unwrap() / 1024
    }

    let before = now();
    std::thread::scope(|scope| {
        // Dropped when the work is done, even if it panics
        let (working, watch) = mpsc::channel::<()>();
        let watching = scope.spawn(move || {
            let mut most = before;
            while watch.try_recv() == Err(TryRecvError::Empty) {
                most = most.max(now());
            }
            most.max(now())
        });
        let answer = work();
        drop(working);
        (answer, watching.join().unwrap() - before)
    })
}

/// A file that says it's small inside, and isn't.
#[test]
fn a_file_that_lies_about_its_size_is_refused() {
    let contents = vec![b' '; 5 << 20];
    let mut packed = zipped(&[("Metadata/project_settings.config", &contents)]);
    let size = u32::try_from(contents.len()).unwrap().to_le_bytes();
    let places: Vec<usize> = (0..packed.len() - 4).filter(|at| packed[*at..*at + 4] == size).collect();
    assert!(!places.is_empty());
    for at in places {
        packed[at..at + 4].copy_from_slice(&2_u32.to_le_bytes());
    }
    assert!(read(&packed).is_err());
}
