//! What's sent back, with the headers that every answer has.

use super::{Method, Refuse, Request};
use crate::clock::now;
use jiff::tz::TimeZone;
use serde::Serialize;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::Path;

pub const HTML: &str = "text/html; charset=utf-8";
pub const JSON: &str = "application/json; charset=utf-8";

const STILL_IN_ICLOUD: &str = "That file is still in iCloud, not on the Mac running printshop";

/// Files that the browser may show. Anything else is downloaded.
fn shown_type(name: &str) -> Option<&'static str> {
    Some(match Path::new(name).extension()?.to_str()?.to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "pdf" => "application/pdf",
        "mov" => "video/quicktime",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        _ => return None,
    })
}

pub struct Reply {
    pub status: u16,
    headers: Vec<(&'static str, String)>,
    body: Body,
}

enum Body {
    Bytes(Vec<u8>),
    /// So many bytes of a file, from where it stands.
    File(File, u64),
}

impl Reply {
    pub fn json(value: &impl Serialize) -> Self {
        Self::new(serde_json::to_vec(value).expect("it's plain data"), JSON)
    }

    pub fn new(body: impl Into<Vec<u8>>, kind: &str) -> Self {
        let headers = vec![
            ("Content-Type", kind.to_owned()),
            ("Cache-Control", "no-store".to_owned()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            ("X-Frame-Options", "DENY".to_owned()),
            ("Referrer-Policy", "no-referrer".to_owned()),
        ];
        Self { status: 200, headers, body: Body::Bytes(body.into()) }
    }

    pub fn redirect(to: String) -> Self {
        let headers = vec![("Location", to), ("Cache-Control", "no-store".to_owned())];
        Self { status: 302, headers, body: Body::Bytes(Vec::new()) }
    }

    pub fn with_status(self, status: u16) -> Self {
        Self { status, ..self }
    }

    /// Sets a header, in place of one it has already.
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.retain(|(key, _)| *key != name);
        self.headers.push((name, value.into()));
        self
    }

    /// A file, or the part of it that was asked for: players ask for a video in pieces, and Safari won't play one from
    /// a server that can't do that.
    pub fn file(path: &Path, name: &str, cache: &str, request: &Request) -> Result<Self, Refuse> {
        if !path.is_file() {
            return Err(Refuse::not_found());
        }
        let in_icloud = |_| Refuse::new(409, STILL_IN_ICLOUD);
        let mut file = File::open(path).map_err(in_icloud)?;
        let size = file.metadata().map_err(in_icloud)?.len();
        file.read(&mut [0]).map_err(in_icloud)?; // fails here if iCloud has taken it back
        let wanted = if request.header("If-Range").is_some() { None } else { request.header("Range") };
        let Ok(part) = byte_range(wanted, size) else {
            let headers = vec![("Content-Range", format!("bytes */{size}"))];
            return Ok(Self { status: 416, headers, body: Body::Bytes(Vec::new()) });
        };
        let (start, length) = part.map_or((0, size), |(first, last)| (first, last - first + 1));
        file.seek(SeekFrom::Start(start)).map_err(in_icloud)?;
        let kind = shown_type(name);
        let name = percent_encode(name.rsplit('/').next().unwrap_or_default());
        let place = if kind.is_some() { "inline" } else { "attachment" };
        let mut headers = vec![
            ("Accept-Ranges", "bytes".to_owned()),
            ("Content-Type", kind.unwrap_or("application/octet-stream").to_owned()),
            ("Content-Disposition", format!("{place}; filename*=UTF-8''{name}")),
            ("Cache-Control", cache.to_owned()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            ("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; img-src 'self'".to_owned()),
        ];
        if let Some((first, last)) = part {
            headers.push(("Content-Range", format!("bytes {first}-{last}/{size}")));
        }
        Ok(Self { status: if part.is_some() { 206 } else { 200 }, headers, body: Body::File(file, length) })
    }

    pub(super) fn send(self, mut to: &TcpStream, is_head: bool) -> io::Result<()> {
        let length = match &self.body {
            Body::Bytes(bytes) => bytes.len() as u64,
            Body::File(_, length) => *length,
        };
        let date = now().format("%a, %d %b %Y %H:%M:%S GMT", &TimeZone::UTC);
        let mut head =
            format!("HTTP/1.1 {} {}\r\nServer: printshop\r\nDate: {date}\r\n", self.status, reason(self.status));
        for (name, value) in &self.headers {
            // Nothing in a value may start a header of its own
            let value: String = value.chars().filter(|character| !character.is_control()).collect();
            head += &format!("{name}: {value}\r\n");
        }
        head += &format!("Content-Length: {length}\r\nConnection: close\r\n\r\n");
        let mut head = head.into_bytes();
        match self.body {
            _ if is_head => to.write_all(&head),
            Body::Bytes(bytes) => {
                head.extend(bytes);
                to.write_all(&head)
            }
            Body::File(file, length) => {
                to.write_all(&head)?;
                let mut part = vec![0; 256 * 1024];
                let mut file = file.take(length);
                loop {
                    let length = file.read(&mut part)?;
                    if length == 0 {
                        return Ok(());
                    }
                    to.write_all(&part[..length])?;
                }
            }
        }
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        411 => "Length Required",
        413 => "Content Too Large",
        416 => "Range Not Satisfiable",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

/// The first and last byte that a Range header asks for, or None for the whole file. An error if that's outside of it.
#[allow(clippy::result_unit_err)]
pub fn byte_range(header: Option<&str>, size: u64) -> Result<Option<(u64, u64)>, ()> {
    let Some((first, last)) =
        header.and_then(|header| rules::values::trim(header).strip_prefix("bytes=")?.split_once('-'))
    else {
        return Ok(None);
    };
    let is_number = |text: &str| text.len() <= 18 && text.bytes().all(|byte| byte.is_ascii_digit());
    if !is_number(first) || !is_number(last) || (first.is_empty() && last.is_empty()) {
        return Ok(None);
    }
    let end = size.checked_sub(1).ok_or(())?;
    let (start, end) = match (first.parse::<u64>(), last.parse::<u64>()) {
        (Ok(first), Ok(last)) => (first, last.min(end)),
        (Ok(first), Err(_)) => (first, end),
        (Err(_), last) => (size.saturating_sub(last.unwrap_or(0)), end), // the last so many bytes
    };
    if start > end { Err(()) } else { Ok(Some((start, end))) }
}

/// Writes text so that it can be part of an address or a header.
pub fn percent_encode(text: &str) -> String {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"_.-~/".contains(&byte);
    text.bytes()
        .map(|byte| if is_plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") })
        .collect()
}

/// Whether a method only looks.
impl Method {
    pub fn is_looking(self) -> bool {
        self != Method::Post
    }
}
