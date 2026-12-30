//! The Ideas collection, with a made-up MakerWorld.

mod support;

use printshop::bambu::Problem;
use printshop::config::Config;
use printshop::ideas::{Collector, Source};
use printshop::projects::ProjectDesk;
use printshop::shared::Shared;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use support::{TestFolder, make_3mf, png};

const LINK: &str = "https://makerworld.bblmw.com/a.3mf?signature";

struct MakerWorld {
    collection: &'static str,
    designs: Vec<Value>,
    /// Whether there are files to be had.
    delivers: bool,
    asked: RefCell<Vec<String>>,
    delivered: Cell<usize>,
}

impl Source for &MakerWorld {
    fn ask(&self, path: &str) -> Result<Value, Problem> {
        self.asked.borrow_mut().push(path.to_owned());
        Ok(if path.ends_with("/listlite") {
            json!({"hits": [{"id": 1, "title": "Default Collection"}, {"id": 2, "title": self.collection}]})
        } else if path.contains("/design/") {
            json!({"defaultInstanceId": 70})
        } else if path.contains("/instance/") {
            assert!(path.contains("/instance/70/f3mf"), "{path}");
            json!({"name": "clicker: v1.3mf", "url": if self.delivers { LINK } else { "" }})
        } else {
            assert!(path.contains("/favorites/2/designs?"), "{path}");
            let offset: usize = path.split_once("&offset=").unwrap().1.parse().unwrap();
            let page: Vec<&Value> = self.designs.iter().skip(offset).take(50).collect();
            json!({"total": self.designs.len(), "hits": page})
        })
    }

    fn picture(&self, address: &str) -> Option<(Vec<u8>, &'static str)> {
        (!address.is_empty()).then(|| (png(), ".png"))
    }

    fn file(&self, address: &str, to: &Path) -> Result<(), String> {
        if address.is_empty() {
            return Err("Bambu gave no link to the file".to_owned());
        }
        assert_eq!(address, LINK);
        self.delivered.set(self.delivered.get() + 1);
        fs::write(to, make_3mf("a", &[])).map_err(|error| error.to_string())
    }

    fn pause(&self) {}
}

fn design(number: u32, title: &str) -> Value {
    json!({"id": number, "title": title, "slug": "potion-clicker", "cover": ""})
}

struct Desk {
    folder: TestFolder,
    shared: Arc<Shared>,
    projects: ProjectDesk,
    site: MakerWorld,
}

impl Desk {
    fn new(designs: Vec<Value>) -> Self {
        let folder = TestFolder::new();
        fs::create_dir(folder.path().join("prints")).unwrap();
        let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
        let config = Config::read(|name| match name {
            "DATA_DIR" => Some(path("data")),
            "PRINTS_DIR" => Some(path("prints")),
            "PRINTS_ON" => Some("1".to_owned()),
            _ => None,
        });
        let shared = Arc::new(Shared::open(&config.as_ref().unwrap().data, drop).unwrap());
        let projects = ProjectDesk::new(&config.unwrap(), shared.clone());
        let site = MakerWorld {
            collection: "Ideas",
            designs,
            delivers: false,
            asked: RefCell::default(),
            delivered: Cell::default(),
        };
        Self { folder, shared, projects, site }
    }

    /// Reads the collection, and returns which projects there are.
    fn sync(&self) -> Vec<String> {
        self.projects.look();
        let data = self.folder.path().join("data");
        Collector { from: &self.site, shared: &self.shared, projects: &self.projects, data: &data }.collect().unwrap();
        self.folder.names("prints")
    }

    fn files(&self, project: &str) -> Vec<String> {
        let names = self.folder.names(&format!("prints/{project}"));
        names.into_iter().filter(|name| name.ends_with(".3mf")).collect()
    }

    fn notes(&self, project: &str) -> Value {
        serde_json::from_str(&self.folder.read(&format!("prints/{project}/project.json"))).unwrap()
    }

    fn ideas(&self) -> Value {
        serde_json::from_str(&self.folder.read("data/ideas.json")).unwrap()
    }

    /// As if that much time had passed since it was last tried.
    fn wait(&self, seconds: f64) {
        let mut ideas = self.ideas();
        for idea in ideas.as_object_mut().unwrap().values_mut().filter(|idea| idea["retry"].is_f64()) {
            idea["retry"] = json!(idea["retry"].as_f64().unwrap() - seconds);
        }
        self.folder.write("data/ideas.json", ideas.to_string());
    }
}

fn clicker() -> Desk {
    Desk::new(vec![design(7, "Potion Clicker")])
}

#[test]
fn models_become_ideas() {
    let mut desk = clicker();
    desk.site.designs[0]["cover"] = json!("https://makerworld.bblmw.com/a.png");
    assert_eq!(desk.sync(), ["Potion Clicker"]);
    let notes = desk.notes("Potion Clicker");
    assert_eq!(notes["status"], "idea");
    assert_eq!(notes["link"], "https://makerworld.com/en/models/7-potion-clicker");
    assert!(desk.folder.names("prints/Potion Clicker").contains(&"makerworld.png".to_owned()));
}

#[test]
fn the_file_follows_once() {
    let mut desk = clicker();
    desk.site.delivers = true;
    desk.sync();
    assert_eq!(desk.files("Potion Clicker"), ["clicker-v1.3mf"]);
    fs::remove_file(desk.folder.path().join("prints/Potion Clicker/clicker-v1.3mf")).unwrap();
    desk.sync();
    assert_eq!((desk.files("Potion Clicker").len(), desk.site.delivered.get()), (0, 1));
    assert!(!desk.folder.names("data").iter().any(|name| name.starts_with(".idea-")));
}

#[test]
fn ideas_from_before_get_their_file_even_when_renamed() {
    let mut desk = Desk::new(vec![]);
    desk.projects.add_idea("Clicker", "https://makerworld.com/en/models/7-potion-clicker", None).unwrap();
    desk.folder.write("data/ideas.json", "{\"7\": \"Potion Clicker\"}");
    desk.site.delivers = true;
    desk.sync();
    assert_eq!(desk.files("Clicker"), ["clicker-v1.3mf"]);
    assert_eq!(desk.ideas(), json!({"7": {"name": "Potion Clicker", "file": true}}));
}

#[test]
fn a_project_with_a_model_is_left_alone() {
    let mut desk = clicker();
    desk.sync();
    desk.folder.write("prints/Potion Clicker/mine.stl", "x");
    desk.site.delivers = true;
    desk.wait(7200.0);
    desk.sync();
    assert_eq!(desk.site.delivered.get(), 0);
    assert_eq!(desk.ideas()["7"]["file"], true);
}

#[test]
fn a_failure_waits_before_trying_again() {
    let mut desk = Desk::new(vec![design(7, "Potion Clicker"), design(8, "Other")]);
    desk.sync(); // 7 fails, and that ends the round
    assert_eq!(desk.site.asked.borrow().iter().filter(|path| path.contains("/f3mf")).count(), 1);
    desk.site.delivers = true;
    desk.sync();
    assert_eq!((desk.files("Potion Clicker").len(), desk.files("Other").len()), (0, 1));
    desk.wait(3700.0);
    desk.sync();
    assert_eq!(desk.files("Potion Clicker"), ["clicker-v1.3mf"]);
}

#[test]
fn it_waits_longer_each_time_up_to_a_day() {
    let desk = clicker();
    let mut waits = Vec::new();
    for _ in 0..7 {
        desk.sync();
        waits.push(((desk.ideas()["7"]["retry"].as_f64().unwrap() - printshop::clock::now().0) / 3600.0).round());
        desk.wait(90_000.0);
    }
    assert_eq!(waits, [1.0, 2.0, 4.0, 8.0, 16.0, 24.0, 24.0]);
}

#[test]
fn a_few_files_at_a_time() {
    let mut desk = Desk::new((1..8).map(|number| design(number, &format!("Thing {number}"))).collect());
    desk.site.delivers = true;
    desk.sync();
    assert_eq!(desk.site.delivered.get(), 5);
    desk.sync();
    assert_eq!(desk.site.delivered.get(), 7);
}

#[test]
fn each_is_added_once() {
    let desk = clicker();
    desk.sync();
    let change = json!({"project": "Potion Clicker", "name": "Clicker", "status": "done"});
    desk.projects.edit(change.as_object().unwrap()).unwrap();
    assert_eq!(desk.sync(), ["Clicker"]);
    fs::remove_file(desk.folder.path().join("data/ideas.json")).unwrap(); // the link in project.json is enough
    assert_eq!(desk.sync(), ["Clicker"]);
}

#[test]
fn a_deleted_project_stays_deleted() {
    let desk = clicker();
    desk.sync();
    fs::remove_dir_all(desk.folder.path().join("prints/Potion Clicker")).unwrap();
    assert!(desk.sync().is_empty());
}

#[test]
fn one_taken_out_of_the_collection_stays() {
    let mut desk = clicker();
    desk.sync();
    desk.site.designs.clear();
    assert_eq!(desk.sync(), ["Potion Clicker"]);
}

#[test]
fn a_name_in_use_is_left_alone() {
    let desk = clicker();
    desk.folder.write("prints/potion clicker/project.json", "{\"status\": \"done\"}");
    assert_eq!(desk.sync(), ["Potion Clicker 2", "potion clicker"]);
    assert_eq!(desk.notes("potion clicker"), json!({"status": "done"}));
}

#[test]
fn every_page_is_read() {
    let desk = Desk::new((1..121).map(|number| design(number, &format!("Thing {number}"))).collect());
    assert_eq!(desk.sync().len(), 120);
}

#[test]
fn only_the_ideas_collection_is_read() {
    let mut desk = clicker();
    desk.site.collection = "Gifts";
    assert!(desk.sync().is_empty());
    desk.site.collection = " IDEAS ";
    assert_eq!(desk.sync(), ["Potion Clicker"]);
}

#[test]
fn nothing_is_asked_until_the_folder_can_be_read() {
    let desk = clicker();
    let data = desk.folder.path().join("data");
    let collector = Collector { from: &desk.site, shared: &desk.shared, projects: &desk.projects, data: &data };
    collector.collect().unwrap(); // it wasn't looked through yet
    fs::rename(desk.folder.path().join("prints"), desk.folder.path().join("away")).unwrap();
    desk.projects.look();
    collector.collect().unwrap();
    assert!(desk.site.asked.borrow().is_empty());
}

#[test]
fn nothing_is_added_while_the_list_of_ideas_is_damaged() {
    let desk = clicker();
    desk.projects.look();
    desk.folder.write("data/ideas.json", "{");
    let data = desk.folder.path().join("data");
    let collector = Collector { from: &desk.site, shared: &desk.shared, projects: &desk.projects, data: &data };
    assert!(collector.collect().is_err());
    assert!(desk.folder.names("prints").is_empty() && desk.folder.read("data/ideas.json") == "{");
    desk.folder.write("data/ideas.json", "{}");
    assert_eq!(desk.sync(), ["Potion Clicker"]);
}
