//! The rules give what today's server gives, for everything its own tests ask of it.
//!
//! A part that's built gets an arm in its kind's test below, and its name in recorded/built.json.

mod recordings;

use recordings::{Answer, Case, care, check, orders, parts, printer, projects, spools};
use rules::settings::Settings;
use serde_json::{Value, json};

/// A test for each file that compare/record.py writes.
macro_rules! kinds {
    ($($name:ident: $file:literal => $answer:expr,)*) => {$(
        #[test]
        fn $name() {
            check(include_str!(concat!("recorded/", $file)), include_str!("recorded/built.json"), $answer);
        }
    )*};
}

kinds! {
    models: "models.json" => printer::models,
    names: "names.json" => |case| printer::colors(case).or_else(|| projects::names(case)),
    orders: "orders.json" => orders::orders,
    parts: "parts.json" => parts::parts,
    printer: "printer.json" => printer::printer,
    prints: "prints.json" => |case| projects::matches(case).or_else(|| care::prints(case)),
    projects: "projects.json" => projects::projects,
    settings: "settings.json" => settings_of,
    setup: "setup.json" => spools::setup,
    spool: "spools.json" => spools::spools,
    tools: "tools.json" => |case| parts::parts(case).or_else(|| printer::rack(case)),
    upkeep: "upkeep.json" => care::upkeep,
    usage: "usage.json" => projects::usage,
}

#[test]
fn printer_reports() {
    printer::reports(include_str!("recorded/printer-reports.json"));
}

#[test]
fn desk() {
    spools::desk(include_str!("recorded/desk.json"));
}

fn settings_of(case: &Case) -> Option<Answer> {
    // The file is recorded as text, since it can also be damaged. Then it counts as if there were none
    let saved = case.of()["settings.json"].as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
    let saved = saved.and_then(|saved| saved.as_object().cloned()).unwrap_or_default();
    let mut settings = Settings::read(saved, "", &mut Vec::new());
    Some(match case.call() {
        "settings.view" => Answer { gives: Ok(settings.view()), left: None },
        "settings.edit" => {
            let done = settings.edit(case.given(0).as_object()?);
            let left = done.is_ok().then(|| json!({"settings.json": settings.write_all()}));
            Answer { gives: done.map(|()| settings.view()), left }
        }
        _ => return None,
    })
}
