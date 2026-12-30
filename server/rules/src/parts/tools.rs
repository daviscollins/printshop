//! Keeps the tools among the accessories in step with the ones a printer has in its rack. Each is an item of its own, so
//! its notes and hours stay with it.

use super::{Equipment, Kind, Part, PartState, capitalized};
use crate::ids::{PartId, PrinterId};
use crate::models::Model;
use crate::record::{Maybe, Note};
use crate::time::Moment;
use crate::tools::Fitted;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const PRINT_TOOL: &str = "PrintTool";
const HIGH_FLOW: &str = "High flow";

/// What one that isn't for printing is called.
fn name_of(kind: &str) -> Option<&'static str> {
    match kind {
        "cut" => Some("CutTool"),
        "other" => Some("Tool"),
        _ => None,
    }
}

/// {position: where the tool there is in the list}, for one printer. Two of a model each have a rack.
pub fn in_rack(parts: &[Part], printer: &PrinterId) -> BTreeMap<i64, usize> {
    let is_in = |part: &Part| part.kind == Kind::Tool && part.used(printer) > 0;
    let position = |part: &Part| part.position.0.filter(|position| *position != 0);
    let tools = parts.iter().enumerate().filter(|(_, part)| is_in(part));
    tools.filter_map(|(at, part)| Some((position(part)?, at))).collect()
}

/// Takes the hours off a loose tool the printer never gave a serial number. Nothing tells it from the others like it, so
/// they'd be a guess. Back in the rack, the printer says what they are.
pub fn forget_hours(parts: &mut [Part]) {
    for part in parts.iter_mut().filter(|part| part.kind == Kind::Tool && !part.on && part.sn.is_empty()) {
        part.hours = Maybe(None);
    }
}

impl Fitted {
    /// What has to change before a position is looked at again. Not its hours or temperature, which always do.
    pub fn signature(&self) -> Value {
        let about = &self.about;
        json!([self.fitted, self.sn, about.kind, about.size, about.made, about.flow, about.thick])
    }
}

impl Equipment<'_> {
    /// Keeps up with the tools in a printer's rack. `found` is of a printer at rest. Returns whether anything changed.
    ///
    /// They're matched to the items by serial number, then by position, then a spare, then a new one. Only positions that
    /// changed since the last time are touched, so what was deleted or put away by hand stays that way.
    pub fn follow_tools(&mut self, model: Model, found: &[Fitted], printer: &PrinterId, moment: &mut Moment) -> bool {
        if self.model_of(printer) != Some(model) {
            return false; // it was changed since the report
        }
        if printer.is_first() {
            self.library.has_now("tools_seen", json!({}));
        }
        self.library.has_now("parts", json!([]));
        let seen = self.kept(printer).tools_seen.0.get_or_insert_default();
        let is_new = |tool: &&Fitted| seen.get(&tool.n.to_string()) != Some(&tool.signature());
        let news: Vec<&Fitted> = found.iter().filter(is_new).collect();
        for tool in &news {
            seen.set(&tool.n.to_string(), tool.signature());
        }
        let mut has_changed = !news.is_empty();
        let last_hours = self.tool_hours.get(printer).cloned().unwrap_or_default();
        let before: BTreeMap<i64, PartId> = in_rack(&self.library.parts, printer)
            .into_iter()
            .map(|(position, at)| (position, self.library.parts[at].id.clone()))
            .collect();
        let is_news = |position: i64| news.iter().any(|tool| tool.n == position);
        let mut settled: BTreeSet<PartId> =
            before.iter().filter(|(position, _)| !is_news(**position)).map(|(_, id)| id.clone()).collect();
        let chosen = self.choose(model, &news, &before, &mut settled, moment);
        for (position, id) in before.iter().filter(|(position, id)| is_news(**position) && !settled.contains(*id)) {
            let Some(at) = self.at(id) else { continue };
            let part = &mut self.library.parts[at];
            part.take_off(printer);
            part.position = Maybe(None);
            if let Some(hours) = last_hours.get(position).copied().flatten() {
                part.hours = Maybe(Some(hours));
            }
        }
        for (tool, id) in chosen {
            if let Some(at) = self.at(&id) {
                self.library.parts[at].describe(tool, printer);
            }
        }
        for tool in found {
            let at = in_rack(&self.library.parts, printer).get(&tool.n).copied();
            if let (Some(at), Some(hours)) = (at, tool.about.hours)
                && self.library.parts[at].hours.0 != Some(hours)
            {
                self.library.parts[at].hours = Maybe(Some(hours));
                has_changed = true;
            }
        }
        forget_hours(&mut self.library.parts);
        self.tool_hours.insert(printer.clone(), found.iter().map(|tool| (tool.n, tool.about.hours)).collect());
        has_changed
    }

    /// The item for every changed position with a tool in it. Adds them to `settled`.
    fn choose<'f>(
        &mut self,
        model: Model,
        news: &[&'f Fitted],
        before: &BTreeMap<i64, PartId>,
        settled: &mut BTreeSet<PartId>,
        moment: &mut Moment,
    ) -> Vec<(&'f Fitted, PartId)> {
        let mut chosen: Vec<(&Fitted, PartId)> = Vec::new();
        let fitted: Vec<&'f Fitted> = news.iter().copied().filter(|tool| tool.fitted).collect();
        let parts = &self.library.parts;
        let is_here = |part: &&Part| {
            part.kind == Kind::Tool
                && *part.fits == *model.name()
                && part.state == PartState::Here
                && !part.sn.is_empty()
        };
        for tool in &fitted {
            let is_only = news.iter().filter(|other| other.sn == tool.sn).count() == 1;
            let known = parts.iter().rfind(|part| is_here(part) && *part.sn == *tool.sn);
            if let Some(part) = known.filter(|_| is_only && !tool.sn.is_empty())
                && settled.insert(part.id.clone())
            {
                chosen.push((tool, part.id.clone()));
            }
        }
        let is_chosen = |chosen: &[(&Fitted, PartId)], tool: &Fitted| chosen.iter().any(|(other, _)| other.n == tool.n);
        for tool in &fitted {
            if let Some(id) = before.get(&tool.n)
                && !is_chosen(&chosen, tool)
                && settled.insert(id.clone())
            {
                chosen.push((tool, id.clone()));
            }
        }
        for tool in fitted {
            if !is_chosen(&chosen, tool) {
                let id = self.spare(model, tool, settled).unwrap_or_else(|| self.added(model, tool, moment));
                settled.insert(id.clone());
                chosen.push((tool, id));
            }
        }
        chosen
    }

    /// One that could be it: off the printer and never identified, or else on the way or wished for.
    fn spare(&self, model: Model, tool: &Fitted, settled: &BTreeSet<PartId>) -> Option<PartId> {
        let could_be = |part: &&Part| {
            let is_same_sort = match name_of(tool.about.kind) {
                Some(name) => part.name == name,
                None => !["CutTool", "Tool"].contains(&&*part.name),
            };
            let is_unknown = !part.on && part.sn.is_empty() && !settled.contains(&part.id);
            part.kind == Kind::Tool && *part.fits == *model.name() && is_same_sort && is_unknown && part.qty != 0
        };
        let how_unlike = |part: &&Part| {
            let is_other_size = !part.size.is_empty() && part.size != tool.about.size;
            (part.state, (part.for_thick.0 == Some(true)) != tool.about.thick, is_other_size)
        };
        self.library.parts.iter().filter(could_be).min_by_key(how_unlike).map(|part| part.id.clone())
    }

    fn added(&mut self, model: Model, tool: &Fitted, moment: &mut Moment) -> PartId {
        let mut part = Part::new(Kind::Tool, name_of(tool.about.kind).unwrap_or(PRINT_TOOL), moment);
        part.fits = model.name().into();
        part.note = format!("Found on the printer, {}.", moment.today());
        self.library.parts.push(part);
        self.library.parts.last().map(|part| part.id.clone()).unwrap_or_default()
    }
}

impl Part {
    /// Takes over what the printer says about a tool.
    pub fn describe(&mut self, tool: &Fitted, printer: &PrinterId) {
        let about = &tool.about;
        (self.position, self.state, self.for_thick) = (Maybe(Some(tool.n)), PartState::Here, Maybe(Some(about.thick)));
        self.put_on(printer, None);
        self.was_on = Note::default();
        if !tool.sn.is_empty() {
            self.sn = Note(tool.sn.clone());
        }
        if !about.size.is_empty() {
            self.size = about.size.clone();
        }
        if !about.made.is_empty() {
            self.material = capitalized(about.made);
        }
        if ["", HIGH_FLOW].contains(&&*self.detail) {
            self.detail = if about.flow == "high" { HIGH_FLOW.to_owned() } else { String::new() };
        }
    }
}
