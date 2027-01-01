//! How the owner says a filament looks: its colors, whether they're side by side, its finish and its flecks.

use crate::json::Object;
use serde_json::Value;

const FINISHES: [&str; 5] = ["regular", "silk", "matte", "metallic", "glow"];
/// Each with the fewest and the most there can be.
const COLORS: [(&str, usize, usize); 3] = [("hex", 1, 8), ("glitter", 0, 4), ("specks", 0, 4)];
const FLAGS: [&str; 3] = ["split", "clear", "fiber"];

/// Only the fields that are known are kept, and one that's missing is left as printshop would draw it anyway.
pub fn clean(look: &Value) -> Result<Object, String> {
    read(look).ok_or_else(|| "That look couldn't be saved".to_owned())
}

fn read(look: &Value) -> Option<Object> {
    let look = look.as_object()?;
    let mut clean = Object::new();
    for (field, fewest, most) in COLORS {
        if let Some(colors) = look.get(field) {
            let colors = colors.as_array().filter(|colors| (fewest..=most).contains(&colors.len()))?;
            clean.insert(field.to_owned(), colors.iter().map(color).collect::<Option<Vec<_>>>()?.into());
        }
    }
    for field in FLAGS {
        if let Some(flag) = look.get(field) {
            clean.insert(field.to_owned(), flag.as_bool()?.into());
        }
    }
    if let Some(finish) = look.get("finish") {
        let finish = finish.as_str().filter(|finish| FINISHES.contains(finish))?;
        clean.insert("finish".to_owned(), finish.into());
    }
    if let Some(shimmer) = look.get("shimmer") {
        clean.insert("shimmer".to_owned(), color(shimmer)?.into());
    }
    Some(clean)
}

/// Only #RRGGBB, since that's what the page sends.
fn color(value: &Value) -> Option<String> {
    let digits = value.as_str()?.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit()))
        .then(|| format!("#{}", digits.to_uppercase()))
}
