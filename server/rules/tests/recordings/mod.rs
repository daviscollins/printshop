//! Reading the recordings of the earlier server, in Python, and comparing with them.

pub mod care;
pub mod orders;
pub mod parts;
pub mod printer;
pub mod projects;
pub mod spools;

use jiff::tz::TimeZone;
use rules::time::{Moment, Time};
use serde_json::Value;
use std::collections::BTreeMap;

/// What the rules make of what was recorded.
pub struct Answer {
    /// What it gives, or how it refuses.
    pub gives: Result<Value, String>,
    /// What's left of the data afterwards, if that was recorded.
    pub left: Option<Value>,
}

/// An answer that changes nothing.
pub fn gives(value: Value) -> Option<Answer> {
    Some(Answer { gives: Ok(value), left: None })
}

/// One call of a function of today's server.
pub struct Case<'a>(pub &'a Value);

impl<'a> Case<'a> {
    pub fn call(&self) -> &'a str {
        self.0["call"].as_str().unwrap_or("printer reports")
    }

    /// The data it was called with.
    pub fn of(&self) -> &'a Value {
        &self.0["of"]
    }

    pub fn given(&self, at: usize) -> &'a Value {
        &self.0["given"][at]
    }

    /// Everything it was given, in order.
    pub fn all_given(&self) -> Vec<Value> {
        self.0["given"].as_array().cloned().unwrap_or_default()
    }

    /// What it was given by name.
    pub fn named(&self, name: &str) -> &'a Value {
        &self.0["named"][name]
    }

    /// Runs a rule as if it were when this was recorded, where that was.
    pub fn at_its_time<T>(&self, run: impl FnOnce(&mut Moment) -> T) -> T {
        let zone = TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
        let mut made = 0_u8;
        let mut random = |bytes: &mut [u8]| {
            made = made.wrapping_add(1);
            bytes.fill(made);
        };
        run(&mut Moment { now: Time(self.0["now"].as_f64().unwrap()), zone: &zone, random: &mut random })
    }

    /// For what changes the things it's given. `left` is what they are now.
    pub fn gives_and_leaves(&self, gives: Value, left: Vec<Value>) -> Answer {
        Answer { gives: Ok(gives), left: Some(Value::Array(left)) }
    }

    /// Where the answer differs from what was recorded: the place, what was recorded, and what came now.
    pub fn compare(&self, answer: &Answer) -> Result<(), String> {
        let mut ids = Ids::default();
        match (&answer.gives, self.0.get("refuses")) {
            (Err(ours), Some(theirs)) if theirs == ours => {}
            (Ok(ours), None) => same("gives", &self.0["gives"], ours, &mut ids)?,
            (ours, Some(theirs)) => return Err(format!("it should refuse with {theirs}, and gave {ours:?}")),
            (Err(ours), None) => return Err(format!("it should give {}, and refused with {ours:?}", self.0["gives"])),
        }
        if let Some(ours) = &answer.left {
            let theirs = match self.0.get("of") {
                Some(before) => self.0.get("left").unwrap_or(before),
                None => self.0.get("given_after").unwrap_or(&self.0["given"]),
            };
            same("left", theirs, ours, &mut ids)?;
        }
        Ok(())
    }
}

/// Which new id stands for which. They're random, so only where they appear can be compared.
#[derive(Default)]
struct Ids(BTreeMap<String, String>);

impl Ids {
    fn are_same(&mut self, theirs: &str, ours: &str) -> bool {
        let is_id = |text: &str| {
            [6, 8, 32].contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        is_id(theirs)
            && is_id(ours)
            && theirs.len() == ours.len()
            && self.0.entry(theirs.to_owned()).or_insert_with(|| ours.to_owned()) == ours
            && self.0.values().filter(|known| *known == ours).count() == 1
    }
}

/// As it is for one call, without a place for new ids.
pub fn compare_json(place: &str, theirs: &Value, ours: &Value) -> Result<(), String> {
    same(place, theirs, ours, &mut Ids::default())
}

/// Compares some of the fields, each given as a path, and leaves out some that aren't built, wherever they are.
pub fn same_fields(theirs: &Value, ours: &Value, fields: &[&str], later: &[&str]) -> Result<(), String> {
    fn without(value: &Value, later: &[&str]) -> Value {
        match value {
            Value::Object(object) => {
                let kept = object.iter().filter(|(key, _)| !later.contains(&key.as_str()));
                kept.map(|(key, value)| (key.clone(), without(value, later))).collect::<serde_json::Map<_, _>>().into()
            }
            Value::Array(list) => list.iter().map(|value| without(value, later)).collect(),
            value => value.clone(),
        }
    }
    let mut ids = Ids::default();
    fields.iter().try_for_each(|field| {
        let at = |value: &Value| {
            let found = field.split('.').fold(value, |value, step| &value[step]);
            without(found, later)
        };
        same(field, &at(theirs), &at(ours), &mut ids)
    })
}

/// Fields that came after the recordings were made. They may be in our answers without having been recorded.
const SINCE: [&str; 4] = ["move_projects", "hidden_by", "deep", "project"];

/// Numbers count as the same however they're written. The order of fields doesn't matter here.
fn same(place: &str, theirs: &Value, ours: &Value, ids: &mut Ids) -> Result<(), String> {
    match (theirs, ours) {
        (Value::Object(theirs), Value::Object(ours)) => {
            // A new id can be the name of a field too, once it's known what it stands for
            let name = |key: &String| ids.0.get(key).unwrap_or(key).clone();
            let named: Vec<(String, &Value)> = theirs.iter().map(|(key, value)| (name(key), value)).collect();
            for (key, value) in &named {
                same(&format!("{place}.{key}"), value, ours.get(key).ok_or(format!("{place}.{key} is missing"))?, ids)?;
            }
            let is_extra =
                |key: &&String| !SINCE.contains(&key.as_str()) && !named.iter().any(|(name, _)| name == *key);
            match ours.keys().find(is_extra) {
                Some(key) => Err(format!("{place}.{key} shouldn't be there")),
                None => Ok(()),
            }
        }
        (Value::Array(theirs), Value::Array(ours)) if theirs.len() == ours.len() => {
            theirs.iter().zip(ours).enumerate().try_for_each(|(at, (t, o))| same(&format!("{place}[{at}]"), t, o, ids))
        }
        (Value::Number(a), Value::Number(b)) if a.as_f64() == b.as_f64() => Ok(()),
        (Value::String(a), Value::String(b)) if a == b || ids.are_same(a, b) => Ok(()),
        (Value::String(file), Value::Object(_)) => {
            same(place, &serde_json::from_str(file).map_err(|error| format!("{place}: {error}"))?, ours, ids)
        }
        (theirs, ours) if theirs == ours => Ok(()),
        _ => Err(format!("{place} was {theirs} and is {ours}")),
    }
}

/// Goes through one file of recordings. `answer` gives None for what the program does.
pub fn check(recorded: &str, built: &str, answer: impl Fn(&Case) -> Option<Answer>) {
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let built: Vec<String> = serde_json::from_str(built).unwrap();
    let mut wrong = Vec::new();
    for (at, case) in recorded["cases"].as_array().unwrap().iter().enumerate() {
        let case = Case(case);
        let is_listed = built.iter().any(|name| name == case.call());
        match answer(&case) {
            // The program does these, and its own tests go through their recordings
            None if ["mqtt.", "threemf.read"].iter().any(|start| case.call().starts_with(start)) => {}
            None if is_listed => wrong.push(format!("{} is in built.json, and isn't built", case.call())),
            Some(_) if !is_listed => wrong.push(format!("{} is built, and isn't in built.json", case.call())),
            None => {}
            Some(answer) => {
                if let Err(difference) = case.compare(&answer) {
                    let given = case.0["given"].to_string();
                    let given: String = given.chars().take(300).collect();
                    // Each is on a line of its own in the file, after the first
                    wrong.push(format!("line {}, {} of {given}: {difference}", at + 2, case.call()));
                }
            }
        }
    }
    wrong.dedup();
    let shown = wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} different in {}:\n{shown}", wrong.len(), recorded["what"]);
}

#[test]
fn every_kind_of_difference_is_found() {
    use serde_json::json;
    let recorded = json!({"call": "x", "gives": {"id": "0000000a", "again": "0000000a", "n": 18.0, "list": [1, "a"]}});
    let differs = |ours: Value| Case(&recorded).compare(&Answer { gives: Ok(ours), left: None }).err();
    assert_eq!(differs(json!({"list": [1.0, "a"], "n": 18, "id": "ffffffff", "again": "ffffffff"})), None);
    for (ours, place) in [
        (json!({"id": "0000000b", "again": "0000000c", "n": 18, "list": [1, "a"]}), "gives.again was"),
        (json!({"id": "0000000b", "again": "0000000b", "n": 18.001, "list": [1, "a"]}), "gives.n was"),
        (json!({"id": "0000000b", "again": "0000000b", "n": 18, "list": [1, "b"]}), "gives.list[1] was"),
        (json!({"id": "0000000b", "again": "0000000b", "n": 18, "list": [1]}), "gives.list was"),
        (json!({"id": "0000000b", "again": "0000000b", "n": 18}), "gives.list is missing"),
        (json!({"id": "a", "again": "a", "n": true, "list": 1, "more": 1}), "gives.id was"),
        (json!({"id": "0000000a", "again": "0000000a", "n": 18, "list": [1, "a"], "more": 1}), "gives.more shouldn't"),
    ] {
        let found = differs(ours).unwrap();
        assert!(found.starts_with(place), "{found}");
    }
    let refusal = json!({"call": "x", "refuses": "No"});
    let differs = |gives| Case(&refusal).compare(&Answer { gives, left: None }).is_err();
    assert_eq!([differs(Err("No".into())), differs(Err("no".into())), differs(Ok(json!(1)))], [false, true, true]);
    let changed = json!({"call": "x", "gives": null, "of": {"a": 1}});
    let differs = |left| Case(&changed).compare(&Answer { gives: Ok(Value::Null), left: Some(left) }).is_err();
    assert_eq!([differs(json!({"a": 1})), differs(json!({"a": 2}))], [false, true]);
}
