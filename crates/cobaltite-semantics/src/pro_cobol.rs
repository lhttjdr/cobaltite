//! What the options of Pro*COBOL ask of a program: where its host variables are declared.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::oracle::OracleOptions;

use crate::{Definition, ItemId, Model, Outcome, Program};

/// The items of the program which are in a Declare Section: after `EXEC SQL BEGIN DECLARE
/// SECTION` and before `END DECLARE SECTION`, with the items in them.
pub fn in_declare_section(p: &Program) -> HashSet<ItemId> {
    let entries: HashMap<*const Tree, ItemId> =
        p.items.iter().enumerate().filter(|(_, i)| !i.is_varying_part()).map(|(id, i)| (Rc::as_ptr(&i.node), id)).collect();
    let mut found = HashSet::new();
    let mut inside = false;
    let mut stack = vec![p.node.clone()];
    while let Some(node) = stack.pop() {
        if node.is_node_named("declareSectionStatement") {
            inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
            continue;
        }
        if inside {
            if let Some(&id) = entries.get(&Rc::as_ptr(&node)) {
                found.insert(id);
            }
        }
        stack.extend(node.children().into_iter().rev());
    }
    // The items in those, and NAME-LEN and NAME-ARR of PIC X VARYING.
    for id in 0..p.items.len() {
        if !found.contains(&id) && std::iter::successors(p.items[id].parent, |&i| p.items[i].parent).any(|i| found.contains(&i)) {
            found.insert(id);
        }
    }
    found
}

/// With DECLARE_SECTION=YES, Pro*COBOL takes only items declared in a Declare Section as host
/// variables (Pro*COBOL Programmer's Guide 10.2, 2-15): the program is refused where it uses
/// another one in an SQL statement.
pub(crate) fn check_declare_sections(model: &mut Model, options: &OracleOptions) {
    if !options.declare_section {
        return;
    }
    let declared: Vec<HashSet<ItemId>> = model.programs.iter().map(in_declare_section).collect();
    for p in &mut model.programs {
        let mut wrong = Vec::new();
        for r in &p.references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            if r.node.ancestor("execSQLStatement").is_some() && !declared[t.program].contains(&item) {
                wrong.push((r.node.clone(), r.name.clone()));
            }
        }
        for (node, name) in wrong {
            let why = format!(
                "not supported: the host variable {name}, which is not declared in a Declare Section, while DECLARE_SECTION=YES \
                 (Pro*COBOL Programmer's Guide 10.2, 2-15)"
            );
            p.refused.push((node, why));
        }
        // "If DECLARE_SECTION=TRUE then you must have a Declare Section and you must place
        // EXEC SQL VAR statements in the Declare Section" (Pro*COBOL Programmer's Guide 10.2, 4-34).
        let mut inside = false;
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            if node.is_node_named("declareSectionStatement") {
                inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
                continue;
            }
            if node.is_node_named("execSQLStatement") && !inside {
                if let Some(v) = crate::syntax::first_below(&node, "varStatement") {
                    let text = crate::syntax::text_of(&v);
                    let why = format!(
                        "not supported: {text}, as with DECLARE_SECTION=YES EXEC SQL VAR has to be in a Declare Section \
                         (Pro*COBOL Programmer's Guide 10.2, 4-34)"
                    );
                    p.refused.push((node.clone(), why));
                }
            }
            stack.extend(node.children().into_iter().rev());
        }
    }
}

/// Host variables which Pro*COBOL does not see: an item used in an SQL statement (also as an
/// indicator) whose entry, or the entry of an item in it or of a group which holds it, is in a
/// copybook of COPY, also of one in a member of EXEC SQL INCLUDE. "Copy statements are not parsed by
/// Pro*COBOL. Therefore, files included with the COPY command should not contain definitions of Host
/// variables" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 9.0 to 23 the same, 10.2, 2-10); 8.1.5 and
/// 8.1.6: "Copy statements are not supported by Pro*COBOL" (8.1.6, 2-14); 8.0.5: "only INCLUDEd files
/// are precompiled" (2-12). That holds with DECLARE_SECTION=YES and NO alike: the precompiler does not
/// read the entry either way. Items of a copybook which no SQL statement uses stay the compiler's.
pub(crate) fn refuse_host_variables_in_copybooks(model: &mut Model) {
    // Where the entry of an item is in a copybook of COPY: the file and line of the entry.
    let copied = |p: &Program, id: ItemId| -> Option<String> {
        let token = p.items[id].node.start_token()?;
        token.replaced()?.copybook()?;
        let start = token.start();
        Some(format!("{}line {}", start.resource_name().map(|r| format!("{r}: ")).unwrap_or_default(), start.linenumber))
    };
    let mut found = Vec::new();
    for (id, p) in model.programs.iter().enumerate() {
        for r in &p.references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            if r.node.ancestor("execSQLStatement").is_none() {
                continue;
            }
            // The item, the groups which hold it, then the items in it.
            let of = &model.programs[t.program];
            let up = std::iter::successors(Some(item), |&i| of.items[i].parent);
            let down = (0..of.items.len()).filter(|&i| std::iter::successors(of.items[i].parent, |&j| of.items[j].parent).any(|j| j == item));
            if let Some(at) = up.chain(down).find_map(|i| copied(of, i)) {
                found.push((id, r.node.clone(), r.name.clone(), at));
            }
        }
    }
    for (id, node, name, at) in found {
        let why = format!(
            "not supported: the host variable {name}, declared in a copybook of COPY ({at}), which Pro*COBOL does not read: \
             \"Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain \
             definitions of Host variables\" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10); declare it in the program \
             or in a member of EXEC SQL INCLUDE"
        );
        model.programs[id].refused.push((node, why));
    }
}

/// Why a statement of SQL with `q'...'` or `nq'...'` is refused, with or without strict mode.
pub const Q_QUOTES: &str = "not supported: q'...' and nq'...' in EXEC SQL. \
     No guide says how the precompiler reads them: they are not in the Programmer's Guides of Pro*COBOL \
     1.8 and 8.0.5 to 26 (PDF and HTML, English and Japanese), their release notes and Getting Started, \
     nor in the Pro*C/C++ Programmer's Guide 19, searched for q'[, q'{, q'(, q'<, q'!, nq', \
     \"quoting mechanism\" and \"alternative quoting\". \
     PL/SQL has them from 10.1 (2-6 of the PL/SQL User's Guide and Reference 10.1).";

/// The statements of SQL with a literal `q'...'` or `nq'...'`: Q or NQ right before a quote. The
/// tokens of a COBOL source split such a literal at each quote of the text in it, so what follows
/// is not to be relied on; the statement is refused, not read. Those of a nested program are its own.
pub(crate) fn refuse_q_quotes(model: &mut Model) {
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &mut model.programs {
        let mut found = Vec::new();
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            if !Rc::ptr_eq(&node, &p.node) && programs.contains(&Rc::as_ptr(&node)) {
                continue;
            }
            if node.is_node_named("execSQLStatement") {
                if node.tokens().windows(2).any(|w| is_q_quote(&w[0], &w[1])) {
                    found.push(node);
                }
                continue;
            }
            stack.extend(node.children().into_iter().rev());
        }
        p.refused.extend(found.into_iter().map(|n| (n, Q_QUOTES.to_string())));
    }
}

/// Whether a word Q or NQ is right before a string in apostrophes, with nothing between.
fn is_q_quote(word: &TokenRef, string: &TokenRef) -> bool {
    matches!(word.text().to_ascii_uppercase().as_str(), "Q" | "NQ")
        && string.has_tag(Tag::STRING)
        && string.text().starts_with('\'')
        && i32::try_from(word.len()).is_ok_and(|n| word.start().position_in_file + n == string.start().position_in_file)
}

/// The paragraphs which each SQL statement can go to after it because of a WHENEVER, by the
/// pointer of the statement, with whether it performs them (DO PERFORM) and the condition. Pro*COBOL's WHENEVER
/// holds to the end of the source file, across program units (Pro*COBOL Programmer's Guide
/// 10.2, 8-15, E-69).
pub(crate) fn whenevers(tree: &Rc<Tree>) -> HashMap<*const Tree, Vec<(String, bool, String)>> {
    type Out = HashMap<*const Tree, Vec<(String, bool, String)>>;
    fn walk(node: &Rc<Tree>, now: &mut HashMap<String, Option<(String, bool)>>, out: &mut Out) {
        for c in node.children() {
            if c.is_node_named("execSQLStatement") {
                let text = crate::syntax::text_of(&c).to_uppercase();
                let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ':').filter(|w| !w.is_empty()).collect();
                match words.get(2..).unwrap_or_default() {
                    ["WHENEVER", rest @ ..] => {
                        // PERFORM without DO: WHENEVER of OpenESQL (Visual COBOL 11.0).
                        let is_action = |w: &&&str| matches!(**w, "GO" | "GOTO" | "CONTINUE" | "STOP" | "DO" | "PERFORM");
                        let condition = rest.iter().take_while(|w| !is_action(w)).copied().collect::<Vec<_>>().join(" ");
                        // NOTFOUND of Pro*COBOL (G E-68).
                        let condition = if condition == "NOTFOUND" { "NOT FOUND".to_string() } else { condition };
                        let action = rest.iter().find(is_action).copied();
                        let performs = (action == Some("DO") && rest.contains(&"PERFORM")) || action == Some("PERFORM");
                        // STOP and DO CALL go to no paragraph.
                        let label = c
                            .descendant(&["sqlStatement", "wheneverStatement"])
                            .and_then(|w| w.child_named("hostLabel"))
                            .map(|l| crate::syntax::text_of(&l).trim().to_uppercase());
                        let value = if matches!(action, Some("GO" | "GOTO")) || performs { label.map(|l| (l, performs)) } else { None };
                        now.insert(condition, value);
                    }
                    _ => {
                        let mut targets: Vec<(String, bool, String)> =
                            now.iter().filter_map(|(c, v)| v.as_ref().map(|(l, p)| (l.clone(), *p, c.clone()))).collect();
                        targets.sort();
                        out.insert(Rc::as_ptr(&c), targets);
                    }
                }
                continue;
            }
            walk(&c, now, out);
        }
    }
    let mut out = HashMap::new();
    walk(tree, &mut HashMap::new(), &mut out);
    out
}

/// With NESTED=YES, the default, the SQLCA which EXEC SQL INCLUDE gives is GLOBAL, so that the
/// programs in the one which includes it have it too; "This also applies to SQLDA and ORACA"
/// (Pro*COBOL Programmer's Guide 10.2, 2-17, 14-23). Such a record is one which comes from a file
/// other than the source of its program, whose name starts with its own: SQLCA, ORACA, SQLDA.
/// One which the program declares itself is as it is written.
pub(crate) fn included_areas(model: &mut Model, options: &OracleOptions) {
    if !options.nested {
        return;
    }
    let file = |node: &Tree| node.start_position().and_then(|p| p.resource().cloned());
    for p in &mut model.programs {
        let own = file(&p.node);
        for item in p.items.iter_mut().filter(|i| i.parent.is_none()) {
            let Some(name) = item.name.as_deref().filter(|n| ["SQLCA", "ORACA", "SQLDA"].contains(n)) else { continue };
            let Some(from) = file(&item.node).filter(|f| Some(f) != own.as_ref()) else { continue };
            let stem = std::path::Path::new(&*from).file_name().map(|f| f.to_string_lossy().to_uppercase()).unwrap_or_default();
            if stem.starts_with(name) {
                item.global = true;
            }
        }
    }
}

/// "Mixing simple host variables with host tables in the VALUES clause of an INSERT, UPDATE, or
/// DELETE statement causes only the first element of any host table to be processed because
/// simple host variables are treated as host tables of dimension one and Pro*COBOL always uses the
/// smallest declared dimension. You receive a warning when this occurs" (Pro*COBOL Programmer's
/// Guide 10.2, 7-10). Only INSERT has a VALUES clause.
pub(crate) fn warn_of_mixed_values(model: &mut Model) {
    // Whether an item gives tables, and whether it gives scalars: an element of a table is one of
    // a table, and a structure gives what its items give.
    fn kinds(model: &Model, program: usize, item: ItemId) -> (bool, bool) {
        let items = &model.programs[program].items;
        let mut up = Some(item);
        while let Some(i) = up {
            if items[i].occurs.is_some() {
                return (true, false);
            }
            up = items[i].parent;
        }
        fn down(items: &[crate::DataItem], i: ItemId) -> (bool, bool) {
            if items[i].occurs.is_some() {
                return (true, false);
            }
            if items[i].children.is_empty() {
                return (false, true);
            }
            items[i].children.iter().map(|&c| down(items, c)).fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1))
        }
        down(items, item)
    }
    for id in 0..model.programs.len() {
        let mut found: Vec<(Rc<Tree>, bool, bool)> = Vec::new();
        for r in &model.programs[id].references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            let Some(values) = r.node.ancestor("insertValues") else { continue };
            if values.ancestor("execSQLStatement").is_none() {
                continue;
            }
            let (table, scalar) = kinds(model, t.program, item);
            match found.iter_mut().find(|(v, ..)| Rc::ptr_eq(v, &values)) {
                Some(f) => (f.1, f.2) = (f.1 || table, f.2 || scalar),
                None => found.push((values, table, scalar)),
            }
        }
        for (values, _, _) in found.into_iter().filter(|(_, table, scalar)| *table && *scalar) {
            let text = "only the first element of the host tables in VALUES is used, as the host variables which are not tables count as tables of one element (Pro*COBOL Programmer's Guide 10.2, 7-10)";
            model.programs[id].issue(crate::Certainty::Remark, crate::remarks::VALUES_FIRST_ELEMENT, &values, text.into());
        }
    }
}
