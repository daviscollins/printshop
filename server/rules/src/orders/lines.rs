//! What's looked for in a line of an order, of filament and of anything else: prices, quantities, sizes and codes.

use crate::catalog::CATALOG;
use crate::pattern::{Captures, Look, Regex, group};
use crate::values::trim;
use std::collections::BTreeSet;

/// $19.99, or 19.99 EUR.
const PRICE: &str = r"(?:US\s?)?[$€£]\s?\d[\d,.]*|\b\d[\d,]*\.\d\d\s?(?:USD|EUR|GBP|CAD)\b";

crate::patterns! {
    NOT_PLAIN = "[^a-z0-9]+";
    /// The longest first, or PLA would be found in "PLA Basic".
    LINE = &format!(r"(?i)(?<![\w-])({})(?![\w+-])", lines().join("|"));
    /// Bambu's 5-digit color codes, "(30105)". Letters stand in for digits a screenshot reading got wrong.
    COLOR_CODES = r"[(\[{]\s*([0-9OoIl|]{5}(?:[\s,/&+]+[0-9OoIl|]{5})*)\s*[)\]}]?";
    /// "1 kg", or "250 g*4" for a pack.
    SIZE = r"(?i)(?<![\d.])(\d+(?:\.\d+)?)\s*(kg|g)\b(?:\s?\*\s?(\d{1,2}))?";
    ANY_PRICE = &format!("(?i){PRICE}");
    ONLY_PRICE = &format!("(?i)^(?:{PRICE})$");
    /// Qty: 2
    QUANTITY = r"(?i)\b(?:qty|quantity)\s*[:.]?\s*[x×]?\s*(\d{1,2})\b";
    /// x2
    TIMES = r"(?i)(?<![\w*])[x×✕]\s?(\d{1,2})(?![\d.]|\s*(?:mm|cm|kg|g)\b)";
    /// 2x
    TIMES_AFTER = r"(?i)(?<![\w.$€£*/-])(\d{1,2})\s?[x×✕](?![\w])";
    ONLY_NUMBER = r"^\d{1,2}$";
}

fn lines() -> Vec<String> {
    let lines: BTreeSet<&str> = CATALOG.iter().map(|color| &*color.line).collect();
    let mut lines: Vec<&str> = lines.into_iter().collect();
    lines.sort_by_key(|line| std::cmp::Reverse(line.chars().count()));
    lines.into_iter().map(|line| fancy_regex::escape(line).into_owned()).collect()
}

pub(super) fn line_pattern() -> &'static Regex {
    &LINE
}

pub fn normalize(text: &str) -> String {
    NOT_PLAIN.replace_in(&text.to_lowercase(), " ").trim().to_owned()
}

/// The filament line a row names, like "PETG Basic".
pub fn line_in(row: &str) -> Option<&'static str> {
    let name = group(&LINE.first_in(row)?, 1).to_lowercase();
    CATALOG.iter().map(|color| &*color.line).find(|line| line.to_lowercase() == name)
}

pub(super) fn color_codes(row: &str) -> Vec<Captures<'_>> {
    COLOR_CODES.all_in(row)
}

/// Grams in a spool, and spools in a pack.
pub(super) fn size(row: &str) -> Option<(f64, i64)> {
    let found = SIZE.first_in(row)?;
    let size: f64 = group(&found, 1).parse().ok()?;
    let grams = if group(&found, 2).to_lowercase() == "kg" { size * 1000.0 } else { size };
    Some((grams, group(&found, 3).parse().unwrap_or(1)))
}

pub fn quantity_in<Row: AsRef<str>>(rows: &[Row]) -> Option<i64> {
    let patterns: [&Regex; 3] = [&QUANTITY, &TIMES, &TIMES_AFTER];
    patterns.into_iter().find_map(|pattern| {
        rows.iter().find_map(|row| {
            let without_size = SIZE.replace_in(row.as_ref(), " ");
            let number = group(&pattern.first_in(&without_size)?, 1).parse().ok()?;
            (1..=99).contains(&number).then_some(number)
        })
    })
}

/// A number in a row of its own, like the badge on a product picture.
pub fn is_bare_quantity(row: &str) -> Option<i64> {
    if ONLY_NUMBER.is_in(row) { row.parse().ok().filter(|number| *number >= 1) } else { None }
}

/// The only bare number in the rows, or None if there are none or several.
pub fn bare_quantity(rows: &[String]) -> Option<i64> {
    let mut numbers = rows.iter().filter_map(|row| is_bare_quantity(row));
    numbers.next().filter(|_| numbers.next().is_none())
}

pub fn has_price(rows: &[String]) -> bool {
    rows.iter().any(|row| ANY_PRICE.is_in(row))
}

pub(super) fn without_prices(row: &str) -> String {
    ANY_PRICE.replace_in(row, " ")
}

pub(super) fn is_only_a_price(row: &str) -> bool {
    ONLY_PRICE.is_in(trim(row))
}
