//! What /api/state sends a guest. These are types of their own, made from the owner's, so that something new is missing
//! here until somebody decides that guests may see it.
//!
//! They don't get order numbers, notes, prices, addresses, the names of private prints, or what version this is.

use crate::account::Cloud;
use crate::care::jobs::{self, ShownJob};
use crate::care::totals::Longest;
use crate::ids::PrinterId;
use crate::json::Object;
use crate::printers::following::{Said, Shown, Status};
use crate::prints::Ending;
use crate::tools::Tool;
use crate::view::printer::{Job, Nozzle, Unit};
use crate::view::state::{Desk, SpoolShown, State};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// What a guest gets of a spool as it is. The note, the price and the link are always blank.
const OF_A_SPOOL: [&str; 20] = [
    "id", "brand", "line", "type", "color", "hex", "clear", "total", "left", "tare", "state", "place", "opened",
    "dried", "in_bambu", "weighed", "added", "finished", "empty", "refill",
];

/// The same of a part.
const OF_A_PART: [&str; 24] = [
    "id",
    "kind",
    "name",
    "detail",
    "size",
    "material",
    "surface",
    "finish",
    "qty",
    "low",
    "state",
    "on",
    "place",
    "added",
    "on_at",
    "position",
    "for_thick",
    "fits",
    "bed",
    "for_models",
    "in_use",
    "hours",
    "was_on",
    "was_with",
];

#[derive(Debug, Serialize)]
pub struct GuestState {
    rev: u64,
    low: f64,
    settings: GuestSettings,
    spools: Vec<GuestSpool>,
    parts: Vec<GuestPart>,
    printers: Vec<GuestDesk>,
    cloud: Cloud,
    site: String,
    local_https: bool,
    guest: bool,
}

#[derive(Debug, Serialize)]
struct GuestSettings {
    cost: bool,
    kg_price: Option<f64>,
    edge_g: Value,
    hide_usage: Value,
}

#[derive(Debug, Serialize)]
struct GuestSpool {
    #[serde(flatten)]
    fields: Object,
    note: &'static str,
    price: Option<f64>,
    link: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<Value>,
    loaded: String,
    loaded_in: String,
    tagged: bool,
    in_print: bool,
}

#[derive(Debug, Serialize)]
struct GuestPart {
    #[serde(flatten)]
    fields: Object,
    note: &'static str,
    price: Option<f64>,
    link: &'static str,
}

#[derive(Debug, Serialize)]
struct GuestDesk {
    id: PrinterId,
    name: String,
    model: &'static str,
    printer: GuestPrinter,
    last: Option<Ending>,
    care: GuestCare,
}

#[derive(Debug, Serialize)]
struct GuestCare {
    hours: f64,
    reading: Option<GuestReading>,
    month: f64,
    daily: f64,
    prints: usize,
    good: usize,
    kg: f64,
    meters: i64,
    longest: Option<Longest>,
    since: Option<f64>,
    account: bool,
    tasks: Vec<ShownJob>,
    codes: Vec<String>,
}

/// That the hours were read from the printer's screen, and when.
#[derive(Debug, Serialize)]
struct GuestReading {
    at: f64,
}

#[derive(Debug, Serialize)]
struct GuestPrinter {
    status: Status,
    #[serde(flatten)]
    said: Option<GuestSaid>,
}

#[derive(Debug, Serialize)]
struct GuestSaid {
    error: &'static str,
    last: f64,
    units: Vec<Unit>,
    job: Option<Job>,
    nozzles: Vec<Nozzle>,
    live: BTreeMap<&'static str, i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<Tool>>,
}

impl GuestState {
    /// `may_name` says whether guests may know the name of a print.
    pub fn new(state: State, may_name: impl Fn(&str) -> bool) -> Self {
        let setting = |name: &str| state.settings.get(name).cloned().unwrap_or_default();
        Self {
            rev: state.rev,
            low: state.low,
            settings: GuestSettings {
                cost: false,
                kg_price: None,
                edge_g: setting("edge_g"),
                hide_usage: setting("hide_usage"),
            },
            spools: state.spools.into_iter().map(GuestSpool::from).collect(),
            parts: state.parts.into_iter().map(GuestPart::from).collect(),
            printers: state.printers.into_iter().map(|desk| GuestDesk::new(desk, &may_name)).collect(),
            cloud: Cloud::default(),
            site: state.site,
            local_https: state.local_https,
            guest: true,
        }
    }
}

impl From<SpoolShown> for GuestSpool {
    fn from(spool: SpoolShown) -> Self {
        let mut fields = spool.fields;
        fields.retain(|field, _| OF_A_SPOOL.contains(&field.as_str()));
        Self {
            fields,
            note: "",
            price: None,
            link: "",
            look: spool.look,
            loaded: spool.loaded,
            loaded_in: spool.loaded_in,
            tagged: spool.tagged,
            in_print: spool.in_print,
        }
    }
}

impl From<Object> for GuestPart {
    fn from(mut fields: Object) -> Self {
        fields.retain(|field, _| OF_A_PART.contains(&field.as_str()));
        Self { fields, note: "", price: None, link: "" }
    }
}

impl From<jobs::Shown> for GuestCare {
    fn from(care: jobs::Shown) -> Self {
        let jobs::Shown { totals, account, tasks, codes } = care;
        Self {
            hours: totals.hours,
            reading: totals.reading.map(|reading| GuestReading { at: reading.at }),
            month: totals.month,
            daily: totals.daily,
            prints: totals.prints,
            good: totals.good,
            kg: totals.kg,
            meters: totals.meters,
            longest: totals.longest.map(|longest| Longest { name: String::new(), ..longest }),
            since: totals.since,
            account,
            tasks,
            codes,
        }
    }
}

impl GuestDesk {
    fn new(desk: Desk, may_name: impl Fn(&str) -> bool) -> Self {
        let Shown { status, said } = desk.printer;
        let said = said.map(|Said { problem, last_report, view }| GuestSaid {
            // The owner's has the printer's address in it
            error: if problem.is_empty() { "" } else { "It may be off." },
            last: last_report,
            units: view.units,
            job: view.job.map(|job| {
                let name = if may_name(&job.name) { job.name } else { String::new() };
                Job { name, ..job }
            }),
            nozzles: view.nozzles,
            live: view.live,
            tools: view.tools,
        });
        let (id, name, model) = (desk.id, desk.name, desk.model);
        Self { id, name, model, printer: GuestPrinter { status, said }, last: desk.last, care: desk.care.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_new_field_of_a_spool_isnt_shown() {
        let fields =
            json!({"id": "a", "line": "PLA Basic", "note": "from Kim", "price": 20, "link": "https://x", "new": 1});
        let fields = fields.as_object().cloned().unwrap();
        let shown = SpoolShown {
            fields,
            look: None,
            loaded: String::new(),
            loaded_in: String::new(),
            tagged: false,
            in_print: false,
        };
        let expected = json!({"id": "a", "line": "PLA Basic", "note": "", "price": null, "link": "", "loaded": "",
            "loaded_in": "", "tagged": false, "in_print": false});
        assert_eq!(json!(GuestSpool::from(shown)), expected);
    }
}
