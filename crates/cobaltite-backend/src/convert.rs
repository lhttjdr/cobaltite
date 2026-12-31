//! Maps a [`ParseOutcome`] onto the frontend model of `cobaltite_api`: tokens
//! with char offsets and highlighting categories, the syntax tree, the
//! outline, messages and metrics. Also maps XPath results onto query hits.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_api::{
    ExpandedLine, ExpandedToken, Expansion, HitKind, Location, Message, Metrics, OutlineItem, OutlineKind, ParserSettings, Position as ApiPosition, QueryHit, ReadInputs, Severity,
    SqlPrecompiler, TokenInfo, TreeNode,
};
use cobaltite_core::inputs::Inputs;
use cobaltite_core::data::{Data, Position, Tag, Token, TokenRef};
use cobaltite_core::sources::{canonical_name, SourceBytes};
use cobaltite_core::targets::all_tokens;
use cobaltite_core::trees::Tree;
use cobaltite_core::util::{FastMap, FastSet};
use cobaltite_semantics::inherited::{Copied, Inherited};
use cobaltite_semantics::{Issue, Model};
use cobaltite_xpath::{Mode, Node, Value};

use crate::parser::ParseOutcome;

/// The span of a tree node, indexed by node id.
#[derive(Clone, Copy, Debug, Default)]
pub struct Span {
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

/// What is kept of a parse for later XPath queries.
pub struct Retained {
    pub tree: Option<Rc<Tree>>,
    /// Whether the whole text was parsed, so that a program which is not found is none.
    pub is_whole: bool,
    pub mode: Mode,
    /// Brings names of its own.
    pub sql: SqlPrecompiler,
    /// The options of Pro*COBOL from outside the sources.
    pub oracle: cobaltite_rules::oracle::OracleOptions,
    pub transactions: Arc<HashMap<String, String>>,
    /// Those of Micro Focus from outside the source.
    pub directives: Arc<cobaltite_grammars::dialects::Directives>,
    /// The codes of the characters of the source and its copybooks which their encoding has more than
    /// one code for ([`ParseOutcome::source_bytes`]), for the model and the graph.
    pub source_bytes: Arc<cobaltite_core::sources::SourceBytes>,
    /// The problems of preprocessing with where each is ([`ParseOutcome::preprocessing`]): the graph
    /// tells them in the warnings of the unit.
    pub preprocessing: Vec<cobaltite_parser::Problem>,
    /// The statements which bring in the text of a file ([`cobaltite_parser::ParseResults::inclusions`]), for the graph.
    pub inclusions: cobaltite_core::trees::Inclusions,
    /// The encoding of the file, for its text where it was not read (from an editor), as [`program_encoding`] gives
    /// it: that of an `[[override]]` of the project for the file, else that of the sources, UTF-8 where it begins with
    /// the byte order mark of UTF-8 (GUID-8D8BB85B). Always given: see `cobaltite_semantics::Options::encoding`.
    pub encoding: String,
    pub file: MainFile,
    node_ids: FastMap<*const Tree, u32>,
    spans: Vec<Span>,
    /// What came of [`Retained::inherit`].
    inherited: Option<Inherited>,
    /// The tree as the file has it, where `tree` has data of other classes since [`Retained::inherit`].
    own: Option<Rc<Tree>>,
    /// The nodes there were before [`Retained::inherit`], also those which it took out of the tree: they are kept so that
    /// no other node gets the address of one, by which `node_ids` has them.
    _before: Vec<Rc<Tree>>,
    /// The files read for [`Retained::inherit`], and which ones classes were looked for in.
    pub read_for_classes: ReadInputs,
}

/// The converted parse.
pub struct Converted {
    pub tokens: Vec<TokenInfo>,
    pub expansions: Vec<Expansion>,
    pub tree: Option<TreeNode>,
    pub outline: Vec<OutlineItem>,
    pub messages: Vec<Message>,
    pub metrics: Metrics,
    pub retained: Retained,
}

fn key(t: &TokenRef) -> *const Token {
    Rc::as_ptr(t)
}

/// The file which is parsed. Positions have its canonical name, which can be
/// another one than it was asked for by: with a link, a short name of Windows,
/// or letters in another case. It is always called what it was asked for by.
pub struct MainFile {
    pub name: String,
    canonical: Rc<str>,
}

impl MainFile {
    fn new(name: &str) -> MainFile {
        MainFile { name: name.to_string(), canonical: canonical_name(Path::new(name)) }
    }

    /// The name of the file which a position is in.
    pub fn name_at<'a>(&'a self, at: &'a Position) -> &'a str {
        at.resource_name().filter(|n| **n != *self.canonical).unwrap_or(&self.name)
    }

    fn has(&self, at: &Position) -> bool {
        self.name_at(at) == self.name
    }
}

fn location(file: &MainFile, start: &Position, end: &Position) -> Location {
    Location {
        resource: file.name_at(start).to_string(),
        start: ApiPosition { line: start.linenumber.max(0) as u32, column: start.position_in_line.max(0) as u32 },
        end: ApiPosition { line: end.linenumber.max(0) as u32, column: end.position_in_line.max(0) as u32 },
    }
}

fn replacing_chain(file: &MainFile, token: &Token) -> Vec<Location> {
    token.inclusions().map(|r| location(file, &r.start, &r.end)).collect()
}

/// Whitespace, line ends and comments: tokens which do not delimit nodes.
fn is_filler(t: &Token) -> bool {
    t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE, Tag::COMMENT])
        || (t.has_tag(Tag::SEPARATOR) && t.text().trim().is_empty())
}

/// `Metrics.isSignificantToken`.
fn is_significant(t: &Token) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_tag(Tag::COMMENT)
        && !(t.has_tag(Tag::SEPARATOR) && t.text().trim().is_empty())
}

fn categories(t: &Token) -> Vec<String> {
    let mut c: Vec<&str> = Vec::new();
    let blank = t.text().trim().is_empty();
    if t.has_tag(Tag::COMMENT) {
        c.push("comment");
    }
    if t.has_tag(Tag::COMPILER_DIRECTIVE) || t.has_tag(Tag::SOURCE_FORMAT_DIRECTIVE) || t.has_tag(Tag::SOURCE_LISTING_DIRECTIVE) {
        c.push("directive");
    }
    if t.has_any_tag(&[Tag::SKIPPED, Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA]) {
        c.push("skipped");
    }
    if t.has_tag(Tag::STRING) {
        c.push("string");
    }
    if t.has_tag(Tag::NUMBER) {
        c.push("number");
    }
    if t.has_tag(Tag::WORD) {
        c.push("word");
    }
    if t.has_tag(Tag::SEPARATOR) && !blank {
        c.push("separator");
    }
    if t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE]) || (blank && !t.has_tag(Tag::COMMENT)) {
        c.push("whitespace");
    }
    if !blank && t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) {
        if t.has_tag(Tag::WATER) {
            c.push("water");
        } else if t.has_tag(Tag::LAND) {
            c.push("land");
        }
    }
    if t.is_replacement() {
        c.push("replaced");
    }
    c.into_iter().map(String::from).collect()
}

/// An inclusive range of token indices.
type TokenRange = Option<(usize, usize)>;

struct Builder {
    file: MainFile,
    tokens: Vec<TokenInfo>,
    index: FastMap<*const Token, usize>,
    node_ids: FastMap<*const Tree, u32>,
    spans: Vec<Span>,
    /// Whether to make what is only there to be shown.
    is_shown: bool,
}

impl Builder {
    fn tokens(&mut self, all: &[TokenRef]) {
        let mut previous_end = 0usize;
        let mut operands: FastMap<(Option<Rc<str>>, i32), usize> = FastMap::default();
        for t in all {
            if self.index.contains_key(&key(t)) {
                continue;
            }
            // A word which REPLACING or REPLACE wrote over a copybook is the one of its operand, with a tag.
            let place = (t.start().resource().cloned(), t.start().position_in_file);
            if t.has_tag(Tag::OVER_COPYBOOK) && !t.is_replacement() {
                if let Some(&operand) = operands.get(&place) {
                    self.index.insert(key(t), operand);
                    continue;
                }
            }
            operands.entry(place).or_insert(self.tokens.len());
            let ranges: Vec<_> =
                t.ranges().iter().filter(|r| self.file.has(&r.start)).collect();
            let from_main = !ranges.is_empty() && !t.is_replacement();
            let (start, end, line, column) = if from_main {
                let first = &ranges[0].start;
                let last = &ranges[ranges.len() - 1].end;
                let start = (first.position_in_file - 1).max(0) as usize;
                let end = (last.position_in_file.max(0) as usize).max(start);
                (start, end, first.linenumber.max(0) as u32, first.position_in_line.max(0) as u32)
            } else {
                // From a copybook, or a replacement: no text of its own in
                // this file. Give it an empty range where it was inserted.
                let p = self.tokens.last();
                (previous_end, previous_end, p.map(|p| p.line).unwrap_or(1), p.map(|p| p.column).unwrap_or(1))
            };
            // Keep tokens sorted and non-overlapping.
            let start = start.max(previous_end);
            let end = end.max(start);
            previous_end = end;
            let source = if from_main { None } else { Some(location(&self.file, t.start(), t.end())) };
            self.index.insert(key(t), self.tokens.len());
            self.tokens.push(TokenInfo {
                start,
                end,
                line,
                column,
                categories: if self.is_shown { categories(t) } else { Vec::new() },
                tags: if self.is_shown { t.tags().iter().map(|g| g.name().to_string()).collect() } else { Vec::new() },
                source,
                replacing: replacing_chain(&self.file, t),
            });
        }
    }

    /// Pre-order conversion. Returns the node, if it is to be shown, and its (first, last) token,
    /// preferring tokens which are not whitespace or comments. Words which
    /// the grammar matched outside a `cobolWord` are marked as keywords.
    fn tree(&mut self, tree: &Rc<Tree>, in_word: bool) -> (Option<TreeNode>, TokenRange, TokenRange) {
        let id = self.spans.len() as u32;
        self.spans.push(Span::default());
        self.node_ids.insert(Rc::as_ptr(tree), id);

        let token = tree.token().and_then(|t| self.index.get(&key(t)).copied());

        let mut raw: TokenRange = None;
        let mut solid: TokenRange = None;
        let merge = |acc: &mut TokenRange, r: TokenRange| {
            if let Some((a, b)) = r {
                *acc = Some(match *acc {
                    Some((x, y)) => (x.min(a), y.max(b)),
                    None => (a, b),
                });
            }
        };
        if let Some(i) = token {
            raw = Some((i, i));
            if let Data::Token(t) = tree.data() {
                if !is_filler(t) {
                    solid = Some((i, i));
                }
                if self.is_shown && !in_word && t.has_tag(Tag::WORD) && !t.has_tag(Tag::WATER) {
                    self.tokens[i].categories.push("keyword".into());
                }
            }
        }
        let in_word = in_word || tree.is_node_named("cobolWord");
        let mut children = Vec::new();
        for c in tree.children() {
            let (node, r, s) = self.tree(&c, in_word);
            merge(&mut raw, r);
            merge(&mut solid, s);
            children.extend(node);
        }

        let (first, last) = match solid.or(raw) {
            Some((a, b)) => (Some(a), Some(b)),
            None => (None, None),
        };
        let start = first.map(|i| self.tokens[i].start);
        let end = last.map(|i| self.tokens[i].end);
        let start_pos = first.map(|i| ApiPosition { line: self.tokens[i].line, column: self.tokens[i].column });
        let end_pos = last.map(|i| {
            let t = &self.tokens[i];
            ApiPosition { line: t.line, column: t.column + (t.end - t.start) as u32 }
        });
        self.spans[id as usize] =
            Span { start, end, line: start_pos.map(|p| p.line), column: start_pos.map(|p| p.column) };

        if !self.is_shown {
            return (None, raw, solid);
        }
        let name = match tree.data() {
            Data::Token(t) => t.text().to_string(),
            Data::Start(n) => n.name.to_string(),
            Data::InWater => "water".to_string(),
            other => other.to_string(),
        };
        let node = TreeNode { id, name, token, first_token: first, last_token: last, start, end, start_pos, end_pos, children };
        (Some(node), raw, solid)
    }
}

/// The text which came from copybooks.
fn expansions(all: &[TokenRef], b: &Builder) -> Vec<Expansion> {
    let mut out: Vec<Expansion> = Vec::new();
    let mut seen = FastSet::default();
    // Whether the last token was part of an expansion, and of an unfinished
    // line in it.
    let (mut inside, mut in_line) = (false, false);
    for t in all {
        let Some(&token) = b.index.get(&key(t)) else { continue };
        // What REPLACING puts into the text is the token of that phrase, each time: the very one, or the one of its place
        // (`Builder::tokens`).
        let replaced = !seen.insert(token) || (inside && b.tokens[token].source.is_none() && t.is_replacement());
        let source = b.tokens[token].source.as_ref().filter(|s| s.resource != b.file.name);
        if !(replaced && inside) && source.is_none() {
            if inside {
                out.last_mut().unwrap().at = b.tokens[token].start;
            }
            inside = false;
            continue;
        }
        if !inside {
            let resource = source.map(|s| s.resource.clone()).unwrap_or_default();
            out.push(Expansion { at: b.tokens[token].start, resource, lines: Vec::new() });
            (inside, in_line) = (true, false);
        }
        let lines = &mut out.last_mut().unwrap().lines;
        // A nested copybook starts in the line of its COPY statement.
        let from = source.filter(|_| !replaced).map(|s| (s.resource.as_str(), s.start.line));
        let same = |l: &ExpandedLine| from.is_none_or(|f| f == (l.resource.as_str(), l.line));
        if t.has_tag(Tag::END_OF_LINE) {
            // Else it is what is left of a line shown before a nested copybook.
            if !in_line && !lines.iter().rev().any(same) {
                let (resource, line) = from.unwrap_or_default();
                lines.push(ExpandedLine { resource: resource.to_string(), line, tokens: Vec::new() });
            }
            in_line = false;
            continue;
        }
        if !in_line || !lines.last().is_some_and(same) {
            let (resource, line) = from
                .or_else(|| lines.last().map(|l| (l.resource.as_str(), l.line)))
                .map(|(r, l)| (r.to_string(), l))
                .unwrap_or_default();
            lines.push(ExpandedLine { resource, line, tokens: Vec::new() });
            in_line = true;
        }
        lines.last_mut().unwrap().tokens.push(ExpandedToken { token, text: t.text().to_string(), replaced });
    }
    out
}

/// The program text of a tree, without comments and with runs of
/// whitespace (and the areas outside the program text) as single spaces.
fn significant_text(tree: &Tree) -> String {
    let mut s = String::new();
    let mut space = false;
    for t in tree.tokens() {
        if is_filler(&t) || !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::SKIPPED) {
            space = true;
            continue;
        }
        if space && !s.is_empty() {
            s.push(' ');
        }
        space = false;
        s.push_str(t.text());
    }
    s
}

fn first_descendant(tree: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    for c in tree.children() {
        if c.is_node_named(name) {
            return Some(c);
        }
        if let Some(d) = first_descendant(&c, name) {
            return Some(d);
        }
    }
    None
}

/// The outline kind and fixed title of divisions, and of the sections which
/// have a node of their own.
fn titled_part(node: &str) -> Option<(OutlineKind, &'static str)> {
    use OutlineKind::{Division, Section};
    Some(match node {
        "identificationDivision" => (Division, "IDENTIFICATION DIVISION"),
        "environmentDivision" => (Division, "ENVIRONMENT DIVISION"),
        "dataDivision" => (Division, "DATA DIVISION"),
        "procedureDivision" => (Division, "PROCEDURE DIVISION"),
        "configurationSection" => (Section, "CONFIGURATION SECTION"),
        "ioSection" => (Section, "INPUT-OUTPUT SECTION"),
        "objectSection" => (Section, "OBJECT SECTION"),
        "fileSection" => (Section, "FILE SECTION"),
        "workingStorageSection" => (Section, "WORKING-STORAGE SECTION"),
        "threadLocalStorageSection" => (Section, "THREAD-LOCAL-STORAGE SECTION"),
        "objectStorageSection" => (Section, "OBJECT-STORAGE SECTION"),
        "localStorageSection" => (Section, "LOCAL-STORAGE SECTION"),
        "linkageSection" => (Section, "LINKAGE SECTION"),
        "basedStorageSection" => (Section, "BASED-STORAGE SECTION"),
        "constantSection" => (Section, "CONSTANT SECTION"),
        "communicationSection" => (Section, "COMMUNICATION SECTION"),
        "reportSection" => (Section, "REPORT SECTION"),
        "screenSection" => (Section, "SCREEN SECTION"),
        _ => return None,
    })
}

/// The title of a level 01, 77 or 78 data item; `None` for other levels.
fn data_item_title(entry: &Rc<Tree>) -> Option<String> {
    let child = |name: &str| entry.children().into_iter().find(|c| c.is_node_named(name)).map(|c| significant_text(&c));
    let level: u32 = child("levelNumber")?.parse().ok()?;
    if !matches!(level, 1 | 77 | 78) {
        return None;
    }
    let name = child("entryName").filter(|n| !n.is_empty()).unwrap_or_else(|| "FILLER".to_string());
    Some(format!("{level:02} {name}"))
}

/// Programs, declaratives, sections and paragraphs, as Java's
/// `CobolOutlineTreeProcessor`, plus the divisions, the sections of the
/// environment and data divisions, files (FD/SD) with their records, and
/// level 01/77/78 data items.
fn outline(tree: &Rc<Tree>, b: &Builder, out: &mut Vec<OutlineItem>) {
    for c in tree.children() {
        let named = |n: &str| first_descendant(&c, n).map(|t| significant_text(&t)).unwrap_or_default();
        let node = c.name().unwrap_or_default();
        let (kind, name) = match node {
            "sourceUnit" => (OutlineKind::Program, named("programName")),
            "declaratives" => (OutlineKind::Declaratives, "DECLARATIVES".to_string()),
            "declarativeSection" | "section" => (OutlineKind::Section, named("sectionName")),
            "paragraph" => (OutlineKind::Paragraph, named("paragraphName")),
            "fdFileDescriptionEntry" => (OutlineKind::File, format!("FD {}", named("fileName"))),
            "sdFileDescriptionEntry" => (OutlineKind::File, format!("SD {}", named("fileName"))),
            "dataDescriptionEntry" | "constantEntry" => match data_item_title(&c) {
                Some(title) => (OutlineKind::Data, title),
                None => continue,
            },
            _ => match titled_part(node) {
                Some((kind, title)) => (kind, title.to_string()),
                None => {
                    outline(&c, b, out);
                    continue;
                }
            },
        };
        let id = b.node_ids.get(&Rc::as_ptr(&c)).copied();
        let span = id.map(|i| b.spans[i as usize]).unwrap_or_default();
        let mut children = Vec::new();
        if !matches!(kind, OutlineKind::Paragraph | OutlineKind::File | OutlineKind::Data) {
            outline(&c, b, &mut children);
        }
        if node == "fileSection" {
            children = records_under_files(children);
        }
        out.push(OutlineItem {
            kind,
            name,
            start: span.start.unwrap_or(0),
            end: span.end.unwrap_or(0),
            line: span.line.unwrap_or(0),
            node_id: id,
            children,
        });
    }
}

/// Records follow their file description; moves them below it.
fn records_under_files(items: Vec<OutlineItem>) -> Vec<OutlineItem> {
    let mut out: Vec<OutlineItem> = Vec::new();
    for item in items {
        match out.last_mut() {
            Some(file) if item.kind == OutlineKind::Data && file.kind == OutlineKind::File => file.children.push(item),
            _ => out.push(item),
        }
    }
    out
}

fn message(severity: Severity, token: Option<&TokenRef>, text: &str, b: &Builder) -> Message {
    let info = token.and_then(|t| b.index.get(&key(t))).map(|&i| &b.tokens[i]);
    // Those of copybooks have the line and column of where they were inserted.
    let own = info.filter(|t| t.source.is_none());
    Message {
        severity,
        text: text.to_string(),
        line: own.map(|t| t.line).or_else(|| token.map(|t| t.start().linenumber.max(0) as u32)),
        column: own.map(|t| t.column).or_else(|| token.map(|t| t.start().position_in_line.max(0) as u32)),
        start: info.map(|t| t.start),
        end: info.map(|t| t.end),
        token_text: token.map(|t| t.text().to_string()),
        resource: Some(
            token.map_or(&*b.file.name, |t| b.file.name_at(t.start())).to_string(),
        ),
    }
}

/// The encoding of the program file `path` which is read with `settings`, for its text where it was not read from
/// the file (as from an editor, [`Retained::encoding`]) and for `cobaltite check` and `lint` with a project: that of
/// the last `[[override]]` of the project which gives the path one (`file_encodings`, as the parser has it for the
/// file, cobaltite_project::file_encodings), else `encoding` of the settings, an empty one by its name UTF-8; UTF-8
/// where the file begins with the byte order mark of UTF-8 (GUID-8D8BB85B, cobaltite_core::util::program_encoding).
/// An encoding which is not known is refused.
pub fn program_encoding(path: &Path, settings: &ParserSettings) -> Result<String, cobaltite_api::ApiError> {
    let own = cobaltite_project::file_encodings(settings).map_err(cobaltite_api::ApiError::new)?.and_then(|own| own(path));
    let given = own.unwrap_or_else(|| settings.encoding.clone());
    let given = Some(given.trim()).filter(|e| !e.is_empty()).unwrap_or("UTF-8");
    cobaltite_core::util::check_encoding(given).map_err(cobaltite_api::ApiError::new)?;
    Ok(cobaltite_core::util::program_encoding(path, given))
}

/// Converts a parse outcome. `resource` is the file's path, as given to the
/// parser, and `encoding` that of its text ([`program_encoding`]). Without
/// `is_shown`, the tree and the categories and tags of the tokens are left out.
#[allow(clippy::too_many_arguments)]
pub fn convert(outcome: ParseOutcome, resource: &str, mode: Mode, settings: &ParserSettings, encoding: String, directives: Arc<cobaltite_grammars::dialects::Directives>, oracle: cobaltite_rules::oracle::OracleOptions, is_shown: bool) -> Converted {
    let upper = |(id, program): (&String, &String)| (id.trim().to_uppercase(), program.trim().to_uppercase());
    let transactions = Arc::new(settings.transactions.iter().map(upper).collect());
    let mut b = Builder {
        file: MainFile::new(resource),
        tokens: Vec::new(),
        index: FastMap::default(),
        node_ids: FastMap::default(),
        spans: Vec::new(),
        is_shown,
    };
    let all = all_tokens(&outcome.tokens, &outcome.token_trees);
    b.tokens(&all);
    let expansions = expansions(&all, &b);
    let tree = outcome.tree.as_ref().and_then(|t| b.tree(t, false).0);
    let mut outline_items = Vec::new();
    if let Some(t) = &outcome.tree {
        outline(t, &b, &mut outline_items);
    }

    let mut messages: Vec<Message> =
        outcome.errors.iter().map(|(t, m)| message(Severity::Error, t.as_ref(), m, &b)).collect();
    messages.extend(outcome.warnings.iter().map(|(t, m)| message(Severity::Warning, t.as_ref(), m, &b)));

    let (mut land, mut water, mut significant) = (0usize, 0usize, 0usize);
    for t in &outcome.tokens {
        if is_significant(t) {
            significant += 1;
            if t.has_tag(Tag::LAND) {
                land += 1;
            } else if t.has_tag(Tag::WATER) {
                water += 1;
            }
        }
    }
    let coverage = if !outcome.accepted {
        0.0
    } else if land + water == 0 {
        100.0
    } else {
        100.0 * land as f32 / (land + water) as f32
    };
    let metrics = Metrics {
        tokens: significant,
        coverage,
        loc: outcome.loc.lines,
        sloc: outcome.loc.code,
        cloc: outcome.loc.comments,
    };

    let Builder { file, tokens, node_ids, spans, .. } = b;
    Converted {
        tokens,
        expansions,
        tree,
        outline: outline_items,
        messages,
        metrics,
        retained: Retained { tree: outcome.tree, is_whole: outcome.accepted, mode, sql: settings.sql, oracle, transactions, directives, source_bytes: Arc::new(outcome.source_bytes), preprocessing: outcome.preprocessing, inclusions: outcome.inclusions, encoding, file, node_ids, spans, inherited: None, own: None, _before: Vec::new(), read_for_classes: ReadInputs::default() },
    }
}

const MAX_HIT_TEXT: usize = 200;

fn abbreviate(s: String) -> String {
    if s.chars().count() > MAX_HIT_TEXT {
        s.chars().take(MAX_HIT_TEXT).collect::<String>() + "..."
    } else {
        s
    }
}

/// What was read, as the index keeps it.
pub(crate) fn read_inputs(read: &Inputs) -> ReadInputs {
    let shown = |paths: &std::collections::BTreeSet<std::path::PathBuf>| paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    ReadInputs { folders: shown(&read.folders), files: shown(&read.files), variables: read.variables.iter().cloned().collect() }
}

impl Retained {
    /// Puts the data of other classes into the tree by `inherit`; what the file has itself stays in [`Retained::own_tree`].
    /// That gives what was read for it too, and the codes of the characters there.
    pub(crate) fn inherit(&mut self, inherit: impl FnOnce(&Rc<Tree>) -> (Inherited, Inputs, SourceBytes)) {
        let Some(tree) = self.tree.clone() else { return };
        let own = tree.copied();
        self.number_as(&tree, &own);
        let (inherited, read, bytes) = inherit(&tree);
        self.inherited = Some(inherited);
        self.own = Some(own);
        self.read_for_classes = read_inputs(&read);
        Arc::make_mut(&mut self.source_bytes).extend(bytes);
    }

    /// The nodes of a copy are where those are which it is made of.
    fn number_as(&mut self, tree: &Rc<Tree>, copy: &Rc<Tree>) {
        self._before.push(tree.clone());
        if let Some(&id) = self.node_ids.get(&Rc::as_ptr(tree)) {
            self.node_ids.insert(Rc::as_ptr(copy), id);
        }
        for (a, b) in tree.children().iter().zip(&copy.children()) {
            self.number_as(a, b);
        }
    }

    /// The tree of what the file and its copybooks have, without the data of other classes.
    pub fn own_tree(&self) -> Option<&Rc<Tree>> {
        self.own.as_ref().or(self.tree.as_ref())
    }

    /// Whether a node of the tree is of another class, whose file it is in.
    pub(crate) fn is_inherited(&self, node: &Rc<Tree>) -> bool {
        let has = |copied: &Copied| node.start_position().is_some_and(|at| copied.has(at.resource_name(), at.linenumber, at.position_in_line));
        self.inherited.as_ref().is_some_and(|i| has(&i.copied))
    }

    /// The classes whose data is not known.
    pub(crate) fn lacks(&self) -> &[Issue] {
        self.inherited.as_ref().map_or(&[], |i| i.lacks())
    }

    /// Puts into the model of the tree what came of [`Retained::inherit`].
    pub(crate) fn tell(&self, model: &mut Model) {
        if let Some(inherited) = &self.inherited {
            inherited.tell(model);
        }
    }

    pub(crate) fn span_of(&self, tree: &Rc<Tree>) -> (Option<u32>, Span) {
        match self.node_ids.get(&Rc::as_ptr(tree)) {
            Some(&id) => (Some(id), self.spans[id as usize]),
            None => (None, Span::default()),
        }
    }

    /// Evaluates an XPath expression against the tree.
    pub fn query(&self, xpath: &str) -> Result<Vec<QueryHit>, String> {
        let tree = self.own_tree().ok_or_else(|| "There is no syntax tree to query.".to_string())?;
        let compiled = cobaltite_xpath::compile_with(xpath, self.mode).map_err(|e| e.to_string())?;
        let value = compiled.evaluate(tree).map_err(|e| e.to_string())?;
        let hits = match value {
            Value::NodeSet(nodes) => nodes.iter().map(|n| self.hit(n)).collect(),
            Value::Number(_) | Value::String(_) | Value::Boolean(_) | Value::Null => {
                let label = match value {
                    Value::Number(_) => "number",
                    Value::String(_) => "string",
                    Value::Boolean(_) => "boolean",
                    _ => "null",
                };
                let text = value.to_xpath_string_with(self.mode).unwrap_or_else(|| "null".to_string());
                vec![QueryHit {
                    kind: HitKind::Value,
                    label: label.to_string(),
                    text,
                    node_id: None,
                    start: None,
                    end: None,
                    line: None,
                    column: None,
                    resource: None,
                }]
            }
        };
        Ok(hits)
    }

    fn hit(&self, node: &Node) -> QueryHit {
        let (node_id, span) = self.span_of(node.owner_tree());
        let (kind, label, text) = match node {
            Node::Attribute(a) => (HitKind::Value, format!("@{}", a.name()), a.value().to_string()),
            Node::Tree(t) => match t.data() {
                Data::Token(tok) => (
                    HitKind::Token,
                    if tok.has_tag(Tag::COMMENT) { "comment" } else { "token" }.to_string(),
                    tok.text().to_string(),
                ),
                Data::Start(n) => (HitKind::Node, n.name.to_string(), significant_text(t)),
                Data::InWater => (HitKind::Node, "water".to_string(), significant_text(t)),
                other => (HitKind::Text, other.to_string(), t.all_text()),
            },
        };
        QueryHit {
            kind,
            label,
            text: abbreviate(text),
            node_id,
            start: span.start,
            end: span.end,
            line: span.line,
            column: span.column,
            resource: Some(self.file.name.clone()),
        }
    }
}
