//! Setting up printers from the page. The program tries the connection in between: `to_try` says which, and whatever
//! came of it is part of the event that saves the printer.
//!
//! Access codes come in here and never go back out.

use crate::ids::PrinterId;
use crate::json::Object;
use crate::models::{Ams, Model, Serial};
use crate::pattern::Look;
use crate::printers::{Asked, Saved};
use crate::shop::{Effects, Event, Shop};
use crate::time::Moment;
use crate::values::{is_something, text};
use serde_json::{Value, json};
use std::net::Ipv4Addr;

const CONNECTION: [&str; 4] = ["ip", "serial", "code", "pin"];
const LONGEST_NAME: usize = 30; // it has to fit on the tray

crate::patterns! {
    SERIAL = "^[0-9A-Z]{8,24}$";
    ENDS_IN_NUMBER = r"^ \d+$";
}

/// How to reach a printer that isn't saved yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub ip: String,
    pub serial: String,
    pub code: String,
    /// The fingerprint it has to have, or "" if it's new.
    pub pin: String,
}

/// What came of trying an address.
#[derive(Clone, Debug, PartialEq)]
pub enum Tried {
    /// It let us in. `status` is everything it knows, if that came.
    Reached { pin: String, status: Option<Object> },
    /// What to check.
    Failed(String),
}

/// What the owner asked for, once it all makes sense.
struct Wanted {
    asked: Asked,
    model: Model,
    ams: Option<Ams>,
    step: Step,
}

enum Step {
    /// Only save the model.
    Model,
    /// The serial number is another model's, which is saved in place of the one that was picked.
    Another {
        serial: String,
    },
    Try(Address),
}

/// Whether it's an address on a home network.
pub fn is_at_home(ip: &str) -> bool {
    ip.parse::<Ipv4Addr>().is_ok_and(|ip| ip.is_private())
}

fn no_longer<T>() -> Result<T, String> {
    Err("That printer is no longer set up".to_owned())
}

impl Saved {
    /// What a request with an empty code uses. A kept code only goes to the same device.
    fn kept_code(self, serial: &str) -> Option<(String, String)> {
        (!self.code.is_empty() && self.serial == serial).then_some((self.code, self.pin))
    }

    /// Whether it's only called what its model says, like "P2S 2", so its name changes with it.
    fn is_named_by_model(&self, model: &str) -> bool {
        let rest = self.name.strip_prefix(model);
        self.name.is_empty() || rest.is_some_and(|rest| rest.is_empty() || ENDS_IN_NUMBER.is_in(rest))
    }
}

impl Shop {
    /// The connection to try before a printer is saved, or None if there's nothing to try.
    pub fn to_try(&self, body: &Object) -> Result<Option<Address>, String> {
        Ok(match self.wanted(body)?.step {
            Step::Try(address) => Some(address),
            Step::Model | Step::Another { .. } => None,
        })
    }

    fn wanted(&self, body: &Object) -> Result<Wanted, String> {
        let asked = self.printers.asked(body, true)?;
        let named = |name: &str| body.get(name).and_then(Value::as_str);
        let model = named("model").and_then(Model::named).ok_or("Pick your printer")?;
        let ams = match body.get("ams").filter(|ams| is_something(Some(ams))) {
            None => None,
            Some(ams) => {
                let ams = ams.as_str().and_then(Ams::named).filter(|ams| model.about().ams.contains(ams));
                Some(ams.ok_or("Pick your AMS")?)
            }
        };
        let [ip, serial, code] = ["ip", "serial", "code"].map(|field| text(body.get(field), usize::MAX));
        let serial = serial.to_uppercase();
        if ip.is_empty() && serial.is_empty() && code.is_empty() {
            return Ok(Wanted { asked, model, ams, step: Step::Model });
        }
        if !SERIAL.is_in(&serial) {
            return Err("Check the serial number: it's letters and digits, on the printer's label".to_owned());
        }
        let is_another = match Serial::read(&serial) {
            Serial::Unsupported => {
                let [most @ .., last] = Model::ALL.map(Model::name);
                let names = format!("{} and {last}", most.join(", "));
                return Err(format!(
                    "That serial number is another printer. printshop supports only the {names} so far."
                ));
            }
            Serial::Of(detected) => detected != model,
            Serial::Unknown => false,
        };
        let is_it = |saved: &Saved| asked == Asked::Listed(saved.id.clone());
        if let Some(taken) = self.printers.all().into_iter().find(|saved| saved.serial == serial && !is_it(saved)) {
            return Err(format!("That's your {}, which is already set up", taken.name));
        }
        if is_another {
            return Ok(Wanted { asked, model, ams, step: Step::Another { serial } });
        }
        if !is_at_home(&ip) {
            return Err("Check the IP address: it should be one on your home network, like 192.168.1.20".to_owned());
        }
        let (code, pin) = if code.is_empty() {
            let kept = self.printers.all().into_iter().find(is_it).and_then(|saved| saved.kept_code(&serial));
            kept.ok_or("Enter the access code")?
        } else {
            (code, String::new())
        };
        Ok(Wanted { asked, model, ams, step: Step::Try(Address { ip, serial, code, pin }) })
    }

    /// Saves the model, and the connection if it works, of a printer that's set up or a new one. The reply has its id, so
    /// trying again changes that one.
    pub(crate) fn set_up(
        &mut self,
        body: &Object,
        tried: Option<Tried>,
        moment: &mut Moment,
    ) -> Result<Effects, String> {
        let Wanted { asked, model, ams, step } = self.wanted(body)?;
        let mut effects = Effects::default();
        let (printer, more) = match (step, tried) {
            (Step::Another { serial }, _) => {
                // Never leave the wrong one picked, whatever the owner does next: its upkeep isn't this printer's
                let detected = Serial::read(&serial).model().unwrap_or(model);
                let printer = self.right_one(asked, detected, &serial, &mut effects, moment)?;
                let ams = ams.filter(|ams| detected.about().ams.contains(ams));
                self.save(&printer, detected, None, ams, &mut effects, moment)?;
                (printer, json!({"connected": false, "mismatch": detected.name()}))
            }
            (Step::Try(Address { ip, serial, code, .. }), Some(Tried::Reached { pin, status })) => {
                let printer = self.right_one(asked, model, &serial, &mut effects, moment)?;
                if let Some(status) = status {
                    self.seed(&printer, model, &serial, &status, moment);
                }
                self.save(&printer, model, Some([ip, serial, code, pin]), ams, &mut effects, moment)?;
                (printer, json!({"connected": true}))
            }
            (step, tried) => {
                let serial = if let Step::Try(address) = &step { &*address.serial } else { "" };
                let printer = match asked {
                    Asked::New => self.id_for_new(model, serial, &mut effects, moment)?,
                    Asked::Listed(printer) => printer,
                };
                self.save(&printer, model, None, ams, &mut effects, moment)?;
                let mut reply = json!({"connected": false});
                if let Some(Tried::Failed(problem)) = tried {
                    reply["problem"] = problem.into();
                }
                (printer, reply)
            }
        };
        let mut reply = more;
        (reply["saved"], reply["printer"]) = (true.into(), json!(printer));
        Ok(effects.replying(reply))
    }

    /// The id for a printer that's being added. One that was removed gets its own back, with its upkeep and things. Until
    /// there's a serial number it's taken to be the last one of its model that was removed: see `right_one`.
    fn id_for_new(
        &mut self,
        model: Model,
        serial: &str,
        effects: &mut Effects,
        moment: &mut Moment,
    ) -> Result<PrinterId, String> {
        let gone = self.printers.removed();
        let is_same = |old: &&Saved| if serial.is_empty() { old.model == model.name() } else { old.serial == serial };
        if let Some(old) = gone.iter().rfind(is_same) {
            self.printers.bring_back(&old.id);
            effects.add(self.follow_up(Event::PrinterCameBack { printer: old.id.clone() }, moment)?);
            return Ok(old.id.clone());
        }
        let is_first = self.printers.all().is_empty() && gone.iter().all(|old| !old.id.is_first());
        Ok(if is_first { PrinterId::first() } else { PrinterId::new(moment.new_id(6)) })
    }

    /// The id of the printer with this serial number, when the one that was asked for is new, or was only taken to be it.
    fn right_one(
        &mut self,
        asked: Asked,
        model: Model,
        serial: &str,
        effects: &mut Effects,
        moment: &mut Moment,
    ) -> Result<PrinterId, String> {
        if let Asked::Listed(printer) = asked {
            let known = self.printers.get(&printer).map(|saved| saved.known).unwrap_or_default();
            if known.is_empty() || known == serial {
                return Ok(printer);
            }
            effects.add(self.put_away(&printer, moment)?);
        }
        self.id_for_new(model, serial, effects, moment)
    }

    /// Takes over a full status that was just sent, so a model that limits how often isn't asked again.
    fn seed(&mut self, printer: &PrinterId, model: Model, serial: &str, status: &Object, moment: &Moment) {
        let following = self.followed.entry(printer.clone()).or_default();
        following.known = Default::default();
        following.known.add(status, model.about().is_partial);
        (following.known_of, following.asked) = (serial.to_owned(), moment.now);
    }

    /// Keeps what else is in the file. A connection that's another model's goes.
    fn save(
        &mut self,
        printer: &PrinterId,
        model: Model,
        connection: Option<[String; 4]>,
        ams: Option<Ams>,
        effects: &mut Effects,
        moment: &mut Moment,
    ) -> Result<(), String> {
        let saved = self.printers.get(printer).unwrap_or_default();
        let (before, was_wrong) = (saved.model(), saved.found() == Some(model));
        let is_renamed = before != Some(model) && saved.is_named_by_model(before.map_or("", Model::name));
        let name = is_renamed.then(|| self.printers.name_for(printer, model.name()));
        let was_ams = saved.picked_ams();
        self.printers.change(printer, |entry| change_entry(entry, model, connection, ams, name));
        let printer = printer.clone();
        let mut follow = |event| {
            effects.add(self.follow_up(event, moment)?);
            Ok::<_, String>(())
        };
        if before != Some(model) {
            follow(Event::ModelChanged { printer: printer.clone(), model, before })?;
            if let Some(before) = before.filter(|_| was_wrong) {
                follow(Event::ModelCorrected { printer: printer.clone(), model, before })?;
            }
        }
        if let Some(ams) = ams.filter(|_| ams != was_ams) {
            follow(Event::AmsPicked { printer: printer.clone(), ams, before: was_ams })?;
        }
        follow(Event::PrinterSaved { printer })
    }

    fn put_away(&mut self, printer: &PrinterId, moment: &mut Moment) -> Result<Effects, String> {
        self.printers.remove(printer);
        self.follow_up(Event::PrinterRemoved { printer: printer.clone() }, moment)
    }

    /// Its desk and connection go. Spools, prints, accessories and its upkeep stay.
    pub(crate) fn remove_printer(&mut self, body: &Object, moment: &mut Moment) -> Result<Effects, String> {
        let printer = self.printers.which(body)?;
        if self.printers.get(&printer).is_none() {
            return no_longer();
        }
        self.put_away(&printer, moment)
    }

    pub(crate) fn rename_printer(&mut self, body: &Object) -> Result<(), String> {
        let name = text(body.get("name"), usize::MAX);
        let name = name.split(crate::values::is_space).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ");
        let printer = self.printers.which(body)?;
        if self.printers.get(&printer).is_none() {
            return no_longer();
        }
        if name.is_empty() {
            return Err("Give the printer a name".to_owned());
        }
        if name.chars().count() > LONGEST_NAME {
            return Err(format!("Use a name of up to {LONGEST_NAME} characters"));
        }
        let is_taken = |saved: &Saved| saved.name.to_lowercase() == name.to_lowercase() && saved.id != printer;
        if self.printers.all().iter().any(is_taken) {
            return Err(format!("You already have a printer called {name}"));
        }
        self.printers.change(&printer, |entry| {
            entry.insert("name".to_owned(), name.into());
        });
        Ok(())
    }
}

/// What to save of a printer, given what was.
fn change_entry(
    entry: &mut Object,
    model: Model,
    connection: Option<[String; 4]>,
    ams: Option<Ams>,
    name: Option<String>,
) {
    let is_another = match Serial::read(&text(entry.get("serial"), usize::MAX)) {
        Serial::Of(was) => was != model,
        Serial::Unsupported => true,
        Serial::Unknown => false,
    };
    if connection.is_some() || is_another {
        entry.retain(|key, _| !CONNECTION.contains(&key.as_str()));
    }
    if connection.is_some() {
        entry.shift_remove("known");
    }
    // An AMS the model can't take is neither kept nor saved
    let kept = entry.get("ams").and_then(Value::as_str).and_then(Ams::named);
    if !kept.is_some_and(|ams| model.about().ams.contains(&ams)) {
        entry.shift_remove("ams");
    }
    if name.is_some() {
        entry.shift_remove("name");
    }
    entry.insert("model".to_owned(), model.name().into());
    if let Some(ams) = ams {
        entry.insert("ams".to_owned(), ams.name().into());
    }
    if let Some(name) = name.filter(|name| !name.is_empty()) {
        entry.insert("name".to_owned(), name.into());
    }
    if let Some(connection) = connection {
        entry.extend(CONNECTION.into_iter().zip(connection).map(|(key, value)| (key.to_owned(), value.into())));
    }
}
