//! Setting up printers, and what follows when one is saved, changed, removed or added again.

use rules::json::Object;
use rules::printers::Printers;
use rules::prints::Doing;
use rules::prints::Loaded;
use rules::setup::{Address, Tried};
use rules::shop::{Effects, Event, File, Next, Shop};
use rules::time::{Moment, Time};
use rules::updates::Here;
use rules::view::guest::GuestState;
use rules::view::state::Site;
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::BTreeSet;

const NOW: f64 = 1_798_600_000.0;
const HOUR: f64 = 3600.0;
const CODE: &str = "12345678";
const SERIAL: &str = "22E8AJ000000000";

thread_local! {
    static NEXT: Cell<u8> = const { Cell::new(1) };
}

fn object(value: Value) -> Object {
    let Value::Object(object) = value else { panic!("{value} should be an object") };
    object
}

fn merged(value: Value, more: Value) -> Value {
    let mut all = object(value);
    all.extend(object(more));
    all.into()
}

/// Something with the clock of these tests.
fn at<T>(now: f64, act: impl FnOnce(&mut Moment) -> T) -> T {
    let mut random = |bytes: &mut [u8]| {
        bytes.fill(NEXT.get());
        NEXT.set(NEXT.get().wrapping_add(1));
    };
    act(&mut Moment { now: Time(now), zone: &jiff::tz::TimeZone::UTC, random: &mut random })
}

fn apply(shop: &mut Shop, event: Event) -> Result<Effects, String> {
    at(NOW, |moment| shop.apply(event, moment))
}

fn p2s() -> Value {
    json!({"model": "P2S", "ip": "192.168.1.20", "serial": SERIAL, "code": CODE})
}

/// An installation with these files, once it's started.
fn shop(files: &[(File, Value)]) -> Shop {
    let mut shop = Shop::default();
    for (file, contents) in files {
        shop.put(*file, Some(contents.clone()), &mut Vec::new());
    }
    apply(&mut shop, Event::Started { was_in_use: false }).unwrap();
    shop
}

fn with_printer(file: Value) -> Shop {
    shop(&[(File::Printers, file)])
}

/// A P2S, a P2S 2 and a P1S called Attic, each with what came with it.
fn three() -> Shop {
    let second = json!({"id": "b2", "name": "P2S 2", "model": "P2S", "ip": "192.168.1.21", "serial": "22E8AJ000000001",
        "code": "22222222", "pin": "pin-2"});
    let attic = json!({"id": "c3", "name": "Attic", "model": "P1S", "ip": "192.168.1.22", "serial": "01P00A000000002",
        "code": "33333333", "pin": "pin-3"});
    let mut shop = with_printer(merged(p2s(), json!({"pin": "pin-1", "more": [second, attic]})));
    for saved in shop.printers.all() {
        let model = saved.model().unwrap();
        apply(&mut shop, Event::ModelChanged { printer: saved.id, model, before: None }).unwrap();
    }
    shop
}

fn reached() -> Option<Tried> {
    Some(Tried::Reached { pin: "fingerprint".to_owned(), status: None })
}

/// As the program does it: what there is to try is tried in between.
fn set(shop: &mut Shop, body: Value, tried: Option<Tried>) -> Result<(Value, Option<Address>), String> {
    let address = shop.to_try(&object(body.clone()))?;
    let tried = address.is_some().then_some(tried).flatten();
    let effects = apply(shop, Event::PrinterSetUp { body: object(body), tried })?;
    Ok((effects.reply.unwrap(), address))
}

fn save(shop: &mut Shop, body: Value) -> Value {
    set(shop, body, reached()).unwrap().0
}

/// Adds one, a P1S unless `body` says otherwise.
fn add(shop: &mut Shop, body: Value) -> String {
    let reply = save(shop, merged(json!({"printer": "new", "model": "P1S"}), body));
    reply["printer"].as_str().unwrap().to_owned()
}

fn remove(shop: &mut Shop, printer: &str) -> Result<Effects, String> {
    apply(shop, Event::RemovePrinter { body: object(json!({"printer": printer})) })
}

fn file(shop: &Shop) -> Value {
    json!(shop.printers.as_json())
}

fn names(shop: &Shop) -> Vec<String> {
    shop.printers.all().into_iter().map(|saved| saved.name).collect()
}

fn state(shop: &Shop) -> Value {
    json!(at(NOW, |moment| shop.state(Site { host: "", has_local_https: false, here: &Here::default() }, moment)))
}

fn guest_state(shop: &Shop) -> Value {
    json!(GuestState::new(
        at(NOW, |moment| shop.state(Site { host: "", has_local_https: false, here: &Here::default() }, moment)),
        |_| false
    ))
}

fn hours(shop: &Shop) -> Vec<f64> {
    state(shop)["printers"].as_array().unwrap().iter().map(|desk| desk["care"]["hours"].as_f64().unwrap()).collect()
}

fn enter(shop: &mut Shop, body: Value) -> Result<Value, String> {
    apply(shop, Event::HoursEntered { body: object(body) }).map(|effects| effects.reply.unwrap())
}

fn parts(shop: &Shop) -> Vec<Value> {
    state(shop)["parts"].as_array().unwrap().clone()
}

/// The names of the parts on a printer.
fn used_by(shop: &Shop, printer: &str) -> Vec<String> {
    let printer = printer.into();
    let mut names: Vec<String> =
        shop.library.parts.iter().filter(|part| part.used(&printer) > 0).map(|part| part.name.clone()).collect();
    names.sort();
    names
}

fn owned(shop: &Shop) -> Vec<(String, i64)> {
    let mut owned: Vec<_> = shop.library.parts.iter().map(|part| (part.name.clone(), part.qty)).collect();
    owned.sort();
    owned
}

/// A print that took this long.
fn printed(hours: f64, more: Value) -> Value {
    let print = json!({"id": "x", "name": "x", "job": "1", "model": "P2S", "started": NOW - 9.0 * HOUR,
        "ended": NOW - 9.0 * HOUR + hours * HOUR, "result": "finished", "used": {}});
    merged(print, more)
}

// ── one printer ──

#[test]
fn a_model_alone() {
    for model in ["P2S", "X2D", "H3C", "P3C"] {
        let mut shop = Shop::default();
        let (reply, tried) = set(&mut shop, json!({"model": model}), None).unwrap();
        assert_eq!(reply, json!({"saved": true, "connected": false, "printer": "first"}));
        assert_eq!((file(&shop), tried), (json!({"model": model}), None));
    }
}

#[test]
fn only_what_is_offered() {
    for model in [json!("X1C"), json!(""), json!(null), json!(["P2S"])] {
        assert_eq!(set(&mut Shop::default(), json!({"model": model}), None).unwrap_err(), "Pick your printer");
    }
}

#[test]
fn connecting() {
    let mut shop = Shop::default();
    let (reply, tried) = set(&mut shop, p2s(), reached()).unwrap();
    assert_eq!(reply, json!({"saved": true, "connected": true, "printer": "first"}));
    assert_eq!(file(&shop), merged(p2s(), json!({"pin": "fingerprint"})));
    let tried = tried.unwrap();
    assert_eq!((&*tried.ip, &*tried.serial, &*tried.code, &*tried.pin), ("192.168.1.20", SERIAL, CODE, ""));
}

#[test]
fn a_failed_try_keeps_the_model_and_the_old_connection() {
    let mut shop = with_printer(merged(p2s(), json!({"pin": "fingerprint"})));
    let problem = "The printer rejected the access code.";
    let failed = || Some(Tried::Failed(problem.to_owned()));
    let (reply, _) = set(&mut shop, merged(p2s(), json!({"code": "00000000"})), failed()).unwrap();
    assert_eq!(reply, json!({"saved": true, "connected": false, "problem": problem, "printer": "first"}));
    assert_eq!(file(&shop)["code"], CODE);
    let mut new = Shop::default();
    set(&mut new, p2s(), failed()).unwrap();
    assert_eq!(file(&new), json!({"model": "P2S"}));
}

#[test]
fn a_change_of_model_or_ams_is_told_once() {
    let mut shop = Shop::default();
    save(&mut shop, json!({"model": "P1S", "ams": "AMS"}));
    let units = |shop: &Shop| -> Vec<Value> {
        parts(shop)
            .into_iter()
            .filter(|part| part["on"] == true && part["name"].as_str().unwrap().starts_with("AMS"))
            .map(|part| part["name"].clone())
            .collect()
    };
    let (before, owned_before) = (units(&shop), owned(&shop));
    assert_eq!(before, ["AMS"]);
    save(&mut shop, json!({"model": "P1S", "ams": "AMS"}));
    assert_eq!(owned(&shop), owned_before);
    save(&mut shop, json!({"model": "P1S", "ams": "AMS 2 Pro"}));
    assert_eq!((units(&shop), &file(&shop)["ams"]), (vec!["AMS 2 Pro".into()], &json!("AMS 2 Pro")));
    assert_eq!(set(&mut shop, json!({"model": "P1S", "ams": "AMS lite"}), None).unwrap_err(), "Pick your AMS");
}

#[test]
fn an_ams_that_the_new_model_cant_take_is_dropped() {
    let mut shop = with_printer(json!({"model": "P1S", "ams": "AMS"}));
    save(&mut shop, json!({"model": "P2S"}));
    assert_eq!(file(&shop)["ams"], "AMS");
    let mut shop = with_printer(json!({"model": "P1S", "ams": "AMS lite"}));
    save(&mut shop, json!({"model": "P2S"}));
    assert_eq!(file(&shop), json!({"model": "P2S"}));
}

#[test]
fn a_full_status_is_taken_over() {
    let status = object(json!({"gcode_state": "IDLE", "ams": {}}));
    let mut shop = Shop::default();
    set(&mut shop, p2s(), Some(Tried::Reached { pin: "pin".to_owned(), status: Some(status.clone()) })).unwrap();
    let following = &shop.followed[&"first".into()];
    assert_eq!(following.known.get("gcode_state"), status.get("gcode_state"));
    // So it isn't asked again right away
    assert_eq!((&*following.known_of, following.asked), (SERIAL, Time(NOW)));
}

#[test]
fn a_serial_number_that_isnt_supported_saves_nothing() {
    let mut shop = Shop::default();
    let refused = set(&mut shop, merged(p2s(), json!({"serial": "00M00A000000000"})), reached()).unwrap_err();
    assert_eq!(
        refused,
        "That serial number is another printer. printshop supports only the P2S, P1S, A1, A1 mini, X2D, H3C and P3C so far."
    );
    assert!(
        set(&mut shop, merged(p2s(), json!({"serial": "22E8 AJ"})), None).unwrap_err().starts_with("Check the serial")
    );
    assert_eq!(file(&shop), json!({}));
}

#[test]
fn the_wrong_model_is_never_left_picked() {
    let cases = [("P2S", "01P00A000000000", "P1S"), ("P1S", SERIAL, "P2S"), ("P2S", "32X00A000000000", "H3C")];
    for (picked, serial, found) in cases {
        let mut shop = with_printer(json!({"model": picked}));
        let body = merged(p2s(), json!({"model": picked, "serial": serial, "ams": "AMS 2 Pro"}));
        let (reply, tried) = set(&mut shop, body, None).unwrap();
        assert_eq!(reply, json!({"saved": true, "connected": false, "mismatch": found, "printer": "first"}));
        assert_eq!((&file(&shop)["model"], tried), (&json!(found), None));
    }
}

#[test]
fn an_h3c_and_a_p3c_have_an_ams_of_their_own() {
    for (model, serial) in [("H3C", "32X00A000000000"), ("P3C", "33100A000000000")] {
        let mut shop = Shop::default();
        assert_eq!(save(&mut shop, merged(p2s(), json!({"model": model, "serial": serial})))["connected"], true);
        for ams in ["AMS lite", "AMS 3H", "AMS 3P"] {
            assert_eq!(set(&mut shop, json!({"model": model, "ams": ams}), None).unwrap_err(), "Pick your AMS");
        }
    }
}

#[test]
fn only_addresses_at_home() {
    for ip in ["8.8.8.8", "127.0.0.1", "169.254.1.1", "172.32.0.1", "printer.local", "192.168.1", "192.168.1.020", ""] {
        let refused = set(&mut Shop::default(), merged(p2s(), json!({"ip": ip})), None).unwrap_err();
        assert!(refused.starts_with("Check the IP address"), "{ip}: {refused}");
    }
    for ip in ["10.0.0.4", "172.16.0.9", "172.31.255.1", "192.168.0.7"] {
        assert_eq!(save(&mut Shop::default(), merged(p2s(), json!({"ip": ip})))["connected"], true);
    }
}

#[test]
fn an_empty_code_keeps_the_saved_one_for_the_same_device() {
    let mut shop = with_printer(merged(p2s(), json!({"pin": "fingerprint"})));
    let tried = set(&mut shop, merged(p2s(), json!({"ip": "192.168.1.30", "code": ""})), reached()).unwrap().1.unwrap();
    assert_eq!((&*tried.ip, &*tried.code, &*tried.pin), ("192.168.1.30", CODE, "fingerprint"));
    let other = merged(p2s(), json!({"serial": "22E8AJ999999999", "code": ""}));
    assert_eq!(set(&mut shop, other, None).unwrap_err(), "Enter the access code");
}

#[test]
fn secrets_never_come_back() {
    let shop = with_printer(merged(p2s(), json!({"pin": "fingerprint"})));
    let view = json!(shop.printers.view());
    assert_eq!(view[0]["connection"], json!({"ip": "192.168.1.20", "serial": SERIAL, "has_code": true}));
    let all = format!("{view}{}{}", state(&shop), guest_state(&shop));
    assert!(!all.contains(CODE) && !all.contains("fingerprint"));
}

// ── one that was saved as another model ──

/// An H3C that was connected before printshop knew what one is, and was saved as a P2S.
fn mistaken() -> Value {
    merged(p2s(), json!({"serial": "32X00A000000000", "ams": "AMS 2 Pro", "pin": "fingerprint"}))
}

#[test]
fn switching_keeps_the_connection_and_corrects_the_past_prints() {
    let mut shop = shop(&[(File::Printers, mistaken()), (File::Prints, json!([printed(1.0, json!({}))]))]);
    assert_eq!(state(&shop)["printers"][0]["found"], "H3C");
    assert_eq!(guest_state(&shop)["printers"][0].get("found"), None);
    let reply = save(&mut shop, json!({"model": "H3C"}));
    assert_eq!(reply, json!({"saved": true, "connected": false, "printer": "first"}));
    let kept = file(&shop);
    for field in ["ip", "serial", "code", "pin"] {
        assert_eq!(kept[field], mistaken()[field]);
    }
    assert_eq!((&kept["model"], &*shop.prints.0[0].model), (&json!("H3C"), "H3C"));
    assert_eq!(state(&shop)["printers"][0].get("found"), None);
}

#[test]
fn past_prints_stay_where_there_was_a_real_one_of_the_other_model() {
    let real = json!({"1": {"start": 1000, "end": 4600, "ok": true, "serial": "22E8AJ999999999"}});
    let files = [(File::Printers, mistaken()), (File::Prints, json!([printed(1.0, json!({}))])), (File::History, real)];
    let mut shop = shop(&files);
    save(&mut shop, json!({"model": "H3C"}));
    assert_eq!(shop.prints.0[0].model, "P2S");
}

#[test]
fn a_new_printer_is_not_a_correction() {
    let mut shop = shop(&[(File::Printers, p2s()), (File::Prints, json!([printed(1.0, json!({}))]))]);
    save(&mut shop, json!({"model": "H3C"}));
    save(&mut shop, merged(mistaken(), json!({"model": "H3C"})));
    assert_eq!(shop.prints.0[0].model, "P2S");
}

// ── several ──

fn attic() -> Value {
    json!({"ip": "192.168.1.22", "serial": "01P00A000000002", "code": "33333333"})
}

#[test]
fn the_first_is_left_alone() {
    let mut shop = with_printer(p2s());
    let effects = at(NOW, |moment| {
        let body = object(merged(json!({"printer": "new", "model": "P1S"}), attic()));
        shop.apply(Event::PrinterSetUp { body, tried: reached() }, moment).unwrap()
    });
    let printer = effects.reply.unwrap()["printer"].as_str().unwrap().to_owned();
    assert_eq!(effects.next, [Next::Follow(printer.as_str().into())]);
    assert_eq!(shop.printers.get(&printer.as_str().into()).unwrap().code, "33333333");
    let mut kept = object(file(&shop));
    kept.shift_remove("more");
    assert_eq!(Value::Object(kept), p2s());
}

#[test]
fn two_of_a_kind_are_told_apart() {
    let mut shop = with_printer(p2s());
    let second = add(&mut shop, json!({"model": "P2S"}));
    add(&mut shop, json!({"model": "P2S"}));
    assert_eq!(names(&shop), ["P2S", "P2S 2", "P2S 3"]);
    save(&mut shop, json!({"printer": second, "model": "P1S"}));
    assert_eq!(names(&shop), ["P2S", "P1S", "P2S 3"]);
    apply(&mut shop, Event::RenamePrinter { body: object(json!({"printer": second, "name": "Shed"})) }).unwrap();
    save(&mut shop, json!({"printer": second, "model": "P2S"}));
    assert_eq!(names(&shop), ["P2S", "Shed", "P2S 3"]);
}

#[test]
fn one_that_is_already_set_up_is_refused_by_name() {
    let mut shop = with_printer(p2s());
    let refused = set(&mut shop, merged(p2s(), json!({"printer": "new"})), None).unwrap_err();
    assert_eq!((&*refused, names(&shop)), ("That's your P2S, which is already set up", vec!["P2S".to_owned()]));
}

#[test]
fn adding_another_model_than_was_picked() {
    let mut shop = with_printer(p2s());
    let body =
        json!({"printer": "new", "model": "P1S", "ip": "192.168.1.21", "serial": "22E8AJ000000001", "code": "1"});
    assert_eq!(save(&mut shop, body)["mismatch"], "P2S");
    assert_eq!(names(&shop), ["P2S", "P2S 2"]);
}

#[test]
fn trying_again_doesnt_add_another() {
    let mut shop = with_printer(p2s());
    let body = merged(json!({"printer": "new", "model": "P1S"}), attic());
    let failed = Some(Tried::Failed("No status arrived".to_owned()));
    let (reply, _) = set(&mut shop, body.clone(), failed).unwrap();
    let again = save(&mut shop, merged(body, json!({"printer": reply["printer"]})));
    assert_eq!((again["connected"] == true, &again["printer"]), (true, &reply["printer"]));
    assert_eq!(names(&shop).len(), 2);
}

#[test]
fn names_that_can_be_given() {
    let mut shop = three();
    let mut rename = |printer: &str, name: &str| {
        apply(&mut shop, Event::RenamePrinter { body: object(json!({"printer": printer, "name": name})) })
    };
    let long = "x".repeat(31);
    let refused = [
        ("first", "  ", "Give the printer a name"),
        ("first", &*long, "Use a name of up to 30 characters"),
        ("first", "p2s 2", "You already have a printer called p2s 2"),
        ("first", "attic", "You already have a printer called attic"),
        ("gone", "x", "That printer is no longer set up"),
    ];
    for (printer, name, problem) in refused {
        assert_eq!(rename(printer, name).unwrap_err(), problem);
    }
    rename("c3", " Shed \n one ").unwrap();
    // Its own, written otherwise
    assert_eq!(rename("b2", "p2s 2").unwrap().next, []);
    assert_eq!(names(&shop), ["P2S", "p2s 2", "Shed one"]);
    assert_eq!(shop.printers.get(&"c3".into()).unwrap().code, "33333333");
}

#[test]
fn every_print_is_kept() {
    let mut shop = three();
    let model = shop.model_of(&"first".into());
    for number in 0..600 {
        let doing = Doing { stage: "RUNNING".to_owned(), name: "old".to_owned(), job: number.to_string() };
        at(NOW, |moment| shop.prints.track(&doing, &Loaded::default(), model, &"first".into(), moment));
    }
    assert_eq!(shop.prints.0.len(), 600);
}

#[test]
fn removing_loses_nothing_but_the_connection() {
    let mut shop = three();
    let doing = Doing { stage: "RUNNING".to_owned(), name: "ears".to_owned(), job: "1".to_owned() };
    let model = shop.model_of(&"b2".into());
    at(NOW, |moment| shop.prints.track(&doing, &Loaded::default(), model, &"b2".into(), moment));
    apply(&mut shop, Event::CareDone { body: object(json!({"printer": "b2", "task": "xy"})) }).unwrap();
    let (had, first) = (owned(&shop), used_by(&shop, "first"));
    assert!(!used_by(&shop, "b2").is_empty());
    let effects = remove(&mut shop, "b2").unwrap();
    assert_eq!(effects.save, BTreeSet::from([File::Printers, File::Library, File::Prints]));
    assert_eq!(effects.next, [Next::StopFollowing("b2".into()), Next::ReadFolder]);
    assert_eq!(names(&shop), ["P2S", "Attic"]);
    assert_eq!((owned(&shop), used_by(&shop, "b2"), used_by(&shop, "first")), (had, vec![], first));
    assert!(shop.care.write()["printers"]["b2"]["done"]["xy"].is_object());
    assert_eq!((&*shop.prints.0[0].result, shop.prints.0[0].ended), ("unknown", Some(Time(NOW))));
    let file = file(&shop).to_string();
    assert!(!["22222222", "pin-2", "192.168.1.21"].iter().any(|secret| file.contains(secret)));
    let shown = format!("{}{}{}", state(&shop), guest_state(&shop), json!(shop.printers.view()));
    assert!(!shown.contains("22E8AJ000000001"));
    assert_eq!(remove(&mut shop, "b2").unwrap_err(), "That printer is no longer set up");
}

const SECOND: &str = "22E8AJ000000001";

fn second() -> Value {
    json!({"ip": "192.168.1.21", "serial": SECOND, "code": "9"})
}

#[test]
fn it_comes_back_as_it_was() {
    let mut shop = three();
    let (had, everything) = (used_by(&shop, "b2"), owned(&shop));
    remove(&mut shop, "b2").unwrap();
    // As the page does it: the model, then the connection
    assert_eq!(add(&mut shop, json!({"model": "P2S"})), "b2");
    let reply = save(&mut shop, merged(json!({"printer": "b2", "model": "P2S"}), second()));
    assert_eq!((&reply["printer"], &reply["connected"]), (&json!("b2"), &json!(true)));
    assert_eq!((used_by(&shop, "b2"), owned(&shop)), (had, everything));
    assert_eq!(names(&shop), ["P2S", "Attic", "P2S 2"]);
    let file = file(&shop).to_string();
    assert!(!file.contains("known") && !file.contains("removed"));
    assert!(!json!(parts(&shop)).to_string().contains("was_with"));
}

#[test]
fn one_of_the_same_model_that_is_another() {
    let mut shop = three();
    remove(&mut shop, "b2").unwrap();
    assert_eq!(add(&mut shop, json!({"model": "P2S"})), "b2");
    let other =
        json!({"printer": "b2", "model": "P2S", "ip": "192.168.1.40", "serial": "22E8AJ000000009", "code": "1"});
    // It may be a slip, so nothing changes yet
    let failed = Some(Tried::Failed("No status arrived".to_owned()));
    assert_eq!(set(&mut shop, other.clone(), failed).unwrap().0["printer"], "b2");
    let new = save(&mut shop, other)["printer"].as_str().unwrap().to_owned();
    assert!(!["first", "b2", "c3"].contains(&&*new));
    assert_eq!(names(&shop), ["P2S", "Attic", "P2S 2"]);
    let removed: Vec<_> = shop.printers.removed().into_iter().map(|saved| saved.id.to_string()).collect();
    assert_eq!(removed, ["b2"]);
    assert_eq!(add(&mut shop, merged(second(), json!({"model": "P2S"}))), "b2");
}

#[test]
fn the_first_can_go_too() {
    let mut shop = three();
    let second = shop.printers.get(&"b2".into());
    remove(&mut shop, "first").unwrap();
    assert_eq!((names(&shop), shop.printers.get(&"b2".into())), (vec!["P2S 2".to_owned(), "Attic".to_owned()], second));
    let new = add(&mut shop, json!({"model": "A1 mini", "ams": "AMS lite"}));
    assert!(!["first", "b2", "c3"].contains(&&*new));
    assert_eq!(add(&mut shop, json!({"model": "P2S"})), "first");
    assert_eq!(names(&shop)[0], "P2S");
}

#[test]
fn all_of_them_can_go() {
    let mut shop = three();
    for printer in ["first", "b2", "c3"] {
        remove(&mut shop, printer).unwrap();
    }
    assert_eq!((names(&shop).len(), &state(&shop)["printers"]), (0, &json!([])));
    // Not the P2S's things
    assert_ne!(add(&mut shop, json!({"model": "A1 mini", "ams": "AMS lite"})), "first");
    assert_eq!(remove(&mut shop, "first").unwrap_err(), "That printer is no longer set up");
}

#[test]
fn a_removed_printers_prints_are_no_other_printers_hours() {
    let past = |serial: &str| json!({"start": 1000, "end": 4600, "ok": true, "serial": serial});
    let log = printed(1.0, json!({"started": 90000, "ended": 93600, "printer": "b2", "job": "9"}));
    let mut shop = three();
    shop.put(File::History, Some(json!({"1": past(SECOND), "2": past(SERIAL)})), &mut vec![]);
    shop.put(File::Prints, Some(json!([log])), &mut vec![]);
    for gone in ["b2", "c3"] {
        remove(&mut shop, gone).unwrap();
        assert_eq!(state(&shop)["printers"][0]["care"]["prints"], 1);
    }
}

#[test]
fn the_accounts_prints_go_to_the_printer_that_made_them() {
    let serials = [SERIAL, SECOND, "22E8AJ999999999", "01P00A000000002", ""];
    let past = |serial: &str| json!({"start": 1000, "end": 4600, "ok": true, "serial": serial});
    let history: Object = serials.iter().enumerate().map(|(n, serial)| (n.to_string(), past(serial))).collect();
    let mut shop = three();
    shop.put(File::History, Some(history.into()), &mut vec![]);
    let prints = |shop: &Shop| -> Vec<Value> {
        state(shop)["printers"].as_array().unwrap().iter().map(|desk| desk["care"]["prints"].clone()).collect()
    };
    assert_eq!(prints(&shop), [1, 1, 1]);
    // Not connected, so the serial numbers say less
    let more = json!([{"id": "b2", "model": "P2S"}, {"id": "c3", "model": "P1S", "serial": "01P00A000000002"}]);
    shop.printers = Printers::from(object(json!({"model": "P2S", "more": more})));
    assert_eq!(prints(&shop), [4, 0, 1]);
}

#[test]
fn what_another_printer_uses_by_now_stays_there() {
    let mut shop = three();
    let (first, second) = ("first".into(), "b2".into());
    let is_its = |part: &&mut rules::parts::Part| part.kind == rules::parts::Kind::Plate && part.used(&second) > 0;
    let plate = shop.library.parts.iter_mut().find(is_its).unwrap();
    plate.qty = 1;
    plate.take_off(&first);
    let id = plate.id.clone();
    remove(&mut shop, "b2").unwrap();
    let find = |shop: &mut Shop| shop.library.parts.iter().position(|part| part.id == id).unwrap();
    let at = find(&mut shop);
    shop.library.parts[at].put_on(&first, None);
    add(&mut shop, json!({"model": "P2S"}));
    let at = find(&mut shop);
    assert_eq!((shop.library.parts[at].used(&first), shop.library.parts[at].used(&second)), (1, 0));
}

// ── the hours on a printer's screen ──

#[test]
fn typing_and_clearing_hours() {
    let mut shop = shop(&[(File::Printers, p2s()), (File::Prints, json!([printed(2.0, json!({}))]))]);
    assert_eq!(enter(&mut shop, json!({"printer": "first", "hours": "968 h"})), Ok(json!({"saved": true})));
    assert_eq!(hours(&shop), [968.0]);
    for odd in [json!({"hours": "x"}), json!({"hours": "1,234"}), json!({"hours": null}), json!({})] {
        assert!(enter(&mut shop, odd).is_err());
    }
    assert_eq!(hours(&shop), [968.0]);
    enter(&mut shop, json!({"hours": ""})).unwrap();
    assert_eq!(hours(&shop), [2.0]);
}

#[test]
fn less_than_is_known_has_to_be_meant() {
    let mut shop = shop(&[(File::Printers, p2s()), (File::Prints, json!([printed(5.0, json!({}))]))]);
    assert_eq!(enter(&mut shop, json!({"hours": "3"})), Ok(json!({"saved": false, "known": 5.0})));
    assert_eq!(hours(&shop), [5.0]);
    assert_eq!(enter(&mut shop, json!({"hours": "3", "sure": true})), Ok(json!({"saved": true})));
    assert_eq!(hours(&shop), [3.0]);
    assert_eq!(enter(&mut shop, json!({"hours": "5"})), Ok(json!({"saved": true})));
}

/// A P2S with these prints in the account, each so many hours ago and so long, and a screen that said 968 ten hours ago.
fn read_ten_hours_ago(account: &[(f64, f64)], log: Value) -> Shop {
    let past = |(ago, hours): &(f64, f64)| {
        let start = NOW - ago * HOUR;
        json!({"start": start, "end": start + hours * HOUR, "ok": true, "serial": SERIAL})
    };
    let history: Object = account.iter().enumerate().map(|(n, print)| (n.to_string(), past(print))).collect();
    let mut shop = shop(&[(File::Printers, p2s()), (File::History, history.into()), (File::Prints, log)]);
    shop.care.set_reading(
        &"first".into(),
        SERIAL,
        shop.model_of(&"first".into()),
        Some(968.0),
        Time(NOW - 10.0 * HOUR),
    );
    shop
}

#[test]
fn older_prints_that_come_in_later_add_nothing_to_a_reading() {
    let shop = read_ten_hours_ago(&[(600.0, 100.0), (300.0, 200.0), (6.0, 4.0)], json!([]));
    let care = &state(&shop)["printers"][0]["care"];
    assert_eq!((&care["hours"], &care["known"], &care["prints"]), (&json!(972.0), &json!(304.0), &json!(3)));
}

#[test]
fn a_print_in_the_log_and_the_account_counts_once() {
    let logged = printed(2.0, json!({"started": NOW - 8.0 * HOUR, "ended": NOW - 6.0 * HOUR}));
    assert_eq!(hours(&read_ten_hours_ago(&[(8.0, 2.0)], json!([logged]))), [970.0]);
}

#[test]
fn a_print_across_a_reading_counts_from_there() {
    let log = |ended: Value| json!([printed(0.0, json!({"started": NOW - 13.0 * HOUR, "ended": ended}))]);
    assert_eq!(hours(&read_ten_hours_ago(&[], log(json!(null)))), [978.0]);
    assert_eq!(hours(&read_ten_hours_ago(&[], log(json!(NOW - 8.0 * HOUR)))), [970.0]);
    assert_eq!(hours(&read_ten_hours_ago(&[(13.0, 5.0)], json!([]))), [970.0]);
}

#[test]
fn the_axes_need_care_sooner_with_more_printing() {
    let every = |shop: &Shop| {
        let tasks = state(shop)["printers"][0]["care"]["tasks"].as_array().unwrap().clone();
        tasks.into_iter().find(|task| task["id"] == "xy").unwrap()["every"].as_str().unwrap().to_owned()
    };
    assert!(every(&with_printer(p2s())).starts_with("3 months "));
    let daily: Vec<(f64, f64)> = (1..=20).map(|day| (f64::from(day) * 24.0, 6.0)).collect();
    assert!(every(&read_ten_hours_ago(&daily, json!([]))).starts_with("month "));
}

#[test]
fn hours_entered_before_connecting_are_that_machines() {
    let mut shop = with_printer(p2s());
    let printer = add(&mut shop, json!({}));
    enter(&mut shop, json!({"printer": "first", "hours": "968"})).unwrap();
    enter(&mut shop, json!({"printer": printer, "hours": 12})).unwrap();
    assert_eq!(enter(&mut shop, json!({"hours": "5"})).unwrap_err(), "Pick a printer");
    let body = merged(json!({"printer": printer, "model": "P1S"}), attic());
    save(&mut shop, body.clone());
    assert_eq!(hours(&shop), [968.0, 12.0]);
    // Another one, which didn't print those
    save(&mut shop, merged(body.clone(), json!({"serial": "01P00A000000009"})));
    assert_eq!(hours(&shop), [968.0, 0.0]);
    save(&mut shop, body);
    assert_eq!(hours(&shop), [968.0, 12.0]);
}

#[test]
fn hours_stay_with_a_printer_that_was_saved_as_another_model() {
    let mut shop = with_printer(mistaken());
    enter(&mut shop, json!({"hours": "968"})).unwrap();
    save(&mut shop, json!({"model": "H3C"}));
    assert_eq!(hours(&shop), [968.0]);
}

#[test]
fn hours_of_a_printer_that_was_removed_and_added_again() {
    let mut shop = with_printer(p2s());
    let printer = add(&mut shop, attic());
    enter(&mut shop, json!({"printer": printer, "hours": "12"})).unwrap();
    remove(&mut shop, &printer).unwrap();
    assert_eq!(add(&mut shop, json!({})), printer);
    assert_eq!(hours(&shop), [0.0, 12.0]);
    save(&mut shop, merged(json!({"printer": printer, "model": "P1S"}), attic()));
    assert_eq!(hours(&shop), [0.0, 12.0]);
}

#[test]
fn guests_get_the_hours_but_not_where_they_come_from() {
    let mut shop = with_printer(p2s());
    enter(&mut shop, json!({"hours": "968"})).unwrap();
    let care = &guest_state(&shop)["printers"][0]["care"];
    assert_eq!((&care["hours"], &care["reading"]), (&json!(968.0), &json!({"at": NOW})));
    assert_eq!(care.get("known"), None);
    assert_eq!(state(&shop)["printers"][0]["care"]["known"], 0.0);
}

// ── parts and upkeep ──

#[test]
fn the_starter_kit_waits_for_a_printer() {
    let kit = || Event::PartChanged { change: rules::parts::edit::PartChange::StarterKit, body: Object::new() };
    let refused = apply(&mut Shop::default(), kit()).unwrap_err();
    assert_eq!(refused, "Set up your printer first, so printshop knows what came with it");
    let mut shop = with_printer(p2s());
    assert_eq!(apply(&mut shop, kit()).unwrap().save, BTreeSet::from([File::Library]));
    assert!(!used_by(&shop, "first").is_empty());
}

#[test]
fn a_job_is_done_for_one_printer() {
    let mut shop = three();
    let done = |shop: &mut Shop, body: Value| apply(shop, Event::CareDone { body: object(body) });
    assert_eq!(done(&mut shop, json!({"printer": "b2", "task": "xy"})).unwrap().save, BTreeSet::from([File::Care]));
    assert_eq!(done(&mut shop, json!({"printer": "b2", "task": "?"})).unwrap_err(), "Unknown task");
    assert_eq!(done(&mut shop, json!({"task": "xy"})).unwrap_err(), "Pick a printer");
    let last = |at: usize| {
        let tasks = state(&shop)["printers"][at]["care"]["tasks"].as_array().unwrap().clone();
        tasks.into_iter().find(|task| task["id"] == "xy").unwrap()["last"].clone()
    };
    assert_eq!((last(0), last(1)), (json!(0.0), json!(NOW)));
}

#[test]
fn an_ams_thats_part_of_the_printer_is_no_accessory() {
    let mut shop = with_printer(merged(mistaken(), json!({"model": "H3C", "ams": ""})));
    let connection =
        rules::shop::Connection::Made { serial: "32X00A000000000".to_owned(), pin: "fingerprint".to_owned() };
    apply(&mut shop, Event::PrinterConnection { printer: "first".into(), connection }).unwrap();
    let units =
        json!([{"id": "33", "info": "240002007", "tray": [{"id": "0"}]}, {"id": "0", "info": "1003", "tray": []}]);
    let report = object(json!({"ams": {"ams": units, "tray_exist_bits": "0"}, "gcode_state": "IDLE"}));
    apply(&mut shop, Event::PrinterReported { printer: "first".into(), report }).unwrap();
    let names: Vec<Value> = parts(&shop).into_iter().map(|part| part["name"].clone()).collect();
    assert_eq!(names, ["AMS 2 Pro"]);
    let shown = state(&shop)["printers"][0]["printer"].clone();
    assert_eq!((shown["units"].as_array().unwrap().len(), shown["tools"].as_array().unwrap().len()), (2, 9));
    // Others have no tools to show
    let mut plain = with_printer(p2s());
    let report = object(json!({"gcode_state": "IDLE", "device": {"nozzle": {"exist": 1, "info": []}}}));
    let connection = rules::shop::Connection::Made { serial: SERIAL.to_owned(), pin: "fingerprint".to_owned() };
    apply(&mut plain, Event::PrinterConnection { printer: "first".into(), connection }).unwrap();
    apply(&mut plain, Event::PrinterReported { printer: "first".into(), report }).unwrap();
    assert_eq!(state(&plain)["printers"][0]["printer"].get("tools"), None);
}
