//! What's found in orders, and adding it to the library.

use super::parts::{Owns, model, object, text};
use super::{Answer, Case, gives};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use rules::models::Model;
use rules::orders::accessories::{clean, find_parts, find_product, listed_printers, row_quantity};
use rules::orders::email;
use rules::orders::import::{annotate, fit_to, order_note};
use rules::orders::lines::{bare_quantity, has_price, is_bare_quantity, line_in, normalize, quantity_in};
use rules::orders::{Item, Order, combine, is_picture, merge, parse, read_email, read_picture, read_text};
use rules::parts::Kind;
use rules::values::is_something;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// What the recorded test has in place of Tesseract.
const READINGS: [&str; 2] = ["PLA Basic\nBlack (10101) x1", "PETG Basic\nWhite (30106) x1"];

fn read<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

/// Without the empty fields that weren't recorded, since the tests don't give them all.
fn like(theirs: &Value, ours: Value) -> Value {
    match (theirs, ours) {
        (Value::Object(theirs), Value::Object(ours)) => {
            let is_kept = |key: &str, value: &Value| theirs.contains_key(key) || is_something(Some(value));
            let kept = ours.into_iter().filter(|(key, value)| is_kept(key, value));
            Value::Object(kept.map(|(key, value)| (key.clone(), like(&theirs[&key], value))).collect())
        }
        (Value::Array(theirs), Value::Array(ours)) if theirs.len() == ours.len() => {
            theirs.iter().zip(ours).map(|(theirs, ours)| like(theirs, ours)).collect()
        }
        (_, ours) => ours,
    }
}

pub fn orders(case: &Case) -> Option<Answer> {
    let first = case.given(0);
    let rows = || read::<Vec<String>>(first);
    let raw = || BASE64_STANDARD.decode(text(&first["base64"])).unwrap();
    let ours = match case.call() {
        "order_import.fit_to" => return Some(fitted(case)),
        "orderimport.add" | "orderimport.annotate" => return added(case),
        "order_import.order_note" => json!(order_note(&rows(), text(case.given(1)))),
        "order_lines.bare_quantity" => json!(bare_quantity(&rows())),
        "order_lines.is_bare_quantity" => json!(is_bare_quantity(text(first)).is_some()),
        "order_lines.line_in" => json!(line_in(text(first))),
        "order_lines.normalize" => json!(normalize(text(first))),
        "order_lines.quantity_in" => json!(quantity_in(&rows())),
        "order_parts.clean" => json!(clean(text(first))),
        "order_parts.find_parts" => json!(find_parts(&rows(), &read(case.given(1)))),
        "order_parts.find_product" => {
            json!(find_product(text(first)).map(|product| (product.kind, product.name)))
        }
        "order_parts.has_price" => json!(has_price(&rows())),
        "order_parts.listed_printers" => json!(listed_printers(Kind::named(text(first))?, text(case.given(1)))),
        "order_parts.row_quantity" => json!(row_quantity(text(first))),
        "order_text.is_picture" => json!(is_picture(&raw())),
        "order_text.is_email" => json!(email::is_email(&raw())),
        "order_text.from_email" => {
            let email = email::read(&raw()).unwrap();
            json!([email.subject, email.date, email.versions])
        }
        "orders.combine" => json!(combine(read(first), read(case.given(1)))),
        "orders.merge" => json!(merge(read(first))),
        "orders.parse" => json!(parse(text(first))),
        "orders.read" => {
            let raw = raw();
            let order: Result<Order, String> = match &raw {
                raw if is_picture(raw) => Ok(read_picture(READINGS)),
                raw if email::is_email(raw) => read_email(raw),
                raw => read_text(raw),
            };
            let gives = order.map(|order| json!(order));
            return Some(Answer { gives, left: None });
        }
        _ => return None,
    };
    gives(like(&case.0["gives"], ours))
}

fn fitted(case: &Case) -> Answer {
    let mut item: Item = read(case.given(0));
    let printers = &case.all_given()[1..];
    let models: Vec<Model> = printers.iter().filter_map(model).collect();
    fit_to(&mut item, &models);
    let mut left = vec![like(&case.0.get("given_after").unwrap_or(&case.0["given"])[0], json!(item))];
    left.extend(printers.iter().cloned());
    case.gives_and_leaves(Value::Null, left)
}

fn added(case: &Case) -> Option<Answer> {
    let mut owns = Owns::read(case);
    if case.call() == "orderimport.annotate" {
        let models: Vec<Model> = case.of()["all"].as_array()?.iter().filter_map(model).collect();
        let shown = case.at_its_time(|moment| annotate(read(case.given(0)), &owns.library, &models, moment));
        return gives(like(&case.0["gives"], shown));
    }
    let done = case.at_its_time(|moment| owns.equipment().add_order(&object(case.given(0)), moment));
    let left = done.is_ok().then(|| owns.left(case));
    Some(Answer { gives: done, left })
}
