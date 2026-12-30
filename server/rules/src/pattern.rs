//! Patterns that text is looked through with. Each is put together once, when it's first needed.

pub use fancy_regex::Regex;

/// What was found, with its groups.
pub type Captures<'t> = fancy_regex::Captures<'t, str>;

/// Makes patterns: `patterns! { SIZE = r"\d+"; }`. One that isn't valid is found by the tests.
#[macro_export]
macro_rules! patterns {
    ($($(#[$about:meta])* $name:ident = $pattern:expr;)*) => {$(
        $(#[$about])*
        static $name: std::sync::LazyLock<$crate::pattern::Regex> =
            std::sync::LazyLock::new(|| $crate::pattern::Regex::new($pattern).expect("a pattern that's valid"));
    )*};
}

/// Where a pattern would need too long to find out, it isn't there.
pub trait Look {
    fn is_in(&self, text: &str) -> bool;

    fn first_in<'t>(&self, text: &'t str) -> Option<Captures<'t>>;

    fn all_in<'t>(&self, text: &'t str) -> Vec<Captures<'t>>;

    /// `text` with something else in each place where this is.
    fn replace_in(&self, text: &str, with: &str) -> String {
        self.replace_with(text, |_| with.to_owned())
    }

    fn replace_with(&self, text: &str, with: impl Fn(&Captures) -> String) -> String;

    /// What's between the places where this is.
    fn pieces<'t>(&self, text: &'t str) -> Vec<&'t str>;
}

impl Look for Regex {
    fn is_in(&self, text: &str) -> bool {
        self.is_match(text).unwrap_or(false)
    }

    fn first_in<'t>(&self, text: &'t str) -> Option<Captures<'t>> {
        self.captures(text).ok().flatten()
    }

    fn all_in<'t>(&self, text: &'t str) -> Vec<Captures<'t>> {
        self.captures_iter(text).map_while(Result::ok).collect()
    }

    fn replace_with(&self, text: &str, with: impl Fn(&Captures) -> String) -> String {
        let (mut replaced, mut from) = (String::new(), 0);
        for found in self.all_in(text) {
            let whole = found.get(0).expect("the whole of it");
            replaced += &text[from..whole.start()];
            replaced += &with(&found);
            from = whole.end();
        }
        replaced + &text[from..]
    }

    fn pieces<'t>(&self, text: &'t str) -> Vec<&'t str> {
        let (mut parts, mut from) = (Vec::new(), 0);
        for found in self.all_in(text) {
            let whole = found.get(0).expect("the whole of it");
            parts.push(&text[from..whole.start()]);
            from = whole.end();
        }
        parts.push(&text[from..]);
        parts
    }
}

/// What a group in a match holds, or "".
pub fn group<'t>(found: &Captures<'t>, at: usize) -> &'t str {
    found.get(at).map_or("", |group| group.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::patterns! {
        NUMBER = r"(\d)\d*";
    }

    #[test]
    fn looking_replacing_and_splitting() {
        assert!(NUMBER.is_in("a 12") && !NUMBER.is_in("a"));
        assert_eq!(group(&NUMBER.first_in("a 12 3").unwrap(), 1), "1");
        assert_eq!(NUMBER.replace_in("a 12 b 3", "x"), "a x b x");
        assert_eq!(NUMBER.replace_with("a 12", |found| format!("[{}]", group(found, 1))), "a [1]");
        assert_eq!(NUMBER.pieces("a12b3"), ["a", "b", ""]);
    }
}
