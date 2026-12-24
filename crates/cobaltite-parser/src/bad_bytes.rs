//! Bytes of a source, a copybook or a member which are no character of the encoding in which it
//! is read (`--encoding`, or `encoding` of the project). The reader puts one U+FFFD in their place
//! and the parser reads that, as Koopa did (`InputStreamReader`), so the text and the raw tree stay
//! as they were; these are the messages which name the bytes, placed where the parser has the U+FFFD.
//!
//! A program with such bytes in its program text is not executed: Cobaltite does not know what they
//! stand for. In a comment line, an inline comment, a comment entry, or the sequence number or
//! identification area they cannot change what runs, and are only a warning (the PM's decision of
//! 2026-12-23: old code often has garbled comments). Parsing and checking only warn. In every dialect.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_cobol::util::OwnEncoding;
use cobaltite_cobol::CobolProject;
use cobaltite_core::data::tokens;
use cobaltite_core::sources::{canonical_name, line_endings, LineSplitter, Source, SourceBytes, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::Position;
use cobaltite_core::util::BadSourceBytes;
use cobaltite_core::{Data, Tag, TokenRef};
use cobaltite_grammars::dialects::Dialect;

/// The bad bytes which the members of a source (copybooks, -INC, EXEC SQL INCLUDE) have, each
/// file told once however often it is included; and the codes of their characters which the
/// encoding has more than one code for.
#[derive(Default)]
pub(crate) struct MemberBytes {
    told: HashSet<PathBuf>,
    pub(crate) found: Vec<(Option<TokenRef>, String)>,
    /// By the names which the splitters of the members give their positions
    /// ([`LineSplitter::for_file`]), each in the encoding the member was read in. Shared with the
    /// replacing phrases, which compare codes.
    pub(crate) codes: SharedCodes,
}

/// The codes of the files of one parse, the source and the members read so far, shared by the
/// stages which read the members and the phrases of COPY REPLACING and REPLACE, which compare the
/// codes of what they match (two codes are two characters, T0281). A member is read before its
/// first token comes, so its codes are there when a phrase meets its words.
pub type SharedCodes = Rc<RefCell<SourceBytes>>;

impl MemberBytes {
    /// Reads a member as [`cobaltite_core::util::read_source_file_with`] does, to the same text,
    /// and notes its bad bytes, placed as the splitter of the member, with the columns of
    /// [`crate::tokens::columns_for`] and the line endings of [`line_endings::choices`], places them.
    /// A member with an encoding of its own (`[[override]]` of a project, [`cobaltite_cobol::util::file_encoding`])
    /// is read in it. Notes also the codes of its characters with more than one, every member.
    pub(crate) fn read(&mut self, file: &Path, cuts_ctrl_z: bool, project: &Rc<dyn CobolProject>, dialect: Option<Dialect>) -> std::io::Result<String> {
        let _own = InOwnEncoding::enter_to_read(file).map_err(std::io::Error::other)?;
        let (text, read) = cobaltite_core::util::read_source_file_checked(file, cuts_ctrl_z)?;
        let bad = read.bad;
        // A byte order mark of UTF-8, which the reader found, gives the member UTF-8 (GUID-8D8BB85B): its bad
        // bytes are told, and its columns counted, in that.
        let _marked = InOwnEncoding::enter(Some(file)).map_err(std::io::Error::other)?;
        self.codes.borrow_mut().add(Some(&canonical_name(file)), read.codes);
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

/// While it lives, this thread parses a program file which began with the byte order mark of UTF-8 as a program in
/// UTF-8: the mark overrides SOURCE-ENCODING for the file (GUID-8D8BB85B of Visual COBOL 11.0), whose literals are so
/// UTF-8, while its copybooks without the mark are still read in the encoding of the sources, as files of an
/// encoding of their own ([`cobaltite_cobol::util::OwnEncoding::OfTheSources`]). Nothing where the file was not read
/// with the mark ([`cobaltite_core::util::was_read_with_byte_order_mark`]) or the sources are UTF-8 anyway.
pub struct MarkedProgram(Option<(Option<String>, Option<String>)>);

impl MarkedProgram {
    pub fn enter(file: Option<&Path>) -> MarkedProgram {
        let source = cobaltite_core::util::source_encoding();
        if !file.is_some_and(cobaltite_core::util::was_read_with_byte_order_mark) || cobaltite_core::util::is_utf8(source.as_deref()) {
            return MarkedProgram(None);
        }
        let before = cobaltite_core::util::thread_source_encoding();
        // UTF-8 is known.
        let _ = cobaltite_core::util::set_thread_source_encoding(Some("UTF-8"));
        let members = cobaltite_cobol::util::set_thread_members_encoding(source);
        MarkedProgram(Some((before, members)))
    }
}

impl Drop for MarkedProgram {
    fn drop(&mut self) {
        if let Some((before, members)) = self.0.take() {
            // It was set before, so it is known.
            let _ = cobaltite_core::util::set_thread_source_encoding(before.as_deref());
            cobaltite_cobol::util::set_thread_members_encoding(members);
        }
    }
}

/// While it lives, this thread reads in the encoding which a file has of its own
/// ([`cobaltite_cobol::util::own_file_encoding`]), if it has one; then in that which it had.
pub(crate) struct InOwnEncoding(Option<Option<String>>);

impl InOwnEncoding {
    pub(crate) fn enter(file: Option<&Path>) -> Result<InOwnEncoding, String> {
        Self::enter_in(file, file.and_then(|f| cobaltite_cobol::util::own_file_encoding(Some(&f.to_string_lossy()))))
    }

    /// As [`InOwnEncoding::enter`], in the encoding which the project gives the file
    /// ([`cobaltite_cobol::util::project_file_encoding`]), whatever byte order mark it had when it was read
    /// before: to read it, where the reader finds the mark it has now.
    pub(crate) fn enter_to_read(file: &Path) -> Result<InOwnEncoding, String> {
        Self::enter_in(Some(file), cobaltite_cobol::util::project_file_encoding(Some(&file.to_string_lossy())))
    }

    fn enter_in(file: Option<&Path>, own: Option<String>) -> Result<InOwnEncoding, String> {
        let Some(own) = own else {
            return Ok(InOwnEncoding(None));
        };
        let before = cobaltite_core::util::thread_source_encoding();
        cobaltite_core::util::set_thread_source_encoding(Some(&own)).map_err(|e| format!("{}: {e}", file.map(|f| f.display().to_string()).unwrap_or_default()))?;
        Ok(InOwnEncoding(Some(before)))
    }
}

impl Drop for InOwnEncoding {
    fn drop(&mut self) {
        if let Some(before) = self.0.take() {
            // It was set before, so it is known.
            let _ = cobaltite_core::util::set_thread_source_encoding(before.as_deref());
        }
    }
}

/// The encoding in which the reader read, by the name that was given. Setting an unknown name fails, and
/// the reader refuses one of COBALTITE_ENCODING (T0308); where text was decoded with one all the same, the
/// decoders of core read none of its bytes as a character, so that each is no character of that name.
pub fn encoding_read() -> String {
    match cobaltite_core::util::source_encoding() {
        Some(e) if !e.trim().is_empty() => match cobaltite_core::util::check_encoding(&e) {
            Ok(()) => e.trim().to_string(),
            Err(_) => format!("{}, which is no encoding that is known", e.trim()),
        },
        _ => "UTF-8".to_string(),
    }
}

/// The text of the message for bad bytes, without their place.
pub fn message(bad: &BadSourceBytes, encoding: &str) -> String {
    format!("bytes X'{}' are no character of {encoding}{OF_THE_SOURCES}", bad.bad.hex())
}

/// What [`message`] says of the encoding.
const OF_THE_SOURCES: &str = ", the encoding of the sources (--encoding, or `encoding` of the project)";

/// What [`message_of_marked`] says of the encoding.
const BY_THE_MARK: &str = ", the encoding of the file by its byte order mark (GUID-8D8BB85B)";

/// As [`message`], for bytes of a file which began with the byte order mark of UTF-8 and so is read in UTF-8.
pub fn message_of_marked(bad: &BadSourceBytes) -> String {
    format!("bytes X'{}' are no character of UTF-8{BY_THE_MARK}", bad.bad.hex())
}

/// Whether a message of the parser is one of [`message`] or [`message_of_marked`]: for the ID which `--json` gives it.
pub fn is_message(text: &str) -> bool {
    text.contains("bytes X'") && text.contains("' are no character of ") && (text.contains(OF_THE_SOURCES) || text.contains(BY_THE_MARK))
}

/// What [`sorted`] puts after the message of bytes in a comment.
pub const IN_COMMENT: &str = "; in a comment, which does not change what runs";

/// Whether a message of [`is_message`] is of bytes in a comment, which do not change what runs.
pub fn is_in_comment(text: &str) -> bool {
    is_message(text) && text.ends_with(IN_COMMENT)
}

/// Bad bytes as the parser tells them: where, what, and whether in a comment.
#[derive(Clone, Debug)]
pub struct Told {
    pub token: Option<TokenRef>,
    pub text: String,
    /// In a comment line, an inline comment, a comment entry, or the sequence number or
    /// identification area: a warning also when executing.
    pub in_comment: bool,
}

/// Notes the tokens with a U+FFFD which go through it, and whether each is a comment, or text of
/// the sequence number or identification area, as the sources before it tag them: for [`sorted`].
/// It changes nothing of what goes through.
pub struct BadByteTokens {
    source: Box<dyn Source>,
    unseen: Unseen,
    seen: Vec<(TokenRef, bool)>,
    /// The first token of program text with a character other than ASCII of each file which is read in
    /// an encoding of its own: see [`BadByteTokens::in_own_encoding`].
    own: Vec<Own>,
    /// The files which have an encoding of their own, with it, and those which have none.
    files: Vec<(Rc<str>, Option<(String, OwnEncoding)>)>,
}

impl BadByteTokens {
    pub fn new(source: Box<dyn Source>) -> BadByteTokens {
        BadByteTokens { source, unseen: Unseen::default(), seen: Vec::new(), own: Vec::new(), files: Vec::new() }
    }

    /// The tokens with a U+FFFD, each with whether it is a comment.
    pub fn seen(&self) -> &[(TokenRef, bool)] {
        &self.seen
    }

    /// Notes a token with a character other than ASCII of program text, if its file has an encoding of
    /// its own and none of its tokens was noted before.
    fn note_own(&mut self, t: &TokenRef) {
        if t.has_any_tag(&[Tag::COMMENT, Tag::SEQUENCE_NUMBER_AREA, Tag::IDENTIFICATION_AREA]) {
            return;
        }
        let Some(file) = t.start().resource() else { return };
        let own = match self.files.iter().find(|(f, _)| f == file) {
            Some((_, own)) => own.clone(),
            None => {
                let own = cobaltite_cobol::util::own_file_encoding_why(Some(file));
                self.files.push((file.clone(), own.clone()));
                own
            }
        };
        if let Some((own, why)) = own.filter(|_| !self.own.iter().any(|o| &o.file == file)) {
            self.own.push(Own { file: file.clone(), encoding: own, why, program: encoding_read(), token: t.clone() });
        }
    }

    /// The problems of files read in an encoding of their own, other than that of the program, which have
    /// characters other than ASCII in program text: a program with them is not executed. Their text is
    /// decoded from the encoding of the file, and a literal would get the bytes of that text in the
    /// encoding of the program, not those of the file. The compilers copy the text of a copybook as it is:
    /// Micro Focus reads all files of a compilation in the one SOURCE-ENCODING, which a byte order mark of
    /// a file overrides for that file (GUID-8D8BB85B of Visual COBOL 11.0); no manual tells of a copybook in
    /// another encoding, nor what a compilation makes of the literals of a file whose encoding is not that of
    /// the program. Such files are: a copybook with an `[[override]]` of a project; one which begins with the
    /// byte order mark of UTF-8 under a program in another encoding; one without the mark under a program file
    /// which has it, which is read in UTF-8. One for each such file, at its first such token.
    pub fn in_own_encoding(&self) -> Vec<(TokenRef, String)> {
        self.own
            .iter()
            .map(|Own { file, encoding: own, why, program, token: t }| {
                let line = t.start().linenumber;
                let text = match why {
                    OwnEncoding::ByteOrderMark => format!(
                        "{file}: line {line}: not supported when executing: characters other than ASCII in a file which is read in {own}, \
                         by its byte order mark, while the program is read in {program}: a byte order mark overrides SOURCE-ENCODING \
                         for its file (Micro Focus, GUID-8D8BB85B), but no manual tells what the literals of such a file are in a \
                         compilation in another encoding, and Cobaltite would convert them into {program}; save the file in the encoding \
                         of the program without the mark, or give the program the encoding {own}"
                    ),
                    OwnEncoding::OfTheSources => format!(
                        "{file}: line {line}: not supported when executing: characters other than ASCII in a copybook which is read in {own}, \
                         the encoding of the sources, as it has no byte order mark, while the program is read in {program} by the byte order \
                         mark of its file: the mark overrides SOURCE-ENCODING for its file alone (Micro Focus, GUID-8D8BB85B), and no manual \
                         tells what the literals of a copybook in another encoding are; give the copybook the byte order mark of UTF-8 and \
                         save it in UTF-8, or the program file the encoding {own} without the mark"
                    ),
                    OwnEncoding::Project => format!(
                        "{file}: line {line}: not supported when executing: characters other than ASCII in a copybook which is read in {own}, \
                         its encoding in the project ([[override]] of cobaltite.toml), while the program is read in {program}: Cobaltite would \
                         convert its literals into {program}, which no compiler does (the encoding of a compilation is one, SOURCE-ENCODING of \
                         Micro Focus, GUID-8D8BB85B, which only a byte order mark of a file overrides); give the copybook the encoding of the \
                         program"
                    ),
                };
                (t.clone(), text)
            })
            .collect()
    }
}

/// A file read in an encoding of its own with characters other than ASCII in program text
/// ([`BadByteTokens::in_own_encoding`]): its encoding, why it has it, that of the program, and its first such token.
struct Own {
    file: Rc<str>,
    encoding: String,
    why: OwnEncoding,
    program: String,
    token: TokenRef,
}

impl Source for BadByteTokens {
    fn next(&mut self) -> Option<Data> {
        if let Some(d) = self.unseen.pop() {
            return Some(d);
        }
        let d = self.source.next()?;
        if let Data::Token(t) = &d {
            if t.text().contains('\u{FFFD}') {
                let comment = t.has_any_tag(&[Tag::COMMENT, Tag::SEQUENCE_NUMBER_AREA, Tag::IDENTIFICATION_AREA]);
                self.seen.push((t.clone(), comment));
            }
            if !t.text().is_ascii() {
                self.note_own(t);
            }
        }
        Some(d)
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Whether the token has the character at `at`, by the place in its file.
fn covers(token: &TokenRef, at: &Position) -> bool {
    token.ranges().iter().any(|r| {
        r.start.resource_name() == at.resource_name() && r.start.position_in_file <= at.position_in_file && at.position_in_file <= r.end.position_in_file
    })
}

/// The tokens of the comment entries of the tree (AUTHOR, INSTALLATION and the others, and that
/// after the program name).
fn comment_entries(node: &Rc<Tree>, out: &mut Vec<TokenRef>) {
    if node.is_node_named("commentEntry") || node.is_node_named("commentEntryAfterProgramName") {
        out.extend(node.tokens());
        return;
    }
    for child in node.children() {
        comment_entries(&child, out);
    }
}

/// Sorts the bad bytes of [`placed`] into those in a comment and those in program text, by the
/// tokens which [`BadByteTokens`] saw and the comment entries of `tree`. Bytes in no token seen
/// (as after a parse which stopped) count as program text.
pub fn sorted(found: Vec<(Option<TokenRef>, String)>, seen: &[(TokenRef, bool)], tree: Option<&Rc<Tree>>) -> Vec<Told> {
    let mut entries = Vec::new();
    if let Some(tree) = tree.filter(|_| !found.is_empty()) {
        comment_entries(tree, &mut entries);
    }
    found
        .into_iter()
        .map(|(token, text)| {
            let in_comment = token.as_ref().is_some_and(|t| {
                let at = t.start();
                seen.iter().any(|(s, comment)| *comment && covers(s, at)) || entries.iter().any(|e| covers(e, at))
            });
            let text = if in_comment { format!("{text}{IN_COMMENT}") } else { text };
            Told { token, text, in_comment }
        })
        .collect()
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
    // The file of the tokens: one which began with the byte order mark of UTF-8 was read in UTF-8 (GUID-8D8BB85B).
    let mut file: Option<Rc<str>> = None;
    while next < wanted.len() {
        let Some(d) = splitter.next() else { break };
        let Data::Token(t) = d else { continue };
        if file.is_none() {
            file = t.start().resource().cloned();
        }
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
    let marked = file.is_some_and(|f| cobaltite_core::util::was_read_with_byte_order_mark(Path::new(&*f)));
    let told = |b: &BadSourceBytes| if marked { message_of_marked(b) } else { message(b, &encoding) };
    bad.iter()
        .zip(tokens_at)
        .map(|(b, token)| match token {
            Some(t) => (Some(t), told(b)),
            None => (None, format!("line {}, character {}: {}", b.line, b.column, told(b))),
        })
        .collect()
}

/// The index in `text`, in characters from 0, of the U+FFFD of each bad sequence, from the line
/// and column of [`cobaltite_core::util::read_source_file_checked`]: its lines end with `\r\n`
/// or `\n` (a lone `\r` is a character, T0411), and its columns count characters from 1.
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
            '\n' => {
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
        assert_eq!(char_indexes(text, &[bad(2, 2), bad(3, 2)]), vec![Some(5), Some(10)]);
        // A lone CR is a character of its line.
        assert_eq!(char_indexes(text, &[bad(4, 2)]), vec![None]);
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
