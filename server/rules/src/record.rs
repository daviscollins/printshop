//! Things from a data file with fields that have a type, which are written back without disturbing anything else.
//!
//! A record remembers what it was read from. When it's written, a field that wasn't changed stays exactly as it was: an
//! 18 stays 18, a field nobody knows stays in its place, and one that's missing isn't added. One of the wrong kind
//! counts as missing and is reported, but it's still there until something sets it.

use crate::json::Object;
use crate::values::number_below;
use serde_json::Value;

/// A value that a field can have.
pub trait Field: Sized + PartialEq {
    /// What it should be, for a message such as "left should be a number".
    const KIND: &'static str;

    /// None if it's the wrong kind.
    fn read(value: &Value) -> Option<Self>;

    fn write(&self) -> Value;

    /// Whether the field is taken out rather than written.
    fn is_left_out(&self) -> bool {
        false
    }

    /// Reads it, and notes what's wrong inside it.
    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        let read = Self::read(value);
        if read.is_none() {
            wrong.push(format!("{at} should be {}", Self::KIND));
        }
        read
    }
}

impl Field for String {
    const KIND: &'static str = "text";

    fn read(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }

    fn write(&self) -> Value {
        Value::String(self.clone())
    }
}

impl Field for bool {
    const KIND: &'static str = "true or false";

    fn read(value: &Value) -> Option<Self> {
        value.as_bool()
    }

    fn write(&self) -> Value {
        Value::Bool(*self)
    }
}

/// Text that's a number counts, since files are edited by hand.
impl Field for f64 {
    const KIND: &'static str = "a number";

    fn read(value: &Value) -> Option<Self> {
        number_below(Some(value), f64::INFINITY)
    }

    fn write(&self) -> Value {
        Value::from(*self)
    }
}

impl Field for i64 {
    const KIND: &'static str = "a whole number";

    fn read(value: &Value) -> Option<Self> {
        value.as_i64().or_else(|| {
            value.as_f64().filter(|number| number.fract() == 0.0 && number.abs() < 1e15).map(|number| number as i64)
        })
    }

    fn write(&self) -> Value {
        Value::from(*self)
    }
}

/// `null` is None.
impl<T: Field> Field for Option<T> {
    const KIND: &'static str = T::KIND;

    fn read(value: &Value) -> Option<Self> {
        if value.is_null() { Some(None) } else { T::read(value).map(Some) }
    }

    fn write(&self) -> Value {
        self.as_ref().map_or(Value::Null, Field::write)
    }

    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        if value.is_null() { Some(None) } else { T::read_noting(value, at, wrong).map(Some) }
    }
}

/// Something in the list that's the wrong kind is left out and reported.
impl<T: Field> Field for Vec<T> {
    const KIND: &'static str = "a list";

    fn read(value: &Value) -> Option<Self> {
        Self::read_noting(value, "", &mut Vec::new())
    }

    fn write(&self) -> Value {
        Value::Array(self.iter().map(Field::write).collect())
    }

    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        let Some(list) = value.as_array() else {
            wrong.push(format!("{at} should be {}", Self::KIND));
            return None;
        };
        Some(
            list.iter()
                .enumerate()
                .filter_map(|(i, item)| T::read_noting(item, &format!("{at}[{i}]"), wrong))
                .collect(),
        )
    }
}

/// Names with something for each, where the names are data too, such as slots.
impl Field for Object {
    const KIND: &'static str = "an object";

    fn read(value: &Value) -> Option<Self> {
        value.as_object().cloned()
    }

    fn write(&self) -> Value {
        Value::Object(self.clone())
    }
}

/// Something that's only noted when it's so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark(pub bool);

impl Field for Mark {
    const KIND: &'static str = "true or false";

    fn read(value: &Value) -> Option<Self> {
        value.as_bool().map(Mark)
    }

    fn write(&self) -> Value {
        Value::Bool(self.0)
    }

    fn is_left_out(&self) -> bool {
        !self.0
    }
}

/// Whatever is there. For what's only passed on.
impl Field for Value {
    const KIND: &'static str = "anything";

    fn read(value: &Value) -> Option<Self> {
        Some(value.clone())
    }

    fn write(&self) -> Value {
        self.clone()
    }
}

/// Reads one field, or what it is when it's missing.
pub fn read_field<T: Field>(from: &Object, name: &str, missing: T, at: &str, wrong: &mut Vec<String>) -> T {
    let Some(value) = from.get(name) else { return missing };
    let at = if at.is_empty() { name.to_owned() } else { format!("{at}.{name}") };
    T::read_noting(value, &at, wrong).unwrap_or(missing)
}

/// Writes one field over what it was read from, unless it still says the same.
pub fn write_field<T: Field>(to: &mut Object, name: &str, value: &T, missing: T) {
    let before = read_field(to, name, missing, "", &mut Vec::new());
    if before == *value {
        return;
    }
    if value.is_left_out() {
        to.shift_remove(name);
    } else {
        to.insert(name.to_owned(), value.write()); // one that's there keeps its place
    }
}

/// Makes a struct of the fields that printshop knows, each with its name in the file and what it is when it's missing.
///
/// ```
/// rules::record! {
///     /// A plate.
///     pub struct Plate {
///         pub name: String = "name" or String::new(),
///         pub uses: i64 = "uses" or 0,
///     }
/// }
/// ```
#[macro_export]
macro_rules! record {
    ($(#[$about:meta])* pub struct $record:ident {
        $($(#[$note:meta])* pub $field:ident: $type:ty = $name:literal or $missing:expr,)*
    }) => {
        $(#[$about])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $record {
            $($(#[$note])* pub $field: $type,)*
            source: $crate::json::Object,
        }

        impl $record {
            /// Reads it, and adds to `wrong` what isn't as it should be. `at` says where it is.
            #[allow(dead_code)]
            pub fn read(source: $crate::json::Object, at: &str, wrong: &mut Vec<String>) -> Self {
                $(let $field = $crate::record::read_field::<$type>(&source, $name, $missing, at, wrong);)*
                Self { $($field,)* source }
            }

            /// What it was read from, with only the changes in it.
            #[allow(dead_code)]
            pub fn write(&self) -> $crate::json::Object {
                let mut to = self.source.clone();
                $($crate::record::write_field::<$type>(&mut to, $name, &self.$field, $missing);)*
                to
            }

            /// As `write`, with every field that printshop knows in it, also those that say what they'd mean anyway.
            #[allow(dead_code)]
            pub fn write_all(&self) -> $crate::json::Object {
                let mut to = self.source.clone();
                $({
                    $crate::record::write_field::<$type>(&mut to, $name, &self.$field, $missing);
                    let written = to.get($name).and_then(<$type as $crate::record::Field>::read);
                    if written.as_ref() != Some(&self.$field) && !$crate::record::Field::is_left_out(&self.$field) {
                        to.insert($name.to_owned(), $crate::record::Field::write(&self.$field));
                    }
                })*
                to
            }
        }

        impl Default for $record {
            fn default() -> Self {
                Self::read($crate::json::Object::new(), "", &mut Vec::new())
            }
        }

        impl $crate::record::Field for $record {
            const KIND: &'static str = "an object";

            fn read(value: &serde_json::Value) -> Option<Self> {
                value.as_object().map(|source| Self::read(source.clone(), "", &mut Vec::new()))
            }

            fn write(&self) -> serde_json::Value {
                serde_json::Value::Object(Self::write(self))
            }

            fn read_noting(value: &serde_json::Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
                let Some(source) = value.as_object() else {
                    wrong.push(format!("{at} should be an object"));
                    return None;
                };
                Some(Self::read(source.clone(), at, wrong))
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::json::Object;
    use serde_json::{Value, json};

    record! {
        pub struct Part {
            pub name: String = "name" or String::new(),
            pub left: f64 = "left" or 1000.0,
            pub price: Option<f64> = "price" or None,
        }
    }

    record! {
        pub struct Shelf {
            pub parts: Vec<Part> = "parts" or Vec::new(),
        }
    }

    fn object(value: Value) -> Object {
        serde_json::from_value(value).unwrap()
    }

    fn written(record: &Shelf) -> String {
        Value::Object(record.write()).to_string()
    }

    #[test]
    fn what_wasnt_changed_stays_as_it_was() {
        let before =
            json!({"new": 1, "parts": [{"left": 18, "from later": [1.0], "name": "a"}, {"x": 1}], "end": null});
        let mut wrong = Vec::new();
        let mut shelf = Shelf::read(object(before.clone()), "", &mut wrong);
        assert_eq!(written(&shelf), before.to_string());
        shelf.parts[0].name = "b".to_owned();
        shelf.parts[1].left = 5.0;
        let after = json!({"new": 1, "parts": [{"left": 18, "from later": [1.0], "name": "b"}, {"x": 1, "left": 5.0}], "end": null});
        assert_eq!(written(&shelf), after.to_string());
        assert!(wrong.is_empty());
    }

    #[test]
    fn the_wrong_kind_is_reported_and_kept() {
        let before = json!({"parts": [{"left": "lots", "name": "a"}]});
        let mut wrong = Vec::new();
        let mut shelf = Shelf::read(object(before), "shelf", &mut wrong);
        assert_eq!(wrong, ["shelf.parts[0].left should be a number"]);
        assert_eq!(shelf.parts[0].left, 1000.0);
        shelf.parts[0].name = "b".to_owned();
        assert_eq!(written(&shelf), json!({"parts": [{"left": "lots", "name": "b"}]}).to_string());
        shelf.parts[0].left = 3.5;
        assert_eq!(written(&shelf), json!({"parts": [{"left": 3.5, "name": "b"}]}).to_string());
    }

    #[test]
    fn everything_can_be_written() {
        let part = Part::read(object(json!({"x": 1, "left": 18, "price": "?"})), "", &mut Vec::new());
        assert_eq!(Value::Object(part.write_all()), json!({"x": 1, "left": 18, "price": null, "name": ""}));
        assert!(Shelf::read(object(json!({"parts": 5})), "", &mut Vec::new()).parts.is_empty());
    }
}
