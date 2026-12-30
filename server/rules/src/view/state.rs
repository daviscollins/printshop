//! What /api/state sends the owner: the whole page except the projects. web/src/types.ts describes it.

use crate::care::jobs;
use crate::care::totals::Whose;
use crate::ids::{PrinterId, SpoolId};
use crate::json::Object;
use crate::models::Model;
use crate::parts::Part;
use crate::printers::following::{Following, Shown, Status, latest_places};
use crate::printers::{Saved, maker};
use crate::prints::{Ending, Print};
use crate::shop::Shop;
use crate::spools::Spool;
use crate::time::Moment;
use crate::view::printer::InSlot;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Only for keeping up with the printer and Bambu.
const BOOKKEEPING: [&str; 7] = ["rfid", "seen", "bambu", "mount", "cloud_id", "gone", "seen_in"];

/// What only the program knows.
#[derive(Clone, Copy, Debug)]
pub struct Site<'a> {
    /// The public address, or "".
    pub host: &'a str,
    /// Whether https://printshop.local is set up.
    pub has_local_https: bool,
}

#[derive(Debug, Serialize)]
pub struct State {
    /// It goes up with every change.
    pub rev: u64,
    pub low: f64,
    pub settings: Value,
    pub spools: Vec<SpoolShown>,
    pub looks: Object,
    pub parts: Vec<Object>,
    pub printers: Vec<Desk>,
    /// T078 follows the account.
    pub cloud: Cloud,
    pub site: String,
    pub local_https: bool,
}

#[derive(Debug, Serialize)]
pub struct SpoolShown {
    #[serde(flatten)]
    pub fields: Object,
    /// What the owner says its filament looks like.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Value>,
    /// The slot it's in, or "".
    pub loaded: String,
    pub loaded_in: String,
    pub tagged: bool,
    pub in_print: bool,
}

/// A printer with its things.
#[derive(Debug, Serialize)]
pub struct Desk {
    pub id: PrinterId,
    pub name: String,
    pub model: &'static str,
    /// What it really is, when it's saved as another model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<&'static str>,
    pub printer: Shown,
    /// How its last print went.
    pub last: Option<Ending>,
    pub care: jobs::Shown,
}

/// The sync with the Bambu account.
#[derive(Debug, Serialize)]
pub struct Cloud {
    pub status: &'static str,
    pub error: String,
    pub last: f64,
    pub count: Option<usize>,
    pub reading: bool,
}

impl Cloud {
    /// No account, or nothing to tell about it.
    pub fn off() -> Self {
        Self { status: "off", error: String::new(), last: 0.0, count: None, reading: false }
    }
}

/// Where a spool is.
#[derive(Clone, Debug)]
pub struct Loaded {
    pub label: String,
    pub printer: PrinterId,
}

impl Shop {
    /// Every printer that's set up, with what it says.
    fn listed<'a>(&'a self, off: &'a Following) -> Vec<(Saved, &'a Following)> {
        let with_said = |saved: Saved| {
            let following = self.followed.get(&saved.id).unwrap_or(off);
            (saved, following)
        };
        self.printers.all().into_iter().map(with_said).collect()
    }

    /// The spools, with where each of them is.
    pub fn shown_spools(&self) -> Vec<SpoolShown> {
        let off = Following::default();
        let listed = self.listed(&off);
        let mut views: Vec<Shown> = listed.iter().map(|(_, following)| following.view()).collect();
        self.view_spools(&listed, &mut views)
    }

    pub fn state(&self, site: Site, moment: &Moment) -> State {
        let off = Following::default();
        let listed = self.listed(&off);
        let mut views: Vec<Shown> = listed.iter().map(|(_, following)| following.view()).collect();
        let spools = self.view_spools(&listed, &mut views);
        let saved: Vec<Saved> = listed.iter().map(|(saved, _)| saved.clone()).collect();
        let mut upkeep = self.upkeep(&saved, moment).into_iter();
        let mut desk = |((saved, _), printer): ((Saved, &Following), Shown)| Desk {
            model: saved.model().map_or("", Model::name),
            found: saved.found().map(Model::name),
            last: self.prints.last(&saved.id),
            id: saved.id,
            name: saved.name,
            printer,
            care: upkeep.next().expect("there's one for each"),
        };
        State {
            rev: self.rev,
            low: self.library.low,
            settings: self.settings.view(),
            spools,
            looks: self.library.looks.clone(),
            parts: self.library.parts.iter().map(view_part).collect(),
            printers: listed.into_iter().zip(views).map(&mut desk).collect(),
            cloud: Cloud::off(),
            site: site.host.to_owned(),
            local_https: site.has_local_https,
        }
    }

    /// The serial number of every printer, or "". Also of those that were removed, so their prints aren't another's.
    pub(crate) fn serials(&self) -> BTreeMap<PrinterId, String> {
        let serial = |saved: &Saved| if saved.serial.is_empty() { &saved.known } else { &saved.serial }.clone();
        let mut serials: BTreeMap<PrinterId, String> =
            self.printers.removed().into_iter().map(|gone| (gone.id, gone.serial)).collect();
        serials.extend(self.printers.all().iter().map(|saved| (saved.id.clone(), serial(saved))));
        serials
    }

    /// The upkeep of these printers, which are all there are. No print counts twice.
    fn upkeep(&self, saved: &[Saved], moment: &Moment) -> Vec<jobs::Shown> {
        let off = Following::default();
        let serials = self.serials();
        let mut seen: Vec<Option<Model>> = Vec::new();
        let mut shown = Vec::new();
        for printer in saved {
            let model = printer.model();
            // Those that can't be told are the first's
            let mut strays: Vec<Option<Model>> = if seen.contains(&model) { vec![] } else { vec![model] };
            if seen.is_empty() {
                strays.push(None);
            }
            seen.push(model);
            let log: Vec<&Print> = self.prints.0.iter().filter(|print| *maker(saved, print) == printer.id).collect();
            let own = &serials[&printer.id];
            let others = serials.iter().filter(|(other, serial)| **other != printer.id && *serial != own);
            let others: Vec<String> = others.map(|(_, serial)| serial.clone()).collect();
            let following = self.followed.get(&printer.id).unwrap_or(&off);
            let is_online = following.status == Status::Online;
            let about = jobs::About {
                printer: &printer.id,
                log: &log,
                whose: Whose { serial: &printer.serial, model, others: &others, strays: &strays },
                known: &printer.known,
                codes: &if is_online { following.known.health_codes() } else { vec![] },
                parts: &self.library.parts,
                jobs: model.map_or(&[], |model| model.about().jobs),
            };
            shown.push(self.care.view(&self.history, about, moment));
        }
        shown
    }

    pub(crate) fn upkeep_of(&self, printer: &PrinterId, moment: &Moment) -> Option<jobs::Shown> {
        let saved = self.printers.all();
        let at = saved.iter().position(|saved| saved.id == *printer)?;
        self.upkeep(&saved, moment).into_iter().nth(at)
    }

    /// Also fills in each slot of `views`, which are the printers' own, in the order of `listed`.
    fn view_spools(&self, listed: &[(Saved, &Following)], views: &mut [Shown]) -> Vec<SpoolShown> {
        let loaded = self.fill_slots(listed, views);
        let mut in_print: BTreeSet<&SpoolId> = BTreeSet::new();
        for ((saved, _), view) in listed.iter().zip(&*views) {
            let Some(said) = view.said.as_ref().filter(|said| said.view.job.is_some()) else { continue };
            in_print.extend(self.prints.in_print(&saved.id));
            let slots = said.view.units.iter().flat_map(|unit| &unit.slots).filter(|slot| slot.feeding);
            in_print.extend(slots.filter_map(|slot| slot.spool.as_ref()?.spool.as_ref()));
        }
        let show = |spool: &Spool| {
            let look = self.library.looks.get(&spool.filament());
            view_spool(spool, loaded.get(&spool.id), in_print.contains(&spool.id), look)
        };
        self.library.spools.iter().map(show).collect()
    }

    /// Works out which spool is in each slot, and where each spool is.
    fn fill_slots(&self, listed: &[(Saved, &Following)], views: &mut [Shown]) -> BTreeMap<SpoolId, Loaded> {
        let places = if listed.len() > 1 {
            latest_places(listed.iter().map(|(saved, following)| (&saved.id, *following)))
        } else {
            BTreeMap::new()
        };
        let mut loaded = BTreeMap::new();
        for ((saved, _), view) in listed.iter().zip(views) {
            for unit in view.said.iter_mut().flat_map(|said| &mut said.view.units) {
                let is_only = unit.slots.len() == 1;
                for slot in &mut unit.slots {
                    let label = if is_only { unit.name.clone() } else { format!("{} slot {}", unit.name, slot.n) };
                    let filament = slot.tray.filament();
                    let is_here = |tag: &str| places.get(tag).is_none_or(|place| *place == saved.id);
                    let spool = filament
                        .filter(|filament| is_here(&filament.rfid))
                        .and_then(|filament| self.library.in_slot(&slot.id, filament, &saved.id));
                    if let Some(spool) = &spool {
                        let label = if listed.len() > 1 { format!("{}, {label}", saved.name) } else { label.clone() };
                        loaded.insert(spool.clone(), Loaded { label, printer: saved.id.clone() });
                    }
                    let is_tagged = filament.is_some_and(|filament| !filament.rfid.is_empty());
                    slot.spool = Some(InSlot { label, spool, tagged: is_tagged });
                }
            }
        }
        loaded
    }
}

/// All but what identifies it.
fn view_part(part: &Part) -> Object {
    let mut shown = part.write();
    shown.shift_remove("sn");
    shown
}

pub fn view_spool(spool: &Spool, loaded: Option<&Loaded>, in_print: bool, look: Option<&Value>) -> SpoolShown {
    let mut fields = Object::from_iter([("finished".to_owned(), "".into()), ("empty".to_owned(), "".into())]);
    fields.extend(spool.write().into_iter().filter(|(field, _)| !BOOKKEEPING.contains(&field.as_str())));
    SpoolShown {
        fields,
        look: look.filter(|look| **look != json!({})).cloned(),
        loaded: loaded.map(|loaded| loaded.label.clone()).unwrap_or_default(),
        loaded_in: loaded.map(|loaded| loaded.printer.to_string()).unwrap_or_default(),
        tagged: !spool.rfid.is_empty(),
        in_print,
    }
}
