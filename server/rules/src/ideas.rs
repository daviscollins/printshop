//! Models saved to a MakerWorld collection called Ideas become projects with the status "idea".
//!
//! Each model is added once. Renaming or deleting its project, or taking it out of the collection, changes nothing here.
//! Its 3MF, the print profile its designer made the default, follows once: slowly, since Bambu blocks addresses that
//! hurry.

use crate::json::Object;
use crate::loose::{id, objects, text};
use crate::pattern::{Look, group};
use crate::projects::Kind;
use crate::projects::names::nfc;
use crate::record::{By, Field, Mark, Maybe};
use crate::shop::Shop;
use crate::time::{DAY, HOUR, Time};
use crate::values::start_of;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Its name on MakerWorld, in any mix of capitals.
const COLLECTION: &str = "ideas";
const LONG_TITLE: usize = 40;
const LONGEST_NAME: usize = 70;
const LONGEST_FILE_NAME: usize = 150; // bytes

crate::patterns! {
    /// Where a long title usually goes on.
    ASIDE = r"(?<=\w{3})(?:, | [-–—|/(] ?)";
    NOT_IN_NAMES = r"\s*[/\\:\x00-\x1f]+\s*";
    MODEL_PAGE = r"/models/(\d+)";
    ENDING = r"(?i)\.3mf$";
}

crate::record! {
    /// A model that was added.
    pub struct Idea {
        /// The project's name at the time.
        pub name: String = "name" or String::new(),
        /// Whether its file has been seen to.
        pub file: Mark = "file" or Mark(false),
        /// How often getting it has failed.
        pub tries: Maybe<i64> = "tries" or Maybe(None),
        /// When to try again.
        pub retry: Maybe<Time> = "retry" or Maybe(None),
    }
}

/// Those that were added, by MakerWorld's number.
pub type Ideas = By<Idea>;

/// Takes over the file, which used to hold only the names.
pub fn read(file: Object, wrong: &mut Vec<String>) -> Ideas {
    let whole = |(key, idea): (String, Value)| (key, if idea.is_object() { idea } else { json!({"name": id(&idea)}) });
    let file: Object = file.into_iter().map(whole).collect();
    By::read_noting(&file.into(), "", wrong).unwrap_or_default()
}

/// What became of an idea.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It's a project now, with this name.
    Added(String),
    /// It has its file, or somebody else put one there.
    HasFile,
    /// The file couldn't be had, this time.
    NoFile,
}

/// Notes what became of one.
pub(crate) fn note(ideas: &mut Ideas, key: &str, outcome: Outcome, now: Time) {
    if let Outcome::Added(name) = outcome {
        let idea = <Idea as Field>::read(&json!({"name": name})).expect("it's an object");
        ideas.set(key, idea);
        return;
    }
    let Some(idea) = ideas.get_mut(key) else { return };
    if outcome == Outcome::HasFile {
        (idea.file, idea.tries, idea.retry) = (Mark(true), Maybe(None), Maybe(None));
        return;
    }
    let tries = idea.tries.0.unwrap_or(0) + 1;
    let wait = (HOUR * f64::from(1 << (tries - 1).clamp(0, 10))).min(DAY);
    (idea.tries, idea.retry) = (Maybe(Some(tries)), Maybe(Some(Time(now.0 + wait))));
}

/// What an idea still needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// Only a note that somebody put a model there.
    Noting,
    /// Its file, for this project.
    File(String),
}

impl Shop {
    /// Whether there's a folder for ideas to go to.
    pub fn takes_ideas(&self) -> bool {
        self.projects.is_connected && self.projects.is_ready && self.projects.error.is_empty()
    }

    /// {MakerWorld's number: the project that links to it}. It finds renamed ones, and all of them if ideas.json is lost.
    pub fn linked_ideas(&self) -> BTreeMap<String, String> {
        let number = |link: &str| MODEL_PAGE.first_in(link).map(|found| group(&found, 1).to_owned());
        let notes = self.projects.notes.iter();
        notes.filter_map(|(name, notes)| Some((number(&text(notes.fields.get("link")))?, name.clone()))).collect()
    }

    pub fn idea_needs(&self, key: &str, now: Time) -> Needs {
        let idea = self.ideas.get(key).filter(|idea| !idea.file.0 && idea.retry.0.is_none_or(|retry| now >= retry));
        let Some(project) = idea.and_then(|_| self.linked_ideas().remove(key)) else { return Needs::Nothing };
        let files = self.projects.tree.get(&project).map_or(&[][..], Vec::as_slice);
        if files.iter().any(|file| file.kind == Kind::Model) { Needs::Noting } else { Needs::File(project) }
    }
}

/// The number of the collection, in the list of all of them.
pub fn find_collection(reply: &Value) -> Option<String> {
    let is_it = |hit: &&Object| text(hit.get("title")).to_lowercase() == COLLECTION;
    objects(reply.get("hits")).find(is_it).and_then(|hit| hit.get("id").filter(|number| !number.is_null())).map(id)
}

/// The title as a folder name. Long ones usually go on after a comma or a dash, so they're cut there.
pub fn project_name(design: &Object) -> String {
    let title = text(design.get("title"));
    let mut title =
        nfc(&title.split(crate::values::is_space).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" "));
    if title.chars().count() > LONG_TITLE {
        title = ASIDE.pieces(&title)[0].to_owned();
    }
    if title.chars().count() > LONGEST_NAME {
        let start = start_of(&title, LONGEST_NAME);
        title = start.rsplit_once(' ').map_or(&*start, |(words, _)| words).to_owned();
    }
    let name = as_name(&title);
    if name.is_empty() { format!("MakerWorld {}", design.get("id").map(id).unwrap_or_default()) } else { name }
}

fn as_name(text: &str) -> String {
    NOT_IN_NAMES.replace_in(text, "-").trim_matches([' ', '.', '-']).to_owned()
}

pub fn link_to(design: &Object) -> String {
    let is_kept = |character: &char| character.is_ascii_alphanumeric() || "_-".contains(*character);
    let slug: String = text(design.get("slug")).chars().filter(is_kept).collect();
    let page = format!("https://makerworld.com/en/models/{}", design.get("id").map(id).unwrap_or_default());
    if slug.is_empty() { page } else { format!("{page}-{slug}") }
}

/// The designer's name for the file, or else the project's.
pub fn file_name(name: Option<&Value>, project: &str) -> String {
    let mut stem = as_name(&ENDING.replace_in(&nfc(&text(name)), ""));
    while stem.len() > LONGEST_FILE_NAME {
        stem.pop();
    }
    format!("{}.3mf", if stem.is_empty() { project } else { &stem })
}

/// The file ending for a picture, going by how it starts, or None if it isn't one.
pub fn picture_ending(picture: &[u8]) -> Option<&'static str> {
    let is_webp = picture.starts_with(b"RIFF") && picture.get(8..12) == Some(b"WEBP");
    let starts: [(&[u8], _); 3] = [(b"\xff\xd8\xff", ".jpg"), (b"\x89PNG\r\n\x1a\n", ".png"), (b"GIF8", ".gif")];
    let known = starts.into_iter().find(|(start, _)| picture.starts_with(start)).map(|(_, ending)| ending);
    known.or(is_webp.then_some(".webp"))
}
