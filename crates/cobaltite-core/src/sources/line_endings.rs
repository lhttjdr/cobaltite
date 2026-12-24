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
//! Line endings can also be "sticky": the first line ending encountered is
//! used for the remainder of the parse. This is toggled by the
//! `koopa.lineEndings.sticky` property in Java, and by the environment variable
//! `COBALTITE_LINE_ENDINGS_STICKY` here (`true`, case-insensitively, means
//! sticky; anything else means not sticky). Unset, it means sticky for the
//! sources of Koopa, such as the tokens of the grammars ([`are_sticky`], the
//! default of Java), and not sticky for COBOL source ([`are_sticky_in_source`]).
//!
//! COBOL source is read with [`cobol_source`], not sticky (T0411): each line
//! ends at a line feed, with or without a carriage return before it, and a
//! lone CR ends none. Sticky line endings took a lone LF in a file which began
//! with CR LF as part of the line, so the lines after it were numbered one
//! short and a comment line took the next line with it.
//! - A file whose lines all end in CR LF, or all in LF, reads the same either
//!   way. Which lines a file with both, or with a lone CR, has, no compiler
//!   page of a dialect but GnuCOBOL settles (ISO/IEC FCD 1989:2001, 6 rule 1c,
//!   leaves lines to the implementor; the search: docs/evidence/README.md,
//!   "The line endings of a source"). [`mixed_in`] finds such a file, and the
//!   point USR001 of the registry of behaviour no manual settles decides it
//!   (`cobaltite_ir::line_endings`).
//! - GnuCOBOL 3.2, measured: LF and CR LF end a line in either kind of file;
//!   a lone CR does not, and a file of CRs only is one line. That is the reading
//!   here.
//!
//! Note: as in Java, [`LineSplitter::new`](super::LineSplitter::new) uses the
//! [`defaults`], not the configured [`choices`]; it is the COBOL source
//! pipeline which asks for the [`choices`].

use std::sync::{Mutex, OnceLock};

/// A line ending: the characters which make it up.
pub type LineEnding = Vec<char>;

const CHOICE_SEPARATOR: char = ',';
const BYTE_SEPARATOR: char = '-';

/// `\r\n`, `\r` and `\n`, in that order: the defaults of Koopa, which
/// [`LineSplitter::new`](super::LineSplitter::new) keeps.
pub fn defaults() -> Vec<LineEnding> {
    vec![vec!['\r', '\n'], vec!['\r'], vec!['\n']]
}

/// `\r\n` and `\n`: the line endings of COBOL source (see the module), and the
/// [`choices`] unless `COBALTITE_LINE_ENDINGS` gives others.
pub fn cobol_source() -> Vec<LineEnding> {
    vec![vec!['\r', '\n'], vec!['\n']]
}

fn choices_cell() -> &'static Mutex<Vec<LineEnding>> {
    static CHOICES: OnceLock<Mutex<Vec<LineEnding>>> = OnceLock::new();
    CHOICES.get_or_init(|| {
        let decoded = std::env::var("COBALTITE_LINE_ENDINGS").ok().and_then(|d| decode_choices(&d));
        Mutex::new(decoded.unwrap_or_else(cobol_source))
    })
}

/// The stickiness set by `COBALTITE_LINE_ENDINGS_STICKY` or [`set_sticky`]; `None` while neither did.
fn sticky_cell() -> &'static Mutex<Option<bool>> {
    static STICKY: OnceLock<Mutex<Option<bool>>> = OnceLock::new();
    STICKY.get_or_init(|| Mutex::new(std::env::var("COBALTITE_LINE_ENDINGS_STICKY").ok().map(|v| v.eq_ignore_ascii_case("true"))))
}

fn sticky_set() -> Option<bool> {
    *sticky_cell().lock().unwrap_or_else(|e| e.into_inner())
}

/// The configured line endings, or [`cobol_source`] if none were set.
pub fn choices() -> Vec<LineEnding> {
    choices_cell().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Sets the choices from a definition such as `13-10,13,10`. An invalid
/// definition resets the choices to [`cobol_source`] (Java: to its defaults).
pub fn set_choices(definition: &str) {
    set_choice_list(decode_choices(definition));
}

/// Sets the choices directly; `None` means [`cobol_source`].
pub fn set_choice_list(choices: Option<Vec<LineEnding>>) {
    *choices_cell().lock().unwrap_or_else(|e| e.into_inner()) = choices.unwrap_or_else(cobol_source);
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

/// Whether line endings are sticky in the sources of Koopa (default: true, as in Java).
pub fn are_sticky() -> bool {
    sticky_set().unwrap_or(true)
}

/// Whether line endings are sticky in COBOL source (default: false, see the module).
pub fn are_sticky_in_source() -> bool {
    sticky_set().unwrap_or(false)
}

/// Sets the stickiness of both.
pub fn set_sticky(sticky: bool) {
    *sticky_cell().lock().unwrap_or_else(|e| e.into_inner()) = Some(sticky);
}

/// The line endings of COBOL source in a text, as [`LineSplitter::for_source`](super::LineSplitter::for_source)
/// finds them with the configured [`choices`] and [`are_sticky_in_source`]: the index of each, in characters from
/// 0, and its length. So the places of what the reader finds count lines as the tokens do.
pub fn source_endings(text: &[char]) -> Vec<(usize, usize)> {
    let choices = choices();
    let sticky = are_sticky_in_source();
    let mut detected: Option<usize> = None;
    let mut found = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let at = |e: &LineEnding| !e.is_empty() && text[i..].starts_with(e);
        let matched = match (detected, sticky) {
            (Some(d), true) => at(&choices[d]).then_some(d),
            _ => choices.iter().position(at),
        };
        match matched {
            Some(k) => {
                if sticky {
                    detected = Some(k);
                }
                found.push((i, choices[k].len()));
                i += choices[k].len();
            }
            None => i += 1,
        }
    }
    found
}

/// A lone CR of a source: one which ends no line ([`source_endings`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoneCr {
    /// Its line and its place in the line, from 1, as the tokens count them.
    pub line: i32,
    pub column: i32,
    /// Whether characters other than spaces follow it on its line: text which an editor which ends
    /// a line at a CR shows on a line of its own.
    pub text_after: bool,
}

/// How the lines of a source end, where not all in the same way (T0411): what no page settles for a
/// dialect but GnuCOBOL (see the module).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mixed {
    /// The first line whose ending is not that of the first line: its line and the place of the
    /// ending in it, from 1.
    pub other_ending: Option<(i32, i32)>,
    /// The first lone CR.
    pub lone_cr: Option<LoneCr>,
}

impl Mixed {
    pub fn is_mixed(&self) -> bool {
        self.other_ending.is_some() || self.lone_cr.is_some()
    }
}

/// Whether the lines of a source end in more than one way, or a CR ends none ([`Mixed`]).
pub fn mixed_in(text: &str) -> Mixed {
    let chars: Vec<char> = text.chars().collect();
    let endings = source_endings(&chars);
    let mut mixed = Mixed::default();
    let (mut start, mut line) = (0, 1);
    let first = endings.first().map(|&(at, len)| &chars[at..at + len]);
    let mut next = endings.iter().peekable();
    while start <= chars.len() {
        let end = next.peek().map_or(chars.len(), |&&(at, _)| at);
        if mixed.lone_cr.is_none() {
            if let Some(cr) = (start..end).find(|&i| chars[i] == '\r') {
                let text_after = chars[cr + 1..end].iter().any(|c| !c.is_whitespace());
                mixed.lone_cr = Some(LoneCr { line, column: (cr - start + 1) as i32, text_after });
            }
        }
        let Some(&(at, len)) = next.next() else { break };
        if mixed.other_ending.is_none() && Some(&chars[at..at + len]) != first {
            mixed.other_ending = Some((line, (at - start + 1) as i32));
        }
        start = at + len;
        line += 1;
    }
    mixed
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

    fn lines_of(text: &str) -> Vec<(i32, String)> {
        use crate::data::{Data, Tag};
        use crate::sources::{LineSplitter, Source};
        let mut s = LineSplitter::for_source(None, text);
        std::iter::from_fn(|| s.next())
            .filter_map(|d| match d {
                Data::Token(t) if !t.has_tag(Tag::END_OF_LINE) => Some((t.start().linenumber, t.text().to_string())),
                _ => None,
            })
            .collect()
    }

    /// COBOL source ends a line at LF and at CR LF, in any mix, and not at a lone CR (T0411: GnuCOBOL 3.2
    /// measured; for other dialects the reading which USR001 accepts with `unguaranteed`). Unless `COBALTITE_LINE_ENDINGS` or `COBALTITE_LINE_ENDINGS_STICKY` say otherwise, which the
    /// tests do not set.
    #[test]
    fn cobol_source_ends_lines_at_lf_and_cr_lf_usr001() {
        assert_eq!(cobol_source(), vec![vec!['\r', '\n'], vec!['\n']]);
        assert_eq!(encode_choices(&cobol_source()), "13-10,10");
        assert_eq!(choices(), cobol_source());
        assert!(!are_sticky_in_source());
        // Koopa's own sources stay sticky, as in Java.
        assert!(are_sticky());
        let line = |n: i32, s: &str| (n, s.to_string());
        // Windows first, then a UNIX line.
        assert_eq!(lines_of("a\r\nb\nc\r\nd"), [line(1, "a"), line(2, "b"), line(3, "c"), line(4, "d")]);
        // UNIX first, then a Windows line: no CR is left in the line.
        assert_eq!(lines_of("a\nb\r\nc\n"), [line(1, "a"), line(2, "b"), line(3, "c")]);
        // A lone CR is a character of its line.
        assert_eq!(lines_of("a\r\nb\rc\r\nd"), [line(1, "a"), line(2, "b\rc"), line(3, "d")]);
        assert_eq!(lines_of("a\rb\r"), [line(1, "a\rb\r")]);
    }

    /// A source whose lines all end alike is not mixed; one with both endings, or a lone CR, is, with the place of
    /// the first other ending and of the first lone CR as the tokens count them (USR001).
    #[test]
    fn mixed_endings_and_lone_cr_are_found_usr001() {
        for same in ["", "a", "a\r\nb\r\n", "a\nb\n", "a\nb"] {
            assert!(!mixed_in(same).is_mixed(), "{same:?}");
        }
        assert_eq!(mixed_in("ab\r\ncd\nef\r\n"), Mixed { other_ending: Some((2, 3)), lone_cr: None });
        assert_eq!(mixed_in("ab\ncd\r\n"), Mixed { other_ending: Some((2, 3)), lone_cr: None });
        let cr = |line, column, text_after| Some(LoneCr { line, column, text_after });
        assert_eq!(mixed_in("ab\r\n* c\r   d\r\n"), Mixed { other_ending: None, lone_cr: cr(2, 4, true) });
        assert_eq!(mixed_in("ab\r  \r\n"), Mixed { other_ending: None, lone_cr: cr(1, 3, false) });
        assert_eq!(mixed_in("a\rb\r"), Mixed { other_ending: None, lone_cr: cr(1, 2, true) });
        assert_eq!(source_endings(&"a\r\nb\nc".chars().collect::<Vec<_>>()), [(1, 2), (4, 1)]);
    }
}
