//! Brings the spools up to date with what a printer reports.
//!
//! A spool can be known here from an order or by hand, then turn up in the AMS with a tag, then in Bambu's account.
//! The work is in recognizing that those are one spool, and in deciding whose weight to believe.

use super::{BAMBU, Library, Spool, SpoolState, slot_key, tray_key};
use crate::ids::{PrinterId, SpoolId};
use crate::record::Mark;
use crate::time::Moment;
use crate::values::round_to;
use crate::view::printer::{Filament, Tray};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Grams. A printer's estimate can go up by this much without the spool being refilled.
const WOBBLE: f64 = 10.0;

/// Who says what a spool weighs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Printer,
    Cloud,
}

/// Something that was newly seen, and may be a spool that's listed already.
pub struct Sighting<'a> {
    pub line: &'a str,
    pub color: &'a str,
    pub hex: &'a [String],
    pub left: Option<f64>,
    pub source: Source,
}

impl Library {
    /// `trays` is every slot of that printer. Returns whether anything changed, as the others here do.
    pub fn follow(&mut self, trays: &BTreeMap<String, Tray>, printer: &PrinterId, moment: &mut Moment) -> bool {
        let mut has_changed = false;
        for (slot, tray) in trays {
            has_changed |= self.update_slot(&slot_key(printer, slot), tray.filament(), printer, moment);
        }
        self.note_gone(trays, printer) || has_changed
    }

    fn update_slot(&mut self, slot: &str, loaded: Option<&Filament>, printer: &PrinterId, moment: &mut Moment) -> bool {
        let Some(tray) = loaded else { return self.slots.shift_remove(slot).is_some() };
        if !tray.rfid.is_empty() {
            if self.is_hidden(&tray.rfid) {
                return false;
            }
            let has_changed = self.update_tagged(tray, printer, moment);
            return self.slots.shift_remove(slot).is_some() || has_changed;
        }
        let was_set = self.slot_tray.get(slot).and_then(Value::as_str);
        // Else a different filament was set for this slot
        self.slots.contains_key(slot) && was_set != Some(&tray_key(loaded)) && self.slots.shift_remove(slot).is_some()
    }

    fn update_tagged(&mut self, tray: &Filament, printer: &PrinterId, moment: &mut Moment) -> bool {
        let today = moment.today();
        let known = self.spools.iter().position(|spool| spool.rfid == tray.rfid);
        let mut has_changed = known.is_none();
        let at = known.unwrap_or_else(|| {
            let Filament { line, color, hex, left, .. } = tray;
            let sighting = Sighting { line, color, hex, left: *left, source: Source::Printer };
            if let Some(at) = self.twin_of(&sighting) {
                self.spools[at].rfid = tray.rfid.clone();
                self.spools[at].open(&today);
                return at;
            }
            self.spools.push(Spool::from_tray(tray, moment));
            self.spools.len() - 1
        });
        let spool = &mut self.spools[at];
        let has_moved = known.is_some() && spool.seen_in != *printer;
        let has_filament = tray.left.is_some_and(|left| left != 0.0);
        // It stays finished unless it was taken out and put back with filament on it. In another printer, it was
        if spool.state == SpoolState::Finished && !((spool.gone.0 || has_moved) && has_filament) {
            return has_changed;
        }
        if spool.state != SpoolState::Open {
            has_changed = true;
            spool.open(&today);
        }
        if spool.seen_in != *printer {
            has_changed = true;
            spool.seen_in = printer.clone();
        }
        if !spool.empty.is_empty() {
            has_changed = true; // there's filament in the slot again
            spool.empty = String::new();
        }
        // One that was just put in can briefly report 0 before it has been read
        if tray.left == Some(0.0) && spool.left > 50.0 {
            return has_changed;
        }
        spool.take_reading(Source::Printer, tray.left) || has_changed
    }

    /// Where the spool is, entered by hand or from an order, that this must be, so it isn't listed twice: the same
    /// filament, no tag yet, and either unopened or with about the same amount left.
    pub fn twin_of(&self, seen: &Sighting) -> Option<usize> {
        let is_from_cloud = seen.source == Source::Cloud;
        let could_be = |spool: &Spool| {
            spool.rfid.is_empty()
                && spool.state != SpoolState::Finished
                && !(is_from_cloud && !spool.cloud_id.is_null())
                && spool.is_bambus(seen.line, seen.color, seen.hex)
                && (spool.state.is_unopened() || seen.left.is_none_or(|left| (spool.left - left).abs() <= 150.0))
        };
        // Something new in Bambu's library is most likely a delivery; something new in the AMS, a spool already here
        let likely = |state| match (state, is_from_cloud) {
            (SpoolState::Sealed, _) => 1,
            (SpoolState::Ordered, true) | (SpoolState::Open, false) => 0,
            _ => 2,
        };
        let candidates = self.spools.iter().enumerate().filter(|(_, spool)| could_be(spool));
        candidates.min_by_key(|(_, spool)| (likely(spool.state), &spool.added)).map(|(at, _)| at)
    }

    /// Marks finished spools that are in no slot any more. Only the printer that last had one can tell.
    fn note_gone(&mut self, trays: &BTreeMap<String, Tray>, printer: &PrinterId) -> bool {
        if trays.is_empty() {
            return false;
        }
        let loaded: BTreeSet<&str> = trays.values().filter_map(Tray::filament).map(|tray| &*tray.rfid).collect();
        let mut has_changed = false;
        for spool in &mut self.spools {
            let is_away = spool.state == SpoolState::Finished && !loaded.contains(&*spool.rfid);
            if is_away && !spool.gone.0 && spool.seen_in == *printer {
                has_changed = true;
                spool.gone = Mark(true);
            }
        }
        has_changed
    }

    /// These ran out during a print, whatever the estimate says is left on them.
    pub fn ran_out(&mut self, spools: &[SpoolId], moment: &Moment) -> bool {
        let mut has_changed = false;
        for spool in &mut self.spools {
            if spool.state != SpoolState::Finished && spools.contains(&spool.id) {
                has_changed = true;
                spool.empty = moment.today();
            }
        }
        has_changed
    }

    /// Brings back a tagged spool that was deleted here but is loaded in the printer.
    pub fn restore(&mut self, slot: &str, trays: &BTreeMap<String, Tray>, printer: &PrinterId, moment: &mut Moment) {
        self.has_now("hidden", Value::Array(vec![]));
        if let Some(filament) = trays.get(slot).and_then(Tray::filament) {
            self.hidden.retain(|hidden| *hidden != *filament.rfid);
        }
        self.follow(trays, printer, moment);
    }
}

impl Spool {
    fn from_tray(tray: &Filament, moment: &mut Moment) -> Self {
        let mut spool = Self::new(moment);
        spool.brand = BAMBU.to_owned();
        spool.line = tray.line.clone();
        spool.kind = tray.kind.clone();
        spool.color = tray.color.clone();
        spool.hex = tray.hex.clone();
        spool.clear = tray.clear;
        spool.total = tray.total.unwrap_or(1000.0);
        spool.left = tray.left.unwrap_or(spool.total).min(spool.total);
        spool.rfid = tray.rfid.clone();
        spool.opened = moment.today();
        spool
    }

    /// Takes in a new weight. If the spool was weighed by hand, that weight stays, and only what has been used since is
    /// taken off.
    pub fn take_reading(&mut self, source: Source, grams: Option<f64>) -> bool {
        let last = match source {
            Source::Printer => self.seen.printer,
            Source::Cloud => self.seen.cloud,
        };
        let Some(grams) = grams.filter(|grams| Some(*grams) != last) else { return false };
        let is_weighed = !self.weighed.is_empty();
        if is_weighed && last.is_some_and(|last| last < grams && grams <= last + WOBBLE) {
            return false; // and the lower reading stays the one to subtract from, or the same grams would come off twice
        }
        match source {
            Source::Printer => self.seen.printer = Some(grams),
            Source::Cloud => self.seen.cloud = Some(grams),
        }
        let went_up = last.is_some_and(|last| grams > last);
        let printer_reports_it = source == Source::Cloud && self.seen.printer.is_some();
        if is_weighed {
            if printer_reports_it && !self.rfid.is_empty() {
                return true; // the same print isn't taken off twice
            }
            let Some(last) = last else { return true }; // the first since weighing is only a starting point
            if !went_up {
                self.left = round_to(self.left - (last - grams), 1).max(0.0);
                return true;
            }
            self.weighed = String::new(); // refilled, or corrected in Bambu
        }
        if printer_reports_it && grams >= self.left && !went_up {
            return true; // the printer's own number is newer than the copy in Bambu's cloud
        }
        self.left = grams.min(self.total);
        true
    }
}
