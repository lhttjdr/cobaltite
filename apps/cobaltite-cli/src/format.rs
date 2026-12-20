//! `cobaltite format`: the layout of a source file, which changes nothing else (docs/formatter.md).
//!
//! The file is parsed without preprocessing, so the tree has only its own text: what COPY brings
//! in and what REPLACE makes are not in it. What the parser did not understand is refused. The
//! result is parsed again, and its tree has to be the same as the first one but for whitespace,
//! line ends and positions ([`shape`]); otherwise it is a defect of the formatter, and nothing is
//! written.

use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use cobaltite_cobol::util::width_in_columns;
use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_core::util::{decode_bytes_with, encode_with, end_of_text};
use cobaltite_parser::{CobolParser, ParseResults};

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
    /// Text which the parser did not understand, by line and column.
    NotUnderstood(Vec<String>),
    /// The result is not the same program: a defect of the formatter.
    Changed(String),
    /// The bytes of the file are not all characters of its encoding, so they cannot be written
    /// back as they were.
    NotEncoded(String),
    /// `--renumber` would give numbers longer than the sequence area.
    Renumber(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotParsed(why) => write!(f, "not formatted, as it cannot be parsed: {why}"),
            Refusal::NotUnderstood(places) => {
                write!(f, "not formatted, as the parser did not understand the text at {}", places.join(", "))
            }
            Refusal::NotEncoded(how) => write!(f, "not formatted, as {how}"),
            Refusal::Renumber(how) => write!(f, "not formatted, as {how}"),
            Refusal::Changed(how) => write!(f, "not formatted: the result would not be the same program ({how}); this is a defect of the formatter"),
        }
    }
}

/// The style options of the layout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    /// `--renumber[=STEP]`: number the numbered lines again, 000010, 000020, ... by default.
    pub renumber: Option<u32>,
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
    let mark = if bytes.starts_with(b"\xEF\xBB\xBF") { 3 } else { 0 };
    let end = if cuts_ctrl_z { mark + end_of_text(&bytes[mark..]) } else { bytes.len() };
    let text = decode_bytes_with(&bytes[mark..end], encoding);
    let name = encoding.unwrap_or("UTF-8");
    if encode_with(&text, encoding).ok().as_deref() != Some(&bytes[mark..end]) {
        return Err(Refusal::NotEncoded(format!("not all of its bytes are characters of {name}")));
    }
    let out = format_text_with(parser, file, &text, style)?;
    let encoded = encode_with(&out, encoding)
        .map_err(|c| Refusal::NotEncoded(format!("{c:?} of the result is not a character of {name}")))?;
    let mut all = Vec::with_capacity(bytes.len());
    all.extend_from_slice(&bytes[..mark]);
    all.extend_from_slice(&encoded);
    all.extend_from_slice(&bytes[end..]);
    Ok(all)
}

/// The text of a source file, laid out; `file` is its name, for COPY and the messages.
pub fn format_text(parser: &CobolParser, file: Option<&Path>, text: &str) -> Result<String, Refusal> {
    format_text_with(parser, file, text, &Style::default())
}

/// As [`format_text`], with a style.
pub fn format_text_with(parser: &CobolParser, file: Option<&Path>, text: &str, style: &Style) -> Result<String, Refusal> {
    let results = parser.parse_text(file, text);
    let tree = understood(&results)?;
    let out = layout(&tree, text, style)?;
    let again = parser.parse_text(file, &out);
    let tree_again = understood(&again).map_err(|r| Refusal::Changed(format!("the result is {r}")))?;
    if let Some(how) = difference(&shape(&tree), &shape(&tree_again)) {
        return Err(Refusal::Changed(how));
    }
    Ok(out)
}

/// The tree, if all of it was understood.
fn understood(results: &ParseResults) -> Result<Rc<Tree>, Refusal> {
    let tree = match &results.tree {
        Some(t) if results.valid && results.errors.is_empty() => t.clone(),
        _ => {
            let why: Vec<String> = results.errors.iter().map(|m| m.to_string()).collect();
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

/// The tokens of each line: every line ends at an END_OF_LINE token.
fn lines_of(tree: &Tree) -> Vec<Vec<TokenRef>> {
    let mut lines = Vec::new();
    let mut current = Vec::new();
    for token in tree.tokens() {
        let end = token.has_tag(Tag::END_OF_LINE);
        current.push(token);
        if end {
            lines.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineFormat {
    Fixed,
    Variable,
    /// Free, tandem, or nothing known: kept as it is.
    Other,
}

fn line_format(tokens: &[TokenRef]) -> LineFormat {
    if tokens.iter().any(|t| t.has_tag(Tag::FREE) || t.has_tag(Tag::TANDEM)) {
        return LineFormat::Other;
    }
    if tokens.iter().any(|t| t.has_tag(Tag::VARIABLE)) {
        return LineFormat::Variable;
    }
    if tokens.iter().any(|t| t.has_tag(Tag::FIXED)) {
        return LineFormat::Fixed;
    }
    LineFormat::Other
}

/// The tokens of EXEC blocks and of pseudo-text, which are not laid out.
fn protected_tokens(tree: &Rc<Tree>) -> HashSet<(i32, i32)> {
    fn walk(node: &Rc<Tree>, set: &mut HashSet<(i32, i32)>) {
        let protect = match node.name() {
            Some(name) => {
                (name.starts_with("exec") && name.ends_with("Statement"))
                    || name.contains("pseudo")
                    || matches!(name, "copyStatement" | "copyStatementBody" | "replaceStatement" | "replacing")
            }
            None => false,
        };
        if protect {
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
    set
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

/// Whether there is a space between two tokens of a line.
fn space_between(prev: &TokenRef, next: &TokenRef, next_is_decimal_point: bool) -> bool {
    let np = next.text();
    let pp = prev.text();
    // A `.` which starts a decimal literal, as in `.005`, is no full stop.
    if !next_is_decimal_point && matches!(np, "," | ";" | "." | ")" | ":") {
        return false;
    }
    if matches!(pp, "(" | ":") {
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
    /// A token, and whether it is the `.` which begins a decimal literal like `.005`, next to
    /// its digits: it is not a full stop.
    Code(TokenRef, bool),
    /// The text of a comment at the end of the line, from `*>` on.
    Comment(String),
}

/// The body of a line begun at `start_col`, in lines which fit `margin` (the column of the last
/// character). `None` if a token cannot fit: the line then stays as it was.
fn reflow(body: &[TokenRef], start_col: i32, margin: Option<i32>) -> Option<Vec<String>> {
    let mut units = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let t = &body[i];
        if t.has_tag(Tag::COMMENT) {
            let mut text = String::new();
            for u in &body[i..] {
                text.push_str(u.text());
            }
            units.push(Unit::Comment(text.trim_end().to_string()));
            break;
        }
        if !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::END_OF_LINE) {
            let decimal_point = t.text() == "."
                && body[i + 1..]
                    .iter()
                    .find(|u| !u.has_tag(Tag::WHITESPACE) && !u.has_tag(Tag::END_OF_LINE) && !u.has_tag(Tag::COMMENT))
                    .is_some_and(|n| n.has_tag(Tag::NUMBER) && adjacent(t, n));
            units.push(Unit::Code(t.clone(), decimal_point));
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
            Unit::Code(t, decimal_point) => {
                let tw = width_in_columns(t.text());
                let (mut sep, mut sep_width) = match &prev {
                    Some(p) if space_between(p, &t, decimal_point) => (" ", 1),
                    _ => ("", 0),
                };
                let mut total = cur_width + sep_width + tw;
                if let Some(m) = margin {
                    if col + total - 1 > m {
                        if cur_width > 0 {
                            out.push(std::mem::take(&mut cur));
                            cur_width = 0;
                            col = AREA_B;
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
                let cw = width_in_columns(&text);
                let mut sep = if cur_width > 0 { 1 } else { 0 };
                if let Some(m) = margin {
                    if col + cur_width + sep + cw - 1 > m {
                        if cur_width > 0 {
                            out.push(std::mem::take(&mut cur));
                            cur_width = 0;
                            col = AREA_B;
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

/// The text laid out.
fn layout(tree: &Rc<Tree>, text: &str, style: &Style) -> Result<String, Refusal> {
    if style.renumber == Some(0) {
        return Err(Refusal::Renumber("the step of --renumber must not be zero".into()));
    }
    let protected = protected_tokens(tree);
    let area_a = area_a_starts(tree);
    let mut out = String::new();
    let mut last_eol = "\n".to_string();
    let mut number: u64 = 0;
    let mut next_number = |step: u32| -> Result<String, Refusal> {
        number += 1;
        let value = number * u64::from(step);
        if value > 999_999 {
            return Err(Refusal::Renumber(format!("the line numbers would pass 999999 ({value})")));
        }
        Ok(format!("{:06}", value))
    };
    for tokens in lines_of(tree) {
        let find = |tag: Tag| tokens.iter().position(|t| t.has_tag(tag));
        let seq = find(Tag::SEQUENCE_NUMBER_AREA);
        let indicator = find(Tag::INDICATOR_AREA);
        let ident = find(Tag::IDENTIFICATION_AREA);
        let eol = find(Tag::END_OF_LINE);
        let body: Vec<TokenRef> = tokens
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != seq && Some(*i) != indicator && Some(*i) != ident && Some(*i) != eol)
            .map(|(_, t)| t.clone())
            .collect();
        let format = line_format(&tokens);
        let has_directive = tokens.iter().any(|t| {
            t.has_any_tag(&[Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::SOURCE_FORMAT_DIRECTIVE, Tag::SOURCE_LISTING_DIRECTIVE])
        });
        let indicator_blank = indicator.is_none_or(|i| tokens[i].text().trim().is_empty());
        let is_protected = tokens.iter().any(|t| protected.contains(&key(t)));
        let is_code = |t: &TokenRef| !t.has_tag(Tag::WHITESPACE) && !t.has_tag(Tag::COMMENT) && !t.has_tag(Tag::END_OF_LINE);
        let code_count = body.iter().filter(|t| is_code(t)).count();
        let reflowable = format != LineFormat::Other && !has_directive && !is_protected && indicator_blank && code_count > 0;
        let mut code = body.iter().filter(|t| is_code(t));
        let first_code = code.next();
        let second_code = code.next();
        let area_a_line = first_code.is_some_and(|f| line_is_area_a(f, second_code, &area_a));
        let start_col = if area_a_line { AREA_A } else { AREA_B };
        let margin = (format == LineFormat::Fixed).then_some(FIXED_MARGIN);
        let reflowed = if reflowable {
            reflow(&body, start_col, margin).map(|lines| -> Vec<(i32, String)> {
                lines.into_iter().enumerate().map(|(i, b)| (if i == 0 { start_col } else { AREA_B }, b)).collect()
            })
        } else {
            None
        };
        let seq_text = seq.map(|i| tokens[i].text().to_string());
        let numeric_seq = seq.is_some_and(|i| {
            let t = tokens[i].text().trim();
            !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
        });
        let eol_text = eol.map(|i| tokens[i].text().to_string());
        if let Some(lines) = reflowed {
            let n = lines.len();
            let mut seqs: Vec<Option<String>> = Vec::with_capacity(n);
            for i in 0..n {
                if let (Some(step), true) = (style.renumber, numeric_seq) {
                    seqs.push(Some(next_number(step)?));
                } else if i == 0 {
                    seqs.push(seq_text.clone());
                } else {
                    seqs.push(seq_text.as_ref().map(|s| " ".repeat(width_in_columns(s).max(0) as usize)));
                }
            }
            let indicator0 = indicator.map(|i| tokens[i].text().to_string());
            let ident_text = ident.map(|i| tokens[i].text().to_string());
            for (i, ((col, body_text), seq_text)) in lines.iter().zip(seqs).enumerate() {
                let mut line = String::new();
                if let Some(s) = &seq_text {
                    line.push_str(s);
                }
                if i == 0 {
                    if let Some(ind) = &indicator0 {
                        line.push_str(ind);
                    }
                } else if indicator0.is_some() {
                    line.push(' ');
                }
                let w = width_in_columns(&line);
                line.push_str(&" ".repeat((col - 1 - w).max(0) as usize));
                line.push_str(body_text);
                if i == 0 {
                    if let Some(id) = &ident_text {
                        let lw = width_in_columns(&line);
                        if lw < 72 {
                            line.push_str(&" ".repeat((72 - lw) as usize));
                        }
                        line.push_str(id);
                    }
                }
                let e = match (&eol_text, i + 1 == n) {
                    (Some(e), _) => {
                        last_eol = e.clone();
                        e.as_str()
                    }
                    (None, false) => last_eol.as_str(),
                    (None, true) => "",
                };
                out.push_str(&line);
                out.push_str(e);
            }
        } else {
            // As it was, with its sequence number numbered again if it has one.
            let new_seq = match (style.renumber, numeric_seq) {
                (Some(step), true) => Some(next_number(step)?),
                _ => None,
            };
            for (i, t) in tokens.iter().enumerate() {
                if Some(i) == eol {
                    continue;
                }
                if Some(i) == seq {
                    match &new_seq {
                        Some(s) => out.push_str(s),
                        None => out.push_str(t.text()),
                    }
                } else {
                    out.push_str(t.text());
                }
            }
            if let Some(e) = eol_text {
                last_eol = e.clone();
                out.push_str(&e);
            }
        }
    }
    // What is after the last token, which the tree does not keep.
    let all: String = tree.all_text();
    if let Some(rest) = text.strip_prefix(all.as_str()) {
        out.push_str(rest);
    }
    Ok(out)
}

/// What makes the program: the nodes and the tokens, without whitespace, line ends, the sequence
/// and identification areas and positions. Comments are in it, with their text without spaces at
/// the end, so that none gets lost.
pub fn shape(tree: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    shape_into(tree, &mut out);
    out
}

fn shape_into(tree: &Tree, out: &mut Vec<String>) {
    if let Some(token) = tree.token() {
        if token.has_tag(Tag::WHITESPACE)
            || token.has_tag(Tag::END_OF_LINE)
            || token.has_tag(Tag::SEQUENCE_NUMBER_AREA)
            || token.has_tag(Tag::IDENTIFICATION_AREA)
        {
            return;
        }
        let text = token.text();
        let text = text.trim_end();
        if !text.is_empty() {
            out.push(text.to_string());
        }
        return;
    }
    out.push(format!("({}", tree.name().unwrap_or_default()));
    for c in tree.children() {
        shape_into(&c, out);
    }
    out.push(")".into());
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
