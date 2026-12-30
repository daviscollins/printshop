//! Everything the server shares between its visitors and printers, and the only place where it changes.
//!
//! Whatever happens is an `Event`. `Shop::apply` has one place for each kind, which lists all that follows from it.
//! It can't save a file or call a printer itself, so it says what's to be done, in `Effects`.

use crate::ids::PrinterId;
use crate::json::Object;
use crate::settings::Settings;
use crate::time::Moment;
use serde_json::Value;
use std::collections::BTreeSet;

/// The files in the data folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum File {
    /// Spools, parts, orders, and which slot has which spool.
    Library,
    /// How to reach the printers, with their access codes.
    Printers,
    /// The Bambu account's token.
    Account,
    /// Passkeys, sessions and guest links.
    SignIns,
    /// The one-time link for adding a passkey.
    Invite,
    /// Upkeep that was done, and counters.
    Care,
    /// Past prints from the Bambu account.
    History,
    /// Prints that printshop saw.
    Prints,
    /// Copies of models.
    Saves,
    /// What was read from each model.
    Models,
    /// Which of Bambu's Ideas were already added.
    Ideas,
    Favorites,
    Settings,
    /// Which releases there are.
    Updates,
}

/// What happens when a file can't be read. None of them is ever written over before it's set aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damaged {
    /// The server doesn't start. Everything hangs on the library.
    Stop,
    /// It gets another name, and a new one is started.
    SetAside,
    /// It counts as if there were none, and is set aside when there's something to save.
    SetAsideLater,
    /// It's left for the owner to repair, and what needs it doesn't run.
    Leave,
}

impl File {
    pub const ALL: [File; 14] = [
        File::Library,
        File::Printers,
        File::Account,
        File::SignIns,
        File::Invite,
        File::Care,
        File::History,
        File::Prints,
        File::Saves,
        File::Models,
        File::Ideas,
        File::Favorites,
        File::Settings,
        File::Updates,
    ];

    pub fn name(self) -> &'static str {
        match self {
            File::Library => "library.json",
            File::Printers => "printer.json",
            File::Account => "bambu.json",
            File::SignIns => "auth.json",
            File::Invite => "invite.json",
            File::Care => "care.json",
            File::History => "history.json",
            File::Prints => "prints.json",
            File::Saves => "saves.json",
            File::Models => "models.json",
            File::Ideas => "ideas.json",
            File::Favorites => "favorites.json",
            File::Settings => "settings.json",
            File::Updates => "updates.json",
        }
    }

    /// Whether only printshop's own user may read it.
    pub fn is_private(self) -> bool {
        matches!(self, File::Printers | File::Account | File::SignIns | File::Invite)
    }

    /// Whether it's a list. All others are objects.
    pub fn is_list(self) -> bool {
        self == File::Prints
    }

    pub fn damaged(self) -> Damaged {
        match self {
            File::Library => Damaged::Stop,
            File::Printers | File::Account | File::SignIns | File::Invite | File::Settings => Damaged::SetAsideLater,
            File::Ideas => Damaged::Leave,
            File::Care
            | File::History
            | File::Prints
            | File::Saves
            | File::Models
            | File::Favorites
            | File::Updates => Damaged::SetAside,
        }
    }

    /// Whether a change made to it by hand, or by passkey.sh, counts at once and not only after a restart.
    pub fn is_followed(self) -> bool {
        matches!(self, File::Printers | File::Account | File::SignIns | File::Invite | File::Settings)
    }
}

/// Something that happened.
#[derive(Clone, Debug)]
pub enum Event {
    /// How to reach a printer was saved, for the first time or again.
    PrinterSaved {
        printer: PrinterId,
    },
    /// The owner picked another model, for another printer in the same place.
    ModelChanged {
        printer: PrinterId,
        model: String,
        before: String,
    },
    /// The model was wrong all along.
    ModelCorrected {
        printer: PrinterId,
        model: String,
        before: String,
    },
    AmsPicked {
        printer: PrinterId,
        ams: String,
        before: String,
    },
    PrinterRemoved {
        printer: PrinterId,
    },
    PrinterCameBack {
        printer: PrinterId,
    },
    PrinterReported {
        printer: PrinterId,
        report: Object,
    },
    AccountRead,
    FolderRead,
    /// The owner changed something in the Settings dialog.
    SettingsChosen {
        body: Object,
    },
}

/// Something for the program to do once the lock is let go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Follow a printer, and start again if it's followed already.
    Follow(PrinterId),
    StopFollowing(PrinterId),
    /// Ask Bambu soon, without waiting for the next time.
    AskBambu,
    /// Look through the projects folder soon.
    ReadFolder,
}

/// What follows from an event outside of the shop, and what whoever caused it is told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    /// Saved before anyone is answered.
    pub save: BTreeSet<File>,
    pub next: Vec<Next>,
    /// None is just "ok".
    pub reply: Option<Value>,
}

impl Effects {
    fn save(files: impl IntoIterator<Item = File>) -> Self {
        Self { save: files.into_iter().collect(), ..Self::default() }
    }

    fn next(next: impl IntoIterator<Item = Next>) -> Self {
        Self { next: next.into_iter().collect(), ..Self::default() }
    }

    fn replying(self, reply: Value) -> Self {
        Self { reply: Some(reply), ..self }
    }
}

/// Everything that's shared. There's one, and the program keeps it behind the only lock.
#[derive(Debug, Default)]
pub struct Shop {
    pub settings: Settings,
}

impl Shop {
    /// Takes over what a file has in it, or None if there isn't one. What isn't as it should be is added to `wrong`.
    pub fn put(&mut self, file: File, contents: Option<Value>, wrong: &mut Vec<String>) {
        let object = || contents.as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
        // Of what isn't built yet, nothing is read, so nothing can be saved over it either
        if file == File::Settings {
            self.settings = Settings::read(object(), "", wrong);
        }
    }

    /// What belongs in a file now. None if that part isn't built, so that it's never written.
    pub fn contents(&self, file: File) -> Option<Value> {
        match file {
            File::Settings => Some(Value::Object(self.settings.write_all())),
            _ => None,
        }
    }

    /// Changes what has to change after something happened. An error is for whoever caused it, and then nothing changed.
    ///
    /// Each kind has one place here that lists everything that follows. T062 fills in what's in brackets.
    pub fn apply(&mut self, event: Event, _moment: &mut Moment) -> Result<Effects, String> {
        Ok(match event {
            // [hours that were entered are claimed for its serial number]
            Event::PrinterSaved { printer } => Effects::next([Next::Follow(printer)]),
            // [upkeep for the new model; the parts that were fitted are swapped]
            Event::ModelChanged { .. } => Effects::default(),
            // [past prints and upkeep move to the right model]
            Event::ModelCorrected { .. } => Effects::default(),
            // [the AMS is listed as equipment, in place of the one before]
            Event::AmsPicked { .. } => Effects::default(),
            // [its parts are put away; the print it was making is given up]
            Event::PrinterRemoved { printer } => Effects::next([Next::StopFollowing(printer)]),
            // [its parts are taken out again]
            Event::PrinterCameBack { printer } => Effects::next([Next::Follow(printer)]),
            // [counters, spools, AMS units, tools, the print log, spools that ran out]
            Event::PrinterReported { .. } => Effects::default(),
            // [spools, then past prints, then ideas; one that fails leaves the others]
            Event::AccountRead => Effects::default(),
            // [files, saved copies, notes carried along with renamed files]
            Event::FolderRead => Effects::default(),
            Event::SettingsChosen { body } => {
                self.settings.edit(&body)?;
                Effects::save([File::Settings]).replying(self.settings.view())
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Time;
    use jiff::tz::TimeZone;
    use serde_json::json;

    fn apply(shop: &mut Shop, event: Event) -> Result<Effects, String> {
        let zone = TimeZone::UTC;
        shop.apply(event, &mut Moment { now: Time(0.0), zone: &zone, random: &mut |bytes| bytes.fill(7) })
    }

    #[test]
    fn a_change_says_what_to_save_and_a_refusal_changes_nothing() {
        let mut shop = Shop::default();
        let body = |value: Value| value.as_object().unwrap().clone();
        let effects = apply(&mut shop, Event::SettingsChosen { body: body(json!({"cost": true})) }).unwrap();
        assert_eq!((effects.save.len(), effects.next.len()), (1, 0));
        assert_eq!(effects.reply.unwrap()["cost"], true);
        let refused = apply(&mut shop, Event::SettingsChosen { body: body(json!({"cost": false, "edge_g": "?"})) });
        assert_eq!(refused.unwrap_err(), "Enter a weight in grams");
        assert!(shop.settings.cost);
    }

    #[test]
    fn a_printer_is_followed_from_when_its_saved_until_its_removed() {
        let printer = PrinterId::first();
        let saved = apply(&mut Shop::default(), Event::PrinterSaved { printer: printer.clone() }).unwrap();
        assert_eq!(saved.next, [Next::Follow(printer.clone())]);
        let removed = apply(&mut Shop::default(), Event::PrinterRemoved { printer: printer.clone() }).unwrap();
        assert_eq!(removed.next, [Next::StopFollowing(printer)]);
    }

    #[test]
    fn each_file_is_listed_once() {
        let names: BTreeSet<_> = File::ALL.iter().map(|file| file.name()).collect();
        assert_eq!(names.len(), File::ALL.len());
    }
}
