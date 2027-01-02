//! Projects: watches the "3D Prints" folder, and makes the changes the page asks for.
//!
//! Reading the folder and copying files can take long, so that never happens behind the shop's lock. What works on the
//! folder waits for each other here instead, and tells the shop what it found.

mod convert;

use crate::clock::{log, now, with_moment};
use crate::config::Config;
use crate::folder::{Listing, ProjectFolder, changed, free_name_in, name_of, put_in, reach};
use crate::pictures::SmallPictures;
use crate::saves::{Store, Temporary};
use crate::secrets::new_code;
use crate::shared::Shared;
use crate::web::Refuse;
use base64::prelude::{BASE64_STANDARD, Engine};
use rules::json::Object;
use rules::projects::edit::{
    self, Models, carried, carry, choose_for_drawer, choose_photo, edit_file, edit_project, is_about_notes, sort_file,
};
use rules::projects::names::{base, nfc, split_ending};
use rules::projects::notes::{check_name, hand_down, mark, write_about};
use rules::projects::{Copies, Found, InFolder, Kind, Tree, is_video, join_path, paths, small_key};
use rules::shop::Event;
use rules::time::Time;
use rules::values::is_something;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

const LOOK_EVERY: Duration = Duration::from_secs(15);
const LINK_LASTS: f64 = 300.0; // seconds
/// What the system says about a file that's only in iCloud, on a Mac and on Linux.
const IN_ICLOUD_ERRORS: [i32; 2] = [11, 35];
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const PREVIEW: std::ops::Range<usize> = 201..450_000; // bytes

const NOT_CONNECTED: &str = "The 3D Prints folder isn't connected";
const NOT_A_MODEL: &str = "Choose a model that's in a project";
#[cfg(target_os = "macos")]
const BLOCKED: &str = "macOS is blocking access to the folder. On the Mac running printshop, open System Settings > \
                       Privacy & Security > Files & Folders and turn on iCloud Drive for printshop.";
#[cfg(not(target_os = "macos"))]
const BLOCKED: &str = "macOS is blocking access to the folder. On the Mac running printshop, open System Settings > \
                       Privacy & Security > Files & Folders and turn on iCloud Drive for OrbStack.";
const GONE: &str = "The 3D Prints folder can't be found in iCloud Drive.";

pub struct ProjectDesk {
    shared: Arc<Shared>,
    folder: Option<ProjectFolder>,
    pub store: Store,
    pub pictures: SmallPictures,
    /// Held while something works on the folder. Never taken while the shop's lock is held.
    working: Mutex<()>,
    /// Links that open one file without signing in: {code: (the file, until when)}
    links: Mutex<HashMap<String, (String, Time)>>,
}

impl ProjectDesk {
    pub fn new(config: &Config, shared: Arc<Shared>) -> Self {
        let folder = config.prints.as_deref().map(ProjectFolder::new);
        if folder.is_some() && shared.change(Event::FolderConnected).is_err() {
            log("projects: something couldn't be saved");
        }
        Self {
            shared,
            folder,
            store: Store::new(&config.data),
            pictures: SmallPictures::new(&config.data),
            working: Mutex::default(),
            links: Mutex::default(),
        }
    }

    pub fn folder(&self) -> Result<&ProjectFolder, Refuse> {
        self.folder.as_ref().ok_or_else(|| Refuse::new(400, NOT_CONNECTED))
    }

    fn work(&self) -> MutexGuard<'_, ()> {
        self.working.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, event: Event) -> Result<(), Refuse> {
        Ok(self.shared.change(event).map(drop)?)
    }

    // ── watching the folder ──

    /// Looks through the folder now and then, and when `asked` says so.
    pub fn watch(self: Arc<Self>, asked: Receiver<()>) {
        if self.folder.is_none() {
            return;
        }
        thread::spawn(move || {
            loop {
                self.look();
                if asked.recv_timeout(LOOK_EVERY) == Err(RecvTimeoutError::Disconnected) {
                    return;
                }
                asked.try_iter().for_each(drop);
            }
        });
    }

    /// Looks through the folder, and says so if it can't.
    pub fn look(&self) {
        let _working = self.work();
        self.read_folder();
    }

    /// Only while it's `working`.
    fn read_folder(&self) {
        let Some(folder) = &self.folder else { return };
        let done = catch_unwind(AssertUnwindSafe(|| self.scan(folder)));
        let problem = match done {
            Ok(Ok(())) => return,
            Ok(Err(error)) => match error.kind() {
                ErrorKind::PermissionDenied => BLOCKED.to_owned(),
                ErrorKind::NotFound => GONE.to_owned(),
                _ => format!("Couldn't read the 3D Prints folder ({})", crate::web::said(&error)),
            },
            Err(_) => "Couldn't read the 3D Prints folder".to_owned(),
        };
        if self.shared.read(|shop| shop.projects.error != problem) {
            log(format!("projects: {problem}"));
        }
        drop(self.shared.change(Event::FolderFailed { problem }));
    }

    fn scan(&self, folder: &ProjectFolder) -> io::Result<()> {
        let Listing { mut tree, too_deep, unreadable, to_hand_down } = folder.list()?;
        for group in to_hand_down {
            self.hand_down_notes(folder, &group, &tree).unwrap_or_else(|problem| {
                log(format!("projects: a group's notes couldn't be handed down: {}", problem.message));
            });
        }
        let mut copies = self.copy_new_ones(folder, &mut tree)?;
        let mut notes = BTreeMap::new();
        for (project, _) in tree.iter().filter(|(project, _)| !project.is_empty()) {
            notes.insert(project.to_owned(), folder.read_notes(&folder.root.join(project))?);
        }

        let followed = self.shared.read(|shop| {
            shop.follow(&tree, &notes, copies.as_ref().unwrap_or(&shop.projects.copies), &unreadable, now())
        });
        if !followed.moves.is_empty() {
            let moved = copies.get_or_insert_with(|| self.shared.read(|shop| shop.projects.copies.clone()));
            moved.follow(&followed.moves);
        }
        for (before, after) in &followed.moves {
            let (project, _) = folder.split(after);
            let stays_secret = followed.places.projects.get(project).is_some_and(|theirs| theirs.secret)
                && notes.get(project).is_some_and(|notes| !notes.there);
            self.carry_notes(folder, before, after, stays_secret).unwrap_or_else(|problem| {
                log(format!("projects: a moved file's notes couldn't come along: {}", problem.message));
            });
            if let Some(written) = notes.get_mut(project) {
                *written = folder.read_notes(&folder.root.join(project))?;
            }
        }

        let mut found = Found {
            tree,
            notes,
            copies,
            small: self.pictures.keys()?,
            deep: too_deep,
            places: followed.places,
            moves: followed.moves,
            started: 0,
        };
        for idea in self.shared.read(|shop| shop.printed_ideas(&found)) {
            self.start(folder, &idea, &mut found);
        }

        let mut gone = Vec::new();
        if let Some(copies) = &mut found.copies {
            gone = copies.prune(&self.store.sizes()?);
            if self.shared.read(|shop| shop.projects.is_ready) {
                self.pictures.prune(&small_keys(&found.tree))?;
            }
        }
        match self.shared.change(Event::FolderRead(Box::new(found))) {
            // Only once nothing lists them anymore
            Ok(_) => gone.iter().try_for_each(|sha| self.store.remove(sha)),
            Err(error) => {
                log(format!("projects: {}", Refuse::from(error).message));
                Ok(())
            }
        }
    }

    /// Copies what's new or changed. Returns what's known of the copies then, or None if there was nothing.
    fn copy_new_ones(&self, folder: &ProjectFolder, tree: &mut Tree) -> io::Result<Option<Copies>> {
        let now = now();
        let (new, is_first): (Vec<String>, bool) = self.shared.read(|shop| {
            let needs = |(path, file): &(String, &InFolder)| shop.projects.copies.needs(path, file, now);
            (paths(tree).filter(needs).map(|(path, _)| path).collect(), shop.projects.places.is_none())
        });
        if new.is_empty() {
            return Ok(None);
        }
        let there: BTreeSet<String> = paths(tree).map(|(path, _)| path).collect();
        let mut copies = self.shared.read(|shop| shop.projects.copies.clone());
        let mut has_new = false;
        for path in new {
            let (project, name) = folder.split(&path);
            let Some(file) = tree.get_mut(project).and_then(|files| files.iter_mut().find(|file| file.name == name))
            else {
                continue;
            };
            let sha = match self.store.copy(&folder.root.join(&path), file, &mut copies.models) {
                Ok(Some(sha)) => sha,
                Ok(None) => continue,
                Err(error) => {
                    file.cloud |= error.raw_os_error().is_some_and(|number| IN_ICLOUD_ERRORS.contains(&number));
                    continue;
                }
            };
            has_new = true;
            // Only the first time, before anything is remembered, is a renamed file told by its copy alone
            let is_there = |other: &str| !is_first || there.contains(other);
            if let Some(before) = copies.record(&path, &sha, file, is_there, now) {
                self.carry_notes(folder, &before, &path, false).unwrap_or_else(|problem| {
                    log(format!("projects: a renamed file's notes couldn't come along: {}", problem.message));
                });
            }
        }
        Ok(has_new.then_some(copies))
    }

    /// A folder that's now a group may still have notes on files, from when it was one project. Each goes to the
    /// project its file is in. Only then is it taken out of the group's, so a power cut loses nothing.
    fn hand_down_notes(&self, folder: &ProjectFolder, group: &str, tree: &Tree) -> Result<(), Refuse> {
        let from = folder.root.join(group);
        let theirs = folder.read_notes(&from)?;
        let mut done = Vec::new();
        for (name, about) in theirs.fields.get("files").and_then(Value::as_object).into_iter().flatten() {
            let path = join_path(group, name);
            let (project, inside) = folder.split(&path);
            let is_there =
                tree.get(project).is_some_and(|files| files.iter().any(|file| nfc(&file.name) == nfc(inside)));
            let Some(about) = about.as_object().filter(|_| !project.is_empty() && is_there) else { continue };
            let to = folder.root.join(project);
            if !folder.read_notes(&to)?.bad.is_empty() {
                continue;
            }
            folder.edit_notes(&to, |notes| hand_down(notes, inside, about).map(|()| true))?;
            done.push(name.clone());
        }
        if done.is_empty() {
            return Ok(());
        }
        folder.edit_notes(&from, |notes| {
            if let Some(files) = notes.get_mut("files").and_then(Value::as_object_mut) {
                files.retain(|name, _| !done.contains(name));
            }
            Ok(true)
        })
    }

    /// A renamed or moved file keeps what's written about it. `stays_secret` if writing it down would otherwise show
    /// what was hidden.
    fn carry_notes(&self, folder: &ProjectFolder, before: &str, after: &str, stays_secret: bool) -> Result<(), Refuse> {
        let ((old_project, old_name), (new_project, new_name)) = (folder.split(before), folder.split(after));
        let (from, to) = (folder.root.join(old_project), folder.root.join(new_project));
        if old_project.is_empty() || new_project.is_empty() || !from.is_dir() {
            return Ok(());
        }
        let is_same = old_project == new_project;
        let (theirs, there) = (folder.read_notes(&from)?, folder.read_notes(&to)?);
        if !there.bad.is_empty() {
            return Ok(());
        }
        match carried(&theirs.fields, old_name, &there.fields, new_name, is_same) {
            None => Ok(()),
            Some(kept) => folder.edit_notes(&to, |notes| {
                if stays_secret {
                    mark(notes, "secret", true);
                }
                carry(notes, new_name, kept, is_same.then_some(old_name)).map(|()| true)
            }),
        }
    }

    /// Changes a project's project.json. One that's hidden because of where its files were stays hidden when that
    /// writes the first one, unless the change says otherwise.
    fn edit_notes(
        &self,
        folder: &ProjectFolder,
        project: &Path,
        change: impl FnOnce(&mut Object) -> Result<bool, String>,
    ) -> Result<(), Refuse> {
        let id = folder.id_of(project);
        let is_hidden = self.shared.read(|shop| shop.projects.is_hidden_by_move(&id));
        folder.edit_notes(project, |notes| {
            if is_hidden {
                mark(notes, "secret", true);
            }
            change(notes)
        })
    }

    /// An idea that was printed is in progress.
    fn start(&self, folder: &ProjectFolder, idea: &str, found: &mut Found) {
        let path = folder.root.join(idea);
        let start = |notes: &mut Object| {
            notes.insert("status".to_owned(), "active".into());
            notes.shift_remove("idea_again");
            Ok(true)
        };
        let started = folder.edit_notes(&path, start).and_then(|()| Ok(folder.read_notes(&path)?));
        match started {
            Ok(notes) => {
                found.notes.insert(idea.to_owned(), notes);
                found.started += 1;
            }
            Err(problem) => log(format!("projects: couldn't move an idea to in progress: {}", problem.message)),
        }
    }

    // ── changes to a project ──

    /// Changes something in the folder, and looks through it again, so the page's next request shows it.
    fn then_look<T>(&self, change: impl FnOnce(&ProjectFolder) -> Result<T, Refuse>) -> Result<T, Refuse> {
        let folder = self.folder()?;
        let _working = self.work();
        let done = change(folder)?;
        self.read_folder();
        Ok(done)
    }

    fn files_in(&self, folder: &ProjectFolder, project: &Path) -> Vec<InFolder> {
        let project = nfc(&folder.id_of(project));
        self.shared.read(|shop| {
            let mut projects = shop.projects.tree.iter().filter(|(name, _)| !name.is_empty());
            projects.find(|(name, _)| nfc(name) == project).map(|(_, files)| files.clone()).unwrap_or_default()
        })
    }

    pub fn create(&self, body: &Object) -> Result<Value, Refuse> {
        self.then_look(|folder| {
            let name = check_name(body.get("name"))?;
            let place = Place::of(folder, &text(body, "group"), body, &name, 1)?;
            let project = begin(folder, &place.make()?, &name, None)?;
            Ok(json!({"id": folder.id_of(&project)}))
        })
    }

    /// Starts a project for a model from MakerWorld. `picture` is what's in it, and its ending. Returns its name.
    pub fn add_idea(&self, name: &str, link: &str, picture: Option<(&[u8], &str)>) -> Result<String, Refuse> {
        self.then_look(|folder| {
            let name = free_name_in(&folder.root, &check_name(Some(&name.into()))?)?;
            let project = begin(folder, &folder.root, &name, Some(link))?;
            if let Some((contents, ending)) = picture {
                let mut file = Temporary::begin(&project)?;
                file.file.write_all(contents)?;
                file.become_file(&project.join(format!("makerworld{ending}")))?;
            }
            Ok(name)
        })
    }

    /// Changes a project's status, notes or secrecy, and where it is last: its name, and the group it's in.
    pub fn edit(&self, body: &Object) -> Result<Value, Refuse> {
        self.then_look(|folder| {
            let project = folder.project(&text(body, "project"))?;
            let moves = body.contains_key("group") || body.contains_key("new_group");
            if moves && !self.shared.read(|shop| shop.settings.move_projects) {
                return Err(Refuse::new(400, "Moving projects is turned off in Settings"));
            }
            if is_about_notes(body) {
                self.edit_notes(folder, &project, |notes| {
                    with_moment(|moment| edit_project(notes, body, moment));
                    Ok(true)
                })?;
            }
            let (old, its_name) = (folder.id_of(&project), name_of(&project));
            let parent = project.parent().unwrap_or(&folder.root).to_owned();
            let mut name = text(body, "name");
            let is_renamed = !name.is_empty() && nfc(&name).trim() != nfc(&its_name);
            name = if is_renamed { check_name(body.get("name"))? } else { its_name };
            let group = match body.get("group") {
                Some(_) => text(body, "group"),
                None => folder.id_of(&parent),
            };
            let is_elsewhere = group != folder.id_of(&parent) || !text(body, "new_group").is_empty();
            if !is_renamed && !is_elsewhere {
                return Ok(json!({"id": old}));
            }
            if is_elsewhere && (group == old || group.starts_with(&format!("{old}/"))) {
                return Err(Refuse::new(400, "A project can't go inside itself"));
            }
            let place = if is_elsewhere {
                Place::of(folder, &group, body, &name, reach(&project))?
            } else {
                folder.check_place(&parent, &name, old.split('/').count(), 0)?;
                folder.check_unused(&parent, &name, Some(&project))?;
                Place { parent, new_group: None }
            };
            let into = place.make()?;
            let new = into.join(&name);
            if let Err(error) = fs::rename(&project, &new) {
                place.unmake();
                return Err(error.into());
            }
            let new = folder.id_of(&new);
            self.change(Event::ProjectRenamed { old, new: new.clone() })?;
            Ok(json!({"id": new}))
        })
    }

    /// Chooses the project's main picture: `file` is its name in the project, or "" for none.
    pub fn set_photo(&self, body: &Object) -> Result<(), Refuse> {
        self.then_look(|folder| {
            let project = folder.project(&text(body, "project"))?;
            let name = nfc(&text(body, "file"));
            if !name.is_empty() {
                let path = join_path(&folder.id_of(&project), &name);
                folder.file(
                    &path,
                    |name| Kind::of(name) == Kind::Picture,
                    "Choose a picture that's in this project",
                )?;
            }
            self.edit_notes(folder, &project, |notes| {
                choose_photo(notes, &name);
                Ok(true)
            })
        })
    }

    /// Marks a project, a file in one, or a loose file as a favorite, or takes the mark off.
    pub fn set_favorite(&self, body: &Object) -> Result<(), Refuse> {
        let (on, path) = (is_something(body.get("on")), text(body, "path"));
        self.then_look(|folder| {
            if path.is_empty() {
                self.edit_notes(folder, &folder.project(&text(body, "project"))?, |notes| {
                    mark(notes, "favorite", on);
                    Ok(true)
                })?;
            } else {
                folder.loose_or_not(&path)?;
                let (project, name) = folder.split(&path);
                if !project.is_empty() {
                    let write = |notes: &mut Object| write_about(notes, name, [("favorite", on.into())]).map(|()| true);
                    self.edit_notes(folder, &folder.project(project)?, write)?;
                }
            }
            self.change(Event::Favored { path, on })
        })
    }

    // ── changes to a file ──

    /// Changes what's written about a file, never the file itself.
    pub fn edit_file(&self, body: &Object) -> Result<(), Refuse> {
        self.then_look(|folder| {
            let file = folder.any_file(&text(body, "path"))?;
            let files = self.files_in(folder, &file.folder);
            let write = |notes: &mut Object| edit_file(notes, &file.name, body, &Models::new(&files)).map(|()| true);
            self.edit_notes(folder, &file.folder, write)
        })
    }

    /// Sorts a file into another piece.
    pub fn set_piece(&self, body: &Object) -> Result<(), Refuse> {
        self.then_look(|folder| {
            let model = |path: &str| folder.file(path, |name| Kind::of(name) == Kind::Model, NOT_A_MODEL);
            // Before anything is looked up, so a request for two things at once hears that
            edit::check_one_thing(body)?;
            let file = model(&text(body, "path"))?;
            let notes = folder.read_notes(&file.folder)?;
            if !notes.bad.is_empty() {
                return Err(Refuse::new(400, notes.bad));
            }
            let sorting = edit::sorting(body, |other| {
                let other = model(&rules::loose::id(other)).map_err(|refusal| refusal.message)?;
                let is_same = other.folder == file.folder;
                if is_same { Ok(other.name) } else { Err("Those files aren't in the same project".to_owned()) }
            })?;
            let files = self.files_in(folder, &file.folder);
            let sort = |notes: &mut Object| sort_file(notes, &file.name, &sorting, &Models::new(&files));
            self.edit_notes(folder, &file.folder, sort)
        })
    }

    /// Chooses the model that shows inside a project's drawer.
    pub fn set_drawer_model(&self, body: &Object) -> Result<(), Refuse> {
        self.then_look(|folder| {
            let is_model = |name: &str| Kind::of(name) == Kind::Model;
            let file = folder.file(&text(body, "path"), is_model, NOT_A_MODEL)?;
            let on = body.get("on").is_none_or(|on| is_something(Some(on)));
            self.edit_notes(folder, &file.folder, |notes| choose_for_drawer(notes, &file.name, on).map(|()| true))
        })
    }

    /// Moves a file into another project.
    pub fn move_file(&self, body: &Object) -> Result<Value, Refuse> {
        self.then_look(|folder| {
            let found = folder.find(&text(body, "path"))?;
            let project = folder.project(&text(body, "project"))?;
            if !found.is_file() {
                return Err(Refuse::new(400, "That file no longer exists"));
            }
            let old = name_of(&found);
            let name = put_in(&found, &project, &old)?;
            let is_loose = found.parent() == Some(folder.root.as_path());
            let is_marked = is_loose && self.shared.read(|shop| shop.projects.favorites.contains_key(&nfc(&old)));
            if is_marked && folder.read_notes(&project)?.bad.is_empty() {
                let write = |notes: &mut Object| write_about(notes, &name, [("favorite", true.into())]).map(|()| true);
                self.edit_notes(folder, &project, write)?;
                self.change(Event::LooseFileMoved { name: old })?;
            }
            Ok(json!({"id": folder.id_of(&project)}))
        })
    }

    /// Copies a file into a project, under a name that isn't taken.
    pub fn add_file(&self, source: &Path, project: &str, name: &str) -> Result<Value, Refuse> {
        self.then_look(|folder| {
            let (project, name) = (folder.project(project)?, check_name(Some(&name.into()))?);
            Ok(json!({"name": folder.add_file(source, &project, &name)?}))
        })
    }

    /// Puts a saved copy back: under its old name if that file is gone, or else as a new file beside it.
    pub fn restore(&self, body: &Object) -> Result<Value, Refuse> {
        let (sha, path) = (text(body, "sha"), text(body, "path"));
        let (project, name) = self.folder()?.split(&path);
        let saved = self.shared.read(|shop| {
            let copies = shop.projects.copies.of(&path);
            copies.iter().find(|copy| copy.sha == sha).map(|copy| copy.mtime)
        });
        let saved = saved.filter(|_| !project.is_empty() && self.store.copy_of(&sha).exists());
        let saved = saved.ok_or_else(|| Refuse::new(400, "That saved copy is gone"))?;
        let mut name = base(name).to_owned();
        if self.folder()?.root.join(&path).exists() {
            let (stem, ending) = split_ending(&name);
            let when = with_moment(|moment| Time(saved).format("%b %-d %-I.%M %p", moment.zone));
            name = format!("{stem} (from {when}){ending}");
        }
        self.add_file(&self.store.copy_of(&sha), project, &name)
    }

    /// Says which file a print in the log was. No path means none of them.
    pub fn assign_print(&self, body: &Object) -> Result<(), Refuse> {
        let path = text(body, "path");
        if !path.is_empty() {
            self.folder()?.find(&path)?;
        }
        self.change(Event::PrintAssigned { print: text(body, "id"), path })
    }

    // ── pictures the browser made ──

    /// Keeps the small copy of a project's picture, or the still from its video.
    pub fn save_small_picture(&self, body: &Object) -> Result<(), Refuse> {
        let (path, jpeg) = (text(body, "path"), decode(body, "small")?);
        let has_picture = |name: &str| Kind::of(name) == Kind::Picture || is_video(name);
        let file = self.folder()?.file(&path, has_picture, "Choose a picture that's in a project")?;
        let about = fs::metadata(&file.path)?;
        let key = small_key(&path, changed(&about), about.len());
        let _working = self.work();
        self.pictures.save(&key, &jpeg)?;
        self.change(Event::SmallPictureMade { key })
    }

    /// Keeps the picture the browser drew of a model that came without one.
    pub fn save_preview(&self, body: &Object) -> Result<(), Refuse> {
        let (sha, png) = (text(body, "sha"), decode(body, "png")?);
        if !png.starts_with(PNG) || !PREVIEW.contains(&png.len()) {
            return Err(Refuse::new(400, "That preview couldn't be read"));
        }
        let _working = self.work();
        if self.shared.read(|shop| shop.projects.copies.needs_picture(&sha))? {
            self.store.save_picture(&sha, &png)?;
            self.change(Event::ModelDrawn { sha })?;
        }
        Ok(())
    }

    // ── one file, five minutes, no cookie: lets Bambu Studio fetch a file ──

    pub fn new_link(&self, path: &str) -> Result<String, Refuse> {
        self.folder()?.find(path)?;
        let (code, now) = (new_code(24), now());
        let mut links = self.links.lock().unwrap_or_else(PoisonError::into_inner);
        links.retain(|_, (_, until)| until.0 > now.0);
        links.insert(code.clone(), (path.to_owned(), Time(now.0 + LINK_LASTS)));
        Ok(code)
    }

    /// The file that a link is for, unless it ran out.
    pub fn linked(&self, code: &str, at: Time) -> Option<String> {
        let links = self.links.lock().unwrap_or_else(PoisonError::into_inner);
        links.get(code).filter(|(_, until)| until.0 > at.0).map(|(path, _)| path.clone())
    }
}

/// Where a new or moved project goes: a folder that's there, and perhaps a new group to make in it.
struct Place {
    parent: PathBuf,
    new_group: Option<String>,
}

impl Place {
    /// `group` is where the page says, with `new_group` in the body for one to make there. The project's files reach
    /// `below` names further than its own.
    fn of(folder: &ProjectFolder, group: &str, body: &Object, name: &str, below: usize) -> Result<Self, Refuse> {
        let parent = folder.group(group)?;
        let depth = if group.is_empty() { 1 } else { group.split('/').count() + 1 };
        if text(body, "new_group").is_empty() {
            folder.check_place(&parent, name, depth, below)?;
            folder.check_unused(&parent, name, None)?;
            return Ok(Self { parent, new_group: None });
        }
        let new_group = check_name(body.get("new_group"))?;
        folder.check_place(&parent, &new_group, depth, 0)?;
        // The group is a folder in `parent`, so the project is one name further down
        folder.check_place(&parent.join(&new_group), name, depth + 1, below)?;
        folder.check_unused(&parent, &new_group, None)?;
        Ok(Self { parent, new_group: Some(new_group) })
    }

    /// The folder the project goes in, which is made now if it's new.
    fn make(&self) -> io::Result<PathBuf> {
        let Some(new_group) = &self.new_group else { return Ok(self.parent.clone()) };
        let group = self.parent.join(new_group);
        fs::create_dir(&group)?;
        Ok(group)
    }

    /// Takes the new group away again if nothing got into it. It's only one that `make` just made.
    fn unmake(&self) {
        if let Some(new_group) = &self.new_group {
            let _ = fs::remove_dir(self.parent.join(new_group));
        }
    }
}

/// Makes a new project, which is an idea at first.
fn begin(folder: &ProjectFolder, parent: &Path, name: &str, link: Option<&str>) -> io::Result<PathBuf> {
    let project = parent.join(name);
    fs::create_dir(&project)?;
    let mut notes = Object::new();
    notes.insert("status".to_owned(), "idea".into());
    notes.insert("created".to_owned(), with_moment(|moment| moment.today()).into());
    if let Some(link) = link {
        notes.insert("link".to_owned(), link.into());
    }
    folder.write_notes(&project, notes)?;
    Ok(project)
}

/// The small copies that the pictures and videos in the folder have or could have.
fn small_keys(tree: &Tree) -> BTreeSet<String> {
    let shown = paths(tree).filter(|(_, file)| file.kind == Kind::Picture || is_video(&file.name));
    shown.map(|(path, file)| small_key(&path, file.mtime, file.size)).collect()
}

/// Text that the page sent, or "".
fn text(body: &Object, field: &str) -> String {
    body.get(field).filter(|value| is_something(Some(value))).map(rules::loose::id).unwrap_or_default()
}

fn decode(body: &Object, field: &str) -> Result<Vec<u8>, Refuse> {
    BASE64_STANDARD.decode(text(body, field)).map_err(|_| Refuse::new(400, "Only base64 data is allowed"))
}

/// What `printshop projects` prints, for setup.sh.
pub fn run_command(config: &Config) -> Result<(), String> {
    let root = config.prints.as_ref().ok_or(NOT_CONNECTED)?;
    let entries = fs::read_dir(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let is_project = |entry: &fs::DirEntry| entry.path().is_dir() && !name_of(&entry.path()).starts_with('.');
    println!("{}", entries.filter_map(Result::ok).filter(is_project).count());
    Ok(())
}
