//! Whether the text of an open document is what the file is read as everywhere else. The editor
//! decodes the file in its own encoding; `cobaltite check` and `run`, the copybooks and the other
//! programs of the project are read from disk in the encoding of the project (`encoding` of
//! `cobaltite.toml`). When the two differ, or the text has U+FFFD in place of bytes, the editor
//! shows another program than the one which runs: this tells so, naming the bytes.

use cobaltite_api::{ParserSettings, Severity};
use cobaltite_backend::session::read_source_checked;
use lsp_types::Diagnostic;

use crate::analysis::diagnostic;
use crate::text::Text;

/// Encodings which an editor may have read a file in, besides that of the project. Each decodes
/// as the WHATWG encoding standard says, as editors do.
const CANDIDATES: [&str; 8] = ["UTF-8", "Shift_JIS", "EUC-JP", "GBK", "Big5", "EUC-KR", "windows-1252", "UTF-16LE"];

/// The encoding of the project, by its name, or UTF-8 when none is given.
fn named(settings: &ParserSettings) -> &str {
    Some(settings.encoding.trim()).filter(|e| !e.is_empty()).unwrap_or("UTF-8")
}

/// Whether the editor's text is what was read: the same, or that up to the Ctrl-Z at which the
/// reader stopped (`Dialect::keeps_ctrl_z`).
fn same(text: &str, read: &str) -> bool {
    text == read || text.strip_prefix(read).is_some_and(|rest| rest.starts_with('\u{1A}'))
}

/// What to tell about the encoding of an open document whose text is `source`, for the file
/// `resource` (the parser's name, a path) on disk.
pub fn diagnostics(source: &str, text: &Text, resource: &str, settings: &ParserSettings) -> Vec<Diagnostic> {
    let mut encoding = named(settings);
    let mut out = Vec::new();
    // A document which was never saved has no bytes to compare.
    let Ok(bytes) = std::fs::read(resource) else { return fffd(source, text, encoding, false, &[]) };
    let (read, bad) = match read_source_checked(resource, settings) {
        Ok(read) => read,
        // A file which is not read, as one with the byte order mark of UTF-16 under another encoding: why.
        Err(e) => {
            out.push(diagnostic(text.range(0, text.line_end(0, usize::MAX)), Severity::Error, e.message));
            out.extend(fffd(source, text, encoding, false, &[]));
            return out;
        }
    };
    // A byte order mark of UTF-8 makes the file UTF-8, whatever the encoding of the project (GUID-8D8BB85B), and the
    // reader reads it so.
    let marked = bytes.starts_with(b"\xEF\xBB\xBF") && !cobaltite_core::util::is_utf8(Some(encoding));
    if marked {
        encoding = "UTF-8";
    }
    let described = described(encoding, marked);
    let mut told = Vec::new();
    if same(source, &read) {
        // The editor has the U+FFFD where the reader has them: the bytes are known.
        for b in &bad.bad {
            let at = text.offset_at(b.line as u32, b.column as u32);
            told.push(at);
            let message = format!("bytes X'{}' are no character of {described}, in which this file is read", b.bad.hex());
            out.push(diagnostic(text.range(at, at + 1), Severity::Warning, message));
        }
    } else if let Some(theirs) = editor_encoding(source, &bytes) {
        let first = source.chars().zip(read.chars()).position(|(a, b)| a != b).unwrap_or(source.chars().count().min(read.chars().count()));
        // The start of the line of the editor (LSP), not of the parser (T0411).
        let start = text.offset(lsp_types::Position::new(text.position(first).line, 0));
        let message = format!(
            "the editor reads this file as {theirs}, while it is read as {described}, by cobaltite check and run and for its \
             copybooks; the first difference is in this line. Open it in the editor as {encoding} (in VS Code: Reopen with \
             Encoding, or files.encoding), or set the encoding of the project"
        );
        out.push(diagnostic(text.range(start, text.line_end(start, usize::MAX)), Severity::Warning, message));
    }
    out.extend(fffd(source, text, encoding, marked, &told));
    out
}

/// The encoding in which the file is read, and why: that of the project, or UTF-8 by its byte order mark.
fn described(encoding: &str, marked: bool) -> String {
    match marked {
        true => format!("{encoding}, by the byte order mark of the file, which overrides the encoding of the project (GUID-8D8BB85B)"),
        false => format!("{encoding}, the encoding of the sources (`encoding` of the project)"),
    }
}

/// The encoding which an editor read the bytes in, when it is not that of the project: one of
/// [`CANDIDATES`] which decodes them to the text. It is only asked when the encoding of the
/// project does not, so that none of them is that encoding by another name.
fn editor_encoding(source: &str, bytes: &[u8]) -> Option<&'static str> {
    let utf8 = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    CANDIDATES.into_iter().find(|c| {
        let bytes = if *c == "UTF-8" { utf8 } else { bytes };
        let bytes = if *c == "UTF-16LE" { bytes.strip_prefix(b"\xFF\xFE").unwrap_or(bytes) } else { bytes };
        same(source, &cobaltite_core::util::decode_bytes_with(bytes, Some(c)))
    })
}

/// The U+FFFD of the text which are not told as bytes already (`told`, offsets): the editor put
/// them in place of bytes it could not read, or they were typed; no bytes of the encoding stand for them.
fn fffd(source: &str, text: &Text, encoding: &str, marked: bool, told: &[usize]) -> Vec<Diagnostic> {
    let described = described(encoding, marked);
    let at = source.chars().enumerate().filter(|&(i, c)| c == '\u{FFFD}' && !told.contains(&i));
    at.map(|(i, _)| {
        let message = format!(
            "U+FFFD, which the editor puts in place of bytes which are no character of the encoding in which it reads the \
             file, or which was typed: it is no character of {described}, and cobaltite check and run read other bytes from disk"
        );
        diagnostic(text.range(i, i + 1), Severity::Warning, message)
    })
    .collect()
}
