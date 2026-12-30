//! The one lock. What's behind it can only be reached here, and only for as long as it takes.
//!
//! Files are saved before the lock is let go, so a file and what's in memory can't disagree. Whatever may take longer,
//! such as calling a printer, is handed on as `Next` and happens afterwards.

use crate::clock::{log, with_moment};
use crate::files::Folder;
use rules::shop::{Event, File, Next, Shop};
use rules::values::is_something;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Why something didn't change.
#[derive(Debug)]
pub enum NotChanged {
    /// A rule turned it down, and says why.
    Refused(String),
    /// It counts until the server stops, but it couldn't be saved. The next change tries that again.
    NotSaved(io::Error),
}

pub struct Shared {
    held: Mutex<Held>,
    next: Box<dyn Fn(Next) + Send + Sync>,
}

struct Held {
    shop: Shop,
    folder: Folder,
    unsaved: BTreeSet<File>,
}

impl Shared {
    /// Reads the data folder. `next` gets what's to be done after a change, and must not take long itself.
    pub fn open(folder: &Path, next: impl Fn(Next) + Send + Sync + 'static) -> io::Result<Self> {
        fs::create_dir_all(folder)?;
        let mut held = Held { shop: Shop::default(), folder: Folder::new(folder), unsaved: BTreeSet::new() };
        for file in File::ALL {
            held.load(file)?;
        }
        // Before there was a setup, there was no file with printers, though printshop was in use
        let library = held.shop.library.write();
        let has = |what: &str| is_something(library.get(what));
        let was_in_use =
            !held.folder.exists(File::Printers) && (held.folder.exists(File::Care) || has("spools") || has("parts"));
        let shared = Self { held: Mutex::new(held), next: Box::new(next) };
        match shared.change(Event::Started { was_in_use }) {
            Err(NotChanged::NotSaved(error)) => Err(error),
            _ => Ok(shared),
        }
    }

    /// Looks at what's shared. Take out what's needed, and do anything slow with it afterwards.
    pub fn read<T>(&self, look: impl FnOnce(&Shop) -> T) -> T {
        look(&self.lock().shop)
    }

    /// Whether a file is damaged, and is the owner's to put right.
    pub fn needs_repair(&self, file: File) -> bool {
        self.lock().folder.is_damaged(file)
    }

    /// Lets something happen, with all that follows from it. Returns what to tell whoever caused it.
    pub fn change(&self, event: Event) -> Result<Option<Value>, NotChanged> {
        let mut held = self.lock();
        let effects = with_moment(|moment| held.shop.apply(event, moment)).map_err(NotChanged::Refused)?;
        held.unsaved.extend(effects.save);
        let saved = held.save();
        drop(held);
        effects.next.into_iter().for_each(&self.next);
        saved.map_err(NotChanged::NotSaved)?;
        Ok(effects.reply)
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        // If a rule stopped halfway, the page still has to stay up
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.follow_files();
        held
    }
}

impl Held {
    fn load(&mut self, file: File) -> io::Result<()> {
        let contents = self.folder.read(file)?;
        let mut wrong = Vec::new();
        self.shop.put(file, contents, &mut wrong);
        self.folder.found_odd(file, &wrong);
        Ok(())
    }

    /// Takes over what was changed by hand, or by passkey.sh, in the files where that counts at once.
    fn follow_files(&mut self) {
        for file in File::ALL {
            // One that's gone may be why it couldn't be saved. One that's there was written after that, so it counts
            let is_ours = self.unsaved.contains(&file) && !self.folder.exists(file);
            let is_new = file.is_followed() && self.folder.has_changed(file) && !is_ours;
            if is_new {
                self.unsaved.remove(&file);
            }
            if is_new && let Err(error) = self.load(file) {
                log(format!("{} couldn't be read: {error}", file.name()));
            }
        }
    }

    /// Saves all that has to be. One that fails doesn't hold up the others.
    fn save(&mut self) -> io::Result<()> {
        let mut result = Ok(());
        for file in std::mem::take(&mut self.unsaved) {
            if let Err(error) = self.folder.save(file, &self.shop.contents(file)) {
                self.unsaved.insert(file);
                result = result.and(Err(error));
            }
        }
        result
    }
}
