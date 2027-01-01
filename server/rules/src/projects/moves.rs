//! Following what moved. Earlier saves and prints matched by hand are kept by path, so when folders are moved or renamed
//! outside printshop, they have to be found again. specs/019-nested-projects/contracts/moves.md says how.
//!
//! What was there is remembered in data/places.json. A path that's gone can only go to one that holds the same file and
//! was first seen later, so a copy can take over from what it replaced, and deleting a copy hands nothing back.

use super::names::base;
use super::notes::Notes;
use super::{Copies, InFolder, Kind, Names, Tree, join_path};
use crate::record::By;
use crate::time::Time;
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

crate::record! {
    /// A model file as it was last seen.
    pub struct Seen {
        pub size: f64 = "size" or 0.0,
        pub mtime: f64 = "mtime" or 0.0,
        /// When it was first seen at this path.
        pub seen: Time = "seen" or Time(0.0),
    }
}

crate::record! {
    pub struct Folder {
        /// A fingerprint of its project.json, or "".
        pub notes: String = "notes" or String::new(),
        /// Guests didn't see it.
        pub secret: bool = "secret" or false,
    }
}

crate::record! {
    pub struct Places {
        pub files: By<Seen> = "files" or By::default(),
        pub projects: By<Folder> = "projects" or By::default(),
    }
}

impl Seen {
    fn new(size: f64, mtime: f64, seen: Time) -> Self {
        Self { size, mtime, seen, ..Self::default() }
    }
}

impl Folder {
    fn new(notes: String, secret: bool) -> Self {
        Self { notes, secret, ..Self::default() }
    }
}

impl Places {
    /// A project was renamed or moved on the page, so there's nothing to guess.
    pub fn rename_project(&mut self, old: &str, new: &str) {
        let renamed = |path: &str| {
            let rest = path.strip_prefix(old).filter(|rest| rest.is_empty() || rest.starts_with('/'));
            rest.map_or_else(|| path.to_owned(), |rest| format!("{new}{rest}"))
        };
        self.files = self.files.iter().map(|(path, seen)| (renamed(path), seen.clone())).collect();
        self.projects = self.projects.iter().map(|(name, folder)| (renamed(name), folder.clone())).collect();
    }
}

/// What's in the folder now.
pub struct Now<'a> {
    pub tree: &'a Tree,
    /// {project: what's written about it}
    pub notes: &'a BTreeMap<String, Notes>,
    pub copies: &'a Copies,
    /// The paths that earlier saves or matched prints are kept under.
    pub named: &'a BTreeSet<String>,
    /// Folders that couldn't be opened, so nothing in them counts as gone.
    pub unreadable: &'a [String],
    pub time: Time,
}

#[derive(Debug, Default, PartialEq)]
pub struct Followed {
    /// (where something was, where it is now)
    pub moves: Vec<(String, String)>,
    pub places: Places,
}

/// Why a hidden project is hidden, if it isn't its own project.json: the project it's inside, or `MOVED`.
pub const MOVED: &str = "moved";

/// The projects that guests don't see, each with why. "" is its own project.json. `moved` are those without one, which
/// hold what was last seen in a hidden project.
pub fn hidden(notes: &BTreeMap<String, Notes>, moved: impl Fn(&str) -> bool) -> BTreeMap<String, String> {
    let mut hidden: BTreeMap<String, String> = BTreeMap::new();
    // One comes before those inside it
    for (project, about) in notes {
        let outer =
            || project.match_indices('/').map(|(at, _)| &project[..at]).find(|outer| hidden.contains_key(*outer));
        let why = if about.is_on("secret") || !about.bad.is_empty() {
            Some(String::new())
        } else if let Some(outer) = outer() {
            Some(outer.to_owned())
        } else {
            (!about.there && moved(project)).then(|| MOVED.to_owned())
        };
        if let Some(why) = why {
            hidden.insert(project.clone(), why);
        }
    }
    hidden
}

/// A file that's there now.
struct Present<'a> {
    file: &'a InFolder,
    project: &'a str,
    seen: Time,
}

/// One that was there and isn't, but is still named.
struct Gone<'a> {
    path: &'a str,
    was: &'a Seen,
}

/// The copy of each path as it was last, by what's in it.
type Contents<'a> = HashMap<&'a str, &'a str>;

/// The same file: by what's in it, or if that isn't known of both, by name, size and time.
fn is_same(contents: &Contents, path: &str, size: f64, mtime: f64, other: &str, there: &InFolder) -> bool {
    match (contents.get(path), contents.get(other)) {
        (Some(sha), Some(its)) => sha == its,
        _ => base(path) == base(other) && size == there.size as f64 && mtime == there.mtime,
    }
}

/// How many folder names two paths share at their start and their end.
fn shared(one: &str, other: &str) -> usize {
    let (one, other): (Vec<&str>, Vec<&str>) = (one.split('/').collect(), other.split('/').collect());
    let start = one.iter().zip(&other).take_while(|(a, b)| a == b).count();
    let end = one.iter().rev().zip(other.iter().rev()).take_while(|(a, b)| a == b).count();
    start + end
}

fn fingerprint(notes: Option<&Notes>) -> String {
    let written = notes.filter(|notes| notes.there && notes.bad.is_empty());
    written.map_or_else(String::new, |notes| {
        format!("{:x}", md5::compute(Value::Object(notes.fields.clone()).to_string()))
    })
}

/// What moved since `before`, and what to remember now. Without a `before` nothing is followed.
pub fn follow(before: Option<&Places>, now: &Now) -> Followed {
    let names = Names::new(now.tree);
    let was: HashMap<&str, &Seen> = before.map(|places| places.files.iter().collect()).unwrap_or_default();
    let folders: HashMap<&str, &Folder> = before.map(|places| places.projects.iter().collect()).unwrap_or_default();

    let mut present: BTreeMap<String, Present> = BTreeMap::new();
    for (project, files) in now.tree.iter() {
        for file in files.iter().filter(|file| file.kind == Kind::Model) {
            let path = join_path(project, &file.name);
            let seen = was.get(path.as_str()).map_or(now.time, |was| was.seen);
            present.insert(path, Present { file, project, seen });
        }
    }
    let is_unread = |path: &str| {
        now.unreadable.iter().any(|folder| path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/')))
    };
    let gone: Vec<Gone> = before
        .into_iter()
        .flat_map(|places| places.files.iter())
        .filter(|(path, _)| !present.contains_key(*path) && now.named.contains(*path) && !is_unread(path))
        .map(|(path, was)| Gone { path, was })
        .collect();

    let mut contents = Contents::new();
    let has_new = before.is_some() && names_new(&present, &folders, now);
    if !gone.is_empty() || has_new {
        let latest = now.copies.saves.files.iter().filter_map(|(path, copies)| Some((path, copies.last()?)));
        contents = latest.map(|(path, copy)| (path, copy.sha.as_str())).collect();
    }

    let moves = match before {
        Some(before) => pair(before, now, &names, &present, &gone, &contents),
        None => Vec::new(),
    };

    // ── what's hidden ──

    let by_notes = hidden(now.notes, |_| false);
    let stayed_hidden = |project: &str| folders.get(project).is_some_and(|folder| folder.secret);
    let is_written = |project: &str| now.notes.get(project).is_some_and(|notes| notes.there);
    let mut moved: BTreeSet<&str> =
        now.notes.keys().map(String::as_str).filter(|project| !is_written(project) && stayed_hidden(project)).collect();
    if has_new {
        // Files of hidden projects, as they are or were
        let old_names = before.map(|places| names_of(&places.projects)).unwrap_or_default();
        let here = present.iter().filter(|(_, it)| by_notes.contains_key(it.project) || moved.contains(it.project));
        let here = here.map(|(path, it)| (path.as_str(), it.file.size as f64, it.file.mtime, it.seen));
        let away = gone.iter().filter(|gone| stayed_hidden(old_names.split(gone.path).0));
        let away = away.map(|gone| (gone.path, gone.was.size, gone.was.mtime, gone.was.seen));
        let secrets: Vec<(&str, f64, f64, Time)> = here.chain(away).collect();
        for project in now.notes.keys().map(String::as_str).filter(|project| !is_written(project)) {
            let files: Vec<(&str, &Present)> =
                present.iter().filter(|(_, it)| it.project == project).map(|(path, it)| (path.as_str(), it)).collect();
            // Only a folder that came after what it holds: one that was there already is left as it was
            let takes_after = |&(path, size, mtime, seen): &(&str, f64, f64, Time)| {
                files.iter().all(|(_, it)| it.seen.0 > seen.0)
                    && files.iter().any(|(other, it)| is_same(&contents, path, size, mtime, other, it.file))
            };
            if !files.is_empty() && secrets.iter().any(takes_after) {
                moved.insert(project);
            }
        }
    }
    let hidden = hidden(now.notes, |project| moved.contains(project));

    // ── what to remember ──

    let left: HashSet<&str> = moves.iter().map(|(from, _)| from.as_str()).collect();
    let mut files: Vec<(String, Seen)> = present
        .iter()
        .map(|(path, it)| {
            let seen = Seen::new(it.file.size as f64, it.file.mtime, it.seen);
            (path.clone(), seen)
        })
        .collect();
    let mut still_there: BTreeSet<&str> = BTreeSet::new();
    let old_names = before.map(|places| names_of(&places.projects)).unwrap_or_default();
    for (path, was) in before.into_iter().flat_map(|places| places.files.iter()) {
        let is_kept =
            !present.contains_key(path) && !left.contains(path) && (now.named.contains(path) || is_unread(path));
        if is_kept {
            files.push((path.to_owned(), was.clone()));
            still_there.insert(old_names.split(path).0);
        }
    }
    let mut projects: Vec<(String, Folder)> = now
        .tree
        .iter()
        .filter(|(project, _)| !project.is_empty())
        .map(|(project, _)| {
            let folder = Folder::new(fingerprint(now.notes.get(project)), hidden.contains_key(project));
            (project.to_owned(), folder)
        })
        .collect();
    for (project, folder) in before.into_iter().flat_map(|places| places.projects.iter()) {
        if still_there.contains(project) && now.tree.get(project).is_none() {
            projects.push((project.to_owned(), folder.clone()));
        }
    }
    Followed {
        moves,
        places: Places {
            files: files.into_iter().collect(),
            projects: projects.into_iter().collect(),
            ..Places::default()
        },
    }
}

/// Whether there's a project without notes that wasn't hidden before, but may now have to be.
fn names_new(present: &BTreeMap<String, Present>, folders: &HashMap<&str, &Folder>, now: &Now) -> bool {
    let may_be_new = |project: &str| {
        !now.notes.get(project).is_some_and(|notes| notes.there)
            && !folders.get(project).is_some_and(|folder| folder.secret)
    };
    folders.values().any(|folder| folder.secret)
        && present.values().any(|it| it.seen == now.time && !it.project.is_empty() && may_be_new(it.project))
}

fn names_of(projects: &By<Folder>) -> Names {
    Names(projects.iter().map(|(project, _)| super::names::nfc(project)).collect())
}

/// How alike two projects are: the same notes, files of the same names, files, and folder names in their paths.
type Alike = (bool, usize, usize, usize);

/// Which gone path goes where. Each goes to one path at most, and gets one at most.
fn pair(
    before: &Places,
    now: &Now,
    names: &Names,
    present: &BTreeMap<String, Present>,
    gone: &[Gone],
    contents: &Contents,
) -> Vec<(String, String)> {
    let old_names = names_of(&before.projects);
    // Where each could go
    let found: Vec<Vec<&str>> = gone
        .iter()
        .map(|it| {
            let takes = |(path, there): &(&String, &Present)| {
                there.seen.0 > it.was.seen.0 && is_same(contents, it.path, it.was.size, it.was.mtime, path, there.file)
            };
            present.iter().filter(takes).map(|(path, _)| path.as_str()).collect()
        })
        .collect();

    // Projects first
    let mut alike: BTreeMap<(&str, &str), Alike> = BTreeMap::new();
    for (it, candidates) in gone.iter().zip(&found) {
        let (from, name) = old_names.split(it.path);
        let mut counted: BTreeMap<&str, bool> = BTreeMap::new();
        for candidate in candidates {
            let (to, its_name) = names.split(candidate);
            *counted.entry(to).or_default() |= name == its_name;
        }
        for (to, has_name) in counted.into_iter().filter(|(to, _)| !from.is_empty() && !to.is_empty()) {
            let notes = before.projects.get(from).map(|folder| folder.notes.as_str()).unwrap_or_default();
            let is_written_same = !notes.is_empty() && notes == fingerprint(now.notes.get(to));
            let score = alike.entry((from, to)).or_insert((is_written_same, 0, 0, shared(from, to)));
            score.1 += usize::from(has_name);
            score.2 += 1;
        }
    }
    let mut alike: Vec<((&str, &str), Alike)> = alike.into_iter().collect();
    alike.sort_by_key(|(pair, score)| (Reverse(*score), *pair));
    let mut goes_to: BTreeMap<&str, &str> = BTreeMap::new();
    let mut taken_projects: BTreeSet<&str> = BTreeSet::new();
    for ((from, to), _) in alike {
        if !goes_to.contains_key(from) && taken_projects.insert(to) {
            goes_to.insert(from, to);
        }
    }

    let mut moves: Vec<(String, String)> = Vec::new();
    let mut taken: HashSet<&str> = HashSet::new();
    let mut has_gone: HashSet<&str> = HashSet::new();
    for (it, candidates) in gone.iter().zip(&found) {
        let (from, name) = old_names.split(it.path);
        let Some(to) = goes_to.get(from) else { continue };
        let best = candidates
            .iter()
            .filter(|path| !taken.contains(*path) && names.split(path).0 == *to)
            .max_by_key(|path| (names.split(path).1 == name, shared(it.path, path), Reverse(**path)));
        if let Some(path) = best {
            taken.insert(path);
            has_gone.insert(it.path);
            moves.push((it.path.to_owned(), (*path).to_owned()));
        }
    }

    // Then each file that's left
    let mut rest: Vec<((bool, usize), &str, &str)> = Vec::new();
    for (it, candidates) in gone.iter().zip(&found).filter(|(it, _)| !has_gone.contains(it.path)) {
        for path in candidates.iter().filter(|path| !taken.contains(*path)) {
            rest.push(((base(it.path) == base(path), shared(it.path, path)), it.path, path));
        }
    }
    rest.sort_by_key(|(score, from, to)| (Reverse(*score), *from, *to));
    for (_, from, to) in rest {
        if !has_gone.contains(from) && taken.insert(to) {
            has_gone.insert(from);
            moves.push((from.to_owned(), to.to_owned()));
        }
    }
    moves.sort();
    moves
}
