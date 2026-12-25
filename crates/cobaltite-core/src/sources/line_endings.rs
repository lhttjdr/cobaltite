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
//!   points USR001 (Micro Focus) and USR002 of the registry of behaviour no manual settles decides it
//!   (`cobaltite_ir::line_endings`).
//! - GnuCOBOL 3.2, measured: LF and CR LF end a line in either kind of file;
//!   a lone CR does not, and a file of CRs only is one line. That is the reading
//!   here.
//! - Micro Focus: under SOURCEFORMAT"TERMINAL" a CR or a new-line ends a line
//!   (GUID-69AC447D); that format is refused as not read. For its other formats,
//!   where no page speaks, USR001 accepted with `unguaranteed` reads a lone CR
//!   as the end of a line too, as that page does ([`set_thread_cr_ends_lines`]).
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
/// [`choices`] unless `COBALTITE_LINE_ENDINGS` gives others. With
/// [`set_thread_cr_ends_lines`], `\r\n`, `\r` and `\n` ([`cobol_source_with`]).
pub fn cobol_source() -> Vec<LineEnding> {
    cobol_source_with(CR_ENDS_LINES.with(|c| c.get()))
}

/// The line endings of COBOL source: `\r\n` and `\n`; with `cr_ends_lines` also a lone `\r`, after
/// `\r\n` so that CR LF stays one ending. That is the reading of Micro Focus which USR001 accepts
/// with `unguaranteed`: the nearest page, that of SOURCEFORMAT"TERMINAL", ends a line "when a
/// carriage-return or new-line is found" (GUID-69AC447D).
pub fn cobol_source_with(cr_ends_lines: bool) -> Vec<LineEnding> {
    match cr_ends_lines {
        true => vec![vec!['\r', '\n'], vec!['\r'], vec!['\n']],
        false => vec![vec!['\r', '\n'], vec!['\n']],
    }
}

thread_local! {
    /// Whether a lone CR ends a line of the source being read on this thread ([`set_thread_cr_ends_lines`]).
    static CR_ENDS_LINES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a lone CR ends a line of COBOL source too ([`cobol_source_with`]) in what this thread reads
/// from now on: the dialect of a parse says so (`Dialect::cr_ends_lines`, a dialect of Micro Focus whose
/// USR001 is accepted), and the reader and the parser set it from it before they read a file, as they
/// set its encoding, so that files of other dialects read on other threads keep theirs.
/// `COBALTITE_LINE_ENDINGS` still wins.
pub fn set_thread_cr_ends_lines(on: bool) {
    CR_ENDS_LINES.with(|c| c.set(on));
}

/// Whether a lone CR ends a line in what this thread reads: [`set_thread_cr_ends_lines`], unless
/// `COBALTITE_LINE_ENDINGS` gives the line endings.
pub fn cr_ends_lines() -> bool {
    !are_given() && CR_ENDS_LINES.with(|c| c.get())
}

/// Whether `COBALTITE_LINE_ENDINGS` or [`set_choices`] gave the line endings: then they are what is read,
/// and how a dialect reads is not asked.
pub fn are_given() -> bool {
    choices_cell().lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// The choices set by `COBALTITE_LINE_ENDINGS` or [`set_choices`]; `None` for [`cobol_source`].
fn choices_cell() -> &'static Mutex<Option<Vec<LineEnding>>> {
    static CHOICES: OnceLock<Mutex<Option<Vec<LineEnding>>>> = OnceLock::new();
    CHOICES.get_or_init(|| Mutex::new(std::env::var("COBALTITE_LINE_ENDINGS").ok().and_then(|d| decode_choices(&d))))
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
    choices_cell().lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(cobol_source)
}

/// Sets the choices from a definition such as `13-10,13,10`. An invalid
/// definition resets the choices to [`cobol_source`] (Java: to its defaults).
pub fn set_choices(definition: &str) {
    set_choice_list(decode_choices(definition));
}

/// Sets the choices directly; `None` means [`cobol_source`].
pub fn set_choice_list(choices: Option<Vec<LineEnding>>) {
    *choices_cell().lock().unwrap_or_else(|e| e.into_inner()) = choices;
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
    source_endings_with(text, &choices(), are_sticky_in_source())
}

/// As [`source_endings`], for a file read with a lone CR ending a line or not (`Dialect::cr_ends_lines`), not as this
/// thread was last set: for those who do not count lines on the thread of the parse, as the language server
/// (T0429). `COBALTITE_LINE_ENDINGS` still wins.
pub fn source_endings_for(text: &[char], cr_ends_lines: bool) -> Vec<(usize, usize)> {
    let choices = choices_cell().lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| cobol_source_with(cr_ends_lines));
    source_endings_with(text, &choices, are_sticky_in_source())
}

/// As [`source_endings`], with the line endings `choices`, sticky or not.
pub fn source_endings_with(text: &[char], choices: &[LineEnding], sticky: bool) -> Vec<(usize, usize)> {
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
    /// The first lone CR which ends a line, where a lone CR ends one ([`cr_ends_lines`]): its line and its place in
    /// it, from 1. Then even a file of CRs only is read as the policy chose (USR001).
    pub cr_ending: Option<(i32, i32)>,
}

impl Mixed {
    pub fn is_mixed(&self) -> bool {
        self.other_ending.is_some() || self.lone_cr.is_some() || self.cr_ending.is_some()
    }
}

/// Whether the lines of a source end in more than one way, or a CR ends none ([`Mixed`]).
pub fn mixed_in(text: &str) -> Mixed {
    mixed_in_with(text, &choices(), are_sticky_in_source())
}

/// As [`mixed_in`], with the line endings `choices`, sticky or not.
pub fn mixed_in_with(text: &str, choices: &[LineEnding], sticky: bool) -> Mixed {
    let chars: Vec<char> = text.chars().collect();
    let endings = source_endings_with(&chars, choices, sticky);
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
        if mixed.cr_ending.is_none() && chars[at..at + len] == ['\r'] {
            mixed.cr_ending = Some((line, (at - start + 1) as i32));
        }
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
    /// measured; for dialects but Micro Focus the reading which USR002 accepts with `unguaranteed`). Unless `COBALTITE_LINE_ENDINGS` or `COBALTITE_LINE_ENDINGS_STICKY` say otherwise, which the
    /// tests do not set.
    #[test]
    fn cobol_source_ends_lines_at_lf_and_cr_lf_usr002() {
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
    /// the first other ending and of the first lone CR as the tokens count them (USR001, USR002).
    #[test]
    fn mixed_endings_and_lone_cr_are_found_usr001() {
        for same in ["", "a", "a\r\nb\r\n", "a\nb\n", "a\nb"] {
            assert!(!mixed_in(same).is_mixed(), "{same:?}");
        }
        assert_eq!(mixed_in("ab\r\ncd\nef\r\n"), Mixed { other_ending: Some((2, 3)), lone_cr: None, cr_ending: None });
        assert_eq!(mixed_in("ab\ncd\r\n"), Mixed { other_ending: Some((2, 3)), lone_cr: None, cr_ending: None });
        let cr = |line, column, text_after| Some(LoneCr { line, column, text_after });
        assert_eq!(mixed_in("ab\r\n* c\r   d\r\n"), Mixed { other_ending: None, lone_cr: cr(2, 4, true), cr_ending: None });
        assert_eq!(mixed_in("ab\r  \r\n"), Mixed { other_ending: None, lone_cr: cr(1, 3, false), cr_ending: None });
        assert_eq!(mixed_in("a\rb\r"), Mixed { other_ending: None, lone_cr: cr(1, 2, true), cr_ending: None });
        assert_eq!(source_endings(&"a\r\nb\nc".chars().collect::<Vec<_>>()), [(1, 2), (4, 1)]);
    }

    /// Micro Focus with USR001 accepted: a lone CR ends a line too, as the nearest page, that of
    /// SOURCEFORMAT"TERMINAL", says (GUID-69AC447D); CR LF stays one ending. A file of CRs only ends
    /// its lines alike, but as the policy chose, so it is decided too, at its first CR (`cr_ending`).
    #[test]
    fn micro_focus_ends_lines_at_a_lone_cr_guid_69ac447d() {
        let mf = cobol_source_with(true);
        assert_eq!(encode_choices(&mf), "13-10,13,10");
        assert_eq!(cobol_source_with(false), cobol_source());
        let chars = |s: &str| s.chars().collect::<Vec<_>>();
        assert_eq!(source_endings_with(&chars("a\r\nb\rc\nd"), &mf, false), [(1, 2), (4, 1), (6, 1)]);
        // A file of CRs only ends all its lines alike, but as the policy chose: decided by USR001 too.
        assert_eq!(mixed_in_with("a\rb\r", &mf, false), Mixed { other_ending: None, lone_cr: None, cr_ending: Some((1, 2)) });
        assert_eq!(mixed_in_with("a\r\nb\n", &mf, false), Mixed { other_ending: Some((2, 2)), lone_cr: None, cr_ending: None });
        assert_eq!(mixed_in_with("ab\r\n* c\r   d\r\n", &mf, false), Mixed { other_ending: Some((2, 4)), lone_cr: None, cr_ending: Some((2, 4)) });
    }
}
