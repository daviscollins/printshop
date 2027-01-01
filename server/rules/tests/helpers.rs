//! The small helpers give what today's server gives, for the values in recorded/helpers.json.

use jiff::tz::TimeZone;
use rules::time::{Time, is_date};
use rules::{json, values};
use serde_json::Value;

fn recorded(kind: &str) -> Vec<Vec<Value>> {
    let all: Value = serde_json::from_str(include_str!("recorded/helpers.json")).unwrap();
    serde_json::from_value(all[kind].clone()).unwrap()
}

#[test]
fn numbers() {
    for case in recorded("number") {
        assert_eq!(values::number(Some(&case[0])), case[1].as_f64(), "{}", case[0]);
    }
}

#[test]
fn text() {
    for case in recorded("text") {
        assert_eq!(values::text(Some(&case[0]), case[1].as_u64().unwrap() as usize), case[2], "{}", case[0]);
    }
}

#[test]
fn rounding() {
    for case in recorded("round") {
        let value = case[0].as_f64().unwrap();
        let rounded = [values::round(value), values::round_to(value, 1), values::round_to(value, 2)];
        assert_eq!(rounded.map(Some), [&case[1], &case[2], &case[3]].map(Value::as_f64), "{value}");
    }
}

#[test]
fn numbers_in_files() {
    for case in recorded("written") {
        assert_eq!(json::decimal(case[0].as_f64().unwrap()), case[1]);
    }
}

#[test]
fn dates() {
    // New York, written out, since the rules have no list of places
    let zone = TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
    for case in recorded("date") {
        let at = case[0].as_f64().unwrap();
        if at < 1_173_600_000.0 {
            continue; // daylight saving had other dates before 2007
        }
        assert_eq!(Time(at).date(&zone), case[1], "{at}");
        assert_eq!(Time(at).format("%Y-%m-%d %H:%M:%S", &zone), case[2], "{at}");
    }
    for case in recorded("is_date") {
        assert_eq!(is_date(case[0].as_str().unwrap()), case[1], "{}", case[0]);
    }
}

#[test]
fn plurals() {
    for case in recorded("plural") {
        assert_eq!(values::plural(case[0].as_u64().unwrap() as usize, "spool"), case[1]);
    }
}
