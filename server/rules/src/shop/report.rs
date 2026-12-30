//! What follows when a printer reports: counters, tools, spools, AMS units, the print log, and spools that ran out.

use super::{Effects, File, Shop};
use crate::ids::PrinterId;
use crate::json::Object;
use crate::models::Model;
use crate::prints::{Doing, Fed, Loaded, Roll};
use crate::record::{By, Field};
use crate::time::Moment;
use crate::tools;
use crate::view::printer::Tray;
use serde_json::json;
use std::collections::BTreeMap;

impl Shop {
    pub(super) fn reported(&mut self, printer: &PrinterId, report: &Object, moment: &mut Moment) -> Effects {
        // One that was removed uses nothing any more
        let Some(following) = self.followed.get_mut(printer) else { return Effects::default() };
        following.report(report, moment.now);
        let model = following.model();
        let mut effects = Effects::default();
        effects.save_if(self.care.record_counters(report.get("care"), printer, moment.now), File::Care);
        if model.tools() > 0 {
            self.follow_rack(model, report, printer, &mut effects, moment);
        }
        if !["ams", "gcode_state", "subtask_name"].iter().any(|name| report.contains_key(*name)) {
            return effects;
        }
        let Some(following) = self.followed.get_mut(printer) else { return effects };
        let trays = following.known.trays();
        let units = following.known.connected_units(model, following.picked);
        if report.contains_key("ams") {
            following.note_appearances(&trays, moment.now);
            effects.save_if(self.library.follow(&trays, printer, moment), File::Library);
            let models = self.models();
            effects.save_if(self.equipment(&models).connected(&units, printer, moment), File::Library);
        }
        let Some(following) = self.followed.get(printer) else { return effects };
        let loaded = Loaded {
            weights: self.weights(&trays),
            fed: self.fed(&following.known.feeding(model), &trays, printer),
            emptied: trays.iter().filter(|(_, tray)| tray.filament().is_none()).map(|(slot, _)| slot.clone()).collect(),
        };
        let doing = Doing::of(&following.known);
        let tracked = self.prints.track(&doing, &loaded, following.model, printer, moment);
        effects.save_if(tracked.has_changed, File::Prints);
        effects.save_if(self.library.ran_out(&tracked.ran_out, moment), File::Library);
        effects
    }

    /// Tools are only taken out or put in between prints, so nothing is concluded during one.
    fn follow_rack(
        &mut self,
        model: Model,
        report: &Object,
        printer: &PrinterId,
        effects: &mut Effects,
        moment: &mut Moment,
    ) {
        let Some(following) = self.followed.get(printer) else { return };
        let known = &following.known;
        let is_busy = known.stage().is_some() || tools::is_moving(known);
        let found = if report.contains_key("device") && !is_busy {
            tools::fitted_tools(known, model.tools())
        } else {
            Vec::new()
        };
        let dryer = if report.contains_key("ams") { known.has_dryer() } else { None };
        if !found.is_empty() {
            let models = self.models();
            let has_changed = self.equipment(&models).follow_tools(model, &found, printer, moment);
            effects.save_if(has_changed, File::Library);
        }
        if let Some(has) = dryer {
            effects.save_if(self.care.remember_dryer(has, printer, moment.now), File::Care);
        }
    }

    /// The spools in these slots, which a print is using.
    fn fed<'a>(
        &self,
        slots: impl IntoIterator<Item = &'a String>,
        trays: &BTreeMap<String, Tray>,
        printer: &PrinterId,
    ) -> Vec<Fed> {
        let edge = self.settings.edge();
        let feed = |slot: &String| {
            let filament = trays.get(slot)?.filament()?;
            let spool = self.library.find(self.library.in_slot(slot, filament, printer)?.as_str())?;
            let on_edge = edge > 0.0 && spool.left <= edge;
            let roll = json!({"line": spool.line, "color": spool.color, "hex": spool.hex});
            Some(Fed {
                spool: spool.id.clone(),
                slot: slot.clone(),
                roll: <Roll as Field>::read(&roll)?,
                on_edge,
                is_empty: on_edge && spool.left <= 0.0,
            })
        };
        slots.into_iter().filter_map(feed).collect()
    }

    /// What's left on the spools with a tag that are in these slots, leaving out what a doubted estimate went up by.
    fn weights(&self, trays: &BTreeMap<String, Tray>) -> By<f64> {
        let mut weights = By::default();
        for filament in trays.values().filter_map(Tray::filament) {
            if let (Some(spool), Some(left)) = (self.library.with_tag(&filament.rfid), filament.left) {
                weights.set(spool.id.as_str(), spool.seen.expected.0.unwrap_or(left));
            }
        }
        weights
    }
}
