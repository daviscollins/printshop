//! Everything the server shares between its visitors and printers, and the only place where it changes.
//!
//! Whatever happens is an `Event`. `Shop::apply` has one place for each kind, which lists all that follows from it.
//! It can't save a file or call a printer itself, so it says what's to be done, in `Effects`.

mod report;

use crate::account::{self, Cloud, News};
use crate::care::{Care, History, has_seen, parse_hours};
use crate::ideas::{self, Ideas};
use crate::ids::PrinterId;
use crate::json::Object;
use crate::loose;
use crate::models::{Ams, Model, Serial};
use crate::orders::{Order, import};
use crate::parts::edit::PartChange;
use crate::parts::{Equipment, ToolHours};
use crate::printers::following::{Following, Status};
use crate::printers::{Printers, Saved};
use crate::prints::Prints;
use crate::projects::moves::{self, Followed, Now, Places};
use crate::projects::names::nfc;
use crate::projects::notes::Notes;
use crate::projects::{Copies, Found, Projects, Saves, Tree};
use crate::record::{By, Field, Mark};
use crate::settings::Settings;
use crate::setup::Tried;
use crate::sign_ins::{Invite, SignIn, SignIns};
use crate::spools::{Library, SpoolState};
use crate::time::{Moment, Time};
use crate::updates::{self, Checked, Updates};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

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
    /// Where model files and projects were last seen.
    Places,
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
    pub const ALL: [File; 15] = [
        File::Library,
        File::Printers,
        File::Account,
        File::SignIns,
        File::Invite,
        File::Care,
        File::History,
        File::Prints,
        File::Saves,
        File::Places,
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
            File::Places => "places.json",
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
            | File::Places
            | File::Models
            | File::Favorites
            | File::Updates => Damaged::SetAside,
        }
    }

    /// Whether a change made to it by hand, or by passkey.sh, counts at once and not only after a restart.
    pub fn is_followed(self) -> bool {
        matches!(self, File::Printers | File::Account | File::SignIns | File::Invite | File::Settings | File::Ideas)
    }
}

/// What the owner does with a spool. Each comes with what the page sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpoolChange {
    /// Adds one, or changes one.
    Edit,
    /// Takes off what a print used.
    TakeOff,
    Finish,
    Reopen,
    Delete,
    /// Says which one is in a slot.
    Assign,
    /// Brings back one that was deleted, but is loaded.
    Restore,
    /// Says below which weight they count as running low.
    SetLow,
}

/// How a try to connect to a printer went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connection {
    Starting,
    /// It let us in. `pin` is the fingerprint of its certificate.
    Made {
        serial: String,
        pin: String,
    },
    /// It ended, or never came about. What to tell the owner, and whether that may pass by itself.
    Failed {
        problem: String,
        may_pass: bool,
    },
    /// There's no address any more.
    Off,
}

/// Something that happened.
#[derive(Clone, Debug)]
pub enum Event {
    /// The files were read, and nothing else happened yet. `was_in_use` says whether there's no printer file, though
    /// there are other signs of use.
    Started {
        was_in_use: bool,
    },
    PrinterConnection {
        printer: PrinterId,
        connection: Connection,
    },
    /// It was asked for everything it knows.
    PrinterAsked {
        printer: PrinterId,
    },
    /// How to reach a printer was saved, for the first time or again.
    PrinterSaved {
        printer: PrinterId,
    },
    /// The owner picked another model, for another printer in the same place.
    ModelChanged {
        printer: PrinterId,
        model: Model,
        /// None if it's new.
        before: Option<Model>,
    },
    /// The model was wrong all along.
    ModelCorrected {
        printer: PrinterId,
        model: Model,
        before: Model,
    },
    AmsPicked {
        printer: PrinterId,
        ams: Ams,
        before: Option<Ams>,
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
    /// The owner signed in to the Bambu account.
    AccountSignedIn {
        token: String,
    },
    /// The owner wants to see what's new in the account.
    AccountWanted,
    /// Something came of asking Bambu.
    Account(News),
    /// Something became of a model in the Ideas collection. `key` is MakerWorld's number for it.
    Idea {
        key: String,
        outcome: ideas::Outcome,
    },
    /// There's a folder with projects to watch.
    FolderConnected,
    FolderRead(Box<Found>),
    /// The folder couldn't be read. What to tell the owner.
    FolderFailed {
        problem: String,
    },
    ProjectRenamed {
        old: String,
        new: String,
    },
    /// Something got the mark of a favorite, or lost it. `path` is "" for a project itself.
    Favored {
        path: String,
        on: bool,
    },
    /// A file outside any project was moved into one, which has its mark now.
    LooseFileMoved {
        name: String,
    },
    /// The browser made a small copy of a picture, and it was saved.
    SmallPictureMade {
        key: String,
    },
    /// The browser drew a model, and that was saved.
    ModelDrawn {
        sha: String,
    },
    /// The owner said which file a print was.
    PrintAssigned {
        print: String,
        path: String,
    },
    /// The owner set up a printer, and this came of trying its address, if there was one to try.
    PrinterSetUp {
        body: Object,
        tried: Option<Tried>,
    },
    RemovePrinter {
        body: Object,
    },
    RenamePrinter {
        body: Object,
    },
    /// The owner typed in the hours on a printer's screen.
    HoursEntered {
        body: Object,
    },
    /// A job on the upkeep list was done, or not after all.
    CareDone {
        body: Object,
    },
    /// What was picked of an order that was read.
    OrderAdded {
        body: Object,
    },
    /// The spools that were on the way.
    OrdersArrived,
    PartChanged {
        change: PartChange,
        body: Object,
    },
    /// The owner changed something in the Settings dialog.
    SettingsChosen {
        body: Object,
    },
    SpoolChanged {
        change: SpoolChange,
        body: Object,
    },
    /// GitHub was asked for new releases, `at` that time.
    UpdatesChecked {
        found: Checked,
        at: Time,
    },
    /// The owner looked at what's new in a release.
    ReleaseSeen {
        body: Object,
    },
    /// Somebody signed in or out, or the owner changed who can.
    SignIn(SignIn),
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

    fn save_if(&mut self, is_so: bool, file: File) {
        if is_so {
            self.save.insert(file);
        }
    }

    /// What follows from something else that happened with it.
    pub(crate) fn add(&mut self, others: Self) {
        self.save.extend(others.save);
        self.next.extend(others.next);
        self.reply = others.reply.or(self.reply.take());
    }

    pub(crate) fn replying(self, reply: Value) -> Self {
        Self { reply: Some(reply), ..self }
    }
}

/// Everything that's shared. There's one, and the program keeps it behind the only lock.
#[derive(Clone, Debug, Default)]
pub struct Shop {
    /// It goes up with every change to the library, so the page knows there's something new.
    pub rev: u64,
    pub library: Library,
    pub printers: Printers,
    pub followed: BTreeMap<PrinterId, Following>,
    pub settings: Settings,
    pub sign_ins: SignIns,
    pub invite: Option<Invite>,
    pub care: Care,
    pub history: History,
    pub prints: Prints,
    pub projects: Projects,
    pub tool_hours: ToolHours,
    /// What's needed to ask the Bambu account, if somebody signed in to it.
    pub account: Option<Object>,
    pub ideas: Ideas,
    pub updates: Updates,
    /// How reading the account goes.
    pub cloud: Cloud,
}

impl Shop {
    /// Takes over what a file has in it, or None if there isn't one. What isn't as it should be is added to `wrong`.
    pub fn put(&mut self, file: File, contents: Option<Value>, wrong: &mut Vec<String>) {
        let object = || contents.as_ref().and_then(Value::as_object).cloned();
        let read = object().unwrap_or_default();
        match file {
            File::Library => self.library = object().map_or_else(Library::new, |read| Library::read(read, "", wrong)),
            File::Printers => {
                self.printers = read.into();
                self.forget_gone();
            }
            File::Settings => self.settings = Settings::read(read, "", wrong),
            File::SignIns => self.sign_ins = SignIns::from_file(read, wrong),
            File::Invite => self.invite = object().map(|read| Invite::read(read, "", wrong)),
            File::Account => self.account = object(),
            File::Care => self.care = Care::from_file(read, wrong),
            File::History => self.history = By::read_noting(&read.into(), "", wrong).unwrap_or_default(),
            File::Prints => {
                let prints = contents.and_then(|list| Vec::read_noting(&list, "", wrong));
                self.prints = Prints(prints.unwrap_or_default());
            }
            File::Saves => self.projects.copies.saves = Saves::read(read, "", wrong),
            File::Places => self.projects.places = object().map(|read| Places::read(read, "", wrong)),
            File::Models => {
                self.projects.copies.models = By::read_noting(&read.into(), "", wrong).unwrap_or_default();
            }
            File::Favorites => self.projects.favorites = read,
            File::Ideas => self.ideas = ideas::read(read, wrong),
            File::Updates => self.updates = updates::read(read, wrong),
        }
    }

    /// What's known of a printer that isn't listed any more is of no use.
    fn forget_gone(&mut self) {
        let listed: BTreeSet<PrinterId> = self.printers.all().into_iter().map(|saved| saved.id).collect();
        self.followed.retain(|printer, _| listed.contains(printer));
    }

    /// What moved since the folder was last looked through, going by what's in it now and the copies there are.
    pub fn follow(
        &self,
        tree: &Tree,
        notes: &BTreeMap<String, Notes>,
        copies: &Copies,
        unreadable: &[String],
        now: Time,
    ) -> Followed {
        let saved = copies.saves.files.iter().filter(|(_, copies)| !copies.is_empty()).map(|(path, _)| path);
        let named: BTreeSet<String> = saved.chain(self.prints.files()).map(str::to_owned).collect();
        let now = Now { tree, notes, copies, named: &named, unreadable, time: now };
        moves::follow(self.projects.places.as_ref(), &now)
    }

    /// What belongs in a file now, or `null` if there shouldn't be one.
    pub fn contents(&self, file: File) -> Value {
        match file {
            File::Library => Value::Object(self.library.write()),
            File::Printers => Value::Object(self.printers.as_json().clone()),
            File::SignIns => Value::Object(self.sign_ins.write_all()),
            File::Invite => self.invite.as_ref().map_or(Value::Null, |invite| Value::Object(invite.write_all())),
            File::Settings => Value::Object(self.settings.write_all()),
            File::Account => self.account.clone().map_or(Value::Null, Value::Object),
            File::Care => Value::Object(self.care.write()),
            File::History => self.history.write(),
            File::Prints => self.prints.write(),
            File::Saves => Value::Object(self.projects.copies.saves.write_all()),
            File::Places => {
                self.projects.places.as_ref().map_or(Value::Null, |places| Value::Object(places.write_all()))
            }
            File::Models => self.projects.copies.models.write(),
            File::Favorites => Value::Object(self.projects.favorites.clone()),
            File::Ideas => self.ideas.write(),
            File::Updates => self.updates.write_all().into(),
        }
    }

    /// Changes what has to change after something happened. An error is for whoever caused it, and then nothing changed.
    ///
    /// Each kind has one place here that lists everything that follows.
    pub fn apply(&mut self, event: Event, moment: &mut Moment) -> Result<Effects, String> {
        let mut effects = self.follow_up(event, moment)?;
        if effects.save.contains(&File::Library) {
            self.rev += 1;
        }
        if effects.save.contains(&File::Prints) {
            // The projects show them, and one may have been an idea
            self.projects.rev += 1;
            effects.next.push(Next::ReadFolder);
        }
        Ok(effects)
    }

    pub(crate) fn follow_up(&mut self, event: Event, moment: &mut Moment) -> Result<Effects, String> {
        Ok(match event {
            Event::Started { was_in_use } => {
                self.rev = (moment.now.0 * 1000.0) as u64;
                self.projects.rev = 1;
                let mut effects = Effects::default();
                effects.save_if(self.printers.migrate(was_in_use), File::Printers);
                self.care.begin(moment.now);
                for (printer, model) in self.models() {
                    effects.save_if(self.care.use_model(model, &printer, moment.now), File::Care);
                }
                effects
            }
            Event::PrinterConnection { printer, connection } => self.connection(&printer, connection),
            Event::PrinterAsked { printer } => {
                if let Some(following) = self.followed.get_mut(&printer) {
                    following.asked = moment.now;
                }
                Effects::default()
            }
            // Hours that were entered are its own from now on, and it's followed from the start
            Event::PrinterSaved { printer } => {
                let saved = self.printers.get(&printer).unwrap_or_default();
                let mut effects = Effects::save([File::Printers]);
                effects.save_if(self.care.claim_reading(&printer, &saved.serial, saved.model()), File::Care);
                effects.next.push(Next::Follow(printer));
                effects
            }
            // Its upkeep, and the things that are on it
            Event::ModelChanged { printer, model, before } => {
                let mut effects = Effects::save([File::Library]);
                effects.save_if(self.care.use_model(model, &printer, moment.now), File::Care);
                let models = self.models();
                self.equipment(&models).swap_printer(model, before, &printer, moment);
                effects
            }
            // Past prints, unless there really was one of the other model, whose prints they may be
            Event::ModelCorrected { printer, model, before } => {
                if has_seen(&self.history, before) {
                    return Ok(Effects::default());
                }
                self.prints.change_model(model, before, &printer);
                Effects::save([File::Prints])
            }
            // It's listed as equipment, in place of the one before
            Event::AmsPicked { printer, ams, before } => {
                let models = self.models();
                self.equipment(&models).pick_ams(ams, before, &printer, moment);
                Effects::save([File::Library])
            }
            // It isn't followed any more, its things are put away, and the print it was making is given up
            Event::PrinterRemoved { printer } => {
                self.followed.remove(&printer);
                let models = self.models();
                self.equipment(&models).put_away(&printer);
                let mut effects = Effects::save([File::Printers, File::Library]);
                effects.save_if(self.prints.give_up(&printer, moment.now), File::Prints);
                effects.next.push(Next::StopFollowing(printer));
                effects
            }
            // Its things are taken out again
            Event::PrinterCameBack { printer } => {
                let models = self.models();
                self.equipment(&models).take_back(&printer);
                Effects::save([File::Printers, File::Library])
            }
            Event::PrinterReported { printer, report } => self.reported(&printer, &report, moment),
            // Only the token is kept, and it's read at once
            Event::AccountSignedIn { token } => {
                self.account = Some(account::signed_in(&token, moment));
                let mut effects = Effects::save([File::Account]);
                effects.add(self.follow_up(Event::AccountWanted, moment)?);
                effects
            }
            Event::AccountWanted => {
                self.cloud.ask();
                Effects { next: vec![Next::AskBambu], ..Effects::default() }
            }
            // The spools come first, then past prints, then ideas. One that fails leaves what came before
            Event::Account(news) => {
                self.cloud.follow(&news, moment.now);
                let mut effects = Effects::default();
                match news {
                    News::Spools(entries) => {
                        let has_changed = self.library.follow_account(&entries, &self.printers.all(), moment);
                        effects.save_if(has_changed, File::Library);
                    }
                    News::Prints(found) => {
                        effects.save_if(!found.is_empty(), File::History);
                        for (number, past) in found.iter() {
                            self.history.set(number, past.clone());
                        }
                    }
                    _ => {}
                }
                effects
            }
            Event::Idea { key, outcome } => {
                ideas::note(&mut self.ideas, &key, outcome, moment.now);
                Effects::save([File::Ideas])
            }
            Event::UpdatesChecked { found, at } => {
                self.updates.note(found, at);
                Effects::save([File::Updates])
            }
            Event::ReleaseSeen { body } => {
                self.updates.see(body.get("version"))?;
                Effects::save([File::Updates])
            }
            Event::FolderConnected => {
                self.projects.is_connected = true;
                Effects::default()
            }
            // The program made the copies, and carried notes along with renamed files
            Event::FolderRead(found) => {
                let has_moved = !found.moves.is_empty();
                self.prints.follow(&found.moves);
                let is_remembered = self.projects.places.as_ref() == Some(&found.places);
                let has_copies = self.projects.found(*found);
                let mut effects =
                    if has_copies { Effects::save([File::Saves, File::Models]) } else { Effects::default() };
                effects.save_if(!is_remembered, File::Places);
                effects.save_if(has_moved, File::Prints);
                effects
            }
            Event::FolderFailed { problem } => {
                (self.projects.is_ready, self.projects.error) = (true, problem);
                Effects::default()
            }
            // Its copies, and the prints that were said to be of its files
            Event::ProjectRenamed { old, new } => {
                self.projects.copies.rename_project(&old, &new);
                self.prints.rename_project(&old, &new);
                if let Some(places) = &mut self.projects.places {
                    places.rename_project(&old, &new);
                }
                Effects::save([File::Saves, File::Places, File::Models, File::Prints])
            }
            Event::Favored { path, on } => {
                self.projects.rev += 1;
                let mut effects = Effects::default();
                effects.save_if(!path.is_empty() && self.projects.favor(&path, on), File::Favorites);
                effects
            }
            Event::LooseFileMoved { name } => {
                let was_there = self.projects.favorites.shift_remove(&nfc(&name)).is_some();
                let mut effects = Effects::default();
                effects.save_if(was_there, File::Favorites);
                effects
            }
            Event::SmallPictureMade { key } => {
                self.projects.small.insert(key);
                self.projects.rev += 1;
                Effects::default()
            }
            Event::ModelDrawn { sha } => {
                let Some(inside) = self.projects.copies.models.get_mut(&sha) else { return Ok(Effects::default()) };
                (inside.thumb, inside.drawn) = (Mark(true), Mark(true));
                self.projects.rev += 1;
                Effects::save([File::Models])
            }
            Event::PrintAssigned { print, path } => {
                self.prints.assign(&print, &path)?;
                Effects::save([File::Prints])
            }
            Event::PrinterSetUp { body, tried } => self.set_up(&body, tried, moment)?,
            Event::RemovePrinter { body } => self.remove_printer(&body, moment)?,
            Event::RenamePrinter { body } => {
                self.rename_printer(&body)?;
                Effects::save([File::Printers])
            }
            Event::HoursEntered { body } => self.hours_entered(&body, moment)?,
            Event::CareDone { body } => {
                let printer = self.printers.which(&body)?;
                let jobs = self.model_of(&printer).map_or(&[][..], |model| model.about().jobs);
                self.care.mark(&body, jobs, &printer, moment)?;
                Effects::save([File::Care])
            }
            Event::PartChanged { change, body } => self.part_changed(change, &body, moment)?,
            Event::OrderAdded { body } => {
                let models = self.models();
                let added = self.equipment(&models).add_order(&body, moment)?;
                Effects::save([File::Library]).replying(added)
            }
            Event::OrdersArrived => {
                let arrived = self.library.orders_arrived();
                Effects::save([File::Library]).replying(json!({"arrived": arrived}))
            }
            Event::SettingsChosen { body } => {
                self.settings.edit(&body)?;
                Effects::save([File::Settings]).replying(self.settings.view())
            }
            Event::SpoolChanged { change, body } => self.spool_changed(change, &body, moment)?,
            Event::SignIn(what) => {
                let is_invited = matches!(what, SignIn::KeyAdded { .. });
                let has_changed = self.sign_ins.apply(what, &mut self.invite, moment)?;
                let files = [(has_changed, File::SignIns), (is_invited, File::Invite)];
                Effects::save(files.into_iter().filter(|(is_so, _)| *is_so).map(|(_, file)| file))
            }
        })
    }

    fn connection(&mut self, printer: &PrinterId, connection: Connection) -> Effects {
        // It may have been removed in the meantime
        let Some(saved) = self.printers.get(printer) else { return Effects::default() };
        let following = self.followed.entry(printer.clone()).or_default();
        match connection {
            Connection::Off => following.status = Status::Off,
            Connection::Starting => {
                if following.status != Status::Online {
                    following.status = Status::Connecting;
                }
                following.model = saved.model();
            }
            Connection::Made { serial, pin } => {
                let model = saved.model().or(Serial::read(&serial).model());
                following.connected(model.unwrap_or(following.model()), saved.picked_ams(), &serial);
                // The first certificate it shows is the one it has to have from then on
                if saved.pin.is_empty() && saved.serial == serial {
                    self.printers.change(printer, |entry| {
                        entry.insert("pin".to_owned(), pin.into());
                    });
                    return Effects::save([File::Printers]);
                }
            }
            Connection::Failed { problem, may_pass } => {
                following.status = if may_pass { Status::Offline } else { Status::Error };
                following.problem = problem;
            }
        }
        Effects::default()
    }

    pub fn model_of(&self, printer: &PrinterId) -> Option<Model> {
        self.printers.get(printer).and_then(|saved| saved.model())
    }

    /// What the page shows of an order that was read.
    pub fn view_order(&self, order: Order, moment: &mut Moment) -> Value {
        let printers: Vec<Model> = self.printers.all().iter().filter_map(Saved::model).collect();
        import::annotate(order, &self.library, &printers, moment)
    }

    /// The model of every printer that's listed.
    fn models(&self) -> BTreeMap<PrinterId, Model> {
        self.printers.all().into_iter().filter_map(|saved| Some((saved.id.clone(), saved.model()?))).collect()
    }

    fn equipment<'a>(&'a mut self, models: &'a BTreeMap<PrinterId, Model>) -> Equipment<'a> {
        Equipment { library: &mut self.library, tool_hours: &mut self.tool_hours, models }
    }

    fn part_changed(&mut self, change: PartChange, body: &Object, moment: &mut Moment) -> Result<Effects, String> {
        let printer = match change {
            PartChange::Edit | PartChange::Use | PartChange::StarterKit => self.printers.which(body)?,
            PartChange::Delete | PartChange::Arrived => PrinterId::first(), // it makes no difference
        };
        let models = self.models();
        if change == PartChange::StarterKit && !models.contains_key(&printer) {
            return Err("Set up your printer first, so printshop knows what came with it".to_owned());
        }
        let reply = self.equipment(&models).change(change, body, &printer, moment)?;
        Ok(Effects::save([File::Library]).replying(reply))
    }

    /// Fewer than printshop knows of may be a slip, so for those the owner has to be sure.
    fn hours_entered(&mut self, body: &Object, moment: &Moment) -> Result<Effects, String> {
        let printer = self.printers.which(body)?;
        let saved = self.printers.get(&printer).ok_or("Set up your printer first")?;
        let hours = parse_hours(&loose::id(body.get("hours").ok_or("Enter the hours")?))?;
        if let Some(hours) = hours
            && body.get("sure") != Some(&Value::Bool(true))
        {
            let known = self.upkeep_of(&printer, moment).map_or(0.0, |care| care.totals.known);
            if hours < known {
                return Ok(Effects::default().replying(json!({"saved": false, "known": known})));
            }
        }
        let serial = if saved.serial.is_empty() { &saved.known } else { &saved.serial };
        self.care.set_reading(&printer, serial, saved.model(), hours, moment.now);
        Ok(Effects::save([File::Care]).replying(json!({"saved": true})))
    }

    fn spool_changed(&mut self, change: SpoolChange, body: &Object, moment: &mut Moment) -> Result<Effects, String> {
        let library = &mut self.library;
        let asked = body.get("id").and_then(Value::as_str).and_then(|id| library.find(id)).map(|spool| spool.state);
        let is_so_already = match change {
            SpoolChange::Finish => asked == Some(SpoolState::Finished),
            SpoolChange::Reopen => asked != Some(SpoolState::Finished),
            SpoolChange::Delete => asked.is_none(),
            _ => false,
        };
        let trays_of = |printer| self.followed.get(printer).map(|followed| followed.known.trays()).unwrap_or_default();
        let reply = match change {
            SpoolChange::Edit => Some(json!({"id": library.edit(body, moment)?})),
            SpoolChange::TakeOff => library.take_off(body, moment).map(|()| None)?,
            SpoolChange::Finish => Some(library.finish(body, moment)?),
            SpoolChange::Reopen => library.reopen(body, moment).map(|()| None)?,
            SpoolChange::Delete => {
                library.delete(body);
                None
            }
            SpoolChange::Assign => {
                let printer = self.printers.which(body)?;
                library.assign(body, &trays_of(&printer), &printer, moment).map(|()| None)?
            }
            SpoolChange::Restore => {
                let printer = self.printers.which(body)?;
                let slot = body.get("slot").and_then(Value::as_str).unwrap_or_default();
                library.restore(slot, &trays_of(&printer), &printer, moment);
                None
            }
            SpoolChange::SetLow => library.set_low(body).map(|()| None)?,
        };
        let effects = if is_so_already { Effects::default() } else { Effects::save([File::Library]) };
        Ok(Effects { reply, ..effects })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
