//! JSON as printshop's files have it: readable, in the order it was, and with numbers as they were written.

use serde_json::ser::{Formatter, PrettyFormatter};
use serde_json::{Map, Value};
use std::io::{self, Write};

pub type Object = Map<String, Value>;

/// The contents of a file, laid out as every version of printshop has done: an indent of one space, letters as they
/// are, and nothing after the last bracket.
pub fn to_file(value: &Value) -> Vec<u8> {
    let mut written = Vec::new();
    let mut serializer =
        serde_json::Serializer::with_formatter(&mut written, Layout(PrettyFormatter::with_indent(b" ")));
    serde::Serialize::serialize(value, &mut serializer).expect("writing to memory doesn't fail");
    written
}

struct Layout(PrettyFormatter<'static>);

impl Formatter for Layout {
    fn write_f64<W: ?Sized + Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(decimal(value).as_bytes())
    }

    fn begin_array<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_array(writer)
    }

    fn end_array<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array(writer)
    }

    fn begin_array_value<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_array_value(writer, first)
    }

    fn end_array_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_array_value(writer)
    }

    fn begin_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object(writer)
    }

    fn end_object<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object(writer)
    }

    fn begin_object_key<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_object_key(writer, first)
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.begin_object_value(writer)
    }

    fn end_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0.end_object_value(writer)
    }
}

/// A number with a point, as Python writes it: the fewest digits that mean the same, 18.0 for a whole one, and with an
/// exponent only when it's very big or small.
pub fn decimal(value: f64) -> String {
    let written = format!("{value:e}");
    let Some((digits, exponent)) = written.split_once('e') else { return written };
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..16).contains(&exponent) {
        let plain = value.to_string();
        return if plain.contains('.') { plain } else { plain + ".0" };
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{digits}e{sign}{:02}", exponent.abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_layout_of_a_file() {
        let value = json!({"b": [1, 2.0, "é\n\u{1}"], "a": {}, "none": [], "deep": {"x": null}});
        let expected = "{\n \"b\": [\n  1,\n  2.0,\n  \"é\\n\\u0001\"\n ],\n \"a\": {},\n \"none\": [],\n \"deep\": {\n  \"x\": null\n }\n}";
        assert_eq!(String::from_utf8(to_file(&value)).unwrap(), expected);
    }
}
