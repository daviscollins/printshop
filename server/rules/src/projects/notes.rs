//! What people write about a project and its files, which is in the project.json inside its folder, so it travels with
//! it.

use super::names::{nfc, split_ending};
use crate::json::Object;
use crate::values::{is_something, trim};
use serde_json::Value;

pub const NOTES: &str = "project.json";
pub const MISTYPED: &str = "project.json has a typo in it, so notes can't be shown or changed until it's fixed.";
pub const IN_ICLOUD: &str = "This project's notes are still in iCloud, not on the Mac running printshop.";

/// What's in a project.json.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    pub fields: Object,
    /// Why it couldn't be read, or "".
    pub bad: &'static str,
    /// Whether there is one at all.
    pub there: bool,
}

impl Notes {
    pub fn bad(why: &'static str) -> Self {
        Self { fields: Object::new(), bad: why, there: true }
    }

    /// A copy to change, unless it couldn't be read.
    pub fn to_change(&self) -> Result<Object, String> {
        if self.bad.is_empty() { Ok(self.fields.clone()) } else { Err(self.bad.to_owned()) }
    }

    pub fn is_on(&self, field: &str) -> bool {
        is_something(self.fields.get(field))
    }

    pub fn status(&self) -> &str {
        self.fields.get("status").and_then(Value::as_str).unwrap_or_default()
    }
}

/// Whether something is written about the folder as a whole, not only about files in it. Notes that can't be read might.
pub fn is_about_folder(notes: &Notes) -> bool {
    !notes.bad.is_empty() || notes.fields.keys().any(|field| field != "files" && notes.is_on(field))
}

/// Takes what was written about a file to the notes of the project it's in now. What's there already stays.
pub fn hand_down(notes: &mut Object, name: &str, theirs: &Object) -> Result<(), String> {
    let files = notes.entry("files").or_insert_with(|| Object::new().into());
    let files = files.as_object_mut().ok_or(MISTYPED)?;
    let mut kept = theirs.clone();
    let name = nfc(name);
    kept.extend(files.get(&name).and_then(Value::as_object).cloned().unwrap_or_default());
    files.insert(name, kept.into());
    Ok(())
}

/// What's written about one file, or None if nothing is.
pub fn about<'a>(notes: &'a Object, name: &str) -> Option<&'a Object> {
    let files = notes.get("files")?.as_object()?;
    // One that was typed in by hand may be written with its accents apart
    let same = || files.iter().rev().find(|(other, about)| nfc(other) == name && about.is_object());
    files.get(name).filter(|about| about.is_object()).or_else(|| same().map(|(_, about)| about))?.as_object()
}

/// The names of the files that something is written about.
pub fn named(notes: &Object) -> Vec<String> {
    let files = notes.get("files").and_then(Value::as_object).into_iter().flatten();
    files.filter(|(_, about)| about.is_object()).map(|(name, _)| nfc(name)).collect()
}

/// Writes about one file. Empty values are left out, and so is a file with nothing written about it.
pub fn write_about(
    notes: &mut Object,
    name: &str,
    fields: impl IntoIterator<Item = (&'static str, Value)>,
) -> Result<(), String> {
    let name = nfc(name);
    let files = notes.entry("files").or_insert_with(|| Object::new().into());
    let files = files.as_object_mut().ok_or(MISTYPED)?;
    let mut about = files.get(&name).and_then(Value::as_object).cloned().unwrap_or_default();
    about.extend(fields.into_iter().map(|(field, value)| (field.to_owned(), value)));
    let is_empty =
        |value: &Value| matches!(value, Value::Null | Value::Bool(false)) || value == "" || value.as_f64() == Some(0.0);
    about.retain(|_, value| !is_empty(value));
    if about.is_empty() {
        files.shift_remove(&name);
    } else {
        files.insert(name, about.into());
    }
    Ok(())
}

/// Marks are left out when they're off, so project.json stays short.
pub fn mark(notes: &mut Object, field: &str, on: bool) {
    notes.shift_remove(field);
    if on {
        notes.insert(field.to_owned(), true.into());
    }
}

/// A name for a file or folder, unless it can't be one.
pub fn check_name(name: Option<&Value>) -> Result<String, String> {
    let written = name.filter(|name| is_something(Some(name))).map(crate::loose::id).unwrap_or_default();
    let written = nfc(&written);
    let name = trim(&written);
    let is_allowed = |letter: char| !"/\\:".contains(letter) && letter >= ' ';
    if name.is_empty() || name.starts_with('.') || !name.chars().all(is_allowed) || name.len() > 200 || name == NOTES {
        return Err("That name won't work as a file or folder name".to_owned());
    }
    Ok(name.to_owned())
}

/// The name, or "name 2" and so on if it's taken. `taken` are in small letters.
pub fn free_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let (stem, ending) = split_ending(name);
    let is_free = |name: &String| !is_taken(&nfc(name).to_lowercase());
    let mut names = std::iter::once(name.to_owned()).chain((2..).map(|count: u64| format!("{stem} {count}{ending}")));
    names.find(is_free).expect("there's always another number")
}
