//! Everything that isn't filament: printers, AMS units, plates, hotends, tools and spares. They're in
//! data/library.json, with the spools.

pub mod ams;
pub mod edit;
pub mod in_use;
pub mod swap;
pub mod tools;

use crate::ids::{PartId, PrinterId};
use crate::json::Object;
use crate::models::{Model, SPECIFIC_SPARES, Stock};
use crate::pattern::{Look, group};
use crate::record::{By, Field, Maybe, Note};
use crate::spools::Library;
use crate::time::Moment;
use in_use::AmsNamed;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

macro_rules! words {
    ($($(#[$about:meta])* $name:ident: $kind:literal { $($word:ident = $written:literal,)* })*) => {$(
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        pub enum $name { $(#[serde(rename = $written)] $word,)* }

        impl $name {
            pub fn name(self) -> &'static str {
                match self { $(Self::$word => $written,)* }
            }

            pub fn named(name: &str) -> Option<Self> {
                match name { $($written => Some(Self::$word),)* _ => None }
            }
        }

        impl Field for $name {
            const KIND: &'static str = $kind;

            fn read(value: &Value) -> Option<Self> {
                Self::named(value.as_str()?)
            }

            fn write(&self) -> Value {
                self.name().into()
            }
        }
    )*};
}

words! {
    Kind: "a kind of accessory" {
        Gear = "gear",
        Plate = "plate",
        Nozzle = "nozzle",
        Tool = "tool",
        Care = "care",
        Other = "other",
    }
    /// In the order they're looked for.
    PartState: "here, ordered or wishlist" {
        Here = "here",
        Ordered = "ordered",
        Wishlist = "wishlist",
    }
}

crate::record! {
    pub struct Part {
        pub id: PartId = "id" or PartId::default(),
        pub kind: Kind = "kind" or Kind::Other,
        pub name: String = "name" or String::new(),
        pub detail: String = "detail" or String::new(),
        /// A nozzle's, such as 0.4.
        pub size: String = "size" or String::new(),
        pub material: String = "material" or String::new(),
        /// A plate's.
        pub surface: String = "surface" or String::new(),
        pub finish: String = "finish" or String::new(),
        pub qty: i64 = "qty" or 1,
        /// Below how many it counts as running low.
        pub low: Option<i64> = "low" or None,
        pub state: PartState = "state" or PartState::Here,
        /// Whether any printer uses it.
        pub on: bool = "on" or false,
        pub place: String = "place" or String::new(),
        pub link: String = "link" or String::new(),
        pub price: Option<f64> = "price" or None,
        pub note: String = "note" or String::new(),
        pub added: String = "added" or String::new(),
        /// The model it's for. Of a hotend, the one that its group goes by.
        pub fits: Note = "fits" or Note::default(),
        /// The size of a plate, unless that's 256 mm.
        pub bed: Note = "bed" or Note::default(),
        /// When a hotend was put on.
        pub on_at: Maybe<f64> = "on_at" or Maybe(None),
        /// Where a tool is in the rack.
        pub position: Maybe<i64> = "position" or Maybe(None),
        /// Whether a tool is for 2.85 mm filament.
        pub for_thick: Maybe<bool> = "for_thick" or Maybe(None),
        /// The models that the owner says it's for.
        pub for_models: Maybe<Vec<String>> = "for_models" or Maybe(None),
        /// {printer: how many}, where that isn't what `on` means anyway.
        pub in_use: Maybe<By<i64>> = "in_use" or Maybe(None),
        /// A tool's serial number. It's never shown.
        pub sn: Note = "sn" or Note::default(),
        pub hours: Maybe<f64> = "hours" or Maybe(None),
        /// The model it was on before the owner changed to another.
        pub was_on: Note = "was_on" or Note::default(),
        /// {printer: how many it used}, of printers that were removed.
        pub was_with: Maybe<By<i64>> = "was_with" or Maybe(None),
    }
}

crate::record! {
    /// What's kept for each printer.
    pub struct Kept {
        /// {AMS: how many} it reported last.
        pub connected: Maybe<By<i64>> = "connected" or Maybe(None),
        /// {position: what was there}, to tell what changed.
        pub tools_seen: Maybe<By<Value>> = "tools_seen" or Maybe(None),
        /// The models it has been. A new one gets the parts it comes with.
        pub models_used: Maybe<Vec<String>> = "models_used" or Maybe(None),
    }
}

/// The same, where it is.
pub struct KeptMut<'a> {
    pub connected: &'a mut Maybe<By<i64>>,
    pub tools_seen: &'a mut Maybe<By<Value>>,
    pub models_used: &'a mut Maybe<Vec<String>>,
}

/// {printer: {position: the hours it said last}}
pub type ToolHours = BTreeMap<PrinterId, BTreeMap<i64, Option<f64>>>;

/// The parts, with what's needed to change them.
pub struct Equipment<'a> {
    pub library: &'a mut Library,
    pub tool_hours: &'a mut ToolHours,
    /// Of every printer that's listed.
    pub models: &'a BTreeMap<PrinterId, Model>,
}

crate::patterns! {
    SIZE = r"(?<![\d.])([01]\.\d{1,2})(?!\d)";
    SIZE_FIRST = r"(?i)^\s*[01]\.\d{1,2}\s*mm\s+";
    EFFECT = "holo|starry|rainbow|effect";
    NOT_PLAIN = "[^a-z0-9.]+";
}

/// The word to look for in a name, and the material it means.
pub const MATERIALS: [(&str, &str); 6] = [
    ("harden", "Hardened steel"),
    ("stainless", "Stainless steel"),
    ("brass", "Brass"),
    ("tungsten", "Tungsten carbide"),
    ("diamond", "Diamond"),
    ("ruby", "Ruby"),
];

/// Which printer something is by its name, or None if it isn't one that's supported.
pub fn printer_model(name: &str) -> Option<Model> {
    let name = name.to_lowercase();
    // Whole names only: "A1" isn't found in "A1 mini"
    let mut models = Model::ALL;
    models.sort_by_key(|model| std::cmp::Reverse(model.name().len()));
    models.into_iter().find(|model| {
        let words = model.name().to_lowercase().replace(' ', r"\s*");
        let pattern = format!(r"(?<![a-z0-9]){words}(?![a-z0-9]|\s*mini)");
        crate::pattern::Regex::new(&pattern).is_ok_and(|pattern| pattern.is_in(&name))
    })
}

/// The first letter as a capital, and the others small.
pub fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters.as_str().to_lowercase().chars()).collect())
}

impl Kind {
    /// Whether something with this name says which printer it's for.
    pub(crate) fn differs_by_printer(self, name: &str) -> bool {
        match self {
            Self::Nozzle | Self::Tool => true,
            Self::Care => SPECIFIC_SPARES.contains(&name),
            Self::Gear | Self::Plate | Self::Other => false,
        }
    }
}

impl Part {
    pub fn new(kind: Kind, name: &str, moment: &mut Moment) -> Self {
        let fields = json!({
            "id": moment.new_id(8), "kind": kind.name(), "name": name, "detail": "", "size": "", "material": "",
            "surface": "", "finish": "", "qty": 1, "low": null, "state": "here", "on": false, "place": "", "link": "",
            "price": null, "note": "", "added": moment.today(),
        });
        <Self as Field>::read(&fields).expect("it's an object")
    }

    /// The model a hotend fits. One saved before there were models fits the first.
    pub fn fits_of(&self) -> &str {
        if self.fits.is_empty() { Model::FIRST.name() } else { &self.fits }
    }

    /// Whether it says which printer it's for: hotends, tools, and spares that aren't the same on every one.
    pub(crate) fn differs_by_printer(&self) -> bool {
        self.kind.differs_by_printer(&self.name)
    }

    /// The size of bed a plate is for. One saved before there were sizes is 256 mm.
    pub fn bed_of(&self) -> &str {
        if self.bed.is_empty() { "256" } else { &self.bed }
    }

    /// Whether it's for a model, by what the owner said or else what's recorded. True if neither says.
    pub fn fits_model(&self, model: Option<Model>) -> bool {
        if let Some(chosen) = self.for_models.0.as_ref().filter(|chosen| !chosen.is_empty()) {
            return model.is_some_and(|model| chosen.iter().any(|name| name == model.name()));
        }
        let Some(model) = model else { return true };
        match self.kind {
            Kind::Nozzle => self.fits_of() == model.about().hotends.name(),
            Kind::Plate => self.bed_of() == model.about().bed.to_string(),
            Kind::Gear | Kind::Tool | Kind::Care | Kind::Other => self.fits.is_empty() || *self.fits == *model.name(),
        }
    }

    /// Records what it's for: a hotend's group, a spare's printer and a plate's size.
    pub fn stamp(&mut self, model: Option<Model>) {
        let Some(model) = model.filter(|model| self.kind != Kind::Tool || model.tools() > 0) else { return };
        if self.differs_by_printer() {
            self.fits = if self.kind == Kind::Nozzle { model.about().hotends.name() } else { model.name() }.into();
        } else if self.kind == Kind::Plate && model.about().bed != 256 {
            self.bed = Note(model.about().bed.to_string());
        }
    }

    /// Two parts with the same identity are the same product. The models the owner said it's for count too, unless
    /// `by_owner` is off: what an order adds hasn't been given any.
    fn identity(&self, by_owner: bool) -> Vec<String> {
        if self.kind == Kind::Tool {
            // The printer says what it's made of, and an order may not
            let is_thick = self.for_thick.0 == Some(true);
            return ["tool", &self.name.to_lowercase(), &self.size, &self.fits, if is_thick { "thick" } else { "" }]
                .map(str::to_owned)
                .into();
        }
        let known =
            [self.kind.name(), &self.name, &self.detail, &self.size, &self.material, &self.surface, &self.finish];
        let mut known: Vec<String> =
            known.into_iter().map(|field| NOT_PLAIN.replace_in(&field.to_lowercase(), " ").trim().to_owned()).collect();
        known.push(if self.kind == Kind::Nozzle { self.fits_of().to_owned() } else { String::new() });
        known.push(if self.kind == Kind::Plate { self.bed_of().to_owned() } else { String::new() });
        known.extend(self.for_models.0.iter().flatten().filter(|_| by_owner).cloned());
        known
    }

    /// Whether this, from an order, is what was wished for. An order can describe it in more words.
    pub fn grants(&self, wish: &Part) -> bool {
        if wish.state != PartState::Wishlist {
            return false;
        }
        if self.kind == Kind::Tool {
            return self.identity(true) == wish.identity(true);
        }
        let is_same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        if self.kind != wish.kind
            || !is_same(&self.name, &wish.name)
            || !is_same(&self.size, &wish.size)
            || !is_same(&self.material, &wish.material)
            || (self.kind == Kind::Plate && self.bed_of() != wish.bed_of())
        {
            return false;
        }
        // The name of a holographic plate doesn't say which pattern it has
        let words = format!("{} {} {}", self.name, self.detail, self.finish).to_lowercase();
        wish.surface != "holographic" || words.contains(&wish.finish.to_lowercase())
    }

    /// Works out a nozzle's size and material, or a plate's surface, from the name on an order.
    pub fn fill_in(&mut self) {
        let words = format!("{} {}", self.name, self.detail);
        match self.kind {
            Kind::Nozzle => self.fill_in_nozzle(&words),
            Kind::Tool => {
                self.fill_in_nozzle(&words);
                self.for_thick = Maybe(Some(self.for_thick.0 == Some(true) || words.contains("2.85")));
            }
            Kind::Plate if self.surface.is_empty() => self.fill_in_plate(&words.to_lowercase()),
            Kind::Plate | Kind::Gear | Kind::Care | Kind::Other => {}
        }
    }

    fn fill_in_nozzle(&mut self, words: &str) {
        if self.size.is_empty() {
            self.size = SIZE.first_in(words).map(|found| group(&found, 1).to_owned()).unwrap_or_default();
        }
        let bare = SIZE_FIRST.replace_in(&self.name, "");
        let mut letters = bare.chars();
        if let Some(first) = letters.next() {
            self.name = first.to_uppercase().chain(letters).collect();
        }
        if self.material.is_empty() {
            let words = words.to_lowercase();
            let named = MATERIALS.into_iter().find(|(word, _)| words.contains(word));
            self.material = named.map_or("", |(_, material)| material).to_owned();
        }
        if !self.material.is_empty() && self.detail.to_lowercase() == self.material.to_lowercase() {
            self.detail = String::new();
        }
    }

    fn fill_in_plate(&mut self, words: &str) {
        if EFFECT.is_in(words) {
            self.surface = "holographic".to_owned();
        } else if words.contains("textur") {
            self.surface = "textured".to_owned();
            if words.contains("dual") && self.finish.is_empty() {
                self.finish = "Dual-texture".to_owned();
            }
        } else if words.contains("smooth") {
            self.surface = "smooth".to_owned();
        }
    }

    /// What a printer comes with on it, to go on it.
    fn stock_of(model: Model, moment: &mut Moment) -> Vec<Self> {
        let mut plate = Self::new(Kind::Plate, "Textured PEI plate", moment);
        plate.note = format!("Came with the {}.", model.name());
        let mut hotend = |kind, name, made: &str| {
            let mut hotend = Self::new(kind, name, moment);
            (hotend.size, hotend.material) = ("0.4".to_owned(), made.to_owned());
            hotend.note = plate.note.clone();
            hotend
        };
        let mut fitted = match model.about().stock {
            Stock::Hotends { made, count } => {
                let mut hotend = hotend(Kind::Nozzle, "Hotend", made);
                hotend.qty = count.into();
                vec![hotend]
            }
            Stock::Tools { count, for_thick } => (1..=count)
                .map(|position| {
                    let mut tool = hotend(Kind::Tool, tools::PRINT_TOOL, "Hardened steel");
                    tool.position = Maybe(Some(position.into()));
                    tool.for_thick = Maybe(Some(position == for_thick));
                    tool
                })
                .collect(),
        };
        fitted.insert(0, plate);
        for part in &mut fitted {
            part.stamp(Some(model));
            part.fill_in();
        }
        fitted
    }
}

/// How many of a product are here and on the way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Owned {
    pub have: i64,
    pub coming: i64,
}

impl Library {
    /// How many there are of the same product. What the owner said it's for makes no difference.
    pub fn owned_parts(&self, wanted: &Part) -> Owned {
        let mut wanted = wanted.clone();
        wanted.fill_in();
        let wanted = wanted.identity(false);
        let same: Vec<&Part> = self.parts.iter().filter(|part| part.identity(false) == wanted).collect();
        let count = |state| same.iter().filter(|part| part.state == state).map(|part| part.qty).sum();
        Owned { have: count(PartState::Here), coming: count(PartState::Ordered) }
    }
}

impl Equipment<'_> {
    pub fn model_of(&self, printer: &PrinterId) -> Option<Model> {
        self.models.get(printer).copied()
    }

    /// The first printer's is at the top of the file.
    fn kept(&mut self, printer: &PrinterId) -> KeptMut<'_> {
        let library = &mut *self.library;
        if printer.is_first() {
            return KeptMut {
                connected: &mut library.connected,
                tools_seen: &mut library.tools_seen,
                models_used: &mut library.models_used,
            };
        }
        library.has_now("by_printer", json!({}));
        let kept = library.by_printer.of(printer.as_str());
        KeptMut { connected: &mut kept.connected, tools_seen: &mut kept.tools_seen, models_used: &mut kept.models_used }
    }

    fn at(&self, id: &PartId) -> Option<usize> {
        self.library.parts.iter().position(|part| part.id == *id)
    }

    /// Where the part is that a request is about.
    fn asked(&self, body: &Object) -> Result<usize, String> {
        let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
        self.at(&PartId::new(id)).ok_or_else(|| "That accessory no longer exists".to_owned())
    }

    /// Adds a part, together with any the same that's already there. Tools stay apart. Returns where it is.
    pub fn stock(&mut self, mut part: Part, moment: &mut Moment) -> usize {
        self.library.has_now("parts", json!([]));
        let parts = &mut self.library.parts;
        if part.kind == Kind::Tool {
            let count = part.qty.max(1);
            part.qty = 1;
            let first = parts.len();
            for one in 0..count {
                let mut tool = part.clone();
                if one > 0 {
                    tool.id = PartId::new(moment.new_id(8));
                }
                parts.push(tool);
            }
            return first;
        }
        let is_chosen = part.for_models.0.is_some();
        let wanted = part.identity(is_chosen);
        let is_same = |other: &Part| other.state == part.state && other.identity(is_chosen) == wanted;
        let Some(at) = parts.iter().position(is_same) else {
            parts.push(part);
            return parts.len() - 1;
        };
        let same = &mut parts[at];
        let mut together = same.uses();
        for (printer, count) in part.uses().iter() {
            *together.of(printer) += count;
        }
        same.qty += part.qty;
        same.save_uses(together);
        if part.on_at.0.is_some_and(|at| at != 0.0) {
            same.on_at = part.on_at;
        }
        if same.place.is_empty() {
            same.place = part.place;
        }
        if same.link.is_empty() {
            same.link = part.link;
        }
        if part.price.is_some() {
            same.price = part.price;
        }
        if !part.note.is_empty() && !same.note.contains(&part.note) {
            let both = format!("{}\n{}", same.note, part.note);
            same.note = crate::values::trim(&both).chars().take(1000).collect();
        }
        at
    }

    /// Takes what was bought off the wishlist, and keeps what was written down about it. Returns how many.
    pub fn grant_wishes(&mut self, part: &mut Part) -> i64 {
        let mut left = part.qty;
        self.library.parts.retain_mut(|wish| {
            let granted = if part.grants(wish) { left.min(wish.qty) } else { 0 };
            if granted == 0 {
                return true;
            }
            left -= granted;
            wish.qty -= granted;
            if part.place.is_empty() {
                part.place = wish.place.clone();
            }
            if part.link.is_empty() {
                part.link = wish.link.clone();
            }
            if wish.qty != 0 {
                return true;
            }
            let notes: Vec<&str> = [&*part.note, &*wish.note].into_iter().filter(|note| !note.is_empty()).collect();
            part.note = notes.join("\n").chars().take(1000).collect();
            false
        });
        part.qty - left
    }

    /// Whether a printer can use a part at all. If not, the one that has it keeps it.
    fn takes(&self, part: &Part, printer: &PrinterId) -> bool {
        let Some(model) = self.model_of(printer) else { return true };
        match part.kind {
            Kind::Gear => match in_use::ams_named(&part.name) {
                AmsNamed::Is(ams) => model.about().ams.contains(&ams),
                AmsNamed::Unclear | AmsNamed::No => true,
            },
            // With a rack of tools, one is only on as part of a tool
            Kind::Nozzle => model.tools() == 0,
            Kind::Plate => part.bed_of() == model.about().bed.to_string(),
            Kind::Tool => *part.fits == *model.name(),
            Kind::Care | Kind::Other => true,
        }
    }

    /// An AMS the printer can't take is in storage, and a plate of another size off it, however they were added. An AMS
    /// it can take unplugs the other sort.
    fn fit_to_printer(&mut self, at: usize, printer: &PrinterId) {
        let Some(model) = self.model_of(printer) else { return };
        let part = &mut self.library.parts[at];
        if part.used(printer) == 0 {
            return;
        }
        if part.kind == Kind::Plate && part.bed_of() != model.about().bed.to_string() {
            part.take_off(printer);
        }
        let AmsNamed::Is(ams) = part.ams() else { return };
        if model.about().ams.contains(&ams) {
            self.unplug_the_other_sort(ams, printer);
        } else {
            part.take_off(printer);
        }
    }

    /// A printer holds one plate, and a hotend to each nozzle.
    fn take_off_others(&mut self, at: usize, printer: &PrinterId) {
        let part = &self.library.parts[at];
        if part.used(printer) == 0 {
            return;
        }
        if part.kind == Kind::Plate {
            for (other, part) in self.library.parts.iter_mut().enumerate() {
                if other != at && part.kind == Kind::Plate {
                    part.take_off(printer);
                }
            }
        } else if part.kind == Kind::Nozzle {
            self.fit_hotends(self.model_of(printer), printer, Some(at), None);
        }
    }

    /// Takes off hotends there's no nozzle for, the one on longest first, and any of another size than the newest: Bambu
    /// prints with two of one size only. On a change of printer they're set aside for the one they were on.
    fn fit_hotends(&mut self, model: Option<Model>, printer: &PrinterId, keep: Option<usize>, before: Option<Model>) {
        let room = match model {
            // With a rack of tools, a hotend is only on as part of a tool
            Some(model) if model.tools() > 0 => 0,
            Some(model) => model.two_nozzles().len().max(1),
            None => 1,
        };
        let parts = &mut self.library.parts;
        let is_on = |part: &Part| part.kind == Kind::Nozzle && part.used(printer) > 0;
        let mut on: Vec<usize> = (0..parts.len()).filter(|at| is_on(&parts[*at])).collect();
        let since = |at: usize| (Some(at) == keep, parts[at].on_at.0.unwrap_or(0.0));
        on.sort_by(|a, b| since(*b).partial_cmp(&since(*a)).unwrap_or(std::cmp::Ordering::Equal));
        let size = on.iter().map(|at| parts[*at].size.clone()).find(|size| !size.is_empty()).unwrap_or_default();
        let fits = |at: &usize| parts[*at].size.is_empty() || parts[*at].size == size;
        let fitting: Vec<usize> = on.iter().copied().filter(fits).take(room).collect();
        for at in on.into_iter().filter(|at| !fitting.contains(at)) {
            parts[at].take_off(printer);
            if let Some(before) = before.filter(|before| Some(*before) != model) {
                parts[at].was_on = before.name().into();
            }
        }
    }

    /// One kind of hotend fills both of a printer's two nozzles, if there are enough. How many that is changes with how
    /// many there are, so it's worked out before and after each change.
    fn count_hotends(&mut self) {
        let mut printers = BTreeSet::new();
        for part in self.library.parts.iter().filter(|part| part.kind == Kind::Nozzle) {
            printers.extend(part.uses().iter().map(|(printer, _)| PrinterId::new(printer)));
        }
        for printer in printers {
            let has_two = self.model_of(&printer).is_some_and(|model| model.two_nozzles().len() > 1);
            let mut on: Vec<&mut Part> = self
                .library
                .parts
                .iter_mut()
                .filter(|part| part.kind == Kind::Nozzle && part.used(&printer) > 0)
                .collect();
            let is_only = on.len() == 1;
            for part in &mut on {
                let mut counts = part.uses();
                let here = part.free() + part.used(&printer);
                counts.set(printer.as_str(), if is_only && has_two && here > 1 { 2 } else { 1 });
                part.save_uses(counts);
            }
        }
    }
}
