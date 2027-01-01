//! What's known of a printer while it's followed. It isn't saved: the printer says it all again.

use crate::ids::PrinterId;
use crate::json::Object;
use crate::models::{Ams, Model};
use crate::printer::report::Known;
use crate::time::Time;
use crate::view::printer::{Tray, View};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// None is connected yet, or only the model was picked.
    #[default]
    Off,
    Connecting,
    Online,
    /// It didn't answer. It's tried again soon.
    Offline,
    /// It answered, and something is wrong that won't pass by itself.
    Error,
}

#[derive(Clone, Debug, Default)]
pub struct Following {
    pub status: Status,
    /// What to tell the owner, or "".
    pub problem: String,
    pub model: Option<Model>,
    /// The AMS picked in setup.
    pub picked: Option<Ams>,
    pub last_report: Time,
    /// When everything was last asked for, which some models can't take often.
    pub asked: Time,
    pub known: Known,
    /// The serial number of the printer that said it.
    pub known_of: String,
    /// {slot: (the tag in it, since when)}
    pub appeared: BTreeMap<String, (String, Time)>,
}

/// What the page gets.
#[derive(Debug, Serialize)]
pub struct Shown {
    pub status: Status,
    #[serde(flatten)]
    pub said: Option<Said>,
}

#[derive(Debug, Serialize)]
pub struct Said {
    #[serde(rename = "error")]
    pub problem: String,
    #[serde(rename = "last")]
    pub last_report: f64,
    #[serde(flatten)]
    pub view: View,
}

impl Following {
    pub fn model(&self) -> Model {
        self.model.unwrap_or(Model::FIRST)
    }

    /// It let us in. Whether it's still the same one decides what's still true of what it said before.
    pub fn connected(&mut self, model: Model, picked: Option<Ams>, serial: &str) {
        (self.model, self.picked) = (Some(model), picked);
        if self.known_of != serial {
            (self.known, self.known_of, self.asked) = (Known::default(), serial.to_owned(), Time(0.0));
        } else if model.about().report_every == 0 {
            self.known = Known::default(); // it's all about to be sent again
        }
    }

    pub fn report(&mut self, report: &Object, now: Time) {
        self.known.add(report, self.model().about().is_partial);
        self.last_report = now;
        (self.status, self.problem) = (Status::Online, String::new());
    }

    /// A spool that two printers say they have is in the one it appeared in last.
    pub fn note_appearances(&mut self, trays: &BTreeMap<String, Tray>, now: Time) {
        for (slot, tray) in trays {
            let tag = tray.filament().map_or("", |filament| &filament.rfid);
            if self.appeared.get(slot).map_or("", |(before, _)| before) != tag {
                self.appeared.insert(slot.clone(), (tag.to_owned(), now));
            }
        }
    }

    pub fn view(&self) -> Shown {
        let said = || Said {
            problem: self.problem.clone(),
            last_report: self.last_report.0,
            view: self.known.view(self.model(), self.picked, self.status == Status::Online),
        };
        Shown { status: self.status, said: (self.status != Status::Off).then(said) }
    }
}

/// {a tag: the printer it appeared in last}. One that's off goes on saying what it had, so after a spool is moved two
/// printers may both say they have it.
pub fn latest_places<'a>(
    printers: impl IntoIterator<Item = (&'a PrinterId, &'a Following)>,
) -> BTreeMap<String, PrinterId> {
    let mut latest: BTreeMap<String, (Time, &PrinterId)> = BTreeMap::new();
    for (printer, following) in printers {
        if following.status == Status::Off {
            continue;
        }
        for (slot, tray) in following.known.trays() {
            let Some(tag) = tray.filament().map(|filament| &filament.rfid).filter(|tag| !tag.is_empty()) else {
                continue;
            };
            let since = following.appeared.get(&slot).map_or(Time(0.0), |(_, since)| *since);
            if latest.get(tag).is_none_or(|(before, _)| since >= *before) {
                latest.insert(tag.clone(), (since, printer));
            }
        }
    }
    latest.into_iter().map(|(tag, (_, printer))| (tag, printer.clone())).collect()
}
