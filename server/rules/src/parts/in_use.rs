//! Which printers use an accessory, and how many of it. A part's `in_use` is {printer: how many}, beside `on`, which is
//! true when any printer uses it. One that's `on` without `in_use` is the first printer's, as before there could be
//! several.

use super::{Kind, Part, PartState};
use crate::ids::PrinterId;
use crate::models::Ams;
use crate::pattern::Look;
use crate::pattern::group;
use crate::record::{By, Maybe};

crate::patterns! {
    AMS = r"(?i)\bAMS\b(?:\s?(2\s?Pro|HT|lite)\b)?";
    JUST_AMS = r"(?i)^\s*(?:bambu(?:\s+lab)?\s+)?AMS\s*$";
}

/// Which AMS something is by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmsNamed {
    Is(Ams),
    /// It's one, and the name doesn't say which.
    Unclear,
    No,
}

pub fn ams_named(name: &str) -> AmsNamed {
    let Some(found) = AMS.first_in(name) else { return AmsNamed::No };
    match group(&found, 1).to_lowercase().chars().next() {
        Some('2') => AmsNamed::Is(Ams::TwoPro),
        Some('h') => AmsNamed::Is(Ams::Ht),
        Some(_) => AmsNamed::Is(Ams::Lite),
        None if JUST_AMS.is_in(name) => AmsNamed::Is(Ams::First),
        None => AmsNamed::Unclear,
    }
}

impl Part {
    /// Which AMS it is. Only gear can be one.
    pub fn ams(&self) -> AmsNamed {
        if self.kind == Kind::Gear { ams_named(&self.name) } else { AmsNamed::No }
    }

    /// {printer: how many}. Without `in_use`, all of an AMS is set up, and one of anything else.
    pub fn uses(&self) -> By<i64> {
        if !self.on {
            return By::default();
        }
        self.in_use.0.clone().filter(|uses| !uses.is_empty()).unwrap_or_else(|| {
            let count = if self.ams() == AmsNamed::No { 1 } else { self.qty.max(1) };
            By::from_iter([(PrinterId::first().to_string(), count)])
        })
    }

    pub fn used(&self, printer: &PrinterId) -> i64 {
        self.uses().get(printer.as_str()).copied().unwrap_or(0)
    }

    /// How many no printer uses.
    pub fn free(&self) -> i64 {
        (self.qty - total(&self.uses())).max(0)
    }

    /// `in_use` is left out where it says nothing new, so with one printer the file stays as it was.
    pub fn save_uses(&mut self, mut counts: By<i64>) {
        counts.retain(|_, count| *count > 0);
        self.on = !counts.is_empty();
        self.in_use = Maybe(None);
        // Two hotends in a printer with two nozzles aren't written down for the first: see `count_hotends`
        let is_firsts = counts.iter().all(|(printer, _)| printer == PrinterId::first().as_str());
        if self.on && counts != self.uses() && !(self.kind == Kind::Nozzle && is_firsts) {
            self.in_use = Maybe(Some(counts));
        }
    }

    /// Has a printer use so many, or one, or every AMS there is if no other printer has any. What there isn't enough of
    /// comes off the others.
    pub fn put_on(&mut self, printer: &PrinterId, count: Option<i64>) {
        let mut counts = self.uses();
        counts.remove(printer.as_str());
        let others = total(&counts);
        let all = if self.ams() != AmsNamed::No && others == 0 { self.qty } else { 1 };
        let count = count.unwrap_or(all).min(self.qty);
        let mut over = others + count - self.qty;
        for (_, other) in counts.iter_mut() {
            let less = over.min(*other).max(0);
            *other -= less;
            over -= less;
        }
        counts.set(printer.as_str(), count);
        self.save_uses(counts);
    }

    pub fn take_off(&mut self, printer: &PrinterId) {
        let mut counts = self.uses();
        if counts.remove(printer.as_str()).is_some_and(|count| count != 0) {
            self.save_uses(counts);
        }
    }

    /// Never more in use than there are. `printer`, where the count was changed, is the first to have less.
    pub fn trim(&mut self, printer: &PrinterId) {
        let mut counts = self.uses();
        let mut over = total(&counts) - if self.state == PartState::Here { self.qty } else { 0 };
        for is_its_turn in [true, false] {
            for (_, count) in counts.iter_mut().filter(|(one, _)| (*one == printer.as_str()) == is_its_turn) {
                let less = over.min(*count).max(0);
                *count -= less;
                over -= less;
            }
        }
        self.save_uses(counts);
    }
}

fn total(counts: &By<i64>) -> i64 {
    counts.iter().map(|(_, count)| count).sum()
}
