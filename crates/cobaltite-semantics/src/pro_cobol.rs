//! What the options of Pro*COBOL ask of a program: where its host variables are declared.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::oracle::OracleOptions;

use crate::{Certainty, Definition, ItemId, Model, Outcome, Program};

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
            let is_other = !Rc::ptr_eq(&node, &p.node) && programs.contains(&Rc::as_ptr(&node));
            // Only statements of the procedure division are executed (cobaltite_ir), as BEGIN DECLARE SECTION is not.
            if is_other || ["identificationDivision", "environmentDivision", "dataDivision"].iter().any(|d| node.is_node_named(d)) {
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

/// The paragraph of a WHENEVER which an SQL statement can go to after it: its name, whether it is
/// performed (DO PERFORM), the condition, and the `hostLabel` of the WHENEVER.
pub(crate) type WheneverTarget = (String, bool, String, Rc<Tree>);

/// The paragraphs which each SQL statement can go to after it because of a WHENEVER, by the
/// pointer of the statement, with whether it performs them (DO PERFORM) and the condition. Pro*COBOL's WHENEVER
/// holds to the end of the source file, across program units (Pro*COBOL Programmer's Guide
/// 10.2, 8-15, E-69).
pub(crate) fn whenevers(tree: &Rc<Tree>) -> HashMap<*const Tree, Vec<WheneverTarget>> {
    type Out = HashMap<*const Tree, Vec<WheneverTarget>>;
    fn walk(node: &Rc<Tree>, now: &mut HashMap<String, Option<(String, bool, Rc<Tree>)>>, out: &mut Out) {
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
                        let label = c.descendant(&["sqlStatement", "wheneverStatement"]).and_then(|w| w.child_named("hostLabel"));
                        let value = if matches!(action, Some("GO" | "GOTO")) || performs {
                            label.map(|l| (crate::syntax::text_of(&l).trim().to_uppercase(), performs, l))
                        } else {
                            None
                        };
                        now.insert(condition, value);
                    }
                    _ => {
                        let mut targets: Vec<WheneverTarget> = now
                            .iter()
                            .filter_map(|(c, v)| v.as_ref().map(|(l, p, node)| (l.clone(), *p, c.clone(), node.clone())))
                            .collect();
                        targets.sort_by(|a, b| (&a.0, a.1, &a.2).cmp(&(&b.0, b.1, &b.2)));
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

/// Why a WHENEVER of Pro*COBOL whose paragraph is not in the program of a statement in its scope is
/// refused before the run. Pro*COBOL generates a plain PERFORM or GO TO there: DO PERFORM "transfers control
/// to a COBOL section or paragraph" (Programmer's Guide 26, GUID-97E271FE; 19c 8.3.8.8, 8-14), GOTO "branches to the
/// specified paragraph or section" (GUID-3BA38460; 8.3.8.9, 8-14), and "the usual
/// rules for PERFORMing a paragraph or section apply" (GUID-CA276F71; 19c 8.3.9.1, 8-15). Pro*COBOL has no
/// message for an unknown label (Error Messages 9.2 and 11.2, PCB), so the COBOL compiler reports it: COBCH0348
/// "Procedure name ... undeclared" (Visual COBOL 12.0 Messages, ovb1742952362934; SE 4.0 SP2 emsynt 0348), and
/// a serious error is one for which "the compiler will not generate code unless corrected" (SE 4.0 SP2
/// emsynt). An option to defer the refusal to the run was considered and rejected (user, 2026-12-22): no
/// compiler accepts such a program.
pub fn missing_whenever_target(name: &str, performs: bool) -> String {
    let how = if performs {
        "WHENEVER ... DO PERFORM is a PERFORM of a section or paragraph of this program, to which \"the usual rules \
         for PERFORMing a paragraph or section apply\" (Pro*COBOL Programmer's Guide 26, GUID-CA276F71)"
    } else {
        "WHENEVER ... GOTO \"branches to the specified paragraph or section\" of this program (Pro*COBOL Programmer's Guide \
         26, GUID-3BA38460)"
    };
    format!(
        "{name} is not defined: {how}, and the COBOL compiler refuses a procedure name which is not declared \
         (COBCH0348, Visual COBOL 12.0 Messages, ovb1742952362934) as a serious error, for which it generates no \
         code; define the section or paragraph {name} in this program"
    )
}

/// The SQL statements which only tell the precompiler something: nothing is executed for them, so no
/// WHENEVER acts after them. cobaltite_ir skips them; [`whenever_acts_after`] uses the same list.
pub const DECLARATIONS: [&str; 8] = [
    "wheneverStatement",
    "declareCursorStatement",
    "declareTableStatement",
    "declareSectionStatement",
    "declareDatabaseStatement",
    "declareStatementStatement",
    "varStatement",
    "arraylenStatement",
];

/// Whether the statement of an `sqlStatement` is one of [`DECLARATIONS`].
pub fn is_declaration(statement: &Tree) -> bool {
    DECLARATIONS.iter().any(|n| statement.is_node_named(n))
}

/// Whether a WHENEVER in effect acts after this EXEC SQL statement of the procedure division, as
/// cobaltite_ir lowers it: not after [`DECLARATIONS`], nor after CONTEXT USE, which is a directive that
/// only names the runtime context (Pro*COBOL Programmer's Guide 10.2, 12-6, E-15).
pub fn whenever_acts_after(exec: &Tree) -> bool {
    let Some(sql) = exec.child_named("sqlStatement") else { return false };
    // As cobaltite_ir finds it: the first part which is a node, other than AT, a directive or empty text.
    let is_part = |c: &Rc<Tree>| c.is_node() && !["atDatabase", "directive"].iter().any(|n| c.is_node_named(n)) && !(c.is_node_named("unknown") && crate::syntax::text_of(c).is_empty());
    let statement = sql.children().into_iter().find(is_part);
    statement.is_some_and(|s| !is_declaration(&s) && !s.has_child("contextUse"))
}

/// `check` reports what the run refuses (cobaltite_ir): a WHENEVER ... DO PERFORM or GOTO whose paragraph
/// is not in the program of an SQL statement in its scope, once for each program and WHENEVER, at its label
/// as the run does, with the text of [`missing_whenever_target`] (Programmer's Guide 26, GUID-CA276F71,
/// GUID-3BA38460; COBCH0348, ovb1742952362934). Without a statement in its scope there is no PERFORM
/// (12.2, 8-14), and nothing is reported.
pub(crate) fn check_whenever_targets(model: &mut Model, all: &HashMap<*const Tree, Vec<WheneverTarget>>) {
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &mut model.programs {
        let mut reported = HashSet::new();
        let mut found = Vec::new();
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            let is_other = !Rc::ptr_eq(&node, &p.node) && programs.contains(&Rc::as_ptr(&node));
            // Only statements of the procedure division are executed (cobaltite_ir), as BEGIN DECLARE SECTION is not.
            if is_other || ["identificationDivision", "environmentDivision", "dataDivision"].iter().any(|d| node.is_node_named(d)) {
                continue;
            }
            if node.is_node_named("execSQLStatement") {
                let acts = whenever_acts_after(&node);
                for (label, performs, _, at) in all.get(&Rc::as_ptr(&node)).into_iter().flatten().filter(|_| acts) {
                    if !p.procedures.iter().any(|x| x.name == *label) && reported.insert(Rc::as_ptr(at)) {
                        found.push((at.clone(), missing_whenever_target(label, *performs)));
                    }
                }
                continue;
            }
            stack.extend(node.children().into_iter().rev());
        }
        // As for other names (resolve.rs): with text which was not understood it may be there.
        let complete = p.gaps.is_empty();
        for (node, text) in found {
            let (certainty, text) = if complete {
                (Certainty::Sure, text)
            } else {
                (Certainty::Unsure, format!("{text} (it may be in a copybook or other text which was not understood)"))
            };
            p.issue(certainty, crate::ids::NAMES_NO_PROCEDURE, &node, text);
        }
    }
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
