//! The COBOL names in embedded SQL, CICS, DL/I and HTML, and what a command
//! does with them.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::*;
use crate::uses::Access;

/// A data or procedure name in an EXEC statement.
pub(crate) struct HostName {
    pub node: Rc<Tree>,
    /// If that is more than the name.
    pub name: Option<String>,
    /// The innermost group first, as after OF.
    pub qualifiers: Vec<Rc<Tree>>,
    pub access: Access,
    pub is_procedure: bool,
}

/// The names in an EXEC statement which need their own rules. Those in DL/I
/// commands are the same nodes as elsewhere in a program. `pro_cobol`: the SQL
/// is for Pro*COBOL, which takes a host variable without its colon in the INTO
/// clause, as `bareHostParameterSpecification` in the grammar tells.
pub(crate) fn names(exec: &Rc<Tree>, pro_cobol: bool) -> Vec<HostName> {
    let mut out = Vec::new();
    match exec.name().unwrap_or_default() {
        "execSQLStatement" => sql(exec, pro_cobol, &mut Vec::new(), &mut out),
        "execHTMLStatement" => html(exec, &mut out),
        "execCICSStatement" => {
            if let Some(command) = first_below(exec, "cicsStatement") {
                cics(&command, &mut out);
            }
        }
        _ => {}
    }
    out
}

// -- SQL ---------------------------------------------------------------------

fn sql(node: &Rc<Tree>, pro_cobol: bool, within: &mut Vec<String>, out: &mut Vec<HostName>) {
    // In `SET :A = :B` only the first one gets a value.
    let target = node.child_named("hostParameterSpecification").filter(|_| node.is_node_named("hostAssignment"));
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "" => {}
            // For another precompiler it is not a name, nor in a block of PL/SQL, which has its
            // own variables.
            "bareHostParameterSpecification" if !pro_cobol || within.iter().any(|w| w == "plsqlBlockStatement") => {}
            "hostLabel" => out.push(HostName {
                node: c.clone(),
                qualifiers: Vec::new(),
                access: Access::Read,
                name: None,
                is_procedure: true,
            }),
            // `:GROUP.ITEM`, or `GROUP.ITEM` without the colon
            "hostParameterName" | "bareHostParameterName" => {
                let mut parts = c.children_named("identifier");
                let Some(node) = parts.pop() else { continue };
                parts.reverse();
                out.push(HostName { node, qualifiers: parts, access: sql_access(within), name: None, is_procedure: false });
            }
            // Pro*COBOL: the name of a descriptor, without the colon, as `INTO BNDDSC` (Pro*COBOL
            // Programmer's Guide 10.2, 10-12 to 10-14, and Sample Program 12); the SQL statement
            // reads and writes the items of its group.
            "descriptorName" if pro_cobol && !c.children().iter().any(|x| x.is_node()) => {
                let text = text_of(&c);
                let text = text.trim();
                if !text.is_empty() && !text.starts_with('\'') && !text.starts_with('"') {
                    out.push(HostName { node: c.clone(), qualifiers: Vec::new(), access: Access::Any, name: None, is_procedure: false });
                }
            }
            name => {
                let is_assigned = target.as_ref().is_some_and(|t| !Rc::ptr_eq(t, &c));
                // Pro*COBOL: `SET DESCRIPTOR ... REF INDICATOR = :I` stores the address of the
                // host variable in the descriptor, which later statements read or write through
                // it (Pro*COBOL Programmer's Guide 10.2, 10-7).
                let is_ref = name == "setDescriptorItem" && c.tokens().iter().any(|t| t.text().eq_ignore_ascii_case("REF"));
                let label = if is_ref { "setDescriptorRef" } else if is_assigned { "assigned" } else { name };
                within.push(label.to_string());
                sql(&c, pro_cobol, within, out);
                within.pop();
            }
        }
    }
}

fn sql_access(within: &[String]) -> Access {
    let is = |name: &str| within.iter().any(|w| w == name);
    if is("plsqlBlockStatement") {
        return block_access(within);
    }
    let innermost = within.iter().rev().find(|w| !matches!(w.as_str(), "hostParameterSpecification" | "bareHostParameterSpecification" | "indicator"));
    match innermost.map(|s| s.as_str()).unwrap_or_default() {
        "into" | "fetchInto" | "valuesInto" | "returningInto" | "callInto" | "diagnosticsItem" | "hostAssignment" => Access::Write,
        // OpenESQL: the result of a procedure, `:R = CALL P`, and the connection string which
        // CONNECT gives back (Visual COBOL 11.0, CALL, EXECSP and CONNECT).
        "callResult" | "connectReturning" => Access::Write,
        // Pro*COBOL: ALLOCATE puts a handle in it, CONTEXT FREE a null pointer (E-7, E-14, E-15,
        // 12-7); a locator of a LOB which the manual marks IN OUT can be changed (13-8 to 13-18).
        "allocateHostStatement" | "contextAllocate" | "contextFree" | "lobOut" => Access::Write,
        "freeHostStatement" | "lobInOut" => Access::Any,
        _ if is("executeInto") => Access::Write,
        // Only the procedure knows which of its parameters it sets, and the program of WHENEVER
        // ... DO CALL which of its own.
        _ if is("callStatement") || is("execspStatement") || is("descriptorName") || is("doCall") => Access::Any,
        // What GET DESCRIPTOR fills.
        "descriptorItem" | "count" if is("getDescriptorStatement") => Access::Write,
        // Pro*COBOL: a host variable of SET DESCRIPTOR ... REF is read or written through the
        // descriptor by later statements.
        "setDescriptorRef" => Access::Any,
        _ => Access::Read,
    }
}

/// A host variable in a block of PL/SQL. Where the block can give it a value, it may also not get
/// there, so it can keep the one it had: the target of `:=` or of INTO, an argument, which a
/// procedure can change, a bind of USING, which can be OUT, and a cursor variable. Elsewhere in a
/// block whose structure is known, as in an expression or in the WHERE of a query, it is only
/// read. In one whose structure is not known it can be anything.
fn block_access(within: &[String]) -> Access {
    const SETS: [&str; 10] =
        ["into", "fetchInto", "valuesInto", "returningInto", "executeInto", "callInto", "plsqlTarget", "plsqlArguments", "plsqlBind", "plsqlCursorName"];
    for w in within.iter().rev() {
        match w.as_str() {
            w if SETS.contains(&w) => return Access::Any,
            "plsqlSql" | "plsqlBlock" => return Access::Read,
            _ => {}
        }
    }
    Access::Any
}

/// The name of the cursor, if the statement declares one.
pub(crate) fn declared_cursor(exec: &Rc<Tree>) -> Option<String> {
    cursor(exec, "declareCursorStatement")
}

/// The name of the cursor, if the statement opens one. Only then the
/// variables in its declaration are used.
pub(crate) fn opened_cursor(exec: &Rc<Tree>) -> Option<String> {
    cursor(exec, "openStatement")
}

fn cursor(exec: &Rc<Tree>, statement: &str) -> Option<String> {
    if !exec.is_node_named("execSQLStatement") {
        return None;
    }
    let statement = first_below(exec, statement)?;
    statement.child_named("cursorName").map(|n| name_of(&n))
}

/// Whether the statement sets SQLCODE and the like; not if it is only for the
/// precompiler.
pub(crate) fn sets_sqlcode(exec: &Rc<Tree>) -> bool {
    const DECLARATIONS: [&str; 9] = [
        "includeStatement",
        "wheneverStatement",
        "declareCursorStatement",
        "declareTableStatement",
        "declareSectionStatement",
        "declareDatabaseStatement",
        "declareStatementStatement",
        "varStatement",
        "arraylenStatement",
    ];
    // CONTEXT USE is a directive of Pro*COBOL, as WHENEVER is (12-6, E-15).
    let is_directive = |s: &Rc<Tree>| s.child_named("contextStatement").is_some_and(|c| c.has_child("contextUse"));
    exec.is_node_named("execSQLStatement")
        && first_below(exec, "sqlStatement").is_some_and(|s| !DECLARATIONS.iter().any(|d| s.has_child(d)) && !is_directive(&s))
}

/// Whether a statement changes its host variables, if it does, only while it runs: a stored
/// procedure or a block of PL/SQL gets their values and gives them back, but does not keep
/// where they are.
pub(crate) fn changes_only_then(statement: &Rc<Tree>) -> bool {
    statement.is_node_named("execSQLStatement")
        && first_below(statement, "sqlStatement").is_some_and(|s| s.has_child("plsqlBlockStatement") || s.has_child("callStatement"))
}

// -- HTML --------------------------------------------------------------------

fn html(exec: &Rc<Tree>, out: &mut Vec<HostName>) {
    let mut add = |node: Rc<Tree>, name: Option<String>| {
        out.push(HostName { node, name, qualifiers: Vec::new(), access: Access::Read, is_procedure: false });
    };
    for c in exec.child_named("text").into_iter().flat_map(|t| t.children()) {
        if c.is_node_named("hostVariable") {
            c.child_named("cobolWord").into_iter().for_each(|w| add(w, None));
        } else if let Some(t) = c.token() {
            // Those in quotes, as in `value=":NAME"`, are in the token of the
            // literal.
            for rest in t.text().split(':').skip(1) {
                let end = rest.find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_'))).unwrap_or(rest.len());
                let name = rest[..end].trim_end_matches('-');
                if name.starts_with(|c: char| c.is_alphabetic()) {
                    add(c.clone(), Some(name.to_uppercase()));
                }
            }
        }
    }
}

// -- CICS --------------------------------------------------------------------

/// An option of a CICS command: its name, and the node with its value.
pub(crate) fn cics_options(command: &Rc<Tree>) -> Vec<(String, Option<Rc<Tree>>)> {
    let options = command.children_named("option");
    let read = options.iter().filter_map(|o| {
        let name = o.children().into_iter().find(|c| c.is_node())?;
        let value = o.child_named("value").or_else(|| name.child_named("value"));
        let text = name_of(&name);
        Some((text.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().to_string(), value))
    });
    read.collect()
}

fn cics(statement: &Rc<Tree>, out: &mut Vec<HostName>) {
    let command = statement.child_named("command").map(|c| name_of(&c)).unwrap_or_default();
    let options = cics_options(statement);
    let has = |name: &str| options.iter().any(|(n, _)| n == name);
    for (option, value) in &options {
        let Some(value) = value else { continue };
        if command == "HANDLE" && option != "PROGRAM" {
            // HANDLE CONDITION NOTFND(label)
            for node in value.children_named("cobolWord") {
                out.push(HostName { node, qualifiers: Vec::new(), access: Access::Read, name: None, is_procedure: true });
            }
            continue;
        }
        in_value(value, cics_access(&command, option, &has), out);
    }
}

/// The names in the value of an option: `NAME OF GROUP (SUBSCRIPT)`,
/// `LENGTH OF NAME`, an expression, or a literal.
fn in_value(value: &Rc<Tree>, access: Access, out: &mut Vec<HostName>) {
    let parts: Vec<Rc<Tree>> =
        value.children().into_iter().filter(|c| c.is_node() || c.token().is_some_and(counts)).collect();
    let word = |i: usize| parts.get(i).filter(|p| p.is_node_named("cobolWord")).map(|p| name_of(p)).unwrap_or_default();
    let (mut i, mut depth, mut of_special) = (0, 0, None);
    while i < parts.len() {
        if !parts[i].is_node() {
            match text_of(&parts[i]).as_str() {
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
            i += 1;
            continue;
        }
        match word(i).as_str() {
            "LENGTH" | "ADDRESS" if !word(i + 1).is_empty() => {
                of_special = Some(if word(i) == "LENGTH" { Access::Length } else { Access::Any });
                i += if word(i + 1) == "OF" { 2 } else { 1 };
                continue;
            }
            // DFHRESP(NORMAL)
            "DFHRESP" | "DFHVALUE" => {
                i += 4;
                continue;
            }
            _ => {}
        }
        let node = parts[i].clone();
        let mut qualifiers = Vec::new();
        while matches!(word(i + 1).as_str(), "OF" | "IN") && !word(i + 2).is_empty() {
            qualifiers.push(parts[i + 2].clone());
            i += 2;
        }
        let access = match depth {
            0 => of_special.unwrap_or(access),
            _ => Access::Read,
        };
        out.push(HostName { node, qualifiers, access, name: None, is_procedure: false });
        of_special = None;
        i += 1;
    }
}

/// What a command does with the argument of an option, from the CICS TS
/// application programming reference: data areas which receive something are
/// written, data values read.
fn cics_access(command: &str, option: &str, has: &dyn Fn(&str) -> bool) -> Access {
    use Access::*;
    match (command, option) {
        (_, "RESP" | "RESP2" | "INTO" | "SET") => Write,
        ("ASSIGN" | "ASKTIME", _) => Write,
        ("FORMATTIME", "ABSTIME" | "DATESEP" | "TIMESEP") => Read,
        ("FORMATTIME", _) => Write,
        ("RETRIEVE", "RTRANSID" | "RTERMID" | "QUEUE") => Write,
        ("FETCH", "ABCODE" | "COMPSTATUS" | "CHANNEL") => Write,
        ("QUERY" | "GET", "VALUE" | "MINIMUM" | "MAXIMUM") => Write,
        ("DEFINE", "VALUE" | "MINIMUM" | "MAXIMUM") => Read,
        ("READQ", "NUMITEMS") => Write,
        ("READQ", "ITEM") => Read,
        ("WRITEQ", "ITEM") if !has("REWRITE") => Write,
        ("WRITEQ", "NUMITEMS") => Write,
        ("WRITEQ", "ITEM") => Read,
        // The length there is room for, and then that of what was read.
        ("READ" | "READNEXT" | "READPREV" | "READQ" | "RECEIVE" | "RETRIEVE" | "GET" | "CONVERSE", "LENGTH" | "FLENGTH") => {
            if has("SET") { Write } else { ReadWrite }
        }
        ("READNEXT" | "READPREV", "RIDFLD") => ReadWrite,
        ("WRITE", "RIDFLD") if has("RBA") || has("XRBA") => Write,
        (_, "RIDFLD") => Read,
        ("XCTL" | "RETURN", "COMMAREA") => Read,
        ("SEND", "TEXT" | "ACCUM") => Read,
        ("INQUIRE" | "SET" | "EXTRACT" | "WEB" | "DOCUMENT", o) if !matches!(o, "FROM" | "FROMLENGTH") => Any,
        (
            "ABEND" | "DELAY" | "DELETE" | "DELETEQ" | "DEQ" | "ENDBR" | "ENQ" | "ENTER" | "GETMAIN" | "LINK" | "PUT"
            | "RESETBR" | "RETURN" | "REWRITE" | "SEND" | "START" | "STARTBR" | "WRITE" | "WRITEQ" | "XCTL",
            "LENGTH" | "FLENGTH" | "DATALENGTH",
        ) => Read,
        (
            _,
            "ABCODE" | "CHANNEL" | "CONTAINER" | "COUNTER" | "CURSOR" | "DATASET" | "DCOUNTER" | "FILE" | "FROM"
            | "FROMLENGTH" | "INITIMG" | "INPUTMSG" | "INPUTMSGLEN" | "INTERVAL" | "KEYLENGTH" | "MAP" | "MAPSET" | "POOL"
            | "PROGRAM" | "QNAME" | "QUEUE" | "RESOURCE" | "SYSID" | "TERMID" | "TRACENUM" | "TRANSID" | "USERID",
        ) => Read,
        _ => Any,
    }
}

/// The record which BMS made for a map, if the command uses it without saying
/// so: SEND MAP('X') sends the data in XO, RECEIVE MAP('X') puts it into XI.
pub(crate) fn map_record(exec: &Rc<Tree>) -> Option<(String, Access)> {
    let statement = first_below(exec, "cicsStatement").filter(|_| exec.is_node_named("execCICSStatement"))?;
    let options = cics_options(&statement);
    let has = |names: &[&str]| options.iter().any(|(n, _)| names.contains(&n.as_str()));
    let map = options.iter().find(|(n, _)| n == "MAP").and_then(|(_, v)| v.as_ref()).map(|v| name_of(v))?;
    let name = map.strip_prefix(['\'', '"'])?.trim_end_matches(['\'', '"']).trim().to_string();
    let command = statement.child_named("command")?;
    match name_of(&command).as_str() {
        "SEND" if !has(&["FROM", "MAPONLY"]) => Some((format!("{name}O"), Access::Read)),
        "RECEIVE" if !has(&["INTO", "SET"]) => Some((format!("{name}I"), Access::Write)),
        _ => None,
    }
}
