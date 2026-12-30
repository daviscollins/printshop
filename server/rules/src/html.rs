//! Text as it's written in web pages.

use quick_xml::escape::resolve_html5_entity;

/// The longest name there is, in letters.
const LONGEST: usize = 32;
/// These also count without a semicolon, as in browsers.
const OLD: [(&str, &str); 7] =
    [("amp", "&"), ("lt", "<"), ("gt", ">"), ("quot", "\""), ("nbsp", "\u{a0}"), ("copy", "©"), ("reg", "®")];

/// What browsers make of the numbers from 128 to 159, which old Windows programs wrote.
const WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";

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

#[cfg(test)]
mod tests {
    use super::unescape;

    #[test]
    fn as_browsers_read_it() {
        assert_eq!(unescape("Puppy &amp;amp; co"), "Puppy &amp; co");
        assert_eq!(unescape("&#38;&#x27;&eacute;&nbsp;&euro;5 &lt;b&gt;"), "&'é\u{a0}€5 <b>");
        assert_eq!(unescape("a & b &nothing; &; &#; &#xZ; AT&ampT &"), "a & b &nothing; &; &#; &#xZ; AT&T &");
        assert_eq!(unescape("&#0;&#x110000;&#99999999999;"), "\u{fffd}\u{fffd}\u{fffd}");
        assert_eq!(unescape("it&#146;s &#128;5"), "it’s €5");
    }
}
