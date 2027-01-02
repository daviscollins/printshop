//! A small web server, with a thread for each connection and one request in each.
//!
//! Caddy is always in front of it, but it reads what strangers send, so it takes little: three methods, one way to say
//! how long a body is, and limits on everything. A connection is closed after its answer, whatever else was sent, so
//! nothing left over can be taken for another request.

mod reply;
mod request;

pub use reply::{HTML, JSON, Reply, byte_range, percent_encode};
pub use request::{Method, Refuse, Request, percent_decode, said};

use crate::clock::log;
use std::io::Read;
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// How long a request may take to arrive, apart from a file that's uploaded.
    pub arriving: Duration,
    /// How long nothing may happen in between.
    pub silence: Duration,
    /// Bytes before the body, and how many headers they may be.
    pub head: usize,
    pub connections: usize,
    /// Whether only callers that `is_home` lets through are answered.
    pub home_only: bool,
}

pub const HEADERS: usize = 100;
pub const TOO_MANY: &str = "Too many visitors at once. Try again.";

impl Default for Limits {
    fn default() -> Self {
        let half_a_minute = Duration::from_secs(30);
        Self { arriving: half_a_minute, silence: half_a_minute, head: 64 * 1024, connections: 256, home_only: false }
    }
}

/// Answers a request, or says why not.
pub type Handler = dyn Fn(&mut Request) -> Result<Reply, Refuse> + Send + Sync;

/// This computer, or an address that only a home network gives out: the ones Caddy lets through in front of the
/// containers.
pub fn is_home(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(address) => address.is_loopback() || address.is_private(),
        IpAddr::V6(address) => address.is_loopback() || address.is_unique_local(),
    }
}

/// Answers whoever connects, for as long as the program runs.
pub fn serve(listener: &TcpListener, limits: Limits, handler: Arc<Handler>) -> ! {
    let open = Arc::new(AtomicUsize::new(0));
    loop {
        let stream = match listener.accept() {
            Ok((_, from)) if limits.home_only && !is_home(from.ip()) => continue, // closed without a word
            Ok((stream, _)) => stream,
            Err(error) => {
                log(format!("web: {error}"));
                thread::sleep(Duration::from_millis(100)); // or it would do this all day when there's no room left
                continue;
            }
        };
        let place = Place::take(&open);
        if place.number > limits.connections {
            let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
            let _ = Refuse::new(503, TOO_MANY).reply().send(&stream, false);
            continue;
        }
        let handler = Arc::clone(&handler);
        let started = thread::Builder::new().name("web".to_owned()).spawn(move || {
            let _place = place;
            answer(&stream, limits, &*handler);
        });
        if let Err(error) = started {
            log(format!("web: {error}"));
        }
    }
}

/// One of a number that there may be at once. It's given back however its thread ends.
pub struct Place {
    open: Arc<AtomicUsize>,
    pub number: usize,
}

impl Place {
    pub fn take(open: &Arc<AtomicUsize>) -> Self {
        Self { number: open.fetch_add(1, Ordering::Relaxed) + 1, open: Arc::clone(open) }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.open.fetch_sub(1, Ordering::Relaxed);
    }
}

fn answer(stream: &TcpStream, limits: Limits, handler: &Handler) {
    let _ = stream.set_write_timeout(Some(limits.silence));
    let _ = stream.set_nodelay(true);
    let (reply, is_head, is_done) = match Request::receive(stream, limits) {
        Err(None) => return, // nobody's there any more
        Err(Some(refusal)) => (refusal.reply(), false, false),
        Ok(mut request) => {
            // A mistake in one answer must not take the connection's place for good, or leave the visitor waiting
            let answered = catch_unwind(AssertUnwindSafe(|| handler(&mut request)));
            let reply = match answered {
                Ok(Ok(reply)) => reply,
                Ok(Err(refusal)) => refusal.reply(),
                Err(_) => {
                    log(format!("web: something went wrong with {}", request.path()));
                    Refuse::new(500, "Something went wrong").reply()
                }
            };
            // Whoever is one too many doesn't keep the connection by still sending
            let is_done = request.is_read() || reply.status == 503;
            (reply, request.method == Method::Head, is_done)
        }
    };
    let _ = reply.send(stream, is_head); // an error is a visitor who left
    let _ = stream.shutdown(Shutdown::Write);
    if !is_done {
        drain(stream);
    }
}

/// Takes a little of what's still coming. Closing at once would make the other side lose the answer too.
fn drain(mut stream: &TcpStream) {
    let until = Instant::now() + Duration::from_secs(1);
    let mut left: usize = 1024 * 1024;
    let mut thrown_away = [0; 16 * 1024];
    while left > 0 {
        let Some(time) = until.checked_duration_since(Instant::now()).filter(|time| !time.is_zero()) else { return };
        let _ = stream.set_read_timeout(Some(time));
        match stream.read(&mut thrown_away) {
            Ok(0) | Err(_) => return,
            Ok(length) => left = left.saturating_sub(length),
        }
    }
}
