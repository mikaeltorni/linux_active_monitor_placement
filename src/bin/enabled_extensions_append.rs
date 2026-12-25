//! Installer helper: add one entry to a GSettings string list.
//!
//! Usage: `enabled-extensions-append CURRENT_LIST NAME`, where `CURRENT_LIST`
//! is the text printed by `gsettings get`. Prints the list for `gsettings set`.
//! An unreadable list is an error, so existing entries are never lost.

#[path = "../trace.rs"]
mod trace;

use std::str::Chars;

use trace::trace;

/// Read a fixed number of hexadecimal digits as one character.
///
/// Parameters: `chars` - text after `\u` or `\U`; `digits` - digit count.
/// Returns: the character, or `None` when the escape is invalid.
fn unicode_escape(chars: &mut Chars, digits: usize) -> Option<char> {
    trace("unicode_escape parameters", &(chars.as_str(), digits));
    let code: String = chars.by_ref().take(digits).collect();
    let result = (code.len() == digits)
        .then(|| u32::from_str_radix(&code, 16).ok())
        .flatten()
        .and_then(char::from_u32);
    trace("unicode_escape result", &result);
    result
}

/// Read one quoted string after its opening quote.
///
/// Parameters: `chars` - text after the opening quote; `quote` - closing quote.
/// Returns: the decoded string, or `None` when it is malformed.
fn quoted_string(chars: &mut Chars, quote: char) -> Option<String> {
    trace("quoted_string parameters", &(chars.as_str(), quote));
    let mut text = String::new();
    let result = loop {
        let decoded = match chars.next() {
            Some(end) if end == quote => break Some(text),
            Some('\\') => match chars.next() {
                Some('a') => Some('\u{7}'),
                Some('b') => Some('\u{8}'),
                Some('f') => Some('\u{c}'),
                Some('n') => Some('\n'),
                Some('r') => Some('\r'),
                Some('t') => Some('\t'),
                Some('v') => Some('\u{b}'),
                Some('u') => unicode_escape(chars, 4),
                Some('U') => unicode_escape(chars, 8),
                Some(same @ ('\\' | '\'' | '"')) => Some(same),
                _ => None,
            },
            other => other,
        };
        match decoded {
            Some(character) => text.push(character),
            None => break None,
        }
    };
    trace("quoted_string result", &result);
    result
}

/// Parse a list printed by `gsettings get`.
///
/// Parameters: `text` - a list such as `['a', 'b']` or `@as []`.
/// Returns: the entries, or `None` when the text is not a string list.
fn parse_list(text: &str) -> Option<Vec<String>> {
    trace("parse_list parameters", &text);
    let parse = || {
        let text = text.trim();
        let text = text.strip_prefix("@as ").unwrap_or(text).trim();
        let mut rest = text.strip_prefix('[')?.trim_start();
        let mut items = Vec::new();
        while let Some(quote @ ('\'' | '"')) = rest.chars().next() {
            let mut chars = rest[1..].chars();
            items.push(quoted_string(&mut chars, quote)?);
            rest = chars.as_str().trim_start();
            match rest.strip_prefix(',') {
                Some(next) => rest = next.trim_start(),
                None => break,
            }
        }
        (rest == "]").then_some(items)
    };
    let result = parse();
    trace("parse_list result", &result);
    result
}

/// Write a list in the form `gsettings set` accepts.
///
/// Parameters: `items` - list entries.
/// Returns: the list with double-quoted, escaped entries.
fn format_list(items: &[String]) -> String {
    trace("format_list parameters", &items);
    let quoted: Vec<String> = items
        .iter()
        .map(|item| {
            let mut text = String::from("\"");
            for character in item.chars() {
                match character {
                    '"' | '\\' => text.extend(['\\', character]),
                    c if c.is_control() => text.push_str(&format!("\\u{:04x}", c as u32)),
                    c => text.push(c),
                }
            }
            text + "\""
        })
        .collect();
    let result = format!("[{}]", quoted.join(", "));
    trace("format_list result", &result);
    result
}

/// Add an entry unless the list already has it.
///
/// Parameters: `current` - text printed by `gsettings get`; `name` - entry to add.
/// Returns: the updated list text, or `None` when `current` is not a string list.
fn append(current: &str, name: &str) -> Option<String> {
    trace("append parameters", &(current, name));
    let result = parse_list(current).map(|mut items| {
        if !items.iter().any(|item| item == name) {
            items.push(name.to_owned());
        }
        format_list(&items)
    });
    trace("append result", &result);
    result
}

/// Run the helper.
///
/// Parameters: none.
/// Returns: nothing; exits 2 on wrong usage and 1 on an unreadable list.
fn main() {
    trace("main parameters", &"none");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [current, name] = args.as_slice() else {
        eprintln!("Usage: enabled-extensions-append CURRENT_LIST NAME");
        std::process::exit(2);
    };
    let Some(updated) = append(current, name) else {
        eprintln!("enabled-extensions-append: not a string list: {current}");
        std::process::exit(1);
    };
    println!("{updated}");
    trace("main result", &());
}

#[cfg(test)]
mod tests {
    use super::append;

    /// Check that entries survive and the new one is added once.
    ///
    /// Parameters: none.
    /// Returns: nothing.
    #[test]
    fn appends_once_and_keeps_entries() {
        println!("parameters=none");
        for (current, expected) in [
            ("@as []", r#"["new"]"#),
            ("['a', 'b']", r#"["a", "b", "new"]"#),
            ("['new', 'b']\n", r#"["new", "b"]"#),
            (
                r#"["it's", 'say "x"\\']"#,
                r#"["it's", "say \"x\"\\", "new"]"#,
            ),
            (r"['\u00e4\n', 'ö',]", r#"["ä\u000a", "ö", "new"]"#),
        ] {
            assert_eq!(
                append(current, "new").as_deref(),
                Some(expected),
                "{current}"
            );
        }
        println!("()");
    }

    /// Check that malformed lists are rejected instead of being replaced.
    ///
    /// Parameters: none.
    /// Returns: nothing.
    #[test]
    fn rejects_malformed_lists() {
        println!("parameters=none");
        for current in [
            "",
            "nope",
            "['a'",
            "['a' 'b']",
            "['a]",
            "[1]",
            r"['\q']",
            "['a'] x",
            r"['\u12']",
            "[,]",
        ] {
            assert_eq!(append(current, "new"), None, "{current}");
        }
        println!("()");
    }
}
