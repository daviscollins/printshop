//! What was read from a 3MF: its filaments and slicer settings, and what's different between two of them.

use crate::catalog::hex_color;
use crate::html::unescape;
use crate::json::{Object, decimal};
use crate::pattern::{Captures, Look, group};
use crate::record::{By, Field, Mark};
use crate::values::trim;

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
use serde_json::Value;
use std::collections::BTreeSet;

crate::record! {
    pub struct Filament {
        pub line: String = "line" or String::new(),
        pub bambu: bool = "bambu" or false,
        /// A color, unless the file has something else there.
        pub hex: String = "hex" or String::new(),
        pub clear: bool = "clear" or false,
    }
}

crate::record! {
    /// Kept in data/models.json for every copy of a model. Of what isn't a 3MF, nothing is known.
    pub struct Inside {
        pub plates: i64 = "plates" or 0,
        pub filaments: Vec<Filament> = "filaments" or Vec::new(),
        /// By Bambu Studio's names for them.
        pub settings: By<String> = "settings" or By::default(),
        /// Title, designer, license and profile title.
        pub meta: By<String> = "meta" or By::default(),
        /// The same for two files with the same shapes.
        pub model: String = "model" or String::new(),
        pub objects: i64 = "objects" or 0,
        pub names: Vec<String> = "names" or Vec::new(),
        /// There's a picture of it.
        pub thumb: Mark = "thumb" or Mark(false),
        /// The browser made that picture.
        pub drawn: Mark = "drawn" or Mark(false),
        /// It couldn't be read.
        pub bad: Mark = "bad" or Mark(false),
    }
}

/// How a setting's value is written.
#[derive(Clone, Copy)]
enum Unit {
    None,
    Of(&'static str),
    OnOrOff,
}

/// The settings worth comparing between files: Bambu Studio's name, ours, and the unit.
const SETTINGS: [(&str, &str, Unit); 25] = [
    ("layer_height", "Layer height", Unit::Of(" mm")),
    ("wall_loops", "Walls", Unit::None),
    ("sparse_infill_density", "Infill", Unit::None),
    ("sparse_infill_pattern", "Infill pattern", Unit::None),
    ("nozzle_temperature", "Nozzle", Unit::Of(" °C")),
    ("nozzle_temperature_initial_layer", "First layer nozzle", Unit::Of(" °C")),
    ("outer_wall_speed", "Outer wall speed", Unit::Of(" mm/s")),
    ("inner_wall_speed", "Inner wall speed", Unit::Of(" mm/s")),
    ("top_surface_speed", "Top surface speed", Unit::Of(" mm/s")),
    ("overhang_1_4_speed", "Mild overhang speed", Unit::Of(" mm/s")),
    ("overhang_4_4_speed", "Steep overhang speed", Unit::Of(" mm/s")),
    ("outer_wall_acceleration", "Outer wall acceleration", Unit::Of(" mm/s²")),
    ("additional_cooling_fan_speed", "Aux fan", Unit::Of("%")),
    ("enable_support", "Supports", Unit::OnOrOff),
    ("support_type", "Support type", Unit::None),
    ("support_threshold_angle", "Support angle", Unit::Of("°")),
    ("top_shell_layers", "Top layers", Unit::None),
    ("bottom_shell_layers", "Bottom layers", Unit::None),
    ("seam_position", "Seam", Unit::None),
    ("wall_generator", "Wall style", Unit::None),
    ("spiral_mode", "Vase mode", Unit::OnOrOff),
    ("ironing_type", "Ironing", Unit::None),
    ("brim_type", "Brim", Unit::None),
    ("curr_bed_type", "Plate", Unit::None),
    ("printer_model", "Printer", Unit::None),
];

const LONGEST_SETTING: usize = 60;
const LONGEST_DETAIL: usize = 160;
const MOST_FILAMENTS: usize = 16;
const MOST_NAMES: usize = 12;

crate::patterns! {
    /// What Bambu Studio adds to a filament's name.
    FOR_WHICH = r"\s*@.*$|\s*\(.*$";
    OF_BAMBU = r"^Bambu\s+";
    MESH_ENDING = r"(?i)\.(stl|step|stp|obj)(_\d+)?$";
    NUMBER = r"^[\d.]+$";
    DETAIL = r#"<metadata name="(Title|Designer|License|ProfileTitle)"[^>]*>([^<]{1,300})<"#;
    /// To another filament, at a layer.
    SWITCH = r#"extruder="(\d+)""#;
}

/// Settings hold either one value or a list with one for each filament.
pub fn first(value: Option<&Value>) -> String {
    let value = match value {
        Some(Value::Array(list)) => list.first(),
        value => value,
    };
    match value {
        None | Some(Value::Null) => String::new(),
        Some(value) => as_text(value),
    }
}

/// As Python's `str` writes it, since that's how it was kept so far.
fn as_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Bool(yes) => if *yes { "True" } else { "False" }.to_owned(),
        Value::Number(number) if number.is_f64() => decimal(number.as_f64().unwrap_or_default()),
        value => value.to_string(),
    }
}

/// The settings worth comparing that a file has.
pub fn worth_comparing(settings: &Object) -> By<String> {
    let of = |name: &str| first(settings.get(name)).chars().take(LONGEST_SETTING).collect();
    let there = SETTINGS.iter().filter(|(name, ..)| settings.contains_key(*name));
    there.map(|(name, ..)| ((*name).to_owned(), of(name))).collect()
}

/// What a 3MF holds that says something about it. Whoever opens it leaves out what's too big.
#[derive(Clone, Debug, Default)]
pub struct Contents {
    /// Bambu Studio's settings, if it made this.
    pub settings: Option<Vec<u8>>,
    /// Which objects are on which plate, and what they're called.
    pub objects: Option<Vec<u8>>,
    /// The start of the main model, where its title is.
    pub start: Vec<u8>,
    /// What's done between layers.
    pub layers: Vec<Vec<u8>>,
    /// Colors were painted on. That doesn't say which filaments it uses.
    pub is_painted: bool,
    /// The same for two files with the same shapes.
    pub shapes: String,
}

impl Inside {
    /// An error if something in it isn't as it should be.
    pub fn read_from(contents: &Contents) -> Result<Self, String> {
        let settings = match contents.settings.as_deref() {
            None | Some([]) => Object::new(),
            Some(settings) => serde_json::from_slice(settings).map_err(|error| error.to_string())?,
        };
        let objects = contents.objects.as_deref().map(|objects| read_objects(&String::from_utf8_lossy(objects)));
        let (objects, plates) = objects.transpose()?.unwrap_or_default();
        let fields = serde_json::json!({
            "plates": plates,
            "filaments": read_filaments(&settings, &used_in(contents, &settings, &objects))
                .iter().map(Field::write).collect::<Value>(),
            "settings": worth_comparing(&settings).write(),
            "meta": details(&String::from_utf8_lossy(&contents.start)).write(),
            "model": contents.shapes,
            "objects": objects.len(),
            "names": names_of(&objects),
        });
        Ok(Field::read(&fields).expect("it's an object"))
    }

    /// Of what isn't a 3MF.
    pub fn nothing() -> Self {
        Self::default()
    }

    pub fn unreadable() -> Self {
        Self { bad: Mark(true), ..Self::default() }
    }
}

/// The numbers of the filaments it uses, or none if that can't be told.
fn used_in(contents: &Contents, settings: &Object, objects: &[Part]) -> BTreeSet<u32> {
    if contents.is_painted {
        return BTreeSet::new();
    }
    let mut used: BTreeSet<u32> = objects.iter().flat_map(|object| &object.filaments).copied().collect();
    for layers in &contents.layers {
        let layers = String::from_utf8_lossy(layers);
        used.extend(SWITCH.all_in(&layers).iter().filter_map(|found| group(found, 1).parse::<u32>().ok()));
    }
    if first(settings.get("enable_support")) == "1" {
        let support = ["support_filament", "support_interface_filament"].map(|name| first(settings.get(name)));
        used.extend(support.iter().filter_map(|number| number.parse::<u32>().ok()));
    }
    used.remove(&0); // whatever is loaded
    used
}

/// Title, designer, license and profile title, by their names in small letters.
fn details(start: &str) -> By<String> {
    let of = |found: &Captures| {
        // MakerWorld escapes these twice
        let text = unescape(&unescape(group(found, 2)));
        (group(found, 1).to_lowercase(), trim(&text).chars().take(LONGEST_DETAIL).collect())
    };
    DETAIL.all_in(start).iter().map(of).collect()
}

/// Something that's printed, with the numbers of the filaments it uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub filaments: BTreeSet<u32>,
}

/// The objects in Bambu Studio's model settings, and how many plates there are. An error if it isn't sound XML.
pub fn read_objects(config: &str) -> Result<(Vec<Part>, usize), String> {
    let (mut objects, mut plates): (Vec<Part>, usize) = (Vec::new(), 0);
    let mut reader = Reader::from_str(config);
    // How deep it is, and whether that's in an object, whose name was found or not
    let (mut depth, mut in_object, mut is_named, mut has_root) = (0_usize, false, false, false);
    loop {
        let event = reader.read_event().map_err(|error| error.to_string())?;
        let (element, is_empty) = match &event {
            Event::Start(element) => (element, false),
            Event::Empty(element) => (element, true),
            Event::End(_) => {
                depth -= 1;
                in_object &= depth > 1;
                continue;
            }
            Event::Eof if depth == 0 && has_root => return Ok((objects, plates)),
            Event::Eof => return Err("it ends too soon".to_owned()),
            _ => continue,
        };
        has_root = true;
        match (depth, element.name().as_ref()) {
            (1, "object") => {
                objects.push(Part::default());
                (in_object, is_named) = (!is_empty, false);
            }
            (1, "plate") => plates += 1,
            (_, "metadata") if in_object => {
                let (mut key, mut value) = (String::new(), None);
                for attribute in element.attributes() {
                    let attribute = attribute.map_err(|error| error.to_string())?;
                    let written = attribute
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|error| error.to_string())?
                        .into_owned();
                    match attribute.key.as_ref() {
                        "key" => key = written,
                        "value" => value = Some(written),
                        _ => {}
                    }
                }
                let object = objects.last_mut().expect("it's in one");
                if key == "extruder" {
                    object.filaments.extend(value.iter().filter_map(|value| value.parse::<u32>().ok()));
                } else if key == "name" && depth == 2 && !is_named {
                    (object.name, is_named) = (value.unwrap_or_default(), true);
                }
            }
            _ => {}
        }
        depth += usize::from(!is_empty);
    }
}

/// What the objects are called, without what a mesh's file adds.
pub fn names_of(objects: &[Part]) -> Vec<String> {
    let names = objects.iter().filter(|object| !object.name.is_empty());
    let names: BTreeSet<String> = names.map(|object| MESH_ENDING.replace_in(&object.name, "")).collect();
    names.into_iter().take(MOST_NAMES).collect()
}

/// `used` holds the numbers of the filaments to include, counted from 1. Empty means all of them.
pub fn read_filaments(settings: &Object, used: &BTreeSet<u32>) -> Vec<Filament> {
    let list = |name: &str| settings.get(name).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let (colors, names) = (list("filament_colour"), list("filament_settings_id"));
    let mut filaments: Vec<Filament> = Vec::new();
    for (at, color) in colors.iter().enumerate() {
        if !used.is_empty() && !u32::try_from(at + 1).is_ok_and(|number| used.contains(&number)) {
            continue;
        }
        let name = FOR_WHICH.replace_in(&names.get(at).map(as_text).unwrap_or_default(), "");
        let color = as_text(color);
        let line = OF_BAMBU.replace_in(&name, "");
        let hex = hex_color(&color).unwrap_or_else(|| color.clone());
        if filaments.iter().any(|filament| filament.line == line && filament.hex == hex) {
            continue;
        }
        let fields = serde_json::json!({
            "line": line, "bambu": name.starts_with("Bambu "), "hex": hex,
            "clear": color.chars().count() == 9 && !color.to_uppercase().ends_with("FF"),
        });
        filaments.push(crate::record::Field::read(&fields).expect("it's an object"));
    }
    filaments.truncate(MOST_FILAMENTS);
    filaments
}

/// What's different in the newer file, as [what, before, after].
pub fn changes(old: &Inside, new: &Inside) -> Vec<[String; 3]> {
    let mut found = Vec::new();
    if !old.model.is_empty() && !new.model.is_empty() && old.model != new.model {
        found.push(["Model data".to_owned(), String::new(), "changed".to_owned()]);
    }
    for (name, label, unit) in SETTINGS {
        if let (Some(before), Some(after)) = (old.settings.get(name), new.settings.get(name))
            && before != after
        {
            found.push([label.to_owned(), in_words(before, unit), in_words(after, unit)]);
        }
    }
    let lines =
        |inside: &Inside| inside.filaments.iter().map(|filament| filament.line.clone()).collect::<BTreeSet<String>>();
    let (before, after) = (lines(old), lines(new));
    if !before.is_empty() && !after.is_empty() && before != after {
        let listed = |lines: BTreeSet<String>| lines.into_iter().collect::<Vec<_>>().join(" and ");
        found.push(["Filament".to_owned(), listed(before), listed(after)]);
    }
    found
}

fn in_words(value: &str, unit: Unit) -> String {
    let plain = value.replace('_', " ");
    match unit {
        Unit::OnOrOff => if value == "1" { "on" } else { "off" }.to_owned(),
        Unit::Of(unit) if NUMBER.is_in(value) => plain + unit,
        _ => plain,
    }
}

/// For the recordings, which have the unit as today's server writes it.
#[doc(hidden)]
pub fn in_words_of(value: &str, unit: &'static str) -> String {
    in_words(value, if unit == "?" { Unit::OnOrOff } else { Unit::Of(unit) })
}
