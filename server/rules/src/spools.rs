//! Every spool, and which one is in which AMS slot. They're in data/library.json, with the parts and orders.

pub mod cloud;
pub mod edit;
pub mod look;
pub mod sync;

use crate::ids::{PrinterId, SpoolId};
use crate::json::Object;
use crate::loose::text;
use crate::parts::{Kept, Part};
use crate::record::{By, Field, Mark, Maybe};
use crate::spools::cloud::Said;
use crate::time::Moment;
use crate::values::trim;
use crate::view::printer::Filament;
use serde::Serialize;
use serde_json::{Value, json};

/// What Bambu's own spools have as their brand.
pub const BAMBU: &str = "Bambu Lab";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SpoolState {
    Ordered,
    Sealed,
    Open,
    Finished,
}

impl SpoolState {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "ordered" => Self::Ordered,
            "sealed" => Self::Sealed,
            "open" => Self::Open,
            "finished" => Self::Finished,
            _ => return None,
        })
    }

    pub fn is_unopened(self) -> bool {
        matches!(self, Self::Ordered | Self::Sealed)
    }
}

impl Field for SpoolState {
    const KIND: &'static str = "ordered, sealed, open or finished";

    fn read(value: &Value) -> Option<Self> {
        Self::named(value.as_str()?)
    }

    fn write(&self) -> Value {
        json!(self)
    }
}

crate::record! {
    /// The last weight that each of them said, in grams.
    pub struct Seen {
        pub printer: Option<f64> = "printer" or None,
        pub cloud: Option<f64> = "cloud" or None,
        /// What the printer would say if its estimate hadn't gone up. Only while that's doubted.
        pub expected: Maybe<f64> = "expected" or Maybe(None),
    }
}

crate::record! {
    pub struct Spool {
        pub id: SpoolId = "id" or SpoolId::default(),
        pub brand: String = "brand" or String::new(),
        pub line: String = "line" or String::new(),
        pub kind: String = "type" or String::new(),
        pub color: String = "color" or String::new(),
        pub hex: Vec<String> = "hex" or Vec::new(),
        pub clear: bool = "clear" or false,
        /// Grams on a full one.
        pub total: f64 = "total" or 1000.0,
        pub left: f64 = "left" or 1000.0,
        /// What the spool itself weighs.
        pub tare: Option<f64> = "tare" or None,
        pub state: SpoolState = "state" or SpoolState::Open,
        pub place: String = "place" or String::new(),
        pub price: Option<f64> = "price" or None,
        pub link: String = "link" or String::new(),
        pub opened: String = "opened" or String::new(),
        pub dried: String = "dried" or String::new(),
        pub note: String = "note" or String::new(),
        /// The number of its tag, or "".
        pub rfid: String = "rfid" or String::new(),
        /// What it goes by in the Bambu account.
        pub cloud_id: Value = "cloud_id" or Value::Null,
        /// Whether it's in the account now.
        pub in_bambu: bool = "in_bambu" or false,
        /// The date its weight was last entered by hand. After that only what's used is taken off.
        pub weighed: String = "weighed" or String::new(),
        pub seen: Seen = "seen" or Seen::default(),
        pub added: String = "added" or String::new(),
        /// The date it was finished.
        pub finished: String = "finished" or String::new(),
        /// The date it was seen to run out, until the owner says what became of it.
        pub empty: String = "empty" or String::new(),
        /// It was seen in no slot after being finished.
        pub gone: Mark = "gone" or Mark(false),
        /// The printer that last had it.
        pub seen_in: PrinterId = "seen_in" or PrinterId::first(),
        /// The slot that Bambu's app says it's in.
        pub mount: String = "mount" or String::new(),
        pub bambu: Maybe<Said> = "bambu" or Maybe(None),
        /// It was bought without a spool of its own. Only an unopened one still matters.
        pub refill: bool = "refill" or false,
    }
}

impl Spool {
    /// Notes whether it was bought without a spool of its own, also if it wasn't. An order says which.
    pub(crate) fn came_as_refill(&mut self, is_so: bool) {
        self.refill = is_so;
        self.source.insert("refill".to_owned(), is_so.into());
    }

    /// An open one with nothing said about it yet. It has every field, in the order that files have them.
    pub fn new(moment: &mut Moment) -> Self {
        let fields = json!({
            "id": moment.new_id(8), "brand": "", "line": "", "type": "", "color": "", "hex": [], "clear": false,
            "total": 1000, "left": 1000, "tare": null, "state": "open", "place": "", "price": null, "link": "",
            "opened": "", "dried": "", "note": "", "rfid": "", "cloud_id": null, "in_bambu": false, "weighed": "",
            "seen": {}, "added": moment.today(), "finished": "", "empty": "",
        });
        <Self as Field>::read(&fields).expect("it's an object")
    }

    pub fn open(&mut self, today: &str) {
        self.state = SpoolState::Open;
        if self.opened.is_empty() {
            self.opened = today.to_owned();
        }
        self.unfinish();
    }

    pub fn unfinish(&mut self) {
        (self.finished, self.empty, self.gone) = (String::new(), String::new(), Mark(false));
    }

    pub fn finish(&mut self, today: &str) {
        self.unfinish();
        (self.state, self.finished) = (SpoolState::Finished, today.to_owned());
    }

    /// Spools of the same filament share this, as the page counts them.
    pub fn filament(&self) -> String {
        let color = trim(&self.color);
        let color = if color.is_empty() { self.hex.join(",") } else { color.to_owned() };
        format!("{}|{}|{color}", trim(&self.brand), trim(&self.line)).to_lowercase()
    }

    /// Whether it's this filament of Bambu's.
    pub fn is_bambus(&self, line: &str, color: &str, hexes: &[String]) -> bool {
        let is_same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        is_same(&self.line, line)
            && (self.brand == BAMBU || self.brand.is_empty())
            && ((!color.is_empty() && is_same(&self.color, color)) || (!hexes.is_empty() && self.hex == hexes))
    }
}

crate::record! {
    pub struct Library {
        /// Grams below which a spool counts as running low.
        pub low: f64 = "low" or 200.0,
        /// {slot: spool} for spools without a tag. A slot goes by `slot_key`.
        pub slots: Object = "slots" or Object::new(),
        pub spools: Vec<Spool> = "spools" or Vec::new(),
        /// What was set on the printer for each of those slots.
        pub slot_tray: Object = "slot_tray" or Object::new(),
        /// {filament: how the owner says it looks}
        pub looks: Object = "looks" or Object::new(),
        /// What was taken off by hand.
        pub used: Vec<Value> = "used" or Vec::new(),
        /// Tags and Bambu's ids of deleted spools, or the next report would bring them straight back.
        pub hidden: Vec<Value> = "hidden" or Vec::new(),
        pub parts: Vec<Part> = "parts" or Vec::new(),
        /// {order number: when it was added, and how much came with it}
        pub orders: Object = "orders" or Object::new(),
        /// The first printer's `Kept`.
        pub connected: Maybe<By<i64>> = "connected" or Maybe(None),
        pub tools_seen: Maybe<By<Value>> = "tools_seen" or Maybe(None),
        pub models_used: Maybe<Vec<String>> = "models_used" or Maybe(None),
        /// The other printers'.
        pub by_printer: By<Kept> = "by_printer" or By::default(),
    }
}

/// What a printer's slot goes by in `slots`, `slot_tray` and `mount`. Every printer has a 0-0.
pub fn slot_key(printer: &PrinterId, slot: &str) -> String {
    if printer.is_first() { slot.to_owned() } else { format!("{printer}/{slot}") }
}

/// What's set for a slot on the printer. When this changes, a different spool was put in.
pub fn tray_key(tray: Option<&Filament>) -> String {
    tray.map_or_else(|| "|".to_owned(), |tray| format!("{}|{}", tray.line, tray.hex.join(",")))
}

/// A tag's number. A printer sends all zeros for a spool without one.
pub fn clean_tag(value: Option<&Value>) -> String {
    let tag = text(value).to_uppercase();
    if tag.trim_matches('0').is_empty() { String::new() } else { tag }
}

impl Library {
    /// A new one, for when there's no file yet.
    pub fn new() -> Self {
        <Self as Field>::read(&json!({"version": 2, "low": 200, "slots": {}, "spools": []})).expect("it's an object")
    }

    /// From now on the file has this, even while it's empty. What comes first stays first.
    pub(crate) fn has_now(&mut self, field: &str, empty: Value) {
        self.source.entry(field).or_insert(empty);
    }

    pub fn find(&self, id: &str) -> Option<&Spool> {
        self.spools.iter().find(|spool| spool.id.as_str() == id)
    }

    /// The one with a tag, which no spool without a tag is.
    pub fn with_tag(&self, tag: &str) -> Option<&Spool> {
        self.spools.iter().find(|spool| !tag.is_empty() && spool.rfid == tag)
    }

    fn is_hidden(&self, tag: &str) -> bool {
        self.hidden.iter().any(|hidden| hidden == tag)
    }

    /// How many spools of one of Bambu's filaments are here, and how many are on the way.
    pub fn owned(&self, line: &str, color: &str, hexes: &[String]) -> (usize, usize) {
        let same = self.spools.iter().filter(|spool| spool.is_bambus(line, color, hexes));
        let (coming, here): (Vec<_>, Vec<_>) = same
            .filter(|spool| spool.state != SpoolState::Finished)
            .partition(|spool| spool.state == SpoolState::Ordered);
        (here.len(), coming.len())
    }

    /// The spool in a loaded slot: by its tag, or else what was picked here, or else what Bambu's app says is there.
    pub fn in_slot(&self, slot: &str, filament: &Filament, printer: &PrinterId) -> Option<SpoolId> {
        if !filament.rfid.is_empty() {
            return self.with_tag(&filament.rfid).map(|spool| spool.id.clone());
        }
        let key = slot_key(printer, slot);
        if let Some(picked) = self.slots.get(&key).and_then(Value::as_str).filter(|picked| !picked.is_empty()) {
            return Some(SpoolId::new(picked));
        }
        let start = |kind: &str| kind.split('-').next().unwrap_or_default().chars().take(3).collect::<String>();
        let set: String = filament.kind.chars().take(3).collect();
        let is_mounted = |spool: &&Spool| spool.mount == key && spool.rfid.is_empty() && start(&spool.kind) == set;
        self.spools.iter().find(is_mounted).map(|spool| spool.id.clone())
    }
}
