//! Turns a Bambu store order (screenshot, email, PDF or pasted text) into a list of spools and accessories.
//!
//! The store prints a 5-digit color code after every filament color, e.g. "Black (30105) / Refill / 1 kg". Those codes
//! are unique in the catalog, so a code is an exact match. A color name without a code is accepted only with its
//! material close by, and is marked for checking. `accessories` finds the rest.

pub mod accessories;
pub mod email;
pub mod import;
pub mod lines;

use crate::catalog::{CATALOG, Color};
use crate::html;
use crate::parts::Kind;
use crate::pattern::{Captures, Look, group};
use crate::values::{start_of, trim};
use accessories::{find_parts, find_product};
use lines::{
    bare_quantity, color_codes, has_price, is_bare_quantity, line_in, line_pattern, normalize, quantity_in, size,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const MOST_ROWS: usize = 4000;
const MOST_UNSURE: usize = 12;
const LONGEST: usize = 200;

const NOT_SUPPORTED: &str =
    "That file type isn't supported. Use a screenshot, an .eml email, a PDF, or paste the text.";
const NEW_COLOR: &str =
    "This color isn't in the built-in list yet, so check the name. You can set the color after adding it.";
const MIXED_PACK: &str = "A mixed pack. It was split evenly between the colors, so check the counts.";
pub(crate) const NO_QUANTITY: &str = "No quantity found, so check it.";

crate::patterns! {
    /// The 1 in "x1" is easily misread.
    MISREAD_ONE = r"(?<!\w)[xX][tlI|](?!\w)";
    WEB_PAGE = r"(?i)<(?:html|body|table|div|td)\b";
    MATERIAL = r"(?:PLA|PETG|PET|ABS|ASA|TPU|PC|PVA|PA6|PAHT|PPA|PPS)\b";
    ORDER_NUMBER = r"(?i)\border\s*(?:no\.?|number|id|#)?\s*[:#]?\s*#?\s*([A-Z]{0,5}[-_]?\d{6,24}[A-Z0-9]*)\b";
    SPACES = r"[ \t\u{a0}\u{200b}-\u{200d}\u{feff}]+";
    PACK = r"(?i)\bpack\b";
    SIZE_FIRST = r"^0\.\d mm ";
    SPOOL_WORDS = r"(?i)\b(refill|with spool)\b";
    REFILL = r"(?i)\brefill\b";
    BETWEEN_CODES = r"[\s,/&+]+";
    BETWEEN_NAMES = r"\s[-–/]\s";
    SLASH_OR_KG = r"/|\bkg\b";
    BARE_CODE = r"(?<!\d)(\d{5})(?!\d)";
    TOTALS = r"(?i)\b(subtotal|total|shipping|discount)\b";
}

/// One line of an order: some spools of one filament, or an accessory.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub sku: String,
    pub line: String,
    pub color: String,
    pub hex: Vec<String>,
    pub clear: bool,
    pub qty: i64,
    /// Grams in a spool.
    pub total: f64,
    pub refill: bool,
    /// Why the owner should look at it again, or "".
    pub check: String,
    /// What only accessories have.
    #[serde(flatten)]
    pub accessory: Option<Accessory>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Accessory {
    pub part: Kind,
    /// The printer families it's said to be for. None means it doesn't say, or says all.
    #[serde(default)]
    pub printers: Vec<String>,
    #[serde(default)]
    pub size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fits: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub for_models: Option<Vec<String>>,
}

impl Item {
    pub fn kind(&self) -> Option<Kind> {
        self.accessory.as_ref().map(|accessory| accessory.part)
    }
}

/// What was found in an order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    pub items: Vec<Item>,
    /// Rows that look like filament but aren't recognized.
    pub unsure: Vec<String>,
    /// Its number, or "".
    pub order: String,
    /// The day it was sent, or "" if the file doesn't say.
    pub date: String,
    /// Whether it was read from a picture.
    pub ocr: bool,
}

/// A filament in the order. It has several colors if it's a mixed pack.
struct Found {
    row: usize,
    colors: Vec<Shade>,
    is_sure: bool,
    note: &'static str,
}

/// A color, which may be newer than the catalog.
struct Shade {
    sku: String,
    line: String,
    name: String,
    hex: Vec<String>,
    clear: bool,
}

impl From<&Color> for Shade {
    fn from(color: &Color) -> Self {
        Self {
            sku: color.sku.clone(),
            line: color.line.clone(),
            name: color.name.clone(),
            hex: color.hex.clone(),
            clear: color.clear,
        }
    }
}

/// The catalog's color with a code.
pub(crate) fn by_sku(sku: &str) -> Option<&'static Color> {
    CATALOG.iter().rev().find(|color| color.sku == sku)
}

pub fn is_picture(raw: &[u8]) -> bool {
    let is_webp = raw.starts_with(b"RIFF") && raw.get(8..12) == Some(b"WEBP");
    is_webp || raw.starts_with(b"\x89PNG\r\n\x1a\n") || raw.starts_with(b"\xff\xd8\xff")
}

/// What's in a picture that was read in two ways, since each catches things the other misses.
pub fn read_picture(readings: [&str; 2]) -> Order {
    let [first, second] = readings.map(|text| parse(&MISREAD_ONE.replace_in(text, "x1")));
    Order { ocr: true, ..combine(first, second) }
}

/// What's in an email. It says it twice, as a web page and as plain text, and the one that more is found in counts.
pub fn read_email(raw: &[u8]) -> Result<Order, String> {
    let email = email::read(raw)?;
    let most = email.versions.iter().rev().max_by_key(|version| parse(version).items.len());
    let text = format!("{}\n{}", email.subject, most.map_or("", |version| version));
    Ok(Order { date: email.date, ..parse(&text) })
}

/// What's in a web page or a plain text.
pub fn read_text(raw: &[u8]) -> Result<Order, String> {
    let text = std::str::from_utf8(raw).map_err(|_| NOT_SUPPORTED)?;
    let is_page = WEB_PAGE.is_in(&start_of(text, 20_000));
    Ok(if is_page { parse(&html::text_of(text)) } else { parse(text) })
}

/// Two readings of the same picture. The one that's sure about more leads.
pub fn combine(first: Order, second: Order) -> Order {
    let sure = |order: &Order| order.items.iter().filter(|item| item.check.is_empty()).count();
    let (mut main, extra) = if sure(&second) > sure(&first) { (second, first) } else { (first, second) };
    let of_kind = |order: &Order, kind: Option<Kind>| -> Vec<Item> {
        order.items.iter().filter(|item| item.kind() == kind).cloned().collect()
    };
    let skus: BTreeSet<String> = main.items.iter().map(|item| item.sku.clone()).collect();
    let mut more: Vec<Item> = of_kind(&extra, None).into_iter().filter(|item| !skus.contains(&item.sku)).collect();
    // They can spell an accessory differently, so only add some if the other reading saw more of that kind
    for kind in [Kind::Plate, Kind::Nozzle, Kind::Gear, Kind::Care] {
        let (seen, also_seen) = (of_kind(&main, Some(kind)), of_kind(&extra, Some(kind)));
        if also_seen.len() > seen.len() {
            let names: BTreeSet<String> = seen.iter().map(name_without_size).collect();
            more.extend(also_seen.into_iter().filter(|item| !names.contains(&name_without_size(item))));
        }
    }
    main.items.extend(more);
    if main.order.is_empty() {
        main.order = extra.order;
    }
    if !main.items.is_empty() {
        main.unsure.clear();
    }
    main
}

fn name_without_size(item: &Item) -> String {
    SIZE_FIRST.replace_in(&item.line, "").to_lowercase()
}

// ── finding what was ordered in the text ──

pub fn parse(text: &str) -> Order {
    let rows = split_lines(text).map(|row| trim(&SPACES.replace_in(row, " ")).to_owned());
    let rows: Vec<String> = rows.filter(|row| !row.is_empty()).take(MOST_ROWS).collect();
    let (found, mut unsure) = find_colors(&rows);
    let (mut items, taken) = make_items(&rows, &found);
    items.extend(find_parts(&rows, &taken));
    for (at, row) in rows.iter().enumerate() {
        let is_pack = PACK.is_in(row) && MATERIAL.is_in(row);
        if is_pack && !found.iter().any(|found| (at..=at + 3).contains(&found.row)) {
            unsure.push(start_of(row, LONGEST));
        }
    }
    let mut seen = BTreeSet::new();
    unsure.retain(|row| seen.insert(row.clone()));
    unsure.truncate(MOST_UNSURE);
    let number = ORDER_NUMBER.first_in(&rows.join("\n")).map(|found| group(&found, 1).to_uppercase());
    Order { items: merge(items), unsure, order: number.unwrap_or_default(), ..Order::default() }
}

/// The lines of a text, whatever ends them.
fn split_lines(text: &str) -> impl Iterator<Item = &str> {
    // An empty line doesn't count anyway, so it makes no difference that \r\n is two of these
    text.split(|letter: char| {
        matches!(letter, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}')
    })
}

/// Adds up items that are listed more than once.
pub fn merge(items: Vec<Item>) -> Vec<Item> {
    let mut merged: Vec<Item> = Vec::new();
    for item in items {
        let is_same = |other: &&mut Item| {
            (&other.sku, other.refill, other.total.to_bits()) == (&item.sku, item.refill, item.total.to_bits())
        };
        if let Some(same) = merged.iter_mut().find(is_same) {
            same.qty += item.qty;
            if same.check.is_empty() {
                same.check = item.check;
            }
        } else {
            merged.push(item);
        }
    }
    merged
}

/// The filaments, and the rows that look like one but aren't recognized.
fn find_colors(rows: &[String]) -> (Vec<Found>, Vec<String>) {
    let (mut found, mut unsure) = (Vec::new(), Vec::new());
    for (at, row) in rows.iter().enumerate() {
        let material = rows[at.saturating_sub(3)..=at].iter().rev().find_map(|row| line_in(row));
        let mut matches = find_codes(at, row, material);
        if matches.is_empty() {
            matches.extend(find_bare_code(at, row));
        }
        if matches.is_empty()
            && let Some(material) = material
            && SPOOL_WORDS.is_in(row)
            && size(row).is_some()
        {
            if let Some(color) = find_color_name(&line_pattern().replace_in(row, " "), material) {
                let note = "Matched by color name only.";
                matches.push(Found { row: at, colors: vec![color.into()], is_sure: false, note });
            } else {
                unsure.push(start_of(&rows[at.saturating_sub(1)..=at].join(" "), LONGEST));
            }
        }
        found.extend(matches);
    }
    (found, unsure)
}

/// Color codes in brackets.
fn find_codes(at: usize, row: &str, material: Option<&str>) -> Vec<Found> {
    color_codes(row).iter().filter_map(|found| read_codes(at, row, material, found)).collect()
}

fn read_codes(at: usize, row: &str, material: Option<&str>, found: &Captures) -> Option<Found> {
    let codes: Vec<String> = BETWEEN_CODES
        .pieces(group(found, 1))
        .into_iter()
        .filter(|code| !code.is_empty())
        .map(|code| code.replace(['O', 'o'], "0").replace(['I', 'l', '|'], "1"))
        .collect();
    let colors: Vec<&Color> = codes.iter().filter_map(|code| by_sku(code)).collect();
    let before = &row[..found.get(0)?.start()];
    if let Some(first) = colors.first()
        && colors.len() == codes.len()
    {
        let is_named = normalize(before).contains(&normalize(&first.name));
        let is_sure = colors.len() > 1 || is_named || material == Some(&*first.line);
        return Some(Found { row: at, colors: colors.into_iter().map(Shade::from).collect(), is_sure, note: "" });
    }
    let (Some(material), [code]) = (material, &codes[..]) else { return None };
    if !SLASH_OR_KG.is_in(row) {
        return None;
    }
    // Newer than the catalog
    let name = BETWEEN_NAMES.pieces(trim(before)).pop().unwrap_or_default().trim_matches([' ', '-', '–']);
    let name = if name.is_empty() { format!("Color {code}") } else { start_of(name, 60) };
    let color = Shade { sku: code.clone(), line: material.to_owned(), name, hex: Vec::new(), clear: false };
    Some(Found { row: at, colors: vec![color], is_sure: false, note: NEW_COLOR })
}

/// A code whose brackets were lost in a screenshot. Its color has to be named too.
fn find_bare_code(at: usize, row: &str) -> Option<Found> {
    let codes = BARE_CODE.all_in(row);
    let mut named = codes.iter().filter_map(|code| by_sku(group(code, 1)));
    let color = named.find(|color| contains_phrase(row, &color.name))?;
    Some(Found { row: at, colors: vec![color.into()], is_sure: true, note: "" })
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    format!(" {} ", normalize(text)).contains(&format!(" {} ", normalize(phrase)))
}

/// The color of a line that's named in the text. The longest name wins: Jade White over White.
fn find_color_name(text: &str, line: &str) -> Option<&'static Color> {
    let named = CATALOG.iter().filter(|color| color.line == line && contains_phrase(text, &color.name));
    named.rev().max_by_key(|color| color.name.chars().count())
}

/// The items, and the rows that belong to them.
fn make_items(rows: &[String], found: &[Found]) -> (Vec<Item>, BTreeSet<usize>) {
    let (mut items, mut taken, mut is_above) = (Vec::new(), BTreeSet::new(), None);
    for (n, one) in found.iter().enumerate() {
        let from = if n == 0 { 0 } else { found[n - 1].row + 1 };
        let following = found.get(n + 1).map_or(rows.len(), |next| next.row);
        let (start, end) = find_block(rows, one.row, from, following);
        taken.extend(rows_of(rows, one.row, start, end));
        let mut block = &rows[start..end.min(start + 9)];
        if following == rows.len() {
            block = &block[..find_totals(block, one.row - start)];
        }

        // Some pages put the quantity over the title
        let is_above = *is_above.get_or_insert_with(|| start > 0 && is_bare_quantity(&rows[start - 1]).is_some());
        let quantity = quantity_in(block).or_else(|| {
            if is_above {
                if start > from { is_bare_quantity(&rows[start - 1]) } else { None }
            } else {
                bare_quantity(block)
            }
        });

        let (grams, packs) = find_size(std::iter::once(&rows[one.row]).chain(block));
        let is_refill = rows[one.row..end.min(one.row + 2)].iter().any(|row| REFILL.is_in(row));
        items.extend(split_colors(one, quantity, packs, grams, is_refill));
    }
    (items, taken)
}

/// The first and the end of the rows about one filament: from its title up to the next item's title. `from` is the
/// first row that can be its own.
fn find_block(rows: &[String], row: usize, from: usize, following: usize) -> (usize, usize) {
    let is_title = |at: usize| line_in(&rows[at]).is_some();
    let mut start = row;
    while start > from && row - start < 3 && !is_title(start) {
        start -= 1;
    }
    if !is_title(start) {
        start = row;
    }
    let mut end = following;
    while end > row + 1 && end < rows.len() && !is_title(end) && following - end < 3 {
        end -= 1;
    }
    if following < rows.len() && !is_title(end) {
        end = following;
    }
    // An accessory can come before the next filament
    let end = end.max(row + 1);
    (start, (row + 1..end).find(|at| find_product(&rows[*at]).is_some()).unwrap_or(end))
}

/// A filament's rows, up to its price.
fn rows_of(rows: &[String], row: usize, start: usize, end: usize) -> std::ops::RangeInclusive<usize> {
    start..=(row + 1..end).find(|at| has_price(&rows[*at..=*at])).unwrap_or(end - 1)
}

/// Where the totals begin, or the end.
fn find_totals(block: &[String], after: usize) -> usize {
    (after + 1..block.len()).find(|at| TOTALS.is_in(&block[*at])).unwrap_or(block.len())
}

/// Grams in a spool, and spools in a pack.
fn find_size<'a>(rows: impl IntoIterator<Item = &'a String>) -> (f64, i64) {
    let Some((grams, packs)) = rows.into_iter().find_map(|row| size(row)) else { return (1000.0, 1) };
    (if (50.0..=10000.0).contains(&grams) { grams } else { 1000.0 }, packs)
}

/// One item for each color, with an even share of the spools.
fn split_colors(found: &Found, quantity: Option<i64>, packs: i64, grams: f64, refill: bool) -> Vec<Item> {
    let mut check = match (found.is_sure, found.note) {
        (true, _) => String::new(),
        (false, "") => "Check this one.".to_owned(),
        (false, note) => note.to_owned(),
    };
    if quantity.is_none() {
        check = trim(&format!("{} {NO_QUANTITY}", found.note)).to_owned();
    }
    let count = found.colors.len() as i64;
    if count > 1 {
        MIXED_PACK.clone_into(&mut check);
    }
    let all = quantity.unwrap_or(1) * packs;
    let items = (0..count).zip(&found.colors).map(|(at, color)| Item {
        sku: color.sku.clone(),
        line: color.line.clone(),
        color: color.name.clone(),
        hex: color.hex.clone(),
        clear: color.clear,
        qty: (all / count + i64::from(at < all % count)).max(1),
        total: grams,
        refill,
        check: check.clone(),
        accessory: None,
    });
    items.collect()
}
