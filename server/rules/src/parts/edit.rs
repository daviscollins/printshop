//! What the owner changes about accessories. Each change is made whole, or refused with nothing changed.

use super::{Equipment, Kind, MATERIALS, Part, PartState, tools};
use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose::size;
use crate::models::{Ams, Model, Stock};
use crate::parts::in_use::AmsNamed;
use crate::record::{Maybe, Note};
use crate::time::Moment;
use crate::values::{check_link, is_something, number, text};
use serde_json::{Value, json};

const SURFACES: [&str; 3] = ["smooth", "textured", "holographic"];

/// What the owner does with an accessory. Each comes with what the page sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartChange {
    /// Adds one, or changes one.
    Edit,
    /// One of it was used up.
    Use,
    Delete,
    /// It came, or everything that was on the way did.
    Arrived,
    /// Adds what came in a printer's box.
    StarterKit,
}

fn refuse<T>(why: &str) -> Result<T, String> {
    Err(why.to_owned())
}

impl Equipment<'_> {
    /// Returns what to tell the page.
    pub fn change(
        &mut self,
        change: PartChange,
        body: &Object,
        printer: &PrinterId,
        moment: &mut Moment,
    ) -> Result<Value, String> {
        self.library.has_now("parts", json!([]));
        let before = self.library.clone();
        let done = match change {
            PartChange::Edit => self.edit(body, printer, moment),
            PartChange::Use => self.use_one(body, printer),
            PartChange::Delete => self.asked(body).map(|at| json!({"qty": self.library.parts.remove(at).qty})),
            PartChange::Arrived => Ok(self.arrived(body, moment)),
            PartChange::StarterKit => self.add_starter_kit(printer, moment),
        };
        if done.is_err() {
            *self.library = before;
        }
        done
    }

    /// Adds a part, or changes the one with the given id. Whether it's `on`, and where, is about one printer.
    fn edit(&mut self, body: &Object, printer: &PrinterId, moment: &mut Moment) -> Result<Value, String> {
        let old = if is_something(body.get("id")) { Some(self.asked(body)?) } else { None };
        self.count_hotends();
        let mut part = old.map_or_else(|| Part::new(Kind::Other, "", moment), |at| self.library.parts[at].clone());
        let was_used = part.used(printer) > 0;
        part.edit(body)?;
        let goes_on = is_something(body.get("on"));
        if goes_on && !was_used && (old.is_none() || self.takes(&part, printer)) {
            part.put_on(printer, None);
        } else if body.contains_key("on") && !goes_on {
            part.take_off(printer);
        }
        part.trim(printer);
        if part.kind == Kind::Nozzle && part.used(printer) > 0 && !was_used {
            part.on_at = Maybe(Some(moment.now.0));
        }
        let was_at = old.and_then(|at| self.library.parts[at].position.0).filter(|position| *position != 0);
        if was_at.is_some() && part.on && part.used(printer) == 0 {
            part.position = Maybe(was_at); // in another printer's rack, which isn't what was edited
        }
        if goes_on {
            part.was_on = Note::default(); // put on by hand
        }
        if old.is_none() && part.fits.is_empty() && part.bed.is_empty() {
            part.stamp(self.model_of(printer));
        }
        if part.kind == Kind::Tool {
            self.place_tool(&mut part, body.contains_key("position"), printer)?;
        }
        let id = match old {
            Some(at) if self.library.parts[at].state == part.state => {
                self.library.parts[at] = part;
                self.library.parts[at].id.clone()
            }
            _ => {
                if let Some(at) = old {
                    self.library.parts.remove(at); // a wish that was ordered joins any that are on the way already
                }
                let at = self.stock(part, moment);
                self.library.parts[at].id.clone()
            }
        };
        let at = self.at(&id).expect("it was just put there");
        self.fit_to_printer(at, printer);
        self.take_off_others(at, printer);
        tools::forget_hours(&mut self.library.parts);
        self.count_hotends();
        Ok(json!({"id": id}))
    }

    /// Gives a tool that goes on the lowest free position, or the one that was chosen, whose tool comes off. A tool of
    /// another model stays off.
    fn place_tool(&mut self, part: &mut Part, is_chosen: bool, printer: &PrinterId) -> Result<(), String> {
        let model = self.model_of(printer);
        if *part.fits != *model.map_or("", Model::name) {
            part.take_off(printer);
        }
        if part.used(printer) == 0 {
            if !part.on && part.was_on.is_empty() {
                part.position = Maybe(None);
            }
            return Ok(());
        }
        let mut taken = tools::in_rack(&self.library.parts, printer);
        taken.retain(|_, at| self.library.parts[*at].id != part.id);
        let wanted = part.position.0.filter(|position| *position != 0);
        match wanted.map(|position| (position, taken.get(&position))) {
            Some((_, None)) => {}
            Some((_, Some(other))) if is_chosen => {
                let other = &mut self.library.parts[*other];
                other.take_off(printer);
                other.position = Maybe(None);
            }
            _ => {
                let count = i64::from(model.map_or(0, Model::tools));
                let free = (1..=count).find(|position| !taken.contains_key(position));
                let free = free.ok_or_else(|| format!("All {count} slots are taken. Pick the one it goes in."))?;
                part.position = Maybe(Some(free));
            }
        }
        Ok(())
    }

    fn use_one(&mut self, body: &Object, printer: &PrinterId) -> Result<Value, String> {
        let at = self.asked(body)?;
        self.count_hotends();
        let part = &mut self.library.parts[at];
        part.qty = (part.qty - 1).max(0);
        part.trim(printer);
        let left = part.qty;
        self.count_hotends();
        Ok(json!({"qty": left}))
    }

    /// One part has come, even off the wishlist, or everything on the way if no id is given.
    fn arrived(&mut self, body: &Object, moment: &mut Moment) -> Value {
        let wanted = body.get("id").filter(|id| is_something(Some(id)));
        let has_come = |part: &Part| match wanted {
            Some(id) => id.as_str() == Some(part.id.as_str()) && part.state != PartState::Here,
            None => part.state == PartState::Ordered,
        };
        let parts = std::mem::take(&mut self.library.parts);
        let (arrived, others): (Vec<_>, Vec<_>) = parts.into_iter().partition(has_come);
        self.library.parts = others;
        let count: i64 = arrived.iter().map(|part| part.qty).sum();
        for mut part in arrived {
            part.state = PartState::Here;
            self.stock(part, moment);
        }
        json!({"arrived": count})
    }

    /// What came in a printer's box. Setup asks about the AMS, and the printer reports it.
    fn add_starter_kit(&mut self, printer: &PrinterId, moment: &mut Moment) -> Result<Value, String> {
        let model = self.model_of(printer).unwrap_or(Model::FIRST);
        let parts = &self.library.parts;
        let is_spare = |part: &Part| matches!(part.kind, Kind::Care | Kind::Other);
        if parts.iter().any(|part| is_spare(part) && part.fits_model(Some(model))) {
            return refuse("The board already has things on it");
        }
        let could_be_its = |part: &&Part| part.used(printer) > 0 || !part.on;
        let has_lite = parts.iter().filter(could_be_its).any(|part| part.ams() == AmsNamed::Is(Ams::Lite));
        // The printer has reported them already
        let has_tools =
            parts.iter().filter(could_be_its).any(|part| part.kind == Kind::Tool && *part.fits == *model.name());
        let mut has_come = |kind, name: &str, qty| {
            let mut part = Part::new(kind, name, moment);
            (part.qty, part.note) = (qty, format!("Came with the {}.", model.name()));
            part.stamp(Some(model));
            part.fill_in();
            part
        };
        let about = model.about();
        let mut kit = vec![has_come(Kind::Gear, &format!("Bambu Lab {}", model.name()), 1)];
        let mut spares: Vec<(&str, i64)> = Vec::new();
        for spare in about.spares.iter().chain(about.lite_spares.iter().filter(|_| has_lite)) {
            match spares.iter_mut().find(|(name, _)| name == spare) {
                Some((_, count)) => *count += 1,
                None => spares.push((spare, 1)),
            }
        }
        let spares: Vec<Part> = spares.into_iter().map(|(spare, qty)| has_come(Kind::Care, spare, qty)).collect();
        kit.extend(Part::stock_of(model, moment));
        kit.extend(spares);
        let mut added = 0;
        for part in kit {
            if part.kind == Kind::Tool && has_tools && matches!(about.stock, Stock::Tools { .. }) {
                continue;
            }
            let is_same = |other: &&Part| other.identity(true)[..2] == part.identity(true)[..2];
            let mut same = self.library.parts.iter().filter(is_same);
            if part.kind != Kind::Tool && same.any(|other| other.used(printer) > 0 || part.kind == Kind::Gear) {
                continue;
            }
            if part.kind == Kind::Care {
                self.library.parts.push(part);
            } else {
                self.add_stock(part, printer, moment);
            }
            added += 1;
        }
        Ok(json!({"added": added}))
    }
}

impl Part {
    /// Takes over what the page sent.
    fn edit(&mut self, body: &Object) -> Result<(), String> {
        for (name, field, most) in [
            ("name", &mut self.name, 80),
            ("detail", &mut self.detail, 80),
            ("place", &mut self.place, 60),
            ("link", &mut self.link, 500),
            ("note", &mut self.note, 1000),
        ] {
            if let Some(given) = body.get(name) {
                *field = text(Some(given), most);
            }
        }
        if self.name.is_empty() {
            return refuse("Give it a name");
        }
        check_link(&self.link)?;
        let word = |name: &str| body.get(name).and_then(Value::as_str);
        self.kind = word("kind").and_then(Kind::named).unwrap_or(self.kind);
        self.state = word("state").and_then(PartState::named).unwrap_or(self.state);
        // None is a field that wasn't sent, and Some(None) one that was cleared
        let count = |name: &str| match body.get(name) {
            None => Ok(None),
            Some(given) if given.is_null() || given == "" => Ok(Some(None)),
            given => match number(given).filter(|value| (0.0..=99999.0).contains(value)) {
                Some(value) => Ok(Some(Some(value))),
                None => refuse("Counts and prices need to be positive numbers"),
            },
        };
        if let Some(qty) = count("qty")? {
            self.qty = qty.unwrap_or(0.0) as i64;
        }
        if let Some(low) = count("low")? {
            self.low = low.map(|low| low as i64);
        }
        self.price = count("price")?.unwrap_or(self.price);
        if self.kind == Kind::Tool {
            (self.qty, self.low) = (1, None);
        }
        if let Some(chosen) = body.get("for_models") {
            self.edit_models(chosen)?;
        }
        self.edit_nozzle(body)?;
        self.edit_plate(body);
        self.edit_tool(body)
    }

    /// The models the owner says it's for. With none, printshop works it out.
    pub(crate) fn edit_models(&mut self, chosen: &Value) -> Result<(), String> {
        self.for_models = Maybe(None);
        if !is_something(Some(chosen)) {
            return Ok(());
        }
        let named = |name: &Value| name.as_str().and_then(Model::named);
        let chosen: Option<Vec<Model>> = chosen.as_array().and_then(|chosen| chosen.iter().map(named).collect());
        let Some(chosen) = chosen else { return refuse("Pick the printers it's for") };
        let in_order = Model::ALL.into_iter().filter(|model| chosen.contains(model));
        self.for_models = Maybe(Some(in_order.map(|model| model.name().to_owned()).collect()));
        Ok(())
    }

    fn edit_nozzle(&mut self, body: &Object) -> Result<(), String> {
        if !matches!(self.kind, Kind::Nozzle | Kind::Tool) {
            (self.size, self.material) = (String::new(), String::new());
            if !self.differs_by_printer() {
                self.fits = Note::default();
            }
            return Ok(());
        }
        if let Some(model) = body.get("fits").and_then(Value::as_str).and_then(Model::named) {
            self.fits = model.name().into();
        }
        if body.contains_key("size") {
            self.size = size(body.get("size")).ok_or("Pick the nozzle's size")?;
        }
        if let Some(given) = body.get("material") {
            let known = MATERIALS.iter().map(|(_, material)| *material).chain(["Other"]);
            let material = known.into_iter().find(|material| given == material);
            self.material = material.ok_or("Pick what the nozzle is made of")?.to_owned();
        }
        Ok(())
    }

    fn edit_plate(&mut self, body: &Object) {
        if self.kind != Kind::Plate {
            (self.surface, self.finish) = (String::new(), String::new());
            return;
        }
        if let Some(given) = body.get("surface") {
            self.surface = SURFACES.into_iter().find(|surface| given == surface).unwrap_or_default().to_owned();
        }
        if let Some(given) = body.get("finish") {
            self.finish = text(Some(given), 120);
        }
        if !["textured", "holographic"].contains(&&*self.surface) {
            self.finish = String::new();
        }
    }

    fn edit_tool(&mut self, body: &Object) -> Result<(), String> {
        if self.kind != Kind::Tool {
            (self.position, self.for_thick) = (Maybe(None), Maybe(None));
            (self.hours, self.sn) = (Maybe(None), Note::default());
            return Ok(());
        }
        if let Some(given) = body.get("for_thick") {
            self.for_thick = Maybe(Some(is_something(Some(given))));
        }
        let given = body.get("position");
        if is_something(given) {
            let count = Model::named(&self.fits).map(Model::tools).filter(|count| *count > 0).unwrap_or(9);
            let position = (1..=i64::from(count)).find(|position| number(given) == Some(*position as f64));
            self.position = Maybe(Some(position.ok_or("Pick one of the printer's positions")?));
        }
        Ok(())
    }
}
