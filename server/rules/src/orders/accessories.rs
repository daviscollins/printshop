//! Finds accessories in an order: plates, hotends, AMS units and spares.
//!
//! They have no codes, so they're recognized by product name, and need a price or a quantity next to them. Anything
//! else that looks like a product is offered with a quantity of 0.

use super::lines::{
    bare_quantity, color_codes, has_price, is_bare_quantity, is_only_a_price, line_in, normalize, quantity_in,
    without_prices,
};
use super::{Accessory, Item, NO_QUANTITY};
use crate::parts::Kind;
use crate::pattern::{Look, Regex, group};
use crate::values::{start_of, trim};
use std::collections::BTreeSet;
use std::sync::LazyLock;

const MOST_PARTS: usize = 40;
/// Anything longer is a paragraph, not a product.
const LONGEST_ROW: usize = 130;
const NOT_KNOWN: &str = "Not a product printshop knows. Press + if you want to add it.";
const HIGH_FLOW: &str = "High flow hotend";

/// The products it knows: kind, name to use ("" for the name on the order), and what to look for. The first match
/// wins, so spares for a hotend come before hotends.
const PRODUCTS: &[(Kind, &str, &str)] = &[
    (Kind::Care, "Silicone sock", r"silicone\s+socks?"),
    (Kind::Care, "Purge wiper", r"purge\s+wiper"),
    (Kind::Care, "Flow blocker", r"flow\s+blocker"),
    (Kind::Care, "Nozzle wiping pad", r"nozzle\s+wip(?:ing|er)s?(?:\s+pads?)?"),
    (Kind::Care, "AMS lite rotary spool holder", r"rotary\s+spool\s+holder"),
    (Kind::Care, "AMS lite feeder unit", r"AMS\s?lite\b.{0,24}\bfeeder|\bfeeder\b.{0,24}\bAMS\s?lite"),
    (Kind::Care, "Nozzle cleaning sponge", r"cleaning\s+sponge"),
    (Kind::Care, "Cleaning wipes", r"cleaning\s+wipes?"),
    (Kind::Care, "PTFE adapter cleaning pad", r"filament\s+cleaning\s+pad"),
    (Kind::Care, "Molecular sieve desiccant", r"molecular\s+sieve"),
    (Kind::Care, "Silicone desiccant", r"silic(?:one|a)(?:\s+gel)?\s+desiccant"),
    (Kind::Care, "Desiccant", r"\bdesiccants?\b"),
    (Kind::Care, "PTFE tube", r"\bPTFE\s+tub(?:e|es|ing)\b(?!\s+bracket)"),
    (Kind::Care, "FEP tube", r"\bFEP\s+tub(?:e|es|ing)\b"),
    (Kind::Care, "Grease for Toolhead", r"\bgrease\s+for\s+(?:the\s+)?tool\s?head|tool\s?head\s+grease"),
    (Kind::Care, "Lubricant grease", r"\bgrease\b"),
    (Kind::Care, "Lubricant oil", r"lubricant\s+oil|lubricating\s+oil"),
    (Kind::Care, "Glue stick", r"glue\s+sticks?"),
    (Kind::Care, "Liquid glue", r"liquid\s+glue"),
    (Kind::Care, "Filament cutter", r"filament\s+cutter(?!\s+(?:lever|stopper))"),
    (Kind::Care, "Maintenance kit", r"maintenance\s+kit"),
    (Kind::Care, "Scraper", r"\bscrapers?\b"),
    (Kind::Care, "Air filter", r"(?:air|carbon|hepa)\s+filter"),
    (Kind::Care, "Unclogging pin", r"unclogging"),
    (
        Kind::Care,
        "",
        r"heating\s+assembly|cutter\s+(?:lever|stopper)|tube\s+bracket|\bbelts?\b|cooling\s+fan|\bthermistor\b",
    ),
    (Kind::Plate, "Cool Plate SuperTack Pro", r"super\s?tack\s+pro"),
    (Kind::Plate, "Cool Plate SuperTack", r"super\s?tack"),
    (Kind::Plate, "Textured PEI plate", r"(?<!dual[- ])textured\s+pei"),
    (Kind::Plate, "Dual-texture PEI plate", r"dual[- ]textured?"),
    (Kind::Plate, "", r"\bholo\w*\b.{0,40}\b(?:plate|sheet)\b|\b(?:plate|sheet)\b.{0,40}\bholo|effect\s+plate"),
    (Kind::Plate, "Smooth PEI plate", r"smooth\s+pei"),
    (Kind::Plate, "Engineering plate", r"engineering\s+plate"),
    (
        Kind::Plate,
        "",
        r"\b(?:build|cool|print|PEI|PEO|PET|glacier|temp(?:erature)?|spring\s+steel)\s+(?:plate|sheet)s?\b",
    ),
    (Kind::Other, "AMS 2 Pro switching adapter", r"switching\s+adapter"),
    (Kind::Other, "AMS 3P filament dryer", r"filament\s+dryer\b.{0,12}\bAMS\s?3P|\bAMS\s?3P\b.{0,12}\bdryer"),
    (Kind::Other, "External AMS buffer", r"buffer\s+for\s+external\s+AMS|external\s+AMS\s+buffer"),
    (Kind::Other, "Ceramic bypass feed", r"ceramic\s+bypass"),
    (Kind::Other, "BirdsEye camera", r"birds?.?\s?eye\s+camera"),
    (Kind::Other, "DrawTool", r"\bdraw\s?tool"),
    (Kind::Other, "CutTool", r"\bcut\s?tool"),
    (Kind::Other, "Filament Track Switch", r"filament\s+track\s+switch"),
    (Kind::Other, "", r"\bAMS\b.{0,24}\b(?:adapter|hub|power|cable|mount|riser|kit|buffer)\b|filament\s+buffer"),
    (Kind::Gear, "AMS 2 Pro", r"\bAMS\s?2\s?Pro\b"),
    (Kind::Gear, "AMS HT", r"\bAMS\s?HT\b"),
    (Kind::Gear, "AMS lite", r"\bAMS\s?lite\b"),
    (Kind::Gear, "AMS", r"^\W*(?:bambu(?:\s+lab)?\s+)?AMS\b(?!\s?3[HP])"),
    (
        Kind::Gear,
        "",
        r"\b3D\s+printer\b(?!\s+(?:tool|part|stand|mat|accessor))|\b(?:P2S|P1S|A1(?:\s?mini)?|[HP]3C)\s+combo\b",
    ),
    (Kind::Tool, "PrintTool", r"\bprint\s?tool\b"),
    (Kind::Nozzle, "Hotend for 2.85 mm filament", r"hot\s?ends?\b.{0,12}\b2\.85|\b2\.85.{0,20}\bhot\s?ends?\b"),
    (Kind::Nozzle, HIGH_FLOW, r"high[- ]flow.{0,40}(?:hot\s?end|nozzle)"),
    (Kind::Nozzle, "Hotend kit", r"hot\s?ends?\s+kit"),
    (Kind::Nozzle, "Hotend", r"hot\s?ends?\b"),
    (Kind::Nozzle, "Nozzle", r"\bnozzles?\b"),
    (
        Kind::Other,
        "",
        r"damper\s+feet|spool\s+holder|reusable\s+spool|\btool\s?kit\b|\bled\b.{0,20}\blight|\bcamera\b|\btouchscreen\b|cyberbrick|vision\s+encoder",
    ),
];

static KNOWN: LazyLock<Vec<(Kind, &str, Regex)>> = LazyLock::new(|| {
    let ready = |pattern| Regex::new(&format!("(?i){pattern}")).expect("a pattern that's valid");
    PRODUCTS.iter().map(|(kind, name, pattern)| (*kind, *name, ready(pattern))).collect()
});

/// By the first letter.
const MATERIALS: [(char, &str); 3] = [('h', "Hardened steel"), ('s', "Stainless steel"), ('t', "Tungsten carbide")];

crate::patterns! {
    NOZZLE_MATERIAL = r"(?i)(?:hardened|stainless)(?:\s+steel)?|tungsten(?:\s+carbide)?";
    /// In "0.2 / 0.4 mm" only the last one has its unit.
    NOZZLE_SIZE = r"(?i)(?<![\d.])(0\.[2-8])0?(?:\s?mm|(?=\s*(?:[+/&,]|and\b)\s*0\.[2-8]))";
    ONE_SIZE = r"(?<![\d.])(0\.[2-8])\s?mm";
    SIZE_FIRST = r"^0\.\d mm ";
    /// Capitals only: "x1" is a quantity.
    PRINTER = r"(?<![\w-])(?:X1(?:\s?-?Carbon|C|E)?|X2D?|P1[SP]?|P2S?|A1(?:\s?mini)?|A2L?|H2[DSC]?|H3C?|P3C)(?![\w-])";
    A1_SERIES = r"(?i)\bA1\s+series\b";
    UNIVERSAL = "(?i)universal|all printers";
    TOTALS = r"(?i)\b(?:sub\s?total|order\s+total|grand\s+total|order\s+summary)\b";
    ADS = r"(?i)you\s+may\s+also|also\s+(?:like|bought)|recommend|best\s?sellers?|shop\s+now";
    NOT_A_PRODUCT = r"(?i)\b(?:shipping|ship to|discount|coupon|tax|total|payment|visa|mastercard|paypal|order|thank|track|address|invoice|refund|return|gift\s?card|points?|saved?|qty|quantity|delivery|delivered|estimated|warranty|review|help|contact|view|buy again|arriv\w+|street|usd)\b|@|https?:|\b[A-Z]{2}\s+\d{5}\b";
    QUANTITIES = r"(?i)\b(?:qty|quantity)\s*[:.]?\s*[x×]?\s*\d{1,2}\b|(?<![\w*/.])[x×✕*]\s?\d{1,2}(?![\w.])|(?<![\w.$])\d{1,2}\s?[x×✕](?!\w)";
    SPACES = r"\s+";
    BRAND = r"(?i)^\W*bambu(?:\s+lab)?\s+(?=\w)";
    /// What a screenshot reading picks up at the start of a line.
    SPECKS = r"^(?:[\W_]+|\d\s+(?=\S*[/\d]))";
    STAR_LAST = r"\s\*\s?(\d{1,2})$";
    UNFINISHED = r"(?i)(?:\bfor|\bwith|\band|[-–/&])\W*$";
    WORD = "[A-Za-z]{3,}";
    ONLY_REPEATS = r"^\W*(?:Hotend|SuperTack Series)\b.*$";
    SERIES_LAST = r"(?i)\s*series$";
    NOT_WORDS_FIRST = r"^\W+";
}

/// What a title says it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: Kind,
    /// "" for a kind it knows without a name of its own, and None for something it doesn't know.
    pub name: Option<&'static str>,
}

/// Where a product starts.
struct Head {
    row: usize,
    product: Product,
}

/// The accessory that a text names.
pub fn find_product(text: &str) -> Option<Product> {
    if text.chars().count() > LONGEST_ROW {
        return None;
    }
    let (kind, name, _) = KNOWN.iter().find(|(_, _, pattern)| pattern.is_in(text))?;
    Some(Product { kind: *kind, name: Some(name) })
}

/// A product line without its price, quantity and the brand.
pub fn clean(row: &str) -> String {
    let row = QUANTITIES.replace_in(&without_prices(row), " ");
    let row = SPACES.replace_in(&row, " ");
    let row = BRAND.replace_in(trim(&row), "");
    let row = SPECKS.replace_in(&row, "");
    start_of(row.trim_matches([' ', '-', '–', '|', ',', ':', ';', '*', '•', '.', '_']), 90)
}

/// Like `quantity_in`, but a row can also end in "*2", and "P1S x1" isn't confused by the printer's name.
pub fn row_quantity(row: &str) -> Option<i64> {
    if row.chars().count() < 4 {
        return quantity_in(&[row]);
    }
    let row = PRINTER.replace_in(row, " ");
    quantity_in(&[STAR_LAST.replace_with(&row, |found| format!(" x{}", group(found, 1)))])
}

/// Accessories in the rows that aren't `taken` by a filament.
pub fn find_parts(rows: &[String], taken: &BTreeSet<usize>) -> Vec<Item> {
    let stop = last_row(rows, taken);
    let mut heads = find_known(rows, stop, taken);
    heads.extend(find_unknown(rows, stop, taken, &heads));
    heads.sort_by_key(|head| head.row);
    // Some pages put the quantity over the title
    let before = heads.first().and_then(|head| head.row.checked_sub(1)).filter(|before| !taken.contains(before));
    let is_above = before.is_some_and(|before| is_bare_quantity(&rows[before]).is_some());
    let mut items = Vec::new();
    for (at, head) in heads.iter().enumerate() {
        let next = heads.get(at + 1).map_or(stop, |next| next.row);
        let next_taken = taken.range(head.row + 1..).next().copied().unwrap_or(stop);
        let block = &rows[head.row..next.min(head.row + 6).min(next_taken)];
        let quantity = find_quantity(rows, head.row, block, is_above);
        // Without either, it's only mentioned in passing
        if quantity.is_some() || has_price(block) {
            items.extend(split_set(make_item(head.product, block, quantity), block));
        }
    }
    items.truncate(MOST_PARTS);
    items
}

/// Where the products end: at the totals, or at the advertisements.
fn last_row(rows: &[String], taken: &BTreeSet<usize>) -> usize {
    let mut has_seen_product = false;
    for (at, row) in rows.iter().enumerate() {
        if ADS.is_in(row) || (has_seen_product && TOTALS.is_in(row)) {
            return at;
        }
        has_seen_product = has_seen_product || taken.contains(&at) || find_product(row).is_some();
    }
    rows.len()
}

fn find_known(rows: &[String], stop: usize, taken: &BTreeSet<usize>) -> Vec<Head> {
    let (mut heads, mut last): (Vec<Head>, _) = (Vec::new(), None);
    for at in 0..stop {
        if taken.contains(&at) {
            last = None;
            continue;
        }
        let Some(product) = find_product(&rows[at]) else { continue };
        if let (Some(last), Some(head)) = (last, heads.last())
            && (is_option(rows, head, at, product) || is_wrapped(rows, last, at))
        {
            continue;
        }
        heads.push(Head { row: at, product: join_title(rows, at, product, last, taken) });
        last = Some(at);
    }
    heads
}

/// The option line under a title, or a title that wrapped.
fn is_option(rows: &[String], head: &Head, at: usize, product: Product) -> bool {
    let is_same = product.kind == head.product.kind && (product.kind != Kind::Care || product == head.product);
    if !is_same || at - head.row > 2 || has_price(&rows[head.row..at]) {
        return false;
    }
    if rows[head.row + 1..at].iter().any(|row| is_bare_quantity(row).is_some()) {
        return false;
    }
    row_quantity(&rows[at]).is_none() || rows[head.row..at].iter().all(|row| row_quantity(row).is_none())
}

/// A title that goes on in this row, like "Silicone Sock for" / "Hotend".
fn is_wrapped(rows: &[String], last: usize, at: usize) -> bool {
    rows[last + 1..at].iter().all(|row| is_only_a_price(row))
        && UNFINISHED.is_in(&rows[last])
        && row_quantity(&rows[last]).is_none()
}

/// A title that began in the row above: "Bambu High Flow" / "Hotend - H2/P2S/X2D" is a high flow hotend.
fn join_title(rows: &[String], at: usize, product: Product, last: Option<usize>, taken: &BTreeSet<usize>) -> Product {
    let Some(above) = at.checked_sub(1).filter(|above| !taken.contains(above) && Some(*above) != last) else {
        return product;
    };
    let title = &rows[above];
    if has_price(&rows[above..at]) || is_bare_quantity(title).is_some() || title.chars().count() >= 40 {
        return product;
    }
    let joined = find_product(&format!("{title} {}", rows[at]));
    joined.filter(|joined| joined.kind == product.kind && joined.name != Some("")).unwrap_or(product)
}

/// Products it doesn't know: a name, with a price right after it.
fn find_unknown(rows: &[String], stop: usize, taken: &BTreeSet<usize>, heads: &[Head]) -> Vec<Head> {
    let mut known: BTreeSet<usize> = heads.iter().map(|head| head.row).collect();
    let mut unknown = Vec::new();
    for at in 0..stop {
        if taken.contains(&at) || known.contains(&at) || !looks_like_product(&rows[at]) {
            continue;
        }
        let is_under_known = known.range(at.saturating_sub(3)..at).any(|head| !has_price(&rows[*head..at]));
        let is_near_filament = (1..=2).any(|above| at.checked_sub(above).is_some_and(|row| taken.contains(&row)));
        if is_under_known || (is_near_filament && !has_price(&rows[at..=at])) {
            continue;
        }
        let price = (at..stop.min(at + 4)).find(|row| has_price(&rows[*row..=*row]));
        if price.is_some_and(|price| (at + 1..=price).all(|row| !known.contains(&row) && !taken.contains(&row))) {
            unknown.push(Head { row: at, product: Product { kind: Kind::Other, name: None } });
            known.insert(at);
        }
    }
    unknown
}

fn looks_like_product(row: &str) -> bool {
    let name = clean(row);
    name.chars().count() <= 80
        && WORD.all_in(&name).len() >= 2
        && !(NOT_A_PRODUCT.is_in(row) || line_in(row).is_some() || !color_codes(row).is_empty())
}

fn find_quantity(rows: &[String], start: usize, block: &[String], is_above: bool) -> Option<i64> {
    block.iter().find_map(|row| row_quantity(row)).or_else(|| {
        if is_above {
            start.checked_sub(1).and_then(|above| is_bare_quantity(&rows[above]))
        } else {
            bare_quantity(block)
        }
    })
}

fn make_item(product: Product, block: &[String], quantity: Option<i64>) -> Item {
    let Product { kind, mut name } = product;
    let described: Vec<String> = block[..=end_of_description(block)].iter().map(|row| clean(row)).collect();
    let text = described.join(" ");
    if name.is_some_and(|name| name != HIGH_FLOW) {
        // The option can be more exact than the title: "SuperTack Series", then "SuperTack Pro"
        let is_exact = |known: &&(Kind, &str, Regex)| known.0 == kind && !known.1.is_empty() && known.2.is_in(&text);
        name = KNOWN.iter().find(is_exact).map(|(_, name, _)| *name).or(name);
    }
    let title = clean(&block[0]);
    let own_name = name.unwrap_or_default();
    let mut line = if own_name.is_empty() { title.clone() } else { own_name.to_owned() };
    let mut size = String::new();
    if matches!(kind, Kind::Nozzle | Kind::Tool)
        && let Some(found) = ONE_SIZE.first_in(&text)
    {
        group(&found, 1).clone_into(&mut size);
        if kind == Kind::Nozzle {
            line = with_size(&size, &line);
        }
    }
    let detail = describe(kind, own_name, &title, &find_option(block), &text);
    let check = match (name, quantity) {
        (None, _) => NOT_KNOWN,
        (Some(_), None) => NO_QUANTITY,
        (Some(_), Some(_)) => "",
    };
    Item {
        sku: sku(&line, &detail),
        line: start_of(&line, 80),
        color: start_of(&detail, 80),
        qty: if name.is_none() { 0 } else { quantity.unwrap_or(1) },
        check: check.to_owned(),
        accessory: Some(Accessory {
            part: kind,
            printers: listed_printers(kind, &text),
            size,
            note: None,
            fits: None,
            bed: None,
            for_models: None,
        }),
        ..Item::default()
    }
}

fn sku(line: &str, detail: &str) -> String {
    format!("p:{}", normalize(&format!("{line} {detail}")))
}

fn with_size(size: &str, name: &str) -> String {
    let mut letters = name.chars();
    let first: String = letters.next().into_iter().flat_map(char::to_lowercase).collect();
    format!("{size} mm {first}{}", letters.as_str())
}

/// A set of hotends, like "0.2mm + 0.4mm", is one of each size.
fn split_set(item: Item, block: &[String]) -> Vec<Item> {
    let Some(about) = item.accessory.as_ref().filter(|about| about.part == Kind::Nozzle) else { return vec![item] };
    let described: Vec<String> = block[..=end_of_description(block)].iter().map(|row| clean(row)).collect();
    let (title, options) = (described[0].clone(), described[1..].join(" "));
    // A title can list every size it's sold in, so what was picked under it counts first
    let Some(text) = [&options, &title].into_iter().find(|text| NOZZLE_SIZE.is_in(text)) else { return vec![item] };
    let found = NOZZLE_SIZE.all_in(text);
    let sizes: Vec<(&str, usize, usize)> =
        found.iter().filter_map(|size| size.get(0).map(|whole| (group(size, 1), whole.start(), whole.end()))).collect();
    if sizes.iter().all(|(size, ..)| *size == about.size) {
        return vec![item];
    }
    // Each size's material is written after it, or before it if the first one's is
    let is_before = NOZZLE_MATERIAL.is_in(&text[..sizes[0].1]);
    let edge = |at: usize| match (is_before, at) {
        (true, 0) => 0,
        (true, at) => sizes[at - 1].2,
        (false, at) => sizes.get(at).map_or(text.len(), |(_, start, _)| *start),
    };
    let materials = |text: &str| -> Vec<&'static str> {
        NOZZLE_MATERIAL.all_in(text).iter().filter_map(|found| material(group(found, 0))).collect()
    };
    let mut named = materials(text);
    if named.is_empty() {
        named = materials(&title);
    }
    let name = SIZE_FIRST.replace_in(&item.line, "");
    let mut items: Vec<Item> = Vec::new();
    for (at, (size, ..)) in sizes.iter().enumerate() {
        let is_there = |item: &Item| item.accessory.as_ref().is_some_and(|about| about.size == *size);
        if items.iter().any(is_there) {
            continue;
        }
        let its_own = materials(&text[edge(at)..edge(at + 1)]).first().copied();
        let only = if named.len() == 1 { named[0] } else { "" };
        let detail = its_own.unwrap_or(only);
        let line = format!("{size} mm {name}");
        let accessory = Accessory { size: (*size).to_owned(), ..about.clone() };
        let (sku, color) = (sku(&line, detail), detail.to_owned());
        items.push(Item { sku, line, color, accessory: Some(accessory), ..item.clone() });
    }
    items
}

fn material(word: &str) -> Option<&'static str> {
    let first = word.chars().next()?.to_ascii_lowercase();
    MATERIALS.into_iter().find(|(letter, _)| *letter == first).map(|(_, material)| material)
}

/// The last row about it. The price ends it, but it can sit beside the title with the option under it.
fn end_of_description(block: &[String]) -> usize {
    let mut end = (0..block.len()).find(|at| has_price(&block[*at..=*at])).unwrap_or(block.len() - 1);
    while end + 1 < block.len() && end < 5 {
        let row = &block[end + 1];
        if has_price(&block[end + 1..end + 2]) || NOT_A_PRODUCT.is_in(row) || is_bare_quantity(row).is_some() {
            break;
        }
        end += 1;
    }
    end
}

/// The row under the title that says which size, color or printer.
fn find_option(block: &[String]) -> String {
    for (at, row) in block.iter().enumerate().take(4).skip(1) {
        let text = clean(row);
        let own = PRINTER.replace_in(&text, "").replace("Series", "");
        let says_little = own.chars().filter(char::is_ascii_alphanumeric).count() < 3;
        if (has_price(&block[at..=at]) && text.is_empty())
            || is_bare_quantity(row).is_some()
            || says_little
            || ONLY_REPEATS.is_in(row)
        {
            continue;
        }
        return if NOT_A_PRODUCT.is_in(row) || text.chars().count() > 80 { String::new() } else { text };
    }
    String::new()
}

fn describe(kind: Kind, name: &str, title: &str, option: &str, text: &str) -> String {
    if kind == Kind::Tool {
        return if text.contains("2.85") { "For 2.85 mm filament".to_owned() } else { String::new() };
    }
    let is_titled = !name.is_empty() && option.is_empty() && normalize(title) != normalize(name);
    let mut detail = if is_titled { title } else { option }.to_owned();
    if kind == Kind::Nozzle
        && let Some(material) = NOZZLE_MATERIAL.first_in(text).and_then(|found| material(group(&found, 0)))
    {
        material.clone_into(&mut detail);
    }
    if name.is_empty() {
        return detail;
    }
    if normalize(&detail).starts_with(&normalize(name)) {
        let after: String = detail.chars().skip(name.chars().count()).collect();
        detail = NOT_WORDS_FIRST.replace_in(&after, "");
    }
    if normalize(&detail) == format!("{} series", normalize(name)) {
        detail = SERIES_LAST.replace_in(&detail, "");
    }
    detail
}

/// The printer families a product says it's for, like "P2" or "H2". None means it doesn't say, or says all.
pub fn listed_printers(kind: Kind, text: &str) -> Vec<String> {
    let mut families = BTreeSet::new();
    for found in PRINTER.all_in(text) {
        let name = SPACES.replace_in(group(&found, 0), "").to_uppercase();
        // An A1 mini isn't an A1, and an H3C and P3C aren't an H3 and P3
        families.insert(match &*name {
            name if name.contains("MINI") => "AM".to_owned(),
            "H3C" | "P3C" => name,
            name => start_of(name, 2),
        });
    }
    // But the series is both
    if A1_SERIES.is_in(text) {
        families.extend(["A1", "AM"].map(str::to_owned));
    }
    if kind == Kind::Care && UNIVERSAL.is_in(text) { Vec::new() } else { families.into_iter().collect() }
}
