//! What the index of a project has about a file: which programs it has, what
//! they call and copy, and what is wrong or was not understood.

use std::path::Path;
use std::rc::Rc;

use cobaltite_api::{CallEntry, CopyEntry, Message, ParseResult, ParserSettings, Place, ProgramEntry, Severity, SkippedEntry, TableEntry};
use cobaltite_cobol::copybooks::locate_by_name;
use cobaltite_core::sources::canonical_name;
use cobaltite_core::trees::Tree;
use cobaltite_semantics::dataflow::sql_tables;
use cobaltite_semantics::{not_understood, text_of, Model};

use crate::convert::Retained;
use crate::semantics::place;
use crate::session::copybook_paths;

fn visit(node: &Rc<Tree>, f: &mut dyn FnMut(&Rc<Tree>)) {
    f(node);
    for c in node.children() {
        visit(&c, f);
    }
}

fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().into_iter().find_map(|c| if c.is_node_named(name) { Some(c) } else { first_below(&c, name) })
}

/// The text of a literal, if it is one.
fn unquoted(text: &str) -> Option<&str> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    text.strip_prefix(quote)?.strip_suffix(quote)
}

pub(crate) fn programs(retained: &Retained, model: &Model) -> Vec<ProgramEntry> {
    let mut out: Vec<ProgramEntry> = model
        .programs
        .iter()
        .filter(|p| !p.name.is_empty())
        .map(|p| {
            let name = first_below(&p.node, "identificationDivision").and_then(|d| first_below(&d, "programName"));
            ProgramEntry {
                name: unquoted(&p.name).unwrap_or(&p.name).to_uppercase(),
                is_nested: p.parent.is_some(),
                place: place(retained, name.as_ref().unwrap_or(&p.node)),
            }
        })
        .collect();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("entryStatement") {
                if let Some(literal) = n.child_named("literal") {
                    let text = text_of(&literal);
                    if let Some(name) = unquoted(&text) {
                        out.push(ProgramEntry {
                            name: name.trim().to_uppercase(),
                            is_nested: false,
                            place: place(retained, &literal),
                        });
                    }
                }
            }
        });
    }
    out
}

/// The CALL statements, and the commands of CICS which start a program.
pub(crate) fn calls(retained: &Retained, model: &Model) -> Vec<CallEntry> {
    let mut out = Vec::new();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("callStatement") {
                if let Some(name) = n.child_named("programName") {
                    out.push(call(retained, model, &name));
                }
            }
        });
    }
    let by_cics = model.programs.iter().flat_map(|p| &p.calls).filter(|c| c.by_cics);
    for c in by_cics {
        // Which program a transaction starts is not known for all.
        if !c.is_transaction || !c.to.is_empty() {
            out.push(call(retained, model, &c.place));
        }
    }
    out
}

fn call(retained: &Retained, model: &Model, name: &Rc<Tree>) -> CallEntry {
    let text = text_of(name);
    // For an item, the model knows what was moved to it.
    let known = model.programs.iter().flat_map(|p| &p.calls).find(|c| Rc::ptr_eq(&c.place, name));
    let programs = match known {
        // Those which are known only in part have a reason in `unknown`.
        Some(c) if c.to.is_empty() => c.candidates.clone(),
        Some(c) => c.to.clone(),
        None => unquoted(&text).map(|t| t.trim().to_uppercase()).into_iter().collect(),
    };
    let unknown = known.and_then(|c| c.unknown.clone());
    CallEntry { programs, text, place: place(retained, name), caller: program_of(model, name), unknown }
}

/// The name of the innermost program which a node is in, upper case.
fn program_of(model: &Model, node: &Rc<Tree>) -> String {
    fn has(within: &Rc<Tree>, node: &Rc<Tree>) -> bool {
        Rc::ptr_eq(within, node) || within.children().iter().any(|c| has(c, node))
    }
    let depth = |p: &cobaltite_semantics::Program| std::iter::successors(p.parent, |&i| model.programs[i].parent).count();
    let all = model.programs.iter().filter(|p| !p.name.is_empty() && has(&p.node, node));
    all.max_by_key(|p| depth(p)).map(|p| unquoted(&p.name).unwrap_or(&p.name).to_uppercase()).unwrap_or_default()
}

/// The tables which the EXEC SQL statements name, with what they do with them.
pub(crate) fn tables(retained: &Retained, model: &Model) -> Vec<TableEntry> {
    let mut execs = Vec::new();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("execSQLStatement") {
                execs.push(n.clone());
            }
        });
    }
    let mut out = Vec::new();
    for exec in execs {
        let program = program_of(model, &exec);
        for (table, operation) in sql_tables(&exec) {
            out.push(TableEntry { program: program.clone(), table, operation, place: place(retained, &exec) });
        }
    }
    out
}

/// The COPY statements, also those in copybooks. The extensions of copybooks
/// must have been set (see `CobolFiles`).
pub(crate) fn copies(retained: &Retained, settings: &ParserSettings) -> Vec<CopyEntry> {
    let paths = copybook_paths(settings);
    let mut out = Vec::new();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if !n.is_node_named("copyStatement") {
                return;
            }
            let Some(name) = n.child_named("textName").map(|t| text_of(&t)) else { return };
            let library = n.child_named("libraryName").map(|t| text_of(&t));
            let at = place(retained, n);
            let path = locate_by_name(&name, library.as_deref(), at.resource.as_deref().map(Path::new), &paths);
            out.push(CopyEntry {
                name: unquoted(&name).unwrap_or(&name).to_string(),
                library,
                // As in the positions of its text.
                path: path.map(|p| canonical_name(&p).to_string()),
                place: at,
            });
        });
    }
    out
}

/// EXEC SQL INCLUDE statements leave nothing in the tree when they are
/// expanded, but the text which came from them knows about it.
pub(crate) fn add_sql_includes(result: &ParseResult, copies: &mut Vec<CopyEntry>) {
    for t in &result.tokens {
        let Some(source) = t.source.as_ref().filter(|s| s.resource != result.file) else { continue };
        if copies.iter().any(|c| c.path.as_ref() == Some(&source.resource)) {
            continue;
        }
        let at = t.replacing.first().map(|l| Place {
            line: Some(l.start.line),
            column: Some(l.start.column),
            resource: Some(l.resource.clone()),
            ..Default::default()
        });
        copies.push(CopyEntry {
            name: Path::new(&source.resource).file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            library: None,
            path: Some(source.resource.clone()),
            place: at.unwrap_or_default(),
        });
    }
    for m in &result.messages {
        if let Some(name) = m.text.strip_prefix("Missing SQL include file ") {
            let place = Place { resource: Some(result.file.clone()), ..Default::default() };
            copies.push(CopyEntry { name: name.to_string(), library: None, path: None, place });
        }
    }
}

/// The parser only tells the name of a missing copybook. Says where it is
/// asked for as well.
pub(crate) fn place_missing_copybooks(retained: &Retained, settings: &ParserSettings, messages: &mut Vec<Message>) {
    const MISSING: &str = "Missing copybook ";
    if !messages.iter().any(|m| m.text.starts_with(MISSING)) {
        return;
    }
    let missing: Vec<CopyEntry> = copies(retained, settings).into_iter().filter(|c| c.path.is_none()).collect();
    messages.retain(|m| {
        let Some(rest) = m.text.strip_prefix(MISSING) else { return true };
        let name = rest.rsplit_once(" in ").map_or(rest, |(n, _)| n);
        !missing.iter().any(|c| c.name == unquoted(name).unwrap_or(name))
    });
    messages.extend(missing.into_iter().map(|c| Message {
        severity: Severity::Warning,
        text: format!("The copybook {} was not found", c.name),
        line: c.place.line,
        column: c.place.column,
        start: c.place.start,
        end: c.place.end,
        token_text: Some(c.name),
        resource: c.place.resource,
    }));
}

pub(crate) fn skipped(retained: &Retained) -> Vec<SkippedEntry> {
    let Some(tree) = &retained.tree else { return Vec::new() };
    let mut out = Vec::new();
    for s in not_understood(tree) {
        let (Some(first), Some(last)) = (s.tokens.first(), s.tokens.last()) else { continue };
        let at = |t| s.within.find(t).map(|n| place(retained, &n)).unwrap_or_default();
        let (from, to) = (at(first), at(last));
        let text = text_of(&s.within);
        let mut words = text.split_whitespace();
        let mut within = words.next().unwrap_or_default().to_uppercase();
        if matches!(within.as_str(), "EXEC" | "EXECUTE") {
            within = format!("EXEC {}", words.next().unwrap_or_default().to_uppercase());
        }
        out.push(SkippedEntry {
            within,
            text: s.text(),
            words: s.word_count(),
            lines: 1 + last.end().linenumber.saturating_sub(first.start().linenumber).max(0) as u32,
            place: Place { end: to.end, ..from },
        });
    }
    out
}
