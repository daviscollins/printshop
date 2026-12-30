//! Text as it's written in web pages.

use crate::pattern::Look;
use quick_xml::escape::resolve_html5_entity;

crate::patterns! {
    SPACES = r"\s+";
}

/// The longest name there is, in letters.
const LONGEST: usize = 32;
/// These also count without a semicolon, as in browsers.
const OLD: [(&str, &str); 7] =
    [("amp", "&"), ("lt", "<"), ("gt", ">"), ("quot", "\""), ("nbsp", "\u{a0}"), ("copy", "©"), ("reg", "®")];

/// What browsers make of the numbers from 128 to 159, which old Windows programs wrote.
const WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";

/// The character that a byte is in old Windows programs. Only 128 to 159 differ from Unicode's.
pub fn in_windows(byte: u8) -> char {
    let place = usize::from(byte).checked_sub(0x80);
    place.and_then(|place| WINDOWS.chars().nth(place)).unwrap_or(char::from(byte))
}

/// Turns `&amp;` and the like back. What isn't one of them stays as it is.
pub fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        plain.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some((written, after)) = numbered(rest).or_else(|| named(rest)) {
            plain.push_str(&written);
            rest = after;
        } else {
            plain.push('&');
        }
    }
    plain + rest
}

/// `#38;` or `#x26;`, and what comes after it.
fn numbered(text: &str) -> Option<(String, &str)> {
    let digits = text.strip_prefix('#')?;
    let (digits, base) = digits.strip_prefix(['x', 'X']).map_or((digits, 10), |digits| (digits, 16));
    let length = digits.find(|letter: char| !letter.is_digit(base)).unwrap_or(digits.len());
    let after = &digits[length..];
    let number = u32::from_str_radix(digits.get(..length).filter(|digits| !digits.is_empty())?, base);
    let letter = match number.unwrap_or(u32::MAX) {
        0x01..=0x08 | 0x0b | 0x0e..=0x1f | 0x7f => None,
        number @ 0x80..=0x9f => WINDOWS.chars().nth(number as usize - 0x80),
        number => Some(char::from_u32(number).filter(|letter| *letter != '\0').unwrap_or('\u{fffd}')),
    };
    Some((letter.map(String::from).unwrap_or_default(), after.strip_prefix(';').unwrap_or(after)))
}

fn named(text: &str) -> Option<(String, &str)> {
    let length = text.find(|letter: char| !letter.is_ascii_alphanumeric()).unwrap_or(text.len());
    let (name, after) = text.split_at(length);
    if name.len() <= LONGEST
        && let Some(after) = after.strip_prefix(';')
        && let Some(written) = resolve_html5_entity(name)
    {
        return Some((written.to_owned(), after));
    }
    let (name, written) = OLD.iter().find(|(name, _)| text.starts_with(name))?;
    Some(((*written).to_owned(), &text[name.len()..]))
}

/// A line of text ends where one of these starts or ends.
const BLOCKS: [&str; 14] = ["p", "div", "tr", "td", "th", "li", "br", "table", "h1", "h2", "h3", "h4", "section", "ul"];
/// What's in these isn't shown.
const HIDDEN: [&str; 4] = ["style", "script", "head", "title"];
/// What's in these is no HTML, up to their own end.
const RAW: [&str; 2] = ["style", "script"];

/// What a page says, without its tags. It doesn't have to be a sound one.
pub fn text_of(page: &str) -> String {
    let (mut text, mut hidden, mut rest) = (String::new(), 0_usize, page);
    while let Some(at) = rest.find('<') {
        say(&mut text, &rest[..at], hidden);
        rest = &rest[at..];
        let Some((tag, after)) = next_tag(rest) else {
            // A < that starts nothing
            say(&mut text, "<", hidden);
            rest = &rest[1..];
            continue;
        };
        rest = after;
        let (is_start, name, is_closed) = match tag {
            Tag::Nothing => continue,
            Tag::Start { name, is_closed } => (true, name, is_closed),
            Tag::End { name } => (false, name, false),
        };
        if HIDDEN.contains(&&*name) {
            hidden = if is_start && !is_closed { hidden + 1 } else { hidden.saturating_sub(usize::from(!is_start)) };
        } else if BLOCKS.contains(&&*name) {
            text.push('\n');
        }
        if is_start && !is_closed && RAW.contains(&&*name) {
            rest = &rest[end_of(rest, &name)..];
        }
    }
    say(&mut text, rest, hidden);
    text
}

fn say(text: &mut String, more: &str, hidden: usize) {
    if hidden == 0 {
        *text += &SPACES.replace_in(&unescape(more), " ");
    }
}

/// Where `</name` is, or the end.
fn end_of(text: &str, name: &str) -> usize {
    let is_end =
        |at: &usize| text[at + 2..].get(..name.len()).is_some_and(|written| written.eq_ignore_ascii_case(name));
    text.match_indices("</").map(|(at, _)| at).find(is_end).unwrap_or(text.len())
}

enum Tag {
    Start {
        name: String,
        is_closed: bool,
    },
    End {
        name: String,
    },
    /// Such as a comment, or one that never ends.
    Nothing,
}

/// The tag that a text starts with, and what comes after it.
fn next_tag(text: &str) -> Option<(Tag, &str)> {
    let after = |end: &str| text.find(end).map_or("", |at| &text[at + end.len()..]);
    if let Some(comment) = text.strip_prefix("<!--") {
        let is_short = comment.starts_with('>') || comment.starts_with("->");
        return Some((
            Tag::Nothing,
            if is_short { after(">") } else { comment.split_once("-->").map_or("", |(_, rest)| rest) },
        ));
    }
    if text.starts_with("<!") || text.starts_with("<?") {
        return Some((Tag::Nothing, after(">")));
    }
    let is_end = text.starts_with("</");
    let inside = &text[if is_end { 2 } else { 1 }..];
    if !inside.starts_with(|letter: char| letter.is_ascii_alphabetic()) {
        return is_end.then(|| (Tag::Nothing, after(">")));
    }
    let length =
        inside.find(|letter: char| letter.is_whitespace() || matches!(letter, '/' | '>')).unwrap_or(inside.len());
    let name = inside[..length].to_ascii_lowercase();
    let Some(end) = end_of_tag(&inside[length..]) else { return Some((Tag::Nothing, "")) };
    let (attributes, rest) = inside[length..].split_at(end);
    let tag = if is_end { Tag::End { name } } else { Tag::Start { name, is_closed: attributes.ends_with('/') } };
    Some((tag, &rest[1..]))
}

/// Where the > is that ends a tag, and isn't in the quotes of an attribute.
fn end_of_tag(attributes: &str) -> Option<usize> {
    let (mut quote, mut is_value) = (None, false);
    for (at, letter) in attributes.char_indices() {
        match (quote, letter) {
            (Some(open), letter) if letter == open => quote = None,
            (Some(_), _) => {}
            (None, '>') => return Some(at),
            (None, '"' | '\'') if is_value => quote = Some(letter),
            (None, letter) => is_value = letter == '=' || (is_value && letter.is_whitespace()),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{text_of, unescape};

    #[test]
    fn what_a_page_says() {
        let page = "<!DOCTYPE html><html><head><title>No</title><style>p > b {}</style></head><body class='a>b'>\n \
             <!-- <p>no --><p>One&nbsp;&amp;\n  <b>two</b><BR/>three<script>if (a</b) '</p>'</script> 4 < 5</p>";
        assert_eq!(text_of(page), " \nOne & two\nthree 4 < 5\n");
        for (page, text) in [
            ("a<b", "a"),
            ("a</>b</ x>c<?php > ?>d", "abc ?>d"),
            ("<a title=\"it's > x\">y</a>", "y"),
            ("<td>1<td>2", "\n1\n2"),
            ("<!-->a<!--->b<!--c", "ab"),
            ("<script>1</SCRIPT >2", "2"),
            ("</head>a<head/>b", "ab"),
            ("a & b &lt;p&gt;", "a & b <p>"),
        ] {
            assert_eq!(text_of(page), text, "{page}");
        }
    }

    #[test]
    fn as_browsers_read_it() {
        assert_eq!(unescape("Puppy &amp;amp; co"), "Puppy &amp; co");
        assert_eq!(unescape("&#38;&#x27;&eacute;&nbsp;&euro;5 &lt;b&gt;"), "&'é\u{a0}€5 <b>");
        assert_eq!(unescape("a & b &nothing; &; &#; &#xZ; AT&ampT &"), "a & b &nothing; &; &#; &#xZ; AT&T &");
        assert_eq!(unescape("&#0;&#x110000;&#99999999999;"), "\u{fffd}\u{fffd}\u{fffd}");
        assert_eq!(unescape("it&#146;s &#128;5"), "it’s €5");
    }
}
