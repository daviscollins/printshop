//! The list of upkeep: which jobs there are for a printer, and when each is due.

use super::totals::{self, Totals, Whose, all_prints};
use super::{Care, History};
use crate::ids::PrinterId;
use crate::models::{Every, Job};
use crate::parts::in_use::AmsNamed;
use crate::parts::{Kind, Part, PartState};
use crate::prints::Print;
use crate::time::{DAY, HOUR, Moment, Time};
use crate::values::{round, round_to};
use serde::Serialize;

const MONTH: i64 = 30; // days
const CODES_SHOWN: usize = 6; // of the printer's warnings

/// What a printer's upkeep is worked out from, besides what's kept.
#[derive(Clone, Copy, Debug)]
pub struct About<'a> {
    pub printer: &'a PrinterId,
    /// The prints that were logged for it.
    pub log: &'a [&'a Print],
    pub whose: Whose<'a>,
    /// The serial number of one that was added again and isn't connected yet, which says only whose reading it is.
    pub known: &'a str,
    /// Every warning it shows.
    pub codes: &'a [String],
    pub parts: &'a [Part],
    /// The upkeep of its model. Without a model there is none.
    pub jobs: &'a [Job],
}

/// What the page gets.
#[derive(Debug, Serialize)]
pub struct Shown {
    #[serde(flatten)]
    pub totals: totals::Shown,
    /// Whether past prints from the Bambu account are in it.
    pub account: bool,
    pub tasks: Vec<ShownJob>,
    pub codes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ShownJob {
    pub id: &'static str,
    pub name: &'static str,
    pub must: bool,
    pub how: &'static str,
    /// When it was done last, or 0.
    pub last: f64,
    /// When it counts from.
    pub from: f64,
    /// The spares for it that are here.
    pub have: Vec<String>,
    /// How many prints or hours since.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Counted from when the printer was new.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    pub every: String,
    /// How many are left, or None if it waits for a warning.
    pub left: Option<i64>,
    pub unit: &'static str,
    /// The printer asks for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<bool>,
}

impl Care {
    pub fn view(&self, history: &History, about: About, moment: &Moment) -> Shown {
        let About { printer, log, whose, known, codes, parts, jobs } = about;
        let now = moment.now;
        let running = log.iter().rfind(|print| !print.has_ended()).map(|print| print.started);
        let serial = if whose.serial.is_empty() { known } else { whose.serial };
        let prints = all_prints(history, log, whose);
        let reading = self.reading(printer, serial, whose.model);
        let totals = Totals {
            prints: &prints,
            // One that was never seen to end isn't still going
            running: running.filter(|started| *started != Time(0.0) && now.since(*started) < 30.0 * DAY),
            now,
            reading: reading.as_ref(),
        };
        let upkeep = self.of(printer);
        let since = upkeep.and_then(|upkeep| upkeep.since.0).unwrap_or(now);
        let last = |job: &Job| upkeep.and_then(|upkeep| upkeep.done.get(job.id)).map_or(Time(0.0), |done| done.at);
        let has_dryer = self.has_dryer(printer);
        let fitting: Vec<&Part> = parts.iter().filter(|part| part.fits_model(whose.model)).collect();
        let jobs = jobs.iter().filter(|job| applies(job, parts, has_dryer, printer));
        Shown {
            totals: totals.view(moment),
            account: !history.is_empty(),
            tasks: jobs.map(|job| job.view(last(job), since, &totals, codes, &fitting)).collect(),
            codes: codes.iter().take(CODES_SHOWN).cloned().collect(),
        }
    }
}

/// Whether a job is for what's here. One may need something the printer has to have, or name the AMS units it's for, and
/// then it's left out only if the units set up are all others.
fn applies(job: &Job, parts: &[Part], has_dryer: bool, printer: &PrinterId) -> bool {
    if !(job.needs.is_empty() || job.needs == "dryer" && has_dryer) {
        return false;
    }
    let in_use = parts.iter().filter(|part| part.used(printer) > 0 && part.state == PartState::Here);
    let mut units = in_use.filter_map(|part| if let AmsNamed::Is(ams) = part.ams() { Some(ams) } else { None });
    let mut units = units.by_ref().peekable();
    job.ams.is_empty() || units.peek().is_none() || units.any(|ams| job.ams.contains(&ams))
}

/// "month", "3 months", "week" or "10 days", to follow "every".
pub fn spelled(days: i64) -> String {
    match (days / MONTH, days % MONTH) {
        (1, 0) => "month".to_owned(),
        (months, 0) => format!("{months} months"),
        _ if days == 7 => "week".to_owned(),
        _ => format!("{days} days"),
    }
}

impl Job {
    fn view(&self, last: Time, since: Time, totals: &Totals, codes: &[String], parts: &[&Part]) -> ShownJob {
        let was_done = last != Time(0.0);
        // Nothing logged yet: what Bambu requires counts from the first print, the rest from when this list began
        let first = if self.must { totals.first().unwrap_or(since) } else { since };
        let from = if was_done { last } else { first };
        let mut view = ShownJob {
            id: self.id,
            name: self.name,
            must: self.must,
            how: self.how,
            last: last.0,
            from: from.0,
            have: self.spares(parts),
            count: None,
            all: None,
            every: "when the printer asks".to_owned(),
            left: None,
            unit: "asked",
            says: None,
        };
        match self.every {
            Every::Prints(every) => {
                let count = totals.prints_since(from);
                (view.count, view.left) = (Some(count), Some(i64::from(every) - count));
                (view.every, view.unit) = (format!("{every} prints"), "prints");
            }
            Every::Hours(every) => {
                let is_whole = totals.reading.is_some() && !was_done; // never logged, so it's as old as the printer
                let printed = if is_whole { totals.hours() } else { totals.since(from) / HOUR };
                view.all = is_whole.then_some(true);
                view.count = Some(printed as i64);
                view.left = Some(round_to(f64::from(every) - printed, 3).ceil() as i64);
                (view.every, view.unit) = (format!("{every} hours of printing"), "hours");
            }
            Every::Days(days) => view.due_after(days.into(), "", totals.now),
            Every::Axis(often) => {
                let hours = totals.hours_a_day();
                let months = often.iter().find(|(least, _)| hours >= *least).map_or(1.0, |(_, months)| *months);
                view.due_after(MONTH * months as i64, " at how much you print now", totals.now);
            }
            Every::Warning => {}
        }
        let was_just_done = was_done && totals.now.since(last) < 2.0 * DAY;
        if !was_just_done && codes.iter().any(|code| self.codes.contains(&&**code)) {
            (view.left, view.says) = (Some(0), Some(true));
        }
        view
    }

    /// The names of the spares it takes.
    fn spares(&self, parts: &[&Part]) -> Vec<String> {
        if self.uses.is_empty() {
            return Vec::new();
        }
        let is_for_it = |part: &&&Part| {
            let name = part.name.to_lowercase();
            part.kind == Kind::Care
                && part.state == PartState::Here
                && part.qty != 0
                && self.uses.split('|').any(|word| name.contains(word))
                // The toolhead has a grease of its own, and neither will do for the other
                && name.contains("toolhead") == self.uses.contains("toolhead")
        };
        parts.iter().filter(is_for_it).map(|part| part.name.clone()).collect()
    }
}

impl ShownJob {
    fn due_after(&mut self, days: i64, more: &str, now: Time) {
        let due = self.from + days as f64 * DAY;
        self.every = spelled(days) + more;
        self.left = Some(round((due - now.0) / DAY) as i64);
        self.unit = "days";
    }
}
