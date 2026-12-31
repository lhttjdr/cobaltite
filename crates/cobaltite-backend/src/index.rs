//! What the index of a project has about a file: which programs it has, what
//! they call and copy, and what is wrong or was not understood.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_api::{ApiError, CallEntry, ContainedEntry, CopyEntry, Message, ParseResult, ParserSettings, Place, ProgramEntry, Severity, SkippedEntry, TableEntry};
use cobaltite_cobol::{library_folders, locate_in_library, locate_in_order, Extensions, FirstFolder};
use cobaltite_core::sources::canonical_name;
use cobaltite_core::trees::Tree;
use cobaltite_semantics::calls::{entry_name, within, Local};
use cobaltite_semantics::dataflow::sql_tables;
use cobaltite_semantics::{not_understood, text_of, Model};

use crate::convert::Retained;
use crate::semantics::place;
use crate::session::{cobcpy, copybook_paths, syntax_of};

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

/// The names of the programs around one, the outermost first.
fn around(model: &Model, p: &cobaltite_semantics::Program) -> Vec<String> {
    let mut out: Vec<String> = std::iter::successors(p.parent, |&i| model.programs[i].parent).map(|i| &model.programs[i]).filter(|p| !p.name.is_empty()).map(entry_name).collect();
    out.reverse();
    out
}

pub(crate) fn programs(retained: &Retained, model: &Model) -> Vec<ProgramEntry> {
    let mut out: Vec<ProgramEntry> = model
        .programs
        .iter()
        .filter(|p| !p.name.is_empty())
        .map(|p| {
            let name = first_below(&p.node, "identificationDivision").and_then(|d| first_below(&d, "programName"));
            ProgramEntry {
                name: entry_name(p),
                is_nested: p.parent.is_some(),
                around: around(model, p),
                place: place(retained, name.as_ref().unwrap_or(&p.node)),
            }
        })
        .collect();
    let owners = Owners::new(model);
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("entryStatement") {
                if let Some(literal) = n.child_named("literal") {
                    // Also of Z"E1", C"E1" and X"4531" (HRLHLHPDF902, HRLHLHCLANU014F001).
                    if let Some((p, name)) = owners.owner_of(n).and_then(|p| Some((p, p.name_in_literal(&text_of(&literal))?))) {
                        // It is reached where its program is.
                        out.push(ProgramEntry {
                            name,
                            is_nested: p.parent.is_some(),
                            around: around(model, p),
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
    let owners = Owners::new(model);
    let found = Found::new(model);
    let mut out = Vec::new();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("callStatement") {
                if let Some(name) = n.child_named("programName") {
                    out.push(call(retained, model, &owners, &found, &name));
                }
            }
        });
    }
    let by_cics = model.programs.iter().flat_map(|p| &p.calls).filter(|c| c.by_cics);
    for c in by_cics {
        // Which program a transaction starts is not known for all.
        if !c.is_transaction || !c.to.is_empty() {
            out.push(call(retained, model, &owners, &found, &c.place));
        }
    }
    out
}

/// What the model tells of its calls, by the node with the name of the program.
struct Found<'m> {
    by_node: HashMap<*const Tree, (&'m cobaltite_semantics::calls::Call, Option<Local>)>,
}

impl<'m> Found<'m> {
    fn new(model: &'m Model) -> Self {
        let mut by_node = HashMap::new();
        for (p, local) in model.programs.iter().zip(within(model)) {
            let mut by_step: HashMap<_, _> = local.into_iter().map(|l| (l.step, l)).collect();
            for c in &p.calls {
                // One of CICS has no `Local`: it knows no contained program.
                by_node.entry(Rc::as_ptr(&c.place)).or_insert((c, by_step.remove(&c.step)));
            }
        }
        Found { by_node }
    }
}

fn call(retained: &Retained, model: &Model, owners: &Owners, found: &Found, name: &Rc<Tree>) -> CallEntry {
    let text = text_of(name);
    // For an item, the model knows what was moved to it.
    let (known, local) = found.by_node.get(&Rc::as_ptr(name)).map_or((None, None), |(c, local)| (Some(*c), local.as_ref()));
    let programs = match known {
        // Those which are known only in part have a reason in `unknown`.
        Some(c) if c.to.is_empty() => c.candidates.clone(),
        Some(c) => c.to.clone(),
        None => unquoted(&text).map(|t| t.trim().to_uppercase()).into_iter().collect(),
    };
    let unknown = known.and_then(|c| c.unknown.clone());
    let to_program = |(name, to): (&String, &Option<(usize, usize)>)| {
        let to = &model.programs[(*to)?.0];
        to.parent.map(|_| ContainedEntry { name: name.clone(), around: around(model, to) })
    };
    let contained = local.iter().flat_map(|l| l.names.iter().zip(&l.found)).filter_map(to_program).collect();
    let owner = owners.owner_of(name);
    CallEntry {
        programs,
        text,
        place: place(retained, name),
        caller: owner.map(entry_name).unwrap_or_default(),
        caller_around: owner.map(|p| around(model, p)).unwrap_or_default(),
        contained,
        unknown,
    }
}

/// The programs of a model by their nodes, to find which program a node is in.
struct Owners<'m> {
    by_node: HashMap<*const Tree, &'m cobaltite_semantics::Program>,
}

impl<'m> Owners<'m> {
    fn new(model: &'m Model) -> Self {
        let by_node = model.programs.iter().filter(|p| !p.name.is_empty()).map(|p| (Rc::as_ptr(&p.node), p)).collect();
        Owners { by_node }
    }

    /// The name of the innermost program which a node is in, upper case; empty if it is in none.
    /// Up the parents, not a search of the tree: the first program on the way is the innermost,
    /// as a nested program's node is inside that of the program which contains it. The search was
    /// quadratic in the size of the file (docs/execution/performance.md, "Language server: latency per edit").
    fn program_of(&self, node: &Rc<Tree>) -> String {
        self.owner_of(node).map(entry_name).unwrap_or_default()
    }

    /// The innermost program which a node is in.
    fn owner_of(&self, node: &Rc<Tree>) -> Option<&'m cobaltite_semantics::Program> {
        std::iter::successors(Some(node.clone()), |n| n.parent()).find_map(|n| self.by_node.get(&Rc::as_ptr(&n)).copied())
    }
}

/// The tables which the EXEC SQL statements name, with what they do with them.
pub(crate) fn tables(retained: &Retained, model: &Model) -> Vec<TableEntry> {
    let mut execs = Vec::new();
    if let Some(tree) = &retained.tree {
        visit(tree, &mut |n| {
            if n.is_node_named("execSQLStatement") && !retained.is_inherited(n) {
                execs.push(n.clone());
            }
        });
    }
    let mut out = Vec::new();
    let owners = Owners::new(model);
    for exec in execs {
        let program = owners.program_of(&exec);
        for (table, operation) in sql_tables(&exec) {
            out.push(TableEntry { program: program.clone(), table, operation, place: place(retained, &exec) });
        }
    }
    out
}

/// The COPY statements, also those in copybooks, with the file which each copies. With
/// preprocessing that which the preprocessor took, none where it took none (missing, or refused);
/// without, the file which the dialect would take, in its order (see
/// [`cobaltite_grammars::dialects::Dialect::copy_first_folder`]). The extensions of copybooks
/// must have been set (see `CobolFiles`).
pub(crate) fn copies(retained: &Retained, settings: &ParserSettings) -> Result<Vec<CopyEntry>, ApiError> {
    let paths = copybook_paths(settings);
    let cobcpy = cobcpy(settings);
    let mut dialect = (!settings.preprocessing).then(|| syntax_of(settings)).transpose()?;
    let from_environment = dialect.as_ref().is_some_and(|d| d.copy_library_from_environment());
    let working = match &*settings.directives_folder {
        "" => std::env::current_dir().ok(),
        folder => Some(PathBuf::from(folder)),
    };
    let mut out = Vec::new();
    if let Some(tree) = retained.own_tree() {
        visit(tree, &mut |n| {
            // [MF] A $SET counts for the COPY statements after it: COPYDIR and TRUNCCOPY ("$SET: Any"), and those before the first line.
            if n.is_node_named("directive") {
                dialect = dialect.take().map(|d| d.with_directives([n.clone()]));
            }
            if !n.is_node_named("copyStatement") {
                return;
            }
            let first = dialect.as_ref().map_or(FirstFolder::OfSource, |d| d.copy_first_folder());
            let later = dialect.as_ref().map_or_else(Default::default, |d| d.copy_later(&cobcpy));
            let Some(name) = n.child_named("textName").map(|t| text_of(&t)) else { return };
            let library = n.child_named("libraryName").map(|t| text_of(&t));
            // As the preprocessor looks for it: FOLD-COPY-NAME of Micro Focus (HRCDRHCDIR3G), the
            // names and extensions of IBM, the order of the extensions of the dialect (see
            // `Dialect::copy_lookup`).
            let fold = |s: &str| dialect.as_ref().map_or_else(|| s.to_string(), |d| d.fold_copy_name(s));
            let explicit = settings.copybook_extensions.clone().unwrap_or_default();
            let (lookup_name, extensions) = match &dialect {
                Some(d) => d.copy_lookup(&name, &explicit),
                None => (name.clone(), Extensions::Any),
            };
            let lookup_library = library.as_deref().map(fold);
            let at = place(retained, n);
            let source = at.resource.as_deref().map(Path::new);
            let path = match settings.preprocessing {
                true => n.copybook().map(Path::to_path_buf),
                // One which the dialect refuses (COPYSEARCH"RM", a library whose variable is not
                // set) has none, as with preprocessing.
                false => match lookup_library.as_deref() {
                    Some(l) if from_environment => {
                        library_folders(l, working.as_deref()).and_then(|f| locate_in_library(&lookup_name, source, &f, &extensions)).ok().flatten()
                    }
                    _ => locate_in_order(&lookup_name, lookup_library.as_deref(), source, first, working.as_deref(), &paths, &extensions, &later).ok().flatten(),
                },
            };
            out.push(CopyEntry {
                name: unquoted(&name).unwrap_or(&name).to_string(),
                library,
                // As in the positions of its text.
                path: path.map(|p| canonical_name(&p).to_string()),
                place: at,
            });
        });
    }
    Ok(out)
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
        // The name, without where the parser looked for it.
        if let Some(name) = m.text.strip_prefix("Missing SQL include file ").and_then(|rest| rest.split(';').next()) {
            let place = Place { resource: Some(result.file.clone()), ..Default::default() };
            copies.push(CopyEntry { name: name.to_string(), library: None, path: None, place });
        }
    }
}

/// The parser only tells the name of a missing copybook ("Missing copybook X", "... X in LIB",
/// then maybe where it looked). Says where it is asked for as well, with what the parser told
/// after the name. Each message goes with one COPY which copies no file, in order.
pub(crate) fn place_missing_copybooks(retained: &Retained, settings: &ParserSettings, messages: &mut Vec<Message>) -> Result<(), ApiError> {
    const MISSING: &str = "Missing copybook ";
    if !messages.iter().any(|m| m.text.starts_with(MISSING)) {
        return Ok(());
    }
    let mut missing: Vec<CopyEntry> = copies(retained, settings)?.into_iter().filter(|c| c.path.is_none()).collect();
    // What follows the name and library in the message, if it is that of the COPY.
    let after = |text: &str, c: &CopyEntry| -> Option<String> {
        let rest = text.strip_prefix(MISSING)?;
        let rest = [c.name.clone(), format!("'{}'", c.name), format!("\"{}\"", c.name)].iter().find_map(|n| rest.strip_prefix(n.as_str()))?;
        let rest = match &c.library {
            Some(library) => rest.strip_prefix(" in ")?.strip_prefix(library.as_str())?,
            None => rest,
        };
        (rest.is_empty() || rest.starts_with(';')).then(|| rest.to_string())
    };
    let mut placed = Vec::new();
    messages.retain(|m| {
        let Some((at, hint)) = missing.iter().enumerate().find_map(|(i, c)| after(&m.text, c).map(|h| (i, h))) else { return true };
        let c = missing.remove(at);
        placed.push(Message {
            severity: Severity::Warning,
            text: format!("The copybook {} was not found{hint}", c.name),
            line: c.place.line,
            column: c.place.column,
            start: c.place.start,
            end: c.place.end,
            token_text: Some(c.name),
            resource: c.place.resource,
        });
        false
    });
    messages.extend(placed);
    Ok(())
}

pub(crate) fn skipped(retained: &Retained) -> Vec<SkippedEntry> {
    let Some(tree) = retained.own_tree() else { return Vec::new() };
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{rules, Session};

    /// The search of the whole tree which [`Owners::program_of`] replaced, kept to show that
    /// both find the same program.
    fn program_by_search(model: &Model, node: &Rc<Tree>) -> String {
        fn has(within: &Rc<Tree>, node: &Rc<Tree>) -> bool {
            Rc::ptr_eq(within, node) || within.children().iter().any(|c| has(c, node))
        }
        let depth = |p: &cobaltite_semantics::Program| std::iter::successors(p.parent, |&i| model.programs[i].parent).count();
        let all = model.programs.iter().filter(|p| !p.name.is_empty() && has(&p.node, node));
        all.max_by_key(|p| depth(p)).map(|p| unquoted(&p.name).unwrap_or(&p.name).to_uppercase()).unwrap_or_default()
    }

    // Nested programs (one of them named by a literal), a program after them, and statements
    // which a copybook brings, copied with REPLACING into two programs.
    const MAIN: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           CALL 'A1'.
           COPY STMTS REPLACING ==:T:== BY =='OUTT'==.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           CALL 'B1'.
           COPY STMTS REPLACING ==:T:== BY =='INNT'==.
           EXEC SQL DELETE FROM TABI END-EXEC.
           GOBACK.
       END PROGRAM INNER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. 'Sib'.
       PROCEDURE DIVISION.
           CALL 'C1'.
           GOBACK.
       END PROGRAM 'Sib'.
       END PROGRAM OUTER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECOND.
       PROCEDURE DIVISION.
           CALL 'D1'.
           EXEC SQL DELETE FROM TABS END-EXEC.
           GOBACK.
       END PROGRAM SECOND.
";

    const STMTS: &str = "           CALL :T:.
           EXEC SQL DELETE FROM TABC END-EXEC.
";

    #[test]
    fn the_program_of_a_statement_is_found_up_its_parents() {
        let dir = std::env::temp_dir().join(format!("cobaltite-program-of-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("MAIN.cbl"), MAIN).unwrap();
        std::fs::write(dir.join("STMTS.cpy"), STMTS).unwrap();
        let settings = ParserSettings {
            preprocessing: true,
            copybook_paths: vec![dir.to_string_lossy().into_owned()],
            ..Default::default()
        };
        let parsed = Session::default().parse_file(&dir.join("MAIN.cbl").to_string_lossy(), &settings).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let retained = parsed.retained;
        let model = crate::semantics::model(&retained, rules(&settings).unwrap());

        let calls: Vec<_> = calls(&retained, &model).into_iter().map(|c| (c.programs.join(" "), c.caller)).collect();
        let expected = [("A1", "OUTER"), ("OUTT", "OUTER"), ("B1", "INNER"), ("INNT", "INNER"), ("C1", "SIB"), ("D1", "SECOND")];
        assert_eq!(calls, expected.map(|(a, b)| (a.to_string(), b.to_string())));
        let tables: Vec<_> = tables(&retained, &model).into_iter().map(|t| (t.table, t.program)).collect();
        let expected = [("TABC", "OUTER"), ("TABC", "INNER"), ("TABI", "INNER"), ("TABS", "SECOND")];
        assert_eq!(tables, expected.map(|(a, b)| (a.to_string(), b.to_string())));

        // Every node of the tree, statements from the copybook too, has the program which the
        // search of the whole tree found.
        let owners = Owners::new(&model);
        let tree = retained.tree.as_ref().unwrap();
        let mut nodes = 0;
        visit(tree, &mut |n| {
            nodes += 1;
            assert_eq!(owners.program_of(n), program_by_search(&model, n), "{:?}", n.name());
        });
        assert!(nodes > 100, "{nodes}");
    }

    /// The callers of the calls in a source, and that the walk up the parents gives the same
    /// program as the search of the whole tree for every node.
    fn callers(name: &str, source: &str) -> Vec<(String, String)> {
        let settings = ParserSettings { preprocessing: true, ..Default::default() };
        let parsed = Session::default().parse_text(name, source.to_string(), &settings).unwrap();
        let retained = parsed.retained;
        let model = crate::semantics::model(&retained, rules(&settings).unwrap());
        let owners = Owners::new(&model);
        let mut nodes = 0;
        visit(retained.tree.as_ref().unwrap(), &mut |n| {
            nodes += 1;
            assert_eq!(owners.program_of(n), program_by_search(&model, n), "{name}: {:?}", n.name());
        });
        assert!(nodes > 50, "{name}: {nodes}");
        calls(&retained, &model).into_iter().map(|c| (c.programs.join(" "), c.caller)).collect()
    }

    // T0158 review: a CALL in DECLARATIVES, and programs which CICS LINK and XCTL start (`by_cics`,
    // whose place is the value of PROGRAM, deep inside the EXEC CICS statement).
    const CICS_AND_DECLARATIVES: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINP.
       PROCEDURE DIVISION.
       DECLARATIVES.
       ERR SECTION.
           USE AFTER ERROR PROCEDURE ON INPUT.
       D1.
           CALL 'DECL1'.
       END DECLARATIVES.
       M SECTION.
       A.
           EXEC CICS LINK PROGRAM('LINKED') END-EXEC.
           EXEC CICS XCTL PROGRAM('XCTLD') END-EXEC.
           GOBACK.
       END PROGRAM MAINP.
";

    /// The programs and entry points which a CALL finds, also by a literal with a prefix (HRLHLHPDFX02, HRLHLHPDF902,
    /// HRLHLHCLANU014F001): their names are without it, and without the null of `Z"..."`.
    #[test]
    fn programs_and_entry_points_named_with_a_prefix_hrlhlhpdfx02_hrlhlhpdf902() {
        let source = "       PROGRAM-ID. z\"Sub\".\n       PROCEDURE DIVISION.\n           CALL c\"E2\".\n           GOBACK.\n       ENTRY z\"E1\".\n           GOBACK.\n       ENTRY c\"E2\".\n           GOBACK.\n       ENTRY X\"4533\".\n           GOBACK.\n       ENTRY \"E4\".\n           GOBACK.\n       END PROGRAM z\"Sub\".\n";
        let settings = ParserSettings { preprocessing: true, dialect: cobaltite_api::Dialect::Mf, ..Default::default() };
        let retained = Session::default().parse_text("SUB.cbl", source.to_string(), &settings).unwrap().retained;
        let model = crate::semantics::model(&retained, rules(&settings).unwrap());
        let names: Vec<String> = programs(&retained, &model).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["SUB", "E1", "E2", "E3", "E4"]);
        let calls: Vec<_> = calls(&retained, &model).into_iter().map(|c| (c.programs.join(" "), c.caller)).collect();
        assert_eq!(calls, [("E2".to_string(), "SUB".to_string())]);
    }

    // T0158 review: a class whose methods are programs inside the object, inside the class.
    const CLASS: &str = "       IDENTIFICATION DIVISION.
       CLASS-ID. C.
       ENVIRONMENT DIVISION.
       DATA DIVISION.
       IDENTIFICATION DIVISION.
       OBJECT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION.
       IDENTIFICATION DIVISION.
       METHOD-ID. M1.
       PROCEDURE DIVISION.
       P.
           CALL 'FROMM1'.
       END METHOD M1.
       IDENTIFICATION DIVISION.
       METHOD-ID. M2.
       PROCEDURE DIVISION.
       P.
           CALL 'FROMM2'.
       END METHOD M2.
       END OBJECT.
       END CLASS C.
";

    #[test]
    fn the_program_of_calls_by_cics_in_declaratives_and_in_methods() {
        let expected = [("DECL1", "MAINP"), ("LINKED", "MAINP"), ("XCTLD", "MAINP")];
        assert_eq!(callers("MAINP.cbl", CICS_AND_DECLARATIVES), expected.map(|(a, b)| (a.to_string(), b.to_string())));
        // IDX-039: around a method is its class.
        let settings = ParserSettings { preprocessing: true, ..Default::default() };
        let retained = Session::default().parse_text("C.cbl", CLASS.to_string(), &settings).unwrap().retained;
        let model = crate::semantics::model(&retained, rules(&settings).unwrap());
        assert_eq!(calls(&retained, &model).into_iter().map(|c| c.caller_around.join("/")).collect::<Vec<_>>(), ["C", "C"]);
        let expected = [("FROMM1", "M1"), ("FROMM2", "M2")];
        assert_eq!(callers("C.cbl", CLASS), expected.map(|(a, b)| (a.to_string(), b.to_string())));
    }
}
