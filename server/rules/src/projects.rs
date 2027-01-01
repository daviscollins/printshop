//! What's known of the "3D Prints" folder. The files in it are the truth: the program reads them now and then, and this
//! is what it last found, with the copies it keeps of every model.

pub mod edit;
pub mod inside;
pub mod moves;
pub mod names;
pub mod notes;

use crate::json::Object;
use crate::record::{By, Field};
use crate::time::Time;
use inside::Inside;
use names::nfc;
use notes::Notes;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Files that count as models.
const MODELS: [&str; 7] = [".3mf", ".stl", ".step", ".stp", ".obj", ".f3d", ".scad"];
const PICTURES: [&str; 5] = [".png", ".jpg", ".jpeg", ".webp", ".gif"];
const VIDEOS: [&str; 4] = [".mov", ".mp4", ".m4v", ".webm"];

pub const LARGEST_FILE: u64 = 300 << 20;
const LARGEST_STORE: u64 = 2 << 30;
const COPIES_PER_FILE: usize = 15;
/// A file that changed so many seconds ago may not be complete.
const STILL_SAVING: f64 = 8.0;

pub const STATUSES: [&str; 4] = ["idea", "active", "done", "paused"];
pub const RESULTS: [&str; 3] = ["good", "ok", "failed"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Model,
    Picture,
    File,
}

/// Whether it's a picture or video, which have a small copy.
pub fn is_video(name: &str) -> bool {
    VIDEOS.contains(&&*names::ending(name))
}

impl Kind {
    pub fn of(name: &str) -> Self {
        let ending = names::ending(name);
        if MODELS.contains(&&*ending) {
            Kind::Model
        } else if PICTURES.contains(&&*ending) {
            Kind::Picture
        } else {
            Kind::File
        }
    }
}

/// A file as it is in the folder.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct InFolder {
    /// With the folders it's in, inside the project's.
    pub name: String,
    pub size: u64,
    /// When it was changed.
    pub mtime: f64,
    pub kind: Kind,
    /// Its ending, without the point.
    pub ext: String,
    /// It's in iCloud, and not on the Mac.
    pub cloud: bool,
}

/// The files of each project. Those that aren't in one are under "".
pub type Tree = By<Vec<InFolder>>;

/// The project a path is in, or "", and the file's name inside it.
pub fn split_path(path: &str) -> (&str, &str) {
    path.split_once('/').unwrap_or(("", path))
}

/// The names of the projects, for finding the one that a path is in. A project may sit in folders of folders, and one
/// may sit inside another.
#[derive(Clone, Debug, Default)]
pub struct Names(BTreeSet<String>);

impl Names {
    pub fn new(tree: &Tree) -> Self {
        Self(tree.iter().filter(|(project, _)| !project.is_empty()).map(|(project, _)| nfc(project)).collect())
    }

    /// The project a path is in, or "", and the file's name inside it.
    pub fn split<'a>(&self, path: &'a str) -> (&'a str, &'a str) {
        let deepest = path.rmatch_indices('/').find(|(at, _)| self.0.contains(&nfc(&path[..*at])));
        deepest.map_or(("", path), |(at, _)| (&path[..at], &path[at + 1..]))
    }

    /// Whether this is a project's name.
    pub fn has(&self, name: &str) -> bool {
        self.0.contains(&nfc(name))
    }

    /// Whether there are projects inside this folder.
    pub fn has_inside(&self, folder: &str) -> bool {
        let start = nfc(folder) + "/";
        self.0.range(start.clone()..).next().is_some_and(|project| project.starts_with(&start))
    }
}

pub fn join_path(project: &str, name: &str) -> String {
    if project.is_empty() { name.to_owned() } else { format!("{project}/{name}") }
}

/// The path of every file, with what's known of it.
pub fn paths(tree: &Tree) -> impl Iterator<Item = (String, &InFolder)> {
    tree.iter().flat_map(|(project, files)| files.iter().map(move |file| (join_path(project, &file.name), file)))
}

/// What the small copy of a picture goes by. A picture that's replaced gets a new one.
pub fn small_key(path: &str, mtime: f64, size: u64) -> String {
    format!("{:x}", md5::compute(format!("{}|{}|{size}", nfc(path), crate::json::decimal(mtime))))
}

crate::record! {
    /// One copy of a model.
    pub struct Copy {
        /// What it's called in data/saves, which comes from its contents.
        pub sha: String = "sha" or String::new(),
        pub size: f64 = "size" or 0.0,
        pub mtime: f64 = "mtime" or 0.0,
        /// When it was made.
        pub at: Time = "at" or Time(0.0),
    }
}

impl Copy {
    fn new(sha: &str, file: &InFolder, now: Time) -> Self {
        let fields = serde_json::json!({"sha": sha, "size": file.size, "mtime": file.mtime, "at": now.0});
        <Self as Field>::read(&fields).expect("it's an object")
    }
}

crate::record! {
    pub struct Saves {
        /// {path: its copies, the newest last}
        pub files: By<Vec<Copy>> = "files" or By::default(),
    }
}

/// The copies of every save of every model, so saving over a file never loses the old one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Copies {
    pub saves: Saves,
    /// {copy: what was read from it}
    pub models: By<Inside>,
}

impl Copies {
    pub fn of(&self, path: &str) -> &[Copy] {
        self.saves.files.get(path).map_or(&[], Vec::as_slice)
    }

    /// The copy of a file as it is now, if there is one.
    pub fn latest(&self, path: &str) -> Option<&str> {
        self.of(path).last().map(|copy| copy.sha.as_str())
    }

    pub fn has(&self, path: &str, sha: &str) -> bool {
        self.of(path).iter().any(|copy| copy.sha == sha)
    }

    pub fn needs(&self, path: &str, file: &InFolder, now: Time) -> bool {
        if file.kind != Kind::Model || file.cloud || file.size == 0 || file.size > LARGEST_FILE {
            return false;
        }
        match self.of(path).last() {
            None => true,
            Some(last) if last.mtime == file.mtime && last.size == file.size as f64 => false,
            Some(_) => now.0 - file.mtime >= STILL_SAVING,
        }
    }

    /// Notes a copy that was made. `is_there` says which files there are. Returns the path this file had before, if it
    /// was renamed or moved: its copies come along.
    pub fn record(
        &mut self,
        path: &str,
        sha: &str,
        file: &InFolder,
        is_there: impl Fn(&str) -> bool,
        now: Time,
    ) -> Option<String> {
        let files = &mut self.saves.files;
        let mut before = None;
        if files.get(path).is_none() {
            let is_it = |(other, copies): &(&str, &Vec<Copy>)| {
                !is_there(other) && copies.last().is_some_and(|copy| copy.sha == sha)
            };
            before = files.iter().find(is_it).map(|(other, _)| other.to_owned());
            let copies = before.as_ref().and_then(|before| files.remove(before)).unwrap_or_default();
            files.set(path, copies);
        }
        let copies = files.of(path);
        match copies.last_mut().filter(|last| last.sha == sha) {
            Some(last) => (last.size, last.mtime) = (file.size as f64, file.mtime),
            None => copies.push(Copy::new(sha, file, now)),
        }
        before
    }

    /// Takes the copies of what moved along to where it is now. Where that has some already, they're joined, the
    /// oldest first, each once.
    pub fn follow(&mut self, moves: &[(String, String)]) {
        // All are taken off before any is put down, so that one can go where another was
        let taken: Vec<(&str, Vec<Copy>)> =
            moves.iter().filter_map(|(from, to)| Some((to.as_str(), self.saves.files.remove(from)?))).collect();
        for (to, mut copies) in taken {
            for mut copy in self.saves.files.remove(to).unwrap_or_default() {
                if let Some(at) = copies.iter().position(|before| before.sha == copy.sha) {
                    copy.at = copies.remove(at).at;
                }
                copies.push(copy);
            }
            self.saves.files.set(to, copies);
        }
    }

    pub fn rename_project(&mut self, old: &str, new: &str) {
        let renamed = |(path, copies): (&str, &Vec<Copy>)| {
            let rest = path.strip_prefix(old).filter(|rest| rest.starts_with('/'));
            (rest.map_or_else(|| path.to_owned(), |rest| format!("{new}{rest}")), copies.clone())
        };
        self.saves.files = self.saves.files.iter().map(renamed).collect();
    }

    /// Those that are listed for any file.
    pub fn listed(&self) -> BTreeSet<String> {
        self.saves.files.iter().flat_map(|(_, copies)| copies).map(|copy| copy.sha.clone()).collect()
    }

    /// Makes room, and returns the copies that can go. `sizes` are those in data/saves.
    ///
    /// The newest copies of each file stay. If that's still too much, the oldest go, but never a file's latest. A copy
    /// that isn't listed isn't touched: the list itself may have been lost.
    pub fn prune(&mut self, sizes: &BTreeMap<String, u64>) -> Vec<String> {
        let before = self.listed();
        for (_, copies) in self.saves.files.iter_mut() {
            copies.drain(..copies.len().saturating_sub(COPIES_PER_FILE));
        }
        self.drop_oldest(sizes);
        let kept = self.listed();
        self.models.retain(|sha, _| kept.contains(sha));
        before.difference(&kept).cloned().collect()
    }

    fn drop_oldest(&mut self, sizes: &BTreeMap<String, u64>) {
        let listed = self.listed();
        let mut total: u64 = sizes.iter().filter(|(sha, _)| listed.contains(*sha)).map(|(_, size)| size).sum();
        let mut older = Vec::new();
        for (path, copies) in self.saves.files.iter() {
            let but_the_last = &copies[..copies.len().saturating_sub(1)];
            older.extend(but_the_last.iter().map(|copy| (copy.at.0, copy.sha.clone(), path.to_owned())));
        }
        older.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| (&a.1, &a.2).cmp(&(&b.1, &b.2))));
        let mut gone = BTreeSet::new();
        for (_, sha, path) in older {
            if total <= LARGEST_STORE {
                return;
            }
            let copies = self.saves.files.of(&path);
            let latest = copies.len().saturating_sub(1);
            let mut at = 0;
            copies.retain(|copy| {
                at += 1;
                copy.sha != sha || at > latest
            });
            if !self.listed().contains(&sha) && gone.insert(sha.clone()) {
                total -= sizes.get(&sha).copied().unwrap_or(0);
            }
        }
    }

    /// Whether a model still needs the picture that the browser drew of it. An error if there's no such model.
    pub fn needs_picture(&self, sha: &str) -> Result<bool, String> {
        let is_latest = self.saves.files.iter().any(|(_, copies)| copies.last().is_some_and(|copy| copy.sha == sha));
        let inside = self.models.get(sha).filter(|_| is_latest).ok_or("Unknown model")?;
        Ok(!inside.thumb.0)
    }
}

/// What reading the folder brought.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub tree: Tree,
    /// {project: what's written about it}
    pub notes: BTreeMap<String, Notes>,
    /// If there are new ones.
    pub copies: Option<Copies>,
    /// The small copies of pictures that there are.
    pub small: BTreeSet<String>,
    /// Folders with models that are too deep to be read.
    pub deep: Vec<String>,
    /// What to remember, for following what moves.
    pub places: moves::Places,
    /// (where something was, where it is now)
    pub moves: Vec<(String, String)>,
    /// How many ideas were found to be in progress, since they were printed.
    pub started: u64,
}

/// Everything that's known of the folder.
#[derive(Clone, Debug, Default)]
pub struct Projects {
    /// Whether there's a folder to watch.
    pub is_connected: bool,
    /// Whether it was looked through at least once, or tried.
    pub is_ready: bool,
    pub error: String,
    /// It goes up whenever the page would look different.
    pub rev: u64,
    pub tree: Tree,
    pub notes: BTreeMap<String, Notes>,
    pub copies: Copies,
    /// Favorites outside any project, as {name: its copy}. The others are in project.json.
    pub favorites: Object,
    pub small: BTreeSet<String>,
    /// Folders with models that are too deep to be read.
    pub deep: Vec<String>,
    /// None until the folder was looked through once, ever.
    pub places: Option<moves::Places>,
}

impl Projects {
    /// Takes over what was found. Returns whether there are new copies.
    pub fn found(&mut self, found: Found) -> bool {
        let has_copies = found.copies.is_some();
        let hidden_by = |places: &moves::Places| places.projects.clone();
        let is_other = self.places.as_ref().map(hidden_by) != Some(hidden_by(&found.places));
        if has_copies || is_other || found.tree != self.tree || found.notes != self.notes || found.deep != self.deep {
            self.rev += 1;
        }
        self.rev += found.started;
        (self.tree, self.notes, self.small) = (found.tree, found.notes, found.small);
        (self.deep, self.places) = (found.deep, Some(found.places));
        if let Some(copies) = found.copies {
            self.copies = copies;
        }
        (self.is_ready, self.error) = (true, String::new());
        has_copies
    }

    /// Whether a project is hidden only because of where its files were, and has no project.json to say so.
    pub fn is_hidden_by_move(&self, project: &str) -> bool {
        let there = self.notes.get(project).is_some_and(|notes| notes.there);
        !there && self.places.as_ref().is_some_and(|places| places.projects.get(project).is_some_and(|f| f.secret))
    }

    /// Marks a file as a favorite, or takes the mark off, where it isn't project.json that has it. Returns whether that
    /// changed anything.
    pub fn favor(&mut self, path: &str, on: bool) -> bool {
        let (project, name) = (split_path(path).0, nfc(path));
        let sha = self.copies.latest(path).map_or(Value::Null, Value::from);
        let before = self.favorites.clone();
        // A loose file's mark follows it into a project, so taking it off means looking here for both
        self.favorites.retain(|other, theirs| *theirs != sha && (!project.is_empty() || *other != name));
        if project.is_empty() && on {
            self.favorites.insert(name, sha);
        }
        self.favorites != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_split_by_the_project_its_in() {
        let mut tree = Tree::default();
        for project in ["", "Lamp", "Gifts/For Leo/Hilda", "Gifts/For Leo/Hilda/Hat", "Caf\u{e9}"] {
            tree.set(project, Vec::new());
        }
        let names = Names::new(&tree);
        assert_eq!(names.split("Lamp/shade.3mf"), ("Lamp", "shade.3mf"));
        assert_eq!(names.split("Lamp/stl/shade.stl"), ("Lamp", "stl/shade.stl"));
        assert_eq!(names.split("Gifts/For Leo/Hilda/a.3mf"), ("Gifts/For Leo/Hilda", "a.3mf"));
        assert_eq!(names.split("Gifts/For Leo/Hilda/Hat/a.3mf"), ("Gifts/For Leo/Hilda/Hat", "a.3mf"));
        assert_eq!(names.split("Gifts/stray.3mf"), ("", "Gifts/stray.3mf"));
        assert_eq!(names.split("loose.3mf"), ("", "loose.3mf"));
        assert_eq!(names.split("Cafe\u{301}/a.3mf"), ("Cafe\u{301}", "a.3mf"));
        assert!(names.has_inside("Gifts") && names.has_inside("Gifts/For Leo"));
        assert!(!names.has_inside("Lamp") && !names.has_inside("Gift"));
    }
}
