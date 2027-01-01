//! What came out of the printers, in data/prints.json.

use crate::ids::{PrinterId, SpoolId};
use crate::models::Model;
use crate::pattern::{Look, group};
use crate::printer::report::Known;
use crate::projects::names::{base, simplify, split_ending};
use crate::record::{By, Field, Filled, Maybe};
use crate::time::{Moment, Time};
use crate::values::{round, text};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

crate::patterns! {
    /// What's added to a model's name for a print of it.
    PLATE = r"(?i)(_plate_?\d+|\.gcode|\.3mf)+$";
    /// Which of the model's plates it was.
    NUMBER = r"(?i)_plate_?(\d+)(\.gcode|\.3mf)*$";
}

/// Grams. The printer's own estimate moves by less than this without a print.
const LEAST_USED: f64 = 10.0;

pub const FINISHED: &str = "finished";
pub const STOPPED: &str = "stopped";
/// Nobody saw how it ended.
const UNKNOWN: &str = "unknown";

crate::record! {
    /// What was on a spool, for when the spool is gone.
    pub struct Roll {
        pub line: String = "line" or String::new(),
        pub color: String = "color" or String::new(),
        pub hex: Vec<String> = "hex" or Vec::new(),
    }
}

crate::record! {
    pub struct Print {
        pub id: String = "id" or String::new(),
        pub name: String = "name" or String::new(),
        /// Its number, or "0" if it was sent over the home network.
        pub job: String = "job" or String::new(),
        pub model: String = "model" or Model::FIRST.name().to_owned(),
        pub printer: PrinterId = "printer" or PrinterId::first(),
        pub started: Time = "started" or Time(0.0),
        pub ended: Option<Time> = "ended" or None,
        pub result: String = "result" or String::new(),
        /// {spool: the grams on it at the start}, until it ends.
        pub left: Maybe<By<f64>> = "left" or Maybe(None),
        /// {spool: the slot it's in}, until it ends.
        pub slots: Filled<By<String>> = "slots" or Filled::default(),
        /// The spools it was printed from.
        pub fed: Filled<Vec<SpoolId>> = "fed" or Filled::default(),
        /// Those that were nearly gone, and those that read 0 g.
        pub edge: Filled<Vec<SpoolId>> = "edge" or Filled::default(),
        pub empty: Filled<Vec<SpoolId>> = "empty" or Filled::default(),
        pub rolls: Filled<By<Roll>> = "rolls" or Filled::default(),
        pub ran_out: Filled<Vec<SpoolId>> = "ran_out" or Filled::default(),
        /// The spools that were nearly gone and made it to the end.
        pub wins: Filled<Vec<SpoolId>> = "wins" or Filled::default(),
        /// {spool: grams}
        pub used: Maybe<By<f64>> = "used" or Maybe(None),
        /// Which model it was, if the owner said so. "" is none of them.
        pub file: Maybe<String> = "file" or Maybe(None),
    }
}

/// How a print went, without its name.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ending {
    pub result: String,
    pub ended: f64,
}

/// A spool that's being printed from.
#[derive(Clone, Debug)]
pub struct Fed {
    pub spool: SpoolId,
    pub slot: String,
    pub roll: Roll,
    /// It's nearly gone.
    pub on_edge: bool,
    /// It reads 0 g.
    pub is_empty: bool,
}

/// What's in a printer when it reports.
#[derive(Clone, Debug, Default)]
pub struct Loaded {
    /// {spool: grams} for those with a tag.
    pub weights: By<f64>,
    pub fed: Vec<Fed>,
    /// The slots with nothing in them.
    pub emptied: BTreeSet<String>,
}

/// What a printer says it's doing.
#[derive(Clone, Debug, Default)]
pub struct Doing {
    pub stage: String,
    pub name: String,
    pub job: String,
}

impl Doing {
    pub fn of(known: &Known) -> Self {
        let id = |name| Some(text(known.get(name), usize::MAX)).filter(|id| !id.is_empty() && id != "0");
        Self {
            stage: text(known.get("gcode_state"), 100).to_uppercase(),
            name: text(known.get("subtask_name"), usize::MAX),
            // One that was sent over the home network has only the second
            job: id("subtask_id").or_else(|| id("task_id")).unwrap_or_else(|| "0".to_owned()),
        }
    }
}

/// What came of a report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracked {
    pub has_changed: bool,
    /// The spools that ran out just now.
    pub ran_out: Vec<SpoolId>,
}

/// The oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prints(pub Vec<Print>);

impl Print {
    pub fn has_ended(&self) -> bool {
        self.ended.is_some_and(|ended| ended != Time(0.0))
    }

    /// Whether it's known how it went.
    pub fn is_known(&self) -> bool {
        self.has_ended() && [FINISHED, STOPPED].contains(&&*self.result)
    }

    fn end(&mut self, result: &str, now: Time) {
        (self.ended, self.result) = (Some(now), result.to_owned());
    }

    /// Notes the spools feeding it. Returns whether that added anything.
    fn note(&mut self, fed: &[Fed]) -> bool {
        let mut has_changed = false;
        for Fed { spool, slot, roll, on_edge, is_empty } in fed {
            let marks = [(&mut self.fed, true), (&mut self.edge, *on_edge), (&mut self.empty, *is_empty)];
            for (list, _) in marks.into_iter().filter(|(list, is_so)| *is_so && !list.contains(spool)) {
                list.push(spool.clone());
                has_changed = true;
            }
            if self.slots.get(spool.as_str()) != Some(slot) {
                self.slots.set(spool.as_str(), slot.clone());
                has_changed = true;
            }
            self.rolls.set(spool.as_str(), roll.clone());
        }
        has_changed
    }

    fn finish(&mut self, result: &str, weights: &By<f64>, now: Time) {
        let before = self.left.0.take().unwrap_or_default();
        let used = before.iter().filter_map(|(spool, grams)| Some((spool.to_owned(), grams - weights.get(spool)?)));
        self.used = Maybe(Some(used.filter(|(_, g)| *g >= LEAST_USED).map(|(spool, g)| (spool, round(g))).collect()));
        self.slots.0 = By::default();
        if result == FINISHED {
            self.wins.0 = self.edge.iter().filter(|spool| !self.ran_out.contains(spool)).cloned().collect();
        }
        self.end(result, now);
    }
}

impl Prints {
    /// Called with every report.
    pub fn track(
        &mut self,
        doing: &Doing,
        loaded: &Loaded,
        model: Option<Model>,
        printer: &PrinterId,
        moment: &mut Moment,
    ) -> Tracked {
        if doing.name.is_empty() {
            return Tracked::default();
        }
        let now = moment.now;
        let running = self.running_mut(printer);
        let is_same = running.as_ref().is_some_and(|print| print.name == doing.name && print.job == doing.job);
        let changed = Tracked { has_changed: true, ran_out: Vec::new() };
        match (&*doing.stage, running) {
            ("RUNNING" | "PAUSE", Some(print)) if is_same => {
                let is_out =
                    |spool: &SpoolId, slot: &String| loaded.emptied.contains(slot) && !print.ran_out.contains(spool);
                let slots = print.slots.iter().map(|(spool, slot)| (SpoolId::new(spool), slot));
                let ran_out: Vec<SpoolId> =
                    slots.filter(|(spool, slot)| is_out(spool, slot)).map(|(spool, _)| spool).collect();
                print.ran_out.extend(ran_out.iter().cloned());
                let has_changed = print.note(&loaded.fed) || !ran_out.is_empty();
                Tracked { has_changed, ran_out }
            }
            (stage @ ("FINISH" | "FAILED"), Some(print)) if is_same => {
                print.finish(if stage == "FINISH" { FINISHED } else { STOPPED }, &loaded.weights, now);
                changed
            }
            (stage @ ("RUNNING" | "PAUSE" | "PREPARE"), running) if !is_same => {
                if let Some(print) = running {
                    print.end(UNKNOWN, now);
                }
                let mut print = Print::new(doing, &loaded.weights, model.unwrap_or(Model::FIRST), printer, moment);
                if stage != "PREPARE" {
                    print.note(&loaded.fed);
                }
                self.0.push(print);
                changed
            }
            _ => Tracked::default(),
        }
    }

    fn latest(&self, printer: &PrinterId) -> Option<&Print> {
        self.0.iter().rfind(|print| print.printer == *printer)
    }

    fn running_mut(&mut self, printer: &PrinterId) -> Option<&mut Print> {
        self.0.iter_mut().rfind(|print| print.printer == *printer).filter(|print| !print.has_ended())
    }

    /// How a printer's last print went. None if it's still going, or there was none.
    pub fn last(&self, printer: &PrinterId) -> Option<Ending> {
        let latest = self.latest(printer).filter(|print| print.has_ended())?;
        Some(Ending { result: latest.result.clone(), ended: latest.ended?.0 })
    }

    /// The spools that the running print has used so far, also those waiting for their color's next turn.
    pub fn in_print(&self, printer: &PrinterId) -> &[SpoolId] {
        self.latest(printer).filter(|print| !print.has_ended()).map_or(&[], |print| &print.fed)
    }

    /// Says which file a print was, or that it was none of them.
    pub fn assign(&mut self, id: &str, file: &str) -> Result<(), String> {
        let print = self.0.iter_mut().find(|print| print.id == id).ok_or("That print isn't in the log")?;
        print.file = Maybe(Some(file.to_owned()));
        Ok(())
    }

    /// The printer was this model all along, so what was logged under the other is its own.
    pub fn change_model(&mut self, model: Model, before: Model, printer: &PrinterId) {
        let its = |print: &&mut Print| print.model == before.name() && print.printer == *printer;
        for print in self.0.iter_mut().filter(its) {
            print.model = model.name().to_owned();
        }
    }

    /// The printer was removed, so how its print ends will never be known. Returns whether there was one.
    pub fn give_up(&mut self, printer: &PrinterId, now: Time) -> bool {
        self.running_mut(printer).map(|print| print.end(UNKNOWN, now)).is_some()
    }

    /// Prints that were said to be of a file that moved go along.
    pub fn follow(&mut self, moves: &[(String, String)]) {
        let to: std::collections::BTreeMap<&str, &str> =
            moves.iter().map(|(from, to)| (from.as_str(), to.as_str())).collect();
        for file in self.0.iter_mut().filter_map(|print| print.file.0.as_mut()) {
            if let Some(new) = to.get(file.as_str()) {
                *file = (*new).to_owned();
            }
        }
    }

    /// The paths that prints were said to be.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.0.iter().filter_map(|print| print.file.0.as_deref()).filter(|file| !file.is_empty())
    }

    pub fn rename_project(&mut self, old: &str, new: &str) {
        for file in self.0.iter_mut().filter_map(|print| print.file.0.as_mut()) {
            if let Some(rest) = file.strip_prefix(old).filter(|rest| rest.starts_with('/')) {
                *file = format!("{new}{rest}");
            }
        }
    }

    pub fn write(&self) -> Value {
        self.0.write()
    }
}

/// A model that a print can be of. Its names are looked at once for all prints.
#[derive(Clone, Debug)]
pub struct Model3d {
    pub path: String,
    mtime: f64,
    stem: String,
    titles: [String; 2],
    plates: i64,
}

impl Model3d {
    /// `titles` are the project's and the profile's, or "". `plates` is 0 when it isn't known, as for an STL.
    pub fn new(path: &str, mtime: f64, titles: [&str; 2], plates: i64) -> Self {
        let stem = simplify(split_ending(base(path)).0);
        Self { path: path.to_owned(), mtime, stem, titles: titles.map(simplify), plates }
    }
}

/// Which model a print was. Bambu Studio names a print after the file or the project's title. A model with fewer plates
/// than the one printed only shares its name.
pub fn match_file<'a>(name: &str, started: f64, models: &'a [Model3d]) -> Option<&'a str> {
    // A number too long to read is more than any model has
    let plate = NUMBER.first_in(name).map_or(0, |found| group(&found, 1).parse().unwrap_or(i64::MAX));
    let name = simplify(&PLATE.replace_in(name, ""));
    let mut best = None;
    for model in models.iter().filter(|model| model.plates == 0 || plate <= model.plates) {
        let letters = model.stem.chars().count();
        let (score, shared) = if model.stem == name {
            (3, 0)
        } else if letters > 5 && name.starts_with(&model.stem) {
            (2, letters)
        } else if !name.is_empty() && model.titles.contains(&name) {
            (1, 0)
        } else {
            continue;
        };
        let existed = model.mtime <= started + 120.0;
        let rank = (score, shared, existed, model.mtime);
        if best.is_none_or(|(before, _): (_, &str)| rank > before) {
            best = Some((rank, &model.path));
        }
    }
    best.map(|(_, path)| path)
}

impl Print {
    fn new(doing: &Doing, left: &By<f64>, model: Model, printer: &PrinterId, moment: &mut Moment) -> Self {
        let fields = json!({
            "id": moment.new_id(8), "name": doing.name, "job": doing.job, "model": model.name(), "printer": printer,
            "started": moment.now.0, "ended": null, "result": "", "left": left.write(),
        });
        <Self as Field>::read(&fields).expect("it's an object")
    }
}
