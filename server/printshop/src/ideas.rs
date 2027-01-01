//! Adds the models of the Ideas collection to the projects. `rules::ideas` says which, and what they're called.

use crate::bambu::Problem;
use crate::client::Client;
use crate::clock::{log, now};
use crate::projects::ProjectDesk;
use crate::shared::Shared;
use crate::web::{Refuse, said};
use rules::ideas::{Needs, Outcome, file_name, find_collection, link_to, picture_ending, project_name};
use rules::json::Object;
use rules::loose::objects;
use rules::projects::LARGEST_FILE;
use rules::shop::{Event, File};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::http::Uri;
use zip::ZipArchive;

const FAVORITES: &str = "/v1/design-service";
const PAGE_SIZE: usize = 50;
const MOST_PAGES: usize = 20;
const FILES_AT_A_TIME: usize = 5;
const PAUSE: Duration = Duration::from_secs(3); // between files
/// Where MakerWorld keeps its pictures, and Bambu its files.
const PICTURE_HOSTS: &[&str] = &[".bblmw.com"];
const FILE_HOSTS: &[&str] = &[".bblmw.com", ".amazonaws.com"];
const SMALLER: &str = "x-oss-process=image/resize,w_1200";
const LARGEST_PICTURE: u64 = 10_000_000;
const NAME: &str = "printshop/1.0";

/// Where ideas come from.
pub trait Source {
    /// Asks Bambu, as whoever is signed in.
    fn ask(&self, path: &str) -> Result<Value, Problem>;

    /// A picture and its ending, or None. An idea is still worth having without its picture.
    fn picture(&self, address: &str) -> Option<(Vec<u8>, &'static str)> {
        fetch_picture(address)
    }

    /// Puts a 3MF at a path.
    fn file(&self, address: &str, to: &Path) -> Result<(), String> {
        fetch_file(address, to)
    }

    fn pause(&self) {
        std::thread::sleep(PAUSE);
    }
}

pub struct Collector<'a, S> {
    pub from: S,
    pub shared: &'a Shared,
    pub projects: &'a ProjectDesk,
    /// The data folder, for files on their way in.
    pub data: &'a Path,
}

fn failed(error: impl Into<Refuse>) -> Problem {
    Problem::Failed(error.into().message)
}

impl<S: Source> Collector<'_, S> {
    pub fn collect(&self) -> Result<(), Problem> {
        if !self.shared.read(|shop| shop.takes_ideas()) {
            return Ok(());
        }
        if self.shared.needs_repair(File::Ideas) {
            return Err(Problem::Failed(format!("{} has to be repaired first", File::Ideas.name())));
        }
        self.add_projects()?;
        self.add_files()
    }

    fn note(&self, key: &str, outcome: Outcome) -> Result<(), Problem> {
        let event = Event::Idea { key: key.to_owned(), outcome };
        self.shared.change(event).map(drop).map_err(failed)
    }

    fn add_projects(&self) -> Result<(), Problem> {
        let Some(collection) = find_collection(&self.from.ask(&format!("{FAVORITES}/my/favorites/listlite"))?) else {
            return Ok(());
        };
        let mut known: BTreeSet<String> = self.shared.read(|shop| {
            let added = shop.ideas.iter().map(|(key, _)| key.to_owned());
            added.chain(shop.linked_ideas().into_keys()).collect()
        });
        for (key, design) in self.designs(&collection)? {
            if !known.insert(key.clone()) {
                continue;
            }
            let picture = self.from.picture(&text(design.get("cover")));
            let picture = picture.as_ref().map(|(picture, ending)| (picture.as_slice(), *ending));
            let name = self.projects.add_idea(&project_name(&design), &link_to(&design), picture).map_err(failed)?;
            self.note(&key, Outcome::Added(name.clone()))?;
            log(format!("ideas: added {name}"));
        }
        Ok(())
    }

    /// Everything in the collection, by its number.
    fn designs(&self, collection: &str) -> Result<Vec<(String, Object)>, Problem> {
        let mut designs: Vec<(String, Object)> = Vec::new();
        let mut offset = 0;
        for _ in 0..MOST_PAGES {
            let collection = number(collection)?;
            let path = format!("{FAVORITES}/favorites/{collection}/designs?limit={PAGE_SIZE}&offset={offset}");
            let reply = self.from.ask(&path)?;
            for design in objects(reply.get("hits")) {
                let Some(key) = design.get("id").and_then(Value::as_i64).map(|number| number.to_string()) else {
                    continue;
                };
                match designs.iter_mut().find(|(known, _)| *known == key) {
                    Some((_, known)) => known.clone_from(design),
                    None => designs.push((key, design.clone())),
                }
            }
            let here = reply["hits"].as_array().map_or(0, Vec::len);
            offset += here;
            if here == 0 || offset as u64 >= reply["total"].as_u64().unwrap_or(0) {
                break;
            }
        }
        Ok(designs)
    }

    /// Gets the 3MF of ideas that don't have one yet. A failure ends the round, and that one waits its turn.
    fn add_files(&self) -> Result<(), Problem> {
        let keys: Vec<String> = self.shared.read(|shop| shop.ideas.iter().map(|(key, _)| key.to_owned()).collect());
        let mut fetched = 0;
        for key in keys {
            let project = match self.shared.read(|shop| shop.idea_needs(&key, now())) {
                Needs::Nothing => continue,
                Needs::Noting => {
                    self.note(&key, Outcome::HasFile)?;
                    continue;
                }
                Needs::File(project) => project,
            };
            if fetched == FILES_AT_A_TIME {
                break;
            }
            if fetched > 0 {
                self.from.pause();
            }
            fetched += 1;
            match self.add_file(&key, &project) {
                Ok(name) => {
                    self.note(&key, Outcome::HasFile)?;
                    log(format!("ideas: added {name} to {project}"));
                }
                Err(problem) => {
                    self.note(&key, Outcome::NoFile)?;
                    log(format!("ideas: no file for {project}: {problem}"));
                    break;
                }
            }
        }
        Ok(())
    }

    fn add_file(&self, key: &str, project: &str) -> Result<String, Problem> {
        let design = self.from.ask(&format!("{FAVORITES}/design/{}", number(key)?))?;
        let profile = design.get("defaultInstanceId").map(rules::loose::id).unwrap_or_default();
        let reply = self.from.ask(&format!("{FAVORITES}/instance/{}/f3mf?type=download", number(&profile)?))?;
        let arrived = Arrived(self.data.join(format!(".idea-{}", crate::clock::new_id(8))));
        self.from.file(&text(reply.get("url")), &arrived.0).map_err(Problem::Failed)?;
        let added =
            self.projects.add_file(&arrived.0, project, &file_name(reply.get("name"), project)).map_err(failed)?;
        Ok(text(added.get("name")))
    }
}

/// A file on its way in, which goes again whatever happens.
struct Arrived(PathBuf);

impl Drop for Arrived {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn text(value: Option<&Value>) -> String {
    rules::loose::text(value)
}

/// A number of Bambu's, before it becomes part of an address.
fn number(text: &str) -> Result<i64, Problem> {
    text.parse().map_err(|_| Problem::Failed("Bambu's reply wasn't in the expected format".to_owned()))
}

/// The address, if it's encrypted and one of these websites'.
fn trusted(address: &str, hosts: &[&str]) -> Option<Uri> {
    let address: Uri = address.parse().ok()?;
    let host = address.host()?.to_lowercase();
    let is_theirs = address.scheme_str() == Some("https") && hosts.iter().any(|end| host.ends_with(end));
    is_theirs.then_some(address)
}

fn fetch_picture(address: &str) -> Option<(Vec<u8>, &'static str)> {
    let address = trusted(address, PICTURE_HOSTS)?;
    let query = address.query().filter(|query| !query.is_empty()).unwrap_or(SMALLER);
    let smaller = format!("https://{}{}?{query}", address.authority()?, address.path());
    let answer = Client::new(NAME, Duration::from_secs(25)).get(&smaller, &[]).and_then(|answer| {
        if answer.is_good() { answer.read(LARGEST_PICTURE + 1) } else { Err(format!("error {}", answer.status)) }
    });
    let picture = answer.map_err(|why| log(format!("ideas: no picture: {why}"))).ok()?;
    let ending = picture_ending(&picture).filter(|_| picture.len() as u64 <= LARGEST_PICTURE)?;
    Some((picture, ending))
}

/// The address carries its own signature, so it's used as it is and without the login.
fn fetch_file(address: &str, to: &Path) -> Result<(), String> {
    let link = trusted(address, FILE_HOSTS).ok_or("Bambu gave no link to the file")?;
    let answer = Client::new(NAME, Duration::from_secs(60)).get(&link.to_string(), &[])?;
    if !answer.is_good() {
        return Err(format!("error {}", answer.status));
    }
    keep_model(answer.reader(), to)
}

/// Saves what comes in, if it turns out to be a 3MF, which is a ZIP. It could be an error page, or cut off.
fn keep_model(from: impl Read, to: &Path) -> Result<(), String> {
    let mut file = fs::File::create_new(to).map_err(|error| said(&error))?;
    let size = io::copy(&mut from.take(LARGEST_FILE + 1), &mut file).map_err(|error| said(&error))?;
    if size > LARGEST_FILE {
        return Err("The file is too big".to_owned());
    }
    let whole = fs::File::open(to).map_err(|error| said(&error))?;
    ZipArchive::new(io::BufReader::new(whole)).map(drop).map_err(|_| "What came back isn't a 3MF".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_comes_from_anywhere_else() {
        let not_theirs =
            ["", "http://a.bblmw.com/a", "https://example.com/a", "file:///etc/hosts", "https://xbblmw.com/a"];
        for address in not_theirs {
            assert!(trusted(address, FILE_HOSTS).is_none(), "{address}");
        }
        assert!(trusted("https://a.bblmw.com@example.com/a", FILE_HOSTS).is_none());
        assert!(trusted("https://example.com/#.bblmw.com", FILE_HOSTS).is_none());
        assert!(trusted("https://A.bblmw.com/a.3mf?signature", FILE_HOSTS).is_some());
        assert!(trusted("https://s3.amazonaws.com/a", PICTURE_HOSTS).is_none());
    }

    #[test]
    fn what_comes_back_has_to_be_a_3mf() {
        let folder = std::env::temp_dir();
        let arrived = Arrived(folder.join(crate::clock::new_id(12)));
        assert!(keep_model(&b"<html>"[..], &arrived.0).is_err());
        drop(arrived);
        let arrived = Arrived(folder.join(crate::clock::new_id(12)));
        let mut archive = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        archive.start_file("a", zip::write::SimpleFileOptions::default()).unwrap();
        let whole = archive.finish().unwrap().into_inner();
        assert!(keep_model(&whole[..], &arrived.0).is_ok());
        assert_eq!(fs::read(&arrived.0).unwrap(), whole);
    }
}
