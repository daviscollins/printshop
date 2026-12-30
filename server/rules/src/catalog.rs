//! Bambu's official filament colors, from Bambu Studio's source.

use crate::values::{text, trim};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

pub const JSON: &str = include_str!("catalog.json");

#[derive(Debug, Deserialize, Serialize)]
pub struct Color {
    pub line: String,
    pub id: String,
    pub name: String,
    pub code: String,
    pub sku: String,
    pub hex: Vec<String>,
    pub clear: bool,
}

pub static CATALOG: LazyLock<Vec<Color>> =
    LazyLock::new(|| serde_json::from_str(JSON).expect("the catalog is part of the program"));

/// #RRGGBB from the ways Bambu writes a color, with or without # and transparency.
pub fn hex_color(value: &str) -> Option<String> {
    let digits = trim(value).trim_start_matches('#');
    let is_color = matches!(digits.len(), 6 | 8) && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    is_color.then(|| format!("#{}", digits[..6].to_uppercase()))
}

/// Those in a list that are colors.
pub fn hex_colors<'a>(values: impl IntoIterator<Item = &'a Value>) -> Vec<String> {
    values.into_iter().filter_map(|value| hex_color(&text(Some(value), 100))).collect()
}

/// The catalog's entry for a spool. `code` is Bambu's "G00-K00": the filament's id without GF, then the color's code.
pub fn find_color(filament: &str, code: &str, line: &str, hexes: &[String]) -> Option<&'static Color> {
    let mut candidates: Vec<&Color> = CATALOG.iter().filter(|color| color.id == filament).collect();
    if candidates.is_empty() {
        let line = line.to_lowercase();
        candidates = CATALOG.iter().filter(|color| color.line.to_lowercase() == line).collect();
    }
    let code = code.split_once('-').map_or("", |(_, code)| code);
    let by_code = candidates.iter().find(|color| !code.is_empty() && color.code == code);
    let by_hex = || {
        let is_same = |color: &&&Color| color.hex.iter().map(|hex| hex.to_uppercase()).eq(hexes.iter().cloned());
        candidates.iter().find(is_same).filter(|_| !hexes.is_empty())
    };
    by_code.or_else(by_hex).copied()
}
