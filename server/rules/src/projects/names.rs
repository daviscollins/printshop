//! Works out from file names which files belong to the same piece of a project, and what to call them.

use crate::pattern::Look;
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

crate::patterns! {
    MODEL_ENDINGS = r"(?i)(\.(3mf|stl|step|stp|obj|f3d|scad|gcode))+(?=\s|$)";
    /// What can differ between two names of the same piece: version numbers, measurements, printers and materials.
    MARK = r"(?ix)^(
        v\d+(\.\d+)* | \d+(\.\d+)?(mm|deg) |
        p1s | p1p | p2s | p3c | x1c? | x1e | x2d | h2[a-z] | h3c | a1 | a1m | a1mini |
        pla | petg | abs | asa | tpu | basic | matte | silk\+? | cf | hf | translucent | galaxy
    )$";
    /// Words for a revision or a setup. They only count after the whole name of another file.
    REVISION = r"(?i)^(final|fixed|copy|new|old|redesign|regular|original|edit(ed)?|test|slow|fast|quality|supports?|no|with)$";
    /// What printshop adds to the name of a file it brings back.
    BROUGHT_BACK = r" \(from [A-Z][a-z]{2} \d+ \d+\.\d\d [AP]M\)(?=\.)";
    NO_WORD = r"[^\p{L}\p{N}]+";
    GAP = r"[\s_-]+";
    /// As in ToothpasteRoller.
    HUMP = r"(?<=[a-z])(?=[A-Z][a-z])";
}

/// macOS can store é as e and an accent. This is the form everything is compared in.
pub fn nfc(text: &str) -> String {
    text.nfc().collect()
}

/// Lowercase words with single spaces, for comparing names.
pub fn simplify(text: &str) -> String {
    NO_WORD.replace_in(&nfc(text).to_lowercase(), " ").trim().to_owned()
}

/// What's after the last slash.
pub fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

/// The folder a path is in, or "".
pub fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// A name without its ending, and the ending with its point, or "" if it has none.
pub fn split_ending(path: &str) -> (&str, &str) {
    let name = base(path);
    let points = name.len() - name.trim_start_matches('.').len();
    match name[points..].rfind('.') {
        Some(at) => path.split_at(path.len() - name.len() + points + at),
        None => (path, ""),
    }
}

/// A name's ending in small letters, such as ".3mf".
pub fn ending(name: &str) -> String {
    split_ending(name).1.to_lowercase()
}

pub fn words(name: &str) -> Vec<String> {
    let mut stem = MODEL_ENDINGS.replace_in(&nfc(name), "");
    if !GAP.is_in(&stem) {
        stem = HUMP.replace_in(&stem, " ");
    }
    let stem = stem.replace(['(', ')', ',', '[', ']'], " ");
    GAP.pieces(&stem).into_iter().filter(|word| !word.is_empty()).map(str::to_owned).collect()
}

fn name_words(path: &str) -> Vec<String> {
    words(&BROUGHT_BACK.replace_in(base(path), ""))
}

fn is_mark(word: &str) -> bool {
    MARK.is_in(word)
}

fn is_extra(word: &str) -> bool {
    is_mark(word) || REVISION.is_in(word)
}

/// The words before the ones at the end that only say which one it is. The first word always stays.
fn without_end(words: &[String], is_extra: fn(&str) -> bool) -> &[String] {
    let extra = words.iter().skip(1).rev().take_while(|word| is_extra(word)).count();
    &words[..words.len() - extra]
}

/// The folder a file is in, and the words of its name in small letters.
type Key = (String, Vec<String>);

/// Do two files clearly belong together?
fn are_same_piece(a: &Key, b: &Key) -> bool {
    if a.0 != b.0 {
        return false;
    }
    let (short, long) = if a.1.len() <= b.1.len() { (&a.1, &b.1) } else { (&b.1, &a.1) };
    without_end(short, is_mark) == without_end(long, is_mark)
        || long.starts_with(short) && long[short.len()..].iter().all(|word| is_extra(word))
}

/// The words that all these names start with, as the first one writes them.
fn shared_words(paths: &[&str]) -> Vec<String> {
    let Some((first, others)) = paths.split_first() else { return Vec::new() };
    let mut shared = name_words(first);
    for other in others {
        let other = name_words(other);
        let same = shared.iter().zip(&other).take_while(|(a, b)| a.to_lowercase() == b.to_lowercase()).count();
        shared.truncate(same);
    }
    shared
}

/// Pieces by their names in small letters, each with its name as it's written and its files.
#[derive(Default)]
struct Pieces<'a>(Vec<(String, String, Vec<&'a str>)>);

impl<'a> Pieces<'a> {
    fn add(&mut self, name: String, files: impl IntoIterator<Item = &'a str>) {
        let key = name.to_lowercase();
        match self.0.iter_mut().find(|(other, ..)| *other == key) {
            Some((.., there)) => there.extend(files),
            None => self.0.push((key, name, files.into_iter().collect())),
        }
    }
}

/// The name of the piece that each model file of a project is in. `recorded` has those that were put in one by hand.
///
/// The others are only put together when their names clearly match: a piece too many is easily joined, but a wrong one
/// hides what's there.
pub fn group(paths: &[&str], recorded: &BTreeMap<&str, &str>) -> BTreeMap<String, String> {
    let paths: BTreeSet<&str> = paths.iter().copied().collect();
    let key = |path: &str| {
        let words: Vec<String> = name_words(path).iter().map(|word| word.to_lowercase()).collect();
        let joined = words.join(" ").replace("a1 mini", "a1mini");
        (nfc(folder(path)), joined.split(' ').map(str::to_owned).collect())
    };
    let keys: BTreeMap<&str, Key> = paths.iter().map(|path| (*path, key(path))).collect();
    let is_match =
        |some: &[&str], others: &[&str]| some.iter().any(|a| others.iter().any(|b| are_same_piece(&keys[a], &keys[b])));

    let mut pieces = Pieces::default();
    for path in &paths {
        if let Some(piece) = recorded.get(path) {
            pieces.add((*piece).to_owned(), [*path]);
        }
    }
    let by_hand: Vec<Vec<&str>> = pieces.0.iter().map(|(.., files)| files.clone()).collect();

    let mut groups: Vec<Vec<&str>> = Vec::new();
    for path in paths.iter().filter(|path| !recorded.contains_key(*path)) {
        let (linked, mut others): (Vec<_>, Vec<_>) = groups.into_iter().partition(|group| is_match(&[path], group));
        others.push(linked.into_iter().flatten().chain([*path]).collect());
        groups = others;
    }
    let mut unnamed = Vec::new();
    for files in groups {
        let near: Vec<usize> = (0..by_hand.len()).filter(|at| is_match(&files, &by_hand[*at])).collect();
        match near[..] {
            [only] => pieces.0[only].2.extend(files),
            _ => unnamed.push(files),
        }
    }

    // Named after the words they share, with as much of the rest as it takes to tell them apart
    let full: Vec<String> = unnamed.iter().map(|files| shared_words(files).join(" ")).collect();
    let short: Vec<String> = unnamed
        .iter()
        .zip(&full)
        .map(|(files, name)| match files.len() {
            1 => name.clone(),
            _ => without_end(&shared_words(files), is_extra).join(" "),
        })
        .collect();
    let names: Vec<&String> =
        short.iter().zip(&full).map(|(short_, full)| if is_once(short_, &short) { short_ } else { full }).collect();
    for (files, name) in unnamed.into_iter().zip(&names) {
        let folder = folder(files[0]);
        let is_clear = folder.is_empty() || is_once(name, &names);
        pieces.add(if is_clear { (*name).clone() } else { format!("{folder} {name}") }, files);
    }
    let named =
        pieces.0.into_iter().flat_map(|(_, name, files)| files.into_iter().map(move |f| (f.to_owned(), name.clone())));
    named.collect()
}

fn is_once(name: &str, names: &[impl AsRef<str>]) -> bool {
    let name = name.to_lowercase();
    names.iter().filter(|other| other.as_ref().to_lowercase() == name).count() == 1
}

/// What to call each file inside its piece, in the same order: what's left of its name, or all of it if nothing is.
pub fn file_labels(paths: &[&str], piece: &str) -> Vec<String> {
    let all_words = |path: &str| words(base(path));
    if let [only] = paths {
        return vec![all_words(only).join(" ")];
    }
    let small = |words: &[String]| words.iter().map(|word| word.to_lowercase()).collect::<Vec<_>>();
    let of_piece = piece.to_lowercase().split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    let starts = [of_piece, small(&shared_words(paths))];
    let label = |path: &&str| {
        let name = all_words(path);
        let start = starts.iter().find(|start| !start.is_empty() && small(&name).starts_with(start));
        let rest = &name[start.map_or(0, Vec::len)..];
        if rest.is_empty() { name.join(" ") } else { rest.join(" ") }
    };
    let mut labels: Vec<String> = paths.iter().map(label).collect();
    let its_ending = |path: &str| split_ending(path).1.trim_start_matches('.').to_uppercase();
    for add in [&its_ending as &dyn Fn(&str) -> String, &|path| folder(path).to_owned()] {
        let tell_apart = |(path, label): (&&str, &String)| {
            if is_once(label, &labels) { label.clone() } else { format!("{label} {}", add(path)).trim().to_owned() }
        };
        labels = paths.iter().zip(&labels).map(tell_apart).collect();
    }
    labels
}
