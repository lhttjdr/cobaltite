//! OpenESQL, the SQL precompiler of Micro Focus, for strict mode (`--sql openesql`), by the pages
//! of Visual COBOL 11.0 (Japanese, `reference/micro-focus/visual-cobol-11.0-ja`, and amc VC110).
//!
//! - Its keywords "cannot be used in the program for other purposes" (BKDBDBESQLS010:
//!   "これらのキーワードはプログラム内で他の用途に使用することはできません"). The list is that of
//!   HRDBRHESQL14: the words OpenESQL recognizes, and those which the ODBC specification reserves
//!   for ODBC function calls. The page is the same in Visual COBOL 6.0, 10.0 and 11.0, in Japanese,
//!   and in English (the topic "Keywords" of Visual COBOL 11.0 for Eclipse, docs.rocketsoftware.com).
//!   They are reported as names in SQL: of cursors, statements and databases, and of database
//!   objects. Not as host variables, as the pages themselves have `PREPARE stmt1 FROM :statement`
//!   (HRDBRHESQL0M), `DESCRIBE stmt1 INTO :sqlda` (HRDBRHESQL0C) and `GET HENV INTO :HENV`
//!   (HRDBRHESQL27); nor in double quotes, where a name is no word.
//! - The statements of 埋め込み SQL 文 (HRDBRHESQL25, and SET ERRORMAP under it) are taken as their
//!   syntax diagrams draw them (the test `diagrams_of_open_esql`), and what the grammar takes
//!   beyond them, which no other of those pages has either, is reported ([`beyond_the_pages`]):
//!   where FOR and AT go, and the words of the statements which OpenESQL processes itself.
//! - The statements of other precompilers are reported ([`elsewhere`]): VAR, blocks of PL/SQL,
//!   RETURNING and host variables without a colon, which OpenESQL takes only with PROCOB, for
//!   .NET with DBMAN=ADO; ALLOCATE CURSOR and ASSOCIATE LOCATORS, only for SQL CLR stored
//!   procedures with DIALECT=MAINFRAME of Enterprise Developer; and those which no page has, as
//!   TYPE, ARRAYLEN, CONTEXT, the descriptors of ALLOCATE, GET and SET DESCRIPTOR, and LOB.
//!   DECLARE TABLE is taken outside the procedure division and SELECT inside it (COBES0115,
//!   COBES0114).
//! - Other SQL is not checked: INSERT and UPDATE go to the ODBC driver as they are, whose
//!   documents give their syntax (HRDBRHESQL0K, HRDBRHESQL11), and only with the directive
//!   SQL(CHECK) is each statement sent to the database when compiling (HRDBRHSQLO09; NOCHECK is
//!   the default). So in them only FOR and AT are checked, and a statement which no page has, as
//!   CREATE TABLE, not at all.

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

/// Where the pages are.
const PAGES: &str = "HRDBRHESQL14 and BKDBDBESQLS010 of Visual COBOL 11.0";

/// Host variables, which may have the names of keywords.
const HOST_VARIABLES: &[&str] = &["hostParameterName", "bareHostParameterName"];

/// The names in SQL which the keywords cannot be: of cursors, statements, descriptors and
/// databases, which are for the precompiler, and of database objects (a table, its schema and
/// alias, a column of DECLARE TABLE, of the list of INSERT or of SET, and the alias of a column).
const NAME_PLACES: &[&str] = &[
    "cursorName", "statementName", "descriptorName", "databaseName", "tableName", "schemaName", "catalogName", "correlationName",
    "columnAlias", "columnName", "insertColumns", "assignmentTargets",
];

/// The statements whose own identifier is the name of a prepared statement: PREPARE s FROM
/// and EXECUTE s.
const NAMING_STATEMENTS: &[&str] = &["prepareStatement", "executeStatement"];

/// The text of a name, and whether it is delimited (in double quotes or brackets).
fn name_of(identifier: &Rc<Tree>) -> (String, bool) {
    let delimited = identifier.children().iter().any(|c| c.is_node_named("delimitedIdentifier"));
    (identifier.program_text().trim().to_uppercase(), delimited)
}

/// Why OpenESQL does not take the word as a name, if it is one of its keywords.
fn said(word: &str) -> Option<String> {
    if OPENESQL.contains(&word) {
        Some(format!("{word}: a keyword of OpenESQL, which it does not take as a name in SQL ({PAGES})."))
    } else if ODBC.contains(&word) {
        Some(format!("{word}: reserved for ODBC function calls by the ODBC specification, so OpenESQL does not take it as a name in SQL ({PAGES})."))
    } else {
        None
    }
}

/// The keywords of OpenESQL which the program has as names in SQL, with where they are.
pub fn objections(tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
    let mut out = Vec::new();
    // The node; whether it is in SQL, in a host variable, and in a place of names.
    let mut todo = vec![(tree.clone(), false, false, false)];
    while let Some((node, in_sql, in_host, in_place)) = todo.pop() {
        let in_sql = in_sql || node.is_node_named("execSQLStatement");
        let in_host = in_host || HOST_VARIABLES.iter().any(|n| node.is_node_named(n));
        let in_place = in_place || NAME_PLACES.iter().any(|n| node.is_node_named(n));
        if in_sql && node.is_node_named("identifier") {
            let (word, delimited) = name_of(&node);
            if in_place && !in_host && !delimited {
                if let (Some(say), Some(token)) = (said(&word), node.start_token()) {
                    out.push((token, say));
                }
            }
            continue;
        }
        let naming = NAMING_STATEMENTS.iter().any(|n| node.is_node_named(n));
        for c in node.children().into_iter().rev().filter(|c| c.is_node()) {
            let names = naming && c.is_node_named("identifier");
            todo.push((c, in_sql, in_host, in_place || names));
        }
    }
    out.extend(beyond_the_pages(tree));
    out
}

/// The pages which draw `FOR :host_integer`: CALL, DELETE (検索), EXECSP, EXECUTE, EXECUTE
/// IMMEDIATE, FETCH, INSERT, SELECT INTO, UPDATE and INTO.
const FOR_PAGES: &str = "HRDBRHESQL04, HRDBRHESQL0B, HRDBRHESQL0F, HRDBRHESQL0G, HRDBRHESQL0H, HRDBRHESQL0I, HRDBRHESQL0K, \
                         HRDBRHESQL0T, HRDBRHESQL10, HRDBRHESQL11 and GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0";

/// The pages which draw `AT db_name`: CLOSE, COMMIT, DECLARE CURSOR, DELETE, FETCH, INSERT,
/// ROLLBACK, SELECT DISTINCT, SELECT INTO, UPDATE, SAVEPOINT, INTO, SET host_variable, GET NEXT
/// RESULT SET and PERSIST.
const AT_PAGES: &str = "HRDBRHESQL05, HRDBRHESQL06, HRDBRHESQL08, HRDBRHESQL0A, HRDBRHESQL0B, HRDBRHESQL0I, HRDBRHESQL0K, \
                        HRDBRHESQL0R, HRDBRHESQL0S, HRDBRHESQL0T, HRDBRHESQL10, HRDBRHESQL11, GUID-39A10776-1CF9-498F-8FD0-200901420695, \
                        GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0, GUID-AA126AF6-2606-4761-BB75-556E77930D79, \
                        GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4 and BKDBDBESQLS027";

/// The statements of OpenESQL which have a page, by the rule of the grammar, with the pages;
/// their FOR and AT are checked. Other statements, as CREATE TABLE, go to the driver.
const STATEMENTS: &[(&str, &str)] = &[
    ("callStatement", "HRDBRHESQL04"),
    ("closeStatement", "HRDBRHESQL05"),
    ("commitStatement", "HRDBRHESQL06"),
    ("connectStatement", "HRDBRHESQL07"),
    ("declareCursorStatement", "HRDBRHESQL08 and HRDBRHESQL0S"),
    ("declareDatabaseStatement", "HRDBRHESQL09"),
    ("deleteStatement", "HRDBRHESQL0A and HRDBRHESQL0B"),
    ("describeStatement", "HRDBRHESQL0C"),
    ("disconnectStatement", "HRDBRHESQL0D"),
    ("declareSectionStatement", "HRDBRHESQL02 and HRDBRHESQL0E"),
    ("beginTransactionStatement", "HRDBRHESQL03"),
    ("execspStatement", "HRDBRHESQL0F"),
    ("executeStatement", "HRDBRHESQL0G"),
    ("executeImmediateStatement", "HRDBRHESQL0H"),
    ("fetchStatement", "HRDBRHESQL0I"),
    ("includeStatement", "HRDBRHESQL0J"),
    ("insertStatement", "HRDBRHESQL0K"),
    ("openStatement", "HRDBRHESQL0L"),
    ("prepareStatement", "HRDBRHESQL0M"),
    ("queryOdbcStatement", "HRDBRHESQL0N"),
    ("rollbackStatement", "HRDBRHESQL0R"),
    ("selectStatement", "HRDBRHESQL0T"),
    (
        "setStatement",
        "HRDBRHESQL0U, HRDBRHESQL0V, HRDBRHESQL0W, HRDBRHESQL0X, HRDBRHESQL0Y, HRDBRHESQL0Z, HRDBRHESQL43, \
         GUID-AA126AF6-2606-4761-BB75-556E77930D79 and GUID-C41FBEED-1A2A-44FE-88FE-AFED7944B7EE",
    ),
    ("updateStatement", "HRDBRHESQL10 and HRDBRHESQL11"),
    ("wheneverStatement", "HRDBRHESQL12"),
    ("getHandleStatement", "HRDBRHESQL26, HRDBRHESQL27 and HRDBRHESQL3D"),
    ("bindConnectionStatement", "HRDBRHESQL33"),
    ("unbindConnectionStatement", "HRDBRHESQL3Y"),
    ("savepointStatement", "GUID-39A10776-1CF9-498F-8FD0-200901420695"),
    ("releaseStatement", "GUID-39A10776-1CF9-498F-8FD0-200901420695"),
    ("resetConnectionStatement", "GUID-441E95BE-12A2-4563-8E3A-7474D97ED878"),
    ("getDiagnosticsStatement", "GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858"),
    ("declareStatementStatement", "GUID-55F0285A-D7F9-4903-886C-9C3CE3437E41"),
    ("intoStatement", "GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0"),
    ("getNextResultSetStatement", "GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4"),
    ("syncpointStatement", "GUID-D663F827-68E1-4293-962E-4A5ADD8CFDCC"),
    ("persistStatement", "BKDBDBESQLS027"),
];

/// The statements whose pages draw FOR (see [`FOR_PAGES`]); DELETE only as DELETE (検索), SELECT
/// only as SELECT INTO.
const WITH_FOR: &[&str] = &[
    "callStatement", "deleteStatement", "execspStatement", "executeStatement", "executeImmediateStatement", "fetchStatement",
    "insertStatement", "selectStatement", "updateStatement", "intoStatement",
];

/// The statements whose pages draw AT (see [`AT_PAGES`]); SET only as SET host_variable.
const WITH_AT: &[&str] = &[
    "closeStatement", "commitStatement", "declareCursorStatement", "deleteStatement", "fetchStatement", "insertStatement",
    "rollbackStatement", "selectStatement", "updateStatement", "savepointStatement", "releaseStatement", "intoStatement",
    "setStatement", "getNextResultSetStatement", "persistStatement",
];

/// The options of SET OPTION (HRDBRHESQL0X), and those of SET host_variable (GUID-AA126AF6).
const OPTIONS: &[&str] = &["QUERYTIME", "LOGINTIME", "APPLICATION", "HOST", "DATE", "TIME", "DATEDELIM", "TIMEDELIM", "TSTAMPSEP", "DETECTDATE"];
const INFORMATION_OPTIONS: &[&str] = &["DATE", "TIME", "DATEDELIM", "TIMEDELIM", "TSTAMPSEP", "DETECTDATE"];
/// The formats of DATE and TIME, and the values of DETECTDATE.
const FORMATS: &[&str] = &["USA", "EUR", "JIS", "ODBC", "EXTERNAL", "ISO", "DEFAULT"];
const DETECTDATE: &[&str] = &["CLIENT", "SERVER", "OFF"];

/// The items of GET DIAGNOSTICS (GUID-4A30C0B6): of the statement, and of a condition.
const STATEMENT_ITEMS: &[&str] = &["ROW_COUNT", "NUMBER"];
const CONDITION_ITEMS: &[&str] =
    &["DB2_RETURNED_SQLCODE", "RETURNED_SQLCODE", "RETURNED_SQLSTATE", "MESSAGE_TEXT", "DB2_ROW_NUMBER", "ROW_NUMBER", "COLUMN_NUMBER"];

/// The words of a node which are its own, not of a node in it, in capitals, with their tokens.
fn words(node: &Rc<Tree>) -> Vec<(String, TokenRef)> {
    node.child_tokens().into_iter().filter(|t| !t.text().trim().is_empty()).map(|t| (t.text().trim().to_uppercase(), t)).collect()
}

/// The text of a node, in capitals, its words with one space between them.
fn text(node: &Rc<Tree>) -> String {
    node.program_text().split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase()
}

/// The first node in the tree with this name, the tree itself included.
fn first(tree: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if tree.is_node_named(name) {
        return Some(tree.clone());
    }
    tree.children().iter().find_map(|c| first(c, name))
}

/// Whether the text after the word is one host variable, as `:stmt_hvar` and `:hvar` are
/// (HRDBRHESQL0H, HRDBRHESQL0M).
fn host_variable_after(node: &Rc<Tree>, word: &str) -> bool {
    let all = text(node);
    let rest = all.split_once(&format!("{word} ")).map_or("", |(_, r)| r);
    // Any host variable of the statement, as INTO :sqlda of PREPARE comes before FROM :hvar.
    fn is_rest(node: &Rc<Tree>, rest: &str) -> bool {
        (node.is_node_named("hostParameterSpecification") && text(node) == rest) || node.children().iter().any(|c| is_rest(c, rest))
    }
    is_rest(node, rest)
}

/// What OpenESQL does not take in its statements, with where it is: what the grammar takes
/// beyond their syntax diagrams (the pages of [`STATEMENTS`]), which no other page has either;
/// the statements of other precompilers ([`elsewhere`]); and DECLARE TABLE and SELECT where
/// OpenESQL does not take them.
pub fn beyond_the_pages(tree: &Rc<Tree>) -> Vec<(TokenRef, String)> {
    let mut out = Vec::new();
    // The node, and whether it is in the procedure division.
    let mut todo = vec![(tree.clone(), false)];
    while let Some((node, in_procedure)) = todo.pop() {
        let in_procedure = in_procedure || node.is_node_named("procedureDivision");
        if node.is_node_named("execSQLStatement") && !node.has_child("sqlStatement") {
            // EXEC SQL TYPE of Pro*C, which the grammar does not have: no page of OpenESQL has it.
            if let Some(u) = node.child_named("unknown").filter(|u| text(u).split(' ').next() == Some("TYPE")) {
                if let Some(t) = u.start_token() {
                    out.push((t, format!("TYPE: {NO_PAGE}.")));
                }
            }
        }
        // EXEC ADO, the embedded ADO statements of Enterprise Developer 2.1 to 2.3 and of the
        // English pages of 7.0 and 8.0 (BIND, GET and UNBIND CONNECTION, HRDBRHESQL33,
        // HRDBRHESQL3D, HRDBRHESQL3Y), whose objects are of ADO.NET; "Available when the Mode
        // OpenESQL Assistant Option is set to ADO.NET" (GUID-85E9CEC5 of Enterprise Developer 7.0).
        if node.is_node_named("execTextDataStatement") && node.child_named("textName").is_some_and(|n| text(&n) == "ADO") {
            if let Some(t) = node.start_token() {
                out.push((t, format!(
                    "EXEC ADO: the embedded ADO statements are of ADO.NET (HRDBRHESQL33 of Enterprise Developer 2.3, \
                     GUID-85E9CEC5-EE5F-48E5-BD95-D111546351BA of Enterprise Developer 7.0), for .NET; {NATIVE}."
                )));
            }
        }
        // The statement prefixes, which "must be used in conjunction with the DIALECT compiler
        // directive option" (omn1742951800388, pul1742952785439 of Enterprise Developer 12.0), an
        // option of Enterprise Developer which Visual COBOL 11.0 does not have (HRDBRHSQLO03).
        if node.is_node_named("execSQLStatement") {
            for p in node.children_named("statementPrefix") {
                if let Some(t) = p.start_token() {
                    out.push((t, format!(
                        "{}: a statement prefix, which OpenESQL takes only with the DIALECT directive of Enterprise Developer \
                         (omn1742951800388, pul1742952785439 of Enterprise Developer 12.0), an option which HRDBRHSQLO03 of Visual COBOL 11.0 does not have.",
                        text(&p)
                    )));
                }
            }
        }
        if node.is_node_named("sqlStatement") {
            statement(&node, &mut out);
            placed(&node, in_procedure, &mut out);
            continue;
        }
        todo.extend(node.children().into_iter().rev().filter(|c| c.is_node()).map(|c| (c, in_procedure)));
    }
    out
}

/// What was searched for the statements which no page of OpenESQL has.
const NO_PAGE: &str = "no page of OpenESQL has this statement (searched: every page of Visual COBOL 3.0 to 12.0 and \
                       Enterprise Developer 2.3 to 12.0, in Japanese and English, and of Net Express and Server Express)";

/// The statements of other precompilers which no page of OpenESQL has, by the rule of the grammar.
const NO_PAGES: &[(&str, &str)] = &[
    ("arraylenStatement", "ARRAYLEN"),
    ("contextStatement", "CONTEXT"),
    ("enableThreadsStatement", "ENABLE THREADS"),
    ("allocateDescriptorStatement", "ALLOCATE DESCRIPTOR"),
    ("deallocateDescriptorStatement", "DEALLOCATE DESCRIPTOR"),
    ("getDescriptorStatement", "GET DESCRIPTOR"),
    ("setDescriptorStatement", "SET DESCRIPTOR"),
    ("lobStatement", "LOB"),
    ("allocateHostStatement", "ALLOCATE"),
    ("freeHostStatement", "FREE"),
];

/// What OpenESQL takes only with PROCOB: "Applies to .NET applications only", "To use PROCOB,
/// you must set DBMAN=ADO" (PROCOB, GUID-3492935C of Enterprise Developer 7.0; the same in 8.0 to
/// 10.0 and Visual COBOL 12.0, and not in the directives of Visual COBOL 11.0, HRDBRHSQLO03).
const PROCOB: &str = "OpenESQL takes this only with the directive PROCOB, which needs DBMAN=ADO and is for .NET only \
                      (GUID-3492935C-7CBE-4055-A831-B2892E9EB056 of Enterprise Developer 7.0; HRDBRHSQLO03 of Visual COBOL 11.0 has no PROCOB)";

/// What OpenESQL of native code has: DBMAN=ODBC, its default, of the options of HRDBRHSQLO03.
const NATIVE: &str = "OpenESQL of native code has DBMAN=ODBC (HRDBRHSQLO03 of Visual COBOL 11.0)";

/// The statements which OpenESQL takes only with PROCOB: "Accepts Oracle EXEC SQL VAR
/// statements", "Supports anonymous PL/SQL block invocations".
const PROCOB_STATEMENTS: &[(&str, &str)] = &[("varStatement", "VAR"), ("plsqlBlockStatement", "a block of PL/SQL")];

/// What OpenESQL takes only in a SQL CLR stored procedure, compiled with DIALECT=MAINFRAME, an
/// option of Enterprise Developer which Visual COBOL 11.0 does not have (HRDBRHSQLO03): ALLOCATE
/// CURSOR and ASSOCIATE LOCATORS ("結果セットを返し DBMAN=ODBC および DIALECT=MAINFRAME でコンパイルされる
/// SQL CLR ストアド プロシージャを呼び出すクライアント アプリケーションでサポートされます").
const MAINFRAME_STATEMENTS: &[(&str, &str)] = &[
    ("allocateCursorStatement", "ALLOCATE CURSOR (GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41"),
    ("associateLocatorsStatement", "ASSOCIATE LOCATORS (GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0"),
];

/// The statements of other precompilers: by [`NO_PAGES`], [`PROCOB_STATEMENTS`] and
/// [`MAINFRAME_STATEMENTS`].
fn elsewhere(s: &Rc<Tree>, out: &mut Vec<(TokenRef, String)>) {
    if let Some((_, what)) = NO_PAGES.iter().find(|(k, _)| s.is_node_named(k)) {
        if let Some(t) = s.start_token() {
            out.push((t, format!("{what}: {NO_PAGE}.")));
        }
    }
    if let Some((_, what)) = PROCOB_STATEMENTS.iter().find(|(k, _)| s.is_node_named(k)) {
        if let Some(t) = s.start_token() {
            out.push((t, format!("{what}: {PROCOB}.")));
        }
    }
    if let Some((_, what)) = MAINFRAME_STATEMENTS.iter().find(|(k, _)| s.is_node_named(k)) {
        if let Some(t) = s.start_token() {
            out.push((t, format!(
                "{what} of Enterprise Developer 11.0): OpenESQL takes this only in a client of a SQL CLR stored procedure compiled with \
                 DBMAN=ODBC and DIALECT=MAINFRAME, an option which HRDBRHSQLO03 of Visual COBOL 11.0 does not have."
            )));
        }
    }
}

/// Where the statement is: "EXEC SQL DECLARE TABLE などの SQL 文が手続き部に記述されています"
/// (COBES0115, HRDBRHSQLE0O), "EXEC SQL SELECT などの SQL 文が作業場所節に記述されています"
/// (COBES0114, HRDBRHSQLE0N).
fn placed(sql: &Rc<Tree>, in_procedure: bool, out: &mut Vec<(TokenRef, String)>) {
    let Some(s) = sql.children().into_iter().find(|c| c.is_node() && !c.is_node_named("atDatabase")) else { return };
    if in_procedure && s.is_node_named("declareTableStatement") {
        put(out, s.start_token(), "DECLARE TABLE in the procedure division", "COBES0115, HRDBRHSQLE0O");
    }
    if !in_procedure && s.is_node_named("selectStatement") {
        put(out, s.start_token(), "SELECT outside the procedure division", "COBES0114, HRDBRHSQLE0N");
    }
}

/// What is said of what OpenESQL does not take.
fn put(out: &mut Vec<(TokenRef, String)>, token: Option<TokenRef>, what: &str, pages: &str) {
    if let Some(token) = token {
        out.push((token, format!("{what}: OpenESQL does not take this ({pages} of Visual COBOL 11.0).")));
    }
}

/// One statement of EXEC SQL: its FOR and AT, and its words, if it is a statement of OpenESQL.
fn statement(sql: &Rc<Tree>, out: &mut Vec<(TokenRef, String)>) {
    let Some(s) = sql.children().into_iter().find(|c| c.is_node() && !c.is_node_named("atDatabase")) else { return };
    elsewhere(&s, out);
    // What only PROCOB takes in INSERT, UPDATE, DELETE, FETCH and SELECT INTO: "Supports
    // RETURNING clauses in INSERT, UPDATE and DELETE statements", "In SQL FETCH and SELECT INTO
    // statements, allows host variables to be specified without a colon (:)".
    if ["insertStatement", "updateStatement", "deleteStatement"].iter().any(|k| s.is_node_named(k)) {
        if let Some(r) = first(&s, "returningClause") {
            if let Some(t) = r.start_token() {
                out.push((t, format!("{}: {PROCOB}.", words(&r).first().map_or("RETURNING", |(w, _)| w.as_str()))));
            }
        }
    }
    if ["fetchStatement", "selectStatement"].iter().any(|k| s.is_node_named(k)) {
        if let Some(b) = first(&s, "bareHostParameterSpecification") {
            if let Some(t) = b.start_token() {
                out.push((t, format!("{}, a host variable without its colon: {PROCOB}.", text(&b))));
            }
        }
    }
    let Some(&(kind, pages)) = STATEMENTS.iter().find(|(k, _)| s.is_node_named(k)) else { return };
    let positioned = matches!(kind, "deleteStatement" | "updateStatement")
        && s.child_named("where").is_some_and(|w| w.has_child("cursorName"));
    // FOR :host_integer, before AT, on the statements whose pages draw it.
    let rows = s.child_named("arrayRows");
    if let Some(r) = &rows {
        let into = kind != "selectStatement" || s.has_child("into");
        if !WITH_FOR.contains(&kind) || !into || (positioned && kind == "deleteStatement") {
            put(out, r.start_token(), "FOR in this statement", FOR_PAGES);
        } else if !r.has_child("hostParameterSpecification") {
            put(out, r.start_token(), &format!("{}, a number", text(r)), &format!("FOR :host_integer of {FOR_PAGES}"));
        }
    }
    // AT db_name, after FOR. In CONNECT, AT is a part of format 2 (HRDBRHESQL07).
    let outer = sql.child_named("atDatabase");
    let inner = s.child_named("atDatabase").filter(|_| kind != "connectStatement");
    for at in outer.iter().chain(inner.iter()) {
        let host = at.has_child("hostParameterSpecification");
        if !WITH_AT.contains(&kind) || (kind == "setStatement" && !s.has_child("hostAssignment")) {
            put(out, at.start_token(), "AT in this statement", AT_PAGES);
        } else if host {
            // "ホスト変数ではなく、識別子にする必要があります" (db_name, HRDBRHESQL09).
            put(out, at.start_token(), &format!("{}, with a host variable", text(at)), "db_name of HRDBRHESQL09");
        }
    }
    if let (Some(at), true) = (&outer, rows.is_some()) {
        put(out, at.start_token(), "AT before FOR", FOR_PAGES);
    }
    let word = |w: &str| words(&s).into_iter().find(|(x, _)| x == w).map(|(_, t)| t);
    let node = |n: &str| s.child_named(n).and_then(|c| c.start_token());
    match kind {
        "declareCursorStatement" => {
            for (n, allowed) in [("sensitivity", &["SENSITIVE", "INSENSITIVE"][..]), ("scrollability", &["SCROLL"]), ("holdability", &["WITH HOLD"])] {
                if let Some(c) = s.child_named(n).filter(|c| !allowed.contains(&text(c).as_str())) {
                    put(out, c.start_token(), &text(&c), pages);
                }
            }
            for n in ["returnability", "positioning"] {
                if let Some(c) = s.child_named(n) {
                    if text(&c) == "WITH RETURN" {
                        // "You can specify WITH RETURN in a SQL CLR stored procedure compiled with the
                        // HCOSS DIALECT=MAINFRAME directive" (HRDBRHESQL08 of the English pages of
                        // Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0).
                        if let Some(t) = c.start_token() {
                            out.push((t, format!(
                                "WITH RETURN: OpenESQL takes this only in a SQL CLR stored procedure, a .NET program, compiled with \
                                 DIALECT=MAINFRAME (HRDBRHESQL08 of Enterprise Developer 7.0 to 10.0); {NATIVE}."
                            )));
                        }
                    } else {
                        put(out, c.start_token(), &text(&c), pages);
                    }
                }
            }
            // "DECLARE CURSOR 文の一部である場合は、FOR 句を使用しないでください" (CALL, EXECSP,
            // EXECUTE, EXECUTE IMMEDIATE and UPDATE).
            if let Some(r) = s.children().iter().find_map(|c| first(c, "arrayRows")) {
                put(out, r.start_token(), "FOR in a statement of DECLARE CURSOR", "HRDBRHESQL04, HRDBRHESQL0F, HRDBRHESQL0G, HRDBRHESQL0H and HRDBRHESQL10");
            }
        }
        "fetchStatement" => {
            for w in ["SENSITIVE", "INSENSITIVE", "FROM"] {
                put(out, word(w), w, pages);
            }
            if let Some(o) = s.child_named("fetchOrientation").filter(|o| !["NEXT", "PRIOR", "PREVIOUS", "FIRST", "LAST"].contains(&text(o).as_str())) {
                put(out, o.start_token(), &text(&o), pages);
            }
            for n in ["rowsetClause", "fetchFor", "cursorVariable"] {
                if let Some(c) = s.child_named(n) {
                    put(out, c.start_token(), &text(&c), pages);
                }
            }
            if let Some(d) = s.child_named("fetchUsingDescriptor") {
                let w: Vec<String> = words(&d).into_iter().map(|(w, _)| w).collect();
                if w != ["USING", "DESCRIPTOR"] {
                    put(out, d.start_token(), &w.join(" "), pages);
                }
            }
            if let Some(b) = s.child_named("fetchInto").and_then(|i| i.child_named("bulkCollect")) {
                put(out, b.start_token(), &text(&b), pages);
            }
        }
        "openStatement" => {
            put(out, node("openInto"), "INTO", pages);
            if let Some(p) = s.child_named("inputUsing").and_then(|u| u.child_named("parameterList")) {
                if let Some((w, t)) = words(&p).into_iter().find(|(w, _)| ["SQL", "GLOBAL", "LOCAL"].contains(&w.as_str())) {
                    put(out, Some(t), &w, pages);
                }
            }
        }
        "closeStatement" => put(out, node("cursorVariable"), "a cursor variable", pages),
        "describeStatement" => {
            for w in ["INPUT", "OUTPUT"] {
                put(out, word(w), w, pages);
            }
            put(out, node("describeUsing"), "USING DESCRIPTOR", pages);
            if let Some((w, t)) = s.child_named("describeInto").into_iter().flat_map(|i| words(&i)).find(|(w, _)| w == "USING") {
                put(out, Some(t), &w, pages);
            }
        }
        "callStatement" => {
            if let Some(c) = s.child_named("hostParameterSpecification") {
                put(out, c.start_token(), "a host variable as the procedure", pages);
            }
            // CALL function_name (parm_list) INTO :result_hvar, format 2 of CALL in Enterprise
            // Developer 7.0 to 10.0 and Visual COBOL 12.0, whose function_name is "A *ProCOBOL
            // database function": "Supports the Pro*COBOL syntax for calling database functions"
            // (PROCOB).
            if let Some(t) = node("callInto") {
                out.push((t, format!("INTO: {PROCOB}.")));
            }
            for a in s.children_named("callArgument") {
                put(out, a.child_named("allColumns").and_then(|c| c.start_token()), "*", pages);
                if let Some((_, t)) = words(&a).into_iter().find(|(w, _)| w == "AS") {
                    put(out, Some(t), "AS with a data type", pages);
                }
            }
        }
        "executeStatement" => {
            for n in ["executeInto", "insertRows", "executeRows"] {
                if let Some(c) = s.child_named(n) {
                    put(out, c.start_token(), &text(&c), pages);
                }
            }
        }
        "executeImmediateStatement" if !host_variable_after(&s, "IMMEDIATE") => {
            put(out, word("IMMEDIATE").and_then(|_| s.children().iter().filter(|c| c.is_node() && !c.is_node_named("arrayRows")).find_map(|c| c.start_token())), "a statement which is not in a host variable", pages);
        }
        "prepareStatement" => {
            put(out, word("ATTRIBUTES"), "ATTRIBUTES", pages);
            if let Some((w, t)) = s.child_named("prepareInto").into_iter().flat_map(|i| words(&i)).find(|(w, _)| w == "USING") {
                put(out, Some(t), &w, pages);
            }
            if !host_variable_after(&s, "FROM") {
                put(out, word("FROM"), "FROM what is not a host variable", pages);
            }
        }
        "wheneverStatement" => {
            if let Some((w, t)) = words(&s).into_iter().find(|(w, _)| ["NOTFOUND", "GO", "STOP", "DO", ":"].contains(&w.as_str())) {
                put(out, Some(t), &w, pages);
            }
            put(out, node("doCall"), "DO CALL", pages);
        }
        "commitStatement" => {
            put(out, word("HOLD"), "HOLD", pages);
            put(out, node("commitComment"), "COMMENT", pages);
            put(out, node("commitForce"), "FORCE", pages);
        }
        "rollbackStatement" => {
            if let Some(to) = word("TO") {
                if word("RELEASE").is_some() {
                    put(out, Some(to), "RELEASE with TO", pages);
                } else if !s.has_child("identifier") {
                    put(out, Some(to), "TO without a name", pages);
                }
            }
        }
        "connectStatement" => connect(&s, pages, out),
        "disconnectStatement" => {
            if words(&s).len() == 1 && !s.has_child("connectionName") {
                put(out, s.start_token(), "DISCONNECT alone", pages);
            }
            if word("ALL").is_some() {
                put(out, word("SQL"), "SQL", pages);
            }
        }
        "setStatement" => set(&s, pages, out),
        "getDiagnosticsStatement" => {
            let items = s.children_named("diagnosticsItem");
            if items.is_empty() {
                put(out, s.start_token(), "GET DIAGNOSTICS without an item", pages);
            }
            let allowed = if word("CONDITION").is_some() { CONDITION_ITEMS } else { STATEMENT_ITEMS };
            for item in items {
                if let Some(n) = item.child_named("itemName").filter(|n| !allowed.contains(&text(n).as_str())) {
                    put(out, n.start_token(), &text(&n), pages);
                }
            }
        }
        // ON ROLLBACK RETAIN LOCKS is drawn after ON ROLLBACK RETAIN CURSORS only.
        "savepointStatement" => {
            let t = text(&s);
            if t.contains("RETAIN LOCKS") && !t.contains("RETAIN CURSORS") {
                put(out, word("ON"), "ON ROLLBACK RETAIN LOCKS without ON ROLLBACK RETAIN CURSORS", pages);
            }
        }
        "releaseStatement" if word("SAVEPOINT").is_none() => put(out, s.start_token(), &text(&s), pages),
        "insertStatement" => {
            // The name of its own which Oracle gives the table of INSERT.
            put(out, node("correlationName"), "a name of its own for the table", pages);
            // And what its 23ai has more.
            let source = s.child_named("insertSource");
            for (name, what) in [("insertSet", "SET instead of VALUES"), ("insertOrder", "BY NAME or BY POSITION"), ("insertMoreRows", "more than one row in VALUES")] {
                put(out, source.as_ref().and_then(|x| x.child_named(name)).and_then(|c| c.start_token()), what, pages);
            }
            if let Some(c) = s.child_named("insertRows") {
                put(out, c.start_token(), &text(&c), pages);
            }
        }
        _ => {}
    }
}

/// CONNECT, by its six formats (HRDBRHESQL07): TO, a user, WITH PROMPT, RESET, DSN and USING.
/// TO without USER is in the example of PERSIST (BKDBDBESQLS027): `connect to "data source"`.
fn connect(s: &Rc<Tree>, pages: &str, out: &mut Vec<(TokenRef, String)>) {
    let all = words(s);
    // What follows CONNECT: a word, or a node (reset, user, prompt), which says the format.
    let parts: Vec<Rc<Tree>> = s.children().into_iter().filter(|c| if c.is_node() { !text(c).is_empty() } else { !c.text().trim().is_empty() }).collect();
    let Some(next) = parts.get(1) else {
        put(out, s.start_token(), "CONNECT alone", pages);
        return;
    };
    let second = if next.is_node() { next.name().unwrap_or_default().to_string() } else { next.text().trim().to_uppercase() };
    let at = next.start_token();
    let word = |w: &str| all.iter().find(|(x, _)| x == w).map(|(_, t)| t.clone());
    let prompt = s.child_named("prompt");
    let returning = s.child_named("connectReturning");
    // The password: `.` in format 1, IDENTIFIED BY or `/` in format 2.
    let password = s.child_named("password").map(|p| (words(&p).first().map(|w| w.0.clone()).unwrap_or_default(), p));
    match second.as_str() {
        "reset" => {
            for c in prompt.iter().chain(returning.iter()) {
                put(out, c.start_token(), &format!("{} with RESET", text(c)), pages);
            }
        }
        "DSN" => {
            if let Some(p) = &prompt {
                put(out, p.start_token(), &format!("{} with DSN", text(p)), pages);
            }
        }
        "USING" => {}
        "TO" => {
            if let Some((w, p)) = password.filter(|(w, _)| w != ".") {
                put(out, p.start_token(), &format!("{w} in CONNECT TO"), pages);
            }
        }
        "prompt" => {
            if let Some(p) = prompt.filter(|p| text(p) != "WITH PROMPT") {
                put(out, p.start_token(), &text(&p), pages);
            }
        }
        "AS" => put(out, at, "CONNECT AS", pages),
        _ => {
            // USING here is the data source of format 2, which the grammar takes as a password.
            if let Some((w, p)) = password.filter(|(w, _)| !["IDENTIFIED", "/", "USING"].contains(&w.as_str())) {
                put(out, p.start_token(), &format!("{w} after the user"), pages);
            }
            for w in ["ALTER", "IN"] {
                if let Some(t) = word(w) {
                    put(out, Some(t), w, pages);
                }
            }
        }
    }
}

/// SET: AUTOCOMMIT, CONCURRENCY, CONNECTION, OPTION, SCROLLOPTION, TRANSACTION ISOLATION,
/// TRACELEVEL and ERRORMAP, and SET host_variable. "EXECUTE IMMEDIATE は、Microsoft SQL Server に
/// 固有の SET 文 ... に対して使用する必要があります" (HRDBRHESQL0H), so OpenESQL takes no other SET.
fn set(s: &Rc<Tree>, pages: &str, out: &mut Vec<(TokenRef, String)>) {
    if let Some(r) = s.child_named("registerAssignment") {
        put(out, r.start_token(), &format!("SET {}", text(&r)), &format!("{pages}; EXECUTE IMMEDIATE of HRDBRHESQL0H for the SET of a database"));
    }
    let assignments = s.children_named("hostAssignment");
    for (i, a) in assignments.iter().enumerate() {
        if i > 0 {
            put(out, a.start_token(), "a second host variable", pages);
        }
        match a.child_named("openEsqlInformation") {
            None => put(out, a.start_token(), "a value which is not CURRENT CONNECTION, CURRENT DATABASE or OPTION", pages),
            Some(info) => option(&info, INFORMATION_OPTIONS, pages, out),
        }
    }
    if let Some(setting) = s.child_named("openEsqlSetting") {
        match words(&setting).first().map(|(w, _)| w.as_str()) {
            Some("TRACELEVEL") => {
                if let Some(n) = setting.child_named("numericLiteral").filter(|n| !["0", "1", "2", "3", "4", "5", "6"].contains(&text(n).as_str())) {
                    put(out, n.start_token(), &format!("TRACELEVEL {}", text(&n)), pages);
                }
            }
            Some("OPTION") => option(&setting, OPTIONS, pages, out),
            _ => {}
        }
    }
}

/// The name of an option of SET OPTION or SET host_variable, and the value of DATE, TIME and
/// DETECTDATE (HRDBRHESQL0X, GUID-AA126AF6-2606-4761-BB75-556E77930D79).
fn option(node: &Rc<Tree>, options: &[&str], pages: &str, out: &mut Vec<(TokenRef, String)>) {
    let ids = node.children_named("identifier");
    let Some(name) = ids.first() else { return };
    let n = text(name);
    if !options.contains(&n.as_str()) {
        put(out, name.start_token(), &format!("OPTION {n}"), pages);
        return;
    }
    let values: &[&str] = match n.as_str() {
        "DATE" | "TIME" => FORMATS,
        "DETECTDATE" => DETECTDATE,
        _ => return,
    };
    let value = node.children().into_iter().filter(|c| c.is_node()).nth(1);
    match value {
        Some(v) if !values.contains(&text(&v).as_str()) => put(out, v.start_token(), &format!("{n} {}", text(&v)), pages),
        None if options == INFORMATION_OPTIONS => put(out, name.start_token(), &format!("{n} without its value"), pages),
        _ => {}
    }
}

/// The words which OpenESQL recognizes, "reserved for future enhancements, or for compatibility
/// with other Embedded SQL implementations" in part (HRDBRHESQL14), as the page has them:
/// COMMITED and UNCOMMITED so spelt.
pub const OPENESQL: &[&str] = &[
    "ALL", "APPLICATION", "ANSI", "AS", "AT", "AUTOCOMMIT", "BEGIN", "BIND", "BROWSE", "BY", "CALL", "CLOSE",
    "COMMIT", "COMMITED", "CONCURRENCY", "CONNECT", "CONNECTION", "CONTINUE", "CUR_BROWSE", "CUR_STANDARD",
    "CURRENT", "CURSOR", "CURSORTYPE", "DATABASE", "DATE", "DBLIBVER", "DECLARE", "DEFAULT", "DELETE", "DESCRIBE",
    "DESCRIPTOR", "DISCONNECT", "DO", "DSN", "DYNAMIC", "END", "EXEC", "EXECSP", "EXECUTE", "ESQL_VERSION",
    "FETCH", "FETCHBUFFER", "FIRST", "FOR", "FORWARD", "FOUND", "FROM", "GET", "GO", "GOTO", "HDBC", "HENV",
    "HOLD", "HOST", "IDENTIFIED", "IMMEDIATE", "IN", "INCLUDE", "INDICATOR", "INOUT", "INPUT", "INSENSITIVE",
    "INTO", "ISARRAY", "ISOLATION", "KEYSET", "LAST", "LIST", "LOCK", "LOCKCC", "LOGINTIME", "MIXED", "NEXT", "NO",
    "NOT", "OF", "OFF", "ON", "ONLY", "OPEN", "OPTCC", "OPTCCVAL", "OPTIMISTIC", "OPTION", "OUT", "OUTPUT",
    "PERFORM", "PREPARE", "PREVIOUS", "PRIOR", "PROMPT", "QUERY", "QUERYTIME", "READ", "READONLY", "RECOMPILE",
    "RELEASE", "REPEATABLE", "RESET", "RETURNING", "ROLLBACK", "SAVE", "SCROLL", "SCROLLOPTION", "SECTION",
    "SELECT", "SENSITIVE", "SERIALIZABLE", "SET", "SQLCA", "SQLERROR", "SQLDA", "SQLSERVER95", "SQLWARNING",
    "STANDARD", "STATEMENT", "STATIC", "TIME", "TIMESTAMP", "TO", "TRAN", "TRANSACTION", "UPDATE", "USER", "USING",
    "UNCOMMITED", "VARIABLES", "WHENEVER", "WITH", "WORK",
];

/// The words which the ODBC specification reserves for ODBC function calls (HRDBRHESQL14).
pub const ODBC: &[&str] = &[
    "ABSOLUTE", "ACTION", "ADA", "ADD", "ALL", "ALLOCATE", "ALTER", "AND", "ANY", "ARE", "AS", "ASC", "ASSERTION",
    "AT", "AUTHORIZATION", "AVG", "BEGIN", "BETWEEN", "BIT", "BIT_LENGTH", "BOTH", "BY", "CASCADE", "CASCADED",
    "CASE", "CAST", "CATALOG", "CHAR", "CHAR_LENGTH", "CHARACTER", "CHARACTER_LENGTH", "CHECK", "CLOSE",
    "COALESCE", "COBOL", "COLLATE", "COLLATION", "COLUMN", "COMMIT", "CONNECT", "CONNECTION", "CONSTRAINT",
    "CONSTRAINTS", "CONTINUE", "CONVERT", "CORRESPONDING", "COUNT", "CREATE", "CROSS", "CURRENT", "CURRENT_DATE",
    "CURRENT_TIME", "CURRENT_TIMESTAMP", "CURRENT_USER", "CURSOR", "DATE", "DAY", "DEALLOCATE", "DEC", "DECIMAL",
    "DECLARE", "DEFAULT", "DEFERRABLE", "DEFERRED", "DELETE", "DESC", "DESCRIBE", "DESCRIPTOR", "DIAGNOSTICS",
    "DISCONNECT", "DISTINCT", "DOMAIN", "DOUBLE", "DROP", "ELSE", "END", "END-EXEC", "ESCAPE", "EXCEPT",
    "EXCEPTION", "EXEC", "EXECUTE", "EXISTS", "EXTERNAL", "EXTRACT", "FALSE", "FETCH", "FIRST", "FLOAT", "FOR",
    "FOREIGN", "FORTRAN", "FOUND", "FROM", "FULL", "GET", "GLOBAL", "GO", "GOTO", "GRANT", "GROUP", "HAVING",
    "HOUR", "IDENTITY", "IMMEDIATE", "IN", "INCLUDE", "INDEX", "INDICATOR", "INITIALLY", "INNER", "INPUT",
    "INSENSITIVE", "INSERT", "INT", "INTEGER", "INTERSECT", "INTERVAL", "INTO", "IS", "ISOLATION", "JOIN", "KEY",
    "LANGUAGE", "LAST", "LEADING", "LEFT", "LEVEL", "LIKE", "LOCAL", "LOWER", "MATCH", "MAX", "MIN", "MINUTE",
    "MODULE", "MONTH", "MUMPS", "NAMES", "NATIONAL", "NATURAL", "NCHAR", "NEXT", "NO", "NONE", "NOT", "NULL",
    "NULLIF", "NUMERIC", "OCTET_LENGTH", "OF", "ON", "ONLY", "OPEN", "OPTION", "OR", "ORDER", "OUTER", "OUTPUT",
    "OVERLAPS", "PAD", "PARTIAL", "PASCAL", "PLI", "POSITION", "PRECISION", "PREPARE", "PRESERVE", "PRIMARY",
    "PRIOR", "PRIVILEGES", "PROCEDURE", "PUBLIC", "READ", "REAL", "REFERENCES", "RELATIVE", "RESTRICT", "REVOKE",
    "RIGHT", "ROLLBACK", "ROWS", "SCHEMA", "SCROLL", "SECOND", "SECTION", "SELECT", "SEQUENCE", "SESSION",
    "SESSION_USER", "SET", "SIZE", "SMALLINT", "SOME", "SPACE", "SQL", "SQLCA", "SQLCODE", "SQLERROR", "SQLSTATE",
    "SQLWARNING", "SUBSTRING", "SUM", "SYSTEM_USER", "TABLE", "TEMPORARY", "THEN", "TIME", "TIMESTAMP",
    "TIMEZONE_HOUR", "TIMEZONE_MINUTE", "TO", "TRAILING", "TRANSACTION", "TRANSLATE", "TRANSLATION", "TRIM",
    "TRUE", "UNION", "UNIQUE", "UNKNOWN", "UPDATE", "UPPER", "USAGE", "USER", "USING", "VALUE", "VALUES",
    "VARCHAR", "VARYING", "VIEW", "WHEN", "WHENEVER", "WHERE", "WITH", "WORK", "WRITE", "YEAR", "ZONE",
];
