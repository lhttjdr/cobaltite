//! `cobaltite format`: the layout of a source file, which changes nothing else (docs/formatter.md).
//!
//! The file is parsed without preprocessing, so the tree has only its own text: what COPY brings
//! in and what REPLACE makes are not in it. What the parser did not understand is refused. The
//! result is parsed again, and its tree has to be the same as the first one but for whitespace,
//! line ends and positions ([`shape`]); otherwise it is a defect of the formatter, and nothing is
//! written.

use std::path::Path;
use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::util::{decode_bytes_with, encode_with, end_of_text};
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, ParseResults};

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
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotParsed(why) => write!(f, "not formatted, as it cannot be parsed: {why}"),
            Refusal::NotUnderstood(places) => {
                write!(f, "not formatted, as the parser did not understand the text at {}", places.join(", "))
            }
            Refusal::NotEncoded(how) => write!(f, "not formatted, as {how}"),
            Refusal::Changed(how) => write!(f, "not formatted: the result would not be the same program ({how}); this is a defect of the formatter"),
        }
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
    let mark = if bytes.starts_with(b"\xEF\xBB\xBF") { 3 } else { 0 };
    let end = if cuts_ctrl_z { mark + end_of_text(&bytes[mark..]) } else { bytes.len() };
    let text = decode_bytes_with(&bytes[mark..end], encoding);
    let name = encoding.unwrap_or("UTF-8");
    if encode_with(&text, encoding).ok().as_deref() != Some(&bytes[mark..end]) {
        return Err(Refusal::NotEncoded(format!("not all of its bytes are characters of {name}")));
    }
    let out = format_text(parser, file, &text)?;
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
    let results = parser.parse_text(file, text);
    let tree = understood(&results)?;
    let out = layout(&tree, text);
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

/// The text laid out. For now every token as it was: the round trip, which the checks of the
/// steps to come build on (docs/formatter.md, step 2).
fn layout(tree: &Tree, text: &str) -> String {
    let mut out = tree.all_text();
    // What is after the last token, which the tree does not keep: the end of the last line.
    if let Some(rest) = text.strip_prefix(out.as_str()) {
        out.push_str(rest);
    }
    out
}

/// What makes the program: the nodes and the tokens, without whitespace, line ends, sequence
/// numbers and positions. Comments are in it, with their text without spaces at the end, so
/// that none gets lost.
pub fn shape(tree: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    shape_into(tree, &mut out);
    out
}

fn shape_into(tree: &Tree, out: &mut Vec<String>) {
    if let Some(token) = tree.token() {
        if token.has_tag(Tag::WHITESPACE) || token.has_tag(Tag::END_OF_LINE) || token.has_tag(Tag::SEQUENCE_NUMBER_AREA) {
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
