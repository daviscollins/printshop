//! Reading a request, and turning away what isn't clearly one.

use super::{HEADERS, Limits, Reply};
use rules::json::Object;
use serde_json::{Value, json};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    /// As `Get`, but only what comes before the body is sent.
    Head,
    Post,
}

/// Why a request isn't answered, in words that the page can show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refuse {
    pub status: u16,
    pub message: String,
}

impl Refuse {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self { status, message: message.into() }
    }

    pub fn not_found() -> Self {
        Self::new(404, "Not found")
    }

    pub fn reply(&self) -> Reply {
        Reply::json(&json!({"error": self.message})).with_status(self.status)
    }
}

/// What a rule turned down.
impl From<String> for Refuse {
    fn from(message: String) -> Self {
        Self::new(400, message)
    }
}

pub struct Request<'a> {
    pub method: Method,
    /// The path and what's after the question mark, as they were sent.
    pub target: String,
    headers: Vec<(String, String)>,
    /// How long the body says it is.
    pub length: u64,
    /// The start of the body, which came along with the headers.
    early: Vec<u8>,
    /// How much of the body is still to be read, `early` included.
    left: u64,
    stream: &'a TcpStream,
    limits: Limits,
    until: Instant,
}

impl<'a> Request<'a> {
    /// Reads up to the body. An error without a refusal means that nobody's there to be told.
    pub(super) fn receive(stream: &'a TcpStream, limits: Limits) -> Result<Self, Option<Refuse>> {
        let until = Instant::now() + limits.arriving;
        let mut received = Vec::new();
        let mut part = [0; 8 * 1024];
        loop {
            let length = read_until(stream, &mut part, limits.silence, Some(until)).map_err(|_| None)?;
            if length == 0 {
                return Err(None);
            }
            received.extend_from_slice(&part[..length]);
            let mut headers = [httparse::EMPTY_HEADER; HEADERS];
            let mut head = httparse::Request::new(&mut headers);
            let too_long = || Some(Refuse::new(431, "That request is too long"));
            match head.parse(&received) {
                Ok(httparse::Status::Complete(at)) if at <= limits.head => {
                    let (method, target, headers, length) = understand(&head)?;
                    let early = received.split_off(at);
                    return Ok(Self { method, target, headers, length, early, left: length, stream, limits, until });
                }
                Ok(httparse::Status::Partial) if received.len() <= limits.head => {}
                Ok(_) | Err(httparse::Error::TooManyHeaders) => return Err(too_long()),
                Err(_) => return Err(Some(bad())),
            }
        }
    }

    pub fn path(&self) -> &str {
        self.target.split('?').next().unwrap_or_default()
    }

    /// What's after the question mark.
    pub fn query(&self) -> &str {
        self.target.split_once('?').map_or("", |(_, query)| query)
    }

    /// What the address has for a name after the question mark, or "". If it's there twice, the last counts.
    pub fn asked_for(&self, name: &str) -> String {
        let decode = |text: &str| percent_decode(&text.replace('+', " "));
        let pairs = self.query().split('&').rev().filter_map(|pair| pair.split_once('='));
        let mut its = pairs.filter(|(key, value)| !value.is_empty() && decode(key).as_deref() == Some(name));
        its.next().and_then(|(_, value)| decode(value)).unwrap_or_default()
    }

    /// A header by its name in any letters. If it was sent twice, the first counts.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
    }

    /// The name that was asked for, without a port.
    pub fn host(&self) -> String {
        let host = self.header("Host").unwrap_or_default();
        host.rsplit_once(':').map_or(host, |(name, _)| name).to_lowercase()
    }

    /// Whether all of the body was read, so that closing the connection loses nothing.
    pub(super) fn is_read(&self) -> bool {
        self.left == 0
    }

    /// The body as a JSON object. An empty one is `{}`.
    pub fn json(&mut self, limit: u64) -> Result<Object, Refuse> {
        if self.length > limit {
            return Err(Refuse::new(413, "Too much data"));
        }
        let mut body = Vec::new();
        self.copy(&mut body, Some(self.until)).map_err(|_| bad())?;
        if body.is_empty() {
            return Ok(Object::new());
        }
        match serde_json::from_slice(&body) {
            Ok(Value::Object(object)) => Ok(object),
            _ => Err(bad()),
        }
    }

    /// Passes a file on as it comes in, without keeping it in memory.
    pub fn file(&mut self, to: &mut impl Write, limit: u64) -> Result<(), Refuse> {
        if self.length == 0 {
            return Err(Refuse::new(400, "That file is empty"));
        }
        if self.length > limit {
            return Err(Refuse::new(413, format!("That file is too big. The limit is {} MB.", limit >> 20)));
        }
        self.copy(to, None).map_err(|error| match error.kind() {
            ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::WouldBlock | ErrorKind::TimedOut => {
                Refuse::new(400, "The upload was cut off")
            }
            _ => Refuse::new(400, format!("Couldn't make that change ({})", said(&error))),
        })
    }

    fn copy(&mut self, to: &mut impl Write, until: Option<Instant>) -> std::io::Result<()> {
        let early = std::mem::take(&mut self.early);
        let early = &early[..early.len().min(usize::try_from(self.left).unwrap_or(usize::MAX))];
        to.write_all(early)?;
        self.left -= early.len() as u64;
        let mut part = vec![0; 64 * 1024];
        while self.left > 0 {
            let most = part.len().min(usize::try_from(self.left).unwrap_or(usize::MAX));
            let length = read_until(self.stream, &mut part[..most], self.limits.silence, until)?;
            if length == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            to.write_all(&part[..length])?;
            self.left -= length as u64;
        }
        Ok(())
    }
}

/// What an error of the system says, without its number.
pub fn said(error: &std::io::Error) -> String {
    let message = error.to_string();
    message.split(" (os error").next().unwrap_or_default().to_owned()
}

fn bad() -> Refuse {
    Refuse::new(400, "Bad request")
}

/// Reads what's there. It waits no longer than `silence`, and not past `until`.
fn read_until(
    mut stream: &TcpStream,
    to: &mut [u8],
    silence: Duration,
    until: Option<Instant>,
) -> std::io::Result<usize> {
    let left = until.map_or(silence, |until| until.saturating_duration_since(Instant::now()).min(silence));
    if left.is_zero() {
        return Err(ErrorKind::TimedOut.into());
    }
    stream.set_read_timeout(Some(left))?;
    stream.read(to)
}

type Head = (Method, String, Vec<(String, String)>, u64);

fn understand(head: &httparse::Request) -> Result<Head, Refuse> {
    let method = match head.method {
        Some("GET") => Method::Get,
        Some("HEAD") => Method::Head,
        Some("POST") => Method::Post,
        _ => return Err(Refuse::new(501, "Unsupported method")),
    };
    // Two slashes at the start could be read as the name of another website
    let target = head.path.unwrap_or_default();
    let target =
        if target.starts_with("//") { format!("/{}", target.trim_start_matches('/')) } else { target.to_owned() };
    // Every byte is a letter in Latin-1, so nothing is lost and nothing fails
    let headers: Vec<(String, String)> = head
        .headers
        .iter()
        .map(|header| (header.name.to_owned(), header.value.iter().map(|byte| char::from(*byte)).collect()))
        .collect();
    let all = |name: &str| headers.iter().filter(|(key, _)| key.eq_ignore_ascii_case(name)).collect::<Vec<_>>();
    if !all("Transfer-Encoding").is_empty() {
        return Err(Refuse::new(411, "A request has to say how long it is"));
    }
    if all("Host").len() > 1 {
        return Err(bad());
    }
    let length = match all("Content-Length")[..] {
        [] => 0,
        [(_, length)] if (1..=15).contains(&length.len()) && length.bytes().all(|byte| byte.is_ascii_digit()) => {
            length.parse().map_err(|_| bad())?
        }
        _ => return Err(bad()),
    };
    Ok((method, target, headers, length))
}

/// Turns %20 and the like back. None if that doesn't give text.
pub fn percent_decode(text: &str) -> Option<String> {
    let digit = |at: Option<&u8>| at.and_then(|byte| char::from(*byte).to_digit(16)).map(|digit| digit as u8);
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match (bytes[at], digit(bytes.get(at + 1)), digit(bytes.get(at + 2))) {
            (b'%', Some(high), Some(low)) => {
                decoded.push(high * 16 + low);
                at += 3;
            }
            (byte, ..) => {
                decoded.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding() {
        assert_eq!(percent_decode("a%20b%2Fc%C3%a9").as_deref(), Some("a b/cé"));
        assert_eq!(percent_decode("100%, %4, %zz").as_deref(), Some("100%, %4, %zz"));
        assert_eq!(percent_decode("%ff"), None);
    }
}
