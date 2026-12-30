//! Past prints, as the Bambu account lists them.

use crate::care::History;
use crate::catalog::hex_colors;
use crate::json::Object;
use crate::loose::{id, objects};
use crate::pattern::Look;
use crate::record::Field;
use crate::time::{DAY, Time};
use crate::values::{cut, is_something, number, round_to};
use jiff::tz::TimeZone;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const MOST_PAGES: usize = 60;
const LONGEST: f64 = 30.0 * DAY;
const HEAVIEST: f64 = 20_000.0; // grams

crate::record! {
    /// What a print needed of one filament.
    pub struct Piece {
        pub grams: f64 = "grams" or 0.0,
        pub kind: String = "type" or String::new(),
        pub hex: Vec<String> = "hex" or Vec::new(),
        pub filament: String = "filament" or String::new(),
    }
}

crate::record! {
    /// A print that ended.
    pub struct Past {
        pub name: String = "name" or String::new(),
        pub start: Time = "start" or Time(0.0),
        pub end: Time = "end" or Time(0.0),
        /// Whether it finished.
        pub ok: bool = "ok" or false,
        pub grams: f64 = "grams" or 0.0,
        pub mm: f64 = "mm" or 0.0,
        /// The printer's.
        pub serial: String = "serial" or String::new(),
        pub split: Vec<Piece> = "split" or Vec::new(),
    }
}

crate::patterns! {
    TASK = "^[0-9]{1,20}$";
}

/// The value as a number, or 0 if it's missing or can't be right.
pub fn within(value: Option<&Value>, limit: f64) -> f64 {
    number(value).filter(|value| 0.0 < *value && *value < limit).unwrap_or(0.0)
}

/// A time as the account writes it, or 0.
pub fn timestamp(value: Option<&Value>, zone: &TimeZone) -> Time {
    let text = value.and_then(Value::as_str).unwrap_or_default().replace('Z', "+00:00");
    let known = text.parse::<jiff::Timestamp>().ok().or_else(|| {
        let local: jiff::civil::DateTime = text.parse().ok()?;
        Some(local.to_zoned_datetime(zone.clone()).ok()?.timestamp())
    });
    Time(known.map_or(0.0, |known| known.as_microsecond() as f64 / 1e6))
}

/// The prints in one of the account's replies, each with its number.
pub fn tasks_in(reply: &Value) -> Vec<(String, &Object)> {
    let list = ["hits", "tasks"].into_iter().map(|name| &reply[name]).find(|list| is_something(Some(list)));
    let with_number = objects(list).filter_map(|task| Some((id(task.get("id")?), task)));
    with_number.filter(|(number, _)| TASK.is_in(number)).collect()
}

/// Reads the past prints that are new. They come newest first, a page at a time, so it's done at the first page with
/// nothing new.
#[derive(Debug, Default)]
pub struct NewPrints {
    pub found: History,
    seen: BTreeSet<String>,
    /// The last one of the page before.
    after: String,
    pages: usize,
}

impl NewPrints {
    /// What to ask Bambu for next.
    pub fn path(&self) -> String {
        let after = if self.after.is_empty() { String::new() } else { format!("&after={}", self.after) };
        format!("/v1/user-service/my/tasks?limit=50{after}")
    }

    /// Takes in a page. Returns whether to ask for another.
    pub fn take(&mut self, reply: &Value, known: &History, zone: &TimeZone) -> bool {
        let tasks = tasks_in(reply);
        let mut has_new = false;
        for (number, task) in tasks.iter().filter(|(number, _)| !self.seen.contains(number)) {
            if let Some(past) = parse_task(task, zone).filter(|past| known.get(number) != Some(past)) {
                self.found.set(number, past);
                has_new = true;
            }
        }
        self.pages += 1;
        let last = tasks.last().map(|(number, _)| number.clone()).unwrap_or_default();
        let goes_on = has_new && last != self.after && self.pages < MOST_PAGES;
        self.seen.extend(tasks.into_iter().map(|(number, _)| number));
        self.after = last;
        goes_on
    }
}

/// What's kept of a print from the account, or None if it hasn't ended or makes no sense.
pub fn parse_task(task: &Object, zone: &TimeZone) -> Option<Past> {
    let status = task.get("status").map(id).unwrap_or_default();
    let is_finished = ["2", "finished", "success"].contains(&&*status);
    if !is_finished && !["3", "failed"].contains(&&*status) {
        return None;
    }
    let start = timestamp(task.get("startTime"), zone);
    if start == Time(0.0) {
        return None;
    }
    let planned = within(task.get("costTime"), LONGEST);
    let mut seconds = timestamp(task.get("endTime"), zone).since(start);
    if seconds < 60.0 {
        seconds = if is_finished { planned } else { 0.0 }; // no real end time, so it took about as long as planned
    }
    if seconds <= 0.0 || seconds > LONGEST {
        return None;
    }
    // The weight is what the whole print was sliced to need, so one that stopped early used a part of it
    let done = if planned > 0.0 && !is_finished { (seconds / planned).min(1.0) } else { 1.0 };
    let name = ["title", "designTitle"].into_iter().map(|name| cut(task.get(name), 120)).find(|name| !name.is_empty());
    let mut split = split_of(task);
    for piece in &mut split {
        piece.grams = round_to(piece.grams * done, 2);
    }
    <Past as Field>::read(&json!({
        "name": name.unwrap_or_default(), "start": start.0, "end": start.0 + seconds, "ok": is_finished,
        "grams": round_to(within(task.get("weight"), HEAVIEST) * done, 2),
        "mm": within(task.get("length"), 1e7) * 10.0,
        "serial": task.get("deviceId").filter(|serial| is_something(Some(serial))).map(id).unwrap_or_default(),
        "split": split.write(),
    }))
}

/// What a print needs of each filament. The field isn't documented, so it only counts if it adds up to the whole.
pub fn split_of(task: &Object) -> Vec<Piece> {
    let first = |part: &Object, names: [&str; 2], most| {
        names.into_iter().map(|name| cut(part.get(name), most)).find(|text| !text.is_empty()).unwrap_or_default()
    };
    let read = |part: &Object| {
        let grams = Some(within(part.get("weight"), HEAVIEST)).filter(|grams| *grams > 0.0)?;
        let color: Value = first(part, ["targetColor", "sourceColor"], usize::MAX).into();
        <Piece as Field>::read(&json!({
            "grams": grams, "type": first(part, ["targetFilamentType", "filamentType"], 30),
            "hex": hex_colors([&color]), "filament": cut(part.get("filamentId"), 20),
        }))
    };
    let split: Vec<Piece> = objects(task.get("amsDetailMapping")).filter_map(read).collect();
    let total = within(task.get("weight"), HEAVIEST);
    let is_whole = (split.iter().map(|piece| piece.grams).sum::<f64>() - total).abs() <= (total * 0.05).max(1.0);
    if is_whole { split } else { Vec::new() }
}
