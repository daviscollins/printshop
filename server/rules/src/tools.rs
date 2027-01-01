//! The rack of tools on a printer that changes them. One is on the head at a time, and slot N feeds tool N.

use crate::json::Object;
use crate::loose::{bit, has_bit, id, integer, number, objects, size, text, update, whole};
use crate::printer::report::{Known, unpack};
use crate::values::round_to;
use crate::view::printer::Outside;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const ON_HEAD: i64 = 16; // an `id` below this is on the head, and from it up in the rack, in order
pub const FED_FROM_OUTSIDE: i64 = 247; // units from here are filament that reaches a tool without an AMS
const FIRST_OUTSIDE: i64 = 255; // tool 1's, counting down from there

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Head,
    Rack,
    /// A position without a tool.
    Empty,
    Unknown,
}

/// A position in the rack, as the page shows it.
#[derive(Debug, Serialize)]
pub struct Tool {
    pub n: i64,
    pub state: Place,
    pub printing: bool,
    #[serde(flatten)]
    pub about: About,
    /// The slot that feeds it, or "".
    pub from: String,
    pub outside: Option<Outside>,
}

/// What's in a position, for the equipment.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fitted {
    pub n: i64,
    pub fitted: bool,
    /// Its serial number, or "" for one without.
    pub sn: String,
    #[serde(flatten)]
    pub about: About,
}

/// What a tool is. All blank if nothing was said about it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct About {
    pub kind: &'static str,
    pub size: String,
    pub made: &'static str,
    pub flow: &'static str,
    pub thick: bool,
    pub temp: Option<i64>,
    pub hours: Option<f64>,
}

/// What a nozzle is made of, from the last two characters of a code like HS01.
pub(crate) fn made_of(code: &str) -> &'static str {
    match code.get(2..4) {
        Some("00") => "stainless steel",
        Some("01") => "hardened steel",
        Some("05") => "tungsten carbide",
        _ => "",
    }
}

fn rack(known: &Known) -> Option<&Object> {
    known.at(&["device", "nozzle"])?.as_object()
}

/// What was reported about each tool, by its address: one less than its number.
fn entries(rack: Option<&Object>) -> BTreeMap<i64, &Object> {
    by_address(rack.and_then(|rack| rack.get("info")))
}

fn by_address(items: Option<&Value>) -> BTreeMap<i64, &Object> {
    let address = |item: &Object| whole(item.get("addr_id")).filter(|address| *address >= 0);
    objects(items).filter_map(|item| Some((address(item)?, item))).collect()
}

/// Where a tool is, or less than 0.
fn position(tool: &Object) -> i64 {
    whole(tool.get("id")).unwrap_or(-1)
}

fn is_on_head(position: i64) -> bool {
    (0..ON_HEAD).contains(&position)
}

/// Adds a report's `device.nozzle` to what's known. It may hold only the tools that changed, told apart by `addr_id`.
/// Their `id` is where they are, so one that arrives on the head sends any other back to the rack.
pub fn add(known: &mut Object, report: &Object) {
    let changed = by_address(report.get("info"));
    let mut tools: BTreeMap<i64, Object> =
        by_address(known.get("info")).into_iter().map(|(address, tool)| (address, tool.clone())).collect();
    for (key, value) in report.iter().filter(|(key, _)| *key != "info" || changed.is_empty()) {
        known.insert(key.clone(), value.clone());
    }
    if changed.is_empty() {
        return;
    }
    let mut moved = BTreeMap::new(); // where each was, and is now
    for (address, new) in changed {
        let tool = tools.entry(address).or_default();
        let before = position(tool);
        update(tool, new);
        moved.insert(address, (before, position(tool)));
    }
    if moved.values().any(|(_, now)| is_on_head(*now)) {
        for (address, tool) in &mut tools {
            if !moved.contains_key(address) && is_on_head(position(tool)) {
                let back = ON_HEAD + address;
                moved.insert(*address, (position(tool), back));
                tool.insert("id".to_owned(), back.into());
            }
        }
    }
    // If the report didn't say which positions are taken, what's known still says where they were
    if let Some(mut taken) = fitted(known).filter(|_| !report.contains_key("exist")) {
        for (before, _) in moved.values() {
            taken &= !bit(*before);
        }
        for (_, now) in moved.values() {
            taken |= bit(*now);
        }
        known.insert("exist".to_owned(), taken.into());
    }
    known.insert("info".to_owned(), tools.into_values().map(Value::Object).collect());
}

/// The same for `vir_slot`, a list with an entry for each tool.
pub fn add_outside(known: Option<&Value>, report: &[Value]) -> Value {
    let mut kept: Vec<Object> = objects(known).filter(|item| item.contains_key("id")).cloned().collect();
    for item in report.iter().filter_map(Value::as_object) {
        let Some(slot) = item.get("id").map(id) else { continue };
        let is_emptied = item.keys().all(|key| key == "id" || key == "state");
        match kept.iter_mut().find(|known| known.get("id").map(id).as_ref() == Some(&slot)) {
            Some(known) if is_emptied => *known = item.clone(),
            Some(known) => update(known, item),
            None => kept.push(item.clone()),
        }
    }
    kept.into_iter().map(Value::Object).collect()
}

/// The positions that are taken, a bit for each.
fn fitted(rack: &Object) -> Option<u64> {
    integer(rack.get("exist")).and_then(|bits| u64::try_from(bits).ok())
}

/// Whether a tool is on its way, or the printer doesn't say.
pub fn is_changing(known: &Known) -> bool {
    let Some(rack) = rack(known) else { return true };
    let from = rack.get("src_id").filter(|id| !id.is_null());
    from.is_none() || from != rack.get("tar_id")
}

/// Whether a tool is on its way. Unlike above, a printer that doesn't say is taken to be at rest.
pub fn is_moving(known: &Known) -> bool {
    let end = |name| rack(known).and_then(|rack| rack.get(name)).filter(|id| !id.is_null());
    end("src_id") != end("tar_id")
}

fn place(taken: Option<u64>, tool: i64, found: &BTreeMap<i64, &Object>) -> Place {
    let here = found.get(&(tool - 1)).map_or(-1, |tool| position(tool));
    let there = || if is_on_head(here) { Place::Head } else { Place::Rack };
    let Some(taken) = taken else {
        return if here < 0 { Place::Unknown } else { there() };
    };
    if has_bit(taken, here) {
        return there();
    }
    let is_in_rack = has_bit(taken, ON_HEAD + tool - 1);
    let is_head_taken = (0..ON_HEAD).any(|at| has_bit(taken, at));
    let is_head_known = found.values().any(|tool| is_on_head(position(tool)) && has_bit(taken, position(tool)));
    // On the head there's a tool nobody has described, which could be this one
    if is_in_rack || (is_head_taken && !is_head_known) { Place::Unknown } else { Place::Empty }
}

/// The number of the tool on the head.
fn mounted_in(taken: Option<u64>, found: &BTreeMap<i64, &Object>) -> Option<i64> {
    found.keys().map(|address| address + 1).find(|tool| place(taken, *tool, found) == Place::Head)
}

/// What's in each position. One that nothing is known about is left out.
pub fn fitted_tools(known: &Known, count: u8) -> Vec<Fitted> {
    let (taken, found) = (rack(known).and_then(fitted), entries(rack(known)));
    let look = |n| {
        let is_fitted = match place(taken, n, &found) {
            Place::Unknown => return None,
            place => place != Place::Empty,
        };
        let tool = found.get(&(n - 1)).filter(|_| is_fitted);
        let sn = tool.map(|tool| serial_of(tool)).unwrap_or_default();
        Some(Fitted { n, fitted: is_fitted, sn, about: tool.map(|tool| describe(tool)).unwrap_or_default() })
    };
    (1..=i64::from(count)).filter_map(look).collect()
}

pub fn serial_of(tool: &Object) -> String {
    let serial = text(tool.get("sn"));
    let is_none = serial.eq_ignore_ascii_case("N/A") || serial.bytes().all(|digit| digit == b'0');
    if is_none { String::new() } else { serial }
}

/// The current temperature is in the low 16 bits of `temp`, the target above.
pub(crate) fn low_half(temp: Option<&Value>) -> i64 {
    integer(temp).unwrap_or(0) & 0xFFFF
}

pub fn temperature(tool: &Object) -> Option<i64> {
    Some(low_half(tool.get("temp"))).filter(|temp| (1..400).contains(temp))
}

/// The number of the tool on the head.
pub fn mounted(known: &Known) -> Option<i64> {
    mounted_in(rack(known).and_then(fitted), &entries(rack(known)))
}

/// None without a tool on the head. The report's own `nozzle_temper` can be a parked tool's.
pub fn mounted_temperature(known: &Known) -> Option<i64> {
    temperature(entries(rack(known)).get(&(mounted(known)? - 1))?)
}

/// Every position, in order. `loaded` holds the slots with filament, and `outside` the filament that reaches a tool
/// without an AMS, by the tool's number.
pub fn view(
    known: &Known,
    count: u8,
    is_printing: bool,
    loaded: &BTreeSet<String>,
    mut outside: BTreeMap<i64, Outside>,
) -> Vec<Tool> {
    let rack = rack(known);
    let (taken, found) = (rack.and_then(fitted), entries(rack));
    let is_printing = is_printing && !is_changing(known);
    let head = mounted_in(taken, &found);
    let show = |n| {
        let state = match place(taken, n, &found) {
            Place::Head if head != Some(n) => Place::Unknown, // there's only one
            state => state,
        };
        let tool = found.get(&(n - 1)).filter(|_| matches!(state, Place::Head | Place::Rack));
        let from = tool.and_then(|tool| fed_from(tool, loaded)).unwrap_or_default();
        Tool {
            n,
            state,
            printing: is_printing && state == Place::Head,
            about: tool.map(|tool| describe(tool)).unwrap_or_default(),
            outside: if tool.is_some() && from.is_empty() { outside.remove(&n) } else { None },
            from,
        }
    };
    (1..=i64::from(count)).map(show).collect()
}

pub fn describe(tool: &Object) -> About {
    let code = text(tool.get("type")).to_uppercase();
    let kind = match code.chars().next() {
        None => "",
        Some('H') => "print",
        Some('C') => "cut",
        Some(_) => "other",
    };
    let is_nozzle = kind == "print";
    About {
        kind,
        size: size(tool.get("diameter")).filter(|_| is_nozzle || kind.is_empty()).unwrap_or_default(),
        made: if is_nozzle { made_of(&code) } else { "" },
        flow: if is_nozzle && matches!(code.get(1..2), Some("H" | "U")) { "high" } else { "" },
        thick: is_nozzle && code.get(1..2) == Some("T"),
        temp: temperature(tool),
        hours: number(tool.get("p_t")).filter(|seconds| *seconds >= 0.0).map(|seconds| round_to(seconds / 3600.0, 1)),
    }
}

pub fn fed_from(tool: &Object, loaded: &BTreeSet<String>) -> Option<String> {
    let (unit, tray) = unpack(whole(tool.get("snow")).filter(|held| *held >= 0)?);
    let slot = format!("{unit}-{tray}");
    (unit < FED_FROM_OUTSIDE && loaded.contains(&slot)).then_some(slot)
}

pub fn tool_of_outside(item: &Object) -> i64 {
    FIRST_OUTSIDE + 1 - whole(item.get("id")).unwrap_or(0)
}
