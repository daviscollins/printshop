//! How much filament was used, and on what. Worked out when asked, from the account's past prints, printshop's own log
//! and what was taken off by hand, so nothing is stored twice.

use crate::care::History;
use crate::care::account::Piece;
use crate::care::totals::SAME_PRINT;
use crate::catalog::find_color;
use crate::ids::PrinterId;
use crate::prints::{FINISHED, Print, Roll};
use crate::projects::Names;
use crate::record::By;
use crate::shop::Shop;
use crate::spools::Spool;
use crate::values::round_to;
use crate::view::projects::GuestFiles;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// What a print used beyond what's known of its spools only counts from here on, in grams.
const LEAST: f64 = 0.5;

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct Usage {
    /// When the first of it was.
    pub since: Option<f64>,
    pub lines: Vec<Line>,
    pub wins: Vec<Win>,
}

/// Some grams of one filament, used by one print or by hand.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Line {
    pub at: f64,
    /// Its key, or "" if it was by hand.
    pub print: String,
    pub name: String,
    /// The model it was, or "".
    pub file: String,
    /// The project that file is in, or "".
    #[serde(default)]
    pub project: String,
    pub failed: bool,
    pub spool: Option<String>,
    pub grams: f64,
    #[serde(flatten)]
    pub filament: Filament,
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct Filament {
    pub line: String,
    pub color: String,
    pub hex: Vec<String>,
}

/// A spool that was nearly gone and made it to the end of a print.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Win {
    pub at: Option<f64>,
    pub spool: String,
    pub print: String,
    pub name: String,
    pub file: String,
}

/// A print that ended.
#[derive(Clone, Debug)]
pub struct Joined<'a> {
    pub key: String,
    pub name: String,
    pub at: f64,
    pub failed: bool,
    pub grams: f64,
    /// What it needed of each filament, if the account says so.
    pub split: &'a [Piece],
    /// What the log knows of it.
    pub entry: Option<&'a Print>,
}

/// {printer: its serial number}, for telling apart prints that two of them started at about one time.
pub type Serials = BTreeMap<PrinterId, String>;

/// What the costs of filament are worked out from, if they're wanted.
#[derive(Clone, Copy, Debug, Default)]
pub struct Costs {
    /// For spools without a price of their own.
    pub per_kg: Option<f64>,
}

impl From<&Roll> for Filament {
    fn from(roll: &Roll) -> Self {
        Self { line: roll.line.clone(), color: roll.color.clone(), hex: roll.hex.clone() }
    }
}

impl From<&Spool> for Filament {
    fn from(spool: &Spool) -> Self {
        Self { line: spool.line.clone(), color: spool.color.clone(), hex: spool.hex.clone() }
    }
}

impl Shop {
    pub fn usage(&self) -> Usage {
        let serials = self.serials();
        let joined = join(&self.history, &self.prints.0, &serials);
        let files = joined.iter().map(|print| (print.key.clone(), print.entry, print.name.as_str(), print.at));
        let files = self.files_of(files);
        let per_kg = self.settings.view()["kg_price"].as_f64().filter(|_| self.settings.cost);
        let library = &self.library;
        let mut usage = build(joined, &self.prints.0, &library.used, &library.spools, &files, Costs { per_kg });
        let projects = Names::new(&self.projects.tree);
        for line in &mut usage.lines {
            line.project = projects.split(&line.file).0.to_owned();
        }
        if !self.settings.cost {
            usage.lines.iter_mut().for_each(|line| line.cost = None);
        }
        usage
    }

    /// None if the owner keeps it to themselves.
    pub fn guest_usage(&self) -> Option<GuestUsage> {
        if self.settings.hide_usage {
            return None;
        }
        let allowed = GuestFiles::new(self.view_projects(&[]).as_ref());
        Some(GuestUsage::new(self.usage(), |file| allowed.may_open(file)))
    }
}

pub fn build(
    prints: Vec<Joined>,
    log: &[Print],
    by_hand: &[Value],
    spools: &[Spool],
    files: &By<String>,
    costs: Costs,
) -> Usage {
    let file_of = |key: &str| files.get(key).cloned().unwrap_or_default();
    let known: BTreeMap<&str, &Spool> = spools.iter().map(|spool| (spool.id.as_str(), spool)).collect();
    let mut lines = Vec::new();
    for print in &prints {
        let file = file_of(&print.key);
        lines.extend(credit(print, &known).into_iter().map(|share| Line {
            at: print.at,
            print: print.key.clone(),
            name: print.name.clone(),
            file: file.clone(),
            project: String::new(),
            failed: print.failed,
            spool: share.spool,
            grams: share.grams,
            filament: share.filament,
            cost: None,
        }));
    }
    for entry in by_hand.iter().filter_map(Value::as_object) {
        lines.push(Line {
            at: entry.get("at").and_then(Value::as_f64).unwrap_or_default(),
            print: String::new(),
            name: String::new(),
            file: String::new(),
            project: String::new(),
            failed: false,
            spool: entry.get("spool").and_then(Value::as_str).map(str::to_owned),
            grams: entry.get("grams").and_then(Value::as_f64).unwrap_or_default(),
            filament: Filament::from(&Roll::read(entry.clone(), "", &mut Vec::new())),
            cost: None,
        });
    }
    for line in &mut lines {
        let spool = line.spool.as_ref().and_then(|spool| known.get(spool.as_str()));
        let own = spool.filter(|spool| spool.total != 0.0).and_then(|spool| Some(spool.price? / spool.total));
        let price = own.or(costs.per_kg.map(|price| price / 1000.0));
        line.cost = price.map(|price| round_to(line.grams * price, 4));
        line.grams = round_to(line.grams, 1);
    }
    lines.sort_by(|a, b| a.at.total_cmp(&b.at));
    let won = |print: &Print| {
        let (print, file) = (print.clone(), file_of(&print.id));
        print.wins.0.into_iter().map(move |spool| Win {
            at: print.ended.map(|ended| ended.0),
            spool: spool.to_string(),
            print: print.id.clone(),
            name: print.name.clone(),
            file: file.clone(),
        })
    };
    Usage { since: lines.first().map(|line| line.at), wins: log.iter().flat_map(won).collect(), lines }
}

/// Every print that ended, once: the account's, with what the log knows about it, and those only in the log.
pub fn join<'a>(history: &'a History, log: &'a [Print], serials: &Serials) -> Vec<Joined<'a>> {
    let mut by_start: Vec<&Print> = log.iter().filter(|print| print.is_known()).collect();
    let has_job = |print: &&&Print| !["", "0"].contains(&&*print.job);
    let by_job: BTreeMap<&str, &Print> = by_start.iter().filter(has_job).map(|print| (&*print.job, *print)).collect();
    by_start.sort_by(|a, b| a.started.0.total_cmp(&b.started.0));
    let from = |at: f64| by_start.partition_point(|print| print.started.0 < at);
    let mut tasks: Vec<_> = history.iter().collect();
    tasks.sort_by(|(_, a), (_, b)| a.start.0.total_cmp(&b.start.0));
    let known: BTreeSet<&str> = history.iter().map(|(number, _)| number).collect();
    let (mut joined, mut used) = (Vec::new(), BTreeSet::new());
    for (number, task) in tasks {
        let start = task.start.0;
        let away = |print: &Print| (print.started.0 - start).abs();
        let nearest = || {
            let near = if serials.len() > 1 {
                &by_start[from(start - SAME_PRINT)..from(start + SAME_PRINT)] // the nearest may be another printer's
            } else {
                let at = from(start);
                &by_start[at.saturating_sub(1)..(at + 1).min(by_start.len())]
            };
            let could_be = |print: &&&Print| {
                let logged = serials.get(&print.printer).filter(|serial| !serial.is_empty() && serials.len() > 1);
                away(print) < SAME_PRINT
                    && logged.is_none_or(|logged| task.serial.is_empty() || *logged == task.serial)
                    && !used.contains(&print.id)
                    && !known.contains(&*print.job)
            };
            near.iter().filter(could_be).min_by(|a, b| away(a).total_cmp(&away(b))).copied()
        };
        let entry = by_job.get(number).copied().or_else(nearest);
        used.extend(entry.map(|print| print.id.clone()));
        joined.push(Joined {
            key: entry.map_or_else(|| format!("t{number}"), |print| print.id.clone()),
            name: Some(&task.name)
                .filter(|name| !name.is_empty())
                .or(entry.map(|p| &p.name))
                .cloned()
                .unwrap_or_default(),
            at: start,
            failed: !task.ok,
            grams: task.grams,
            split: &task.split,
            entry,
        });
    }
    joined.extend(by_start.iter().filter(|print| !used.contains(&print.id)).map(|print| Joined {
        key: print.id.clone(),
        name: print.name.clone(),
        at: print.started.0,
        failed: print.result != FINISHED,
        grams: 0.0,
        split: &[],
        entry: Some(print),
    }));
    joined
}

/// Some of what a print used.
struct Share {
    spool: Option<String>,
    grams: f64,
    filament: Filament,
}

/// Divides what a print used over the spools it came from. What can't be told keeps an empty material.
fn credit(print: &Joined, known: &BTreeMap<&str, &Spool>) -> Vec<Share> {
    let mut measured: Vec<(&str, f64)> = Vec::new();
    let mut rolls: Vec<(&str, Filament)> = Vec::new();
    if let Some(entry) = print.entry {
        let used = entry.used.0.iter().flat_map(By::iter);
        measured.extend(used.filter(|(_, grams)| **grams > 0.0).map(|(spool, grams)| (spool, *grams)));
        let of = |spool: &str| {
            let logged = entry.rolls.get(spool).map(Filament::from);
            logged.or_else(|| known.get(spool).map(|spool| Filament::from(*spool))).unwrap_or_default()
        };
        for spool in entry.fed.iter().map(|spool| spool.as_str()).chain(measured.iter().map(|(spool, _)| *spool)) {
            if !rolls.iter().any(|(other, _)| *other == spool) {
                rolls.push((spool, of(spool)));
            }
        }
    }
    let share = |spool: &str, grams: f64| {
        let filament = rolls.iter().find(|(other, _)| *other == spool).map(|(_, filament)| filament.clone());
        Share { spool: Some(spool.to_owned()), grams, filament: filament.unwrap_or_default() }
    };
    if !print.split.is_empty() {
        let find = |piece: &Piece| match spool_of(piece, &rolls) {
            Some(spool) => share(spool, piece.grams),
            None => unknown(piece),
        };
        return print.split.iter().map(find).collect();
    }
    let mut found: f64 = measured.iter().map(|(_, grams)| grams).sum();
    let total = if print.grams != 0.0 { print.grams } else { found };
    if total == 0.0 {
        return Vec::new();
    }
    if found > total {
        // The printer's estimate moves in big steps, so it can only say how it's divided
        measured.iter_mut().for_each(|(_, grams)| *grams = *grams * total / found);
        found = total;
    }
    let mut shares: Vec<Share> = measured.iter().map(|(spool, grams)| share(spool, *grams)).collect();
    let rest = total - found;
    if rest > LEAST || shares.is_empty() {
        let is_measured = |spool: &str| measured.iter().any(|(other, _)| *other == spool);
        let left_out: Vec<&str> = rolls.iter().map(|(spool, _)| *spool).filter(|spool| !is_measured(spool)).collect();
        match (&left_out[..], &mut shares[..]) {
            ([only], _) => shares.push(share(only, rest)),
            ([], [only]) => only.grams += rest,
            _ => shares.push(Share { spool: None, grams: rest, filament: Filament::default() }),
        }
    }
    shares
}

/// The spool that one filament of a print, as the account lists it, must have come from.
fn spool_of<'a>(piece: &Piece, rolls: &[(&'a str, Filament)]) -> Option<&'a str> {
    let kind = piece.kind.to_uppercase();
    let is_same = |filament: &Filament| !filament.hex.is_empty() && filament.hex == piece.hex;
    let is_alike = |filament: &Filament| !kind.is_empty() && filament.line.to_uppercase().starts_with(&kind);
    let those = |is_it: &dyn Fn(&Filament) -> bool| -> Vec<&'a str> {
        rolls.iter().filter(|(_, filament)| is_it(filament)).map(|(spool, _)| *spool).collect()
    };
    let same = those(&is_same);
    let mut found = those(&|filament| is_same(filament) && is_alike(filament));
    if found.is_empty() {
        found = same;
    }
    if found.is_empty() && rolls.len() == 1 {
        found = those(&is_alike);
    }
    if let [only] = found[..] { Some(only) } else { None }
}

fn unknown(piece: &Piece) -> Share {
    let color = find_color(&piece.filament, "", &piece.kind, &piece.hex);
    let filament = Filament {
        line: color.map_or(&piece.kind, |color| &color.line).clone(),
        color: color.map(|color| color.name.clone()).unwrap_or_default(),
        hex: piece.hex.clone(),
    };
    Share { spool: None, grams: piece.grams, filament }
}

/// What a guest gets: no costs, and no names of prints and projects that they can't open.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GuestUsage {
    since: Option<f64>,
    lines: Vec<GuestLine>,
    wins: Vec<Win>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct GuestLine {
    at: f64,
    print: String,
    name: String,
    file: String,
    project: String,
    failed: bool,
    spool: Option<String>,
    grams: f64,
    #[serde(flatten)]
    filament: Filament,
}

impl GuestUsage {
    pub fn new(usage: Usage, may_open: impl Fn(&str) -> bool) -> Self {
        let mut seen: BTreeMap<String, bool> = BTreeMap::new();
        let mut shown = |name: String, file: String| {
            let is_shown = *seen.entry(file.clone()).or_insert_with(|| may_open(&file));
            if is_shown { (name, file) } else { (String::new(), String::new()) }
        };
        let lines = usage.lines.into_iter().map(|line| {
            let Line { at, print, name, file, project, failed, spool, grams, filament, cost: _ } = line;
            let (name, file) = shown(name, file);
            let project = if file.is_empty() { String::new() } else { project };
            GuestLine { at, print, name, file, project, failed, spool, grams, filament }
        });
        let lines = lines.collect();
        let wins = usage.wins.into_iter().map(|win| {
            let (name, file) = shown(win.name, win.file);
            Win { name, file, ..win }
        });
        Self { since: usage.since, lines, wins: wins.collect() }
    }
}
