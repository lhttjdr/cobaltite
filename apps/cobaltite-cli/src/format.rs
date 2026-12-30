//! `cobaltite format`: the layout of a source file, which changes nothing else (docs/using/formatter.md).
//!
//! The file is parsed without preprocessing, so the tree has only its own text: what COPY brings
//! in and what REPLACE makes are not in it. What the parser did not understand is refused. The
//! result is parsed again, and its tree has to be the same as the first one but for whitespace,
//! line ends and positions ([`shape`]); otherwise it is a defect of the formatter, and nothing is
//! written. What a tree does not show is compared too: the spaces inside EXEC blocks, the case of
//! each word which `--case` had no reason to change, and the characters which the reader takes
//! away before the parser ([`written_back`]).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use cobaltite_cobol::util::{byte_encoding, width_in_source_columns};
use cobaltite_core::data::{tokens, Tag, TokenRef};
use cobaltite_core::sources::CharCodes;
use cobaltite_core::trees::Tree;
use cobaltite_core::util::{decode_checked_kept, encode_with, end_of_text};
use cobaltite_parser::{CobolParser, Dialect, ParseResults};

/// The column where area A starts.
const AREA_A: i32 = 8;
/// The column where area B starts.
const AREA_B: i32 = 12;
/// The last column of the program text in fixed format.
const FIXED_MARGIN: i32 = 72;

/// Why a file is not formatted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The parser could not parse it.
    NotParsed(String),
    /// As [`Refusal::NotParsed`], but if the file is a copybook it can be a part of an entry or a statement
    /// ([`ParseResults::is_only_part`]).
    OnlyPart(String),
    /// Text which the parser did not understand, by line and column.
    NotUnderstood(Vec<String>),
    /// The result is not the same program: a defect of the formatter.
    Changed(String),
    /// The bytes of the file are not all characters of its encoding, so they cannot be written
    /// back as they were.
    NotEncoded(String),
    /// Characters of the file which the result could not have as they are.
    NotKept(String),
    /// `--renumber` would give numbers longer than the sequence area.
    Renumber(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotParsed(why) | Refusal::OnlyPart(why) => write!(f, "not formatted, as it cannot be parsed: {why}"),
            Refusal::NotUnderstood(places) => {
                write!(f, "not formatted, as the parser did not understand the text at {}", places.join(", "))
            }
            Refusal::NotEncoded(how) => write!(f, "not formatted, as {how}"),
            Refusal::NotKept(how) => write!(f, "not formatted, as {how}"),
            Refusal::Renumber(how) => write!(f, "not formatted, as {how}"),
            Refusal::Changed(how) => write!(f, "not formatted: the result would not be the same program ({how}); this is a defect of the formatter"),
        }
    }
}

/// `--case`: the case of reserved words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LetterCase {
    /// As written.
    #[default]
    Keep,
    Upper,
    Lower,
}

/// The style options of the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    /// `--renumber[=STEP]`: number the numbered lines again, 000010, 000020, ... by default.
    pub renumber: Option<u32>,
    /// `--indent N`: the columns of one level of nesting of statements.
    pub indent: i32,
    /// `--one-statement-per-line`: each statement on a line of its own.
    pub one_statement_per_line: bool,
    /// `--case`: reserved words in upper or lower case, or as written.
    pub case: LetterCase,
    /// `--width N`: the right margin of free format; none if not given.
    pub width: Option<i32>,
}

impl Default for Style {
    fn default() -> Self {
        Style { renumber: None, indent: 3, one_statement_per_line: true, case: LetterCase::Keep, width: None }
    }
}

/// The bytes of a source file, laid out. `encoding` is that of the sources; `cuts_ctrl_z` tells
/// whether the text ends at a Ctrl-Z, as for the parser. A byte order mark and what is after the
/// text stay as they are.
pub fn format_bytes(
    parser: &CobolParser,
    file: Option<&Path>,
    bytes: &[u8],
    encoding: Option<&str>,
    cuts_ctrl_z: bool,
) -> Result<Vec<u8>, Refusal> {
    format_bytes_with(parser, file, bytes, encoding, cuts_ctrl_z, &Style::default())
}

/// As [`format_bytes`], with a style.
pub fn format_bytes_with(
    parser: &CobolParser,
    file: Option<&Path>,
    bytes: &[u8],
    encoding: Option<&str>,
    cuts_ctrl_z: bool,
    style: &Style,
) -> Result<Vec<u8>, Refusal> {
    format_bytes_told(parser, file, bytes, encoding, cuts_ctrl_z, style).map(|(all, _)| all)
}

/// As [`format_bytes_with`], with what the user is told of the result, if anything ([`tabs_told`]).
pub fn format_bytes_told(
    parser: &CobolParser,
    file: Option<&Path>,
    bytes: &[u8],
    encoding: Option<&str>,
    cuts_ctrl_z: bool,
    style: &Style,
) -> Result<(Vec<u8>, Option<String>), Refusal> {
    // A byte order mark of UTF-16 under another encoding is refused, as the parser refuses it.
    if let Some(why) = cobaltite_core::util::byte_order_mark_refused(bytes, encoding) {
        return Err(Refusal::NotEncoded(why));
    }
    let mark = if bytes.starts_with(b"\xEF\xBB\xBF") { 3 } else { 0 };
    // A byte order mark of UTF-8 makes the file UTF-8, whatever the encoding of the sources (GUID-8D8BB85B), as
    // the parser reads it (cobaltite_core::util::read_source_file_checked).
    let encoding = match mark > 0 && !cobaltite_core::util::is_utf8(encoding) {
        true => Some("UTF-8"),
        false => encoding,
    };
    // Until the end: the reader of this thread reads with the encoding of the file.
    let _reading = ReadingEncoding::set(encoding)?;
    let end = if cuts_ctrl_z { mark + end_of_text(&bytes[mark..]) } else { bytes.len() };
    let (text, bad, codes) = decode_checked_kept(&bytes[mark..end], encoding);
    let name = encoding.unwrap_or("UTF-8");
    // Bytes which are no character of it, named with their place, as the parser tells them
    // (cobaltite_parser::bad_bytes): the result would have U+FFFD in their place.
    if let Some(b) = bad.first() {
        let before = &bytes[mark..mark + b.offset];
        let line = 1 + before.iter().filter(|&&c| c == b'\n').count() + before.windows(2).filter(|w| w[0] == b'\r' && w[1] != b'\n').count() + usize::from(before.last() == Some(&b'\r'));
        let more = if bad.len() > 1 { format!(" and {} more", bad.len() - 1) } else { String::new() };
        return Err(Refusal::NotEncoded(format!("its bytes X'{}' on line {line}{more} are no character of {name}", b.hex())));
    }
    let kept = kept_codes(&text, &codes, name)?;
    if encode_keeping(&text, encoding, &kept).ok().as_deref() != Some(&bytes[mark..end]) {
        return Err(Refusal::NotEncoded(format!("not all of its bytes are characters of {name}")));
    }
    let (out, told) = format_text_told(parser, file, &text, style)?;
    let encoded = encode_keeping(&out, encoding, &kept)?;
    let mut all = Vec::with_capacity(bytes.len());
    all.extend_from_slice(&bytes[..mark]);
    all.extend_from_slice(&encoded);
    all.extend_from_slice(&bytes[end..]);
    Ok((all, told))
}

/// A character which the encoding has more than one code for, with the code it has in the file:
/// in Shift_JIS (CP932) ≒ is X'8790' and X'81E0', 纊 X'ED40' and X'FA5C'. Decoding makes one
/// character of both codes, so the reader keeps the code of each by its place
/// ([`cobaltite_core::util::decode_checked_kept`]).
pub type KeptCode<'a> = (char, &'a [u8]);

/// The characters with more than one code of the text, in order, with the codes the file has.
/// Refused where the bytes of one are not known (the decoder gave it together with another).
fn kept_codes<'a>(text: &str, codes: &'a CharCodes, name: &str) -> Result<Vec<KeptCode<'a>>, Refusal> {
    let mut kept = Vec::new();
    let mut chars = text.chars().enumerate();
    for (at, bytes) in codes.iter() {
        let Some((_, c)) = chars.by_ref().find(|(i, _)| i32::try_from(*i + 1).is_ok_and(|i| i == at)) else { break };
        if bytes.is_empty() {
            return Err(Refusal::NotEncoded(format!("the bytes of its character {c:?} are not known, as {name} gave it together with another")));
        }
        kept.push((c, bytes));
    }
    Ok(kept)
}

/// Encodes a text in the encoding of its file, the characters which the encoding has more than one
/// code for with the codes of the file in their order (`kept`, from [`kept_codes`]). The formatter
/// moves only spaces and line ends and changes the case of reserved words, so these characters are
/// in the result as they were in the file, one after the other; where they are not, the result is
/// refused as a defect of the formatter, as no code is known for them. A character which the
/// encoding does not have, or one with more than one code which the file has not, is refused too.
pub fn encode_keeping(text: &str, encoding: Option<&str>, kept: &[KeptCode<'_>]) -> Result<Vec<u8>, Refusal> {
    let name = encoding.unwrap_or("UTF-8");
    let encode = |part: &str| encode_with(part, encoding).map_err(|c| Refusal::NotEncoded(format!("{c:?} of the result is not a character of {name}")));
    let twice: HashSet<char> = kept.iter().map(|(c, _)| *c).collect();
    let in_result = text.chars().filter(|c| twice.contains(c)).count();
    if in_result != kept.len() {
        return Err(Refusal::Changed(format!(
            "the result has {in_result} characters which {name} has more than one code for, the file {}",
            kept.len()
        )));
    }
    let mut out = Vec::with_capacity(text.len());
    let (mut from, mut next) = (0, kept.iter().enumerate());
    for (i, c) in text.char_indices().filter(|(_, c)| twice.contains(c)) {
        out.extend(encode(&text[from..i])?);
        // As many as `kept`, counted above.
        let Some((n, &(was, code))) = next.next() else { break };
        if was != c {
            return Err(Refusal::Changed(format!(
                "character {} of those which {name} has more than one code for is {was:?} in the file and {c:?} in the result",
                n + 1
            )));
        }
        out.extend_from_slice(code);
        from = i + c.len_utf8();
    }
    out.extend(encode(&text[from..])?);
    Ok(out)
}

/// The encoding of the file for the reader while it is formatted, on this thread: the columns of
/// fixed format count its bytes where the dialect says so ([`Dialect::counts_bytes`]), so the
/// parser has to read the text as from these bytes, and the layout counts the same way. Nothing
/// changes when the reader has it already (as `cobaltite format` sets it); otherwise the thread's
/// own setting ([`cobaltite_core::util::thread_source_encoding`]) is set again at the end, so a
/// thread without one goes on following the encoding of the process.
struct ReadingEncoding(Option<Option<String>>);

impl ReadingEncoding {
    /// Refused if the encoding is not known: the reader could not count its bytes.
    fn set(encoding: Option<&str>) -> Result<ReadingEncoding, Refusal> {
        use cobaltite_core::util::{check_encoding, is_utf8, set_thread_source_encoding, source_encoding, thread_source_encoding};
        let wanted = encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8");
        let unknown = |_| Refusal::NotEncoded(format!("its encoding {wanted} is not known"));
        check_encoding(wanted).map_err(unknown)?;
        let now = source_encoding();
        let same = match now.as_deref() {
            now if is_utf8(now) && is_utf8(Some(wanted)) => true,
            Some(now) => now.trim().eq_ignore_ascii_case(wanted),
            None => false,
        };
        if same {
            return Ok(ReadingEncoding(None));
        }
        let before = thread_source_encoding();
        set_thread_source_encoding(Some(wanted)).map_err(unknown)?;
        Ok(ReadingEncoding(Some(before)))
    }
}

impl Drop for ReadingEncoding {
    fn drop(&mut self) {
        if let Some(before) = &self.0 {
            // It was known when it was set.
            let _ = cobaltite_core::util::set_thread_source_encoding(before.as_deref());
        }
    }
}

/// The text of a source file, laid out; `file` is its name, for COPY and the messages.
pub fn format_text(parser: &CobolParser, file: Option<&Path>, text: &str) -> Result<String, Refusal> {
    format_text_with(parser, file, text, &Style::default())
}

/// As [`format_text`], with a style.
pub fn format_text_with(parser: &CobolParser, file: Option<&Path>, text: &str, style: &Style) -> Result<String, Refusal> {
    format_text_told(parser, file, text, style).map(|(out, _)| out)
}

/// That tabs in literals become spaces, with their lines: where the compiler reads a tab as spaces up to its stop (SOURCETABSTOP of
/// Micro Focus, HRCDRHCDIRCE; cobc 3.2, measured), the result has these, as the literal can stand in another column there, with
/// other stops. The value stays the same, but the characters of the file do not. `with_tabs`: the lines which keep their tabs ([`layout`]).
fn tabs_told(tree: &Tree, with_tabs: &HashSet<i32>) -> Option<String> {
    let is_padded = |t: &TokenRef| t.ranges().iter().any(|r| r.start.is_tab()) && !t.text().contains('\t');
    let is_literal = |t: &TokenRef| t.text().contains(['"', '\'']) && !t.has_tag(Tag::COMMENT);
    let tabs = |t: &TokenRef| t.ranges().iter().filter(|r| r.start.is_tab()).map(|r| r.start.linenumber).collect::<Vec<_>>();
    let mut lines: Vec<_> = tree.tokens().iter().filter(|t| is_literal(t) && is_padded(t)).flat_map(tabs).filter(|l| !with_tabs.contains(l)).collect();
    lines.dedup();
    let list = lines.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(", ");
    (!lines.is_empty()).then(|| format!("a tab in a literal becomes the spaces which the compiler reads for it, on line {list}; write X\"09\" where a tab is meant"))
}

/// As [`format_text_with`], with what the user is told of the result, if anything.
fn format_text_told(parser: &CobolParser, file: Option<&Path>, text: &str, style: &Style) -> Result<(String, Option<String>), Refusal> {
    let tree = understood(&parser.parse_text(file, text))?;
    // What the reader takes away for a compiler is in the tokens of this tree, and what is behind
    // the end of the source stays behind it.
    let wide = |text: &str| text.matches('\u{3000}').count();
    let special = text.contains(['\0', '\u{1A}']) || wide(text) != 0 && wide(text) != wide(&tree.all_text());
    let (source, end) = match special {
        true => {
            let end = end_of_source(&parser.parse_as_written(file, text), text)?;
            (understood(&parser.parse_as_written(file, &text[..end]))?, end)
        }
        false => (tree.clone(), text.len()),
    };
    let (head, behind) = text.split_at(end);
    written_back(&source, head)?;
    let (laid_out, with_tabs) = layout(&source, head, style, parser.dialect())?;
    let again = |results: &ParseResults| understood(results).map_err(|r| Refusal::Changed(format!("the result is {r}")));
    let same = |before: &Rc<Tree>, after: &Rc<Tree>| match difference(&shape_with(before, &changed_words(before, parser.dialect(), style.case)), &shape(after)) {
        Some(how) => Err(Refusal::Changed(how)),
        None => Ok(()),
    };
    let out = format!("{laid_out}{behind}");
    // As a compiler reads it, and as it is written.
    let tree_again = again(&parser.parse_text(file, &out))?;
    same(&tree, &tree_again)?;
    if special {
        let source_again = again(&parser.parse_as_written(file, &laid_out))?;
        same(&source, &source_again)?;
        written_back(&source_again, &laid_out)?;
    } else {
        written_back(&tree_again, &out)?;
    }
    let (before, after): (Vec<char>, Vec<char>) = (unusual(text).collect(), unusual(&out).collect());
    if before != after {
        return Err(Refusal::Changed(format!("the file has {} control characters and double-byte spaces, the result {} or others", before.len(), after.len())));
    }
    Ok((out, tabs_told(&source, &with_tabs)))
}

/// The characters of a line which are layout. A double-byte space or a form feed is none, though Rust counts them
/// as white space: they stay ([`unusual`]).
const LAYOUT: [char; 2] = [' ', '\t'];

fn without_spaces_after(text: &str) -> &str {
    text.trim_end_matches(LAYOUT)
}

/// The characters which are neither text nor layout, or look like layout and are not: control
/// characters but for tabs and line ends, and the double-byte space.
fn unusual(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().filter(|&c| c == '\u{3000}' || c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
}

/// The characters of a text which are no layout, each with its place: all but spaces, tabs and line
/// ends. A tab behind a character x"00" counts, as it is escaped (NULL-ESCAPE, GUID-4B78F3D5).
fn visible(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut before = ' ';
    text.char_indices().filter(move |&(_, c)| {
        let escaped = before == '\0' && c == '\t';
        before = c;
        escaped || !matches!(c, ' ' | '\t' | '\r' | '\n')
    })
}

/// Where the source ends in its text: at a character x"1A" which ends it (EOF-1A, GUID-F58A04C3),
/// or with the text. `results` are those of [`CobolParser::parse_as_written`], whose tokens have
/// every character before the end.
fn end_of_source(results: &ParseResults, text: &str) -> Result<usize, Refusal> {
    let read = understood(results)?.all_text();
    let mut read = visible(&read).map(|(_, c)| c);
    for (at, c) in visible(text) {
        if read.next() != Some(c) {
            return match c {
                '\u{1A}' => Ok(at),
                _ => Err(not_kept(text, at, c)),
            };
        }
    }
    Ok(text.len())
}

/// Checks that the tokens of a tree have all of the text, so that writing the tokens loses nothing.
/// What is behind the last token is written by itself ([`layout`]).
fn written_back(tree: &Tree, text: &str) -> Result<(), Refusal> {
    let read = tree.all_text();
    if text.starts_with(read.as_str()) {
        return Ok(());
    }
    let mut read = visible(&read).map(|(_, c)| c);
    match visible(text).find(|&(_, c)| read.next() != Some(c)) {
        Some((at, c)) => Err(not_kept(text, at, c)),
        None => Ok(()),
    }
}

fn not_kept(text: &str, at: usize, c: char) -> Refusal {
    let line = 1 + text[..at].matches('\n').count();
    let what = match c {
        '\t' => "a tab behind a character x\"00\"".to_string(),
        c => format!("{c:?}"),
    };
    Refusal::NotKept(format!("{what} on line {line} is read as something else, so the result would not have it"))
}

/// The tree, if all of it was understood.
fn understood(results: &ParseResults) -> Result<Rc<Tree>, Refusal> {
    let tree = match &results.tree {
        Some(t) if results.valid && results.errors.is_empty() => t.clone(),
        _ => {
            let why: Vec<String> = results.errors.iter().map(|m| m.to_string()).collect();
            if results.is_only_part {
                return Err(Refusal::OnlyPart(why.join("; ")));
            }
            return Err(Refusal::NotParsed(if why.is_empty() { "no tree".into() } else { why.join("; ") }));
        }
    };
    let not = cobaltite_semantics::not_understood(&tree);
    if !not.is_empty() {
        let place = |n: &cobaltite_semantics::NotUnderstood| match n.tokens.first().map(|t| t.start()) {
            Some(p) => format!("{}:{} {:?}", p.linenumber, p.column(), n.text().trim()),
            None => format!("{:?}", n.text().trim()),
        };
        let places = not.iter().map(place).collect();
        return Err(Refusal::NotUnderstood(places));
    }
    Ok(tree)
}

/// Where a token begins, to tell tokens apart.
fn key(token: &TokenRef) -> (i32, i32) {
    let s = token.start();
    (s.linenumber, s.position_in_line)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineFormat {
    Fixed,
    Free,
    Variable,
    /// Tandem, or nothing known: kept as it is.
    Other,
}

fn line_format(tokens: &[TokenRef]) -> LineFormat {
    if tokens.iter().any(|t| t.has_tag(Tag::TANDEM)) {
        return LineFormat::Other;
    }
    if tokens.iter().any(|t| t.has_tag(Tag::FREE)) {
        return LineFormat::Free;
    }
    if tokens.iter().any(|t| t.has_tag(Tag::VARIABLE)) {
        return LineFormat::Variable;
    }
    if tokens.iter().any(|t| t.has_tag(Tag::FIXED)) {
        return LineFormat::Fixed;
    }
    LineFormat::Other
}

/// The tokens of EXEC blocks and of pseudo-text, which are not words of COBOL, and the first
/// and last tokens of every EXEC block.
fn protected_sets(tree: &Rc<Tree>) -> (HashSet<(i32, i32)>, HashSet<(i32, i32)>, Vec<((i32, i32), (i32, i32))>) {
    fn walk(
        node: &Rc<Tree>,
        all: &mut HashSet<(i32, i32)>,
        exec: &mut HashSet<(i32, i32)>,
        blocks: &mut Vec<((i32, i32), (i32, i32))>,
    ) {
        if let Some(name) = node.name() {
            let is_exec = is_exec(name);
            let protect = is_exec
                || name.contains("pseudo")
                || matches!(name, "copyStatement" | "copyStatementBody" | "replaceStatement" | "replacing");
            if protect {
                for t in node.tokens() {
                    let k = key(&t);
                    all.insert(k);
                    if is_exec {
                        exec.insert(k);
                    }
                }
                if is_exec {
                    if let (Some(a), Some(b)) = (node.start_token(), node.end_token()) {
                        blocks.push((key(&a), key(&b)));
                    }
                }
            }
        }
        for c in node.children() {
            walk(&c, all, exec, blocks);
        }
    }
    let mut all = HashSet::new();
    let mut exec = HashSet::new();
    let mut blocks = Vec::new();
    walk(tree, &mut all, &mut exec, &mut blocks);
    (all, exec, blocks)
}

/// The first token of every item which starts in area A: division, section and paragraph headers,
/// level numbers 01 and 77, FD and the like.
fn area_a_starts(tree: &Rc<Tree>) -> HashSet<(i32, i32)> {
    fn walk(node: &Rc<Tree>, set: &mut HashSet<(i32, i32)>) {
        if let Some(name) = node.name() {
            if is_area_a_node(name, node) {
                if let Some(t) = node.start_token() {
                    set.insert(key(&t));
                }
            }
        }
        for c in node.children() {
            walk(&c, set);
        }
    }
    let mut set = HashSet::new();
    walk(tree, &mut set);
    set
}

fn is_area_a_node(name: &str, node: &Rc<Tree>) -> bool {
    let words: Vec<String> = node
        .tokens()
        .iter()
        .filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::END_OF_LINE))
        .take(2)
        .map(|t| t.text().to_uppercase())
        .collect();
    let first = words.first().map(String::as_str);
    let second = words.get(1).map(String::as_str);
    if name.ends_with("Division") {
        return matches!(first, Some("IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA" | "PROCEDURE")) && second == Some("DIVISION");
    }
    if name.ends_with("Section") || name == "section" {
        return second == Some("SECTION");
    }
    if name.ends_with("Paragraph") || name == "paragraph" || name == "declaratives" {
        return true;
    }
    if matches!(
        name,
        "fileDescriptionEntry" | "fdFileDescriptionEntry" | "sdFileDescriptionEntry" | "xdFileDescriptionEntry" | "reportDescriptionEntry" | "communicationDescriptionEntry"
    ) {
        return true;
    }
    if matches!(name, "recordDescriptionEntry" | "dataDescriptionEntry" | "reportGroupDescriptionEntry" | "constantEntry") {
        if let Some(n) = first.and_then(|w| w.parse::<u32>().ok()) {
            return n == 1 || n == 77;
        }
    }
    false
}

/// Whether the line starts an item of area A. The parser's nodes tell most of them; the
/// paragraphs of the identification division with no node of their own, and END PROGRAM and END
/// DECLARATIVES, are told by their words.
fn line_is_area_a(first: &TokenRef, second: Option<&TokenRef>, area_a: &HashSet<(i32, i32)>) -> bool {
    if area_a.contains(&key(first)) {
        return true;
    }
    let first = first.text().to_uppercase();
    let second = second.map(|t| t.text().to_uppercase());
    if matches!(first.as_str(), "AUTHOR" | "INSTALLATION" | "DATE-WRITTEN" | "DATE-COMPILED" | "SECURITY" | "REMARKS" | "DATE-MODIFIED")
        && second.as_deref() == Some(".")
    {
        return true;
    }
    if first == "END"
        && matches!(
            second.as_deref(),
            Some(
                "PROGRAM"
                    | "FUNCTION"
                    | "CLASS"
                    | "METHOD"
                    | "FACTORY"
                    | "OBJECT"
                    | "PROPERTY"
                    | "INDEXER"
                    | "OPERATOR"
                    | "ITERATOR"
                    | "ENUM"
                    | "DELEGATE"
                    | "DECLARATIVES"
            )
        )
    {
        return true;
    }
    false
}

/// Whether the next token was adjacent to the previous one in the source: X"41", -1 and the like.
fn adjacent(prev: &TokenRef, next: &TokenRef) -> bool {
    let e = prev.end();
    let s = next.start();
    e.linenumber == s.linenumber && s.position_in_line == e.position_in_line + 1
}

/// What stands right behind a `.` or `,`.
#[derive(Clone, Copy, PartialEq)]
enum Behind {
    /// A space, a comment or the end of the line. Also for any other token, where nobody asks.
    Blank,
    /// The point of a decimal literal like `.005`, or a comma which must not come next to the number before it.
    Digits,
    Other,
}

/// `following` are the tokens after `t`.
fn behind<'t>(t: &TokenRef, mut following: impl Iterator<Item = &'t TokenRef>) -> Behind {
    if !matches!(t.text(), "." | ",") {
        return Behind::Blank;
    }
    const NO_CODE: [Tag; 6] = [Tag::WHITESPACE, Tag::END_OF_LINE, Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA, Tag::COMMENT];
    match following.find(|u| !u.has_any_tag(&NO_CODE)) {
        Some(u) if adjacent(t, u) => if u.has_tag(Tag::NUMBER) { Behind::Digits } else { Behind::Other },
        _ => Behind::Blank,
    }
}

/// Whether there is a space between two tokens of a line. `behind` is what stands right behind the next one.
fn space_between(prev: &TokenRef, next: &TokenRef, behind: Behind) -> bool {
    let np = next.text();
    let pp = prev.text();
    // A comma or a period with a space behind it ends a picture, and without one it is a symbol of it (HRLHLHCLANU904), so a space
    // next to it stays where the picture would get another end: `99, .` is not `99,.`, nor `99 ,VALUE` the picture `99,VALUE`.
    let is_beside_separator = matches!(pp, "," | ".") && matches!(np, "," | ";" | ".") || matches!(np, "," | ".") && behind != Behind::Blank;
    if is_beside_separator && !adjacent(prev, next) {
        return true;
    }
    // A `.` which starts a decimal literal, as in `.005`, is no full stop.
    let is_apart = behind == Behind::Digits && np == ".";
    if !is_apart && matches!(np, "," | ";" | "." | ")") {
        return false;
    }
    if pp == "(" {
        return false;
    }
    if matches!(pp, "," | ";") {
        // No space after a comma inside a picture string, as in 999,99.
        return !adjacent(prev, next);
    }
    if np == "(" {
        // X(4), $(3), -(4) and the like stay together.
        if adjacent(prev, next) {
            return false;
        }
        let word = prev.has_tag(Tag::WORD) || prev.has_tag(Tag::NUMBER) || prev.has_tag(Tag::STRING);
        let keyword = matches!(
            pp.to_uppercase().as_str(),
            "IF" | "AND"
                | "OR"
                | "NOT"
                | "XOR"
                | "WHEN"
                | "UNTIL"
                | "WHILE"
                | "THEN"
                | "ELSE"
                | "ON"
                | "EVALUATE"
                | "ALSO"
                | "OTHERWISE"
                | "RETURNING"
                | "USING"
                | "BY"
                | "FROM"
                | "TO"
                | "INTO"
                | "WITH"
                | "FOR"
                | "AT"
                | "IN"
                | "OF"
        );
        return !(word && !keyword);
    }
    if adjacent(prev, next) {
        return false;
    }
    true
}

enum Unit {
    Code(TokenRef, Behind),
    /// The text of a comment at the end of the line, from `*>` on.
    Comment(String),
}

/// The body of a line begun at `start_col`, in lines which fit `margin` (the column of the last
/// character). `None` if a token cannot fit: the line then stays as it was.
fn reflow(body: &[TokenRef], start_col: i32, margin: Option<i32>, cont_col: i32, enc: Option<&str>) -> Option<Vec<String>> {
    let mut units = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let t = &body[i];
        if t.has_tag(Tag::COMMENT) {
            let mut text = String::new();
            for u in &body[i..] {
                text.push_str(u.text());
            }
            units.push(Unit::Comment(without_spaces_after(&text).to_string()));
            break;
        }
        if !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::END_OF_LINE) {
            units.push(Unit::Code(t.clone(), behind(t, body[i + 1..].iter())));
        }
        i += 1;
    }
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cur_width = 0;
    let mut col = start_col;
    let mut prev: Option<TokenRef> = None;
    for unit in units {
        match unit {
            Unit::Code(t, behind) => {
                let tw = width_in_source_columns(t.text(), enc);
                let (mut sep, mut sep_width) = match &prev {
                    Some(p) if space_between(p, &t, behind) => (" ", 1),
                    _ => ("", 0),
                };
                let mut total = cur_width + sep_width + tw;
                if let Some(m) = margin {
                    if col + total - 1 > m {
                        if cur_width > 0 {
                            // Never break between tokens which were adjacent: they are one word.
                            if !prev.as_ref().is_some_and(|p| !adjacent(p, &t)) {
                                return None;
                            }
                            out.push(std::mem::take(&mut cur));
                            cur_width = 0;
                            col = clear_of_column_1(cont_col, t.text());
                            sep = "";
                            sep_width = 0;
                            total = tw;
                        }
                        if col + total - 1 > m {
                            return None;
                        }
                    }
                }
                cur.push_str(sep);
                cur.push_str(t.text());
                cur_width += sep_width + tw;
                prev = Some(t);
            }
            Unit::Comment(text) => {
                let cw = width_in_source_columns(&text, enc);
                let mut sep = if cur_width > 0 { 1 } else { 0 };
                if let Some(m) = margin {
                    if col + cur_width + sep + cw - 1 > m {
                        if cur_width > 0 {
                            out.push(std::mem::take(&mut cur));
                            cur_width = 0;
                            col = cont_col;
                            sep = 0;
                        }
                        if cw > 0 && col + cur_width + cw - 1 > m {
                            return None;
                        }
                    }
                }
                if sep > 0 {
                    cur.push(' ');
                }
                cur.push_str(&text);
                cur_width += sep + cw;
            }
        }
    }
    if !cur.is_empty() || out.is_empty() {
        out.push(cur);
    }
    Some(out)
}

/// A source line, as the tokens on it make it.
struct SrcLine {
    start: usize,
    end: usize,
    seq: Option<usize>,
    indicator: Option<usize>,
    ident: Option<usize>,
    eol: Option<usize>,
    format: LineFormat,
    /// Not laid out line by line: kept as it was (a comment line, a directive, pseudo-text, a
    /// free-format line, a blank line...).
    verbatim: bool,
    /// Has tokens of an EXEC block.
    exec_line: bool,
    numeric_seq: bool,
}

fn build_lines(tokens: &[TokenRef], protected: &HashSet<(i32, i32)>, exec: &HashSet<(i32, i32)>) -> Vec<SrcLine> {
    let mut lines = Vec::new();
    let mut start = 0;
    for i in 0..tokens.len() {
        if tokens[i].has_tag(Tag::END_OF_LINE) || i + 1 == tokens.len() {
            lines.push(make_line(tokens, start, i, protected, exec));
            start = i + 1;
        }
    }
    lines
}

fn make_line(
    tokens: &[TokenRef],
    start: usize,
    end: usize,
    protected: &HashSet<(i32, i32)>,
    exec: &HashSet<(i32, i32)>,
) -> SrcLine {
    let range = &tokens[start..=end];
    let find = |tag: Tag| range.iter().position(|t| t.has_tag(tag)).map(|p| start + p);
    let seq = find(Tag::SEQUENCE_NUMBER_AREA);
    let indicator = find(Tag::INDICATOR_AREA);
    let ident = find(Tag::IDENTIFICATION_AREA);
    let eol = find(Tag::END_OF_LINE);
    let format = line_format(range);
    let has_directive = range.iter().any(|t| {
        t.has_any_tag(&[Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::SOURCE_FORMAT_DIRECTIVE, Tag::SOURCE_LISTING_DIRECTIVE])
    });
    let indicator_blank = indicator.is_none_or(|i| tokens[i].text().trim_matches(LAYOUT).is_empty());
    let exec_line = range.iter().any(|t| exec.contains(&key(t)));
    // EXEC blocks have rules of their own; other protected text keeps its line as it was.
    let is_protected = range.iter().any(|t| { let k = key(t); protected.contains(&k) && !exec.contains(&k) });
    let is_code = |t: &TokenRef| !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::COMMENT) && !t.has_tag(Tag::END_OF_LINE);
    let mut code_count = 0;
    for idx in start..=end {
        if Some(idx) == seq || Some(idx) == indicator || Some(idx) == ident || Some(idx) == eol {
            continue;
        }
        if is_code(&tokens[idx]) {
            code_count += 1;
        }
    }
    let reflowable = format != LineFormat::Other && !has_directive && !is_protected && indicator_blank && code_count > 0;
    let numeric_seq = seq.is_some_and(|i| {
        let t = tokens[i].text().trim_matches(LAYOUT);
        !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
    });
    SrcLine { start, end, seq, indicator, ident, eol, format, verbatim: !reflowable, exec_line, numeric_seq }
}

/// The tokens which are no keywords: a PICTURE, which can have the currency sign of the program, and user-defined names: those inside a cobolWord, names of defined statements, and the
/// names of members, of which a reserved word can be one: what follows `::` is always a name
/// (`NAME OF T::Length` too, whose tree has no node for it).
fn name_tokens(tree: &Rc<Tree>) -> HashSet<(i32, i32)> {
    fn walk(node: &Rc<Tree>, set: &mut HashSet<(i32, i32)>) {
        if matches!(node.name(), Some("cobolWord" | "statementName" | "memberName" | "name" | "entryName" | "pictureString")) {
            for t in node.tokens() {
                set.insert(key(&t));
            }
        }
        for c in node.children() {
            walk(&c, set);
        }
    }
    let mut set = HashSet::new();
    walk(tree, &mut set);
    let mut colons = 0;
    let mut in_member = false;
    let mut last: Option<TokenRef> = None;
    for t in tree.tokens() {
        let area = t.has_any_tag(&[Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA]);
        if area || t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE, Tag::COMMENT]) {
            continue;
        }
        let part = t.has_tag(Tag::WORD) || t.has_tag(Tag::NUMBER) || matches!(t.text(), "-" | "_" | "#");
        if t.text().chars().all(|c| c == ':') {
            colons += t.text().len();
            in_member = false;
        } else {
            // The first word behind the colons, and what is adjacent to it.
            in_member = part && (colons == 2 || in_member && last.as_ref().is_some_and(|l| adjacent(l, &t)));
            if in_member {
                set.insert(key(&t));
            }
            colons = 0;
        }
        last = Some(t);
    }
    set
}

/// The words whose case `--case` changes, by their place, with their new text: words in the
/// positions of keywords, which are neither user-defined names, nor in lines kept as they were, nor
/// inside an EXEC block or pseudo-text.
fn changed_words(tree: &Rc<Tree>, dialect: Option<Dialect>, case: LetterCase) -> HashMap<(i32, i32), String> {
    if case == LetterCase::Keep {
        return HashMap::new();
    }
    let tokens = tree.tokens();
    let (protected, exec, _) = protected_sets(tree);
    let lines = build_lines(&tokens, &protected, &exec);
    let mut line_of = vec![0usize; tokens.len()];
    for (li, l) in lines.iter().enumerate() {
        line_of[l.start..=l.end].fill(li);
    }
    changed_words_of(&tokens, &name_tokens(tree), &protected, &lines, &line_of, dialect, case)
}

fn changed_words_of(
    tokens: &[TokenRef],
    names: &HashSet<(i32, i32)>,
    protected: &HashSet<(i32, i32)>,
    lines: &[SrcLine],
    line_of: &[usize],
    dialect: Option<Dialect>,
    case: LetterCase,
) -> HashMap<(i32, i32), String> {
    let mut changed = HashMap::new();
    let word_like = |t: &TokenRef| {
        !t.has_tag(Tag::COMMENT)
            && !t.has_tag(Tag::SEQUENCE_NUMBER_AREA)
            && !t.has_tag(Tag::INDICATOR_AREA)
            && !t.has_tag(Tag::IDENTIFICATION_AREA)
            && !t.has_tag(Tag::END_OF_LINE)
            && (t.has_tag(Tag::WORD) || t.has_tag(Tag::NUMBER))
    };
    let mut i = 0;
    while i < tokens.len() {
        if !word_like(&tokens[i]) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < tokens.len() && word_like(&tokens[j]) && adjacent(&tokens[j - 1], &tokens[j]) {
            j += 1;
        }
        let mut combined = String::new();
        let mut has_word = false;
        let mut skip = false;
        for t in &tokens[i..j] {
            combined.push_str(t.text());
            if t.has_tag(Tag::WORD) {
                has_word = true;
            }
            let k = key(t);
            if names.contains(&k) || protected.contains(&k) || lines[line_of[i]].verbatim {
                skip = true;
            }
        }
        let reserved = match dialect {
            Some(d) => d.reserves(&combined) != Some(false),
            None => true,
        };
        if has_word && !skip && reserved {
            for t in &tokens[i..j] {
                if t.has_tag(Tag::WORD) {
                    let text = match case {
                        LetterCase::Upper => t.text().to_uppercase(),
                        _ => t.text().to_lowercase(),
                    };
                    if text != t.text() {
                        changed.insert(key(t), text);
                    }
                }
            }
        }
        i = j;
    }
    changed
}

/// What the tree says about statements: where each begins and at what depth, and the ranges of
/// the sentences.
#[derive(Default)]
struct StatementInfo {
    /// The token which begins a statement, or ELSE, WHEN, END-IF and the like, and its depth.
    breaks: HashMap<usize, i32>,
    /// The first token of every statement.
    statement_starts: HashSet<usize>,
    /// The first and last tokens of every sentence.
    sentences: Vec<(usize, usize)>,
}

fn record_break(node: &Rc<Tree>, depth: i32, pos: &HashMap<(i32, i32), usize>, breaks: &mut HashMap<usize, i32>) {
    if let Some(t) = node.start_token() {
        let s = t.start();
        if let Some(&i) = pos.get(&(s.linenumber, s.position_in_line)) {
            breaks.entry(i).or_insert(depth);
        }
    }
}

/// Walks the tree: `sd` is the number of statements around the node, `wd` the number of WHENs.
fn walk_statements(node: &Rc<Tree>, pos: &HashMap<(i32, i32), usize>, sd: i32, wd: i32, info: &mut StatementInfo) {
    let name = node.name().unwrap_or("");
    let mut next_sd = sd;
    let mut next_wd = wd;
    match name {
        "statement" => {
            record_break(node, sd + wd, pos, &mut info.breaks);
            if let Some(t) = node.start_token() {
                let s = t.start();
                if let Some(&i) = pos.get(&(s.linenumber, s.position_in_line)) {
                    info.statement_starts.insert(i);
                }
            }
            next_sd = sd + 1;
        }
        "when" | "whenOther" => {
            record_break(node, sd + wd, pos, &mut info.breaks);
            next_wd = wd + 1;
        }
        "elseBranch" | "catchPhrase" | "finallyPhrase" => {
            if sd >= 1 {
                record_break(node, sd - 1 + wd, pos, &mut info.breaks);
            }
        }
        "end" => {
            if sd >= 1 {
                record_break(node, sd - 1 + wd, pos, &mut info.breaks);
            }
        }
        "sentence" => {
            if let (Some(a), Some(b)) = (node.start_token(), node.end_token()) {
                let sa = a.start();
                let sb = b.start();
                if let (Some(&i), Some(&j)) =
                    (pos.get(&(sa.linenumber, sa.position_in_line)), pos.get(&(sb.linenumber, sb.position_in_line)))
                {
                    if i <= j {
                        info.sentences.push((i, j));
                    }
                }
            }
        }
        _ => {}
    }
    for c in node.children() {
        walk_statements(&c, pos, next_sd, next_wd, info);
    }
}

/// A line to write: the program text, where it begins, and the source line whose sequence
/// area, identification area and line end it takes.
#[derive(Clone)]
enum OutLine {
    Formatted { origin: usize, col: i32, body: String },
    /// A verbatim line: all its tokens after the sequence area, as they were.
    Raw { origin: usize, text: String },
    /// A line of an EXEC block with a tab: all of it as it is in the file.
    AsWritten { origin: usize, text: String },
}

/// The column for a line of free format laid out at `col`: not the first one if `*`, `/`, `$` or `D` and a space would
/// make a comment, a directive or a debugging line of it there (XXEVosWDQ2d60fSqs5d3mw, VC 11.0 en). Only free format
/// begins at column 1.
fn clear_of_column_1(col: i32, text: &str) -> i32 {
    if col == 1 && is_marked_in_column_1(text) { 2 } else { col }
}

/// Whether a line of free format with this text in column 1 is a comment, a directive or a debugging line.
fn is_marked_in_column_1(text: &str) -> bool {
    (text.starts_with('*') && !text.starts_with("*>")) || text.starts_with(['/', '$']) || matches!(text.split(' ').next(), Some("D" | "d"))
}

/// The text of a part of a line, as it was written, from its first character on which is no space.
fn as_it_was(indices: &[usize], tokens: &[TokenRef]) -> String {
    let text: String = indices.iter().map(|&k| &tokens[k]).filter(|t| !t.has_tag(Tag::END_OF_LINE)).map(|t| t.text()).collect();
    text.trim_matches(LAYOUT).to_string()
}

/// Whether two tokens next to each other in the source must stay on one line: parts of one
/// word (LOG10, F1, X"41"), a sign or decimal point with its digits, a colon with its name, and
/// punctuation which attaches to the token before it (closing parenthesis, comma, period).
fn glued_pair(prev: &TokenRef, next: &TokenRef) -> bool {
    if !adjacent(prev, next) {
        return false;
    }
    let p = prev.text();
    let n = next.text();
    let p_word = prev.has_tag(Tag::WORD) || prev.has_tag(Tag::NUMBER);
    let n_word = next.has_tag(Tag::WORD) || next.has_tag(Tag::NUMBER);
    if p_word && n_word {
        return true;
    }
    if prev.has_tag(Tag::WORD) && next.has_tag(Tag::STRING) {
        return true;
    }
    if matches!(p, "+" | "-" | ".") && next.has_tag(Tag::NUMBER) {
        return true;
    }
    // Hyphens and underscores are parts of words (TABLE3-NUM, :TAG:-IX).
    if matches!(p, "-" | "_" | "#") || matches!(n, "-" | "_" | "#") {
        return true;
    }
    if p == ":" || p == "(" || n == ":" {
        return true;
    }
    if matches!(n, ")" | "," | ";" | ".") {
        return true;
    }
    // An operator or other punctuation split into two tokens (>=, **, <>).
    !(prev.has_tag(Tag::WORD) || prev.has_tag(Tag::NUMBER) || prev.has_tag(Tag::STRING))
        && !(next.has_tag(Tag::WORD) || next.has_tag(Tag::NUMBER) || next.has_tag(Tag::STRING))
}

/// Lays out a clean sentence: each statement on its own line, indented by its depth, and long
/// statements broken at the margin with one more level of indentation. `None` if something
/// cannot fit: the sentence is then laid out line by line, as before.
fn lay_out_sentence(
    tokens: &[TokenRef],
    s: usize,
    e: usize,
    line_of: &[usize],
    lines: &[SrcLine],
    breaks: &HashMap<usize, i32>,
    style: &Style,
    exec_ranges: &HashMap<usize, usize>,
    enc: Option<&str>,
) -> Option<Vec<OutLine>> {
    let format = lines[line_of[s]].format;
    let base = if format == LineFormat::Free { 1 } else { AREA_B };
    let margin = match format {
        LineFormat::Fixed => Some(FIXED_MARGIN),
        LineFormat::Free => style.width,
        _ => None,
    };
    let indent = style.indent.max(0);
    let col_of = |depth: i32| base + depth * indent;
    let mut out: Vec<OutLine> = Vec::new();
    let mut body = String::new();
    let mut width = 0;
    let mut col = 0;
    let mut depth = 0;
    let mut origin = 0;
    let mut started = false;
    let mut pending: Option<(i32, i32)> = None;
    let mut prev: Option<usize> = None;
    // Where the current group of tokens which cannot be broken starts in body.
    let mut unit_prefix_len = 0usize;
    let mut unit_sep_w = 0i32;
    let mut unit_content_width = 0i32;
    let mut i = s;
    while i <= e {
        let t = &tokens[i];
        if t.has_tag(Tag::SEQUENCE_NUMBER_AREA)
            || t.has_tag(Tag::INDICATOR_AREA)
            || t.has_tag(Tag::IDENTIFICATION_AREA)
            || t.has_tag(Tag::END_OF_LINE)
        {
            i += 1;
            continue;
        }
        if t.has_tag(Tag::WHITESPACE) {
            i += 1;
            continue;
        }
        if let Some(&ee) = exec_ranges.get(&i) {
            // An EXEC block: its own rules (docs/using/formatter.md). The EXEC line starts at the
            // statement's column, the lines between move by the same amount, and END-EXEC
            // alone on its line is aligned with EXEC. Nothing inside changes. If it would not
            // fit in fixed format, every line stays at its column.
            let d = breaks.get(&i).copied().unwrap_or(0);
            if started && !body.is_empty() {
                out.push(OutLine::Formatted { origin, col, body: std::mem::take(&mut body) });
            }
            body.clear();
            width = 0;
            prev = None;
            pending = None;
            started = true;
            let first_line = line_of[i];
            let last_line = line_of[ee];
            let mut raw_lines: Vec<(usize, i32, String, bool)> = Vec::new();
            for li in first_line..=last_line {
                let mut line_tokens: Vec<usize> = Vec::new();
                for k in i..=ee {
                    if line_of[k] != li {
                        continue;
                    }
                    let u = &tokens[k];
                    if u.has_tag(Tag::SEQUENCE_NUMBER_AREA)
                        || u.has_tag(Tag::INDICATOR_AREA)
                        || u.has_tag(Tag::IDENTIFICATION_AREA)
                        || u.has_tag(Tag::END_OF_LINE)
                    {
                        continue;
                    }
                    line_tokens.push(k);
                }
                let first_code = line_tokens.iter().position(|&k| !tokens[k].has_tag(Tag::WHITESPACE));
                match first_code {
                    Some(p) => {
                        let orig = tokens[line_tokens[p]].start().column();
                        let mut text = String::new();
                        for &k in &line_tokens[p..] {
                            text.push_str(tokens[k].text());
                        }
                        let text = without_spaces_after(&text).to_string();
                        let non_ws: Vec<usize> = line_tokens.iter().copied().filter(|&k| !tokens[k].has_tag(Tag::WHITESPACE)).collect();
                        let end_alone = non_ws.len() == 1 && tokens[non_ws[0]].text().eq_ignore_ascii_case("END-EXEC");
                        raw_lines.push((li, orig, text, end_alone));
                    }
                    None => raw_lines.push((li, col_of(d), String::new(), false)),
                }
            }
            let target_first = col_of(d);
            let delta = raw_lines.first().map_or(0, |(_, orig, _, _)| target_first - orig);
            let margin_fixed = format == LineFormat::Fixed;
            let cols_of = |align_end: bool| -> Option<Vec<i32>> {
                let mut cols = Vec::new();
                for (idx, (_, orig, text, end_alone)) in raw_lines.iter().enumerate() {
                    let c = if idx == 0 {
                        target_first
                    } else if align_end && *end_alone {
                        target_first
                    } else if format == LineFormat::Free {
                        // What is marked in column 1 stays there, and nothing else comes to be.
                        if *orig == 1 && is_marked_in_column_1(text) { 1 } else { clear_of_column_1((orig + delta).max(1), text) }
                    } else {
                        orig + delta
                    };
                    if margin_fixed {
                        let w = width_in_source_columns(text, enc);
                        if c < AREA_A || c + w.max(1) - 1 > FIXED_MARGIN {
                            return None;
                        }
                    }
                    cols.push(c);
                }
                Some(cols)
            };
            let cols = cols_of(true)
                .or_else(|| cols_of(false))
                .unwrap_or_else(|| raw_lines.iter().map(|(_, orig, _, _)| *orig).collect());
            let n = raw_lines.len();
            for (idx, ((li, _, text, _), c)) in raw_lines.into_iter().zip(cols).enumerate() {
                if idx + 1 == n {
                    body = text;
                    col = c;
                    depth = d;
                    origin = li;
                    width = width_in_source_columns(&body, enc);
                    prev = Some(ee);
                    started = true;
                } else {
                    out.push(OutLine::Formatted { origin: li, col: c, body: text });
                }
            }
            i = ee + 1;
            continue;
        }
        if t.has_tag(Tag::COMMENT) {
            let li = line_of[i];
            let mut raw = String::new();
            let mut j = i;
            while j < tokens.len() && line_of[j] == li {
                let u = &tokens[j];
                if u.has_tag(Tag::SEQUENCE_NUMBER_AREA)
                    || u.has_tag(Tag::INDICATOR_AREA)
                    || u.has_tag(Tag::IDENTIFICATION_AREA)
                    || u.has_tag(Tag::END_OF_LINE)
                {
                    break;
                }
                raw.push_str(u.text());
                j += 1;
            }
            let text = without_spaces_after(&raw).to_string();
            let cw = width_in_source_columns(&text, enc);
            if !started {
                col = base;
                depth = 0;
                origin = li;
                width = 0;
                body.clear();
            }
            let mut sep = i32::from(width > 0);
            if let Some(m) = margin {
                if col + width + sep + cw - 1 > m {
                    if width > 0 {
                        out.push(OutLine::Formatted { origin, col, body: std::mem::take(&mut body) });
                        width = 0;
                        col = col_of(depth + 1);
                        sep = 0;
                    }
                    if cw > 0 && col + width + cw - 1 > m {
                        return None;
                    }
                }
            }
             if sep > 0 {
                body.push(' ');
            }
            body.push_str(&text);
            // The comment ends its line; what follows continues at one more level.
            out.push(OutLine::Formatted { origin, col, body: std::mem::take(&mut body) });
            width = 0;
            started = false;
            prev = None;
            pending = Some((col_of(depth + 1), depth));
            i = j;
            continue;
        }
        let forced = pending.take();
        let (new_line, col2, depth2, origin2) = if let Some(&d) = breaks.get(&i) {
            (true, col_of(d), d, line_of[i])
        } else if let Some((c, d)) = forced {
            (true, c, d, line_of[i])
        } else if !started {
            (true, base, 0, line_of[i])
        } else {
            (false, col, depth, origin)
        };
        if new_line {
            if started && !body.is_empty() {
                out.push(OutLine::Formatted { origin, col, body: std::mem::take(&mut body) });
            }
            body.clear();
            width = 0;
            prev = None;
            col = clear_of_column_1(col2, t.text());
            depth = depth2;
            origin = origin2;
            started = true;
            unit_prefix_len = 0;
            unit_sep_w = 0;
            unit_content_width = 0;
        }
        let tw = width_in_source_columns(t.text(), enc);
        let glued = prev.is_some_and(|p| glued_pair(&tokens[p], t));
        let (mut sep, mut sep_w) = match prev {
            Some(p) if space_between(&tokens[p], t, behind(t, tokens[i + 1..].iter())) => (" ", 1),
            _ => ("", 0),
        };
        if !glued {
            unit_prefix_len = body.len();
            unit_sep_w = sep_w;
            unit_content_width = 0;
        }
        let mut total = width + sep_w + tw;
        if let Some(m) = margin {
            if col + total - 1 > m {
                if glued && width > 0 {
                    // Move the whole group to the next line.
                    let sep_bytes = unit_sep_w.max(0) as usize;
                    let content_start = (unit_prefix_len + sep_bytes).min(body.len());
                    let unit_part = body[content_start..].to_string();
                    let prefix = without_spaces_after(&body[..unit_prefix_len]).to_string();
                    if prefix.is_empty() {
                        return None;
                    }
                    out.push(OutLine::Formatted { origin, col, body: prefix });
                    body = unit_part;
                    width = unit_content_width;
                    col = clear_of_column_1(col_of(depth + 1), &body);
                    sep = "";
                    sep_w = 0;
                    total = width + tw;
                    unit_prefix_len = 0;
                    unit_sep_w = 0;
                    if col + total - 1 > m {
                        return None;
                    }
                } else if width > 0 {
                    // A new group: break before it.
                    out.push(OutLine::Formatted { origin, col, body: std::mem::take(&mut body) });
                    width = 0;
                    col = clear_of_column_1(col_of(depth + 1), t.text());
                    sep = "";
                    sep_w = 0;
                    total = tw;
                    unit_prefix_len = 0;
                    unit_sep_w = 0;
                    unit_content_width = 0;
                    if col + total - 1 > m {
                        return None;
                    }
                } else if col + total - 1 > m {
                    return None;
                }
            }
        }
        body.push_str(sep);
        body.push_str(t.text());
        width += sep_w + tw;
        if glued {
            unit_content_width += tw;
        } else {
            unit_content_width = tw;
        }
        prev = Some(i);
        i += 1;
    }
    if started && !body.is_empty() {
        out.push(OutLine::Formatted { origin, col, body });
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn next_number(step: u32, number: &mut u64) -> Result<String, Refusal> {
    *number += 1;
    let value = *number * u64::from(step);
    if value > 999_999 {
        return Err(Refusal::Renumber(format!("the line numbers would pass 999999 ({value})")));
    }
    Ok(format!("{:06}", value))
}

/// The text of a line as it is in the file: a tab which the reader made spaces of ([`Position::is_tab`](cobaltite_core::data::Position::is_tab))
/// once, also where its spaces are in two tokens.
fn with_its_tabs(line: &[TokenRef]) -> String {
    let mut text = String::new();
    let mut last = None;
    for t in line {
        for (i, c) in t.text().chars().enumerate() {
            let place = tokens::subtoken(t, i, i + 1).start().clone();
            let tab = (c == ' ' && place.is_tab()).then_some(place.position_in_line);
            match tab {
                Some(_) if tab == last => {}
                Some(_) => text.push('\t'),
                None => text.push(c),
            }
            last = tab;
        }
    }
    text
}

/// The lines of the EXEC blocks which have a tab behind the first text of a line, by their index: the block stays as it is, with its tabs.
/// The tab of a literal would else be spaces, about which a precompiler, which reads the block first, and USQ052 were not asked any more;
/// and moved, it would go to another stop. A tab before the text is layout.
fn lines_with_tabs(tokens: &[TokenRef], line_of: &[usize], exec_ranges: &HashMap<usize, usize>) -> HashSet<usize> {
    let mut found = HashSet::new();
    for (&start, &end) in exec_ranges {
        let mut text_on = None;
        let has_tab = (start..=end).any(|k| {
            let t = &tokens[k];
            let is_behind = text_on == Some(line_of[k]);
            if !t.text().trim_matches(LAYOUT).is_empty() && !t.has_tag(Tag::SEQUENCE_NUMBER_AREA) && !t.has_tag(Tag::INDICATOR_AREA) {
                text_on = Some(line_of[k]);
            }
            text_on == Some(line_of[k]) && t.ranges().iter().any(|r| r.start.is_tab()) && (is_behind || !t.text().starts_with(LAYOUT))
        });
        if has_tab {
            found.extend(line_of[start]..=line_of[end]);
        }
    }
    found
}

/// The text laid out, and the numbers of the lines which keep their tabs.
fn layout(tree: &Rc<Tree>, text: &str, style: &Style, dialect: Option<Dialect>) -> Result<(String, HashSet<i32>), Refusal> {
    if style.renumber == Some(0) {
        return Err(Refusal::Renumber("the step of --renumber must not be zero".into()));
    }
    // The columns of the reader: bytes of the encoding where the dialect counts them so
    // ([`Dialect::counts_bytes`]), else the width of the characters.
    let encoding = if dialect.as_ref().is_some_and(|d| d.counts_bytes()) { byte_encoding() } else { None };
    let enc = encoding.as_deref();
    let (protected, exec_tokens, exec_keys) = protected_sets(tree);
    let area_a = area_a_starts(tree);
    let mut tokens = tree.tokens();
    let lines = build_lines(&tokens, &protected, &exec_tokens);
    if lines.is_empty() {
        let mut out = String::new();
        let all: String = tree.all_text();
        if let Some(rest) = text.strip_prefix(all.as_str()) {
            out.push_str(rest);
        }
        return Ok((out, HashSet::new()));
    }
    let mut line_of = vec![0usize; tokens.len()];
    for (li, l) in lines.iter().enumerate() {
        for i in l.start..=l.end {
            line_of[i] = li;
        }
    }
    let changed = changed_words(tree, dialect, style.case);
    for t in tokens.iter_mut() {
        if let Some(text) = changed.get(&key(t)) {
            *t = t.with_text(text.clone());
        }
    }
    let mut pos: HashMap<(i32, i32), usize> = HashMap::new();
    for (i, t) in tokens.iter().enumerate() {
        let s = t.start();
        pos.insert((s.linenumber, s.position_in_line), i);
    }
    let mut exec_ranges: HashMap<usize, usize> = HashMap::new();
    for (a, b) in exec_keys {
        if let (Some(&start), Some(&end)) = (pos.get(&a), pos.get(&b)) {
            if start <= end {
                exec_ranges.entry(start).or_insert(end);
            }
        }
    }
    let with_tabs = lines_with_tabs(&tokens, &line_of, &exec_ranges);
    let mut info = StatementInfo::default();
    if style.one_statement_per_line {
        walk_statements(tree, &pos, 0, 0, &mut info);
    }
    // The clean sentences, laid out as statements.
    let mut sentence_starts: HashMap<usize, usize> = HashMap::new();
    let mut accepted: Vec<(usize, usize, Vec<OutLine>)> = Vec::new();
    if style.one_statement_per_line {
        let mut candidates = info.sentences.clone();
        candidates.sort();
        candidates.dedup();
        let mut last_end: Option<usize> = None;
        for (s, e) in candidates {
            if let Some(le) = last_end {
                if s <= le {
                    continue;
                }
            }
            if s > e || e >= tokens.len() {
                continue;
            }
            let mut clean = true;
            let mut first_format: Option<LineFormat> = None;
            for i in s..=e {
                let k = key(&tokens[i]);
                if protected.contains(&k) && !exec_tokens.contains(&k) {
                    clean = false;
                    break;
                }
                let l = &lines[line_of[i]];
                if l.verbatim || with_tabs.contains(&line_of[i]) {
                    clean = false;
                    break;
                }
                match first_format {
                    None => first_format = Some(l.format),
                    Some(f) if f != l.format => {
                        clean = false;
                        break;
                    }
                    _ => {}
                }
            }
            if !clean || !(s..=e).any(|i| info.statement_starts.contains(&i)) {
                continue;
            }
            // A comment at the end of the last line stays with it.
            let last_line = line_of[e];
            let mut e_ext = e;
            let mut j = e + 1;
            while j < tokens.len() && line_of[j] == last_line {
                let t = &tokens[j];
                if t.has_tag(Tag::SEQUENCE_NUMBER_AREA)
                    || t.has_tag(Tag::INDICATOR_AREA)
                    || t.has_tag(Tag::IDENTIFICATION_AREA)
                    || t.has_tag(Tag::END_OF_LINE)
                {
                    break;
                }
                if t.has_tag(Tag::WHITESPACE) {
                    j += 1;
                    continue;
                }
                if t.has_tag(Tag::COMMENT) {
                    e_ext = j;
                    j += 1;
                    continue;
                }
                break;
            }
            if let Some(ols) = lay_out_sentence(&tokens, s, e_ext, &line_of, &lines, &info.breaks, style, &exec_ranges, enc) {
                let idx = accepted.len();
                sentence_starts.insert(s, idx);
                last_end = Some(e_ext);
                accepted.push((s, e_ext, ols));
            }
        }
    }
     let mut accepted_lines: HashSet<usize> = HashSet::new();
    for (s, e, _) in &accepted {
        for k in *s..=*e {
            accepted_lines.insert(line_of[k]);
        }
    }
    // All the rest, line by line.
    let mut out_lines: Vec<OutLine> = Vec::new();
    let is_code = |k: usize| {
        let t = &tokens[k];
        !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::COMMENT) && !t.has_tag(Tag::END_OF_LINE)
    };
    let mut i = 0;
    while i < tokens.len() {
        if let Some(&si) = sentence_starts.get(&i) {
            out_lines.extend(accepted[si].2.iter().cloned());
            i = accepted[si].1 + 1;
            continue;
        }
        let li = line_of[i];
        let l = &lines[li];
        if with_tabs.contains(&li) {
            let numbered = l.numeric_seq && style.renumber.is_some();
            let kept: Vec<TokenRef> = (l.start..=l.end).filter(|&k| !(numbered && Some(k) == l.seq) && Some(k) != l.eol).map(|k| tokens[k].clone()).collect();
            let text = with_its_tabs(&kept);
            out_lines.push(if numbered { OutLine::Raw { origin: li, text } } else { OutLine::AsWritten { origin: li, text } });
            i = l.end + 1;
            continue;
        }
        if l.verbatim || (l.exec_line && !accepted_lines.contains(&li)) {
            let mut raw = String::new();
            for k in l.start..=l.end {
                if Some(k) == l.seq || Some(k) == l.eol {
                    continue;
                }
                raw.push_str(tokens[k].text());
            }
            out_lines.push(OutLine::Raw { origin: li, text: raw });
            i = l.end + 1;
            continue;
        }
        let start_i = i;
        let mut j = i;
        while j < tokens.len() && line_of[j] == li && !sentence_starts.contains_key(&j) {
            j += 1;
        }
        let body_idx: Vec<usize> = (start_i..j)
            .filter(|&k| Some(k) != l.seq && Some(k) != l.indicator && Some(k) != l.ident && Some(k) != l.eol)
            .collect();
        let code: Vec<usize> = body_idx.iter().copied().filter(|&k| is_code(k)).collect();
        if code.is_empty() {
            if let Some(&c) = body_idx.iter().find(|&&k| tokens[k].has_tag(Tag::COMMENT) && !tokens[k].has_tag(Tag::WHITESPACE)) {
                let raw = as_it_was(&body_idx, &tokens);
                let col = tokens[c].start().column().max(AREA_A);
                out_lines.push(OutLine::Formatted { origin: li, col, body: raw });
            }
            i = j;
            continue;
        }
        let first = &tokens[code[0]];
        let second = code.get(1).map(|&k| &tokens[k]);
        let area_a_line = line_is_area_a(first, second, &area_a);
        let (start_col, margin, cont_col) = match l.format {
            LineFormat::Fixed => (if area_a_line { AREA_A } else { AREA_B }, Some(FIXED_MARGIN), AREA_B),
            LineFormat::Free => (clear_of_column_1(1, first.text()), style.width, 1 + style.indent.max(0)),
            _ => (if area_a_line { AREA_A } else { AREA_B }, None, AREA_B),
        };
        let body_tokens: Vec<TokenRef> = body_idx.iter().map(|&k| tokens[k].clone()).collect();
        // Nothing inside an EXEC block changes, also where it begins or ends on the line of another sentence.
        let of_exec = body_tokens.iter().any(|t| exec_tokens.contains(&key(t)));
        match reflow(&body_tokens, start_col, margin, cont_col, enc).filter(|_| !of_exec) {
            Some(bodies) => {
                for (bi, b) in bodies.into_iter().enumerate() {
                    let col = if bi == 0 { start_col } else { clear_of_column_1(cont_col, &b) };
                    out_lines.push(OutLine::Formatted { origin: li, col, body: b });
                }
            }
            None => {
                let raw = as_it_was(&body_idx, &tokens);
                let col = first.start().column();
                out_lines.push(OutLine::Formatted { origin: li, col, body: raw });
            }
        }
        i = j;
    }
     // Write them.
    let mut out = String::new();
    let mut used = vec![false; lines.len()];
    let mut last_eol = String::from("\n");
    let mut number: u64 = 0;
    let n = out_lines.len();
    for (idx, ol) in out_lines.iter().enumerate() {
        let is_last = idx + 1 == n;
        let (line, origin) = match ol {
            OutLine::AsWritten { origin, text } => {
                used[*origin] = true;
                (text.clone(), *origin)
            }
            OutLine::Raw { origin, text } => {
                let l = &lines[*origin];
                let mut line = String::new();
                if let Some(si) = l.seq {
                    if l.numeric_seq && style.renumber.is_some() {
                        line.push_str(&next_number(style.renumber.unwrap(), &mut number)?);
                    } else {
                        line.push_str(tokens[si].text());
                    }
                }
                line.push_str(text);
                used[*origin] = true;
                (line, *origin)
            }
            OutLine::Formatted { origin, col, body } => {
                let l = &lines[*origin];
                let mut line = String::new();
                if let Some(si) = l.seq {
                    if l.numeric_seq && style.renumber.is_some() {
                        line.push_str(&next_number(style.renumber.unwrap(), &mut number)?);
                    } else if !used[*origin] {
                        line.push_str(tokens[si].text());
                    } else {
                        line.push_str(&" ".repeat(width_in_source_columns(tokens[si].text(), enc).max(0) as usize));
                    }
                }
                if let Some(ii) = l.indicator {
                    if !used[*origin] {
                        line.push_str(tokens[ii].text());
                    } else {
                        line.push(' ');
                    }
                }
                let w = width_in_source_columns(&line, enc);
                if w < col - 1 {
                    line.push_str(&" ".repeat((col - 1 - w) as usize));
                }
                line.push_str(body);
                if !used[*origin] {
                    if let Some(id) = l.ident {
                        let lw = width_in_source_columns(&line, enc);
                        if lw < 72 {
                            line.push_str(&" ".repeat((72 - lw) as usize));
                        }
                        line.push_str(tokens[id].text());
                    }
                }
                used[*origin] = true;
                (line, *origin)
            }
        };
        out.push_str(&line);
        let eol = match lines[origin].eol.map(|e| tokens[e].text().to_string()) {
            Some(e) => {
                last_eol = e.clone();
                e
            }
            None if !is_last => last_eol.clone(),
            None => String::new(),
        };
        out.push_str(&eol);
    }
    // What is after the last token, which the tree does not keep.
    let all: String = tree.all_text();
    if let Some(rest) = text.strip_prefix(all.as_str()) {
        out.push_str(rest);
    }
    let numbers = with_tabs.iter().map(|&li| tokens[lines[li].start].start().linenumber).collect();
    Ok((out, numbers))
}

/// What makes the program: the nodes and the tokens, without whitespace, line ends, the sequence
/// and identification areas and positions. Comments are in it, with their text without spaces at
/// the end, so that none gets lost, and each line of an EXEC block with the spaces inside it, as
/// they can be part of a literal or of the text which goes to a browser.
pub fn shape(tree: &Tree) -> Vec<String> {
    shape_with(tree, &HashMap::new())
}

/// As [`shape`], with the words which `--case` changes as it writes them ([`changed_words`]).
fn shape_with(tree: &Tree, changed: &HashMap<(i32, i32), String>) -> Vec<String> {
    let mut out = Vec::new();
    shape_into(tree, &mut out, changed);
    out
}

fn shape_into(tree: &Tree, out: &mut Vec<String>, changed: &HashMap<(i32, i32), String>) {
    if let Some(token) = tree.token() {
        if token.has_tag(Tag::WHITESPACE)
            || token.has_tag(Tag::END_OF_LINE)
            || token.has_tag(Tag::SEQUENCE_NUMBER_AREA)
            || token.has_tag(Tag::IDENTIFICATION_AREA)
        {
            return;
        }
        let text = without_spaces_after(changed.get(&key(token)).map_or(token.text(), String::as_str));
        if !text.is_empty() {
            out.push(text.to_string());
        }
        return;
    }
    let name = tree.name().unwrap_or_default();
    out.push(format!("({name}"));
    if is_exec(name) {
        let mut line = String::new();
        for t in tree.tokens() {
            if t.has_tag(Tag::END_OF_LINE) {
                out.push(std::mem::take(&mut line).trim_matches(LAYOUT).to_string());
            } else if !t.has_tag(Tag::SEQUENCE_NUMBER_AREA) && !t.has_tag(Tag::IDENTIFICATION_AREA) {
                line.push_str(t.text());
            }
        }
        out.push(line.trim_matches(LAYOUT).to_string());
    }
    for c in tree.children() {
        shape_into(&c, out, changed);
    }
    out.push(")".into());
}

/// Whether a node is an EXEC block, by its name.
fn is_exec(name: &str) -> bool {
    name.starts_with("exec") && name.ends_with("Statement")
}

/// Where two shapes first differ, if they do.
pub fn difference(a: &[String], b: &[String]) -> Option<String> {
    let at = a.iter().zip(b).position(|(x, y)| x != y);
    match at {
        Some(i) => Some(format!("at item {i}: {:?} became {:?}", a[i], b[i])),
        None if a.len() != b.len() => Some(format!("{} items became {}", a.len(), b.len())),
        None => None,
    }
}
