//! What statements do with areas and handles which they do not name, in the data flow of the graph: the fields of a CD, the
//! items of a report ([`crate::report_groups`]), and for Pro*COBOL the ORACA, the runtime context, and what a descriptor has the
//! address of. As for the registers ([`crate::registers`]) what runs and checks a program does not see this: [`add_areas`] changes
//! the model of a graph only.
//!
//! - The fields of a CD: Micro Focus COBOL Language Reference - Additional Topics (HP-UX and MPE/iX 5.0), The Communication Module;
//!   its General Rules are named below.
//! - Pro*COBOL Programmer's Guide 10.2: ORACA 8-17 to 8-21, contexts 12-5 and 12-6, descriptors of ANSI dynamic SQL chapter 10, the
//!   SQLDA of Method 4 chapter 11.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Access;
use cobaltite_core::trees::Tree;

use crate::flow::{StepId, StepKind};
use crate::return_code::use_of;
use crate::syntax::*;
use crate::uses::Use;
use crate::*;

/// The fields of the ORACA which SQLLIB reads, and the area itself: the uses which the analysis has of them do not look at ORACA=YES.
const OF_ORACA: [&str; 5] = ["ORACA", "ORACCHF", "ORADBGF", "ORAHCHF", "ORASTXTF"];
/// "They are automatically set by every COMMIT or ROLLBACK statement" (8-20).
const OF_CACHE: [&str; 6] = ["ORAHOC", "ORAMOC", "ORACOC", "ORANOR", "ORANPR", "ORANEX"];
/// "Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT, are not saved in the ORACA" (8-20).
const NOT_SAVED: [&str; 3] = ["connectStatement", "fetchStatement", "commitStatement"];
/// Statements which SQLLIB may do itself, of which the page does not tell whether their text is saved.
const UNSETTLED: [&str; 12] = [
    "rollbackStatement", "savepointStatement", "openStatement", "closeStatement", "describeStatement", "lobStatement", "allocateHostStatement",
    "freeHostStatement", "allocateDescriptorStatement", "deallocateDescriptorStatement", "getDescriptorStatement", "setDescriptorStatement",
];

type Place = (ProgramId, ItemId);
/// The program which has the item, and the use.
type Found = Vec<(ProgramId, Use)>;

/// Adds the uses of areas and handles which statements do not name.
pub fn add_areas(model: &mut Model) {
    let mut found: Found = Vec::new();
    let mut untold: Vec<(ProgramId, Rc<Tree>, &'static str)> = Vec::new();
    for id in 0..model.programs.len() {
        communication(model, id, &mut found);
        let set_before = set_by_the_mcs(&model.programs[id]);
        model.programs[id].from_outside.extend(set_before);
    }
    let (of_reports, with_procedures) = report_groups::uses(model);
    found.extend(of_reports);
    untold.extend(with_procedures.into_iter().map(|(id, statement)| (id, statement, "use-reporting")));
    // [MF] What a function of the user does with its arguments and with files is not followed into the statement.
    for (id, p) in model.programs.iter().enumerate() {
        for a in &p.activations {
            // The step has the node around the statement.
            let step = a.statement.parent().filter(|p| p.is_node_named("statement")).unwrap_or_else(|| a.statement.clone());
            if !untold.iter().any(|(at, s, reason)| *at == id && Rc::ptr_eq(s, &step) && *reason == "user-function") {
                untold.push((id, step, "user-function"));
            }
        }
    }
    let statements = sql_statements(model);
    names_of_descriptors(model, &statements, &mut untold);
    if model.pro_cobol {
        oraca(model, &statements, &mut found, &mut untold);
        contexts(model, &statements, &mut found);
        references(model, &statements, &mut found, &mut untold);
    }
    for (owner, u) in found {
        model.programs[owner].uses.push(u);
    }
    for (id, statement, reason) in untold {
        model.programs[id].untold.push((statement, reason));
    }
}

fn implicit(id: ProgramId, item: ItemId, access: Access, node: &Rc<Tree>, step: StepId) -> Use {
    Use { implicit: true, ..use_of(id, item, access, node, step) }
}

/// The item with a name, in a program or the nearest one around it.
fn item_named(model: &Model, id: ProgramId, name: &str) -> Option<Place> {
    std::iter::successors(Some(id), |&q| model.programs[q].parent).find_map(|q| {
        model.programs[q].names.get(name)?.iter().find_map(|d| match d {
            Definition::Item(i) => Some((q, *i)),
            _ => None,
        })
    })
}

// -- the communication module ------------------------------------------------

/// The names of the fields, in the order in which `build` makes them.
const INPUT: [&str; 11] = ["QUEUE", "SUB-QUEUE-1", "SUB-QUEUE-2", "SUB-QUEUE-3", "DATE", "TIME", "SOURCE", "LENGTH", "END", "STATUS", "COUNT"];
const OUTPUT: [&str; 5] = ["COUNT", "LENGTH", "STATUS", "ERROR", "DESTINATION"];
const BOTH: [&str; 6] = ["DATE", "TIME", "TERMINAL", "LENGTH", "END", "STATUS"];
const QUEUES: [&str; 4] = ["QUEUE", "SUB-QUEUE-1", "SUB-QUEUE-2", "SUB-QUEUE-3"];

/// The fields of the area of a CD which have a name, or all where a record after the CD describes the area again: that has names for
/// their bytes. Each with what it is.
fn fields(p: &Program, area: ItemId) -> (&'static [&'static str], Vec<(&'static str, ItemId)>) {
    // ERROR KEY and DESTINATION are in a table, if there is one.
    let all: Vec<ItemId> = p.items[area].children.iter().flat_map(|&c| if p.items[c].children.is_empty() { vec![c] } else { p.items[c].children.clone() }).collect();
    let names: &[&str] = match all.len() {
        11 => &INPUT,
        5 => &OUTPUT,
        _ => &BOTH,
    };
    let is_described = p.items.iter().any(|i| i.redefines == Some(area));
    (names, names.iter().copied().zip(all).filter(|(_, i)| is_described || p.items[*i].name.is_some()).collect())
}

/// The fields of a CD FOR INITIAL which the MCS sets before the first statement (General Rule 7).
fn set_by_the_mcs(p: &Program) -> Vec<ItemId> {
    let mut out = Vec::new();
    for (i, item) in p.items.iter().enumerate() {
        let is_area = item.section == Section::Communication && item.parent.is_none() && !item.children.is_empty() && !item.node.has_child("levelNumber");
        if is_area && says_initial(&item.node) {
            let (kind, fields) = fields(p, i);
            let is_set = |name: &str| if kind.len() == INPUT.len() { QUEUES.contains(&name) } else { name == "TERMINAL" };
            out.extend(fields.into_iter().filter(|(name, _)| is_set(name)).map(|(_, i)| i));
        }
    }
    out
}

fn says_initial(format: &Rc<Tree>) -> bool {
    format.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("INITIAL"))
}

fn communication(model: &Model, id: ProgramId, found: &mut Found) {
    let p = &model.programs[id];
    let targets: HashMap<*const Tree, Target> = p.references.iter().filter_map(|r| match r.outcome {
        Outcome::Resolved(t @ Target { definition: Definition::Other(_), .. }) => Some((Rc::as_ptr(&r.node), t)),
        _ => None,
    }).collect();
    if targets.is_empty() {
        return;
    }
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(statement) = &s.kind else { continue };
        let Some(kind) = statement.children().into_iter().find(|c| c.is_node()) else { continue };
        let name = kind.name().unwrap_or_default();
        let holder = match name {
            "receiveStatement" | "sendStatement" | "enableStatement" | "disableStatement" | "purgeStatement" => Some(kind.clone()),
            "acceptStatement" => first_below(&kind, "acceptMessageCount"),
            _ => None,
        };
        let Some(target) = holder.and_then(|h| h.children().iter().filter(|c| c.is_node()).find_map(|c| crate::texts::target_in(&targets, c))) else { continue };
        let Definition::Other(other) = target.definition else { continue };
        let Some(area) = model.programs[target.program].communication_area(other) else { continue };
        let (of, fields) = fields(&model.programs[target.program], area);
        let of_terminal = kind.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("TERMINAL"));
        let (reads, sets) = deeds(name, of, of_terminal);
        for (field, item) in fields {
            // A field which is read and set, as the queues of RECEIVE, has two uses.
            let ways = [(reads.contains(&field), Access::Read), (sets.contains(&field), Access::Write)];
            for (_, access) in ways.into_iter().filter(|(is, _)| *is) {
                // An error key is set only where a destination is not known (General Rule 23).
                let may_keep = field == "ERROR" && access == Access::Write;
                found.push((target.program, Use { may_keep, ..implicit(id, item, access, &kind, step) }));
            }
        }
    }
}

/// The fields which a statement reads, and those which it sets (RECEIVE: General Rules 6, 9 to 14; ACCEPT:
/// 2; ENABLE and DISABLE: 2 to 4, 6; SEND: 18, 20, 23; a CD for I-O: 26 to 36).
fn deeds(statement: &str, of: &[&str], of_terminal: bool) -> (Vec<&'static str>, Vec<&'static str>) {
    let (is_input, is_output) = (of.len() == INPUT.len(), of.len() == OUTPUT.len());
    match statement {
        "receiveStatement" if is_input => (QUEUES.to_vec(), [&QUEUES[..], &["DATE", "TIME", "SOURCE", "LENGTH", "END", "STATUS"]].concat()),
        "receiveStatement" => (vec!["TERMINAL"], vec!["DATE", "TIME", "LENGTH", "END", "STATUS"]),
        "acceptStatement" => (QUEUES.to_vec(), vec!["COUNT", "STATUS"]),
        "sendStatement" if is_output => (vec!["COUNT", "LENGTH", "DESTINATION"], vec!["STATUS", "ERROR"]),
        "sendStatement" => (vec!["TERMINAL", "LENGTH"], vec!["STATUS"]),
        // ENABLE, DISABLE and PURGE.
        _ if is_output => (vec!["COUNT", "DESTINATION"], vec!["STATUS", "ERROR"]),
        _ if is_input && of_terminal => (vec!["SOURCE"], vec!["STATUS"]),
        _ if is_input => (QUEUES.to_vec(), vec!["STATUS"]),
        _ => (vec!["TERMINAL"], vec!["STATUS"]),
    }
}

// -- Pro*COBOL ---------------------------------------------------------------

/// An EXEC SQL of the file, in the order of the source.
struct Sql {
    program: ProgramId,
    step: StepId,
    /// The `statement`.
    statement: Rc<Tree>,
    exec: Rc<Tree>,
    /// The `sqlStatement`.
    sql: Rc<Tree>,
    /// ORACA=YES, on the command line or by an EXEC ORACLE OPTION before it (14-6, 14-24).
    has_oraca: bool,
    /// The host variable of the CONTEXT USE before it (12-6), none after DEFAULT.
    context: Option<(ProgramId, Rc<Tree>)>,
}

impl Sql {
    fn is(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.sql.has_child(n))
    }

    /// Whether SQLLIB does something for it: not a directive or a declaration, nor what makes and frees contexts.
    fn is_executed(&self) -> bool {
        embedded::sets_sqlcode(&self.exec) && !self.is(&["contextStatement", "enableThreadsStatement"])
    }
}

/// The options and CONTEXT USE count where they are written, whatever the flow is and also in the next program.
fn sql_statements(model: &Model) -> Vec<Sql> {
    let mut steps: HashMap<*const Tree, (ProgramId, StepId, Rc<Tree>)> = HashMap::new();
    for (id, p) in model.programs.iter().enumerate() {
        for (step, s) in p.flow.steps.iter().enumerate() {
            if let StepKind::Statement(n) = &s.kind {
                steps.extend(n.child_named("execSQLStatement").map(|e| (Rc::as_ptr(&e), (id, step, n.clone()))));
            }
        }
    }
    if steps.is_empty() {
        return Vec::new();
    }
    type Now = (bool, Option<(ProgramId, Rc<Tree>)>);
    fn walk(node: &Rc<Tree>, steps: &HashMap<*const Tree, (ProgramId, StepId, Rc<Tree>)>, now: &mut Now, out: &mut Vec<Sql>) {
        for c in node.children().iter().filter(|c| c.is_node()) {
            if let Some((name, value)) = oracle_option(c) {
                if name == "ORACA" {
                    now.0 = value == "YES";
                }
            } else if !c.is_node_named("execSQLStatement") {
                walk(c, steps, now, out);
            } else if let (Some((program, step, statement)), Some(sql)) = (steps.get(&Rc::as_ptr(c)), first_below(c, "sqlStatement")) {
                if let Some(context) = sql.descendant(&["contextStatement", "contextUse"]) {
                    now.1 = first_below(&context, "hostParameterName").map(|n| (*program, n));
                }
                let (has_oraca, context) = now.clone();
                out.push(Sql { program: *program, step: *step, statement: statement.clone(), exec: c.clone(), sql, has_oraca, context });
            }
        }
    }
    let mut out = Vec::new();
    if let Some(tree) = &model.tree {
        walk(tree, &steps, &mut (model.oracle.oraca, None), &mut out);
    }
    out
}

fn oraca(model: &mut Model, statements: &[Sql], found: &mut Found, untold: &mut Vec<(ProgramId, Rc<Tree>, &'static str)>) {
    let of_sql: HashSet<(ProgramId, StepId)> = statements.iter().map(|s| (s.program, s.step)).collect();
    for p in &mut model.programs {
        let items = &p.items;
        p.uses.retain(|u| {
            let is_ours = u.implicit && u.step.is_some_and(|s| of_sql.contains(&(u.program, s)));
            !is_ours || !items[u.item].name.as_deref().is_some_and(|n| OF_ORACA.iter().any(|o| n.eq_ignore_ascii_case(o)))
        });
    }
    for s in statements.iter().filter(|s| s.has_oraca && s.is_executed()) {
        let mut add = |name: &str, access: Access, may_keep: bool| {
            let place = item_named(model, s.program, name);
            found.extend(place.map(|(owner, item)| (owner, Use { may_keep, ..implicit(s.program, item, access, &s.exec, s.step) })));
            place.is_some()
        };
        for name in ["ORACCHF", "ORADBGF"] {
            add(name, Access::Read, false);
        }
        // Only CONNECT reads this one (8-19).
        if s.is(&["connectStatement"]) {
            add("ORAHCHF", Access::Read, false);
        }
        for name in ["ORASFNM", "ORASLNR"] {
            add(name, Access::Write, false);
        }
        if s.is(&["commitStatement", "rollbackStatement"]) {
            for name in OF_CACHE {
                add(name, Access::Write, false);
            }
        }
        if !s.is(&NOT_SAVED) {
            add("ORASTXTF", Access::Read, false);
            // Whether it is saved is what the flag tells (8-19).
            if add("ORASTXT", Access::Write, true) && s.is(&UNSETTLED) {
                untold.push((s.program, s.statement.clone(), "oraca-text"));
            }
        }
    }
}

/// The context which each statement has: the precompiler puts its name into it, so in another program it is the item of that one.
fn contexts(model: &Model, statements: &[Sql], found: &mut Found) {
    for s in statements.iter().filter(|s| s.is_executed()) {
        let Some((written_in, name)) = &s.context else { continue };
        let Some(last) = name.children_named("identifier").pop() else { continue };
        let resolved = model.programs[*written_in].references.iter().filter(|_| *written_in == s.program).find_map(|r| match r.outcome {
            Outcome::Resolved(Target { program, definition: Definition::Item(i) }) if Rc::ptr_eq(&r.node, &last) => Some((program, i)),
            _ => None,
        });
        if let Some((owner, item)) = resolved.or_else(|| item_named(model, s.program, &name_of(&last))) {
            found.push((owner, implicit(s.program, item, Access::Read, &s.exec, s.step)));
        }
    }
}

/// The descriptor of a statement: `USING` or `INTO DESCRIPTOR name`.
enum Descriptor {
    /// The name of one of ANSI dynamic SQL as it is written, in upper case.
    Literal(String),
    /// A host variable: the name of such a descriptor, or an SQLDA; and the name of an SQLDA without a colon.
    Item,
}

/// Those in a node, not in a query in it.
fn descriptors(node: &Rc<Tree>) -> Vec<Descriptor> {
    let of = |d: Rc<Tree>| {
        let text = text_of(&d);
        let text = text.trim();
        match text.strip_prefix(['\'', '"']) {
            Some(rest) => Descriptor::Literal(rest.trim_end_matches(['\'', '"']).to_uppercase()),
            None => Descriptor::Item,
        }
    };
    all_below(node, "descriptorName").into_iter().map(of).collect()
}

/// A host variable which names a descriptor of ANSI dynamic SQL is read. An SQLDA is a group (Pro*COBOL, chapter 11): DESCRIBE reads its
/// sizes and addresses and fills it, the others read it, and the items at its addresses are not told.
///
/// Db2 and OpenESQL: each item where an SQLDA stands is one. DESCRIBE and PREPARE INTO fill it and keep SQLN, which the program has set; it sets
/// the addresses after them, so only OPEN, FETCH and EXECUTE use what is there (Db2 12 for z/OS SQL Reference SC27-8859-02, pp. 1981,
/// 1985, 2165). Another host variable there stays as it is: no page says what it is.
fn names_of_descriptors(model: &mut Model, statements: &[Sql], untold: &mut Vec<(ProgramId, Rc<Tree>, &'static str)>) {
    let by_step: HashMap<(ProgramId, StepId), &Sql> = statements.iter().map(|s| ((s.program, s.step), s)).collect();
    let pro_cobol = model.pro_cobol;
    for p in &mut model.programs {
        let items = &p.items;
        for u in p.uses.iter_mut().filter(|u| !u.implicit && u.access == Access::Any) {
            let Some(s) = u.step.and_then(|step| by_step.get(&(u.program, step))) else { continue };
            let name = if u.node.is_node_named("descriptorName") { Some(u.node.clone()) } else { u.node.ancestor("descriptorName") };
            if !name.is_some_and(|n| pro_cobol || embedded::is_sqlda(&n)) {
                continue;
            }
            let is_sqlda = !pro_cobol || !items[u.item].children.is_empty();
            let is_filled = s.is(&["describeStatement", "prepareStatement"]);
            u.access = if is_sqlda && is_filled { Access::Update } else { Access::Read };
            let has_addresses = is_sqlda && (pro_cobol || !is_filled);
            let is_told = |(id, statement, reason): &(ProgramId, Rc<Tree>, &str)| *id == s.program && Rc::ptr_eq(statement, &s.statement) && *reason == "address";
            if has_addresses && !untold.iter().any(is_told) {
                untold.push((s.program, s.statement.clone(), "address"));
            }
        }
    }
}

/// SET DESCRIPTOR ... REF puts the address of a host variable into the descriptor (10-6): the statements which use the descriptor use
/// the item.
fn references(model: &Model, statements: &[Sql], found: &mut Found, untold: &mut Vec<(ProgramId, Rc<Tree>, &'static str)>) {
    // By the name of the descriptor.
    let mut held: HashMap<String, Vec<Place>> = HashMap::new();
    for s in statements {
        let Some(set) = s.sql.child_named("setDescriptorStatement") else { continue };
        let is_ref = |n: &Rc<Tree>| n.ancestor("setDescriptorItem").is_some_and(|i| i.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("REF")));
        let mut places: Vec<Place> = Vec::new();
        for (owner, p) in model.programs.iter().enumerate() {
            let is_here = |u: &&Use| u.program == s.program && u.step == Some(s.step) && !u.implicit && is_ref(&u.node);
            places.extend(p.uses.iter().filter(is_here).map(|u| (owner, u.item)));
        }
        if places.is_empty() {
            continue;
        }
        match descriptors(&set).pop() {
            Some(Descriptor::Literal(name)) => held.entry(name).or_default().extend(places),
            _ => untold.push((s.program, s.statement.clone(), "address")),
        }
    }
    if held.is_empty() {
        return;
    }
    for s in statements.iter().filter(|s| s.is(&["openStatement", "executeStatement", "fetchStatement"])) {
        let is_fetch = s.is(&["fetchStatement"]);
        let into: Vec<Rc<Tree>> = ["executeInto", "openInto"].iter().flat_map(|n| all_below(&s.sql, n)).collect();
        let using: Vec<Rc<Tree>> = if is_fetch { vec![s.sql.clone()] } else { ["executeUsing", "inputUsing"].iter().flat_map(|n| all_below(&s.sql, n)).collect() };
        let input = if is_fetch { Access::Write } else { Access::Read };
        for (node, access) in using.iter().map(|n| (n, input)).chain(into.iter().map(|n| (n, Access::Write))) {
            for d in descriptors(node) {
                match d {
                    Descriptor::Literal(name) => {
                        let places = held.get(&name).into_iter().flatten();
                        found.extend(places.map(|&(owner, item)| (owner, Use { may_keep: access == Access::Write, ..implicit(s.program, item, access, &s.exec, s.step) })));
                    }
                    // Its value can be the name of one of those.
                    Descriptor::Item => untold.push((s.program, s.statement.clone(), "address")),
                }
            }
        }
    }
}
