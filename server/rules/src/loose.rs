//! Reading what a printer says. It writes numbers as text, and text as numbers, as it likes.

use crate::json::Object;
use crate::values;
use serde_json::Value;

pub use crate::values::number;

/// As `number`, without what's after the point.
pub fn whole(value: Option<&Value>) -> Option<i64> {
    number(value).map(|number| number as i64)
}

/// A whole number that was sent as one, however big.
pub fn integer(value: Option<&Value>) -> Option<i64> {
    value?.as_i64()
}

/// The value as text. Nothing, zero and false are "".
pub fn text(value: Option<&Value>) -> String {
    values::text(value, usize::MAX)
}

/// An id, which is the same whether it's sent as 1 or "1".
pub fn id(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

/// A bit field, which is sent as hexadecimal text.
pub fn bits(value: Option<&Value>) -> Option<u64> {
    let written = id(value?).to_lowercase();
    let written = values::trim(&written);
    u64::from_str_radix(written.strip_prefix("0x").unwrap_or(written), 16).ok()
}

/// A number with only this bit in it, or 0 if there's no such bit.
pub fn bit(at: i64) -> u64 {
    u32::try_from(at).ok().and_then(|at| 1u64.checked_shl(at)).unwrap_or(0)
}

pub fn has_bit(bits: u64, at: i64) -> bool {
    bits & bit(at) != 0
}

/// What's at a path of names, if every step of it is an object.
pub fn at<'a>(object: &'a Object, path: &[&str]) -> Option<&'a Value> {
    let (last, before) = path.split_last()?;
    let mut object = object;
    for name in before {
        object = object.get(*name)?.as_object()?;
    }
    object.get(*last)
}

/// The objects in a list, leaving out anything else.
pub fn objects(value: Option<&Value>) -> impl Iterator<Item = &Object> {
    value.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_object)
}

/// The objects in a list that have an id, with it.
pub fn with_ids(value: Option<&Value>) -> impl Iterator<Item = (String, &Object)> {
    objects(value).filter_map(|item| Some((id(item.get("id")?), item)))
}

/// Adds what's in `new` to `known`, over anything of the same name.
pub fn update(known: &mut Object, new: &Object) {
    known.extend(new.iter().map(|(key, value)| (key.clone(), value.clone())));
}

/// The object under a name, putting an empty one there if there's something else or nothing.
pub fn object_in<'a>(object: &'a mut Object, name: &str) -> &'a mut Object {
    let value = object.entry(name).or_insert_with(|| Value::Object(Object::new()));
    if !value.is_object() {
        *value = Value::Object(Object::new());
    }
    value.as_object_mut().expect("it was just made one")
}

/// A nozzle's size, such as 0.4, or None if it can't be one.
pub fn size(value: Option<&Value>) -> Option<String> {
    let size = number(value).filter(|size| (0.1..=2.0).contains(size))?;
    let written = if size < 1.0 { format!("{size:.6}") } else { format!("{size:.5}") };
    Some(written.trim_end_matches('0').trim_end_matches('.').to_owned())
}
