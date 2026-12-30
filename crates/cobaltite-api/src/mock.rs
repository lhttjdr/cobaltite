//! A heuristic, dependency-free mock backend.
//!
//! It tokenizes COBOL text naively (sequence/indicator/identification areas,
//! comments, strings, words, numbers, separators, directives), builds a
//! plausible syntax tree (source units, divisions, sections, paragraphs,
//! statements, data entries, "water" for anything it does not recognise),
//! derives an outline and metrics, and supports a small XPath subset.
//!
//! None of this is a real COBOL parser; it only exists so that the GUI can be
//! developed and demonstrated before `cobaltite-cobol` is ready.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::backend::Backend;
use crate::types::*;

/// See the module documentation.
#[derive(Default)]
pub struct MockBackend {
    next_id: AtomicU64,
    parses: Mutex<HashMap<ParseId, Arc<Stored>>>,
}

struct Stored {
    chars: Vec<char>,
    tokens: Vec<TokenInfo>,
    tree: Option<TreeNode>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse text directly (used by `parse` and by tests).
    pub fn parse_text(&self, file: &str, text: String, settings: &ParserSettings) -> ParseResult {
        let started = Instant::now();
        let chars: Vec<char> = text.chars().collect();
        let format = match settings.format {
            SourceFormat::Auto => guess_format(&chars),
            f => f,
        };
        let mut lexer = Lexer::new(&chars, format, settings, file);
        lexer.run();
        let Lexer { tokens, upper, mut messages, .. } = lexer;

        let mut tokens = tokens;
        let tree = build_tree(&mut tokens, &upper, format, &mut messages, settings);
        let outline = tree.as_ref().map(|t| outline_of(t, &chars, &tokens)).unwrap_or_default();
        let metrics = metrics_of(&chars, &tokens);

        // Errors first, then warnings, each in source order.
        messages.sort_by_key(|m| (m.severity != Severity::Error, m.start.unwrap_or(0)));

        let parse_id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        self.parses.lock().unwrap().insert(
            parse_id,
            Arc::new(Stored { chars, tokens: tokens.clone(), tree: tree.clone() }),
        );

        ParseResult {
            parse_id,
            file: file.to_string(),
            name: Path::new(file).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            text,
            format,
            tab_length: settings.tab_length,
            tab_stops: settings.tab_stops.clone(),
            valid_input: true,
            is_only_part: false,
            tokens,
            tree,
            expansions: Vec::new(),
            outline,
            messages,
            metrics,
            elapsed_ms: started.elapsed().as_millis() as u64,
        }
    }
}

impl Backend for MockBackend {
    fn info(&self) -> BackendInfo {
        BackendInfo { name: "Mock backend (heuristic tokenizer)".into(), version: env!("CARGO_PKG_VERSION").into(), mock: true }
    }

    fn parse(&self, request: &ParseRequest) -> Result<ParseResult, ApiError> {
        let bytes = std::fs::read(&request.path).map_err(|e| ApiError::new(format!("{}: {}", request.path, e)))?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Ok(self.parse_text(&request.path, text, &request.settings))
    }

    fn query_xpath(&self, parse_id: ParseId, xpath: &str) -> Result<QueryResult, ApiError> {
        let started = Instant::now();
        let stored = self
            .parses
            .lock()
            .unwrap()
            .get(&parse_id)
            .cloned()
            .ok_or_else(|| ApiError::new(format!("unknown parse id {parse_id}")))?;
        let tree = stored.tree.as_ref().ok_or_else(|| ApiError::new("no syntax tree"))?;
        let hits = xpath::evaluate(xpath, tree, &stored.chars, &stored.tokens)?;
        Ok(QueryResult { hits, elapsed_ms: started.elapsed().as_millis() as u64 })
    }

    fn release(&self, parse_id: ParseId) {
        self.parses.lock().unwrap().remove(&parse_id);
    }

    fn list_sources(&self, path: &str, settings: &ParserSettings) -> Result<Vec<String>, ApiError> {
        let root = Path::new(path);
        let exts: Vec<String> = settings.source_extensions.iter().map(|e| e.trim().trim_start_matches('.').to_lowercase()).collect();
        let mut out = Vec::new();
        if root.is_file() {
            out.push(path.to_string());
            return Ok(out);
        }
        if !root.is_dir() {
            return Err(ApiError::new(format!("{path}: not a file or folder")));
        }
        walk(root, &exts, &mut out)?;
        out.sort();
        Ok(out)
    }

    fn grammar(&self, _settings: &ParserSettings) -> Result<GrammarText, ApiError> {
        let text = MOCK_GRAMMAR.to_string();
        let rules = text
            .lines()
            .enumerate()
            .filter_map(|(i, l)| l.strip_prefix("def ").map(|r| (r.split_whitespace().next().unwrap_or("").to_string(), i as u32 + 1)))
            .collect();
        Ok(GrammarText { name: "Cobol.kg (mock excerpt)".into(), text, rules })
    }
}

fn walk(dir: &Path, exts: &[String], out: &mut Vec<String>) -> Result<(), ApiError> {
    for entry in std::fs::read_dir(dir)? {
        let p = entry?.path();
        if p.is_dir() {
            walk(&p, exts, out)?;
        } else if let Some(ext) = p.extension() {
            if exts.iter().any(|e| *e == ext.to_string_lossy().to_lowercase()) {
                out.push(p.to_string_lossy().into_owned());
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Lexing
// ---------------------------------------------------------------------------

const KEYWORDS: &[&str] = &[
    "ACCEPT", "ACCESS", "ADD", "ADVANCING", "AFTER", "ALL", "ALPHABETIC", "ALSO", "ALTER", "AND", "ANY", "ARE", "AREA",
    "ASCENDING", "ASSIGN", "AT", "AUTHOR", "BEFORE", "BINARY", "BLANK", "BLOCK", "BY", "CALL", "CANCEL", "CHARACTER",
    "CHARACTERS", "CLOSE", "COMP", "COMP-3", "COMPUTATIONAL", "COMPUTE", "CONFIGURATION", "CONTINUE", "COPY", "CORR",
    "CORRESPONDING", "COUNT", "DATA", "DATE-WRITTEN", "DECLARATIVES", "DELETE", "DELIMITED", "DEPENDING", "DESCENDING",
    "DISPLAY", "DIVIDE", "DIVISION", "DOWN", "DYNAMIC", "ELSE", "END", "END-EVALUATE", "END-EXEC", "END-IF",
    "END-PERFORM", "END-READ", "END-STRING", "ENTRY", "ENVIRONMENT", "EQUAL", "ERROR", "EVALUATE", "EXCEPTION", "EXEC",
    "EXIT", "EXTEND", "FALSE", "FD", "FILE", "FILE-CONTROL", "FILLER", "FROM", "FUNCTION", "GIVING", "GO", "GOBACK",
    "GREATER", "ID", "IDENTIFICATION", "IF", "IN", "INDEXED", "INITIALIZE", "INPUT", "INPUT-OUTPUT", "INSPECT", "INTO",
    "INVALID", "IS", "KEY", "LESS", "LINKAGE", "LOCAL-STORAGE", "MERGE", "MODE", "MOVE", "MULTIPLY", "NOT", "NUMERIC",
    "OCCURS", "OF", "OFF", "ON", "OPEN", "OR", "ORGANIZATION", "OTHER", "OUTPUT", "PERFORM", "PIC", "PICTURE",
    "PROCEDURE", "PROGRAM", "PROGRAM-ID", "RANDOM", "READ", "RECORD", "REDEFINES", "RELEASE", "REMAINDER", "REPLACE",
    "REPLACING", "RETURN", "REWRITE", "RUN", "SEARCH", "SECTION", "SELECT", "SEQUENTIAL", "SET", "SIZE", "SORT",
    "SOURCE-COMPUTER", "SPACE", "SPACES", "START", "STATUS", "STOP", "STRING", "SUBTRACT", "SQL", "TALLYING", "THAN",
    "THEN", "THROUGH", "THRU", "TIMES", "TO", "TRUE", "UNSTRING", "UNTIL", "UP", "UPON", "USAGE", "USING", "VALUE",
    "VALUES", "VARYING", "WHEN", "WITH", "WORKING-STORAGE", "WRITE", "ZERO", "ZEROES", "ZEROS", "OBJECT-COMPUTER",
    "SPECIAL-NAMES", "LOW-VALUE", "LOW-VALUES", "HIGH-VALUE", "HIGH-VALUES", "INSTALLATION", "DATE-COMPILED", "SECURITY",
];

const VERBS: &[&str] = &[
    "ACCEPT", "ADD", "ALTER", "CALL", "CANCEL", "CLOSE", "COMPUTE", "CONTINUE", "DELETE", "DISPLAY", "DIVIDE", "ENTRY",
    "EVALUATE", "EXEC", "EXIT", "GO", "GOBACK", "IF", "INITIALIZE", "INSPECT", "MERGE", "MOVE", "MULTIPLY", "OPEN",
    "PERFORM", "READ", "RELEASE", "RETURN", "REWRITE", "SEARCH", "SET", "SORT", "START", "STOP", "STRING", "SUBTRACT",
    "UNSTRING", "WRITE",
];

fn is_keyword(w: &str) -> bool {
    KEYWORDS.contains(&w)
}

fn guess_format(chars: &[char]) -> SourceFormat {
    let mut fixed = 0usize;
    let mut free = 0usize;
    for line in split_lines(chars) {
        let l = &chars[line.0..line.1];
        if l.iter().all(|c| c.is_whitespace()) {
            continue;
        }
        let seq_ok = l.iter().take(6).all(|c| c.is_ascii_digit() || *c == ' ');
        let ind_ok = l.len() < 7 || matches!(l[6], ' ' | '*' | '/' | '-' | 'D' | 'd' | '$');
        if seq_ok && ind_ok && l.len() >= 7 {
            fixed += 1;
        } else {
            free += 1;
        }
    }
    if fixed >= free {
        SourceFormat::Fixed
    } else {
        SourceFormat::Free
    }
}

/// Returns (start, end) char ranges of lines, excluding the line terminator.
fn split_lines(chars: &[char]) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\n' => {
                lines.push((start, i));
                i += 1;
                start = i;
            }
            '\r' => {
                lines.push((start, i));
                i += if chars.get(i + 1) == Some(&'\n') { 2 } else { 1 };
                start = i;
            }
            _ => i += 1,
        }
    }
    if start < chars.len() {
        lines.push((start, chars.len()));
    }
    lines
}

struct Lexer<'a> {
    chars: &'a [char],
    format: SourceFormat,
    settings: &'a ParserSettings,
    resource: String,
    tokens: Vec<TokenInfo>,
    /// Upper-cased token text, parallel to `tokens`.
    upper: Vec<String>,
    messages: Vec<Message>,
    /// Inside `COPY ... .` (marks tokens as directive).
    in_copy: bool,
}

impl<'a> Lexer<'a> {
    fn new(chars: &'a [char], format: SourceFormat, settings: &'a ParserSettings, resource: &str) -> Self {
        Lexer {
            chars,
            format,
            settings,
            resource: resource.to_string(),
            tokens: Vec::new(),
            upper: Vec::new(),
            messages: Vec::new(),
            in_copy: false,
        }
    }

    fn push(&mut self, start: usize, end: usize, line: u32, line_start: usize, cats: &[&str], tags: &[&str]) {
        let text: String = self.chars[start..end].iter().collect();
        self.upper.push(text.to_uppercase());
        self.tokens.push(TokenInfo {
            start,
            end,
            line,
            column: (start - line_start) as u32 + 1,
            categories: cats.iter().map(|s| s.to_string()).collect(),
            tags: tags.iter().map(|s| s.to_string()).collect(),
            source: Some(Location {
                resource: self.resource.clone(),
                start: Position { line, column: (start - line_start) as u32 + 1 },
                end: Position { line, column: (end - line_start) as u32 },
            }),
            replacing: Vec::new(),
        });
    }

    fn message(&mut self, severity: Severity, text: String, line: u32, line_start: usize, start: usize, end: usize) {
        self.messages.push(Message {
            severity,
            text,
            line: Some(line),
            column: Some((start - line_start) as u32 + 1),
            start: Some(start),
            end: Some(end),
            token_text: Some(self.chars[start..end].iter().collect()),
            resource: Some(self.resource.clone()),
        });
    }

    fn run(&mut self) {
        for (n, (ls, le)) in split_lines(self.chars).into_iter().enumerate() {
            let line = n as u32 + 1;
            match self.format {
                SourceFormat::Fixed | SourceFormat::Variable | SourceFormat::Auto => {
                    let len = le - ls;
                    let seq_end = ls + len.min(6);
                    if self.chars[ls..seq_end].iter().any(|c| !c.is_whitespace()) {
                        self.push(ls, seq_end, line, ls, &["skipped"], &["SEQUENCE_AREA"]);
                    }
                    if len <= 6 {
                        continue;
                    }
                    let area_end = if self.format == SourceFormat::Fixed { ls + len.min(72) } else { le };
                    let ind = self.chars[ls + 6];
                    match ind {
                        '*' | '/' => self.push(ls + 6, trim_end(self.chars, ls + 6, area_end), line, ls, &["comment"], &["COMMENT", "INDICATOR_AREA"]),
                        'D' | 'd' => self.push(ls + 6, trim_end(self.chars, ls + 6, area_end), line, ls, &["comment"], &["DEBUG_LINE"]),
                        _ => {
                            if !ind.is_whitespace() {
                                self.push(ls + 6, ls + 7, line, ls, &["skipped"], &["INDICATOR_AREA"]);
                            }
                            self.program_area(ls + 7, area_end, line, ls);
                        }
                    }
                    if area_end < le && self.chars[area_end..le].iter().any(|c| !c.is_whitespace()) {
                        self.push(area_end, le, line, ls, &["skipped"], &["IDENTIFICATION_AREA"]);
                    }
                }
                SourceFormat::Free | SourceFormat::Tandem => {
                    let first = (ls..le).find(|&i| !self.chars[i].is_whitespace());
                    if let Some(f) = first {
                        if self.chars[f] == '*' && self.chars.get(f + 1) != Some(&'>') && f == ls {
                            self.push(f, trim_end(self.chars, f, le), line, ls, &["comment"], &["COMMENT"]);
                            continue;
                        }
                    }
                    self.program_area(ls, le, line, ls);
                }
            }
        }
    }

    fn program_area(&mut self, from: usize, to: usize, line: u32, ls: usize) {
        let c = self.chars;
        let mut i = from;
        // Whole-line directives.
        if let Some(f) = (from..to).find(|&i| !c[i].is_whitespace()) {
            let rest: String = c[f..to].iter().collect::<String>().to_uppercase();
            if rest.starts_with(">>") || rest.starts_with('$') || rest.starts_with("CBL ") || rest.starts_with("PROCESS ") {
                self.push(f, trim_end(c, f, to), line, ls, &["directive"], &["COMPILER_DIRECTIVE"]);
                return;
            }
        }
        while i < to {
            let ch = c[i];
            if ch.is_whitespace() {
                i += 1;
                continue;
            }
            // Inline comment.
            if ch == '*' && i + 1 < to && c[i + 1] == '>' {
                self.push(i, trim_end(c, i, to), line, ls, &["comment"], &["COMMENT", "INLINE_COMMENT"]);
                return;
            }
            // Strings (with optional X/N/Z/G/B prefix).
            let prefixed = matches!(ch.to_ascii_uppercase(), 'X' | 'N' | 'Z' | 'G' | 'B')
                && i + 1 < to
                && (c[i + 1] == '"' || c[i + 1] == '\'');
            if ch == '"' || ch == '\'' || prefixed {
                let q_at = if prefixed { i + 1 } else { i };
                let q = c[q_at];
                let mut j = q_at + 1;
                let mut closed = false;
                while j < to {
                    if c[j] == q {
                        if j + 1 < to && c[j + 1] == q {
                            j += 2;
                            continue;
                        }
                        closed = true;
                        j += 1;
                        break;
                    }
                    j += 1;
                }
                let end = if closed { j } else { trim_end(c, i, to) };
                self.push(i, end, line, ls, &self.cats(&["string"]), &["STRING"]);
                if !closed && !self.next_line_is_continuation(to) {
                    self.message(Severity::Error, "Unterminated string literal".into(), line, ls, i, end);
                }
                i = j.max(end);
                continue;
            }
            // Words and numbers.
            if ch.is_alphanumeric() || ch == '-' && i + 1 < to && c[i + 1].is_ascii_digit() && self.prev_is_operator_context() {
                let mut j = i + 1;
                while j < to && (c[j].is_alphanumeric() || c[j] == '-' || c[j] == '_') {
                    j += 1;
                }
                // Decimal numbers: 12.5
                if c[i..j].iter().all(|x| x.is_ascii_digit() || *x == '-') && j + 1 < to && (c[j] == '.' || c[j] == ',') && c[j + 1].is_ascii_digit() {
                    j += 1;
                    while j < to && c[j].is_ascii_digit() {
                        j += 1;
                    }
                }
                // Words don't end with a hyphen.
                while j > i + 1 && c[j - 1] == '-' {
                    j -= 1;
                }
                let word: String = c[i..j].iter().collect::<String>().to_uppercase();
                let numeric = word.chars().all(|x| x.is_ascii_digit() || matches!(x, '.' | ',' | '-' | '+'));
                let cat = if numeric {
                    "number"
                } else if is_keyword(&word) {
                    "keyword"
                } else {
                    "word"
                };
                if word == "COPY" {
                    self.in_copy = true;
                }
                self.push(i, j, line, ls, &self.cats(&[cat]), &[]);
                if !numeric && !is_keyword(&word) && self.settings.cobol_word_length > 0 && (j - i) as i32 > self.settings.cobol_word_length {
                    self.message(
                        Severity::Warning,
                        format!("COBOL word longer than {} characters", self.settings.cobol_word_length),
                        line,
                        ls,
                        i,
                        j,
                    );
                }
                i = j;
                continue;
            }
            // Separators and operators.
            let two: String = c[i..(i + 2).min(to)].iter().collect();
            let len = if matches!(two.as_str(), ">=" | "<=" | "**" | "==" | "<>") { 2 } else { 1 };
            self.push(i, i + len, line, ls, &self.cats(&["separator"]), &[]);
            if ch == '.' && self.in_copy {
                self.in_copy = false;
            }
            i += len;
        }
    }

    fn cats(&self, base: &[&'static str]) -> Vec<&'static str> {
        let mut v = base.to_vec();
        if self.in_copy {
            v.push("directive");
        }
        v
    }

    fn prev_is_operator_context(&self) -> bool {
        matches!(self.upper.last().map(String::as_str), Some("(" | "=" | "+" | "-" | "*" | "/" | ",") | None)
    }

    fn next_line_is_continuation(&self, area_end: usize) -> bool {
        // Look for a '-' indicator on the next line (fixed format only).
        if self.format == SourceFormat::Free {
            return false;
        }
        let c = self.chars;
        let mut i = area_end;
        while i < c.len() && c[i] != '\n' && c[i] != '\r' {
            i += 1;
        }
        while i < c.len() && (c[i] == '\n' || c[i] == '\r') {
            i += 1;
        }
        c.get(i + 6) == Some(&'-')
    }
}

fn trim_end(c: &[char], from: usize, mut to: usize) -> usize {
    while to > from && c[to - 1].is_whitespace() {
        to -= 1;
    }
    to
}

// ---------------------------------------------------------------------------
// Tree building
// ---------------------------------------------------------------------------

struct RawNode {
    name: String,
    token: Option<usize>,
    children: Vec<RawNode>,
}

struct Builder {
    stack: Vec<RawNode>,
}

impl Builder {
    fn new(root: &str) -> Self {
        Builder { stack: vec![RawNode { name: root.into(), token: None, children: Vec::new() }] }
    }
    fn open(&mut self, name: impl Into<String>) {
        self.stack.push(RawNode { name: name.into(), token: None, children: Vec::new() });
    }
    fn leaf(&mut self, tok: usize, text: &str) {
        self.stack.last_mut().unwrap().children.push(RawNode { name: text.into(), token: Some(tok), children: Vec::new() });
    }
    fn wrap(&mut self, name: &str, tok: usize, text: &str) {
        self.open(name);
        self.leaf(tok, text);
        self.close();
    }
    fn close(&mut self) {
        if self.stack.len() > 1 {
            let n = self.stack.pop().unwrap();
            self.stack.last_mut().unwrap().children.push(n);
        }
    }
    fn top(&self) -> &str {
        &self.stack.last().unwrap().name
    }
    fn has_open(&self, pred: impl Fn(&str) -> bool) -> bool {
        self.stack.iter().any(|n| pred(&n.name))
    }
    /// Close nodes while the top matches `pred`.
    fn close_while(&mut self, pred: impl Fn(&str) -> bool) {
        while self.stack.len() > 1 && pred(self.top()) {
            self.close();
        }
    }
    /// Close nodes until the top matches `pred` (exclusive).
    fn close_until(&mut self, pred: impl Fn(&str) -> bool) {
        while self.stack.len() > 1 && !pred(self.top()) {
            self.close();
        }
    }
    fn finish(mut self) -> RawNode {
        while self.stack.len() > 1 {
            self.close();
        }
        self.stack.pop().unwrap()
    }
}

fn is_statement(n: &str) -> bool {
    n.ends_with("Statement") || n == "water"
}

fn is_block_statement(n: &str) -> bool {
    n == "ifStatement" || n == "evaluateStatement"
}

fn camel(word: &str) -> String {
    let mut out = String::new();
    let mut upper_next = false;
    for (i, ch) in word.chars().enumerate() {
        if ch == '-' || ch == '_' {
            upper_next = true;
        } else if upper_next && i > 0 {
            out.extend(ch.to_uppercase());
            upper_next = false;
        } else {
            out.extend(ch.to_lowercase());
        }
    }
    out
}

fn build_tree(
    tokens: &mut [TokenInfo],
    upper: &[String],
    format: SourceFormat,
    messages: &mut Vec<Message>,
    _settings: &ParserSettings,
) -> Option<TreeNode> {
    // Significant tokens: program text that isn't a comment, skipped area or directive.
    let sig: Vec<usize> = (0..tokens.len())
        .filter(|&i| {
            let c = &tokens[i].categories;
            !c.iter().any(|x| x == "comment" || x == "skipped" || x == "directive")
        })
        .collect();
    if sig.is_empty() {
        return None;
    }
    let up = |k: usize| -> &str { sig.get(k).map(|&i| upper[i].as_str()).unwrap_or("") };

    let mut b = Builder::new("compilationGroup");
    let mut division = String::new();
    let mut water_start: Option<usize> = None;
    let mut land = vec![true; tokens.len()];
    let mut k = 0;

    let flush_water = |water_start: &mut Option<usize>, messages: &mut Vec<Message>, tokens: &[TokenInfo], last: usize| {
        if let Some(ws) = water_start.take() {
            let (s, e) = (tokens[sig[ws]].clone(), tokens[sig[last]].clone());
            messages.push(Message {
                severity: Severity::Warning,
                text: "Unrecognised statement; skipped as water".into(),
                line: Some(s.line),
                column: Some(s.column),
                start: Some(s.start),
                end: Some(e.end),
                token_text: Some(upper[sig[ws]].clone()),
                resource: s.source.as_ref().map(|l| l.resource.clone()),
            });
        }
    };

    while k < sig.len() {
        let t = sig[k];
        let w = up(k);
        let text = upper[t].clone();
        let raw_text: String = text.clone();

        // Division headers.
        if up(k + 1) == "DIVISION" && matches!(w, "IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA" | "PROCEDURE") {
            if water_start.is_some() {
                flush_water(&mut water_start, messages, tokens, k - 1);
            }
            if matches!(w, "IDENTIFICATION" | "ID") || !b.has_open(|n| n == "sourceUnit") {
                b.close_until(|n| n == "compilationGroup");
                b.open("sourceUnit");
            } else {
                b.close_until(|n| n == "sourceUnit");
            }
            division = if w == "ID" { "IDENTIFICATION".into() } else { w.to_string() };
            b.open(format!("{}Division", camel(&division)));
            b.leaf(t, &raw_text);
            b.leaf(sig[k + 1], up(k + 1));
            k += 2;
            continue;
        }
        if !b.has_open(|n| n == "sourceUnit") {
            b.open("sourceUnit");
        }

        match division.as_str() {
            "IDENTIFICATION" => {
                if w == "PROGRAM-ID" {
                    b.close_until(|n| n.ends_with("Division"));
                    b.open("programIdParagraph");
                    b.leaf(t, &raw_text);
                    k += 1;
                    if up(k) == "." {
                        b.leaf(sig[k], ".");
                        k += 1;
                    }
                    if k < sig.len() {
                        b.wrap("programName", sig[k], up(k));
                        k += 1;
                    }
                    continue;
                }
                b.leaf(t, &raw_text);
            }
            "ENVIRONMENT" | "DATA" => {
                if up(k + 1) == "SECTION" {
                    b.close_until(|n| n.ends_with("Division"));
                    b.open(format!("{}Section", camel(w)));
                    b.leaf(t, &raw_text);
                    b.leaf(sig[k + 1], "SECTION");
                    k += 2;
                    continue;
                }
                let starts_entry = k == 0 || matches!(up(k - 1), ".");
                if division == "DATA" && starts_entry && tokens[t].categories.iter().any(|c| c == "number") {
                    b.close_while(|n| n == "dataDescriptionEntry");
                    b.open("dataDescriptionEntry");
                    b.wrap("levelNumber", t, &raw_text);
                    if k + 1 < sig.len() && up(k + 1) != "." {
                        b.wrap("dataName", sig[k + 1], up(k + 1));
                        k += 1;
                    }
                    k += 1;
                    continue;
                }
                if division == "DATA" && starts_entry && matches!(w, "FD" | "SD") {
                    b.close_while(|n| n == "dataDescriptionEntry" || n == "fileDescriptionEntry");
                    b.open("fileDescriptionEntry");
                    b.leaf(t, &raw_text);
                    if k + 1 < sig.len() {
                        b.wrap("fileName", sig[k + 1], up(k + 1));
                        k += 1;
                    }
                    k += 1;
                    continue;
                }
                b.leaf(t, &raw_text);
                if w == "." && b.top() == "fileDescriptionEntry" {
                    b.close();
                }
            }
            "PROCEDURE" => {
                let at_sentence_start = matches!(up(k.wrapping_sub(1)), "." | "DIVISION") || k == 0;
                let area_a = match format {
                    SourceFormat::Free | SourceFormat::Tandem => true,
                    _ => tokens[t].column <= 11,
                };
                let is_word = tokens[t].categories.iter().any(|c| c == "word" || c == "number");
                // Declaratives.
                if w == "DECLARATIVES" && up(k + 1) == "." && up(k.wrapping_sub(1)) != "END" {
                    flush_water(&mut water_start, messages, tokens, k.saturating_sub(1));
                    b.close_until(|n| n == "procedureDivision");
                    b.open("declaratives");
                    b.leaf(t, &raw_text);
                    b.leaf(sig[k + 1], ".");
                    k += 2;
                    continue;
                }
                if w == "END" && up(k + 1) == "DECLARATIVES" {
                    flush_water(&mut water_start, messages, tokens, k.saturating_sub(1));
                    b.close_until(|n| n == "declaratives");
                    b.leaf(t, &raw_text);
                    b.leaf(sig[k + 1], "DECLARATIVES");
                    k += 2;
                    if up(k) == "." {
                        b.leaf(sig[k], ".");
                        k += 1;
                    }
                    b.close();
                    continue;
                }
                // Section header: name SECTION [priority] .
                if at_sentence_start && area_a && up(k + 1) == "SECTION" {
                    flush_water(&mut water_start, messages, tokens, k.saturating_sub(1));
                    let in_decl = b.has_open(|n| n == "declaratives");
                    b.close_until(|n| n == "procedureDivision" || n == "declaratives");
                    b.open(if in_decl { "declarativeSection" } else { "section" });
                    b.wrap("sectionName", t, &raw_text);
                    b.leaf(sig[k + 1], "SECTION");
                    k += 2;
                    while k < sig.len() && up(k) != "." && up(k + 1) != "DIVISION" {
                        b.leaf(sig[k], up(k));
                        k += 1;
                    }
                    if up(k) == "." {
                        b.leaf(sig[k], ".");
                        k += 1;
                    }
                    continue;
                }
                // Paragraph header: name .
                if at_sentence_start && area_a && is_word && up(k + 1) == "." && !VERBS.contains(&w) {
                    flush_water(&mut water_start, messages, tokens, k.saturating_sub(1));
                    b.close_until(|n| matches!(n, "procedureDivision" | "section" | "declarativeSection" | "declaratives"));
                    b.open("paragraph");
                    b.wrap("paragraphName", t, &raw_text);
                    b.leaf(sig[k + 1], ".");
                    k += 2;
                    continue;
                }
                // Statements.
                if VERBS.contains(&w) {
                    if water_start.is_some() {
                        flush_water(&mut water_start, messages, tokens, k - 1);
                        b.close_while(|n| n == "water");
                    }
                    b.close_while(|n| is_statement(n) && !is_block_statement(n));
                    b.open(format!("{}Statement", camel(w)));
                    b.leaf(t, &raw_text);
                    if w == "EXEC" {
                        // Embedded SQL/CICS: kept as water inside the statement.
                        k += 1;
                        b.open("water");
                        while k < sig.len() && up(k) != "END-EXEC" {
                            land[sig[k]] = false;
                            b.leaf(sig[k], up(k));
                            k += 1;
                        }
                        b.close();
                        if k < sig.len() {
                            b.leaf(sig[k], "END-EXEC");
                            k += 1;
                        }
                        b.close();
                        continue;
                    }
                } else if matches!(w, "END-IF" | "END-EVALUATE") {
                    let want = if w == "END-IF" { "ifStatement" } else { "evaluateStatement" };
                    if b.has_open(|n| n == want) {
                        b.close_until(|n| n == want);
                        b.leaf(t, &raw_text);
                        b.close();
                    } else {
                        b.leaf(t, &raw_text);
                    }
                } else if matches!(w, "ELSE" | "WHEN") {
                    b.close_while(|n| is_statement(n) && !is_block_statement(n));
                    b.leaf(t, &raw_text);
                } else if w == "." {
                    if water_start.is_some() {
                        flush_water(&mut water_start, messages, tokens, k - 1);
                    }
                    b.leaf(t, ".");
                    b.close_while(is_statement);
                } else {
                    if !b.has_open(is_statement) {
                        // Not inside any recognised statement: water.
                        if water_start.is_none() {
                            water_start = Some(k);
                            b.open("water");
                        }
                        land[t] = false;
                    }
                    b.leaf(t, &raw_text);
                }
            }
            _ => b.leaf(t, &raw_text),
        }
        k += 1;
    }
    if water_start.is_some() {
        flush_water(&mut water_start, messages, tokens, sig.len() - 1);
    }

    for &i in &sig {
        tokens[i].categories.push(if land[i] { "land" } else { "water" }.to_string());
        tokens[i].tags.push(if land[i] { "LAND" } else { "WATER" }.to_string());
        tokens[i].tags.push("PROGRAM_TEXT_AREA".to_string());
    }

    let raw = b.finish();
    let mut next_id = 0;
    finalize(raw, tokens, &mut next_id)
}

fn finalize(raw: RawNode, tokens: &[TokenInfo], next_id: &mut u32) -> Option<TreeNode> {
    let id = *next_id;
    *next_id += 1;
    if let Some(t) = raw.token {
        let tok = &tokens[t];
        return Some(TreeNode {
            id,
            name: raw.name,
            token: Some(t),
            first_token: Some(t),
            last_token: Some(t),
            start: Some(tok.start),
            end: Some(tok.end),
            start_pos: Some(Position { line: tok.line, column: tok.column }),
            end_pos: Some(Position { line: tok.line, column: tok.column + (tok.end - tok.start) as u32 }),
            children: Vec::new(),
        });
    }
    let children: Vec<TreeNode> = raw.children.into_iter().filter_map(|c| finalize(c, tokens, next_id)).collect();
    if children.is_empty() {
        return None;
    }
    let first = children.first().unwrap();
    let last = children.last().unwrap();
    Some(TreeNode {
        id,
        name: raw.name,
        token: None,
        first_token: first.first_token,
        last_token: last.last_token,
        start: first.start,
        end: last.end,
        start_pos: first.start_pos,
        end_pos: last.end_pos,
        children,
    })
}

// ---------------------------------------------------------------------------
// Outline, metrics, text helpers
// ---------------------------------------------------------------------------

fn node_text(node: &TreeNode, chars: &[char], tokens: &[TokenInfo]) -> String {
    let mut parts = Vec::new();
    collect_leaves(node, &mut |t| parts.push(chars[tokens[t].start..tokens[t].end].iter().collect::<String>()));
    parts.join(" ")
}

fn collect_leaves(node: &TreeNode, f: &mut dyn FnMut(usize)) {
    if let Some(t) = node.token {
        f(t);
    }
    for c in &node.children {
        collect_leaves(c, f);
    }
}

fn find_descendant<'a>(node: &'a TreeNode, name: &str) -> Option<&'a TreeNode> {
    for c in &node.children {
        if c.token.is_none() && c.name == name {
            return Some(c);
        }
        if let Some(n) = find_descendant(c, name) {
            return Some(n);
        }
    }
    None
}

fn outline_of(tree: &TreeNode, chars: &[char], tokens: &[TokenInfo]) -> Vec<OutlineItem> {
    let mut out = Vec::new();
    outline_walk(tree, chars, tokens, &mut out);
    out
}

fn outline_walk(node: &TreeNode, chars: &[char], tokens: &[TokenInfo], out: &mut Vec<OutlineItem>) {
    for c in &node.children {
        if c.token.is_some() {
            continue;
        }
        let (kind, name_node) = match c.name.as_str() {
            "sourceUnit" => (Some(OutlineKind::Program), Some("programName")),
            "declaratives" => (Some(OutlineKind::Declaratives), None),
            "section" | "declarativeSection" => (Some(OutlineKind::Section), Some("sectionName")),
            "paragraph" => (Some(OutlineKind::Paragraph), Some("paragraphName")),
            _ => (None, None),
        };
        match kind {
            Some(kind) => {
                let name = match name_node {
                    Some(n) => find_descendant(c, n).map(|n| node_text(n, chars, tokens)).unwrap_or_else(|| "?".into()),
                    None => "DECLARATIVES".into(),
                };
                let mut item = OutlineItem {
                    kind,
                    name,
                    start: c.start.unwrap_or(0),
                    end: c.end.unwrap_or(0),
                    line: c.start_pos.map(|p| p.line).unwrap_or(0),
                    node_id: Some(c.id),
                    children: Vec::new(),
                };
                if kind != OutlineKind::Paragraph {
                    outline_walk(c, chars, tokens, &mut item.children);
                }
                out.push(item);
            }
            None => outline_walk(c, chars, tokens, out),
        }
    }
}

fn metrics_of(chars: &[char], tokens: &[TokenInfo]) -> Metrics {
    let lines = split_lines(chars).len();
    let mut code_lines = std::collections::HashSet::new();
    let mut comment_lines = std::collections::HashSet::new();
    let mut sig = 0usize;
    let mut land = 0usize;
    for t in tokens {
        let has = |c: &str| t.categories.iter().any(|x| x == c);
        if has("comment") {
            comment_lines.insert(t.line);
        } else if has("land") || has("water") {
            code_lines.insert(t.line);
            sig += 1;
            if has("land") {
                land += 1;
            }
        }
    }
    Metrics {
        tokens: sig,
        coverage: if sig == 0 { 100.0 } else { land as f32 * 100.0 / sig as f32 },
        loc: lines,
        sloc: code_lines.len(),
        cloc: comment_lines.len(),
    }
}

// ---------------------------------------------------------------------------
// XPath subset
// ---------------------------------------------------------------------------

mod xpath {
    use super::*;

    #[derive(Debug)]
    enum Test {
        Name(String),
        AnyElement,
        Text,
        Node,
        SelfNode,
    }

    #[derive(Debug)]
    enum Pred {
        Index(usize),
        HasChild(String),
    }

    #[derive(Debug)]
    struct Step {
        descendant: bool,
        test: Test,
        preds: Vec<Pred>,
    }

    #[derive(Clone, Copy)]
    enum Item<'a> {
        Doc(&'a TreeNode),
        Node(&'a TreeNode),
    }

    impl<'a> Item<'a> {
        fn children(&self) -> Vec<&'a TreeNode> {
            match self {
                Item::Doc(root) => vec![root],
                Item::Node(n) => n.children.iter().collect(),
            }
        }
    }

    fn parse(expr: &str) -> Result<(bool, Vec<Step>), ApiError> {
        let s = expr.trim();
        if s.is_empty() {
            return Err(ApiError::new("empty XPath expression"));
        }
        let mut steps = Vec::new();
        let mut rest = s;
        let absolute = rest.starts_with('/');
        let mut descendant = false;
        loop {
            if let Some(r) = rest.strip_prefix("//") {
                descendant = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix('/') {
                rest = r;
            }
            if rest.is_empty() {
                if steps.is_empty() && absolute {
                    break;
                }
                return Err(ApiError::new("XPath ends with '/'"));
            }
            let end = rest.find(|c: char| c == '/' || c == '[').unwrap_or(rest.len());
            let name = rest[..end].trim();
            rest = &rest[end..];
            let test = match name {
                "*" => Test::AnyElement,
                "text()" => Test::Text,
                "node()" => Test::Node,
                "." => Test::SelfNode,
                n if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') => Test::Name(n.to_string()),
                n => return Err(ApiError::new(format!("unsupported XPath step '{n}' (mock backend supports names, *, text(), node(), ., [n], [name], count())"))),
            };
            let mut preds = Vec::new();
            while let Some(r) = rest.strip_prefix('[') {
                let close = r.find(']').ok_or_else(|| ApiError::new("missing ']'"))?;
                let p = r[..close].trim();
                rest = &r[close + 1..];
                if let Ok(n) = p.parse::<usize>() {
                    if n == 0 {
                        return Err(ApiError::new("XPath positions start at 1"));
                    }
                    preds.push(Pred::Index(n));
                } else if !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                    preds.push(Pred::HasChild(p.to_string()));
                } else {
                    return Err(ApiError::new(format!("unsupported predicate [{p}]")));
                }
            }
            steps.push(Step { descendant, test, preds });
            descendant = false;
            if rest.is_empty() {
                break;
            }
            if !rest.starts_with('/') {
                return Err(ApiError::new(format!("unexpected '{rest}'")));
            }
        }
        Ok((absolute, steps))
    }

    fn matches(test: &Test, n: &TreeNode) -> bool {
        match test {
            Test::Name(name) => n.token.is_none() && n.name == *name,
            Test::AnyElement => n.token.is_none(),
            Test::Text => n.token.is_some(),
            Test::Node | Test::SelfNode => true,
        }
    }

    fn apply_preds<'a>(mut v: Vec<&'a TreeNode>, preds: &[Pred]) -> Vec<&'a TreeNode> {
        for p in preds {
            v = match p {
                Pred::Index(i) => v.get(i - 1).map(|n| vec![*n]).unwrap_or_default(),
                Pred::HasChild(name) => v.into_iter().filter(|n| n.children.iter().any(|c| c.token.is_none() && c.name == *name)).collect(),
            };
        }
        v
    }

    fn self_and_descendants<'a>(item: Item<'a>, out: &mut Vec<Item<'a>>) {
        out.push(item);
        for c in item.children() {
            self_and_descendants(Item::Node(c), out);
        }
    }

    fn select<'a>(root: &'a TreeNode, absolute: bool, steps: &[Step]) -> Vec<&'a TreeNode> {
        let mut ctx: Vec<Item<'a>> = vec![if absolute { Item::Doc(root) } else { Item::Node(root) }];
        for step in steps {
            let mut next: Vec<&'a TreeNode> = Vec::new();
            for item in &ctx {
                let mut parents = Vec::new();
                if step.descendant {
                    self_and_descendants(*item, &mut parents);
                } else {
                    parents.push(*item);
                }
                for p in parents {
                    if let Test::SelfNode = step.test {
                        if let Item::Node(n) = p {
                            next.extend(apply_preds(vec![n], &step.preds));
                        }
                        continue;
                    }
                    let kids: Vec<&TreeNode> = p.children().into_iter().filter(|n| matches(&step.test, n)).collect();
                    next.extend(apply_preds(kids, &step.preds));
                }
            }
            next.sort_by_key(|n| n.id);
            next.dedup_by_key(|n| n.id);
            ctx = next.into_iter().map(Item::Node).collect();
        }
        ctx.into_iter()
            .filter_map(|i| match i {
                Item::Node(n) => Some(n),
                Item::Doc(_) => None,
            })
            .collect()
    }

    pub(super) fn evaluate(expr: &str, root: &TreeNode, chars: &[char], tokens: &[TokenInfo]) -> Result<Vec<QueryHit>, ApiError> {
        let e = expr.trim();
        if let Some(inner) = e.strip_prefix("count(").and_then(|r| r.strip_suffix(')')) {
            let (abs, steps) = parse(inner)?;
            let n = select(root, abs, &steps).len();
            return Ok(vec![QueryHit {
                kind: HitKind::Value,
                label: "count".into(),
                text: n.to_string(),
                node_id: None,
                start: None,
                end: None,
                line: None,
                column: None,
                resource: None,
            }]);
        }
        let (abs, steps) = parse(e)?;
        Ok(select(root, abs, &steps)
            .into_iter()
            .map(|n| {
                let mut text = node_text(n, chars, tokens);
                if text.chars().count() > 200 {
                    text = text.chars().take(200).collect::<String>() + "...";
                }
                let resource = n.first_token.and_then(|t| tokens[t].source.as_ref().map(|s| s.resource.clone()));
                QueryHit {
                    kind: if n.token.is_some() { HitKind::Token } else { HitKind::Node },
                    label: if n.token.is_some() { "token".into() } else { n.name.clone() },
                    text,
                    node_id: Some(n.id),
                    start: n.start,
                    end: n.end,
                    line: n.start_pos.map(|p| p.line),
                    column: n.start_pos.map(|p| p.column),
                    resource,
                }
            })
            .collect())
    }
}

const MOCK_GRAMMAR: &str = r#"# Mock excerpt in the style of koopa/cobol/grammar/Cobol.kg.
# The real grammar will be served by the cobaltite-cobol backend.

def compilationGroup =
    sourceUnit+
end

def sourceUnit =
    identificationDivision
    environmentDivision?
    dataDivision?
    procedureDivision?
end

def identificationDivision =
    (IDENTIFICATION | ID) DIVISION .
    programIdParagraph
    $water
end

def programIdParagraph =
    PROGRAM-ID .? programName
    $water
end

def dataDivision =
    DATA DIVISION .
    (fileSection | workingStorageSection | linkageSection)*
end

def dataDescriptionEntry =
    levelNumber dataName?
    $water .
end

def procedureDivision =
    PROCEDURE DIVISION $water .
    declaratives?
    (section | paragraph | sentence)*
end

def declaratives =
    DECLARATIVES .
    declarativeSection+
    END DECLARATIVES .
end

def section =
    sectionName SECTION priorityNumber? .
    paragraph*
end

def paragraph =
    paragraphName .
    sentence*
end

def sentence =
    statement* .
end

def statement =
      displayStatement | moveStatement | performStatement
    | ifStatement | evaluateStatement | callStatement
    | execStatement | stopStatement | gobackStatement
    | $water
end

def ifStatement =
    IF condition THEN? statement* (ELSE statement*)? END-IF?
end
"#;

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
000100 IDENTIFICATION DIVISION.
000200 PROGRAM-ID. HELLO.
000300* A comment line
000400 DATA DIVISION.
000500 WORKING-STORAGE SECTION.
000600 01  WS-NAME PIC X(10) VALUE 'WORLD'.
000700 PROCEDURE DIVISION.
000800 MAIN SECTION.
000900 START-UP.
001000     DISPLAY \"HELLO \" WS-NAME.
001100     FROBNICATE WS-NAME.
001200     IF WS-NAME = SPACES MOVE 'X' TO WS-NAME END-IF.
001300     STOP RUN.
";

    #[test]
    fn mock_parses_sample() {
        let b = MockBackend::new();
        let r = b.parse_text("hello.cbl", SAMPLE.to_string(), &ParserSettings::default());
        assert!(r.tokens.iter().any(|t| t.categories.contains(&"comment".to_string())));
        assert!(r.tokens.iter().any(|t| t.categories.contains(&"string".to_string())));
        assert!(r.tokens.iter().any(|t| t.categories.contains(&"water".to_string())));
        assert_eq!(r.outline.len(), 1);
        assert_eq!(r.outline[0].name, "HELLO");
        assert_eq!(r.outline[0].children[0].name, "MAIN");
        assert_eq!(r.outline[0].children[0].children[0].name, "START-UP");
        assert!(r.messages.iter().any(|m| m.severity == Severity::Warning));
        assert!(r.metrics.coverage < 100.0 && r.metrics.coverage > 50.0);

        let q = b.query_xpath(r.parse_id, "//paragraph/paragraphName").unwrap();
        assert_eq!(q.hits.len(), 1);
        assert_eq!(q.hits[0].text, "START-UP");
        let q = b.query_xpath(r.parse_id, "count(//dataDescriptionEntry)").unwrap();
        assert_eq!(q.hits[0].text, "1");
        let q = b.query_xpath(r.parse_id, "/compilationGroup/sourceUnit/procedureDivision").unwrap();
        assert_eq!(q.hits.len(), 1);
        assert!(b.query_xpath(r.parse_id, "//a[@b]").is_err());

        // JSON round trip.
        let json = serde_json::to_string(&r).unwrap();
        let back: ParseResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back, r);
    }

    #[test]
    fn free_format_and_auto() {
        let src = "identification division.\nprogram-id. x.\nprocedure division.\n  display 'a'. *> hi\n  goback.\n";
        let mut s = ParserSettings::default();
        s.format = SourceFormat::Auto;
        let r = MockBackend::new().parse_text("x.cbl", src.into(), &s);
        assert!(r.tokens.iter().any(|t| t.tags.contains(&"INLINE_COMMENT".to_string())));
        assert_eq!(r.outline[0].name, "x");
    }
}
