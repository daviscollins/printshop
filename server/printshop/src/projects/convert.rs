//! Making a group of a project, when the owner asks for it on the page. The folder stays where it is and gets a folder
//! for each project, and files move into those. Everything is checked before anything is touched, and what's written
//! goes into the new folders before the files do, so nothing secret shows and stopping halfway loses nothing.

use super::{ProjectDesk, text};
use crate::folder::{ProjectFolder, free_name_in, put_in};
use crate::web::Refuse;
use rules::json::Object;
use rules::projects::names::{base, nfc};
use rules::projects::notes::{check_name, free_name, hand_down, mark};
use rules::projects::{InFolder, Kind};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// One of the new projects.
struct Part {
    name: String,
    /// Its models are in a folder of this name already, and stay where they are.
    is_there: bool,
    /// (its name in the old project, its name in the new one)
    files: Vec<(String, String)>,
}

fn refuse(why: &str) -> Refuse {
    Refuse::new(400, why)
}

impl ProjectDesk {
    /// `parts` are the new projects, each with its `name` and its models. Other files go to the first.
    pub fn convert(&self, body: &Object) -> Result<Value, Refuse> {
        self.then_look(|folder| {
            let project = folder.project(&text(body, "project"))?;
            let id = folder.id_of(&project);
            let theirs = folder.read_notes(&project)?;
            if !theirs.bad.is_empty() {
                return Err(refuse(theirs.bad));
            }
            let listed = self.files_in(folder, &project);
            if listed.iter().any(|file| file.cloud) {
                return Err(refuse("Some of its files are still in iCloud. Try again once they're on the Mac"));
            }
            let parts = plan(folder, &project, &listed, body)?;
            let is_hidden = theirs.is_on("secret") || self.shared.read(|shop| shop.projects.is_hidden_by_move(&id));

            // What's written goes first
            let mut written = Vec::new();
            for (at, part) in parts.iter().enumerate() {
                let to = project.join(&part.name);
                let had = folder.read_notes(&to)?;
                let mut notes = had.to_change().map_err(|why| refuse(&why))?;
                for (field, value) in theirs.fields.iter().filter(|(field, _)| *field != "files" && *field != "photo") {
                    notes.entry(field.clone()).or_insert_with(|| value.clone());
                }
                if is_hidden {
                    mark(&mut notes, "secret", true);
                }
                let photo = theirs.fields.get("photo").and_then(Value::as_str);
                if let Some((_, new)) = part.files.iter().find(|(old, _)| Some(nfc(old).as_str()) == photo) {
                    notes.insert("photo".to_owned(), nfc(new).into());
                }
                for (old, new) in &part.files {
                    if let Some(about) = rules::projects::notes::about(&theirs.fields, &nfc(old)) {
                        hand_down(&mut notes, new, about).map_err(|why| refuse(&why))?;
                    }
                }
                written.push((at, to, notes));
            }
            for (at, to, notes) in written {
                if !parts[at].is_there {
                    fs::create_dir(&to)?;
                }
                if !notes.is_empty() {
                    folder.write_notes(&to, notes)?;
                }
            }

            let mut moved = BTreeSet::new();
            for part in &parts {
                let to = project.join(&part.name);
                for (old, new) in &part.files {
                    moved.insert(nfc(old));
                    let from = project.join(old);
                    if !from.starts_with(&to) {
                        put_in(&from, &to, new)?;
                    }
                }
            }

            // Only what's about files that stayed is left, so the folder counts as a group
            if theirs.there {
                let mut files = theirs.fields.get("files").and_then(Value::as_object).cloned().unwrap_or_default();
                files.retain(|name, _| !moved.contains(&nfc(name)));
                folder.write_notes(&project, Object::from_iter([("files".to_owned(), files.into())]))?;
            }
            let stay: BTreeSet<&str> = parts.iter().map(|part| part.name.as_str()).collect();
            for entry in fs::read_dir(&project)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() && !entry.file_name().to_str().is_some_and(|name| stay.contains(name)) {
                    remove_emptied(&entry.path());
                }
            }
            Ok(json!({"id": id}))
        })
    }
}

/// What goes where, or why it can't.
fn plan(folder: &ProjectFolder, project: &Path, listed: &[InFolder], body: &Object) -> Result<Vec<Part>, Refuse> {
    let stale = || refuse("Its files changed just now. Try again");
    let asked = body.get("parts").and_then(Value::as_array).filter(|parts| parts.len() > 1);
    let asked = asked.ok_or_else(|| refuse("A group needs at least two projects"))?;
    let mut left: BTreeMap<String, &str> = listed.iter().map(|file| (nfc(&file.name), file.name.as_str())).collect();
    let is_model: BTreeSet<String> =
        listed.iter().filter(|file| file.kind == Kind::Model).map(|file| nfc(&file.name)).collect();
    let mut names = BTreeSet::new();
    let mut parts = Vec::new();
    for part in asked {
        let name = check_name(part.get("name")).map_err(|why| refuse(&why))?;
        if !names.insert(name.to_lowercase()) {
            return Err(refuse("Two of them would have the same name"));
        }
        let mut files = Vec::new();
        for file in part.get("files").and_then(Value::as_array).into_iter().flatten() {
            let file = nfc(file.as_str().unwrap_or_default());
            let found = left.remove(&file).filter(|_| is_model.contains(&file)).ok_or_else(stale)?;
            files.push((found.to_owned(), String::new()));
        }
        if files.is_empty() {
            return Err(stale());
        }
        let start = nfc(&name) + "/";
        let is_there = project.join(&name).is_dir() && files.iter().all(|(old, _)| nfc(old).starts_with(&start));
        if !is_there {
            folder.check_unused(project, &name, None)?;
        }
        parts.push(Part { name, is_there, files });
    }
    if left.keys().any(|name| is_model.contains(name)) {
        return Err(stale());
    }

    // Pictures and other files go with the first, unless they're in a folder that stays
    let folders: Vec<String> = parts.iter().filter(|part| part.is_there).map(|part| nfc(&part.name) + "/").collect();
    for (key, file) in left {
        match parts.iter_mut().find(|part| part.is_there && key.starts_with(&(nfc(&part.name) + "/"))) {
            Some(part) => part.files.push((file.to_owned(), String::new())),
            None if !folders.iter().any(|start| key.starts_with(start)) => {
                parts[0].files.push((file.to_owned(), String::new()));
            }
            None => {}
        }
    }

    let depth = folder.id_of(project).split('/').count() + 1;
    for part in &mut parts {
        let to = project.join(&part.name);
        let start = nfc(&part.name) + "/";
        let mut taken = BTreeSet::new();
        for (old, new) in &mut part.files {
            *new = match nfc(old).strip_prefix(&start).filter(|_| part.is_there) {
                Some(inside) => inside.to_owned(),
                None => {
                    let name = if part.is_there { free_name_in(&to, base(old))? } else { base(old).to_owned() };
                    free_name(&name, |name| taken.contains(name))
                }
            };
            taken.insert(nfc(new).to_lowercase());
        }
        let below = part.files.iter().map(|(_, new)| new.split('/').count()).max().unwrap_or(1);
        folder.check_place(project, &part.name, depth, below)?;
    }
    Ok(parts)
}

/// Removes a folder that has nothing left in it but what the Finder put there.
fn remove_emptied(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.filter_map(Result::ok) {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            remove_emptied(&entry.path());
        }
    }
    let left: Vec<_> = fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).collect();
    if left.iter().all(|entry| entry.file_name() == ".DS_Store") {
        let _ = fs::remove_file(folder.join(".DS_Store"));
        let _ = fs::remove_dir(folder);
    }
}
