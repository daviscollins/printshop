//! AMS units as equipment: picked in setup, or found on a printer.

use super::in_use::AmsNamed;
use super::{Equipment, Kind, Part, PartState};
use crate::ids::{PartId, PrinterId};
use crate::models::Ams;
use crate::record::{By, Maybe};
use crate::time::Moment;

impl Equipment<'_> {
    /// Lists the AMS picked in setup as set up. One picked before is kept, no longer set up.
    pub fn pick_ams(&mut self, ams: Ams, before: Option<Ams>, printer: &PrinterId, moment: &mut Moment) {
        let is_unit = |part: &Part| part.kind == Kind::Gear && part.state == PartState::Here && part.qty != 0;
        for part in self.library.parts.iter_mut().filter(|part| is_unit(part)) {
            if before.is_some_and(|before| part.ams() == AmsNamed::Is(before)) {
                part.take_off(printer);
            }
        }
        let is_it = |part: &Part| part.ams() == AmsNamed::Is(ams);
        let mine = |parts: &[Part]| -> Vec<usize> {
            (0..parts.len()).filter(|at| is_unit(&parts[*at]) && is_it(&parts[*at])).collect()
        };
        let mine = mine(&self.library.parts);
        let has =
            mine.into_iter().find(|at| self.library.parts[*at].used(printer) > 0 || self.unplugged(*at, printer) > 0);
        let parts = &mut self.library.parts;
        let coming = (0..parts.len()).filter(|at| parts[*at].state != PartState::Here && is_it(&parts[*at]));
        let coming = coming.min_by_key(|at| parts[*at].state != PartState::Ordered);
        if let Some(at) = has {
            if self.library.parts[at].used(printer) == 0 {
                self.plug_in(at, printer, None);
            }
        } else if let Some(at) = coming {
            self.has_come(at, 1, printer, moment); // it was on the way or wished for
        } else {
            let mut part = Part::new(Kind::Gear, ams.name(), moment);
            part.put_on(printer, None);
            self.stock(part, moment);
        }
        self.unplug_the_other_sort(ams, printer);
    }

    /// Takes so many off what was on the way or wished for, and sets them up.
    fn has_come(&mut self, at: usize, count: i64, printer: &PrinterId, moment: &mut Moment) {
        let part = &mut self.library.parts[at];
        part.qty -= count;
        let mut here = part.clone();
        if part.qty <= 0 {
            self.library.parts.remove(at);
        }
        (here.id, here.state, here.qty) = (PartId::new(moment.new_id(8)), PartState::Here, count);
        here.put_on(printer, None);
        self.stock(here, moment);
    }

    /// How many of an AMS this printer could have: those in storage, and those another is listed as using but doesn't
    /// report. An AMS that was moved over is one of these.
    fn unplugged(&mut self, at: usize, printer: &PrinterId) -> i64 {
        let part = &self.library.parts[at];
        let free = part.free();
        let others: Vec<PrinterId> = part.uses().iter().map(|(other, _)| PrinterId::new(other)).collect();
        free + others.iter().filter(|other| *other != printer).map(|other| self.not_reported(at, other)).sum::<i64>()
    }

    fn not_reported(&mut self, at: usize, printer: &PrinterId) -> i64 {
        let reported = self.kept(printer).connected.0.clone().filter(|reported| !reported.is_empty());
        let part = &self.library.parts[at];
        let (AmsNamed::Is(ams), Some(reported)) = (part.ams(), reported) else { return 0 };
        (part.used(printer) - reported.get(ams.name()).copied().unwrap_or(0)).max(0)
    }

    /// Has the printer use so many of an AMS, first of those no other one reports.
    fn plug_in(&mut self, at: usize, printer: &PrinterId, count: Option<i64>) {
        let part = &self.library.parts[at];
        let mut short = count.unwrap_or(1) - part.used(printer) - part.free();
        let others: Vec<PrinterId> = part.uses().iter().map(|(other, _)| PrinterId::new(other)).collect();
        for other in others.iter().filter(|other| *other != printer) {
            let loose = if short > 0 { short.min(self.not_reported(at, other)) } else { 0 };
            if loose > 0 {
                let part = &mut self.library.parts[at];
                let mut counts = part.uses();
                *counts.of(other.as_str()) -= loose;
                part.save_uses(counts);
                short -= loose;
            }
        }
        self.library.parts[at].put_on(printer, count);
    }

    /// A printer takes an AMS lite or boxed units, never both.
    pub(super) fn unplug_the_other_sort(&mut self, ams: Ams, printer: &PrinterId) {
        for part in &mut self.library.parts {
            if let AmsNamed::Is(other) = part.ams()
                && (other == Ams::Lite) != (ams == Ams::Lite)
            {
                part.take_off(printer);
            }
        }
    }

    /// Keeps up with the AMS units a printer reports. Only one that wasn't connected before changes anything, so putting
    /// one in storage or deleting it here isn't undone by the next report. Returns whether anything changed.
    pub fn connected(&mut self, found: &[Ams], printer: &PrinterId, moment: &mut Moment) -> bool {
        let mut now: By<i64> = By::default();
        for ams in found {
            *now.of(ams.name()) += 1;
        }
        let before = self.kept(printer).connected.0.clone().unwrap_or_default();
        if now == before {
            return false;
        }
        for ams in found {
            let count = now.get(ams.name()).copied().unwrap_or(0);
            let is_first = found.iter().find(|other| *other == ams).is_some_and(|first| std::ptr::eq(first, ams));
            if is_first && count > before.get(ams.name()).copied().unwrap_or(0) {
                self.set_up(*ams, count, printer, moment);
                self.unplug_the_other_sort(*ams, printer);
            }
        }
        *self.kept(printer).connected = Maybe(Some(now));
        true
    }

    /// Makes sure a printer has so many of an AMS set up: from storage or a printer that no longer reports it, then what
    /// was on the way or wished for, then new.
    fn set_up(&mut self, ams: Ams, count: i64, printer: &PrinterId, moment: &mut Moment) {
        let could_be = |part: &&Part| [AmsNamed::Is(ams), AmsNamed::Unclear].contains(&part.ams());
        let units: Vec<&Part> = self.library.parts.iter().filter(could_be).collect();
        let has: i64 = units.iter().filter(|part| part.state == PartState::Here).map(|part| part.used(printer)).sum();
        let units: Vec<PartId> = units.into_iter().map(|part| part.id.clone()).collect();
        let mut missing = count - has;
        for id in &units {
            let Some(at) = self.at(id) else { continue };
            let is_here = self.library.parts[at].state == PartState::Here;
            let taken = if is_here { missing.min(self.unplugged(at, printer)) } else { 0 };
            if taken > 0 {
                let count = self.library.parts[at].used(printer) + taken;
                self.plug_in(at, printer, Some(count));
                missing -= taken;
            }
        }
        for state in [PartState::Ordered, PartState::Wishlist] {
            for id in &units {
                let Some(at) = self.at(id) else { continue };
                let part = &self.library.parts[at];
                let taken = missing.min(part.qty);
                if part.state == state && taken > 0 {
                    self.has_come(at, taken, printer, moment);
                    missing -= taken;
                }
            }
        }
        if missing > 0 {
            let mut part = Part::new(Kind::Gear, ams.name(), moment);
            (part.qty, part.note) = (missing, format!("Found on the printer, {}.", moment.today()));
            part.put_on(printer, None);
            self.stock(part, moment);
        }
    }
}
