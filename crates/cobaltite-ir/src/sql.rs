//! EXEC SQL. What a statement does is not looked at, only its text, and which
//! host variables it uses and sets.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::OpenEsqlOptions;
use cobaltite_rules::oracle::{Mode, OracleOptions};
use cobaltite_rules::unspecified::{registry, Decision, Level, Policy};
use cobaltite_runtime::sql::{AnsiDescriptor, AnsiGet, AnsiItem, AnsiSet, Codes, External as VarType, ExternalType, HandleKind, HostWay, LobAttribute, LobPiece, LobRole, LobStatement, LobVerb, OracaArea, OracleSqlda, SqlForm, SqlFormKind, SqldaOrder};
use cobaltite_runtime::{Decimal, Kind, Number, Signs, Repr};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{sqlca, Category, DataItem, Definition, ItemId, NotUnderstood, ProgramId, SqlPseudo, Target, Usage};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::unquoted;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, position, text_of, text_with_places, unsupported, upper, Part, Result};
use crate::*;

pub use cobaltite_runtime::sql::{AreasUse, ArrayLen, Occurrence, SqlOutcome};

/// The statement, and its parts, as the interpreter and compiled programs both have them, with
/// places in storage: see [`cobaltite_runtime::sql`].
pub type Sql = cobaltite_runtime::sql::Sql<Place>;
pub type SqlAction = cobaltite_runtime::sql::SqlAction<Place>;
pub type FetchFrom = cobaltite_runtime::sql::FetchFrom<Place>;
pub type SqlNumber = cobaltite_runtime::sql::SqlNumber<Place>;
pub type SqlRows = cobaltite_runtime::sql::SqlRows<Place>;
pub type Descriptor = cobaltite_runtime::sql::Descriptor<Place>;
pub type SqlText = cobaltite_runtime::sql::SqlText<Place>;
pub type Host = cobaltite_runtime::sql::Host<Place>;
pub type HostValue = cobaltite_runtime::sql::HostValue<Place>;
pub type Cursor = cobaltite_runtime::sql::Cursor<Place>;
pub type Query = cobaltite_runtime::sql::Query<Place>;
pub type SqlArea = cobaltite_runtime::sql::SqlArea<Place>;

/// The same place in another occurrence of its innermost table.
pub fn occurrence(place: &Place, n: u64) -> Place {
    let mut place = place.clone();
    if let Some(s) = place.subscripts.last_mut() {
        s.value = Expression::Number(Decimal::new(n as i128, 0));
    }
    place
}

impl Occurrence for Place {
    fn occurrence(&self, n: u64) -> Place {
        occurrence(self, n)
    }
}

/// The host variables of the query of a cursor which an OPEN of program `id` opens, where
/// the cursor is declared: in that program, or in another of the same source.
pub fn declared_uses(programs: &[Program], id: usize, cursor: usize) -> Option<&[Host]> {
    let source = programs[id].source;
    declared_uses_among(programs.iter().filter(|p| p.source == source), &programs[id], cursor)
}

/// The same, with the programs of the source of `program`.
pub fn declared_uses_among<'p>(source: impl Iterator<Item = &'p Program>, program: &'p Program, cursor: usize) -> Option<&'p [Host]> {
    let c = &program.cursors[cursor];
    if !c.is_foreign {
        return match &c.query {
            Query::Text { uses, .. } => Some(uses),
            Query::Prepared(_) => None,
        };
    }
    source.flat_map(|p| &p.cursors).find_map(|d| match &d.query {
        Query::Text { uses, .. } if d.name == c.name && !d.is_foreign => Some(&uses[..]),
        _ => None,
    })
}

const OUTCOMES: [(&str, SqlOutcome); 4] = [
    ("NOT FOUND", SqlOutcome::NotFound),
    ("NOTFOUND", SqlOutcome::NotFound),
    ("SQLERROR", SqlOutcome::Error),
    ("SQLWARNING", SqlOutcome::Warning),
];

/// What WHENEVER does after a statement (G E-68, 8-12). After DO PERFORM and DO CALL control
/// goes on after the statement.
#[derive(Clone)]
pub(crate) enum WheneverAction {
    /// GO TO a section or paragraph.
    GoTo(Rc<Tree>),
    Perform(Rc<Tree>),
    /// The `doCall` node.
    Call(Rc<Tree>),
    Stop,
}

/// What WHENEVER does after a statement, for each outcome.
pub(crate) type Whenever = Vec<(SqlOutcome, WheneverAction)>;

/// Those for each statement: WHENEVER is for all which are after it in the
/// source, up to the next one for the same outcome. It stays in its program unit.
pub(crate) fn whenever(node: &Rc<Tree>, now: &mut Whenever, out: &mut HashMap<*const Tree, Whenever>) {
    whenever_in(node, now, out, false);
}

/// `across_units`: WHENEVER holds to the end of the source file, also for the SQL statements in
/// the program units after it (Pro*COBOL Programmer's Guide 10.2, 8-15, E-69).
pub(crate) fn whenever_across_units(root: &Rc<Tree>) -> HashMap<*const Tree, Whenever> {
    let mut out = HashMap::new();
    whenever_in(root, &mut Vec::new(), &mut out, true);
    out
}

fn whenever_in(node: &Rc<Tree>, now: &mut Whenever, out: &mut HashMap<*const Tree, Whenever>, across_units: bool) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" if !across_units => {}
            "execSQLStatement" => match c.descendant(&["sqlStatement", "wheneverStatement"]) {
                Some(w) => {
                    let text = upper(&w);
                    let condition = text.trim_start_matches("WHENEVER").trim_start();
                    let Some((_, outcome)) = OUTCOMES.iter().find(|(name, _)| condition.starts_with(name)) else { continue };
                    now.retain(|(o, _)| o != outcome);
                    let words = text.split_whitespace().collect::<Vec<_>>();
                    let action = match (w.child_named("hostLabel"), w.child_named("doCall")) {
                        (Some(label), _) if words.contains(&"PERFORM") => Some(WheneverAction::Perform(label)),
                        (Some(label), _) => Some(WheneverAction::GoTo(label)),
                        (None, Some(call)) => Some(WheneverAction::Call(call)),
                        (None, None) if words.last() == Some(&"STOP") => Some(WheneverAction::Stop),
                        (None, None) => None,
                    };
                    now.extend(action.map(|a| (*outcome, a)));
                }
                None => {
                    out.insert(Rc::as_ptr(&c), now.clone());
                }
            },
            _ => whenever_in(&c, now, out, across_units),
        }
    }
}

/// What the EXEC ORACLE OPTION before a SQL statement set of the options which are followed where they stand in the source
/// (`oracle_options` of cobaltite-semantics refuses the others which change what a program does).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct InlineOptions {
    oraca: Option<bool>,
    /// SELECT_ERROR (Pro*COBOL Programmer's Guide 10.2, 14-27; the asterisk of Table 14-2 on 14-8).
    select_error: Option<bool>,
    /// "The number of rows pre-fetched when that OPEN is done is determined by the last inline PREFETCH option in effect" (10.2, 14-26).
    prefetch: Option<u32>,
    /// MEMFORPREFETCH (26, 14.8.49).
    memforprefetch: Option<u32>,
    /// RELEASE_CURSOR: "set RELEASE_CURSOR before executing the SQL statement", or "before opening the cursor" (10.2, 14-26).
    release_cursor: Option<bool>,
}

/// Those of each SQL statement which has one of them before it in the source: the scope of an inline option is positional, to the
/// end of the file and so across program units (Pro*COBOL Programmer's Guide 10.2, 14-6, 14-7).
pub(crate) fn inline_options(root: &Rc<Tree>) -> HashMap<*const Tree, InlineOptions> {
    fn walk(node: &Rc<Tree>, now: &mut InlineOptions, out: &mut HashMap<*const Tree, InlineOptions>) {
        for c in node.children() {
            if let Some((name, value)) = cobaltite_semantics::oracle_option(&c) {
                match name.as_str() {
                    "ORACA" => now.oraca = Some(value == "YES"),
                    "SELECT_ERROR" => now.select_error = Some(value == "YES"),
                    "PREFETCH" => now.prefetch = value.parse().ok(),
                    "MEMFORPREFETCH" => now.memforprefetch = value.parse().ok(),
                    "RELEASE_CURSOR" => now.release_cursor = Some(value == "YES"),
                    _ => {}
                }
            } else if c.is_node_named("execSQLStatement") {
                if *now != InlineOptions::default() {
                    out.insert(Rc::as_ptr(&c), *now);
                }
            } else {
                walk(&c, now, out);
            }
        }
    }
    let mut out = HashMap::new();
    walk(root, &mut InlineOptions::default(), &mut out);
    out
}

/// What of ROLLBACK a statement joins that Pro*COBOL does not let it: "you cannot specify the RELEASE option in a ROLLBACK TO
/// SAVEPOINT statement" (Programmer's Guide 10.2, 3-14), and RELEASE is neither with TO nor with FORCE (E-56).
fn rollback_with_release(s: &Rc<Tree>) -> Option<&'static str> {
    if !s.is_node_named("rollbackStatement") {
        return None;
    }
    // The words of the statement itself: a savepoint and the text of FORCE are nodes.
    fn words(node: &Rc<Tree>, out: &mut Vec<String>) {
        for c in node.children() {
            match c.name() {
                Some("identifier" | "stringLiteral") => {}
                Some(_) => words(&c, out),
                None => out.push(c.all_text().trim().to_uppercase()),
            }
        }
    }
    let mut all = Vec::new();
    words(s, &mut all);
    let has = |word: &str| all.iter().any(|w| w == word);
    match has("RELEASE") {
        true if has("TO") => Some("TO SAVEPOINT"),
        true if s.has_child("rollbackForce") => Some("FORCE"),
        _ => None,
    }
}

/// Which handles of Pro*COBOL a statement takes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Handles {
    /// Of CONTEXT ALLOCATE, USE and FREE.
    Context,
    /// Of ALLOCATE and FREE.
    Allocated,
    /// Locators of LOBs, of the statements of LOBs.
    Locator,
}

/// The CONTEXT USE of Pro*COBOL before a statement: `None` without one, `Some(None)` for
/// DEFAULT, else its host variable.
pub(crate) type ContextUse = Option<Option<Rc<Tree>>>;

/// Those for each statement: CONTEXT USE is for all executable statements which are after it
/// in the source, up to the next one, as WHENEVER is (Pro*COBOL Programmer's Guide 10.2, 12-6,
/// E-15).
pub(crate) fn context_use(node: &Rc<Tree>, now: &mut ContextUse, out: &mut HashMap<*const Tree, ContextUse>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" => {}
            "execSQLStatement" => match c.descendant(&["sqlStatement", "contextStatement", "contextUse"]) {
                Some(u) => *now = Some(u.child_named("hostParameterSpecification")),
                None => {
                    out.insert(Rc::as_ptr(&c), now.clone());
                }
            },
            _ => context_use(&c, now, out),
        }
    }
}

/// Whether SQL which the grammar does not know can stay as it is. It cannot if
/// it may have a host variable, or be the kind of the statement. INTO in a block of PL/SQL can have a variable of the block,
/// also an element of a collection (PL/SQL Language Reference 23, 14, SELECT INTO Statement); a host variable has its colon there.
pub(crate) fn is_only_text(n: &NotUnderstood) -> bool {
    let is_in = |name: &str| n.within.is_node_named(name) || n.within.ancestor(name).is_some();
    let has_targets = ["into", "fetchInto", "executeInto", "valuesInto", "returningInto", "callInto", "hostAssignment"];
    let is_kind = ["execSQLStatement", "sqlStatement"].iter().any(|k| n.within.is_node_named(k));
    let of_block = is_in("plsqlBlock") || is_in("plsqlBlockStatement") || is_in("plsqlBody");
    is_in("sqlStatement") && !is_kind && (of_block || !has_targets.iter().any(|t| n.within.is_node_named(t))) && !n.tokens.iter().any(|t| t.text().starts_with(':'))
}

/// The statement in EXEC SQL, with its kind.
fn statement(exec: &Rc<Tree>) -> Result<Rc<Tree>> {
    let s = exec.child_named("sqlStatement");
    s.and_then(|s| nodes(&s).into_iter().find(|n| !n.is_node_named("atDatabase"))).map_or_else(|| unsupported(exec), Ok)
}

/// What in a statement is only of OpenESQL, which the grammar takes (埋め込み SQL 文 of Visual
/// COBOL 11.0): its own statements, AT after FOR (not that of CONNECT), FOR where neither Pro*COBOL nor Db2 has it,
/// the result and the named or directed parameters of CALL, the settings of SET, what SET of a
/// host variable tells, the prompt and the connection string of CONNECT, and DESCRIBE CURSOR.
fn of_open_esql(s: &Rc<Tree>) -> Option<String> {
    let name = s.name().unwrap_or_default();
    let own = match name {
        "execspStatement" => Some("EXECSP"),
        "queryOdbcStatement" => Some("QUERY ODBC"),
        "getNextResultSetStatement" => Some("GET NEXT RESULT SET"),
        "resetConnectionStatement" => Some("RESET CONNECTION"),
        "syncpointStatement" => Some("SYNCPOINT"),
        "getHandleStatement" => Some("GET HDBC, GET HENV and GET CONNECTION"),
        "bindConnectionStatement" => Some("BIND CONNECTION"),
        "unbindConnectionStatement" => Some("UNBIND CONNECTION"),
        "beginTransactionStatement" => Some("BEGIN TRAN"),
        "intoStatement" => Some("INTO before INSERT, UPDATE or DELETE"),
        _ => None,
    };
    if let Some(own) = own {
        return Some(own.to_string());
    }
    let clause = |what: &str| Some(what.to_string());
    match () {
        // AT within CONNECT, after the user and the password, is of Pro*COBOL too: `CONNECT { :user IDENTIFIED BY
        // :password | :user_password } [AT { db_name | :host_variable }] [USING :connect_string]` (Pro*COBOL
        // Programmer's Guide 19c, E.9 CONNECT, GUID-8E024106; 10.2, E-12). Only the AT of another statement, which
        // OpenESQL has after FOR, is in the statement; that of Pro*COBOL is before it (`at_of`).
        _ if s.has_child("atDatabase") && name != "connectStatement" => clause("AT after FOR"),
        _ if s.has_child("arrayRows") && ["selectStatement", "callStatement", "executeImmediateStatement"].contains(&name) => clause("FOR before SELECT, CALL or EXECUTE IMMEDIATE"),
        _ if s.has_child("callResult") => clause("the result of CALL before it"),
        // Those without parentheses go as they are written, and with a host variable are not understood.
        _ if s.children_named("callArgument").iter().any(|a| a.has_child("argumentKeyword") || a.has_child("argumentMode")) && cobaltite_semantics::sql_calls_without_parentheses(s).is_empty() => {
            clause("a parameter of CALL with a name or a direction")
        }
        _ if s.has_child("openEsqlSetting") => clause(&format!("SET {}", s.child_named("openEsqlSetting").map(|c| upper(&c)).unwrap_or_default().split_whitespace().next().unwrap_or_default())),
        _ if s.children_named("hostAssignment").iter().any(|a| a.has_child("openEsqlInformation")) => clause("SET of a host variable to CURRENT CONNECTION, CURRENT DATABASE or OPTION"),
        _ if s.has_child("prompt") || s.has_child("connectReturning") => clause("WITH PROMPT and RETURNING of CONNECT"),
        _ if name == "describeStatement" && s.has_child("cursorName") => clause("DESCRIBE CURSOR"),
        _ if s.has_child("cursorScrolling") || s.has_child("cursorConcurrency") => clause("how the cursor scrolls, or its concurrency"),
        _ if s.has_child("moreQueries") => clause("a cursor of several queries separated by \";\""),
        _ if s.child_named("queryExpression").is_some_and(|q| {
            ["callStatement", "execspStatement", "queryOdbcStatement", "insertStatement", "updateStatement", "deleteStatement"].iter().any(|n| q.has_child(n))
        }) =>
        {
            clause("a cursor of a stored procedure, of QUERY ODBC or of OUTPUT")
        }
        _ if below(s, "outputClause").is_some() => clause("OUTPUT of SQL Server"),
        _ if name == "wheneverStatement" && {
            let words = upper(s);
            let words: Vec<&str> = words.split_whitespace().collect();
            words.contains(&"PERFORM") && !words.contains(&"DO")
        } =>
        {
            clause("PERFORM without DO in WHENEVER")
        }
        _ => None,
    }
}

/// The levels which `policy`, that of the source file, gives the points of
/// EXEC SQL and of the PL/SQL interpreter of behaviour no manual settles (`USQ`, `UPL`, docs/unspecified-behaviour.md): what a
/// statement carries to run time ([`cobaltite_runtime::sql::Sql::unspecified`]), so that the
/// interpreter, compiled programs and Java decide alike. One which is not there is `refuse`, as `CobolSql.java` reads it: so a level is
/// left out only if it is `refuse` and the point has no other default, and a `refuse` which was chosen is not lost.
pub(crate) fn sql_levels(policy: &Policy) -> Vec<(String, String)> {
    carried(registry().points().filter(|p| p.code.starts_with("USQ") || p.code.starts_with("UPL")), policy)
}

/// The levels of these points which a statement carries, see [`sql_levels`].
fn carried<'p>(points: impl Iterator<Item = &'p cobaltite_rules::unspecified::Point>, policy: &Policy) -> Vec<(String, String)> {
    points
        .map(|p| (p, policy.level_of(&p.code, Some(p))))
        .filter(|(p, level)| (*level, p.default) != (Level::Refuse, Level::Refuse))
        .map(|(p, level)| (p.code.clone(), level.name().to_string()))
        .collect()
}

/// The text of a place which refuses at a point of behaviour no manual settles, with what the
/// registry adds (as `refused_at` of cobaltite-description). The points of EXEC SQL have no
/// values yet, so no level accepts them; one which got a value before its place can take it is
/// refused with a defect of Cobaltite.
fn refused_at(decision: Decision, place: String) -> String {
    match decision {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { notice, .. } => format!("{place} ({}: the value {} cannot be taken here yet, which is a defect of Cobaltite)", notice.code, notice.value),
    }
}

/// What `sql = "openesql"` still refuses of OpenESQL, with why: what the pages of Visual COBOL
/// 11.0 leave open, and what an answer of the description cannot give.
fn refused_in_open_esql(s: &Rc<Tree>, o: OpenEsqlOptions) -> Option<String> {
    let name = s.name().unwrap_or_default();
    let page = |why: &str, pages: &str| Some(format!("as {why} (Visual COBOL 11.0, {pages})"));
    let words = |c: Rc<Tree>| upper(&c).split_whitespace().map(str::to_string).collect::<Vec<_>>();
    match () {
        // What the pages leave open, or what an answer cannot give.
        _ if name == "queryOdbcStatement" => page("the pages tell what becomes of its result set only for a cursor", "QUERY ODBC, DECLARE CURSOR"),
        _ if !["intoStatement", "declareCursorStatement"].contains(&name) && below(s, "outputClause").is_some() => {
            page("the pages tell where the rows of OUTPUT go only for INTO and a cursor", "INTO, DECLARE CURSOR")
        }
        _ if s.child_named("prompt").is_some_and(|p| !words(p).contains(&"NO".to_string())) => page("WITH PROMPT asks for what the connection needs in a dialog", "CONNECT"),
        _ if s.child_named("cursorScrolling").is_some_and(|c| words(c) == ["DATASET"]) => page("DATASET is only for the OpenESQL Managed Runtime", "DECLARE CURSOR"),
        // With BEHAVIOR=UNOPTIMIZED, and only then, it chooses at run time whether the cursors declared after it
        // scroll (SET SCROLLOPTION, HRDBRHESQL0Y), which is fixed here when they are declared.
        _ if o.unoptimized && s.child_named("openEsqlSetting").is_some_and(|c| words(c).first().is_some_and(|w| w == "SCROLLOPTION")) => {
            page("with BEHAVIOR=UNOPTIMIZED it chooses at run time whether the cursors declared after it scroll, which is told here when they are declared", "SET SCROLLOPTION")
        }
        // SET CONCURRENCY READONLY, which also needs UNOPTIMIZED, makes the cursors after it read only (HRDBRHESQL0V), and
        // whether a read only cursor scrolls then no page tells (as for FOR READ ONLY, GUID-643BE97C).
        _ if o.unoptimized && s.child_named("openEsqlSetting").is_some_and(|c| words(c) == ["CONCURRENCY", "READONLY"]) => {
            page("with BEHAVIOR=UNOPTIMIZED it makes the cursors after it read only, and no page tells whether such a cursor scrolls", "SET CONCURRENCY, GUID-643BE97C")
        }
        _ => None,
    }
}

/// The AT of Pro*COBOL before a statement, which is the node of the statement.
fn at_of(statement: &Rc<Tree>) -> Option<Rc<Tree>> {
    statement.parent().and_then(|s| s.child_named("atDatabase"))
}

/// The declarations of statements of Pro*COBOL at a database, by their names.
fn declared_statements(node: &Rc<Tree>, out: &mut Vec<(String, Rc<Tree>)>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" => {}
            "execSQLStatement" => {
                let Some(d) = c.descendant(&["sqlStatement", "declareStatementStatement"]) else { continue };
                if let (Some(name), Some(at)) = (d.child_named("statementName"), at_of(&d)) {
                    out.push((upper(&name), at));
                }
            }
            _ => declared_statements(&c, out),
        }
    }
}

/// The name of an item of a descriptor, as the manual writes it.
fn ansi_item_name(item: AnsiItem) -> &'static str {
    match item {
        AnsiItem::Type => "TYPE",
        AnsiItem::Length => "LENGTH",
        AnsiItem::OctetLength => "OCTET_LENGTH",
        AnsiItem::ReturnedLength => "RETURNED_LENGTH",
        AnsiItem::ReturnedOctetLength => "RETURNED_OCTET_LENGTH",
        AnsiItem::Precision => "PRECISION",
        AnsiItem::Scale => "SCALE",
        AnsiItem::Nullable => "NULLABLE",
        AnsiItem::Indicator => "INDICATOR",
        AnsiItem::Data => "DATA",
        AnsiItem::Name => "NAME",
        AnsiItem::CharacterSetName => "CHARACTER_SET_NAME",
        AnsiItem::NationalCharacter => "NATIONAL_CHARACTER",
        AnsiItem::InternalLength => "INTERNAL_LENGTH",
    }
}

/// The item which a node of an item of a descriptor names, and whether it has REF: the name is
/// before `=` in SET DESCRIPTOR, and after it in GET DESCRIPTOR.
fn ansi_item(node: &Rc<Tree>, is_set: bool) -> Result<(AnsiItem, bool)> {
    let all = upper(node);
    let (before, after) = all.split_once('=').unwrap_or(("", ""));
    let is_ref = is_set && before.trim().starts_with("REF");
    let name = if is_set { before.trim().trim_start_matches("REF").trim() } else { after.trim() };
    let item = match name.replace(' ', "").as_str() {
        "TYPE" => AnsiItem::Type,
        "LENGTH" => AnsiItem::Length,
        "OCTET_LENGTH" => AnsiItem::OctetLength,
        "RETURNED_LENGTH" => AnsiItem::ReturnedLength,
        "RETURNED_OCTET_LENGTH" => AnsiItem::ReturnedOctetLength,
        "PRECISION" => AnsiItem::Precision,
        "SCALE" => AnsiItem::Scale,
        "NULLABLE" => AnsiItem::Nullable,
        "INDICATOR" => AnsiItem::Indicator,
        "DATA" => AnsiItem::Data,
        "NAME" => AnsiItem::Name,
        "CHARACTER_SET_NAME" => AnsiItem::CharacterSetName,
        "NATIONAL_CHARACTER" => AnsiItem::NationalCharacter,
        "INTERNAL_LENGTH" => AnsiItem::InternalLength,
        _ => return unsupported(node),
    };
    Ok((item, is_ref))
}

fn below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| if c.is_node_named(name) { Some(c.clone()) } else { below(c, name) })
}

fn has_below(node: &Rc<Tree>, name: &str) -> bool {
    node.children().iter().any(|c| c.is_node_named(name) || has_below(c, name))
}

/// The aggregate functions of the SQL Language Reference 23 ("Aggregate Functions"); those whose
/// names end with `_` are families of them.
const AGGREGATES: &[&str] = &[
    "ANY_VALUE", "APPROX_COUNT", "APPROX_COUNT_DISTINCT", "APPROX_COUNT_DISTINCT_AGG", "APPROX_COUNT_DISTINCT_DETAIL",
    "APPROX_MEDIAN", "APPROX_PERCENTILE", "APPROX_PERCENTILE_AGG", "APPROX_PERCENTILE_DETAIL", "APPROX_RANK", "APPROX_SUM",
    "AVG", "BIT_AND_AGG", "BIT_OR_AGG", "BIT_XOR_AGG", "BOOLEAN_AND_AGG", "BOOLEAN_OR_AGG", "CHECKSUM", "COLLECT", "CORR",
    "CORR_", "COUNT", "COVAR_POP", "COVAR_SAMP", "CUME_DIST", "DENSE_RANK", "EVERY", "FIRST", "GROUP_ID", "GROUPING",
    "GROUPING_ID", "JSON_ARRAYAGG", "JSON_OBJECTAGG", "KURTOSIS_POP", "KURTOSIS_SAMP", "LAST", "LISTAGG", "MAX", "MEDIAN",
    "MIN", "PERCENT_RANK", "PERCENTILE_CONT", "PERCENTILE_DISC", "RANK", "REGR_", "SKEWNESS_POP", "SKEWNESS_SAMP",
    "STATS_BINOMIAL_TEST", "STATS_CROSSTAB", "STATS_F_TEST", "STATS_KS_TEST", "STATS_MODE", "STATS_MW_TEST",
    "STATS_ONE_WAY_ANOVA", "STATS_T_TEST_", "STATS_WSR_TEST", "STDDEV", "STDDEV_POP", "STDDEV_SAMP", "SUM",
    "SYS_OP_ZONE_ID", "SYS_XMLAGG", "TO_APPROX_COUNT_DISTINCT", "TO_APPROX_PERCENTILE", "VAR_POP", "VAR_SAMP", "VARIANCE",
    "XMLAGG",
];

/// Why the database does not change the rows of a query as a view, if it can be told from the
/// query (see `target_subquery`), or, as an error, why it is not known.
fn not_updatable(select: &Rc<Tree>) -> std::result::Result<Option<String>, String> {
    for c in select.children().into_iter().filter(|c| c.is_node()) {
        let why = match c.name().unwrap_or_default() {
            "selectList" | "from" | "where" | "fetchFirst" => continue,
            "unknown" if c.all_text().trim().is_empty() => continue,
            "setQuantifier" if c.has_child("distinct") => "has DISTINCT",
            "setQuantifier" => continue,
            "setOperator" => "has a set operator",
            "groupBy" => "has a GROUP BY clause",
            // Its rows are groups, as with GROUP BY (SELECT, HAVING clause).
            "having" => "has a HAVING clause",
            "orderBy" => "has an ORDER BY clause",
            "hierarchy" => "has a CONNECT BY or START WITH clause",
            name => return Err(format!("has {name}, of which the notes on updatable views tell nothing")),
        };
        return Ok(Some(why.into()));
    }
    let Some(list) = select.child_named("selectList") else { return Err("has no list of columns".into()) };
    if has_below(&list, "selectStatement") || has_below(&list, "subquery") {
        return Ok(Some("has a subquery in its list of columns".into()));
    }
    // Words, and what is between them.
    let text = list.all_text().to_ascii_uppercase();
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#');
    let (mut tokens, mut word) = (Vec::new(), String::new());
    for c in text.chars().chain([' ']) {
        if is_word(c) {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            tokens.push(std::mem::take(&mut word));
        }
        if !c.is_whitespace() {
            tokens.push(c.to_string());
        }
    }
    if tokens.iter().any(|t| t == "OVER") {
        return Ok(Some("has an analytic function".into()));
    }
    for (i, name) in tokens.iter().enumerate() {
        let is_call = tokens.get(i + 1).is_some_and(|t| t == "(") && (i == 0 || tokens[i - 1] != ".");
        let is_aggregate = |a: &&str| if a.ends_with('_') && a.len() > 4 { name.starts_with(*a) } else { name == a };
        if is_call && AGGREGATES.iter().any(|a| is_aggregate(a)) {
            return Ok(Some(format!("has the aggregate function {name}")));
        }
    }
    // A query in FROM is a view of a view.
    let references = select.child_named("from").and_then(|f| f.child_named("tableReferenceList")).map(|l| l.children_named("tableReference")).unwrap_or_default();
    if let [one] = references.as_slice() {
        if one.has_child("rowPatternClause") {
            return Err("has MATCH_RECOGNIZE, of which the notes on updatable views tell nothing".into());
        }
        if !one.has_child("tableName") {
            // Not a query in TABLE (...) or in the arguments of a function, whose rows are those of a collection.
            let view = ["derivedTable", "lateralTable", "parenthesizedTableReference"].iter().find_map(|n| one.child_named(n));
            return match view.and_then(|v| below(&v, "subquery")) {
                Some(query) => match query.child_named("selectStatement") {
                    Some(inner) => not_updatable(&inner),
                    None => Err("has a query with WITH, of which the notes on updatable views tell nothing".into()),
                },
                None => Err("has a table which is not understood".into()),
            };
        }
    }
    Ok(None)
}

/// Whether `text` has characters whose bytes in the source are not known without the codes which
/// the reader recorded ([`Lowerer::codes_of_text`]), and why: a character which more than one code
/// of `encoding`, the encoding of the source, is (X'8790' of NEC row 13 and X'81E0' of JIS X 0208
/// are both U+2252 in Shift_JIS, X'ED40' and X'FA5C' both U+7E8A), or bytes which are no character
/// of it. Pro*COBOL sends the bytes of the source, which a database with the character set of
/// NLS_LANG keeps as they are (Database Globalization Support Guide 19, GUID-372A5104).
fn bytes_not_known(text: &str, what: &str, encoding: &str) -> Option<String> {
    if text.is_ascii() {
        return None;
    }
    let Err(c) = cobaltite_core::util::encode_with(text, Some(encoding)) else { return None };
    Some(char_not_known(c, what, encoding))
}

/// Why the bytes which the source has for the character `c` of `what` are not known: see
/// [`bytes_not_known`].
fn char_not_known(c: char, what: &str, encoding: &str) -> String {
    if c == '\u{FFFD}' {
        return format!("{what} has bytes which are no character of {encoding}, the encoding in which the source is read");
    }
    let codes = codes_of(c, encoding);
    let named = |codes: &[Vec<u8>]| {
        let hex = |b: &Vec<u8>| format!("X'{}'", b.iter().map(|b| format!("{b:02X}")).collect::<String>());
        let mut all = codes.iter().map(hex).collect::<Vec<_>>();
        let last = all.pop().unwrap_or_default();
        if all.is_empty() { last } else { format!("{} and {last}", all.join(", ")) }
    };
    match codes.len() {
        0 | 1 => format!("{encoding} has no single code for the character {c} (U+{:04X}) of {what}", u32::from(c)),
        _ => format!("the character {c} (U+{:04X}) of {what} is {} of {encoding}, and which of them the source has is not known", u32::from(c), named(&codes)),
    }
}

/// The codes of one, two or three bytes (JIS X 0212 of EUC-JP) which `encoding` reads as `c`, in
/// the order of their bytes.
fn codes_of(c: char, encoding: &str) -> Vec<Vec<u8>> {
    let mut buffer = [0; 4];
    let wanted: &str = c.encode_utf8(&mut buffer);
    let is = |bytes: &[u8]| cobaltite_core::util::decode_strict_with(bytes, Some(encoding)).is_ok_and(|t| t == wanted);
    let mut codes: Vec<Vec<u8>> = (0..=255u8).map(|a| vec![a]).filter(|b| is(b)).collect();
    for a in 0x80..=255u8 {
        codes.extend((0..=255u8).map(|b| vec![a, b]).filter(|b| is(b)));
    }
    for b in 0xA1..=0xFEu8 {
        codes.extend((0xA1..=0xFEu8).map(|d| vec![0x8F, b, d]).filter(|code| is(code)));
    }
    codes.sort();
    codes
}

impl Lowerer<'_> {
    /// The codes which the source has for the characters of `text`, the text of `nodes` or a part
    /// of it, which `encoding`, that of the source, has more than one code for (`Sql::codes`):
    /// X'8790' (NEC row 13) of Shift_JIS for ≒, whose code in JA16SJIS is X'81E0' (JIS X 0208),
    /// as the reader recorded them (`sem::Model::source_bytes`). Pro*COBOL sends the bytes of the
    /// source, which a database with the character set of NLS_LANG keeps as they are (Database
    /// Globalization Support Guide 19, GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4-33).
    /// `all` has the code of each character found so far, also the one which encoding it back
    /// gives; `codes` gets only the others, as the text goes with that one anyway.
    ///
    /// `Some` with why the bytes are not known (`Sql::bytes_not_known`): a character not recorded
    /// (text not read from a file in `encoding`, as an editor gives it) and one which the source
    /// has with two codes in the statement, which the database keeps apart only if it has the
    /// character set of NLS_LANG: elsewhere each is converted to the same character, so such a
    /// character goes without a code, as in a text of dynamic SQL. Bytes which are no character
    /// are refused before ([`Lowerer::sql`]).
    fn codes_of_text(&self, nodes: &[Rc<Tree>], text: &str, what: &str, encoding: &str, all: &mut Codes, codes: &mut Codes) -> Option<String> {
        let unknown = |c: &char| cobaltite_core::util::encode_with(c.encode_utf8(&mut [0; 4]), Some(encoding)).is_err();
        if text.is_ascii() || !text.chars().any(|c| unknown(&c)) {
            return None;
        }
        let recorded: Vec<_> = nodes.iter().flat_map(|n| self.recorded_codes(n, encoding)).collect();
        let (mut seen, mut why) = (Vec::new(), None);
        for c in text.chars().filter(unknown) {
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            let mut its: Vec<&[u8]> = recorded.iter().filter(|(r, _)| r.is_none_or(|r| r == c)).map(|(_, b)| &**b).collect();
            its.sort();
            its.dedup();
            // Not recorded, or recorded without its own bytes.
            if its.is_empty() || its.iter().any(|b| b.is_empty()) {
                return Some(char_not_known(c, what, encoding));
            }
            for code in its {
                if let Err(had) = all.add(c, code) {
                    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02X}")).collect::<String>();
                    why.get_or_insert_with(|| format!("{what} has the character {c} (U+{:04X}) both as X'{}' and as X'{}' of {encoding}", u32::from(c), hex(&had), hex(code)));
                    codes.0.retain(|(k, _)| *k != c);
                    break;
                }
                if cobaltite_core::util::encoder_bytes(c, Some(encoding)).as_deref() != Some(code) {
                    let _ = codes.add(c, code);
                }
            }
        }
        why
    }

    /// The query of the cursor `cursor` (an index into `cursors`) as nodes of its DECLARE, which
    /// [`Lowerer::declared_cursors`] or [`Lowerer::foreign_cursors`] resolved for this program.
    fn query_node(&self, cursor: usize) -> Option<Vec<Rc<Tree>>> {
        let d = self.declarations.get(cursor)?;
        let query = d.child_named("queryExpression")?;
        Some(std::iter::once(query).chain(d.child_named("moreQueries")).collect())
    }

    /// INIT of the SQL directive of OpenESQL: "Generates a CONNECT statement in shared mode", to the data source of DB with
    /// the login of PASS (ibk1742952485065, njx1742952484881, kwt1742952485167 of Visual COBOL 12.0), at the start of the
    /// program, which has to "check SQLCODE immediately on startup" (hqm1742952528237). "INIT is ignored when used within an
    /// OO program"; a program in another one is no start of its own.
    pub fn connects_at_start(&mut self, division: &Rc<Tree>) {
        let is_program = self.outer.is_none() && crate::objects::unit_node(&self.program.node).is_none();
        if self.oracle.is_some() || !is_program || !self.open_esql.is_some_and(|o| o.init) {
            return;
        }
        let no = |why: &str| format!("not supported: INIT of the SQL directive, {why}");
        let login = self.program.settings.sql_login.clone();
        let mut entries = Vec::new();
        crate::environment::all_below(division, "entryStatement", &mut entries);
        let wrong = match (&login.source, &login.login) {
            (None, _) => Some(no("which connects at the start, without DB: \"At run time, DB is required when you set SQL(INIT)\" (njx1742952484881 of Visual COBOL 12.0)")),
            (_, Some(p)) if p.to_ascii_uppercase().starts_with("MFV_") => {
                Some(no("with PASS=MFV_..., the name of a secret of the Vault Facility of Enterprise Server (kwt1742952485167 of Visual COBOL 12.0), which there is not here"))
            }
            _ if !entries.is_empty() => {
                let place = no("in a program with ENTRY, as no page of OpenESQL says whether it connects at each start of the program (ibk1742952485065 of Visual COBOL 12.0)");
                Some(refused_at(registry().decide("USQ111", &self.program.settings.rules.unspecified), place))
            }
            _ => None,
        };
        if let Some(text) = wrong {
            return self.fail(Error { position: position(division), text });
        }
        // A value with a character which is special in a connection string is in braces ("SQLDriverConnect", ODBC 3 reference).
        let attribute = |v: &str| if v.contains(|c: char| "[]{}(),;?*=!@".contains(c)) { format!("{{{}}}", v.replace('}', "}}")) } else { v.to_string() };
        let mut connection = format!("DSN={}", attribute(login.source.as_deref().unwrap_or_default()));
        match login.login.as_deref().map(|l| l.split_once('.').map_or((None, l), |(user, password)| (Some(user), password))) {
            Some((Some(user), password)) => connection.push_str(&format!(";UID={};PWD={}", attribute(user), attribute(password))),
            Some((None, password)) => connection.push_str(&format!(";PWD={}", attribute(password))),
            None => {}
        }
        let statement = Sql {
            text: format!("CONNECT USING '{}'", connection.replace('\'', "''")),
            substituted: None,
            action: SqlAction::Execute,
            uses: Vec::new(),
            into: Vec::new(),
            rows: None,
            describes: None,
            through: None,
            // None of the steps of the program.
            step: self.program.flow.steps.len(),
            at: None,
            oracle: None,
            open_esql: self.open_esql,
            error_map: self.error_map.clone(),
            init: true,
            describes_ansi: None,
            using_ansi: None,
            into_ansi: None,
            describes_oracle: None,
            using_oracle: None,
            into_oracle: None,
            context: None,
            source: None,
            refused_by_database: None,
            for_the_database: None,
            encoding: self.source_encoding(),
            bytes_not_known: None,
            codes: Codes::default(),
            unspecified: sql_levels(&self.program.settings.rules.unspecified),
        };
        self.add(Operation::Sql(Box::new(statement)), division);
    }

    pub fn sql(&mut self, exec: &Rc<Tree>, context: Context) -> Result<()> {
        let s = match statement(exec) {
            Ok(s) => s,
            Err(e) => match unread_for(exec).filter(|_| self.oracle.is_some()) {
                Some(why) => return error(exec, format!("not allowed: {}, as {why}", text_of(exec))),
                None => {
                    // `INTO :T(2)` is not understood in every place: the reason is the subscript.
                    if self.oracle.is_none() {
                        self.no_subscript(exec)?;
                    }
                    return Err(e);
                }
            },
        };
        if self.oracle.is_some() && self.program.settings.open_esql.is_none() {
            self.forms_of_pro_cobol(&s)?;
        }
        if self.oracle.is_none() {
            self.no_subscript(&s)?;
        }
        // USING before INTO is the order of Pro*COBOL in EXECUTE (10-17), and only Pro*COBOL has INTO in
        // OPEN (10-18).
        let before = |a: &str, b: &str| {
            let at = |n: &str| s.children().iter().position(|c| c.is_node_named(n));
            matches!((at(a), at(b)), (Some(x), Some(y)) if x < y)
        };
        let order = |what: &str, page: &str| {
            error(&s, format!("not supported: {}, as {what} (Pro*COBOL Programmer's Guide 10.2, {page})", text_of(&s)))
        };
        if s.is_node_named("executeStatement") && self.oracle.is_none() && before("executeUsing", "executeInto") {
            return order("only Pro*COBOL has USING before INTO in EXECUTE", "10-17");
        }
        if s.is_node_named("executeStatement") && self.oracle.is_some() && before("executeInto", "executeUsing") {
            return order("Pro*COBOL has USING before INTO in EXECUTE", "10-17");
        }
        if s.is_node_named("openStatement") && self.oracle.is_none() && s.has_child("openInto") {
            return order("only Pro*COBOL has INTO in OPEN", "10-18");
        }
        // CONNECT has AT before it or after the user and the password (3-4; 19c, E.9 CONNECT, GUID-8E024106), not both:
        // the run time would connect at the first and pass over the other.
        if s.is_node_named("connectStatement") && s.has_child("atDatabase") && at_of(&s).is_some() {
            let why = "as CONNECT has AT either before it or after the user and the password, not both (Pro*COBOL Programmer's Guide 19c, E.9 CONNECT, GUID-8E024106; 10.2, 3-4, E-12)";
            return error(&s, format!("not supported: {}, {why}", text_of(&s)));
        }
        if let Some(what) = rollback_with_release(&s).filter(|_| self.oracle.is_some()) {
            return error(&s, format!("not allowed: ROLLBACK {what} with RELEASE (Pro*COBOL Programmer's Guide 10.2, {}): {}", if what == "FORCE" { "E-56, E-57" } else { "3-14, E-56" }, text_of(&s)));
        }
        if let Some(what) = of_open_esql(&s).filter(|_| self.open_esql.is_none()) {
            return error(&s, format!("not supported: {}, as {what} is of OpenESQL, the precompiler of Micro Focus, which needs sql = \"openesql\" (--sql openesql) or its SQL directive", text_of(&s)));
        }
        if self.program.settings.open_esql.is_some() && self.oracle.is_some() {
            return error(&s, format!("not supported: {}, as the SQL directive of Micro Focus is for OpenESQL, and sql = \"oracle\" for Pro*COBOL", text_of(&s)));
        }
        // FOR of EXECUTE IMMEDIATE, which the pages of OpenESQL do not tell (Visual COBOL 11.0, EXECUTE IMMEDIATE).
        if self.open_esql.is_some() && s.is_node_named("executeImmediateStatement") && s.has_child("arrayRows") {
            let place = format!("not supported: {}, as the pages do not tell what FOR does there (Visual COBOL 11.0, EXECUTE IMMEDIATE)", text_of(&s));
            return error(&s, refused_at(registry().decide("USQ044", &self.program.settings.rules.unspecified), place));
        }
        if let Some(why) = self.open_esql.and_then(|o| refused_in_open_esql(&s, o)) {
            return error(&s, format!("not supported: {}, {why}", text_of(&s)));
        }
        let words = upper(&s);
        let words = words.split_whitespace().collect::<Vec<_>>();
        let action = words.get(if words.get(1) == Some(&"NOT") { 3 } else { 2 });
        let is_of_oracle = words.get(1) == Some(&"NOTFOUND") || matches!(action, Some(&"STOP" | &"DO"));
        if s.is_node_named("wheneverStatement") && is_of_oracle && self.oracle.is_none() {
            return error(&s, format!("not supported: {}, as NOTFOUND, STOP and DO are of Pro*COBOL", text_of(&s)));
        }
        // The example of TESTSQLSTATE has the code for SQLERROR and SQLWARNING, but none for NOT FOUND (GUID-299C4668).
        let is_not_found = words.get(1) == Some(&"NOT");
        if s.is_node_named("wheneverStatement") && is_not_found && action != Some(&"CONTINUE") && self.open_esql.is_some_and(|o| o.test_sqlstate) {
            let why = "as the page of TESTSQLSTATE (GUID-299C4668) shows the code for SQLERROR and SQLWARNING, but not for NOT FOUND";
            return error(&s, format!("not supported: {} with TESTSQLSTATE, {why}", text_of(&s)));
        }
        let is_of_pro_cobol = ["allocateHostStatement", "freeHostStatement", "contextStatement", "enableThreadsStatement", "requestStatement", "lobStatement"]
            .iter()
            .any(|n| s.is_node_named(n))
            || s.has_child("cursorVariable");
        if is_of_pro_cobol && self.oracle.is_none() {
            return error(&s, format!("not supported: {}, as it is of Pro*COBOL", text_of(&s)));
        }
        if let Some(u) = s.child_named("contextUse") {
            // It is a directive, which only names the runtime context (12-6, E-15).
            if let Some(spec) = u.child_named("hostParameterSpecification") {
                self.handle(&s, &spec, Handles::Context)?;
            }
            return Ok(());
        }
        // These only tell something to the precompiler; semantics uses the same list for check
        // (cobaltite_semantics::pro_cobol::whenever_acts_after).
        if cobaltite_semantics::pro_cobol::is_declaration(&s) {
            return Ok(());
        }
        if s.is_node_named("enableThreadsStatement") && !self.oracle.is_some_and(|o| o.threads) {
            return error(&s, format!("{} needs the precompiler option THREADS=YES (Pro*COBOL Programmer's Guide 10.2, 12-6, E-27)", text_of(&s)));
        }
        // Which runtime context it is executed in. ENABLE THREADS and those of the contexts are
        // not in one; with THREADS=YES all others must be in one of the program (12-5, 14-29).
        let is_outside = s.is_node_named("enableThreadsStatement") || s.is_node_named("contextStatement");
        let runtime_context = match self.contexts.get(&Rc::as_ptr(exec)) {
            _ if is_outside => None,
            Some(Some(Some(spec))) => Some(self.handle(&s, spec, Handles::Context)?.0),
            _ if self.oracle.is_some_and(|o| o.threads) => {
                let why = "which THREADS=YES needs for each executable statement (Pro*COBOL Programmer's Guide 10.2, 12-5, 14-29)";
                return error(&s, format!("{} is not after a CONTEXT USE of a runtime context, {why}", text_of(&s)));
            }
            _ => None,
        };
        if let Some(clause) = below(&s, "returningClause") {
            self.returning(&s, &clause)?;
        }
        if s.has_child("callInto") && self.oracle.is_none() {
            // Format 2 of CALL in Visual COBOL 12.0 (iaq1742951816041) is "the Pro*COBOL syntax for calling database functions" of
            // PROCOB (iwp1742952484631), which "Applies to .NET applications only".
            let why = if self.open_esql.is_some() { ", and OpenESQL takes it only with the directive PROCOB, for .NET applications with DBMAN=ADO (iwp1742952484631 and iaq1742951816041 of Visual COBOL 12.0); :result = CALL gives the return value of a stored procedure" } else { "" };
            return error(&s, format!("not supported: {}, as INTO of CALL is of Pro*COBOL{why}", text_of(&s)));
        }
        if s.is_node_named("commitStatement") && (s.has_child("commitComment") || s.has_child("commitForce")) {
            if self.oracle.is_none() {
                return error(&s, format!("not supported: {}, as COMMENT and FORCE of COMMIT are of Pro*COBOL", text_of(&s)));
            }
            // The text of the comment is a quoted literal of no more than 50 characters (G 3-17, E-11).
            if let Some(literal) = s.child_named("commitComment").and_then(|c| part(&c, "stringLiteral").ok()) {
                match unquoted(&text_of(&literal)) {
                    Some(Some(text)) if text.chars().count() > 50 => {
                        return error(&s, format!("{} has a comment of {} characters, of which there can be 50 at most", text_of(&s), text.chars().count()));
                    }
                    Some(None) => return unsupported(&literal),
                    _ => {}
                }
            }
        }
        // t_alias of insert_into_clause::= (INSERT, SQL Language Reference 26, chapter 18). Without a
        // host variable the text goes to the database as it is, which tells.
        if self.oracle.is_none() && s.is_node_named("insertStatement") && s.has_child("correlationName") && below(&s, "hostParameterSpecification").is_some() {
            return error(&s, format!("not supported: {}, as a name of its own for the table of INSERT is of Pro*COBOL", text_of(&s)));
        }
        // What INSERT of the SQL Language Reference 23ai has more (chapter 18), by the same rule.
        if self.oracle.is_none() && s.is_node_named("insertStatement") {
            let has_host = |n: &Rc<Tree>| below(n, "hostParameterSpecification").is_some();
            let source = s.child_named("insertSource");
            let of_oracle = source.as_ref().and_then(|x| {
                ["insertSet", "insertMoreRows"].iter().find_map(|n| x.child_named(n)).filter(has_host).or_else(|| x.child_named("insertOrder").filter(|_| has_host(x)))
            });
            if let Some(clause) = of_oracle {
                return error(&clause, format!("not supported: {}, as SET, BY NAME, BY POSITION and more than one row in VALUES of INSERT are not supported yet without Pro*COBOL", text_of(&s)));
            }
        }
        let target_subquery = match s.name().unwrap_or_default() {
            "insertStatement" => s.child_named("subquery"),
            "updateStatement" | "deleteStatement" => s.child_named("targetTable").and_then(|t| t.child_named("subquery")),
            _ => None,
        };
        let (refused_by_database, for_the_database) = match target_subquery {
            Some(subquery) => self.target_subquery(&s, &subquery)?,
            None => (None, None),
        };
        let describing = match s.name() {
            // For Pro*COBOL, INTO of DESCRIBE is the SQLDA of Oracle dynamic SQL Method 4.
            // OpenESQL has SELECT LIST FOR and BIND VARIABLES FOR before the name of the statement,
            // which the grammar takes with the INTO as for Pro*COBOL (DESCRIBE, HRDBRHESQL0C of
            // Visual COBOL 11.0).
            Some("describeStatement") if self.open_esql.is_some() && s.has_child("describeOracle") => Some("describeOracle"),
            Some("describeStatement") if self.oracle.is_none() => Some("describeInto"),
            Some("prepareStatement") => Some("prepareInto"),
            _ => None,
        };
        let described = describing.and_then(|n| s.child_named(n));
        // DESCRIBE BIND VARIABLES FOR of OpenESQL: "information about input parameters is returned
        // in the SQLDA rather than information about results columns" (HRDBRHESQL0C).
        let describes_bind = described.as_ref().is_some_and(|d| d.is_node_named("describeOracle") && upper(d).starts_with("BIND "));
        let through = self.through_descriptor(&s)?;
        // Pro*COBOL keeps the descriptors of ANSI dynamic SQL itself, which only DYNAMIC=ANSI
        // has; those of Oracle dynamic SQL Method 4 are another thing (Pro*COBOL Programmer's
        // Guide 10.2, 10-9, 11-4 to 11-9).
        let is_ansi = matches!(
            s.name(),
            Some("allocateDescriptorStatement" | "deallocateDescriptorStatement" | "getDescriptorStatement" | "setDescriptorStatement")
        );
        let clause = |n: &str| s.child_named(n).filter(|c| has_below(c, "descriptorName"));
        let (mut describes_ansi, mut using_ansi, mut into_ansi) = (None, None, None);
        let (mut describes_oracle, mut using_oracle, mut into_oracle): (Option<(OracleSqlda<Place>, bool)>, Option<OracleSqlda<Place>>, Option<OracleSqlda<Place>>) = (None, None, None);
        if self.oracle.is_some() {
            match s.name().unwrap_or_default() {
                "describeStatement" => {
                    let is_input = parts(&s).iter().any(|p| matches!(p, Part::Word(w) if w == "INPUT"));
                    describes_ansi = clause("describeUsing").map(|c| self.ansi_descriptor(&c)).transpose()?.map(|d| (d, is_input));
                    if let Some(c) = s.child_named("describeOracle").or_else(|| s.child_named("describeInto")).filter(|_| !is_input) {
                        let is_bind = c.is_node_named("describeOracle") && upper(&c).starts_with("BIND ");
                        describes_oracle = Some((self.oracle_sqlda(&c)?, is_bind));
                    }
                }
                "executeStatement" | "openStatement" => {
                    let (using, into) = if s.is_node_named("executeStatement") { ("executeUsing", "executeInto") } else { ("inputUsing", "openInto") };
                    let using_clause = clause(using);
                    if using_clause.as_ref().is_some_and(|c| is_oracle_sqlda_name(c)) {
                        using_oracle = using_clause.as_ref().map(|c| self.oracle_sqlda(c)).transpose()?;
                    } else {
                        using_ansi = using_clause.map(|c| self.ansi_descriptor(&c)).transpose()?;
                    }
                    into_ansi = clause(into).map(|c| self.ansi_descriptor(&c)).transpose()?;
                    if let Some(c) = s.child_named(into).filter(|c| !has_below(c, "descriptorName")) {
                        let text = format!("not supported: {}, as INTO of Pro*COBOL has a descriptor, not host variables (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18)", text_of(&c));
                        return error(&c, text);
                    }
                }
                "fetchStatement" => {
                    // The syntax has INTO (10-19), and the example on 10-7 writes USING.
                    let c = clause("fetchUsingDescriptor");
                    if c.as_ref().is_some_and(|c| is_oracle_sqlda_name(c)) {
                        into_oracle = c.as_ref().map(|c| self.oracle_sqlda(c)).transpose()?;
                    } else {
                        into_ansi = c.map(|c| self.ansi_descriptor(&c)).transpose()?;
                    }
                }
                _ => {}
            }
        }
        let has_ansi = is_ansi || describes_ansi.is_some() || using_ansi.is_some() || into_ansi.is_some();
        if has_ansi {
            match self.oracle {
                None => return unsupported(&s),
                Some(o) if !o.dynamic_ansi => {
                    let text = format!("not supported: {}, as the descriptors of ANSI dynamic SQL need the precompiler option DYNAMIC=ANSI (Pro*COBOL Programmer's Guide 10.2, 10-9)", text_of(&s));
                    return error(&s, text);
                }
                Some(_) => {}
            }
        }
        let has_oracle = describes_oracle.is_some() || using_oracle.is_some() || into_oracle.is_some();
        // FOR n with a descriptor is for tables (G 10-7, 11-29).
        let array = match (has_ansi || has_oracle, s.child_named("arrayRows")) {
            (true, Some(c)) => Some(self.number_in(&c)?),
            _ => None,
        };
        if !has_ansi && !has_oracle && described.is_none() && through.is_none() && has_below(&s, "descriptorName") {
            return error(&s, format!("not supported: {} with a descriptor", text_of(&s)));
        }
        let describes = described.map(|d| self.descriptor(&d).map(Box::new)).transpose()?;
        let (mut uses, mut into) = (Vec::new(), Vec::new());
        if s.is_node_named("plsqlBlockStatement") {
            self.block_hosts(&s, &mut uses)?;
        } else {
            self.hosts(&s, false, &mut uses, &mut into)?;
        }
        let rows = match &array {
            Some(n) => Some(SqlRows { most: None, wanted: Some(n.clone()) }),
            // Host tables are passed to a block of PL/SQL whole, or as many elements as ARRAYLEN
            // says, and it is executed once (Pro*COBOL Programmer's Guide 10.2, 6-11, 6-12).
            None if s.is_node_named("plsqlBlockStatement") => {
                let most = uses.iter().filter_map(|h| h.occurs).min();
                most.map(|most| SqlRows { most: Some(most), wanted: None })
            }
            None => self.sql_rows(&s, &uses, &into)?,
        };
        let action = match s.name().unwrap_or_default() {
            "describeStatement" => {
                let is_input = parts(&s).iter().any(|p| matches!(p, Part::Word(w) if w == "INPUT"));
                if describes_ansi.is_none() && describes_oracle.is_none() && (is_input || describes.is_none()) {
                    return unsupported(&s);
                }
                // DESCRIBE CURSOR of OpenESQL has the name of a cursor, not of a statement (elf1742952514882).
                if s.has_child("cursorName") {
                    SqlAction::DescribeCursor { cursor: self.cursor(&s)? }
                } else if let Some(name) = below(&s, "statementName") {
                    SqlAction::Describe { name: upper(&name).replace(' ', ""), bind: describes_bind }
                } else {
                    return unsupported(&s);
                }
            }
            "allocateDescriptorStatement" => SqlAction::AllocateDescriptor { name: self.ansi_descriptor(&s)?, most: self.ansi_most(&s)?, array },
            "deallocateDescriptorStatement" => SqlAction::DeallocateDescriptor { name: self.ansi_descriptor(&s)? },
            "getDescriptorStatement" => SqlAction::GetDescriptor { name: self.ansi_descriptor(&s)?, get: self.ansi_get(&s, array)? },
            "setDescriptorStatement" => SqlAction::SetDescriptor { name: self.ansi_descriptor(&s)?, set: self.ansi_set(&s, array)? },
            "associateLocatorsStatement" | "allocateCursorStatement" | "includeStatement" => return unsupported(&s),
            // A block of PL/SQL can set its host variables as well, as a procedure can.
            "callStatement" | "plsqlBlockStatement" | "execspStatement" => SqlAction::Call,
            "prepareStatement" => SqlAction::Prepare { name: upper(&*part(&s, "identifier")?), from: self.dynamic(&s, "FROM")? },
            "executeStatement" => SqlAction::ExecutePrepared { name: upper(&*part(&s, "identifier")?) },
            "executeImmediateStatement" => SqlAction::ExecuteImmediate { from: self.dynamic(&s, "IMMEDIATE")? },
            "openStatement" => {
                let cursor = self.cursor(&s)?;
                let c = &self.cursors[cursor];
                // USING gives the values of the host variables of the query, one for one, as in
                // DECLARE CURSOR in the SQL Reference of Db2 for z/OS. Without it, the names in a
                // cursor which another program declares are not told to mean anything here.
                let is_using = !uses.is_empty() || through.is_some();
                if let Query::Text { uses: declared, .. } = &c.query {
                    if c.is_foreign && !declared.is_empty() && !is_using {
                        let why = "as the cursor is declared in another program, and has host variables, but OPEN has no USING";
                        return error(&s, format!("not supported: {}, {why}", text_of(&s)));
                    }
                    if !c.is_foreign && !uses.is_empty() && through.is_none() && uses.len() != declared.len() {
                        let (m, n) = (uses.len(), declared.len());
                        return error(&s, format!("not supported: {}, as USING has {m} host variables, but the query of {} has {n}", text_of(&s), c.name));
                    }
                }
                if c.is_foreign && matches!(c.at, Some(SqlText::Host(_))) {
                    let why = "as the cursor is declared in another program, at the database which a host variable of that program names";
                    return error(&s, format!("not supported: {}, {why}", text_of(&s)));
                }
                SqlAction::Open { cursor }
            }
            "closeStatement" if s.has_child("cursorVariable") => SqlAction::CloseVariable { host: self.cursor_variable(&s)? },
            "closeStatement" => SqlAction::Close { cursor: self.cursor(&s)? },
            "getNextResultSetStatement" => SqlAction::NextResultSet { cursor: self.cursor(&s)? },
            // A cursor variable has only FETCH ... INTO, of the next rows (6-24).
            "fetchStatement" if s.has_child("cursorVariable") => {
                let host = self.cursor_variable(&s)?;
                if ["fetchOrientation", "rowsetClause", "fetchFor", "fetchUsingDescriptor"].iter().any(|c| s.has_child(c)) || into.is_empty() {
                    let why = "as a cursor variable has only FETCH ... INTO (Pro*COBOL Programmer's Guide 10.2, 6-24)";
                    return error(&s, format!("not supported: {}, {why}", text_of(&s)));
                }
                SqlAction::FetchVariable { host }
            }
            "allocateHostStatement" | "freeHostStatement" | "contextStatement" => {
                let is_context = s.is_node_named("contextStatement");
                // Not that of FOR.
                let holder = s.child_named("contextAllocate").or_else(|| s.child_named("contextFree")).unwrap_or_else(|| s.clone());
                let Some(spec) = holder.child_named("hostParameterSpecification") else { return unsupported(&s) };
                let (host, kind) = self.handle(&s, &spec, if is_context { Handles::Context } else { Handles::Allocated })?;
                // FOR is for tables of locators of LOBs (13-6), and a table without it is taken
                // whole, as for other statements (7-12).
                if (s.has_child("arrayRows") || host.occurs.is_some()) && !kind.is_lob() {
                    let why = "as only the locators of LOBs can be in tables there (Pro*COBOL Programmer's Guide 10.2, 13-6, E-7, E-37)";
                    return error(&s, format!("not supported: {}, {why}", text_of(&s)));
                }
                if s.is_node_named("allocateHostStatement") || s.has_child("contextAllocate") {
                    SqlAction::Allocate { host, kind }
                } else {
                    SqlAction::Free { host, kind }
                }
            }
            "enableThreadsStatement" => SqlAction::EnableThreads,
            "lobStatement" => SqlAction::Lob(self.lob(&s)?),
            // BEFORE and AFTER of Db2, which get no row, have a message of their own.
            "fetchStatement"
                if self.oracle.is_some() && into.is_empty() && into_ansi.is_none() && into_oracle.is_none() && !s.child_named("fetchOrientation").is_some_and(|o| matches!(upper(&o).as_str(), "BEFORE" | "AFTER")) =>
            {
                let why = "as it has no INTO or USING, which tell where the row goes (Pro*COBOL Programmer's Guide 19c, 5-11, E-37); `--` before them makes them a comment (2.2.6)";
                return error(&s, format!("not supported: {}, {why}", text_of(&s)));
            }
            "fetchStatement" => self.fetch(&s, &into, rows.as_ref(), into_ansi.is_some() || into_oracle.is_some())?,
            _ => SqlAction::Execute,
        };
        // "Cursor variables are not supported in dynamic SQL" (6-27).
        if matches!(action, SqlAction::ExecutePrepared { .. } | SqlAction::Open { .. }) {
            if let Some(h) = uses.iter().find(|h| h.handle == Some(HandleKind::Cursor)) {
                let why = "as cursor variables are not supported in dynamic SQL (Pro*COBOL Programmer's Guide 10.2, 6-27)";
                return error(&s, format!("not supported: {} with {}, {why}", text_of(&s), h.name));
            }
        }
        // A runtime context is for CONTEXT ALLOCATE, USE and FREE (12-6, E-14, E-15) and CALL
        // "SQLROWIDGET" (4-27); Table 4-6 gives it no external datatype (4-12), so no other
        // statement can send it to the database.
        if !matches!(action, SqlAction::Allocate { .. } | SqlAction::Free { .. }) {
            if let Some(h) = uses.iter().chain(&into).find(|h| h.handle == Some(HandleKind::Context)) {
                let why = "as a runtime context has no external datatype (Pro*COBOL Programmer's Guide 10.2, Table 4-6 on 4-12), and the guide takes one only in CONTEXT ALLOCATE, USE and FREE and in CALL \"SQLROWIDGET\" (12-6, 4-27, E-14, E-15)";
                return error(&s, format!("not supported: {} with {}, {why}", text_of(&s), h.name));
            }
        }
        // With ARRAYLEN ... EXECUTE for a host table of EXECUTE ... USING, all its host variables
        // are such tables or scalars; else Pro*COBOL gives an error when it precompiles
        // (Pro*COBOL Programmer's Guide 10.2, 6-13).
        if matches!(action, SqlAction::ExecutePrepared { .. }) && uses.iter().any(|h| h.arraylen.as_ref().is_some_and(|a| a.execute)) {
            if let Some(h) = uses.iter().find(|h| h.occurs.is_some() && !h.arraylen.as_ref().is_some_and(|a| a.execute)) {
                let why = "as another host table of USING has ARRAYLEN ... EXECUTE, and then each one needs it (Pro*COBOL Programmer's Guide 10.2, 6-13)";
                return error(&s, format!("{} is a host table without ARRAYLEN ... EXECUTE, {why}", h.name));
            }
        }
        // These are used as well, but they are not in a row.
        let wanted = rows.as_ref().and_then(|r| r.wanted.as_ref());
        let start = match &action {
            SqlAction::Fetch { from: FetchFrom::Absolute(n) | FetchFrom::Relative(n), .. } => Some(n),
            _ => None,
        };
        uses.extend(start.into_iter().chain(wanted).filter_map(|n| if let SqlNumber::Host(h) = n { Some(h.clone()) } else { None }));
        if let SqlAction::Prepare { from: SqlText::Host(h), .. } | SqlAction::ExecuteImmediate { from: SqlText::Host(h) } = &action {
            uses.retain(|u| u.name != h.name);
        }
        let at = self.statement_at(&s, &action)?;
        let oracle = self.oracle.map(|o| {
            let inline = self.inline_options.get(&Rc::as_ptr(exec)).copied().unwrap_or_default();
            OracleOptions {
                oraca: inline.oraca.unwrap_or(o.oraca),
                select_error: inline.select_error.unwrap_or(o.select_error),
                prefetch: inline.prefetch.or(o.prefetch),
                memforprefetch: inline.memforprefetch.or(o.memforprefetch),
                release_cursor: inline.release_cursor.unwrap_or(o.release_cursor),
                ..o
            }
        });
        let source = oracle.filter(|o| o.oraca).map(|_| {
            let at = position(exec);
            let file = at.file.as_deref().unwrap_or_default();
            (file.rsplit(['/', '\\']).next().unwrap_or(file).to_string(), at.line)
        });
        let is_this = |k: &StepKind| matches!(k, StepKind::Statement(s) if s.child_named("execSQLStatement").is_some_and(|e| Rc::ptr_eq(&e, exec)));
        let Some(step) = self.program.flow.steps.iter().position(|s| is_this(&s.kind)) else {
            return error(exec, "the flow of the program does not have this statement");
        };
        let text = text_of(&s);
        let substituted = self.with_items(&s)?;
        // OPEN sends the query of its cursor, which DECLARE has.
        let query = match &action {
            SqlAction::Open { cursor } => match &self.cursors[*cursor].query {
                Query::Text { text, .. } => Some((text.clone(), format!("the query of {}", self.cursors[*cursor].name), self.query_node(*cursor))),
                Query::Prepared(_) => None,
            },
            _ => None,
        };
        // The lines of a text are joined, so a comment in it would take what comes after it too. The comments of the source are not
        // in it (`SqlComments` of cobaltite-cobol). A database does not get the text of these statements, whose names of COBOL can have `--`.
        let is_own = matches!(s.name(), Some("fetchStatement" | "describeStatement" | "prepareStatement" | "openStatement" | "executeStatement"));
        let texts = Some(&text).filter(|_| !is_own).into_iter().chain(query.as_ref().map(|(q, _, _)| q));
        if texts.into_iter().any(|t| has_line_comment(t)) {
            return error(&s, format!("not supported: {}, as its text has `--` outside of a literal and of the name of a host variable with its colon, and a database takes all after it for a comment", text_of(&s)));
        }
        // Pro*COBOL sends the bytes of the source (GUID-372A5104): bytes which are no character of
        // its encoding are refused, wherever it is executed, as in a text of dynamic SQL.
        if self.oracle.is_some() {
            let texts = std::iter::once((&text, "its text".to_string())).chain(query.as_ref().map(|(q, what, _)| (q, what.clone())));
            if let Some((_, what)) = texts.into_iter().find(|(t, _)| t.contains('\u{FFFD}')) {
                let encoding = self.source_encoding().unwrap_or_else(|| "UTF-8".into());
                return error(&s, format!("not supported: {}, as {what} has bytes which are no character of {encoding}, the encoding in which the source is read, which Pro*COBOL sends as they are (Database Globalization Support Guide 19, GUID-372A5104)", text_of(&s)));
            }
        }
        // The codes which the source has for its characters (`Sql::codes`), and why its bytes are
        // not known if they are not.
        let mut codes = Codes::default();
        let encoding = self.source_encoding();
        let mut all = Codes::default();
        let mut bytes_not_known = encoding.as_ref().and_then(|e| self.codes_of_text(std::slice::from_ref(&s), &text, "its text", e, &mut all, &mut codes));
        if let (Some(e), Some((q, what, nodes))) = (&encoding, query) {
            let why = match nodes {
                Some(nodes) => self.codes_of_text(&nodes, &q, &what, e, &mut all, &mut codes),
                // Where the DECLARE is not known, nor are the codes of its query.
                None if self::bytes_not_known(&q, &what, e).is_some() => {
                    return error(&s, format!("not supported: {}, as the DECLARE of the cursor is not found, so the codes of {what} in the source are not known", text_of(&s)));
                }
                None => None,
            };
            bytes_not_known = bytes_not_known.or(why);
        }
        self.add(
            Operation::Sql(Box::new(Sql {
                text,
                substituted,
                action,
                uses,
                into,
                rows,
                describes,
                through,
                step,
                at,
                oracle,
                open_esql: self.open_esql,
                error_map: self.error_map.clone(),
                init: false,
                describes_ansi,
                using_ansi,
                into_ansi,
                describes_oracle,
                using_oracle,
                into_oracle,
                context: runtime_context,
                source,
                refused_by_database,
                for_the_database,
                encoding: self.source_encoding(),
                bytes_not_known,
                codes,
                unspecified: sql_levels(&self.program.settings.rules.unspecified),
            })),
            exec,
        );
        for (outcome, action) in self.whenever.get(&Rc::as_ptr(exec)).cloned().unwrap_or_default() {
            let next = self.block();
            let condition = Condition::Sql(outcome);
            let label = match &action {
                WheneverAction::GoTo(label) | WheneverAction::Perform(label) => {
                    let definition = match self.outcome(label) {
                        Some(_) => self.definition(label)?,
                        // The WHENEVER is in another program unit: Pro*COBOL puts its action at the
                        // SQL statement, so the name is a paragraph of this program.
                        None => match self.program.procedures.iter().position(|p| p.name.eq_ignore_ascii_case(&upper(label))) {
                            Some(to) => Some(Definition::Procedure(to)),
                            None => {
                                let performs = matches!(action, WheneverAction::Perform(_));
                                return error(label, cobaltite_semantics::pro_cobol::missing_whenever_target(&upper(label), performs));
                            }
                        },
                    };
                    let Some(Definition::Procedure(to)) = definition else { return unsupported(label) };
                    Some(to)
                }
                WheneverAction::Call(_) | WheneverAction::Stop => None,
            };
            if let (WheneverAction::GoTo(_), Some(to)) = (&action, label) {
                if self.declarative_of(Some(to)) != self.declarative_of(context.procedure) {
                    return error(exec, "not supported: WHENEVER which goes into a section of the DECLARATIVES, or out of it");
                }
                self.end(End::Branch { condition, yes: self.starts[to], no: next }, exec, next);
                continue;
            }
            let yes = self.block();
            self.end(End::Branch { condition, yes, no: next }, exec, yes);
            let end = match (action, label) {
                (WheneverAction::Perform(_), Some(to)) => End::Perform { first: self.starts[to], last: to, then: next, again: self.performs_stay() },
                (WheneverAction::Call(call), _) => self.whenever_call(&call, next)?,
                _ => End::Stop { given: None },
            };
            self.end(end, exec, next);
        }
        Ok(())
    }

    /// The CALL of WHENEVER ... DO CALL, BY REFERENCE (G E-68, 8-13), which then goes on with
    /// the block after it.
    fn whenever_call(&mut self, call: &Rc<Tree>, then: BlockId) -> Result<End> {
        let name = part(call, "subprogramName")?;
        self.uses_unsettled("run.program-names");
        let program = match unquoted(&text_of(&name)) {
            Some(Some(text)) if !text.is_empty() => Operand::Text(self.bytes_of_name(&text, "DO CALL", &name)?),
            Some(_) => return unsupported(&name),
            None => {
                let why = "as the manual tells only that the name may have to be in quotes (G 8-13), and not what it is without them";
                return error(&name, format!("not supported: DO CALL {}, {why}", text_of(&name)));
            }
        };
        let mut arguments = Vec::new();
        for a in call.children_named("bareHostParameterName") {
            let (node, target) = self.host_item(&a)?;
            let place = self.place_in(Some(target), &node, Vec::new(), Length::Sent)?;
            arguments.push(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false, null: false, below_01: false  });
        }
        // [MF] The precompiler writes a CALL without a call convention, which gets that of DEFAULTCALLS (HRCDRHCDIR2M).
        let convention = Convention { returning_is_first: self.has_returning_first(None, call)?, end: None };
        Ok(End::Call { program, arguments, returning: None, convention, then, otherwise: None, letters: None })
    }

    /// The descriptor of ANSI dynamic SQL which a clause names (Pro*COBOL Programmer's Guide
    /// 10.2, 10-2): a literal, or a host variable which has the name.
    fn ansi_descriptor(&self, clause: &Rc<Tree>) -> Result<AnsiDescriptor<Place>> {
        let name = below(clause, "descriptorName").map_or_else(|| unsupported(clause), Ok)?;
        // The scope is written before the name, in the clause or in a node of it.
        let start = name.start_token();
        let global = clause.tokens().into_iter().take_while(|t| !start.as_ref().is_some_and(|s| Rc::ptr_eq(s, t))).any(|t| t.text().eq_ignore_ascii_case("GLOBAL"));
        let wrong = |n: &Rc<Tree>| error(n, format!("not supported: {} as the name of a descriptor", text_of(n)));
        let name = match name.child_named("hostParameterSpecification") {
            Some(h) => {
                let hosts = self.host(&h)?;
                let [host] = hosts.as_slice() else { return wrong(&h) };
                if host.indicator.is_some() || host.occurs.is_some() {
                    return wrong(&h);
                }
                match &host.value {
                    HostValue::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText) => {}
                    _ => return wrong(&h),
                }
                SqlText::Host(host.clone())
            }
            None => match name.child_named("stringLiteral") {
                Some(l) => unquoted(&text_of(&l)).flatten().map_or_else(|| unsupported(&l), |t| Ok(SqlText::Literal(t)))?,
                None => return unsupported(&name),
            },
        };
        // The length field of the DATA of TYPE 9, 15, 94 and 95 in the order of the machine (19c, F.1.2,
        // GUID-5EBBE48C); no program is lowered without a rule for it (run.byte-order).
        self.uses_unsettled("run.byte-order");
        Ok(AnsiDescriptor { global, name, is_little: self.rules.is_little_endian })
    }

    /// WITH MAX of ALLOCATE DESCRIPTOR: an integer constant from 0 to 64K, 100 without it
    /// (Pro*COBOL Programmer's Guide 10.2, 10-10).
    fn ansi_most(&self, s: &Rc<Tree>) -> Result<i64> {
        let Some(max) = s.child_named("withMax") else { return Ok(100) };
        if max.has_child("hostParameterSpecification") {
            let text = format!("not supported: {}, as the manual says that it must be an integer constant (Pro*COBOL Programmer's Guide 10.2, 10-10)", text_of(&max));
            return error(&max, text);
        }
        match text_of(&max).split("MAX").nth(1).unwrap_or_default().trim().parse::<i64>() {
            Ok(n) if (0..=65536).contains(&n) => Ok(n),
            _ => error(&max, format!("not supported: {}, as the maximum number of items must be an integer from 0 to 64K (Pro*COBOL Programmer's Guide 10.2, 10-10)", text_of(&max))),
        }
    }

    /// A host variable for a number of a descriptor, with these many digits: the manual has
    /// PIC S9(9) COMP or PIC S9(4) COMP for all numeric values, and PIC S9(4) COMP for
    /// indicator and returned length values (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-4). COMP-5 is
    /// one too: Table 4-6 (4-12) has PIC S9(n) COMP-5 beside COMP and COMP-4 for INTEGER, a "byte-swapped
    /// integer", "on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL
    /// items" (the note before Table 14-2), and with COMP-5=yes the precompiler itself makes COMP items COMP-5 (Getting
    /// Started for Windows 10.2, 2-2), as MAKESYN "COMP-5" = "COMP" does (19c, F.1.2, GUID-5EBBE48C).
    /// "Only signed numbers (PIC S...) are allowed" (4-13, note 4). The number is read and written in the
    /// order of the bytes of the item.
    fn ansi_number_host(&self, spec: &Rc<Tree>, what: &str, digits: &[u32], is_table: bool) -> Result<Host> {
        let hosts = self.host(spec)?;
        let fits = |h: &Host| match &h.value {
            HostValue::Item(p) if h.indicator.is_none() && h.occurs.is_some() == is_table => match &*p.kind {
                Kind::Number(n) => {
                    // COMP-X of Micro Focus is `Wrapped` too, always with the high-order byte first, and not in Table 4-6.
                    let is_binary = match n.repr {
                        Repr::Binary | Repr::WholeBinary | Repr::Native { .. } => true,
                        Repr::Wrapped { is_little } => is_little == self.rules.is_little_endian,
                        _ => false,
                    };
                    n.scale == 0 && n.signed && is_binary && digits.contains(&n.digits)
                }
                _ => false,
            },
            _ => false,
        };
        match hosts.as_slice() {
            [h] if fits(h) => Ok(h.clone()),
            _ => {
                let text = format!("not supported: {what} in {}, as it must be PIC S9({}) COMP or COMP-5 (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-4, Table 4-6 on 4-12)", text_of(spec), digits.iter().map(u32::to_string).collect::<Vec<_>>().join(" or "));
                error(spec, text)
            }
        }
    }

    /// Any other host variable of an item: one item, without an indicator.
    fn ansi_item_host(&self, spec: &Rc<Tree>, what: &str, is_table: bool) -> Result<Host> {
        let hosts = self.host(spec)?;
        match hosts.as_slice() {
            [h] if h.indicator.is_none() && h.occurs.is_some() == is_table => Ok(h.clone()),
            _ => error(spec, format!("not supported: {what} in {}, as it must be {}one item without an indicator", text_of(spec), if is_table { "a table of " } else { "" })),
        }
    }

    /// The number of a VALUE: an integer, or a host variable which has one.
    fn ansi_number(&self, value: &Rc<Tree>) -> Result<SqlNumber> {
        let item = part(value, "item")?;
        if let Some(spec) = item.child_named("hostParameterSpecification") {
            return Ok(SqlNumber::Host(self.ansi_number_host(&spec, "the number of a VALUE", &[4, 9], false)?));
        }
        text_of(&item).trim().parse::<i64>().map(SqlNumber::Constant).map_err(|_| Error { position: crate::syntax::position(&item), text: format!("{} is not an integer", text_of(&item)) })
    }

    /// The host variable of an item of a descriptor, by what the item is.
    fn ansi_item_value(&self, node: &Rc<Tree>, item: AnsiItem, is_table: bool) -> Result<Host> {
        let Some(spec) = node.child_named("hostParameterSpecification") else { return unsupported(node) };
        let what = ansi_item_name(item);
        match item {
            AnsiItem::Data => self.ansi_item_host(&spec, what, is_table),
            AnsiItem::Name | AnsiItem::CharacterSetName => {
                let host = self.ansi_item_host(&spec, what, is_table)?;
                // A VARCHAR is one too, as Sample Program 12 has SELNAME (Pro*COBOL Programmer's
                // Guide 10.2, 10-23).
                match &host.value {
                    HostValue::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText) => Ok(host),
                    HostValue::Varying { .. } => Ok(host),
                    _ => error(&spec, format!("not supported: {what} in {}, as it must be a character string", text_of(&spec))),
                }
            }
            AnsiItem::Indicator => self.ansi_number_host(&spec, what, &[4], is_table),
            AnsiItem::ReturnedLength => self.ansi_number_host(&spec, what, &[4], is_table).map_err(|e| Error {
                position: e.position,
                text: format!("{}, though its example on page 10-6 has PIC S9(9) COMP", e.text),
            }),
            _ => self.ansi_number_host(&spec, what, &[4, 9], is_table),
        }
    }

    /// What GET DESCRIPTOR gets.
    fn ansi_get(&self, s: &Rc<Tree>, array: Option<SqlNumber>) -> Result<AnsiGet<Place>> {
        if let Some(c) = s.child_named("count") {
            let Some(spec) = c.child_named("hostParameterSpecification") else { return unsupported(&c) };
            return Ok(AnsiGet::Count(self.ansi_number_host(&spec, "COUNT", &[4, 9], false)?));
        }
        let value = part(s, "value")?;
        let is_table = array.is_some();
        let mut items = Vec::new();
        for node in value.children_named("descriptorItem") {
            let (item, _) = ansi_item(&node, false)?;
            if is_table && !matches!(item, AnsiItem::Data | AnsiItem::Indicator | AnsiItem::ReturnedLength) {
                return error(&node, format!("not supported: {} in a GET DESCRIPTOR with FOR, which can have DATA, INDICATOR and RETURNED_LENGTH only (Pro*COBOL Programmer's Guide 10.2, 10-11)", ansi_item_name(item)));
            }
            items.push((item, self.ansi_item_value(&node, item, is_table)?));
        }
        Ok(AnsiGet::Value { number: self.ansi_number(&value)?, array, items })
    }

    /// What SET DESCRIPTOR sets.
    fn ansi_set(&self, s: &Rc<Tree>, array: Option<SqlNumber>) -> Result<AnsiSet<Place>> {
        if let Some(c) = s.child_named("count") {
            return Ok(AnsiSet::Count(self.ansi_number(&c)?));
        }
        let value = part(s, "value")?;
        let is_table = array.is_some();
        let mut items = Vec::new();
        for node in value.children_named("setDescriptorItem") {
            let (item, is_ref) = ansi_item(&node, true)?;
            if is_ref && !matches!(item, AnsiItem::Data | AnsiItem::Indicator | AnsiItem::ReturnedLength) {
                return error(&node, format!("not supported: REF {} in SET DESCRIPTOR, as only DATA, INDICATOR and RETURNED_LENGTH can have it (Pro*COBOL Programmer's Guide 10.2, 10-6)", ansi_item_name(item)));
            }
            if matches!(item, AnsiItem::OctetLength | AnsiItem::ReturnedOctetLength | AnsiItem::Nullable | AnsiItem::Name | AnsiItem::InternalLength) {
                return error(&node, format!("not supported: {} in SET DESCRIPTOR, which Table 10-6 on page 10-14 of the Pro*COBOL Programmer's Guide 10.2 does not have", ansi_item_name(item)));
            }
            if item == AnsiItem::ReturnedLength && !is_ref {
                return error(&node, "not supported: RETURNED_LENGTH without REF in SET DESCRIPTOR, which the Pro*COBOL Programmer's Guide 10.2 says on page 10-14 can only be set with reference semantics");
            }
            if is_table && !matches!(item, AnsiItem::Data | AnsiItem::Indicator | AnsiItem::ReturnedLength) {
                return error(&node, format!("not supported: {} in a SET DESCRIPTOR with FOR, which can have DATA, INDICATOR and RETURNED_LENGTH only (Pro*COBOL Programmer's Guide 10.2, 10-13)", ansi_item_name(item)));
            }
            if is_ref {
                self.holds_host_variables.set(true);
            }
            items.push((item, is_ref, self.ansi_item_value(&node, item, is_table)?));
        }
        Ok(AnsiSet::Value { number: self.ansi_number(&value)?, array, items })
    }

    /// Where a FETCH gets its rows from.
    fn fetch(&self, s: &Rc<Tree>, into: &[Host], rows: Option<&SqlRows>, is_ansi: bool) -> Result<SqlAction> {
        let cursor = self.cursor(s)?;
        let c = &self.cursors[cursor];
        let is_table = into.iter().any(|h| h.occurs.is_some());
        let rowset = s.child_named("rowsetClause");
        let start = rowset.as_ref().filter(|r| upper(r) != "ROWSET");
        let from = match (s.child_named("fetchOrientation"), start) {
            (None, Some(clause)) => {
                let n = self.number_in(clause)?;
                if upper(clause).contains("ABSOLUTE") { FetchFrom::Absolute(n) } else { FetchFrom::Relative(n) }
            }
            (None, None) if rowset.is_none() => FetchFrom::Next,
            (Some(o), None) => match upper(&o).as_str() {
                "NEXT" => FetchFrom::Next,
                "PRIOR" => FetchFrom::Prior,
                // OpenESQL has both, and its page of FETCH tells them apart only as 一つ前の行 and
                // 前の行 (Visual COBOL 11.0).
                "PREVIOUS" => {
                    let why = "as the page of FETCH of OpenESQL has PREVIOUS (一つ前の行) beside PRIOR (前の行), and does not tell whether they are the same (Visual COBOL 11.0)";
                    return error(&o, refused_at(registry().decide("USQ046", &self.program.settings.rules.unspecified), format!("not supported: {}, {why}", text_of(s))));
                }
                "FIRST" => FetchFrom::First,
                "LAST" => FetchFrom::Last,
                "CURRENT" => FetchFrom::Current,
                "BEFORE" => FetchFrom::Before,
                "AFTER" => FetchFrom::After,
                text if text.starts_with("ABSOLUTE") => FetchFrom::Absolute(self.number_in(&o)?),
                text if text.starts_with("RELATIVE") => FetchFrom::Relative(self.number_in(&o)?),
                _ => return unsupported(s),
            },
            // ROWSET without STARTING AT has to have a word before it, and with it none.
            _ => return unsupported(s),
        };
        let no = |why: String| error(s, format!("not supported: {}, as {why}", text_of(s)));
        if !matches!(from, FetchFrom::Next) && !c.scrolls {
            if self.open_esql.is_some() {
                return no(format!("the cursor {} only goes forward: it is not declared SCROLL, KEYSET, DYNAMIC or STATIC, and BEHAVIOR does not give it a database cursor which scrolls, or it cannot be told here which one (HRDBRHSQLO08; with BEHAVIOR=UNOPTIMIZED one declared FOR READ ONLY, GUID-643BE97C)", c.name));
            }
            return no(format!("the cursor {} is not declared with SCROLL", c.name));
        }
        let has_row = !matches!(from, FetchFrom::Before | FetchFrom::After);
        match rowset {
            Some(_) if !has_row => return no("there is no rowset there".into()),
            Some(_) if !c.has_rowsets => return no(format!("the cursor {} is not declared WITH ROWSET POSITIONING", c.name)),
            Some(_) if s.has_child("arrayRows") => return no("ROWSET is of Db2, which has FOR n ROWS".into()),
            Some(_) if !into.is_empty() && !is_table => return no("a rowset needs tables".into()),
            None if s.has_child("fetchFor") => return no("FOR n ROWS needs ROWSET".into()),
            None if is_table && !matches!(from, FetchFrom::Next) => return no("without ROWSET only the next rows can be put into tables".into()),
            // Pro*COBOL: "If they are scalars, Oracle9i fetches only one row" (G E-34), with FOR too.
            None if !is_table && rows.is_some() && !is_ansi && (self.oracle.is_none() || into.is_empty()) => return no("it has no tables".into()),
            None if !into.is_empty() && !has_row => return no("there is no row there".into()),
            _ => {}
        }
        Ok(SqlAction::Fetch { cursor, from, is_rowset: rowset.is_some() })
    }

    /// For how many rows a statement is, if it has tables or says so.
    fn sql_rows(&self, s: &Rc<Tree>, uses: &[Host], into: &[Host]) -> Result<Option<SqlRows>> {
        let no = |why: &str| error(s, format!("not supported: {}, as {why}", text_of(s)));
        let clauses: Vec<_> = ["arrayRows", "fetchFor", "insertRows", "executeRows"].iter().flat_map(|n| s.children_named(n)).collect();
        let wanted = match clauses.as_slice() {
            [] if has_below(s, "insertRows") => return unsupported(s),
            [] => None,
            [one] => Some(self.number_in(one)?),
            _ => return no("it tells the number of rows twice"),
        };
        let kind = s.name().unwrap_or_default();
        let tables = |all: &[Host]| all.iter().filter(|h| h.occurs.is_some()).count();
        let (used, set) = (tables(uses), tables(into));
        let mut current_of = Vec::new();
        names_of_current_of(s, &mut current_of, self.cursor_case());
        let current_of = !current_of.is_empty();
        // Pro*COBOL: "you cannot use the FOR clause in a SELECT statement or with the CURRENT OF clause", also with host
        // variables which are no tables (G 7-13), and "You cannot use host tables with the CURRENT OF clause" (7-5, 7-11).
        if self.oracle.is_some() && current_of {
            let refused = |why: &str| error(s, format!("not allowed: {}, as {why}", text_of(s)));
            if wanted.is_some() {
                return refused("FOR cannot be used with CURRENT OF, which changes the one row that the cursor fetched last (Pro*COBOL Programmer's Guide 10.2, 7-13); leave FOR out");
            }
            if used + set > 0 {
                return refused("host tables cannot be used with CURRENT OF, which changes the one row that the cursor fetched last (Pro*COBOL Programmer's Guide 10.2, 7-5, 7-11)");
            }
        }
        // The syntax has FOR and RETURNING in one statement, and no page has an example or tells where the values of the
        // several executions go. FOR with single items is one execution.
        if self.oracle.is_some() && wanted.is_some() && used + set > 0 && below(s, "returningClause").is_some() {
            return error(s, format!("not supported yet: {}, as no page tells where the values of RETURNING go when FOR and host tables execute the statement several times (Pro*COBOL Programmer's Guide 10.2, 5-7, E-23, E-40, E-64); execute it for one row at a time", text_of(s)));
        }
        let release = self.oracle.map_or(u16::MAX, |o| o.release);
        // EXECSP is an alternative to CALL, with the same FOR (gmc1742952483983 of Visual COBOL 12.0).
        let is_call = self.open_esql.is_some() && ["callStatement", "execspStatement"].contains(&kind);
        let mut is_one_record = false;
        // Pro*COBOL: FOR limits how often a statement is executed if its clause "contains array host variables" (G E-30, E-41), so
        // with single items it is executed once: `Executing::for_of_pro_cobol` of the runtime.
        let is_for_of_items = self.oracle.is_some() && used + set == 0 && s.has_child("arrayRows") && !["allocateHostStatement", "freeHostStatement"].contains(&kind);
        let is_values = kind == "insertStatement" && self.oracle.is_some() && (has_below(s, "insertValues") || has_below(s, "insertSet")) && !s.has_child("insertRows");
        if set > 0 {
            match () {
                // The manual of Pro*COBOL does not tell how tables of host variables are used in
                // RETURNING.
                _ if below(s, "returningClause").is_some() => return no("the host variables of its RETURNING are tables"),
                _ if set != into.len() => return no("only some of its host variables are tables"),
                _ if used > 0 || !["fetchStatement", "selectStatement", "withSelectStatement"].contains(&kind) => return no("it has tables"),
                _ => {}
            }
        } else if used > 0 {
            match () {
                // A CALL of OpenESQL with tables calls the procedure as if once for each of their rows; one
                // passed as a table makes all others tables of as many elements (ストアド プロシージャおよび
                // 結果セットの操作, BKDBDBESQLS017 of Visual COBOL 11.0).
                _ if is_call && into.is_empty() && used != uses.len() => {
                    let why = "one argument which is a table makes all others tables of as many elements (Visual COBOL 11.0, ストアド プロシージャおよび結果セットの操作)";
                    return no(&format!("only some of its host variables are tables, but {why}"));
                }
                _ if is_call && into.is_empty() => {}
                // The tables of OPEN are those of USING (G 9-21).
                _ if !["insertStatement", "updateStatement", "deleteStatement", "executeStatement", "openStatement", "allocateHostStatement", "freeHostStatement"].contains(&kind) => return no("it has tables"),
                _ if !into.is_empty() => return no("it has tables"),
                // With Db2 each row gets those which are not.
                // With ARRAYLEN ... EXECUTE the tables go whole to a block of PL/SQL, which is
                // executed once, with scalars as well (Pro*COBOL Programmer's Guide 10.2, 6-13).
                _ if kind == "executeStatement" && uses.iter().any(|h| h.arraylen.as_ref().is_some_and(|a| a.execute)) => {}
                // OpenESQL: the point USQ090. Host arrays are for the input of INSERT, UPDATE and DELETE,
                // INTO of SELECT and FETCH, and "multiple CALL, EXECUTE, INSERT, or UPDATE operations"
                // (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0); OPEN has no FOR, and no page says what
                // a table in its USING does (OPEN, xth1742952515813 of 12.0, HRDBRHESQL0L of 11.0).
                _ if kind == "openStatement" && self.open_esql.is_some() => {
                    let place = format!(
                        "not supported: {}, as no page of OpenESQL says what a host table in USING of OPEN does: host arrays are for INSERT, UPDATE, DELETE, SELECT INTO, FETCH, CALL and EXECUTE (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0), and OPEN has no FOR (xth1742952515813 of 12.0)",
                        text_of(s)
                    );
                    return error(s, refused_at(registry().decide("USQ090", &self.program.settings.rules.unspecified), place));
                }
                // The scalars of OPEN are tables of one element: see below.
                _ if kind == "openStatement" => {}
                // And so are those in VALUES of INSERT, of which the precompiler warns.
                // Up to 8.1.5 "if any of the host variables is a table, all must be tables".
                _ if is_values && used != uses.len() && release < 801 => {
                    return no("only some of its host variables are tables, and in VALUES of the release 8.0 all have to be, if one is (Pro*COBOL Programmer's Guide 8.0.5, 10-8)");
                }
                _ if is_values => {}
                // Pro*COBOL: the point USQ134. They "must be either all scalars or all arrays" (G E-30; 9-11). Accepted, one
                // record is processed, of the first element of each table, see below.
                _ if used != uses.len() && kind == "executeStatement" && self.oracle.is_some() => {
                    let place = format!(
                        "not supported: {}, as only some of its host variables are tables: they \"must be either all scalars or all arrays\" (Pro*COBOL Programmer's Guide 10.2, E-30), and no page tells what EXECUTE does with both; give a table for each, or single items",
                        text_of(s)
                    );
                    match self.decide("USQ134", &place) {
                        Err(text) => return error(s, text),
                        Ok("first-elements") => is_one_record = true,
                        // The registry has no other value.
                        Ok(value) => return error(s, format!("internal error: USQ134 has no value {value}")),
                    }
                }
                _ if used != uses.len() && !s.has_child("insertRows") => return no("only some of its host variables are tables"),
                _ if current_of => return no("there is only one current row"),
                _ => {}
            }
        } else if wanted.is_none() {
            return Ok(None);
        } else if !is_for_of_items && !s.has_child("insertRows") && !["fetchStatement", "openStatement"].contains(&kind) {
            return no("it has no tables");
        }
        // "Simple host variables are treated as host tables of dimension one and Pro*COBOL always
        // uses the smallest declared dimension" (G 7-10, and 7-7 for INTO): so an OPEN with a scalar
        // in USING, or with no table there but FOR, is for the first element of its tables only, and so
        // is an INSERT with one in VALUES, and an EXECUTE with one in USING (USQ134).
        let most = if kind == "openStatement" || is_values || is_one_record { Some(uses.iter().map(|h| h.occurs.unwrap_or(1)).min().unwrap_or(1)) } else { uses.iter().chain(into).filter_map(|h| h.occurs).min() };
        let most = if is_for_of_items { Some(1) } else { most };
        Ok(Some(SqlRows { most, wanted }))
    }

    /// What Pro*COBOL refuses in the form of a statement, whatever its host variables are: FOR where there is none, and a subscript
    /// outside of a block of PL/SQL.
    fn forms_of_pro_cobol(&self, s: &Rc<Tree>) -> Result<()> {
        self.for_of_pro_cobol(s)?;
        if s.is_node_named("plsqlBlockStatement") {
            return Ok(());
        }
        // "Host tables must not be subscripted in SQL statements" (G 7-3): the whole table is the host variable. In a block `:T(1)` is an element of a
        // table of PL/SQL (6-11).
        match subscripted_host(s, &[]) {
            None => Ok(()),
            Some(h) => error(s, format!("not allowed: {}, as the host variable {h} has a subscript or is a part of an item, which Pro*COBOL takes only in a block of PL/SQL (Programmer's Guide 10.2, 7-3); MOVE it to an item without OCCURS, and use that", text_of(s))),
        }
    }

    /// The same for the other precompilers, of a host variable and of its indicator, in a block too: the grammar has what is in
    /// parentheses beside the host variable, which would stand for its whole table, and the indicator for its first element.
    /// `CALL :NAME (...)`, a procedure whose name a host variable has, is no subscript.
    fn no_subscript(&self, s: &Rc<Tree>) -> Result<()> {
        self.subscript_refused(s, s).map_or(Ok(()), |(_, why)| error(s, why))
    }

    /// Why what the grammar does not read of a statement is refused, where that is the subscript of a host variable or the part of an
    /// item, as `(1:2)` in OPEN USING; `None` for all else, and for Pro*COBOL.
    pub(crate) fn unread_subscript(&self, n: &NotUnderstood) -> Option<String> {
        let exec = if n.within.is_node_named("execSQLStatement") { n.within.clone() } else { n.within.ancestor("execSQLStatement")? };
        if self.oracle.is_some() {
            return None;
        }
        let bare = |t: &str| t.split_whitespace().collect::<String>();
        let (h, why) = self.subscript_refused(&exec, &statement(&exec).unwrap_or_else(|_| exec.clone()))?;
        let (h, unread) = (bare(&h), bare(&n.text()));
        (h.ends_with(&unread) || unread.contains(&h)).then_some(why)
    }

    /// The host variable with a subscript in `s`, whose statement is `statement`, and why that is refused.
    fn subscript_refused(&self, s: &Rc<Tree>, statement: &Rc<Tree>) -> Option<(String, String)> {
        // Also in the query of DECLARE CURSOR.
        let mut calls = nodes_named(statement, "callStatement");
        calls.extend(statement.is_node_named("callStatement").then(|| statement.clone()));
        let procedures: Vec<Rc<Tree>> = calls.iter().filter_map(|c| c.child_named("hostParameterSpecification")).collect();
        let h = subscripted_host(s, &procedures)?;
        const OPEN_ESQL: &str = "\"subscripting is not allowed in SQL statements\" (iwu1742952492283 of Visual COBOL 12.0), and one is the error COBES0124 (njz1743377762425 of Visual COBOL 10.0)";
        const DB2: &str = "\"Do not use ... reference modification, and subscripts within SQL statements\" (Db2 12 Application Programming and SQL Guide SC27-8845-02, p. 290)";
        const NET_COBOL: &str = "\"A host variable cannot be reference modified or subscripted in an SQL statement\" (NetCOBOL V11.1 Language Reference, B1WD-3304-05ENZ0, 8.3.5)";
        let why = match () {
            _ if self.open_esql.is_some() => format!("in OpenESQL {OPEN_ESQL}"),
            _ if self.hirdb => "what it means to HiRDB no manual at hand tells (its UAP Development Guide could not be read)".to_string(),
            _ => format!("no precompiler which it can be for takes that: {DB2}; {NET_COBOL}; {OPEN_ESQL}"),
        };
        let text = text_of(s);
        let text = text.strip_prefix("EXEC SQL ").map_or(text.as_str(), |t| t.trim_end_matches("END-EXEC").trim_end());
        let why = format!("not allowed: {text}, as the host variable {h} has a subscript or is a part of an item, and {why}; MOVE it to or from an item without OCCURS, and use that");
        Some((h, why))
    }

    /// FOR of Pro*COBOL is for INSERT, UPDATE, DELETE, EXECUTE, FETCH and OPEN (Programmer's Guide 10.2, 7-12) and the statements of descriptors
    /// (10-7), and not for SELECT (7-13). A literal, `FOR 25 INSERT`, is illegal in 7-13, and in the syntax of each statement from 8.1 on
    /// (E-23, E-30, E-34, E-40, E-53, E-64): accepted with the remark `lint.sql.for-literal`. The release 8.0 has it in no page.
    fn for_of_pro_cobol(&self, s: &Rc<Tree>) -> Result<()> {
        let Some(rows) = s.child_named("arrayRows") else { return Ok(()) };
        let refused = |why: &str| error(s, format!("not allowed: {}, as {why}", text_of(s)));
        let verbs = "FOR stands before INSERT, UPDATE, DELETE, EXECUTE, FETCH and OPEN only (Pro*COBOL Programmer's Guide 10.2, 7-12)";
        let name = s.name().unwrap_or_default();
        let words = upper(s);
        let words: Vec<&str> = words.split_whitespace().collect();
        let is_static_block = words.iter().position(|w| *w == "EXECUTE").and_then(|i| words.get(i + 1)).is_some_and(|w| ["BEGIN", "DECLARE"].contains(w) || w.starts_with("<<"));
        match name {
            _ if s.has_child("atDatabase") => return refused("AT stands before FOR (Pro*COBOL Programmer's Guide 10.2, E-40)"),
            "selectStatement" | "withSelectStatement" => {
                return refused("FOR cannot be used in a SELECT statement (Pro*COBOL Programmer's Guide 10.2, 7-13); declare a cursor, and use FOR with its FETCH");
            }
            "callStatement" | "executeImmediateStatement" => return refused(verbs),
            "executeStatement" if is_static_block => {
                return refused("a block of PL/SQL in EXEC SQL EXECUTE has no FOR (Pro*COBOL Programmer's Guide 10.2, E-28); PREPARE it, and use FOR with its EXECUTE");
            }
            _ => {}
        }
        let has_descriptor = has_below(s, "descriptorName");
        // "Can only be used when the OPEN is equivalent to EXECUTE" (G E-52), which that of a query is not. Of a prepared statement the runtime tells it.
        if name == "openStatement" && !has_descriptor && self.cursor(s).is_ok_and(|c| matches!(self.cursors[c].query, Query::Text { .. })) {
            return refused("FOR of OPEN is only for a prepared statement which OPEN executes as EXECUTE does, not for a query (Pro*COBOL Programmer's Guide 10.2, E-52); leave FOR out");
        }
        let Some(literal) = rows.child_named("numericLiteral") else { return Ok(()) };
        let is_of_rows = ["insertStatement", "updateStatement", "deleteStatement", "executeStatement", "fetchStatement", "openStatement"].contains(&name);
        if is_of_rows && !has_descriptor && self.oracle.is_some_and(|o| o.release < 801) {
            return refused("FOR of the release 8.0 has a host variable and no literal (Pro*COBOL Programmer's Guide 8.0.5, 10-12)");
        }
        match text_of(&literal).chars().all(|c| c.is_ascii_digit() || c.is_whitespace()) {
            true => Ok(()),
            false => refused("the number of FOR is an integer (Pro*COBOL Programmer's Guide 10.2, 7-13)"),
        }
    }

    /// Pro*COBOL: whether the group `spec`, which stands for its items `out`, can be where it is. "Group items cannot be used
    /// except in INTO or VALUES clause" (PCB-00204, Database Error Messages 8.0.5 to 11.2), and the guide has them in INTO of SELECT and
    /// FETCH and in VALUES of INSERT (10.2, 4-17). RETURNING ... INTO, VALUES of MERGE and the statements of a block are named nowhere: USQ137.
    fn group_allowed(&self, spec: &Rc<Tree>, out: &[Expanded], is_table: bool) -> Result<()> {
        let name = host_name(spec);
        let around: Vec<Rc<Tree>> = std::iter::successors(spec.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("execSQLStatement")).collect();
        let is_in = |n: &str| around.iter().any(|a| a.is_node_named(n));
        let is_values = around.first().is_some_and(|a| ["insertValues", "insertMoreRows"].iter().any(|n| a.is_node_named(n)));
        let is_block = is_in("plsqlBlockStatement");
        // A host variable of a block is in a `plsqlHostParameter`, that of INTO in a target of it.
        let is_into = ["into", "fetchInto", "returningInto", "plsqlInto", "plsqlReturningInto"].iter().any(|n| is_in(n));
        if !is_values && !is_into {
            let items: Vec<String> = out.iter().map(|e| e.name.clone()).collect();
            // Two items of level 49 are a VARCHAR with VARCHAR=YES.
            let is_varchar = matches!(out, [length, text]
                if matches!(&length.value, HostValue::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.scale == 0)) && matches!(&text.value, HostValue::Item(p) if self.is_varchar_text(&p.kind)))
                && self.is_of_level_49(spec);
            return error(spec, group_elsewhere(&name, &items, is_table, is_varchar));
        }
        if is_table && self.oracle.is_some_and(|o| o.release < 801) {
            return error(spec, format!("not allowed: {name}, as the release 8.0 has no tables of groups, which came with 8.1.3 (Pro*COBOL Programmer's Guide 10.2, 7-15); use a table for each item"));
        }
        if !is_block && !is_in("mergeStatement") && !is_in("returningInto") {
            return Ok(());
        }
        let place = format!("not supported: the group {name} in {}, as the guide has a group in INTO of SELECT and FETCH and in VALUES of INSERT (Pro*COBOL Programmer's Guide 10.2, 4-17), and no page says that it can be there; write its items", match () {
            _ if is_block => "a statement of a block of PL/SQL",
            _ if is_in("mergeStatement") => "VALUES of MERGE",
            _ => "INTO of RETURNING",
        });
        match self.decide("USQ137", &place) {
            Err(text) => return error(spec, text),
            Ok("items") => {}
            // The registry has no other value.
            Ok(value) => return error(spec, format!("internal error: USQ137 has no value {value}")),
        }
        // The host variables of a block are bound by their names.
        let same = out.iter().enumerate().any(|(i, e)| out[..i].iter().any(|x| x.name.eq_ignore_ascii_case(&e.name)));
        match is_block && same {
            true => error(spec, format!("not supported yet: the group {name} in a block of PL/SQL, as two of its items have the same name; write its items")),
            false => Ok(()),
        }
    }

    /// Whether a group has items of level 49 only.
    fn is_of_level_49(&self, spec: &Rc<Tree>) -> bool {
        let name = spec.child_named("hostParameterName").or_else(|| spec.child_named("bareHostParameterName")).unwrap_or_else(|| spec.clone());
        let Ok((_, target)) = self.host_item(&name) else { return false };
        match (target.definition, self.around(target.program)) {
            (Definition::Item(id), Some((_, l))) => l.program.items[id].children.iter().all(|&c| l.program.items[c].level == 49),
            _ => false,
        }
    }

    /// See [`Sql::substituted`](cobaltite_runtime::sql::Sql::substituted): the text with the items of each group in its place, without its
    /// indicators, which the host variables have, and with each name in one piece: the source can have `:G.` and `K` on two lines.
    /// The word for the way of a parameter which is a group is behind each of its items.
    fn with_items(&self, s: &Rc<Tree>) -> Result<Option<String>> {
        if self.oracle.is_none() && self.open_esql.is_none() {
            return Ok(None);
        }
        let mut parts: Vec<Rc<Tree>> = Vec::new();
        let mut instead: Vec<String> = Vec::new();
        for spec in nodes_named(s, "hostParameterSpecification") {
            // Some forms have the name alone for it.
            if spec.has_child("hostParameterName") {
                if let Some(items) = self.items_of_group(&spec)? {
                    let way = ["callArgument", "execspArgument"].iter().find_map(|a| spec.ancestor(a)).and_then(|a| a.child_named("argumentMode"));
                    parts.push(spec);
                    instead.push(way.map_or(items.clone(), |w| items.replace(", ", &format!(" {}, ", upper(&w)))));
                    continue;
                }
            }
            for name in nodes_named(&spec, "hostParameterName").into_iter().filter(|n| text_of(n).contains(' ')) {
                instead.push(host_name(&name));
                parts.push(name);
            }
        }
        if parts.is_empty() {
            return Ok(None);
        }
        let (text, places) = text_with_places(s, &parts);
        let mut out = String::with_capacity(text.len());
        let mut end = 0;
        for (place, name) in places.into_iter().zip(instead) {
            // The nodes are in the order of the text.
            let Some(place) = place else { continue };
            out.push_str(&text[end..place.start]);
            out.push_str(&name);
            end = place.end;
        }
        out.push_str(&text[end..]);
        Ok(Some(out))
    }

    /// The items for which the host variable `spec` stands, `:G.K, :G.V`, if it is a group which does.
    fn items_of_group(&self, spec: &Rc<Tree>) -> Result<Option<String>> {
        // What is no item is refused where it is used.
        let Ok((node, target)) = self.host_item(&part(spec, "hostParameterName")?) else { return Ok(None) };
        let is_group = match (target.definition, self.around(target.program)) {
            (Definition::Item(id), Some((_, l))) => l.program.items[id].is_group(),
            _ => false,
        };
        if !is_group {
            return Ok(None);
        }
        let Ok(items) = self.expanded(spec, &node, target, &host_name(spec)) else { return Ok(None) };
        let stands = items.first().is_some_and(|e| e.of_group);
        Ok(stands.then(|| items.into_iter().map(|e| e.name).collect::<Vec<_>>().join(", ")))
    }

    /// RETURNING of Pro*COBOL (G 5-7, E-23, E-40, E-64): there are as many expressions as host
    /// variables, and no subquery among them (SQL Language Reference 23, "Type Constructor
    /// Expressions").
    fn returning(&self, s: &Rc<Tree>, clause: &Rc<Tree>) -> Result<()> {
        if self.oracle.is_none() {
            return error(s, format!("not supported: {}, as RETURNING is of Pro*COBOL", text_of(s)));
        }
        let exprs: Vec<Rc<Tree>> = clause.children_named("returningExprs").into_iter().flat_map(|e| e.children_named("returningExpr")).collect();
        // A group is its items there, where it is accepted.
        let mut targets = 0;
        for spec in clause.child_named("returningInto").into_iter().flat_map(|i| i.children_named("hostParameterSpecification")) {
            targets += self.host(&spec)?.len();
        }
        if exprs.len() != targets {
            return error(s, format!("{} has {} expressions and {} host variables in RETURNING, which have to be as many of one as of the other", text_of(s), exprs.len(), targets));
        }
        if exprs.iter().any(|e| has_below(e, "selectStatement") || has_below(e, "withSelectStatement")) {
            return error(s, format!("{} has a subquery in RETURNING, where none is allowed", text_of(s)));
        }
        Ok(())
    }

    /// The table of INSERT, UPDATE and DELETE can be a subquery (G E-23, E-40, E-64): the rows are
    /// changed in its base table, as in that of a view. The rows of a view whose query has a set
    /// operator, DISTINCT, an aggregate or analytic function, a GROUP BY, ORDER BY, CONNECT BY or
    /// START WITH clause, or a subquery in its list of columns are changed only through INSTEAD OF
    /// triggers (SQL Language Reference 23, CREATE VIEW, "Notes on Updatable Views", and DELETE),
    /// which are of views, not of subqueries; and the subquery of INSERT, UPDATE and DELETE cannot
    /// have ORDER BY (DELETE). The database refuses such a statement, so its answer must be an error:
    /// what is returned is why. Whether the rows of a join can be changed depends on the keys of the
    /// tables (key-preserved tables, CREATE VIEW; ORA-01752, DELETE), and the database knows which
    /// other functions are aggregates (those of the user, CREATE FUNCTION ... AGGREGATE USING) and
    /// what an UPDATE which refers to an expression does ("you cannot update base table rows"): for
    /// these the answer tells what happens.
    ///
    /// What the manual does not let this tell (FOR UPDATE, WITH READ ONLY, MODEL, ...) is the
    /// second: the database decides, and without one the statement is refused when it is executed.
    fn target_subquery(&self, s: &Rc<Tree>, subquery: &Rc<Tree>) -> Result<(Option<String>, Option<String>)> {
        if self.oracle.is_none() {
            return error(s, format!("not supported: {}, as a subquery as the table of INSERT, UPDATE and DELETE is of Pro*COBOL", text_of(s)));
        }
        let unjudged = |why: &str| Ok((None, Some(format!("the subquery of its table {why}"))));
        fn has_unknown(node: &Rc<Tree>) -> bool {
            node.children().iter().any(|c| (c.is_node_named("unknown") && !c.all_text().trim().is_empty()) || has_unknown(c))
        }
        let Some(select) = subquery.child_named("selectStatement") else { return unjudged("is not a SELECT") };
        // What is refused is so with whatever else is in it (such as PRIOR in CONNECT BY).
        match not_updatable(&select) {
            Ok(Some(why)) => Ok((Some(format!("the subquery of its table {why}")), None)),
            _ if has_unknown(subquery) => unjudged("has something in it which is not understood"),
            Err(why) => unjudged(&why),
            Ok(None) => Ok((None, None)),
        }
    }

    /// The number in a clause, which is a constant or in a host variable.
    fn number_in(&self, clause: &Rc<Tree>) -> Result<SqlNumber> {
        let inner = ["absolute", "relative"].iter().find_map(|n| clause.child_named(n));
        let clause = inner.as_ref().unwrap_or(clause);
        if let Some(h) = clause.child_named("hostParameterSpecification") {
            return match self.host(&h)?.as_slice() {
                [host @ Host { value: HostValue::Item(p), indicator: None, occurs: None, .. }]
                    if matches!(&*p.kind, Kind::Number(n) if n.scale == 0) =>
                {
                    Ok(SqlNumber::Host(host.clone()))
                }
                _ if self.oracle.is_some() && clause.is_node_named("arrayRows") => {
                    error(&h, format!("{} must be an integer, one item without a subscript and an indicator (Pro*COBOL Programmer's Guide 10.2, 7-13)", text_of(&h)))
                }
                _ => error(&h, format!("{} must be an integer", text_of(&h))),
            };
        }
        let text: String = text_of(clause).chars().filter(|c| c.is_ascii_digit() || matches!(c, '-' | '.')).collect();
        text.parse().map_or_else(|_| unsupported(clause), |n| Ok(SqlNumber::Constant(n)))
    }

    /// USING DESCRIPTOR of OPEN and EXECUTE, and USING or INTO DESCRIPTOR of FETCH, also for
    /// several rows. See their descriptions in the SQL Reference of Db2 for z/OS.
    fn through_descriptor(&self, s: &Rc<Tree>) -> Result<Option<(Box<Descriptor>, bool)>> {
        // Pro*COBOL has no SQLDA of Db2: `sql` deals with its descriptors.
        if self.oracle.is_some() {
            return Ok(None);
        }
        let in_list = |clause: Option<Rc<Tree>>| clause.and_then(|c| c.child_named("parameterList")).filter(|l| l.has_child("descriptorName"));
        let (clause, is_into) = match s.name().unwrap_or_default() {
            "openStatement" => (in_list(s.child_named("inputUsing")), false),
            // FOR n ROWS of Db2 is for host-variable arrays, which an SQLDA can describe as
            // well; those of Pro*COBOL and HiRDB are not.
            "executeStatement" if s.has_child("executeInto") || s.has_child("arrayRows") || s.has_child("executeRows") => (None, false),
            "executeStatement" => (in_list(s.child_named("executeUsing")), false),
            "fetchStatement" if s.has_child("arrayRows") || s.has_child("fetchInto") => (None, true),
            "fetchStatement" => (s.child_named("fetchUsingDescriptor"), true),
            _ => (None, false),
        };
        let Some(clause) = clause else { return Ok(None) };
        // The integers, the lengths and the indicators at the addresses are in the order of the bytes of the machine.
        self.needs("run.byte-order", &clause)?;
        let d = self.descriptor(&clause)?;
        if d.data.is_none() {
            return error(&clause, format!("not supported: {}, as the SQLDA has no SQLDATA and SQLIND which are pointers", text_of(&clause)));
        }
        self.needs_pointers(&clause)?;
        Ok(Some((Box::new(d), is_into)))
    }

    /// The SQLDA which is named in a clause.
    fn descriptor(&self, clause: &Rc<Tree>) -> Result<Descriptor> {
        let name = part(clause, "descriptorName")?;
        let all = upper(clause);
        if ["LABELS", "ANY", "BOTH"].iter().any(|w| all.ends_with(&format!("USING {w}"))) {
            return unsupported(clause);
        }
        let wanted = upper(&name).trim_start_matches(':').trim().to_string();
        let visible = |l: &Lowerer, i: ItemId| std::ptr::eq(l, self) || l.program.items[l.program.record_of(i)].global;
        let found = self.outwards().find_map(|l| {
            let is_it = |&i: &ItemId| l.program.items[i].name.as_deref() == Some(wanted.as_str()) && visible(l, i);
            (0..l.program.items.len()).find(is_it).map(|i| (l, i))
        });
        let Some((l, group)) = found else { return error(&name, format!("{wanted} is not defined")) };
        let items = &l.program.items;
        let is_in = |i: ItemId| std::iter::successors(Some(i), |&i| items[i].parent).any(|i| i == group);
        let part = |part: &str| {
            let found = (0..items.len()).find(|&i| items[i].name.as_deref() == Some(part) && is_in(i));
            found.map_or_else(|| error(&name, format!("not supported: {wanted}, as it has no {part}, so it is not an SQLDA of Db2")), Ok)
        };
        let target = |id: ItemId| Target { program: l.id, definition: Definition::Item(id) };
        let place = |named: &str, is_table: bool| {
            let mut place = self.place_in(Some(target(part(named)?)), &name, first(is_table), Length::Sent)?;
            place.name = named.to_string();
            Ok(place)
        };
        let number = |named: &str, is_table: bool| {
            let mut p = place(named, is_table)?;
            let Kind::Number(n) = &*p.kind else { return error(&name, format!("{named} is not a number")) };
            // Db2 puts whatever fits its bytes there.
            if let Repr::Binary = n.repr {
                p.kind = Rc::new(Kind::Number(Number { repr: Repr::WholeBinary, ..*n }));
            }
            Ok(p)
        };
        let Some(text) = self.varchar(&name, target(part("SQLNAME")?), true)? else {
            return error(&name, "SQLNAME is not a VARCHAR".to_string());
        };
        let pointer = |named: &str| match part(named) {
            Ok(_) => Some(place(named, true)).transpose().map(|p| p.filter(|p| crate::pointers::pointer_in(p).is_some_and(|p| !p.of_program))),
            Err(_) => Ok(None),
        };
        let (settled_length, fixed_length_code) = self.program.settings.rules.sqlda_length_of_release();
        Ok(Descriptor {
            data: pointer("SQLDATA")?.zip(pointer("SQLIND")?),
            codes: part("SQLDATA").ok().map(|_| place("SQLDATA", true)).transpose()?,
            id: place("SQLDAID", false)?,
            length: number("SQLDABC", false)?,
            room: number("SQLN", false)?,
            count: number("SQLD", false)?,
            kind: number("SQLTYPE", true)?,
            size: number("SQLLEN", true)?,
            name: text,
            binary_floats: self.rules.has_binary_floats,
            order: match (self.rules.is_little_endian, self.open_esql.is_some()) {
                (false, _) => SqldaOrder::Big,
                (true, true) => SqldaOrder::OpenEsql,
                (true, false) if self.db2 => SqldaOrder::Db2,
                (true, false) if self.hirdb => SqldaOrder::HiRdb,
                (true, false) => SqldaOrder::Open,
            },
            settled_length,
            fixed_length_code,
        })
    }

    /// The SQLDA of Oracle dynamic SQL Method 4, which the program declares itself (Pro*COBOL
    /// Programmer's Guide, Figure 11-1 on 11-4): a group with SQLDNUM and SQLDFND, and a table
    /// of the items, whose fields have the names SELD* or BNDD*.
    fn oracle_sqlda(&self, clause: &Rc<Tree>) -> Result<OracleSqlda<Place>> {
        let name = below(clause, "descriptorName").map_or_else(|| unsupported(clause), Ok)?;
        let wanted = upper(&name).trim().trim_start_matches(':').trim().to_string();
        let visible = |l: &Lowerer, i: ItemId| std::ptr::eq(l, self) || l.program.items[l.program.record_of(i)].global;
        let found = self.outwards().find_map(|l| {
            let is_it = |&i: &ItemId| l.program.items[i].name.as_deref() == Some(wanted.as_str()) && visible(l, i);
            (0..l.program.items.len()).find(is_it).map(|i| (l, i))
        });
        let Some((l, group)) = found else { return error(&name, format!("{wanted} is not defined")) };
        let items = &l.program.items;
        let is_in = |i: ItemId| std::iter::successors(Some(i), |&i| items[i].parent).any(|i| i == group);
        let missing = |what: &str| format!("not supported: {wanted}, as it has no {what}, so it is not an SQLDA of Oracle dynamic SQL Method 4 (Pro*COBOL Programmer's Guide, Figure 11-1 on 11-4)");
        let exact = |named: &str| (0..items.len()).find(|&i| is_in(i) && items[i].name.as_deref() == Some(named));
        let prefixed = |suffix: &str| {
            let all = [format!("SELD{suffix}"), format!("BNDD{suffix}")];
            (0..items.len()).find(|&i| is_in(i) && items[i].name.as_deref().is_some_and(|n| all.iter().any(|a| a == n)))
        };
        let Some(table) = (0..items.len()).find(|&i| items[i].occurs.is_some() && items[i].parent == Some(group)) else {
            return error(&name, missing("SELDVAR or BNDDVAR, the table of the items,"));
        };
        if items[table].occurs.as_ref().is_some_and(|o| o.variable) {
            return error(&name, format!("not supported: {wanted}, as its table {} has OCCURS ... DEPENDING ON", items[table].name.as_deref().unwrap_or("")));
        }
        let dimension = items[table].occurs.as_ref().and_then(|o| o.max).unwrap_or(0);
        let target = |id: ItemId| Target { program: l.id, definition: Definition::Item(id) };
        let place = |id: ItemId, is_table: bool| -> Result<Place> {
            let named = items[id].name.clone().unwrap_or_default();
            let mut place = self.place_in(Some(target(id)), &name, first(is_table), Length::Sent)?;
            place.name = named;
            // The codes and the lengths can have any bits of their words: also those of COMP-5 of
            // Micro Focus, whose size errors are by the picture otherwise, as "for byte-swapped
            // platforms, use COMP5 instead of COMP when declaring a SQLDA" (10.2, 11-3; 26,
            // GUID-55C667BD), and DESCRIBE sets the high bit of SELDVTYP for NULL (11-8).
            if let Kind::Number(n) = &*place.kind {
                match n.repr {
                    Repr::Binary => place.kind = Rc::new(Kind::Number(Number { repr: Repr::WholeBinary, ..*n })),
                    Repr::Wrapped { is_little } => place.kind = Rc::new(Kind::Number(Number { repr: Repr::Native { is_little }, ..*n })),
                    _ => {}
                }
            }
            Ok(place)
        };
        let field = |suffix: &str| -> Result<Place> {
            let Some(id) = prefixed(suffix) else { return error(&name, missing(&format!("SELD{suffix} or BNDD{suffix}"))) };
            place(id, true)
        };
        let optional = |suffix: &str| -> Result<Option<Place>> {
            match prefixed(suffix) {
                Some(id) => place(id, true).map(Some),
                None => Ok(None),
            }
        };
        let Some(room) = exact("SQLDNUM") else { return error(&name, missing("SQLDNUM")) };
        let Some(found) = exact("SQLDFND") else { return error(&name, missing("SQLDFND")) };
        // SQLLIB reads the buffers of INTEGER (3) and the indicators in the order of the bytes of
        // the machine (Pro*COBOL Programmer's Guide 10.2, 11-3; 26, GUID-55C667BD).
        self.needs("run.byte-order", clause)?;
        Ok(OracleSqlda {
            room: place(room, false)?,
            found: place(found, false)?,
            dimension,
            value: field("V")?,
            fmt: field("FMT")?,
            vlen: field("VLN")?,
            fmt_len: field("FMTL")?,
            kind: field("VTYP")?,
            indicator: field("I")?,
            name: field("H-VNAME")?,
            name_max: field("H-MAX-VNAMEL")?,
            name_len: field("H-CUR-VNAMEL")?,
            indicator_name: optional("I-VNAME")?,
            indicator_name_max: optional("I-MAX-VNAMEL")?,
            indicator_name_len: optional("I-CUR-VNAMEL")?,
            name_len_read: false,
            indicator_name_len_read: false,
            is_little: self.rules.is_little_endian,
            binary_floats: self.rules.has_binary_floats,
        })
    }

    /// `CALL "SQLADR" USING buffer address` of Pro*COBOL with little-endian rules: a buffer which
    /// is a group whose first item is COMP, BINARY or COMP-4 of 2 or 4 bytes, as `PIC X(n)
    /// VARYING` and the buffers of VARCHAR (9), VARRAW (15), LONG VARCHAR (94) and LONG VARRAW
    /// (95) are, is refused, whatever its length holds. SQLLIB reads those length fields in the
    /// order of the bytes of the machine (see `OracleSqlda::is_little`), and a COMP one is
    /// big-endian here: with `COMP-5=no` "precompiled files generally do not run on Intel
    /// platforms" (Getting Started for Windows 10.2, 2-2), so what happens is not told: the point
    /// USQ053, as with EXEC SQL VAR (`var_length_field`; 19c, F.1.2, GUID-5EBBE48C).
    pub(crate) fn sqladr_buffer(&self, arguments: &[Argument], s: &Rc<Tree>) -> Result<()> {
        if self.oracle.is_none() {
            return Ok(());
        }
        // An indicator holds no length field: `sqladr_indicator` tells of its byte order, of an item and of a group alike.
        if self.sqladr_indicator(arguments, s)? || !self.rules.is_little_endian {
            return Ok(());
        }
        let Some(buffer) = arguments.first() else { return Ok(()) };
        let Some(id) = buffer.place.item else { return Ok(()) };
        // Of the program which has it: a GLOBAL item can be of one around this one.
        let items = &self.owner(&buffer.place).program.items;
        let mut first = id;
        while let Some(&child) = items[first].children.first() {
            first = child;
        }
        let size = items[first].layout.map(|l| l.size).unwrap_or(0);
        if let Some(bytes) = items[first].usage_bytes.filter(|_| first != id && items[first].usage == Usage::Binary && matches!(size, 2 | 4)) {
            // The point USQ145: of an item with a number of bytes the pages say nothing. `unguaranteed` hands SQLLIB the bytes as they are.
            let place = format!(
                "not supported: the buffer {} of CALL \"SQLADR\" begins with {}, which is {} (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 ({bytes})",
                items[id].name.as_deref().unwrap_or("FILLER"),
                items[first].name.as_deref().unwrap_or("FILLER"),
                self.owner(&buffer.place).program.usage_text(first)
            );
            return match self.decide("USQ145", &place) {
                Err(text) => error(s, text),
                Ok(_) => Ok(()),
            };
        }
        if first != id && items[first].usage == Usage::Binary && matches!(size, 2 | 4) {
            let place = format!(
                "not supported: the buffer {} of CALL \"SQLADR\" begins with {}, which is COMP (big-endian) here: as the length field of VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW, SQLLIB reads it in the order of the bytes of the machine, \"Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)\" (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), which needs COMP-5; with COMP-5=no \"precompiled files generally do not run on Intel platforms\" (Pro*COBOL Getting Started for Windows 10.2, 2-2)",
                items[id].name.as_deref().unwrap_or("FILLER"),
                items[first].name.as_deref().unwrap_or("FILLER")
            );
            // The point USQ053, as the length field of EXEC SQL VAR in such an item (`var_length_field`).
            return match self.decide("USQ053", &place) {
                Err(text) => error(s, text),
                // USQ053 has no value, so no level accepts it: only a value added to the registry without code here.
                Ok(value) => error(s, format!("{place} (USQ053: the value {value} cannot be taken here, which is a defect of Cobaltite)")),
            };
        }
        Ok(())
    }

    /// `CALL "SQLADR" USING indicator SELDI(j)` or `BNDDI(j)` of Pro*COBOL, whose first argument is, or begins
    /// with, a number which is not a signed binary of 2 bytes in the order of the machine. `true` if the second
    /// argument is SELDI or BNDDI. The indicators at those addresses are 2-byte integers (Pro*COBOL Programmer's Guide
    /// 10.2, 5-3, 11-4, 11-8), -1 for a NULL, and the example of 11-18 ("Declare the SQLDAs", in every guide from 1.8 to
    /// 26) declares SEL-DI PIC S9(9) COMP; no page tells what such a table, or an unsigned item, gets: the point
    /// USQ095, whose only value has 2 bytes at the address, as the runtime takes them for every indicator. What
    /// is no number, such as PIC X(2), is not looked at.
    ///
    /// SQLLIB reads and writes them in the order of the bytes of the machine ("For byte-swapped platforms, use COMP5
    /// instead of COMP when declaring a SQLDA", 11-3; 19c, F.1.2, GUID-5EBBE48C), and COMP is big-endian with
    /// little-endian rules too, where a length of 9 would show as 2304: the point USQ053, as for a length field
    /// (`sqladr_buffer`), which asks whether the precompiler makes such an item COMP-5.
    fn sqladr_indicator(&self, arguments: &[Argument], s: &Rc<Tree>) -> Result<bool> {
        let [indicator, field, ..] = arguments else { return Ok(false) };
        let (Some(id), Some(field)) = (indicator.place.item, field.place.item) else { return Ok(false) };
        // Of the programs which have them: GLOBAL items can be of one around this one.
        let (l, of_field) = (self.owner(&indicator.place), self.owner(&arguments[1].place));
        let Some(named) = of_field.program.items[field].name.as_deref().filter(|n| matches!(*n, "SELDI" | "BNDDI")) else { return Ok(false) };
        let items = &l.program.items;
        let mut first = id;
        while let Some(&child) = items[first].children.first() {
            first = child;
        }
        let Some(size) = items[first].layout.map(|l| l.size) else { return Ok(true) };
        // The order of its bytes, if it is a binary number, and whether it has a sign.
        let (is_little, signed) = match l.kind_of(first) {
            Ok(Kind::Number(n)) => (cobaltite_runtime::is_little(&n), n.signed),
            Ok(Kind::Floating(_)) => (None, true),
            _ => return Ok(true),
        };
        let name = items[first].name.as_deref().unwrap_or("FILLER");
        if !(size == 2 && signed && is_little.is_some()) {
            self.sqladr_indicator_of_another_kind(name, named, size, signed, s)?;
        }
        if self.rules.is_little_endian && is_little == Some(false) {
            let place = format!(
                "not supported: the indicator {name} of CALL \"SQLADR\", whose address goes into {named}, is COMP (big-endian) here: SQLLIB reads and writes it in the order of the bytes of the machine, \"Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)\" (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), so that a length would show with its bytes swapped, and \"For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA\" (10.2, 11-3); no manual tells whether the precompiler makes the item COMP-5 without the option COMP5, while COMP5=YES does so with \"all COMP data items (if they are potential host variables)\" (Pro*COBOL Getting Started for Windows 10.2, 2-2). Declare it COMP-5, or use MAKESYN \"COMP-5\" = \"COMP\" (19c, F.1.1, GUID-68A666E6)"
            );
            return match self.decide("USQ053", &place) {
                Err(text) => error(s, text),
                // USQ053 has no value, so no level accepts it: only a value added to the registry without code here.
                Ok(value) => error(s, format!("{place} (USQ053: the value {value} cannot be taken here, which is a defect of Cobaltite)")),
            };
        }
        Ok(true)
    }

    /// The point USQ095 for the indicator `name` of `size` bytes, see [`sqladr_indicator`](Self::sqladr_indicator).
    fn sqladr_indicator_of_another_kind(&self, name: &str, named: &str, size: u64, signed: bool, s: &Rc<Tree>) -> Result<()> {
        let place = format!(
            "not supported: the indicator {name} of CALL \"SQLADR\", whose address goes into {named}, is no signed 2-byte binary integer: it has {size} {}{}: \"an indicator variable must be declared as a 2-byte integer\" (Pro*COBOL Programmer's Guide 10.2, 5-3), and Figure 11-1 (11-4) and Sample Program 10 (11-32) declare SEL-DI and BND-DI PIC S9(4) COMP, while the example on 11-18 has SEL-DI PIC S9(9) COMP; no page tells what such an indicator gets. Declare it PIC S9(4) COMP, or COMP-5 on a byte-swapped platform (11-3)",
            if size == 1 { "byte" } else { "bytes" },
            if signed { "" } else { " and no sign" }
        );
        match self.decide("USQ095", &place) {
            Err(text) => error(s, text),
            // 2 bytes at the address, which the runtime reads and writes for every indicator.
            Ok("two-bytes") => Ok(()),
            Ok(value) => error(s, format!("{place} (USQ095: the value {value} cannot be taken here, which is a defect of Cobaltite)")),
        }
    }

    /// The text after a word in PREPARE or EXECUTE IMMEDIATE.
    fn dynamic(&self, s: &Rc<Tree>, after: &str) -> Result<SqlText> {
        let all = parts(s);
        let from = all.iter().skip_while(|p| !matches!(p, Part::Word(w) if w == after)).skip(1).collect::<Vec<_>>();
        let [Part::Node(n)] = from.as_slice() else { return unsupported(s) };
        match n.name().unwrap_or_default() {
            "hostParameterSpecification" | "bareHostParameterSpecification" => {
                let name = n.child_named("hostParameterName").or_else(|| n.child_named("bareHostParameterName"));
                let (name, item) = self.host_item(&name.map_or_else(|| unsupported(n), Ok)?)?;
                let value = match self.varchar(&name, item, false)? {
                    Some(v) => v,
                    None => {
                        let place = self.place_in(Some(item), &name, Vec::new(), Length::Sent)?;
                        external_float_host(&host_name(&name), &place, n)?;
                        if let (Some(_), Definition::Item(id), Some((_, l))) = (self.oracle, item.definition, self.around(item.program)) {
                            let own = &l.program.items[id];
                            if own.is_group() && self.external_for(item.program, id).is_none() {
                                return error(n, group_elsewhere(&host_name(n), &[], false, false));
                            }
                            if let Some(why) = no_host_variable(own, &place.kind) {
                                return error(n, format!("not allowed: {}, {why}", host_name(n)));
                            }
                        }
                        if !matches!(&*place.kind, Kind::Text | Kind::RightText) {
                            return error(n, format!("{} cannot have the text of a statement", place.name));
                        }
                        HostValue::Item(place)
                    }
                };
                Ok(SqlText::Host(Host { name: host_name(n), value, indicator: None, occurs: None, external: None, arraylen: None, handle: None, binary: false, form: None, shares_indicator: false, way: HostWay::In }))
            }
            // The quotes can be left out (G E-32, E-55); PREPARE of another precompiler has no such text.
            "unquotedText" if self.oracle.is_none() && (s.is_node_named("prepareStatement") || ["DECLARE", "BEGIN"].contains(&upper(n).split_whitespace().next().unwrap_or_default())) => unsupported(n),
            "unquotedText" => Ok(SqlText::Literal(text_of(n))),
            "stringLiteral" => unquoted(&text_of(n)).flatten().map_or_else(|| unsupported(n), |t| Ok(SqlText::Literal(t))),
            _ => unsupported(n),
        }
    }

    /// The host variable of the cursor variable of FETCH or CLOSE, which is of SQL-CURSOR and
    /// one item (6-23).
    fn cursor_variable(&self, s: &Rc<Tree>) -> Result<Host> {
        let variable = part(s, "cursorVariable")?;
        let Some(spec) = variable.child_named("hostParameterSpecification") else { return unsupported(&variable) };
        match self.handle(s, &spec, Handles::Allocated)? {
            (host, HandleKind::Cursor) if host.occurs.is_none() => Ok(host),
            _ => error(&spec, format!("{} needs a host variable of type SQL-CURSOR, which {} is not (Pro*COBOL Programmer's Guide 10.2, 6-23)", text_of(s), text_of(&spec))),
        }
    }

    fn cursor(&self, s: &Rc<Tree>) -> Result<usize> {
        let name = part(s, "cursorName")?;
        let found = self.cursors.iter().position(|c| c.name == cursor_name(&name, self.cursor_case()));
        found.map_or_else(|| error(&name, format!("there is no DECLARE for the cursor {} in this source", cursor_name(&name, self.cursor_case()))), Ok)
    }

    /// How the names of cursors are told apart.
    fn cursor_case(&self) -> CursorNames {
        match self.open_esql {
            Some(o) if o.cursor_case => CursorNames::AsWritten,
            _ if self.oracle.is_some() => CursorNames::First31,
            _ => CursorNames::Upper,
        }
    }

    /// Pro*COBOL: what has to be declared before it in the source. The DECLARE of a cursor "must physically (not just logically)
    /// precede all other SQL statements referencing the cursor" (Programmer's Guide 10.2, 5-10), and the name of a database after AT,
    /// if it is no host variable, needs a DECLARE DATABASE before it (3-5, E-18, E-19). Both are known in all of what is precompiled
    /// together (E-18), so a program before this one in the source can have them.
    pub fn declared_before_use(&mut self, root: &Rc<Tree>) {
        struct Walk<'a> {
            own: &'a Rc<Tree>,
            names: CursorNames,
            cursors: Vec<String>,
            databases: Vec<String>,
            /// The cursors which this program uses before their DECLARE, and the databases without one.
            early: Vec<(Rc<Tree>, String)>,
            unknown: Vec<(Rc<Tree>, String)>,
        }
        fn walk(node: &Rc<Tree>, is_own: bool, w: &mut Walk) {
            for c in node.children() {
                if Rc::ptr_eq(&c, w.own) {
                    walk(&c, true, w);
                } else if c.is_node_named("sourceUnit") {
                    walk(&c, false, w);
                } else if c.is_node_named("execSQLStatement") {
                    statement(&c, is_own, w);
                } else {
                    walk(&c, is_own, w);
                }
            }
        }
        fn statement(exec: &Rc<Tree>, is_own: bool, w: &mut Walk) {
            let Some(sql) = exec.child_named("sqlStatement") else { return };
            let Some(s) = nodes(&sql).into_iter().find(|n| !n.is_node_named("atDatabase")) else { return };
            if let Some(d) = s.child_named("databaseName").filter(|_| s.is_node_named("declareDatabaseStatement")) {
                w.databases.push(upper(&d));
                return;
            }
            if is_own {
                for at in [sql.child_named("atDatabase"), s.child_named("atDatabase")].into_iter().flatten() {
                    let Some(name) = at.child_named("databaseName") else { continue };
                    if !w.databases.contains(&upper(&name)) {
                        let text = upper(&name);
                        w.unknown.push((name, text));
                    }
                }
            }
            if s.is_node_named("declareCursorStatement") {
                w.cursors.extend(s.child_named("cursorName").map(|n| cursor_name(&n, w.names)));
            } else if is_own {
                let used = match s.name() {
                    Some("openStatement" | "fetchStatement" | "closeStatement") => below(&s, "cursorName"),
                    // CURRENT OF, whose name is in the WHERE of the statement.
                    Some("updateStatement" | "deleteStatement") => s.child_named("where").and_then(|n| n.child_named("cursorName")),
                    _ => None,
                };
                if let Some(n) = used {
                    let name = cursor_name(&n, w.names);
                    if !w.cursors.contains(&name) {
                        w.early.push((n, name));
                    }
                }
            }
        }
        if self.oracle.is_none() {
            return;
        }
        let own = self.program.node.clone();
        let mut w = Walk { own: &own, names: self.cursor_case(), cursors: Vec::new(), databases: Vec::new(), early: Vec::new(), unknown: Vec::new() };
        walk(root, Rc::ptr_eq(root, &own), &mut w);
        let Walk { early, unknown, .. } = w;
        for (node, name) in early {
            // One which has no DECLARE at all is told where the statement is lowered.
            if self.cursors.iter().any(|c| c.name == name) {
                let text = format!("the cursor {name} is used before its DECLARE in the source, which has to come before all other SQL statements with it (Pro*COBOL Programmer's Guide 10.2, 5-10)");
                self.fail(Error { position: position(&node), text });
            }
        }
        for (node, name) in unknown {
            let text = format!("AT {name} without DECLARE DATABASE: a name after AT which is no host variable has to be declared before it in the source, EXEC SQL DECLARE {name} DATABASE END-EXEC (Pro*COBOL Programmer's Guide 10.2, 3-5, E-19)");
            self.fail(Error { position: position(&node), text });
        }
    }

    /// EXEC SQL VAR and ARRAYLEN only tell the precompiler about host variables (Pro*COBOL
    /// Programmer's Guide 10.2, 4-34 to 4-36, E-66, 6-12, 6-13).
    pub fn host_declarations(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "sourceUnit" => {}
                "execSQLStatement" => {
                    if let Err(e) = self.statement_prefixes(&c) {
                        self.fail(e);
                    }
                    if let Some(v) = c.descendant(&["sqlStatement", "varStatement"]) {
                        if let Err(e) = self.declare_var(&v) {
                            self.fail(e);
                        }
                    } else if let Some(a) = c.descendant(&["sqlStatement", "arraylenStatement"]) {
                        if let Err(e) = self.declare_arraylen(&a) {
                            self.fail(e);
                        }
                    }
                }
                _ => self.host_declarations(&c),
            }
        }
    }

    /// The statement prefixes of OpenESQL of Enterprise Developer before a statement, in either
    /// division (SQL Statement Prefixes for DIALECT Directive, omn1742951800388 and
    /// pul1742952785439 of Enterprise Developer 12.0), which "must be used in conjunction with the
    /// DIALECT compiler directive option", an option of Enterprise Developer only. Its default,
    /// NONE, "Equivalent to not specifying DIALECT", "Supports only the [NOPLAN] statement prefix"
    /// (tko1742951800123), and with it [MAINFRAME] and [NODIALECT] "cause compilation errors"
    /// (yke1742951800539): refused. [NOPLAN] treats the statement "as dynamic SQL at run time"
    /// instead of writing it to a DBRM (omn1742951800388); every statement goes to the database
    /// when it runs here, so it runs as the others do. With TARGETDB of PostgreSQL the DIALECT page
    /// of HCOPG lists no prefix for NONE, and its page of the prefixes has no [NOPLAN]
    /// (ogr1742952786371, pul1742952785439), while that of HCOSS has it: refused.
    fn statement_prefixes(&self, exec: &Rc<Tree>) -> Result<()> {
        let prefixes: Vec<String> = exec.children_named("statementPrefix").iter().map(|p| upper(p).replace(' ', "")).collect();
        let Some(first) = exec.child_named("statementPrefix") else { return Ok(()) };
        let statement = exec.child_named("sqlStatement").map_or_else(String::new, |s| text_of(&s));
        let refuse = |why: String| error(&first, format!("not supported: {} {statement}, as {why}", prefixes.concat()));
        let Some(o) = self.open_esql else {
            return refuse("statement prefixes are of OpenESQL of Enterprise Developer, with its DIALECT directive (omn1742951800388)".into());
        };
        if let Some(p) = prefixes.iter().find(|p| *p != "[NOPLAN]") {
            return refuse(format!(
                "{p} causes a compilation error with DIALECT=NONE (yke1742951800539), and DIALECT, an option of Enterprise Developer only, is NONE here (tko1742951800123)"
            ));
        }
        // INCLUDE is expanded by the preprocessor only right after EXEC SQL (sql_include.rs), so
        // with a prefix its member would be left out without a word. The pages give the prefixes
        // for "Any DB2 statement, or DB2-compatible SQL Server statement" whose plan or conversion
        // they change (omn1742951800388), and say nothing of INCLUDE, which the precompiler does
        // itself: refused, in either division.
        if exec.descendant(&["sqlStatement", "includeStatement"]).is_some() {
            return refuse("the pages give statement prefixes for the SQL statements whose plan or conversion they change, and nothing of INCLUDE, whose member is copied by the precompiler (omn1742951800388)".into());
        }
        if o.target_postgresql {
            return refuse(
                "with TARGETDB=POSTGRESQL the DIALECT page of HCOPG lists no statement prefix for NONE and its page of the prefixes has no [NOPLAN] (ogr1742952786371, pul1742952785439), while that of HCOSS has (tko1742951800123), and no page says which holds"
                    .into(),
            );
        }
        Ok(())
    }

    fn declare_var(&mut self, s: &Rc<Tree>) -> Result<()> {
        if self.oracle.is_none() {
            return error(s, format!("not supported: {}, as VAR is of Pro*COBOL", text_of(s)));
        }
        let name = part(s, "bareHostParameterName")?;
        let (node, target) = self.host_item(&name)?;
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        if self.item_is_national(&target) {
            return error(&node, format!("not supported: VAR of {}, which is NCHAR (Pro*COBOL Programmer's Guide 10.2, 4-34)", text_of(&name)));
        }
        let Some(mut external) = self.external_of_var(s)? else { return Ok(()) };
        if let Some(prefix) = external.kind.varying() {
            let (_, l) = self.around(target.program).expect("it is this one or around it");
            if let Some(size) = l.program.items[id].layout.map(|l| l.size) {
                let least = prefix as u64 + 1;
                if size < least {
                    return error(&node, format!("not supported: VAR of {}, which has {size} bytes, as {} needs at least {least} (Pro*COBOL Programmer's Guide 10.2, 4-34)", text_of(&name), external.kind.name()));
                }
            }
            // "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)"
            // (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C): SQLLIB reads and writes the length field
            // in the order of the bytes of the machine.
            self.needs("run.byte-order", &node)?;
            if self.rules.is_little_endian {
                self.var_length_field(&node, l, id, prefix as u64, &text_of(s))?;
            }
            external.little_prefix = self.rules.is_little_endian;
        }
        self.sql_vars.insert((target.program, id), external);
        Ok(())
    }

    /// EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW with little-endian rules, whose length
    /// field (the first `prefix` bytes of the host variable) is, or is in, a binary item which is big-endian here
    /// (COMP, BINARY and COMP-4 of Micro Focus, which "stores binary numbers in Big Endian format"): SQLLIB reads
    /// it in the order of the machine (19c, F.1.2, GUID-5EBBE48C), unless the precompiler made the item COMP-5, as
    /// COMP5=YES does (Getting Started for Windows 10.2, 2-2; the item is then no big-endian one here), and of which no
    /// manual tells what holds without the option. The point USQ053; COMP-5, or MAKESYN "COMP-5" = "COMP" as
    /// Appendix F builds the programs (GUID-68A666E6, GUID-33EAECC5), make the item little-endian.
    fn var_length_field(&self, node: &Rc<Tree>, l: &Lowerer, id: ItemId, prefix: u64, written: &str) -> Result<()> {
        let items = &l.program.items;
        let Some(base) = items[id].layout.map(|x| x.offset) else { return Ok(()) };
        let mut todo = vec![id];
        while let Some(i) = todo.pop() {
            if items[i].is_group() {
                todo.extend(items[i].children.iter().rev().copied());
                continue;
            }
            let Some(at) = items[i].layout else { continue };
            if at.offset >= base + prefix {
                continue;
            }
            let Ok(Kind::Number(n)) = l.kind_of(i) else { continue };
            if cobaltite_runtime::is_little(&n) != Some(false) {
                continue;
            }
            let place = format!(
                "not supported: {written}, as its length field of {prefix} bytes is in {}, a binary item of {} which is big-endian here, while \"Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)\" (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), and no manual tells whether the precompiler makes it COMP-5 without the option COMP5, while COMP5=YES does so with \"all COMP data items (if they are potential host variables)\" (Pro*COBOL Getting Started for Windows 10.2, 2-2); COMP-5, or MAKESYN \"COMP-5\" = \"COMP\" as Appendix F builds the programs (GUID-68A666E6), make it little-endian",
                items[i].name.as_deref().unwrap_or("FILLER"),
                if at.size == 1 { "1 byte".to_string() } else { format!("{} bytes", at.size) }
            );
            return match self.decide("USQ053", &place) {
                Err(text) => error(node, text),
                // USQ053 has no value, so no level accepts it: only a value added to the registry without code here.
                Ok(value) => error(node, format!("{place} (USQ053: the value {value} cannot be taken here, which is a defect of Cobaltite)")),
            };
        }
        Ok(())
    }

    /// The external datatype and parameters of an EXEC SQL VAR, or `None` if it has only
    /// CONVBUFSZ, which changes no conversion here.
    fn external_of_var(&self, s: &Rc<Tree>) -> Result<Option<VarType>> {
        let Some(datatype) = s.child_named("externalDataType") else {
            if let Some(cb) = s.child_named("varConvBuf") {
                self.var_number(&cb, "CONVBUFSZ")?;
                return Ok(None);
            }
            return unsupported(s);
        };
        let written = upper(&datatype).split_whitespace().collect::<Vec<_>>().join(" ");
        let kind = match written.as_str() {
            // With PICX=VARCHAR2 CHAR is VARCHAR2 (code 1), with PICX=CHARF it is CHAR (96) (4-37).
            "CHAR" if self.oracle.is_some_and(|o| o.picx == cobaltite_rules::oracle::Picx::Varchar2) => ExternalType::Varchar2,
            "CHAR" => ExternalType::Char,
            "CHARF" => ExternalType::CharF,
            "CHARZ" => ExternalType::CharZ,
            "DATE" => ExternalType::Date,
            "DECIMAL" => ExternalType::Decimal,
            "DISPLAY" => ExternalType::Display,
            "DISPLAY TRAILING" => ExternalType::DisplayTrailing,
            "FLOAT" => ExternalType::Float,
            "INTEGER" => ExternalType::Integer,
            "LONG" => ExternalType::Long,
            "LONG RAW" => ExternalType::LongRaw,
            "LONG VARCHAR" => ExternalType::LongVarchar,
            "LONG VARRAW" => ExternalType::LongVarraw,
            "NUMBER" => ExternalType::Number,
            "OVERPUNCH LEADING" => ExternalType::OverpunchLeading,
            "OVERPUNCH TRAILING" => ExternalType::OverpunchTrailing,
            "RAW" => ExternalType::Raw,
            "ROWID" => ExternalType::Rowid,
            "STRING" => ExternalType::String,
            "UNSIGNED" => ExternalType::Unsigned,
            "UNSIGNED DISPLAY" => ExternalType::UnsignedDisplay,
            "VARCHAR" => ExternalType::Varchar,
            "VARCHAR2" => ExternalType::Varchar2,
            "VARNUM" => ExternalType::Varnum,
            "VARRAW" => ExternalType::Varraw,
            // Of 23: what it takes and gives is in 4.1.2.24 and 5.4 of the Programmer's Guide 23.
            "BOOLEAN" => ExternalType::Boolean,
            _ => return unsupported(&datatype),
        };
        let (mut length, mut precision, mut scale) = (None, None, None);
        // Table 4-2 gives BOOLEAN no length (Pro*COBOL Programmer's Guide 23), nor does 5.4.
        if let (ExternalType::Boolean, Some(p)) = (kind, s.child_named("varTypeParameters")) {
            return error(&p, format!("not supported: BOOLEAN{}, as the Pro*COBOL Programmer's Guide 23 gives BOOLEAN of VAR no length (Table 4-2, 5.4)", text_of(&p).trim()));
        }
        if let Some(p) = s.child_named("varTypeParameters") {
            let inner = text_of(&p).trim().trim_start_matches('(').trim_end_matches(')').to_string();
            match inner.split_once(',') {
                Some((prec, sc)) => {
                    let num = |t: &str, what: &str| -> Result<i64> {
                        let t: String = t.chars().filter(|c| c.is_ascii_digit() || *c == '-' || *c == '+').collect();
                        t.parse::<i64>().map_err(|_| crate::Error { position: crate::syntax::position(&p), text: format!("not supported: {what}, which has to be an integer: {}", text_of(&p)) })
                    };
                    precision = Some(num(prec, "the precision of VAR")?);
                    scale = Some(num(sc, "the scale of VAR")?);
                }
                None => length = Some(self.var_number(&p, "the length of VAR")?),
            }
        }
        let conv_buffer = match s.child_named("varConvBuf") {
            Some(cb) => Some(self.var_number(&cb, "CONVBUFSZ")?),
            None => None,
        };
        let needs_ps = matches!(
            kind,
            ExternalType::Decimal
                | ExternalType::Display
                | ExternalType::DisplayTrailing
                | ExternalType::UnsignedDisplay
                | ExternalType::OverpunchLeading
                | ExternalType::OverpunchTrailing
        );
        if needs_ps {
            let (Some(p), Some(sc)) = (precision, scale) else {
                return error(s, format!("not supported: {}, as {} needs a precision and a scale (Pro*COBOL Programmer's Guide 10.2, Table 4-12 on 4-36)", text_of(s), kind.name()));
            };
            if !(1..=99).contains(&p) || !(-84..=99).contains(&sc) {
                return error(s, format!("not supported: {}, as its precision has to be from 1 to 99 and its scale from -84 to 99 (Pro*COBOL Programmer's Guide 10.2, 4-34)", text_of(s)));
            }
        } else if precision.is_some() || scale.is_some() {
            return error(s, format!("not supported: {}, as a precision and a scale are only for DECIMAL and DISPLAY (Pro*COBOL Programmer's Guide 10.2, 4-34)", text_of(s)));
        }
        if let Some(n) = length {
            let no_length = matches!(
                kind,
                ExternalType::Date
                    | ExternalType::Decimal
                    | ExternalType::Display
                    | ExternalType::DisplayTrailing
                    | ExternalType::Number
                    | ExternalType::OverpunchLeading
                    | ExternalType::OverpunchTrailing
                    | ExternalType::Rowid
                    | ExternalType::UnsignedDisplay
                    | ExternalType::Varnum
            );
            if no_length {
                return error(s, format!("not supported: {}, as {} has no length (Pro*COBOL Programmer's Guide 10.2, Table 4-12 on 4-36)", text_of(s), kind.name()));
            }
            if n == 0 {
                return error(s, format!("not supported: {}, as its length has to be more than 0", text_of(s)));
            }
            if kind == ExternalType::Float && !matches!(n, 4 | 8) {
                return error(s, format!("not supported: {}, as the length of FLOAT has to be 4 or 8 (Pro*COBOL Programmer's Guide 10.2, Table 4-12 on 4-36)", text_of(s)));
            }
        }
        // The order of the bytes of the length field is set by `declare_var`.
        Ok(Some(VarType { kind, length, precision, scale, conv_buffer, little_prefix: false }))
    }

    fn var_number(&self, node: &Rc<Tree>, what: &str) -> Result<u64> {
        let n = self.var_number_signed(node, what)?;
        u64::try_from(n).map_err(|_| crate::Error { position: crate::syntax::position(node), text: format!("not supported: {what}, which has to be more than 0: {}", text_of(node)) })
    }

    fn var_number_signed(&self, node: &Rc<Tree>, what: &str) -> Result<i64> {
        let text: String = text_of(node).chars().filter(|c| c.is_ascii_digit() || *c == '-' || *c == '+').collect();
        text.parse::<i64>().map_err(|_| crate::Error { position: crate::syntax::position(node), text: format!("not supported: {what}, which has to be an integer: {}", text_of(node)) })
    }

    fn item_is_national(&self, target: &Target) -> bool {
        let Some((_, l)) = self.around(target.program) else { return false };
        let Definition::Item(id) = target.definition else { return false };
        fn national(items: &[DataItem], id: ItemId) -> bool {
            let item = &items[id];
            item.national_group
                || item.usage == Usage::National
                || item.picture.as_ref().is_some_and(|p| p.is_national())
                || item.children.iter().any(|&c| national(items, c))
        }
        national(&l.program.items, id)
    }

    fn declare_arraylen(&mut self, s: &Rc<Tree>) -> Result<()> {
        if self.oracle.is_none() {
            return error(s, format!("not supported: {}, as ARRAYLEN is of Pro*COBOL", text_of(s)));
        }
        let names = s.children_named("bareHostParameterName");
        let [table_name, dim_name] = names.as_slice() else { return unsupported(s) };
        let (h_node, h_target) = self.host_item(table_name)?;
        let Definition::Item(hid) = h_target.definition else { unreachable!("is an item") };
        let Some((_, l)) = self.around(h_target.program) else {
            return crate::nested::elsewhere(&h_node);
        };
        if l.program.items[hid].occurs.is_none() {
            return error(&h_node, format!("not supported: {}, as ARRAYLEN is for a host table (Pro*COBOL Programmer's Guide 10.2, 6-12)", text_of(&table_name)));
        }
        let (d_node, d_target) = self.host_item(dim_name)?;
        let place = self.place_in(Some(d_target), &d_node, Vec::new(), Length::Sent)?;
        if !(matches!(&*place.kind, Kind::Number(n) if n.scale == 0) && place.size == 4) {
            return error(&d_node, format!("not supported: {}, as the dimension of ARRAYLEN has to be a 4-byte integer host variable (Pro*COBOL Programmer's Guide 10.2, 6-12)", text_of(dim_name)));
        }
        let execute = upper(s).split_whitespace().any(|w| w == "EXECUTE");
        self.arraylens.insert((h_target.program, hid), (d_target, d_node, execute));
        Ok(())
    }

    fn external_for(&self, program: ProgramId, id: ItemId) -> Option<VarType> {
        self.outwards().find_map(|l| l.sql_vars.get(&(program, id)).cloned())
    }

    fn arraylen_for(&self, program: ProgramId, id: ItemId) -> Option<(Target, Rc<Tree>, bool)> {
        self.outwards().find_map(|l| l.arraylens.get(&(program, id)).cloned())
    }

    /// The declarations can be anywhere in the program.
    pub fn declared_cursors(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "sourceUnit" => {}
                "execSQLStatement" => {
                    if let Some(d) = c.descendant(&["sqlStatement", "declareCursorStatement"]) {
                        match self.declared_cursor(&d) {
                            Ok(cursor) => {
                                // [MF] HOSTFD (HRCDRHCDIR8S): host variables of DECLARE CURSOR in a record area which is
                                // there only while the file is open are refused at lowering, unless all points accept
                                // them.
                                if let Query::Text { uses, .. } = &cursor.query {
                                    crate::hostfd::refuse_cursor(self, &cursor.name, &d, uses);
                                }
                                self.cursors.push(cursor);
                                self.declarations.push(d.clone());
                            }
                            Err(e) => self.fail(e),
                        }
                    }
                }
                _ => self.declared_cursors(&c),
            }
        }
    }

    /// Those of the other programs. The name of a cursor is known in all of what is
    /// precompiled together: for Db2 by "Scope of a cursor" in the SQL Reference, for
    /// Pro*COBOL by "DECLARE CURSOR" in the Programmer's Guide, and for HiRDB by the
    /// notes of DECLARE CURSOR in the SQL Reference.
    pub fn foreign_cursors(&mut self, model: &cobaltite_semantics::Model) {
        let mut current_of = Vec::new();
        for p in model.programs.iter().filter(|p| p.parent.is_none()) {
            names_of_current_of(&p.node, &mut current_of, self.cursor_case());
        }
        let own: Vec<String> = self.cursors.iter().map(|c| c.name.clone()).collect();
        let this = self.id;
        for (id, p) in model.programs.iter().enumerate().filter(|(id, _)| *id != this) {
            let mut all = Vec::new();
            declarations(&p.node, &mut all);
            for d in all {
                // What is wrong with it is told for its own program.
                let Ok(cursor) = self.foreign_cursor(&d) else { continue };
                if id < this && own.contains(&cursor.name) {
                    let again = own_declaration(&self.program.node, &cursor.name, self.cursor_case()).unwrap_or_else(|| d.clone());
                    let text = format!("the cursor {} is declared twice in this source", cursor.name);
                    self.fail(Error { position: crate::syntax::position(&again), text });
                }
                if !self.cursors.iter().any(|c| c.name == cursor.name) {
                    self.cursors.push(cursor);
                    self.declarations.push(d.clone());
                }
            }
        }
        for c in &mut self.cursors {
            c.current_of = current_of.contains(&c.name);
        }
        // CURRENT OF makes the cursor one FOR UPDATE (Pro*COBOL Programmer's Guide 10.2, 3-16), which WITH HOLD must not be (3-11). Told
        // once, for the program which declares it.
        if self.oracle.is_some() {
            let held: Vec<String> = self.cursors.iter().filter(|c| c.holds && c.current_of && own.contains(&c.name)).map(|c| c.name.clone()).collect();
            for name in held {
                let Some(d) = own_declaration(&self.program.node, &name, self.cursor_case()) else { continue };
                let text = format!("WITH HOLD of a cursor which CURRENT OF names: the precompiler adds FOR UPDATE to it (Pro*COBOL Programmer's Guide 10.2, 3-16), and the cursor {name} must not be declared for UPDATE (3-11, E-18)");
                self.fail(Error { position: crate::syntax::position(&d), text });
            }
        }
    }

    /// The columns of each cursor which a FETCH of the program puts into a locator of a LOB, for
    /// OPEN, which gets them from the database as locators (Pro*COBOL Programmer's Guide 10.2,
    /// 13-5). After the statements are lowered. And those which a FETCH puts into a PIC N host
    /// variable, which OPEN gets in the national character set, as Pro*COBOL defines the PIC N
    /// buffer with CHARSET_PICN=NCHAR_CHARSET, the default (Pro*COBOL Developer's Guide 26, 14.8.5;
    /// Programmer's Guide 12.2, 4-34). And those which a FETCH puts into a host variable of EXEC SQL
    /// VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, which OPEN gets as bytes (`Cursor::raws`).
    pub fn cursor_locators(&mut self) {
        fn mark(flags: &mut Vec<bool>, i: usize) {
            if flags.len() <= i {
                flags.resize(i + 1, false);
            }
            flags[i] = true;
        }
        for b in &self.blocks {
            for (o, _) in &b.operations {
                let Operation::Sql(s) = o else { continue };
                let SqlAction::Fetch { cursor, .. } = &s.action else { continue };
                let c = &mut self.cursors[*cursor];
                match s.rows.is_some() || s.into.iter().any(|h| h.occurs.is_some()) {
                    true => c.table_fetches = true,
                    false => c.row_fetches = true,
                }
                for (i, h) in s.into.iter().enumerate() {
                    if h.handle.is_some_and(|k| k.is_lob()) {
                        mark(&mut c.locators, i);
                    }
                    if h.external.is_none() && matches!(&h.value, HostValue::Item(p) if p.kind.is_national()) {
                        mark(&mut c.nationals, i);
                    }
                    if h.handle.is_none() && h.external.as_ref().is_some_and(|e| e.kind.is_raw()) {
                        mark(&mut c.raws, i);
                    }
                }
            }
        }
    }

    /// What its query uses is only there to tell that it uses something.
    fn foreign_cursor(&self, d: &Rc<Tree>) -> Result<Cursor> {
        let query = part(d, "queryExpression")?;
        let mut names = Vec::new();
        host_names(&query, &mut names);
        let one = |name| Host { name, value: HostValue::Item(self.return_code.clone()), indicator: None, occurs: None, external: None, arraylen: None, handle: None, binary: false, form: None, shares_indicator: false, way: HostWay::In };
        let query = match query.child_named("statementName") {
            Some(s) => Query::Prepared(upper(&s)),
            None => Query::Text { text: text_of(&query), substituted: None, uses: names.into_iter().map(one).collect() },
        };
        // A host variable of the other program cannot be used here: OPEN refuses it.
        let at = match (at_of(d), &query) {
            (Some(at), _) if at.has_child("databaseName") => Some(self.database(&at)?),
            (Some(at), _) => Some(SqlText::Host(one(text_of(&at)))),
            (None, Query::Prepared(name)) => self.prepared_at(name, d).unwrap_or_else(|_| Some(SqlText::Host(one(name.clone())))),
            (None, Query::Text { .. }) => None,
        };
        Ok(Cursor { is_foreign: true, at, ..cursor_of(d, query, self.cursor_case(), self.open_esql)? })
    }

    /// The database of AT, by its name or a host variable which has it.
    fn database(&self, at: &Rc<Tree>) -> Result<SqlText> {
        if let Some(name) = at.child_named("databaseName") {
            return Ok(SqlText::Literal(upper(&name)));
        }
        match self.host(&part(at, "hostParameterSpecification")?)?.as_slice() {
            [h] if h.occurs.is_none() => Ok(SqlText::Host(h.clone())),
            _ => error(at, format!("not supported: {}, as its host variable is not one item", text_of(at))),
        }
    }

    /// The database of the DECLARE STATEMENT of a prepared statement, which can be in any
    /// program of the source.
    fn prepared_at(&self, name: &str, used: &Rc<Tree>) -> Result<Option<SqlText>> {
        let Some((_, at, is_own)) = self.statements_at.iter().find(|(n, ..)| n == name) else { return Ok(None) };
        if !is_own && !at.has_child("databaseName") {
            let why = format!("as the statement {name} is declared in another program, at the database which a host variable of that program names");
            return error(used, format!("not supported: {}, {why}", text_of(used)));
        }
        self.database(at).map(Some)
    }

    /// The database at which a statement is executed.
    fn statement_at(&self, s: &Rc<Tree>, action: &SqlAction) -> Result<Option<SqlText>> {
        // OpenESQL has AT after FOR as well, in the statement (埋め込み SQL 文 of Visual COBOL 11.0).
        let own = at_of(s).or_else(|| s.child_named("atDatabase").filter(|_| self.open_esql.is_some()));
        // AT of GET NEXT RESULT SET can be left out, and then it is that of the DECLARE of the cursor (GET NEXT
        // RESULT SET of Visual COBOL 11.0); what another database there does is not told.
        if let (Some(at), SqlAction::NextResultSet { .. }) = (&own, action) {
            let why = "as the page tells only that without it the statement is at the database of the DECLARE of the cursor (Visual COBOL 11.0, GET NEXT RESULT SET)";
            return error(at, format!("not supported: {}, {why}", text_of(at)));
        }
        if let (Some(at), SqlAction::Open { .. } | SqlAction::Fetch { .. } | SqlAction::Close { .. }) = (&own, action) {
            return error(at, "OPEN, FETCH and CLOSE have no AT: a cursor is at the database of its DECLARE");
        }
        if let (Some(at), SqlAction::DescribeCursor { .. }) = (&own, action) {
            return error(at, "DESCRIBE CURSOR has no AT in its syntax (elf1742952514882): the cursor is at the database of its DECLARE");
        }
        let declared = match action {
            SqlAction::Prepare { name, .. } | SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } => self.prepared_at(name, s)?,
            _ => None,
        };
        match (own, declared) {
            (Some(at), Some(_)) => error(&at, format!("not supported: {}, as the statement is declared at a database as well", text_of(&at))),
            (Some(at), None) => self.database(&at).map(Some),
            (None, declared) => Ok(declared),
        }
    }

    /// The statements which DECLARE STATEMENT puts at a database, in all programs of the source.
    pub fn statements_at(&mut self, model: &cobaltite_semantics::Model) {
        for (id, p) in model.programs.iter().enumerate() {
            let mut all = Vec::new();
            declared_statements(&p.node, &mut all);
            for (name, at) in all {
                if self.statements_at.iter().any(|(n, ..)| *n == name) {
                    if id == self.id {
                        self.fail(Error { position: crate::syntax::position(&at), text: format!("the statement {name} is declared at a database twice") });
                    }
                    continue;
                }
                self.statements_at.push((name, at, id == self.id));
            }
        }
    }

    fn declared_cursor(&self, d: &Rc<Tree>) -> Result<Cursor> {
        let name = cursor_name(&*part(d, "cursorName")?, self.cursor_case());
        if self.cursors.iter().any(|c| c.name == name) {
            return error(d, format!("the cursor {name} is declared twice{}", if self.oracle.is_some() { " (Pro*COBOL Programmer's Guide 10.2, 5-10; only the first 31 characters of a name count, 5-9)" } else { "" }));
        }
        if self.oracle.is_some() && d.child_named("holdability").is_some_and(|h| upper(&h) == "WITH HOLD") && updatability(d) == Some(Some(true)) {
            return error(d, format!("WITH HOLD of a cursor FOR UPDATE: the cursor {name} must not be declared for UPDATE (Pro*COBOL Programmer's Guide 10.2, 3-11, E-18)"));
        }
        let query = part(d, "queryExpression")?;
        if let Some(clause) = query.child_named("preparedUpdatability").filter(|_| self.open_esql.is_none()) {
            return error(&clause, format!("not supported: {} of the cursor {name} of a prepared statement, as only OpenESQL has it there; elsewhere the text of the statement has it (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0)", text_of(&clause)));
        }
        let read_only = || d.child_named("cursorConcurrency").is_some_and(|c| ["READONLY", "FASTFORWARD"].contains(&upper(&c).split_whitespace().collect::<String>().as_str()));
        if let Some(clause) = query.child_named("preparedUpdatability").filter(|c| upper(c).contains("UPDATE") && read_only()) {
            return error(&clause, format!("not supported: {} of the cursor {name}, which is declared READ ONLY, as no page says which one wins (vrs1742952484075 of Visual COBOL 12.0)", text_of(&clause)));
        }
        let query = match query.child_named("statementName") {
            Some(s) => Query::Prepared(upper(&s)),
            None => {
                let (mut uses, mut into) = (Vec::new(), Vec::new());
                self.hosts(&query, false, &mut uses, &mut into)?;
                // Several queries of OpenESQL are one text, whose result sets after the first the
                // answer of OPEN has (GUID-F76DC9CA of Visual COBOL 11.0).
                let more = d.child_named("moreQueries");
                if let Some(more) = &more {
                    self.hosts(more, false, &mut uses, &mut into)?;
                }
                // The result of a stored procedure of OpenESQL, `:R = CALL P` and `EXECSP :R = P`, before the others, as in the text: the
                // uses of a cursor are in the order of its text, by which one item for the result and a parameter is told apart. CLOSE
                // gives it, as it does the parameters which come back (OPEN, HRDBRHESQL0L of Visual COBOL 11.0).
                if self.open_esql.is_some() && (query.has_child("callStatement") || query.has_child("execspStatement")) {
                    uses.splice(0..0, into);
                }
                if uses.iter().any(|h| h.occurs.is_some()) {
                    return error(d, format!("not supported: the cursor {name}, as it has tables"));
                }
                let text = match &more {
                    Some(more) => format!("{} {}", text_of(&query), text_of(more)),
                    None => text_of(&query),
                };
                let substituted = match (self.with_items(&query)?, more.as_ref().map(|m| self.with_items(m)).transpose()?.flatten(), &more) {
                    (None, None, _) => None,
                    (first, _, None) => first,
                    (first, second, Some(more)) => Some(format!("{} {}", first.unwrap_or_else(|| text_of(&query)), second.unwrap_or_else(|| text_of(more)))),
                };
                Query::Text { text, substituted, uses }
            }
        };
        let at = match (at_of(d), &query) {
            (Some(at), Query::Prepared(statement)) if self.prepared_at(statement, d)?.is_some() => {
                return error(&at, format!("not supported: {}, as the statement {statement} is declared at a database as well", text_of(&at)));
            }
            (Some(at), _) => Some(self.database(&at)?),
            (None, Query::Prepared(statement)) => self.prepared_at(statement, d)?,
            (None, Query::Text { .. }) => None,
        };
        Ok(Cursor { at, ..cursor_of(d, query, self.cursor_case(), self.open_esql)? })
    }

    // -- host variables ------------------------------------------------------

    /// Those of a block of PL/SQL, each once. All have a colon: a name without one is of PL/SQL.
    /// Which of them the block sets is only told by the description, as for CALL.
    fn block_hosts(&self, node: &Rc<Tree>, uses: &mut Vec<Host>) -> Result<()> {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            if !c.is_node_named("hostParameterSpecification") {
                self.block_hosts(&c, uses)?;
                continue;
            }
            for h in self.host(&c)? {
                if !uses.iter().any(|u| u.name == h.name) {
                    uses.push(h);
                }
            }
        }
        Ok(())
    }

    /// `is_target`: those in the node get a value.
    fn hosts(&self, node: &Rc<Tree>, is_target: bool, uses: &mut Vec<Host>, into: &mut Vec<Host>) -> Result<()> {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            match c.name().unwrap_or_default() {
                // The semantics resolve it only for Pro*COBOL.
                "bareHostParameterSpecification" if !self.is_resolved_bare(&c) => {
                    // Pro*COBOL takes such a name; the program has no such item.
                    if self.oracle.is_some() {
                        return error(&c, format!("{} is not an item", text_of(&c)));
                    }
                    let why = "as a host variable without its colon is one only for Pro*COBOL";
                    let what = if ["executeImmediateStatement", "prepareStatement"].iter().any(|n| node.is_node_named(n)) { text_of(&c) } else { format!("INTO {}", text_of(&c)) };
                    return error(&c, format!("not supported: {what}, {why}"));
                }
                "bareHostParameterSpecification" if self.oracle.is_some_and(|o| o.common_parser) => {
                    let why = "as with COMMON_PARSER=YES Pro*COBOL does not support variables without a colon (Pro*COBOL Programmer's Guide 11.2, 14-33)";
                    return error(&c, format!("not supported: {}, {why}", text_of(&c)));
                }
                "hostParameterSpecification" | "bareHostParameterSpecification" | "hostParameterName" => {
                    let all = self.host(&c)?;
                    // In `SET :A = :B` only the first one is set.
                    let is_first = || std::ptr::eq(&*nodes(node)[0], &*c);
                    let is_assigned = ["hostAssignment", "diagnosticsItem"].iter().any(|n| node.is_node_named(n)) && is_first();
                    if is_target || is_assigned { into.extend(all) } else { uses.extend(all) }
                }
                // See `number_in` and `descriptor`.
                "parameterList" if c.has_child("descriptorName") => {}
                "cursorVariable" | "fetchUsingDescriptor" | "fetchOrientation" | "rowsetClause" | "fetchFor" | "insertRows" | "arrayRows" | "executeRows" | "describeInto" | "prepareInto" | "describeOracle" => {}
                // The way of a parameter is that of each host variable in it, the items of a group too; "a host variable group" stands for
                // each of them in turn (iwu1742952492283 of Visual COBOL 12.0).
                "callArgument" | "execspArgument" => {
                    if c.has_child("argumentKeyword") {
                        self.no_group_for_one(&c, "the parameter which it is for has a name, and one name is for one parameter; write each item with the name of its parameter")?;
                    }
                    self.no_unread_way(node, &c)?;
                    let from = uses.len();
                    self.hosts(&c, is_target, uses, into)?;
                    // A word behind an expression, which only sends, says nothing of the host variables in it.
                    let is_host = argument_host(&c).is_some();
                    let way = match c.child_named("argumentMode").filter(|_| is_host).map(|m| upper(&m)).as_deref() {
                        Some("OUT" | "OUTPUT") => HostWay::Out,
                        Some("INOUT") => HostWay::InOut,
                        _ => HostWay::In,
                    };
                    uses[from..].iter_mut().for_each(|h| h.way = way);
                }
                "callResult" => {
                    self.no_group_for_one(&c, "the result of a stored procedure is one value; write the item which gets it")?;
                    let from = into.len();
                    self.hosts(&c, true, uses, into)?;
                    into[from..].iter_mut().for_each(|h| h.way = HostWay::Result);
                }
                "into" | "fetchInto" | "valuesInto" | "executeInto" | "returningInto" | "callInto" | "connectReturning" => self.hosts(&c, true, uses, into)?,
                _ => self.hosts(&c, is_target, uses, into)?,
            }
        }
        Ok(())
    }

    /// Refuses a word which is none of the ways of a parameter behind the host variable `argument` of the call `call` of OpenESQL, which
    /// would go as IN without a word. CURSOR is one of the words of CALL, for Oracle (cdz1742952471651 of Visual COBOL 12.0, "the same as
    /// ... in static SQL"); no page has it behind a parameter of EXECSP.
    fn no_unread_way(&self, call: &Rc<Tree>, argument: &Rc<Tree>) -> Result<()> {
        let Some(host) = argument_host(argument).filter(|_| self.open_esql.is_some()) else { return Ok(()) };
        // What stands behind the last parameter of EXECSP, or of a CALL without parentheses, is not read as a part of it.
        let is_open = call.is_node_named("execspStatement") || !cobaltite_semantics::sql_calls_without_parentheses(call).is_empty();
        let is_last = is_open && nodes(call).iter().rfind(|n| n.name() == argument.name()).is_some_and(|n| Rc::ptr_eq(n, argument));
        let unread = argument.child_named("unknown").or_else(|| call.child_named("unknown").filter(|_| is_last));
        let word = unread.map(|u| text_of(&u).trim().to_string()).unwrap_or_default();
        let words = upper(argument.child_named("argumentMode").as_ref().unwrap_or(argument));
        match word.to_uppercase().as_str() {
            "" => Ok(()),
            "CURSOR" if call.is_node_named("callStatement") && !argument.has_child("argumentMode") => Ok(()),
            _ => error(argument, format!(
                "not supported: {word} behind {} in {}, as the words there are {}; correct it, or leave it out",
                if argument.has_child("argumentMode") { format!("{} {words}", text_of(&host)) } else { text_of(&host) },
                text_of(call),
                match call.is_node_named("callStatement") {
                    true => "IN, INPUT, INOUT, OUT, OUTPUT (iaq1742951816041 of Visual COBOL 12.0) and CURSOR (cdz1742952471651), one of them",
                    false => "IN, INPUT, INOUT, OUT and OUTPUT, one of them (dbesql.htm of Net Express 5.1)",
                }
            )),
        }
    }

    /// Refuses a group of several items below `s` where OpenESQL has one host variable: a parameter with its name, or the result of a call
    /// (CALL, iaq1742951816041, EXECSP, gmc1742952483983, of Visual COBOL 12.0), as a group is "each of these variables in turn"
    /// (iwu1742952492283).
    fn no_group_for_one(&self, s: &Rc<Tree>, why: &str) -> Result<()> {
        if self.open_esql.is_none() {
            return Ok(());
        }
        for spec in nodes_named(s, "hostParameterSpecification") {
            if self.items_of_group(&spec)?.is_some_and(|items| items.contains(", ")) {
                return error(&spec, format!("not supported: the group {} in {}, as a group stands for each of its items in turn (iwu1742952492283 of Visual COBOL 12.0), and {why}", host_name(&spec), text_of(s)));
            }
        }
        Ok(())
    }

    /// The host variable of a handle of Pro*COBOL, and what it is a handle of, which the
    /// statement must allow (E-7, E-14, E-15, E-37, 13-6, 13-8).
    fn handle(&self, s: &Rc<Tree>, spec: &Rc<Tree>, allowed: Handles) -> Result<(Host, HandleKind)> {
        let Some(name) = spec.child_named("hostParameterName") else { return unsupported(spec) };
        if spec.has_child("indicator") {
            return error(spec, format!("{} cannot have an indicator", text_of(spec)));
        }
        let (_, item) = self.host_item(&name)?;
        let pseudo = match (item.definition, self.around(item.program)) {
            (Definition::Item(id), Some((_, l))) => l.program.items[id].usage.sql_pseudo(),
            _ => None,
        };
        let kind = handle_kind(pseudo);
        let (fits, what, pages) = match allowed {
            Handles::Context => (kind == Some(HandleKind::Context), "SQL-CONTEXT", "E-14, E-15"),
            Handles::Allocated => (
                kind.is_some_and(|k| k != HandleKind::Context),
                "SQL-CURSOR, SQL-ROWID, SQL-BLOB, SQL-CLOB, SQL-NCLOB or SQL-BFILE",
                "E-7, E-37, 13-6",
            ),
            Handles::Locator => (kind.is_some_and(HandleKind::is_lob), "SQL-BLOB, SQL-CLOB, SQL-NCLOB or SQL-BFILE", "13-5, 13-7"),
        };
        let Some(kind) = kind.filter(|_| fits) else {
            let text = format!("{} needs a host variable of type {what}, which {} is not (Pro*COBOL Programmer's Guide 10.2, {pages})", text_of(s), text_of(spec));
            return error(spec, text);
        };
        let mut all = self.host(spec)?;
        match (all.pop(), all.is_empty()) {
            (Some(h), true) if h.occurs.is_none() || allowed == Handles::Allocated => Ok((h, kind)),
            _ => error(spec, format!("not supported: {}, as {} is not one item", text_of(s), text_of(spec))),
        }
    }

    /// A statement of LOBs (13-8 to 13-19): its host variables, each for what it is by its
    /// place. The locators are of a pseudotype of LOBs, the amounts, offsets and lengths are
    /// integers (13-7), and only those of DESCRIBE have indicators (13-8, 13-18).
    fn lob(&self, s: &Rc<Tree>) -> Result<LobStatement<Place>> {
        let Some(form) = s.children().into_iter().find(|c| c.is_node()) else { return unsupported(s) };
        let words: Vec<String> = parts(&form).into_iter().filter_map(|p| if let Part::Word(w) = p { Some(w) } else { None }).collect();
        let has = |w: &str| words.iter().any(|x| x == w);
        let piece = || match () {
            _ if has("FIRST") => LobPiece::First,
            _ if has("NEXT") => LobPiece::Next,
            _ if has("LAST") => LobPiece::Last,
            _ => LobPiece::One,
        };
        use LobRole::*;
        let (verb, order): (LobVerb, &[LobRole]) = match form.name().unwrap_or_default() {
            "lobAppend" => (LobVerb::Append, &[Source, Target]),
            "lobAssign" => (LobVerb::Assign, &[Source, Target]),
            "lobClose" => (LobVerb::Close, &[Source]),
            "lobCopy" => (LobVerb::Copy, &[Amount, Source, Target]),
            "lobCreateTemporary" => (LobVerb::CreateTemporary, &[Source]),
            "lobDescribe" => (LobVerb::Describe, &[Source]),
            "lobDisableBuffering" => (LobVerb::DisableBuffering, &[Source]),
            "lobEnableBuffering" => (LobVerb::EnableBuffering, &[Source]),
            "lobErase" => (LobVerb::Erase, &[Amount, Source]),
            "lobFileCloseAll" => (LobVerb::FileCloseAll, &[]),
            "lobFileSet" => (LobVerb::FileSet, &[Target, Directory, Filename]),
            "lobFlushBuffer" => (LobVerb::FlushBuffer, &[Source]),
            "lobFreeTemporary" => (LobVerb::FreeTemporary, &[Source]),
            "lobLoad" => (LobVerb::Load, &[Amount, Source, Target]),
            "lobOpen" => (LobVerb::Open { write: has("WRITE") }, &[Source]),
            "lobRead" => (LobVerb::Read, &[Amount, Source, Buffer]),
            "lobTrim" => (LobVerb::Trim, &[Source, Length]),
            "lobWrite" => (LobVerb::Write { append: has("APPEND"), piece: piece() }, &[Amount, Buffer, Target]),
            _ => return unsupported(&form),
        };
        let mut hosts = Vec::new();
        let mut attributes = Vec::new();
        let mut next = order.iter();
        for c in form.children().into_iter().filter(|c| c.is_node()) {
            let role = match c.name().unwrap_or_default() {
                "lobAttribute" => {
                    attributes.push(match upper(&c).as_str() {
                        "CHUNKSIZE" => LobAttribute::ChunkSize,
                        "DIRECTORY" => LobAttribute::Directory,
                        "FILEEXISTS" => LobAttribute::FileExists,
                        "FILENAME" => LobAttribute::FileName,
                        "ISOPEN" => LobAttribute::IsOpen,
                        "ISTEMPORARY" => LobAttribute::IsTemporary,
                        "LENGTH" => LobAttribute::Length,
                        _ => return unsupported(&c),
                    });
                    continue;
                }
                "lobOut" => Into,
                // AT after the source is its offset, else that of the target.
                "lobAt" if hosts.last().is_some_and(|(r, _)| *r == Source) => SourceAt,
                "lobAt" => TargetAt,
                "lobLength" => Length,
                "lobIn" | "lobInOut" => match next.next() {
                    Some(r) => *r,
                    None => return unsupported(&c),
                },
                _ => return unsupported(&c),
            };
            let Some(spec) = c.child_named("hostParameterSpecification") else { return unsupported(&c) };
            if role != Into && spec.has_child("indicator") {
                return error(&spec, format!("{} cannot have an indicator, as only DESCRIBE has them (Pro*COBOL Programmer's Guide 10.2, 13-8)", text_of(&spec)));
            }
            let host = match role {
                Source | Target => self.handle(s, &spec, Handles::Locator)?.0,
                _ => {
                    let mut all = self.host(&spec)?;
                    match (all.pop(), all.is_empty()) {
                        (Some(h), true) if h.occurs.is_none() => h,
                        _ => return error(&spec, format!("not supported: {}, as {} is not one item", text_of(s), text_of(&spec))),
                    }
                }
            };
            let is_integer = |h: &Host| matches!(&h.value, HostValue::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.scale == 0));
            let is_text = |h: &Host| match &h.value {
                HostValue::Varying { .. } => true,
                HostValue::Item(p) => matches!(&*p.kind, Kind::Text),
            };
            let fits = match role {
                Amount | SourceAt | TargetAt | Length => is_integer(&host),
                Buffer | Directory | Filename => is_text(&host),
                _ => true,
            };
            if !fits {
                let what = if is_text(&host) || matches!(role, Buffer | Directory | Filename) { "a text, PIC X or VARCHAR" } else { "an integer, as PIC S9(9) COMP" };
                return error(&spec, format!("not supported: {}, as {} is not {what} (Pro*COBOL Programmer's Guide 10.2, 13-7, 13-15)", text_of(s), text_of(&spec)));
            }
            hosts.push((role, host));
        }
        if next.next().is_some() {
            return unsupported(&form);
        }
        if let LobVerb::Write { append: true, .. } = verb {
            if hosts.iter().any(|(r, _)| *r == TargetAt) {
                return error(s, format!("{} has an offset with APPEND, which is an error (Pro*COBOL Programmer's Guide 10.2, 13-17)", text_of(s)));
            }
        }
        // DESCRIBE puts numbers into integers, and DIRECTORY and FILENAME into texts (Table 13-3).
        let into: Vec<&Host> = hosts.iter().filter(|(r, _)| *r == Into).map(|(_, h)| h).collect();
        if into.len() != attributes.len() {
            return error(s, format!("not supported: {}, as it has {} attributes, but {} host variables", text_of(s), attributes.len(), into.len()));
        }
        for (a, h) in attributes.iter().zip(&into) {
            let is_text = matches!(a, LobAttribute::Directory | LobAttribute::FileName);
            let fits = match &h.value {
                HostValue::Varying { .. } => is_text,
                HostValue::Item(p) => if is_text { matches!(&*p.kind, Kind::Text) } else { matches!(&*p.kind, Kind::Number(n) if n.scale == 0) },
            };
            if !fits {
                let what = if is_text { "a text, PIC X or VARCHAR" } else { "an integer, as PIC S9(9) COMP" };
                return error(s, format!("not supported: {}, as {} is not {what} (Pro*COBOL Programmer's Guide 10.2, Table 13-3)", text_of(s), h.name));
            }
        }
        Ok(LobStatement { verb, hosts, attributes })
    }

    fn is_resolved_bare(&self, spec: &Rc<Tree>) -> bool {
        let name = spec.child_named("bareHostParameterName").and_then(|n| n.children_named("identifier").pop());
        name.is_some_and(|n| self.outcome(&n).is_some())
    }

    /// The item of a `hostParameterName`, and its name without the groups.
    fn host_item(&self, name: &Rc<Tree>) -> Result<(Rc<Tree>, Target)> {
        // `:GROUP.ITEM`
        let Some(node) = name.children_named("identifier").pop() else { return unsupported(name) };
        match self.resolved(&node)? {
            Some(t @ Target { definition: Definition::Item(_), .. }) => Ok((node, t)),
            _ => error(name, format!("{} is not an item", text_of(name))),
        }
    }

    /// If an item is a VARCHAR. `is_table`: it is in a table, and the first one is meant.
    fn varchar(&self, name: &Rc<Tree>, item: Target, is_table: bool) -> Result<Option<HostValue>> {
        let Definition::Item(id) = item.definition else { return Ok(None) };
        let Some((_, l)) = self.around(item.program) else { return Ok(None) };
        let items = &l.program.items;
        // SQL TYPE IS ROWID of DB2 ECM makes a length item and the text too, "Valid for DB2 ECM but only for DB2 for z/OS
        // servers", which are not run here; with OpenESQL its declaration is refused (`DataBuilder::sql_type`) (ROWID SQL Type, rno1742952542912, and ROWID Data Type, eqd1742952542107, of Visual COBOL 12.0).
        if sql_type_of(&items[id].node).as_deref() == Some("ROWID") {
            return error(name, format!("not supported: {}, which is SQL TYPE IS ROWID, as it is for DB2 ECM with servers of DB2 for z/OS only (rno1742952542912, eqd1742952542107 of Visual COBOL 12.0)", text_of(name)));
        }
        // SQL TYPE IS VARBINARY(n) and LONG-VARBINARY(n) of OpenESQL make a length item and the data, and VARBINARY a
        // redefinition of the data besides (GUID-B5BE97B5, GUID-03F56450 of Visual COBOL 11.0): a VARCHAR of bytes,
        // whose host variable is `binary` (`is_sql_binary`).
        // LONG-VARCHAR(n) makes a length item and the text (nlr1742952543465 of Visual COBOL 12.0).
        let own: Vec<ItemId> = items[id].children.iter().copied().filter(|&c| items[c].redefines.is_none()).collect();
        let is_varying = is_sql_binary(&items[id].node) || sql_type_of(&items[id].node).as_deref() == Some("LONG-VARCHAR");
        if let (&[length, text], true) = (&own[..], is_varying && own.iter().all(|&c| items[c].node.is_node_named("usageClause"))) {
            let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..item }), name, first(is_table), Length::Sent);
            return Ok(Some(HostValue::Varying { length: place(length)?, text: place(text)? }));
        }
        let &[length, text] = &items[id].children[..] else { return Ok(None) };
        // PIC X(n) VARYING of Pro*COBOL makes them at level 05 under an item of level 01 or 77 (G 4-21).
        // The implicit form of two items at level 49 is a VARCHAR only with VARCHAR=YES, or for
        // another precompiler than Pro*COBOL (G 4-21, 14-31).
        let varying_clause = items[length].is_varying_part() && items[text].is_varying_part();
        let implicit = items[length].level == 49
            && items[text].level == 49
            && items[id].level <= 48
            && (self.oracle.is_none() || self.oracle.is_some_and(|o| o.varchar));
        if !varying_clause && !implicit {
            return Ok(None);
        }
        let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..item }), name, first(is_table), Length::Sent);
        let (length, text) = (place(length)?, place(text)?);
        match (&*length.kind, &*text.kind) {
            (Kind::Number(n), Kind::Text) if n.scale == 0 => Ok(Some(HostValue::Varying { length, text })),
            // With a type of EXEC SQL VAR it is not yet done: the releases up to 11.2 refuse the text of the VARCHAR only (PCB-00214).
            (Kind::Number(n), k) if n.scale == 0 && self.is_varchar_text(k) && self.external_for(item.program, id).is_none() => Ok(Some(HostValue::Varying { length, text })),
            (Kind::Number(_), k) if k.is_national() || matches!(k, Kind::Dbcs(..)) => {
                error(name, format!("not supported: {}, as a VARCHAR of PIC N or PIC G (Pro*COBOL Programmer's Guide 10.2, 4-21)", text_of(name)))
            }
            _ => unsupported(name),
        }
    }

    /// Whether an item of this kind is the text of a VARCHAR: for Pro*COBOL with JUSTIFIED too, from release 12.1 on (release notes of 12.1,
    /// bug 9266470); the analysis refuses it before (PCB-00214).
    fn is_varchar_text(&self, kind: &Kind) -> bool {
        matches!(kind, Kind::Text) || self.oracle.is_some() && matches!(kind, Kind::RightText)
    }

    /// Whether Pro*COBOL takes a group as a host variable, by the items in it: it is in no table and has no group in it but a VARCHAR, and a
    /// table of groups has no table either (Programmer's Guide 10.2, 4-17, 7-16).
    fn is_whole_host(&self, name: &Rc<Tree>, group: Target) -> bool {
        let Definition::Item(id) = group.definition else { return false };
        let Some((_, l)) = self.around(group.program) else { return false };
        let items = &l.program.items;
        if std::iter::successors(items[id].parent, |&i| items[i].parent).any(|i| items[i].occurs.is_some()) {
            return false;
        }
        let is_table = items[id].occurs.is_some();
        let is_one_value = |c: ItemId| {
            let is_in_table = is_table || items[c].occurs.is_some();
            !items[c].is_group() || self.external_for(group.program, c).is_some() || matches!(self.varchar(name, Target { definition: Definition::Item(c), ..group }, is_in_table), Ok(Some(_)))
        };
        items[id].children.iter().filter(|&&c| items[c].redefines.is_none()).all(|&c| !(is_table && items[c].occurs.is_some()) && is_one_value(c))
    }

    /// The host variables which a `hostParameterSpecification` stands for. There
    /// are several if it is a group: a host structure.
    fn host(&self, spec: &Rc<Tree>) -> Result<Vec<Host>> {
        let name = match spec.name() {
            Some("hostParameterName") => spec.clone(),
            Some("bareHostParameterSpecification") => part(spec, "bareHostParameterName")?,
            _ => part(spec, "hostParameterName")?,
        };
        let (node, target) = self.host_item(&name)?;
        let Definition::Item(main_id) = target.definition else { unreachable!("is an item") };
        let (_, main_l) = self.around(target.program).expect("it is this one or around it");
        let main_is_group = main_l.program.items[main_id].is_group();
        let main_is_table = main_l.program.items[main_id].occurs.is_some();
        if self.oracle.is_some() {
            let items = &main_l.program.items;
            let table = std::iter::successors(items[main_id].parent, |&i| items[i].parent).find(|&i| items[i].occurs.is_some());
            if let Some(id) = table {
                let table = items[id].name.as_deref().unwrap_or("FILLER");
                let why = match self.is_whole_host(&node, Target { definition: Definition::Item(id), ..target }) {
                    true => format!("and a table of groups is a host variable only as a whole (Pro*COBOL Programmer's Guide 10.2, 7-16); write :{table}, or use a table for each item"),
                    false => "which has a table or a group in it, or is in a table, and so is no host variable either (Pro*COBOL Programmer's Guide 10.2, 7-16); MOVE its elements to a table which is in no other, and use that".into(),
                };
                return error(spec, format!("not allowed: {}, as it is an item of the table {table}, {why}", host_name(spec)));
            }
        }
        let out = self.expanded(spec, &node, target, &host_name(spec))?;
        // A group which stands for its items, and is no VARCHAR or the like.
        let is_plain_group = self.oracle.is_some() && out.first().is_some_and(|e| e.of_group);
        if is_plain_group {
            self.group_allowed(spec, &out, main_is_table)?;
        }
        let Some(indicator) = spec.child_named("indicator") else {
            return Ok(out.into_iter().map(|e| Host { name: e.name, value: e.value, indicator: None, occurs: e.occurs, external: e.external, arraylen: e.arraylen, handle: e.handle, binary: e.binary, form: e.form, shares_indicator: false, way: HostWay::In }).collect());
        };
        let (node, target) = self.host_item(&part(&indicator, "hostParameterName")?)?;
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let (_, ind_l) = self.around(target.program).expect("it is this one or around it");
        let ind_is_group = ind_l.program.items[id].is_group();
        let ind_is_table = ind_l.program.items[id].occurs.is_some();
        if is_plain_group && !ind_is_group && (!ind_is_table || !main_is_table && out.iter().any(|e| e.occurs.is_some())) {
            let why = match ind_is_table {
                false => "the indicator of a group is a group or a table of indicators, not one item (Pro*COBOL Programmer's Guide 10.2, 4-20)",
                true => "the indicator of a group with tables is a group of indicator tables, not one table (Pro*COBOL Programmer's Guide 10.2, 7-4)",
            };
            return error(spec, format!("not allowed: {}, as {why}", text_of(spec)));
        }
        // An indicator is a 2-byte integer, "explicitly declared as PIC S9(4) COMP" (G 4-18; PCB-00229).
        let is_of_oracle = self.oracle.is_some();
        let checked = |place: Place| match &*place.kind {
            Kind::Number(n) if n.scale == 0 && n.signed && (!is_of_oracle || place.size == 2 && cobaltite_runtime::is_little(n).is_some()) => Ok(place),
            _ if is_of_oracle => {
                error(&indicator, format!("not allowed: {} cannot be an indicator, as one is a signed integer of 2 bytes, PIC S9(4) COMP (Pro*COBOL Programmer's Guide 10.2, 4-18)", place.name))
            }
            _ => error(&indicator, format!("{} cannot be an indicator", place.name)),
        };
        let host_of = |e: Expanded, indicator: Option<Place>| Host {
            name: e.name,
            value: e.value,
            indicator,
            occurs: e.occurs,
            external: e.external,
            arraylen: e.arraylen,
            handle: e.handle,
            binary: e.binary,
            form: e.form,
            shares_indicator: false,
            way: HostWay::In,
        };
        if main_is_group && ind_is_group {
            // A group of indicators for a group, whose nullable fields are the first ones
            // (Pro*COBOL Programmer's Guide 10.2, 4-20, 7-15).
            let all = self.expanded(&indicator, &node, target, &host_name(&indicator))?;
            if all.len() > out.len() {
                let (text, n, m) = (text_of(spec), out.len(), all.len());
                return error(spec, format!("not supported: {text}, as it has {n} host variables, but {m} indicators"));
            }
            let mut inds = Vec::with_capacity(all.len());
            for ind in all {
                let HostValue::Item(p) = ind.value else {
                    return error(spec, format!("not supported: {}, as its indicator {} is not one item", text_of(spec), ind.name));
                };
                inds.push((checked(p)?, ind.occurs));
            }
            return out
                .into_iter()
                .enumerate()
                .map(|(i, e)| match inds.get(i) {
                    Some((p, occ)) if e.occurs.is_some() == occ.is_some() && e.occurs <= *occ => Ok(host_of(e, Some(p.clone()))),
                    Some(_) => error(spec, format!("{} must be a table of indicators which is as long as {}", host_name(&indicator), e.name)),
                    None => Ok(host_of(e, None)),
                })
                .collect();
        }
        if main_is_group && main_is_table && ind_is_table && !ind_is_group {
            // One elementary indicator table for a table of groups (G 7-15).
            let all = self.expanded(&indicator, &node, target, &host_name(&indicator))?;
            let [ind] = all.as_slice() else {
                return error(&indicator, format!("not supported: {}, as it is not one elementary indicator table", text_of(&indicator)));
            };
            let HostValue::Item(p) = &ind.value else { return error(&indicator, format!("{} is not an indicator", text_of(&indicator))) };
            let place = checked(p.clone())?;
            let occ = ind.occurs;
            let is_of_columns = out.len() > 1;
            return out
                .into_iter()
                .map(|e| {
                    if e.occurs.is_some() && e.occurs <= occ {
                        Ok(Host { shares_indicator: is_of_oracle && is_of_columns, ..host_of(e, Some(place.clone())) })
                    } else {
                        error(spec, format!("{} must be a table of indicators which is as long as {}", host_name(&indicator), e.name))
                    }
                })
                .collect();
        }
        // Tables have tables of indicators, in the same order.
        if out.iter().any(|o| o.occurs.is_some()) {
            let all = self.expanded(&indicator, &node, target, &host_name(&indicator))?;
            if all.len() != out.len() {
                let (text, n, m) = (text_of(spec), out.len(), all.len());
                return error(spec, format!("not supported: {text}, as it has {n} host variables, but {m} indicators"));
            }
            let one = |(main, ind): (Expanded, Expanded)| match ind.value {
                HostValue::Item(p) if main.occurs.is_some() == ind.occurs.is_some() && main.occurs <= ind.occurs => Ok(host_of(main, Some(checked(p)?))),
                _ => error(spec, format!("{} must be a table of indicators which is as long as {}", ind.name, main.name)),
            };
            return out.into_iter().zip(all).map(one).collect();
        }
        let is_table = ind_l.program.items[id].occurs.is_some();
        let one = |(i, e): (usize, Expanded)| {
            let subscripts = if is_table { vec![Expression::Number(Decimal::new(i as i128 + 1, 0))] } else { Vec::new() };
            let place = self.place_in(Some(target), &node, subscripts, Length::Sent)?;
            // Only the first ones have an indicator if the table is shorter.
            let has_one = if is_table { place.subscripts.iter().all(|s| (i as u64) < s.max) } else { i == 0 };
            Ok(host_of(e, if has_one { Some(checked(place)?) } else { None }))
        };
        out.into_iter().enumerate().map(one).collect()
    }

    /// A group which EXEC SQL VAR makes a VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW, whose first item is
    /// the length field, a binary item of its `prefix` bytes in the order of the machine, as SQLLIB reads it (19c,
    /// F.1.2, GUID-5EBBE48C), and the second the string (G 4-35). Any other group is the point USQ054.
    fn varying_var(&self, name: &Rc<Tree>, item: Target, id: ItemId, is_table: bool, prefix: usize) -> Result<Option<HostValue>> {
        let Some((_, l)) = self.around(item.program) else { return Ok(None) };
        let items = &l.program.items;
        let &[length, text] = &items[id].children[..] else { return Ok(None) };
        if items[length].is_group() || items[text].is_group() || items[length].redefines.is_some() || items[text].redefines.is_some() {
            return Ok(None);
        }
        let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..item }), name, first(is_table), Length::Sent);
        let (length, text) = (place(length)?, place(text)?);
        match (&*length.kind, &*text.kind) {
            (Kind::Number(n), Kind::Text) if n.scale == 0 && length.size == prefix && cobaltite_runtime::is_little(n) == Some(self.rules.is_little_endian) => {
                Ok(Some(HostValue::Varying { length, text }))
            }
            _ => Ok(None),
        }
    }

    /// The name and the place of a host variable, or of those in a structure, and how
    /// often there is each of them if it is a table.
    fn expanded(&self, spec: &Rc<Tree>, node: &Rc<Tree>, target: Target, written: &str) -> Result<Vec<Expanded>> {
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let (_, l) = self.around(target.program).expect("it is this one or around it");
        let items = &l.program.items;
        // [MF] A host variable which is an external floating-point item, or a group or table with one, is refused for every
        // precompiler, before a Host is built (slice 2).
        {
            let host_is_table = items[id].occurs.is_some();
            let mut stack = vec![id];
            while let Some(i) = stack.pop() {
                if items[i].picture.as_ref().is_some_and(|p| p.category == Category::ExternalFloat) {
                    let name = items[i].name.clone().unwrap_or_else(|| "FILLER".to_string());
                    let is_table = host_is_table || items[i].occurs.is_some();
                    let place = self.place_in(Some(Target { definition: Definition::Item(i), ..target }), node, first(is_table), Length::Sent)?;
                    external_float_host(&name, &place, spec)?;
                }
                stack.extend(items[i].children.iter().copied().filter(|&c| items[c].redefines.is_none()));
            }
        }
        let occurs = |i: ItemId| match items[i].occurs {
            Some(o) if o.variable => error(spec, format!("not supported: {written}, as it is a table of variable length")),
            Some(_) => Ok(l.tables(i)?.last().map(|t| t.2)),
            None => Ok(None),
        };
        let value = |i: ItemId, is_table: bool| -> Result<Option<HostValue>> {
            let target = Target { definition: Definition::Item(i), ..target };
            // TIMESTAMP is one of "OpenESQL and DB2 ECM" (ymh1742952528027, goy1742952541121): without OpenESQL a plain PIC X(29).
            let kind = sql_type_of(&items[i].node).unwrap_or_default();
            if self.open_esql.is_none() && kind != "TIMESTAMP" && sql_form_kind(&items[i].node).is_some() {
                return error(spec, format!("not supported: {written}, which is SQL TYPE IS {kind}, as that is a type of OpenESQL, the precompiler sql = \"openesql\" (SQL Data Types, uie1742952528511 of Visual COBOL 12.0)"));
            }
            if let Some(e) = self.external_for(target.program, i) {
                if items[i].is_group() {
                    if let Some(prefix) = e.kind.varying() {
                        if let Some(v) = self.varying_var(node, target, i, is_table, prefix)? {
                            return Ok(Some(v));
                        }
                        // Any other shape: the guides give only a length item and a text (G 4-35; 19c, 4.1.2.11,
                        // 4.1.2.19), not how SQLLIB takes another group, which is the point USQ054. `raw-bytes`
                        // takes the group as its bytes, the length field in the order of the machine
                        // (`External::little_prefix`).
                        let place = format!(
                            "not supported: {written}, as VAR gives it {}, and it is not a group of a binary length item of {prefix} bytes in the order of the bytes of the machine and the text (Pro*COBOL Programmer's Guide 10.2, 4-35; 19c, 4.1.2.11, GUID-98DB158D, and 4.1.2.19, GUID-967EC0BE), which the guides do not tell how SQLLIB takes",
                            e.kind.name()
                        );
                        return match self.decide("USQ054", &place) {
                            Ok(_) => Ok(Some(HostValue::Item(self.place_in(Some(target), node, first(is_table), Length::Sent)?))),
                            Err(text) => error(node, text),
                        };
                    }
                    if let Some(v) = self.varchar(node, target, is_table)? {
                        return Ok(Some(v));
                    }
                    // The group as it is: VAR gives its bytes their external datatype.
                    return Ok(Some(HostValue::Item(self.place_in(Some(target), node, first(is_table), Length::Sent)?)));
                }
            }
            match self.varchar(node, target, is_table)? {
                Some(v) => Ok(Some(v)),
                // DATE-RECORD and the other records are one host variable, whose items the precompiler makes.
                None if items[i].is_group() && self.sql_form(&items[i].node).is_some_and(|f| f.kind.is_record()) => {
                    Ok(Some(HostValue::Item(self.place_in(Some(target), node, first(is_table), Length::Sent)?)))
                }
                None if items[i].is_group() => Ok(None),
                None => {
                    let place = self.place_in(Some(target), node, first(is_table), Length::Sent)?;
                    // The binary items of Micro Focus with 19 to 38 digits, or X(9) to X(16), are no integer of a database.
                    // VAR can give their bytes another datatype of Oracle, such as RAW.
                    let is_binary = matches!(&*place.kind, Kind::Number(n) if n.repr == Repr::Binary || n.holds_bytes());
                    let why = match self.external_for(target.program, i).map(|e| e.kind) {
                        _ if self.open_esql.is_some() => Some("as the largest integer of OpenESQL, BIGINT, has 8 bytes (BKDBDBDTYPS008 of Enterprise Developer 2.2 Update 2 to 11.0)"),
                        _ if self.oracle.is_none() && self.hirdb => Some("as the SQL is that of HiRDB, for which no manual at hand gives an integer of more than 8 bytes (its UAP Development Guide could not be read)"),
                        _ if self.oracle.is_none() => Some("as none of the precompilers it can be for takes an integer of more than 8 bytes: Db2 (Db2 12 Application Programming and SQL Guide SC27-8845-02, p. 328), OpenESQL (BKDBDBDTYPS008 of Enterprise Developer) and Pro*COBOL (Programmer's Guide 10.2, 4-5)"),
                        None | Some(ExternalType::Integer) => Some("as the INTEGER datatype, which binary items have, is of 2, 4 or 8 bytes (Pro*COBOL Programmer's Guide 10.2, 4-5; 19c, 4.1.2.8)"),
                        Some(ExternalType::Unsigned) => Some("as VAR gives it UNSIGNED, an integer of 2 or 4 bytes (Programmer's Guide to the Oracle Precompilers 1.8, chapter 3)"),
                        Some(_) => None,
                    };
                    if let Some(why) = no_host_variable(&items[i], &place.kind).filter(|_| self.oracle.is_some()) {
                        return error(spec, format!("not allowed: {written}{}, {why}", if i == id { String::new() } else { format!(" with {}", items[i].name.as_deref().unwrap_or("FILLER")) }));
                    }
                    if let Some(why) = why.filter(|_| is_binary && place.size > 8) {
                        return error(node, format!("not supported: {written}, a binary item of {} bytes, {why}", place.size));
                    }
                    Ok(Some(HostValue::Item(place)))
                }
            }
        };
        let arraylen = |i: ItemId, all: Option<u64>, parent: Option<ItemId>| -> Result<Option<ArrayLen<Place>>> {
            if all.is_none() {
                return Ok(None);
            }
            let declared = self
                .arraylen_for(target.program, i)
                .or_else(|| parent.and_then(|p| self.arraylen_for(target.program, p)));
            match declared {
                Some((dim_target, dim_node, execute)) => {
                    let dimension = self.place_in(Some(dim_target), &dim_node, Vec::new(), Length::Sent)?;
                    Ok(Some(ArrayLen { dimension, execute }))
                }
                None => Ok(None),
            }
        };
        let all = occurs(id)?;
        if let Some(v) = value(id, all.is_some())? {
            return Ok(vec![Expanded {
                name: written.to_string(),
                value: v,
                occurs: all,
                external: self.external_for(target.program, id),
                arraylen: arraylen(id, all, None)?,
                handle: handle_kind(items[id].usage.sql_pseudo()),
                binary: is_sql_binary(&items[id].node),
                form: self.sql_form(&items[id].node),
                of_group: false,
            }]);
        }
        let mut out = Vec::new();
        for &c in items[id].children.iter().filter(|&&c| items[c].redefines.is_none()) {
            let own = occurs(c)?;
            let one = if all.is_some() && own.is_some() { None } else { value(c, all.is_some() || own.is_some())? };
            let Some(v) = one else {
                // With GEN-HV-FROM-GROUP a group of groups after INTO of FETCH or a singleton SELECT is its
                // elementary items, in their order (GUID-244188B3); without it the precompiler gives COBES0103.
                if self.open_esql.is_some_and(|o| o.gen_hv_from_group) && all.is_none() && own.is_none() && is_into_of_fetch_or_select(spec) {
                    let mut todo = vec![(c, format!("{written}.{}", items[c].name.as_deref().unwrap_or("FILLER")))];
                    let mut first = true;
                    while let Some((i, name)) = todo.pop() {
                        let leaf = if first { None } else { value(i, false)? };
                        first = false;
                        if let Some(v) = leaf {
                            out.push(Expanded {
                                name,
                                value: v,
                                occurs: None,
                                external: self.external_for(target.program, i),
                                arraylen: None,
                                handle: handle_kind(items[i].usage.sql_pseudo()),
                                binary: is_sql_binary(&items[i].node),
                                form: self.sql_form(&items[i].node),
                                of_group: true,
                            });
                            continue;
                        }
                        for &k in items[i].children.iter().rev().filter(|&&k| items[k].redefines.is_none()) {
                            if items[k].occurs.is_some() {
                                let place = format!("not supported: {written}, as it has a table in a group in it, which the page of GEN-HV-FROM-GROUP does not tell");
                                return error(spec, refused_at(registry().decide("USQ047", &self.program.settings.rules.unspecified), place));
                            }
                            todo.push((k, format!("{name}.{}", items[k].name.as_deref().unwrap_or("FILLER"))));
                        }
                    }
                    continue;
                }
                if self.oracle.is_some() {
                    let mut groups = items[id].children.iter().filter(|&&c| items[c].redefines.is_none() && items[c].is_group());
                    let has_table = groups.clone().any(|&c| items[c].occurs.is_some());
                    let are_whole = groups.all(|&c| self.is_whole_host(node, Target { definition: Definition::Item(c), ..target }));
                    let why = match all.is_some() {
                        true => "a table of groups has no table and no group in it (Pro*COBOL Programmer's Guide 10.2, 7-16); use a table for each item".to_string(),
                        false => {
                            let remedy = match (are_whole, has_table) {
                                (true, false) => "write the groups in it, or the items",
                                (true, true) => "write the groups in it, and the items beside them",
                                (false, _) => "write the items, and MOVE those of a table which has a table or a group in it to a table which is in no other",
                            };
                            format!("a host variable which is a group has no group in it, but for a VARCHAR (Pro*COBOL Programmer's Guide 10.2, 4-17); {remedy}")
                        }
                    };
                    return error(spec, format!("not supported: {written}, as it has groups in it, or a table in a table: {why}"));
                }
                return error(spec, format!("not supported: {written}, as it has groups in it, or a table in a table"));
            };
            let occ = all.or(own);
            out.push(Expanded {
                name: format!("{written}.{}", items[c].name.as_deref().unwrap_or("FILLER")),
                value: v,
                occurs: occ,
                external: self.external_for(target.program, c),
                arraylen: arraylen(c, occ, Some(id))?,
                handle: handle_kind(items[c].usage.sql_pseudo()),
                binary: is_sql_binary(&items[c].node),
                form: self.sql_form(&items[c].node),
                of_group: true,
            });
        }
        Ok(out)
    }

    /// How OpenESQL sends and receives an item of its `SQL TYPE`, if not as an item of its picture ([`SqlForm`]).
    fn sql_form(&self, node: &Rc<Tree>) -> Option<SqlForm> {
        self.open_esql?;
        let kind = sql_form_kind(node)?;
        // The others have a length or binary fields.
        if !matches!(kind, SqlFormKind::Datetime) {
            self.uses_unsettled("run.byte-order");
        }
        Some(SqlForm { kind, is_little: self.rules.is_little_endian })
    }

    // -- the communications area ---------------------------------------------

    pub fn sql_area(&self) -> Result<SqlArea> {
        let mut area = self.sqlca_area()?;
        area.oraca = self.oraca_area()?;
        Ok(area)
    }

    /// The ORACA, if a statement of the program has ORACA=YES: that of EXEC SQL INCLUDE ORACA in
    /// the scope of the statements, as the SQLCA is, which the program has to have then
    /// (Pro*COBOL Programmer's Guide 10.2, 8-17, 14-24, 2-17).
    fn oraca_area(&self) -> Result<Option<OracaArea<Place>>> {
        let operations = self.blocks.iter().flat_map(|b| &b.operations);
        let Some(at) = operations.filter_map(|(o, at)| matches!(o, Operation::Sql(s) if s.oracle.is_some_and(|o| o.oraca)).then_some(at)).next() else {
            return Ok(None);
        };
        let wrong = |text: String| crate::Error { position: at.clone(), text };
        let area = self.outwards().find_map(|l| {
            let items = &l.program.items;
            let own = std::ptr::eq(l, self);
            let is_it = |&i: &ItemId| items[i].parent.is_none() && items[i].name.as_deref() == Some("ORACA") && (own || items[i].global) && !l.program.is_in_type(i);
            (0..items.len()).find(is_it).map(|i| (l, i))
        });
        let Some((l, area)) = area else {
            return Err(wrong("ORACA=YES needs the ORACA in the scope of the SQL statements: EXEC SQL INCLUDE ORACA (Pro*COBOL Programmer's Guide 10.2, 14-24, 8-17)".into()));
        };
        let items = &l.program.items;
        let field = |name: &str| -> Result<Place> {
            let Some(id) = (0..items.len()).find(|&i| items[i].name.as_deref() == Some(name) && l.program.record_of(i) == area) else {
                return Err(wrong(format!("the ORACA has no {name}, which ORACA=YES fills (Pro*COBOL Programmer's Guide 10.2, 8-17 to 8-21)")));
            };
            let target = Target { program: l.id, definition: Definition::Item(id) };
            let place = self.place_in(Some(target), &items[id].node, Vec::new(), Length::Sent)?;
            Ok(Place { name: name.to_string(), ..place })
        };
        Ok(Some(OracaArea {
            flag: field("ORASTXTF")?,
            text: (field("ORASTXTL")?, field("ORASTXTC")?),
            file: (field("ORASFNML")?, field("ORASFNMC")?),
            line: field("ORASLNR")?,
            statistics: ["ORAHOC", "ORAMOC", "ORACOC", "ORANOR", "ORANPR", "ORANEX"].iter().map(|n| field(n)).collect::<Result<_>>()?,
        }))
    }

    /// [MF] The SQLCA which GEN-SQLCA of OpenESQL adds, as EXEC SQL INCLUDE SQLCA would (GUID-F3AFCCF2; its
    /// layout HRDBRHESQL15 of Visual COBOL 11.0, see [`cobaltite_semantics::open_esql`]): its parts go to
    /// `sqlca`, which its names stand for, in the memory of the program, and its starting values to
    /// `sqlca_values`, as an item of the WORKING-STORAGE SECTION has them.
    pub(crate) fn generated_sqlca(&mut self, model: &cobaltite_semantics::Model) {
        use cobaltite_rules::FirstValue;
        use cobaltite_runtime::charset;
        use cobaltite_semantics::open_esql::{field, Field, Value, SQLCA};
        let p = self.program;
        // Any name of the SQLCA, also one which EXEC SQL INCLUDE SQLCA brings, but SQLCODE and SQLSTATE of the program's own
        // as STDSQL(YES) has them, which `own_status` gives.
        let own = (0..p.items.len()).find(|&i| {
            let name = p.items[i].name.as_deref();
            name.and_then(field).is_some() && !p.is_in_type(i) && !(matches!(name, Some("SQLCODE" | "SQLSTATE")) && p.items[i].parent.is_none())
        });
        // SQLCODE and SQLSTATE of the program's own: the names stand for them, and they get the values of the SQLCA after
        // each statement (BKDBDBESQLS015 of Visual COBOL 11.0, GUID-F3AFCCF2 "equivalent to STDSQL(YES)"; Db2 12 SQL
        // Reference SC27-8859-02, "SQL standard language", p. 334-335). Their pictures are those of Db2, as no page of
        // Micro Focus has any (Db2 12 Application Programming and SQL Guide SC27-8845-02, "Defining the SQL communications
        // area, SQLSTATE, and SQLCODE in COBOL", p. 323-324).
        for name in ["SQLCODE", "SQLSTATE"] {
            let all = (0..p.items.len()).filter(|&i| p.items[i].name.as_deref() == Some(name) && p.items[i].parent.is_none() && !p.is_in_type(i));
            let all = all.collect::<Vec<_>>();
            if let [_, second, ..] = all.as_slice() {
                let text = format!("not supported: GEN-SQLCA in a program which declares {name} more than once, which is the error COBES0003 (HRDBRHSQLE01)");
                return self.fail(Error { position: position(&p.items[*second].node), text });
            }
            let Some(&i) = all.first() else { continue };
            let item = &p.items[i];
            let picture = item.picture.as_ref().filter(|_| item.children.is_empty() && item.occurs.is_none());
            let right = match name {
                "SQLCODE" => picture.is_some_and(|c| c.category == cobaltite_semantics::Category::Numeric && c.digits == 9 && c.scale == 0 && c.signed)
                    && matches!(item.usage, Usage::Binary | Usage::NativeBinary)
                    // A full word: COMP-5 (4) is one, and COMP-5 (8) is not.
                    && item.usage_bytes.is_none_or(|_| item.layout.is_some_and(|l| l.size == 4)),
                _ => picture.is_some_and(|c| c.category == cobaltite_semantics::Category::Alphanumeric && c.positions == 5) && item.usage == Usage::Display,
            };
            if !right {
                let wanted = if name == "SQLCODE" { "PIC S9(9) BINARY, COMP, COMP-4 or COMP-5 without OCCURS" } else { "PIC X(5) without OCCURS" };
                let text = format!(
                    "not supported: GEN-SQLCA with an own {name} which is not {wanted}, as Db2 wants it with STDSQL(YES), which GUID-F3AFCCF2 \
                     calls equivalent (Db2 12 Application Programming and SQL Guide SC27-8845-02, \"Defining the SQL communications area, \
                     SQLSTATE, and SQLCODE in COBOL\", p. 323-324); no page of Micro Focus tells what is copied into another"
                );
                return self.fail(Error { position: position(&item.node), text });
            }
            // Db2 puts the SQLCA of STDSQL(YES) in the WORKING-STORAGE SECTION (SC27-8845-02, p. 323-324); no page tells what an
            // item of another section gets, as one of the LINKAGE SECTION, which may not be there.
            if !matches!(item.section, cobaltite_semantics::Section::WorkingStorage | cobaltite_semantics::Section::LocalStorage) {
                let text = format!(
                    "not supported: GEN-SQLCA with an own {name} outside the WORKING-STORAGE and LOCAL-STORAGE SECTION: no page of Micro \
                     Focus tells what is copied into it, and Db2 declares the SQLCA of STDSQL(YES) in the WORKING-STORAGE SECTION (Db2 12 \
                     Application Programming and SQL Guide SC27-8845-02, p. 323-324)"
                );
                return self.fail(Error { position: position(&item.node), text });
            }
        }
        // The fields of the SQLCA which the names of the program's own stand for elsewhere have other names there (SQLCADE and
        // SQLSTAT in Db2), which no page of Micro Focus names: SQLCODE OF SQLCA is not one of them.
        let renamed = p.references.iter().find(|r| matches!(r.outcome, cobaltite_semantics::Outcome::BuiltIn) && self.own_status(&r.name).is_some());
        if let Some(r) = renamed {
            let name = &r.name;
            let text = format!(
                "not supported: {name} of the SQLCA which GEN-SQLCA adds, in a program which declares {name} itself: the SQLCA then has that field \
                 under another name (SQLCADE or SQLSTAT with STDSQL(YES) of Db2, SC27-8859-02, \"SQL standard language\", p. 334-335), which \
                 no page of Micro Focus names (GUID-F3AFCCF2, BKDBDBESQLS015)"
            );
            return self.fail(Error { position: position(&r.node), text });
        }
        if let Some(i) = own {
            let name = p.items[i].name.clone().unwrap_or_default();
            let text = if matches!(name.as_str(), "SQLCA" | "SQLCODE" | "SQLSTATE") {
                format!(
                    "not supported: GEN-SQLCA in a program which declares {name} itself{}: its page (GUID-F3AFCCF2) has the SQLCA which it adds \
                     define SQLCODE and SQLSTATE where the program does not, while more than one definition of SQLCA, SQLCODE or SQLSTATE is \
                     the error COBES0003 (HRDBRHSQLE01), and STDSQL(YES) of Db2, which it calls equivalent, wants SQLCODE and SQLSTATE \
                     outside any structure and no SQLCA (Db2 12 SQL Reference SC27-8859-02, \"SQL standard language\", p. 334-335)",
                    if name == "SQLCA" { "" } else { " in a group" }
                )
            } else {
                // The SQLCA which is added is "equivalent to coding an EXEC SQL INCLUDE SQLCA statement" (GUID-F3AFCCF2), so
                // the name is declared twice; no page tells whether the name then is ambiguous or which of the two it means.
                format!(
                    "not supported: GEN-SQLCA in a program which declares {name} itself, a name of the SQLCA which GEN-SQLCA adds \
                     (HRDBRHESQL15) as EXEC SQL INCLUDE SQLCA would (GUID-F3AFCCF2): no page tells which of the two {name} then stands for, \
                     and more than one definition of SQLCA is the error COBES0003 (HRDBRHSQLE01)"
                )
            };
            return self.fail(Error { position: position(&p.items[i].node), text });
        }
        if p.parent.is_some() || model.programs.iter().any(|x| x.parent == Some(self.id)) {
            let text = "not supported: GEN-SQLCA in a program which is in another or has others in it, which OpenESQL does not support \
                        (COBES0004, HRDBRHSQLE01), so that no page tells which of them get the SQLCA";
            return self.fail(Error { position: position(&p.node), text: text.into() });
        }
        self.uses_unsettled("run.byte-order");
        let little = self.rules.is_little_endian;
        let repr = if self.rules.wraps_binaries { Repr::Wrapped { is_little: little } } else { Repr::Native { is_little: little } };
        let size: usize = SQLCA.iter().filter(|f| !f.redefines).map(|f| f.size * f.times).sum();
        let start = self.temporary("SQLCA", size, crate::lower::Lifetime::Program).address;
        let (mut parts, mut spans) = (Vec::new(), Vec::new());
        let (mut address, mut before) = (start, start);
        for f in SQLCA.iter().filter(|f| f.size > 0) {
            let at = if f.redefines { before } else { address };
            let digits = if f.size == 2 { 4 } else { 9 };
            let kind = if f.binary { Kind::Number(Number { repr, ..Number::counter(digits) }) } else { Kind::Text };
            let subscripts = match f.times {
                1 => Vec::new(),
                n => vec![Subscript { index: None, value: Expression::Number(Decimal::new(1, 0)), max: n as u64, stride: f.size, within: None, is_asked: true }],
            };
            parts.push(Place { name: f.name.into(), area: Area::Own, address: at, size: f.size, kind: Rc::new(kind), subscripts, cut: None, slides: None, part: None, item: None });
            spans.push((f, at, f.size * f.times));
            if !f.redefines {
                before = address;
                address += f.size * f.times;
            }
        }
        // A group spans the items in it.
        let is_in = |f: &Field, group: &str| std::iter::successors(f.parent, |g| SQLCA.iter().find(|x| x.name == *g).and_then(|x| x.parent)).any(|g| g == group);
        for g in SQLCA.iter().filter(|f| f.size == 0) {
            let inside = spans.iter().filter(|(f, _, _)| is_in(f, g.name));
            let from = inside.clone().map(|(_, at, _)| *at).min().unwrap_or(start);
            let to = inside.map(|(_, at, n)| at + n).max().unwrap_or(start);
            parts.push(Place { name: g.name.into(), area: Area::Own, address: from, size: to - from, kind: Rc::new(Kind::Text), subscripts: Vec::new(), cut: None, slides: None, part: None, item: None });
        }
        // What the items without a VALUE have, as `cleared` gives it: the byte of the rule, then what INITIALIZE
        // puts there with INIT-BY-TYPE, or where the rule is that.
        let first = self.rules.first_value;
        let mut bytes = vec![first.byte(charset::local).unwrap_or(0); size];
        let by_type = first == FirstValue::Initialized || p.settings.init_by_type;
        if by_type {
            for (f, at, n) in spans.iter().filter(|(f, _, _)| f.value.is_none() && !f.redefines) {
                let fill = if f.binary { 0 } else { charset::local(b' ') };
                bytes[at - start..at - start + n].fill(fill);
            }
        }
        for (f, at, n) in spans.iter().filter(|(f, _, _)| !f.redefines) {
            let at = at - start;
            match f.value {
                None => {}
                Some(Value::Text(t)) => bytes[at..at + n].copy_from_slice(&t.bytes().map(charset::local).collect::<Vec<_>>()),
                Some(Value::Number(v)) => {
                    let one = if little { (v as i32).to_le_bytes() } else { (v as i32).to_be_bytes() };
                    bytes[at..at + n].chunks_mut(f.size).for_each(|c| c.copy_from_slice(&one));
                }
            }
        }
        self.sqlca = parts;
        self.sqlca_values.push((start, bytes));
    }

    fn sqlca_area(&self) -> Result<SqlArea> {
        let uses = |name: &str| self.program.references.iter().any(|r| r.name == name);
        // The storage of a field by any of its names (`cobaltite_semantics::sqlca`).
        let scope: Vec<_> = self.outwards().map(|l| (l.id, l.program)).collect();
        let looks_at = |named: &dyn Fn(&str) -> bool| sqlca::look_at(&scope, named, None, true).is_some();
        // SQLERRD(n), by another name than SQLERRD: with others of them, or not.
        let element = |n: u64, wider: bool| sqlca::look_at(&scope, &|name| name == "SQLERRD", Some(n), wider);
        // All of the SQLCA at once. That which GEN-SQLCA adds is no item: only its own names stand for it.
        let whole = sqlca::whole_sqlca(&scope, !self.sqlca.is_empty());
        // Which one of SQLERRD the program looks at, if it is a number.
        let referenced = self.program.references.iter().filter(|r| r.name == "SQLERRD").map(|r| {
            // The smallest node around the name with a subscript.
            let whole = std::iter::successors(Some(r.node.clone()), |n| n.parent())
                .map(|n| upper(&n).replace(' ', ""))
                .take_while(|t| t.starts_with("SQLERRD"))
                .find(|t| t.contains('('))
                .unwrap_or_default();
            (&r.node, whole.split_once('(').and_then(|(_, s)| s.split_once(')')).and_then(|(s, _)| s.parse::<u32>().ok()))
        });
        let referenced = referenced.collect::<Vec<_>>();
        let subscripts = referenced.iter().map(|(_, s)| *s).collect::<Vec<_>>();
        // SQLERRD(1), (2), (4) and (6) of Pro*COBOL: "This field is reserved for future use" (Pro*COBOL Programmer's
        // Guide 19 and 23, 8.3.4.5 "SQLERRD", p. 8-9; ja GUID-FC85E714; the same in 8.0.5 to 26 and in the Precompilers
        // 1.8, chapter 8). What SQLLIB leaves there no guide tells: the point USQ057, decided wherever a program of
        // Pro*COBOL looks at one of them, or at SQLERRD with a subscript which is not a number, also without statements
        // of its own (the SQLCA can be of another program). Only giving one a value, as MOVE 0 TO SQLERRD(1), does not
        // look at it. Accepted, every statement leaves 0 in them (`SqlArea::reserved`).
        let only_written = |node: &Rc<Tree>| {
            let uses = self.program.uses.iter().filter(|u| Rc::ptr_eq(&u.node, node)).collect::<Vec<_>>();
            !uses.is_empty() && uses.iter().all(|u| u.access == cobaltite_core::data::Access::Write)
        };
        let reserved_read =
            referenced.iter().find(|(node, s)| matches!(s, None | Some(1 | 2 | 4 | 6)) && !only_written(node)).filter(|_| self.oracle.is_some());
        let reserved_read = match reserved_read {
            Some((node, Some(n))) => Some((*node, format!("SQLERRD({n})"))),
            Some((node, None)) => Some((*node, "SQLERRD with a subscript which is not a number, which can be SQLERRD(1), (2), (4) or (6),".to_string())),
            // By another name: what redefines it, or an item or a condition under it. Not the SQLCA as a whole: a move of it carries the four as they are.
            None if self.oracle.is_some() => {
                [1, 2, 4, 6].into_iter().find_map(|n| element(n, false).map(|r| (&r.node, format!("SQLERRD({n}), by the name {},", r.name))))
            }
            None => None,
        };
        if let Some((node, which)) = &reserved_read {
            let place = format!(
                "not supported: the program looks at {which} of the SQLCA of Pro*COBOL, which the Programmer's Guide reserves for \
                 future use (19 and 23, 8.3.4.5, p. 8-9; GUID-FC85E714), so that what SQLLIB leaves there is not known"
            );
            if let Err(text) = self.decide("USQ057", &place) {
                return error(node, text);
            }
        }
        const TEXTS: [&str; 7] = ["ORASTXT", "ORASTXTL", "ORASTXTC", "ORASFNM", "ORASFNML", "ORASFNMC", "ORASLNR"];
        const STATISTICS: [&str; 6] = ["ORAHOC", "ORAMOC", "ORACOC", "ORANOR", "ORANPR", "ORANEX"];
        let nothing = SqlArea {
            uses_state: uses("SQLSTATE") || looks_at(&|n| n == "SQLSTATE"),
            // Not where the program only looks at others of them, or only gives it a value.
            uses_count: referenced.iter().any(|(node, s)| matches!(s, None | Some(3)) && !only_written(node)) || element(3, true).is_some(),
            uses_message: ["SQLERRM", "SQLERRML", "SQLERRMC"].iter().any(|n| uses(n)) || looks_at(&|n| matches!(n, "SQLERRM" | "SQLERRML" | "SQLERRMC")),
            // A program which only moves or passes all of it goes on: what is not known is marked so, and only a look at it ends the program.
            // So does one which gets it from the program which calls: that one can look at it by names of its own.
            passes_sqlca: whole.carried.is_some() || whole.received.is_some(),
            looks_at_sqlca: whole.looked_at.is_some(),
            // Not by the SQLCA as a whole: nearly every program which passes it on would be refused for two fields which few look at.
            reads_total: subscripts.iter().any(|s| *s != Some(3)) || element(1, false).or_else(|| element(2, false)).is_some(),
            reads_first: subscripts.iter().any(|s| !matches!(s, Some(2 | 3))) || element(1, false).is_some(),
            reads_reserved: reserved_read.is_some(),
            // SQLERRD(5) of Pro*COBOL, the offset of a parse error (Programmer's Guide 19, 8.3.3.4, p. 8-7), or SQLERRD with a
            // subscript which is not a number: after a statement after which what it has is not known, it is marked so, and
            // the program ends where it looks at it (`Executing::tell`).
            reads_offset: self.oracle.is_some()
                && (referenced.iter().any(|(node, s)| matches!(s, None | Some(5)) && !only_written(node)) || element(5, true).is_some()),
            // Not known after a block of Pro*COBOL which gave a longer text than its host variable (`Executing::tell`).
            reads_warnings: self.oracle.is_some()
                && (self.program.references.iter().any(|r| r.name.starts_with("SQLWARN")) || looks_at(&|n| n.starts_with("SQLWARN"))),
            reads_oraca_text: uses("ORACA") || TEXTS.iter().any(|n| uses(n)) || looks_at(&|n| TEXTS.contains(&n)),
            reads_oraca_statistics: uses("ORACA") || STATISTICS.iter().any(|n| uses(n)) || looks_at(&|n| STATISTICS.contains(&n)),
            long_message: self.long_message()?,
            ..SqlArea::default()
        };
        if !self.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_)))) {
            return Ok(nothing);
        }
        // SQLERRD(1) and SQLERRD(2) of OpenESQL are the number and the severity of an error of the
        // server (SQLCA データ構造体, HRDBRHESQL15 of Visual COBOL 11.0), which an answer does not give.
        if self.open_esql.is_some() && nothing.reads_total {
            let text = "not supported: a program of OpenESQL which looks at SQLERRD(1) or SQLERRD(2), the number and the severity of an \
                        error of the server, as an answer of the description does not give them";
            return error(&self.program.node, text);
        }
        if let Some(o) = self.oracle.filter(|o| matches!(o.mode, Mode::Ansi | Mode::Ansi14)) {
            return self.ansi_area(o, nothing);
        }
        // With MODE=ORACLE and ANSI13 the status is in the SQLCA, which has to be in the scope of the
        // statements (Pro*COBOL Programmer's Guide 10.2, 2-7, 2-20); an SQLCODE of its own is not it.
        // With GEN-SQLCA of OpenESQL the status is in the SQLCA which it adds, see `generated_sqlca`.
        let generated = self.open_esql.is_some_and(|o| o.gen_sqlca);
        let found = match self.oracle.filter(|o| matches!(o.mode, Mode::Oracle | Mode::Ansi13)) {
            _ if generated => None,
            Some(_) => {
                let area = self.outwards().find_map(|l| {
                    let items = &l.program.items;
                    let own = std::ptr::eq(l, self);
                    let is_it = |&i: &ItemId| items[i].parent.is_none() && items[i].name.as_deref() == Some("SQLCA") && (own || items[i].global) && !l.program.is_in_type(i);
                    (0..items.len()).find(is_it).map(|i| (l, i))
                });
                let Some((l, area)) = area else {
                    let text = "not supported: SQL statements without the SQLCA in their scope, which Pro*COBOL needs with MODE=ORACLE and \
                                ANSI13 (Pro*COBOL Programmer's Guide 10.2, 2-7, 2-20); an SQLCODE of its own is not one, and with NESTED=NO \
                                the SQLCA of EXEC SQL INCLUDE is not GLOBAL (2-17)";
                    return error(&self.program.node, text);
                };
                let items = &l.program.items;
                let code = (0..items.len()).find(|&i| items[i].name.as_deref() == Some("SQLCODE") && l.program.record_of(i) == area);
                code.map(|c| (l, c))
            }
            None => self.outwards().find_map(|l| l.status_item(std::ptr::eq(l, self)).map(|c| (l, c))),
        };
        let Some((l, code)) = found else {
            let named = |name: &str| self.sqlca.iter().find(|p| p.name == name).cloned();
            // The program's own SQLCODE and SQLSTATE with GEN-SQLCA, which get the values of the SQLCA's.
            let own = |name: &str| {
                self.own_status(name)
                    .map(|id| {
                        let items = &self.program.items;
                        let target = Target { program: self.id, definition: Definition::Item(id) };
                        let place = self.place_in(Some(target), &items[id].node, Vec::new(), Length::Sent)?;
                        Ok(Place { name: name.to_string(), ..place })
                    })
                    .transpose()
            };
            return Ok(SqlArea {
                own_code: own("SQLCODE")?,
                own_state: own("SQLSTATE")?,
                code: named("SQLCODE"),
                // Only that of GEN-SQLCA has SQLSTATE, not that of HiRDB.
                state: named("SQLSTATE"),
                count: named("SQLERRD").map(|p| occurrence(&p, 3)),
                total: named("SQLERRD").map(|p| occurrence(&p, 2)).filter(|_| self.open_esql.is_none()),
                message: named("SQLERRML").zip(named("SQLERRMC")),
                warnings: named("SQLWARN"),
                ..nothing
            });
        };
        let items = &l.program.items;
        let record = l.program.record_of(code);
        let place = |id: ItemId, subscripts: Vec<Expression>| {
            let target = Target { program: l.id, definition: Definition::Item(id) };
            let place = self.place_in(Some(target), &items[id].node, subscripts, Length::Sent)?;
            Ok(Place { name: items[id].name.clone().unwrap_or_default(), ..place })
        };
        // SQLSTATE can be on its own, as SQLCODE can.
        let alone = |i: ItemId| items[i].parent.is_none() && items[code].parent.is_none();
        let named = |name: &str| (0..items.len()).find(|&i| items[i].name.as_deref() == Some(name) && (l.program.record_of(i) == record || alone(i)));
        let plain = |name: &str| named(name).map(|i| place(i, Vec::new())).transpose();
        let third = named("SQLERRD").filter(|&i| items[i].occurs.is_some());
        Ok(SqlArea {
            code: Some(place(code, Vec::new())?),
            state: plain("SQLSTATE")?,
            count: third.map(|i| place(i, vec![Expression::Number(Decimal::new(3, 0))])).transpose()?,
            total: third.map(|i| place(i, vec![Expression::Number(Decimal::new(2, 0))])).transpose()?.filter(|_| self.open_esql.is_none()),
            reserved: self.reserved_places(third, &place)?,
            offset: self.offset_place(third, &place)?,
            message: plain("SQLERRML")?.zip(plain("SQLERRMC")?),
            warnings: plain("SQLWARN")?,
            ..nothing
        })
    }

    /// SQLERRD(1), (2), (4) and (6) of the SQLCA of Pro*COBOL, which its guides reserve for future use (19 and 23,
    /// 8.3.4.5, p. 8-9): `SqlArea::reserved`.
    fn reserved_places(&self, third: Option<ItemId>, place: &dyn Fn(ItemId, Vec<Expression>) -> Result<Place>) -> Result<Vec<Place>> {
        match third.filter(|_| self.oracle.is_some()) {
            Some(i) => [1, 2, 4, 6].into_iter().map(|n| place(i, vec![Expression::Number(Decimal::new(n, 0))])).collect(),
            None => Ok(Vec::new()),
        }
    }

    /// SQLERRD(5) of the SQLCA of Pro*COBOL, the offset of a parse error (Programmer's Guide 19, 8.3.3.4, p. 8-7 and
    /// 8-8): `SqlArea::offset`.
    fn offset_place(&self, third: Option<ItemId>, place: &dyn Fn(ItemId, Vec<Expression>) -> Result<Place>) -> Result<Option<Place>> {
        third.filter(|_| self.oracle.is_some()).map(|i| place(i, vec![Expression::Number(Decimal::new(5, 0))])).transpose()
    }

    /// MFSQLMESSAGETEXT of OpenESQL: an item of its own, `PIC X(n)`, which gets the message whenever
    /// SQLCODE is not 0 (BKDBDBESQLS015 of Visual COBOL 11.0).
    fn long_message(&self) -> Result<Option<Place>> {
        let items = &self.program.items;
        let found = (0..items.len()).find(|&i| items[i].parent.is_none() && items[i].name.as_deref() == Some("MFSQLMESSAGETEXT"));
        let Some(id) = found.filter(|_| self.open_esql.is_some()) else { return Ok(None) };
        let is_text = items[id].children.is_empty() && items[id].picture.as_ref().is_some_and(|p| p.category == cobaltite_semantics::Category::Alphanumeric);
        if !is_text {
            return error(&items[id].node, "not supported: MFSQLMESSAGETEXT which is not PIC X(n), as which OpenESQL wants (BKDBDBESQLS015)");
        }
        let target = Target { program: self.id, definition: Definition::Item(id) };
        let place = self.place_in(Some(target), &items[id].node, Vec::new(), Length::Sent)?;
        Ok(Some(Place { name: "MFSQLMESSAGETEXT".into(), ..place }))
    }

    /// The status variables of Pro*COBOL with MODE=ANSI or ANSI14: they depend on which of
    /// SQLCODE, SQLSTATE and the SQLCA the program declares, and on whether that is in a
    /// Declare Section (Pro*COBOL Programmer's Guide 10.2, Table 8-5 on 8-28). With
    /// DECLARE_SECTION=NO each counts as declared in one.
    fn ansi_area(&self, o: OracleOptions, nothing: SqlArea) -> Result<SqlArea> {
        #[derive(Clone, Copy, PartialEq)]
        enum Declared {
            No,
            Outside,
            Inside,
        }
        use Declared::*;
        let table = "(Pro*COBOL Programmer's Guide 10.2, Table 8-5 on 8-28)";
        // The first program, from this one outwards, which declares any of them: GLOBAL in those
        // around this one.
        let found = self.outwards().find_map(|l| {
            let items = &l.program.items;
            let own = std::ptr::eq(l, self);
            let find = |name: &str| {
                (0..items.len()).find(|&i| {
                    items[i].parent.is_none() && items[i].name.as_deref() == Some(name) && (own || items[i].global) && !l.program.is_in_type(i)
                })
            };
            let all = [find("SQLCODE"), find("SQLSTATE"), find("SQLCA")];
            all.iter().any(Option::is_some).then_some((l, all))
        });
        let Some((l, [code, state, area])) = found else {
            let text = format!("not supported: SQL statements in a program which declares none of SQLCODE, SQLSTATE and SQLCA, with MODE=ANSI {table}");
            return error(&self.program.node, text);
        };
        let items = &l.program.items;
        let inside = cobaltite_semantics::pro_cobol::in_declare_section(l.program);
        let declared = |i: Option<ItemId>| match i {
            None => No,
            Some(_) if !o.declare_section => Inside,
            Some(i) if inside.contains(&i) => Inside,
            Some(_) => Outside,
        };
        let (c, s, a) = (declared(code), declared(state), declared(area));
        // ASSUME_SQLCODE=YES: Table 8-6 on 8-29, which needs SQLCODE; not with DECLARE_SECTION=NO (8-28).
        if o.assume_sqlcode && !o.declare_section {
            let text = "not supported: ASSUME_SQLCODE=YES with DECLARE_SECTION=NO, which the Pro*COBOL Programmer's Guide 10.2 says on page 8-28 not to use";
            return error(&self.program.node, text);
        }
        if o.assume_sqlcode && c == No {
            let text = "not supported: SQL statements without SQLCODE, which has to be declared when ASSUME_SQLCODE=YES (Pro*COBOL Programmer's Guide 10.2, Table 8-6 on 8-29)";
            return error(&self.program.node, text);
        }
        if let (Some(i), true) = (code, a != No) {
            return error(&items[i].node, format!("not supported: both SQLCODE and the SQLCA, which Pro*COBOL does not support {table}"));
        }
        if let (Some(i), No, Outside, No) = (state, c, s, a) {
            let text = format!("not supported: SQLSTATE outside a Declare Section, without SQLCODE or the SQLCA, which Pro*COBOL does not support {table}");
            return error(&items[i].node, text);
        }
        // Each declared, but not recognized as a status variable.
        // With ASSUME_SQLCODE=YES SQLCODE is presumed to be one wherever it is declared (Table 8-6).
        let code_is = c != No && (o.assume_sqlcode || !(c == Outside && s == Inside));
        let state_is = s == Inside;
        if let (Some(i), true, Mode::Ansi14) = (state, state_is, o.mode) {
            let text = "not supported: SQLSTATE with MODE=ANSI14, which Pro*COBOL Programmer's Guide 10.2 says on page 8-2 is not supported, \
                        while its Table 8-5 on 8-28 takes it as a status variable";
            return error(&items[i].node, text);
        }
        let place = |id: ItemId, subscripts: Vec<Expression>| {
            let target = Target { program: l.id, definition: Definition::Item(id) };
            let place = self.place_in(Some(target), &items[id].node, subscripts, Length::Sent)?;
            Ok(Place { name: items[id].name.clone().unwrap_or_default(), ..place })
        };
        let in_area = |name: &str| area.and_then(|a| (0..items.len()).find(|&i| items[i].name.as_deref() == Some(name) && l.program.record_of(i) == a));
        let plain = |i: Option<ItemId>| i.map(|i| place(i, Vec::new())).transpose();
        let third = in_area("SQLERRD").filter(|&i| items[i].occurs.is_some());
        Ok(SqlArea {
            code: plain(if code_is { code } else { in_area("SQLCODE") })?,
            state: plain(state.filter(|_| state_is))?,
            count: third.map(|i| place(i, vec![Expression::Number(Decimal::new(3, 0))])).transpose()?,
            total: third.map(|i| place(i, vec![Expression::Number(Decimal::new(2, 0))])).transpose()?.filter(|_| self.open_esql.is_none()),
            reserved: self.reserved_places(third, &place)?,
            offset: self.offset_place(third, &place)?,
            message: plain(in_area("SQLERRML"))?.zip(plain(in_area("SQLERRMC"))?),
            warnings: plain(in_area("SQLWARN"))?,
            ..nothing
        })
    }

    /// [MF] SQLCODE or SQLSTATE which the program declares itself at level 01 or 77, with GEN-SQLCA: the name stands for
    /// it, and it gets the value of the field of the SQLCA after each statement (see `generated_sqlca`, which checks it).
    fn own_status(&self, name: &str) -> Option<ItemId> {
        let p = self.program;
        let generated = self.open_esql.is_some_and(|o| o.gen_sqlca) && matches!(name, "SQLCODE" | "SQLSTATE");
        (0..p.items.len()).find(|&i| generated && p.items[i].name.as_deref() == Some(name) && p.items[i].parent.is_none() && !p.is_in_type(i))
    }

    /// SQLCODE, if it can be used in this program, or in those in it.
    fn status_item(&self, is_own: bool) -> Option<ItemId> {
        let items = &self.program.items;
        let is_it = |i: &ItemId| items[*i].name.as_deref() == Some("SQLCODE") && !self.program.is_in_type(*i);
        (0..items.len()).filter(is_it).find(|&i| is_own || items[self.program.record_of(i)].global)
    }
}

/// `:GROUP.ITEM`, or `GROUP.ITEM` without the colon, without the indicator.
fn host_name(spec: &Rc<Tree>) -> String {
    let name = spec.child_named("hostParameterName").or_else(|| spec.child_named("bareHostParameterName")).unwrap_or_else(|| spec.clone());
    text_of(&name).replace(' ', "")
}

/// See [`Host`].
struct Expanded {
    name: String,
    value: HostValue,
    occurs: Option<u64>,
    external: Option<VarType>,
    arraylen: Option<ArrayLen<Place>>,
    handle: Option<HandleKind>,
    binary: bool,
    form: Option<SqlForm>,
    /// It is an item of a group which stands for its items.
    of_group: bool,
}

/// [MF] The guard of every EXEC SQL host variable which is an external floating-point item, for every precompiler
/// (Oracle, OpenESQL, DB2, HiRDB or none): slice 2. It is not `no_host_variable`, which runs only under Oracle and names no item.
fn external_float_host(name: &str, place: &Place, node: &Tree) -> Result<()> {
    if crate::external_float::place_external_float(place) {
        return error(node, format!("not yet: EXEC SQL with the external floating-point host variable {name}"));
    }
    Ok(())
}

/// Pro*COBOL: why an item is no host variable, if it is none. EXEC SQL VAR does not change that, as the declaration "cannot be
/// made for host variables" (Programmer's Guide 10.2, 4-16).
fn no_host_variable(item: &DataItem, kind: &Kind) -> Option<&'static str> {
    match kind {
        Kind::Edited(_) | Kind::NationalEdited(_) => {
            Some("as an edited item cannot be a host variable of Pro*COBOL (Programmer's Guide 10.2, 4-16); MOVE it to or from an item which is not edited, and use that")
        }
        Kind::Number(n) if n.scale != 0 && cobaltite_runtime::is_little(n).is_some() => {
            Some("as a binary host variable of Pro*COBOL is an integer, without a scale (Programmer's Guide 10.2, 4-13); declare it COMP-3, or MOVE it to such an item")
        }
        _ if item.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic) => {
            Some("as a PIC A item cannot be a host variable of Pro*COBOL (Programmer's Guide 10.2, 4-16); declare it PIC X")
        }
        _ => None,
    }
}

/// Pro*COBOL: that a group cannot be used where it is. `items`: the names of its items.
fn group_elsewhere(name: &str, items: &[String], is_table: bool, is_varchar: bool) -> String {
    let instead = match (is_table, is_varchar) {
        (true, _) => "use a table for each item".to_string(),
        (_, true) => "with the precompiler option VARCHAR=YES it is one VARCHAR (4-21)".to_string(),
        _ if items.is_empty() => "use an item PIC X".to_string(),
        _ => format!("write {}", items.join(", ")),
    };
    format!("not allowed: {name}, as a group is a host variable only in INTO of SELECT and FETCH and in VALUES of INSERT (Pro*COBOL Programmer's Guide 10.2, 4-17; PCB-00204 of Database Error Messages 8.0.5 to 11.2); {instead}")
}

/// The nodes with this name in `node`, in the order of the text, without those in one of them.
fn nodes_named(node: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    fn collect(node: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            match c.is_node_named(name) {
                true => out.push(c),
                false => collect(&c, name, out),
            }
        }
    }
    let mut out = Vec::new();
    collect(node, name, &mut out);
    out
}

/// The host variable which a parameter of CALL or EXECSP is, if it is no expression.
fn argument_host(argument: &Rc<Tree>) -> Option<Rc<Tree>> {
    argument.child_named("hostParameterSpecification").or_else(|| {
        let value = argument.child_named("extendedValueExpression")?;
        nodes_named(&value, "hostParameterSpecification").into_iter().next().filter(|h| text_of(h) == text_of(&value))
    })
}

/// The first host variable with something in parentheses after it, but for `but`, which may have them: `:T(1)`,
/// `:V:TI (J)`, `:V(1:2)`. The outer join `:N (+)` is none, nor is what comes after the colon of JSON, `'id' : UPPER(NAME)`: only what the
/// grammar has as a host variable counts, and in what it does not read, a colon with a name right after it.
fn subscripted_host(s: &Rc<Tree>, but: &[Rc<Tree>]) -> Option<String> {
    let but: Vec<Rc<Tree>> = but.iter().flat_map(|b| nodes_named(b, "hostParameterName")).collect();
    let mut names = nodes_named(s, "hostParameterName");
    names.retain(|n| !but.iter().any(|b| Rc::ptr_eq(b, n)));
    let unread = nodes_named(s, "unknown");
    let parts: Vec<Rc<Tree>> = names.iter().chain(&unread).cloned().collect();
    let (text, places) = text_with_places(s, &parts);
    let (names, unread) = places.split_at(names.len());
    let of_names = names.iter().flatten().filter_map(|p| Some((p.start, subscript_end(&text, p.end)?)));
    let of_unread = unread.iter().flatten().filter_map(|p| subscripted_in(&text, p.clone()));
    of_names.chain(of_unread).min().map(|(start, end)| text[start..end].to_string())
}

/// Where the parentheses end which come after `at` in `text`, if any do; `None` for the `(+)` of an outer join.
fn subscript_end(text: &str, at: usize) -> Option<usize> {
    let inner = text[at..].trim_start().strip_prefix('(')?;
    if inner.trim_start().strip_prefix('+').is_some_and(|rest| rest.trim_start().starts_with(')')) {
        return None;
    }
    let open = text.len() - inner.len();
    Some(inner.find(')').map_or(text.len(), |close| open + close + 1))
}

/// The same in `place` of `text`, which the grammar does not read, such as `VALUES (:V(1:2))`: where it starts and ends.
fn subscripted_in(text: &str, place: std::ops::Range<usize>) -> Option<(usize, usize)> {
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '$' | '#');
    let mut quote: Option<char> = None;
    // Where the last host variable ends, and the character before this one.
    let (mut last_end, mut before) = (place.start, None);
    let mut at = place.start;
    while let Some(c) = text[at..place.end].chars().next() {
        let next = at + c.len_utf8();
        match quote {
            Some(q) => quote = quote.filter(|_| c != q),
            None if matches!(c, '\'' | '"') => quote = Some(c),
            // A cast of PostgreSQL, `K::NUMERIC(9, 3)`.
            None if text[at..place.end].starts_with("::") => {
                (before, at) = (Some(c), at + 2);
                continue;
            }
            // A colon right after a word or a literal is that of JSON, but after a host variable that of its indicator.
            None if c == ':' && (last_end == at || !before.is_some_and(|b| is_name(b) || matches!(b, '\'' | '"'))) => {
                let name = text[next..place.end].split(|c: char| !is_name(c)).next().unwrap_or_default().trim_end_matches('-');
                if !name.is_empty() {
                    let end = next + name.len();
                    if let Some(close) = subscript_end(text, end) {
                        return Some((at, close));
                    }
                    (last_end, before, at) = (end, name.chars().next_back(), end);
                    continue;
                }
            }
            None => {}
        }
        (before, at) = (Some(c), next);
    }
    None
}

/// Pro*COBOL: why a statement which begins with FOR is not read, of those which have no FOR (Programmer's Guide 10.2, 7-12, 7-13), or
/// whose FOR is no host variable or number.
fn unread_for(exec: &Rc<Tree>) -> Option<String> {
    let text = upper(exec);
    let words: Vec<&str> = text.split_whitespace().skip_while(|w| ["EXEC", "SQL"].contains(w)).collect();
    let words = match words.as_slice() {
        ["AT", _, rest @ ..] => rest,
        all => all,
    };
    let ["FOR", rest @ ..] = words else { return None };
    const VERBS: [&str; 6] = ["INSERT", "UPDATE", "DELETE", "EXECUTE", "FETCH", "OPEN"];
    let verbs = "FOR stands before INSERT, UPDATE, DELETE, EXECUTE, FETCH and OPEN only (Pro*COBOL Programmer's Guide 10.2, 7-12)";
    let count = "FOR has a host variable with its colon and without a subscript, which is an integer (Pro*COBOL Programmer's Guide 10.2, 7-13)";
    // The first word which is the verb of a statement.
    const OTHERS: [&str; 12] = ["MERGE", "COMMIT", "ROLLBACK", "SAVEPOINT", "CLOSE", "CONNECT", "PREPARE", "DESCRIBE", "LOCK", "DEALLOCATE", "SELECT", "WITH"];
    let at = rest.iter().position(|w| VERBS.contains(w) || OTHERS.contains(w))?;
    let verb = &rest[at];
    let given = rest[..at].concat();
    let is_count = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '$' | '#'));
    let is_read = given.strip_prefix(':').is_some_and(is_count) || !given.is_empty() && given.chars().all(|c| c.is_ascii_digit());
    Some(match *verb {
        "MERGE" => format!("{verbs}; PREPARE the MERGE, and use FOR with its EXECUTE"),
        "SELECT" | "WITH" => "FOR cannot be used in a SELECT statement (Pro*COBOL Programmer's Guide 10.2, 7-13); declare a cursor, and use FOR with its FETCH".to_string(),
        v if OTHERS.contains(&v) => verbs.to_string(),
        // The rest of the statement is not read.
        _ if is_read => return None,
        _ => count.to_string(),
    })
}

/// Whether an item is declared `SQL TYPE IS BINARY(n)`, `VARBINARY(n)` or `LONG-VARBINARY(n)` (BINARY SQL 型,
/// VARBINARY SQL 型 and LONG-VARBINARY SQL 型, GUID-77D1F850, GUID-B5BE97B5, GUID-03F56450 of Visual COBOL 11.0).
fn is_sql_binary(node: &Rc<Tree>) -> bool {
    sql_type_of(node).is_some_and(|t| ["BINARY", "VARBINARY", "LONG-VARBINARY"].contains(&t.as_str()))
}

/// The word after `SQL TYPE IS` in the declaration of an item, upper case. TYPE and IS may be left out with OpenESQL.
fn sql_type_of(node: &Rc<Tree>) -> Option<String> {
    let declared = below(&node.child_named("usageClause")?, "sqlType")?;
    let words = upper(&declared);
    let mut words = words.split(|ch: char| ch.is_whitespace() || ch == '(').filter(|w| !matches!(*w, "" | "SQL" | "TYPE" | "IS"));
    words.next().map(str::to_string)
}

/// See [`SqlFormKind`]; `None` for an item of another type, or of none.
fn sql_form_kind(node: &Rc<Tree>) -> Option<SqlFormKind> {
    Some(match sql_type_of(node)?.as_str() {
        "CHAR-VARYING" => SqlFormKind::CharVarying,
        "LONG-VARCHAR" => SqlFormKind::LongVarchar,
        "DATE" | "TIME" | "TIMESTAMP" | "TIMESTAMP-OFFSET" => SqlFormKind::Datetime,
        "DATE-RECORD" => SqlFormKind::DateRecord,
        "TIME-RECORD" => SqlFormKind::TimeRecord,
        "TIMESTAMP-RECORD" => SqlFormKind::TimestampRecord,
        "TIMESTAMP-OFFSET-RECORD" => SqlFormKind::TimestampOffsetRecord,
        _ => return None,
    })
}

/// Whether a host variable is after INTO of FETCH or of a singleton SELECT.
fn is_into_of_fetch_or_select(spec: &Rc<Tree>) -> bool {
    std::iter::successors(spec.parent(), |n| n.parent()).any(|n| {
        n.is_node_named("fetchInto")
            || (n.is_node_named("into") && n.parent().is_some_and(|p| p.is_node_named("selectStatement") || p.is_node_named("withSelectStatement")))
    })
}

/// The subscripts of the first one in a table.
fn first(is_table: bool) -> Vec<Expression> {
    if is_table { vec![Expression::Number(Decimal::new(1, 0))] } else { Vec::new() }
}

/// Whether the descriptor which a clause names is an SQLDA of Oracle dynamic SQL Method 4:
/// the name of a group item of the program, without a colon or quotes (Pro*COBOL Programmer's
/// Guide 11-22). A descriptor of ANSI dynamic SQL is named by a literal or a host variable.
fn is_oracle_sqlda_name(clause: &Rc<Tree>) -> bool {
    below(clause, "descriptorName").is_some_and(|n| {
        let text = upper(&n);
        !text.starts_with(':') && !text.starts_with('\'') && !text.starts_with('"') && !text.starts_with('[')
    })
}

fn cursor_of(d: &Rc<Tree>, query: Query, cased: CursorNames, open_esql: Option<OpenEsqlOptions>) -> Result<Cursor> {
    let says = |clause: &str, text: &str| d.child_named(clause).is_some_and(|c| upper(&c) == text);
    // KEYSET, DYNAMIC and STATIC of OpenESQL scroll; FORWARD is DYNAMIC which only goes forward
    // (SET SCROLLOPTION of Visual COBOL 11.0).
    let declared = says("scrollability", "SCROLL") || ["KEYSET", "DYNAMIC", "STATIC"].iter().any(|w| says("cursorScrolling", w));
    let forward = says("scrollability", "NO SCROLL") || says("cursorScrolling", "FORWARD");
    // The scroll option which it names, which a database through ODBC asks the driver for (DECLARE
    // CURSOR, vrs1742952484075 of Visual COBOL 12.0).
    let scroll_option = ["KEYSET", "DYNAMIC", "STATIC", "FORWARD"].into_iter().find(|w| says("cursorScrolling", w)).or(says("scrollability", "SCROLL").then_some("SCROLL")).map(str::to_string);
    // Otherwise BEHAVIOR of OpenESQL chooses the database cursor, by whether the cursor is updatable
    // (HRDBRHSQLO08, BKDBDBESQL08F001).
    let by_behavior = || match (open_esql, updatability(d)) {
        (Some(o), Some(updates)) => o.cursor_scrolls(updates),
        _ => false,
    };
    let scrolls = declared || (!forward && by_behavior());
    // Whether BEHAVIOR makes it updatable, and the concurrency of DECLARE CURSOR, which a database
    // through ODBC passes to the driver (HRDBRHSQLO08, vrs1742952484075 of Visual COBOL 12.0).
    let updates = open_esql.filter(|o| !o.unoptimized).and_then(|o| updatability(d).map(|u| o.cursor_updates(u)));
    let concurrency = d.child_named("cursorConcurrency").map(|c| match upper(&c).split_whitespace().collect::<String>().as_str() {
        "LOCKCC" => "LOCK".to_string(),
        other => other.to_string(),
    });
    let sensitivity = d.child_named("sensitivity").map(|c| upper(&c).split_whitespace().collect::<Vec<_>>().join(" "));
    // SENSITIVE alone is SENSITIVE DYNAMIC.
    let counts_rows = match sensitivity.as_deref() {
        _ if !scrolls => Some(false),
        Some("INSENSITIVE" | "SENSITIVE STATIC") => Some(true),
        Some("SENSITIVE" | "SENSITIVE DYNAMIC") => Some(false),
        _ => None,
    };
    Ok(Cursor {
        name: cursor_name(&*part(d, "cursorName")?, cased),
        query,
        holds: says("holdability", "WITH HOLD"),
        scrolls,
        scroll_option,
        updates,
        concurrency,
        written: text_of(&*part(d, "cursorName")?),
        sensitive: match sensitivity.as_deref() {
            Some("SENSITIVE") => Some(true),
            Some("INSENSITIVE") => Some(false),
            _ => None,
        },
        counts_rows,
        has_rowsets: d.has_child("positioning"),
        is_foreign: false,
        at: None,
        current_of: false,
        row_fetches: false,
        table_fetches: false,
        locators: Vec::new(),
        nationals: Vec::new(),
        raws: Vec::new(),
    })
}

/// Whether the query of a cursor is FOR UPDATE (`Some(Some(true))`), FOR READ ONLY or FOR FETCH ONLY, or neither
/// (`Some(None)`), for DEF_CURSOR of OpenESQL (BKDBDBESQL08F001); READ ONLY and FAST FORWARD of OpenESQL are
/// read only. `None` when it cannot be told here: a prepared statement without the clause, which has it in its text, a query which
/// is not a SELECT, or another concurrency, which the pages do not tell of.
fn updatability(d: &Rc<Tree>) -> Option<Option<bool>> {
    let concurrency = d.child_named("cursorConcurrency").map(|c| upper(&c).split_whitespace().collect::<String>());
    let query = d.child_named("queryExpression")?;
    let select = query.child_named("selectStatement").or_else(|| query.child_named("withSelectStatement"));
    let clause = match (&select, query.child_named("cursorTail")) {
        (Some(s), _) => s.child_named("updatability").map(|u| upper(&u)),
        (None, Some(tail)) => Some(upper(&tail)).filter(|t| t.contains("FOR ")),
        (None, None) if query.has_child("subquery") => None,
        // OpenESQL: a prepared statement with the clause after its name (vrs1742952484075 of Visual COBOL 12.0).
        (None, None) if query.has_child("preparedUpdatability") => query.child_named("preparedUpdatability").map(|u| upper(&u)),
        (None, None) => return None,
    };
    let words = clause.map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "));
    let by_clause = match words.as_deref() {
        None => None,
        Some(w) if w.contains("FOR UPDATE") => Some(true),
        Some(w) if w.contains("FOR READ ONLY") || w.contains("FOR FETCH ONLY") => Some(false),
        Some(_) => None,
    };
    match concurrency.as_deref() {
        None => Some(by_clause),
        Some("READONLY" | "FASTFORWARD") if by_clause != Some(true) => Some(Some(false)),
        Some(_) => None,
    }
}

/// The declarations of cursors in a program, without those of the programs in it.
fn declarations(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" => {}
            "execSQLStatement" => out.extend(c.descendant(&["sqlStatement", "declareCursorStatement"])),
            _ => declarations(&c, out),
        }
    }
}

/// How the names of cursors are told apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CursorNames {
    /// CURSORCASE of OpenESQL: by case (HRDBRHSQLO0F of Visual COBOL 11.0).
    AsWritten,
    Upper,
    /// Pro*COBOL: "They can be any length, but only the first 31 characters are significant" (Programmer's Guide 10.2, 5-9).
    First31,
}

/// The name of a cursor, as it is told apart from others.
fn cursor_name(name: &Tree, names: CursorNames) -> String {
    match names {
        CursorNames::AsWritten => text_of(name),
        CursorNames::Upper => upper(name),
        CursorNames::First31 => upper(name).chars().take(31).collect(),
    }
}

fn own_declaration(program: &Rc<Tree>, cursor: &str, cased: CursorNames) -> Option<Rc<Tree>> {
    let mut all = Vec::new();
    declarations(program, &mut all);
    all.into_iter().find(|d| d.child_named("cursorName").is_some_and(|n| cursor_name(&n, cased) == cursor))
}

fn host_names(node: &Rc<Tree>, out: &mut Vec<String>) {
    for c in node.children() {
        if c.is_node_named("hostParameterSpecification") { out.push(host_name(&c)) } else { host_names(&c, out) }
    }
}

/// The SQLCA which the preprocessor of HiRDB adds to a program: its size, and its parts.
/// Appendix A.2 of the HiRDB Version 10 UAP Development Guide.
pub(crate) fn hirdb_area(external: ExternalId, repr: Repr) -> (usize, Vec<Place>) {
    let number = |digits| Kind::Number(Number { repr, digits, scale: 0, signed: true, signs: Signs::Ascii });
    let mut all = vec![
        ("SQLCAIDC".to_string(), 5, Kind::Text),
        ("SQLCAIDS".to_string(), 2, Kind::Text),
        ("SQLCAIDE".to_string(), 1, Kind::Text),
        ("SQLCABC".to_string(), 4, number(9)),
        ("SQLCODE".to_string(), 4, number(9)),
        ("SQLERRML".to_string(), 2, number(4)),
        ("SQLERRMC".to_string(), 254, Kind::Text),
        ("SQLERRP".to_string(), 8, Kind::Text),
        ("SQLERRD".to_string(), 4, number(9)),
    ];
    all.extend("0123456789ABCDEF".chars().map(|c| (format!("SQLWARN{c}"), 1, Kind::Text)));
    all.push(("SQLCASYS1".to_string(), 16, Kind::Text));
    let place = |name: &str, address, size, kind| Place {
        name: name.into(),
        area: Area::External(external),
        address,
        size,
        kind: Rc::new(kind),
        subscripts: Vec::new(),
        cut: None,
        slides: None,
        part: None,
        item: None,
    };
    let (mut out, mut address) = (Vec::new(), 0);
    for (name, size, kind) in all {
        let mut p = place(&name, address, size, kind);
        let times = if name == "SQLERRD" { 6 } else { 1 };
        if times > 1 {
            p.subscripts = vec![Subscript { index: None, value: Expression::Number(Decimal::new(1, 0)), max: times as u64, stride: size, within: None, is_asked: true }];
        }
        out.push(p);
        address += size * times;
    }
    let groups = [
        ("SQLCA", "SQLCAIDC", "SQLCASYS1"),
        ("SQLCAID", "SQLCAIDC", "SQLCAIDE"),
        ("SQLERRM", "SQLERRML", "SQLERRMC"),
        ("SQLWARN", "SQLWARN0", "SQLWARN7"),
        ("SQLEXT", "SQLWARN8", "SQLWARNF"),
    ];
    for (group, from, to) in groups {
        let of = |name: &str| out.iter().find(|p| p.name == name).expect("it is one of them");
        let (start, end) = (of(from).address, of(to).address + of(to).size);
        out.push(place(group, start, end - start, Kind::Text));
    }
    (address, out)
}

/// The cursors of `CURRENT OF` in `node`, by [`cursor_name`].
fn names_of_current_of(node: &Rc<Tree>, out: &mut Vec<String>, cased: CursorNames) {
    for c in node.children() {
        if c.is_node_named("cursorName") && node.is_node_named("where") {
            out.push(cursor_name(&c, cased));
        } else {
            names_of_current_of(&c, out, cased);
        }
    }
}

/// What a handle of a pseudotype of Pro*COBOL is for.
fn handle_kind(pseudo: Option<SqlPseudo>) -> Option<HandleKind> {
    pseudo.map(|p| match p {
        SqlPseudo::Context => HandleKind::Context,
        SqlPseudo::Cursor => HandleKind::Cursor,
        SqlPseudo::Rowid => HandleKind::Rowid,
        SqlPseudo::Blob => HandleKind::Blob,
        SqlPseudo::Clob => HandleKind::Clob,
        SqlPseudo::Nclob => HandleKind::Nclob,
        SqlPseudo::Bfile => HandleKind::Bfile,
    })
}

/// Whether a text of SQL, whose lines are joined, has `--` which starts a comment: outside of literals, quoted names and the names of host
/// variables with their colon, `:A--B`, which the database does not get.
fn has_line_comment(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '$' | '#');
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        match (quote, chars[i]) {
            (Some(q), c) => quote = quote.filter(|_| c != q),
            (None, c @ ('\'' | '"')) => quote = Some(c),
            (None, ':') => {
                let end = (i + 1..chars.len()).find(|&j| !is_name(chars[j])).unwrap_or(chars.len());
                i = (i..end).rev().find(|&j| chars[j] != '-').unwrap_or(i);
            }
            (None, '-') if chars.get(i + 1) == Some(&'-') => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::unspecified::Registry;

    /// The levels which a statement carries to run time (docs/unspecified-behaviour.md, "Configuration"): one which is missing is read
    /// as `refuse`, in Java too, so a point whose default is another one is always there, also with a `refuse` which was chosen.
    #[test]
    fn a_chosen_refuse_reaches_the_run() {
        let mut made = Registry::default();
        let point = |code: &str, more: &str| {
            format!("[{code}]\nname = \"unspecified.sql.{code}\"\nclass = \"unknown\"\nscope = \"SQL\"\nwhat = \"w\"\nsearched = \"s\"\nvalues = [\"a\"]\n{more}[{code}.unguaranteed]\nvalue = \"a\"\nwhy = \"y\"\n")
        };
        made.add("sql", &(point("USQ900", "default = \"unguaranteed\"\n") + &point("USQ901", ""))).unwrap();
        for (given, expected) in [
            (None, &[("USQ900", "unguaranteed")][..]),
            (Some("USQ900=refuse"), &[("USQ900", "refuse")]),
            (Some("refuse"), &[("USQ900", "refuse")]),
            (Some("unguaranteed"), &[("USQ900", "unguaranteed"), ("USQ901", "unguaranteed")]),
        ] {
            let mut policy = Policy::default();
            // USQ900 is in no registry but that of the test, so its key is set as `take` would.
            match given.and_then(|g| g.split_once('=')) {
                Some((code, level)) => _ = policy.command.rules.insert(code.into(), Level::of(level).unwrap()),
                None => given.into_iter().for_each(|g| policy.take(g).unwrap()),
            }
            let carried = carried(made.points(), &policy);
            assert_eq!(carried.iter().map(|(c, l)| (c.as_str(), l.as_str())).collect::<Vec<_>>(), expected, "{given:?}");
        }
    }
}
