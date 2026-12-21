//! What a database of OpenESQL through ODBC gives to a statement, made into an [`Answer`], so that
//! the rest is done as with the answers of a description of the input (input.md, "A database
//! through ODBC"). The statements which are done so far: the forms of CONNECT, COMMIT and
//! ROLLBACK, SELECT INTO, INSERT, UPDATE, DELETE and the definitions, and the cursors of a query
//! which FETCH reads forward. The others are refused.

use super::database::bound;
use super::odbc::{self, Called, Column, ColumnKind, Connect, Diagnostic, OdbcError, Param, Reset};
use super::*;
use crate::Datetime;

/// The name of the cursor of a SELECT INTO, which is not one of the program.
const SELECTED: &str = "SELECT INTO";

/// The first words of the statements which go to the server as they are written, with `?` for
/// each host variable.
const AS_WRITTEN: &[&str] = &["INSERT", "UPDATE", "DELETE", "CREATE", "DROP", "ALTER", "GRANT", "REVOKE", "TRUNCATE"];

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// What the database of `[database]` of an ODBC kind gives to a statement of OpenESQL.
    pub(super) fn from_odbc(&mut self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Answer> {
        let text = short(&s.text);
        let refuse = |why: &str| wrong(format!("not supported with a database through ODBC yet: {why}: {text}"));
        if s.oracle.is_some() {
            return wrong(format!("not supported: [database] of the description of the input is a database of OpenESQL through ODBC, and this statement is of Pro*COBOL, which needs kind = \"oracle\": {text}"));
        }
        if s.open_esql.is_none() {
            return wrong(format!("not supported: a database through ODBC is for OpenESQL: {text}"));
        }
        // A program which reads SQLERRD(1) or SQLERRD(2), "SQL server error number" and "SQL
        // server severity", is refused before it runs (`sqlca_area` of cobaltite-ir), with a
        // database as without one: no page says what of the diagnostics of ODBC they get.
        // INIT=PROT and INIT=P connect at the start, to DB with PASS (ibk1742952485065 of Visual
        // COBOL 12.0); with the database a failed one is -1, "Autoconnect failure"
        // (hqm1742952528237). Not made yet.
        if s.open_esql.is_some_and(|o| o.init) {
            return refuse("INIT=PROT or INIT=P, which connects at the start with DB and PASS");
        }
        // ALLOWNULLCHAR sends NUL in a PIC X host variable, which PostgreSQL does not take in CHAR
        // (HRDBRHSQLO04 of Visual COBOL 11.0; input.md, "A database through ODBC").
        let server = self.description.database.as_ref().map(|d| d.server);
        if server == Some(crate::Server::PostgreSql) && s.open_esql.is_some_and(|o| o.allow_null_char) {
            return wrong(format!("not supported: ALLOWNULLCHAR with kind = \"postgresql\", as PostgreSQL does not take NUL in CHAR, which ALLOWNULLCHAR sends (HRDBRHSQLO04): {text}"));
        }
        // PICXBINDING other than DEFAULT changes the spaces at the end of what a PIC X host variable
        // sends, and its SQL type; what each value binds with ODBC no page we have tells.
        if s.open_esql.is_some_and(|o| o.picx_binding_not_default) {
            return refuse("PICXBINDING other than DEFAULT, as no page we have tells with what type and spaces each value binds a PIC X host variable");
        }
        if s.at.is_some() {
            return refuse("AT");
        }
        if s.describes.is_some() || s.through.is_some() {
            return refuse("an SQLDA");
        }
        if s.rows.is_some() || s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some()) {
            return refuse("host tables");
        }
        // The host variables of the values: those of the query of a cursor for OPEN.
        let hosts: Vec<&Host<M::Place>> = match (&s.action, self.program.cursor.map(|c| &c.query)) {
            (SqlAction::Open { .. }, Some(Query::Text { uses, .. })) if s.uses.is_empty() => uses.iter().collect(),
            _ => s.uses.iter().collect(),
        };
        // "OpenESQL doesn't support using unsigned packed decimal host variables" (SQL Data Types,
        // uie1742952528511 of Visual COBOL 12.0, HRDBRHESQL13 of 11.0).
        for h in hosts.iter().copied().chain(&s.into) {
            if let HostValue::Item(p) = &h.value {
                // COMP-1 and COMP-2 would go as the decimal text of their value, which is not the
                // SQL_DOUBLE of such a host variable (SQL Data Types, uie1742952528511).
                if let Kind::Floating(_) = self.m.kind(p) {
                    return refuse(&format!("the floating-point host variable {}, which is not bound as SQL_DOUBLE yet", h.name.trim_start_matches(':')));
                }
                if let Kind::Number(n) = self.m.kind(p) {
                    if matches!(n.repr, Repr::UnsignedPacked) || matches!(n.repr, Repr::Packed) && !n.signed {
                        return wrong(format!("not supported: the unsigned packed decimal host variable {}, as \"OpenESQL doesn't support using unsigned packed decimal host variables\" (uie1742952528511 of Visual COBOL 12.0): {text}", h.name.trim_start_matches(':')));
                    }
                }
            }
        }
        let w = words(&s.text);
        let first = w.first().map_or("", String::as_str);
        if matches!(s.action, SqlAction::Execute) && first == "CONNECT" {
            return self.odbc_connect(s, values);
        }
        // "These two errors (-19701 and -19702) occur when a program refers to a connection which
        // does not exist. The most likely cause is attempting to execute an Embedded SQL statement
        // before a CONNECT has executed successfully" (SQLCODE Values, hqm1742952528237).
        if self.session.odbc.as_ref().is_none_or(|o| o.current().is_none()) {
            return self.own_code(s, -19701, "NULL connection name");
        }
        // The parameters, one for each host variable, in the order of the text.
        let params = |text: &str| -> Done<(String, Vec<Param>)> {
            let (t, names) = bound(text).or_else(wrong)?;
            let mut params = Vec::new();
            for n in &names {
                let Some(i) = hosts.iter().position(|h| h.name.trim_start_matches(':').eq_ignore_ascii_case(n)) else {
                    return wrong(format!("not supported with a database through ODBC yet: host variables which are not those of the statement: {text}"));
                };
                let value = values.get(i).and_then(|(_, v)| v.clone());
                params.push(Param { value, number: self.is_number(hosts[i]) });
            }
            Ok((odbc::with_markers(&t), params))
        };
        let key = matches!(s.action, SqlAction::Open { .. } | SqlAction::Fetch { .. } | SqlAction::Close { .. }).then(|| self.cursor_key());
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
            SqlAction::Execute if !s.into.is_empty() => {
                if first != "SELECT" {
                    return refuse("INTO other than that of SELECT INTO");
                }
                let (t, p) = params(&s.text)?;
                let db = self.session.odbc.as_mut().expect("it is opened");
                let opened = db.open(SELECTED, &t, &p);
                // One row more than it takes, to tell whether there are more.
                let mut rows = Vec::new();
                let mut fetched = Ok(Called::default());
                if opened.is_ok() {
                    for _ in 0..2 {
                        match db.fetch(SELECTED) {
                            Ok((Some(row), _)) => rows.push(row),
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
                    Ok(c) => c,
                    Err(e) => return self.called(s, Err(e), None),
                };
                let mut cells = Vec::new();
                for row in rows {
                    cells.push(self.cells(s, row)?);
                }
                let mut answer = self.called(s, Ok(called), Some(Vec::new()))?;
                match cells.len() {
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
                        cells.truncate(1);
                        answer.rows = Some(cells.into());
                    }
                }
                Ok(answer)
            }
            SqlAction::Execute if AS_WRITTEN.contains(&first) => {
                if w.windows(2).any(|x| x[0] == "CURRENT" && x[1] == "OF") {
                    return refuse("WHERE CURRENT OF");
                }
                let (t, p) = params(&s.text)?;
                let changes = ["INSERT", "UPDATE", "DELETE"].contains(&first);
                let db = self.session.odbc.as_mut().expect("it is opened");
                let called = db.execute(&t, &p);
                let mut answer = self.called(s, called.clone(), None)?;
                if let Ok(c) = called {
                    if changes {
                        answer.ending.rows = Some(c.rows.map_or(0, |n| i32::try_from(n).unwrap_or(i32::MAX)));
                    }
                }
                Ok(answer)
            }
            SqlAction::Open { .. } => {
                let c = self.cursor();
                let query = match &c.query {
                    Query::Text { text, .. } => text.clone(),
                    Query::Prepared(_) => return refuse("a cursor of a prepared statement"),
                };
                if c.scrolls {
                    return refuse("a scrollable cursor");
                }
                if words(&query).first().is_none_or(|w| w != "SELECT" && w != "WITH") {
                    return refuse("a cursor of other than a query");
                }
                let (t, p) = params(&query)?;
                let cursor = cursor.expect("it is a cursor");
                let db = self.session.odbc.as_mut().expect("it is opened");
                let called = db.open(&cursor, &t, &p);
                self.called(s, called, Some(Vec::new()))
            }
            SqlAction::Fetch { from: FetchFrom::Next, is_rowset: false, .. } => {
                let k = key.expect("it is a cursor");
                if self.session.open.get(&k).is_none_or(|o| o.ended_by.is_some()) {
                    return wrong(format!("not supported: FETCH of the cursor {}, which is not open, as the pages of OpenESQL do not give its SQLCODE: {text}", k.1));
                }
                let cursor = cursor.expect("it is a cursor");
                let db = self.session.odbc.as_mut().expect("it is opened");
                match db.fetch(&cursor) {
                    Ok((Some(row), called)) => {
                        let row = self.cells(s, row)?;
                        self.called(s, Ok(called), Some(vec![row]))
                    }
                    // "100 ... the end of the results set has been reached" (hqm1742952528237),
                    // which `answered` makes of no row.
                    Ok((None, _)) => self.called(s, Ok(Called::default()), Some(Vec::new())),
                    Err(e) => self.called(s, Err(e), None),
                }
            }
            SqlAction::Fetch { .. } => refuse("FETCH other than FETCH NEXT of one row"),
            SqlAction::Close { .. } => {
                // As with FETCH: CLOSE of a cursor which was never opened, or which COMMIT or
                // ROLLBACK closed, has no SQLCODE on the pages of OpenESQL (hqm1742952528237).
                let k = key.expect("it is a cursor");
                if self.session.open.get(&k).is_none_or(|o| o.ended_by.is_some()) {
                    return wrong(format!("not supported: CLOSE of the cursor {}, which is not open, as the pages of OpenESQL do not give its SQLCODE: {text}", k.1));
                }
                let cursor = cursor.expect("it is a cursor");
                let db = self.session.odbc.as_mut().expect("it is opened");
                db.close(&cursor);
                Ok(Answer::of_database(None, Vec::new(), Ending::default()))
            }
            _ => refuse("this statement"),
        }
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
        }
        match form {
            Connect::To { connection, name, returning } => {
                // -19707, "Duplicate connection name" (hqm1742952528237).
                if self.odbc().has(&name) {
                    return self.own_code(s, -19707, "Duplicate connection name");
                }
                let connected = self.odbc().connect(&name, &connection);
                match connected {
                    Ok((out, called)) => {
                        // RETURNING output_connection: "the connection string used to connect"
                        // (bcj1764777205979), which the driver gives back.
                        let rows = (returning && !s.into.is_empty()).then(|| vec![vec![Cell::Value(Value::Text(out))]]);
                        self.called(s, Ok(called), rows)
                    }
                    Err(OdbcError::Driver(d)) => {
                        let why = d.first().map_or("without a diagnostic record".to_string(), |d| format!("with SQLSTATE {}, {}", d.state, d.message));
                        wrong(format!(
                            "not supported: a CONNECT which the driver refused ({why}), as the pages give -10000 for an error of the driver \
                             (fne1742952527671) and -19703 \"Could not make connection\" (hqm1742952528237), and not which one a CONNECT gets: {text}"
                        ))
                    }
                    Err(OdbcError::Refused(why)) => wrong(format!("not supported: {why}: {text}")),
                }
            }
            Connect::Reset(reset) => {
                let names = match reset {
                    Reset::Current => self.odbc().current().into_iter().collect(),
                    Reset::Default => Some("DEFAULT".to_string()).filter(|n| self.odbc().has(n)).into_iter().collect(),
                    Reset::All => self.odbc().names(),
                };
                // -19702, "Attempt to close non-existent connection" (hqm1742952528237).
                if names.is_empty() {
                    return self.own_code(s, -19702, "Attempt to close non-existent connection");
                }
                let mut last = Ok(Called::default());
                for n in names {
                    last = self.odbc().disconnect(&n);
                    if last.is_err() {
                        break;
                    }
                }
                self.called(s, last, None)
            }
        }
    }

    /// The driver manager, which `from_odbc` opened.
    fn odbc(&mut self) -> &mut dyn odbc::Odbc {
        self.session.odbc.as_deref_mut().expect("it is opened")
    }

    /// An error of OpenESQL itself, whose page gives no SQLSTATE (SQLCODE Values,
    /// hqm1742952528237).
    fn own_code(&self, s: &Sql<M::Place>, code: i32, message: &str) -> Done<Answer> {
        if self.program.uses.state {
            return wrong(format!("not supported: SQLSTATE after SQLCODE {code}, \"{message}\", for which the page gives no SQLSTATE (hqm1742952528237 of the messages of Visual COBOL 12.0): {}", short(&s.text)));
        }
        Ok(Answer::of_database(None, Vec::new(), Ending { code, message: Some(message.into()), ..Ending::default() }))
    }

    /// The answer of what a call gave: SQLCODE and SQLSTATE of its diagnostic records, with `rows`.
    fn called(&self, s: &Sql<M::Place>, called: Result<Called, OdbcError>, rows: Option<Vec<Vec<Cell>>>) -> Done<Answer> {
        let text = short(&s.text);
        let ending = |d: &Diagnostic, code: i32| Ending { code, state: Some(d.state.clone()), message: Some(d.message.clone()), ..Ending::default() };
        let im = |d: &Diagnostic| {
            wrong(format!("not supported: SQLSTATE {} of class IM, \"specific to warnings and errors that derive from the implementation of ODBC itself\", for which no page gives the SQLCODE (fne1742952527671): {}: {text}", d.state, d.message))
        };
        match called {
            Err(OdbcError::Refused(why)) => wrong(format!("not supported: {why}: {text}")),
            Err(OdbcError::Driver(records)) => {
                let Some(d) = records.first() else {
                    // "Unable to retrieve ODBC error: An ODBC error occurred, but no more details are
                    // available" (hqm1742952528237), with no SQLSTATE.
                    return self.own_code(s, -10000, "Unable to retrieve ODBC error");
                };
                match odbc::sqlcode_of(&d.state) {
                    None => im(d),
                    Some(code) if code < 0 => Ok(Answer::of_database(None, Vec::new(), ending(d, code))),
                    Some(_) => wrong(format!("not supported: an error of the driver with SQLSTATE {}, which is not of an error (fne1742952527671): {text}", d.state)),
                }
            }
            Ok(c) if c.no_data && rows.is_none() => {
                // "Data matching the query was not found or the end of the results set has been
                // reached. No rows were processed" (hqm1742952528237): a searched UPDATE or DELETE
                // of no row.
                Ok(Answer::of_database(None, Vec::new(), Ending { code: 100, state: Some("02000".into()), rows: Some(0), ..Ending::default() }))
            }
            Ok(c) => {
                let warning = c.warnings.iter().find(|d| d.state.get(..2) != Some("00"));
                let ending = match warning {
                    None => Ending::default(),
                    Some(d) => match odbc::sqlcode_of(&d.state) {
                        None => return im(d),
                        Some(1) => ending(d, 1),
                        Some(_) => return wrong(format!("not supported: SQL_SUCCESS_WITH_INFO of the driver with SQLSTATE {}, which is not of a warning (fne1742952527671): {text}", d.state)),
                    },
                };
                Ok(Answer::of_database(rows, Vec::new(), ending))
            }
        }
    }

    /// The cells of a row, by the kinds of its columns.
    fn cells(&self, s: &Sql<M::Place>, row: Vec<Column>) -> Done<Vec<Cell>> {
        let text = short(&s.text);
        let mut out = Vec::new();
        for c in row {
            let Some(v) = c.value else {
                out.push(Cell::Null);
                continue;
            };
            let cell = match c.kind {
                ColumnKind::Text => Cell::Value(Value::Text(v)),
                ColumnKind::Number => match super::database::oracle_number(v.trim()) {
                    Some(n) => Cell::Value(Value::Number(n)),
                    None => return wrong(format!("not supported with a database through ODBC yet: the number {v} which the driver gave: {text}")),
                },
                ColumnKind::Date => match Datetime::date_of(&v) {
                    Some(date) => Cell::Datetime(Datetime { date: Some(date), time: None, fraction: None }),
                    None => return wrong(format!("not supported with a database through ODBC yet: the date {v} which the driver gave: {text}")),
                },
                ColumnKind::Time => match Datetime::time_of(&v) {
                    Some(time) => Cell::Datetime(Datetime { date: None, time: Some(time), fraction: None }),
                    None => return wrong(format!("not supported with a database through ODBC yet: the time {v} which the driver gave: {text}")),
                },
                ColumnKind::Timestamp => {
                    let (date, time) = v.split_once(' ').unwrap_or((&v, ""));
                    let (time, fraction) = time.split_once('.').map_or((time, None), |(t, f)| (t, Some(f.to_string())));
                    match (Datetime::date_of(date), Datetime::time_of(time)) {
                        (Some(date), Some(time)) => Cell::Datetime(Datetime { date: Some(date), time: Some(time), fraction }),
                        _ => return wrong(format!("not supported with a database through ODBC yet: the timestamp {v} which the driver gave: {text}")),
                    }
                }
                ColumnKind::Binary => return wrong(format!("not supported with a database through ODBC yet: a binary column: {text}")),
            };
            out.push(cell);
        }
        Ok(out)
    }
}
