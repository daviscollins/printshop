//! A refill is filament without a spool of its own. It matters until the spool is opened.

use jiff::tz::TimeZone;

static UTC: TimeZone = TimeZone::UTC;
use rules::json::Object;
use rules::spools::{Library, SpoolState};
use rules::time::{Moment, Time};
use serde_json::{Value, json};

fn object(value: Value) -> Object {
    value.as_object().unwrap().clone()
}

fn moment(random: &mut dyn FnMut(&mut [u8])) -> Moment<'_> {
    Moment { now: Time(1_798_600_000.0), zone: &UTC, random }
}

fn with_a_sealed_one(library: &mut Library, refill: bool) {
    let mut random = |bytes: &mut [u8]| bytes.fill(7);
    let body = json!({"brand": "Bambu Lab", "line": "PLA Basic", "color": "Black", "hex": ["#000000"], "state": "sealed", "refill": refill});
    library.edit(&object(body), &mut moment(&mut random)).unwrap();
}

#[test]
fn the_owner_says_whether_its_a_refill() {
    let mut library = Library::new();
    with_a_sealed_one(&mut library, true);
    assert!(library.spools[0].refill);
    assert_eq!(library.spools[0].write()["refill"], true);

    let mut random = |bytes: &mut [u8]| bytes.fill(7);
    let id = library.spools[0].id.as_str().to_owned();
    library.edit(&object(json!({"id": id, "note": "x"})), &mut moment(&mut random)).unwrap();
    assert!(library.spools[0].refill, "what isn't sent stays");
    library.edit(&object(json!({"id": id, "refill": false, "state": "open"})), &mut moment(&mut random)).unwrap();
    assert!(!library.spools[0].refill);
}

#[test]
fn one_in_a_printer_by_bambus_account_has_been_opened() {
    for (refill, state) in [(true, SpoolState::Open), (false, SpoolState::Sealed)] {
        let mut library = Library::new();
        with_a_sealed_one(&mut library, refill);
        let entry = |in_printer: bool| {
            object(json!({
                "id": 1, "filamentVendor": "Bambu Lab", "filamentName": "PLA Basic", "netWeight": 1000,
                "totalNetWeight": 1000, "inPrinter": in_printer, "color": "000000FF",
            }))
        };
        let mut random = |bytes: &mut [u8]| bytes.fill(9);
        library.follow_account(&[entry(false)], &[], &mut moment(&mut random));
        assert_eq!(library.spools[0].state, SpoolState::Sealed);
        library.follow_account(&[entry(true)], &[], &mut moment(&mut random));
        assert_eq!(library.spools.len(), 1);
        assert_eq!(library.spools[0].state, state);
        assert_eq!(library.spools[0].refill, refill, "opening doesn't clear it");
    }
}

#[test]
fn two_that_turn_out_to_be_one_keep_the_mark() {
    for (kept, extra) in [(0, 1), (1, 0)] {
        let mut library = Library::new();
        with_a_sealed_one(&mut library, false);
        with_a_sealed_one(&mut library, true);
        let at = library.merge(kept, extra);
        assert!(library.spools[at].refill);
    }
}
