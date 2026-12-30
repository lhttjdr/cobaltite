//! The embedded SQL statements of OpenESQL, the SQL precompiler of Micro Focus (Visual COBOL
//! 11.0 ja, 埋め込み SQL 文, HRDBRHESQLOE01): each sample, from the syntax and the examples
//! of its page, is a statement the grammar knows.

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
}

fn free(source: &str) -> ParseResults {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
}

fn code(statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    {statements}\n    .\nQ.\n    STOP RUN.\n")
}

fn below(t: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    if t.is_node_named(name) {
        out.push(t.clone());
    }
    t.children().iter().for_each(|c| below(c, name, out));
}

fn text(t: &Rc<Tree>) -> String {
    t.all_text().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The statement which the grammar takes the SQL for, and what of it is left over.
fn statement(sql: &str) -> Result<String, String> {
    let r = free(&code(&format!("EXEC SQL {sql} END-EXEC")));
    let tree = r.tree.as_ref().ok_or_else(|| format!("no tree: {:?}", r.errors))?;
    let mut problems: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    let mut unknown = Vec::new();
    below(tree, "unknown", &mut unknown);
    problems.extend(unknown.iter().map(text).filter(|t| !t.is_empty()).map(|t| format!("unknown: {t}")));
    let mut statements = Vec::new();
    below(tree, "sqlStatement", &mut statements);
    let name = statements
        .first()
        .and_then(|s| s.children().iter().find(|c| c.name().is_some_and(|n| n != "atDatabase")).and_then(|c| c.name().map(str::to_string)))
        .unwrap_or_default();
    if name.is_empty() {
        problems.push("no statement".into());
    }
    if problems.is_empty() { Ok(name) } else { Err(format!("{name}: {}", problems.join("; "))) }
}

/// Each sample with the statement it is.
fn all_known(samples: &[(&str, &str)]) {
    let wrong: Vec<String> = samples
        .iter()
        .filter_map(|(sql, expected)| match statement(sql) {
            Ok(name) if name == *expected => None,
            Ok(name) => Some(format!("{sql}\n    is {name}, not {expected}")),
            Err(e) => Some(format!("{sql}\n    {e}")),
        })
        .collect();
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), samples.len(), wrong.join("\n"));
}

#[test]
fn statements_of_openesql() {
    all_known(&[
        // SAVEPOINT, SAVE TRANSACTION, RELEASE [TO] SAVEPOINT
        ("SAVEPOINT SP1", "savepointStatement"),
        ("SAVEPOINT PHASE2 ON ROLLBACK RETAIN CURSORS", "savepointStatement"),
        ("AT DB1 SAVEPOINT SP2 UNIQUE ON ROLLBACK RETAIN LOCKS", "savepointStatement"),
        ("SAVE TRANSACTION SP1", "savepointStatement"),
        ("AT DB1 SAVE TRAN SP1", "savepointStatement"),
        ("RELEASE SAVEPOINT SP1", "releaseStatement"),
        ("AT DB1 RELEASE TO SAVEPOINT SP1", "releaseStatement"),
        // RESET CONNECTION, SYNCPOINT
        ("RESET CONNECTION", "resetConnectionStatement"),
        ("SYNCPOINT", "syncpointStatement"),
        // GET DIAGNOSTICS
        ("GET DIAGNOSTICS :condCount = NUMBER", "getDiagnosticsStatement"),
        ("GET CURRENT DIAGNOSTICS :N = ROW_COUNT, :M = NUMBER", "getDiagnosticsStatement"),
        (
            "get diagnostics condition :condNum :retSqlState = RETURNED_SQLSTATE, :retSqlCode = DB2_RETURNED_SQLCODE, :retMessageText = MESSAGE_TEXT",
            "getDiagnosticsStatement",
        ),
        ("GET DIAGNOSTICS CONDITION 1 :A = RETURNED_SQLCODE, :B = DB2_ROW_NUMBER, :C = ROW_NUMBER, :D = COLUMN_NUMBER", "getDiagnosticsStatement"),
        // DECLARE STATEMENT, DECLARE DATABASE
        ("DECLARE S1 STATEMENT", "declareStatementStatement"),
        ("DECLARE DB1 DATABASE", "declareDatabaseStatement"),
        // INTO, with the OUTPUT of SQL Server
        ("INTO :ID DELETE FROM T OUTPUT DELETED.ID WHERE X = 1", "intoStatement"),
        ("FOR :N AT DB1 INTO :A, :B INSERT INTO T (C) OUTPUT INSERTED.ID, INSERTED.C VALUES (:X)", "intoStatement"),
        // SET host_variable
        ("SET :CONN = CURRENT CONNECTION", "setStatement"),
        ("AT DB1 SET :DB = CURRENT DATABASE", "setStatement"),
        ("SET :D = OPTION DATE", "setStatement"),
        ("SET :D = OPTION DETECTDATE", "setStatement"),
        // GET NEXT RESULT SET, SET ERRORMAP
        ("get next result set for c", "getNextResultSetStatement"),
        ("SET ERRORMAP MYMAP", "setStatement"),
        // BEGIN/END DECLARE SECTION, BEGIN TRAN
        ("BEGIN DECLARE SECTION", "declareSectionStatement"),
        ("END DECLARE SECTION", "declareSectionStatement"),
        ("BEGIN TRAN", "beginTransactionStatement"),
        ("BEGIN TRAN T1", "beginTransactionStatement"),
        ("BEGIN TRANSACTION", "beginTransactionStatement"),
        // CALL
        ("CALL myProc(param1,param2)", "callStatement"),
        ("CALL myProc (namedParam=:paramValue)", "callStatement"),
        (":myResult = CALL myFunction(namedParam=:paramValue)", "callStatement"),
        ("CALL getDept(:empName IN, :deptName OUT)", "callStatement"),
        ("FOR :N CALL P(:A INPUT, :B INOUT, :C OUTPUT)", "callStatement"),
        ("DECLARE cities CURSOR FOR CALL locateStores(:userState)", "declareCursorStatement"),
        // CLOSE, COMMIT, ROLLBACK
        ("CLOSE C1", "closeStatement"),
        ("AT DB1 CLOSE C1", "closeStatement"),
        ("COMMIT", "commitStatement"),
        ("COMMIT WORK RELEASE", "commitStatement"),
        ("AT DB1 COMMIT TRAN", "commitStatement"),
        ("COMMIT TRANSACTION RELEASE", "commitStatement"),
        ("ROLLBACK", "rollbackStatement"),
        ("ROLLBACK WORK RELEASE", "rollbackStatement"),
        ("ROLLBACK TO SP1", "rollbackStatement"),
        ("AT DB1 ROLLBACK TRAN TO SAVEPOINT SP1", "rollbackStatement"),
        ("ROLLBACK TRANSACTION", "rollbackStatement"),
        // CONNECT
        ("CONNECT TO :svr USER :usr", "connectStatement"),
        ("CONNECT 'username.password' USING 'servername'", "connectStatement"),
        ("CONNECT WITH PROMPT", "connectStatement"),
        ("CONNECT WITH PROMPT RETURNING :OUT", "connectStatement"),
        ("CONNECT RESET", "connectStatement"),
        ("CONNECT RESET ALL", "connectStatement"),
        ("CONNECT USING 'FileDSN=Oracle8;PWD=tiger'", "connectStatement"),
        ("CONNECT USING :connectString", "connectStatement"),
        ("CONNECT USING :C AS DB1 WITH NO PROMPT RETURNING :OUT", "connectStatement"),
        ("CONNECT TO 'srv1' USER 'sa'", "connectStatement"),
        ("CONNECT TO \"srv1\" AS server1 USER \"sa.\"", "connectStatement"),
        ("CONNECT TO ORCL USER scott.tiger", "connectStatement"),
        ("CONNECT TO :SVR AS DB1 USER :U WITH PROMPT RETURNING :OUT", "connectStatement"),
        ("CONNECT TO USER", "connectStatement"),
        ("CONNECT :U IDENTIFIED BY :P AT DB1 USING :DS WITH NO PROMPT RETURNING :OUT", "connectStatement"),
        ("CONNECT DSN :C RETURNING :OUT", "connectStatement"),
        ("CONNECT DSN 'DSN=X'", "connectStatement"),
        // DECLARE CURSOR
        ("DECLARE C1 CURSOR FOR SELECT last_name, first_name FROM staff", "declareCursorStatement"),
        // The example of dbdyna.htm of Server Express 5.1, and FOR UPDATE [OF column_list] (vrs1742952484075 of Visual COBOL 12.0).
        ("declare c1 scroll cursor for dsql2 for read only", "declareCursorStatement"),
        ("DECLARE C1 CURSOR FOR S1 FOR UPDATE", "declareCursorStatement"),
        ("DECLARE C1 CURSOR FOR S1 FOR UPDATE OF A, B", "declareCursorStatement"),
        ("DECLARE C2 CURSOR FOR QUERY ODBC COLUMNS TABLENAME 'staff'", "declareCursorStatement"),
        ("AT DB1 DECLARE C3 SCROLL OPTCC CURSOR WITH HOLD FOR SELECT A FROM T FOR UPDATE OF A, B", "declareCursorStatement"),
        ("DECLARE C4 INSENSITIVE KEYSET READ ONLY CURSOR FOR S1", "declareCursorStatement"),
        ("DECLARE C5 SENSITIVE DYNAMIC LOCKCC CURSOR FOR SELECT A FROM T FOR READ ONLY", "declareCursorStatement"),
        ("DECLARE C6 FORWARD FAST FORWARD CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C7 STATIC OPTIMISTIC CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C8 DATASET READONLY CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C9 LOCK CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C10 OPTCCVAL CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C11 FASTFORWARD CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("DECLARE C12 CURSOR FOR SELECT A FROM T OPTIMIZE FOR 50 ROWS", "declareCursorStatement"),
        ("DECLARE C13 CURSOR FOR DELETE FROM T OUTPUT DELETED.A WHERE B = 1", "declareCursorStatement"),
        ("DECLARE C1 CURSOR FOR SELECT staff_id, last_name FROM staff FOR UPDATE", "declareCursorStatement"),
        ("DECLARE C1 CURSOR FOR stmt1", "declareCursorStatement"),
        ("DECLARE tcurs CURSOR FOR QUERY ODBC TABLES", "declareCursorStatement"),
        ("DECLARE C1 CURSOR FOR QUERY ODBC TABLES OWNER :tab-owner TABLETYPE 'TABLE,VIEW'", "declareCursorStatement"),
        ("DECLARE C2 CURSOR FOR QUERY ODBC COLUMNS TABLENAME :tab-name", "declareCursorStatement"),
        ("DECLARE C3 CURSOR FOR QUERY ODBC DATATYPES", "declareCursorStatement"),
        ("DECLARE cities CURSOR FOR EXECSP locateStores :userState", "declareCursorStatement"),
        // DELETE
        ("DELETE FROM staff WHERE CURRENT OF C1", "deleteStatement"),
        ("AT DB1 DELETE FROM staff WHERE CURRENT OF C1", "deleteStatement"),
        ("DELETE FROM staff WHERE staff_id = 99", "deleteStatement"),
        ("FOR :N AT DB1 DELETE staff WHERE A = :A", "deleteStatement"),
        // DESCRIBE
        ("DESCRIBE stmt1 INTO :sqlda", "describeStatement"),
        ("DESCRIBE SELECT LIST FOR stmt1 INTO :sqlda", "describeStatement"),
        ("DESCRIBE BIND VARIABLES FOR stmt1 INTO :sqlda", "describeStatement"),
        ("DESCRIBE CURSOR C1 INTO :sqlda", "describeStatement"),
        // DISCONNECT
        ("DISCONNECT ALL", "disconnectStatement"),
        ("DISCONNECT CURRENT", "disconnectStatement"),
        ("DISCONNECT DEFAULT", "disconnectStatement"),
        ("DISCONNECT server1", "disconnectStatement"),
        // EXECSP
        ("EXECSP myProc param1,param2", "execspStatement"),
        ("EXECSP :myResult = myFunction namedParam = :paramValue", "execspStatement"),
        ("EXECSP getDept :empName, :deptName OUT", "execspStatement"),
        ("FOR :N EXECSP P :A OUTPUT WITH RECOMPILE", "execspStatement"),
        // The words of CALL behind each parameter (dbesql.htm of Net Express 5.1, "Stored Procedures").
        ("EXECSP P :A IN, :B INPUT, :C:CI INOUT, :D OUT, :E OUTPUT", "execspStatement"),
        // "A comma separated list, optionally enclosed in parentheses" (dbesql.htm of Net Express 5.1), for both statements; rows OES-095
        // to OES-098.
        ("EXECSP P (:A IN, :B OUT)", "execspStatement"),
        ("EXECSP P(K = :A) WITH RECOMPILE", "execspStatement"),
        ("EXECSP P ()", "execspStatement"),
        ("EXECSP P (:A), :B", "execspStatement"),
        ("EXECSP P (1 + 2) * 3", "execspStatement"),
        ("DECLARE C1 CURSOR FOR EXECSP P (:A INOUT, :B)", "declareCursorStatement"),
        ("CALL P :A IN, :B INPUT, :C:CI INOUT, :D OUT, :E OUTPUT", "callStatement"),
        ("CALL P K = :A, 'x', 5", "callStatement"),
        ("CALL P CURSOR", "callStatement"),
        ("CALL P :A, CURSOR", "callStatement"),
        // Rows OES-097, OES-107 and OES-108: the same look as EXECSP, and CALL with INTO.
        ("CALL P (:A), :B", "callStatement"),
        ("CALL P (1 + 2) * 3", "callStatement"),
        ("CALL P (:N) INTO :R", "callStatement"),
        ("DECLARE C1 CURSOR FOR CALL P :A INOUT, :B", "declareCursorStatement"),
        ("EXECSP :R = P K = :A INOUT, :B IN WITH RECOMPILE", "execspStatement"),
        ("DECLARE C1 CURSOR FOR EXECSP P :A INOUT, :B", "declareCursorStatement"),
        // EXECUTE, EXECUTE IMMEDIATE
        ("EXECUTE st USING :staff-id, :last-name ,:first-name, :age, :employment-date", "executeStatement"),
        ("EXECUTE S USING DESCRIPTOR :sqlda", "executeStatement"),
        ("FOR :N EXECUTE S USING :A", "executeStatement"),
        ("EXECUTE prep_stat USING :nme, :car, :n60", "executeStatement"),
        ("EXECUTE IMMEDIATE :prep", "executeImmediateStatement"),
        ("FOR :N EXECUTE IMMEDIATE :prep", "executeImmediateStatement"),
        // FETCH
        ("FETCH C1 INTO :lname,:fname", "fetchStatement"),
        ("FETCH C1 USING DESCRIPTOR :sqlda", "fetchStatement"),
        ("FOR :N AT DB1 FETCH PREVIOUS C1 INTO :A:IA, :B INDICATOR :IB, :C :IC", "fetchStatement"),
        ("FETCH LAST C1 INTO :A", "fetchStatement"),
        ("FETCH PRIOR C1 INTO :A", "fetchStatement"),
        ("FETCH FIRST C1 INTO :A", "fetchStatement"),
        ("FETCH NEXT C1 INTO :A", "fetchStatement"),
        // INCLUDE
        ("INCLUDE SQLCA", "includeStatement"),
        ("INCLUDE SQLDA", "includeStatement"),
        ("INCLUDE MYFILE", "includeStatement"),
        // INSERT
        (
            "INSERT INTO staff (staff_id ,last_name ,first_name ,age ,employment_date) VALUES (:staff-id ,:last-name ,:first-name ,:age ,:employment-date)",
            "insertStatement",
        ),
        ("INSERT INTO staff (staff_id ,last_name) VALUES (99 ,'Lee')", "insertStatement"),
        ("FOR :N AT DB1 INSERT staff VALUES (:A)", "insertStatement"),
        ("INSERT INTO phil1 VALUES('hello')", "insertStatement"),
        // OPEN
        ("OPEN C1", "openStatement"),
        ("OPEN C1 USING DESCRIPTOR :sqlda", "openStatement"),
        ("OPEN C1 USING :A, :B", "openStatement"),
        // PREPARE
        ("PREPARE stmt1 INTO :sqlda FROM :stmt-buf", "prepareStatement"),
        ("PREPARE prep_stat FROM :prep", "prepareStatement"),
        // QUERY ODBC
        ("QUERY ODBC COLUMN QUALIFIER Q OWNER O TABLENAME T COLUMNNAME C", "queryOdbcStatement"),
        ("QUERY ODBC DATATYPE TYPE CHAR", "queryOdbcStatement"),
        ("QUERY ODBC DATATYPES TYPE LONG VARCHAR", "queryOdbcStatement"),
        ("QUERY ODBC TABLE QUALIFIER :Q OWNER 'SA' TABLENAME T TYPE 'VIEW'", "queryOdbcStatement"),
        // SELECT
        ("SELECT DISTINCT last_name INTO :lname-array FROM staff WHERE staff_id > :staff-id", "selectStatement"),
        ("SELECT last_name INTO :lname FROM staff WHERE staff_id=:staff-id", "selectStatement"),
        ("FOR :N AT DB1 SELECT A INTO :A FROM T", "selectStatement"),
        ("SELECT name FROM sysobjects INTO :name", "selectStatement"),
        ("DECLARE C CURSOR FOR SELECT DISTINCT A, B FROM T ORDER BY A", "declareCursorStatement"),
        // SET
        ("SET AUTOCOMMIT ON", "setStatement"),
        ("SET AUTOCOMMIT OFF", "setStatement"),
        ("SET CONCURRENCY READONLY", "setStatement"),
        ("SET CONCURRENCY LOCKCC", "setStatement"),
        ("SET CONCURRENCY OPTCC", "setStatement"),
        ("SET CONCURRENCY OPTCCVAL", "setStatement"),
        ("SET CONNECTION server1", "setStatement"),
        ("SET CONNECTION DEFAULT", "setStatement"),
        ("SET OPTION logintime 5", "setStatement"),
        ("SET OPTION querytime 2", "setStatement"),
        ("SET OPTION APPLICATION 'PAYROLL'", "setStatement"),
        ("SET OPTION HOST :H", "setStatement"),
        ("SET OPTION QUERYTIME = 10", "setStatement"),
        ("SET SCROLLOPTION DYNAMIC", "setStatement"),
        ("SET SCROLLOPTION KEYSET", "setStatement"),
        ("SET SCROLLOPTION FORWARD", "setStatement"),
        ("SET SCROLLOPTION STATIC", "setStatement"),
        ("SET SCROLLOPTION FASTFORWARD", "setStatement"),
        ("SET SCROLLOPTION FAST FORWARD", "setStatement"),
        ("SET TRANSACTION ISOLATION READ UNCOMMITTED", "setStatement"),
        ("SET TRANSACTION ISOLATION READ COMMITTED", "setStatement"),
        ("SET TRANSACTION ISOLATION REPEATABLE READ", "setStatement"),
        ("SET TRANSACTION ISOLATION SERIALIZABLE", "setStatement"),
        ("SET TRACELEVEL DEFAULT", "setStatement"),
        ("SET TRACELEVEL 3", "setStatement"),
        ("SET TRACELEVEL OFF", "setStatement"),
        // UPDATE
        ("UPDATE staff SET last_name=:lname WHERE CURRENT OF c1", "updateStatement"),
        ("UPDATE staff SET first_name = 'Jonathan' WHERE staff_id = 1", "updateStatement"),
        ("UPDATE staff SET first_name = :NewName WHERE staff_id = :targetID", "updateStatement"),
        ("FOR :N AT DB1 UPDATE staff SET A = :A, B = NULL WHERE C = :C", "updateStatement"),
        // WHENEVER
        ("WHENEVER sqlerror PERFORM errormessage1", "wheneverStatement"),
        ("WHENEVER sqlerror CONTINUE", "wheneverStatement"),
        ("WHENEVER NOT FOUND GOTO L1", "wheneverStatement"),
        ("WHENEVER SQLWARNING CONTINUE", "wheneverStatement"),
        // GET HDBC, GET HENV, BIND/GET/UNBIND CONNECTION
        ("GET HDBC INTO :hvar", "getHandleStatement"),
        ("GET HENV INTO :HENV", "getHandleStatement"),
        ("BIND CONNECTION fred TO :con", "bindConnectionStatement"),
        ("BIND CONNECTION :N TO :con", "bindConnectionStatement"),
        ("BIND CONNECTION TO :con", "bindConnectionStatement"),
        ("GET CONNECTION INTO :con", "getHandleStatement"),
        ("GET CONNECTION fred INTO :con", "getHandleStatement"),
        ("UNBIND CONNECTION fred", "unbindConnectionStatement"),
        ("UNBIND CONNECTION :N", "unbindConnectionStatement"),
        ("UNBIND CONNECTION", "unbindConnectionStatement"),
    ]);
}

/// The statement prefixes of Enterprise Developer, before the statement: "EXEC SQL [ statementPrefix
/// ]... SQLStatement END-EXEC", with [NOPLAN] first, and its examples (SQL Statement Prefixes for
/// DIALECT Directive, omn1742951800388 of HCOSS, Enterprise Developer 12.0; pul1742952785439 of
/// HCOPG). They are nodes of their own beside sqlStatement, whose statement is what it is without
/// them; each prefix is one of the three.
#[test]
fn statement_prefixes_omn1742951800388() {
    all_known(&[
        ("[NOPLAN] SELECT A INTO :X FROM T", "selectStatement"),
        ("[MAINFRAME] DELETE FROM T WHERE A = 1", "deleteStatement"),
        ("[NOPLAN][MAINFRAME] UPDATE T SET A = 1", "updateStatement"),
        ("[NODIALECT] INSERT INTO T VALUES (1)", "insertStatement"),
        ("[NOPLAN] [NODIALECT] DECLARE C1 CURSOR FOR SELECT A FROM T", "declareCursorStatement"),
        ("[noplan] COMMIT", "commitStatement"),
    ]);
    let prefixes = |sql: &str| {
        let r = free(&code(&format!("EXEC SQL {sql} END-EXEC")));
        let mut found = Vec::new();
        below(r.tree.as_ref().unwrap(), "statementPrefix", &mut found);
        found.iter().map(text).collect::<Vec<_>>()
    };
    assert_eq!(prefixes("[NOPLAN][NODIALECT] DELETE FROM T"), ["[NOPLAN]", "[NODIALECT]"]);
    // A word in brackets which is no prefix is not taken as one.
    assert!(prefixes("[PLAN] DELETE FROM T").is_empty());
    assert!(statement("[PLAN] DELETE FROM T").is_err());
}
