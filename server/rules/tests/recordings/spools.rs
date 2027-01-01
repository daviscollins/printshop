//! Spools, slots, the printers they're in, and the desk that shows them.

use super::{Answer, Case, gives, same_fields};
use rules::ids::{PrinterId, SpoolId};
use rules::json::Object;
use rules::models::Model;
use rules::printers::following::{Following, Status, latest_places};
use rules::printers::{Asked, Printers, Saved};
use rules::record::Field;
use rules::shop::{Event, File, Shop};
use rules::spools::sync::{Sighting, Source};
use rules::spools::{Library, Spool, clean_tag, cloud, look, slot_key, tray_key};
use rules::time::{Moment, Time};
use rules::updates::Here;
use rules::view::guest::GuestState;
use rules::view::printer::{Filament, Tray};
use rules::view::projects::GuestFiles;
use rules::view::state::{Loaded, Site, view_spool};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const ELSEWHERE: &str = "00000000000000000000000000000000";

fn object(value: &Value) -> Object {
    value.as_object().cloned().unwrap_or_default()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn texts(value: &Value) -> Vec<String> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

fn library(value: &Value) -> Library {
    <Library as Field>::read(value).unwrap()
}

fn spool(value: &Value) -> Spool {
    <Spool as Field>::read(value).unwrap()
}

/// The first is what it is when it isn't said.
fn printer(value: &Value) -> PrinterId {
    value.as_str().map_or_else(PrinterId::first, PrinterId::new)
}

/// A tray as today's server has it between reading a report and using it.
fn tray(value: &Value) -> Tray {
    match value["loaded"].as_bool() {
        Some(true) => Tray::Loaded(Filament {
            rfid: text(&value["rfid"]).to_owned(),
            kind: text(&value["type"]).to_owned(),
            line: text(&value["line"]).to_owned(),
            color: text(&value["color"]).to_owned(),
            hex: texts(&value["hex"]),
            clear: value["clear"] == true,
            total: value["total"].as_f64(),
            left: value["left"].as_f64(),
        }),
        _ if value["present"] == true => Tray::Unnamed,
        _ => Tray::Empty,
    }
}

fn trays(value: &Value) -> BTreeMap<String, Tray> {
    value.as_object().into_iter().flatten().map(|(slot, there)| (slot.clone(), tray(there))).collect()
}

/// What a function that gets the library changes in it.
fn of_library(case: &Case, moment: &mut Moment) -> Option<Answer> {
    let mut library = library(&case.of()["library"]);
    let body = object(case.given(0));
    let done = match case.call() {
        "library.edit" => library.edit(&body, moment).map(|id| json!({"id": id})),
        "library.use" => library.take_off(&body, moment).map(|()| Value::Null),
        "library.finish" => library.finish(&body, moment),
        "library.reopen" => library.reopen(&body, moment).map(|()| Value::Null),
        "library.delete" => {
            library.delete(&body);
            Ok(Value::Null)
        }
        "library.assign_slot" => {
            let body = object(&json!({"slot": case.given(0), "spool": case.given(1)}));
            let trays = BTreeMap::from([(text(case.given(0)).to_owned(), tray(case.given(2)))]);
            library.assign(&body, &trays, &printer(case.given(3)), moment).map(|()| Value::Null)
        }
        "library.owned" => {
            let (have, coming) = library.owned(text(case.given(0)), text(case.given(1)), &texts(case.given(2)));
            Ok(json!({"have": have, "coming": coming}))
        }
        _ => return None,
    };
    let left = done.is_ok().then(|| json!({"library": library.write()}));
    Some(Answer { gives: done, left })
}

/// What a function that's given the library changes in it.
fn of_given(case: &Case, moment: &mut Moment) -> Option<Answer> {
    let mut library = library(&case.given(0)["library"]);
    let gives = match case.call() {
        "spool_sync.from_printer" => {
            library.follow(&trays(case.given(1)), &printer(case.given(2)), moment);
            Value::Null
        }
        "spool_sync.ran_out" => {
            let spools: Vec<_> = texts(case.given(1)).into_iter().map(SpoolId::new).collect();
            library.ran_out(&spools, moment);
            Value::Null
        }
        "spool_sync.restore_deleted" => {
            library.restore(text(case.given(1)), &trays(case.given(2)), &printer(case.given(3)), moment);
            Value::Null
        }
        "spool_sync.from_cloud" => {
            let entries: Vec<Object> = case.given(1).as_array()?.iter().map(object).collect();
            library.follow_account(&entries, &saved(case.given(2)), moment);
            Value::Null
        }
        "spool_sync.merge_spools" => {
            let at = |of: &Value| library.spools.iter().position(|spool| spool.id.as_str() == text(&of["id"])).unwrap();
            let (keep, extra) = (at(case.given(1)), at(case.given(2)));
            let kept = library.merge(keep, extra);
            let left = vec![library.spools[kept].write().into(), case.given(2).clone()];
            let library = vec![json!({"library": library.write()})];
            return Some(case.gives_and_leaves(Value::Null, [library, left].concat()));
        }
        "spool_sync.find_twin" => {
            let source = if case.named("from_cloud") == true { Source::Cloud } else { Source::Printer };
            let (line, color, hex) = (text(case.given(1)), text(case.given(2)), texts(case.given(3)));
            let sighting = Sighting { line, color, hex: &hex, left: case.given(4).as_f64(), source };
            library.twin_of(&sighting).map_or(Value::Null, |at| library.spools[at].write().into())
        }
        _ => return None,
    };
    let mut left = case.all_given();
    left[0] = json!({"library": library.write()});
    Some(case.gives_and_leaves(gives, left))
}

/// The printers that are set up, in the way today's server lists them.
fn saved(printers: &Value) -> Vec<Saved> {
    printers.as_array().into_iter().flatten().map(|printer| <Saved as Field>::read(printer).unwrap()).collect()
}

/// What a function that's given a spool changes in it.
fn of_spool(case: &Case, moment: &Moment) -> Option<Answer> {
    if !["library.mark", "library.unfinish", "spool_sync.take_reading"].iter().any(|name| case.call().starts_with(name))
    {
        return None;
    }
    let mut spool = spool(case.given(0));
    let mut gives = Value::Null;
    match case.call() {
        "library.mark_open" => spool.open(&moment.today()),
        "library.mark_finished" => spool.finish(&moment.today()),
        "library.unfinish" => spool.unfinish(),
        _ => {
            let source = if case.given(1) == "cloud" { Source::Cloud } else { Source::Printer };
            gives = spool.take_reading(source, case.given(2).as_f64(), case.given(3) == true).into();
        }
    }
    let mut left = case.all_given();
    left[0] = spool.write().into();
    Some(case.gives_and_leaves(gives, left))
}

pub fn spools(case: &Case) -> Option<Answer> {
    let given = |at| case.given(at);
    let answer = case.at_its_time(|moment| {
        if case.of().is_object() {
            of_library(case, moment)
        } else if case.given(0)["library"].is_object() {
            of_given(case, moment)
        } else {
            of_spool(case, moment)
        }
    });
    if answer.is_some() {
        return answer;
    }
    gives(match case.call() {
        "library.clean_look" => return Some(Answer { gives: look::clean(given(0)).map(Value::from), left: None }),
        "library.kind_of" => spool(given(0)).filament().into(),
        "library.same_filament" => spool(given(0)).is_bambus(text(given(1)), text(given(2)), &texts(given(3))).into(),
        "library.slot_key" => slot_key(&printer(given(0)), text(given(1))).into(),
        "library.tray_key" => tray_key(tray(given(0)).filament()).into(),
        "spool_sync.clean_tag" => clean_tag(Some(given(0))).into(),
        "spool_sync.is_see_through" => cloud::is_see_through(&object(given(0))).into(),
        "spool_sync.slot_of" => cloud::slot_of(&object(given(0)), &saved(given(1))).into(),
        "spool_sync.describe_entry" => {
            let cloud::Described { brand, line, kind, hex, known } = cloud::describe(&object(given(0)));
            json!([{"brand": brand, "line": line, "type": kind, "hex": hex}, known])
        }
        "spool_sync.last_seen_in" => json!(spool(given(0)).seen_in),
        "state.find_loaded" => {
            let Tray::Loaded(mut filament) = tray(given(0)) else { panic!("it's only asked of what's loaded") };
            filament.rfid = text(given(1)).to_owned();
            json!(library(given(2)).in_slot(text(&given(0)["id"]), &filament, &printer(given(3))))
        }
        "state.view_spool" => {
            let loaded = given(1)
                .as_array()
                .map(|loaded| Loaded { label: text(&loaded[0]).to_owned(), printer: printer(&loaded[1]) });
            let look = Some(given(3)).filter(|look| !look.is_null());
            json!(view_spool(&spool(given(0)), loaded.as_ref(), given(2) == true, look))
        }
        "state.latest_places" => {
            let listed: Vec<_> =
                given(0).as_array()?.iter().map(|one| (printer(&one[0]["id"]), says(&one[1]["says"]))).collect();
            if listed.len() < 2 { json!({}) } else { json!(latest_places(listed.iter().map(|(id, says)| (id, says)))) }
        }
        _ => return None,
    })
}

/// What was kept of a printer that's followed.
fn says(says: &Value) -> Following {
    let appeared = says["appeared"].as_object().into_iter().flatten();
    Following {
        status: match text(&says["status"]) {
            "off" => Status::Off,
            "connecting" => Status::Connecting,
            "online" => Status::Online,
            "offline" => Status::Offline,
            _ => Status::Error,
        },
        problem: text(&says["error"]).to_owned(),
        model: Model::named(text(&says["model"])),
        picked: rules::models::Ams::named(text(&says["ams"])),
        last_report: Time(says["last_report"].as_f64().unwrap()),
        known: object(&says["state"]).into(),
        appeared: appeared
            .map(|(slot, at)| (slot.clone(), (text(&at[0]).to_owned(), Time(at[1].as_f64().unwrap()))))
            .collect(),
        ..Following::default()
    }
}

pub fn setup(case: &Case) -> Option<Answer> {
    // The file is recorded as text, since it can also be damaged. Then it counts as if there were none
    let file = &case.of()["printer.json"];
    let read = file.as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
    let mut printers = Printers::from(object(&read.unwrap_or_default()));
    let raw = |saved: Vec<Saved>| saved.iter().map(Saved::write).collect::<Value>();
    let one = || printers.get(&printer(case.given(0)));
    gives(match case.call() {
        "printerfile.all" => raw(printers.all()),
        "printerfile.removed" => raw(printers.removed()),
        "printerfile.get" => one().map_or(json!({}), |saved| saved.write().into()),
        "setup.model" => one().and_then(|saved| saved.model()).map_or("", Model::name).into(),
        "setup.found" => one().and_then(|saved| saved.found()).map_or("", Model::name).into(),
        "setup.view" => json!({"printers": printers.view(), "signed_in": case.of()["signed_in"]}),
        "setup.which" => {
            let may_add = case.given(1) == true || case.named("may_add") == true;
            let asked = printers.asked(&object(case.given(0)), may_add).map(|asked| match asked {
                Asked::Listed(printer) => json!(printer),
                Asked::New => "new".into(),
            });
            return Some(Answer { gives: asked, left: None });
        }
        "setup.migrate" => {
            let was_in_use = file.is_null() && case.of()["was_in_use"] == true;
            let left = if printers.migrate(was_in_use) { json!(printers.as_json()) } else { file.clone() };
            let mut after = case.of().clone();
            after["printer.json"] = left;
            return Some(Answer { gives: Ok(Value::Null), left: Some(after) });
        }
        _ => return None,
    })
}

/// The whole desk, apart from what the account and updates say. The cases in compare/ go through those.
pub fn desk(recorded: &str) {
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let mut wrong = Vec::new();
    for (at, case) in recorded["cases"].as_array().unwrap().iter().enumerate() {
        let compared = match text(&case["call"]) {
            "printer.receive" => receive(&Case(case)),
            "shop.state" => state(&Case(case), false),
            _ => state(&Case(case), true),
        };
        if let Err(difference) = compared {
            wrong.push(format!("line {}, {}: {difference}", at + 2, case["call"]));
        }
    }
    assert!(wrong.is_empty(), "{} different:\n{}", wrong.len(), wrong.join("\n"));
}

/// The files that a recording was made with.
fn shop(of: &Value) -> Shop {
    let file = |name: &str| of[name].as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
    let mut shop = Shop::default();
    for (which, contents) in [
        (File::Library, Some(of["library"].clone())),
        (File::Settings, file("settings.json")),
        (File::Printers, file("printer.json")),
        (File::Care, Some(of["care"].clone())),
        (File::History, Some(of["history"].clone())),
        (File::Prints, Some(of["prints"].clone())),
    ] {
        shop.put(which, contents, &mut Vec::new());
    }
    shop
}

/// A report arrives.
fn receive(case: &Case) -> Result<(), String> {
    let id = printer(&case.of()["id"]);
    let mut shop = shop(case.of());
    // The recording has only the models of the printers
    let models = object(&case.of()["models"]);
    for (printer, model) in &models {
        shop.printers.change(&PrinterId::new(printer.as_str()), |saved| {
            saved.insert("model".to_owned(), model.clone());
        });
    }
    shop.followed.insert(id.clone(), says(&case.of()["says"]));
    let before = shop.clone();
    let report = object(case.given(0));
    let effects = case.at_its_time(|moment| shop.apply(Event::PrinterReported { printer: id.clone(), report }, moment));
    let has_changed = [
        (File::Library, before.library != shop.library),
        (File::Care, before.care.write() != shop.care.write()),
        (File::Prints, before.prints != shop.prints),
    ];
    let has_changed = has_changed.into_iter().filter(|(_, is_so)| *is_so).map(|(file, _)| file);
    assert_eq!(effects.unwrap().save, has_changed.collect());
    let following = &shop.followed[&id];
    let ours = json!({
        "library": shop.library.write(),
        "care": shop.care.write(),
        "prints": shop.prints.write(),
        "says": {
            "status": following.status, "error": following.problem, "last_report": following.last_report.0,
            "state": following.known.as_json(),
            "appeared": following.appeared.iter().map(|(slot, (tag, at))| (slot.clone(), json!([tag, at.0]))).collect::<Object>(),
        },
    });
    let says = ["says.status", "says.error", "says.last_report", "says.state", "says.appeared"];
    same_fields(&case.0["left"], &ours, &[&["library", "care", "prints"][..], &says].concat(), &[])
}

/// The page asks for everything.
fn state(case: &Case, is_guest: bool) -> Result<(), String> {
    let mut shop = shop(case.of());
    for (id, said) in case.of()["printers"].as_object().unwrap() {
        shop.followed.insert(PrinterId::new(id.as_str()), says(said));
    }
    let site = Site { host: "shop.example.test", has_local_https: false, here: &Here::default() };
    let state = case.at_its_time(|moment| shop.state(site, moment));
    let fields = ["low", "settings", "spools", "parts", "printers", "site", "local_https"];
    if is_guest {
        let allowed = GuestFiles::new(shop.view_projects(&[]).as_ref());
        let ours = json!(GuestState::new(state, |print| allowed.may_name(print)));
        same_fields(&case.0["gives"], &ours, &[&fields[..], &["guest", "cloud"]].concat(), &[])
    } else {
        same_fields(&case.0["gives"], &json!(state), &[&fields[..], &["looks"]].concat(), &[])
    }
}

/// A tag that's all zeros is none.
#[test]
fn a_slot_without_a_tag_has_no_tag() {
    let read = Tray::read(&object(&json!({"tray_type": "PLA", "tray_uuid": ELSEWHERE})), None);
    assert_eq!(read.filament().unwrap().rfid, "");
}
