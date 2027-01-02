//! What the owner changes about spools. Each change is made whole, or refused with nothing changed.

use super::{Library, Spool, SpoolState, look, slot_key, tray_key};
use crate::catalog::hex_colors;
use crate::ids::{PrinterId, SpoolId};
use crate::json::Object;
use crate::time::{Moment, is_date};
use crate::values::{check_link, is_something, number, round_to, text};
use crate::view::printer::Tray;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Changed<T = ()> = Result<T, String>;

fn refuse<T>(why: &str) -> Changed<T> {
    Err(why.to_owned())
}

impl Library {
    /// Where the spool is that a request is about.
    fn asked(&self, id: Option<&Value>) -> Changed<usize> {
        let id = id.and_then(Value::as_str).unwrap_or_default();
        let at = self.spools.iter().position(|spool| spool.id.as_str() == id);
        at.ok_or_else(|| "That spool no longer exists".to_owned())
    }

    /// Adds a spool, or changes the one with the given id. `look` says how its filament looks from now on, and `reset`
    /// forgets that, writing any `hex` sent along to every spool of the filament.
    pub fn edit(&mut self, body: &Object, moment: &mut Moment) -> Changed<SpoolId> {
        let look = body.get("look").filter(|look| !look.is_null()).map(look::clean).transpose()?;
        let is_reset = is_something(body.get("reset"));
        if look.is_some() && is_reset {
            return refuse("A look can't be saved and reset at once");
        }
        let at = if is_something(body.get("id")) { Some(self.asked(body.get("id"))?) } else { None };
        let mut spool = at.map_or_else(|| Spool::new(moment), |at| self.spools[at].clone());
        spool.edit(body, &moment.today())?;
        if at.is_none() {
            spool.weighed = String::new();
        }
        let (id, filament) = (spool.id.clone(), spool.filament());
        if let Some(look) = look {
            self.has_now("looks", json!({}));
            self.looks.insert(filament, look.into());
        } else if is_reset {
            self.looks.shift_remove(&filament);
        }
        // The colors are then the maker's own, for every spool of it
        if is_reset && body.contains_key("hex") {
            for other in self.spools.iter_mut().filter(|other| other.filament() == spool.filament()) {
                (other.hex, other.clear) = (spool.hex.clone(), spool.clear);
            }
        }
        match at {
            Some(at) => self.spools[at] = spool,
            None => self.spools.push(spool),
        }
        Ok(id)
    }

    /// Takes off what a print used.
    pub fn take_off(&mut self, body: &Object, moment: &Moment) -> Changed {
        let Some(grams) = number(body.get("grams")).filter(|grams| *grams > 0.0) else {
            return refuse("Enter how many grams were used");
        };
        let at = self.asked(body.get("id"))?;
        let spool = &mut self.spools[at];
        spool.left = round_to(spool.left - grams, 1).max(0.0);
        spool.weighed = moment.today();
        if spool.state.is_unopened() {
            (spool.state, spool.opened) = (SpoolState::Open, moment.today());
        }
        // The filament too, should the spool be deleted
        let used = json!({
            "spool": spool.id.as_str(), "grams": grams, "at": moment.now.0,
            "line": spool.line, "color": spool.color, "hex": spool.hex,
        });
        self.has_now("used", json!([]));
        self.used.push(used);
        Ok(())
    }

    /// Puts a spool away as used up. Says how many more of its filament are here and on the way.
    pub fn finish(&mut self, body: &Object, moment: &Moment) -> Changed<Value> {
        let at = self.asked(body.get("id"))?;
        if self.spools[at].state != SpoolState::Finished {
            self.spools[at].finish(&moment.today());
            self.take_out(&self.spools[at].id.clone());
        }
        let filament = self.spools[at].filament();
        let others = self.spools.iter().enumerate().filter(|(i, other)| *i != at && other.filament() == filament);
        let (mut more, mut coming) = (0, 0);
        for (_, other) in others {
            match other.state {
                SpoolState::Sealed | SpoolState::Open => more += 1,
                SpoolState::Ordered => coming += 1,
                SpoolState::Finished => {}
            }
        }
        Ok(json!({"more": more, "coming": coming}))
    }

    pub fn reopen(&mut self, body: &Object, moment: &Moment) -> Changed {
        let at = self.asked(body.get("id"))?;
        if self.spools[at].state == SpoolState::Finished {
            self.spools[at].open(&moment.today());
        }
        Ok(())
    }

    /// One that's gone already is fine.
    pub fn delete(&mut self, body: &Object) {
        let Ok(at) = self.asked(body.get("id")) else { return };
        let spool = self.spools.remove(at);
        let known_by = [Value::from(spool.rfid), spool.cloud_id];
        for known in known_by.into_iter().filter(|known| is_something(Some(known))) {
            self.has_now("hidden", json!([]));
            self.hidden.push(known);
        }
        self.take_out(&spool.id);
    }

    /// Says which spool is in a slot, for spools without a Bambu tag. No spool empties it.
    pub fn assign(
        &mut self,
        body: &Object,
        trays: &BTreeMap<String, Tray>,
        printer: &PrinterId,
        moment: &Moment,
    ) -> Changed {
        let is_number = |part: &str| (1..=3).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
        let slot = body.get("slot").and_then(Value::as_str).unwrap_or_default();
        if !slot.split_once('-').is_some_and(|(unit, tray)| is_number(unit) && is_number(tray)) {
            return refuse("Unknown slot");
        }
        let at = if is_something(body.get("spool")) { Some(self.asked(body.get("spool"))?) } else { None };
        let key = slot_key(printer, slot);
        self.slots.shift_remove(&key);
        if let Some(at) = at {
            let id = self.spools[at].id.clone();
            self.take_out(&id);
            self.slots.insert(key.clone(), id.as_str().into());
            self.has_now("slot_tray", json!({}));
            self.slot_tray.insert(key, tray_key(trays.get(slot).and_then(Tray::filament)).into());
            if self.spools[at].state != SpoolState::Open {
                self.spools[at].open(&moment.today());
            }
        }
        Ok(())
    }

    /// The weight below which a spool counts as running low.
    pub fn set_low(&mut self, body: &Object) -> Changed {
        let Some(grams) = number(body.get("low")).filter(|grams| *grams >= 0.0) else {
            return refuse("Enter a weight in grams");
        };
        self.low = grams;
        Ok(())
    }

    /// A spool that's in no slot any more.
    fn take_out(&mut self, spool: &SpoolId) {
        self.slots.retain(|_, there| there.as_str() != Some(spool.as_str()));
    }
}

impl Spool {
    /// Takes over what the page sent.
    fn edit(&mut self, body: &Object, today: &str) -> Changed {
        for (name, field, most) in [
            ("brand", &mut self.brand, 60),
            ("line", &mut self.line, 60),
            ("type", &mut self.kind, 30),
            ("color", &mut self.color, 60),
            ("place", &mut self.place, 60),
            ("link", &mut self.link, 500),
            ("note", &mut self.note, 1000),
            ("opened", &mut self.opened, 10),
            ("dried", &mut self.dried, 10),
        ] {
            if let Some(given) = body.get(name) {
                *field = text(Some(given), most);
            }
        }
        check_link(&self.link)?;
        if [&self.opened, &self.dried].into_iter().any(|date| !date.is_empty() && !is_date(date)) {
            return refuse("Dates need to look like 2026-12-24");
        }
        if let Some(colors) = body.get("hex") {
            self.hex = hex_colors(colors.as_array().into_iter().flatten().take(8));
        }
        if body.contains_key("refill") {
            self.refill = is_something(body.get("refill"));
        }
        if body.contains_key("clear") {
            self.clear = is_something(body.get("clear"));
        }
        let state = body.get("state").and_then(Value::as_str).and_then(SpoolState::named);
        match state.filter(|state| *state != self.state) {
            Some(SpoolState::Finished) => self.finish(today),
            Some(state) => {
                self.unfinish();
                self.state = state;
            }
            None => {}
        }
        // None is a field that wasn't sent, and Some(None) one that was cleared
        let weight = |name: &str| match body.get(name) {
            None => Ok(None),
            Some(given) if given.is_null() || given == "" => Ok(Some(None)),
            given => match number(given).filter(|value| *value >= 0.0) {
                Some(value) => Ok(Some(Some(value))),
                None => refuse("Weights and prices need to be positive numbers"),
            },
        };
        self.total = weight("total")?.flatten().unwrap_or(self.total);
        self.tare = weight("tare")?.unwrap_or(self.tare);
        self.price = weight("price")?.unwrap_or(self.price);
        if let Some(left) = weight("left")?.flatten() {
            if left != self.left {
                (self.left, self.weighed) = (left, today.to_owned());
            }
            if left != 0.0 {
                self.empty = String::new(); // the owner says there's some on it
            }
        }
        if self.line.is_empty() {
            return refuse("Pick a material first");
        }
        if self.total == 0.0 {
            self.total = 1000.0;
        }
        self.left = self.left.min(self.total);
        Ok(())
    }
}
