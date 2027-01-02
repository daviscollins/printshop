//! Brings the spools up to date with Bambu's Filament Manager, the filament library of the account.

use super::sync::{Sighting, Source};
use super::{BAMBU, Library, Spool, SpoolState, clean_tag, slot_key};
use crate::catalog::{Color, find_color, hex_colors};
use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose::{id, text};
use crate::pattern::Look;
use crate::printers::Saved;
use crate::record::{Field, Maybe};
use crate::time::Moment;
use crate::values::{is_something, number, start_of};
use serde_json::{Value, json};

crate::patterns! {
    /// "PLA Basic @BBL P2S"
    FOR_A_PRINTER = r"\s+@.*$";
    MAKER = r"^Bambu( Lab)?\s+";
}

crate::record! {
    /// What an entry said of the fields that follow Bambu. Where the owner changed one, it stays until Bambu's changes.
    pub struct Said {
        pub brand: Option<String> = "brand" or None,
        pub line: Option<String> = "line" or None,
        pub kind: Option<String> = "type" or None,
        pub hex: Option<Vec<String>> = "hex" or None,
        pub total: Option<f64> = "total" or None,
    }
}

/// What an entry is.
pub struct Described {
    pub brand: String,
    pub line: String,
    pub kind: String,
    pub hex: Vec<String>,
    /// The catalog's color, if it's one of theirs.
    pub known: Option<&'static Color>,
}

pub fn describe(entry: &Object) -> Described {
    let several = entry.get("colors").and_then(Value::as_array).filter(|colors| !colors.is_empty());
    let hex = several.map_or_else(|| hex_colors(entry.get("color")), hex_colors);
    let named = ["filamentName", "filamentType"].map(|field| text(entry.get(field)));
    let line = named.iter().find(|name| !name.is_empty()).map_or("", String::as_str);
    let line = MAKER.replace_in(&FOR_A_PRINTER.replace_in(line, ""), "");
    let line = if line.is_empty() { "Filament".to_owned() } else { line };
    let brand = text(entry.get("filamentVendor"));
    let is_theirs = ["bambu", "bambulab", "bambu lab"].contains(&&*brand.to_lowercase());
    let known = is_theirs
        .then(|| find_color(&text(entry.get("filamentId")), &text(entry.get("trayIdName")), &line, &hex))
        .flatten();
    Described {
        brand: if is_theirs { BAMBU.to_owned() } else { brand },
        line: known.map_or(line, |color| color.line.clone()),
        kind: text(entry.get("filamentType")),
        hex,
        known,
    }
}

/// Colors are RRGGBBAA, and anything but FF at the end is see-through.
pub fn is_see_through(entry: &Object) -> bool {
    let color = text(entry.get("color"));
    let end: String = color.trim_matches('#').chars().skip(6).take(2).collect();
    !["", "FF"].contains(&&*end.to_uppercase())
}

/// Where Bambu's app says a spool is, or "". That's an AMS and a slot, which every printer has. So with several
/// printers it only counts if something in the entry is a printer's serial number: a guess could take filament off a
/// wrong spool.
pub fn slot_of(entry: &Object, printers: &[Saved]) -> String {
    let ams = entry.get("amsId").filter(|ams| !ams.is_null());
    let slot = entry.get("slotId").filter(|slot| is_something(Some(slot)));
    let (true, Some(ams), Some(slot)) = (is_something(entry.get("inPrinter")), ams, slot) else {
        return String::new();
    };
    let slot = format!("{}-{}", id(ams), id(slot));
    let printer = match printers {
        [] => Some(PrinterId::first()),
        [only] => Some(only.id.clone()),
        several => {
            let is_named =
                |printer: &&Saved| !printer.serial.is_empty() && entry.values().any(|v| id(v) == printer.serial);
            several.iter().find(is_named).map(|printer| printer.id.clone())
        }
    };
    printer.map(|printer| slot_key(&printer, &slot)).unwrap_or_default()
}

impl Library {
    /// `entries` is everything in the account's library, as Bambu sends it. Returns whether anything changed.
    pub fn follow_account(&mut self, entries: &[Object], printers: &[Saved], moment: &mut Moment) -> bool {
        let before = self.clone();
        let mut present = Vec::new();
        for entry in entries {
            let Some(cloud_id) = entry.get("id").filter(|cloud_id| !cloud_id.is_null()) else { continue };
            present.push(cloud_id);
            let tag = clean_tag(entry.get("RFID"));
            if !self.hidden.contains(cloud_id) && !self.is_hidden(&tag) {
                self.follow_entry(entry, cloud_id, &tag, printers, moment);
            }
        }
        for spool in &mut self.spools {
            if !spool.cloud_id.is_null() && !present.contains(&&spool.cloud_id) {
                spool.in_bambu = false;
                spool.mount_at(String::new());
            }
        }
        *self != before
    }

    fn follow_entry(&mut self, entry: &Object, cloud_id: &Value, tag: &str, printers: &[Saved], moment: &mut Moment) {
        let described = describe(entry);
        let weight = number(entry.get("netWeight"));
        let full = number(entry.get("totalNetWeight")).filter(|grams| *grams != 0.0);
        let is_in_printer = is_something(entry.get("inPrinter"));
        let found = self.listed_as(cloud_id, tag).or_else(|| {
            let at = (described.brand == BAMBU).then(|| self.twin_of(&described.sighting(weight))).flatten()?;
            let spool = &mut self.spools[at];
            // It was scanned or added in Bambu's app, so it has arrived
            if spool.state == SpoolState::Ordered {
                let is_full = weight.unwrap_or(0.0) >= full.unwrap_or(spool.total);
                spool.state = if is_full && !is_in_printer { SpoolState::Sealed } else { SpoolState::Open };
            }
            Some(at)
        });
        let is_new = found.is_none();
        let at = found.unwrap_or_else(|| {
            let mut spool = Spool::new(moment);
            spool.note = match entry.get("note") {
                Some(Value::String(note)) => start_of(note, 1000),
                note => start_of(&text(note), 1000),
            };
            self.spools.push(spool);
            self.spools.len() - 1
        });
        let spool = &mut self.spools[at];
        let known = described.known;
        spool.follow_details(described, full);
        if is_new || spool.color.is_empty() {
            if let Some(color) = known {
                spool.color = color.name.clone();
            }
            spool.clear = known.map_or_else(|| is_see_through(entry), |color| color.clear);
        }
        (spool.cloud_id, spool.in_bambu) = (cloud_id.clone(), true);
        if spool.rfid.is_empty() {
            spool.rfid = tag.to_owned();
        }
        // A finished one keeps what was left on it
        if is_new || spool.state != SpoolState::Finished {
            spool.take_reading(Source::Cloud, weight, false);
        }
        spool.left = spool.left.min(spool.total);
        if is_new {
            if is_something(entry.get("depleted")) || spool.left <= 0.0 {
                spool.state = SpoolState::Finished;
            } else if spool.left >= spool.total && !is_in_printer {
                spool.state = SpoolState::Sealed;
            }
        }
        // A refill can't be in a printer without having been put on a spool
        if spool.refill && spool.state.is_unopened() && is_in_printer {
            spool.open(&moment.today());
        }
        spool.mount_at(slot_of(entry, printers));
    }

    /// The spool that an entry was before, or that has its tag. If those are two, they turn out to be one.
    fn listed_as(&mut self, cloud_id: &Value, tag: &str) -> Option<usize> {
        let listed = self.spools.iter().position(|spool| is_something(Some(cloud_id)) && spool.cloud_id == *cloud_id);
        let tagged = self.spools.iter().position(|spool| !tag.is_empty() && spool.rfid == tag);
        match (listed, tagged) {
            (Some(listed), Some(tagged)) if listed != tagged && self.spools[listed].rfid.is_empty() => {
                Some(self.merge(listed, tagged))
            }
            _ => listed.or(tagged),
        }
    }

    /// Two entries are one spool. Returns where the one that's kept is afterwards.
    pub fn merge(&mut self, keep: usize, extra: usize) -> usize {
        let extra_one = self.spools.remove(extra);
        let at = if extra < keep { keep - 1 } else { keep };
        let kept = &mut self.spools[at];
        for spool in self.slots.values_mut().filter(|spool| *spool == extra_one.id.as_str()) {
            *spool = kept.id.as_str().into();
        }
        kept.take_over(extra_one);
        at
    }
}

impl Described {
    /// It as something that was newly seen.
    fn sighting(&self, left: Option<f64>) -> Sighting<'_> {
        let color = self.known.map_or("", |color| &color.name);
        Sighting { line: &self.line, color, hex: &self.hex, left, source: Source::Cloud }
    }
}

impl Spool {
    /// Notes where Bambu's app says it is, also if that's nowhere.
    fn mount_at(&mut self, slot: String) {
        self.source.entry("mount").or_insert_with(|| "".into());
        self.mount = slot;
    }

    /// Follows Bambu's value of each field, unless it was changed here.
    fn follow_details(&mut self, described: Described, full: Option<f64>) {
        let Described { brand, line, kind, hex, known } = described;
        let hex = if hex.is_empty() { known.map_or(hex, |color| color.hex.clone()) } else { hex };
        let total = full.unwrap_or(self.total);
        self.source.entry("bambu").or_insert(Value::Null); // files have it before where it is
        let last = self.bambu.0.take();
        let is_other = |last: Option<&String>, now: &String| last != Some(now);
        let last = last.as_ref();
        if is_other(last.and_then(|last| last.brand.as_ref()), &brand) {
            self.brand = brand.clone();
        }
        if is_other(last.and_then(|last| last.line.as_ref()), &line) {
            self.line = line.clone();
        }
        if is_other(last.and_then(|last| last.kind.as_ref()), &kind) {
            self.kind = kind.clone();
        }
        if last.and_then(|last| last.hex.as_ref()) != Some(&hex) {
            self.hex = hex.clone();
        }
        if last.and_then(|last| last.total) != Some(total) {
            self.total = total;
        }
        let said = json!({"brand": brand, "line": line, "type": kind, "hex": hex, "total": total});
        self.bambu = Maybe(<Said as Field>::read(&said));
    }

    /// What's known of another one, which is the same.
    fn take_over(&mut self, other: Spool) {
        (self.rfid, self.left, self.weighed, self.state) = (other.rfid, other.left, other.weighed, other.state);
        self.refill |= other.refill;
        self.seen.printer = other.seen.printer.or(self.seen.printer);
        self.seen.cloud = other.seen.cloud.or(self.seen.cloud);
        self.seen.expected.0 = other.seen.expected.0.or(self.seen.expected.0);
        let texts = [
            (&mut self.place, other.place),
            (&mut self.link, other.link),
            (&mut self.opened, other.opened),
            (&mut self.dried, other.dried),
            (&mut self.note, other.note),
            (&mut self.color, other.color),
        ];
        for (kept, other) in texts.into_iter().filter(|(kept, _)| kept.is_empty()) {
            *kept = other;
        }
        for (kept, other) in [(&mut self.price, other.price), (&mut self.tare, other.tare)] {
            *kept = kept.filter(|value| *value != 0.0).or(other);
        }
    }
}
