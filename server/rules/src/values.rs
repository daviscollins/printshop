//! Making sense of values that come from a browser, a file somebody edited, or a printer that writes numbers as text.

use serde_json::Value;

/// What's too big to be a price, a weight or a time.
const LIMIT: f64 = 1e7;

/// The value as a number, or None if it isn't a sensible one. Text counts if it's a number.
pub fn number(value: Option<&Value>) -> Option<f64> {
    number_below(value, LIMIT)
}

pub fn number_below(value: Option<&Value>, limit: f64) -> Option<f64> {
    let number = match value? {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => number_in(text)?,
        Value::Bool(yes) => f64::from(u8::from(*yes)),
        _ => return None,
    };
    (number.abs() < limit).then_some(number) // also turns away "nan"
}

/// The number that a text is, if it's nothing else. As in Python, 1_000 is one.
pub fn number_in(text: &str) -> Option<f64> {
    let text = text.trim(); // unlike `trim`, as Python does here
    if !text.contains('_') {
        return text.parse().ok();
    }
    let bytes = text.as_bytes();
    let is_digit = |at: Option<usize>| at.and_then(|at| bytes.get(at)).is_some_and(u8::is_ascii_digit);
    let between = |at: usize| is_digit(at.checked_sub(1)) && is_digit(Some(at + 1));
    text.match_indices('_').all(|(at, _)| between(at)).then(|| text.replace('_', "").parse().ok())?
}

/// The value as text, without space around it, and no longer than `most` characters. Nothing, false and zero are "".
pub fn text(value: Option<&Value>, most: usize) -> String {
    let written = match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Bool(true)) => "True".to_owned(),
        Some(Value::Number(number)) if number.as_f64() != Some(0.0) => match number.as_f64() {
            Some(point) if number.is_f64() => crate::json::decimal(point),
            _ => number.to_string(),
        },
        _ => String::new(), // a list or an object is never meant as text
    };
    trim(&written).chars().take(most).collect()
}

/// So much of a text as there's room for, as it was written, or "" for anything else.
pub fn cut(value: Option<&Value>, most: usize) -> String {
    value.and_then(Value::as_str).unwrap_or_default().chars().take(most).collect()
}

/// So many characters of a text from its start.
pub fn start_of(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// Whether the value is `true`, and not only something like it.
pub fn is_true(value: Option<&Value>) -> bool {
    value == Some(&Value::Bool(true))
}

/// Whether there's something in it. Nothing, zero, "" and what's empty don't count.
pub fn is_something(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(yes)) => *yes,
        Some(Value::Number(number)) => number.as_f64() != Some(0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(list)) => !list.is_empty(),
        Some(Value::Object(object)) => !object.is_empty(),
    }
}

/// What Python counts as space, which is a little more than Rust does.
pub fn is_space(character: char) -> bool {
    character.is_whitespace() || ('\x1c'..='\x1f').contains(&character)
}

pub fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// Rounds to a whole number, and halves to the even one: 0.5 is 0 and 1.5 is 2.
pub fn round(value: f64) -> f64 {
    value.round_ties_even()
}

/// Rounds to so many digits after the point, going by what the number exactly is: 2.675 is a little less, so it's 2.67.
pub fn round_to(value: f64, digits: usize) -> f64 {
    format!("{value:.digits$}").parse().unwrap_or(value)
}

/// "1 spool" or "3 spools".
pub fn plural(count: usize, word: &str) -> String {
    if count == 1 { format!("{count} {word}") } else { format!("{count} {word}s") }
}

/// A link has to be one that a browser opens as a page. None is fine too.
pub fn check_link(link: &str) -> Result<(), String> {
    if link.is_empty() || link.starts_with("http://") || link.starts_with("https://") {
        return Ok(());
    }
    Err("The link needs to start with http:// or https://".to_owned())
}
