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

/// Text that's left out when there's nothing to say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note(pub String);

impl std::ops::Deref for Note {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Note {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl Field for Note {
    const KIND: &'static str = "text";

    fn read(value: &Value) -> Option<Self> {
        value.as_str().map(Self::from)
    }

    fn write(&self) -> Value {
        Value::String(self.0.clone())
    }

    fn is_left_out(&self) -> bool {
        self.0.is_empty()
    }
}

/// Something that's left out while there's none, where None in an `Option` is written as `null`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Maybe<T>(pub Option<T>);

impl<T> Default for Maybe<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: Field> Field for Maybe<T> {
    const KIND: &'static str = T::KIND;

    fn read(value: &Value) -> Option<Self> {
        Option::read(value).map(Self)
    }

    fn write(&self) -> Value {
        self.0.write()
    }

    fn is_left_out(&self) -> bool {
        self.0.is_none()
    }

    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        Option::read_noting(value, at, wrong).map(Self)
    }
}

/// Something that's left out while there's nothing in it, such as an empty list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filled<T>(pub T);

impl<T> std::ops::Deref for Filled<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> std::ops::DerefMut for Filled<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: Field + Default> Field for Filled<T> {
    const KIND: &'static str = T::KIND;

    fn read(value: &Value) -> Option<Self> {
        T::read(value).map(Self)
    }

    fn write(&self) -> Value {
        self.0.write()
    }

    fn is_left_out(&self) -> bool {
        self.0 == T::default()
    }

    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        T::read_noting(value, at, wrong).map(Self)
    }
}

/// Things that go by a name or an id, where that's data too, such as {printer: how many}. They stay in their order,
/// which makes no difference to whether two are the same.
#[derive(Clone, Debug)]
pub struct By<T>(Vec<(String, T)>);

impl<T> Default for By<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> By<T> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut T)> {
        self.0.iter_mut().map(|(name, value)| (name.as_str(), value))
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.0.iter().find(|(other, _)| other == name).map(|(_, value)| value)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut T> {
        self.0.iter_mut().find(|(other, _)| other == name).map(|(_, value)| value)
    }

    /// One that's there keeps its place.
    pub fn set(&mut self, name: &str, value: T) {
        match self.get_mut(name) {
            Some(there) => *there = value,
            None => self.0.push((name.to_owned(), value)),
        }
    }

    pub fn remove(&mut self, name: &str) -> Option<T> {
        let at = self.0.iter().position(|(other, _)| other == name)?;
        Some(self.0.remove(at).1)
    }

    pub fn retain(&mut self, keep: impl Fn(&str, &T) -> bool) {
        self.0.retain(|(name, value)| keep(name, value));
    }
}

impl<T: Default> By<T> {
    /// The one with this name, which is added if there's none.
    pub fn of(&mut self, name: &str) -> &mut T {
        let at = self.0.iter().position(|(other, _)| other == name).unwrap_or_else(|| {
            self.0.push((name.to_owned(), T::default()));
            self.0.len() - 1
        });
        &mut self.0[at].1
    }
}

impl<T> FromIterator<(String, T)> for By<T> {
    fn from_iter<I: IntoIterator<Item = (String, T)>>(items: I) -> Self {
        Self(items.into_iter().collect())
    }
}

impl<T: PartialEq> PartialEq for By<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len() && self.iter().all(|(name, value)| other.get(name) == Some(value))
    }
}

impl<T: Field> Field for By<T> {
    const KIND: &'static str = "an object";

    fn read(value: &Value) -> Option<Self> {
        Self::read_noting(value, "", &mut Vec::new())
    }

    fn write(&self) -> Value {
        self.iter().map(|(name, value)| (name.to_owned(), value.write())).collect::<Object>().into()
    }

    fn read_noting(value: &Value, at: &str, wrong: &mut Vec<String>) -> Option<Self> {
        let Some(object) = value.as_object() else {
            wrong.push(format!("{at} should be {}", Self::KIND));
            return None;
        };
        let read = |(name, value): (&String, &Value)| {
            Some((name.clone(), T::read_noting(value, &format!("{at}.{name}"), wrong)?))
        };
        Some(object.iter().filter_map(read).collect())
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
