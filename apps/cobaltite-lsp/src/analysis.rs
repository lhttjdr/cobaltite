//! What there is to tell an editor about a file, from what the backend finds.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use cobaltite_api::{
    ApiError, Backend, CopyEntry, DefinitionInfo, Expansion, FileIndex, Message, OutlineItem, OutlineKind, ParseId, ParserSettings,
    Place, Severity,
};
use cobaltite_backend::{session::read_source, CobaltiteBackend, Names};
use lsp_types::{
    CompletionItem, CompletionItemKind, Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, DocumentSymbol, Hover,
    HoverContents, Location, MarkupContent, MarkupKind, Position, Range, SymbolKind, Url,
};

use crate::text::Text;

pub struct Analysis {
    /// Complete after [`Analysis::check`].
    pub diagnostics: Vec<Diagnostic>,
    pub symbols: Vec<DocumentSymbol>,
    backend: Arc<CobaltiteBackend>,
    text: Text,
    /// What the parser calls the file.
    resource: String,
    settings: ParserSettings,
    /// `None` if the settings cannot be used.
    found: Option<Found>,
    /// What the editor's text has which the file read in the encoding of the project has not, see [`crate::encoding`].
    encoding: Vec<Diagnostic>,
    /// Why the storage rules of the settings are not known, where they are not (T0415,
    /// cobaltite_project::storage_unknown): the backend then gives no offsets or lengths, and hover says why.
    storage: Option<String>,
}

struct Found {
    /// The backend keeps the parse, as what is found depends on other files.
    parse: ParseId,
    messages: Vec<Message>,
    expansions: Vec<Expansion>,
    entry: FileIndex,
    names: Option<Names>,
    /// The copybooks whose text is in the file.
    copybooks: HashSet<String>,
    /// Where each program is, nested ones too: the offsets of its first and last token.
    programs: Vec<(usize, usize)>,
}

/// Files as they are on disk, which is how the parser read them.
pub struct OnDisk<'a> {
    settings: &'a ParserSettings,
    read: HashMap<String, Option<(Url, Text)>>,
}

impl OnDisk<'_> {
    pub fn new(settings: &ParserSettings) -> OnDisk<'_> {
        OnDisk { settings, read: HashMap::new() }
    }

    /// The word at a line and column.
    fn location(&mut self, resource: &str, line: u32, column: u32) -> Option<Location> {
        let settings = self.settings;
        let read = || Some((Url::from_file_path(resource).ok()?, Text::new(&read_source(resource, settings).ok()?, cobaltite_backend::session::cr_ends_lines(settings))));
        let (uri, text) = self.read.entry(resource.to_string()).or_insert_with(read).as_ref()?;
        let start = text.offset_at(line, column);
        Some(Location::new(uri.clone(), text.range(start, text.word_end(start))))
    }

    pub fn location_of(&mut self, place: &Place) -> Option<Location> {
        self.location(place.resource.as_ref()?, place.line?, place.column?)
    }
}

impl Drop for Analysis {
    fn drop(&mut self) {
        if let Some(found) = &self.found {
            self.backend.release(found.parse);
        }
    }
}

impl Analysis {
    /// `resource` has to be the name which the parser has for the file, see
    /// [`cobaltite_core::sources::canonical_name`].
    pub fn new(backend: Arc<CobaltiteBackend>, resource: String, source: String, settings: ParserSettings) -> Analysis {
        let text = Text::new(&source, cobaltite_backend::session::cr_ends_lines(&settings));
        let mut a =
            Analysis { diagnostics: Vec::new(), symbols: Vec::new(), backend, text, resource, settings, found: None, encoding: Vec::new(), storage: None };
        a.storage = cobaltite_project::storage_unknown(&a.settings);
        a.encoding = crate::encoding::diagnostics(&source, &a.text, &a.resource, &a.settings);
        if let Err(e) = a.parse(source) {
            let failed = failure(e);
            // Settings which are refused fail reading as they fail parsing: told once (T0308).
            let others: Vec<Diagnostic> = a.encoding.iter().filter(|d| d.message != failed.message).cloned().collect();
            a.diagnostics.push(failed);
            a.diagnostics.extend(others);
        }
        a
    }

    /// Tells, on the first line, that COBALTITE_ENCODING names another encoding than the `cobaltite.toml` of the
    /// project gives the file, which it is read in (`cobaltite_project::Project::environment_disagrees`), as the
    /// command line tells it on standard error.
    pub fn disagreeing_environment(&mut self, message: String) {
        let d = diagnostic(self.text.range(0, self.text.line_end(0, usize::MAX)), Severity::Warning, message);
        if self.found.is_none() {
            self.diagnostics.push(d.clone());
        }
        self.encoding.push(d);
    }

    fn parse(&mut self, source: String) -> Result<(), ApiError> {
        let result = self.backend.parse_again(&self.resource, source, &self.settings)?;
        let entry = match self.backend.index_parsed(&result, &self.settings) {
            Ok(entry) => entry,
            Err(e) => {
                self.backend.release(result.parse_id);
                return Err(e);
            }
        };
        self.symbols = result.outline.iter().map(|i| self.symbol(i)).collect();
        let lines = result.expansions.iter().flat_map(|e| &e.lines).map(|l| l.resource.clone());
        let copybooks = result.expansions.iter().map(|e| e.resource.clone()).chain(lines).collect();
        let mut programs = Vec::new();
        programs_in(&result.outline, &mut programs);
        self.found = Some(Found {
            parse: result.parse_id,
            messages: result.messages,
            expansions: result.expansions,
            entry,
            names: None,
            copybooks,
            programs,
        });
        Ok(())
    }

    /// Finds out what there is to report, also about the calls `between` this
    /// and other files. To be done again when these have changed; tells
    /// whether that made a difference.
    pub fn check(&mut self, between: &[Message]) -> bool {
        let Some(parse) = self.found.as_ref().map(|f| f.parse) else { return false };
        let names = self.backend.names(parse, &self.settings);
        let Some(found) = &self.found else { return false };
        let mut on_disk = OnDisk::new(&self.settings);
        let of_names = names.iter().flat_map(|n| &n.messages);
        let messages = found.messages.iter().chain(of_names).chain(between);
        let mut diagnostics: Vec<Diagnostic> = messages.map(|m| self.diagnose(m, found, &mut on_disk)).collect();
        diagnostics.extend(names.as_ref().err().cloned().map(failure));
        diagnostics.extend(self.encoding.iter().cloned());
        let is_changed = diagnostics != self.diagnostics;
        self.diagnostics = diagnostics;
        if let Some(found) = &mut self.found {
            found.names = names.ok();
        }
        is_changed
    }

    /// What the index of the project is to have about the file.
    pub fn entry(&self) -> Option<&FileIndex> {
        self.found.as_ref().map(|f| &f.entry)
    }

    fn is_own(&self, resource: &Option<String>) -> bool {
        resource.as_ref().is_none_or(|r| *r == self.resource)
    }

    /// A problem in a copybook is shown at the COPY statement, with a link to
    /// where it is: the same copybook may be fine in other programs.
    fn diagnose(&self, m: &Message, found: &Found, on_disk: &mut OnDisk) -> Diagnostic {
        if self.is_own(&m.resource) {
            let place = Place { start: m.start, end: m.end, line: m.line, column: m.column, resource: None };
            return diagnostic(self.own_range(&place).unwrap_or_default(), m.severity, m.text.clone());
        }
        let resource = m.resource.as_deref().unwrap_or_default();
        let (line, column) = (m.line.unwrap_or(1), m.column.unwrap_or(1));
        let within = || found.expansions.iter().find(|e| e.lines.iter().any(|l| l.resource == resource && l.line == line));
        let at = m.start.or_else(|| within().map(|e| e.at));
        let name = Path::new(resource).file_name().unwrap_or_default().to_string_lossy();
        let there = on_disk.location(resource, line, column);
        Diagnostic {
            related_information: there.map(|location| vec![DiagnosticRelatedInformation { location, message: "in this copybook".into() }]),
            ..diagnostic(
                at.map(|at| self.copied_at(at, &found.entry.copies)).unwrap_or_default(),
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

    /// Whether a place is at an offset, or ends there: that is where the cursor
    /// is once a name was typed.
    fn is_at(&self, p: &Place, offset: usize) -> bool {
        self.is_own(&p.resource) && matches!((p.start, p.end), (Some(s), Some(e)) if s < e && (s..=e).contains(&offset))
    }

    /// Where what is named at a position is defined: several places if the name
    /// is ambiguous. For a COPY statement this is the copybook.
    pub fn definitions(&self, uri: &Url, position: Position) -> Vec<Location> {
        let Some(found) = &self.found else { return Vec::new() };
        let offset = self.text.offset(position);
        let is_at = |p: &Place| self.is_at(p, offset);
        let all = found.names.as_ref().map_or(&[][..], |n| &n.definitions);
        let uses = found.names.iter().flat_map(|n| &n.uses);
        let used = uses.filter(|u| is_at(&u.place)).flat_map(|u| &u.definitions).map(|&i| &all[i]);
        let mut on_disk = OnDisk::new(&self.settings);
        let mut out: Vec<Location> = Vec::new();
        for d in used.chain(all.iter().filter(|d| is_at(&d.place))) {
            let location = self.location_of(uri, &d.place, &mut on_disk);
            out.extend(location.filter(|l| !out.contains(l)));
        }
        if out.is_empty() {
            // Of an EXEC SQL INCLUDE only the line is known.
            let in_line = |p: &Place| p.start.is_none() && p.line == Some(position.line + 1) && self.is_own(&p.resource);
            let copy = found.entry.copies.iter().find(|c| is_at(&c.place) || in_line(&c.place));
            let file = copy.and_then(|c| Url::from_file_path(c.path.as_ref()?).ok());
            out.extend(file.map(|f| Location::new(f, Range::default())));
        }
        out
    }

    /// The place of something in this file or in a copybook.
    fn location_of(&self, uri: &Url, place: &Place, on_disk: &mut OnDisk) -> Option<Location> {
        if self.is_own(&place.resource) {
            return self.own_range(place).map(|range| Location::new(uri.clone(), range));
        }
        on_disk.location_of(place)
    }

    /// The name of the program which the statement at a position calls, if it
    /// is in a literal, with the programs around that one if it is contained in this file.
    pub fn called_at(&self, position: Position) -> Option<(&str, Option<&[String]>)> {
        let offset = self.text.offset(position);
        let call = self.entry()?.calls.iter().find(|c| self.is_at(&c.place, offset))?;
        let name = call.programs.first().filter(|_| call.text.starts_with(['"', '\'']))?;
        Some((name, call.around(name)))
    }

    /// Where the separate programs and ENTRY statements with a name are, which every program can
    /// call, or else the contained one with these programs `around` it.
    pub fn programs(&self, uri: &Url, name: &str, around: Option<&[String]>) -> Vec<Location> {
        let all = self.entry().into_iter().flat_map(|e| &e.programs);
        let named = all.filter(|p| p.name == name && around.map_or(!p.is_nested, |around| p.is_nested && p.around == around));
        let mut on_disk = OnDisk::new(&self.settings);
        named.filter_map(|p| self.location_of(uri, &p.place, &mut on_disk)).collect()
    }

    /// Whether a change to a file can make a difference.
    pub fn depends_on(&self, resource: &str) -> bool {
        let Some(found) = &self.found else { return false };
        let stem = |p: &str| Path::new(p).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
        // It can also be one which was missing, or come before another one.
        resource != self.resource
            && (found.copybooks.contains(resource) || found.entry.copies.iter().any(|c| stem(&c.name) == stem(resource)))
    }

    /// What to show while the pointer rests on a name: the declaration of what it stands for
    /// (all of them where it is ambiguous), or what is known of a name which comes with the
    /// compiler, CICS or HiRDB. `None` where there is no name, or one which is not declared.
    pub fn hover(&self, position: Position) -> Option<Hover> {
        let found = self.found.as_ref()?;
        let names = found.names.as_ref()?;
        let offset = self.text.offset(position);
        let is_at = |p: &Place| self.is_at(p, offset);
        let (place, value) = match names.uses.iter().find(|u| is_at(&u.place)) {
            Some(u) if !u.definitions.is_empty() => {
                let all = u.definitions.iter().filter_map(|&i| names.definitions.get(i));
                (&u.place, all.map(|d| self.describe(d)).collect::<Vec<_>>().join("\n\n---\n\n"))
            }
            Some(u) => {
                let known = u.built_in.as_ref()?;
                let name = self.text.slice(u.place.start?, u.place.end?);
                let known = if known.is_empty() { String::new() } else { format!("\n\n{known}") };
                (&u.place, format!("**built-in** `{name}`{known}"))
            }
            None => {
                let d = names.definitions.iter().find(|d| is_at(&d.place))?;
                (&d.place, self.describe(d))
            }
        };
        let contents = HoverContents::Markup(MarkupContent { kind: MarkupKind::Markdown, value });
        Some(Hover { contents, range: self.own_range(place) })
    }

    /// A declaration in Markdown: what it is, its clauses, where its bytes are, and where it is.
    fn describe(&self, d: &DefinitionInfo) -> String {
        let mut out = format!("**{}** `{}`", d.kind, d.name);
        match &*d.kind {
            _ if d.detail.is_empty() => {}
            // Not COBOL: "of table T".
            "index" => out += &format!("\n\n{}", d.detail),
            _ => out += &format!("\n\n```cobol\n{}\n```", d.detail),
        }
        if let Some(layout) = &d.layout {
            out += &format!("\n\n{layout}");
        } else if let Some(why) = self.storage.as_ref().filter(|_| HAS_STORAGE.contains(&&*d.kind)) {
            // The backend withholds them at such a version (T0415), as `layout` refuses it.
            out += &format!("\n\nOffset and length not shown: {why}");
        }
        let line = d.place.line.map(|l| format!(", line {l}")).unwrap_or_default();
        if self.is_own(&d.place.resource) {
            out += &format!("\n\nDefined in this file{line}");
        } else {
            let resource = d.place.resource.as_deref().unwrap_or_default();
            let name = Path::new(resource).file_name().unwrap_or_default().to_string_lossy();
            out += &format!("\n\nDefined in copybook `{name}`{line}");
        }
        out
    }

    /// What can be written at a position: the names which the program there declares, and the
    /// reserved words of the dialect (see [`crate::words::reserved`]).
    pub fn completions(&self, position: Position) -> Vec<CompletionItem> {
        let mut out = Vec::new();
        if let Some((found, names)) = self.found.as_ref().and_then(|f| Some((f, f.names.as_ref()?))) {
            let offset = self.text.offset(position);
            let mut seen = HashSet::new();
            // Those which are in an item by TYPE or SAME AS are there by the name of what they copy.
            let declared = names.definitions.iter().filter(|d| d.copy_of.is_none() && in_scope(&found.programs, offset, &d.place));
            for d in declared {
                let label = d.name.split(" OF ").next().unwrap_or(&d.name).to_string();
                if !seen.insert((label.to_ascii_uppercase(), d.kind.clone())) {
                    continue;
                }
                let detail = if d.detail.is_empty() { d.kind.clone() } else { format!("{}: {}", d.kind, d.detail) };
                out.push(CompletionItem {
                    sort_text: Some(format!("0 {label}")),
                    label,
                    kind: Some(completion_kind(&d.kind)),
                    detail: Some(detail),
                    ..Default::default()
                });
            }
        }
        for word in crate::words::reserved(&self.settings).iter() {
            out.push(CompletionItem {
                label: word.clone(),
                kind: Some(CompletionItemKind::KEYWORD),
                sort_text: Some(format!("1 {word}")),
                ..Default::default()
            });
        }
        out
    }
}

/// The kinds of declaration (cobaltite_backend's `describe`) which have bytes, and so an offset and a length.
const HAS_STORAGE: [&str; 6] = ["data item", "group item", "record", "renaming", "linkage record", "communication record"];

/// The places of all programs in an outline, nested ones too.
fn programs_in(outline: &[OutlineItem], out: &mut Vec<(usize, usize)>) {
    for item in outline {
        if item.kind == OutlineKind::Program {
            out.push((item.start, item.end));
        }
        programs_in(&item.children, out);
    }
}

/// Whether a declaration is in the program at an offset, rather than in another one of the
/// file: the innermost one there, or, after the end of all, the last one before it (where the
/// next statement is being written). A declaration of a copybook is where the copybook is
/// inserted. Names which a containing program declares GLOBAL are not told apart from its
/// others, so these are not offered within the programs which it contains.
fn in_scope(programs: &[(usize, usize)], offset: usize, place: &Place) -> bool {
    let containing = programs.iter().filter(|(s, e)| *s <= offset && offset <= *e).min_by_key(|(s, e)| e - s);
    let before = || programs.iter().filter(|(s, _)| *s <= offset).max_by_key(|(s, e)| (*e, usize::MAX - s));
    let Some(&(start, end)) = containing.or_else(before) else { return programs.len() <= 1 };
    let Some(at) = place.start else { return programs.len() <= 1 };
    let end = end.max(offset);
    let in_nested = programs.iter().any(|&(s, e)| s > start && e <= end && (s..=e).contains(&at));
    (start..=end).contains(&at) && !in_nested
}

fn completion_kind(kind: &str) -> CompletionItemKind {
    match kind {
        "paragraph" => CompletionItemKind::FUNCTION,
        "section" => CompletionItemKind::MODULE,
        "record" | "group item" | "linkage record" | "communication record" => CompletionItemKind::STRUCT,
        "data item" | "renaming" | "index" => CompletionItemKind::VARIABLE,
        "condition name" => CompletionItemKind::ENUM_MEMBER,
        "constant" => CompletionItemKind::CONSTANT,
        "file" | "sort file" => CompletionItemKind::FILE,
        _ => CompletionItemKind::REFERENCE,
    }
}

fn failure(e: ApiError) -> Diagnostic {
    diagnostic(Range::default(), Severity::Error, e.message)
}

pub fn diagnostic(range: Range, severity: Severity, message: String) -> Diagnostic {
    let severity = match severity {
        Severity::Error => DiagnosticSeverity::ERROR,
        Severity::Warning => DiagnosticSeverity::WARNING,
        Severity::Info => DiagnosticSeverity::INFORMATION,
    };
    Diagnostic { range, severity: Some(severity), source: Some("cobaltite".into()), message, ..Default::default() }
}
