//! What /api/projects sends: every project with its files, put together from what's in the folder, what's written about
//! it, the copies, and what was printed.

use crate::ids::PrinterId;
use crate::json::Object;
use crate::pattern::Look;
use crate::prints::{FINISHED, Model3d, Print, match_file};
use crate::projects::inside::{self, Inside};
use crate::projects::moves;
use crate::projects::names::{file_labels, group, nfc};
use crate::projects::notes::{Notes, about};
use crate::projects::{Found, InFolder, Kind, Names, Projects, RESULTS, is_video, join_path, small_key};
use crate::record::{By, Field};
use crate::shop::Shop;
use crate::spools::SpoolState;
use crate::values::is_something;
use crate::view::state::SpoolShown;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const LATEST_PRINTS: usize = 12;
/// How far apart two colors can be, in RGB, and still count as the same filament.
const SIMILAR_COLOR: f64 = 75.0;
const LONGEST_BY: usize = 40; // letters

crate::patterns! {
    WEB_LINK = "^https?://";
    COLOR = "^#[0-9A-F]{6}$";
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct View {
    pub on: bool,
    pub ready: bool,
    pub rev: u64,
    pub error: String,
    pub projects: Vec<Project>,
    /// Files that aren't in any project.
    pub loose: Vec<File>,
    /// The latest prints that aren't known to be of any file.
    pub prints: Vec<Printed>,
    /// How many files are only in iCloud.
    pub cloud: usize,
    /// Folders with models that are too deep to be read.
    pub deep: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Project {
    pub id: String,
    pub status: String,
    pub notes: String,
    pub link: String,
    /// Why its notes can't be read, or "".
    pub bad: Cow<'static, str>,
    /// Guests don't see it.
    pub secret: bool,
    /// Why, if it isn't its own project.json: the project it's inside, or "moved". Guests don't get it.
    pub hidden_by: String,
    pub favorite: bool,
    pub pieces: Vec<Piece>,
    /// Those that aren't models.
    pub files: Vec<File>,
    /// The copy whose picture shows inside the drawer.
    pub cover: Option<String>,
    /// The picture that the owner chose.
    pub photo: Option<Shot>,
    pub picture: Option<String>,
    pub mtime: f64,
    /// How many models it has.
    pub count: usize,
    pub printing: bool,
    /// A spool that read empty made it through.
    pub won: bool,
    /// When it was last printed.
    pub printed: f64,
    pub removed: Vec<Removed>,
}

/// Something that's printed, in all its versions.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Piece {
    pub name: String,
    /// The one marked to print, then the newest.
    pub files: Vec<File>,
    /// The path of the one that stands for it.
    pub front: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct File {
    #[serde(flatten)]
    pub there: InFolder,
    pub path: String,
    /// Its copy.
    pub sha: Option<String>,
    /// Whether there's a picture of it.
    pub thumb: bool,
    pub plates: i64,
    pub names: Vec<String>,
    pub meta: Object,
    pub settings: Object,
    pub filaments: Vec<Filament>,
    pub saves: Vec<Saved>,
    pub note: String,
    pub result: String,
    pub by: String,
    pub part: String,
    pub pinned: bool,
    pub drawer: bool,
    pub favorite: bool,
    pub prints: Vec<Printed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<Shot>,
    #[serde(flatten)]
    pub in_piece: Option<InPiece>,
}

/// What a model is within its piece.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InPiece {
    pub label: String,
    pub changes: Option<Changes>,
    /// The one to print.
    pub current: bool,
}

/// What's different from the one before it.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Changes {
    pub than: String,
    pub list: Vec<[String; 3]>,
}

/// An earlier copy.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Saved {
    pub sha: String,
    pub mtime: f64,
    pub size: f64,
}

/// A file that's gone, but has a copy.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Removed {
    pub name: String,
    pub sha: String,
    pub mtime: f64,
}

/// A picture, or a still from a video.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Shot {
    pub path: String,
    pub key: String,
    /// Whether there's a small copy already.
    pub small: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Printed {
    pub id: String,
    pub name: String,
    pub started: f64,
    pub ended: Option<f64>,
    pub result: String,
    pub used: Option<Value>,
    pub printer: PrinterId,
    pub won: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Filament {
    #[serde(flatten)]
    pub filament: Object,
    /// None if it can't be told, and `null` if there's nothing like it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub have: Option<Option<Stock>>,
}

/// The spool that's most like what a file needs.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Stock {
    pub id: String,
    pub color: String,
    pub hex: Vec<String>,
    /// On all spools of it that are here.
    pub left: f64,
    pub loaded: String,
    pub ordered: bool,
}

/// What's looked at of a spool.
#[derive(Clone, Debug)]
pub struct Spool {
    id: String,
    line: String,
    color: String,
    hex: Vec<String>,
    left: f64,
    state: SpoolState,
    loaded: String,
}

impl Spool {
    /// `look` is what the owner says it looks like.
    pub fn read(fields: &Object, look: Option<&Value>, loaded: &str) -> Self {
        let text = |name: &str| fields.get(name).and_then(Value::as_str).unwrap_or_default().to_owned();
        let hex = |value: &Value| Vec::<String>::read(value).filter(|hex| !hex.is_empty());
        let seen = look.and_then(|look| look.get("hex")).and_then(hex);
        Self {
            id: text("id"),
            line: text("line"),
            color: text("color"),
            hex: seen.or_else(|| fields.get("hex").and_then(hex)).unwrap_or_default(),
            left: fields.get("left").and_then(Value::as_f64).unwrap_or_default(),
            state: fields.get("state").and_then(SpoolState::read).unwrap_or(SpoolState::Open),
            loaded: loaded.to_owned(),
        }
    }
}

impl From<&SpoolShown> for Spool {
    fn from(shown: &SpoolShown) -> Self {
        Self::read(&shown.fields, shown.look.as_ref(), &shown.loaded)
    }
}

impl Shop {
    /// None if there's no folder.
    pub fn view_projects(&self, spools: &[SpoolShown]) -> Option<View> {
        let spools: Vec<Spool> = spools.iter().map(Spool::from).collect();
        self.projects.is_connected.then(|| Viewer::new(&self.projects, &self.prints.0, &spools).view())
    }

    /// {print: the file it was}
    pub fn files_of<'a>(
        &self,
        prints: impl IntoIterator<Item = (String, Option<&'a Print>, &'a str, f64)>,
    ) -> By<String> {
        if !self.projects.is_connected {
            return By::default();
        }
        let viewer = Viewer::new(&self.projects, &[], &[]);
        let file_of = |(key, print, name, at): (String, Option<&Print>, &str, f64)| {
            Some((key, viewer.file_of(print, name, at)?.to_owned()))
        };
        prints.into_iter().filter_map(file_of).collect()
    }

    /// The ideas that were printed, and so are in progress. One that was made an idea again by hand waits for a new
    /// print.
    pub fn printed_ideas(&self, found: &Found) -> Vec<String> {
        let Found { tree, notes, copies, .. } = found;
        let is_idea = |project: &str| notes.get(project).is_some_and(|notes| notes.status() == "idea");
        if !tree.iter().any(|(project, _)| is_idea(project)) {
            return Vec::new();
        }
        let copies = copies.as_ref().unwrap_or(&self.projects.copies).clone();
        let projects = Projects { tree: tree.clone(), copies, ..Projects::default() };
        let names = Names::new(tree);
        let viewer = Viewer::new(&projects, &self.prints.0, &[]);
        let mut latest: BTreeMap<&str, f64> = BTreeMap::new();
        for (path, prints) in viewer.prints_of.iter() {
            let project = names.split(path).0;
            for print in prints.iter().filter(|_| is_idea(project)) {
                let last = latest.entry(project).or_default();
                *last = last.max(print.started);
            }
        }
        let since = |project: &str| notes[project].fields.get("idea_again").and_then(Value::as_f64).unwrap_or(0.0);
        latest.into_iter().filter(|(project, at)| *at > since(project)).map(|(project, _)| project.to_owned()).collect()
    }
}

struct Viewer<'a> {
    projects: &'a Projects,
    spools: &'a [Spool],
    /// Every copy of a file that's there or was, since looking each up in the list would take long.
    copies: HashMap<&'a str, &'a [crate::projects::Copy]>,
    inside: HashMap<&'a str, &'a Inside>,
    models: Vec<Model3d>,
    prints_of: HashMap<String, Vec<Printed>>,
    unknown: Vec<Printed>,
}

impl<'a> Viewer<'a> {
    fn new(projects: &'a Projects, prints: &[Print], spools: &'a [Spool]) -> Self {
        let copies = projects.copies.saves.files.iter().map(|(path, copies)| (path, copies.as_slice())).collect();
        let inside = projects.copies.models.iter().collect();
        let mut viewer = Self {
            projects,
            spools,
            copies,
            inside,
            models: Vec::new(),
            prints_of: HashMap::new(),
            unknown: Vec::new(),
        };
        let there = crate::projects::paths(&projects.tree).filter(|(_, file)| file.kind == Kind::Model);
        viewer.models = there
            .map(|(path, file)| {
                let inside = viewer.inside_of(&path);
                let title = |name| inside.and_then(|inside| inside.meta.get(name)).map(String::as_str);
                let titles = [title("title").unwrap_or_default(), title("profiletitle").unwrap_or_default()];
                Model3d::new(&path, file.mtime, titles, inside.map_or(0, |inside| inside.plates))
            })
            .collect();
        for print in prints {
            let shown = Printed::new(print);
            match viewer.file_of(Some(print), &print.name, print.started.0).map(str::to_owned) {
                Some(path) => viewer.prints_of.entry(path).or_default().push(shown),
                None if print.file.0.is_none() => viewer.unknown.push(shown),
                None => {}
            }
        }
        viewer
    }

    fn latest(&self, path: &str) -> Option<&'a str> {
        self.copies.get(path)?.last().map(|copy| copy.sha.as_str())
    }

    /// What was read from a file when it was copied.
    fn inside_of(&self, path: &str) -> Option<&'a Inside> {
        self.inside.get(self.latest(path)?).copied()
    }

    /// Which of the files here a print was: the one chosen by hand on the page, or else by its name.
    fn file_of(&self, print: Option<&Print>, name: &str, started: f64) -> Option<&str> {
        match print.and_then(|print| print.file.0.as_deref()) {
            Some(chosen) => self.models.iter().map(|model| model.path.as_str()).find(|path| *path == chosen),
            None => match_file(name, started, &self.models),
        }
    }

    fn view(mut self) -> View {
        let mut removed = self.removed();
        let tree = &self.projects.tree;
        let hidden = moves::hidden(&self.projects.notes, |project| self.projects.is_hidden_by_move(project));
        let latest = self.unknown.len().saturating_sub(LATEST_PRINTS);
        let prints = self.unknown.split_off(latest).into_iter().rev().collect();
        View {
            on: true,
            ready: self.projects.is_ready,
            rev: self.projects.rev,
            error: self.projects.error.clone(),
            projects: tree
                .iter()
                .filter(|(project, _)| !project.is_empty())
                .map(|(project, files)| {
                    let removed = removed.remove(project).unwrap_or_default();
                    self.project(project, files, removed, hidden.get(project).map_or("", String::as_str))
                })
                .collect(),
            loose: tree.get("").into_iter().flatten().map(|file| self.file("", file, None)).collect(),
            prints,
            cloud: crate::projects::paths(tree).filter(|(_, file)| file.cloud).count(),
            deep: self.projects.deep.clone(),
        }
    }

    /// Of each project, the files that are gone but have a copy.
    fn removed(&self) -> HashMap<&'a str, Vec<Removed>> {
        let there: BTreeSet<String> = crate::projects::paths(&self.projects.tree).map(|(path, _)| path).collect();
        let mut removed: HashMap<&str, Vec<Removed>> = HashMap::new();
        let names = Names::new(&self.projects.tree);
        for (path, copies) in self.projects.copies.saves.files.iter() {
            let (project, name) = names.split(path);
            if let Some(latest) = copies.last()
                && !project.is_empty()
                && !name.is_empty()
                && !there.contains(path)
            {
                let gone = Removed { name: name.to_owned(), sha: latest.sha.clone(), mtime: latest.mtime };
                removed.entry(project).or_default().push(gone);
            }
        }
        removed
    }

    fn file(&self, project: &str, there: &InFolder, notes: Option<&Object>) -> File {
        let path = join_path(project, &there.name);
        let name = nfc(&there.name);
        let copies = self.copies.get(path.as_str()).copied().unwrap_or_default();
        let sha = self.latest(&path);
        let nothing = Inside::default();
        let inside = self.inside_of(&path).unwrap_or(&nothing);
        let about = notes.and_then(|notes| about(notes, &name));
        let text = |field: &str| about.and_then(|about| about.get(field)?.as_str()).unwrap_or_default().to_owned();
        let is_on = |field: &str| about.is_some_and(|about| is_something(about.get(field)));
        let favorites = &self.projects.favorites;
        // A loose file that was moved in Finder is found again by its contents
        let is_favorite = is_on("favorite")
            || project.is_empty() && favorites.contains_key(&name)
            || sha.is_some_and(|sha| favorites.values().any(|favorite| favorite == sha));
        let setting = |name: &str| {
            let value = inside.settings.get(name).filter(|value| !value.is_empty())?;
            Some((name.to_owned(), value.as_str().into()))
        };
        let result = text("result");
        let mut prints = self.prints_of.get(&path).cloned().unwrap_or_default();
        prints.reverse();
        let filament = |filament: &inside::Filament| Filament {
            filament: filament.write(),
            have: find_stock(&filament.line, &filament.hex, self.spools),
        };
        File {
            there: there.clone(),
            sha: sha.map(str::to_owned),
            thumb: inside.thumb.0,
            plates: inside.plates,
            names: inside.names.clone(),
            meta: inside.meta.iter().map(|(name, value)| (name.to_owned(), value.as_str().into())).collect(),
            settings: ["layer_height", "printer_model"].into_iter().filter_map(setting).collect(),
            filaments: inside.filaments.iter().map(filament).collect(),
            saves: copies[..copies.len().saturating_sub(1)]
                .iter()
                .rev()
                .map(|copy| Saved { sha: copy.sha.clone(), mtime: copy.mtime, size: copy.size })
                .collect(),
            note: text("note"),
            result: if RESULTS.contains(&&*result) { result } else { String::new() },
            by: text("by").chars().take(LONGEST_BY).collect(),
            part: text("part"),
            pinned: is_on("current"),
            drawer: is_on("drawer"),
            favorite: is_favorite,
            prints,
            shot: None,
            in_piece: None,
            path,
        }
    }

    /// `hidden_by` is what else than its own project.json hides it, or "".
    fn project(&self, id: &str, files: &[InFolder], removed: Vec<Removed>, hidden_by: &str) -> Project {
        let nothing = Notes::default();
        let notes = self.projects.notes.get(id).unwrap_or(&nothing);
        let mut files: Vec<File> = files.iter().map(|file| self.file(id, file, Some(&notes.fields))).collect();
        for file in &mut files {
            let has_shot = match file.there.kind {
                Kind::Picture => true,
                Kind::File => is_video(&file.there.name),
                Kind::Model => false,
            };
            if has_shot {
                let key = small_key(&file.path, file.there.mtime, file.there.size);
                let small = self.projects.small.contains(&key);
                file.shot = Some(Shot { path: file.path.clone(), key, small });
            }
        }
        let mtime = files.iter().map(|file| file.there.mtime).fold(0.0, f64::max);
        let (models, others): (Vec<File>, Vec<File>) =
            files.into_iter().partition(|file| file.there.kind == Kind::Model);
        let pictures: Vec<&File> = others.iter().filter(|file| file.there.kind == Kind::Picture).collect();
        let text = |name: &str| notes.fields.get(name).and_then(Value::as_str).unwrap_or_default();
        let pieces = self.pieces(&models);
        let cover = choose_cover(&models, &pieces).and_then(|file| file.sha.clone());
        let chosen = nfc(text("photo"));
        let prints = || models.iter().flat_map(|file| &file.prints);
        let finished = prints().filter(|print| print.result == FINISHED).filter_map(|print| print.ended);
        Project {
            id: id.to_owned(),
            status: match notes.status() {
                status @ ("idea" | "done" | "paused") => status.to_owned(),
                _ => "active".to_owned(),
            },
            notes: text("notes").to_owned(),
            link: web_link(notes.fields.get("link")).to_owned(),
            bad: notes.bad.into(),
            secret: notes.is_on("secret") || !hidden_by.is_empty(),
            hidden_by: hidden_by.to_owned(),
            favorite: notes.is_on("favorite"),
            photo: pictures.iter().find(|file| nfc(&file.there.name) == chosen).and_then(|file| file.shot.clone()),
            picture: pictures.first().filter(|_| cover.is_none()).map(|file| file.path.clone()),
            cover,
            mtime,
            count: models.len(),
            printing: prints().any(|print| print.ended.is_none_or(|ended| ended == 0.0)),
            won: prints().any(|print| print.won),
            printed: finished.fold(0.0, f64::max),
            pieces,
            files: others,
            removed,
        }
    }

    /// What the project is made of: each piece with its files, and the latest one to change first. In a piece, the file
    /// marked to print is first, then the newest.
    fn pieces(&self, models: &[File]) -> Vec<Piece> {
        let listed: Vec<(&str, &str)> = models.iter().map(|file| (&*file.there.name, &*file.part)).collect();
        let mut by_piece: Vec<(String, Vec<File>)> = Vec::new();
        for (file, piece) in models.iter().zip(sort_files(&listed)) {
            match by_piece.iter_mut().find(|(name, _)| *name == piece) {
                Some((_, files)) => files.push(file.clone()),
                None => by_piece.push((piece, vec![file.clone()])),
            }
        }
        let mut pieces: Vec<Piece> = by_piece.into_iter().map(|(name, files)| self.piece(name, files)).collect();
        let changed = |piece: &Piece| piece.files.iter().map(|file| file.there.mtime).fold(0.0, f64::max);
        pieces.sort_by(|a, b| changed(b).total_cmp(&changed(a)));
        pieces
    }

    fn piece(&self, name: String, mut files: Vec<File>) -> Piece {
        files.sort_by(|a, b| a.there.mtime.total_cmp(&b.there.mtime));
        let names: Vec<&str> = files.iter().map(|file| &*file.there.name).collect();
        let labels = file_labels(&names, &name);
        let mut before: Option<(String, Option<&Inside>)> = None;
        for (file, label) in files.iter_mut().zip(labels) {
            let inside = self.inside_of(&file.path);
            let list = match (&before, inside) {
                (Some((_, Some(before))), Some(inside)) => inside::changes(before, inside),
                _ => Vec::new(),
            };
            let than = before.map(|(label, _)| label).unwrap_or_default();
            let changes = (!list.is_empty()).then_some(Changes { than, list });
            file.in_piece = Some(InPiece { label: label.clone(), changes, current: false });
            before = Some((label, inside));
        }
        files.reverse();
        let marked = if files.len() > 1 { files.iter().position(|file| file.pinned) } else { None };
        if let Some(at) = marked {
            let mut file = files.remove(at);
            if let Some(in_piece) = &mut file.in_piece {
                in_piece.current = true;
            }
            files.insert(0, file);
        }
        let front = choose_front(&files).map(|file| file.path.clone()).unwrap_or_default();
        Piece { name, files, front }
    }
}

/// The piece that each of a project's models is in. They're given with their name and the piece they were put in, or "".
pub fn sort_files(models: &[(&str, &str)]) -> Vec<String> {
    let names: Vec<&str> = models.iter().map(|(name, _)| *name).collect();
    let pieces = group(&names, &models.iter().copied().filter(|(_, part)| !part.is_empty()).collect());
    names.into_iter().map(|name| pieces[name].clone()).collect()
}

/// project.json can be edited by hand, so only a real web address gets to the page.
pub fn web_link(link: Option<&Value>) -> &str {
    link.and_then(Value::as_str).filter(|link| WEB_LINK.is_in(link)).unwrap_or_default()
}

/// The file that stands for its piece: the one marked to print, or else the newest that didn't fail.
pub fn choose_front(files: &[File]) -> Option<&File> {
    let is_current = |file: &File| file.in_piece.as_ref().is_some_and(|in_piece| in_piece.current);
    files.iter().find(|file| is_current(file) || file.result != "failed").or(files.first())
}

/// The model whose picture shows inside the drawer: the chosen one, or else the front of the newest piece.
pub fn choose_cover<'a>(models: &'a [File], pieces: &'a [Piece]) -> Option<&'a File> {
    let chosen = models.iter().filter(|file| file.drawer);
    let fronts = pieces.iter().flat_map(|piece| piece.files.iter().filter(|file| file.path == piece.front));
    chosen.chain(fronts).chain(models).find(|file| file.thumb)
}

/// Is there filament for this in the library? The same material, in the closest color.
pub fn find_stock(line: &str, hex: &str, spools: &[Spool]) -> Option<Option<Stock>> {
    if !COLOR.is_in(hex) {
        return None;
    }
    let line = line.to_lowercase();
    let rank = |spool: &Spool| {
        let distance = color_distance(hex, spool.hex.first()?);
        let is_like = spool.state != SpoolState::Finished && spool.line.to_lowercase() == line;
        // Here before on its way, then close colors, then loaded ones, then the fullest
        let steps = (distance / 12.0).round_ties_even() as i64;
        (is_like && distance <= SIMILAR_COLOR)
            .then_some(((spool.state == SpoolState::Ordered, steps, spool.loaded.is_empty()), -spool.left))
    };
    let ranked = spools.iter().filter_map(|spool| Some((rank(spool)?, spool)));
    let best = ranked.min_by(|(a, _), (b, _)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let Some((_, best)) = best else { return Some(None) };
    let is_same = |spool: &&Spool| {
        (&spool.line, &spool.color) == (&best.line, &best.color)
            && !matches!(spool.state, SpoolState::Finished | SpoolState::Ordered)
    };
    Some(Some(Stock {
        id: best.id.clone(),
        color: if best.color.is_empty() { &best.line } else { &best.color }.clone(),
        hex: best.hex.clone(),
        left: spools.iter().filter(is_same).map(|spool| spool.left).sum(),
        loaded: best.loaded.clone(),
        ordered: best.state == SpoolState::Ordered,
    }))
}

pub fn color_distance(a: &str, b: &str) -> f64 {
    let channel = |color: &str, at: usize| {
        color.get(at..at + 2).and_then(|part| i64::from_str_radix(part, 16).ok()).unwrap_or(0) as f64
    };
    [1, 3, 5].into_iter().map(|at| (channel(a, at) - channel(b, at)).powi(2)).sum::<f64>().sqrt()
}

impl Printed {
    fn new(print: &Print) -> Self {
        Self {
            id: print.id.clone(),
            name: print.name.clone(),
            started: print.started.0,
            ended: print.ended.map(|ended| ended.0),
            result: print.result.clone(),
            used: print.used.0.as_ref().map(Field::write),
            printer: print.printer.clone(),
            won: print.wins.iter().any(|spool| print.empty.contains(spool)),
        }
    }
}

// ── guests ──

/// What a guest gets of a project. Something new is missing here until somebody decides that guests may see it.
const OF_A_PROJECT: [&str; 18] = [
    "id", "status", "notes", "link", "bad", "secret", "favorite", "pieces", "files", "cover", "photo", "picture",
    "mtime", "count", "printing", "won", "printed", "removed",
];
const OF_A_PIECE: [&str; 3] = ["name", "files", "front"];
const OF_A_FILE: [&str; 27] = [
    "name",
    "size",
    "mtime",
    "kind",
    "ext",
    "cloud",
    "path",
    "sha",
    "thumb",
    "plates",
    "names",
    "meta",
    "settings",
    "filaments",
    "saves",
    "note",
    "result",
    "by",
    "part",
    "pinned",
    "drawer",
    "favorite",
    "prints",
    "shot",
    "label",
    "changes",
    "current",
];
const OF_A_PRINT: [&str; 8] = ["id", "name", "started", "ended", "result", "used", "printer", "won"];

/// Leaves out secret projects, and any whose settings can't be read, since those might be secret.
pub fn for_guests(view: &Value) -> Value {
    if view["on"] != true {
        return view.clone();
    }
    let list = |of: &Value, name: &str, show: &dyn Fn(&Value) -> Value| -> Value {
        of[name].as_array().into_iter().flatten().map(show).collect()
    };
    let only = |of: &Value, fields: &[&str]| -> Value {
        let there = of.as_object().into_iter().flatten().filter(|(name, _)| fields.contains(&name.as_str()));
        Value::Object(there.map(|(name, value)| (name.clone(), value.clone())).collect())
    };
    let print = |print: &Value| only(print, &OF_A_PRINT);
    let file = |file: &Value| {
        let mut shown = only(file, &OF_A_FILE);
        shown["prints"] = list(file, "prints", &print);
        shown
    };
    let piece = |piece: &Value| {
        let mut shown = only(piece, &OF_A_PIECE);
        shown["files"] = list(piece, "files", &file);
        shown
    };
    let project = |project: &Value| {
        let mut shown = only(project, &OF_A_PROJECT);
        shown["pieces"] = list(project, "pieces", &piece);
        shown["files"] = list(project, "files", &file);
        shown["removed"] = json!([]);
        shown
    };
    let projects = view["projects"].as_array().into_iter().flatten();
    let shown = projects.filter(|project| project["secret"] == false && project["bad"] == "").map(project);
    json!({
        "on": true, "ready": view["ready"], "rev": view["rev"], "error": "", "projects": shown.collect::<Value>(),
        "loose": list(view, "loose", &file), "prints": [], "cloud": 0, "deep": [],
    })
}

/// What a guest may open: only what's on their page.
#[derive(Clone, Debug, Default)]
pub struct GuestFiles {
    /// In one way of writing accents.
    paths: BTreeSet<String>,
    /// Of models with their pictures, and of small pictures.
    keys: BTreeSet<String>,
    running: BTreeSet<String>,
}

impl GuestFiles {
    pub fn new(view: Option<&View>) -> Self {
        let mut allowed = Self::default();
        let Some(view) = view else { return allowed };
        let shown = view.projects.iter().filter(|project| !project.secret && project.bad.is_empty());
        let inside = shown.flat_map(|p| p.files.iter().chain(p.pieces.iter().flat_map(|piece| &piece.files)));
        for file in view.loose.iter().chain(inside) {
            allowed.paths.insert(nfc(&file.path));
            allowed.keys.extend(file.sha.iter().cloned());
            allowed.keys.extend(file.saves.iter().map(|copy| copy.sha.clone()));
            allowed.keys.extend(file.shot.iter().map(|shot| shot.key.clone()));
            let running = file.prints.iter().filter(|print| print.ended.is_none_or(|ended| ended == 0.0));
            allowed.running.extend(running.map(|print| print.name.clone()));
        }
        allowed
    }

    pub fn may_open(&self, path: &str) -> bool {
        self.paths.contains(&nfc(path))
    }

    pub fn may_see(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    /// Whether they may know the name of a print that's running.
    pub fn may_name(&self, print: &str) -> bool {
        self.running.contains(print)
    }
}
