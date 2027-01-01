//! What the log of prints notes about the spools, and a few rules that nothing else goes through.

use jiff::tz::TimeZone;
use rules::ideas::file_name;
use rules::ids::{PrinterId, SpoolId};
use rules::json::Object;
use rules::printers::following::Following;
use rules::prints::{Doing, Fed, Loaded, Prints, Roll, Tracked};
use rules::record::{By, Field};
use rules::shop::{Event, Shop};
use rules::time::{Moment, Time};
use rules::view::projects::web_link;
use serde_json::{Value, json};

const NOW: f64 = 1_800_000_000.0;

fn moment<T>(work: impl FnOnce(&mut Moment) -> T) -> T {
    work(&mut Moment { now: Time(NOW), zone: &TimeZone::UTC, random: &mut |bytes| bytes.fill(7) })
}

fn ids(spools: &[&str]) -> Vec<SpoolId> {
    spools.iter().map(|spool| SpoolId::new(*spool)).collect()
}

fn fed(spool: &str, slot: &str, color: &str) -> Fed {
    let roll = <Roll as Field>::read(&json!({"line": "PLA", "color": color, "hex": []})).unwrap();
    Fed { spool: SpoolId::new(spool), slot: slot.to_owned(), roll, on_edge: false, is_empty: false }
}

#[derive(Default)]
struct Log(Prints);

impl Log {
    fn report(&mut self, stage: &str, job: &str, fed: &[Fed], emptied: &[&str]) -> Tracked {
        let doing = Doing { stage: stage.to_owned(), name: "roller".to_owned(), job: job.to_owned() };
        let emptied = emptied.iter().map(|slot| (*slot).to_owned()).collect();
        let loaded = Loaded { weights: By::default(), fed: fed.to_vec(), emptied };
        moment(|moment| self.0.track(&doing, &loaded, None, &PrinterId::first(), moment))
    }

    fn last(&self) -> &rules::prints::Print {
        self.0.0.last().unwrap()
    }
}

#[test]
fn a_print_notes_what_fed_it_and_what_ran_out() {
    let (mut log, white, gray) = (Log::default(), [fed("a", "0-0", "White")], [fed("b", "0-1", "Gray")]);
    assert_eq!(log.report("RUNNING", "7", &white, &[]).ran_out, []);
    assert_eq!(log.report("RUNNING", "7", &gray, &["0-0"]).ran_out, ids(&["a"]));
    assert_eq!(log.report("RUNNING", "7", &gray, &["0-0"]), Tracked::default()); // said once
    assert_eq!(log.0.in_print(&PrinterId::first()), ids(&["a", "b"])); // both, though only one is feeding now
    assert_eq!((&*log.last().fed, &*log.last().ran_out), (&ids(&["a", "b"]), &ids(&["a"])));
    assert_eq!(log.last().rolls.get("a").unwrap().color, "White");
    log.report("FINISH", "7", &[], &[]);
    assert!(log.last().slots.is_empty());
    assert!(log.0.in_print(&PrinterId::first()).is_empty());
}

#[test]
fn a_nearly_empty_spool_that_makes_it_is_a_win_once() {
    let rolls = [Fed { on_edge: true, ..fed("a", "0-0", "Red") }];
    for (stage, emptied, wins) in [("FINISH", &[][..], &["a"][..]), ("FINISH", &["0-0"], &[]), ("FAILED", &[], &[])] {
        let mut log = Log::default();
        log.report("RUNNING", "1", &rolls, &[]);
        log.report("RUNNING", "1", &[], emptied);
        assert!(log.report(stage, "1", &[], &[]).has_changed);
        assert!(!log.report(stage, "1", &[], &[]).has_changed); // the printer goes on saying it
        assert_eq!(*log.last().wins, ids(wins), "{stage}, {emptied:?}");
    }
}

#[test]
fn a_slot_emptied_after_the_print_is_not_a_run_out() {
    let mut log = Log::default();
    log.report("RUNNING", "7", &[fed("a", "0-0", "")], &[]);
    assert_eq!(log.report("FINISH", "7", &[], &["0-0"]).ran_out, []);
    assert!(log.last().ran_out.is_empty());
}

#[test]
fn a_spool_that_reads_empty_while_printing_is_noted() {
    let (mut log, roll) = (Log::default(), Fed { on_edge: true, ..fed("a", "0-0", "Red") });
    log.report("RUNNING", "7", std::slice::from_ref(&roll), &[]);
    log.report("RUNNING", "7", std::slice::from_ref(&roll), &[]);
    assert!(log.last().empty.is_empty());
    log.report("RUNNING", "7", &[Fed { is_empty: true, ..roll }], &[]);
    log.report("FINISH", "7", &[], &[]);
    assert_eq!((&*log.last().wins, &*log.last().empty), (&ids(&["a"]), &ids(&["a"])));
}

/// The printer's estimate jumps up from 930 g to 1000 g, which no spool does. What the print used is counted from 930.
#[test]
fn what_a_print_used_leaves_out_an_old_estimate() {
    let mut shop = Shop::default();
    shop.followed.insert(PrinterId::first(), Following::default());
    let mut report = |stage: &str, percent: u8| {
        let tray = json!({
            "id": "0", "tray_uuid": "A".repeat(32), "tray_type": "PLA", "tray_sub_brands": "PLA Basic",
            "tray_color": "FF0000FF", "tray_weight": "1000", "remain": percent,
        });
        let report: Object = json!({
            "gcode_state": stage, "subtask_name": "roller", "subtask_id": "7",
            "ams": {"ams": [{"id": "0", "tray": [tray]}], "tray_exist_bits": "1", "tray_now": "0"},
        })
        .as_object()
        .unwrap()
        .clone();
        moment(|moment| shop.apply(Event::PrinterReported { printer: PrinterId::first(), report }, moment)).unwrap();
        let print = shop.prints.0.last();
        print.map(|print| (print.left.0.clone(), print.used.0.clone()))
    };
    let only = |by: Option<By<f64>>| by.unwrap().iter().map(|(_, grams)| *grams).collect::<Vec<_>>();
    report("IDLE", 93);
    report("IDLE", 100);
    let (left, _) = report("RUNNING", 100).unwrap();
    assert_eq!(only(left), [930.0]);
    report("RUNNING", 98);
    let (_, used) = report("FINISH", 98).unwrap();
    assert_eq!(only(used), [20.0]);
}

#[test]
fn a_file_from_an_idea_gets_a_name_that_fits() {
    assert_eq!(file_name(Some(&json!("a/b.3MF")), "P"), "a-b.3mf");
    assert_eq!(file_name(None, "P"), "P.3mf");
    assert!(file_name(Some(&json!("é".repeat(300))), "P").len() < 200);
}

#[test]
fn a_link_that_is_not_an_address_is_not_shown() {
    for odd in [json!("javascript:alert(1)"), json!(" https//x"), json!(7), Value::Null] {
        assert_eq!(web_link(Some(&odd)), "", "{odd}");
    }
    assert_eq!(web_link(Some(&json!("https://example.com/a"))), "https://example.com/a");
}
