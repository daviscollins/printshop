//! Upkeep, printer hours and past prints, and the print log.

use super::parts::{model, object, printer, text, word};
use super::{Answer, Case, gives};
use rules::care::account::{Past, parse_task, split_of, tasks_in, timestamp, within};
use rules::care::jobs::{About, spelled};
use rules::care::totals::{Totals, Whose, all_prints};
use rules::care::{Care, History, Reading, has_seen, parse_hours};
use rules::ids::{PrinterId, SpoolId};
use rules::json::Object;
use rules::models::{Every, Job, Model};
use rules::parts::Part;
use rules::printers::{Saved, maker};
use rules::prints::{Doing, Fed, Loaded, Print, Prints, Roll};
use rules::record::{By, Field};
use rules::time::{Moment, Time};
use serde_json::{Value, json};

fn read<T: Field>(value: &Value) -> T {
    T::read(value).unwrap_or_else(|| panic!("{value} should be {}", T::KIND))
}

/// Upkeep of a printer that wasn't in the file is begun now, as today's server does even when it only looks.
fn care(of: &Value, moment: &Moment) -> Care {
    let mut care = Care::from_file(object(&of["care"]), &mut Vec::new());
    care.begin(moment.now);
    let saved = object(&of["counters_saved"]);
    care.counted = saved.iter().map(|(id, at)| (PrinterId::new(id), Time(at.as_f64().unwrap()))).collect();
    care
}

fn left(care: &Care, history: &History) -> Value {
    let counted: Object = care.counted.iter().map(|(id, at)| (id.to_string(), at.0.into())).collect();
    json!({"care": care.write(), "history": history.write(), "counters_saved": counted})
}

/// Whichever way it was given: in order or by name.
struct Given<'a>(&'a Case<'a>);

impl<'a> Given<'a> {
    fn get(&self, at: usize, name: &str) -> &'a Value {
        let named = self.0.named(name);
        if named.is_null() { self.0.given(at) } else { named }
    }

    fn printer(&self, at: usize) -> PrinterId {
        printer(self.get(at, "printer"))
    }
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(|text| text.as_str().unwrap_or_default().to_owned()).collect()
}

/// The models of prints that count here though they're no known printer's. Without any said, those that can't be told.
fn strays(given: &Value, of: Option<Model>) -> Vec<Option<Model>> {
    given.as_array().map_or_else(|| vec![None, of], |names| names.iter().map(model).collect())
}

/// The model's upkeep, unless a test made up its own.
fn jobs(case: &Case, model: Option<Model>) -> Vec<Job> {
    let Some(made_up) = case.0["jobs"].as_array().filter(|_| model == Some(Model::P2S)) else {
        return model.map_or(&[][..], |model| model.about().jobs).to_vec();
    };
    let word = |value: &Value| word(value);
    let read = |job: &Value| {
        let every = |name: &str| job[name].as_u64().map(|every| every as u32);
        let own = Model::P2S.about().jobs.iter().find(|own| job["id"] == own.id && matches!(own.every, Every::Axis(_)));
        let codes: Vec<&'static str> = job["codes"].as_array().into_iter().flatten().map(word).collect();
        Job {
            id: word(&job["id"]),
            name: word(&job["name"]),
            must: job["must"] == true,
            every: own
                .map(|own| own.every)
                .or_else(|| every("prints").map(Every::Prints))
                .or_else(|| every("hours").map(Every::Hours))
                .or_else(|| every("days").map(Every::Days))
                .unwrap_or(Every::Warning),
            codes: codes.leak(),
            uses: word(&job["uses"]),
            ams: &[],
            needs: word(&job["needs"]),
            how: word(&job["how"]),
        }
    };
    made_up.iter().map(read).collect()
}

fn of_maintenance(case: &Case, moment: &mut Moment) -> Option<Answer> {
    let (mut care, history) = (care(case.of(), moment), read::<History>(&case.of()["history"]));
    let (given, arg) = (Given(case), |at| case.given(at));
    let now = moment.now;
    let looked = |value: Value| Some(Answer { gives: Ok(value), left: None });
    let mut done = Ok(());
    match case.call() {
        "maintenance.use" => {
            if let Some(model) = model(arg(0)) {
                care.use_model(model, &given.printer(1), now);
            }
        }
        "maintenance.remember_dryer" => {
            care.remember_dryer(arg(0) == true, &given.printer(1), now);
        }
        "maintenance.record_counters" => {
            care.record_counters(Some(arg(0)), &given.printer(1), now);
        }
        "maintenance.set_reading" => {
            care.set_reading(&printer(arg(0)), text(arg(1)), model(arg(2)), arg(3).as_f64(), now);
        }
        "maintenance.claim_reading" => {
            care.claim_reading(&printer(arg(0)), text(arg(1)), model(arg(2)));
        }
        "maintenance.mark" => {
            done = care.mark(&object(arg(0)), &jobs(case, model(arg(1))), &given.printer(2), moment);
        }
        "maintenance.has_dryer" => return looked(care.has_dryer(&given.printer(0)).into()),
        "maintenance.has_seen" => return looked(has_seen(&history, model(arg(0))?).into()),
        "maintenance.reading" => {
            let found = care.reading(&printer(arg(0)), text(arg(1)), model(arg(2)));
            return looked(found.map_or(Value::Null, |found| Field::write(&found)));
        }
        "maintenance.view" | "maintenance.all_prints" => {
            let is_view = case.call() == "maintenance.view";
            let log: Vec<Print> = read(arg(0));
            let log: Vec<&Print> = log.iter().collect();
            let model = model(arg(if is_view { 4 } else { 2 }));
            let others = texts(given.get(if is_view { 7 } else { 3 }, "others"));
            let strays = strays(given.get(if is_view { 8 } else { 4 }, "strays"), model);
            let whose = Whose { serial: text(arg(1)), model, others: &others, strays: &strays };
            if !is_view {
                return looked(all_prints(&history, &log, whose).write());
            }
            let printer = given.printer(6);
            let has = given.get(5, "has").as_array().is_some_and(|has| has.contains(&"dryer".into()));
            care.remember_dryer(has, &printer, now);
            let (codes, parts) = (texts(arg(2)), read::<Vec<Part>>(arg(3)));
            let known = text(given.get(9, "known"));
            let about = About {
                printer: &printer,
                log: &log,
                whose,
                known,
                codes: &codes,
                parts: &parts,
                jobs: &jobs(case, model),
            };
            return looked(json!(care.view(&history, about, moment)));
        }
        _ => return None,
    }
    Some(Answer { left: done.is_ok().then(|| left(&care, &history)), gives: done.map(|()| Value::Null) })
}

fn of_nothing(case: &Case, moment: &mut Moment) -> Option<Answer> {
    let given = |at| case.given(at);
    let task = || object(given(0));
    gives(match case.call() {
        "maintenance.within" => within(Some(given(0)), given(1).as_f64()?).into(),
        "maintenance.timestamp" => timestamp(Some(given(0)), moment.zone).0.into(),
        "maintenance.spelled" => spelled(given(0).as_i64()?).into(),
        "maintenance.split_of" => split_of(&task()).write(),
        "maintenance.parse_task" => parse_task(&task(), moment.zone).map_or(Value::Null, |past| past.write().into()),
        "maintenance.tasks_in" => tasks_in(given(0)).into_iter().map(|(_, task)| Value::from(task.clone())).collect(),
        "maintenance.parse_hours" => {
            let typed = given(0).as_str().map_or_else(|| given(0).to_string(), str::to_owned);
            return Some(Answer { gives: parse_hours(&typed).map(|hours| json!(hours)), left: None });
        }
        "maintenance.time_done" => {
            let body = object(&json!({"task": "xy", "date": given(0)}));
            let mut care = Care::default();
            let done = care.mark(&body, Model::P2S.about().jobs, &PrinterId::first(), moment);
            return Some(Answer { gives: done.map(|()| care.write()["done"]["xy"]["at"].clone()), left: None });
        }
        "maintenance.correct_model" => {
            let (of, mut prints) = (given(0), Prints(read(&given(1)["prints"])));
            let (right, before) = (model(given(2))?, model(given(3))?);
            if !has_seen(&read(&of["history"]), before) {
                let printer = printer(if given(4).is_string() { given(4) } else { case.named("printer") });
                prints.change_model(right, before, &printer);
            }
            let mut left = case.all_given();
            left[1] = json!({"prints": prints.write()});
            return Some(case.gives_and_leaves(Value::Null, left));
        }
        _ => return super::printer::readings(case),
    })
}

pub fn upkeep(case: &Case) -> Option<Answer> {
    case.at_its_time(|moment| {
        if case.call() == "usage.totals" {
            let of = case.of();
            let prints: Vec<Past> = read(&of["prints"]);
            let reading = Some(&of["reading"]).filter(|reading| !reading.is_null()).map(read::<Reading>);
            let running = of["running_since"].as_f64().filter(|since| *since != 0.0).map(Time);
            let now = Time(of["now"].as_f64().unwrap());
            return gives(json!(Totals { prints: &prints, running, now, reading: reading.as_ref() }.view(moment)));
        }
        if case.of().is_object() { of_maintenance(case, moment) } else { of_nothing(case, moment) }
    })
}

/// What today's server is told about the spools in a printer.
fn loaded(weights: &Value, fed: &Value, emptied: &Value) -> Loaded {
    let feed = |(spool, about): (&String, &Value)| Fed {
        spool: SpoolId::new(spool),
        slot: text(&about["slot"]).to_owned(),
        roll: read::<Roll>(&json!({"line": about["line"], "color": about["color"], "hex": about["hex"]})),
        on_edge: about["edge"] == true,
        is_empty: about["empty"] == true,
    };
    Loaded {
        weights: By::read(weights).unwrap_or_default(),
        fed: object(fed).iter().map(feed).collect(),
        emptied: texts(emptied).into_iter().collect(),
    }
}

pub fn prints(case: &Case) -> Option<Answer> {
    if case.call() == "printers.maker" {
        let (printers, mut print): (Vec<Saved>, Print) = (read(case.given(0)), read(case.given(1)));
        if print.printer.as_str().is_empty() {
            print.printer = PrinterId::first();
        }
        return gives(json!(maker(&printers, &print)));
    }
    let given = |at| case.given(at);
    let log = case.of().get("prints")?;
    let mut prints = Prints(read(log));
    let gives = case.at_its_time(|moment| {
        Some(match case.call() {
            "printlog.track" => {
                let job = object(given(0));
                let emptied = if given(3).is_null() { case.named("emptied") } else { given(3) };
                let loaded = loaded(given(1), given(2), emptied);
                let printer = printer(&given(0)["printer"]);
                let tracked =
                    prints.track(&Doing::of(&job.into()), &loaded, model(&given(0)["model"]), &printer, moment);
                assert_eq!(tracked.has_changed, prints.write() != Prints(read(&case.of()["prints"])).write());
                Ok(json!(tracked.ran_out))
            }
            "printlog.last" => Ok(json!(prints.last(&printer(given(0))))),
            "printlog.in_print" => Ok(json!(prints.in_print(&printer(given(0))))),
            "printlog.assign" => prints.assign(text(given(0)), text(given(1))).map(|()| Value::Null),
            "printlog.change_model" => {
                prints.change_model(model(given(0))?, model(given(1))?, &printer(given(2)));
                Ok(Value::Null)
            }
            "printlog.give_up" => {
                prints.give_up(&printer(given(0)), moment.now);
                Ok(Value::Null)
            }
            "printlog.rename_project" => {
                prints.rename_project(text(given(0)), text(given(1)));
                Ok(Value::Null)
            }
            _ => return None,
        })
    })?;
    let left = gives.is_ok().then(|| json!({"prints": prints.write()}));
    Some(Answer { gives, left })
}
