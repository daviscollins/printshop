//! Following a printer: its reports, what the page shows of it, and its rack of tools.

use super::{Answer, Case, compare_json, gives};
use rules::json::Object;
use rules::models::{Ams, Every, Job, Model, Nozzles, Serial, Stock};
use rules::printer::report::{Known, ams_of, is_occupied};
use rules::view::printer::{Slot, Tray, Unit, View};
use rules::{catalog, tools};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn known(state: &Value) -> Known {
    state.as_object().cloned().unwrap_or_default().into()
}

fn object(value: &Value) -> Object {
    value.as_object().cloned().unwrap_or_default()
}

/// Today's server knows no model at all in some tests. What it then does is what it does for the first one.
fn model(name: &Value) -> Model {
    Model::named(name.as_str().unwrap_or_default()).unwrap_or(Model::FIRST)
}

fn picked(name: &Value) -> Option<Ams> {
    Ams::named(name.as_str().unwrap_or_default())
}

fn strings(value: &Value) -> BTreeSet<String> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

/// A tray with the tag's number, which the page never gets.
fn tray(tray: &Tray) -> Value {
    let mut shown = json!(tray);
    if let Some(filament) = tray.filament() {
        shown["rfid"] = filament.rfid.clone().into();
    }
    shown
}

/// The units as today's server first makes them. It adds which slots are printed from later.
fn units(units: &[Unit]) -> Value {
    let slot = |slot: &Slot| {
        let mut shown = tray(&slot.tray);
        shown["id"] = slot.id.clone().into();
        shown["n"] = slot.n.into();
        shown
    };
    let unit = |unit: &Unit| {
        let mut shown = json!(unit);
        shown["slots"] = unit.slots.iter().map(slot).collect();
        shown
    };
    units.iter().map(unit).collect()
}

/// One AMS unit by itself.
fn view_of_unit(id: &Value, unit: &Value, aux: &Value, model: Model, picked: Option<Ams>) -> View {
    let id = id.as_str().unwrap_or_default();
    known(&json!({"aux": aux, "ams": {"ams": {id: unit}}})).view(model, picked, true)
}

pub fn models(case: &Case) -> Option<Answer> {
    gives(match case.call() {
        "catalog.CATALOG" => json!(*catalog::CATALOG),
        "models.MODELS" => about(Model::named(case.given(0).as_str()?)?),
        _ => return None,
    })
}

/// A model as today's table has it.
fn about(model: Model) -> Value {
    let about = model.about();
    let names = |ams: &[Ams]| ams.iter().map(|ams| ams.name()).collect::<Vec<_>>();
    let mut readings = vec!["nozzle", "bed"];
    if about.has_chamber {
        readings.push("chamber");
    }
    readings.push("wifi");
    let hotend = |made| json!({"kind": "nozzle", "name": "Hotend", "size": "0.4", "material": made});
    let mut stock = vec![json!({"kind": "plate", "name": "Textured PEI plate"})];
    match about.stock {
        Stock::Hotends { made, count } => {
            stock.push(hotend(made));
            if count > 1 {
                stock[1]["qty"] = count.into();
            }
        }
        Stock::Tools { count, for_thick } => stock.extend((1..=count).map(|position| {
            let mut tool = hotend("Hardened steel");
            tool["kind"] = "tool".into();
            tool["name"] = "PrintTool".into();
            tool["position"] = position.into();
            tool["for_thick"] = (position == for_thick).into();
            tool
        })),
    }
    let mut axes = Object::new();
    let job = |job: &Job| {
        let mut shown = json!({"id": job.id, "name": job.name, "how": job.how});
        match job.every {
            Every::Prints(prints) => shown["prints"] = prints.into(),
            Every::Days(days) => shown["days"] = days.into(),
            Every::Hours(hours) => shown["hours"] = hours.into(),
            Every::Axis(often) => {
                axes.insert(job.id.to_owned(), json!(often));
            }
            Every::Warning => assert!(!job.codes.is_empty()),
        }
        let mut say = |name: &str, value: Value| {
            if ![json!([]), json!(""), json!(false)].contains(&value) {
                shown[name] = value;
            }
        };
        say("must", job.must.into());
        say("codes", json!(job.codes));
        say("uses", job.uses.into());
        say("ams", json!(names(job.ams)));
        say("needs", job.needs.into());
        shown
    };
    let tasks: Vec<_> = about.jobs.iter().map(job).collect();
    let nozzles = if let Nozzles::Two(names) = about.nozzles { json!(names) } else { json!([]) };
    json!({
        "serial": about.serial, "offered": true, "readings": readings, "report_every": about.report_every,
        "partial": about.is_partial, "tasks": tasks, "axes": axes, "stock": stock, "spares": about.spares,
        "ams": names(about.ams), "hotends": about.hotends.name(), "bed": about.bed, "family": about.family,
        "lite_spares": about.lite_spares, "nozzles": nozzles, "tools": model.tools(),
        "own_ams": about.own_ams.map_or("", Ams::name),
    })
}

pub fn colors(case: &Case) -> Option<Answer> {
    let text = |at: usize| case.given(at).as_str().unwrap_or_default();
    gives(match case.call() {
        "catalog.hex_color" => json!(catalog::hex_color(&rules::loose::text(Some(case.given(0))))),
        "catalog.hex_colors" => json!(catalog::hex_colors(case.given(0).as_array()?)),
        "catalog.find_color" => {
            let hexes: Vec<String> = serde_json::from_value(case.given(3).clone()).unwrap_or_default();
            json!(catalog::find_color(text(0), text(1), text(2), &hexes))
        }
        _ => return None,
    })
}

/// What's asked about models among the recordings of parts.
pub fn serials(case: &Case) -> Option<Answer> {
    let given = case.given(0);
    let named = Model::named(given.as_str().unwrap_or_default());
    gives(match case.call() {
        "models.model_of_serial" => match Serial::read(&rules::loose::text(Some(given))) {
            Serial::Of(model) => model.name().into(),
            Serial::Unsupported => Value::Null,
            Serial::Unknown => "".into(),
        },
        "models.nozzles_of" => match named.map(Model::nozzles) {
            Some(Nozzles::Two(names)) => json!(names),
            _ => json!([]),
        },
        "models.tools_of" => named.map_or(0, Model::tools).into(),
        "models.bed_of" => named.unwrap_or(Model::FIRST).about().bed.into(),
        "models.is_offered" => named.is_some().into(),
        _ => return None,
    })
}

pub fn printer(case: &Case) -> Option<Answer> {
    let state = || known(case.given(0));
    gives(match case.call() {
        "printer.feeding" => json!(state().feeding(model(case.given(1)))),
        "printer.slot_bits" => json!(known(&json!({"ams": case.given(0)})).slot_bits()),
        "printer.read_trays" => {
            let trays = known(&json!({"ams": case.given(0)})).trays();
            trays.iter().map(|(id, found)| (id.clone(), tray(found))).collect::<Object>().into()
        }
        "printer.parse_tray" => tray(&Tray::read(case.given(0).as_object()?, case.given(1).as_bool())),
        "printer.grams_left" => {
            let mut given = object(case.given(0));
            given.insert("tray_weight".to_owned(), case.given(1).clone());
            json!(Tray::read(&given, None).filament().and_then(|filament| filament.left))
        }
        "printer.model_of" => {
            let id = rules::loose::id(case.given(0));
            ams_of(&id, case.given(1).as_object()?).map_or("", Ams::name).into()
        }
        "printer.unit_model" => {
            // Without a model, today's server says less than for the first one, but it's only so in tests
            let view =
                view_of_unit(case.given(0), case.given(1), &Value::Null, model(case.given(2)), picked(case.given(3)));
            view.units[0].model.into()
        }
        "printer.is_occupied" => {
            let text = |at: usize| case.given(at).as_str().unwrap_or_default();
            json!(is_occupied(case.given(0).as_u64(), text(1), text(2), Ams::named(text(3))))
        }
        "printer.unit_names" => {
            let digits = |ams: &str| match ams {
                "AMS" => 1,
                "AMS lite" => 2,
                "AMS 2 Pro" => 3,
                "AMS HT" => 4,
                "AMS 3H" => 6,
                "AMS 3P" => 7,
                _ => 0,
            };
            let given = case.given(0).as_array()?.iter().enumerate();
            let units: Object = given
                .map(|(at, ams)| {
                    (at.to_string(), json!({"info": digits(ams.as_str().unwrap_or_default()).to_string()}))
                })
                .collect();
            let view = known(&json!({"ams": {"ams": units}})).view(Model::P2S, None, true);
            view.units.iter().map(|unit| unit.name.clone()).collect()
        }
        "printer.feeds" => {
            view_of_unit(&"0".into(), case.given(0), case.given(1), model(case.given(2)), None).units[0].feeds.into()
        }
        "printer.view_ams" => units(&state().view(model(case.given(1)), picked(case.given(2)), true).units),
        "printer.view_units" => {
            let given = case.given(0).as_array()?.iter();
            let found: Object = given.map(|unit| (unit[0].as_str().unwrap().to_owned(), unit[1].clone())).collect();
            // It's given the trays by themselves, which the units have too
            let felt: Vec<_> = case.given(1).as_object()?.iter().collect();
            let mut bits = 0;
            for (slot, tray) in &felt {
                let (unit, tray_id) = slot.split_once('-')?;
                let first = ams_of(unit, found[unit].as_object()?).and_then(Ams::first_bit);
                let unit = unit.parse::<i64>().ok()?;
                let first = first.unwrap_or(if unit >= 128 { 16 + unit - 128 } else { 4 * unit });
                let at = first + tray_id.parse::<i64>().ok()?;
                if tray["loaded"] == true || tray["present"] == true {
                    bits |= rules::loose::bit(at);
                }
            }
            let mut ams = json!({"ams": found});
            if !felt.is_empty() {
                ams["tray_exist_bits"] = format!("{bits:x}").into();
            }
            let state = known(&json!({"aux": case.given(4), "ams": ams}));
            units(&state.view(model(case.given(2)), picked(case.given(3)), true).units)
        }
        "printer.view_zone" => {
            let unit = json!({"info": "6", "zone_info": [case.given(0), case.given(0)]});
            let view = view_of_unit(&"32".into(), &unit, &Value::Null, Model::H3C, None);
            json!(view.units[0].zones[0])
        }
        "printer.has_dryer" => json!(state().has_dryer()),
        "printer.view_tools" => {
            let mut state = case.given(0).clone();
            if case.given(2) == &json!([]) {
                state["ams"]["ams"] = json!({}); // it's given the units by themselves, and there are none
            }
            json!(known(&state).view(model(case.given(1)), None, case.given(3).as_bool().unwrap_or(true)).tools?)
        }
        "printer.view_job" => json!(state().job()),
        "printer.nozzle" => {
            let (which, size) = (case.given(0).as_str()?, case.given(1));
            let made = case.given(2).as_str()?;
            let code = match made {
                "stainless steel" => "HS00",
                "hardened steel" => "HS01",
                "tungsten carbide" => "HS05",
                _ => "",
            };
            let (model, state) = if which.is_empty() {
                (Model::P2S, json!({"nozzle_diameter": size, "nozzle_type": made.replace(' ', "_")}))
            } else {
                let item = json!({"id": i32::from(which == "main"), "diameter": size, "type": code});
                (Model::X2D, json!({"device": {"nozzle": {"info": [item]}}}))
            };
            json!(known(&state).view(model, None, true).nozzles.first())
        }
        "printer.view_nozzles" => json!(state().view(model(case.given(1)), None, true).nozzles),
        _ => return None,
    })
}

pub fn rack(case: &Case) -> Option<Answer> {
    let state = || known(case.given(0));
    let item = || case.given(0).as_object();
    if case.call() == "tools.merge" {
        let mut rack = object(case.given(0));
        tools::add(&mut rack, case.given(1).as_object()?);
        return Some(case.gives_and_leaves(Value::Null, vec![Value::Object(rack), case.given(1).clone()]));
    }
    gives(match case.call() {
        "tools.merge_outside" => tools::add_outside(Some(case.given(0)), case.given(1).as_array()?),
        "tools.is_changing" => tools::is_changing(&state()).into(),
        "tools.is_moving" => tools::is_moving(&state()).into(),
        "tools.mounted" => json!(tools::mounted(&state())),
        "tools.temperature" => json!(tools::temperature(item()?)),
        "tools.mounted_temperature" => json!(tools::mounted_temperature(&state())),
        "tools.fitted" => json!(tools::fitted_tools(&state(), case.given(1).as_u64()? as u8)),
        "tools.serial_of" => tools::serial_of(item()?).into(),
        "tools.describe" => json!(tools::describe(item()?)),
        "tools.fed_from" => tools::fed_from(item()?, &strings(case.given(1))).unwrap_or_default().into(),
        "tools.tool_of_outside" => tools::tool_of_outside(item()?).into(),
        "tools.view" => {
            let outside = case.given(4).as_object()?.iter();
            let outside = outside.map(|(tool, filament)| {
                let filament = serde_json::from_value(filament.clone()).unwrap();
                (tool.parse().unwrap(), filament)
            });
            let (count, is_printing) = (case.given(1).as_u64()? as u8, case.given(2).as_bool()?);
            json!(tools::view(
                &state(),
                count,
                is_printing,
                &strings(case.given(3)),
                outside.collect::<BTreeMap<_, _>>()
            ))
        }
        _ => return None,
    })
}

pub fn readings(case: &Case) -> Option<Answer> {
    let state = known(case.given(0));
    gives(match case.call() {
        "maintenance.live_readings" => json!(state.readings(model(case.given(1)))),
        "maintenance.health_codes" => json!(state.health_codes()),
        _ => return None,
    })
}

/// Goes through every sequence of reports, as each model of printer.
pub fn reports(recorded: &str) {
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let mut wrong = Vec::new();
    let mut checked = 0;
    for (at, case) in recorded["cases"].as_array().unwrap().iter().enumerate() {
        for answer in case["for"].as_array().unwrap() {
            for which in answer["models"].as_array().unwrap() {
                checked += 1;
                if let Err(difference) = replay(case, answer, model(&which[0]), picked(&which[1])) {
                    wrong.push(format!("line {}, {which}: {difference}", at + 2));
                }
            }
        }
    }
    let shown = wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} of {checked} different:\n{shown}", wrong.len());
    assert!(checked > 1000, "only {checked}");
}

fn replay(case: &Value, answer: &Value, model: Model, picked: Option<Ams>) -> Result<(), String> {
    let mut state = known(&case["known"]);
    let desks = answer["desks"].as_array().unwrap();
    let mut before = &Value::Null;
    for (at, report) in case["reports"].as_array().unwrap().iter().enumerate() {
        state.add(&object(report), model.about().is_partial);
        // Where today's server gives up, there's nothing to compare with
        let Some(desk) = desks.get(at) else { return Ok(()) };
        let desk = if desk.is_null() { before } else { desk };
        before = desk;
        let view = state.view(model, picked, true);
        let feeding: Vec<&str> =
            view.units.iter().flat_map(|unit| &unit.slots).filter(|slot| slot.feeding).map(|slot| &*slot.id).collect();
        for slot in &feeding {
            assert!(state.feeding(model).contains(*slot));
        }
        let mut ours = json!({
            "units": units(&view.units), "feeding": state.feeding(model), "job": view.job, "nozzles": view.nozzles,
            "live": view.live, "codes": state.health_codes(), "dryer": state.has_dryer(),
            "moving": tools::is_moving(&state),
        });
        if let Some(rack) = &view.tools {
            ours["tools"] = json!(rack);
            ours["fitted"] = json!(tools::fitted_tools(&state, model.tools()));
        }
        compare_json(&format!("after report {at}"), desk, &ours)?;
    }
    compare_json("known", &answer["known"], &Value::Object(state.as_json().clone()))
}
