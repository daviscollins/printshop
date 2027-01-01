//! Accessories, which printers use them, and tools among them.

use super::{Answer, Case, gives};
use rules::ids::PrinterId;
use rules::json::Object;
use rules::models::{Ams, Model};
use rules::parts::edit::PartChange;
use rules::parts::in_use::{AmsNamed, ams_named};
use rules::parts::{Equipment, Kind, Part, ToolHours, printer_model};
use rules::record::Field;
use rules::spools::Library;
use rules::time::Moment;
use rules::tools::{About, Fitted};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn object(value: &Value) -> Object {
    value.as_object().cloned().unwrap_or_default()
}

pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn part(value: &Value) -> Part {
    <Part as Field>::read(value).unwrap()
}

pub fn printer(value: &Value) -> PrinterId {
    value.as_str().map_or_else(PrinterId::first, PrinterId::new)
}

pub fn model(value: &Value) -> Option<Model> {
    Model::named(text(value))
}

/// One of the words that a printer's report is turned into.
pub fn word(value: &Value) -> &'static str {
    Box::leak(text(value).to_owned().into_boxed_str())
}

fn fitted(tool: &Value) -> Fitted {
    Fitted {
        n: tool["n"].as_i64().unwrap_or(0),
        fitted: tool["fitted"] == true,
        sn: text(&tool["sn"]).to_owned(),
        about: About {
            kind: word(&tool["kind"]),
            size: text(&tool["size"]).to_owned(),
            made: word(&tool["made"]),
            flow: word(&tool["flow"]),
            thick: tool["thick"] == true,
            temp: tool["temp"].as_i64(),
            hours: tool["hours"].as_f64(),
        },
    }
}

/// A printer that's given third, or by name.
fn last_printer(case: &Case) -> PrinterId {
    printer(if case.named("printer").is_string() { case.named("printer") } else { case.given(2) })
}

fn before<'a>(case: &Case<'a>) -> &'a str {
    text(if case.named("before").is_string() { case.named("before") } else { case.given(1) })
}

/// What there is of equipment, and the printers it's for.
pub struct Owns {
    pub library: Library,
    models: BTreeMap<PrinterId, Model>,
    tool_hours: ToolHours,
}

impl Owns {
    pub fn read(case: &Case) -> Self {
        let models = object(&case.of()["models"]);
        let hours =
            |tools: &Value| object(tools).iter().map(|(n, hours)| (n.parse().unwrap(), hours.as_f64())).collect();
        let tool_hours = object(&case.of()["tool_hours"]);
        Self {
            library: <Library as Field>::read(&case.of()["library"]).unwrap(),
            models: models.iter().filter_map(|(id, name)| Some((PrinterId::new(id), model(name)?))).collect(),
            tool_hours: tool_hours.iter().map(|(id, tools)| (PrinterId::new(id), hours(tools))).collect(),
        }
    }

    pub fn equipment(&mut self) -> Equipment<'_> {
        Equipment { library: &mut self.library, tool_hours: &mut self.tool_hours, models: &self.models }
    }

    /// As the recorder writes it. Which printers there are isn't changed, but it lists those that things are on.
    pub fn left(&self, case: &Case) -> Value {
        let after = case.0.get("left").unwrap_or(case.of());
        let (library, hours) = (self.library.write(), &self.tool_hours);
        json!({"library": library, "models": after["models"], "all": after["all"], "tool_hours": hours})
    }
}

fn of_equipment(case: &Case, moment: &mut Moment) -> Option<Answer> {
    let mut owns = Owns::read(case);
    let mut equipment = owns.equipment();
    let change = match case.call() {
        "accessories.edit" => Some(PartChange::Edit),
        "accessories.use" => Some(PartChange::Use),
        "accessories.delete" => Some(PartChange::Delete),
        "accessories.arrived" => Some(PartChange::Arrived),
        "accessories.add_starter_kit" => Some(PartChange::StarterKit),
        _ => None,
    };
    let mut done = Ok(Value::Null);
    if let Some(change) = change {
        let named = case.named("printer");
        let printer = printer(if named.is_string() { named } else { case.given(1) });
        done = equipment.change(change, &object(case.given(0)), &printer, moment);
    } else {
        match case.call() {
            "accessories.connected" => {
                let found = case.given(0).as_array()?.iter().filter_map(|ams| Ams::named(text(ams)));
                equipment.connected(&found.collect::<Vec<_>>(), &printer(case.given(1)), moment);
            }
            "accessories.follow_tools" => {
                let found: Vec<Fitted> = case.given(1).as_array()?.iter().map(fitted).collect();
                equipment.follow_tools(model(case.given(0))?, &found, &last_printer(case), moment);
            }
            "accessories.swap_printer" => {
                equipment.swap_printer(model(case.given(0))?, Model::named(before(case)), &last_printer(case), moment);
            }
            "accessories.pick_ams" => {
                let ams = Ams::named(text(case.given(0)))?;
                equipment.pick_ams(ams, Ams::named(before(case)), &last_printer(case), moment);
            }
            "accessories.put_away" => equipment.put_away(&printer(case.given(0))),
            "accessories.take_back" => equipment.take_back(&printer(case.given(0))),
            "accessories.owned" => {
                let mut wanted = Part::new(Kind::named(text(case.given(0)))?, text(case.given(1)), moment);
                wanted.detail = text(case.given(2)).to_owned();
                wanted.size = text(case.given(3)).to_owned();
                (wanted.fits, wanted.bed) = (text(case.given(4)).into(), text(case.given(5)).into());
                done = Ok(json!(equipment.library.owned_parts(&wanted)));
            }
            _ => return None,
        }
    }
    let left = done.is_ok().then(|| owns.left(case));
    Some(Answer { gives: done, left })
}

/// What a function that's given a part changes in it.
fn of_part(case: &Case) -> Option<Answer> {
    let mut changed = part(case.given(0));
    match case.call() {
        "accessories.fill_in" => {
            changed.fill_in();
            // Something that's only looked up doesn't have every field
            let blank = json!({"size": "", "material": "", "surface": "", "finish": ""});
            let mut whole = object(&blank);
            whole.extend(changed.write());
            changed = part(&whole.into());
        }
        "accessories.stamp" => changed.stamp(model(case.given(1))),
        "in_use.put_on" => changed.put_on(&printer(case.given(1)), case.given(2).as_i64()),
        "in_use.take_off" => changed.take_off(&printer(case.given(1))),
        "in_use.trim" => changed.trim(&printer(case.given(1))),
        "tool_items.describe" => changed.describe(&fitted(case.given(2)), &printer(case.given(3))),
        _ => return None,
    }
    let changed: Value = changed.write().into();
    let mut left = case.all_given();
    left[0] = changed.clone();
    let gives_it = ["accessories.fill_in", "accessories.stamp", "in_use.put_on"].contains(&case.call());
    Some(case.gives_and_leaves(if gives_it { changed } else { Value::Null }, left))
}

pub fn parts(case: &Case) -> Option<Answer> {
    if case.of().is_object() {
        return case.at_its_time(|moment| of_equipment(case, moment));
    }
    if case.given(0).is_object()
        && let Some(answer) = of_part(case)
    {
        return Some(answer);
    }
    let given = |at| case.given(at);
    gives(match case.call() {
        "accessories.bed_of" => part(given(0)).bed_of().into(),
        "accessories.fits_of" => part(given(0)).fits_of().into(),
        "accessories.fits_model" => part(given(0)).fits_model(model(given(1))).into(),
        "accessories.grants" => part(given(0)).grants(&part(given(1))).into(),
        "accessories.printer_model" => printer_model(text(given(0))).map_or("", Model::name).into(),
        "in_use.ams_model" => match ams_named(text(given(0))) {
            AmsNamed::Is(ams) => ams.name().into(),
            AmsNamed::Unclear => "".into(),
            AmsNamed::No => Value::Null,
        },
        "tool_items.signature" => fitted(given(0)).signature(),
        _ => return super::printer::serials(case),
    })
}
