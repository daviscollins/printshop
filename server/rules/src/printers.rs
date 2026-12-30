//! The owner's printers, in data/printer.json. It holds access codes, so only what's picked out here is ever shown.
//!
//! The first printer's fields are at the top of the file, where they were when there could be only one, so an older
//! printshop still reads them. The others are under `more`, with the same fields. Elsewhere, too, what isn't marked with
//! a printer is the first one's.

pub mod following;

use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose::{objects, text};
use crate::models::{Ams, Model, Serial};
use crate::prints::Print;
use crate::values::is_something;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

/// At the top of the file, but not the first printer's.
const SHARED: [&str; 2] = ["more", "removed"];
/// Of one that was removed. Never its code or certificate.
const REMEMBERED: [&str; 4] = ["name", "model", "ams", "serial"];
/// What the page sends as the id of one to add.
const NEW: &str = "new";

crate::record! {
    pub struct Saved {
        pub id: PrinterId = "id" or PrinterId::default(),
        pub name: String = "name" or String::new(),
        pub model: String = "model" or String::new(),
        /// The one picked in setup, or "".
        pub ams: String = "ams" or String::new(),
        pub ip: String = "ip" or String::new(),
        pub serial: String = "serial" or String::new(),
        pub code: String = "code" or String::new(),
        /// The fingerprint of the certificate it had the first time.
        pub pin: String = "pin" or String::new(),
        /// The serial number it had before it was removed, by which setup tells whether it's really that one.
        pub known: String = "known" or String::new(),
    }
}

impl Saved {
    pub fn is_connected(&self) -> bool {
        !self.ip.is_empty()
    }

    /// None if no model was picked.
    pub fn model(&self) -> Option<Model> {
        Model::named(&self.model)
            .or_else(|| self.is_connected().then(|| Serial::read(&self.serial).model().unwrap_or(Model::FIRST)))
    }

    /// The model that its serial number is, if it's saved as another. The owner switches it.
    pub fn found(&self) -> Option<Model> {
        let is = if self.is_connected() { Serial::read(&self.serial).model() } else { None };
        is.filter(|model| Some(*model) != self.model())
    }

    pub fn picked_ams(&self) -> Option<Ams> {
        Ams::named(&self.ams)
    }
}

/// What the page gets of a printer that's set up.
#[derive(Debug, Serialize)]
pub struct Shown {
    id: String,
    name: String,
    model: &'static str,
    ams: String,
    connection: Option<Connection>,
}

#[derive(Debug, Serialize)]
struct Connection {
    ip: String,
    serial: String,
    has_code: bool,
}

/// The one of `printers` that made a print. A print is only ever its own model's: if the printer it was logged for is
/// another now, or it was logged before there could be several, it's the first one of that model. One that a removed
/// printer made is no other's.
pub fn maker<'a>(printers: &'a [Saved], print: &'a Print) -> &'a PrinterId {
    let is_its = |saved: &&Saved| saved.model == print.model;
    match printers.iter().find(|saved| saved.id == print.printer) {
        Some(saved) if !is_its(&saved) => printers.iter().find(is_its).map_or(&print.printer, |saved| &saved.id),
        _ => &print.printer,
    }
}

/// Which printer a request is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Listed(PrinterId),
    New,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Printers(Object);

impl From<Object> for Printers {
    fn from(file: Object) -> Self {
        Self(file)
    }
}

fn is(entry: &Object, printer: &PrinterId) -> bool {
    entry.get("id").and_then(Value::as_str) == Some(printer.as_str())
}

impl Printers {
    pub fn as_json(&self) -> &Object {
        &self.0
    }

    /// Every printer that was picked, in the order they were added.
    pub fn all(&self) -> Vec<Saved> {
        let mut first = self.of_first();
        let is_picked = is_something(first.get("model")) || is_something(first.get("ip"));
        first.insert("id".to_owned(), PrinterId::first().as_str().into());
        let more = objects(self.0.get("more")).filter(|entry| is_something(entry.get("id"))).cloned();
        let read = |mut entry: Object| {
            if !is_something(entry.get("name")) {
                let model = Some(text(entry.get("model"))).filter(|model| !model.is_empty());
                entry.insert("name".to_owned(), model.unwrap_or_else(|| "Printer".to_owned()).into());
            }
            Saved::read(entry, "", &mut Vec::new())
        };
        is_picked.then_some(first).into_iter().chain(more).map(read).collect()
    }

    pub fn get(&self, printer: &PrinterId) -> Option<Saved> {
        self.all().into_iter().find(|saved| saved.id == *printer)
    }

    /// Of the first, only what's its own.
    fn of_first(&self) -> Object {
        self.0.iter().filter(|(key, _)| !SHARED.contains(&key.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    fn list(&mut self, name: &str) -> &mut Vec<Value> {
        let list = self.0.entry(name).or_insert_with(|| Value::Array(Vec::new()));
        if !list.is_array() {
            *list = Value::Array(Vec::new());
        }
        list.as_array_mut().expect("it was just made one")
    }

    /// Changes what's saved of a printer, and adds it if it's new. The first's id isn't in the file, and it has a name
    /// only if it was given one.
    pub fn change(&mut self, printer: &PrinterId, edit: impl FnOnce(&mut Object)) {
        if printer.is_first() {
            let mut own = self.of_first();
            edit(&mut own);
            let shared = SHARED.iter().filter_map(|key| self.0.get_key_value(*key));
            own.extend(shared.map(|(key, value)| (key.clone(), value.clone())).collect::<Vec<_>>());
            self.0 = own;
            return;
        }
        let more = self.list("more");
        let there = more.iter_mut().filter_map(Value::as_object_mut).find(|entry| is(entry, printer));
        if let Some(entry) = there {
            return edit(entry);
        }
        let mut entry = Object::from_iter([("id".to_owned(), printer.as_str().into())]);
        edit(&mut entry);
        if entry.len() > 1 {
            more.push(entry.into());
        }
    }

    /// What's remembered of the printers that were removed, the latest last, so one that's added again is the same.
    pub fn removed(&self) -> Vec<Saved> {
        let gone = objects(self.0.get("removed")).filter(|entry| is_something(entry.get("id")));
        gone.map(|entry| Saved::read(entry.clone(), "", &mut Vec::new())).collect()
    }

    /// Forgets how to reach a printer, and remembers which one it was.
    pub fn remove(&mut self, printer: &PrinterId) {
        let entry = if printer.is_first() {
            let own = self.of_first();
            self.0.retain(|key, _| SHARED.contains(&key.as_str()));
            own
        } else {
            let more = self.list("more");
            let at = more.iter().position(|entry| entry.as_object().is_some_and(|entry| is(entry, printer)));
            at.and_then(|at| more.remove(at).as_object().cloned()).unwrap_or_default()
        };
        let serial = Some(text(entry.get("serial"))).filter(|serial| !serial.is_empty());
        let serial = serial.unwrap_or_else(|| text(entry.get("known")));
        let mut kept = Object::from_iter([("id".to_owned(), printer.as_str().into())]);
        for key in REMEMBERED {
            if let Some(value) = entry.get(key).filter(|value| is_something(Some(value))) {
                kept.insert(key.to_owned(), value.clone());
            }
        }
        if !serial.is_empty() {
            kept.insert("serial".to_owned(), serial.clone().into());
        }
        let gone = self.list("removed");
        gone.retain(|other| {
            other
                .as_object()
                .is_some_and(|other| !is(other, printer) && (serial.is_empty() || text(other.get("serial")) != serial))
        });
        gone.push(kept.into());
    }

    /// Lists a removed printer again, not connected.
    pub fn bring_back(&mut self, printer: &PrinterId) {
        let Some(gone) = self.removed().into_iter().find(|gone| gone.id == *printer) else { return };
        let taken: BTreeSet<String> = self.all().iter().map(|other| other.name.to_lowercase()).collect();
        let is_free = !gone.name.is_empty() && !taken.contains(&gone.name.to_lowercase());
        let name = if is_free { gone.name } else { self.name_for(printer, &gone.model) };
        let fields = [("name", name), ("model", gone.model), ("ams", gone.ams), ("known", gone.serial)];
        self.change(printer, |entry| {
            entry.retain(|key, _| key == "id");
            let known = fields.into_iter().filter(|(_, value)| !value.is_empty());
            entry.extend(known.map(|(key, value)| (key.to_owned(), value.into())));
        });
        let gone = self.list("removed");
        gone.retain(|other| other.as_object().is_some_and(|other| !is(other, printer)));
        if gone.is_empty() {
            self.0.shift_remove("removed");
        }
    }

    /// What to call a printer that wasn't given a name, or "" if its model says enough.
    pub fn name_for(&self, printer: &PrinterId, model: &str) -> String {
        let others = self.all().into_iter().filter(|other| other.id != *printer);
        let taken: BTreeSet<String> = others.map(|other| other.name).collect();
        if !taken.contains(model) {
            return String::new();
        }
        (2..).map(|n| format!("{model} {n}")).find(|name| !taken.contains(name)).unwrap_or_default()
    }

    /// The printer a request is about. It's never guessed: that could log or change the wrong one's.
    pub fn asked(&self, body: &Object, may_add: bool) -> Result<Asked, String> {
        let asked = body.get("printer").filter(|asked| is_something(Some(asked)));
        let listed: Vec<PrinterId> = self.all().into_iter().map(|saved| saved.id).collect();
        if may_add && (asked.is_some_and(|asked| asked == NEW) || listed.is_empty()) {
            return Ok(Asked::New);
        }
        if let Some(asked) = asked {
            let is_asked = |id: &PrinterId| asked.as_str() == Some(id.as_str());
            let found = listed.into_iter().find(is_asked);
            return found.map(Asked::Listed).ok_or_else(|| "That printer is no longer set up".to_owned());
        }
        if listed.len() > 1 {
            return Err("Pick a printer".to_owned());
        }
        Ok(Asked::Listed(listed.into_iter().next().unwrap_or_else(PrinterId::first)))
    }

    /// The same, for a change to one that's there.
    pub fn which(&self, body: &Object) -> Result<PrinterId, String> {
        self.asked(body, false).map(|asked| match asked {
            Asked::Listed(printer) => printer,
            Asked::New => PrinterId::first(),
        })
    }

    /// Gives an installation from before there were models its model. `was_in_use` says whether there's no file, though
    /// printshop was used before. Returns whether anything changed.
    pub fn migrate(&mut self, was_in_use: bool) -> bool {
        let first = Saved::read(self.of_first(), "", &mut Vec::new());
        let model = first.model().or(was_in_use.then_some(Model::FIRST));
        let Some(model) = model.filter(|_| first.model.is_empty()) else { return false };
        self.change(&PrinterId::first(), |entry| {
            entry.insert("model".to_owned(), model.name().into());
        });
        true
    }

    /// For setup, without the codes.
    pub fn view(&self) -> Vec<Shown> {
        let show = |saved: Saved| Shown {
            id: saved.id.to_string(),
            model: saved.model().map_or("", Model::name),
            connection: saved.is_connected().then_some(Connection {
                ip: saved.ip,
                serial: saved.serial,
                has_code: !saved.code.is_empty(),
            }),
            name: saved.name,
            ams: saved.ams,
        };
        self.all().into_iter().map(show).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn printers(file: Value) -> Printers {
        file.as_object().cloned().unwrap().into()
    }

    fn two() -> Printers {
        printers(json!({
            "model": "P2S", "ip": "192.168.1.20", "serial": "22E8AJ000000000", "code": "1", "extra": 1,
            "more": [{"id": "b2", "model": "P2S", "name": "Shed", "ip": "192.168.1.21", "serial": "22E8AJ000000001"}],
        }))
    }

    #[test]
    fn the_first_stays_at_the_top_and_others_keep_their_place() {
        let mut both = two();
        both.change(&PrinterId::first(), |entry| {
            entry.insert("pin".to_owned(), "a".into());
        });
        both.change(&PrinterId::new("b2"), |entry| {
            entry.insert("pin".to_owned(), "b".into());
        });
        let keys: Vec<_> = both.as_json().keys().map(String::as_str).collect();
        assert_eq!(keys, ["model", "ip", "serial", "code", "extra", "pin", "more"]);
        assert_eq!(both.all().iter().map(|saved| &*saved.pin).collect::<Vec<_>>(), ["a", "b"]);
        // One that was removed while there was something to save for it doesn't come back
        both.change(&PrinterId::new("gone"), |_| ());
        assert_eq!(both.all().len(), 2);
    }

    #[test]
    fn one_that_was_removed_comes_back_as_it_was_but_not_connected() {
        let mut both = two();
        both.remove(&PrinterId::new("b2"));
        assert_eq!(both.as_json()["more"], json!([]));
        let gone = json!([{"id": "b2", "name": "Shed", "model": "P2S", "serial": "22E8AJ000000001"}]);
        assert_eq!(both.as_json()["removed"], gone);
        both.bring_back(&PrinterId::new("b2"));
        assert_eq!(
            both.as_json()["more"],
            json!([{"id": "b2", "name": "Shed", "model": "P2S", "known": "22E8AJ000000001"}])
        );
        assert!(!both.as_json().contains_key("removed"));
    }

    #[test]
    fn the_first_can_be_removed_and_its_name_can_be_taken() {
        let mut both = two();
        both.remove(&PrinterId::first());
        assert_eq!(both.all().iter().map(|saved| saved.id.to_string()).collect::<Vec<_>>(), ["b2"]);
        both.change(&PrinterId::new("b2"), |entry| {
            entry.insert("name".to_owned(), "P2S".into());
        });
        both.bring_back(&PrinterId::first());
        assert_eq!(both.get(&PrinterId::first()).unwrap().name, "P2S 2");
        assert!(!both.get(&PrinterId::first()).unwrap().is_connected());
    }
}
