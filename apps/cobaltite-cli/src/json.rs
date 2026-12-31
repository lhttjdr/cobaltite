//! The machine-readable output of `check`, `run` and `test` (`--json`), see docs/using/json.md.
//!
//! Positions and names are written as in the CFG/DFD export, so that a tool can join them:
//! `file` relative to the project (or the current folder), with `/`; `line` and `column` from 1, in
//! characters of the physical line; `end_line` and `end_column` at the last character; `copy` the
//! COPY (and EXEC SQL INCLUDE) statements the text came through, the outermost first.

use std::path::{Path, PathBuf};

use cobaltite_core::data::{Position, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::ids;
use serde_json::{json, Map, Value};

/// The version of the format. It changes only when a field changes its meaning or goes away; new
/// fields can come without it.
pub const VERSION: u32 = 1;

/// The exit codes of `check`, `run` and `test`, with and without `--json`. A run-time error of Micro Focus has 255, on Windows 32, and any
/// other error of a run [`IO`](exit::IO): `Failure::status` of cobaltite-interp.
pub mod exit {
    /// Nothing wrong: no certain problem, the program ended, all tests passed.
    pub const SUCCESS: u8 = 0;
    /// Found: a certain problem, a file which could not be parsed, a test which failed.
    pub const FOUND: u8 = 1;
    /// The command line or a description was wrong; nothing was done.
    pub const USAGE: u8 = 2;
    /// A file could not be read or written; a program was not executed to its end, but for a run-time error of Micro Focus.
    pub const IO: u8 = 3;
}

/// What file names are made relative to.
pub struct Paths {
    base: Option<PathBuf>,
}

impl Paths {
    /// Relative to the project if there is one, else to the current folder.
    pub fn new(project: Option<&Path>) -> Paths {
        let base = project.map(Path::to_path_buf).or_else(|| std::env::current_dir().ok());
        Paths { base: base.map(|b| b.canonicalize().unwrap_or(b)) }
    }

    /// The name of a file as the output gives it: relative where it is under the base, with `/`.
    pub fn name(&self, file: &str) -> String {
        let path = Path::new(file);
        let full = if path.is_absolute() {
            path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
        } else {
            match std::env::current_dir().map(|d| d.join(path)) {
                Ok(p) => p.canonicalize().unwrap_or(p),
                Err(_) => path.to_path_buf(),
            }
        };
        let shown = match &self.base {
            Some(b) => full.strip_prefix(b).map(Path::to_path_buf).unwrap_or(full),
            None => full,
        };
        let text = shown.to_string_lossy().replace('\\', "/");
        // canonicalize on Windows gives \\?\C:\...
        text.strip_prefix("//?/").map(str::to_string).unwrap_or(text)
    }

    /// Where a token is. `source` is the file which was parsed, for positions without a resource.
    pub fn token(&self, source: &Path, token: &TokenRef) -> Value {
        let mut at = self.point(source, token.start());
        let end = token.end();
        at.insert("end_line".into(), json!(end.linenumber));
        at.insert("end_column".into(), json!(end.position_in_line));
        at.insert("copy".into(), self.copy(source, token));
        Value::Object(at)
    }

    /// Where a node is: from its first to its last token. Only the file when it has no tokens.
    pub fn node(&self, source: &Path, node: &Tree) -> Value {
        let Some(first) = node.start_token() else { return self.file(source) };
        let mut at = self.point(source, first.start());
        if let Some(last) = node.end_token() {
            // The end is in the same text only if the node does not end in another copybook.
            if last.start().resource_name() == first.start().resource_name() {
                at.insert("end_line".into(), json!(last.end().linenumber));
                at.insert("end_column".into(), json!(last.end().position_in_line));
            }
        }
        at.insert("copy".into(), self.copy(source, &first));
        Value::Object(at)
    }

    /// A file without a place in it.
    pub fn file(&self, source: &Path) -> Value {
        json!({ "file": self.name(&source.to_string_lossy()), "copy": [] })
    }

    /// Where a finding of the linter is (docs/using/lint.md, Output): the place the linter keeps, written as
    /// `node` writes a position. Without one, only the file.
    pub fn place(&self, source: &Path, place: Option<&cobaltite_lint::Place>) -> Value {
        let Some(p) = place else { return self.file(source) };
        let name = |r: Option<&str>| match r { Some(r) => self.name(r), None => self.name(&source.to_string_lossy()) };
        let mut at = Map::new();
        at.insert("file".into(), json!(name(p.resource.as_deref())));
        at.insert("line".into(), json!(p.line));
        at.insert("column".into(), json!(p.column));
        if let Some((line, column)) = p.end {
            at.insert("end_line".into(), json!(line));
            at.insert("end_column".into(), json!(column));
        }
        let copy = p.copy.iter().map(|c| json!({ "file": name(c.resource.as_deref()), "line": c.line, "column": c.column })).collect();
        at.insert("copy".into(), Value::Array(copy));
        Value::Object(at)
    }

    /// A finding of a rule of the linter for `--json`: its ID is the rule, and `kind` is `lint`.
    pub fn lint_finding(&self, source: &Path, f: &cobaltite_lint::Finding) -> Value {
        let r = cobaltite_lint::rule(f.rule);
        json!({
            "severity": f.severity.name(),
            "kind": "lint",
            "id": r.map_or(f.rule, |r| r.code),
            "name": f.rule,
            "group": r.map(|r| r.group()),
            "source": r.map(|r| r.source),
            "text": f.text,
            "position": self.place(source, f.place.as_ref()),
        })
    }

    fn point(&self, source: &Path, p: &Position) -> Map<String, Value> {
        let file = p.resource_name().map(str::to_string).unwrap_or_else(|| source.to_string_lossy().into_owned());
        let mut m = Map::new();
        m.insert("file".into(), json!(self.name(&file)));
        m.insert("line".into(), json!(p.linenumber));
        m.insert("column".into(), json!(p.position_in_line));
        m
    }

    /// The COPY statements which the text of the token came through, the outermost first. The
    /// preprocessor puts the place of the COPY statement on all text of the copybook, with that of
    /// the COPY statement around it (see `copy_include::replaced`); REPLACING keeps it.
    fn copy(&self, source: &Path, token: &TokenRef) -> Value {
        let mut chain = Vec::new();
        let mut at = token.replaced();
        while let Some(r) = at {
            chain.push(Value::Object(self.point(source, &r.start)));
            at = r.context.as_ref();
        }
        chain.reverse();
        Value::Array(chain)
    }
}

/// One diagnostic. `severity` is error, warning or info; `kind` is the word of the text output
/// (syntax, preprocessing, problem, uncertain, remark); `id` is one of [`ids::ALL`].
pub fn diagnostic(severity: &str, kind: &str, id: &str, text: &str, position: Value) -> Value {
    debug_assert!(ids::ALL.iter().any(|(i, _)| *i == id), "{id}");
    let mut d = json!({ "severity": severity, "kind": kind, "id": id, "text": text, "position": position });
    // Bytes which are no character of the encoding: in a comment, which does not change what runs, or
    // in program text (cobaltite_parser::bad_bytes).
    if id == ids::ENCODING_BYTES {
        d["in"] = json!(if cobaltite_parser::bad_bytes::is_in_comment(text) { "comment" } else { "program" });
    }
    d
}

/// Writes the document on one line to standard output.
pub fn print(document: &Value) -> Result<(), ()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    serde_json::to_writer(&mut out, document).map_err(|_| ())?;
    writeln!(out).map_err(|_| ())
}

/// Where the diagnostics of reading and running go: printed as without `--json`, or gathered for
/// the document.
pub enum Sink {
    Text,
    Json(Paths, Vec<Value>),
}

impl Sink {
    pub fn new(json: bool, project: Option<&Path>) -> Sink {
        if json { Sink::Json(Paths::new(project), Vec::new()) } else { Sink::Text }
    }

    /// The diagnostics so far; none for text, which was written.
    pub fn values(&self) -> &[Value] {
        match self {
            Sink::Text => &[],
            Sink::Json(_, all) => all,
        }
    }

    /// Adds diagnostics which another sink for JSON got.
    pub fn extend(&mut self, more: Vec<Value>) {
        if let Sink::Json(_, all) = self {
            all.extend(more);
        }
    }

    /// The messages of the parser, with those of `--strict` which count (see `json_messages`).
    pub fn parsed(&mut self, file: &Path, results: &cobaltite_parser::ParseResults, strict: &[(TokenRef, String)]) {
        match self {
            Sink::Text => crate::report_messages(file, results),
            Sink::Json(paths, found) => found.extend(crate::json_messages(paths, file, results, strict)),
        }
    }

    /// `line` is what is printed without `--json`; `text` and `at` make the diagnostic.
    pub fn error(&mut self, line: &str, kind: &str, id: &str, text: &str, at: impl FnOnce(&Paths) -> Value) {
        match self {
            Sink::Text => crate::terminal::complain(line),
            Sink::Json(paths, found) => found.push(diagnostic("error", kind, id, text, at(paths))),
        }
    }

    pub fn warning(&mut self, line: &str, kind: &str, id: &str, text: &str, at: impl FnOnce(&Paths) -> Value) {
        match self {
            Sink::Text => eprintln!("{line}"),
            Sink::Json(paths, found) => found.push(diagnostic("warning", kind, id, text, at(paths))),
        }
    }

    /// A diagnostic made in full by `made`, for those whose ID is not one of [`ids::ALL`], as the codes
    /// of behaviour no manual settles (`crate::unspecified`). `line` is printed without `--json`.
    pub fn made(&mut self, line: &str, is_error: bool, made: impl FnOnce(&Paths) -> Value) {
        match self {
            Sink::Text if is_error => crate::terminal::complain(line),
            Sink::Text => eprintln!("{line}"),
            Sink::Json(paths, found) => {
                let d = made(paths);
                found.push(d);
            }
        }
    }

    /// Something to know, without a place.
    pub fn note(&mut self, line: &str, kind: &str, id: &str, text: &str) {
        match self {
            Sink::Text => eprintln!("{line}"),
            Sink::Json(_, found) => found.push(diagnostic("info", kind, id, text, Value::Null)),
        }
    }
}

/// A position of the IR, with the COPY statements which its text came through, the outermost first
/// (`cobaltite_ir::Position::copied_at` has the innermost first).
pub fn ir_position(paths: &Paths, source: &Path, p: &cobaltite_ir::Position) -> Value {
    let point = |q: &cobaltite_ir::Position| {
        let file = q.file.as_deref().map_or_else(|| source.to_string_lossy().into_owned(), str::to_string);
        json!({ "file": paths.name(&file), "line": q.line, "column": q.column })
    };
    let mut copy = Vec::new();
    let mut at = p.copied_at.as_deref();
    while let Some(c) = at {
        copy.push(point(c));
        at = c.copied_at.as_deref();
    }
    copy.reverse();
    let mut position = point(p);
    position["copy"] = Value::Array(copy);
    position
}

/// Text which a program wrote: a string if it is UTF-8, else null, with the bytes in hex under
/// `<name>_hex`.
pub fn written(document: &mut Map<String, Value>, name: &str, bytes: &[u8]) {
    match std::str::from_utf8(bytes) {
        Ok(text) => {
            document.insert(name.into(), json!(text));
        }
        Err(_) => {
            document.insert(name.into(), Value::Null);
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            document.insert(format!("{name}_hex"), json!(hex));
        }
    }
}
