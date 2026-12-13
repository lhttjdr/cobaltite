//! What there is to tell an editor about a file, from what the backend finds.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use cobaltite_api::{
    ApiError, Backend, CopyEntry, Message, OutlineItem, OutlineKind, ParseResult, ParserSettings, Place, Semantics, Severity,
};
use cobaltite_backend::{session::read_source, CobaltiteBackend};
use lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, DocumentSymbol, Location, Position, Range, SymbolKind, Url,
};

use crate::text::Text;

pub struct Analysis {
    pub diagnostics: Vec<Diagnostic>,
    pub symbols: Vec<DocumentSymbol>,
    text: Text,
    /// What the parser calls the file.
    resource: String,
    settings: ParserSettings,
    /// `None` if the settings cannot be used.
    found: Option<Found>,
}

struct Found {
    semantics: Semantics,
    copies: Vec<CopyEntry>,
    /// The copybooks whose text is in the file.
    copybooks: HashSet<String>,
}

/// Copybooks as they are on disk, which is how the parser read them.
struct Copybooks<'a> {
    settings: &'a ParserSettings,
    read: HashMap<String, Option<(Url, Text)>>,
}

impl Copybooks<'_> {
    fn new(settings: &ParserSettings) -> Copybooks<'_> {
        Copybooks { settings, read: HashMap::new() }
    }

    /// The word at a line and column.
    fn location(&mut self, resource: &str, line: u32, column: u32) -> Option<Location> {
        let settings = self.settings;
        let read = || Some((Url::from_file_path(resource).ok()?, Text::new(&read_source(resource, settings).ok()?)));
        let (uri, text) = self.read.entry(resource.to_string()).or_insert_with(read).as_ref()?;
        let start = text.offset_at(line, column);
        Some(Location::new(uri.clone(), text.range(start, text.word_end(start))))
    }
}

impl Analysis {
    /// `resource` has to be the name which the parser has for the file, see
    /// [`cobaltite_core::sources::canonical_name`].
    pub fn new(backend: &CobaltiteBackend, resource: String, source: String, settings: ParserSettings) -> Analysis {
        let text = Text::new(&source);
        let mut a = Analysis { diagnostics: Vec::new(), symbols: Vec::new(), text, resource, settings, found: None };
        if let Err(e) = a.analyze(backend, source) {
            a.diagnostics.push(diagnostic(Range::default(), Severity::Error, e.message));
        }
        a
    }

    fn analyze(&mut self, backend: &CobaltiteBackend, source: String) -> Result<(), ApiError> {
        let result = backend.parse_text(&self.resource, source, &self.settings)?;
        let semantics = backend.semantics(result.parse_id, self.settings.dialect);
        let copies = backend.copies(&result, &self.settings);
        backend.release(result.parse_id);
        let (semantics, copies) = (semantics?, copies?);

        self.symbols = result.outline.iter().map(|i| self.symbol(i)).collect();
        let mut copybooks = Copybooks::new(&self.settings);
        let messages = result.messages.iter().chain(&semantics.messages);
        self.diagnostics = messages.map(|m| self.diagnose(m, &result, &copies, &mut copybooks)).collect();

        let lines = result.expansions.iter().flat_map(|e| &e.lines).map(|l| l.resource.clone());
        let copybooks = result.expansions.iter().map(|e| e.resource.clone()).chain(lines).collect();
        self.found = Some(Found { semantics, copies, copybooks });
        Ok(())
    }

    fn is_own(&self, resource: &Option<String>) -> bool {
        resource.as_ref().is_none_or(|r| *r == self.resource)
    }

    /// A problem in a copybook is shown at the COPY statement, with a link to
    /// where it is: the same copybook may be fine in other programs.
    fn diagnose(&self, m: &Message, parsed: &ParseResult, copies: &[CopyEntry], copybooks: &mut Copybooks) -> Diagnostic {
        if self.is_own(&m.resource) {
            let place = Place { start: m.start, end: m.end, line: m.line, column: m.column, resource: None };
            return diagnostic(self.own_range(&place).unwrap_or_default(), m.severity, m.text.clone());
        }
        let resource = m.resource.as_deref().unwrap_or_default();
        let (line, column) = (m.line.unwrap_or(1), m.column.unwrap_or(1));
        let within = || parsed.expansions.iter().find(|e| e.lines.iter().any(|l| l.resource == resource && l.line == line));
        let at = m.start.or_else(|| within().map(|e| e.at));
        let name = Path::new(resource).file_name().unwrap_or_default().to_string_lossy();
        let there = copybooks.location(resource, line, column);
        Diagnostic {
            related_information: there.map(|location| vec![DiagnosticRelatedInformation { location, message: "in this copybook".into() }]),
            ..diagnostic(
                at.map(|at| self.copied_at(at, copies)).unwrap_or_default(),
                m.severity,
                format!("{name}, line {line}: {}", m.text),
            )
        }
    }

    /// The statement whose copybook was inserted at an offset.
    fn copied_at(&self, at: usize, copies: &[CopyEntry]) -> Range {
        let before = self.text.line_before(at);
        let ends_here = |c: &CopyEntry| Some((c.place.start?, c.place.end?)).filter(|&(s, e)| s < e && s <= at && e >= before.1);
        let (start, end) = copies.iter().filter(|c| self.is_own(&c.place.resource)).find_map(ends_here).unwrap_or(before);
        self.text.range(start, end)
    }

    /// The range of a place in this file.
    fn own_range(&self, place: &Place) -> Option<Range> {
        let (start, end) = match (place.start, place.end) {
            (Some(start), Some(end)) if start < end => (start, end),
            // In what REPLACING or REPLACE puts into the text.
            _ => {
                let start = self.text.offset_at(place.line?, place.column?);
                (start, self.text.word_end(start))
            }
        };
        Some(self.text.range(start, end))
    }

    fn symbol(&self, item: &OutlineItem) -> DocumentSymbol {
        let children: Vec<DocumentSymbol> = item.children.iter().map(|c| self.symbol(c)).collect();
        // Editors expect a range to include those below it, but the records of
        // a file come after its description.
        let range = children.iter().fold(self.text.range(item.start, item.end), |r, c| {
            Range::new(r.start.min(c.range.start), r.end.max(c.range.end))
        });
        #[allow(deprecated)] // `deprecated` itself is, but has to be given.
        DocumentSymbol {
            // It must not be empty.
            name: if item.name.trim().is_empty() { "(no name)".into() } else { item.name.clone() },
            detail: None,
            kind: match item.kind {
                OutlineKind::Program => SymbolKind::MODULE,
                OutlineKind::Division | OutlineKind::Declaratives | OutlineKind::Section => SymbolKind::NAMESPACE,
                OutlineKind::Paragraph => SymbolKind::FUNCTION,
                OutlineKind::File => SymbolKind::FILE,
                OutlineKind::Data => SymbolKind::VARIABLE,
            },
            tags: None,
            deprecated: None,
            range,
            selection_range: self.text.range(item.start, self.text.line_end(item.start, item.end)),
            children: Some(children).filter(|c| !c.is_empty()),
        }
    }

    /// Where what is named at a position is defined: several places if the name
    /// is ambiguous. For a COPY statement this is the copybook.
    pub fn definitions(&self, uri: &Url, position: Position) -> Vec<Location> {
        let Some(found) = &self.found else { return Vec::new() };
        let offset = self.text.offset(position);
        // Also right after a name, where the cursor is once it was typed.
        let is_at = |p: &Place| {
            self.is_own(&p.resource) && matches!((p.start, p.end), (Some(s), Some(e)) if s < e && (s..=e).contains(&offset))
        };
        let all = &found.semantics.definitions;
        let used = found.semantics.uses.iter().filter(|u| is_at(&u.place)).flat_map(|u| &u.definitions).map(|&i| &all[i]);
        let mut copybooks = Copybooks::new(&self.settings);
        let mut out: Vec<Location> = Vec::new();
        for d in used.chain(all.iter().filter(|d| is_at(&d.place))) {
            let location = match &d.place {
                p if self.is_own(&p.resource) => self.own_range(p).map(|range| Location::new(uri.clone(), range)),
                Place { resource: Some(r), line: Some(line), column: Some(column), .. } => copybooks.location(r, *line, *column),
                _ => None,
            };
            out.extend(location.filter(|l| !out.contains(l)));
        }
        if out.is_empty() {
            // Of an EXEC SQL INCLUDE only the line is known.
            let in_line = |p: &Place| p.start.is_none() && p.line == Some(position.line + 1) && self.is_own(&p.resource);
            let copy = found.copies.iter().find(|c| is_at(&c.place) || in_line(&c.place));
            let file = copy.and_then(|c| Url::from_file_path(c.path.as_ref()?).ok());
            out.extend(file.map(|f| Location::new(f, Range::default())));
        }
        out
    }

    /// Whether a change to a file can make a difference.
    pub fn depends_on(&self, resource: &str) -> bool {
        let Some(found) = &self.found else { return false };
        let stem = |p: &str| Path::new(p).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
        // It can also be one which was missing, or come before another one.
        resource != self.resource
            && (found.copybooks.contains(resource) || found.copies.iter().any(|c| stem(&c.name) == stem(resource)))
    }
}

pub fn diagnostic(range: Range, severity: Severity, message: String) -> Diagnostic {
    let severity = match severity {
        Severity::Error => DiagnosticSeverity::ERROR,
        Severity::Warning => DiagnosticSeverity::WARNING,
    };
    Diagnostic { range, severity: Some(severity), source: Some("cobaltite".into()), message, ..Default::default() }
}
