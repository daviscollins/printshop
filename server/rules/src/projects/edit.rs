//! What the owner changes about a project, a file or a piece. Each gets what's in project.json, and changes that.

use super::names::{file_labels, group, nfc};
use super::notes::{self, about, mark, named, write_about};
use super::{InFolder, Kind, RESULTS, STATUSES};
use crate::json::Object;
use crate::time::Moment;
use crate::values::is_something;
use serde_json::Value;
use std::collections::BTreeMap;

const LONGEST_PIECE: usize = 80; // letters in its name
const LONGEST_NOTE: usize = 5000;
const LONGEST_NOTES: usize = 20_000;

/// Text as it was typed, but not without end.
fn written(value: &Value, most: usize) -> String {
    if !is_something(Some(value)) {
        return String::new();
    }
    crate::loose::id(value).chars().take(most).collect()
}

/// Whether a request changes something that's in project.json. A new name isn't.
pub fn is_about_notes(body: &Object) -> bool {
    ["status", "notes", "secret"].iter().any(|field| body.contains_key(*field))
}

/// A project's status and notes, and whether guests may see it.
pub fn edit_project(notes: &mut Object, body: &Object, moment: &Moment) {
    let status = body.get("status").and_then(Value::as_str).filter(|status| STATUSES.contains(status));
    if let Some(status) = status
        && notes.get("status").and_then(Value::as_str) != Some(status)
    {
        notes.insert("status".to_owned(), status.into());
        notes.shift_remove("idea_again");
        if status == "idea" {
            // The prints so far don't count, see `Shop::printed_ideas`
            notes.insert("idea_again".to_owned(), moment.now.0.into());
        }
    }
    if let Some(text) = body.get("notes") {
        notes.insert("notes".to_owned(), written(text, LONGEST_NOTES).into());
    }
    if let Some(secret) = body.get("secret") {
        mark(notes, "secret", is_something(Some(secret)));
    }
}

/// The models of a project, by their names, with when each was changed.
pub struct Models<'a>(BTreeMap<String, &'a InFolder>);

impl<'a> Models<'a> {
    pub fn new(files: &'a [InFolder]) -> Self {
        let models = files.iter().filter(|file| file.kind == Kind::Model);
        Self(models.map(|file| (nfc(&file.name), file)).collect())
    }

    /// The piece that each is in.
    fn pieces(&self, notes: &Object) -> BTreeMap<String, String> {
        let part = |name: &str| about(notes, name).and_then(|about| about.get("part")).and_then(Value::as_str);
        let names: Vec<&str> = self.0.keys().map(String::as_str).collect();
        let recorded = names.iter().filter_map(|name| Some((*name, part(name).filter(|part| !part.is_empty())?)));
        group(&names, &recorded.collect())
    }

    fn changed(&self, name: &str) -> f64 {
        self.0.get(name).map_or(0.0, |file| file.mtime)
    }
}

/// Changes what's written about a file: a note, how it went, and whether it's the one to print.
pub fn edit_file(notes: &mut Object, name: &str, body: &Object, models: &Models) -> Result<(), String> {
    let name = nfc(name);
    let mut fields: Vec<(&'static str, Value)> = Vec::new();
    if let Some(note) = body.get("note") {
        fields.push(("note", written(note, LONGEST_NOTE).into()));
    }
    let result = body.get("result").and_then(Value::as_str);
    if let Some(result) = result.filter(|result| result.is_empty() || RESULTS.contains(result)) {
        fields.push(("result", result.into()));
    }
    if let Some(current) = body.get("current") {
        // Only one file of a piece is marked
        let pieces = models.pieces(notes);
        for (other, _) in pieces.iter().filter(|(_, piece)| Some(*piece) == pieces.get(&name)) {
            write_about(notes, other, [("current", false.into())])?;
        }
        fields.push(("current", is_something(Some(current)).into()));
    }
    write_about(notes, &name, fields)
}

/// What's to be done with a file's piece.
pub enum Sorting {
    /// Put it in the piece that another file of the project is in.
    Join(String),
    /// Make it a piece of its own.
    Alone,
    /// Rename its piece.
    Name(String),
    /// Nothing, though that isn't an error.
    Leave,
}

/// A request can only ask for one of them.
pub fn check_one_thing(body: &Object) -> Result<(), String> {
    let count = ["join", "alone", "name"].iter().filter(|field| body.contains_key(**field)).count();
    if count == 1 { Ok(()) } else { Err("Choose one thing to do with that file".to_owned()) }
}

/// Which of the three a request asks for. `join` gives the name of the other file, once it's known to be there.
pub fn sorting(body: &Object, join: impl FnOnce(&Value) -> Result<String, String>) -> Result<Sorting, String> {
    match (body.get("join"), body.get("alone"), body.get("name")) {
        (Some(other), None, None) => join(other).map(Sorting::Join),
        (None, Some(alone), None) => Ok(if is_something(Some(alone)) { Sorting::Alone } else { Sorting::Leave }),
        (None, None, Some(name)) => {
            let name = nfc(&written(name, usize::MAX)).split_whitespace().collect::<Vec<_>>().join(" ");
            let name = shorten(&name, LONGEST_PIECE);
            if name.is_empty() { Err("Give the piece a name".to_owned()) } else { Ok(Sorting::Name(name)) }
        }
        _ => check_one_thing(body).map(|()| Sorting::Leave),
    }
}

fn shorten(name: &str, most: usize) -> String {
    name.chars().take(most).collect::<String>().trim().to_owned()
}

/// Sorts a file into another piece. Every file of the pieces this touches gets it written down, so that none of them
/// moves when another file comes or goes. Returns whether there's anything to save.
pub fn sort_file(notes: &mut Object, name: &str, sorting: &Sorting, models: &Models) -> Result<bool, String> {
    let name = nfc(name);
    let pieces = models.pieces(notes);
    let old = pieces.get(&name).ok_or("That file is still being read. Try again in a moment.")?;
    let is_marked = |file: &str| about(notes, file).is_some_and(|about| is_something(about.get("current")));
    let mut changes: BTreeMap<&str, Vec<(&'static str, Value)>> = BTreeMap::new();
    let new = match sorting {
        Sorting::Leave => return Ok(false),
        Sorting::Name(new) => {
            let both = [old.to_lowercase(), new.to_lowercase()];
            for (file, _) in pieces.iter().filter(|(_, piece)| both.contains(&piece.to_lowercase())) {
                changes.insert(file, vec![("part", new.as_str().into())]);
            }
            // If two pieces became one, the newer file's mark stays
            let mut marked: Vec<&str> = changes.keys().copied().filter(|file| is_marked(file)).collect();
            marked.sort_by(|a, b| models.changed(a).total_cmp(&models.changed(b)));
            marked.pop();
            for file in marked {
                changes.entry(file).or_default().push(("current", false.into()));
            }
            return write_all(notes, changes);
        }
        Sorting::Join(other) => pieces.get(&nfc(other)).ok_or("Those files aren't in the same project")?.clone(),
        Sorting::Alone if pieces.values().filter(|piece| *piece == old).count() == 1 => return Ok(false),
        Sorting::Alone => {
            let label = file_labels(&[&name], "").remove(0);
            free_piece(&label, pieces.values())
        }
    };
    if new == *old {
        return Ok(false);
    }
    for (file, piece) in pieces.iter().filter(|(_, piece)| [old, &new].contains(piece)) {
        changes.insert(file, vec![("part", shorten(piece, LONGEST_PIECE).into())]);
    }
    let mut its = vec![("part", shorten(&new, LONGEST_PIECE).into())];
    let has_mark = pieces.iter().any(|(file, piece)| *piece == new && is_marked(file));
    if has_mark || matches!(sorting, Sorting::Alone) {
        its.push(("current", false.into()));
    }
    changes.insert(&name, its);
    write_all(notes, changes)
}

fn write_all(notes: &mut Object, changes: BTreeMap<&str, Vec<(&'static str, Value)>>) -> Result<bool, String> {
    for (file, fields) in changes {
        write_about(notes, file, fields)?;
    }
    Ok(true)
}

/// The name, or "name 2" and so on if another piece has it. It leaves room for the number.
fn free_piece<'a>(name: &str, taken: impl Iterator<Item = &'a String>) -> String {
    let taken: Vec<String> = taken.map(|piece| piece.to_lowercase()).collect();
    let name = shorten(name, LONGEST_PIECE - 4);
    let mut names = std::iter::once(name.clone()).chain((2..).map(|count: u64| format!("{name} {count}")));
    names.find(|name| !taken.contains(&name.to_lowercase())).expect("there's always another number")
}

/// Chooses the model that shows inside the project's drawer. It's a file's note, so it survives a rename.
pub fn choose_for_drawer(notes: &mut Object, name: &str, on: bool) -> Result<(), String> {
    for other in named(notes) {
        write_about(notes, &other, [("drawer", false.into())])?;
    }
    write_about(notes, name, [("drawer", on.into())])
}

/// Chooses the project's main picture, or none.
pub fn choose_photo(notes: &mut Object, name: &str) {
    notes.shift_remove("photo");
    if !name.is_empty() {
        notes.insert("photo".to_owned(), nfc(name).into());
    }
}

/// What a renamed or moved file keeps of what's written about it, or None if there's nothing to carry over.
pub fn carried(from: &Object, old: &str, to: &Object, new: &str, is_same_project: bool) -> Option<Object> {
    let mut kept = about(from, &nfc(old))?.clone();
    if !is_same_project {
        // Which piece it was, and which of its files to print, was about the old one
        kept.retain(|field, _| field != "part" && field != "current");
    }
    (!kept.is_empty() && about(to, &nfc(new)).is_none()).then_some(kept)
}

/// Puts down what `carried` gave, and takes it off the old name.
pub fn carry(notes: &mut Object, new: &str, kept: Object, old: Option<&str>) -> Result<(), String> {
    write_about(notes, new, [])?;
    let files = notes.get_mut("files").and_then(Value::as_object_mut).ok_or(notes::MISTYPED)?;
    files.insert(nfc(new), kept.into());
    if let Some(old) = old {
        files.shift_remove(&nfc(old));
    }
    Ok(())
}
