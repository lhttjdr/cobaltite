//! What a database of OpenESQL through ODBC gives to a statement, made into an [`Answer`], so that
//! the rest is done as with the answers of a description of the input (input.md, "A database
//! through ODBC"). The statements which are done so far: the forms of CONNECT, DISCONNECT, COMMIT and
//! ROLLBACK, SET CONNECTION, SELECT INTO, INSERT, UPDATE, DELETE and the definitions, and the
//! cursors of a query, with FETCH NEXT, PRIOR, FIRST and LAST of those which scroll; of dynamic SQL
//! PREPARE, EXECUTE with host variables, EXECUTE IMMEDIATE and the cursors of prepared queries, also of calls; CALL and
//! EXECSP of stored procedures, the cursors of their result sets, GET NEXT RESULT SET and DESCRIBE CURSOR; and SET OPTION,
//! SET :h = CURRENT CONNECTION and CURRENT DATABASE, SET TRACELEVEL and GET DIAGNOSTICS. The others are refused.

use super::database::bound_odbc as bound;
use super::odbc::{self, Called, Changes, Column, ColumnKind, Concurrent, Connect, CursorColumns, Diagnostic, OdbcError, Opening, Orientation, Param, Precision, Raw, Receiving, Reset, Scrolling, Way};
use super::*;
use crate::Datetime;
use cobaltite_rules::options::{Concurrency, CursorType, PicxBinding};

/// The name of the cursor of a SELECT INTO, which is not one of the program.
const SELECTED: &str = "SELECT INTO";

/// The first words of the statements which go to the server as they are written, with `?` for
/// each host variable.
const AS_WRITTEN: &[&str] = &["INSERT", "UPDATE", "DELETE", "CREATE", "DROP", "ALTER", "GRANT", "REVOKE", "TRUNCATE"];

/// The name under which EXECUTE IMMEDIATE prepares its text for a moment, which is no name of a
/// prepared statement (those are the number of the source and the name).
const IMMEDIATE: &str = "EXECUTE IMMEDIATE";

/// The SQL types of the parameters of a statement as SQLDescribeParam gives them, once they are asked for, or why they are
/// not known ([`Executing::type_of_param`]).
type Types = std::cell::OnceCell<Result<Vec<i16>, Untold>>;

/// Whether a parameter of the SQL type `t` is a binary one ([`odbc::is_binary_type`]).
fn is_binary(t: i16) -> Result<bool, Untold> {
    odbc::is_binary_type(t).ok_or_else(|| Untold::Unknown(format!("SQLDescribeParam of the driver gives the SQL type {t}")))
}

/// Why the type of a parameter is not known.
#[derive(Clone, Debug)]
enum Untold {
    /// The driver does not tell it, or is not asked.
    Unknown(String),
    /// The server has an error for the statement itself.
    Failed(Vec<Diagnostic>),
}

impl Untold {
    fn why(self) -> String {
        match self {
            Untold::Unknown(why) => why,
            Untold::Failed(records) => format!("SQLDescribeParam of the driver does not give it: {}", odbc::why(&OdbcError::Driver(records))),
        }
    }
}

/// What GET DIAGNOSTICS gives of the statement before it (ykl1742952515265 of Visual COBOL 12.0), or, where its page does
/// not say it, after which statement that is.
#[derive(Clone, Debug)]
pub(super) struct Diagnosed {
    /// ROW_COUNT.
    rows: Result<i64, &'static str>,
    records: Result<Vec<Record>, &'static str>,
}

/// A diagnostic record, as the error map made it: SQLCODE by its SQLSTATE (fne1742952527671), none for class IM, and the
/// message, which the page does not give for a statement that ended well.
#[derive(Clone, Debug)]
struct Record {
    code: Option<i32>,
    state: String,
    message: Option<String>,
    /// SQL_DIAG_ROW_NUMBER and SQL_DIAG_COLUMN_NUMBER as the driver gave them ([`Diagnostic`]).
    row: Option<i64>,
    column: Option<i64>,
}

/// The statements of OpenESQL which need no connection ([`without_connection`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unconnected {
    SetOption,
    /// SET :h = CURRENT CONNECTION, or CURRENT DATABASE.
    Connection,
    Database,
    /// SET :h = OPTION.
    OptionOf,
    TraceLevel,
    Henv,
    Bind,
}

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// What the database of `[database]` of an ODBC kind gives to a statement of OpenESQL.
    /// `other`: the text of dynamic SQL, of PREPARE and EXECUTE IMMEDIATE, and of the prepared statement
    /// of EXECUTE and of OPEN of its cursor.
    ///
    /// Where a parameter needs its type ([`Self::param`]) the server reads the statement before it is executed. An error which it
    /// has for it then is the one which it would have at the execution, so it is the answer: the program gets its SQLCODE and
    /// SQLSTATE, and WHENEVER acts. It is not executed after that: a transaction of PostgreSQL has failed then, and would answer
    /// 25P02 instead. For several sets of host tables it is the point USQ087, as an error of the execution is.
    pub(super) fn from_odbc(&mut self, s: &Sql<M::Place>, other: Option<&str>, values: &[(String, Option<String>)]) -> Done<Answer> {
        let answer = self.odbc_answer(s, other, values);
        let Some(records) = self.asked.take() else { return answer };
        let sets = if using(s).iter().any(|h| h.occurs.is_some()) { self.row_count(s, None)? } else { 1 };
        self.sets_done(s, &words(other.unwrap_or(&s.text)), sets as usize, |_, _| Err(OdbcError::Driver(records.clone())))
    }

    /// [`Self::from_odbc`] without an error which the server had when it was asked for the types of the parameters: then this
    /// is an error, and `asked` has the one of the server.
    fn odbc_answer(&mut self, s: &Sql<M::Place>, other: Option<&str>, values: &[(String, Option<String>)]) -> Done<Answer> {
        let text = short(&s.text);
        // The statement without FOR :n, which is not for the database: "the maximum number of host array
        // elements processed" (INSERT HRDBRHESQL0K, UPDATE HRDBRHESQL11, DELETE HRDBRHESQL0B, SELECT INTO
        // HRDBRHESQL0T of Visual COBOL 11.0), which `row_count` takes; one larger than the tables it
        // refuses before the statement comes here.
        let body = super::to_database::without_for(&s.text);
        let refuse = |why: &str| wrong(format!("not supported with a database through ODBC yet: {why}: {text}"));
        if s.oracle.is_some() {
            return wrong(format!("not supported: [database] of the description of the input is a database of OpenESQL through ODBC, and this statement is of Pro*COBOL, which needs kind = \"oracle\": {text}"));
        }
        if s.open_esql.is_none() {
            return wrong(format!("not supported: a database through ODBC is for OpenESQL: {text}"));
        }
        self.session.odbc_levels.clone_from(&s.unspecified);
        // A program which reads SQLERRD(1) or SQLERRD(2), "SQL server error number" and "SQL
        // server severity", is refused before it runs (`sqlca_area` of cobaltite-ir), with a
        // database as without one: no page says what of the diagnostics of ODBC they get.
        // ALLOWNULLCHAR sends NUL in a PIC X host variable, which PostgreSQL does not take in CHAR
        // (HRDBRHSQLO04 of Visual COBOL 11.0; input.md, "A database through ODBC").
        let server = self.description.database.as_ref().map(|d| d.server);
        if server == Some(crate::Server::PostgreSql) && s.open_esql.is_some_and(|o| o.allow_null_char) {
            return wrong(format!("not supported: ALLOWNULLCHAR with kind = \"postgresql\", as PostgreSQL does not take NUL in CHAR, which ALLOWNULLCHAR sends (HRDBRHSQLO04): {text}"));
        }
        if s.at.is_some() {
            return refuse("AT");
        }
        // Host tables of INSERT, of a searched UPDATE and DELETE and of SELECT INTO (INSERT HRDBRHESQL0K,
        // UPDATE HRDBRHESQL11, DELETE HRDBRHESQL0B, SELECT INTO HRDBRHESQL0T of Visual COBOL 11.0); the
        // lowering refuses them in a positioned UPDATE or DELETE and where only some host variables are
        // tables. FETCH NEXT into host tables (FETCH, HRDBRHESQL0I) is in the FETCH below, EXECUTE of a
        // prepared INSERT, UPDATE or DELETE with host tables in USING in EXECUTE below (EXECUTE,
        // xhp1742952515067 of Visual COBOL 12.0; ホスト配列, BKDBDBHOSTU002 of 11.0). The host tables of other
        // statements, CALL among them, are not done yet; the lowering refuses those of OPEN (the point USQ090).
        // Without a connection such a statement is -19701 as any other, so it is refused after that (below).
        let tables = s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some());
        let mut tables_not_done = false;
        if s.rows.is_some() || tables {
            let w = words(body);
            let first = w.first().map_or("", String::as_str);
            let done = tables
                && match &s.action {
                    // The lowering lets only FETCH NEXT put rows into host tables (`fetch` of cobaltite-ir).
                    SqlAction::Fetch { from: FetchFrom::Next, is_rowset: false, .. } => s.into.iter().all(|h| h.occurs.is_some()),
                    SqlAction::Execute if s.into.is_empty() => ["INSERT", "UPDATE", "DELETE"].contains(&first),
                    SqlAction::Execute => first == "SELECT" && s.into.iter().all(|h| h.occurs.is_some()),
                    // The lowering lets them be all of USING or none (`sql_rows` of cobaltite-ir).
                    SqlAction::ExecutePrepared { .. } => s.into.is_empty() && using(s).iter().all(|h| h.occurs.is_some()),
                    // CALL and EXECSP: "if one parameter is passed as an array, then all parameters must be arrays" (Working
                    // with Stored Procedures, yiw1742952217328 of 12.0), which the lowering sees to.
                    SqlAction::Call => s.into.is_empty() && using(s).iter().all(|h| h.occurs.is_some()),
                    _ => false,
                };
            tables_not_done = !done;
        }
        // The host variables of the values: those of the query of a cursor for OPEN.
        let hosts: Vec<&Host<M::Place>> = match (&s.action, self.program.cursor.map(|c| &c.query)) {
            (SqlAction::Open { .. }, Some(Query::Text { uses, .. })) if s.uses.is_empty() => uses.iter().collect(),
            // The result of a call is a parameter too, after the others here.
            (SqlAction::Call, _) => s.uses.iter().chain(&s.into).collect(),
            _ => s.uses.iter().collect(),
        };
        // "OpenESQL doesn't support using unsigned packed decimal host variables" (SQL Data Types,
        // uie1742952528511 of Visual COBOL 12.0, HRDBRHESQL13 of 11.0).
        for h in hosts.iter().copied().chain(&s.into) {
            // COMP-1 and COMP-2 go as SQL_REAL and SQL_DOUBLE ([`Self::param`]), and get the number
            // which the driver gives (SQL Data Types, uie1742952528511).
            self.not_unsigned_packed(h, &text)?;
        }
        // PICXBINDING=DEFAULT passes a PIC X host variable to SQL Server as fixed-length data in an SBCS
        // locale and as variable-length data in a DBCS locale (ski1742952487030 of Visual COBOL 12.0),
        // and the description does not tell the locale of the client.
        let binding = s.open_esql.unwrap_or_default().picx_binding;
        if server == Some(crate::Server::SqlServer) && binding == PicxBinding::Default && hosts.iter().any(|h| self.is_picx(h) && h.form.is_none()) {
            return wrong(format!("not supported: a PIC X host variable with PICXBINDING=DEFAULT and kind = \"sqlserver\", which passes it as fixed-length data in an SBCS locale and as variable-length data in a DBCS locale (ski1742952487030), and the description of the input does not tell the locale: {text}"));
        }
        let w = words(body);
        let first = w.first().map_or("", String::as_str);
        if matches!(s.action, SqlAction::Execute) && first == "CONNECT" {
            return self.odbc_connect(s, values);
        }
        // Before what needs a current connection, as a name needs none.
        if matches!(s.action, SqlAction::Execute) && first == "DISCONNECT" {
            return self.odbc_disconnect(s, values);
        }
        // Before what needs a current connection, as it chooses one, also after CONNECT RESET or DISCONNECT of
        // the current one while others are open.
        if matches!(s.action, SqlAction::Execute) && first == "SET" && w.get(1).is_some_and(|x| x == "CONNECTION") {
            return self.odbc_set_connection(s, values);
        }
        // The same with a connection as without: the pages do not say that these are -19701 without
        // one ([`without_connection`]). The lowering refuses host tables in them (`sql_rows` of cobaltite-ir).
        if let Some(what) = without_connection(body).filter(|_| matches!(s.action, SqlAction::Execute)) {
            return self.needs_no_connection(s, body, what, values);
        }
        // "These two errors (-19701 and -19702) occur when a program refers to a connection which
        // does not exist. The most likely cause is attempting to execute an Embedded SQL statement
        // before a CONNECT has executed successfully, or after all connections have been
        // disconnected" (SQLCODE Values, hqm1742952528237). After CONNECT RESET of the current
        // connection, or DISCONNECT, while others are open, no page says which one is then current, if any. A
        // statement at its open cursor goes to the connection of the cursor, whichever is current.
        if self.session.odbc.as_deref().is_none_or(|o| o.names().is_empty()) {
            return self.own_code(s, -19701, "NULL connection name");
        }
        if !s.action.at_its_cursor() && self.session.odbc.as_deref().is_some_and(|o| o.current().is_none()) {
            return self.no_current(&text);
        }
        if tables_not_done {
            return refuse("host tables other than those of INSERT, a searched UPDATE or DELETE, SELECT INTO, FETCH NEXT, EXECUTE and CALL");
        }
        // What the last OPEN of the cursor kept for its CLOSE is not of this one.
        if matches!(s.action, SqlAction::Open { .. }) {
            let k = self.cursor_key();
            self.session.called_cursors.remove(&k);
        }
        // The parameters, one for each host variable, in the order of the text. `element`: of host
        // tables of `n` elements each, all of them tables, the element `k` (from 0), whose values
        // are the `k`-th of the `n` of each host variable; the values have one of each host variable
        // which is not a table, as that of FOR :n (`host_values`).
        //
        // The types of the parameters are asked for at most once, at the connection of the cursor for a positioned UPDATE
        // or DELETE (`runs_at`), and only where a value needs them ([`Self::param`]).
        let types: Types = Types::new();
        let runs_at: std::cell::OnceCell<String> = std::cell::OnceCell::new();
        let results = if matches!(s.action, SqlAction::Call) { s.into.len() } else { 0 };
        let params = |text: &str, element: Option<(u64, u64)>| -> Done<(String, Vec<Param>)> {
            let (t, names) = bound(text).or_else(wrong)?;
            let t = odbc::with_markers(&t);
            let ask = || {
                // A call goes to the driver in a text of its own.
                let is_call = matches!(s.action, SqlAction::Call) || is_open_esql_call(text);
                let call = is_call.then(|| odbc::call_of(&t, server.unwrap_or(crate::Server::PostgreSql)).ok()).flatten();
                let db = self.session.odbc.as_deref().expect("it is opened");
                match call {
                    Some(call) => db.described_params_of_call(&call),
                    None => db.described_params_of(&t, runs_at.get().map(String::as_str)),
                }
            };
            let mut params = Vec::new();
            let places = places_of(&names, &hosts, results);
            for (marker, n) in names.iter().enumerate() {
                // The host variables of a statement, and of the query of a cursor, are those which
                // the lowering found in its text, so each name has one: an internal error.
                let Some(i) = places[marker] else {
                    return wrong(format!("the host variable {n} of the text is not one of those of the statement, which is a defect of Cobaltite: {text}"));
                };
                let (one, at) = match element {
                    Some((count, k)) => {
                        let start: usize = hosts[..i].iter().map(|h| if h.occurs.is_some() { count as usize } else { 1 }).sum();
                        (Some(hosts[i].occurrence(k + 1)), start + k as usize)
                    }
                    None => (None, i),
                };
                let value = values.get(at).and_then(|(_, v)| v.clone());
                let type_of = || self.type_of_param(&types, &ask, marker);
                params.push(self.param(one.as_ref().unwrap_or(hosts[i]), value, binding, s.open_esql.is_some_and(|o| o.allow_null_char), &type_of)?);
            }
            Ok((t, params))
        };
        let key = (matches!(s.action, SqlAction::Open { .. }) || s.action.at_its_cursor()).then(|| self.cursor_key());
        let cursor = key.as_ref().map(|(source, name)| format!("{source} {name}"));
        let o = s.open_esql.unwrap_or_default();
        match &s.action {
            SqlAction::Execute if first == "COMMIT" || first == "ROLLBACK" => {
                if w.len() > 2 || w.get(1).is_some_and(|x| x != "WORK") {
                    return refuse(&format!("{first} other than {first} [WORK]"));
                }
                let db = self.session.odbc.as_mut().expect("it is opened");
                let ended = db.end(first == "COMMIT");
                self.called(s, ended, None)
            }
            SqlAction::Execute if tables && !s.into.is_empty() => {
                let (t, p) = params(body, None)?;
                self.selected_into_tables(s, &t, &p)
            }
            SqlAction::Execute if !s.into.is_empty() => {
                if first != "SELECT" {
                    return refuse("INTO other than that of SELECT INTO");
                }
                let (t, p) = params(body, None)?;
                let doubles = self.doubles(s);
                let db = self.session.odbc.as_mut().expect("it is opened");
                let opened = db.open(SELECTED, &t, &p);
                db.as_doubles(SELECTED, &doubles);
                // One row more than it takes, to tell whether there are more. The warnings of the
                // fetch of the row which it keeps are those of the statement, as with FETCH.
                let mut rows = Vec::new();
                let mut fetched = Ok(Called::default());
                let mut warnings = Vec::new();
                if opened.is_ok() {
                    for _ in 0..2 {
                        match db.fetch(SELECTED) {
                            Ok((Some(row), called)) => {
                                if rows.is_empty() {
                                    warnings = called.warnings;
                                }
                                rows.push(row);
                            }
                            Ok((None, called)) => {
                                fetched = Ok(called);
                                break;
                            }
                            Err(e) => {
                                fetched = Err(e);
                                break;
                            }
                        }
                    }
                }
                db.close(SELECTED);
                let called = match opened.and_then(|c| fetched.map(|_| c)) {
                    Ok(mut c) => {
                        c.warnings.extend(warnings);
                        c
                    }
                    Err(e) => return self.called(s, Err(e), None),
                };
                // Only the first row goes into the host variables; the second only tells that there
                // are more, so a value of it which could not go into them is no matter.
                let found = rows.len();
                let mut cells = Vec::new();
                let mut cut = false;
                if let Some(row) = rows.into_iter().next() {
                    let (row, was_cut) = self.cells(s, row)?;
                    cells.push(row);
                    cut = was_cut;
                }
                let mut answer = self.called(s, Ok(called), Some(Vec::new()))?;
                match found {
                    0 | 1 => answer.rows = Some(cells.into()),
                    // SELECT INTO which finds more rows keeps the first: +1, 21000 and SQLWARN4
                    // without CHECKSINGLETON, NOCHECKSINGLETON and ANSI92ENTRY, 0 and 00000 with
                    // NOCHECKSINGLETON (SELECT INTO, HRDBRHSQLO0B of Visual COBOL 11.0); what the
                    // host variables get with the others the pages do not tell.
                    _ => {
                        answer.ending = match o.check_singleton {
                            None if !o.ansi92_entry => Ending { code: 1, state: Some("21000".into()), warnings: vec![4], ..Ending::default() },
                            Some(false) => Ending { code: 0, state: Some("00000".into()), ..Ending::default() },
                            checks => {
                                let (code, by) = if checks == Some(true) { (-811, "CHECKSINGLETON") } else { (-1, "ANSI92ENTRY") };
                                return wrong(format!("not supported: a SELECT INTO which finds more than one row, which with {by} gives {code}, 21000 and SQLWARN4, but the pages of OpenESQL do not tell what the host variables get then (HRDBRHSQLO0B, HRDBRHSQLO05): {text}"));
                            }
                        };
                        answer.rows = Some(cells.into());
                    }
                }
                if cut {
                    self.with_cut(s, &mut answer)?;
                }
                Ok(answer)
            }
            SqlAction::Execute if AS_WRITTEN.contains(&first) => {
                // A positioned UPDATE or DELETE runs at the connection of its cursor, for the
                // statement only ([`Self::positioned`]); the current one is chosen again after it.
                let at = self.positioned(s, &w)?;
                if let Some(at) = &at {
                    let _ = runs_at.set(at.clone());
                }
                // With host tables it is executed once for each set of their elements (INSERT,
                // HRDBRHESQL0K of Visual COBOL 11.0); the lowering refuses them in a positioned one, and
                // where only some host variables are tables.
                if tables {
                    let n = self.row_count(s, None)?;
                    let sets = (0..n).map(|k| params(body, Some((n, k)))).collect::<Done<Vec<_>>>()?;
                    return self.written_sets(s, &w, &sets);
                }
                let (t, p) = params(body, None)?;
                let back = match at {
                    Some(at) => {
                        let back = self.odbc().current();
                        self.odbc().set_current(&at);
                        back
                    }
                    None => None,
                };
                let done = self.written(s, &w, &t, &p);
                if let Some(back) = back {
                    self.odbc().set_current(&back);
                }
                done
            }
            // PREPARE: SQLPrepare of the text (PREPARE, jmt1742952515913 of Visual COBOL 12.0,
            // HRDBRHESQL0M of 11.0), which the driver may check then or at EXECUTE.
            SqlAction::Prepare { name, .. } => {
                let dynamic = other.expect("the text of PREPARE is found before it comes here (`dynamic`)");
                // -19957, "Statement text not found or empty" (SQLCODE Values, hqm1742952528237).
                if dynamic.trim().is_empty() {
                    return self.own_code(s, -19957, "Statement text not found or empty");
                }
                let is_call = self.dynamic_allowed(s, dynamic, "PREPARE")?;
                let key = format!("{} {name}", self.program.source);
                if is_call {
                    if s.describes.is_some() {
                        return wrong(self.call_not_described("PREPARE INTO", &text));
                    }
                    let kept = self.odbc().prepare_call(&key).map(|()| Called::default());
                    return self.called(s, kept, None);
                }
                let db = self.session.odbc.as_mut().expect("it is opened");
                let prepared = db.prepare(&key, dynamic).map(|(c, _)| c);
                // PREPARE INTO is PREPARE and DESCRIBE (HRDBRHESQL0C, BKDBDBDATAS022).
                if prepared.is_err() || s.describes.is_none() {
                    return self.called(s, prepared, None);
                }
                let columns = self.sqlda_columns(s, &key, false)?;
                let mut answer = self.called(s, prepared, None)?;
                answer.columns = Some(columns);
                Ok(answer)
            }
            // DESCRIBE: "the data types, lengths and column names" of the result set of the prepared
            // statement (DESCRIBE, HRDBRHESQL0C of Visual COBOL 11.0), which SQLDescribeCol gives;
            // SELECT LIST FOR is the same. With BIND VARIABLES FOR "information about input
            // parameters is returned in the SQLDA rather than information about results columns",
            // which SQLDescribeParam gives.
            SqlAction::Describe { name, bind } => {
                let key = format!("{} {name}", self.program.source);
                if self.session.odbc.as_deref().and_then(|db| db.prepared(&key)).is_none() {
                    return wrong(format!("the statement {name} is prepared, but not at the database through ODBC, which is a defect of Cobaltite: {text}"));
                }
                if other.is_some_and(|t| odbc::dynamic_call(t).is_some()) {
                    return wrong(self.call_not_described("DESCRIBE", &text));
                }
                let columns = self.sqlda_columns(s, &key, *bind)?;
                let mut answer = Answer::of_database(None, Vec::new(), Ending::default());
                answer.columns = Some(columns);
                Ok(answer)
            }
            // DESCRIBE CURSOR: "describes the result set for an open cursor" (DESCRIBE, elf1742952514882 of Enterprise Developer 12.0),
            // that of the handle of the cursor: its text may be prepared again since, and GET NEXT RESULT SET gives it another one.
            SqlAction::DescribeCursor { .. } => {
                if let Some(why) = self.not_described(s) {
                    return wrong(why);
                }
                let (name, cursor) = (&self.cursor().name, cursor.expect("it is a cursor"));
                let db = self.session.odbc.as_deref().expect("it is opened");
                let columns = match self.told(s, db.described_cursor(&cursor), "SQLDescribeCol")? {
                    CursorColumns::NoResultSet => {
                        return wrong(format!("not supported: DESCRIBE CURSOR of the cursor {name}, which has no result set, as the page describes the result set of an open cursor (elf1742952514882): {text}"));
                    }
                    CursorColumns::RowOfCall => {
                        return refuse(&format!("DESCRIBE CURSOR of the cursor {name} of a stored procedure whose OUT parameters PostgreSQL gives as its row"));
                    }
                    CursorColumns::Columns(columns) => self.columns_of(s, columns, false)?,
                };
                let mut answer = Answer::of_database(None, Vec::new(), Ending::default());
                answer.columns = Some(columns);
                Ok(answer)
            }
            // EXECUTE IMMEDIATE: SQLExecDirect; "any results returned from this statement are
            // discarded ... If any rows are returned, SQLCODE is set to +1" (ezh1742952515167 of
            // Visual COBOL 12.0, HRDBRHESQL0H of 11.0).
            SqlAction::ExecuteImmediate { .. } => {
                let dynamic = other.expect("the text of EXECUTE IMMEDIATE is found before it comes here (`dynamic`)");
                // -19957, "Statement text not found or empty" (SQLCODE Values, hqm1742952528237).
                if dynamic.trim().is_empty() {
                    return self.own_code(s, -19957, "Statement text not found or empty");
                }
                if self.dynamic_allowed(s, dynamic, "EXECUTE IMMEDIATE")? {
                    let (inside, _) = self.prepared_call(dynamic, &text)?.expect("it is a call");
                    return self.called_procedure(s, &[], Vec::new(), &[(inside, Vec::new())], false);
                }
                self.commit_allowed(s, &words(dynamic))?;
                // Prepared first, so that whether it returns a result set is known before the
                // driver executes it (`rows_allowed`); then executed without parameters, as
                // SQLExecDirect would.
                let db = self.session.odbc.as_mut().expect("it is opened");
                let columns = match db.prepare(IMMEDIATE, dynamic) {
                    Ok((_, columns)) => columns,
                    Err(e) => return self.called(s, Err(e), None),
                };
                if let Err(e) = self.rows_allowed(s, columns) {
                    self.odbc().unprepare(IMMEDIATE);
                    return Err(e);
                }
                let db = self.session.odbc.as_mut().expect("it is opened");
                let executed = db.execute_prepared(IMMEDIATE, &[]);
                db.unprepare(IMMEDIATE);
                self.dynamic_done(s, dynamic, executed)
            }
            // EXECUTE: SQLExecute with the host variables of USING for the parameter markers
            // (xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G of 11.0).
            SqlAction::ExecutePrepared { name } => {
                let dynamic = other.expect("the text of the prepared statement is found before it comes here (`prepared`)");
                let key = format!("{} {name}", self.program.source);
                // CONNECT RESET and DISCONNECT forget the statements prepared at the connections they end, so that
                // EXECUTE of one is refused as not prepared before it comes here.
                let Some((columns, at)) = self.session.odbc.as_deref().and_then(|db| db.prepared(&key)) else {
                    return wrong(format!("the statement {name} is prepared, but not at the database through ODBC, which is a defect of Cobaltite: {text}"));
                };
                self.prepared_here(s, name, &at)?;
                // A call of a stored procedure, as the static one, with the host variables of USING for its parameter markers in
                // their order (CALL Statements, cdz1742952471651 of Visual COBOL 12.0), and for each row of tables.
                if let Some((inside, call)) = self.prepared_call(dynamic, &text)? {
                    self.call_markers_match(s, &call, "EXECUTE")?;
                    let types = Types::new();
                    let ask = || self.session.odbc.as_deref().expect("it is opened").described_params_of_call(&call);
                    let params = |element| Ok((inside.clone(), self.using_params(s, &ask, &types, values, binding, element)?));
                    let sets = match tables {
                        true => {
                            let n = self.row_count(s, None)?;
                            (0..n).map(|k| params(Some((n, k)))).collect::<Done<Vec<_>>>()?
                        }
                        false => vec![params(None)?],
                    };
                    let hosts: Vec<&Host<M::Place>> = using(s).iter().collect();
                    return self.called_procedure(s, &hosts, (0..hosts.len()).collect(), &sets, tables);
                }
                self.markers_match(s, dynamic, "EXECUTE", "xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G of 11.0")?;
                // With host tables in USING it is executed once for each set of their elements: FOR
                // :host_integer of EXECUTE is "the maximum number of host array elements processed"
                // (xhp1742952515067), and host arrays perform "multiple CALL, EXECUTE, INSERT, or UPDATE
                // operations" with one statement (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0), as
                // INSERT, UPDATE and DELETE written in the program are (HRDBRHESQL0K, HRDBRHESQL11,
                // HRDBRHESQL0B). Done for a prepared INSERT, UPDATE or DELETE without a result set;
                // the others are not done yet.
                if tables {
                    let w = words(dynamic);
                    if columns > 0 || !["INSERT", "UPDATE", "DELETE"].contains(&w.first().map_or("", String::as_str)) {
                        return refuse("host tables in USING of EXECUTE of a prepared statement other than INSERT, UPDATE or DELETE without a result set");
                    }
                    // "You cannot use host arrays with positioned update" and "delete" (bmh1742952517431, fut1742952514698 of Visual
                    // COBOL 12.0).
                    if cursor_after_current_of(dynamic).is_some() {
                        return wrong(format!(
                            "not supported: EXECUTE with host tables of a prepared {} WHERE CURRENT OF, as \"you cannot use host arrays with positioned update\" or delete (bmh1742952517431, fut1742952514698 of Visual COBOL 12.0): {text}",
                            w[0]
                        ));
                    }
                    let n = self.row_count(s, None)?;
                    let types = Types::new();
                    let sets = (0..n).map(|k| self.dynamic_params_of(s, &key, &types, values, binding, Some((n, k)))).collect::<Done<Vec<_>>>()?;
                    self.commit_allowed(s, &w)?;
                    return self.sets_done(s, &w, sets.len(), |db, k| db.execute_prepared(&key, &sets[k]).map(|(c, _)| c));
                }
                // "Only statements that do not return results are permitted" (xhp1742952515067), and
                // "If the prepared statement is used by an EXECUTE statement, :hvar cannot contain a
                // SQL statement that returns results" (PREPARE, jmt1742952515913); what then happens
                // no page says.
                if columns > 0 {
                    let place = format!(
                        "not supported: EXECUTE of the prepared statement {name}, which returns a result set of {columns} columns, as the pages say that only statements which do not return results can be executed so (xhp1742952515067 of Visual COBOL 12.0, jmt1742952515913), and not what happens then: {text}"
                    );
                    match self.decide("USQ063") {
                        Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                        decision => return wrong(refused_at(decision, place)),
                    }
                    self.rows_allowed(s, columns)?;
                }
                let params = self.dynamic_params_of(s, &key, &Types::new(), values, binding, None)?;
                self.commit_allowed(s, &words(dynamic))?;
                let db = self.session.odbc.as_mut().expect("it is opened");
                let executed = db.execute_prepared(&key, &params);
                self.dynamic_done(s, dynamic, executed)
            }
            SqlAction::Open { .. } => {
                let c = self.cursor();
                // A cursor of a prepared statement: its text, with the host variables of USING for
                // its parameter markers (OPEN, xth1742952515813 of Visual COBOL 12.0, HRDBRHESQL0L
                // of 11.0).
                let (query, prepared) = match &c.query {
                    Query::Text { text, .. } => (text.clone(), None),
                    Query::Prepared(name) => {
                        let key = format!("{} {name}", self.program.source);
                        let Some((_, at)) = self.session.odbc.as_deref().and_then(|db| db.prepared(&key)) else {
                            return wrong(format!("the statement {name} is prepared, but not at the database through ODBC, which is a defect of Cobaltite: {text}"));
                        };
                        self.prepared_here(s, name, &at)?;
                        (other.expect("the text of the prepared statement is found before it comes here (`prepared`)").to_string(), Some(key))
                    }
                };
                // The result set of a stored procedure (Working with Stored Procedures and Result Sets,
                // yiw1742952217328 of Visual COBOL 12.0), "forward only read only".
                if prepared.is_none() && is_open_esql_call(&query) {
                    if c.scroll_option.as_deref().is_some_and(|o| o != "FORWARD") || c.concurrency.as_deref().is_some_and(|o| !matches!(o, "READONLY" | "FASTFORWARD")) || c.sensitive.is_some() {
                        return refuse("a cursor of a stored procedure declared with a scroll option, a concurrency or a sensitivity, as it returns \"forward only read only result sets\" (yiw1742952217328 of Visual COBOL 12.0)");
                    }
                    let (t, p) = params(&query, None)?;
                    let call = odbc::call_of(&t, server.unwrap_or(crate::Server::PostgreSql)).or_else(|why| refuse_call(&why, &text))?;
                    // CLOSE gives what comes back ([`Self::closed_call`]).
                    let (_, names) = bound(&query).or_else(wrong)?;
                    let receiving = self.receiving(&call, &found(places_of(&names, &hosts, 0)), &hosts, &text)?;
                    let cursor = cursor.expect("it is a cursor");
                    let called = self.odbc().open_call(&cursor, &call, &p, &receiving);
                    return self.called(s, called, Some(Vec::new()));
                }
                // That of a prepared call, "forward only read only" too: the example of dynamic SQL with a stored procedure
                // declares it SCROLL and FOR READ ONLY (esh1742952471732 of Visual COBOL 12.0).
                let k = key.clone().expect("it is a cursor");
                if let Some((_, call)) = prepared.as_ref().map(|_| self.prepared_call(&query, &text)).transpose()?.flatten() {
                    let c = self.cursor();
                    let is_read_only = c.updates == Some(false) || c.concurrency.as_deref() == Some("READONLY");
                    let scrolls = match c.scroll_option.as_deref() {
                        None | Some("FORWARD") => false,
                        Some("SCROLL") => !is_read_only,
                        Some(_) => true,
                    };
                    if scrolls || c.updates == Some(true) || c.concurrency.as_deref().is_some_and(|o| !matches!(o, "READONLY" | "FASTFORWARD")) || c.sensitive.is_some() {
                        return refuse("a cursor of a prepared call of a stored procedure which is declared FOR UPDATE, with a scroll option other than FORWARD or SCROLL ... FOR READ ONLY, with a concurrency or with a sensitivity, as it returns \"forward only read only result sets\" (yiw1742952217328 of Visual COBOL 12.0)");
                    }
                    self.call_markers_match(s, &call, "OPEN")?;
                    let ask = || self.session.odbc.as_deref().expect("it is opened").described_params_of_call(&call);
                    let p = self.using_params(s, &ask, &Types::new(), values, binding, None)?;
                    let hosts: Vec<&Host<M::Place>> = using(s).iter().collect();
                    let of: Vec<usize> = (0..hosts.len()).collect();
                    let receiving = self.receiving(&call, &of, &hosts, &text)?;
                    // The addresses which the driver gets at OPEN, for CLOSE.
                    let uses = hosts.iter().map(|h| self.lasting_host(h)).collect::<Done<Vec<_>>>()?;
                    let back = receiving.iter().map(Option::is_some).collect();
                    let called = self.odbc().open_call(&cursor.expect("it is a cursor"), &call, &p, &receiving);
                    if called.is_ok() {
                        self.session.called_cursors.insert(k, CalledCursor { uses, back });
                    }
                    return self.called(s, called, Some(Vec::new()));
                }
                // How the driver is asked to open it ([`Self::opening`]).
                let how = self.opening(s, c, &query)?;
                if words(&query).first().is_none_or(|w| w != "SELECT" && w != "WITH") {
                    return refuse("a cursor of other than a query");
                }
                let (t, p) = if let Some(key) = &prepared {
                    self.markers_match(s, &query, "OPEN", "xth1742952515813 of Visual COBOL 12.0, HRDBRHESQL0L of 11.0")?;
                    (query.clone(), self.dynamic_params_of(s, key, &Types::new(), values, binding, None)?)
                } else {
                    params(&query, None)?
                };
                let cursor = cursor.expect("it is a cursor");
                let db = self.session.odbc.as_mut().expect("it is opened");
                let called = db.open_as(&cursor, &t, &p, &how);
                self.called(s, called, Some(Vec::new()))
            }
            // FETCH NEXT, PRIOR, FIRST and LAST (FETCH, wyi1742952484157 of Visual COBOL 12.0,
            // HRDBRHESQL0I of 11.0): a cursor which scrolls by SQLFetchScroll, one which does not
            // by SQLFetch; the lowering refuses the others for a cursor which does not scroll.
            SqlAction::Fetch { from: from @ (FetchFrom::Next | FetchFrom::Prior | FetchFrom::First | FetchFrom::Last), is_rowset: false, .. } => {
                let k = key.expect("it is a cursor");
                if self.not_open_with_ansi92(s, &k) {
                    return Ok(Answer::of_database(None, Vec::new(), open_esql_errors::not_open(&s.text)));
                }
                if self.session.open.get(&k).is_none_or(|o| o.ended_by.is_some()) {
                    return wrong(format!("not supported: FETCH of the cursor {}, which is not open, as the pages of OpenESQL give its SQLSTATE only with ANSI92ENTRY: {text}", k.1));
                }
                // Also of one declared SCROLL (esh1742952471732 of Visual COBOL 12.0).
                if self.session.called_cursors.contains_key(&k) && !matches!(from, FetchFrom::Next) {
                    return wrong(format!("not supported: FETCH other than FETCH NEXT of the cursor {} of a stored procedure, which returns \"forward only read only result sets\" (yiw1742952217328 of Visual COBOL 12.0): {text}", k.1));
                }
                let orientation = self.cursor().scrolls.then_some(match from {
                    FetchFrom::Prior => Orientation::Prior,
                    FetchFrom::First => Orientation::First,
                    FetchFrom::Last => Orientation::Last,
                    _ => Orientation::Next,
                });
                let cursor = cursor.expect("it is a cursor");
                let doubles = self.doubles(s);
                if tables {
                    return self.fetched_into_tables(s, &cursor, orientation, &doubles);
                }
                let db = self.session.odbc.as_mut().expect("it is opened");
                db.as_doubles(&cursor, &doubles);
                let fetched = match orientation {
                    Some(o) => db.fetch_scroll(&cursor, o),
                    None => db.fetch(&cursor),
                };
                match fetched {
                    Ok((Some(row), called)) => {
                        let (row, cut) = self.cells(s, row)?;
                        let mut answer = self.called(s, Ok(called), Some(vec![row]))?;
                        if cut {
                            self.with_cut(s, &mut answer)?;
                        }
                        Ok(answer)
                    }
                    // "100 ... the end of the results set has been reached" (hqm1742952528237),
                    // which `answered` makes of no row.
                    Ok((None, _)) => self.called(s, Ok(Called::default()), Some(Vec::new())),
                    Err(e) => self.called(s, Err(e), None),
                }
            }
            // CURRENT, BEFORE, AFTER, ABSOLUTE and RELATIVE are not on the page of FETCH of OpenESQL
            // (wyi1742952484157).
            SqlAction::Fetch { .. } => refuse("FETCH other than FETCH NEXT, PRIOR, FIRST or LAST of one row"),
            SqlAction::Close { .. } => {
                // As with FETCH: CLOSE of a cursor which was never opened, or which COMMIT or
                // ROLLBACK closed, has no SQLCODE on the pages of OpenESQL (hqm1742952528237).
                let k = key.expect("it is a cursor");
                if self.session.open.get(&k).is_none_or(|o| o.ended_by.is_some()) {
                    return wrong(format!("not supported: CLOSE of the cursor {}, which is not open, as the pages of OpenESQL do not give its SQLCODE: {text}", k.1));
                }
                let cursor = cursor.expect("it is a cursor");
                if let Query::Text { text: query, uses, .. } = &self.cursor().query {
                    if is_open_esql_call(query) {
                        let (_, names) = bound(query).or_else(wrong)?;
                        let uses = uses.clone();
                        let of = found(places_of(&names, &uses.iter().collect::<Vec<_>>(), 0));
                        return self.closed_call(s, &cursor, &uses, &of);
                    }
                }
                self.call_storage(&k, &s.text)?;
                if let Some(c) = self.session.called_cursors.get(&k) {
                    let uses = c.uses.clone();
                    return self.closed_call(s, &cursor, &uses, &(0..uses.len()).collect::<Vec<_>>());
                }
                let db = self.session.odbc.as_mut().expect("it is opened");
                db.close(&cursor);
                Ok(Answer::of_database(None, Vec::new(), Ending::default()))
            }
            // CALL and EXECSP ([`Self::called_procedure`]), once, or for each row of the host tables: "The effect of using a
            // parameter array is the same as repeating the statement for each element of the array" (yiw1742952217328 of
            // Visual COBOL 12.0).
            SqlAction::Call => {
                let sets = match tables {
                    true => {
                        let n = self.row_count(s, None)?;
                        (0..n).map(|k| params(body, Some((n, k)))).collect::<Done<Vec<_>>>()?
                    }
                    false => vec![params(body, None)?],
                };
                let (_, names) = bound(body).or_else(wrong)?;
                self.called_procedure(s, &hosts, found(places_of(&names, &hosts, results)), &sets, tables)
            }
            // GET NEXT RESULT SET (qez1742952484255 of Visual COBOL 12.0): "If additional result sets are not available,
            // GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000". The next one is that of a stored
            // procedure or of a DECLARE CURSOR with several queries.
            SqlAction::NextResultSet { .. } => {
                let k = key.expect("it is a cursor");
                if self.session.open.get(&k).is_none_or(|o| o.ended_by.is_some()) {
                    return wrong(format!("not supported: GET NEXT RESULT SET for the cursor {}, which is not open, as the pages of OpenESQL do not give its SQLCODE: {text}", k.1));
                }
                let next = self.odbc().next_results(&cursor.expect("it is a cursor"));
                match next {
                    Ok(c) if c.no_data => Ok(Answer::of_database(None, Vec::new(), Ending { code: 100, state: Some("02000".into()), ..Ending::default() })),
                    next => self.called(s, next, None),
                }
            }
            _ => refuse("this statement"),
        }
    }

    /// CALL and EXECSP of a stored procedure (CALL, iaq1742951816041 of Visual COBOL 12.0; EXECSP, gmc1742952483983), with the
    /// parameters `sets`, one for the whole or one for each row of the host tables (`tables`). `hosts`: those of the
    /// statement, with the one of the result last; `of`: the place there of each parameter. What a parameter with OUT, OUTPUT or
    /// INOUT and the result give goes into its host variable as a column of a row does ([`Self::cells`]), a NULL by the
    /// indicator.
    ///
    /// The point USQ112: a stored procedure which gives a result set to a CALL without a cursor, as "you must first declare
    /// it using the DECLARE CURSOR statement" (yiw1742952217328), and no page says what one without it gets. With PostgreSQL
    /// a CALL with OUT or INOUT parameters gives their values as a row itself (CALL, PostgreSQL documentation).
    fn called_procedure(&mut self, s: &Sql<M::Place>, hosts: &[&Host<M::Place>], of: Vec<usize>, sets: &[(String, Vec<Param>)], tables: bool) -> Done<Answer> {
        let text = short(&s.text);
        let server = self.description.database.as_ref().map_or(crate::Server::PostgreSql, |d| d.server);
        let call = odbc::call_of(&sets[0].0, server).or_else(|why| refuse_call(&why, &text))?;
        let receiving = self.receiving(&call, &of, hosts, &text)?;
        let mut gave = Vec::new();
        let commits = self.session.odbc.as_deref().is_some_and(|o| o.current().is_some_and(|c| o.autocommits(&c)));
        let mut answer = match tables {
            // EXECUTE IMMEDIATE has no host variable for what comes back: that is discarded.
            false => match if matches!(s.action, SqlAction::ExecuteImmediate { .. }) { self.odbc().call_discarding(&call) } else { self.odbc().call(&call, &sets[0].1, &receiving) } {
                Ok(g) => {
                    self.procedure_ran = Some(commits);
                    let answer = self.called(s, Ok(g.called.clone()), None)?;
                    gave.push(g);
                    answer
                }
                Err(e) => return self.called(s, Err(e), None),
            },
            true => {
                let w = ["CALL".to_string()];
                let done = self.sets_done(s, &w, sets.len(), |db, k| {
                    db.call(&call, &sets[k].1, &receiving).map(|g| {
                        let called = g.called.clone();
                        gave.push(g);
                        called
                    })
                });
                // Also after an error of a later one, the point USQ087.
                self.procedure_ran = (!gave.is_empty()).then_some(commits);
                let mut answer = done?;
                // The rows which the driver counts are not those of the CALL.
                answer.ending.rows = None;
                answer
            }
        };
        if answer.ending.code < 0 {
            return Ok(answer);
        }
        // More than one row is a result set, of a function which returns a set also with the host variable of its result.
        let has_own_row = server == crate::Server::PostgreSql && receiving.iter().any(Option::is_some);
        let mut result_sets = gave.iter().filter(|g| !g.result_sets.is_empty() && !(has_own_row && g.is_one_row())).peekable();
        if result_sets.peek().is_some() {
            // "Any results returned from this statement are discarded ... If any rows are returned, SQLCODE is set to +1" (EXECUTE
            // IMMEDIATE, ezh1742952515167 of Visual COBOL 12.0).
            if matches!(s.action, SqlAction::ExecuteImmediate { .. }) {
                if result_sets.any(|g| g.result_sets.iter().any(|n| *n > 0)) {
                    self.rows_allowed(s, 1)?;
                    answer.ending.code = 1;
                }
                return Ok(answer);
            }
            let place = format!(
                "not supported: a stored procedure which gives a result set to a CALL without a cursor, as \"you must first declare it using the DECLARE CURSOR statement\" (yiw1742952217328 of Visual COBOL 12.0), and no page says what a program gets without one: {text}"
            );
            return wrong(refused_at(self.decide("USQ112"), place));
        }
        self.given_back(s, hosts, &of, gave, tables, &mut answer)?;
        Ok(answer)
    }

    /// A refusal `e` of a statement in which a stored procedure ran ([`Executing::procedure_ran`]): it tells what becomes of the
    /// changes of the procedure. With AUTOCOMMIT "each SQL statement is treated as a separate transaction and is committed
    /// immediately upon execution" (HRDBRHSQLO06 of Visual COBOL 3.0), and it is not switched off for the call, as a procedure
    /// which ends a transaction itself would then fail.
    pub(super) fn after_procedure(&self, e: Wrong) -> Wrong {
        let what = match self.procedure_ran {
            None => return e,
            Some(true) => "what it changed stays, as AUTOCOMMIT is on",
            Some(false) => "what it changed is rolled back, as AUTOCOMMIT is off, but for what it committed itself",
        };
        match e {
            Wrong::Text(t) => Wrong::Text(format!("{t}; the stored procedure has already run, and {what}")),
            other => other,
        }
    }

    /// What gets the value of each parameter of a call where it comes back, with whether it is sent too ([`odbc::Odbc::call`]);
    /// `of`: the place of its host variable in `hosts`.
    #[allow(clippy::type_complexity)]
    fn receiving(&self, call: &odbc::CallText, of: &[usize], hosts: &[&Host<M::Place>], text: &str) -> Done<Vec<Option<(Receiving, bool)>>> {
        if call.ways.len() != of.len() {
            return wrong(format!("the parameters of a call are not those of its text, which is a defect of Cobaltite: {text}"));
        }
        let mut receiving = Vec::new();
        // The bytes of a binary value would come as hexadecimal digits into characters ("SQL to C: Binary", ODBC 3 reference).
        // PostgreSQL tells its type with the row of the values; of the others the type of the parameter is asked for, and one
        // which is not known is refused before the procedure runs.
        let is_postgresql = self.description.database.as_ref().is_some_and(|d| d.server == crate::Server::PostgreSql);
        let types = Types::new();
        let ask = || self.session.odbc.as_deref().expect("it is opened").described_params_of_call(call);
        for (marker, (way, &i)) in call.ways.iter().zip(of).enumerate() {
            let what = match way {
                Way::In => None,
                way => Some((self.receiving_of(hosts[i])?, *way == Way::InOut)),
            };
            receiving.push(match what {
                Some((Receiving::Text { size, .. }, sent)) if !is_postgresql => match self.type_of_param(&types, &ask, marker).and_then(is_binary) {
                    Ok(true) => Some((Receiving::Binary { size, fixed: false }, sent)),
                    Ok(false) => what,
                    Err(untold) => {
                        return wrong(format!(
                            "not supported: the value which the stored procedure gives back for {}, as it is not known whether the parameter is a binary one, whose bytes the driver would give as hexadecimal digits: {}: {text}",
                            hosts[i].name.trim_start_matches(':'),
                            untold.why()
                        ))
                    }
                },
                what => what,
            });
        }
        Ok(receiving)
    }

    /// CLOSE of the cursor of a stored procedure, with the host variables `uses`, of which `of` has the place of that of each parameter: it gives the parameters which come
    /// back and the result, as the restriction on the page of OPEN (HRDBRHESQL0L of Visual COBOL 11.0; BKDBDBESQLS017) tells
    /// that the output host variables are updated "when the cursor of a call of a stored procedure is closed", where the
    /// procedure "is called with OPEN", "returns a return value, output parameters or both" and "returns a result set".
    fn closed_call(&mut self, s: &Sql<M::Place>, cursor: &str, uses: &[Host<M::Place>], of: &[usize]) -> Done<Answer> {
        let hosts: Vec<&Host<M::Place>> = uses.iter().collect();
        let commits = self.session.odbc.as_deref().is_some_and(|o| o.cursor_of(cursor).is_some_and(|(c, _)| o.autocommits(&c)));
        let gave = match self.odbc().close_call(cursor) {
            Ok(gave) => gave,
            Err(e) => return self.called(s, Err(e), None),
        };
        self.procedure_ran = Some(commits);
        // PostgreSQL gives what comes back as the only row of the call. The point USQ114: a function which returns a set gave
        // another number of rows, and no page says what the host variables get then.
        if let (Some(why), true) = (&gave.not_given, gave.not_one_row) {
            let place = format!(
                "not supported: {why}, as CLOSE gives the return value and the output parameters of a stored procedure (HRDBRHESQL0L of Visual COBOL 11.0), and no page says what their host variables get then: {}",
                short(&s.text)
            );
            return wrong(refused_at(self.decide("USQ114"), place));
        }
        let mut answer = self.called(s, Ok(Called { no_data: false, ..gave.called.clone() }), None)?;
        // The result is among them.
        let of_call = Sql { uses: uses.to_vec(), ..s.clone() };
        self.given_back(&of_call, &hosts, of, vec![gave], false, &mut answer)?;
        Ok(answer)
    }

    /// Puts what the calls of a stored procedure gave back into `answer`: the parameters by the places of their host variables in
    /// `s.uses` ([`Answer::back`]), with the element of the call for those of host tables, and the result, whose host variable
    /// comes after those of `s.uses`, as the only column of a row.
    fn given_back(&self, s: &Sql<M::Place>, hosts: &[&Host<M::Place>], of: &[usize], gave: Vec<odbc::Gave>, tables: bool, answer: &mut Answer) -> Done<()> {
        let text = short(&s.text);
        let mut cut = false;
        for (k, g) in gave.into_iter().enumerate() {
            if let Some(why) = g.not_given {
                return wrong(format!("not supported: {why}: {text}"));
            }
            let (mut into, mut row, mut places) = (Vec::new(), Vec::new(), Vec::new());
            for (value, &i) in g.values.into_iter().zip(of) {
                // Those which only are sent have none.
                let Some(value) = value else { continue };
                let h = hosts[i];
                if value.value.is_none() && h.indicator.is_none() {
                    return wrong(format!("not supported with a database through ODBC yet: NULL for {}, which has no indicator, as what OpenESQL gives then is not done yet: {text}", h.name));
                }
                into.push(if h.occurs.is_some() { h.occurrence(k as u64 + 1) } else { h.clone() });
                row.push(value);
                places.push(i);
            }
            let gets = Sql { into, ..s.clone() };
            let (cells, was_cut) = self.cells(&gets, row)?;
            cut |= was_cut;
            for ((h, cell), i) in gets.into.iter().zip(cells).zip(places) {
                // The result is the one after the host variables of `uses`.
                if i >= s.uses.len() {
                    answer.rows = Some(vec![vec![cell]].into());
                    continue;
                }
                let value = match cell {
                    Cell::Null => None,
                    Cell::Value(v) => Some(v),
                    // As a column of that type.
                    Cell::Datetime(d) => Some(Value::Text(self.datetime_for(s, h, &d)?)),
                    Cell::Boolean(_) => return wrong(format!("a parameter came back as a truth value, which is a defect of Cobaltite: {text}")),
                };
                answer.back.push((i, (tables && s.uses[i].occurs.is_some()).then_some(k as u64 + 1), value));
            }
        }
        if cut {
            self.with_cut(s, answer)?;
        }
        Ok(())
    }

    /// What a host variable is bound as to get the value of a parameter which comes back: as it is sent ([`Self::param`]), by
    /// the table of SQL/COBOL Data Type Mappings (uie1742952528511 of Visual COBOL 12.0).
    fn receiving_of(&self, h: &Host<M::Place>) -> Done<Receiving> {
        let p = match &h.value {
            HostValue::Varying { text, .. } => {
                let size = self.m.size(text)?;
                return Ok(if h.binary { Receiving::Binary { size, fixed: false } } else { Receiving::Text { size, fixed: false } });
            }
            HostValue::Item(p) => p,
        };
        let size = self.m.size(p)?;
        // The text from which a record gets its items (`set_record`).
        if h.form.is_some_and(|f| f.kind.is_record()) {
            return Ok(Receiving::Text { size: super::records::LONGEST, fixed: false });
        }
        Ok(match self.m.kind(p) {
            Kind::Floating(f) if size == 4 && !f.is_hexadecimal() => Receiving::Real,
            Kind::Floating(_) => Receiving::Double,
            Kind::Number(n) => Receiving::Number { digits: n.digits.max(1) + n.scale.min(0).unsigned_abs(), scale: n.scale.max(0).unsigned_abs() },
            _ if h.binary => Receiving::Binary { size, fixed: true },
            _ => Receiving::Text { size, fixed: false },
        })
    }

    /// The values of the host variables of CALL and EXECSP: NULL for one which only comes back (OUT and OUTPUT, and the
    /// result), whose value before the call is not sent, so that it is not read: it may hold anything.
    pub(super) fn call_values(&self, s: &Sql<M::Place>, rows: Option<u64>) -> Done<Values> {
        let hosts: Vec<&Host<M::Place>> = s.uses.iter().chain(&s.into).collect();
        self.call_values_in(super::to_database::without_for(&s.text), &hosts, s.into.len(), rows)
    }

    /// As [`Self::call_values`], of the call `text` of a cursor with the host variables `uses`, that of the result among them.
    pub(super) fn call_values_of(&self, text: &str, uses: &[Host<M::Place>]) -> Done<Values> {
        self.call_values_in(text, &uses.iter().collect::<Vec<_>>(), 0, None)
    }

    /// The values of the host variables `hosts` of the call `text`, but of the last `results`, which only get its result.
    fn call_values_in(&self, text: &str, hosts: &[&Host<M::Place>], results: usize, rows: Option<u64>) -> Done<Values> {
        let server = self.description.database.as_ref().map_or(crate::Server::PostgreSql, |d| d.server);
        let (names, ways) = bound(text)
            .and_then(|(t, names)| odbc::call_of(&odbc::with_markers(&t), server).map(|c| (names, c.ways)))
            // Refused where it is executed.
            .unwrap_or_default();
        let mut out = Vec::new();
        let places = places_of(&names, hosts, results);
        for (i, &h) in hosts.iter().enumerate().take(hosts.len() - results) {
            match places.iter().position(|p| *p == Some(i)).and_then(|marker| ways.get(marker)) {
                Some(Way::Out) => out.extend((0..rows.filter(|_| h.occurs.is_some()).unwrap_or(1)).map(|_| (h.name.clone(), None))),
                _ => out.extend(self.host_values(std::slice::from_ref(h), rows)?),
            }
        }
        Ok(out)
    }

    /// The text of the statement which EXECUTE, or OPEN of its cursor, takes, where it is a call of a stored procedure.
    pub(super) fn dynamic_call_of(&self, s: &Sql<M::Place>) -> Option<String> {
        let name = match &s.action {
            SqlAction::ExecutePrepared { name } => name,
            SqlAction::Open { .. } => match &self.cursor().query {
                Query::Prepared(name) => name,
                Query::Text { .. } => return None,
            },
            _ => return None,
        };
        let (text, ..) = self.session.prepared.get(&(self.program.source, name.clone()))?;
        odbc::dynamic_call(text).map(|_| text.clone())
    }

    /// Which of the host variables of the static call `text` get a value back, for the answers of a description: `uses` of them, in the
    /// order of the text after the `results` which get its result. None is told where they are not one for one, as with a group.
    pub(super) fn static_gives_back(&self, text: &str, uses: usize, results: usize) -> Vec<bool> {
        if !is_open_esql_call(text) {
            return Vec::new();
        }
        let back = bound(text).map(|(t, _)| odbc::gives_back(&odbc::with_markers(&t))).unwrap_or_default();
        if back.len() == uses + results { back[results..].to_vec() } else { Vec::new() }
    }

    /// The host variables of a call in the order in which an answer finds them by their names ([`given_first`]). One which stands for
    /// several parameters which come back is refused, as the answer does not tell which of them it means.
    pub(super) fn answered_uses(&self, a: &Answer, uses: &[Host<M::Place>], back: &[bool], text: &str) -> Done<Vec<Host<M::Place>>> {
        for (item, _) in &a.sets {
            let wanted = item.text.trim_start_matches(':');
            let is_it = |h: &Host<M::Place>| {
                let name = h.name.trim_start_matches(':');
                name.eq_ignore_ascii_case(wanted) || h.occurs.is_some() && item.groups.is_empty() && name.eq_ignore_ascii_case(&item.name)
            };
            let count = uses.iter().zip(back).filter(|(h, back)| **back && is_it(h)).count();
            if count > 1 {
                return wrong(format!("not supported: an answer which sets {}, which stands for {count} parameters which come back, as an answer names the host variable and not the parameter; use a host variable for each: {}", item.text, short(text)));
            }
        }
        Ok(given_first(uses, back))
    }

    /// How many of the host variables of a statement are not that of FOR.
    pub(super) fn count_without_for(s: &Sql<M::Place>) -> usize {
        using(s).len()
    }

    /// As [`Self::call_values`], of the call `text` of dynamic SQL, whose parameter markers the host variables `uses` stand for in
    /// their order; that of FOR comes after them.
    pub(super) fn dynamic_call_values(&self, text: &str, uses: &[Host<M::Place>], rows: Option<u64>) -> Done<Values> {
        // One which cannot be made is refused where it is executed.
        let ways = self.prepared_call(text, "").ok().flatten().map(|(_, call)| call.ways).unwrap_or_default();
        let mut out = Vec::new();
        for (i, h) in uses.iter().enumerate() {
            match ways.get(i) {
                Some(Way::Out) => out.extend((0..rows.filter(|_| h.occurs.is_some()).unwrap_or(1)).map(|_| (h.name.clone(), None))),
                _ => out.extend(self.host_values(std::slice::from_ref(h), rows)?),
            }
        }
        Ok(out)
    }

    /// The call of a stored procedure which the text `dynamic` of dynamic SQL is, without its braces ([`odbc::dynamic_call`]);
    /// `None` for another statement.
    fn prepared_call(&self, dynamic: &str, text: &str) -> Done<Option<(String, odbc::CallText)>> {
        let Some(odbc::DynamicCall::Enclosed(inside)) = odbc::dynamic_call(dynamic) else { return Ok(None) };
        let server = self.description.database.as_ref().map_or(crate::Server::PostgreSql, |d| d.server);
        let call = odbc::call_of(inside, server).or_else(|why| refuse_call(&why, text))?;
        Ok(Some((inside.to_string(), call)))
    }

    /// Whether the text of PREPARE or EXECUTE IMMEDIATE is a call of a stored procedure, which is done then; refused is what the pages
    /// say its text cannot have. No level of USQ064 accepts that, as the text does not go to the driver as it is: it is made of the
    /// parameters.
    fn dynamic_call_allowed(&self, s: &Sql<M::Place>, dynamic: &str, verb: &str) -> Done<bool> {
        let text = short(&s.text);
        let Some(call) = odbc::dynamic_call(dynamic) else { return Ok(false) };
        if odbc::has_comment(dynamic) {
            return wrong(format!("not supported with a database through ODBC yet: {verb} of a call of a stored procedure with a comment in its text; leave the comment out: {text}"));
        }
        if call == odbc::DynamicCall::NotEnclosed {
            return wrong(format!(
                "not supported: {verb} of a CALL which is not in braces, as in dynamic SQL \"the whole call statement must be enclosed in braces\" (cdz1742952471651 of Visual COBOL 12.0); write {{CALL ...}}: {text}"
            ));
        }
        let immediate = verb == "EXECUTE IMMEDIATE";
        let found = odbc::not_allowed(dynamic, false, immediate);
        if !found.is_empty() {
            let (page, instead) = match immediate {
                true => ("as EXECUTE IMMEDIATE \"cannot contain input parameter markers or host variables\" (ezh1742952515167 of Visual COBOL 12.0)", "use PREPARE, and EXECUTE with the host variables in USING"),
                false => ("as the text of PREPARE \"cannot contain host variables\" (jmt1742952515913 of Visual COBOL 12.0)", "write ? for it, and name the host variable in USING"),
            };
            return wrong(format!("not supported: {verb} of a call of a stored procedure with {}, {page}; {instead}: {text}", found.join(" and ")));
        }
        self.prepared_call(dynamic, &text)?;
        Ok(true)
    }

    /// EXECUTE of a prepared call of a stored procedure, and OPEN of its cursor, need one host variable for each parameter marker
    /// (xhp1742952515067 of Visual COBOL 12.0). No level of USQ064 accepts another number, as which host variable a value comes
    /// back to is then not known.
    fn call_markers_match(&self, s: &Sql<M::Place>, call: &odbc::CallText, verb: &str) -> Done<()> {
        let (markers, hosts) = (call.ways.len(), using(s).len());
        if markers == hosts {
            return Ok(());
        }
        wrong(format!(
            "not supported: {verb} with {hosts} host variables in USING for a call of a stored procedure with {markers} parameter markers, as their numbers must match (xhp1742952515067 of Visual COBOL 12.0): {}",
            short(&s.text)
        ))
    }

    /// Why the result set or the parameters of a prepared call are not described.
    fn call_not_described(&self, verb: &str, text: &str) -> String {
        format!("not supported with a database through ODBC yet: {verb} of a call of a stored procedure, as what it gives is only known when it runs; DESCRIBE CURSOR describes its result set after OPEN: {text}")
    }

    /// "OpenESQL doesn't support using unsigned packed decimal host variables" (SQL Data Types, uie1742952528511 of
    /// Visual COBOL 12.0, HRDBRHESQL13 of 11.0).
    fn not_unsigned_packed(&self, h: &Host<M::Place>, text: &str) -> Done<()> {
        if let HostValue::Item(p) = &h.value {
            if let Kind::Number(n) = self.m.kind(p) {
                if matches!(n.repr, Repr::UnsignedPacked) || matches!(n.repr, Repr::Packed) && !n.signed {
                    return wrong(format!("not supported: the unsigned packed decimal host variable {}, as \"OpenESQL doesn't support using unsigned packed decimal host variables\" (uie1742952528511 of Visual COBOL 12.0): {text}", h.name.trim_start_matches(':')));
                }
            }
        }
        Ok(())
    }

    /// The statements which are about OpenESQL and not for a connection ([`without_connection`]). Where they end well,
    /// SQLCODE is 0, "The statement ran without error" (SQLCODE Values, hqm1742952528237).
    fn needs_no_connection(&mut self, s: &Sql<M::Place>, body: &str, what: Unconnected, values: &[(String, Option<String>)]) -> Done<Answer> {
        let text = short(&s.text);
        let done = || Ok(Answer::of_database(None, Vec::new(), Ending::default()));
        match what {
            Unconnected::SetOption => {
                self.odbc_set_option(s, body, values)?;
                done()
            }
            Unconnected::Connection | Unconnected::Database => self.odbc_information(s, what == Unconnected::Database),
            // The page says that SET :h gives "information about OpenESQL connections and databases", and draws OPTION
            // with a value of the option, but not what the host variable gets, nor whether the option is set.
            Unconnected::OptionOf => {
                let place = format!(
                    "not supported: SET of a host variable to OPTION, as the page draws it with a value of the option and does not say what the host variable gets, nor whether the option is set (SET host_variable, dvh1742952516867 of Visual COBOL 12.0): {text}"
                );
                wrong(refused_at(self.decide("USQ091"), place))
            }
            // 0 and OFF turn the trace off, DEFAULT takes the level of the directive TRACELEVEL again, and 1 to 6 write to
            // a trace file (SET TRACELEVEL, dkf1742952517148). The traces are not written, as with the directive, which a warning
            // tells where the program asks for one (`asks_for_traces`); nothing which the program gets depends on them.
            Unconnected::TraceLevel => match &words(body)[2..] {
                [level] if ["0", "1", "2", "3", "4", "5", "6", "OFF", "DEFAULT"].contains(&level.as_str()) => done(),
                _ => wrong(format!("not supported: SET TRACELEVEL with a level which is not 0 to 6, OFF or DEFAULT, those of its page (dkf1742952517148 of Visual COBOL 12.0): {text}")),
            },
            Unconnected::Henv => wrong(format!(
                "not supported: GET HENV, which gives the handle of the ODBC environment in a PIC X(4) COMP-5 for calls of ODBC which the program makes itself, which are not executed (tmr1742952515452 of Visual COBOL 12.0): {text}"
            )),
            Unconnected::Bind => wrong(format!(
                "not supported: BIND CONNECTION, which \"Enables a JDBC connection object to be shared with OpenESQL\", of which there are none through ODBC (oyt1742952487615 of Enterprise Developer 12.0): {text}"
            )),
        }
    }

    /// SET OPTION (zao1742952516965 of Visual COBOL 12.0). LOGINTIME is the number of seconds which a CONNECT after it waits
    /// (its example sets it before CONNECT), QUERYTIME the one which a statement after it waits; 0 is no limit for both.
    /// The driver keeps the time (SQL_ATTR_LOGIN_TIMEOUT, SQL_ATTR_QUERY_TIMEOUT). APPLICATION and HOST, "the application name" and
    /// "the host workstation name which is passed by OpenESQL ... when a CONNECT TO statement is executed", go into the
    /// connection string of each CONNECT after it ([`odbc::with_client`]). Those of dates and times are read and set in
    /// `Executing::sql`, as with the answers of a description.
    fn odbc_set_option(&mut self, s: &Sql<M::Place>, body: &str, values: &[(String, Option<String>)]) -> Done<()> {
        let text = short(&s.text);
        let w = words(body);
        let name = w.get(2).map_or("", String::as_str);
        // "you can place an equals (=) sign between an option and its parameter".
        let value: Vec<&str> = w.iter().skip(3).map(String::as_str).skip_while(|x| *x == "=").collect();
        let seconds = || -> Done<u32> {
            // "A literal or the name of a host variable", which "must contain ... numeric values for LOGINTIME or QUERYTIME".
            let given = match value[..] {
                [":", ..] => values.first().and_then(|(_, v)| v.clone()),
                [one] => Some(one.to_string()),
                _ => None,
            };
            match given.as_deref().and_then(|v| v.trim().parse::<u32>().ok()) {
                Some(n) => Ok(n),
                None => wrong(format!("not supported: SET OPTION {name} with a value which is not a number of seconds, as its page has it (zao1742952516965 of Visual COBOL 12.0): {text}")),
            }
        };
        // "The host variable must contain character values for APPLICATION or HOST".
        let characters = || -> Done<String> {
            let given = match value[..] {
                [":", ..] if !s.uses.first().is_some_and(|h| self.is_number(h)) => values.first().and_then(|(_, v)| v.clone()).map(|v| v.trim_end().to_string()),
                [":", ..] => None,
                _ => odbc::last_literal(&s.text),
            };
            match given {
                Some(v) => Ok(v),
                None => wrong(format!("not supported: SET OPTION {name} with a value which is not a literal or a host variable with characters, as its page has it (zao1742952516965 of Visual COBOL 12.0): {text}")),
            }
        };
        match name {
            "LOGINTIME" => self.session.odbc_waits.login = Some(seconds()?),
            "QUERYTIME" => self.session.odbc_waits.query = Some(seconds()?),
            "APPLICATION" => self.session.odbc_client.application = Some(characters()?),
            "HOST" => self.session.odbc_client.host = Some(characters()?),
            "DATE" | "TIME" | "DATEDELIM" | "TIMEDELIM" | "TSTAMPSEP" | "DETECTDATE" => return Ok(()),
            _ => return wrong(format!("not supported: SET OPTION {name}, which its page does not have (zao1742952516965 of Visual COBOL 12.0): {text}")),
        }
        let waits = self.session.odbc_waits;
        if let Some(db) = self.session.odbc.as_mut() {
            db.wait(waits);
        }
        Ok(())
    }

    /// SET :h = CURRENT CONNECTION, the name of the current connection "as specified in the EXEC SQL CONNECT statement"
    /// (DEFAULT for one without a name, bcj1764777205979), and SET :h = CURRENT DATABASE, its type: DB2, SQLSERVER, ORACLE,
    /// POSTGRESQL or OTHER; "If there is no current open connection, host_variable is set to NONE for both" (SET
    /// host_variable, dvh1742952516867 of Visual COBOL 12.0). The type is that of `kind` of `[database]`.
    fn odbc_information(&mut self, s: &Sql<M::Place>, database: bool) -> Done<Answer> {
        let text = short(&s.text);
        let h = match &s.into[..] {
            [h] if h.indicator.is_none() && self.is_picx(h) => h,
            _ => return wrong(format!("not supported: SET of other than one PIC X(n) host variable without an indicator, which its page has (dvh1742952516867 of Visual COBOL 12.0): {text}")),
        };
        let value = match self.session.odbc.as_deref().filter(|o| !o.names().is_empty()) {
            None => "NONE".to_string(),
            Some(o) => match o.current() {
                // After CONNECT RESET of the current one while others are open.
                None => return self.no_current(&text),
                Some(_) if database => match self.description.database.as_ref().map(|d| d.server) {
                    Some(crate::Server::Db2) => "DB2".to_string(),
                    Some(crate::Server::SqlServer) => "SQLSERVER".to_string(),
                    Some(crate::Server::PostgreSql) => "POSTGRESQL".to_string(),
                    _ => "OTHER".to_string(),
                },
                Some(name) => self.session.odbc_names.get(&name).cloned().unwrap_or(name),
            },
        };
        let cell = Cell::Value(Value::Text(value));
        let (cell, cut) = self.fitted_cell(s, h, &cell)?.unwrap_or((cell, false));
        let mut answer = Answer::of_database(Some(vec![vec![cell]]), Vec::new(), Ending::default());
        if cut {
            self.with_cut(s, &mut answer)?;
        }
        Ok(answer)
    }

    /// The diagnostic records which the driver gave, as GET DIAGNOSTICS gives them. ERRORMAP "also applies to GET DIAGNOSTICS
    /// statements, using the data in RETURNED_SQLCODE, RETURNED_SQLSTATE, and MESSAGE_TEXT" (SQL Error Mapping,
    /// rzl1742952189757 of Visual COBOL 12.0): each record is mapped as the SQLCA is.
    fn diagnostic_records(&self, s: &Sql<M::Place>, given: &[Diagnostic]) -> Done<Result<Vec<Record>, &'static str>> {
        if let Some(why) = unmappable(given, s.error_map.is_some()) {
            return Ok(Err(why));
        }
        let mut records = Vec::new();
        for d in given {
            let (state, message) = (d.state.clone(), Some(d.message.clone()));
            let (row, column) = (d.row, d.column);
            records.push(match odbc::sqlcode_of(&d.state) {
                None => Record { code: None, state, message, row, column },
                Some(code) => {
                    let mut ending = Ending { code, state: Some(state), message, ..Ending::default() };
                    self.map_errors(s, &mut ending)?;
                    Record { code: Some(ending.code), state: ending.state.unwrap_or_default(), message: ending.message, row, column }
                }
            });
        }
        Ok(Ok(records))
    }

    /// Keeps what GET DIAGNOSTICS after this statement gives (ykl1742952515265 of Visual COBOL 12.0); `result` as it is
    /// before the error map changes it, `what` the words of the statement which ran.
    pub(super) fn odbc_diagnosed(&mut self, s: &Sql<M::Place>, what: &[String], result: &Result2) -> Done<()> {
        let ending = &result.ending;
        let first = what.first().map_or("", String::as_str);
        // "The number of rows affected by the previous statement. For INSERT, UPDATE, or DELETE, this is the number of rows
        // inserted, updated, or deleted, respectively. For FETCH, it is the number of rows returned to the application."
        let rows = match &s.action {
            _ if ending.code < 0 => Err("ROW_COUNT after a statement which ended with an error"),
            SqlAction::Fetch { .. } => Ok(result.rows.len() as i64),
            SqlAction::Execute | SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. } if ["INSERT", "UPDATE", "DELETE"].contains(&first) => {
                ending.rows.map(i64::from).ok_or("ROW_COUNT after a dynamic statement which changes rows and whose result set was discarded")
            }
            _ => Err("ROW_COUNT after a statement other than INSERT, UPDATE, DELETE and FETCH"),
        };
        let given = &self.session.odbc_records;
        let records = if given.iter().any(|d| ending.state.as_deref() == Some(d.state.as_str())) {
            // Those of the driver, one of which the SQLCA has.
            self.diagnostic_records(s, given)?
        } else if given.is_empty() && ending.code == 0 && ending.state.as_deref().is_none_or(|s| s == "00000") && ending.warnings.is_empty() && !self.truncated {
            // "In most cases when a statement executes successfully, only one record is generated"; the others which the page
            // names are those of truncation, of NULL without an indicator, and of the messages of a stored procedure.
            Ok(vec![Record { code: Some(0), state: "00000".into(), message: None, row: None, column: None }])
        } else {
            Err("the records of a statement whose SQLCODE is not 0 and not that of a record of the driver")
        };
        self.session.odbc_diagnosed = Some(Diagnosed { rows, records });
        Ok(())
    }

    /// GET DIAGNOSTICS (ykl1742952515265 of Visual COBOL 12.0), of the last statement of OpenESQL but GET DIAGNOSTICS, as "No
    /// diagnostic information is available for execution of GET DIAGNOSTICS statements". It "has no effect on the SQLCA or
    /// SQLSTATE, SQLCODE", so nothing but its host variables gets a value. Where the page does not say what it gives, the
    /// point USQ092, refused before a host variable gets anything; MESSAGE_TEXT of a statement which ended well, which the
    /// example of the page reads, is the point USQ094, which can be accepted as spaces. ROW_NUMBER, DB2_ROW_NUMBER and
    /// COLUMN_NUMBER are what the driver gives (SQL_DIAG_ROW_NUMBER, SQL_DIAG_COLUMN_NUMBER); where it gives none, the point
    /// USQ101, which can be accepted as the numbers which ODBC has for that.
    pub(super) fn odbc_diagnostics(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let text = short(&s.text);
        let page = "ykl1742952515265 of Visual COBOL 12.0";
        let refuse = |why: &str| wrong(format!("not supported with a database through ODBC yet: {why}: {text}"));
        if s.at.is_some() {
            return refuse("AT");
        }
        // The lowering refuses host tables in it (`sql_rows` of cobaltite-ir).
        for h in s.uses.iter().chain(&s.into) {
            self.not_unsigned_packed(h, &text)?;
        }
        let w = words(&s.text);
        let after = w.iter().position(|x| x == "DIAGNOSTICS").map_or(w.len(), |i| i + 1);
        let items: Vec<&str> = w.iter().enumerate().filter(|(_, x)| x.as_str() == "=").filter_map(|(i, _)| w.get(i + 1)).map(String::as_str).collect();
        if items.is_empty() || items.len() != s.into.len() {
            return wrong(format!("not supported: GET DIAGNOSTICS without a host variable for each of its items, which its page has ({page}): {text}"));
        }
        let values = texts_of(&self.host_values(&s.uses, None)?);
        let open = |x: &Self, what: &str| -> String {
            refused_at(x.decide("USQ092"), format!("not supported: GET DIAGNOSTICS for {what}, as its page does not say what it gives then ({page}): {text}"))
        };
        let Some(diagnosed) = self.session.odbc_diagnosed.clone() else {
            return wrong(open(&*self, "a statement of OpenESQL before it, when there is none"));
        };
        // CONDITION: "A literal or host variable that specifies the diagnostic record".
        let record = if w.get(after).is_some_and(|x| x == "CONDITION") {
            let n = match w.get(after + 1).map(String::as_str) {
                Some(":") => values.first().and_then(|(_, v)| v.as_deref()).and_then(|v| v.trim().parse::<i64>().ok()),
                Some(n) => n.parse::<i64>().ok(),
                None => None,
            };
            let Some(n) = n else {
                return wrong(format!("not supported: GET DIAGNOSTICS CONDITION with what is not the number of a diagnostic record ({page}): {text}"));
            };
            let records = match &diagnosed.records {
                Ok(records) => records,
                Err(why) => return wrong(open(&*self, why)),
            };
            match usize::try_from(n).ok().and_then(|n| n.checked_sub(1)).and_then(|i| records.get(i)) {
                Some(r) => Some(r),
                None => return wrong(open(&*self, &format!("CONDITION {n} with {} diagnostic records", records.len()))),
            }
        } else {
            None
        };
        let (mut row, mut noticed) = (Vec::new(), Vec::new());
        for (item, h) in items.into_iter().zip(&s.into) {
            let number = |n: i64| Cell::Value(Value::Number(Decimal::new(n as i128, 0)));
            let cell = match (item, record) {
                ("ROW_COUNT", None) => match diagnosed.rows {
                    Ok(n) => number(n),
                    Err(why) => return wrong(open(&*self, why)),
                },
                ("NUMBER", None) => match &diagnosed.records {
                    Ok(records) => number(records.len() as i64),
                    Err(why) => return wrong(open(&*self, why)),
                },
                ("DB2_RETURNED_SQLCODE" | "RETURNED_SQLCODE", Some(r)) => match code_of(r) {
                    Ok(code) => number(code),
                    Err(why) => return wrong(open(&*self, &why)),
                },
                ("RETURNED_SQLSTATE", Some(r)) => Cell::Value(Value::Text(r.state.clone())),
                ("MESSAGE_TEXT", Some(r)) => match &r.message {
                    // ~ of the error map is spaces.
                    Some(m) if m.is_empty() => Cell::Value(Value::Text(" ".into())),
                    Some(m) => Cell::Value(Value::Text(m.clone())),
                    None => match self.decide("USQ094") {
                        Ok(Decision::Accept { notice, .. }) => {
                            noticed.push(notice);
                            Cell::Value(Value::Text(" ".into()))
                        }
                        decision => {
                            let place = format!("not supported: GET DIAGNOSTICS for MESSAGE_TEXT of a statement which ended well, as its page does not say which message its record has ({page}): {text}");
                            return wrong(refused_at(decision, place));
                        }
                    },
                },
                // "The row number associated with the diagnostic record", "The column or parameter number associated with the
                // diagnostic record".
                ("DB2_ROW_NUMBER" | "DB2_ROW_NUMER" | "ROW_NUMBER" | "COLUMN_NUMBER", Some(r)) => {
                    let given = if item == "COLUMN_NUMBER" { r.column } else { r.row };
                    match given.filter(|n| *n >= 1) {
                        Some(n) => number(n),
                        None => match self.decide("USQ101") {
                            Ok(Decision::Accept { notice, .. }) => {
                                noticed.push(notice);
                                number(given.filter(|n| *n == NUMBER_UNKNOWN).unwrap_or(NO_NUMBER))
                            }
                            decision => {
                                let place = format!("not supported: GET DIAGNOSTICS for {item} of a record for which there is no such number, as its page does not say what it gives then ({page}): {text}");
                                return wrong(refused_at(decision, place));
                            }
                        },
                    }
                }
                _ => return wrong(format!("not supported: {item} of GET DIAGNOSTICS, which its page does not have there ({page}): {text}")),
            };
            // "This must be retrieved into a numeric host variable" for the numbers, "into a PIC X(n) host variable, where n can
            // be any size" for the texts, which are cut to it.
            let fits = match &cell {
                Cell::Value(Value::Text(_)) => self.is_picx(h),
                _ => self.is_number(h),
            };
            if !fits || h.indicator.is_some() {
                let kind = if matches!(cell, Cell::Value(Value::Text(_))) { "PIC X(n)" } else { "numeric" };
                return wrong(format!("not supported: {item} of GET DIAGNOSTICS into {}, which is not a {kind} host variable without an indicator, as its page has it ({page}): {text}", h.name.trim_start_matches(':')));
            }
            row.push(self.fitted_cell(s, h, &cell)?.map_or(cell, |(cut, _)| cut));
        }
        self.put_row(s, None, &row, false)?;
        for notice in &noticed {
            cobaltite_rules::unspecified::note(notice);
        }
        self.seen = Some(Seen { dynamic: None, executes: None, values, code: None, partial: false, ending: None });
        // WHENEVER goes by how the last statement ended, and SQLCODE is still that of the statement before this one: only
        // the condition which that one met is open (`Session::ended_if_known`).
        self.session.odbc_kept = self.session.outcome.is_some().then(|| {
            let place = format!("after GET DIAGNOSTICS, which leaves the SQLCODE of the statement before it, and no page says whether WHENEVER acts on that again ({page}; WHENEVER, HRDBRHESQL12 of 11.0): {text}");
            refused_at(self.decide("USQ092"), place)
        });
        Ok(())
    }

    /// A statement which goes as written, `t` with the parameters `p`, at the current connection.
    fn written(&mut self, s: &Sql<M::Place>, w: &[String], t: &str, p: &[Param]) -> Done<Answer> {
        let changes = ["INSERT", "UPDATE", "DELETE"].contains(&w.first().map_or("", String::as_str));
        self.commit_allowed(s, w)?;
        let db = self.session.odbc.as_mut().expect("it is opened");
        let called = db.execute(t, p);
        self.after_written(w, called.as_ref().map(|c| (c.no_data, c.rows)));
        let mut answer = self.called(s, called.clone(), None)?;
        if let Ok(c) = called {
            if changes {
                answer.ending.rows = Some(c.rows.map_or(0, |n| i32::try_from(n).unwrap_or(i32::MAX)));
            }
        }
        Ok(answer)
    }

    /// For a positioned UPDATE or DELETE, of `WHERE CURRENT OF` a cursor, the connection where its
    /// cursor is open, at which it runs: "if omitted [AT], the connection automatically switches to the
    /// connection associated with the DECLARE CURSOR statement if different than the current
    /// connection, but only for the duration of the statement" (UPDATE (Positioned) bmh1742952517431,
    /// DELETE (Positioned) fut1742952514698 of Visual COBOL 12.0). The text goes to the driver as it is
    /// written, as OpenESQL "sets ODBC cursor names to be the same as COBOL cursor names to facilitate
    /// positioned update and delete" (the same pages); whether the driver takes it is the driver's
    /// matter ("Not all drivers provide support for positioned update"), and its error is the error of
    /// the statement. `None` for another statement. Refused before the driver runs it: a cursor which
    /// is not open, as the pages give no SQLCODE for it; and one whose name is written in lower case
    /// with NOCURSORCASE, as no page says whether the cursor name of ODBC is then the name as written
    /// or in upper case.
    fn positioned(&self, s: &Sql<M::Place>, w: &[String]) -> Done<Option<String>> {
        // CURRENT OF and a cursor name, outside literals; the grammar takes no CURRENT OF without one.
        let Some(written) = cursor_after_current_of(&s.text) else { return Ok(None) };
        let text = short(&s.text);
        let o = s.open_esql.unwrap_or_default();
        let name = if o.cursor_case { written.clone() } else { written.to_uppercase() };
        let key = (self.program.source, name.clone());
        if self.session.open.get(&key).is_none_or(|open| open.ended_by.is_some()) {
            return wrong(format!("not supported: {} WHERE CURRENT OF the cursor {name}, which is not open, as the pages of OpenESQL do not give its SQLCODE (UPDATE (Positioned) bmh1742952517431, DELETE (Positioned) fut1742952514698): {text}", w[0]));
        }
        let db = self.session.odbc.as_deref().expect("it is opened");
        let Some((at, odbc_name)) = db.cursor_of(&format!("{} {name}", self.program.source)) else {
            return wrong(format!("the cursor {name} is open, but not at the database through ODBC, which is a defect of Cobaltite: {text}"));
        };
        if odbc_name.is_none() {
            return wrong(format!(
                "not supported: {} WHERE CURRENT OF the cursor {name}, whose DECLARE CURSOR writes its name in lower case, with NOCURSORCASE, as OpenESQL makes the cursor name of ODBC that of the COBOL cursor (bmh1742952517431, fut1742952514698), and no page says whether that is the name as written or in upper case when case does not tell names apart (CURSORCASE, HRDBRHSQLO0F): {text}",
                w[0]
            ));
        }
        Ok(Some(at))
    }

    /// How a cursor is opened through ODBC (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0):
    /// - its type: the scroll option of DECLARE CURSOR, else, for one which BEHAVIOR makes scroll,
    ///   UPD_CURSOR for an updatable cursor and RO_CURSOR for a read only one, by default KEYSET, or
    ///   DYNAMIC with SQL Server, and FORWARD (HRDBRHSQLO08, BKDBDBESQL08F004, BKDBDBESQL08F006),
    ///   "standard ODBC types";
    /// - its concurrency: that of DECLARE CURSOR, else UPD_CONCURRENCY for an updatable cursor, by
    ///   default LOCK (BKDBDBESQL08F005, HRDBRHSQLO08); a read only one keeps the default of ODBC,
    ///   SQL_CONCUR_READ_ONLY;
    /// - SENSITIVE or INSENSITIVE, as SQL_ATTR_CURSOR_SENSITIVITY;
    /// - its cursor name of ODBC, that of the COBOL cursor (UPDATE (Positioned), bmh1742952517431).
    ///
    /// Refused before the driver is asked: what BEHAVIOR=UNOPTIMIZED makes scroll, as the type then
    /// depends on whether the driver has DYNAMIC (SET SCROLLOPTION, HRDBRHESQL0Y); a concurrency
    /// other than READ ONLY in a DECLARE CURSOR without a scroll option, as no page says whether
    /// UPD_CURSOR then chooses its type; FASTFORWARD, FF and IC_FH, which are of SQL Server; and,
    /// by default, SCROLL and OPTIMISTIC, which pick an option that the driver supports, where it supports
    /// more than one (the point USQ079).
    fn opening(&self, s: &Sql<M::Place>, c: &Cursor<M::Place>, query: &str) -> Done<Opening> {
        let text = short(&s.text);
        let refuse = |why: &str| wrong(format!("not supported with a database through ODBC yet: {why}: {text}"));
        let o = s.open_esql.unwrap_or_default();
        let server = self.description.database.as_ref().map(|d| d.server);
        let declared = c.scroll_option.as_deref().map(|t| match t {
            "SCROLL" => CursorType::Scroll,
            "KEYSET" => CursorType::Keyset,
            "DYNAMIC" => CursorType::Dynamic,
            "STATIC" => CursorType::Static,
            _ => CursorType::Forward,
        });
        let concurrency = c.concurrency.as_deref();
        if declared.is_none() && concurrency.is_some_and(|c| c != "READONLY") {
            return refuse(&format!("a cursor declared {} without SCROLL, KEYSET, DYNAMIC, STATIC or FORWARD, as no page says whether UPD_CURSOR of BEHAVIOR then chooses its type (HRDBRHSQLO08)", concurrency.unwrap_or_default()));
        }
        let unoptimized = "a cursor which BEHAVIOR=UNOPTIMIZED makes updatable and scroll, which SET SCROLLOPTION makes DYNAMIC, or FORWARD where the driver has no DYNAMIC (HRDBRHESQL0Y, GUID-643BE97C), with the concurrency LOCKCC of SET CONCURRENCY, or READONLY where the driver has no LOCKCC (HRDBRHESQL0V)";
        // Whether it is updatable: as the lowering found it from its DECLARE CURSOR; else, for a cursor
        // of a prepared statement (or of other than a plain query), from the text of the query, which
        // is known now: FOR UPDATE, FOR READ ONLY, or neither, which DEF_CURSOR and BEHAVIOR decide
        // (HRDBRHSQLO08, BKDBDBESQL08F001), as for one written in the program.
        let updates = match c.updates {
            Some(updates) if matches!(c.query, Query::Prepared(_)) && updatability_of(query).is_some_and(|by_text| by_text != updates) => {
                return refuse("a cursor of a prepared statement whose DECLARE CURSOR and whose text have FOR UPDATE and FOR READ ONLY, as no page says which one wins (vrs1742952484075)");
            }
            Some(updates) => updates,
            None => {
                let by_text = updatability_of(query);
                match concurrency {
                    Some("READONLY") if by_text == Some(true) => return refuse("a cursor declared READ ONLY of a query FOR UPDATE, as no page says which one wins (vrs1742952484075)"),
                    Some("READONLY") => false,
                    // Only with a scroll option (refused above without one): the concurrency below.
                    Some(_) => false,
                    // UNOPTIMIZED: all but what is read only is updatable and scrolls (GUID-643BE97C).
                    None if o.unoptimized && by_text != Some(false) => return refuse(unoptimized),
                    None if o.unoptimized => false,
                    None => o.cursor_updates(by_text),
                }
            }
        };
        let kind = match declared {
            Some(t) => t,
            None if c.scrolls && o.unoptimized => return refuse(unoptimized),
            None if updates => o.upd_cursor_type.unwrap_or(if server == Some(crate::Server::SqlServer) { CursorType::Dynamic } else { CursorType::Keyset }),
            None => match (o.ro_cursor_type, server) {
                (Some(t), _) => t,
                // "FORWARD or IC_FH" for SQL Server (HRDBRHSQLO08), and IC_FH "is converted to FORWARD"
                // on a connection which supports MARS (BKDBDBESQL08F004), which the description does
                // not tell.
                (None, Some(crate::Server::SqlServer)) => {
                    return refuse("a read only cursor with kind = \"sqlserver\" without RO_CURSOR, whose default is \"FORWARD or IC_FH\" (HRDBRHSQLO08), IC_FH being converted to FORWARD on a connection which supports MARS (BKDBDBESQL08F004), which the description of the input does not tell")
                }
                (None, _) => CursorType::Forward,
            },
        };
        // A type which scrolls only where the lowering lets FETCH scroll the cursor, and the other way
        // round: both come from the same directives. Where the lowering did not know the updatability
        // (a cursor of a prepared statement) it lets only FETCH NEXT, which SQLFetch does on any type.
        if c.updates.is_some() && kind.scrolls() != c.scrolls {
            return wrong(format!("the cursor {} is {}, but the lowering has it scroll {}, which is a defect of Cobaltite: {text}", c.name, format!("{kind:?}").to_uppercase(), c.scrolls));
        }
        let scrolling = match kind {
            CursorType::Forward => None,
            CursorType::Keyset => Some(Scrolling::Keyset),
            CursorType::Dynamic => Some(Scrolling::Dynamic),
            CursorType::Static => Some(Scrolling::Static),
            CursorType::Scroll => Some(self.scroll_choice(s)?),
            CursorType::FastForward | CursorType::Firehose => return refuse("RO_CURSOR=FF or IC_FH, cursors of SQL Server (BKDBDBESQL08F004)"),
        };
        let updatable = |c: Option<Concurrency>| match c.unwrap_or(Concurrency::Lock) {
            Concurrency::Lock => Ok(Some(Concurrent::Lock)),
            Concurrency::OptCc => Ok(Some(Concurrent::OptCc)),
            Concurrency::OptCcVal => Ok(Some(Concurrent::OptCcVal)),
            Concurrency::Optimistic => self.optimistic_choice(s, scrolling).map(Some),
        };
        let concurrency = match concurrency {
            None if updates => updatable(o.upd_concurrency)?,
            None | Some("READONLY") => None,
            Some("LOCK") => updatable(Some(Concurrency::Lock))?,
            Some("OPTCC") => updatable(Some(Concurrency::OptCc))?,
            Some("OPTCCVAL") => updatable(Some(Concurrency::OptCcVal))?,
            Some("OPTIMISTIC") => updatable(Some(Concurrency::Optimistic))?,
            Some(_) => return refuse("FASTFORWARD, a cursor of SQL Server (vrs1742952484075)"),
        };
        // The cursor name of ODBC: with NOCURSORCASE, one written in lower case gets none, and WHERE
        // CURRENT OF it is refused ([`Self::positioned`]).
        let name = (o.cursor_case || c.written == c.written.to_uppercase()).then(|| c.written.clone());
        Ok(Opening { scrolling, concurrency, sensitive: c.sensitive, name })
    }

    /// The scroll option of SCROLL, "a scroll option, other than FORWARD, that is supported by the
    /// driver" (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0): the one which the driver
    /// supports (SQL_SCROLL_OPTIONS); where it supports more than one, which OpenESQL picks no page
    /// says, the point USQ079 ([`picked`]).
    fn scroll_choice(&self, s: &Sql<M::Place>) -> Done<Scrolling> {
        let text = short(&s.text);
        let db = self.session.odbc.as_deref().expect("it is opened");
        let options = db.scroll_options().or_else(|e| wrong(format!("not supported: SCROLL, as SQLGetInfo of SQL_SCROLL_OPTIONS failed ({}): {text}", odbc::why(&e))))?;
        picked(scroll_option_of(&options), &text, || self.decide("USQ079")).or_else(wrong)
    }

    /// The concurrency of OPTIMISTIC, "an optimistic concurrency mode (OPTCC or OPTCCVAL) that is
    /// supported by the driver" (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0), for a cursor
    /// which scrolls as `scrolling` says: as for SCROLL ([`Self::scroll_choice`]).
    fn optimistic_choice(&self, s: &Sql<M::Place>, scrolling: Option<Scrolling>) -> Done<Concurrent> {
        let text = short(&s.text);
        let db = self.session.odbc.as_deref().expect("it is opened");
        let options = db.optimistic(scrolling).or_else(|e| wrong(format!("not supported: OPTIMISTIC, as SQLGetInfo of the attributes of the cursor type failed ({}): {text}", odbc::why(&e))))?;
        picked(optimistic_of(&options), &text, || self.decide("USQ079")).or_else(wrong)
    }

    /// CONNECT, in each of its forms (CONNECT, bcj1764777205979 of Visual COBOL 12.0).
    fn odbc_connect(&mut self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Answer> {
        let text = short(&s.text);
        let d = self.description.database.as_ref().expect("a statement for the database has [database]");
        let host = |name: &str| -> Result<String, String> {
            match values.iter().find(|(n, _)| n.trim_start_matches(':').eq_ignore_ascii_case(name)) {
                Some((_, Some(v))) => Ok(v.clone()),
                Some((_, None)) => Err(format!("the host variable {name} of CONNECT is NULL")),
                None => Err(format!("the host variable {name} of CONNECT is not one of the statement")),
            }
        };
        let form = match odbc::connect_form(&s.text, &host, d.connect.as_deref(), d.server) {
            Ok(f) => f,
            Err(why) => return wrong(format!("not supported: {why}: {text}")),
        };
        if self.session.odbc.is_none() {
            self.session.odbc = Some(odbc::open(d).or_else(wrong)?);
            let waits = self.session.odbc_waits;
            self.odbc().wait(waits);
        }
        match form {
            Connect::To { connection, name, returning } => {
                // -19707, "Duplicate connection name" (hqm1742952528237).
                if self.odbc().has(&name) {
                    return self.own_code(s, -19707, "Duplicate connection name");
                }
                // The names of SET OPTION APPLICATION and HOST; where the connection string has one already, no page says which
                // is passed: the point USQ102.
                let connection = match odbc::with_client(&connection, d.server, &self.session.odbc_client) {
                    Ok(c) => c,
                    Err(odbc::NoClient::Twice(keyword)) => {
                        let place = format!(
                            "not supported: CONNECT with {keyword} in the connection string after SET OPTION APPLICATION or HOST, which gives it another, as no page says which of them is passed to the data source (SET OPTION, zao1742952516965 of Visual COBOL 12.0; CONNECT, bcj1764777205979): {text}"
                        );
                        return wrong(refused_at(self.decide("USQ102"), place));
                    }
                    Err(odbc::NoClient::NotTaken(why)) => return wrong(format!("{why}: {text}")),
                };
                let connected = self.odbc().connect(&name, &connection, s.open_esql.unwrap_or_default().commits_each());
                match connected {
                    Ok((out, called)) => {
                        let written = odbc::name_as_written(&s.text, &host).filter(|n| n.to_uppercase() == name).unwrap_or_else(|| name.clone());
                        self.session.odbc_names.insert(name, written);
                        // RETURNING output_connection: "the connection string used to connect"
                        // (bcj1764777205979), which the driver gives back.
                        let rows = (returning && !s.into.is_empty()).then(|| vec![vec![Cell::Value(Value::Text(out))]]);
                        self.called(s, Ok(called), rows)
                    }
                    // "SQL(INIT) was used, and automatic CONNECT failed. Programs which use SQL(INIT) need to check SQLCODE
                    // immediately on startup" (hqm1742952528237 of the messages of Visual COBOL 12.0).
                    Err(OdbcError::Driver(_)) if s.init => self.own_code(s, -1, "Autoconnect failure"),
                    Err(OdbcError::Driver(d)) => {
                        let why = d.first().map_or("without a diagnostic record".to_string(), |d| {
                            format!("with SQLSTATE {}, {}", d.state, cobaltite_rules::password::in_message(&d.message, &connection))
                        });
                        wrong(format!(
                            "not supported: a CONNECT which the driver refused ({why}), as the pages give -10000 for an error of the driver \
                             (fne1742952527671) and -19703 \"Could not make connection\" (hqm1742952528237), and not which one a CONNECT gets: {text}"
                        ))
                    }
                    Err(OdbcError::Refused(why)) => wrong(format!("not supported: {why}: {text}")),
                    Err(OdbcError::Environment(why)) => wrong(format!("{why}: {text}")),
                }
            }
            Connect::Reset(reset) => self.ended_connections(s, reset, "CONNECT RESET"),
        }
    }

    /// DISCONNECT [name | ALL | CURRENT | DEFAULT] (iij1742952484981 of Enterprise Developer 12.0). Without any connection it is
    /// -19702, "Attempt to close non-existent connection" (hqm1742952528237), whatever it names.
    fn odbc_disconnect(&mut self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Answer> {
        if self.session.odbc.as_deref().is_none_or(|o| o.names().is_empty()) {
            return self.own_code(s, -19702, "Attempt to close non-existent connection");
        }
        let host = |name: &str| -> Result<String, String> {
            match values.iter().find(|(n, _)| n.trim_start_matches(':').eq_ignore_ascii_case(name)) {
                Some((_, Some(v))) => Ok(v.clone()),
                Some((_, None)) => Err(format!("the host variable {name} of DISCONNECT is NULL")),
                None => Err(format!("the host variable {name} of DISCONNECT is not one of the statement")),
            }
        };
        match odbc::disconnect_form(&s.text, &host) {
            Ok(which) => self.ended_connections(s, which, "DISCONNECT"),
            Err(why) => wrong(format!("not supported: {why}: {}", short(&s.text))),
        }
    }

    /// Ends the connections `which` for the statement `by`, CONNECT RESET (bcj1764777205979 of Visual COBOL 12.0) or DISCONNECT
    /// (iij1742952484981), with all their cursors and prepared statements. Design: design/openesql-odbc-disconnect.md.
    fn ended_connections(&mut self, s: &Sql<M::Place>, which: Reset, by: &'static str) -> Done<Answer> {
        let text = short(&s.text);
        if which == Reset::Current && self.odbc().current().is_none() && !self.odbc().names().is_empty() {
            return self.no_current(&text);
        }
        let mut names: Vec<String> = match which {
            Reset::Current => self.odbc().current().into_iter().collect(),
            Reset::Default => Some("DEFAULT".to_string()).filter(|n| self.odbc().has(n)).into_iter().collect(),
            Reset::Named(name) => Some(name).filter(|n| self.odbc().has(n)).into_iter().collect(),
            Reset::All => self.odbc().names(),
        };
        names.sort();
        // -19702, "Attempt to close non-existent connection" (hqm1742952528237).
        if names.is_empty() {
            return self.own_code(s, -19702, "Attempt to close non-existent connection");
        }
        // Connections with changes which no COMMIT or ROLLBACK ended: the point USQ058, decided once and refused before any
        // connection ends; accepted, the changes are rolled back (`Odbc::disconnect`).
        let db = self.session.odbc.as_deref().expect("it is opened");
        let pending: Vec<(String, Changes)> = names.iter().filter_map(|n| db.changes(n).map(|c| (n.clone(), c))).collect();
        if !pending.is_empty() {
            let place = format!("not supported: {by} with {}, as no page of OpenESQL says whether {by} commits or rolls them back: {text}", odbc::uncommitted(&pending));
            match self.decide("USQ058") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => return wrong(refused_at(decision, place)),
            }
        }
        // "All cursors opened for that connection are automatically closed" (iij1742952484981), also those WITH HOLD and those which
        // a COMMIT, a ROLLBACK or the commit of autocommit mode only may have closed. The session knows their connection, not the
        // driver, which has closed the cursor already where a second OPEN of it failed. A connection which the driver fails to end
        // has lost its cursors too (`Odbc::disconnect`); those after it are as they were.
        let mut last = Ok(Called::default());
        for n in &names {
            last = self.odbc().disconnect(n);
            let ended = Some(super::connections::at_name(n));
            for o in self.session.open.values_mut().filter(|o| o.connection == ended) {
                (o.ended_by, o.closed) = (Some(by), true);
            }
            if last.is_err() {
                break;
            }
        }
        // So are their prepared statements: a use of one is the point USQ131.
        let at_driver = |(source, name): &(usize, String)| format!("{source} {name}");
        let db = self.session.odbc.as_deref().expect("it is opened");
        let unprepared: Vec<(usize, String)> = self.session.prepared.keys().filter(|key| db.prepared(&at_driver(key)).is_none()).cloned().collect();
        for key in unprepared {
            self.session.prepared.remove(&key);
            self.unprepared(key, by);
        }
        self.called(s, last, None)
    }

    /// SET CONNECTION: the connection which it names becomes the current one (SET CONNECTION,
    /// yfj1742952516683 of Visual COBOL 12.0, HRDBRHESQL0W of 11.0), and the statements after it go
    /// there. A name of no connection is the point USQ072: -19701 and -19702 are for a program which "refers
    /// to a connection which does not exist", each with the text "Connection name not found" among
    /// its two, and no page says which one comes (SQLCODE Values, hqm1742952528237).
    fn odbc_set_connection(&mut self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Answer> {
        let text = short(&s.text);
        let host = |name: &str| -> Result<String, String> {
            match values.iter().find(|(n, _)| n.trim_start_matches(':').eq_ignore_ascii_case(name)) {
                Some((_, Some(v))) => Ok(v.clone()),
                Some((_, None)) => Err(format!("the host variable {name} of SET CONNECTION is NULL")),
                None => Err(format!("the host variable {name} of SET CONNECTION is not one of the statement")),
            }
        };
        let name = match odbc::set_connection(&s.text, &host) {
            Ok(name) => name,
            Err(why) => return wrong(format!("not supported: {why}: {text}")),
        };
        // The point USQ072; accepted, -19701 "Connection name not found", as the texts of -19702
        // are otherwise about closing one. The connections stay as they are.
        if !self.session.odbc.as_deref().is_some_and(|db| db.has(&name)) {
            let place = no_connection_of_the_name("SET CONNECTION to", &name, &text);
            match self.decide("USQ072") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => return wrong(refused_at(decision, place)),
            }
            return self.own_code(s, -19701, "Connection name not found");
        }
        self.odbc().set_current(&name);
        Ok(Answer::of_database(None, Vec::new(), Ending::default()))
    }

    /// Whether the statement of the words `w`, which goes as written, is one which the server
    /// commits by itself: a definition with MySQL, which "implicitly end[s] any transaction active
    /// in the current session, as if you had done a COMMIT before executing the statement", and
    /// most of them commit after too; CREATE TABLE and DROP TABLE with TEMPORARY do not ("Statements
    /// That Cause an Implicit Commit", 15.3.3 of the MySQL 8.4 Reference Manual). Every definition
    /// of [`AS_WRITTEN`] is in its list (with GRANT, REVOKE and TRUNCATE TABLE).
    fn commits_implicitly(&self, w: &[String]) -> bool {
        let server = self.description.database.as_ref().map(|d| d.server);
        let first = w.first().map_or("", String::as_str);
        server == Some(crate::Server::MySql)
            && AS_WRITTEN.contains(&first)
            && !["INSERT", "UPDATE", "DELETE"].contains(&first)
            && !(["CREATE", "DROP"].contains(&first) && w.get(1).is_some_and(|x| x == "TEMPORARY"))
    }

    /// A statement which the server commits by itself ([`Self::commits_implicitly`]) while the
    /// current connection has statements which no COMMIT or ROLLBACK ended is refused before the
    /// driver executes it: MySQL commits them "before executing the statement", but a definition
    /// which fails may or may not have got so far, and which one is not followed yet.
    fn commit_allowed(&self, s: &Sql<M::Place>, w: &[String]) -> Done<()> {
        if !self.commits_implicitly(w) {
            return Ok(());
        }
        let Some(db) = self.session.odbc.as_deref() else { return Ok(()) };
        let Some((name, c)) = db.current().and_then(|n| db.changes(&n).map(|c| (n, c))) else { return Ok(()) };
        wrong(format!(
            "not supported with a database through ODBC yet: a definition with kind = \"mysql\" after {}, as MySQL commits them before a definition (\"Statements That Cause an Implicit Commit\", 15.3.3 of the MySQL 8.4 Reference Manual), and whether it did when the definition fails is not followed: {}",
            odbc::uncommitted(&[(name, c)]),
            short(&s.text)
        ))
    }

    /// What a statement which goes as written (`w`), executed with what the call gave (whether it
    /// was SQL_NO_DATA, and the rows), changed at the current connection, for the end of the run
    /// and of a connection (USQ055, USQ058). A definition, and an INSERT, UPDATE or DELETE which
    /// changed rows, changed something; one of no row only may have, by a trigger
    /// (`Odbc::changes`). A definition with MySQL commits after it ([`Self::commits_implicitly`];
    /// before it nothing was open, [`Self::commit_allowed`]), so nothing is then open.
    fn after_written(&mut self, w: &[String], called: Result<(bool, Option<i64>), &OdbcError>) {
        let first = w.first().map_or("", String::as_str);
        let changes = ["INSERT", "UPDATE", "DELETE"].contains(&first);
        let mysql = self.description.database.as_ref().is_some_and(|d| d.server == crate::Server::MySql);
        match called {
            Ok(_) if self.commits_implicitly(w) => self.odbc().committed(),
            // A stored procedure may have changed rows, and does not say so, as a query which calls a function: the driver
            // has noted that already.
            Ok(_) if first == "CALL" => {}
            // CREATE and DROP of a TEMPORARY TABLE with MySQL neither commit nor can be rolled
            // back (15.3.3 of the MySQL 8.4 Reference Manual): no change which a ROLLBACK undoes.
            Ok(_) if mysql && !changes => {}
            Ok((no_data, rows)) if !changes || !no_data && rows.is_some_and(|n| n > 0) => self.odbc().changed(),
            _ => {}
        }
    }

    /// The columns which DESCRIBE, and PREPARE INTO, put into the SQLDA for the statement prepared
    /// as `key` ([`odbc::sqlvar_of`]). Refused before the SQLDA is touched: a column type which is
    /// not done yet; what the pages leave open of SQLTYPE and SQLLEN, the point USQ074; a date, a
    /// time or a timestamp when neither BEHAVIOR nor DESCRIBEDTCHAR or DESCRIBEDTREC is given, the
    /// point USQ075, as DESCRIBE (HRDBRHESQL0C) and DESCRIBEDTREC (GUID-D9FDAD96) say that the
    /// records are the default, while BEHAVIOR=OPTIMIZED, the default of BEHAVIOR (HRDBRHSQLO08),
    /// sets DESCRIBEDTCHAR (GUID-158F8CE2); accepted, they are the records.
    ///
    /// `bind`: DESCRIBE BIND VARIABLES FOR, which puts the input parameters instead, as
    /// SQLDescribeParam gives them (HRDBRHESQL0C). No page gives SQLNAME of a parameter, which is
    /// left open as well (USQ074); accepted, it is the position of the parameter, as SQLNAMEC of a
    /// derived column is (HRDBRHESQL18).
    fn sqlda_columns(&self, s: &Sql<M::Place>, key: &str, bind: bool) -> Done<Vec<crate::Column>> {
        let db = self.session.odbc.as_deref().expect("it is opened");
        let described = match bind {
            // A parameter has no name: the messages name it by its position.
            true => self.told(s, db.described_params(key), "SQLDescribeParam")?.into_iter().enumerate().map(|(i, c)| odbc::Described { name: format!("parameter {}", i + 1), ..c }).collect(),
            false => self.told(s, db.described(key), "SQLDescribeCol")?,
        };
        self.columns_of(s, described.into_iter().map(|d| (d, Precision::Declared)).collect(), bind)
    }

    /// What `call` of the driver gave for a DESCRIBE, or the message for its error.
    fn told<T>(&self, s: &Sql<M::Place>, described: odbc::Odbced<T>, call: &str) -> Done<T> {
        let text = short(&s.text);
        match described {
            Ok(d) => Ok(d),
            Err(OdbcError::Refused(why)) => wrong(format!("not supported: {why}: {text}")),
            Err(OdbcError::Environment(why)) => wrong(format!("{why}: {text}")),
            // SQLDescribeCol or SQLDescribeParam of a statement which SQLPrepare took: no driver here
            // fails it, so no test reaches this. "Few drivers fully implement the ODBC calls necessary
            // for DESCRIBE BIND VARIABLES" (HRDBRHESQL0C of Visual COBOL 11.0, English).
            Err(OdbcError::Driver(d)) => {
                let why = d.first().map_or("without a diagnostic record".to_string(), |d| format!("with SQLSTATE {}, {}", d.state, d.message));
                wrong(format!("not supported with a database through ODBC yet: DESCRIBE which {call} of the driver refused ({why}): {text}"))
            }
        }
    }

    /// The columns of an SQLDA of what the driver described ([`Self::sqlda_columns`]); `bind`: they are parameters. The precision of a
    /// NUMERIC which has none declared, or of which the driver does not tell, is left open too (USQ074), as SQLLEN has "the
    /// precision and the scale" of the result (BKDBDBDATAS022).
    fn columns_of(&self, s: &Sql<M::Place>, described: Vec<(odbc::Described, Precision)>, bind: bool) -> Done<Vec<crate::Column>> {
        let text = short(&s.text);
        let (described, precisions): (Vec<_>, Vec<_>) = described.into_iter().unzip();
        let o = s.open_esql.unwrap_or_default();
        let is_datetime = |c: &odbc::Described| matches!(c.sql_type, 91 | 9 | 92 | 10 | 93 | 11);
        let dt_char = match o.describe_dt_char {
            Some(dt_char) => dt_char,
            None if described.iter().any(is_datetime) => {
                let place = format!(
                    "not supported: DESCRIBE of a date, a time or a timestamp without BEHAVIOR, DESCRIBEDTCHAR or DESCRIBEDTREC, as DESCRIBE (HRDBRHESQL0C) and DESCRIBEDTREC (GUID-D9FDAD96) give the records as the default, while BEHAVIOR=OPTIMIZED, the default of BEHAVIOR (HRDBRHSQLO08), sets DESCRIBEDTCHAR (GUID-158F8CE2): {text}"
                );
                match self.decide("USQ075") {
                    Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                    decision => return wrong(refused_at(decision, place)),
                }
                false
            }
            None => false,
        };
        let mut sqlvars = Vec::new();
        for c in &described {
            sqlvars.push(odbc::sqlvar_of(c, dt_char, o.describe_varchar49).or_else(|why| wrong(format!("{why}: {text}")))?);
        }
        let numeric = |name: &str, which: &str, how: &str| {
            format!("the precision and the scale of the NUMERIC column {name}, {which}, as the driver gives its default or that of the rows read so far and SQLLEN has those of the result (BKDBDBDATAS022); a CAST in the query to a NUMERIC with {how} settles it")
        };
        let numerics: Vec<String> = described
            .iter()
            .zip(precisions)
            .filter_map(|(d, precision)| match precision {
                Precision::Declared => None,
                Precision::None => Some(numeric(&d.name, "which has none declared", "a precision and a scale which hold its values")),
                Precision::NotKnown => Some(numeric(&d.name, "of which the driver does not tell whether they are declared", "a precision below 28, without UnknownSizes in the connection string,")),
            })
            .collect();
        let mut open: Vec<&str> = sqlvars.iter().flat_map(|v| v.open.iter()).chain(&numerics).map(String::as_str).collect();
        if bind && !described.is_empty() {
            open.push("SQLNAME of an input parameter of DESCRIBE BIND VARIABLES FOR, which no page gives (HRDBRHESQL0C, HRDBRHESQL18)");
        }
        open.sort_unstable();
        open.dedup();
        if !open.is_empty() {
            let place = format!(
                "not supported: DESCRIBE through ODBC of what the pages leave open of SQLTYPE, SQLLEN and SQLNAME ({}), as the SQLDA (HRDBRHESQL18), DESCRIBE (HRDBRHESQL0C) and the DESCRIBE statement (BKDBDBDATAS022) give only some of them: {text}",
                open.join("; ")
            );
            match self.decide("USQ074") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => return wrong(refused_at(decision, place)),
            }
        }
        Ok(described
            .iter()
            .zip(sqlvars)
            .enumerate()
            .map(|(i, (c, v))| crate::Column {
                name: if bind { (i + 1).to_string() } else { odbc::sqlname_of(c, i + 1) },
                name_chars: None,
                kind: v.sqltype,
                length: v.sqllen,
                precision_scale: v.precision_scale,
                ccsid: None,
                oracle: None,
            })
            .collect())
    }

    /// A PIC X(n) host variable, of fixed length: an item of characters which is not PIC N, nor a record of a date or a time.
    fn is_picx(&self, h: &Host<M::Place>) -> bool {
        let is_record = h.form.is_some_and(|f| f.kind.is_record());
        h.handle.is_none() && h.external.is_none() && !is_record && !self.is_number(h) && matches!(&h.value, HostValue::Item(p) if !self.m.kind(p).is_national())
    }

    /// The parameter of a host variable whose value, without the spaces at the end of an item, is
    /// `value`. A PIC X(n) host variable goes as PICXBINDING says (ski1742952487030 of Visual COBOL
    /// 12.0, GUID-B62C5427 of 11.0): DEFAULT trims the spaces at the end, and of one of only spaces
    /// presents one space, as fixed-length data (for all DBMSs but SQL Server, refused in
    /// `from_odbc`); PAD and FIXED keep them, as fixed-length data; TRIM and VARIABLE are DEFAULT as
    /// variable-length data; TRIMALL presents an empty string for one of only spaces.
    ///
    /// COMP-1 goes as SQL_REAL and COMP-2 as SQL_DOUBLE, and SQL TYPE BINARY(n) as SQL_BINARY(n) with
    /// all of its bytes, as the table of SQL/COBOL Data Type Mappings has them (uie1742952528511 of
    /// Visual COBOL 12.0, HRDBRHESQL13 of 11.0; 固定長バイナリ文字列, GUID-54084BF1 of 11.0: "OpenESQL
    /// does no data conversion"), NULL by its indicator as the others.
    ///
    /// `into_binary`: the statement may insert data into binary columns from host variables which are no SQL TYPE: it is dynamic
    /// SQL, or the program has ALLOWNULLCHAR (tvg1742952540748 of Visual COBOL 12.0). `type_of` gives the SQL type of the
    /// parameter, or why that is not known ([`Self::type_of_param`]).
    fn param(&self, h: &Host<M::Place>, value: Option<String>, binding: PicxBinding, into_binary: bool, type_of: &dyn Fn() -> Result<i16, Untold>) -> Done<Param> {
        let number = self.is_number(h);
        let whole = match &h.value {
            HostValue::Item(p) if number && h.external.is_none() => match self.m.kind(p) {
                Kind::Number(n) if n.scale == 0 => Some(whole_of(n, self.m.size(p)?)),
                _ => None,
            },
            _ => None,
        };
        // SQL TYPE IS VARBINARY(n) and LONG-VARBINARY(n) send the bytes of the data which the length item
        // tells, as they are: "OpenESQL does no data conversion" (可変長バイナリ文字列, GUID-F8175EF7 of Visual
        // COBOL 11.0), and the length item holds "the valid length" of the data (可変長文字列, of the same
        // form of a length item and the data). NULL goes by the indicator, as for the others.
        if let (HostValue::Varying { length, .. }, true, None) = (&h.value, h.binary, &h.external) {
            // The length item of VARBINARY has 2 bytes, that of LONG-VARBINARY 4 (GUID-B5BE97B5, GUID-03F56450): they go as
            // SQL_VARBINARY and SQL_LONGVARBINARY (uie1742952528511 of Visual COBOL 12.0).
            let kind = if self.m.size(length)? == 2 { Raw::VarBinary } else { Raw::LongVarBinary };
            // NULL has no data, so that its length item is not read: it may hold anything.
            let bytes = if value.is_some() { self.data_bytes(h)?.to_vec() } else { Vec::new() };
            let raw = Some(kind(bytes));
            return Ok(Param { value, number, fixed: false, raw, whole });
        }
        // A group of two items at level 49, the other form for VARBINARY (varbin-field3, tvg1742952540748 of Visual
        // COBOL 12.0), is that for VARCHAR too: it goes as the bytes of a VARBINARY to a binary column, and as text to another.
        // Into a binary column the page lets data by these: "Any of the following enable you to insert data into BINARY,
        // VARBINARY or LONG-VARBINARY columns: Use dynamic SQL statements; Compile your application with the ALLOWNULLCHAR
        // directive; Use SQL TYPE host variables". Elsewhere it is the point USQ110, as are bytes which are no text. Where the
        // type is not known, a static statement sends the text of a VARCHAR (xmk1742952487196), as it is not one which lets data
        // into binary columns; the others are the point USQ113 for text which a binary column may take as other bytes.
        if let (HostValue::Varying { .. }, false, None, Some(_), None) = (&h.value, h.binary, &h.external, &value, h.form) {
            let bytes = self.data_bytes(h)?;
            // In a source of another encoding than UTF-8 what is not ASCII is text of an unknown code page, which only the bytes
            // of a binary column do without ([`Executing::only_ascii`]).
            let name = h.name.trim_start_matches(':');
            let of_known_page = self.only_ascii(bytes, name);
            let is_text = !bytes.contains(&0) && (of_known_page.is_err() || std::str::from_utf8(bytes).is_ok());
            // The text of ASCII without a backslash is the same bytes in a BYTEA of PostgreSQL, whose input has `\` for a
            // byte in digits ("Binary Data Types", PostgreSQL documentation), and characters which are not ASCII are
            // converted between the client and the server. Of the other servers none is known to keep the bytes.
            let is_same = bytes.is_ascii() && !bytes.contains(&b'\\');
            let is_postgresql = self.description.database.as_ref().is_some_and(|d| d.server == crate::Server::PostgreSql);
            let of_column = if is_text && !(is_same && is_postgresql) { type_of().and_then(is_binary) } else { Ok(!is_text) };
            let place = |why: &str| {
                format!(
                    "not supported: the bytes X'{}' of {}, a group of two items at level 49, {}{why}",
                    super::nls::hex(bytes),
                    h.name.trim_start_matches(':'),
                    if into_binary { "" } else { "in a static statement: " }
                )
            };
            match of_column {
                Ok(true) if into_binary => {
                    let raw = Some(Raw::VarBinary(bytes.to_vec()));
                    return Ok(Param { value, number, fixed: false, raw, whole });
                }
                Ok(true) => {
                    let what = if is_text { "they are for a binary column" } else { "they are no text for a VARCHAR column" };
                    let why = format!("{what}, and the page of binary columns lets data into them by dynamic SQL statements, the directive SQL(ALLOWNULLCHAR) and SQL TYPE host variables, and does not say what a static statement without them sends (tvg1742952540748 of Visual COBOL 12.0)");
                    return wrong(refused_at(self.decide("USQ110"), place(&why)));
                }
                // Not executed: the error is the answer to the statement ([`Self::from_odbc`]).
                Err(Untold::Failed(records)) => {
                    let why = format!("for which the server has an error when it is asked for the parameter: {}", odbc::why(&OdbcError::Driver(records.clone())));
                    self.asked.replace(Some(records));
                    return wrong(place(&why));
                }
                Err(Untold::Unknown(why)) if into_binary && !is_same => match self.decide("USQ113") {
                    Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                    decision => {
                        let why = format!("which a binary column may take as other bytes when they go as text, and it is not known whether the parameter is a binary one: {why}; no page says what is sent then (tvg1742952540748, xmk1742952487196 of Visual COBOL 12.0), and SQL TYPE IS VARBINARY(n) sends the bytes");
                        return wrong(refused_at(decision, place(&why)));
                    }
                },
                // The text, as it is for a VARCHAR column.
                Ok(false) | Err(_) => {}
            }
            of_known_page?;
        }
        // CHAR-VARYING(n) goes "as SQL_VARCHAR", whatever PICXBINDING says (vae1742952543366 of Visual COBOL 12.0); a date, a time or
        // a timestamp of a SQL TYPE as its text, which `host_value` made.
        if let (Some(form), HostValue::Item(_), Some(v)) = (h.form, &h.value, &value) {
            let sent = if v.is_empty() { " ".to_string() } else { v.clone() };
            return Ok(Param { value: Some(sent), number, fixed: form.kind != SqlFormKind::CharVarying, raw: None, whole });
        }
        if let (HostValue::Item(p), None) = (&h.value, &h.external) {
            let raw = match self.m.kind(p) {
                Kind::Floating(f) if !f.is_hexadecimal() => {
                    let b = self.m.bytes(p)?;
                    match <[u8; 4]>::try_from(b) {
                        Ok(four) => Some(Raw::Real(f32::from_le_bytes(four))),
                        Err(_) => Some(Raw::Double(f64::from_le_bytes(b.try_into().expect("COMP-2 has 8 bytes")))),
                    }
                }
                // Of the mainframe, converted to the nearest double.
                Kind::Floating(_) => {
                    let t = written(self.m.hexadecimal(p)?);
                    Some(Raw::Double(t.parse().or_else(|_| wrong(format!("the value {t} of {} is no number of Rust, which is a defect of Cobaltite", h.name)))?))
                }
                _ if h.binary => Some(Raw::Binary(self.m.bytes(p)?.to_vec())),
                _ => None,
            };
            if raw.is_some() {
                return Ok(Param { value, number, fixed: false, raw, whole });
            }
        }
        let (HostValue::Item(p), true, Some(v)) = (&h.value, self.is_picx(h), &value) else {
            return Ok(Param { value, number, fixed: false, raw: None, whole });
        };
        if let Some(date) = self.date_sent(h, p, v, binding, type_of)? {
            return Ok(Param { value: Some(date), number, fixed: matches!(binding, PicxBinding::Default | PicxBinding::Pad), raw: None, whole });
        }
        let (value, fixed) = match binding {
            PicxBinding::Pad => (self.sent_chars(self.m.bytes(p)?, self.m.name(p), false)?.text, true),
            PicxBinding::Default | PicxBinding::Trim if v.is_empty() => (" ".to_string(), binding == PicxBinding::Default),
            PicxBinding::Default => (v.clone(), true),
            PicxBinding::Trim | PicxBinding::TrimAll => (v.clone(), false),
        };
        Ok(Param { value: Some(value), number, fixed, raw: None, whole })
    }

    /// With DETECTDATE: the date, the time or the timestamp which is sent of the PIC X host variable `h` in place of its value `v`, as ISO
    /// 8601 has it. CLIENT has it in `v` already, but PAD takes the characters of the item again. SERVER "Issues SQLDescribeParam
    /// calls to the DBMS to identify which input and output host variables are associated with specific character or datetime
    /// columns", translates those of the latter as CLIENT does, and "Character columns are not translated" (xcz1742952523748 of Visual
    /// COBOL 12.0). It is asked only where the two differ. A value which has that form already goes as any other. With PAD, which "Always
    /// preserves trailing spaces" (ski1742952487030 of Visual COBOL 12.0), the date is padded to the size of the item.
    fn date_sent(&self, h: &Host<M::Place>, p: &M::Place, v: &str, binding: PicxBinding, type_of: &dyn Fn() -> Result<i16, Untold>) -> Done<Option<String>> {
        let Some(o) = self.detects_dates else { return Ok(None) };
        let size = self.m.size(p)?;
        let padded = |date: String| if binding == PicxBinding::Pad { format!("{date:size$}") } else { date };
        if !o.detect_by_server {
            if binding != PicxBinding::Pad {
                return Ok(None);
            }
            let bytes = self.m.bytes(p)?;
            let end = bytes.iter().position(|&b| b == 0).filter(|_| self.cuts_at_null).unwrap_or(bytes.len());
            let text = self.sent_chars(&bytes[..end], self.m.name(p), true)?.text;
            return Ok(super::datetime::detected(&text, &o).filter(|date| *date != text).map(padded));
        }
        let Some(date) = super::datetime::detected(v, &o).filter(|date| date != v) else { return Ok(None) };
        let is_date = type_of().and_then(|t| odbc::is_datetime_type(t).ok_or_else(|| Untold::Unknown(format!("SQLDescribeParam of the driver gives the SQL type {t}"))));
        let place = |why: String| {
            format!(
                "not supported: {} with DETECTDATE=SERVER, as it has the form of a date, a time or a timestamp, and it is not known whether it is for a column of one (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0): {why}",
                h.name.trim_start_matches(':')
            )
        };
        match is_date {
            Ok(is_date) => Ok(is_date.then(|| padded(date))),
            Err(Untold::Unknown(why)) => wrong(place(why)),
            // Not executed: the error is the answer to the statement ([`Self::from_odbc`]).
            Err(Untold::Failed(records)) => {
                let why = odbc::why(&OdbcError::Driver(records.clone()));
                self.asked.replace(Some(records));
                wrong(place(why))
            }
        }
    }

    /// The driver manager, which `from_odbc` opened.
    fn odbc(&mut self) -> &mut dyn odbc::Odbc {
        self.session.odbc.as_deref_mut().expect("it is opened")
    }

    /// An error of OpenESQL itself, whose page gives no SQLSTATE (SQLCODE Values,
    /// hqm1742952528237). The program goes on with SQLSTATE, and SQLERRMC where the page gives two texts, not known, and ends
    /// where it looks at one. With TESTSQLSTATE the statement itself goes by SQLSTATE, and ends the program.
    pub(super) fn own_code(&self, s: &Sql<M::Place>, code: i32, message: &str) -> Done<Answer> {
        if s.open_esql.is_some_and(|o| o.test_sqlstate) {
            return wrong(format!("not supported: SQLSTATE after SQLCODE {code}, \"{message}\", for which the page gives no SQLSTATE (hqm1742952528237 of the messages of Visual COBOL 12.0): {}", short(&s.text)));
        }
        // The page gives two texts for each of -19701 and -19702, and not which one comes when
        // (hqm1742952528237; so too Server Express 2.0 to 5.1 and Visual COBOL 3.0, 5.0 to 10.0): the
        // point USQ059 for a program which reads SQLERRM. Accepted, the text is that of the case:
        // "NULL connection name" for a statement without a connection, "Attempt to close
        // non-existent connection" for CONNECT RESET and DISCONNECT.
        let uses = self.program.uses;
        let mut message_not_known = None;
        if (uses.message || uses.passes || uses.whole) && matches!(code, -19701 | -19702) {
            let texts = if code == -19701 { "\"NULL connection name\" or \"Connection name not found\"" } else { "\"Connection name not found\" or \"Attempt to close non-existent connection\"" };
            let place = format!("not supported: SQLERRMC after SQLCODE {code}, for which the page gives two texts, {texts}, and not which one comes when (hqm1742952528237 of the messages of Visual COBOL 12.0): {}", short(&s.text));
            match self.decide("USQ059") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => message_not_known = Some(refused_at(decision, place)),
            }
        }
        Ok(Answer::of_database(None, Vec::new(), Ending { code, message: Some(message.into()), message_not_known, ..Ending::default() }))
    }

    /// Whether the text of dynamic SQL of PREPARE or EXECUTE IMMEDIATE goes to the driver: as the
    /// static statements, only queries and those which go as they are written are done through
    /// ODBC yet; and the point USQ064 for what the pages say the text cannot have
    /// ([`odbc::not_allowed`]). One with `WHERE CURRENT OF` goes to the current connection as it is written, and the driver tells
    /// whether there is such a cursor: that the connection switches to that of the cursor is said of the statement written in
    /// the program (bmh1742952517431, fut1742952514698 of Visual COBOL 12.0). Gives whether it is a call of a stored procedure, which has a way of its own.
    fn dynamic_allowed(&self, s: &Sql<M::Place>, dynamic: &str, verb: &str) -> Done<bool> {
        if self.dynamic_call_allowed(s, dynamic, verb)? {
            return Ok(true);
        }
        let text = short(&s.text);
        let yet = "not supported with a database through ODBC yet";
        let w = words(dynamic);
        let Some(first) = w.first() else { return wrong(format!("{yet}: {verb} of a text without a statement: {text}")) };
        if !AS_WRITTEN.contains(&first.as_str()) && first != "SELECT" && first != "WITH" {
            return wrong(format!("{yet}: {verb} of a statement which begins with {first}, as only queries, {} and calls in braces go to the driver yet: {text}", AS_WRITTEN.join(", ")));
        }
        self.text_allowed(s, dynamic, verb)?;
        Ok(false)
    }

    /// The point USQ064 for a text of PREPARE or EXECUTE IMMEDIATE ([`odbc::not_allowed`]), through ODBC and where the answer is
    /// that of `other-sql` (`Executing::without_an_answer`).
    pub(super) fn text_allowed(&self, s: &Sql<M::Place>, dynamic: &str, verb: &str) -> Done<()> {
        let text = short(&s.text);
        let immediate = verb == "EXECUTE IMMEDIATE";
        let found = odbc::not_allowed(dynamic, !immediate, immediate);
        if found.is_empty() {
            return Ok(());
        }
        let (says, page) = if immediate {
            ("EXECUTE IMMEDIATE \"cannot contain input parameter markers or host variables\"", "ezh1742952515167 and jmt1742952515913 of Visual COBOL 12.0, HRDBRHESQL0H and HRDBRHESQL0M of 11.0")
        } else {
            ("the text of PREPARE \"cannot contain host variables or comments\"", "jmt1742952515913 of Visual COBOL 12.0, HRDBRHESQL0M of 11.0")
        };
        let place = format!(
            "not supported: {verb} of a text with {}, as {says} and singleton SELECT statements \"are not allowed in dynamic SQL statements\" ({page}), and no page says what happens then: the SQLCODE list has -19199, \"ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement\", but lists no keywords (hqm1742952528237): {text}",
            found.join(" and ")
        );
        match self.decide("USQ064") {
            Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
            decision => return wrong(refused_at(decision, place)),
        }
        Ok(())
    }

    /// The point USQ064 for EXECUTE, and OPEN of a cursor of a prepared statement, whose host
    /// variables of USING are not as many as the parameter markers of the statement: the page says
    /// that they must match, but not what happens when they do not.
    pub(super) fn markers_match(&self, s: &Sql<M::Place>, dynamic: &str, verb: &str, page: &str) -> Done<()> {
        let (markers, hosts) = (odbc::markers(dynamic), using(s).len());
        if markers == hosts {
            return Ok(());
        }
        let place = format!(
            "not supported: {verb} with {hosts} host variables in USING for a prepared statement with {markers} parameter markers, as the page says that their numbers must match ({page}), and no page says what happens then: the SQLCODE list has -19313, \"Too few host variables\", but not when it comes (hqm1742952528237): {}",
            short(&s.text)
        );
        match self.decide("USQ064") {
            Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
            decision => return wrong(refused_at(decision, place)),
        }
        Ok(())
    }

    /// A program which goes by SQLSTATE (TESTSQLSTATE) is refused before the driver
    /// executes a dynamic statement which returns a result set (`columns`): its rows are discarded
    /// with SQLCODE +1 when there are any (EXECUTE IMMEDIATE, ezh1742952515167 of Visual COBOL
    /// 12.0), and the page gives no SQLSTATE for that; whether there are any is only known after. Any other
    /// goes on, and SQLSTATE is not known after such a +1: it ends where it looks at it.
    fn rows_allowed(&self, s: &Sql<M::Place>, columns: usize) -> Done<()> {
        if columns > 0 && s.open_esql.is_some_and(|o| o.test_sqlstate) {
            return wrong(format!(
                "not supported: SQLSTATE after a dynamic statement which returns a result set, whose rows are discarded with SQLCODE +1 when there are any, for which the page gives no SQLSTATE (ezh1742952515167 of Visual COBOL 12.0): {}",
                short(&s.text)
            ));
        }
        Ok(())
    }

    /// The point USQ065 for EXECUTE, and OPEN of a cursor of a prepared statement, at another
    /// connection than the one where it was prepared (`at`): the pages of PREPARE, EXECUTE, OPEN,
    /// DECLARE CURSOR and SET CONNECTION do not say at which of the two it runs.
    fn prepared_here(&self, s: &Sql<M::Place>, name: &str, at: &str) -> Done<()> {
        let current = self.session.odbc.as_deref().and_then(|db| db.current());
        if current.as_deref() == Some(at) {
            return Ok(());
        }
        let now = current.unwrap_or_default();
        let place = format!(
            "not supported: {} of the statement {name}, which was prepared at the connection {at}, while the current connection is {now}, as no page says at which of the two it runs (PREPARE jmt1742952515913, EXECUTE xhp1742952515067, OPEN xth1742952515813 of Visual COBOL 12.0; DECLARE CURSOR HRDBRHESQL08, SET CONNECTION HRDBRHESQL0W of 11.0): {}",
            words(&s.text).first().map_or("", String::as_str),
            short(&s.text)
        );
        match self.decide("USQ065") {
            Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
            decision => return wrong(refused_at(decision, place)),
        }
        Ok(())
    }

    /// The parameters of the host variables of USING, in their order, one for each parameter marker of the statement
    /// prepared as `key`, whose types go into `types`. `element`: of host tables of `n` elements each, all of them
    /// tables, the element `k` (from 0), whose values are the `k`-th of the `n` of each of them in
    /// `values` (`host_values`).
    fn dynamic_params_of(&self, s: &Sql<M::Place>, key: &str, types: &Types, values: &[(String, Option<String>)], binding: PicxBinding, element: Option<(u64, u64)>) -> Done<Vec<Param>> {
        self.using_params(s, &|| self.session.odbc.as_deref().expect("it is opened").described_params(key), types, values, binding, element)
    }

    /// As [`Self::dynamic_params_of`], with the question for the types of the parameters.
    #[allow(clippy::too_many_arguments)]
    fn using_params(&self, s: &Sql<M::Place>, ask: &dyn Fn() -> odbc::Odbced<Vec<odbc::Described>>, types: &Types, values: &[(String, Option<String>)], binding: PicxBinding, element: Option<(u64, u64)>) -> Done<Vec<Param>> {
        let value = |at: usize| values.get(at).and_then(|(_, v)| v.clone());
        let mut params = Vec::new();
        for (i, h) in using(s).iter().enumerate() {
            let type_of = || self.type_of_param(types, ask, i);
            params.push(match element {
                None => self.param(h, value(i), binding, true, &type_of),
                Some((n, k)) => self.param(&h.occurrence(k + 1), value(i * n as usize + k as usize), binding, true, &type_of),
            }?);
        }
        Ok(params)
    }

    /// The SQL type of the parameter `marker` (from 0) of a statement, by what SQLDescribeParam gives, which `ask` asks for and `types`
    /// keeps; or why that is not known. With kind = "mysql" it is not: no MySQL is checked, and there are
    /// drivers which give SQL_VARCHAR for every parameter, as the one of Oracle does ("If the SQLDescribeParam function is
    /// enabled, the SQL_VARCHAR data type is returned for all parameters", Oracle Database Development Guide 19c, ODBC driver).
    ///
    /// An error for the statement itself, which its execution has too, is told apart (`Untold::Failed`;
    /// [`odbc::is_error_of_statement`]).
    fn type_of_param(&self, types: &Types, ask: &dyn Fn() -> odbc::Odbced<Vec<odbc::Described>>, marker: usize) -> Result<i16, Untold> {
        let server = self.description.database.as_ref().map(|d| d.server);
        if server == Some(crate::Server::MySql) {
            return Err(Untold::Unknown("with kind = \"mysql\" what SQLDescribeParam gives is not checked".into()));
        }
        let types = types.get_or_init(|| match ask() {
            Ok(described) => Ok(described.iter().map(|d| d.sql_type).collect()),
            Err(OdbcError::Driver(records)) if odbc::is_error_of_statement(&records, server == Some(crate::Server::PostgreSql)) => Err(Untold::Failed(records)),
            Err(e) => Err(Untold::Unknown(format!("SQLDescribeParam of the driver does not give it: {}", odbc::why(&e)))),
        });
        match types.as_ref().map_err(Clone::clone)?.get(marker) {
            Some(&t) => Ok(t),
            None => Err(Untold::Unknown("SQLDescribeParam of the driver gives fewer parameters".into())),
        }
    }

    /// The answer of EXECUTE IMMEDIATE and EXECUTE: as that of the same statement written in the
    /// program, but a result set which gave a row is discarded with SQLCODE +1 (EXECUTE IMMEDIATE,
    /// ezh1742952515167 of Visual COBOL 12.0), for which the page gives no SQLSTATE: it is not known then, and a
    /// program which goes by it (TESTSQLSTATE) is refused before (`rows_allowed`). A result set of no
    /// row returns no rows, so that the statement is 0.
    fn dynamic_done(&mut self, s: &Sql<M::Place>, dynamic: &str, executed: odbc::Odbced<(Called, bool)>) -> Done<Answer> {
        let w = words(dynamic);
        let first = w.first().map_or("", String::as_str);
        let changes = ["INSERT", "UPDATE", "DELETE"].contains(&first);
        // As for the statements written in the program.
        if AS_WRITTEN.contains(&first) {
            self.after_written(&w, executed.as_ref().map(|(c, _)| (c.no_data, c.rows)));
        }
        match executed {
            // A program which goes by SQLSTATE was refused before (`rows_allowed`). The warnings of
            // the call are as for another statement; the code is +1 either way.
            Ok((c, true)) => {
                let mut answer = self.called(s, Ok(c), None)?;
                answer.ending.code = 1;
                Ok(answer)
            }
            Ok((c, false)) => {
                let rows = c.rows;
                let mut answer = self.called(s, Ok(c), None)?;
                if changes {
                    answer.ending.rows = Some(rows.map_or(0, |n| i32::try_from(n).unwrap_or(i32::MAX)));
                }
                Ok(answer)
            }
            Err(e) => self.called(s, Err(e), None),
        }
    }

    /// The answer of what a call gave: SQLCODE and SQLSTATE of its diagnostic records, with `rows`. The records are kept
    /// for GET DIAGNOSTICS ([`Self::odbc_diagnosed`]).
    fn called(&mut self, s: &Sql<M::Place>, called: Result<Called, OdbcError>, rows: Option<Vec<Vec<Cell>>>) -> Done<Answer> {
        let text = short(&s.text);
        let ending = |d: &Diagnostic, code: i32| Ending { code, state: Some(d.state.clone()), message: Some(d.message.clone()), ..Ending::default() };
        self.session.odbc_records = match &called {
            Ok(c) => c.warnings.clone(),
            Err(OdbcError::Driver(records)) => records.clone(),
            Err(OdbcError::Refused(_) | OdbcError::Environment(_)) => Vec::new(),
        };
        match called {
            Err(OdbcError::Refused(why)) => wrong(format!("not supported: {why}: {text}")),
            Err(OdbcError::Environment(why)) => wrong(format!("{why}: {text}")),
            Err(OdbcError::Driver(records)) => match odbc::error_of(&records) {
                Ok(Some((code, d))) => Ok(Answer::of_database(None, Vec::new(), ending(d, code))),
                // "Unable to retrieve ODBC error: An ODBC error occurred, but no more details are
                // available" (hqm1742952528237), with no SQLSTATE.
                Ok(None) => self.own_code(s, -10000, "Unable to retrieve ODBC error"),
                Err(why) => wrong(format!("{why}: {text}")),
            },
            Ok(c) if c.no_data && rows.is_none() => {
                // "Data matching the query was not found or the end of the results set has been
                // reached. No rows were processed" (hqm1742952528237): a searched UPDATE or DELETE
                // of no row.
                Ok(Answer::of_database(None, Vec::new(), Ending { code: 100, state: Some("02000".into()), rows: Some(0), ..Ending::default() }))
            }
            Ok(c) => {
                let ending = match odbc::warning_of(&c.warnings) {
                    Ok(None) => Ending::default(),
                    Ok(Some(d)) => ending(d, 1),
                    Err(why) => return wrong(format!("{why}: {text}")),
                };
                Ok(Answer::of_database(rows, Vec::new(), ending))
            }
        }
    }

    /// The cells of a row, by the kinds of its columns, each fitted to its host variable
    /// ([`Self::fitted_cell`]), and whether one was cut.
    fn cells(&self, s: &Sql<M::Place>, row: Vec<Column>) -> Done<(Vec<Cell>, bool)> {
        let text = short(&s.text);
        let (mut out, mut cut) = (Vec::new(), false);
        for (i, c) in row.into_iter().enumerate() {
            let Some(v) = c.value else {
                out.push(Cell::Null);
                continue;
            };
            // A double of the driver goes into COMP-1 and COMP-2 as it is, to the nearest of COMP-1, not
            // by its digits (uie1742952528511 of Visual COBOL 12.0); [`Self::doubles`] asks the driver
            // for it. One beyond the largest of COMP-1 is the point USQ088: "The data type and length of
            // the host variable must be compatible with the value assigned to it" (SELECT INTO,
            // HRDBRHESQL0T of Visual COBOL 11.0), and no page says what OpenESQL does when it is not.
            let floating = match (c.kind, s.into.get(i)) {
                (ColumnKind::Float, Some(h @ Host { value: HostValue::Item(p), .. })) => match self.m.kind(p) {
                    Kind::Floating(f) if !f.is_hexadecimal() => match v.parse::<f64>().ok().filter(|d| d.is_finite()) {
                        Some(d) if matches!(self.m.size(p), Ok(4)) => {
                            let single = d as f32;
                            if single.is_infinite() {
                                let place = format!(
                                    "not supported: the double {d:e} which the database gives for the COMP-1 host variable {}, which is beyond the largest value of COMP-1, as the host variable must be compatible with the value (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0) and no page says what OpenESQL does when it is not: {text}",
                                    h.name.trim_start_matches(':')
                                );
                                return wrong(refused_at(self.decide("USQ088"), place));
                            }
                            Some(single.to_le_bytes().to_vec())
                        }
                        Some(d) => Some(d.to_le_bytes().to_vec()),
                        None => None,
                    },
                    _ => None,
                },
                _ => None,
            };
            if let Some(bytes) = floating {
                out.push(Cell::Value(Value::Bytes(bytes)));
                continue;
            }
            let cell = cell_of(c.kind, v).or_else(|why| wrong(format!("{why}: {text}")))?;
            // "The data type and length of the host variable must be compatible with the value assigned to it" (SELECT INTO,
            // ahi1742952516498 of Visual COBOL 12.0), and SQL/COBOL Data Type Mappings has only numeric host variables for numbers.
            if let (Cell::Value(Value::Number(n)), Some(h)) = (&cell, s.into.get(i)) {
                let is_numeric = matches!(&h.value, HostValue::Item(p) if matches!(self.m.kind(p), Kind::Number(_) | Kind::Floating(_)));
                if !is_numeric {
                    return wrong(format!(
                        "not supported: the number {} which the database gives for {}, which is no numeric host variable, as a host variable must be compatible with its value (SELECT INTO, ahi1742952516498 of Visual COBOL 12.0), the pages of OpenESQL have only numeric ones for numbers (uie1742952528511), and none tells how OpenESQL would write a number as characters; CAST in the SQL gives characters: {text}",
                        written(*n),
                        h.name.trim_start_matches(':')
                    ));
                }
            }
            match s.into.get(i).map(|h| self.fitted_cell(s, h, &cell)).transpose()?.flatten() {
                Some(fitted) => {
                    cut |= fitted.1;
                    out.push(fitted.0);
                }
                None => out.push(cell),
            }
        }
        Ok((out, cut))
    }

    /// The columns which go into COMP-1 and COMP-2 host variables, which the driver gives as
    /// SQL_C_DOUBLE ([`Self::cells`]); the others come as its text, as for the other types, so that
    /// REAL 0.1 into PIC V9(9) is .1, not the digits of the double nearest to the REAL.
    fn doubles(&self, s: &Sql<M::Place>) -> Vec<usize> {
        let floating = |h: &Host<M::Place>| match &h.value {
            HostValue::Item(p) => matches!(self.m.kind(p), Kind::Floating(f) if !f.is_hexadecimal()),
            _ => false,
        };
        s.into.iter().enumerate().filter(|(_, h)| floating(h)).map(|(i, _)| i).collect()
    }

    /// A value which the database gives for a host variable it does not fit as it is, and whether it
    /// was cut; `None` when it fits, or is not one of these:
    /// - a text longer than its PIC X host variable is cut, which SQLWARN1 tells: "data was truncated
    ///   on output to a character host variable" (The SQLCA Data Structure, iaf1742952518103 of Visual
    ///   COBOL 12.0, HRDBRHESQL15 of 11.0); one which is not ASCII is the point USQ082, as no page says
    ///   how a character which does not fit whole is cut;
    /// - the bytes of a binary column, which go into SQL TYPE BINARY(n), or into PIC X(n) with
    ///   PICXBINARY, with "no data conversion": "if the host variable is smaller than the data which is
    ///   fetched, the data is truncated and SQLWARN1 is set to W; if it is larger, the rest is filled
    ///   with NUL characters (x"00")" (固定長バイナリ文字列, GUID-54084BF1 of Visual COBOL 11.0; the same
    ///   on the pages of VARBINARY and BLOB, GUID-F8175EF7 and GUID-A4949848). Without PICXBINARY a PIC
    ///   X host variable is the point USQ033, where the value is put (GUID-4C913416).
    ///
    /// No page says what the indicator of a value which is cut gets: one with an indicator is the
    /// point USQ081.
    fn fitted_cell(&self, s: &Sql<M::Place>, h: &Host<M::Place>, cell: &Cell) -> Done<Option<(Cell, bool)>> {
        let text = short(&s.text);
        let name = h.name.trim_start_matches(':');
        let (p, size) = match &h.value {
            HostValue::Item(p) => (p, self.m.size(p)?),
            // SQL TYPE IS VARBINARY(n) and LONG-VARBINARY(n), and a group of two items at level 49, the third form for
            // VARBINARY: the bytes are cut as for BINARY when the data is smaller, with SQLWARN1 (可変長バイナリ文字列,
            // GUID-F8175EF7 of Visual COBOL 11.0); `set_host` fills the rest with x"00" and puts their number into the
            // length item.
            HostValue::Varying { text, .. } if h.external.is_none() && (h.binary || matches!(cell, Cell::Value(Value::Bytes(_)))) => (text, self.m.size(text)?),
            HostValue::Varying { .. } => return Ok(None),
        };
        let cut_refused = |what: &str| -> Done<()> {
            if h.indicator.is_some() {
                let place = format!(
                    "not supported: {what} which the database gives for {name}, which has {size} bytes and an indicator, as no page says what the indicator of a value which OpenESQL cuts gets (iaf1742952518103 of Visual COBOL 12.0, GUID-54084BF1 of 11.0): {text}"
                );
                return wrong(refused_at(self.decide("USQ081"), place));
            }
            Ok(())
        };
        match cell {
            Cell::Value(Value::Bytes(b)) => {
                if !matches!(self.m.kind(p), Kind::Text | Kind::RightText) {
                    return wrong(format!("not supported: a binary column for {name}, which is neither SQL TYPE BINARY nor PIC X, as a binary column goes into those (uie1742952528511 of Visual COBOL 12.0): {text}"));
                }
                // Put as it is, which is the point USQ033 without PICXBINARY (`set_host`).
                if self.refuses_bytes && !h.binary && matches!(h.value, HostValue::Item(_)) {
                    return Ok(None);
                }
                if b.len() > size {
                    cut_refused(&format!("the {} bytes of a binary column", b.len()))?;
                    return Ok(Some((Cell::Value(Value::Bytes(b[..size].to_vec())), true)));
                }
                if matches!(h.value, HostValue::Varying { .. }) {
                    return Ok(None);
                }
                let mut filled = b.clone();
                filled.resize(size, 0);
                Ok((b.len() < size).then_some((Cell::Value(Value::Bytes(filled)), false)))
            }
            Cell::Value(Value::Text(t)) if self.is_picx(h) => {
                let n = self.host_bytes(t, &h.name)?.len();
                if n <= size {
                    return Ok(None);
                }
                if !t.is_ascii() {
                    let place = format!(
                        "not supported: the text of {n} bytes which the database gives for {name}, which has {size} bytes, as it is not ASCII and no page says how OpenESQL cuts a character which does not fit whole (iaf1742952518103 of Visual COBOL 12.0): {text}"
                    );
                    return wrong(refused_at(self.decide("USQ082"), place));
                }
                cut_refused(&format!("the text of {n} bytes"))?;
                Ok(Some((Cell::Value(Value::Text(t[..size].to_string())), true)))
            }
            _ => Ok(None),
        }
    }

    /// The answer of a statement which cut a value to fit its host variable ([`Self::fitted_cell`]):
    /// SQLCODE +1, as "a warning flag will be set if SQLCODE contains a value of +1", SQLWARN1, and
    /// SQLSTATE 01004, "String data, right truncated" (The SQLCA Data Structure, iaf1742952518103 of
    /// Visual COBOL 12.0; SQLSTATE 値, HRDBRHESQL16 of 11.0; SQLCODE +1 for class 01, fne1742952527671).
    /// The points USQ084, another warning or SQLCODE of the statement besides, as no page says which
    /// one then comes, and USQ083, SQLERRMC, whose message for 01004 is that of the driver, which here
    /// was not asked: it is not known, and a program which looks at it ends there.
    fn with_cut(&self, s: &Sql<M::Place>, answer: &mut Answer) -> Done<()> {
        let text = short(&s.text);
        if answer.ending.code != 0 || !answer.ending.warnings.is_empty() {
            let place = format!(
                "not supported: a value cut to fit its host variable by a statement which also gives SQLCODE {}, SQLSTATE {}, as no page says which SQLCODE, SQLSTATE and warnings come then (iaf1742952518103 of Visual COBOL 12.0): {text}",
                answer.ending.code,
                answer.ending.state.as_deref().unwrap_or("")
            );
            return wrong(refused_at(self.decide("USQ084"), place));
        }
        let uses = self.program.uses;
        let mut message_not_known = None;
        if uses.message || uses.passes || uses.whole {
            let place = format!(
                "not supported: SQLERRMC after a value cut to fit its host variable, SQLSTATE 01004, whose message is that of the driver (fne1742952527671 of Visual COBOL 12.0), which here does not cut it and gives none, and no page gives a message of OpenESQL for it: {text}"
            );
            message_not_known = Some(refused_at(self.decide("USQ083"), place));
        }
        answer.ending = Ending { code: 1, state: Some("01004".into()), warnings: vec![1], message_not_known, ..answer.ending.clone() };
        Ok(())
    }

    /// SELECT INTO host tables, `t` with the parameters `p`: they get as many rows "as the smallest of
    /// the maximum size of the array, the value of host_integer, or the number of rows returned"
    /// (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0), and SQLERRD(3) the number. No row is 100, as
    /// for a SELECT INTO of no row. Before the host variables get anything, the points USQ085, more
    /// rows than the elements it is for (the smaller of their size and FOR), as the page does not say
    /// whether SQLWARN4 and +1 tell of the others as for one row, and USQ086, fewer but some, of
    /// which no page gives the SQLCODE (the answers of a description need `sqlcode` then too).
    fn selected_into_tables(&mut self, s: &Sql<M::Place>, t: &str, p: &[Param]) -> Done<Answer> {
        let text = short(&s.text);
        let n = self.row_count(s, None)? as usize;
        let doubles = self.doubles(s);
        let db = self.session.odbc.as_mut().expect("it is opened");
        let opened = db.open(SELECTED, t, p);
        db.as_doubles(SELECTED, &doubles);
        let (mut rows, mut warnings, mut fetched) = (Vec::new(), Vec::new(), Ok(()));
        if opened.is_ok() {
            // One row more than they hold, to tell whether there are more.
            while rows.len() <= n {
                match db.fetch(SELECTED) {
                    Ok((Some(row), called)) => {
                        let k = rows.len();
                        warnings.extend(called.warnings.into_iter().map(|d| d.of_row(k)));
                        rows.push(row);
                    }
                    Ok((None, _)) => break,
                    Err(e) => {
                        fetched = Err(e);
                        break;
                    }
                }
            }
        }
        db.close(SELECTED);
        let called = match opened.and_then(|c| fetched.map(|_| c)) {
            Ok(mut c) => {
                c.warnings.extend(warnings);
                c
            }
            Err(e) => return self.called(s, Err(e), None),
        };
        if rows.len() > n {
            let place = format!(
                "not supported: a SELECT INTO which finds more rows than the {n} elements of its host tables which it is for, as the page says that they get as many as the smallest of their size, FOR and the rows, but not whether SQLWARN4 and SQLCODE +1 tell of the others, as they do of the rows after the first of one which is not a table (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0): {text}"
            );
            return wrong(refused_at(self.decide("USQ085"), place));
        }
        if (1..n).contains(&rows.len()) {
            let place = format!(
                "not supported: a SELECT INTO which finds {} rows for the {n} elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0): {text}",
                rows.len()
            );
            return wrong(refused_at(self.decide("USQ086"), place));
        }
        let (mut cells, mut cut) = (Vec::new(), false);
        for row in rows {
            let (row, was_cut) = self.cells(s, row)?;
            cut |= was_cut;
            cells.push(row);
        }
        let found = cells.len();
        let mut answer = self.called(s, Ok(called), Some(cells))?;
        // As a SELECT INTO of no row which is not a table (`single_row`); the answer of the database tells
        // its SQLCODE, which `several_rows` keeps.
        if found == 0 && answer.ending.code == 0 {
            answer.ending.code = 100;
        }
        if cut {
            self.with_cut(s, &mut answer)?;
        }
        Ok(answer)
    }

    /// FETCH NEXT into host tables (FETCH, HRDBRHESQL0I of Visual COBOL 11.0, wyi1742952484157 of 12.0):
    /// the next rows of the cursor, one by one, as many as the elements it is for, the smaller of the size
    /// of the tables and FOR, "the maximum number of host array elements processed"; SQLERRD(3) "the
    /// number of rows actually fetched" by it, which `answered` keeps for OpenESQL. No row is 100, "If
    /// there are no more rows to fetch". Before the host variables get anything, the point USQ089: some
    /// rows, but fewer than the elements, at the end of the rows or by an error of the driver, as no page
    /// gives the SQLCODE then.
    fn fetched_into_tables(&mut self, s: &Sql<M::Place>, cursor: &str, orientation: Option<Orientation>, doubles: &[usize]) -> Done<Answer> {
        let text = short(&s.text);
        let n = self.row_count(s, None)? as usize;
        let db = self.session.odbc.as_mut().expect("it is opened");
        db.as_doubles(cursor, doubles);
        let (mut rows, mut warnings, mut failed) = (Vec::new(), Vec::new(), None);
        while rows.len() < n {
            let fetched = match orientation {
                Some(o) => db.fetch_scroll(cursor, o),
                None => db.fetch(cursor),
            };
            match fetched {
                Ok((Some(row), called)) => {
                    let k = rows.len();
                    warnings.extend(called.warnings.into_iter().map(|d| d.of_row(k)));
                    rows.push(row);
                }
                Ok((None, _)) => break,
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }
        match failed {
            Some(OdbcError::Driver(records)) if !rows.is_empty() => {
                let state = records.first().map_or_else(String::new, |d| format!(" (SQLSTATE {})", d.state));
                let place = format!(
                    "not supported: an error of the driver{state} after {} rows of a FETCH into host tables of {n} elements, as no page of OpenESQL gives the SQLCODE of a FETCH which gets some rows, but fewer than the elements, nor what the tables get then (FETCH, HRDBRHESQL0I of Visual COBOL 11.0): {text}",
                    rows.len()
                );
                return wrong(refused_at(self.decide("USQ089"), place));
            }
            Some(e) => return self.called(s, Err(e), None),
            None => {}
        }
        if (1..n).contains(&rows.len()) {
            let place = format!(
                "not supported: a FETCH into host tables of {n} elements which gets fewer rows, {}, as the page of FETCH of OpenESQL gives 100 when there are no more rows to fetch, but no page gives the SQLCODE of one which gets some, but fewer (FETCH, HRDBRHESQL0I of Visual COBOL 11.0): {text}",
                rows.len()
            );
            return wrong(refused_at(self.decide("USQ089"), place));
        }
        let (mut cells, mut cut) = (Vec::new(), false);
        for row in rows {
            let (row, was_cut) = self.cells(s, row)?;
            cut |= was_cut;
            cells.push(row);
        }
        let found = cells.len();
        let mut answer = self.called(s, Ok(Called { warnings, ..Called::default() }), Some(cells))?;
        // "If there are no more rows to fetch SQLCODE is set to 100 and SQLSTATE is set to 02000"; the
        // answer of the database tells its SQLCODE, which `several_rows` keeps.
        if found == 0 && answer.ending.code == 0 {
            answer.ending.code = 100;
        }
        if cut {
            self.with_cut(s, &mut answer)?;
        }
        Ok(answer)
    }

    /// INSERT, or a searched UPDATE or DELETE, with host tables: "executed once for each set of array
    /// elements" (INSERT, HRDBRHESQL0K of Visual COBOL 11.0), one set of parameters in `sets` for each,
    /// and SQLERRD(3) "the total number of rows" which they changed (INSERT; UPDATE, HRDBRHESQL11); the
    /// page of DELETE (HRDBRHESQL0B) does not say it, so for DELETE it is "the number of rows affected"
    /// (The SQLCA Data Structure, iaf1742952518103 of Visual COBOL 12.0).
    /// SQL_NO_DATA of every set is 100, as for one statement which changes no row ("No rows were
    /// processed", hqm1742952528237 of the messages of 12.0). The warnings are those of the sets.
    /// The point USQ087: an error of the driver for one set of several, after the sets before it ran, as
    /// OpenESQL binds the tables as arrays (PARAMARRAY, its default, HRDBRHSQLO0V of 11.0), so that
    /// the driver decides whether the other sets are executed, and no page says what SQLCODE and
    /// SQLERRD(3) are then.
    fn written_sets(&mut self, s: &Sql<M::Place>, w: &[String], sets: &[(String, Vec<Param>)]) -> Done<Answer> {
        if let [(t, p)] = sets {
            return self.written(s, w, t, p);
        }
        self.commit_allowed(s, w)?;
        self.sets_done(s, w, sets.len(), |db, k| db.execute(&sets[k].0, &sets[k].1))
    }

    /// What the `n` sets of the elements of host tables of a statement which changes rows, the words
    /// `w`, give, each executed by `run` with its number (from 0): see [`Self::written_sets`]. One set
    /// is a statement as any other; an error of the driver for one set of several is the point USQ087.
    fn sets_done(&mut self, s: &Sql<M::Place>, w: &[String], n: usize, mut run: impl FnMut(&mut dyn odbc::Odbc, usize) -> Result<Called, OdbcError>) -> Done<Answer> {
        let (mut total, mut warnings, mut changed, mut no_data) = (0i64, Vec::new(), false, true);
        for k in 0..n {
            match run(self.odbc(), k) {
                Ok(c) => {
                    changed |= !c.no_data && c.rows.is_some_and(|n| n > 0);
                    total += if c.no_data { 0 } else { c.rows.unwrap_or(0) };
                    no_data &= c.no_data;
                    warnings.extend(c.warnings.into_iter().map(|d| d.of_row(k)));
                }
                // What is refused before the first one ran is no error of the driver.
                Err(e) if n == 1 || k == 0 && matches!(e, OdbcError::Refused(_)) => {
                    self.after_written(w, Err(&e));
                    return self.called(s, Err(e), None);
                }
                Err(e) => {
                    if changed {
                        self.odbc().changed();
                    }
                    let place = format!(
                        "not supported: an error of the driver ({}) for the set {} of {} of the elements of the host tables, as OpenESQL binds them as arrays (PARAMARRAY, its default, HRDBRHSQLO0V of Visual COBOL 11.0), so that the driver decides whether the other sets are executed, and no page says what SQLCODE and SQLERRD(3) are then (INSERT HRDBRHESQL0K): {}",
                        odbc::why(&e),
                        k + 1,
                        n,
                        short(&s.text)
                    );
                    return wrong(refused_at(self.decide("USQ087"), place));
                }
            }
        }
        self.after_written(w, Ok((no_data, Some(total))));
        let called = Called { rows: Some(total), warnings, no_data };
        let mut answer = self.called(s, Ok(called), None)?;
        answer.ending.rows = Some(i32::try_from(total).unwrap_or(i32::MAX));
        Ok(answer)
    }
}

/// SQL_NO_ROW_NUMBER and SQL_NO_COLUMN_NUMBER of ODBC, "not associated with" a row or a column (SQLGetDiagField, ODBC 3
/// reference): what USQ101 accepts for a record which is not the driver's.
const NO_NUMBER: i64 = -1;

/// SQL_ROW_NUMBER_UNKNOWN and SQL_COLUMN_NUMBER_UNKNOWN: the driver cannot tell the row or the column.
const NUMBER_UNKNOWN: i64 = -2;

/// Whether the text of the query of a cursor of OpenESQL is a call of a stored procedure: CALL or EXECSP, or the host variable
/// of its result before CALL.
pub(super) fn is_open_esql_call(query: &str) -> bool {
    query.trim_start().starts_with(':') || words(query).first().is_some_and(|w| w == "CALL" || w == "EXECSP")
}

/// The name of the host variable which gets the result of the call `query` of a cursor of OpenESQL: that of `:R = CALL P` or
/// `EXECSP :R = P`.
pub(super) fn result_of_call(query: &str) -> Option<&str> {
    let t = query.trim_start();
    let t = match t.get(..6) {
        Some(w) if w.eq_ignore_ascii_case("EXECSP") => t[6..].trim_start(),
        _ => t,
    };
    let name = t.strip_prefix(':')?;
    Some(&name[..name.find(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').unwrap_or(name.len())])
}

/// The number `n` without decimals of `size` bytes. SMALLINT is "a 2-byte integer", INTEGER "a 4-byte integer" and BIGINT "an
/// 8-byte integer", and the host variables for the first two are COMP, COMP-5, COMP-X and BINARY, for the last COMP-5 and
/// COMP-X (Small Integer, jaa1742952539433, Integer, kpz1742952539497, Big Integer, ocn1742952539566, of Visual COBOL 12.0). A
/// COMP of 8 bytes is on none of them, and no type has 1, 3, 5, 6 or 7 bytes.
fn whole_of(n: &Number, size: usize) -> odbc::Whole {
    let is_comp5 = matches!(n.repr, Repr::Native { .. } | Repr::Wrapped { .. } | Repr::Integer { .. });
    if !is_comp5 && !matches!(n.repr, Repr::Binary | Repr::WholeBinary) {
        return odbc::Whole { digits: n.digits, is_integer: false };
    }
    // PIC X(n) COMP-5 is by its bytes too.
    match size {
        2 => odbc::Whole { digits: 4, is_integer: true },
        4 => odbc::Whole { digits: 9, is_integer: true },
        8 => odbc::Whole { digits: 18, is_integer: is_comp5 },
        _ => odbc::Whole { digits: n.digits, is_integer: false },
    }
}

/// The place in `hosts` of the host variable of each marker of a static statement, whose text has the host variables `names`: of a
/// name which it has more than once, each appearance is one of `hosts`, in the order of the text, with an indicator of its own
/// (`:N:IA, :N:IB`). The last `results` of `hosts`, which get the result of a call, come first in the text.
fn places_of<P>(names: &[String], hosts: &[&Host<P>], results: usize) -> Vec<Option<usize>> {
    let of_uses = hosts.len() - results;
    let mut left: Vec<usize> = (of_uses..hosts.len()).chain(0..of_uses).collect();
    let is = |i: usize, n: &str| hosts[i].name.trim_start_matches(':').eq_ignore_ascii_case(n);
    names.iter().map(|n| left.iter().position(|&i| is(i, n)).map(|at| left.remove(at))).collect()
}

/// Those of [`places_of`] which are there; the caller compares their number.
fn found(places: Vec<Option<usize>>) -> Vec<usize> {
    places.into_iter().flatten().collect()
}

/// Refuses a call which [`odbc::call_of`] does not make.
fn refuse_call<T>(why: &str, text: &str) -> Done<T> {
    wrong(format!("not supported with a database through ODBC yet: {why}: {text}"))
}

/// The host variables of USING of a statement, without that of FOR, which the lowering puts last
/// (`sql_statement` of cobaltite-ir).
fn using<P>(s: &Sql<P>) -> &[Host<P>] {
    match s.rows.as_ref().and_then(|r| r.wanted.as_ref()) {
        Some(SqlNumber::Host(_)) => s.uses.split_last().map_or(&s.uses[..], |(_, rest)| rest),
        _ => &s.uses[..],
    }
}

/// Whether a statement which is executed as it is written needs a connection: not one which makes or chooses one, and not
/// those of [`without_connection`] and GET DIAGNOSTICS.
pub(super) fn needs_connection(text: &str) -> bool {
    let w = words(text);
    let is = |i: usize, word: &str| w.get(i).is_some_and(|x| x == word);
    let begins = is(0, "CONNECT") && !is(1, "RESET") || is(0, "SET") && is(1, "CONNECTION");
    !begins && !is_diagnostics(text) && without_connection(text).is_none()
}

/// Why SET CONNECTION, or a statement AT a name (`by`), is refused for the name of no connection: the point USQ072.
pub(super) fn no_connection_of_the_name(by: &str, name: &str, text: &str) -> String {
    format!(
        "not supported: {by} {name}, which is no connection, as -19701 and -19702 are both for a program which \"refers to a connection which does not exist\", each with the text \"Connection name not found\", and no page says which one comes (SQLCODE Values, hqm1742952528237): {text}"
    )
}

/// Why a statement is refused after CONNECT RESET or DISCONNECT of the current connection while others are
/// still open: -19701 is for a program which refers to a connection "after all connections have been
/// disconnected" (SQLCODE Values, hqm1742952528237), and no page says which connection is current
/// after the current one is disconnected and others are not.
pub(super) fn no_current(text: &str) -> String {
    format!(
        "not supported: a statement after the current connection ended while others are open, or may be, as no page says which connection is then current, and -19701 is for no connection or \"after all connections have been disconnected\" (hqm1742952528237): {text}"
    )
}

/// Why the records of the driver cannot go through an error map (`mapped`): it looks for the SQLCODE of each, which one of
/// class IM does not have.
fn unmappable(given: &[Diagnostic], mapped: bool) -> Option<&'static str> {
    (mapped && given.iter().any(|d| odbc::sqlcode_of(&d.state).is_none())).then_some("the records of a statement of which one has an SQLSTATE of class IM, so no SQLCODE for ERRORMAP to look for")
}

/// The SQLCODE of a diagnostic record. One of class IM besides the one which the SQLCA has has none, the point USQ092.
fn code_of(r: &Record) -> Result<i64, String> {
    r.code.map(i64::from).ok_or_else(|| format!("the SQLCODE of a record with the SQLSTATE {}, which has none (fne1742952527671)", r.state))
}

/// Whether a statement is GET DIAGNOSTICS, which `Executing::odbc_diagnostics` does.
pub(super) fn is_diagnostics(text: &str) -> bool {
    let w = words(text);
    let word = |i: usize| w.get(i).map_or("", String::as_str);
    word(0) == "GET" && (word(1) == "DIAGNOSTICS" || word(1) == "CURRENT" && word(2) == "DIAGNOSTICS")
}

/// The statements of OpenESQL for which -19701 without a connection would be wrong or a guess (Visual
/// COBOL and Enterprise Developer 12.0). By its page it is wrong for:
/// - SET OPTION: its example sets LOGINTIME before CONNECT, for which LOGINTIME, APPLICATION and HOST are
///   (zao1742952516965);
/// - SET of a host variable to CURRENT CONNECTION, CURRENT DATABASE or OPTION: "If there is no current
///   open connection, host_variable is set to NONE for both
///   CURRENT CONNECTION and CURRENT DATABASE" (dvh1742952516867);
/// - GET DIAGNOSTICS, which "has no effect on the SQLCA or SQLSTATE, SQLCODE" (ykl1742952515265), so it sets
///   no SQLCODE at all ([`is_diagnostics`]).
///
/// The pages of these do not speak of a connection, and what they are about is not one which is open:
/// - SET TRACELEVEL, the reporting level of the traces (dkf1742952517148);
/// - GET HENV, the handle of the environment, not of a connection (tmr1742952515452);
/// - BIND CONNECTION, which gives OpenESQL a connection of JDBC (oyt1742952487615 of Enterprise Developer 12.0).
fn without_connection(text: &str) -> Option<Unconnected> {
    let w = words(text);
    let word = |i: usize| w.get(i).map_or("", String::as_str);
    if word(0) == "SET" && word(1) == ":" {
        // What the host variable is set to: other expressions are for the database. A name with "-" is several words,
        // and "=" may be left out before OPTION, whose option may have one after it.
        let rest: Vec<&str> = w.iter().skip(2).map(String::as_str).collect();
        let own = |rest: &[&str]| match rest {
            ["CURRENT", "CONNECTION"] => Some(Unconnected::Connection),
            ["CURRENT", "DATABASE"] => Some(Unconnected::Database),
            ["OPTION", _, ..] => Some(Unconnected::OptionOf),
            _ => None,
        };
        // After the name and, if it has one, its indicator.
        let target = text.trim_start().get(3..).and_then(|t| t.trim_start().strip_prefix(':')).unwrap_or("");
        let value = words(target.trim_start_matches(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ':')));
        let value: Vec<&str> = value.iter().map(String::as_str).skip_while(|w| *w == "=").collect();
        let after_equals = rest.iter().position(|x| *x == "=").map(|i| &rest[i + 1..]).unwrap_or_default();
        return own(&value).or_else(|| own(after_equals));
    }
    match (word(0), word(1)) {
        ("SET", "OPTION") => Some(Unconnected::SetOption),
        ("SET", "TRACELEVEL") => Some(Unconnected::TraceLevel),
        ("GET", "HENV") => Some(Unconnected::Henv),
        ("BIND", "CONNECTION") => Some(Unconnected::Bind),
        _ => None,
    }
}

/// The words of a text outside its literals and quoted names, each with where it begins.
fn bare_words(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '\'' || ch == '"' {
            for (_, c) in chars.by_ref() {
                if c == ch {
                    break;
                }
            }
        } else if ch.is_alphanumeric() || matches!(ch, '_' | '-' | '$' | '#' | '@') {
            let mut word = ch.to_string();
            while let Some(&(_, c)) = chars.peek() {
                if !(c.is_alphanumeric() || matches!(c, '_' | '-' | '$' | '#' | '@')) {
                    break;
                }
                word.push(c);
                chars.next();
            }
            out.push((i, word));
        }
    }
    out
}

/// The cursor name after `CURRENT OF` in a text, outside literals, as it is written.
fn cursor_after_current_of(text: &str) -> Option<String> {
    let w = bare_words(text);
    w.windows(3).find(|x| x[0].1.eq_ignore_ascii_case("CURRENT") && x[1].1.eq_ignore_ascii_case("OF")).map(|x| x[2].1.clone())
}

/// Whether the text of a query says FOR UPDATE (`Some(true)`), FOR READ ONLY or FOR FETCH ONLY, or
/// neither, outside literals.
fn updatability_of(query: &str) -> Option<bool> {
    let w: Vec<String> = bare_words(query).into_iter().map(|(_, w)| w.to_ascii_uppercase()).collect();
    if w.windows(2).any(|x| x[0] == "FOR" && x[1] == "UPDATE") {
        Some(true)
    } else if w.windows(3).any(|x| x[0] == "FOR" && (x[1] == "READ" || x[1] == "FETCH") && x[2] == "ONLY") {
        Some(false)
    } else {
        None
    }
}

/// The cell of a value which the driver gave, by the kind of its column, or why it is refused: a
/// number which is not one (such as NaN of PostgreSQL), a date, time or timestamp in a form which
/// the answers do not have. A binary column is its bytes. A date, time and timestamp
/// keep the digits of the fraction as the driver gives them, 1 to 9, as how many there are depends
/// on the platform (GUID-297498B4).
fn cell_of(kind: ColumnKind, v: String) -> Result<Cell, String> {
    let yet = "not supported with a database through ODBC yet";
    match kind {
        ColumnKind::Text => Ok(Cell::Value(Value::Text(v))),
        // At most 38 digits: no page of Oracle speaks for the numbers of another database.
        ColumnKind::Number | ColumnKind::Float => super::database::oracle_number(v.trim()).map(|n| Cell::Value(Value::Number(n))).ok_or_else(|| format!("{yet}: the number {v} which the driver gave")),
        ColumnKind::Date | ColumnKind::Time | ColumnKind::Timestamp => {
            let key = match kind {
                ColumnKind::Date => "date",
                ColumnKind::Time => "time",
                _ => "timestamp",
            };
            Datetime::of(key, &v).map(Cell::Datetime).ok_or_else(|| format!("{yet}: the {key} {v} which the driver gave"))
        }
        // The bytes, which the driver gives as SQL_C_BINARY, two hexadecimal digits each (`Column`).
        ColumnKind::Binary => (0..v.len() / 2)
            .map(|i| u8::from_str_radix(v.get(2 * i..2 * i + 2).unwrap_or_default(), 16))
            .collect::<Result<Vec<u8>, _>>()
            .ok()
            .filter(|_| v.len() % 2 == 0)
            .map(|b| Cell::Value(Value::Bytes(b)))
            .ok_or_else(|| format!("the binary column {v}, which is not of two hexadecimal digits for each byte, which is a defect of Cobaltite")),
    }
}

/// The option which SCROLL or OPTIMISTIC picks of those which the driver supports, and, where it
/// supports more than one, the text of the place where the point USQ079 is decided.
type Pick<T> = (T, Option<String>);

/// The scroll option of SCROLL, which "selects a scroll option, other than FORWARD, that is supported
/// by the driver" (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0), of the options of the driver
/// (SQL_SCROLL_OPTIONS): the one it has. The page does not say which one of several, the point USQ079:
/// accepted, the first of KEYSET, STATIC and DYNAMIC. None is refused.
fn scroll_option_of(options: &[Scrolling]) -> Result<Pick<Scrolling>, String> {
    let Some(first) = [Scrolling::Keyset, Scrolling::Static, Scrolling::Dynamic].into_iter().find(|o| options.contains(o)) else {
        return Err("not supported: SCROLL with a driver which has no scroll option other than FORWARD (SQL_SCROLL_OPTIONS), as the pages do not say what OpenESQL does then (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0)".into());
    };
    let several = (options.len() > 1).then(|| {
        format!(
            "not supported: SCROLL with a driver which supports {}, as SCROLL \"selects a scroll option, other than FORWARD, that is supported by the driver\", and no page says which one OpenESQL picks (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0)",
            options.iter().map(|o| o.name()).collect::<Vec<_>>().join(" and ")
        )
    });
    Ok((first, several))
}

/// The concurrency of OPTIMISTIC, "an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported
/// by the driver" (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0), of those the driver has for
/// the cursor type: as [`scroll_option_of`]; of both, OPTCC where the point USQ079 is accepted.
fn optimistic_of(options: &[Concurrent]) -> Result<Pick<Concurrent>, String> {
    let Some(first) = [Concurrent::OptCc, Concurrent::OptCcVal].into_iter().find(|o| options.contains(o)) else {
        return Err("not supported: OPTIMISTIC with a driver which has neither OPTCC nor OPTCCVAL for the cursor (SQL_..._CURSOR_ATTRIBUTES2), as the pages do not say what OpenESQL does then (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0)".into());
    };
    let several = (options.len() > 1).then(|| {
        "not supported: OPTIMISTIC with a driver which supports OPTCC and OPTCCVAL for the cursor, as OPTIMISTIC \"selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver\", and no page says which one OpenESQL picks (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0)".to_string()
    });
    Ok((first, several))
}

/// What SCROLL or OPTIMISTIC of the statement `text` takes: the only option, or, of several, the one
/// of `pick` with the warning of the point USQ079 where `decide` accepts it; else why it is refused.
fn picked<T>(pick: Result<Pick<T>, String>, text: &str, decide: impl FnOnce() -> Result<Decision<'static>, String>) -> Result<T, String> {
    let (option, several) = pick.map_err(|why| format!("{why}: {text}"))?;
    let Some(place) = several else { return Ok(option) };
    match decide() {
        Ok(Decision::Accept { notice, .. }) => {
            cobaltite_rules::unspecified::note(&notice);
            Ok(option)
        }
        decision => Err(refused_at(decision, format!("{place}: {text}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which queries of a cursor are calls of stored procedures (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0), and
    /// the host variable of the result: `:R = CALL P` (iaq1742951816041), `EXECSP :R = P` (gmc1742952483983).
    #[test]
    fn the_result_of_the_call_of_a_cursor_iaq1742951816041_gmc1742952483983() {
        for (query, is_call, result) in [
            ("CALL P(:N OUT)", true, None),
            (":R-1 = call P(:N)", true, Some("R-1")),
            (":R:I = CALL P", true, Some("R")),
            ("EXECSP P :N", true, None),
            ("execsp :R_1= P :N", true, Some("R_1")),
            ("SELECT A FROM CALLS WHERE B = :N", false, None),
            ("WITH X AS (SELECT 1 AS A) SELECT A FROM X", false, None),
        ] {
            assert_eq!((is_open_esql_call(query), result_of_call(query)), (is_call, result), "{query}");
        }
    }

    /// The SQLCODE which GET DIAGNOSTICS gives of a record goes by its SQLSTATE (fne1742952527671 of Visual COBOL 12.0); one of
    /// class IM has none, which is the point USQ092. psqlODBC gives no such record, so it is pinned here.
    #[test]
    fn sqlcode_of_a_diagnostic_record_ykl1742952515265() {
        let code = |state: &str| code_of(&Record { code: odbc::sqlcode_of(state), state: state.into(), message: None, row: None, column: None });
        assert_eq!(code("42P01"), Ok(-10000));
        assert_eq!(code("01004"), Ok(1));
        assert_eq!(code("IM006"), Err("the SQLCODE of a record with the SQLSTATE IM006, which has none (fne1742952527671)".into()));
        // ERRORMAP "also applies to GET DIAGNOSTICS" (rzl1742952189757), by the SQLCODE, which class IM does not have.
        let records = |state: &str| ["42P01", state].map(|s| Diagnostic { state: s.into(), message: "No".into(), ..Diagnostic::default() });
        assert_eq!(unmappable(&records("IM006"), false), None);
        assert_eq!(unmappable(&records("42000"), true), None);
        assert_eq!(unmappable(&records("IM006"), true), Some("the records of a statement of which one has an SQLSTATE of class IM, so no SQLCODE for ERRORMAP to look for"));
    }

    /// WHENEVER after GET DIAGNOSTICS, which leaves the SQLCODE of the statement before it (ykl1742952515265 of Visual COBOL 12.0):
    /// only the condition which that statement met is open; the others do not hold either way (WHENEVER, HRDBRHESQL12 of 11.0).
    #[test]
    fn whenever_after_get_diagnostics_hrdbrhesql12() {
        let session: Session<()> = Session { outcome: Some(SqlOutcome::Error), odbc_kept: Some("after GET DIAGNOSTICS".into()), ..Session::default() };
        assert_eq!(session.ended_if_known(SqlOutcome::NotFound), Ok(false));
        assert_eq!(session.ended_if_known(SqlOutcome::Warning), Ok(false));
        assert!(session.ended_if_known(SqlOutcome::Error).unwrap_err().ends_with("which is not known, as it is after GET DIAGNOSTICS"));
    }

    /// SCROLL and OPTIMISTIC take the one option the driver has, and refuse none (DECLARE CURSOR,
    /// vrs1742952484075 of Visual COBOL 12.0). The page does not say which one of several, the point
    /// USQ079: refused by default and at `measured`; at `unguaranteed` the first of KEYSET, STATIC and
    /// DYNAMIC, and OPTCC, with the warning of the point. psqlODBC has KEYSET and STATIC, and OPTCC only
    /// (`scrollable_cursors_through_odbc_wyi1742952484157` of cobaltite-interp), so the other cases are
    /// pinned here, not through the driver.
    #[test]
    fn scroll_and_optimistic_options_through_odbc_vrs1742952484075() {
        let levels = |level: &str| vec![("USQ079".to_string(), level.to_string())];
        let scroll = |options: &[Scrolling], levels: &[(String, String)]| picked(scroll_option_of(options), "OPEN C1", || decide_at("USQ079", levels));
        let optimistic = |options: &[Concurrent], levels: &[(String, String)]| picked(optimistic_of(options), "OPEN C1", || decide_at("USQ079", levels));
        let noticed = || cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect::<Vec<_>>();
        noticed();
        assert_eq!(scroll(&[Scrolling::Keyset], &[]), Ok(Scrolling::Keyset));
        assert_eq!(scroll(&[Scrolling::Dynamic], &[]), Ok(Scrolling::Dynamic));
        assert_eq!(optimistic(&[Concurrent::OptCc], &[]), Ok(Concurrent::OptCc));
        assert_eq!(optimistic(&[Concurrent::OptCcVal], &[]), Ok(Concurrent::OptCcVal));
        for levels in [Vec::new(), levels("measured")] {
            let e = scroll(&[Scrolling::Keyset, Scrolling::Static], &levels).unwrap_err();
            assert!(e.starts_with("not supported: SCROLL with a driver which supports KEYSET and STATIC, as SCROLL") && e.contains(": OPEN C1 (USQ079 "), "{e}");
            let e = optimistic(&[Concurrent::OptCc, Concurrent::OptCcVal], &levels).unwrap_err();
            assert!(e.starts_with("not supported: OPTIMISTIC with a driver which supports OPTCC and OPTCCVAL") && e.contains(": OPEN C1 (USQ079 "), "{e}");
        }
        assert!(noticed().is_empty());
        let accepted = levels("unguaranteed");
        assert_eq!(scroll(&[Scrolling::Keyset, Scrolling::Dynamic, Scrolling::Static], &accepted), Ok(Scrolling::Keyset));
        assert_eq!(scroll(&[Scrolling::Dynamic, Scrolling::Static], &accepted), Ok(Scrolling::Static));
        assert_eq!(optimistic(&[Concurrent::OptCc, Concurrent::OptCcVal], &accepted), Ok(Concurrent::OptCc));
        assert_eq!(noticed(), ["USQ079"]);
        // None is no point: no level accepts it.
        for levels in [Vec::new(), accepted] {
            assert!(scroll(&[], &levels).unwrap_err().starts_with("not supported: SCROLL with a driver which has no scroll option other than FORWARD"));
            assert!(optimistic(&[], &levels).unwrap_err().starts_with("not supported: OPTIMISTIC with a driver which has neither OPTCC nor OPTCCVAL"));
        }
    }

    /// What the driver gives, by the kind of its column (the table of HRDBRHESQL13 of Visual COBOL
    /// 11.0; GUID-297498B4 for the fraction of a timestamp). psqlODBC gives no date or time in
    /// another form (it gives `infinity` as 9999-12-31 23:59:59), so the refusal of one is tested
    /// here; NaN is also tested with PostgreSQL
    /// (`not_done_through_odbc_yet_hrdbrhsqlo0b` of cobaltite-interp), and binary columns too
    /// (`binary_columns_through_odbc_guid_54084bf1`).
    #[test]
    fn cells_of_the_driver_hrdbrhesql13() {
        assert!(matches!(cell_of(ColumnKind::Text, "ab".into()), Ok(Cell::Value(Value::Text(t))) if t == "ab"));
        assert!(matches!(cell_of(ColumnKind::Number, " 12.5".into()), Ok(Cell::Value(Value::Number(_)))));
        // 1/3 of Oracle has 40 digits (`oracle_value`), but no number through ODBC has more than 38.
        let third = "0.3333333333333333333333333333333333333333";
        assert_eq!(cell_of(ColumnKind::Number, third.into()).err(), Some(format!("not supported with a database through ODBC yet: the number {third} which the driver gave")));
        assert!(matches!(cell_of(ColumnKind::Number, "0.33333333333333333333333333333333333333".into()), Ok(Cell::Value(Value::Number(_)))));
        // A double as the driver gives it (`Column`).
        assert!(matches!(cell_of(ColumnKind::Float, format!("{:e}", 1.0f64 / 3.0)), Ok(Cell::Value(Value::Number(_)))));
        assert_eq!(cell_of(ColumnKind::Number, "NaN".into()).err().as_deref(), Some("not supported with a database through ODBC yet: the number NaN which the driver gave"));
        assert!(matches!(cell_of(ColumnKind::Timestamp, "2024-01-02 03:04:05.123".into()), Ok(Cell::Datetime(_))));
        assert!(matches!(cell_of(ColumnKind::Date, "2024-01-02".into()), Ok(Cell::Datetime(_))));
        assert_eq!(cell_of(ColumnKind::Date, "44-03-15 BC".into()).err().as_deref(), Some("not supported with a database through ODBC yet: the date 44-03-15 BC which the driver gave"));
        assert_eq!(cell_of(ColumnKind::Time, "25 o'clock".into()).err().as_deref(), Some("not supported with a database through ODBC yet: the time 25 o'clock which the driver gave"));
        // The bytes of a binary column (固定長バイナリ文字列, GUID-54084BF1 of Visual COBOL 11.0).
        assert!(matches!(cell_of(ColumnKind::Binary, "61FF00".into()), Ok(Cell::Value(Value::Bytes(b))) if b == [0x61, 0xFF, 0]));
        assert!(cell_of(ColumnKind::Binary, "6".into()).unwrap_err().contains("which is a defect of Cobaltite"));
    }
}
