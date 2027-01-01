//! Reads an email as programs save them (.eml): its subject, its date, and what it says.

use crate::html;
use crate::pattern::Look;
use crate::values::trim;
use jiff::civil::Date;
use mail_parser::{MessageParser, MessagePart};

const UNREADABLE: &str = "That email has no readable text.";

crate::patterns! {
    /// "Subject: Your order", and what goes on in the next lines.
    TWO_HEADERS = r"^(?:[A-Za-z][A-Za-z0-9-]*:[ \t].*\r?\n(?:[ \t].*\r?\n)*){2}";
    USUAL_HEADER = r"(?im)^(from|subject|mime-version|received):";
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
    let message = MessageParser::new().parse(raw).ok_or(UNREADABLE)?;
    let first = |kind| message.root().parts().find(|part| is_shown_as(part, kind)).and_then(|part| part.text());
    let (page, plain) = (first("html"), first("plain"));
    let versions: Vec<String> =
        page.map(|page| html::text_of(&page)).into_iter().chain(plain.map(String::from)).collect();
    if versions.is_empty() {
        return Err(UNREADABLE.to_owned());
    }
    let date = message.date().and_then(|date| {
        let (month, day) = (i8::try_from(date.month).ok()?, i8::try_from(date.day).ok()?);
        Date::new(i16::try_from(date.year).ok()?, month, day).ok()
    });
    Ok(Email {
        subject: message.subject().unwrap_or_default().to_owned(),
        date: date.map(|date| date.to_string()).unwrap_or_default(),
        versions,
    })
}

/// Whether a part is a text of this kind to be read, and not attached. What doesn't say is plain text.
fn is_shown_as(part: &MessagePart, kind: &str) -> bool {
    let is_kind = part.content_type().map_or(part.is_text() && kind == "plain", |_| part.is_content_type("text", kind));
    is_kind && !part.content_disposition().is_some_and(|disposition| disposition.is_attachment())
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
        assert_eq!(read(b"Content-Type: text/plain; charset=iso-8859-1\n\ncaf\xe9"), plain("café"));
        assert_eq!(read(b"Content-Type: text/plain; charset=windows-1252\n\n\x805"), plain("€5"));
        assert_eq!(read(b"Content-Type: text/plain; charset=koi8-r\n\nPLA \xe9"), plain("PLA И"));
        assert_eq!(read(b"Content-Type: image/png\n\nx"), Err(UNREADABLE.to_owned()));
        assert_eq!(read(b"Content-Type: multipart/mixed\n\nx"), Err(UNREADABLE.to_owned()));
        assert_eq!(read(b"Content-Type: multipart/mixed; boundary=x\n\n--x\n\nno end"), plain("no end"));
        // One in the other, over and over
        let part = |n: usize| format!("Content-Type: multipart/mixed; boundary=x{n}\n\n--x{n}\n");
        assert_eq!(read((0..3000).map(part).collect::<String>().as_bytes()), Err(UNREADABLE.to_owned()));
    }
}
