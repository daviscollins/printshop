//! The data folder. A file is replaced in one step, and one that can't be read is never written over.

use crate::clock::{log, new_id, stamp, with_moment};
use rules::json::to_file;
use rules::shop::{Damaged, File};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// How many days of the library are kept.
const BACKUPS: usize = 30;

/// Which version of a file it is, going by when it was written, its size and its place on the disk.
type Version = Option<(i64, i64, u64, u64)>;

/// What's known about one file since it was last read or written.
#[derive(Default)]
struct Known {
    version: Version,
    /// It couldn't be read. It still has to be set aside, or left alone.
    is_damaged: bool,
    /// Some of its fields make no sense. It's copied before it's written the first time.
    is_odd: bool,
}

pub struct Folder {
    path: PathBuf,
    known: BTreeMap<File, Known>,
}

impl Folder {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), known: BTreeMap::new() }
    }

    pub fn path(&self, file: File) -> PathBuf {
        self.path.join(file.name())
    }

    /// What's in a file, or None if there's nothing that can be used. An error means the server can't go on.
    pub fn read(&mut self, file: File) -> io::Result<Option<Value>> {
        let path = self.path(file);
        // First, so that a change while reading is seen next time
        let version = version(&path);
        let known = self.known.entry(file).or_default();
        *known = Known { version, ..Known::default() };
        let written = match fs::read(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            written => written?,
        };
        match serde_json::from_slice(&written) {
            Ok(Value::Null) => return Ok(None),
            Ok(value @ Value::Array(_)) if file.is_list() => return Ok(Some(value)),
            Ok(value @ Value::Object(_)) if !file.is_list() => return Ok(Some(value)),
            _ => {}
        }
        match file.damaged() {
            Damaged::Stop => {
                let advice = "Repair it, or put back a copy from the backups folder.";
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{} can't be read. {advice}", path.display()),
                ));
            }
            Damaged::SetAside => set_aside(&path)?,
            Damaged::Leave => {
                known.is_damaged = true;
                log(format!("{} couldn't be read, and has to be repaired first", file.name()));
            }
            Damaged::SetAsideLater => {
                known.is_damaged = true;
                log(format!("{} couldn't be read, so printshop goes on as if there were none", file.name()));
            }
        }
        Ok(None)
    }

    /// Notes what makes no sense in a file that was read, so that it's copied before it's written.
    pub fn found_odd(&mut self, file: File, wrong: &[String]) {
        for problem in wrong {
            log(format!("{}: {problem}", file.name()));
        }
        self.known.entry(file).or_default().is_odd = !wrong.is_empty();
    }

    /// Whether somebody else wrote it, or removed it, since it was last read or written here.
    pub fn has_changed(&self, file: File) -> bool {
        self.known.get(&file).is_some_and(|known| known.version != version(&self.path(file)))
    }

    pub fn is_damaged(&self, file: File) -> bool {
        self.known.get(&file).is_some_and(|known| known.is_damaged)
    }

    pub fn exists(&self, file: File) -> bool {
        self.path(file).exists()
    }

    /// Replaces a file, or removes it if there's `null` to save.
    pub fn save(&mut self, file: File, value: &Value) -> io::Result<()> {
        let path = self.path(file);
        let known = self.known.entry(file).or_default();
        if known.is_damaged {
            if file.damaged() == Damaged::Leave {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{} has to be repaired first", file.name()),
                ));
            }
            set_aside(&path)?;
            known.is_damaged = false;
        }
        if known.is_odd {
            copy_odd(&path)?;
            known.is_odd = false;
        }
        if file == File::Library && path.exists() {
            back_up(&path)?;
        }
        if value.is_null() {
            match fs::remove_file(&path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        } else {
            write(&path, value, file.is_private())?;
        }
        known.version = version(&path);
        Ok(())
    }
}

fn version(path: &Path) -> Version {
    let about = fs::metadata(path).ok()?;
    Some((about.mtime(), about.mtime_nsec(), about.len(), about.ino()))
}

/// Gives a damaged file another name, so what was in it can still be put right by hand.
fn set_aside(path: &Path) -> io::Result<()> {
    let name = |part: Option<&std::ffi::OsStr>| part.unwrap_or_default().to_string_lossy().into_owned();
    let aside = format!("{}.unreadable-{}.json", name(path.file_stem()), stamp());
    fs::rename(path, path.with_file_name(&aside))?;
    log(format!("{} couldn't be read, so it's now {aside} and a new one was started", name(path.file_name())));
    Ok(())
}

/// Keeps a file as it was beside the daily backups, which only go by names that start with "library-".
fn copy_odd(path: &Path) -> io::Result<()> {
    let backups = path.with_file_name("backups");
    fs::create_dir_all(&backups)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    fs::copy(path, backups.join(format!("odd-{name}-{}.json", stamp())))?;
    Ok(())
}

/// Keeps the library as it was before the first change of a day.
fn back_up(library: &Path) -> io::Result<()> {
    let backups = library.with_file_name("backups");
    fs::create_dir_all(&backups)?;
    let backup = backups.join(format!("library-{}.json", with_moment(|moment| moment.today())));
    if backup.exists() {
        return Ok(());
    }
    replace(&backup, &fs::read(library)?, false)?;
    let is_daily = |name: &str| name.starts_with("library-") && name.ends_with(".json");
    let names = fs::read_dir(&backups)?.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let mut daily: Vec<String> = names.filter(|name| is_daily(name)).collect();
    daily.sort();
    for old in daily.iter().rev().skip(BACKUPS) {
        fs::remove_file(backups.join(old))?;
    }
    Ok(())
}

/// Replaces a file in one step, so a crash or power cut never leaves half of one.
pub fn write(path: &Path, value: &Value, is_private: bool) -> io::Result<()> {
    replace(path, &to_file(value), is_private)
}

fn replace(path: &Path, contents: &[u8], is_private: bool) -> io::Result<()> {
    let mut save = Save::begin(path, is_private)?;
    save.fill(contents)?;
    save.settle()?;
    save.replace()
}

/// The steps of saving a file. Up to the last, the file has what it had before.
pub struct Save {
    path: PathBuf,
    temporary: PathBuf,
    file: fs::File,
}

impl Save {
    pub fn begin(path: &Path, is_private: bool) -> io::Result<Self> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let temporary = path.with_file_name(format!(".{name}.{}.tmp", new_id(6)));
        let mode = if is_private { 0o600 } else { 0o644 };
        let file = OpenOptions::new().write(true).create_new(true).mode(mode).open(&temporary)?;
        Ok(Self { path: path.to_owned(), temporary, file })
    }

    pub fn fill(&mut self, contents: &[u8]) -> io::Result<()> {
        self.file.write_all(contents)
    }

    /// Waits until it's on the disk, and not only on its way there.
    pub fn settle(&mut self) -> io::Result<()> {
        self.file.sync_all()
    }

    pub fn replace(self) -> io::Result<()> {
        fs::rename(&self.temporary, &self.path)?;
        // The new name has to reach the disk too. Not every kind of disk can do that, and then it has what it had.
        if let Some(folder) = self.path.parent() {
            let _ = fs::File::open(folder).and_then(|folder| folder.sync_all());
        }
        Ok(())
    }
}

impl Drop for Save {
    /// Leaves nothing behind when a step failed. After the last one there's nothing under this name.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}
