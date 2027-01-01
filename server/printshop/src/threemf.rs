//! Opens 3MF files. Nothing in them is trusted: what's bigger than it should be is left out, and so is whatever unpacks
//! to more than it says.

use aws_lc_rs::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use rules::projects::inside::{Contents, Inside};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use zip::ZipArchive;

const MB: u64 = 1 << 20;
const PICTURES: [&str; 3] = [
    "Metadata/plate_1.png",
    "Auxiliaries/.thumbnails/thumbnail_middle.png",
    "Auxiliaries/.thumbnails/thumbnail_3mf.png",
];
const MAIN_MODEL: &str = "3D/3dmodel.model";
const SETTINGS: &str = "Metadata/project_settings.config";
const OBJECTS: &str = "Metadata/model_settings.config";
const LAYERS: &str = "custom_gcode_per_layer";
/// How far into the main model its title is looked for.
const START: u64 = 20_000;
const LARGEST_FILE: u64 = 900 * MB;
const LARGEST_LAYERS: u64 = 5 * MB;
/// The same for all of them, since they're in memory at once. Bambu Studio only ever writes one.
const MOST_LAYERS: u64 = 20 * MB;
/// How much of the models is looked through for paint, all in all. A small file can unpack to very much.
const MOST_LOOKED_THROUGH: u64 = 4 << 30;
const PAINT: &[u8] = b"paint_color=";

/// What's in a 3MF that the page shows, and its picture. An error if it isn't a sound one.
pub fn read(path: &Path) -> Result<(Inside, Option<Vec<u8>>), String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    // It can hold anything, so nothing in it may stop the folder from being read
    catch_unwind(AssertUnwindSafe(|| {
        let mut archive = Archive::open(BufReader::new(file))?;
        let picture = archive.picture()?;
        Ok((Inside::read_from(&archive.contents()?)?, picture))
    }))
    .unwrap_or_else(|_| Err("it couldn't be understood".to_owned()))
}

struct Listed {
    at: usize,
    size: u64,
    /// A checksum of what's in it.
    sum: u32,
}

struct Archive<R> {
    archive: ZipArchive<R>,
    files: BTreeMap<String, Listed>,
}

impl<R: Read + Seek> Archive<R> {
    fn open(file: R) -> Result<Self, String> {
        let mut archive = ZipArchive::new(file).map_err(|error| error.to_string())?;
        let mut files = BTreeMap::new();
        for at in 0..archive.len() {
            let file = archive.by_index_raw(at).map_err(|error| error.to_string())?;
            let name = file.name().map_err(|error| error.to_string())?.into_owned();
            // Of two with the same name, the last counts
            files.insert(name, Listed { at, size: file.size(), sum: file.crc32() });
        }
        files.retain(|_, file| file.size < LARGEST_FILE);
        Ok(Self { archive, files })
    }

    /// Unpacks a file, from its start and no further than `most`.
    fn unpack<T>(
        &mut self,
        at: usize,
        most: u64,
        read: impl FnOnce(&mut dyn Read) -> io::Result<T>,
    ) -> Result<T, String> {
        let file = self.archive.by_index(at).map_err(|error| error.to_string())?;
        read(&mut file.take(most)).map_err(|error| error.to_string())
    }

    /// A file's contents, or None if it isn't there or is too big.
    fn contents_of(&mut self, name: &str, smallest: u64, largest: u64) -> Result<Option<Vec<u8>>, String> {
        let Some(file) = self.files.get(name).filter(|file| (smallest..largest).contains(&file.size)) else {
            return Ok(None);
        };
        let (at, size) = (file.at, file.size);
        let mut contents = Vec::new();
        let length = self.unpack(at, size + 1, |file| file.read_to_end(&mut contents))?;
        if length as u64 == size { Ok(Some(contents)) } else { Err(format!("{name} isn't as long as it says")) }
    }

    fn picture(&mut self) -> Result<Option<Vec<u8>>, String> {
        for name in PICTURES {
            if let Some(picture) = self.contents_of(name, 501, 8 * MB)? {
                return Ok(Some(picture));
            }
        }
        Ok(None)
    }

    fn contents(&mut self) -> Result<Contents, String> {
        let settings = self.contents_of(SETTINGS, 0, 20 * MB)?;
        let objects = self.contents_of(OBJECTS, 0, 40 * MB)?;
        let mut start = Vec::new();
        if let Some(at) = self.files.get(MAIN_MODEL).map(|file| file.at) {
            self.unpack(at, START, |file| file.read_to_end(&mut start))?;
        }
        let named: Vec<String> = self.files.keys().filter(|name| name.contains(LAYERS)).cloned().collect();
        let (mut layers, mut left) = (Vec::new(), MOST_LAYERS);
        for name in named {
            if let Some(contents) = self.contents_of(&name, 0, LARGEST_LAYERS.min(left))? {
                left -= contents.len() as u64;
                layers.push(contents);
            }
        }
        Ok(Contents { settings, objects, start, layers, is_painted: self.is_painted()?, shapes: self.shapes() })
    }

    fn models(&self) -> impl Iterator<Item = (&String, &Listed)> {
        self.files.iter().filter(|(name, file)| name.ends_with(".model") && file.size > 0)
    }

    /// The same for two files with the same shapes, whatever their settings. Written as it always was, since these are
    /// kept.
    fn shapes(&self) -> String {
        let list = |files: Vec<(&String, &Listed)>| -> Vec<String> {
            files.iter().map(|(_, file)| format!("({}, {})", file.sum, file.size)).collect()
        };
        let mut shapes = list(self.models().filter(|(name, _)| name.starts_with("3D/Objects/")).collect());
        if shapes.is_empty() {
            shapes = list(self.models().collect());
        }
        let digest = digest(&SHA1_FOR_LEGACY_USE_ONLY, format!("[{}]", shapes.join(", ")).as_bytes());
        digest.as_ref().iter().take(6).map(|byte| format!("{byte:02x}")).collect()
    }

    /// Color painting is stored on the triangles, so this has to look through the models.
    fn is_painted(&mut self) -> Result<bool, String> {
        let models: Vec<usize> = self.models().map(|(_, file)| file.at).collect();
        let mut left = MOST_LOOKED_THROUGH;
        for at in models {
            let (found, length) = self.unpack(at, left.min(LARGEST_FILE), |file| find(PAINT, file))?;
            left -= length;
            if found || left == 0 {
                return Ok(found);
            }
        }
        Ok(false)
    }
}

/// Whether something is in a file, and how much of it was read to find out.
fn find(what: &[u8], file: &mut dyn Read) -> io::Result<(bool, u64)> {
    let mut part = vec![0; 256 * 1024];
    // What's kept from before, since it can be on the edge
    let (mut kept, mut length) = (0, 0);
    loop {
        let new = file.read(&mut part[kept..])?;
        if new == 0 {
            return Ok((false, length));
        }
        length += new as u64;
        let end = kept + new;
        if holds(&part[..end], what) {
            return Ok((true, length));
        }
        kept = end.min(what.len() - 1);
        part.copy_within(end - kept..end, 0);
    }
}

fn holds(text: &[u8], what: &[u8]) -> bool {
    let mut from = 0;
    while let Some(at) = text[from..].iter().position(|byte| *byte == what[0]) {
        if text[from + at..].starts_with(what) {
            return true;
        }
        from += at + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn something_on_the_edge_of_two_parts_is_found() {
        struct Slowly<'a>(&'a [u8], usize);
        impl Read for Slowly<'_> {
            fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
                let length = self.1.min(to.len());
                self.0.read(&mut to[..length])
            }
        }
        for step in 1..20 {
            assert!(find(PAINT, &mut Slowly(b"<t p=1 paint_color=\"4\"/>", step)).unwrap().0, "{step}");
            assert!(!find(PAINT, &mut Slowly(b"<t p=1 paint_paint_colour=\"4\"/>", step)).unwrap().0, "{step}");
        }
    }
}
