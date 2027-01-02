//! The "3D Prints" folder. A folder in it with a model is a project, and a folder of other folders groups them, at any
//! depth. One whose project.json says something about the folder itself is a project too.
//!
//! What people write is in a project.json inside each project's folder, so it travels with it. printshop never deletes
//! anything here, and never writes over a file that's there, except project.json.

use crate::clock::new_id;
use crate::files::write;
use crate::web::Refuse;
use rules::json::Object;
use rules::projects::names::{base, ending, nfc};
use rules::projects::notes::{IN_ICLOUD, MISTYPED, NOTES, Notes, free_name, is_about_folder};
use rules::projects::{InFolder, Kind, Names, Tree, split_path};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const IGNORED: [&str; 2] = [NOTES, "Icon\r"];
const UNFINISHED: [&str; 4] = [".tmp", ".part", ".download", ".crdownload"];
const DEEPEST: usize = 3; // folders inside a project's folder
const LONGEST_PATH: usize = 6; // names
/// Folders that hold what a project is made of, as model sites pack their downloads. What's around one is the project.
const PARTS: [&str; 9] = ["3mf", "files", "images", "photos", "pictures", "renders", "step", "stl", "stls"];

const NOT_THERE: &str = "That file no longer exists";

type Version = (i64, i64, u64);

pub struct ProjectFolder {
    pub root: PathBuf,
    /// Every project.json that was read, so that it's only read again when it's another.
    notes: Mutex<HashMap<PathBuf, (Version, Notes)>>,
    /// The projects as they were last listed.
    names: Mutex<Names>,
}

/// What's in the folder.
#[derive(Debug, Default)]
pub struct Listing {
    pub tree: Tree,
    /// Folders with models that are too deep to be read.
    pub too_deep: Vec<String>,
    /// Folders that couldn't be opened, so what's in them is unknown.
    pub unreadable: Vec<String>,
    /// Groups whose project.json is only about files, which belongs with the projects those are in.
    pub to_hand_down: Vec<String>,
}

/// A file in a project.
pub struct Found {
    pub path: PathBuf,
    /// The project's folder.
    pub folder: PathBuf,
    /// Its name in there, as it was asked for.
    pub name: String,
}

impl ProjectFolder {
    pub fn new(root: &Path) -> Self {
        Self { root: root.to_owned(), notes: Mutex::default(), names: Mutex::default() }
    }

    // ── finding things ──

    /// Where something is that the browser asks for. It can't lead out of the folder.
    pub fn find(&self, path: &str) -> Result<PathBuf, Refuse> {
        let unknown = || Refuse::new(400, "Unknown file");
        let names: Vec<&str> = path.split('/').collect();
        if names.len() > LONGEST_PATH || names.iter().any(|name| name.starts_with('.') || !is_name(name)) {
            return Err(unknown());
        }
        let mut found = self.root.clone();
        for name in names {
            found = child(&found, name);
            if found.is_symlink() {
                return Err(unknown());
            }
        }
        Ok(found)
    }

    /// A project's folder. It may be in folders of folders, but a group isn't one.
    pub fn project(&self, name: &str) -> Result<PathBuf, Refuse> {
        let gone = || Refuse::new(400, "That project folder no longer exists");
        let names = self.names.lock().unwrap_or_else(PoisonError::into_inner);
        // One at the top that was made since the last look counts too
        let is_new = !name.contains('/') && !names.has_inside(name);
        if !is_new && !names.has(name) {
            return Err(if name.contains('/') { Refuse::new(400, "Unknown project") } else { gone() });
        }
        drop(names);
        let folder = self.find(name)?;
        if folder.is_dir() { Ok(folder) } else { Err(gone()) }
    }

    /// A group's folder, which has projects in it and isn't one or part of one. "" is the top.
    pub fn group(&self, name: &str) -> Result<PathBuf, Refuse> {
        if name.is_empty() {
            return Ok(self.root.clone());
        }
        let names = self.names.lock().unwrap_or_else(PoisonError::into_inner);
        let ends = name.match_indices('/').map(|(at, _)| at).chain([name.len()]);
        let is_group = names.has_inside(name) && !ends.into_iter().any(|end| names.has(&name[..end]));
        drop(names);
        let folder = is_group.then(|| self.find(name).ok()).flatten().filter(|folder| folder.is_dir());
        folder.ok_or_else(|| Refuse::new(400, "That group no longer exists"))
    }

    /// Whether a project may go into `parent` under `name`, as `depth` names from the top. Its files reach `below` names
    /// further.
    pub fn check_place(&self, parent: &Path, name: &str, depth: usize, below: usize) -> Result<(), Refuse> {
        // A folder with one of these in it is a project, which would swallow what's beside it
        if parent != self.root && PARTS.contains(&&*name.to_lowercase()) {
            return Err(Refuse::new(400, "That name is for a folder inside a project"));
        }
        if depth >= LONGEST_PATH || depth + below > LONGEST_PATH {
            return Err(Refuse::new(400, "That's too many folders deep for printshop to read"));
        }
        Ok(())
    }

    /// The project a path is in, or "", and the file's name inside it.
    pub fn split<'a>(&self, path: &'a str) -> (&'a str, &'a str) {
        let names = self.names.lock().unwrap_or_else(PoisonError::into_inner);
        match names.split(path) {
            ("", _) if !names.has_inside(split_path(path).0) => split_path(path),
            found => found,
        }
    }

    /// A file in a project, of the right kind. `why_not` is what to say if it isn't.
    pub fn file(&self, path: &str, is_right: impl Fn(&str) -> bool, why_not: &str) -> Result<Found, Refuse> {
        let found = self.find(path)?;
        let (project, name) = self.split(path);
        if project.is_empty() || !found.is_file() || !is_right(&name_of(&found)) {
            return Err(Refuse::new(400, why_not));
        }
        Ok(Found { path: found, folder: self.project(project)?, name: name.to_owned() })
    }

    pub fn any_file(&self, path: &str) -> Result<Found, Refuse> {
        self.file(path, |_| true, NOT_THERE)
    }

    /// A file that may also be outside any project.
    pub fn loose_or_not(&self, path: &str) -> Result<PathBuf, Refuse> {
        let found = self.find(path)?;
        if found.is_file() { Ok(found) } else { Err(Refuse::new(400, NOT_THERE)) }
    }

    /// A folder's path from the top, as the page knows it.
    pub fn id_of(&self, folder: &Path) -> String {
        let inside = folder.strip_prefix(&self.root).unwrap_or(folder);
        inside.iter().map(|name| name.to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
    }

    /// Whether nothing else in `within` has this name. `besides` may have it already, since it's the one that gets it.
    pub fn check_unused(&self, within: &Path, name: &str, besides: Option<&Path>) -> Result<(), Refuse> {
        for entry in fs::read_dir(within)? {
            let path = entry?.path();
            if nfc(&name_of(&path)).to_lowercase() == name.to_lowercase() && Some(path.as_path()) != besides {
                return Err(Refuse::new(400, "There's already a project with that name"));
            }
        }
        Ok(())
    }

    // ── project.json ──

    /// What's in project.json, or why it can't be read.
    pub fn read_notes(&self, folder: &Path) -> io::Result<Notes> {
        let path = folder.join(NOTES);
        let about = match fs::metadata(&path) {
            Ok(about) => about,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let is_away = folder.join(format!(".{NOTES}.icloud")).exists();
                return Ok(if is_away { Notes::bad(IN_ICLOUD) } else { Notes::default() });
            }
            Err(error) => return Err(error),
        };
        let version = (about.mtime(), about.mtime_nsec(), about.len());
        let mut known = self.notes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, notes)) = known.get(&path).filter(|(known, _)| *known == version) {
            return Ok(notes.clone());
        }
        let Ok(contents) = fs::read(&path) else { return Ok(Notes::bad(IN_ICLOUD)) };
        let notes = match serde_json::from_slice(&contents) {
            Ok(Value::Object(fields)) => Notes { fields, bad: "", there: true },
            _ => Notes::bad(MISTYPED),
        };
        known.insert(path, (version, notes.clone()));
        Ok(notes)
    }

    /// Changes what's in project.json, and saves it if `change` says there's something to save.
    pub fn edit_notes(
        &self,
        folder: &Path,
        change: impl FnOnce(&mut Object) -> Result<bool, String>,
    ) -> Result<(), Refuse> {
        let mut fields = self.read_notes(folder)?.to_change()?;
        if change(&mut fields)? {
            self.write_notes(folder, fields)?;
        }
        Ok(())
    }

    pub fn write_notes(&self, folder: &Path, fields: Object) -> io::Result<()> {
        let path = folder.join(NOTES);
        self.notes.lock().unwrap_or_else(PoisonError::into_inner).remove(&path);
        write(&path, &Value::Object(fields), false)
    }

    // ── adding files ──

    /// Copies a file in, under a name that isn't taken. Returns the name.
    pub fn add_file(&self, source: &Path, folder: &Path, name: &str) -> io::Result<String> {
        let hidden = Hidden(folder.join(format!(".printshop-{}", new_id(8))));
        let mut copy = OpenOptions::new().write(true).create_new(true).open(&hidden.0)?;
        io::copy(&mut File::open(source)?, &mut copy)?;
        copy.sync_all()?;
        put_in(&hidden.0, folder, name)
    }

    // ── listing ──

    /// Every file, except those that other programs are still writing or that aren't meant to be seen.
    pub fn list(&self) -> io::Result<Listing> {
        let mut entries: Vec<(String, fs::DirEntry)> = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            entries.extend(entry.file_name().into_string().ok().map(|name| (name, entry)));
        }
        entries.sort_by_cached_key(|(name, _)| (name.to_lowercase(), name.clone()));
        let mut listing = Listing::default();
        let mut loose = Vec::new();
        listing.tree.set("", Vec::new());
        for (name, entry) in entries.into_iter().filter(|(name, _)| !name.starts_with('.')) {
            let kind = entry.file_type()?;
            if kind.is_dir() {
                self.read_into(&mut listing, &name, None)?;
            } else if kind.is_file() {
                loose.extend(describe(&entry.path(), &name)?);
            }
        }
        listing.tree.set("", loose);
        *self.names.lock().unwrap_or_else(PoisonError::into_inner) = Names::new(&listing.tree);
        Ok(listing)
    }

    /// Puts a folder in the listing, with what's inside. `project` is the one it's part of, if it's in one.
    fn read_into(&self, listing: &mut Listing, path: &str, project: Option<&str>) -> io::Result<()> {
        let folder = self.root.join(path);
        let (files, folders) = match inside(&folder)? {
            Some(found) => found,
            None => {
                listing.unreadable.push(path.to_owned());
                Default::default() // it counts as empty, so the others still show
            }
        };
        let has_notes = folder.join(NOTES).exists() || folder.join(format!(".{NOTES}.icloud")).exists();
        // Inside a project, one with a project.json is a project of its own. Anywhere else the folders decide, unless
        // its project.json says something about the folder itself, so that stays and a secret stays secret
        let is_new = match project {
            Some(_) => has_notes,
            None => is_project(&files, &folders) || has_notes && is_about_folder(&self.read_notes(&folder)?),
        };
        if has_notes && !is_new && project.is_none() {
            listing.to_hand_down.push(path.to_owned());
        }
        let project = if is_new { Some(path) } else { project };
        if is_new {
            listing.tree.set(path, Vec::new());
        }
        if let Some(project) = project {
            let start = path[project.len()..].trim_start_matches('/');
            let mut found = Vec::new();
            for name in &files {
                let inside = if start.is_empty() { name.clone() } else { format!("{start}/{name}") };
                found.extend(describe(&folder.join(name), &inside)?);
            }
            listing.tree.get_mut(project).expect("it was put there").extend(found);
        }
        for name in folders {
            let child = format!("{path}/{name}");
            let depth = child.split('/').count();
            // A file in it has one name more, and none may have more than a path can
            let is_near =
                depth < LONGEST_PATH && project.is_none_or(|project| depth - project.split('/').count() <= DEEPEST);
            if is_near {
                self.read_into(listing, &child, project)?;
            } else if has_models(&self.root.join(&child)) {
                listing.too_deep.push(child);
            }
        }
        Ok(())
    }
}

/// The files and the folders in a folder, each by name, without what's hidden or a link. None if it can't be opened.
fn inside(folder: &Path) -> io::Result<Option<(Vec<String>, Vec<String>)>> {
    let Ok(entries) = fs::read_dir(folder) else { return Ok(None) };
    let (mut files, mut folders) = (Vec::new(), Vec::new());
    for entry in entries.filter_map(Result::ok) {
        let Some(name) = entry.file_name().into_string().ok().filter(|name| !name.starts_with('.')) else { continue };
        let kind = entry.file_type()?;
        if kind.is_file() {
            files.push(name);
        } else if kind.is_dir() {
            folders.push(name);
        }
    }
    files.sort();
    folders.sort();
    Ok(Some((files, folders)))
}

/// How many names the longest path to a file in a folder has.
pub fn reach(folder: &Path) -> usize {
    let Ok(Some((files, folders))) = inside(folder) else { return 0 };
    let below = folders.iter().map(|name| reach(&folder.join(name))).filter(|below| *below > 0);
    below.map(|below| below + 1).chain((!files.is_empty()).then_some(1)).max().unwrap_or(0)
}

/// Whether a folder without a project.json is a project, by the names of what's in it.
fn is_project(files: &[String], folders: &[String]) -> bool {
    folders.is_empty()
        || files.iter().any(|name| Kind::of(name) == Kind::Model)
        || folders.iter().any(|name| PARTS.contains(&&*name.to_lowercase()))
}

/// Whether there's a model anywhere inside. It stops at the first.
fn has_models(folder: &Path) -> bool {
    let Ok(Some((files, folders))) = inside(folder) else { return false };
    files.iter().any(|name| Kind::of(name) == Kind::Model) || folders.iter().any(|name| has_models(&folder.join(name)))
}

/// Removes a file that didn't get where it should.
struct Hidden(PathBuf);

impl Drop for Hidden {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('\0')
}

/// What has this name in a folder, also if its accents are written another way.
fn child(folder: &Path, name: &str) -> PathBuf {
    let child = folder.join(name);
    if child.exists() || !folder.is_dir() {
        return child;
    }
    let entries = fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok);
    let is_it = |path: &PathBuf| nfc(&name_of(path)) == nfc(name);
    entries.map(|entry| entry.path()).find(is_it).unwrap_or(child)
}

/// The name, or "name 2" and so on if it's taken in that folder.
pub fn free_name_in(folder: &Path, name: &str) -> io::Result<String> {
    let mut taken = Vec::new();
    for entry in fs::read_dir(folder)? {
        taken.push(nfc(&entry?.file_name().to_string_lossy()).to_lowercase());
    }
    Ok(free_name(name, |name| taken.iter().any(|other| other == name)))
}

/// Moves a file into a folder, under a name that isn't taken, and returns it. Other programs save here too, so the name
/// is claimed first: that fails if one of them just took it, where a plain rename would replace their file.
pub fn put_in(file: &Path, folder: &Path, name: &str) -> io::Result<String> {
    loop {
        let free = free_name_in(folder, name)?;
        let place = folder.join(&free);
        match OpenOptions::new().write(true).create_new(true).open(&place) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
            Ok(_) => {}
        }
        if let Err(error) = fs::rename(file, &place) {
            // Only the empty file from just now is under this name
            let _ = fs::remove_file(&place);
            return Err(error);
        }
        return Ok(free);
    }
}

/// None for one that isn't shown, or was taken away just now.
fn describe(path: &Path, name: &str) -> io::Result<Option<InFolder>> {
    let own = base(name);
    if IGNORED.contains(&own) || UNFINISHED.iter().any(|ending| own.ends_with(ending)) {
        return Ok(None);
    }
    let about = match fs::metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        about => about?,
    };
    Ok(Some(InFolder {
        name: name.to_owned(),
        size: about.len(),
        mtime: changed(&about),
        kind: Kind::of(own),
        ext: ending(own).trim_start_matches('.').to_owned(),
        // iCloud keeps a file's size but no space on the disk when it's only online. Reading one from here fails
        cloud: about.len() > 0 && about.blocks() == 0,
    }))
}

/// When a file was changed, exactly as it's written in saves.json since the first version.
pub fn changed(about: &Metadata) -> f64 {
    about.mtime() as f64 + 1e-9 * about.mtime_nsec() as f64
}
