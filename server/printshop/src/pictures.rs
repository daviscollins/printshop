//! Small copies of the pictures in projects, and stills from the videos, in data/photos. The owner's browser makes them.
//! They're safe to delete.

use crate::clock::now;
use crate::folder::changed;
use crate::saves::Temporary;
use crate::web::Refuse;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

const LARGEST: usize = 90_000;
const DAY: f64 = 86400.0;

pub struct SmallPictures {
    folder: PathBuf,
}

impl SmallPictures {
    pub fn new(data: &Path) -> Self {
        Self { folder: data.join("photos") }
    }

    pub fn file(&self, key: &str) -> PathBuf {
        self.folder.join(format!("{key}.jpg"))
    }

    pub fn save(&self, key: &str, jpeg: &[u8]) -> Result<(), Refuse> {
        if !jpeg.starts_with(b"\xff\xd8\xff") || jpeg.len() > LARGEST {
            return Err(Refuse::new(400, "That picture couldn't be read"));
        }
        fs::create_dir_all(&self.folder)?;
        let mut file = Temporary::begin(&self.folder)?;
        file.file.write_all(jpeg)?;
        Ok(file.become_file(&self.file(key))?)
    }

    /// The names of those that there are.
    pub fn keys(&self) -> io::Result<BTreeSet<String>> {
        let entries = match fs::read_dir(&self.folder) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(BTreeSet::new()),
            entries => entries?,
        };
        let names = entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
        Ok(names.filter_map(|name| name.strip_suffix(".jpg").map(str::to_owned)).collect())
    }

    /// Drops copies of pictures that are gone, but not on the same day: iCloud can be slow to show a file.
    pub fn prune(&self, kept: &BTreeSet<String>) -> io::Result<()> {
        for key in self.keys()?.difference(kept) {
            let file = self.file(key);
            if now().0 - changed(&fs::metadata(&file)?) > DAY {
                fs::remove_file(file)?;
            }
        }
        Ok(())
    }
}
