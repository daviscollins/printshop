//! Copies of every save of every model, in data/saves, so saving over a file never loses the old one. Each is named
//! after its contents. Beside them, in data/thumbs, are the pictures of the models.

use crate::clock::{log, new_id};
use crate::folder::{changed, name_of};
use crate::secrets::hex;
use crate::threemf;
use aws_lc_rs::digest::{Context, SHA256};
use rules::projects::InFolder;
use rules::projects::inside::Inside;
use rules::record::{By, Mark};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

const LONGEST_NAME: usize = 32;

pub struct Store {
    saves: PathBuf,
    thumbs: PathBuf,
}

impl Store {
    pub fn new(data: &Path) -> Self {
        Self { saves: data.join("saves"), thumbs: data.join("thumbs") }
    }

    pub fn copy_of(&self, sha: &str) -> PathBuf {
        self.saves.join(sha)
    }

    pub fn picture_of(&self, sha: &str) -> PathBuf {
        self.thumbs.join(format!("{sha}.png"))
    }

    /// Copies a file, and notes in `models` what's in it. Returns the copy's name, or None if the file changed
    /// meanwhile. The next round gets it then.
    pub fn copy(&self, from: &Path, file: &InFolder, models: &mut By<Inside>) -> io::Result<Option<String>> {
        fs::create_dir_all(&self.saves)?;
        let mut source = File::open(from)?;
        let mut copy = Temporary::begin(&self.saves)?;
        let mut contents = Context::new(&SHA256);
        let mut part = vec![0; 256 * 1024];
        loop {
            let length = source.read(&mut part)?;
            if length == 0 {
                break;
            }
            contents.update(&part[..length]);
            copy.file.write_all(&part[..length])?;
        }
        let about = fs::metadata(from)?;
        if (changed(&about), about.len()) != (file.mtime, file.size) {
            return Ok(None);
        }
        copy.file.sync_all()?;
        let sha: String = hex(contents.finish().as_ref()).chars().take(LONGEST_NAME).collect();
        copy.become_file(&self.copy_of(&sha))?;
        if models.get(&sha).is_none() {
            let inside = if file.ext == "3mf" { self.look_inside(&sha, &name_of(from))? } else { Inside::nothing() };
            models.set(&sha, inside);
        }
        Ok(Some(sha))
    }

    fn look_inside(&self, sha: &str, name: &str) -> io::Result<Inside> {
        match threemf::read(&self.copy_of(sha)) {
            Ok((mut inside, picture)) => {
                if let Some(picture) = picture {
                    self.save_picture(sha, &picture)?;
                    inside.thumb = Mark(true);
                }
                Ok(inside)
            }
            Err(problem) => {
                log(format!("3mf: {name} couldn't be read: {problem}"));
                Ok(Inside::unreadable())
            }
        }
    }

    pub fn save_picture(&self, sha: &str, picture: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.thumbs)?;
        let mut file = Temporary::begin(&self.thumbs)?;
        file.file.write_all(picture)?;
        file.become_file(&self.picture_of(sha))
    }

    /// How big each copy is.
    pub fn sizes(&self) -> io::Result<BTreeMap<String, u64>> {
        let mut sizes = BTreeMap::new();
        for entry in fs::read_dir(&self.saves)? {
            let entry = entry?;
            sizes.insert(entry.file_name().to_string_lossy().into_owned(), entry.metadata()?.len());
        }
        Ok(sizes)
    }

    pub fn remove(&self, sha: &str) -> io::Result<()> {
        for path in [self.copy_of(sha), self.picture_of(sha)] {
            match fs::remove_file(path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }
}

/// A file that only gets its name once it's complete. If that never happens, nothing is left of it.
pub struct Temporary {
    path: PathBuf,
    pub file: File,
}

impl Temporary {
    pub fn begin(folder: &Path) -> io::Result<Self> {
        let path = folder.join(format!(".{}.tmp", new_id(8)));
        let file = OpenOptions::new().write(true).create_new(true).open(&path)?;
        Ok(Self { path, file })
    }

    pub fn become_file(self, path: &Path) -> io::Result<()> {
        fs::rename(&self.path, path)
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
