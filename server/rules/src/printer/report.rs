//! What a printer has said so far. Reports after the first only hold what changed, so each is added to what's known.

use crate::json::Object;
use crate::loose::{at, bits, has_bit, id, number, object_in, objects, update, whole, with_ids};
use crate::models::{Ams, Model, Nozzles};
use crate::tools;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const FIRST_AMS_HT: i64 = 128; // AMS HT units are numbered from here
const NOTHING: i64 = 255;

/// Which AMS a unit is, from the last hex digit of its `info`, as Bambu Studio numbers them. None if it doesn't say.
pub fn ams_of(unit_id: &str, unit: &Object) -> Option<Ams> {
    match bits(unit.get("info")).unwrap_or(0) & 0xF {
        1 => Some(Ams::First),
        2 | 5 => Some(Ams::Lite),
        3 => Some(Ams::TwoPro),
        4 => Some(Ams::Ht),
        6 => Some(Ams::ThreeH),
        7 => Some(Ams::ThreeP),
        _ => (order(unit_id) >= FIRST_AMS_HT).then_some(Ams::Ht),
    }
}

/// What a printer is doing, while it's printing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Running,
    Paused,
    Preparing,
}

/// Everything a printer has said. Units and trays are kept by id, as {"ams": {unit: {"tray": {tray: …}}}}.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known(Object);

impl From<Object> for Known {
    fn from(known: Object) -> Self {
        Self(known)
    }
}

impl Known {
    pub fn as_json(&self) -> &Object {
        &self.0
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    /// What's at a path of names, if every step of it is an object.
    pub fn at(&self, path: &[&str]) -> Option<&Value> {
        at(&self.0, path)
    }

    /// Adds a report. `partial` is for a model that sends nothing else after its first, where a tray's `id` and
    /// `state` alone don't mean it was emptied.
    pub fn add(&mut self, report: &Object, partial: bool) {
        for (key, value) in report {
            match (key.as_str(), value) {
                ("ams", Value::Object(ams)) => add_ams(object_in(&mut self.0, "ams"), ams, partial),
                ("ams", _) => {}
                ("device", Value::Object(device)) => add_device(object_in(&mut self.0, "device"), device),
                ("vir_slot", Value::Array(outside)) => {
                    let merged = tools::add_outside(self.0.get(key), outside);
                    self.0.insert(key.clone(), merged);
                }
                _ => add_value(&mut self.0, key, value),
            }
        }
    }

    pub fn stage(&self) -> Option<Stage> {
        match self.0.get("gcode_state")?.as_str()?.to_uppercase().as_str() {
            "RUNNING" => Some(Stage::Running),
            "PAUSE" => Some(Stage::Paused),
            "PREPARE" | "SLICING" => Some(Stage::Preparing),
            _ => None,
        }
    }

    /// The AMS units, by id.
    pub fn units(&self) -> impl Iterator<Item = (&String, &Object)> {
        let units = self.at(&["ams", "ams"]).and_then(Value::as_object);
        units.into_iter().flatten().filter_map(|(id, unit)| Some((id, unit.as_object()?)))
    }

    /// The AMS's bit field that says which slots hold a spool.
    pub fn slot_bits(&self) -> Option<u64> {
        bits(self.at(&["ams", "tray_exist_bits"]))
    }

    /// Whether the printer's own AMS can dry: then two of its slots are a zone apart. None if it doesn't say.
    pub fn has_dryer(&self) -> Option<bool> {
        self.units().filter(|(id, unit)| ams_of(id, unit).is_some_and(Ams::is_built_in)).find_map(|(_, unit)| {
            let zones = unit.get("zone_info")?.as_array().filter(|zones| !zones.is_empty())?;
            let slots = |zone: &Value| zone.get("zone_slots").and_then(Value::as_array).map_or(0, Vec::len);
            Some(zones.iter().any(|zone| slots(zone) == 2))
        })
    }

    /// The printer's warnings, written the way Bambu's website lists them.
    pub fn health_codes(&self) -> Vec<String> {
        let half =
            |value: Option<&Value>| value.and_then(|value| value.as_i64().or_else(|| id(value).trim().parse().ok()));
        objects(self.get("hms"))
            .filter_map(|warning| Some((half(warning.get("attr"))? as u64) << 32 | half(warning.get("code"))? as u64))
            .map(|code| [48, 32, 16, 0].map(|shift| format!("{:04X}", code >> shift & 0xFFFF)).join("-"))
            .collect()
    }

    /// The number of the slot in use, as the AMS counts them.
    pub(crate) fn tray_now(&self) -> Option<i64> {
        whole(self.at(&["ams", "tray_now"]))
    }

    pub(crate) fn has_filament(&self) -> bool {
        self.tray_now().is_some_and(|now| now != NOTHING)
    }

    /// The slots being printed from, as "<unit>-<tray>". With two nozzles it's what each one holds. Empty without a
    /// print, from the spool on the side, or if the report makes no sense.
    pub fn feeding(&self, model: Model) -> BTreeSet<String> {
        if self.stage().is_none() {
            return BTreeSet::new();
        }
        let slots: Vec<(i64, i64)> = match model.nozzles() {
            Nozzles::Rack(_) => return self.feeding_a_tool().into_iter().collect(),
            Nozzles::Two(_) => self.held().into_iter().filter(|held| *held >= 0).map(unpack).collect(),
            // 0-15 counts the slots of four units; an AMS HT goes by its own number. 254 and 255 are no AMS slot.
            Nozzles::One => match self.tray_now() {
                Some(now @ 0..16) => vec![(now / 4, now % 4)],
                Some(now) if now >= FIRST_AMS_HT => vec![(now, 0)],
                _ => vec![],
            },
        };
        let is_slot = |&(unit, tray): &(i64, i64)| (unit < 4 || (FIRST_AMS_HT..254).contains(&unit)) && tray < 4;
        slots.into_iter().filter(is_slot).map(|(unit, tray)| format!("{unit}-{tray}")).collect()
    }

    /// As `feeding`, on a printer that changes tools. `tray_now` is only a slot's number, and outside filament on tool
    /// 1 reads as slot 1. `snow` has the unit too, but names the next slot before the change is done. So it takes both,
    /// and no change under way.
    fn feeding_a_tool(&self) -> Option<String> {
        let held = self.held().first().copied().filter(|held| *held >= 0)?;
        let (unit, tray) = unpack(held);
        let agrees = self.has_filament() && self.tray_now() == Some(tray);
        (agrees && !tools::is_changing(self) && unit < tools::FED_FROM_OUTSIDE).then(|| format!("{unit}-{tray}"))
    }

    /// What each extruder holds: a unit and a slot packed in one number, or less than 0.
    fn held(&self) -> Vec<i64> {
        let extruders = self.at(&["device", "extruder", "info"]);
        with_ids(extruders).map(|(_, item)| whole(item.get("snow")).unwrap_or(-1)).collect()
    }
}

/// The unit and the slot.
pub(crate) fn unpack(held: i64) -> (i64, i64) {
    (held >> 8, held & 0xFF)
}

fn add_value(known: &mut Object, key: &str, value: &Value) {
    match (known.get_mut(key), value) {
        (Some(Value::Object(known)), Value::Object(new)) => update(known, new),
        _ => {
            known.insert(key.to_owned(), value.clone());
        }
    }
}

/// `device` holds a block for each part of the printer, and a report may carry only some.
fn add_device(known: &mut Object, report: &Object) {
    for (part, value) in report {
        match (part.as_str(), known.get_mut(part), value) {
            ("nozzle", Some(Value::Object(rack)), Value::Object(new)) => tools::add(rack, new),
            _ => add_value(known, part, value),
        }
    }
}

/// The printer sends units and trays as lists.
fn add_ams(known: &mut Object, report: &Object, partial: bool) {
    for (key, value) in report.iter().filter(|(key, _)| *key != "ams") {
        known.insert(key.clone(), value.clone());
    }
    let felt = if partial { bits(known.get("tray_exist_bits")) } else { None };
    let units = object_in(known, "ams");
    for (unit_id, unit) in with_ids(report.get("ams")) {
        let known_unit = object_in(units, &unit_id);
        for (key, value) in unit.iter().filter(|(key, _)| *key != "tray") {
            known_unit.insert(key.clone(), value.clone());
        }
        let kind = ams_of(&unit_id, known_unit);
        let trays = object_in(known_unit, "tray");
        for (tray_id, tray) in with_ids(unit.get("tray")) {
            let is_bare = tray.keys().all(|key| key == "id" || key == "state");
            let is_felt = is_occupied(felt, &unit_id, &tray_id, kind) == Some(true);
            if tray.contains_key("tray_type") || (is_bare && !is_felt) {
                trays.insert(tray_id, Value::Object(tray.clone())); // a full tray, or an emptied one
            } else {
                update(object_in(trays, &tray_id), tray);
            }
        }
    }
    if felt.is_none() {
        return;
    }
    // A slot the AMS says is empty, though nothing was said about its tray
    for (unit_id, unit) in units.iter_mut() {
        let Some(unit) = unit.as_object_mut() else { continue };
        let kind = ams_of(unit_id, unit);
        for (tray_id, tray) in object_in(unit, "tray").iter_mut() {
            if is_occupied(felt, unit_id, tray_id, kind) == Some(false) {
                *tray = json!({ "id": tray_id });
            }
        }
    }
}

/// Reads one slot from the AMS's bit field: four bits to a unit, then one for each AMS HT, then a built-in one's. That
/// one is told by its kind, not by its number.
pub fn is_occupied(bits: Option<u64>, unit: &str, tray: &str, kind: Option<Ams>) -> Option<bool> {
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit()).then(|| text.parse::<u16>().ok()).flatten();
    let (bits, unit, tray) = (bits?, i64::from(digits(unit)?), i64::from(digits(tray)?));
    let at = match kind.and_then(Ams::first_bit) {
        Some(first) => first + tray,
        None if unit < 4 => unit * 4 + tray,
        None if unit >= FIRST_AMS_HT => 16 + unit - FIRST_AMS_HT + tray,
        None => return None,
    };
    Some(has_bit(bits, at))
}

/// By number, with anything else first.
pub(crate) fn order(id: &str) -> i64 {
    number(Some(&id.into())).unwrap_or(0.0) as i64
}
