//! What differs between printer models. web/src/lib/models.ts holds what only the page shows, under the same names.
//!
//! A model is added to `Model`, and then the compiler asks for everything else. Nothing should take "not this model" to
//! mean another one.

mod jobs;

use crate::record::Field;
use serde_json::Value;

/// In the order that setup offers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Model {
    P2S,
    P1S,
    A1,
    A1Mini,
    X2D,
    H3C,
    P3C,
}

/// Which AMS a unit is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ams {
    First,
    /// The open one, without a box around the spools.
    Lite,
    TwoPro,
    Ht,
    /// The H3C's own.
    ThreeH,
    /// The P3C's own.
    ThreeP,
}

/// The ones that keep spools dry, in the order setup offers them.
pub const BOXED: &[Ams] = &[Ams::TwoPro, Ams::First, Ams::Ht];
const OPEN_TOO: &[Ams] = &[Ams::Lite, Ams::TwoPro, Ams::First, Ams::Ht];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nozzles {
    One,
    /// Their names, by the id they're reported under.
    Two([&'static str; 2]),
    /// So many positions in a rack of tools, on a printer that changes them.
    Rack(u8),
}

/// What a printer comes with on it, besides a plate. They're all 0.4 mm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Hotends {
        made: &'static str,
        count: u8,
    },
    Tools {
        count: u8,
        /// The position of the one for 2.85 mm filament, or 0.
        for_thick: u8,
    },
}

/// How often an upkeep job comes round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Every {
    Prints(u32),
    Days(u32),
    /// Of printing.
    Hours(u32),
    /// By how much it prints: (hours a day at least, months between), the most hours first.
    Axis(&'static [(f64, f64)]),
    /// Only when the printer asks for it.
    Warning,
}

#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub id: &'static str,
    pub name: &'static str,
    /// Whether Bambu requires it.
    pub must: bool,
    pub every: Every,
    /// The printer's warnings that make it due at once.
    pub codes: &'static [&'static str],
    /// What the spares it takes are called, separated by |.
    pub uses: &'static str,
    /// Only with one of these.
    pub ams: &'static [Ams],
    /// Something not every one of these printers has, without which the job is left out.
    pub needs: &'static str,
    pub how: &'static str,
}

pub struct About {
    pub name: &'static str,
    /// What its serial numbers start with.
    pub serial: &'static str,
    pub nozzles: Nozzles,
    /// Whether its chamber temperature means something.
    pub has_chamber: bool,
    /// Whether the reports after its first full status only say what changed.
    pub is_partial: bool,
    /// Seconds to leave between requests for a full status, or 0 for no limit.
    pub report_every: u32,
    /// The AMS units it takes, in the order setup offers them.
    pub ams: &'static [Ams],
    /// The AMS that is part of it, which is never an accessory.
    pub own_ams: Option<Ams>,
    /// Printers that take the same hotends go by the same one of them here.
    pub hotends: Model,
    /// Millimeters across, which its build plates have to match.
    pub bed: u32,
    /// How an order's lines are matched to it.
    pub family: &'static str,
    pub stock: Stock,
    /// The other things in the box that are worth keeping track of.
    pub spares: &'static [&'static str],
    /// Also in the box when it comes with an AMS lite.
    pub lite_spares: &'static [&'static str],
    pub jobs: &'static [Job],
}

const HARDENED: Stock = Stock::Hotends { made: "Hardened steel", count: 1 };
const STAINLESS: Stock = Stock::Hotends { made: "Stainless steel", count: 1 };

const RACK_SPARES: &[&str] = &[
    "Unclogging pin",
    "Nozzle wiping pad",
    "Flow blocker",
    "Scraper",
    "Lubricant oil",
    "Lubricant grease",
    "Grease for Toolhead",
    "FEP tube",
    "FEP tube",
    "FEP tube",
    "Desiccant",
    "Desiccant",
    "Desiccant",
    "Desiccant",
];

static P2S: About = About {
    name: "P2S",
    serial: "22E",
    nozzles: Nozzles::One,
    has_chamber: true,
    is_partial: false,
    report_every: 0,
    ams: BOXED,
    own_ams: None,
    hotends: Model::P2S,
    bed: 256,
    family: "P2",
    stock: HARDENED,
    spares: &["Silicone sock", "Filament cutter", "Nozzle wiping pad", "Lubricant oil", "Lubricant grease"],
    lite_spares: &[],
    jobs: jobs::P2S,
};

static P1S: About = About {
    name: "P1S",
    serial: "01P",
    nozzles: Nozzles::One,
    has_chamber: false,
    is_partial: true,
    report_every: 300,
    ams: BOXED,
    own_ams: None,
    hotends: Model::P1S,
    bed: 256,
    family: "P1",
    stock: STAINLESS,
    spares: &["Unclogging pin"],
    lite_spares: &[],
    jobs: jobs::P1S,
};

static A1: About = About {
    name: "A1",
    serial: "039",
    nozzles: Nozzles::One,
    has_chamber: false,
    is_partial: true,
    report_every: 300,
    ams: OPEN_TOO,
    own_ams: None,
    hotends: Model::A1,
    bed: 256,
    family: "A1",
    stock: STAINLESS,
    spares: &[
        "Purge wiper",
        "PTFE tube",
        "Unclogging pin",
        "Nozzle wiping pad",
        "Scraper",
        "Lubricant oil",
        "Lubricant grease",
    ],
    lite_spares: &["Filament cutter"],
    jobs: jobs::A1,
};

static A1_MINI: About = About {
    name: "A1 mini",
    serial: "030",
    nozzles: Nozzles::One,
    has_chamber: false,
    is_partial: true,
    report_every: 300,
    ams: OPEN_TOO,
    own_ams: None,
    hotends: Model::A1,
    bed: 180,
    family: "AM",
    stock: STAINLESS,
    spares: &["Purge wiper", "PTFE tube", "Unclogging pin", "Lubricant oil", "Lubricant grease", "Scraper"],
    lite_spares: &[],
    jobs: jobs::A1_MINI,
};

static X2D: About = About {
    name: "X2D",
    serial: "20P",
    nozzles: Nozzles::Two(["auxiliary", "main"]),
    has_chamber: true,
    is_partial: false,
    report_every: 0,
    ams: BOXED,
    own_ams: None,
    hotends: Model::P2S,
    bed: 256,
    family: "X2",
    // The two that are fitted, and the spare in the box
    stock: Stock::Hotends { made: "Hardened steel", count: 3 },
    // From Bambu's packing list: it has a left and a right filament cutter
    spares: &[
        "Silicone sock",
        "Filament cutter",
        "Filament cutter",
        "Nozzle wiping pad",
        "Unclogging pin",
        "Flow blocker",
        "Scraper",
        "PTFE tube",
        "Lubricant oil",
        "Lubricant grease",
    ],
    lite_spares: &[],
    jobs: jobs::X2D,
};

static H3C: About = About {
    name: "H3C",
    serial: "32X",
    nozzles: Nozzles::Rack(9),
    has_chamber: true,
    is_partial: false,
    report_every: 0,
    ams: BOXED,
    own_ams: Some(Ams::ThreeH),
    hotends: Model::H3C,
    bed: 330,
    family: "H3C",
    stock: Stock::Tools { count: 9, for_thick: 8 },
    spares: RACK_SPARES,
    lite_spares: &[],
    jobs: jobs::H3C,
};

static P3C: About = About {
    name: "P3C",
    serial: "331",
    nozzles: Nozzles::Rack(7),
    has_chamber: true,
    is_partial: false,
    report_every: 0,
    ams: BOXED,
    own_ams: Some(Ams::ThreeP),
    hotends: Model::H3C,
    bed: 256,
    family: "P3C",
    stock: Stock::Tools { count: 5, for_thick: 0 },
    spares: RACK_SPARES,
    lite_spares: &[],
    jobs: jobs::P3C,
};

/// Spares that aren't the same on every printer.
pub const SPECIFIC_SPARES: [&str; 4] = ["Silicone sock", "Filament cutter", "Nozzle wiping pad", "Purge wiper"];

/// What a serial number says about a printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serial {
    Of(Model),
    Unsupported,
    Unknown,
}

impl Serial {
    pub fn read(serial: &str) -> Self {
        let start: String = crate::values::trim(serial).to_uppercase().chars().take(3).collect();
        // Other printers'. From community lists, not from Bambu
        if ["00M", "01S", "094"].contains(&start.as_str()) {
            return Self::Unsupported;
        }
        Model::ALL.into_iter().find(|model| model.about().serial == start).map_or(Self::Unknown, Self::Of)
    }

    pub fn model(self) -> Option<Model> {
        if let Self::Of(model) = self { Some(model) } else { None }
    }
}

impl Model {
    pub const ALL: [Self; 7] = [Self::P2S, Self::P1S, Self::A1, Self::A1Mini, Self::X2D, Self::H3C, Self::P3C];
    /// What was saved before there was more than one model is about this one.
    pub const FIRST: Self = Self::P2S;

    pub fn about(self) -> &'static About {
        match self {
            Self::P2S => &P2S,
            Self::P1S => &P1S,
            Self::A1 => &A1,
            Self::A1Mini => &A1_MINI,
            Self::X2D => &X2D,
            Self::H3C => &H3C,
            Self::P3C => &P3C,
        }
    }

    pub fn name(self) -> &'static str {
        self.about().name
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.name() == name)
    }

    pub fn nozzles(self) -> Nozzles {
        self.about().nozzles
    }

    /// The names of its two nozzles, by id. None for one with one, or with a rack.
    pub fn two_nozzles(self) -> &'static [&'static str] {
        if let Nozzles::Two(names) = &self.about().nozzles { names } else { &[] }
    }

    /// How many positions its rack of tools has, or 0 without one.
    pub fn tools(self) -> u8 {
        if let Nozzles::Rack(count) = self.nozzles() { count } else { 0 }
    }
}

impl Field for Model {
    const KIND: &'static str = "a printer's model";

    fn read(value: &Value) -> Option<Self> {
        Self::named(value.as_str()?)
    }

    fn write(&self) -> Value {
        self.name().into()
    }
}

impl Ams {
    const ALL: [Self; 6] = [Self::First, Self::Lite, Self::TwoPro, Self::Ht, Self::ThreeH, Self::ThreeP];

    pub fn name(self) -> &'static str {
        match self {
            Self::First => "AMS",
            Self::Lite => "AMS lite",
            Self::TwoPro => "AMS 2 Pro",
            Self::Ht => "AMS HT",
            Self::ThreeH => "AMS 3H",
            Self::ThreeP => "AMS 3P",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ams| ams.name() == name)
    }

    /// For one that's part of the printer, where its slots start in the report's `tray_exist_bits`.
    pub fn first_bit(self) -> Option<i64> {
        match self {
            Self::ThreeH => Some(28),
            Self::ThreeP => Some(37),
            Self::First | Self::Lite | Self::TwoPro | Self::Ht => None,
        }
    }

    pub fn is_built_in(self) -> bool {
        self.first_bit().is_some()
    }
}
