//! Keeps a connection open to each printer, and passes on what it says. Each has a thread of its own.

use crate::clock::{log, now};
use crate::connection::{Connection, Problem, report_in};
use crate::mqtt::Heard;
use crate::shared::{NotChanged, Shared};
use rules::ids::PrinterId;
use rules::printers::Saved;
use rules::shop::{self, Event, Next};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const LOOK_AGAIN: Duration = Duration::from_secs(3); // for a printer that was added
const QUIET_READS: u32 = 20; // so many in a row without a word, and the printer is gone
const PING_EVERY: Duration = Duration::from_secs(25);
const FULL_STATUS_EVERY: f64 = 600.0; // seconds
// How long to wait before trying again
const AFTER_REFUSAL: Duration = Duration::from_secs(300);
const AFTER_A_PROBLEM: Duration = Duration::from_secs(15);
const AFTER_CONFUSION: Duration = Duration::from_secs(60);

/// Wakes a printer's thread while it waits.
#[derive(Default)]
struct Signal {
    state: Mutex<Wanted>,
    changed: Condvar,
}

#[derive(Default)]
struct Wanted {
    /// Setup saved something, so connect again now.
    is_woken: bool,
    /// The printer was removed.
    is_stopped: bool,
}

impl Signal {
    fn send(&self, change: impl FnOnce(&mut Wanted)) {
        change(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner));
        self.changed.notify_all();
    }

    fn is_stopped(&self) -> bool {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).is_stopped
    }

    fn is_quiet(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        !state.is_woken && !state.is_stopped
    }

    /// Waits so long, or until there's something to do.
    fn wait(&self, most: Duration) {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        drop(self.changed.wait_timeout_while(state, most, |state| !state.is_woken && !state.is_stopped));
    }
}

/// Follows every printer that's set up, also ones that are added later. `next` says what changed about them.
pub fn start(shared: Arc<Shared>, port: u16, next: Receiver<Next>) {
    thread::spawn(move || {
        let mut followed: BTreeMap<PrinterId, Arc<Signal>> = BTreeMap::new();
        loop {
            let listed: BTreeSet<PrinterId> =
                shared.read(|shop| shop.printers.all().into_iter().map(|saved| saved.id).collect());
            followed.retain(|printer, signal| {
                let is_listed = listed.contains(printer);
                if !is_listed {
                    signal.send(|wanted| wanted.is_stopped = true);
                }
                is_listed
            });
            for printer in listed {
                followed.entry(printer.clone()).or_insert_with(|| {
                    let signal = Arc::new(Signal::default());
                    let follower = Follower { printer, shared: shared.clone(), port, signal: signal.clone() };
                    thread::spawn(move || follower.run());
                    signal
                });
            }
            match next.recv_timeout(LOOK_AGAIN) {
                Ok(Next::Follow(printer)) => {
                    if let Some(signal) = followed.get(&printer) {
                        signal.send(|wanted| wanted.is_woken = true);
                    }
                }
                // T078 asks Bambu. The folder is read by projects.rs
                Ok(Next::StopFollowing(_) | Next::AskBambu | Next::ReadFolder) | Err(_) => {}
            }
        }
    });
}

struct Follower {
    printer: PrinterId,
    shared: Arc<Shared>,
    port: u16,
    signal: Arc<Signal>,
}

impl Follower {
    fn run(&self) {
        while !self.signal.is_stopped() {
            let saved = self.saved();
            // None yet, or only the model was picked
            let Some(saved) = saved.filter(Saved::is_connected) else {
                self.tell(shop::Connection::Off);
                self.signal.wait(LOOK_AGAIN);
                self.signal.send(|wanted| wanted.is_woken = false);
                continue;
            };
            // If this one saved the fingerprint, `saved` is old by now, and a connection that dropped starts again at once
            let wait = self.follow(saved.clone());
            let end = Instant::now() + wait;
            while Instant::now() < end && self.is_current(&saved) {
                self.signal.wait(Duration::from_secs(1));
            }
            self.signal.send(|wanted| wanted.is_woken = false);
        }
    }

    fn saved(&self) -> Option<Saved> {
        self.shared.read(|shop| shop.printers.get(&self.printer))
    }

    /// Whether what's needed for the connection is still the same, and nobody wants it to start over.
    fn is_current(&self, saved: &Saved) -> bool {
        let about = |saved: &Saved| {
            [&saved.model, &saved.ams, &saved.ip, &saved.serial, &saved.code, &saved.pin].map(String::clone)
        };
        self.signal.is_quiet() && self.saved().is_some_and(|now| about(&now) == about(saved))
    }

    fn tell(&self, connection: shop::Connection) {
        self.change(Event::PrinterConnection { printer: self.printer.clone(), connection });
    }

    fn change(&self, event: Event) {
        match self.shared.change(event) {
            Ok(_) => {}
            Err(NotChanged::Refused(why)) => log(format!("printer: {why}")),
            Err(NotChanged::NotSaved(error)) => log(format!("printer: what it said couldn't be saved: {error}")),
        }
    }

    /// Listens until the connection ends. Returns how long to wait before trying again.
    fn follow(&self, saved: Saved) -> Duration {
        self.tell(shop::Connection::Starting);
        let failed = |problem, may_pass| self.tell(shop::Connection::Failed { problem, may_pass });
        // A change in the printer's firmware must not stop the page
        match catch_unwind(AssertUnwindSafe(|| self.listen(saved.clone()))) {
            Ok(Ok(())) => Duration::ZERO,
            Ok(Err(problem)) => {
                if let Problem::NotSecure(why) = &problem {
                    log(format!("printer: {why}"));
                }
                failed(problem.said(&saved.ip), problem.may_pass());
                if problem.may_pass() { AFTER_A_PROBLEM } else { AFTER_REFUSAL }
            }
            Err(_) => {
                failed("Couldn't understand the printer's report".to_owned(), false);
                AFTER_CONFUSION
            }
        }
    }

    fn listen(&self, mut saved: Saved) -> Result<(), Problem> {
        self.signal.send(|wanted| wanted.is_woken = false);
        let mut connection = Connection::open((&saved.ip, self.port), &saved.serial, &saved.code, &saved.pin)?;
        let (serial, pin) = (saved.serial.clone(), connection.fingerprint.clone());
        self.tell(shop::Connection::Made { serial, pin: pin.clone() });
        if saved.pin.is_empty() {
            saved.pin = pin;
        }
        let following = self.shared.read(|shop| {
            let following = shop.followed.get(&self.printer)?;
            Some((following.asked, f64::from(following.model().about().report_every)))
        });
        let Some((mut asked, every)) = following else { return Ok(()) };
        let (mut quiet, mut pinged, mut is_waiting) = (0, Instant::now(), true);
        while self.is_current(&saved) {
            // Everything on connecting and now and then, but never sooner than the model can take
            let since = now().since(asked);
            if (is_waiting && since >= every) || since > FULL_STATUS_EVERY {
                connection.ask_for_status()?;
                self.change(Event::PrinterAsked { printer: self.printer.clone() });
                (asked, is_waiting) = (now(), false);
            }
            let heard = connection.hear()?;
            quiet = if heard.is_none() { quiet + 1 } else { 0 };
            if quiet > QUIET_READS {
                return Err(Problem::Silent);
            }
            if pinged.elapsed() > PING_EVERY {
                connection.ping()?;
                pinged = Instant::now();
            }
            if let Some(Heard::Message(message)) = heard
                && let Some(report) = report_in(&message)
            {
                self.change(Event::PrinterReported { printer: self.printer.clone(), report });
            }
        }
        Ok(())
    }
}
