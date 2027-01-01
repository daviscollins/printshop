//! What the page shows of a printer.

use crate::catalog::{find_color, hex_color, hex_colors};
use crate::ids::SpoolId;
use crate::json::Object;
use crate::loose::{self, bits, has_bit, number, objects, text, whole, with_ids};
use crate::models::{Ams, Model, Nozzles};
use crate::printer::report::{Known, Stage, ams_of, is_occupied, order};
use crate::spools::clean_tag;
use crate::tools::{self, Tool};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const BOTH_NOZZLES: u64 = 0xE; // in an AMS's `info`: not one nozzle
const SWITCH_BIT: i64 = 29; // in the report's `aux`: a Filament Track Switch is fitted

#[derive(Debug, Serialize)]
pub struct View {
    pub units: Vec<Unit>,
    pub job: Option<Job>,
    pub nozzles: Vec<Nozzle>,
    pub live: BTreeMap<&'static str, i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
}

#[derive(Debug, Serialize)]
pub struct Unit {
    pub id: String,
    pub model: &'static str,
    pub name: String,
    pub built_in: bool,
    pub slots: Vec<Slot>,
    #[serde(flatten)]
    pub air: Air,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<Zone>,
    /// Which nozzle it feeds: a name, "both", "tool1" on a printer with a rack, or "" if there's one or it doesn't say.
    pub feeds: &'static str,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Air {
    pub humidity: Option<f64>,
    pub temp: Option<f64>,
    /// Minutes left.
    pub drying: i64,
}

/// A part of a built-in AMS with its own air.
#[derive(Debug, Serialize)]
pub struct Zone {
    pub slots: Vec<i64>,
    #[serde(flatten)]
    pub air: Air,
}

#[derive(Debug, Serialize)]
pub struct Slot {
    pub id: String,
    pub n: i64,
    #[serde(flatten)]
    pub tray: Tray,
    pub feeding: bool,
    /// Which spool that is. Only once the spools are looked through, in view/state.rs.
    #[serde(flatten)]
    pub spool: Option<InSlot>,
}

/// What printshop knows of a slot, beside what the printer says.
#[derive(Debug, Serialize)]
pub struct InSlot {
    /// Such as "AMS 2 Pro slot 1".
    pub label: String,
    pub spool: Option<SpoolId>,
    pub tagged: bool,
}

/// What's in a slot. An empty one can't have a filament, and a loaded one always does.
#[derive(Clone, Debug)]
pub enum Tray {
    Empty,
    /// A spool without a tag that nobody has set on the printer yet.
    Unnamed,
    Loaded(Filament),
}

#[derive(Clone, Debug, Serialize)]
pub struct Filament {
    /// The tag's number, or "". It never leaves the server.
    #[serde(skip)]
    pub rfid: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub line: String,
    pub color: String,
    pub hex: Vec<String>,
    pub clear: bool,
    pub total: Option<f64>,
    /// Grams, which only a spool with a tag has.
    pub left: Option<f64>,
}

/// Filament that reaches a tool without an AMS.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Outside {
    pub line: String,
    pub hex: Vec<String>,
    pub clear: bool,
}

#[derive(Debug, Serialize)]
pub struct Job {
    pub name: String,
    pub pct: f64,
    pub mins: Option<f64>,
    pub paused: bool,
    pub preparing: bool,
    pub layer: i64,
    pub layers: i64,
    /// Which plate of its file is printing, counted from 1, or 0 if the report doesn't say.
    pub plate: u32,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Nozzle {
    /// "" on a printer with one.
    pub which: &'static str,
    pub size: String,
    pub made: &'static str,
}

/// The page tells these apart by `loaded` and `present`.
impl Serialize for Tray {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Sent<'a> {
            loaded: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            present: Option<bool>,
            #[serde(flatten)]
            filament: Option<&'a Filament>,
        }
        let present = match self {
            Self::Empty => Some(false),
            Self::Unnamed => Some(true),
            Self::Loaded(_) => None,
        };
        Sent { loaded: present.is_none(), present, filament: self.filament() }.serialize(serializer)
    }
}

impl Tray {
    /// `is_felt` says whether the AMS feels a spool in the slot, or None if it doesn't say.
    pub fn read(tray: &Object, is_felt: Option<bool>) -> Self {
        let kind = text(tray.get("tray_type"));
        if is_felt == Some(false) || kind.is_empty() {
            return if is_felt == Some(true) && tray.len() > 1 { Self::Unnamed } else { Self::Empty };
        }
        let tag = clean_tag(tray.get("tray_uuid"));
        let painted = text(tray.get("tray_color"));
        let hex: Vec<String> = match tray.get("cols").and_then(Value::as_array).filter(|cols| !cols.is_empty()) {
            Some(cols) => hex_colors(cols),
            None => hex_color(&painted).into_iter().collect(),
        };
        let line = Some(text(tray.get("tray_sub_brands"))).filter(|line| !line.is_empty()).unwrap_or(kind.clone());
        let known = find_color(&text(tray.get("tray_info_idx")), &text(tray.get("tray_id_name")), &line, &hex)
            .filter(|_| !tag.is_empty());
        let total = number(tray.get("tray_weight")).filter(|grams| *grams != 0.0);
        let transparency = painted.get(6..).unwrap_or("").to_uppercase();
        Self::Loaded(Filament {
            kind,
            line: known.map_or(line, |color| color.line.clone()),
            color: known.map(|color| color.name.clone()).unwrap_or_default(),
            hex,
            clear: !transparency.is_empty() && !transparency.starts_with("FF"),
            total,
            left: if tag.is_empty() { None } else { grams_left(tray, total) },
            rfid: tag,
        })
    }

    pub fn filament(&self) -> Option<&Filament> {
        match self {
            Self::Loaded(filament) => Some(filament),
            Self::Empty | Self::Unnamed => None,
        }
    }
}

fn grams_left(tray: &Object, total: Option<f64>) -> Option<f64> {
    let percent = || number(tray.get("remain")).filter(|percent| (0.0..=100.0).contains(percent));
    let grams = number(tray.get("remain_g")).filter(|grams| *grams >= 0.0);
    grams.or_else(|| Some((total? * percent()? / 100.0).round_ties_even()))
}

impl Known {
    /// `picked` is the AMS chosen in setup, and `is_online` whether the printer is still saying things.
    pub fn view(&self, model: Model, picked: Option<Ams>, is_online: bool) -> View {
        let units = self.view_units(model, picked, is_online);
        View {
            tools: match model.nozzles() {
                Nozzles::Rack(count) => Some(self.tools(count, &units, is_online)),
                Nozzles::One | Nozzles::Two(_) => None,
            },
            units,
            job: self.job(),
            nozzles: self.nozzles(model),
            live: if is_online { self.readings(model) } else { BTreeMap::new() },
        }
    }

    /// What's in each slot.
    pub fn trays(&self) -> BTreeMap<String, Tray> {
        let felt = self.slot_bits();
        let mut trays = BTreeMap::new();
        for (id, unit) in self.units() {
            let slots = slots(id, unit, felt, ams_of(id, unit), &BTreeSet::new());
            trays.extend(slots.into_iter().map(|slot| (slot.id, slot.tray)));
        }
        trays
    }

    /// The AMS units that are connected, apart from one that's part of the printer.
    pub fn connected_units(&self, model: Model, picked: Option<Ams>) -> Vec<Ams> {
        let picked = lite_if_picked(model, picked);
        let kinds = self.units().filter_map(|(id, unit)| ams_of(id, unit).or(picked));
        kinds.filter(|ams| !ams.is_built_in()).collect()
    }

    /// Every unit with its slots, the one that's part of the printer first.
    fn view_units(&self, model: Model, picked: Option<Ams>, is_online: bool) -> Vec<Unit> {
        let feeding = if is_online { self.feeding(model) } else { BTreeSet::new() };
        let felt = self.slot_bits();
        let picked = lite_if_picked(model, picked);
        let mut found: Vec<(&String, &Object)> = self.units().collect();
        found.sort_by_key(|(id, unit)| (!ams_of(id, unit).is_some_and(Ams::is_built_in), order(id)));
        let kinds: Vec<Option<Ams>> = found.iter().map(|(id, unit)| ams_of(id, unit).or(picked)).collect();
        let names = unit_names(&kinds);
        let mut units = Vec::new();
        for (((id, unit), kind), name) in found.into_iter().zip(kinds).zip(names) {
            let (air, zones) = air_of(unit, kind);
            units.push(Unit {
                id: id.clone(),
                model: kind.map_or("", Ams::name),
                name,
                built_in: kind.is_some_and(Ams::is_built_in),
                slots: slots(id, unit, felt, ams_of(id, unit), &feeding),
                air,
                zones,
                feeds: feeds(unit, self.get("aux"), model),
            });
        }
        units
    }

    fn tools(&self, count: u8, units: &[Unit], is_online: bool) -> Vec<Tool> {
        let slots = units.iter().flat_map(|unit| &unit.slots);
        let loaded = slots.filter(|slot| slot.tray.filament().is_some()).map(|slot| slot.id.clone()).collect();
        let mut outside = BTreeMap::new();
        for (_, item) in with_ids(self.get("vir_slot")) {
            let mut tray = item.clone();
            if text(tray.get("tray_type")).is_empty() && !text(tray.get("tray_info_idx")).is_empty() {
                tray.insert("tray_type".to_owned(), "Filament".into());
            }
            if let Tray::Loaded(Filament { line, hex, clear, .. }) = Tray::read(&tray, None) {
                outside.insert(tools::tool_of_outside(item), Outside { line, hex, clear });
            }
        }
        // Outside filament counts as something here, so nothing means a tool change isn't over
        let is_printing = is_online && self.stage().is_some() && self.has_filament();
        tools::view(self, count, is_printing, &loaded, outside)
    }

    pub fn job(&self) -> Option<Job> {
        let stage = self.stage()?;
        Some(Job {
            name: text(self.get("subtask_name")),
            pct: number(self.get("mc_percent")).unwrap_or(0.0),
            mins: number(self.get("mc_remaining_time")),
            paused: stage == Stage::Paused,
            preparing: stage == Stage::Preparing,
            layer: whole(self.get("layer_num")).unwrap_or(0),
            layers: whole(self.get("total_layer_num")).unwrap_or(0),
            plate: plate_of(&text(self.get("gcode_file"))).unwrap_or(0),
        })
    }

    /// What's fitted. With two nozzles each is named, the main one first, and only `device` is believed.
    fn nozzles(&self, model: Model) -> Vec<Nozzle> {
        let Nozzles::Two(names) = model.nozzles() else {
            let kind = text(self.get("nozzle_type"));
            let made =
                [("hardened", "hardened steel"), ("stainless", "stainless steel"), ("tungsten", "tungsten carbide")]
                    .into_iter()
                    .find_map(|(word, made)| kind.to_lowercase().contains(word).then_some(made));
            // Or it's a code, as for a P2S's tungsten carbide one: HS05
            let made = made.unwrap_or_else(|| tools::made_of(&kind));
            return nozzle("", self.get("nozzle_diameter"), made).into_iter().collect();
        };
        let fitted = whole(self.at(&["device", "nozzle", "exist"])).unwrap_or(0) as u64;
        let mut found = BTreeMap::new();
        for (_, item) in with_ids(self.at(&["device", "nozzle", "info"])) {
            let at = whole(item.get("id")).unwrap_or(-1);
            let Some(name) = usize::try_from(at).ok().and_then(|at| names.get(at)) else { continue };
            if fitted == 0 || has_bit(fitted, at) {
                found.insert(
                    *name != "main",
                    nozzle(name, item.get("diameter"), tools::made_of(&text(item.get("type")))),
                );
            }
        }
        found.into_values().flatten().collect()
    }

    /// Temperatures and Wi-Fi strength, leaving out what isn't known or the model doesn't measure.
    pub fn readings(&self, model: Model) -> BTreeMap<&'static str, i64> {
        let within = |name: &str, limit: f64| {
            number(self.get(name)).filter(|t| 0.0 < *t && *t < limit).map(|t| t.round_ties_even() as i64)
        };
        let mut readings = BTreeMap::new();
        let mut read = |name, value: Option<i64>| {
            if let Some(value) = value.filter(|value| *value != 0) {
                readings.insert(name, value);
            }
        };
        read("bed", within("bed_temper", 150.0));
        read("chamber", within("chamber_temper", 90.0).filter(|_| model.about().has_chamber));
        read("wifi", signal(&text(self.get("wifi_signal"))));
        match model.nozzles() {
            Nozzles::One => read("nozzle", within("nozzle_temper", 400.0)),
            Nozzles::Rack(_) => read("nozzle", tools::mounted_temperature(self)),
            // One reading each, and none that could be either's
            Nozzles::Two(names) => {
                for item in objects(self.at(&["device", "extruder", "info"])) {
                    let name = whole(item.get("id")).and_then(|at| names.get(usize::try_from(at).ok()?));
                    if let Some(name) = name {
                        read(name, Some(tools::low_half(item.get("temp"))).filter(|temp| *temp < 400));
                    }
                }
            }
        }
        readings
    }
}

/// The number in "-52dBm".
fn signal(written: &str) -> Option<i64> {
    let digits: String = written.strip_prefix('-')?.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<i64>().ok().map(|strength| -strength)
}

/// The plate a G-code file is of. A P2S says "/data/Metadata/plate_2.gcode".
fn plate_of(gcode: &str) -> Option<u32> {
    let (_, digits) = gcode.strip_suffix(".gcode")?.rsplit_once("plate_")?;
    let is_number = digits.len() <= 4 && digits.bytes().all(|digit| digit.is_ascii_digit());
    digits.parse().ok().filter(|_| is_number)
}

fn nozzle(which: &'static str, size: Option<&Value>, made: &'static str) -> Option<Nozzle> {
    loose::size(size).map(|size| Nozzle { which, size, made })
}

fn slots(id: &str, unit: &Object, felt: Option<u64>, kind: Option<Ams>, feeding: &BTreeSet<String>) -> Vec<Slot> {
    let trays = unit.get("tray").and_then(Value::as_object);
    let mut trays: Vec<_> =
        trays.into_iter().flatten().filter_map(|(id, tray)| Some((id, tray.as_object()?))).collect();
    trays.sort_by_key(|(tray_id, _)| order(tray_id));
    let show = |(tray_id, tray): (&String, &Object)| {
        let slot = format!("{id}-{tray_id}");
        Slot {
            n: order(tray_id) + 1,
            tray: Tray::read(tray, is_occupied(felt, id, tray_id, kind)),
            feeding: feeding.contains(&slot),
            spool: None,
            id: slot,
        }
    };
    trays.into_iter().map(show).collect()
}

/// A lite that doesn't say what it is goes by what was picked in setup.
fn lite_if_picked(model: Model, picked: Option<Ams>) -> Option<Ams> {
    picked.filter(|ams| *ams == Ams::Lite && model.about().ams.contains(&Ams::Lite))
}

/// What each AMS is called: by what it is, numbered only to tell two of a kind apart.
fn unit_names(kinds: &[Option<Ams>]) -> Vec<String> {
    let names: Vec<&str> = kinds.iter().map(|kind| kind.map_or("AMS", Ams::name)).collect();
    fn count(names: &[&str], name: &str) -> usize {
        names.iter().filter(|other| **other == name).count()
    }
    let call = |(at, name): (usize, &&str)| match count(&names, name) {
        1 => (*name).to_owned(),
        _ => format!("{name} #{}", count(&names[..=at], name)),
    };
    names.iter().enumerate().map(call).collect()
}

fn feeds(unit: &Object, aux: Option<&Value>, model: Model) -> &'static str {
    match model.nozzles() {
        Nozzles::One => "",
        Nozzles::Rack(_) if ams_of("", unit).is_some_and(Ams::is_built_in) => "",
        Nozzles::Rack(_) => "tool1",
        Nozzles::Two(names) => match bits(unit.get("info")).map(|info| info >> 8 & 0xF) {
            Some(BOTH_NOZZLES) if has_bit(bits(aux).unwrap_or(0), SWITCH_BIT) => "both",
            Some(at) => names.get(at as usize).copied().unwrap_or(""),
            None => "",
        },
    }
}

/// The air in a unit, or in each of its zones if it has more than one.
fn air_of(unit: &Object, kind: Option<Ams>) -> (Air, Vec<Zone>) {
    match kind {
        Some(Ams::Lite) => (Air::default(), vec![]), // an open one has no sensors or heater
        Some(kind) if kind.is_built_in() => {
            let mut zones: Vec<Zone> = objects(unit.get("zone_info")).map(zone).collect();
            match zones.len() {
                0 => (zone(unit).air, zones),
                1 => (zones.remove(0).air, zones),
                _ => (Air::default(), zones),
            }
        }
        _ => (Air { drying: whole(unit.get("dry_time")).unwrap_or(0), ..air_in(unit) }, vec![]),
    }
}

fn air_in(block: &Object) -> Air {
    let reading = |name| number(block.get(name)).filter(|value| *value != 0.0);
    Air { humidity: reading("humidity_raw"), temp: reading("temp"), drying: 0 }
}

/// `dry_time` means nothing unless its `info` says it's checking whether it can dry, or drying.
fn zone(zone: &Object) -> Zone {
    let is_drying = matches!(bits(zone.get("info")).unwrap_or(0) >> 4 & 0xF, 1 | 2);
    let slots = zone.get("zone_slots").and_then(Value::as_array);
    Zone {
        slots: slots.into_iter().flatten().map(|slot| whole(Some(slot)).unwrap_or(0) + 1).collect(),
        air: Air { drying: if is_drying { whole(zone.get("dry_time")).unwrap_or(0) } else { 0 }, ..air_in(zone) },
    }
}
