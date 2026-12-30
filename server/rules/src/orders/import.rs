//! Adds an order that was read, and checked on the page, to the library.

use super::{Item, Order, by_sku};
use crate::catalog::hex_colors;
use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose::{self, number};
use crate::models::Model;
use crate::parts::{Equipment, Kind, Part, PartState};
use crate::pattern::Look;
use crate::record::Note;
use crate::spools::{Library, Spool, SpoolState};
use crate::time::{Moment, is_date};
use crate::values::{is_something, start_of, text};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const MOST_SPOOLS: usize = 300;
const MOST_ITEMS: usize = 200;
const MOST_ORDERS: usize = 20;
/// What the page asks for, and the library keeps, of an order without a number.
const NO_NUMBER: &str = "-";

crate::patterns! {
    NOT_IN_NUMBERS = r"[^\w-]";
}

/// Tells the page how much of each item is already here, and whether the order was added before.
pub fn annotate(mut order: Order, library: &Library, printers: &[Model], moment: &mut Moment) -> Value {
    let mut owned = Vec::new();
    for item in &mut order.items {
        fit_to(item, printers);
        owned.push(match &item.accessory {
            Some(about) => {
                let mut wanted = Part::new(about.part, &item.line, moment);
                (wanted.detail, wanted.size) = (item.color.clone(), about.size.clone());
                wanted.fits = Note(about.fits.clone().unwrap_or_default());
                wanted.bed = Note(about.bed.clone().unwrap_or_default());
                json!(library.owned_parts(&wanted))
            }
            None => {
                let (have, coming) = library.owned(&item.line, &item.color, &item.hex);
                json!({"have": have, "coming": coming})
            }
        });
    }
    let number = if order.order.is_empty() { NO_NUMBER } else { &order.order };
    let before = library.orders.get(number).cloned().unwrap_or_default();
    let mut shown = json!(order);
    for (item, owned) in shown["items"].as_array_mut().into_iter().flatten().zip(owned) {
        if let (Some(item), Value::Object(owned)) = (item.as_object_mut(), owned) {
            item.extend(owned);
        }
    }
    shown["before"] = before;
    shown
}

/// Says so if an accessory is listed only for other printers than the owner's, and which printer it fits: the first
/// of theirs that it's listed for.
pub fn fit_to(item: &mut Item, printers: &[Model]) {
    let Some(about) = &mut item.accessory else { return };
    let mut seen = BTreeSet::new();
    let printers: Vec<Model> = printers.iter().copied().filter(|model| seen.insert(model.name())).collect();
    let is_listed = |model: &Model| about.printers.iter().any(|family| family == model.about().family);
    let theirs: Vec<Model> = printers.iter().copied().filter(is_listed).collect();
    let meant: Vec<Model> = Model::ALL.into_iter().filter(is_listed).collect();
    let Some(model) = theirs.first().or(printers.first()).copied() else { return };
    let is_for_others = !about.printers.is_empty() && theirs.is_empty();
    if is_for_others {
        let names: Vec<&str> = printers.iter().map(|model| model.name()).collect();
        let names = match &names[..] {
            [others @ .., last] if !others.is_empty() => format!("{} or {last}", others.join(", ")),
            names => names.concat(),
        };
        let more = about.note.take().unwrap_or_default();
        let note = format!("This one is listed for other printers, not the {names}. {more}");
        about.note = Some(note.trim().to_owned());
    }
    let mine = model.about();
    match about.part {
        Kind::Nozzle => {
            let hotends = only(meant.iter().map(|model| model.about().hotends)).filter(|_| is_for_others);
            about.fits = Some(hotends.unwrap_or(mine.hotends).name().to_owned());
        }
        Kind::Plate => {
            let bed = only(meant.iter().map(|model| model.about().bed)).unwrap_or(mine.bed);
            about.bed = Some(if bed == USUAL_BED { String::new() } else { bed.to_string() });
        }
        kind if kind.differs_by_printer(&item.line) => {
            let is_spare = kind == Kind::Care;
            if theirs.len() > 1 && is_spare {
                about.for_models = Some(theirs.iter().map(|model| model.name().to_owned()).collect());
            }
            let fits = match &meant[..] {
                [only] if is_for_others => Some(*only),
                // Not known, with several printers to choose from
                _ if about.printers.is_empty() && printers.len() > 1 && is_spare => None,
                _ => Some(model),
            };
            if kind != Kind::Tool || fits.is_some_and(|model| model.tools() > 0) {
                about.fits = Some(fits.map_or("", Model::name).to_owned());
            }
        }
        _ => {}
    }
}

/// A plate for a bed of this size, in mm, doesn't say so.
const USUAL_BED: u32 = 256;

/// What they all are, if they're the same.
fn only<T: PartialEq>(mut all: impl Iterator<Item = T>) -> Option<T> {
    let first = all.next()?;
    all.all(|other| other == first).then_some(first)
}

pub fn order_note(numbers: &[String], day: &str) -> String {
    if numbers.is_empty() {
        return String::new();
    }
    let day = if is_date(day) { format!(", {day}") } else { String::new() };
    format!("Order {}{day}.", numbers.join(", "))
}

impl Equipment<'_> {
    /// Adds what was picked. Says how many spools and accessories that is, and how many of those were wished for.
    pub fn add_order(&mut self, body: &Object, moment: &mut Moment) -> Result<Value, String> {
        let is_coming = body.get("state").is_some_and(|state| state == "ordered");
        let given = body.get("orders").and_then(Value::as_array).into_iter().flatten().take(MOST_ORDERS);
        let numbers = given.map(|number| start_of(&NOT_IN_NUMBERS.replace_in(&loose::id(number), ""), 40));
        let numbers: Vec<String> = numbers.filter(|number| !number.is_empty()).collect();
        let note = order_note(&numbers, &loose::text(body.get("date")));

        let (mut spools, mut parts) = (Vec::new(), Vec::new());
        for item in loose::objects(body.get("items")).take(MOST_ITEMS) {
            let (line, color) = (text(item.get("line"), 60), text(item.get("color"), 60));
            let quantity = number(item.get("qty")).unwrap_or(0.0);
            if line.is_empty() || !(1.0..=99.0).contains(&quantity) {
                continue;
            }
            let picked = Picked { item, line, color, quantity: quantity as i64, is_coming, note: &note };
            if is_something(item.get("part")) {
                parts.push(picked.part(self.model_of(&PrinterId::first()), moment)?);
            } else {
                let kind = type_of(self.library, &picked.line);
                spools.extend((0..picked.quantity).map(|_| picked.spool(&kind, moment)));
            }
        }
        if spools.is_empty() && parts.is_empty() {
            return Err("Nothing was selected to add".to_owned());
        }
        if spools.len() > MOST_SPOOLS {
            return Err(format!("That's more than {MOST_SPOOLS} spools, so check the quantities"));
        }

        let (spool_count, part_count) = (spools.len(), parts.iter().map(|part| part.qty).sum::<i64>());
        self.library.spools.extend(spools);
        let mut wishes = 0;
        for mut part in parts {
            wishes += self.grant_wishes(&mut part);
            self.stock(part, moment);
        }
        self.library.has_now("orders", json!({}));
        for number in numbers {
            let before = self.library.orders.get(&number);
            let with = |kind: &str, count: i64| before.and_then(|before| before[kind].as_i64()).unwrap_or(0) + count;
            let (spools, parts) = (with("spools", spool_count as i64), with("parts", part_count));
            let added = json!({"added": moment.today(), "spools": spools, "parts": parts});
            self.library.orders.insert(number, added);
        }
        Ok(json!({"added": spool_count, "parts": part_count, "wishes": wishes}))
    }
}

impl Library {
    /// Everything that was on the way is here. Returns how many that is.
    pub fn orders_arrived(&mut self) -> usize {
        let ordered = self.spools.iter_mut().filter(|spool| spool.state == SpoolState::Ordered);
        ordered.map(|spool| spool.state = SpoolState::Sealed).count()
    }
}

/// An item of an order, as the page sends it back.
struct Picked<'a> {
    item: &'a Object,
    line: String,
    color: String,
    quantity: i64,
    is_coming: bool,
    note: &'a str,
}

impl Picked<'_> {
    fn part(&self, model: Option<Model>, moment: &mut Moment) -> Result<Part, String> {
        let named = |field: &str| self.item.get(field).and_then(Value::as_str);
        let kind = named("part").and_then(Kind::named).unwrap_or(Kind::Other);
        let mut part = Part::new(kind, &self.line, moment);
        part.detail.clone_from(&self.color);
        part.size = start_of(&loose::text(self.item.get("size")), 4);
        part.qty = self.quantity;
        part.state = if self.is_coming { PartState::Ordered } else { PartState::Here };
        self.note.clone_into(&mut part.note);
        part.fill_in();
        part.stamp(model);
        // What the order's line said counts over the owner's printer
        if let Some(fits) = named("fits").and_then(Model::named)
            && part.differs_by_printer()
        {
            part.fits = fits.name().into();
        } else if kind == Kind::Care && named("fits") == Some("") {
            part.fits = Note::default(); // not known, with several printers to choose from
        }
        part.edit_models(self.item.get("for_models").unwrap_or(&Value::Null))?;
        if let Some(bed) = self.item.get("bed").filter(|_| kind == Kind::Plate) {
            let bed = loose::id(bed);
            let is_other = |model: Model| model.about().bed != USUAL_BED && model.about().bed.to_string() == bed;
            part.bed = Note(if Model::ALL.into_iter().any(is_other) { bed } else { String::new() });
        }
        Ok(part)
    }

    fn spool(&self, kind: &str, moment: &mut Moment) -> Spool {
        let known = self.item.get("sku").and_then(Value::as_str).and_then(by_sku);
        let total = number(self.item.get("total")).unwrap_or(1000.0);
        let is_refill = is_something(self.item.get("refill"));
        let mut spool = Spool::new(moment);
        "Bambu Lab".clone_into(&mut spool.brand);
        kind.clone_into(&mut spool.kind);
        (spool.line, spool.color) = (self.line.clone(), self.color.clone());
        (spool.total, spool.left) = (total, total);
        spool.state = if self.is_coming { SpoolState::Ordered } else { SpoolState::Sealed };
        if let Some(known) = known {
            (spool.hex, spool.clear) = (known.hex.clone(), known.clear);
        } else {
            let given = self.item.get("hex").and_then(Value::as_array).into_iter().flatten().take(8);
            spool.hex = hex_colors(&given.cloned().collect::<Vec<_>>());
        }
        let notes: Vec<&str> =
            [if is_refill { "Refill." } else { "" }, self.note].into_iter().filter(|note| !note.is_empty()).collect();
        spool.note = notes.join(" ");
        spool.came_as_refill(is_refill);
        spool
    }
}

/// PETG for "PETG Basic": what other spools of the same line say, or else its first word.
fn type_of(library: &Library, line: &str) -> String {
    let is_same = |spool: &&Spool| !spool.kind.is_empty() && spool.line.to_lowercase() == line.to_lowercase();
    let known = library.spools.iter().rfind(is_same).map(|spool| &*spool.kind);
    known.unwrap_or_else(|| line.split(' ').next().unwrap_or_default()).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orders::accessories::find_parts;
    use crate::time::Time;
    use jiff::tz::TimeZone;
    use std::collections::BTreeMap;

    /// A line from an order, and as it's added for a printer.
    fn read_as(title: &str, model: Model) -> (Item, Part) {
        let rows = [title, "Qty: 1", "$29.99"].map(str::to_owned);
        let mut items = find_parts(&rows, &BTreeSet::new());
        assert_eq!(items.len(), 1, "{title}");
        fit_to(&mut items[0], &[model]);
        let (mut library, mut hours) = (Library::default(), BTreeMap::new());
        let models = BTreeMap::from([(PrinterId::first(), model)]);
        let mut equipment = Equipment { library: &mut library, tool_hours: &mut hours, models: &models };
        let mut moment = Moment { now: Time(0.0), zone: &TimeZone::UTC, random: &mut |bytes| bytes.fill(7) };
        let body = json!({"items": items});
        equipment.add_order(body.as_object().unwrap(), &mut moment).unwrap();
        (items.remove(0), library.parts.remove(0))
    }

    fn note(item: &Item) -> &str {
        item.accessory.as_ref().and_then(|about| about.note.as_deref()).unwrap_or_default()
    }

    #[test]
    fn a_hotend_for_both_racks_and_a_tool_for_one() {
        for (model, is_theirs) in [(Model::H3C, true), (Model::P3C, true), (Model::P2S, false)] {
            let (item, part) = read_as("Hotend - H3C/P3C", model);
            assert_eq!((note(&item).is_empty(), &*part.fits), (is_theirs, "H3C"), "{model:?}");
        }
        for (model, is_theirs) in [(Model::P3C, true), (Model::H3C, false), (Model::P2S, false)] {
            let (item, part) = read_as("0.4mm PrintTool - P3C", model);
            assert_eq!((note(&item).is_empty(), &*part.fits), (is_theirs, "P3C"), "{model:?}");
            assert_eq!(
                (part.kind, &*part.name, &*part.size, part.for_thick.0),
                (Kind::Tool, "PrintTool", "0.4", Some(false))
            );
        }
        let (_, thick) = read_as("0.4mm PrintTool (for 2.85mm Filament) - H3C", Model::H3C);
        assert_eq!((&*thick.size, thick.for_thick.0, &*thick.fits), ("0.4", Some(true), "H3C"));
        assert!(read_as("0.4mm PrintTool", Model::P2S).1.fits.is_empty());
    }

    #[test]
    fn a_plate_has_to_be_the_size_of_its_bed() {
        for (title, model, bed) in
            [("H3C", Model::H3C, "330"), ("X2D", Model::H3C, ""), ("P3C", Model::P3C, ""), ("H3C", Model::P3C, "330")]
        {
            let (item, part) = read_as(&format!("Textured PEI Plate - {title}"), model);
            assert_eq!((&*part.bed, note(&item).is_empty()), (bed, title == model.name()), "{title} on {model:?}");
        }
        assert!(note(&read_as("Textured PEI Plate - H2 Series", Model::H3C).0).contains("not the H3C"));
    }
}
