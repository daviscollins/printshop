//! What happens to a printer's things when it's another model from now on, removed, or back.

use super::in_use::AmsNamed;
use super::{Equipment, Kind, Part, PartState, printer_model, tools};
use crate::ids::PrinterId;
use crate::models::Model;
use crate::record::{Maybe, Note};
use crate::time::Moment;
use serde_json::json;

/// Whether a printer may use something set aside by a change of model. A new one brings its own.
fn comes_back(part: &Part, before: Option<Model>, printer: &PrinterId) -> bool {
    (before.is_some() || printer.is_first()) && part.state == PartState::Here && part.free() > 0
}

impl Equipment<'_> {
    /// On a change of model: the other model's printer, plate and hotend are kept, no longer in use. This one's are used
    /// again, or else added, with the plate and hotend it comes with. Nothing is deleted, and nothing the owner's other
    /// printers use is touched.
    pub fn swap_printer(&mut self, model: Model, before: Option<Model>, printer: &PrinterId, moment: &mut Moment) {
        self.count_hotends();
        let parts = &mut self.library.parts;
        let is_printer = |part: &Part| part.kind == Kind::Gear && part.ams() == AmsNamed::No;
        for part in parts.iter_mut().filter(|part| is_printer(part)) {
            let named = printer_model(&part.name);
            // One whose name gives no model goes too
            if named != Some(model) && part.used(printer) > 0 {
                part.take_off(printer);
                if let Some(was) = named.or(before) {
                    part.was_on = was.name().into();
                }
            }
        }
        let is_there = |part: &Part| {
            is_printer(part) && part.state == PartState::Here && (part.free() > 0 || part.used(printer) > 0)
        };
        let is_named = |part: &Part| is_there(part) && printer_model(&part.name) == Some(model);
        let was_it =
            |part: &Part| is_there(part) && printer_model(&part.name).is_none() && *part.was_on == *model.name();
        let mine = parts.iter().position(is_named).or_else(|| parts.iter().position(was_it));
        if let Some(at) = mine {
            parts[at].put_on(printer, None);
            parts[at].was_on = Note::default();
        } else {
            let mut part = Part::new(Kind::Gear, &format!("Bambu Lab {}", model.name()), moment);
            part.put_on(printer, None);
            self.stock(part, moment);
        }
        self.swap_fitted(model, before, printer, moment);
        self.fit_hotends(Some(model), printer, None, before);
        self.swap_units(model, before, printer);
        self.count_hotends();
    }

    /// AMS units the new printer can't take go to storage, and come back with the one they were on. So do any it doesn't
    /// need, having its own: one that's plugged in is set up again when the printer reports it.
    fn swap_units(&mut self, model: Model, before: Option<Model>, printer: &PrinterId) {
        let about = model.about();
        let takes = if about.own_ams.is_some() && before != Some(model) { &[] } else { about.ams };
        for part in &mut self.library.parts {
            if let (AmsNamed::Is(ams), Some(before)) = (part.ams(), before)
                && part.used(printer) > 0
                && !takes.contains(&ams)
            {
                part.take_off(printer);
                part.was_on = before.name().into();
            }
        }
        for at in 0..self.library.parts.len() {
            let part = &mut self.library.parts[at];
            if let AmsNamed::Is(ams) = part.ams()
                && *part.was_on == *model.name()
                && comes_back(part, before, printer)
            {
                part.put_on(printer, None);
                part.was_on = Note::default();
                self.unplug_the_other_sort(ams, printer);
            }
        }
        if before.is_some_and(|before| before != model) {
            self.forget_reports(printer);
        }
    }

    /// What it reports next is all news.
    fn forget_reports(&mut self, printer: &PrinterId) {
        let kept = self.kept(printer);
        (*kept.connected, *kept.tools_seen) = (Maybe(None), Maybe(None));
        self.tool_hours.remove(printer);
    }

    /// The plate, and the hotend or tools, which go by printer.
    fn swap_fitted(&mut self, model: Model, before: Option<Model>, printer: &PrinterId, moment: &mut Moment) {
        let group = model.about().hotends.name();
        let is_fitted = |part: &&mut Part| matches!(part.kind, Kind::Plate | Kind::Nozzle | Kind::Tool);
        if let Some(before) = before.filter(|before| *before != model) {
            for part in self.library.parts.iter_mut().filter(is_fitted) {
                let is_shared = part.kind == Kind::Nozzle && part.fits_of() == group; // it stays where it is
                if part.used(printer) > 0 && !is_shared {
                    part.take_off(printer);
                    part.was_on = before.name().into();
                }
            }
            tools::forget_hours(&mut self.library.parts);
        }
        for part in self.library.parts.iter_mut().filter(is_fitted) {
            let fits_too = part.kind == Kind::Nozzle && Model::named(&part.was_on).is_some() && part.fits_of() == group;
            if (*part.was_on == *model.name() || fits_too) && comes_back(part, before, printer) {
                part.put_on(printer, None);
                part.was_on = Note::default();
            }
        }
        // Stock parts are for a printer used for the first time: one since removed or used up stays off
        let seen = self.kept(printer).models_used.0.get_or_insert_default();
        let is_first = !seen.iter().any(|seen| seen == model.name());
        for model in before.into_iter().chain([model]) {
            if !seen.iter().any(|seen| seen == model.name()) {
                seen.push(model.name().to_owned());
            }
        }
        if !is_first {
            return;
        }
        let used = self.library.parts.iter().filter(|part| part.used(printer) > 0);
        let there: Vec<Kind> = used.map(|part| part.kind).collect();
        for part in Part::stock_of(model, moment) {
            if !there.contains(&part.kind) {
                self.add_stock(part, printer, moment);
            }
        }
    }

    /// Puts on what comes with a printer. The first one's is listed by itself, not counted with one like it: that belongs
    /// to the model before. Another printer uses a spare that's there already, or else counts with the others.
    pub(super) fn add_stock(&mut self, mut part: Part, printer: &PrinterId, moment: &mut Moment) {
        self.library.has_now("parts", json!([]));
        if printer.is_first() || part.kind == Kind::Tool {
            part.put_on(printer, None);
            self.library.parts.push(part);
            return;
        }
        let wanted = part.identity(true);
        let is_spare =
            |other: &&mut Part| other.state == PartState::Here && other.identity(true) == wanted && other.free() > 0;
        if let Some(spare) = self.library.parts.iter_mut().find(is_spare) {
            spare.put_on(printer, None);
        } else {
            part.put_on(printer, None);
            self.stock(part, moment);
        }
    }

    /// The printer was removed. What it used stays, in use nowhere, and is remembered in case it's added again.
    pub fn put_away(&mut self, printer: &PrinterId) {
        for part in &mut self.library.parts {
            let count = part.used(printer);
            if count > 0 {
                part.take_off(printer);
                part.was_with.0.get_or_insert_default().set(printer.as_str(), count);
            }
        }
        self.forget_reports(printer);
        self.count_hotends();
    }

    /// A removed printer is back, and gets what it had that nothing else uses by now.
    pub fn take_back(&mut self, printer: &PrinterId) {
        for part in &mut self.library.parts {
            let was_with = part.was_with.0.get_or_insert_default();
            let count = was_with.remove(printer.as_str()).unwrap_or(0);
            if was_with.is_empty() {
                part.was_with = Maybe(None);
            }
            let count = count.min(part.free());
            if part.state == PartState::Here && count > 0 {
                part.put_on(printer, Some(count));
            }
        }
        self.count_hotends();
    }
}
