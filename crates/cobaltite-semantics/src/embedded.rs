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
    /// With [`Access::Any`]: the statement gets its value and can give it another one, but does not
    /// keep where it is, as an argument of a stored procedure.
    pub in_out: bool,
    pub is_procedure: bool,
    /// See [`crate::uses::Use::new_address`].
    pub new_address: Option<bool>,
}

/// The names in an EXEC statement which need their own rules. Those in DL/I
/// commands are the same nodes as elsewhere in a program. `pro_cobol`: the SQL
/// is for Pro*COBOL, which takes a host variable without its colon in the INTO
/// clause, as `bareHostParameterSpecification` in the grammar tells. `open_esql`: it is for OpenESQL,
/// where a parameter of CALL without a direction is an input.
pub(crate) fn names(exec: &Rc<Tree>, pro_cobol: bool, open_esql: bool) -> Vec<HostName> {
    let mut out = Vec::new();
    match exec.name().unwrap_or_default() {
        "execSQLStatement" => sql(exec, pro_cobol, open_esql, &mut Vec::new(), &mut out),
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

fn sql(node: &Rc<Tree>, pro_cobol: bool, open_esql: bool, within: &mut Vec<String>, out: &mut Vec<HostName>) {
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
                in_out: false,
                name: None,
                is_procedure: true,
                new_address: None,
            }),
            // `:GROUP.ITEM`, or `GROUP.ITEM` without the colon
            "hostParameterName" | "bareHostParameterName" => {
                let mut parts = c.children_named("identifier");
                let Some(node) = parts.pop() else { continue };
                parts.reverse();
                let (access, in_out) = match sql_access(within) {
                    Way::Is(access) => (access, false),
                    Way::InOut => (Access::Any, true),
                };
                out.push(HostName { node, qualifiers: parts, access, in_out, name: None, is_procedure: false, new_address: None });
            }
            // Pro*COBOL: the name of a descriptor, without the colon, as `INTO BNDDSC` (Pro*COBOL
            // Programmer's Guide 10.2, 10-12 to 10-14, and Sample Program 12); the SQL statement
            // reads and writes the items of its group.
            "descriptorName" if pro_cobol && !c.children().iter().any(|x| x.is_node()) => {
                let text = text_of(&c);
                let text = text.trim();
                if !text.is_empty() && !text.starts_with('\'') && !text.starts_with('"') {
                    out.push(HostName { node: c.clone(), qualifiers: Vec::new(), access: Access::Any, in_out: false, name: None, is_procedure: false, new_address: None });
                }
            }
            name => {
                let is_assigned = target.as_ref().is_some_and(|t| !Rc::ptr_eq(t, &c));
                // Pro*COBOL: `SET DESCRIPTOR ... REF INDICATOR = :I` stores the address of the
                // host variable in the descriptor, which later statements read or write through
                // it (Pro*COBOL Programmer's Guide 10.2, 10-7).
                let is_ref = name == "setDescriptorItem" && c.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("REF"));
                let label = match direction(node, &c, within, open_esql) {
                    Some(way) => way,
                    None if is_ref => "setDescriptorRef",
                    None if is_assigned => "assigned",
                    None => name,
                };
                within.push(label.to_string());
                sql(&c, pro_cobol, open_esql, within, out);
                within.pop();
            }
        }
    }
}

/// What a statement of SQL does with a host variable.
enum Way {
    Is(Access),
    /// See [`HostName::in_out`].
    InOut,
}

// The labels of `direction`; no rule of the grammar has such a name.
const IN: &str = "argument IN";
const OUT: &str = "argument OUT";
const IN_OUT: &str = "argument IN OUT";

/// Which way the values in `c`, a part of `node`, go, if it is an argument or a bind: one of the
/// three labels.
///
/// - An expression, as in `P(:A + 1)`, has no place for a value: only a host variable, or an element of
///   a host table, can get one.
/// - What is between the parentheses after a host variable or a target of `:=` is an index.
/// - A bind of USING says it, and is IN without a word (PL/SQL Language Reference 19, chapter 13, EXECUTE
///   IMMEDIATE, p. 78, and OPEN FOR, p. 122).
/// - A parameter of CALL may say it in OpenESQL, where INPUT is the default (Visual COBOL 11.0, CALL,
///   HRDBRHESQL04); one of EXECSP is an output only with OUT or OUTPUT (EXECSP, HRDBRHESQL0F).
/// - Elsewhere only the procedure knows it.
fn direction(node: &Rc<Tree>, c: &Rc<Tree>, within: &[String], open_esql: bool) -> Option<&'static str> {
    let name = c.name()?;
    if name == "plsqlArgument" && within.last().is_some_and(|w| w == IN) {
        return Some(IN);
    }
    let value = match name {
        "plsqlArguments" if node.is_node_named("plsqlTarget") || node.is_node_named("plsqlHostParameter") => return Some(IN),
        "plsqlBind" => c.child_named("plsqlExpression"),
        // The value of `NAME => :V` is the last one.
        "plsqlArgument" => {
            let choice = ["named", "others", "iteratorChoice"].iter().find_map(|n| c.child_named(n));
            choice.as_ref().unwrap_or(c).children_named("plsqlExpression").pop()
        }
        // A single host variable has no `extendedValueExpression` around it.
        "callArgument" | "execspArgument" => c.child_named("hostParameterSpecification").or_else(|| c.child_named("extendedValueExpression")),
        _ => return None,
    };
    // An argument whose structure is not known can be anything.
    let Some(value) = value else { return Some(IN_OUT) };
    let is_place = |rule: &str| value.is_node_named(rule) || first_below(&value, rule).is_some_and(|h| squeezed(&h) == squeezed(&value));
    if !is_place("plsqlHostParameter") && !is_place("hostParameterSpecification") {
        return Some(IN);
    }
    let mode = match name {
        "plsqlBind" => {
            let words: Vec<String> = c.tokens().iter().map(|t| t.text().to_uppercase()).filter(|w| !w.trim().is_empty()).take(2).collect();
            match (words.first().map(String::as_str), words.get(1).map(String::as_str)) {
                (Some("IN"), Some("OUT")) => "INOUT",
                (Some("OUT"), _) => "OUT",
                _ => "IN",
            }
            .to_string()
        }
        _ => c.child_named("argumentMode").map(|m| squeezed(&m)).unwrap_or_default(),
    };
    Some(match mode.as_str() {
        "OUT" | "OUTPUT" => OUT,
        "INOUT" => IN_OUT,
        "IN" | "INPUT" => IN,
        _ if name == "execspArgument" || name == "callArgument" && open_esql => IN,
        _ => IN_OUT,
    })
}

/// The text of a node without spaces, in upper case.
fn squeezed(node: &Rc<Tree>) -> String {
    text_of(node).split_whitespace().collect::<String>().to_uppercase()
}

fn sql_access(within: &[String]) -> Way {
    let is = |name: &str| within.iter().any(|w| w == name);
    if is("plsqlBlockStatement") {
        return block_access(within);
    }
    let innermost = within.iter().rev().find(|w| !matches!(w.as_str(), "hostParameterSpecification" | "bareHostParameterSpecification" | "indicator"));
    Way::Is(match innermost.map(|s| s.as_str()).unwrap_or_default() {
        "into" | "fetchInto" | "valuesInto" | "returningInto" | "callInto" | "diagnosticsItem" | "hostAssignment" => Access::Write,
        // OpenESQL: the result of a procedure, `:R = CALL P`, and the connection string which
        // CONNECT gives back (Visual COBOL 11.0, CALL, EXECSP and CONNECT).
        "callResult" | "connectReturning" => Access::Write,
        // Pro*COBOL: ALLOCATE puts a handle in it, CONTEXT FREE a null pointer (E-7, E-14, E-15,
        // 12-7); a locator of a LOB which the manual marks IN OUT can be changed (13-8 to 13-18).
        "allocateHostStatement" | "contextAllocate" | "contextFree" | "lobOut" => Access::Write,
        "lobInOut" => return Way::InOut,
        "freeHostStatement" => Access::Any,
        _ if is("executeInto") => Access::Write,
        // Only the procedure knows which of its parameters it sets, unless the argument tells.
        _ if is(OUT) => Access::Write,
        _ if is(IN_OUT) => return Way::InOut,
        // The program of WHENEVER ... DO CALL knows which of its own.
        _ if is("descriptorName") || is("doCall") => Access::Any,
        // What GET DESCRIPTOR fills.
        "descriptorItem" | "count" if is("getDescriptorStatement") => Access::Write,
        // Pro*COBOL: a host variable of SET DESCRIPTOR ... REF is read or written through the
        // descriptor by later statements.
        "setDescriptorRef" => Access::Any,
        // The name of the procedure and an argument which is an expression are here too.
        _ => Access::Read,
    })
}

/// A host variable in a block of PL/SQL (Pro*COBOL Programmer's Guide 10.2, 6-3 to 6-9).
///
/// - The target of `:=` or of INTO gets a value, and a bind of USING which is OUT.
/// - An argument and a cursor variable may get one: only the procedure knows.
/// - Elsewhere in a block whose structure is known, as in an expression or in the WHERE of a query, it is
///   only read; in one whose structure is not known it can be anything.
fn block_access(within: &[String]) -> Way {
    const SETS: [&str; 7] = ["into", "fetchInto", "valuesInto", "returningInto", "executeInto", "callInto", "plsqlTarget"];
    for w in within.iter().rev() {
        match w.as_str() {
            IN | "plsqlSql" | "plsqlBlock" => return Way::Is(Access::Read),
            w if w == OUT || SETS.contains(&w) => return Way::Is(Access::Write),
            IN_OUT | "plsqlCursorName" => return Way::InOut,
            _ => {}
        }
    }
    Way::InOut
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

/// The name of the statement which `PREPARE` prepared and this one executes with USING.
pub(crate) fn executed_statement(exec: &Rc<Tree>) -> Option<String> {
    let s = first_below(exec, "sqlStatement")?.child_named("executeStatement").filter(|s| s.child_named("executeUsing").is_some())?;
    s.child_named("identifier").map(|n| name_of(&n))
}

/// The name of a statement which is prepared, and whether its text may give a host variable of USING a value: a block of PL/SQL
/// (Pro*COBOL Programmer's Guide 10.2, 9-22), a CALL, or RETURNING. One which is not a literal may be any of these.
pub(crate) fn prepared_statement(exec: &Rc<Tree>) -> Option<(String, bool)> {
    let s = first_below(exec, "prepareStatement")?;
    let name = s.child_named("identifier").map(|n| name_of(&n))?;
    Some((name, crate::dataflow::literal_text(&s).is_none_or(|text| gives_values(&text))))
}

fn gives_values(text: &str) -> bool {
    let text = text.to_uppercase();
    let mut words = text.split(|c: char| !c.is_alphanumeric() && !"_$#".contains(c)).filter(|w| !w.is_empty());
    // A comment or a label is before the word which tells it.
    let is_plain = text.trim_start().starts_with(|c: char| c.is_alphabetic());
    !is_plain || matches!(words.next(), Some("BEGIN" | "DECLARE" | "CALL")) || words.any(|w| matches!(w, "RETURNING" | "RETURN"))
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
        out.push(HostName { node, name, qualifiers: Vec::new(), access: Access::Read, in_out: false, is_procedure: false, new_address: None });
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
                out.push(HostName { node, qualifiers: Vec::new(), access: Access::Read, name: None, in_out: false, is_procedure: true, new_address: None });
            }
            continue;
        }
        let from = out.len();
        let new_address = in_value(value, cics_access(&command, option, &has), out);
        // USING of ADDRESS SET and DATAPOINTER of FREEMAIN only name an address (CICS TS 5.3 Application Programming
        // Reference SC34-7402-00). With these options the program goes on also after a command which failed.
        if new_address && !matches!((command.as_str(), option.as_str()), ("ADDRESS", "USING") | ("FREEMAIN", _)) {
            let is_sure = !["RESP", "RESP2", "NOHANDLE"].into_iter().any(has);
            out[from..].iter_mut().filter(|n| n.access == Access::Any).for_each(|n| n.new_address = Some(is_sure));
        }
    }
}

/// The names in the value of an option: `NAME OF GROUP (SUBSCRIPT)`,
/// `LENGTH OF NAME`, an expression, or a literal. Gives whether it is `ADDRESS OF NAME`, and the option can give an address.
fn in_value(value: &Rc<Tree>, access: Access, out: &mut Vec<HostName>) -> bool {
    let parts: Vec<Rc<Tree>> =
        value.children().into_iter().filter(|c| c.is_node() || c.token().is_some_and(counts)).collect();
    let word = |i: usize| parts.get(i).filter(|p| p.is_node_named("cobolWord")).map(|p| name_of(p)).unwrap_or_default();
    let (mut i, mut depth, mut of_special) = (0, 0, None);
    let mut new_address = false;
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
                new_address |= depth == 0 && word(i) == "ADDRESS" && access != Access::Read;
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
        out.push(HostName { node, qualifiers, access, name: None, in_out: false, is_procedure: false, new_address: None });
        of_special = None;
        i += 1;
    }
    new_address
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
