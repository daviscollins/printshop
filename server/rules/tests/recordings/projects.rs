//! Names of files, projects and what's in them, and what was used on what.

use super::parts::{object, text};
use super::{Answer, Case, gives};
use rules::ideas;
use rules::json::Object;
use rules::prints::{Model3d, Print, match_file};
use rules::projects::inside::{Filament, Inside, changes, in_words_of, read_filaments};
use rules::projects::names::{ending, file_labels, group, nfc, simplify, words};
use rules::projects::notes::{about, check_name, named, write_about};
use rules::projects::{is_video, split_path};
use rules::record::{By, Field};
use rules::updates;
use rules::usage::{Costs, Joined, build, join};
use rules::view::projects::{File, Piece, Spool, choose_cover, choose_front, color_distance, find_stock, for_guests};
use rules::view::projects::{sort_files, web_link};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn read<T: Field>(value: &Value) -> T {
    T::read(value).unwrap_or_else(|| panic!("{value} should be {}", T::KIND))
}

fn read_shown<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap_or_else(|error| panic!("{value}: {error}"))
}

fn texts(value: &Value) -> Vec<&str> {
    value.as_array().into_iter().flatten().map(text).collect()
}

pub fn names(case: &Case) -> Option<Answer> {
    let given = |at| case.given(at);
    let name = || text(given(0));
    gives(match case.call() {
        "ideas.file_name" => ideas::file_name(Some(given(0)), text(given(1))).into(),
        "ideas.find_collection" => {
            ideas::find_collection(given(0)).map_or(Value::Null, |id| json!(id.parse::<i64>().unwrap()))
        }
        "ideas.link_to" => ideas::link_to(&object(given(0))).into(),
        "ideas.project_name" => ideas::project_name(&object(given(0))).into(),
        "updates.number" => json!(updates::number(given(0).as_str().unwrap_or_default())),
        "updates.is_big" => json!(updates::is_big(name(), text(given(1)))),
        "updates.published" => {
            updates::published(given(0))?.iter().map(|release| Value::from(release.write_all())).collect()
        }
        "model_names.file_labels" => {
            let paths = texts(given(0));
            let labels = file_labels(&paths, text(given(1)));
            paths.iter().map(|path| (*path).to_owned()).zip(labels.into_iter().map(Value::from)).collect()
        }
        "model_names.group" => {
            let recorded = given(1).as_object()?.iter().map(|(name, piece)| (name.as_str(), text(piece)));
            json!(group(&texts(given(0)), &recorded.collect()))
        }
        "model_names.nfc" => json!(nfc(name())),
        "model_names.simplify" => json!(simplify(name())),
        "model_names.words" => json!(words(name())),
        "project_folder.check_name" => json!(check_name(Some(given(0))).unwrap()),
        "project_folder.ending" => json!(ending(name())),
        "project_folder.is_video" => json!(is_video(name())),
        "project_folder.split_path" => json!(split_path(name())),
        "project_folder.file_notes" => {
            let notes = object(given(0));
            named(&notes).into_iter().map(|name| (name.clone(), json!(about(&notes, &name)))).collect()
        }
        "project_folder.set_file_note" => {
            let mut notes = object(given(0));
            let fields = case.0["named"].as_object()?.iter();
            let known = ["part", "current", "note", "result", "favorite", "drawer"];
            let fields =
                fields.map(|(field, value)| (known.into_iter().find(|known| known == field).unwrap(), value.clone()));
            write_about(&mut notes, text(given(1)), fields).unwrap();
            return Some(case.gives_and_leaves(Value::Null, vec![notes.into(), given(1).clone()]));
        }
        _ => return None,
    })
}

/// The one that has this path, as it was recorded.
fn with_path(files: &Value, path: &str) -> Value {
    files.as_array().unwrap().iter().find(|file| file["path"] == path).unwrap().clone()
}

fn spool(value: &Value) -> Spool {
    Spool::read(value.as_object().unwrap(), value.get("look"), value["loaded"].as_str().unwrap_or_default())
}

pub fn projects(case: &Case) -> Option<Answer> {
    let given = |at| case.given(at);
    gives(match case.call() {
        "project_view.choose_cover" => {
            let (models, pieces): (Vec<File>, Vec<Piece>) = (read_shown(given(0)), read_shown(given(1)));
            choose_cover(&models, &pieces).map_or(Value::Null, |file| with_path(given(0), &file.path))
        }
        "project_view.choose_front" => {
            let files: Vec<File> = read_shown(given(0));
            with_path(given(0), &choose_front(&files)?.path)
        }
        "project_view.color_distance" => json!(color_distance(text(given(0)), text(given(1)))),
        "project_view.find_stock" => {
            let spools: Vec<Spool> = given(1).as_array()?.iter().map(spool).collect();
            let filament: Filament = read(given(0));
            find_stock(&filament.line, &filament.hex, &spools).map_or(json!({}), |have| json!({"have": have}))
        }
        "project_view.for_guests" => for_guests(given(0)),
        "project_view.sort_files" => {
            let models = given(0).as_array()?.iter().map(|file| (text(&file["name"]), text(&file["part"])));
            json!(sort_files(&models.collect::<Vec<_>>()))
        }
        "project_view.web_link" => json!(web_link(Some(given(0)))),
        "threemf.changes" => json!(changes(&read::<Inside>(given(0)), &read(given(1)))),
        "threemf.in_words" => json!(in_words_of(text(given(0)), if given(1) == " mm" { " mm" } else { "?" })),
        "threemf.read_filaments" => {
            let used = given(1).as_array()?.iter().map(|number| number.as_u64().unwrap() as u32);
            read_filaments(&object(given(0)), &used.collect()).write()
        }
        _ => return None,
    })
}

pub fn matches(case: &Case) -> Option<Answer> {
    if case.call() != "print_log.match_file" {
        return None;
    }
    let models = case.given(2).as_array()?.iter().map(|model| {
        let title = |name: &str| model[2]["meta"][name].as_str().unwrap_or_default();
        let titles = [title("title"), title("profiletitle")];
        Model3d::new(
            text(&model[0]),
            model[1]["mtime"].as_f64().unwrap(),
            titles,
            model[2]["plates"].as_i64().unwrap_or(0),
        )
    });
    let models: Vec<Model3d> = models.collect();
    gives(json!(match_file(text(case.given(0)), case.given(1).as_f64()?, &models)))
}

fn of_join(print: &Joined) -> Value {
    json!({
        "key": print.key, "name": print.name, "at": print.at, "failed": print.failed, "grams": print.grams,
        "split": print.split.iter().map(Field::write).collect::<Value>(),
        "entry": print.entry.map_or_else(Object::new, Print::write),
    })
}

pub fn usage(case: &Case) -> Option<Answer> {
    let given = |at| case.given(at);
    let serials = |value: &Value| -> BTreeMap<_, _> {
        let listed = value.as_object().into_iter().flatten();
        listed.map(|(id, serial)| (id.as_str().into(), text(serial).to_owned())).collect()
    };
    gives(match case.call() {
        "usage.join" => {
            let log: Vec<Print> = read(given(1));
            join(&read(given(0)), &log, &serials(given(2))).iter().map(of_join).collect()
        }
        "usage.build" => {
            let (history, log): (_, Vec<Print>) = (read(given(0)), read(given(1)));
            let joined = join(&history, &log, &serials(case.named("serials")));
            let files: By<String> = read(given(4));
            let costs = Costs { per_kg: given(5).as_f64() };
            json!(build(joined, &log, given(2).as_array()?, &read::<Vec<_>>(given(3)), &files, costs))
        }
        "usage.for_guests" => {
            let visible = texts(given(1));
            json!(rules::usage::GuestUsage::new(read_shown(given(0)), |file| visible.contains(&file)))
        }
        _ => return None,
    })
}
