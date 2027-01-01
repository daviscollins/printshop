//! Adds up the prints so far.

use super::account::Past;
use super::{History, Reading};
use crate::models::{Model, Serial};
use crate::prints::{FINISHED, Print};
use crate::record::Field;
use crate::time::{DAY, HOUR, MINUTE, Moment, Time};
use crate::values::{round, round_to};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeSet;

/// Two starts this close together are the same print.
pub const SAME_PRINT: f64 = 20.0 * MINUTE;

/// Whose prints to look for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Whose<'a> {
    pub serial: &'a str,
    pub model: Option<Model>,
    /// The serial numbers of the owner's other printers.
    pub others: &'a [String],
    /// The models that prints from a printer that isn't set up can be of to count here, so that none counts twice. None
    /// is one that can't be told.
    pub strays: &'a [Option<Model>],
}

/// The account's prints, plus the ones it doesn't know about, such as those sent over the network. Another model's
/// aren't this printer's, whatever the connected one was saved as, and nor are those of one of the others.
pub fn all_prints(history: &History, log: &[&Print], whose: Whose) -> Vec<Past> {
    let Whose { serial, model, others, strays } = whose;
    let is_own = |print: &Past| !serial.is_empty() && print.serial == serial;
    let could_be = |print: &Past| {
        is_own(print) || (!others.contains(&print.serial) && strays.contains(&Serial::read(&print.serial).model()))
    };
    let mut found: Vec<(&str, &Past)> = history.iter().filter(|(_, print)| could_be(print)).collect();
    if found.iter().any(|(_, print)| is_own(print)) {
        found.retain(|(_, print)| is_own(print));
    }
    let known: BTreeSet<&str> = found.iter().map(|(task, _)| *task).collect();
    let mut prints: Vec<Past> = found.iter().map(|(_, print)| (*print).clone()).collect();
    let is_known = |print: &Print| {
        known.contains(&*print.job) || found.iter().any(|(_, past)| past.start.since(print.started).abs() < SAME_PRINT)
    };
    let is_its = |print: &&&Print| model.is_none_or(|model| print.model == model.name());
    for print in log.iter().filter(is_its).filter(|print| print.is_known() && !is_known(print)) {
        let grams: f64 = print.used.0.iter().flat_map(|used| used.iter().map(|(_, grams)| *grams)).sum();
        prints.extend(<Past as Field>::read(&json!({
            "name": print.name, "start": print.started.0, "end": print.ended.unwrap_or_default().0,
            "ok": print.result == FINISHED, "grams": grams, "mm": 0,
        })));
    }
    prints.sort_by(|a, b| a.start.0.total_cmp(&b.start.0));
    prints
}

/// Every print, with the one that's running. With a `reading` from the printer's screen, the total is that and what was
/// printed after it, so it doesn't matter when an older print turns up.
pub struct Totals<'a> {
    pub prints: &'a [Past],
    pub running: Option<Time>,
    pub now: Time,
    pub reading: Option<&'a Reading>,
}

#[derive(Debug, Serialize)]
pub struct Shown {
    pub hours: f64,
    /// Without the reading.
    pub known: f64,
    pub reading: Option<ShownReading>,
    pub month: f64,
    /// Hours a day.
    pub daily: f64,
    pub prints: usize,
    pub good: usize,
    pub kg: f64,
    pub meters: i64,
    pub longest: Option<Longest>,
    pub since: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct ShownReading {
    pub hours: f64,
    pub at: f64,
}

#[derive(Debug, Serialize)]
pub struct Longest {
    pub name: String,
    pub mins: i64,
}

fn length(print: &Past) -> f64 {
    print.end.since(print.start)
}

impl Totals<'_> {
    /// When the first print began.
    pub fn first(&self) -> Option<Time> {
        let starts = self.prints.iter().map(|print| print.start).chain(self.running);
        starts.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|first| *first != Time(0.0))
    }

    /// Seconds of printing.
    pub fn since(&self, start: Time) -> f64 {
        let part = |print: &Past| (print.end.0.min(self.now.0) - print.start.0.max(start.0)).max(0.0);
        let ended: f64 = self.prints.iter().map(part).sum();
        ended + self.running.map_or(0.0, |running| self.now.0 - running.0.max(start.0))
    }

    /// Over the last 60 days, or since the first print if that's more recent.
    pub fn hours_a_day(&self) -> f64 {
        let span = self.first().map_or(60.0 * DAY, |first| (60.0 * DAY).min(self.now.since(first)).max(7.0 * DAY));
        self.since(Time(self.now.0 - span)) / HOUR / (span / DAY)
    }

    pub fn prints_since(&self, start: Time) -> i64 {
        self.prints.iter().map(|print| print.start).chain(self.running).filter(|began| *began >= start).count() as i64
    }

    fn known(&self) -> f64 {
        let running = self.running.map_or(0.0, |running| self.now.since(running));
        (self.prints.iter().map(length).sum::<f64>() + running) / HOUR
    }

    pub fn hours(&self) -> f64 {
        let read = self.reading.and_then(|reading| Some(reading.hours()? + self.since(reading.at()) / HOUR));
        read.unwrap_or_else(|| self.known())
    }

    pub fn view(&self, moment: &Moment) -> Shown {
        let finished: Vec<&Past> = self.prints.iter().filter(|print| print.ok).collect();
        // The first of those that took equally long
        let longest = finished.iter().rev().max_by(|a, b| length(a).total_cmp(&length(b)));
        Shown {
            hours: round_to(self.hours(), 1),
            known: round_to(self.known(), 1),
            reading: self
                .reading
                .and_then(|reading| Some(ShownReading { hours: reading.hours()?, at: reading.at().0 })),
            month: round_to(self.since(moment.month()) / HOUR, 1),
            daily: round_to(self.hours_a_day(), 1),
            prints: self.prints.len(),
            good: finished.len(),
            kg: round_to(self.prints.iter().map(|print| print.grams).sum::<f64>() / 1000.0, 2),
            meters: round(self.prints.iter().map(|print| print.mm).sum::<f64>() / 1000.0) as i64,
            longest: longest
                .map(|print| Longest { name: print.name.clone(), mins: round(length(print) / MINUTE) as i64 }),
            since: self.first().map(|first| first.0),
        }
    }
}
