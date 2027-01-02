//! Projects in folders of folders: which folders are projects, what stays secret, what follows a folder that moves, and
//! new and moved projects in groups. specs/019-nested-projects/ says why.

mod support;

use printshop::config::Config;
use printshop::projects::ProjectDesk;
use printshop::shared::Shared;
use rules::json::Object;
use rules::shop::Event;
use rules::view::projects::{GuestFiles, for_guests};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use support::{TestFolder, write_old};

struct Library {
    folder: TestFolder,
    shared: Arc<Shared>,
    projects: ProjectDesk,
}

fn open(folder: &TestFolder) -> (Arc<Shared>, ProjectDesk) {
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
    let config = Config::read(|name| match name {
        "DATA_DIR" => Some(path("data")),
        "PRINTS_DIR" => Some(path("prints")),
        "PRINTS_ON" => Some("1".to_owned()),
        _ => None,
    });
    let config = config.unwrap();
    let shared = Arc::new(Shared::open(&config.data, |_| {}).unwrap());
    let projects = ProjectDesk::new(&config, shared.clone());
    projects.look();
    (shared, projects)
}

fn body(value: Value) -> Object {
    value.as_object().unwrap().clone()
}

impl Library {
    /// With these files, each with its own path in it, so no two are the same.
    fn new(files: &[&str]) -> Self {
        let folder = TestFolder::new();
        fs::create_dir_all(folder.path().join("prints")).unwrap();
        for file in files {
            let contents = if file.ends_with("project.json") { "{}" } else { file };
            write_old(&folder.path().join("prints").join(file), contents, 100);
        }
        let (shared, projects) = open(&folder);
        Self { folder, shared, projects }
    }

    fn reopen(&mut self) {
        (self.shared, self.projects) = open(&self.folder);
    }

    fn path(&self, path: &str) -> PathBuf {
        self.folder.path().join("prints").join(path)
    }

    fn write(&self, path: &str, contents: &str) {
        write_old(&self.path(path), contents, 100);
    }

    fn look(&self) {
        self.projects.look();
    }

    /// As in the Finder.
    fn rename(&self, from: &str, to: &str) {
        fs::create_dir_all(self.path(to).parent().unwrap()).unwrap();
        fs::rename(self.path(from), self.path(to)).unwrap();
    }

    fn remove(&self, path: &str) {
        let path = self.path(path);
        if path.is_dir() { fs::remove_dir_all(path).unwrap() } else { fs::remove_file(path).unwrap() }
    }

    /// A print that was said by hand to be each of these files, with the ids "0", "1" and so on.
    fn printed(&mut self, files: &[&str]) {
        let prints: Vec<Value> = files
            .iter()
            .enumerate()
            .map(|(at, file)| {
                json!({"id": at.to_string(), "name": "something else", "started": 1_750_000_000 + at,
                       "ended": 1_750_003_600, "result": "finished", "used": {"s": 38.0}, "file": file})
            })
            .collect();
        self.folder.write("data/prints.json", Value::from(prints).to_string());
        self.reopen();
    }

    /// The file each print is said to be.
    fn matched(&self) -> Vec<String> {
        let prints: Value = serde_json::from_str(&self.folder.read("data/prints.json")).unwrap();
        prints.as_array().unwrap().iter().map(|print| print["file"].as_str().unwrap().to_owned()).collect()
    }

    /// How many copies are kept under a path.
    fn copies(&self, path: &str) -> usize {
        self.shared.read(|shop| shop.projects.copies.of(path).len())
    }

    fn all(&self) -> Value {
        json!(self.shared.read(|shop| shop.view_projects(&[])).unwrap())
    }

    fn guest(&self) -> Value {
        for_guests(&self.all())
    }

    fn guest_may_open(&self, path: &str) -> bool {
        self.shared.read(|shop| GuestFiles::new(shop.view_projects(&[]).as_ref())).may_open(path)
    }

    fn ids(view: &Value) -> Vec<String> {
        let mut ids: Vec<String> =
            view["projects"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap().to_owned()).collect();
        ids.sort();
        ids
    }

    fn project(&self, id: &str) -> Value {
        let all = self.all();
        let found = all["projects"].as_array().unwrap().iter().find(|project| project["id"] == id).cloned();
        found.unwrap_or_else(|| panic!("no {id} in {:?}", Self::ids(&all)))
    }

    /// The paths of a project's models.
    fn models(&self, id: &str) -> Vec<String> {
        let project = self.project(id);
        let pieces = project["pieces"].as_array().unwrap().iter();
        let files = pieces.flat_map(|piece| piece["files"].as_array().unwrap());
        let mut paths: Vec<String> = files.map(|file| file["path"].as_str().unwrap().to_owned()).collect();
        paths.sort();
        paths
    }

    fn secret(&self, project: &str) {
        self.write(&format!("{project}/project.json"), r#"{"secret": true}"#);
    }

    fn allow_moving(&self) {
        self.shared.change(Event::SettingsChosen { body: body(json!({"move_projects": true})) }).unwrap();
    }

    fn edit(&self, change: Value) -> Result<Value, String> {
        self.projects.edit(&body(change)).map_err(|refusal| refusal.message)
    }

    fn create(&self, change: Value) -> Result<Value, String> {
        self.projects.create(&body(change)).map_err(|refusal| refusal.message)
    }
}

// ── which folders are projects ──

#[test]
fn a_folder_is_a_project_or_a_group_by_whats_in_it() {
    let library = Library::new(&[
        "Lamp/shade.stl",
        "Toys/Car/car.stl",
        "Gifts/For Leo/Hilda/hilda.stl",
        "Pack/files/a.stl",
        "Pack/images/a.png",
        "Capitals/STL/c.stl",
        "Mixed/m.stl",
        "Mixed/Sub/s.stl",
        "Versions/v1/a.stl",
        "Versions/v2/b.stl",
        "Kept/project.json",
        "Kept/v1/a.stl",
        "Outer/o.stl",
        "Outer/Own/project.json",
        "Outer/Own/i.stl",
        "Group/note.txt",
        "Group/picture.png",
        "Group/P/p.stl",
        "Cloud/.project.json.icloud",
        "Cloud/v1/a.stl",
        ".hidden/h.stl",
        "Lamp/.hidden/h.stl",
    ]);
    fs::create_dir(library.path("Empty")).unwrap();
    std::os::unix::fs::symlink(library.path("Lamp"), library.path("Toys/Linked")).unwrap();
    library.write("Kept/project.json", r#"{"notes": "one project"}"#);
    library.look();
    assert_eq!(
        Library::ids(&library.all()),
        [
            "Capitals",
            "Cloud",
            "Empty",
            "Gifts/For Leo/Hilda",
            "Group/P",
            "Kept",
            "Lamp",
            "Mixed",
            "Outer",
            "Outer/Own",
            "Pack",
            "Toys/Car",
            "Versions/v1",
            "Versions/v2",
        ]
    );
    assert_eq!(library.models("Mixed"), ["Mixed/Sub/s.stl", "Mixed/m.stl"]);
    assert_eq!(library.models("Outer"), ["Outer/o.stl"], "a project of its own isn't counted twice");
    assert_eq!(library.models("Outer/Own"), ["Outer/Own/i.stl"]);
    assert_ne!(library.project("Cloud")["bad"], "");
    assert_eq!(library.all()["loose"], json!([]));
    // Putting a model in a group makes it one project again
    library.write("Versions/both.stl", "both");
    library.look();
    assert_eq!(library.models("Versions"), ["Versions/both.stl", "Versions/v1/a.stl", "Versions/v2/b.stl"]);
}

#[test]
fn folders_too_deep_to_read_are_named_to_the_owner() {
    let library = Library::new(&[
        "a/b/c/d/e/x.stl",
        "a/b/c/d/f/g/y.stl",
        "P/p.stl",
        "P/1/2/3/x.stl",
        "P/1/2/3/4/y.stl",
        "P/1/2/3/empty/note.txt",
    ]);
    let view = library.all();
    assert_eq!(Library::ids(&view), ["P", "a/b/c/d/e"]);
    assert_eq!(library.models("P"), ["P/1/2/3/x.stl", "P/p.stl"]);
    assert_eq!(view["deep"], json!(["a/b/c/d/f/g", "P/1/2/3/4"]));
    assert_eq!(library.guest()["deep"], json!([]));
}

#[test]
fn a_project_in_a_group_has_all_that_one_at_the_top_has() {
    let library = Library::new(&["Gifts/For Leo/Hilda/hilda_v1.stl", "Gifts/For Leo/Hilda/hat.stl"]);
    let (hilda, file) = ("Gifts/For Leo/Hilda", "Gifts/For Leo/Hilda/hat.stl");
    library.edit(json!({"project": hilda, "status": "done", "notes": "For March"})).unwrap();
    library.projects.set_favorite(&body(json!({"project": hilda, "on": true}))).unwrap();
    library.projects.edit_file(&body(json!({"path": file, "note": "Too small"}))).unwrap();
    library.projects.set_piece(&body(json!({"path": file, "name": "Hat"}))).unwrap();
    let view = library.project(hilda);
    assert_eq!(
        (&view["status"], &view["notes"], &view["favorite"]),
        (&"done".into(), &"For March".into(), &true.into())
    );
    assert!(library.path("Gifts/For Leo/Hilda/project.json").is_file());
    // A group has nothing to fill in
    for group in ["Gifts", "Gifts/For Leo"] {
        assert!(library.edit(json!({"project": group, "notes": "x"})).is_err(), "{group}");
        assert!(library.projects.set_favorite(&body(json!({"project": group, "on": true}))).is_err(), "{group}");
        assert!(!library.path(&format!("{group}/project.json")).exists(), "{group}");
    }
}

#[test]
fn renaming_in_a_group_renames_in_place() {
    let mut library = Library::new(&["Gifts/Hilda/hilda.stl", "Gifts/Other/o.stl"]);
    library.printed(&["Gifts/Hilda/hilda.stl"]);
    let renamed = library.edit(json!({"project": "Gifts/Hilda", "name": "Holly"})).unwrap();
    assert_eq!(renamed, json!({"id": "Gifts/Holly"}));
    assert_eq!(library.matched(), ["Gifts/Holly/hilda.stl"]);
    assert_eq!(library.copies("Gifts/Holly/hilda.stl"), 1);
    assert_eq!(
        library.edit(json!({"project": "Gifts/Holly", "name": "Other"})).unwrap_err(),
        "There's already a project with that name"
    );
}

#[test]
fn usage_counts_for_the_project_and_not_its_group() {
    let mut library = Library::new(&["Gifts/Tag/tag.stl", "Gifts/Other/o.stl"]);
    library.printed(&["Gifts/Tag/tag.stl"]);
    let lines = library.shared.read(|shop| shop.usage()).lines;
    assert_eq!(lines.iter().map(|line| &*line.project).collect::<Vec<_>>(), ["Gifts/Tag"]);
    library.secret("Gifts/Tag");
    library.look();
    let shown = json!(library.shared.read(|shop| shop.guest_usage()).unwrap());
    assert_eq!((&shown["lines"][0]["project"], &shown["lines"][0]["file"]), (&"".into(), &"".into()));
}

#[test]
fn folders_that_became_a_group_take_their_file_notes_with_them() {
    let library = Library::new(&["Multi/Drawers/bins.3mf", "Multi/Tools/clip.3mf"]);
    library.write("Multi/project.json", r#"{"files": {"Drawers/bins.3mf": {"drawer": true}}}"#);
    library.write("Multi/Drawers/project.json", r#"{"notes": "kept"}"#);
    library.look();
    assert_eq!(Library::ids(&library.all()), ["Multi/Drawers", "Multi/Tools"]);
    let notes = |path: &str| serde_json::from_str::<Value>(&library.folder.read(path)).unwrap();
    assert_eq!(
        notes("prints/Multi/Drawers/project.json"),
        json!({"notes": "kept", "files": {"bins.3mf": {"drawer": true}}})
    );
    assert_eq!(notes("prints/Multi/project.json"), json!({"files": {}}));
}

#[test]
fn a_folder_with_something_written_about_it_stays_one_project() {
    for written in [r#"{"notes": "x"}"#, r#"{"secret": true}"#, r#"{"status": "done", "files": {}}"#, "{ typo"] {
        let library = Library::new(&["Multi/Drawers/bins.3mf", "Multi/Tools/clip.3mf"]);
        library.write("Multi/project.json", written);
        library.look();
        assert_eq!(Library::ids(&library.all()), ["Multi"], "{written}");
        assert_eq!(library.folder.read("prints/Multi/project.json"), written);
    }
}

#[test]
fn a_project_becomes_a_group_of_projects_and_keeps_everything() {
    let mut library = Library::new(&["Vase/vase.stl", "Vase/saucer.stl", "Vase/Extras/lid.stl", "Vase/photo.png"]);
    library.write(
        "Vase/project.json",
        r#"{"notes": "n", "secret": true, "photo": "photo.png", "files": {"saucer.stl": {"note": "flat"}}}"#,
    );
    library.printed(&["Vase/saucer.stl"]);
    let parts = json!([
        {"name": "vase", "files": ["vase.stl"]},
        {"name": "saucer", "files": ["saucer.stl"]},
        {"name": "Extras", "files": ["Extras/lid.stl"]},
    ]);
    let made = library.projects.convert(&body(json!({"project": "Vase", "parts": parts}))).unwrap();
    assert_eq!(made, json!({"id": "Vase"}));
    assert_eq!(Library::ids(&library.all()), ["Vase/Extras", "Vase/saucer", "Vase/vase"]);
    assert_eq!(Library::ids(&library.guest()), Vec::<String>::new());
    assert_eq!(library.matched(), ["Vase/saucer/saucer.stl"]);
    assert_eq!(library.copies("Vase/saucer/saucer.stl"), 1);
    assert_eq!(library.project("Vase/saucer")["notes"], "n");
    assert!(library.folder.read("prints/Vase/saucer/project.json").contains("flat"));
    assert!(library.path("Vase/vase/photo.png").is_file());
}

#[test]
fn a_conversion_that_cant_be_done_moves_nothing() {
    let library = Library::new(&["Vase/vase.stl", "Vase/saucer.stl"]);
    for parts in [
        json!([{"name": "vase", "files": ["vase.stl", "saucer.stl"]}]),
        json!([{"name": "vase", "files": ["vase.stl"]}, {"name": "VASE", "files": ["saucer.stl"]}]),
        json!([{"name": "vase", "files": ["vase.stl"]}, {"name": "stl", "files": ["saucer.stl"]}]),
        json!([{"name": "vase", "files": ["vase.stl"]}, {"name": "saucer", "files": ["gone.stl"]}]),
    ] {
        assert!(library.projects.convert(&body(json!({"project": "Vase", "parts": parts}))).is_err(), "{parts}");
        assert!(library.path("Vase/vase.stl").is_file() && library.path("Vase/saucer.stl").is_file());
        assert!(!library.path("Vase/vase").exists(), "{parts}");
    }
}

// ── secrets ──

#[test]
fn a_secret_project_stays_secret_whatever_is_put_around_it() {
    let secret = "Gifts/For Leo/Hilda";
    let model = "Gifts/For Leo/Hilda/hilda.stl";
    let library = Library::new(&[model, "Gifts/For Leo/Open/open.stl"]);
    library.secret(secret);
    library.look();
    for put in [
        "Gifts/stray.png",
        "Gifts/For Leo/note.txt",
        "Gifts/For Leo/stray.stl",
        "Gifts/stray.stl",
        "Gifts/project.json",
        "Gifts/For Leo/Hilda/inner/project.json",
    ] {
        library.write(put, if put.ends_with("json") { "{}" } else { put });
        library.look();
        assert!(!library.guest_may_open(model), "after {put}");
        assert!(!library.guest().to_string().contains("Hilda"), "after {put}");
    }
}

#[test]
fn everything_inside_a_secret_project_is_secret() {
    let library = Library::new(&["S/s.stl", "S/In/project.json", "S/In/x.stl", "Open/o.stl"]);
    library.secret("S");
    library.look();
    assert_eq!(Library::ids(&library.guest()), ["Open"]);
    let inner = library.project("S/In");
    assert_eq!((&inner["secret"], &inner["hidden_by"]), (&true.into(), &"S".into()));
    assert!(!library.guest_may_open("S/In/x.stl"));
    // One whose notes can't be read might be secret, and so might what's inside it
    library.write("S/project.json", "{ typo");
    library.look();
    assert_eq!(Library::ids(&library.guest()), ["Open"]);
    library.write("S/project.json", "{}");
    library.look();
    assert_eq!(Library::ids(&library.guest()), ["Open", "S", "S/In"]);
}

#[test]
fn a_group_with_only_secrets_isnt_there_for_guests() {
    let library = Library::new(&["Gifts/Hilda/hilda.stl", "Open/o.stl"]);
    library.secret("Gifts/Hilda");
    library.look();
    assert!(!library.guest().to_string().contains("Gifts"));
}

#[test]
fn a_secret_project_whose_models_arrive_first_is_never_shown() {
    let (old, new) = ("Secret/Hilda", "Gifts/Hilda");
    let library = Library::new(&["Secret/Hilda/hilda.stl", "Secret/Other/o.stl", "Gifts/Open/open.stl"]);
    library.secret(old);
    library.look();
    // A sync brings the model first
    library.write("Gifts/Hilda/hilda.stl", "Secret/Hilda/hilda.stl");
    library.look();
    assert!(!library.guest_may_open("Gifts/Hilda/hilda.stl"));
    assert_eq!(library.project(new)["hidden_by"], "moved");
    library.remove(old);
    library.look();
    assert!(!library.guest_may_open("Gifts/Hilda/hilda.stl"), "also once the old one is gone");
    // Writing something about it on the page doesn't show it
    library.edit(json!({"project": new, "status": "done"})).unwrap();
    assert_eq!(library.project(new)["secret"], true);
    assert!(!library.guest_may_open("Gifts/Hilda/hilda.stl"));
    // Saying that it isn't secret does
    library.edit(json!({"project": new, "secret": false})).unwrap();
    assert!(library.guest_may_open("Gifts/Hilda/hilda.stl"));
}

#[test]
fn a_copy_that_was_there_already_stays_as_it_was() {
    let folder = TestFolder::new();
    for (path, contents) in [("S/x.stl", "same"), ("S/project.json", r#"{"secret": true}"#), ("Open/x.stl", "same")] {
        write_old(&folder.path().join("prints").join(path), contents, 100);
    }
    // As at the update to this version, when nothing is remembered yet
    let (shared, projects) = open(&folder);
    projects.look();
    let library = Library { folder, shared, projects };
    assert_eq!(Library::ids(&library.guest()), ["Open"]);
}

// ── what follows a folder that moves ──

#[test]
fn a_moved_and_renamed_project_keeps_its_history_and_prints() {
    let mut library = Library::new(&["Hilda/hilda.stl", "Gifts/Open/o.stl"]);
    library.printed(&["Hilda/hilda.stl"]);
    library.write("Hilda/hilda.stl", "a second save");
    write_old(&library.path("Hilda/hilda.stl"), "a second save", 50);
    library.look();
    assert_eq!(library.copies("Hilda/hilda.stl"), 2);
    library.rename("Hilda", "Gifts/Holly");
    library.look();
    assert_eq!(library.copies("Gifts/Holly/hilda.stl"), 2);
    assert_eq!(library.copies("Hilda/hilda.stl"), 0);
    assert_eq!(library.matched(), ["Gifts/Holly/hilda.stl"]);
}

#[test]
fn a_renamed_group_takes_every_project_with_it() {
    let mut library = Library::new(&["Gifts/A/a.stl", "Gifts/Deep/B/b.stl"]);
    library.printed(&["Gifts/A/a.stl", "Gifts/Deep/B/b.stl"]);
    library.rename("Gifts", "Presents");
    library.look();
    assert_eq!(library.matched(), ["Presents/A/a.stl", "Presents/Deep/B/b.stl"]);
    assert_eq!((library.copies("Presents/A/a.stl"), library.copies("Presents/Deep/B/b.stl")), (1, 1));
}

#[test]
fn a_sync_that_writes_the_new_folder_first_loses_nothing() {
    let mut library = Library::new(&["Hilda/hilda.stl"]);
    library.printed(&["Hilda/hilda.stl"]);
    library.write("Gifts/Hilda/hilda.stl", "Hilda/hilda.stl");
    library.look();
    assert_eq!(library.matched(), ["Hilda/hilda.stl"], "both are there so far");
    library.remove("Hilda");
    library.look();
    assert_eq!(library.matched(), ["Gifts/Hilda/hilda.stl"]);
    assert_eq!(library.copies("Gifts/Hilda/hilda.stl"), 1, "the same copy isn't listed twice");
    assert_eq!(library.project("Gifts/Hilda")["removed"], json!([]));
}

#[test]
fn a_sync_that_removes_the_old_folder_first_loses_nothing() {
    let mut library = Library::new(&["Hilda/hilda.stl", "Open/o.stl"]);
    library.printed(&["Hilda/hilda.stl"]);
    library.remove("Hilda");
    library.look();
    library.reopen();
    library.write("Gifts/Hilda/hilda.stl", "Hilda/hilda.stl");
    library.look();
    assert_eq!(library.matched(), ["Gifts/Hilda/hilda.stl"]);
    assert_eq!(library.copies("Gifts/Hilda/hilda.stl"), 1);
}

#[test]
fn projects_with_the_same_files_keep_their_own() {
    let mut library = Library::new(&[]);
    for (project, notes) in [("Leo/Tag", r#"{"notes": "Leo"}"#), ("Mia/Tag", r#"{"notes": "Mia"}"#)] {
        library.write(&format!("{project}/tag.stl"), "the same");
        library.write(&format!("{project}/project.json"), notes);
    }
    library.look();
    library.printed(&["Leo/Tag/tag.stl", "Mia/Tag/tag.stl"]);
    // The names say nothing, so only the notes can tell them apart
    library.rename("Leo/Tag", "All/One");
    library.rename("Mia/Tag", "All/Two");
    library.look();
    assert_eq!(library.matched(), ["All/One/tag.stl", "All/Two/tag.stl"]);
}

#[test]
fn without_notes_the_folder_names_decide() {
    let mut library = Library::new(&[]);
    library.write("Leo/Tag/tag.stl", "the same");
    library.write("Mia/Tag/tag.stl", "the same");
    library.look();
    library.printed(&["Mia/Tag/tag.stl", "Leo/Tag/tag.stl"]);
    library.rename("Leo", "Old/Leo");
    library.rename("Mia", "Old/Mia");
    library.look();
    assert_eq!(library.matched(), ["Old/Mia/Tag/tag.stl", "Old/Leo/Tag/tag.stl"]);
}

#[test]
fn a_model_without_a_copy_takes_its_print_along() {
    let mut library = Library::new(&["Open/o.stl"]);
    // No space on the disk for its size, as a file that's only in iCloud
    fs::create_dir(library.path("Big")).unwrap();
    let file = fs::File::create(library.path("Big/big.stl")).unwrap();
    file.set_len(5000).unwrap();
    library.look();
    assert_eq!(library.copies("Big/big.stl"), 0);
    library.printed(&["Big/big.stl"]);
    library.rename("Big", "Gifts/Big");
    library.look();
    assert_eq!(library.matched(), ["Gifts/Big/big.stl"]);
}

#[test]
fn deleting_one_of_two_alike_moves_nothing() {
    let mut library = Library::new(&[]);
    library.write("Leo/tag.stl", "the same");
    library.write("Mia/tag.stl", "the same");
    library.look();
    library.printed(&["Mia/tag.stl"]);
    library.remove("Mia");
    library.look();
    assert_eq!(library.matched(), ["Mia/tag.stl"]);
    assert_eq!((library.copies("Mia/tag.stl"), library.copies("Leo/tag.stl")), (1, 1));
}

#[test]
fn a_copy_takes_over_from_what_it_replaced() {
    let mut library = Library::new(&["Hilda/hilda.stl"]);
    library.printed(&["Hilda/hilda.stl"]);
    library.write("Hilda 2/hilda.stl", "Hilda/hilda.stl");
    library.look();
    library.remove("Hilda");
    library.look();
    assert_eq!(library.matched(), ["Hilda 2/hilda.stl"]);
}

#[test]
fn deleting_the_copy_hands_nothing_back() {
    let mut library = Library::new(&["Hilda/hilda.stl"]);
    library.write("Hilda 2/hilda.stl", "Hilda/hilda.stl");
    library.look();
    library.printed(&["Hilda 2/hilda.stl"]);
    library.remove("Hilda 2");
    library.look();
    assert_eq!(library.matched(), ["Hilda 2/hilda.stl"]);
}

#[test]
fn files_that_were_deleted_long_ago_keep_to_themselves() {
    let mut library = Library::new(&[]);
    library.write("A/x.stl", "the same");
    library.write("B/x.stl", "the same");
    library.look();
    library.remove("A");
    // As before the update to this version
    fs::remove_file(library.folder.path().join("data/places.json")).unwrap();
    library.reopen();
    library.look();
    assert_eq!((library.copies("A/x.stl"), library.copies("B/x.stl")), (1, 1));
}

#[test]
fn a_damaged_memory_is_set_aside() {
    let mut library = Library::new(&["A/x.stl"]);
    library.folder.write("data/places.json", "{ typo");
    library.reopen();
    let names = library.folder.names("data");
    assert!(names.iter().any(|name| name.starts_with("places.unreadable-")), "{names:?}");
    assert!(names.iter().any(|name| name == "places.json"), "{names:?}");
}

// ── new and moved projects ──

#[test]
fn a_new_project_can_start_in_a_group() {
    let library = Library::new(&["Gifts/Hilda/h.stl", "Lamp/l.stl"]);
    let made = library.create(json!({"name": "Leo", "group": "Gifts"})).unwrap();
    assert_eq!(made, json!({"id": "Gifts/Leo"}));
    assert_eq!(library.project("Gifts/Leo")["status"], "idea");
    let made = library.create(json!({"name": "Mia", "group": "Gifts", "new_group": "Girls"})).unwrap();
    assert_eq!(made, json!({"id": "Gifts/Girls/Mia"}));
    let made = library.create(json!({"name": "Top", "new_group": "Things"})).unwrap();
    assert_eq!(made, json!({"id": "Things/Top"}));
    for (wrong, why) in [
        (json!({"name": "X", "group": "Lamp"}), "That group no longer exists"),
        (json!({"name": "X", "group": "Nowhere"}), "That group no longer exists"),
        (json!({"name": "X", "group": "../data"}), "That group no longer exists"),
        (json!({"name": "Hilda", "group": "Gifts"}), "There's already a project with that name"),
        (json!({"name": "X", "new_group": "Lamp"}), "There's already a project with that name"),
        (json!({"name": "images", "group": "Gifts"}), "That name is for a folder inside a project"),
        (json!({"name": "X", "group": "Gifts", "new_group": "STL"}), "That name is for a folder inside a project"),
    ] {
        assert_eq!(library.create(wrong.clone()).unwrap_err(), why, "{wrong}");
    }
    assert_eq!(library.folder.names("prints/Gifts"), ["Girls", "Hilda", "Leo"], "nothing was made for those");
}

#[test]
fn a_new_project_is_never_too_deep() {
    let library = Library::new(&["a/b/c/d/e/x.stl"]);
    assert!(library.create(json!({"name": "y", "group": "a/b/c/d"})).is_ok());
    let deeper = library.create(json!({"name": "z", "group": "a/b/c/d", "new_group": "f"}));
    assert_eq!(deeper.unwrap_err(), "That's too many folders deep for printshop to read");
    assert!(!library.path("a/b/c/d/f").exists());
}

#[test]
fn moving_on_the_page_is_off_until_turned_on() {
    let library = Library::new(&["Hilda/h.stl", "Gifts/Other/o.stl"]);
    let moved = library.edit(json!({"project": "Hilda", "group": "Gifts"}));
    assert_eq!(moved.unwrap_err(), "Moving projects is turned off in Settings");
    assert!(library.path("Hilda").is_dir());
}

#[test]
fn a_move_on_the_page_takes_everything_along() {
    let mut library = Library::new(&["Hilda/h.stl", "Hilda/stl/s.stl", "Gifts/Other/o.stl"]);
    library.printed(&["Hilda/h.stl"]);
    library.edit(json!({"project": "Hilda", "notes": "For March"})).unwrap();
    library.allow_moving();
    let moved = library.edit(json!({"project": "Hilda", "group": "Gifts"})).unwrap();
    assert_eq!(moved, json!({"id": "Gifts/Hilda"}));
    assert_eq!(library.project("Gifts/Hilda")["notes"], "For March");
    assert_eq!(library.matched(), ["Gifts/Hilda/h.stl"]);
    assert_eq!(library.copies("Gifts/Hilda/stl/s.stl"), 1);
    let moved = library.edit(json!({"project": "Gifts/Hilda", "group": "", "new_group": "Kept", "name": "Holly"}));
    assert_eq!(moved.unwrap(), json!({"id": "Kept/Holly"}));
    assert_eq!(library.matched(), ["Kept/Holly/h.stl"]);
    let moved = library.edit(json!({"project": "Kept/Holly", "group": ""})).unwrap();
    assert_eq!(moved, json!({"id": "Holly"}));
    assert_eq!(library.matched(), ["Holly/h.stl"]);
}

#[test]
fn a_move_thats_refused_changes_nothing() {
    let library =
        Library::new(&["Hilda/h.stl", "Hilda/1/2/3/x.stl", "Gifts/Hilda/o.stl", "a/b/c/d/e/x.stl", "Lamp/l.stl"]);
    library.allow_moving();
    for (wrong, why) in [
        (json!({"group": "Gifts"}), "There's already a project with that name"),
        (json!({"group": "Lamp"}), "That group no longer exists"),
        (json!({"group": "Hilda"}), "A project can't go inside itself"),
        (json!({"group": "Hilda/1"}), "A project can't go inside itself"),
        (json!({"group": "a/b/c"}), "That's too many folders deep for printshop to read"),
        (json!({"group": "", "new_group": "Lamp"}), "There's already a project with that name"),
    ] {
        let mut change = wrong.clone();
        change["project"] = "Hilda".into();
        assert_eq!(library.edit(change).unwrap_err(), why, "{wrong}");
    }
    assert_eq!(library.folder.names("prints"), ["Gifts", "Hilda", "Lamp", "a"]);
    assert!(library.path("Hilda/1/2/3/x.stl").is_file());
}
