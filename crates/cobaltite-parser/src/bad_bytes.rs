//! Bytes of a source, a copybook or a member which are no character of the encoding in which it
//! is read (`--encoding`, or `encoding` of the project). The reader puts one U+FFFD in their place
//! and the parser reads that, as Koopa did (`InputStreamReader`), so the text and the raw tree stay
//! as they were; these are the messages which name the bytes, placed where the parser has the U+FFFD.
//!
//! A program with such bytes is not executed: Cobaltite does not know what they stand for. Parsing
//! and checking only warn, in every dialect.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_cobol::CobolProject;
use cobaltite_core::data::tokens;
use cobaltite_core::sources::{line_endings, LineSplitter, Source};
use cobaltite_core::util::BadSourceBytes;
use cobaltite_core::{Data, Tag, TokenRef};
use cobaltite_grammars::dialects::Dialect;

/// The bad bytes which the members of a source (copybooks, -INC, EXEC SQL INCLUDE) have, each
/// file told once however often it is included.
#[derive(Default)]
pub(crate) struct MemberBytes {
    told: HashSet<PathBuf>,
    pub(crate) found: Vec<(Option<TokenRef>, String)>,
}

impl MemberBytes {
    /// Reads a member as [`cobaltite_core::util::read_source_file_with`] does, to the same text,
    /// and notes its bad bytes, placed as the splitter of the member, with the columns of
    /// [`crate::tokens::columns_for`] and the line endings of [`line_endings::choices`], places them.
    pub(crate) fn read(&mut self, file: &Path, cuts_ctrl_z: bool, project: &Rc<dyn CobolProject>, dialect: Option<Dialect>) -> std::io::Result<String> {
        let (text, bad) = cobaltite_core::util::read_source_file_checked(file, cuts_ctrl_z)?;
        if !bad.is_empty() && self.told.insert(file.to_path_buf()) {
            let columns = crate::tokens::columns_for(project, Some(file), dialect);
            let splitter = LineSplitter::for_file(file, &text, line_endings::choices()).with_column_rule(columns);
            let placed = placed(splitter, &text, &bad);
            // Without a token, which cannot be, the message names the member itself.
            self.found.extend(placed.into_iter().map(|(token, text)| match token {
                Some(_) => (token, text),
                None => (None, format!("{}: {text}", file.display())),
            }));
        }
        Ok(text)
    }
}

/// The encoding in which the reader read, by the name that was given. An unknown name is never
/// taken as if it had been used (the reader falls back to UTF-8 for it), but setting one fails before.
pub fn encoding_read() -> String {
    match cobaltite_core::util::source_encoding() {
        Some(e) if !e.trim().is_empty() => match cobaltite_core::util::check_encoding(&e) {
            Ok(()) => e.trim().to_string(),
            Err(_) => format!("UTF-8, in which the encoding {} that is not known is read", e.trim()),
        },
        _ => "UTF-8".to_string(),
    }
}

/// The text of the message for bad bytes, without their place.
pub fn message(bad: &BadSourceBytes, encoding: &str) -> String {
    format!(
        "bytes X'{}' are no character of {encoding}, the encoding of the sources (--encoding, or `encoding` of the project)",
        bad.bad.hex()
    )
}

/// Whether a message of the parser is one of [`message`]: for the ID which `--json` gives it.
pub fn is_message(text: &str) -> bool {
    text.contains("bytes X'") && text.contains("' are no character of ") && text.ends_with(", the encoding of the sources (--encoding, or `encoding` of the project)")
}

/// The messages for the bad bytes of `text`, each with a token of one character: its U+FFFD, at
/// the line and column which `splitter` gives it. `splitter` is to read `text` as the parser reads
/// it (the same line endings and column rule), so that the line and column are those of the
/// parser's other messages. Bad bytes which it does not reach, which cannot be, are told without
/// a token, by the line and the character in the line of the reader.
pub fn placed(mut splitter: LineSplitter, text: &str, bad: &[BadSourceBytes]) -> Vec<(Option<TokenRef>, String)> {
    if bad.is_empty() {
        return Vec::new();
    }
    let encoding = encoding_read();
    let indexes = char_indexes(text, bad);
    let mut tokens_at: Vec<Option<TokenRef>> = vec![None; bad.len()];
    let mut wanted: Vec<(usize, usize)> = indexes.iter().enumerate().filter_map(|(i, at)| at.map(|at| (at, i))).collect();
    wanted.sort_unstable();
    let mut next = 0;
    while next < wanted.len() {
        let Some(d) = splitter.next() else { break };
        let Data::Token(t) = d else { continue };
        if t.has_tag(Tag::END_OF_LINE) {
            continue;
        }
        let from = usize::try_from(t.start().position_in_file - 1).unwrap_or(0);
        let length = t.text().chars().count();
        while next < wanted.len() && wanted[next].0 < from + length {
            let (at, i) = wanted[next];
            if at >= from && t.text().chars().nth(at - from) == Some('\u{FFFD}') {
                tokens_at[i] = Some(tokens::subtoken(&t, at - from, at - from + 1));
            }
            next += 1;
        }
    }
    bad.iter()
        .zip(tokens_at)
        .map(|(b, token)| match token {
            Some(t) => (Some(t), message(b, &encoding)),
            None => (None, format!("line {}, character {}: {}", b.line, b.column, message(b, &encoding))),
        })
        .collect()
}

/// The index in `text`, in characters from 0, of the U+FFFD of each bad sequence, from the line
/// and column of [`cobaltite_core::util::read_source_file_checked`]: its lines end with `\r\n`,
/// `\r` or `\n`, and its columns count characters from 1.
fn char_indexes(text: &str, bad: &[BadSourceBytes]) -> Vec<Option<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let mut starts = vec![0];
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\r' if chars.get(i + 1) == Some(&'\n') => {
                i += 2;
                starts.push(i);
            }
            '\r' | '\n' => {
                i += 1;
                starts.push(i);
            }
            _ => i += 1,
        }
    }
    bad.iter()
        .map(|b| {
            let at = starts.get(b.line.checked_sub(1)?)? + b.column.checked_sub(1)?;
            (chars.get(at) == Some(&'\u{FFFD}')).then_some(at)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::util::BadBytes;

    fn bad(line: usize, column: usize) -> BadSourceBytes {
        BadSourceBytes { line, column, bad: BadBytes { offset: 0, bytes: vec![0x81] } }
    }

    #[test]
    fn indexes_follow_the_lines_of_the_reader() {
        let text = "ab\r\nc\u{FFFD}\rd\ne\u{FFFD}";
        assert_eq!(char_indexes(text, &[bad(2, 2), bad(4, 2)]), vec![Some(5), Some(10)]);
        // Not a U+FFFD there: not placed.
        assert_eq!(char_indexes(text, &[bad(1, 1), bad(9, 1)]), vec![None, None]);
    }

    #[test]
    fn placed_where_the_splitter_has_the_character() {
        let text = "       A.\n      \u{FFFD}X\n";
        let splitter = LineSplitter::with_line_endings(None, text, cobaltite_core::sources::line_endings::defaults());
        let found = placed(splitter, text, &[bad(2, 7)]);
        let (token, message) = &found[0];
        let token = token.as_ref().expect("a token");
        assert_eq!((token.start().linenumber, token.start().position_in_line, token.text()), (2, 7, "\u{FFFD}"));
        assert!(message.starts_with("bytes X'81' are no character of "), "{message}");
    }
}
