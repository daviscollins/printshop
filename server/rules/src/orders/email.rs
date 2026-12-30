//! Reads an email as programs save them (.eml): its subject, its date, and what it says.

use crate::html;
use crate::pattern::{Look, group};
use crate::values::trim;
use jiff::fmt::rfc2822::DateTimeParser;

const UNREADABLE: &str = "That email has no readable text.";
/// Parts can have parts of their own. No real email goes this deep.
const DEEPEST: usize = 20;

crate::patterns! {
    /// "Subject: Your order", and what goes on in the next lines.
    TWO_HEADERS = r"^(?:[A-Za-z][A-Za-z0-9-]*:[ \t].*\r?\n(?:[ \t].*\r?\n)*){2}";
    USUAL_HEADER = r"(?im)^(from|subject|mime-version|received):";
    ENCODED = r"=\?([^?\s]*)\?([bBqQ])\?([^?]*)\?=";
    BETWEEN_ENCODED = r"(?<=\?=)\s+(?==\?[^?\s]*\?[bBqQ]\?)";
    PARAMETER = r#";\s*([^\s=;]+)\s*=\s*(?:"((?:[^"\\]|\\.)*)"|([^\s;]*))"#;
}

pub struct Email {
    pub subject: String,
    /// The day it was sent, or "".
    pub date: String,
    /// The same order as a web page and as plain text.
    pub versions: Vec<String>,
}

pub fn is_email(raw: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&raw[..raw.len().min(4096)]);
    let start = trim(&start);
    TWO_HEADERS.is_in(start) && USUAL_HEADER.is_in(start)
}

pub fn read(raw: &[u8]) -> Result<Email, String> {
    let message = Part::read(raw, DEEPEST);
    let versions = ["html", "plain"].into_iter().filter_map(|kind| {
        let text = message.body(kind)?.text();
        Some(if kind == "html" { html::text_of(&text) } else { text })
    });
    let versions: Vec<String> = versions.collect();
    if versions.is_empty() {
        return Err(UNREADABLE.to_owned());
    }
    let date = DateTimeParser::new().relaxed_weekday(true).parse_zoned_datetime(message.header("date"));
    Ok(Email {
        subject: decode_words(message.header("subject")),
        date: date.map(|date| date.date().to_string()).unwrap_or_default(),
        versions,
    })
}

/// An email, or one of the parts it's made of.
struct Part {
    /// With small letters, in the order they come.
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    parts: Vec<Part>,
}

impl Part {
    fn read(raw: &[u8], depth: usize) -> Self {
        let (headers, body) = split_headers(raw);
        let mut part = Self { headers, body: body.to_vec(), parts: Vec::new() };
        let boundary = part.parameter("boundary").filter(|_| depth > 0 && part.kind().0 == "multipart");
        if let Some(boundary) = boundary {
            part.parts =
                split_parts(body, &boundary).into_iter().map(|inside| Self::read(&inside, depth - 1)).collect();
        }
        part
    }

    fn header(&self, name: &str) -> &str {
        self.headers.iter().find(|(known, _)| known == name).map_or("", |(_, value)| value)
    }

    /// Such as text and html. What doesn't say is plain text.
    fn kind(&self) -> (String, String) {
        let kind = self.header("content-type").split(';').next().unwrap_or_default().to_lowercase();
        let (main, sub) = kind.split_once('/').unwrap_or(("text", "plain"));
        (trim(main).to_owned(), trim(sub).to_owned())
    }

    /// Something that's said with the kind.
    fn parameter(&self, name: &str) -> Option<String> {
        let found = PARAMETER.all_in(self.header("content-type"));
        let found = found.iter().find(|found| group(found, 1).eq_ignore_ascii_case(name))?;
        let quoted = found.get(2).map(|quoted| quoted.as_str().replace("\\\"", "\"").replace("\\\\", "\\"));
        Some(quoted.unwrap_or_else(|| group(found, 3).to_owned())).filter(|value| !value.is_empty())
    }

    /// The first part that's a text of this kind to be read, and not attached.
    fn body(&self, wanted: &str) -> Option<&Self> {
        let disposition = self.header("content-disposition").split(';').next().unwrap_or_default();
        if trim(disposition).eq_ignore_ascii_case("attachment") {
            return None;
        }
        let (main, sub) = self.kind();
        match (&*main, &*sub) {
            ("text", sub) => (sub == wanted).then_some(self),
            // Pictures and the like, that belong to one of the parts
            ("multipart", "related") => {
                let start = self.parameter("start");
                let is_start = |part: &&Self| start.as_deref() == Some(part.header("content-id"));
                self.parts.iter().find(is_start).or_else(|| self.parts.first())?.body(wanted)
            }
            ("multipart", _) => self.parts.iter().find_map(|part| part.body(wanted)),
            _ => None,
        }
    }

    fn text(&self) -> String {
        let raw = match &*trim(self.header("content-transfer-encoding")).to_lowercase() {
            "quoted-printable" => from_quoted(&self.body, false),
            "base64" => from_base64(&self.body),
            _ => self.body.clone(),
        };
        decode(&raw, &self.parameter("charset").unwrap_or_default())
    }
}

/// The lines of an email, each with its end.
fn lines(raw: &[u8]) -> impl Iterator<Item = &[u8]> {
    raw.split_inclusive(|byte| *byte == b'\n')
}

fn split_headers(raw: &[u8]) -> (Vec<(String, String)>, &[u8]) {
    let (mut headers, mut at): (Vec<(String, String)>, usize) = (Vec::new(), 0);
    for line in lines(raw) {
        let written = String::from_utf8_lossy(line);
        let written = written.trim_end_matches(['\r', '\n']);
        if written.is_empty() {
            at += line.len();
            break;
        }
        let is_name = |name: &str| name.bytes().all(|byte| byte.is_ascii_graphic()) && !name.is_empty();
        if let (true, Some((_, value))) = (written.starts_with([' ', '\t']), headers.last_mut()) {
            // It goes on
            value.push_str(written);
        } else if let Some((name, value)) = written.split_once(':').filter(|(name, _)| is_name(name)) {
            headers.push((name.to_ascii_lowercase(), value.trim_start().to_owned()));
        } else if at > 0 || !written.starts_with("From ") {
            break; // it's already what the email says
        }
        at += line.len();
    }
    (headers, &raw[at..])
}

/// What's between the lines that part an email. The end of the line before each belongs to it.
fn split_parts(body: &[u8], boundary: &str) -> Vec<Vec<u8>> {
    let (mut parts, mut inside): (Vec<Vec<u8>>, Option<Vec<u8>>) = (Vec::new(), None);
    let edge = format!("--{boundary}");
    for line in lines(body) {
        let after = line.strip_prefix(edge.as_bytes()).map(<[u8]>::trim_ascii_end);
        if let Some(after @ (b"" | b"--")) = after {
            parts.extend(inside.take().map(without_last_end));
            if after == b"--" {
                return parts;
            }
            inside = Some(Vec::new());
        } else if let Some(inside) = &mut inside {
            inside.extend(line);
        }
    }
    parts.extend(inside);
    parts
}

fn without_last_end(mut part: Vec<u8>) -> Vec<u8> {
    for end in *b"\n\r" {
        if part.last() == Some(&end) {
            part.pop();
        }
    }
    part
}

/// `=C3=A9`, and lines that end in = and go on. In a header, _ is a space.
fn from_quoted(raw: &[u8], is_header: bool) -> Vec<u8> {
    let digit = |byte: Option<&u8>| char::from(*byte?).to_digit(16);
    let (mut plain, mut at) = (Vec::with_capacity(raw.len()), 0);
    while at < raw.len() {
        let after = &raw[at + 1..];
        match raw[at] {
            b'=' if after.starts_with(b"\n") => at += 2,
            b'=' if after.starts_with(b"\r\n") => at += 3,
            b'=' if let (Some(high), Some(low)) = (digit(after.first()), digit(after.get(1))) => {
                plain.push((high * 16 + low) as u8);
                at += 3;
            }
            byte => {
                plain.push(if byte == b'_' && is_header { b' ' } else { byte });
                at += 1;
            }
        }
    }
    plain
}

/// What isn't a letter of base64 is passed over, and so is an end that's missing.
pub fn from_base64(raw: &[u8]) -> Vec<u8> {
    let (mut plain, mut bits, mut count) = (Vec::with_capacity(raw.len() * 3 / 4), 0_u32, 0);
    for byte in raw {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            plain.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    plain
}

/// Text in the characters an email says it's in. Of others than these, only the plain letters and digits are read,
/// which are the same in nearly all.
fn decode(raw: &[u8], charset: &str) -> String {
    let charset = charset.to_lowercase().replace('_', "-");
    match &*charset {
        "utf-8" | "utf8" => String::from_utf8_lossy(raw).into_owned(),
        "iso-8859-1" | "latin-1" | "latin1" => raw.iter().map(|byte| char::from(*byte)).collect(),
        "windows-1252" | "cp1252" => raw.iter().map(|byte| html::in_windows(*byte)).collect(),
        _ => raw.iter().map(|byte| if byte.is_ascii() { char::from(*byte) } else { '\u{fffd}' }).collect(),
    }
}

/// `=?UTF-8?Q?Caf=C3=A9?=` in a header.
fn decode_words(header: &str) -> String {
    ENCODED.replace_with(&BETWEEN_ENCODED.replace_in(header, ""), |found| {
        let raw = group(found, 3).as_bytes();
        let raw = if group(found, 2).eq_ignore_ascii_case("b") { from_base64(raw) } else { from_quoted(raw, true) };
        decode(&raw, group(found, 1).split('*').next().unwrap_or_default())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: &str = "From x@example.test Tue\r\nSubject: =?utf-8?Q?Your_order_=E2=82=AC?=\r\n =?UTF-8?B?IFVTMTIz?= yes\r\n\
        Date: Tue, 3 Feb 2026 23:30:00 -0800 (PST)\r\nMIME-Version: 1.0\r\n\
        Content-Type: multipart/mixed;\r\n boundary=\"a b\"\r\n\r\nNot shown\r\n--a b\r\n\
        Content-Type: multipart/alternative; boundary=in\r\n\r\n--in\r\n\
        Content-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\nQ2Fmw6k=\r\n--in\r\n\
        Content-Type: text/html; charset=\"utf-8\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n\
        <p>Caf=C3=A9 =\r\nau lait 2=3D2</p>\r\n--in--\r\n--a b\r\n\
        Content-Type: text/html\r\nContent-Disposition: attachment; filename=x.html\r\n\r\nno\r\n--a b--\r\nafter";

    #[test]
    fn with_parts() {
        assert!(is_email(LETTER.split_once("\r\n").unwrap().1.as_bytes()));
        let email = read(LETTER.as_bytes()).unwrap();
        assert_eq!((&*email.subject, &*email.date), ("Your order € US123 yes", "2026-02-03"));
        assert_eq!(email.versions, ["\nCafé au lait 2=2\n", "Café"]);
    }

    #[test]
    fn what_isnt_one() {
        for raw in ["", "Order US1\nPLA: 2", "Note: PLA\nWith: spool\n", "Subject:none\nFrom:none\n"] {
            assert!(!is_email(raw.as_bytes()), "{raw}");
        }
        assert!(is_email(b"\n\nFrom: a@b.c\nSubject: x\n\nhi"));
    }

    #[test]
    fn odd_ones() {
        let read = |raw: &[u8]| read(raw).map(|email| (email.subject, email.date, email.versions));
        let plain = |text: &str| Ok((String::new(), String::new(), vec![text.to_owned()]));
        assert_eq!(read(b"\nhello"), plain("hello"));
        assert_eq!(read(b"Date: soon\n\nhello"), plain("hello"));
        assert_eq!(read(b"Content-Type: text/plain; charset=latin-1\n\ncaf\xe9"), plain("café"));
        assert_eq!(read(b"Content-Type: text/plain; charset=windows-1252\n\n\x805"), plain("€5"));
        assert_eq!(read(b"Content-Type: text/plain; charset=koi8-r\n\nPLA \xe9"), plain("PLA \u{fffd}"));
        assert_eq!(read(b"Content-Type: image/png\n\nx"), Err(UNREADABLE.to_owned()));
        assert_eq!(read(b"Content-Type: multipart/mixed\n\nx"), Err(UNREADABLE.to_owned()));
        assert_eq!(read(b"Content-Type: multipart/mixed; boundary=x\n\n--x\n\nno end"), plain("no end"));
        // One in the other, over and over
        let part = |n: usize| format!("Content-Type: multipart/mixed; boundary=x{n}\n\n--x{n}\n");
        assert_eq!(read((0..3000).map(part).collect::<String>().as_bytes()), Err(UNREADABLE.to_owned()));
    }
}
