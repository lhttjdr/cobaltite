//! Line ending configuration (`koopa.core.util.LineEndings`).
//!
//! Defines the possible line endings to be used when parsing. A line ending
//! is a sequence of characters; a set of choices is tried in order.
//!
//! In Java these could be set via the `koopa.lineEndings` system property;
//! here the environment variable `COBALTITE_LINE_ENDINGS` plays that role (read
//! once, on first use). Separate choices with a `,`, separate characters with
//! a `-`, and encode individual characters by their integer value. E.g.
//! `13-10,13,10`, which corresponds to `\r\n`, `\r` and `\n`.
//!
//! Line endings can also be "sticky" (the default): the first line ending
//! encountered is used for the remainder of the parse. This is toggled by the
//! `koopa.lineEndings.sticky` property in Java, and by the environment
//! variable `COBALTITE_LINE_ENDINGS_STICKY` here (`true`, case-insensitively,
//! means sticky; anything else means not sticky; unset means sticky).
//!
//! Note: as in Java, [`LineSplitter::new`](super::LineSplitter::new) uses the
//! [`defaults`], not the configured [`choices`]; it is the COBOL source
//! pipeline which asks for the [`choices`].

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// A line ending: the characters which make it up.
pub type LineEnding = Vec<char>;

const CHOICE_SEPARATOR: char = ',';
const BYTE_SEPARATOR: char = '-';

/// `\r\n`, `\r` and `\n`, in that order.
pub fn defaults() -> Vec<LineEnding> {
    vec![vec!['\r', '\n'], vec!['\r'], vec!['\n']]
}

fn choices_cell() -> &'static Mutex<Vec<LineEnding>> {
    static CHOICES: OnceLock<Mutex<Vec<LineEnding>>> = OnceLock::new();
    CHOICES.get_or_init(|| {
        let decoded = std::env::var("COBALTITE_LINE_ENDINGS").ok().and_then(|d| decode_choices(&d));
        Mutex::new(decoded.unwrap_or_else(defaults))
    })
}

fn sticky_cell() -> &'static AtomicBool {
    static STICKY: OnceLock<AtomicBool> = OnceLock::new();
    STICKY.get_or_init(|| {
        let value = std::env::var("COBALTITE_LINE_ENDINGS_STICKY").unwrap_or_else(|_| "true".to_string());
        AtomicBool::new(value.eq_ignore_ascii_case("true"))
    })
}

/// The configured line endings, or the [`defaults`] if none were set.
pub fn choices() -> Vec<LineEnding> {
    choices_cell().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Sets the choices from a definition such as `13-10,13,10`. An invalid
/// definition resets the choices to the [`defaults`] (as in Java).
pub fn set_choices(definition: &str) {
    set_choice_list(decode_choices(definition));
}

/// Sets the choices directly; `None` means the [`defaults`].
pub fn set_choice_list(choices: Option<Vec<LineEnding>>) {
    *choices_cell().lock().unwrap_or_else(|e| e.into_inner()) = choices.unwrap_or_else(defaults);
}

/// Whether a definition is valid, i.e. matches `\d+(-\d+)*(,\d+(-\d+)*)*`.
pub fn is_valid_definition(value: &str) -> bool {
    value.split(CHOICE_SEPARATOR).all(|choice| {
        choice
            .split(BYTE_SEPARATOR)
            .all(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()))
    })
}

pub fn encode_choices(choices: &[LineEnding]) -> String {
    let mut sb = String::new();
    for choice in choices {
        if !sb.is_empty() {
            sb.push(CHOICE_SEPARATOR);
        }
        sb.push_str(&encode_line_ending(choice));
    }
    sb
}

pub fn encode_line_ending(characters: &[char]) -> String {
    let mut sb = String::new();
    for c in characters {
        if !sb.is_empty() {
            sb.push(BYTE_SEPARATOR);
        }
        sb.push_str(&(*c as u32).to_string());
    }
    sb
}

/// Decodes a definition. Each number is truncated to a byte, and the bytes
/// of each choice are decoded with the configured source encoding (see
/// [`crate::util::decode_bytes`]), exactly as Java does. Returns `None` for
/// invalid definitions (Java would throw for numbers which do not fit a
/// `long`; here those also yield `None`).
pub fn decode_choices(definition: &str) -> Option<Vec<LineEnding>> {
    if !is_valid_definition(definition) {
        return None;
    }
    let mut decoded = Vec::new();
    for choice in definition.split(CHOICE_SEPARATOR) {
        let mut bytes = Vec::new();
        for b in choice.split(BYTE_SEPARATOR) {
            let value: i64 = b.parse().ok()?;
            bytes.push(value as u8);
        }
        decoded.push(crate::util::decode_bytes(&bytes).chars().collect());
    }
    Some(decoded)
}

/// Whether line endings are sticky (default: true).
pub fn are_sticky() -> bool {
    sticky_cell().load(Ordering::Relaxed)
}

pub fn set_sticky(sticky: bool) {
    sticky_cell().store(sticky, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode() {
        assert_eq!(encode_choices(&defaults()), "13-10,13,10");
        assert_eq!(decode_choices("13-10,13,10"), Some(defaults()));
        assert_eq!(decode_choices("10,269"), Some(vec![vec!['\n'], vec!['\r']]));
        assert_eq!(encode_line_ending(&['\u{3000}']), "12288");
    }

    #[test]
    fn validity() {
        assert!(is_valid_definition("13-10,13,10"));
        assert!(is_valid_definition("10"));
        assert!(!is_valid_definition(""));
        assert!(!is_valid_definition("13-"));
        assert!(!is_valid_definition(",13"));
        assert!(!is_valid_definition("13,"));
        assert!(!is_valid_definition("a"));
        assert!(!is_valid_definition("13 10"));
        assert_eq!(decode_choices("13--10"), None);
    }
}
