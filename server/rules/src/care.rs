//! Printer hours and upkeep. data/care.json has what was done, and data/history.json the past prints from the Bambu
//! account. Nothing here is written to Bambu or a printer.

pub mod account;
pub mod jobs;
pub mod totals;

use crate::care::account::Past;
use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose::objects;
use crate::models::{Job, Model, Serial};
use crate::record::{By, Field, Maybe, Note, read_field, write_field};
use crate::time::{HOUR, Moment, Time};
use crate::values::{is_something, number_below, number_in, text};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// More than a printer's screen can say.
const MOST_HOURS: f64 = 100_000.0;
const COUNTERS_EVERY: f64 = HOUR;

crate::record! {
    pub struct Done {
        pub at: Time = "at" or Time(0.0),
        /// The time before that, for taking it back.
        pub before: Maybe<Time> = "before" or Maybe(None),
    }
}

crate::record! {
    /// What was done on another model, for when that one comes back.
    pub struct Shelved {
        pub done: By<Done> = "done" or By::default(),
        pub since: Maybe<Time> = "since" or Maybe(None),
    }
}

crate::record! {
    pub struct Counted {
        pub at: Time = "at" or Time(0.0),
        pub care: By<String> = "care" or By::default(),
    }
}

crate::record! {
    /// The printer's own upkeep counters, so that their meaning can be worked out.
    pub struct Counters {
        pub last: Maybe<Counted> = "last" or Maybe(None),
        pub first: Maybe<Counted> = "first" or Maybe(None),
    }
}

crate::record! {
    /// What's kept for one printer.
    pub struct Upkeep {
        /// {job: when}
        pub done: By<Done> = "done" or By::default(),
        /// When this began, for jobs that were never logged.
        pub since: Maybe<Time> = "since" or Maybe(None),
        pub shelved: Maybe<By<Shelved>> = "shelved" or Maybe(None),
        pub model: Note = "model" or Note::default(),
        /// Whether the AMS can dry, so its upkeep doesn't come and go with the connection.
        pub dryer: Maybe<bool> = "dryer" or Maybe(None),
        pub counters: Maybe<Counters> = "printer" or Maybe(None),
    }
}

crate::record! {
    /// The hours that a printer's screen said, typed in by the owner.
    pub struct Reading {
        pub printer: PrinterId = "printer" or PrinterId::default(),
        pub model: String = "model" or String::new(),
        pub serial: String = "serial" or String::new(),
        pub hours: Value = "hours" or Value::Null,
        pub at: Value = "at" or Value::Null,
    }
}

/// data/care.json
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Care {
    /// The first printer's. It's at the top of the file, with everything else that's in there.
    first: Upkeep,
    others: By<Upkeep>,
    /// What isn't one is kept as it is.
    readings: Maybe<Vec<Value>>,
    /// When each printer's counters were saved last.
    pub counted: BTreeMap<PrinterId, Time>,
}

/// The past prints from the Bambu account, by Bambu's number.
pub type History = By<Past>;

impl Upkeep {
    fn new(now: Time) -> Self {
        <Self as Field>::read(&json!({"done": {}, "since": now.0})).expect("it's an object")
    }
}

impl Reading {
    /// None if the hours or the time make no sense.
    fn of(value: &Value) -> Option<Self> {
        <Self as Field>::read(value).filter(|reading| reading.hours().is_some())
    }

    /// The hours, if both they and the time make sense.
    pub fn hours(&self) -> Option<f64> {
        number_below(Some(&self.at), 1e11).filter(|at| *at > 0.0)?;
        number_below(Some(&self.hours), 1e7).filter(|hours| (0.0..=MOST_HOURS).contains(hours))
    }

    pub fn at(&self) -> Time {
        Time(number_below(Some(&self.at), 1e11).unwrap_or(0.0))
    }
}

impl Care {
    pub fn from_file(file: Object, wrong: &mut Vec<String>) -> Self {
        Self {
            others: read_field(&file, "printers", By::default(), "", wrong),
            readings: read_field(&file, "readings", Maybe(None), "", wrong),
            first: Upkeep::read(file, "", wrong),
            counted: BTreeMap::new(),
        }
    }

    pub fn write(&self) -> Object {
        let mut file = self.first.write();
        write_field(&mut file, "printers", &self.others, By::default());
        write_field(&mut file, "readings", &self.readings, Maybe(None));
        file
    }

    /// Without a file, this is when it all began.
    pub fn begin(&mut self, now: Time) {
        let new = Upkeep::new(now);
        for (field, value) in new.source {
            self.first.source.entry(field).or_insert(value);
        }
        self.first = <Upkeep as Field>::read(&self.first.source.clone().into()).expect("it's an object");
    }

    fn of(&self, printer: &PrinterId) -> Option<&Upkeep> {
        if printer.is_first() { Some(&self.first) } else { self.others.get(printer.as_str()) }
    }

    fn of_mut(&mut self, printer: &PrinterId, now: Time) -> &mut Upkeep {
        if printer.is_first() {
            return &mut self.first;
        }
        if self.others.get(printer.as_str()).is_none() {
            self.others.set(printer.as_str(), Upkeep::new(now));
        }
        self.others.of(printer.as_str())
    }

    /// Upkeep belongs to one printer. On a change of model what was done is put aside under the old one, and what was
    /// done on the new one before comes back. Returns whether anything changed, as others here do.
    pub fn use_model(&mut self, model: Model, printer: &PrinterId, now: Time) -> bool {
        let upkeep = self.of_mut(printer, now);
        let mut old = upkeep.model.0.clone();
        if old.is_empty() && printer.is_first() {
            old = Model::FIRST.name().to_owned();
        }
        if old == model.name() {
            return false;
        }
        let shelf = upkeep.shelved.0.get_or_insert_default();
        if !old.is_empty() {
            let shelved = json!({"done": upkeep.done.write(), "since": upkeep.since.write()});
            shelf.set(&old, <Shelved as Field>::read(&shelved).expect("it's an object"));
        }
        let kept = shelf.remove(model.name()).unwrap_or_default();
        upkeep.dryer = Maybe(None);
        upkeep.model = model.name().into();
        upkeep.done = kept.done;
        upkeep.since = Maybe(Some(kept.since.0.unwrap_or(now)));
        true
    }

    pub fn remember_dryer(&mut self, has: bool, printer: &PrinterId, now: Time) -> bool {
        if has == self.has_dryer(printer) {
            return false;
        }
        self.of_mut(printer, now).dryer = Maybe(Some(has));
        true
    }

    pub fn has_dryer(&self, printer: &PrinterId) -> bool {
        self.of(printer).is_some_and(|upkeep| upkeep.dryer.0 == Some(true))
    }

    /// Keeps the printer's own counters, the first and the latest.
    pub fn record_counters(&mut self, care: Option<&Value>, printer: &PrinterId, now: Time) -> bool {
        if !care.is_some_and(Value::is_array) {
            return false;
        }
        let named = |name, of: &Object| of.get(name).map_or_else(|| "None".to_owned(), crate::loose::id);
        let counters: By<String> = objects(care).map(|one| (named("id", one), named("info", one))).collect();
        let last_saved = self.counted.get(printer).copied().unwrap_or(Time(0.0));
        let upkeep = self.of_mut(printer, now);
        let kept = upkeep.counters.0.get_or_insert_default();
        let is_known = kept.last.0.as_ref().is_some_and(|last| last.care == counters);
        if counters.is_empty() || is_known || now.since(last_saved) < COUNTERS_EVERY {
            return false;
        }
        let latest = <Counted as Field>::read(&json!({"at": now.0, "care": counters.write()}));
        kept.last = Maybe(latest);
        if kept.first.0.is_none() {
            kept.first = kept.last.clone();
        }
        self.counted.insert(printer.clone(), now);
        true
    }

    // ── the hours on a printer's screen ──

    /// Where a printer's is in the list. It's one machine's, told by its serial number, and goes by the id and model
    /// only while a serial number is missing on either side.
    fn find_reading(&self, printer: &PrinterId, serial: &str, model: Option<Model>) -> Option<usize> {
        let readings = self.newest_first();
        let model = model.map_or("", Model::name);
        let is_its_own = |(_, reading): &&(usize, Reading)| !serial.is_empty() && reading.serial == serial;
        let could_be = |(_, reading): &&(usize, Reading)| {
            let is_same = reading.printer == *printer && reading.model == model;
            is_same && (serial.is_empty() || reading.serial.is_empty())
        };
        readings.iter().find(is_its_own).or_else(|| readings.iter().find(could_be)).map(|(at, _)| *at)
    }

    fn newest_first(&self) -> Vec<(usize, Reading)> {
        let readings = self.readings.0.iter().flatten().enumerate();
        let mut readings: Vec<_> = readings.filter_map(|(at, reading)| Some((at, Reading::of(reading)?))).collect();
        readings.sort_by(|(_, a), (_, b)| b.at().0.total_cmp(&a.at().0));
        readings
    }

    pub fn reading(&self, printer: &PrinterId, serial: &str, model: Option<Model>) -> Option<Reading> {
        self.find_reading(printer, serial, model).and_then(|at| Reading::of(self.readings.0.as_ref()?.get(at)?))
    }

    /// Keeps what the printer's screen says now in place of what it said before. None forgets it.
    pub fn set_reading(
        &mut self,
        printer: &PrinterId,
        serial: &str,
        model: Option<Model>,
        hours: Option<f64>,
        now: Time,
    ) {
        let old = self.find_reading(printer, serial, model);
        let readings = self.readings.0.get_or_insert_default();
        if let Some(old) = old {
            readings.remove(old);
        }
        if let Some(hours) = hours {
            let model = model.map_or("", Model::name);
            let new = json!({"printer": printer, "model": model, "serial": serial, "hours": hours, "at": now.0});
            readings.push(new);
        }
    }

    /// The printer's serial number is known, so a reading entered before that is this machine's from now on.
    pub fn claim_reading(&mut self, printer: &PrinterId, serial: &str, model: Option<Model>) -> bool {
        let name = model.map_or("", Model::name);
        let is_unclaimed = |(_, reading): &&(usize, Reading)| {
            reading.printer == *printer && reading.model == name && reading.serial.is_empty()
        };
        let Some(unclaimed) = self.newest_first().iter().find(is_unclaimed).map(|(at, _)| *at) else { return false };
        if serial.is_empty() {
            return false;
        }
        if let Some(reading) = self.readings.0.as_mut().and_then(|readings| readings.get_mut(unclaimed)) {
            reading["serial"] = serial.into();
        }
        let newest = self.find_reading(printer, serial, model);
        let mut at = 0;
        self.readings.0.get_or_insert_default().retain(|reading| {
            at += 1;
            Some(at - 1) == newest || Reading::of(reading).is_none_or(|reading| reading.serial != serial)
        });
        true
    }

    // ── "I did this" ──

    /// Logs that a job was done, on a given date or now, or takes the last one back.
    pub fn mark(&mut self, body: &Object, jobs: &[Job], printer: &PrinterId, moment: &Moment) -> Result<(), String> {
        let asked = text(body.get("task"), usize::MAX);
        let job = jobs.iter().find(|job| job.id == asked).ok_or("Unknown task")?;
        let is_undone = is_something(body.get("undo"));
        let at = if is_undone { None } else { Some(time_done(body.get("date"), moment)?) };
        let done = &mut self.of_mut(printer, moment.now).done;
        let old = done.get(job.id).cloned();
        let at = at.or_else(|| old.as_ref()?.before.0.filter(|before| *before != Time(0.0)));
        let Some(at) = at else {
            done.remove(job.id);
            return Ok(());
        };
        let mut new = <Done as Field>::read(&json!({"at": at.0})).expect("it's an object");
        new.before = Maybe(old.filter(|_| !is_undone).map(|old| old.at));
        done.set(job.id, new);
        Ok(())
    }
}

/// Whether the account's prints say there's been a printer of this model. If so, prints that were logged under it may
/// be that one's.
pub fn has_seen(history: &History, model: Model) -> bool {
    history.iter().any(|(_, print)| Serial::read(&print.serial).model() == Some(model))
}

fn time_done(given: Option<&Value>, moment: &Moment) -> Result<Time, String> {
    let given = text(given, 100);
    let today = moment.date();
    let day = if given.is_empty() { today } else { given.parse().map_err(|_| "Enter a date".to_owned())? };
    if day.checked_sub(jiff::Span::new().days(1)).is_ok_and(|before| before > today) || day.year() < 2020 {
        return Err("Enter a date that has already passed".to_owned());
    }
    if day >= today {
        return Ok(moment.now);
    }
    let noon = day.at(12, 0, 0, 0).to_zoned_datetime(moment.zone.clone()).map_err(|_| "Enter a date".to_owned())?;
    Ok(Time(noon.timestamp().as_second() as f64))
}

crate::patterns! {
    HOURS = r"(?i)\s*(h|hours?)$";
    /// 1.234 is a thousand in one country and one in another.
    UNCLEAR = r"^[0-9]{1,3}([.,][0-9]{3})+$";
    NUMBER = r"^(?:(?:[0-9]+|[0-9]{1,3}(?:[\s'’][0-9]{3})+)(?:[.,][0-9]{1,2})?|[0-9]{1,3}(?:(?:,[0-9]{3})+\.|(?:\.[0-9]{3})+,)[0-9]{1,2})$";
    BETWEEN_THOUSANDS = r"[\s'’]";
}

/// The hours that were typed, or None for an empty field, which clears them.
pub fn parse_hours(typed: &str) -> Result<Option<f64>, String> {
    use crate::pattern::Look;
    let given = crate::values::trim(typed);
    if given.is_empty() {
        return Ok(None);
    }
    let given = HOURS.replace_in(given, "");
    if UNCLEAR.is_in(&given) {
        return Err("Leave out the comma or point between thousands, like 1234".to_owned());
    }
    if !NUMBER.is_in(&given) {
        return Err("Enter a number, like 968".to_owned());
    }
    let given = BETWEEN_THOUSANDS.replace_in(&given, "").replace(',', ".");
    let written = match given.rsplit_once('.') {
        Some((whole, decimals)) => format!("{}.{decimals}", whole.replace('.', "")),
        None => given,
    };
    match number_in(&written) {
        Some(hours) if hours <= MOST_HOURS => Ok(Some(hours)),
        _ => Err("That's too many hours".to_owned()),
    }
}
