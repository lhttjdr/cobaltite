//! What a [`Database`] gives to a statement of Pro*COBOL, made into an [`Answer`], so that the
//! rest is done as with the answers of a description of the input: one for each statement, and
//! for each FETCH the rows which it fetched.

use super::interpreted::Answers;
use super::database::{Answered, Failed};

use super::database::{parsed_dynamic, bound, bound_dynamic, host_name_end, literal_end, makes_subprogram, national_chars, national_text, state_of_ora, Bind, BindKind, Bound, Chars, Columns, Database, Described, LobDone, LobInto, LobKind, LobOp, LobType, Parameters, Returning, Scroll, TableKind, Texts};
use super::*;
use crate::ItemName;

/// The name of the cursor of a SELECT INTO, which is not one of the program.
const SELECTED: &str = "SELECT INTO";
/// That of a query which EXECUTE or EXECUTE IMMEDIATE executes.
const EXECUTED_QUERY: &str = "EXECUTE of a query";

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// ORA-01012, if the program is not logged on to the database of the statement (`Executing::not_parsed`); `None` too
    /// where the answers of the description stand for the database.
    pub(super) fn not_connected(&mut self) -> Done<Option<Ending>> {
        if !self.description.database.as_ref().is_some_and(|d| !d.server.is_odbc() && d.connect.is_some()) {
            return Ok(None);
        }
        if self.session.database.is_none() {
            self.session.database = Some(database::open(self.description).or_else(wrong)?);
        }
        let context = self.context.map_or(String::new(), |c| c.to_string());
        let connection = format!("{context}@{}", self.at.as_ref().map_or("", |(_, name)| name));
        let db = self.session.database.as_mut().expect("it is opened");
        db.at(&connection);
        match db.connected() {
            Ok(()) => Ok(None),
            Err(Failed::Refused(why)) => wrong(why),
            Err(Failed::Database { code, .. }) => {
                Ok(Some(Ending { code: -code, state: Some(state_of_ora(code).into()), message: Some(NOT_LOGGED_ON.into()), ..Ending::default() }))
            }
        }
    }

    /// What the database of `[database]` gives to a statement.
    pub(super) fn from_database(&mut self, s: &Sql<M::Place>, other: Option<&str>, codes: &Codes, values: &[(String, Option<HostSent>)]) -> Done<Answer> {
        let text = short(&s.text);
        let refuse = |why: &str| wrong(format!("not supported with a database yet: {why}: {text}"));
        if self.description.database.as_ref().is_some_and(|d| d.server.is_odbc()) {
            return self.from_odbc(s, other, &texts_of(values));
        }
        // Oracle through ODBC is not in scope: Oracle has Pro*COBOL (input.md, "A database through ODBC").
        if s.open_esql.is_some() {
            return wrong(format!("not supported: OpenESQL with kind = \"oracle\" of [database], as Oracle through ODBC is not in scope: Oracle has Pro*COBOL: {text}"));
        }
        if s.oracle.is_none() {
            return refuse("a database is only for Pro*COBOL");
        }
        // The host variable of AT has the name of the connection, and is no bind variable: the value
        // which it has is last (see `answered`).
        let at_host = match &s.action {
            SqlAction::Open { .. } => self.program.cursor.and_then(|c| c.at.as_ref()),
            _ => s.at.as_ref(),
        };
        let values = match at_host {
            Some(SqlText::Host(_)) => &values[..values.len().saturating_sub(1)],
            _ => values,
        };
        // The SQLDA of Db2 is not of Pro*COBOL.
        if s.describes.is_some() || s.through.is_some() {
            return refuse("an SQLDA of Db2");
        }
        // The descriptors of ANSI dynamic SQL and the SQLDA of Oracle dynamic SQL Method 4.
        let described = [s.describes_ansi.is_some(), s.using_ansi.is_some(), s.into_ansi.is_some(), s.describes_oracle.is_some(), s.using_oracle.is_some(), s.into_oracle.is_some()];
        let by_descriptor = described.into_iter().any(|x| x);
        // FOR n with a descriptor of ANSI dynamic SQL or an SQLDA: n elements of each value, for a
        // batch of rows of EXECUTE and FETCH (Pro*COBOL Programmer's Guide 10.2, "Using Tables for
        // Bulk Operations", 10-7; "Using Host Tables with Method 4", 11-33).
        let descriptor_n = match by_descriptor && s.rows.is_some() {
            true => Some(self.row_count(s, None)? as usize),
            false => None,
        };
        // The INTO descriptor of EXECUTE is for RETURNING (10-17; `Executing::returning_into`).
        let is_returning = s.into_ansi.is_some() && matches!(s.action, SqlAction::ExecutePrepared { .. });
        if (s.into_ansi.is_some() || s.into_oracle.is_some()) && !matches!(s.action, SqlAction::Fetch { .. }) && !is_returning {
            return refuse("INTO a descriptor or an SQLDA other than that of FETCH and of RETURNING");
        }
        // With TYPE_CODE=ANSI the code of a column is that of ANSI "when ANSI type exists"
        // (Pro*COBOL Programmer's Guide 10.2, Table 10-3 on 10-9; Table 10-1 on 10-3, Table 10-4
        // on 10-12), but no guide tells which one a NUMBER, a CHAR or a DATE column gets (the
        // guides of 10.2 to 26; Pro*C/C++ Programmer's Guide 19c, 14.2, 14.4, 14.5.3).
        if s.describes_ansi.as_ref().is_some_and(|(_, is_input)| !is_input) && s.oracle.is_some_and(|o| o.type_code_ansi) {
            return refuse("DESCRIBE OUTPUT with TYPE_CODE=ANSI, as no guide tells which ANSI code a NUMBER, a CHAR or a DATE column gets (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-9, 10-12)");
        }
        // Cursor variables, of SQL-CURSOR, which a block of PL/SQL opens (G 6-23, 6-24) and FETCH
        // and CLOSE take (6-25); "Cursor variables are not supported in dynamic SQL" (6-27).
        let is_variable = |h: &Host<M::Place>| h.handle == Some(HandleKind::Cursor);
        // A universal ROWID, of SQL-ROWID, is its text, which the database gives for a ROWID and
        // converts back where it wants one, as for a character host variable of a ROWID (G 4-25,
        // 4-26; Table 4-7 on 4-14, note 6). A runtime context is in no statement here, as the IR
        // refuses it (Table 4-6 on 4-12). A locator of a LOB is a LOB of the database which the
        // statements of LOBs work on (13-5, 13-8): SELECT INTO and FETCH get them, and a
        // statement sends them as the locators which they are (`BindKind::Locator`); not yet
        // CALL, a block or RETURNING into one.
        let is_lob = |h: &Host<M::Place>| h.handle.is_some_and(|k| k.is_lob());
        // Tables of locators are host tables as any other (7-5, 7-10), whose elements ALLOCATE
        // gives as far as FOR says (13-6).
        let returns_into = matches!(s.action, SqlAction::Execute)
            && !s.into.is_empty()
            && words(&s.text).iter().any(|w| w == "RETURNING" || w == "RETURN");
        let selects = matches!(s.action, SqlAction::Execute) && words(&s.text).first().is_some_and(|w| w == "SELECT");
        let puts = selects
            || matches!(s.action, SqlAction::Fetch { is_rowset: false, .. })
            || returns_into && s.rows.is_none() && s.into.iter().all(|h| h.occurs.is_none());
        if s.into.iter().any(is_lob) && !puts {
            return refuse("locators of LOBs into which other than SELECT INTO, FETCH or RETURNING without host tables puts them");
        }
        // The handles of the locators of each column of INTO: one for a scalar, and one for each
        // element of a table.
        let mut lob_into: Vec<Option<LobInto>> = Vec::new();
        if s.into.iter().any(is_lob) {
            for h in &s.into {
                lob_into.push(match h.handle.and_then(lob_kind) {
                    Some(kind) => {
                        let handles = match h.occurs {
                            None => vec![self.handle_of(h)?],
                            Some(n) => (1..=n).map(|i| self.handle_of(&h.occurrence(i))).collect::<Done<Vec<u64>>>()?,
                        };
                        Some(LobInto { handles, kind })
                    }
                    None => None,
                });
            }
        }
        // A block of PL/SQL, or CALL of a procedure, opens them.
        if s.uses.iter().chain(&s.into).any(is_variable) && !matches!(s.action, SqlAction::Call | SqlAction::FetchVariable { .. } | SqlAction::CloseVariable { .. }) {
            return wrong(format!("not supported: a cursor variable other than in a block of PL/SQL, CALL, FETCH and CLOSE, as only a block or a procedure opens one and \"cursor variables are not supported in dynamic SQL\" (Pro*COBOL Programmer's Guide 10.2, 6-23, 6-27): {text}"));
        }
        if s.into.iter().any(is_variable) {
            return refuse("CALL ... INTO a cursor variable");
        }
        // The cursor of the database for each cursor variable of a block, which is not open: an
        // open one would be passed IN as well, which is not done yet.
        let mut variables = HashMap::new();
        for h in s.uses.iter().filter(|h| is_variable(h) && matches!(s.action, SqlAction::Call)) {
            let handle = self.cursor_handle(s, h)?;
            if self.session.variables.get(&handle).is_some_and(|o| o.ended_by.is_none()) {
                return refuse(&format!("a block given the cursor variable {}, which is open, as it would be passed IN as well (G 6-23)", h.name));
            }
            variables.insert(h.name.clone(), variable_cursor(handle));
        }
        // The cursor of FETCH and CLOSE of a cursor variable.
        let variable = match &s.action {
            SqlAction::FetchVariable { host } | SqlAction::CloseVariable { host } => Some(variable_cursor(self.cursor_handle(s, host)?)),
            _ => None,
        };
        // The block which opened a cursor variable defined its columns before the program fetched.
        // Its first FETCH defines those which it puts into PIC N in the national character set
        // (`Database::nationals`), as OPEN does for a cursor (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL
        // Developer's Guide 26, 14.8.5): `defines` with the handle. A later FETCH which puts a column
        // otherwise is refused as for a cursor, before anything is fetched: into a host variable which
        // takes the bytes of NLS_LANG one which is national now, and into PIC N one which is not,
        // whose CHAR data comes in the set of NLS_LANG, where that lacks characters of the database.
        // The same for those which it puts into RAW host variables, whose RAW columns it defines as
        // bytes: a later FETCH which puts a column otherwise is refused, either way, as a RAW comes
        // into a character host variable as hexadecimal characters, and into a RAW one as its bytes
        // (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31).
        let mut defines = None;
        if let SqlAction::FetchVariable { host } = &s.action {
            let handle = self.cursor_handle(s, host)?;
            let nationals: Vec<bool> = s.into.iter().map(|h| self.is_national(h)).collect();
            let raws: Vec<bool> = s.into.iter().map(is_raw).collect();
            // One which is not open has no columns: its FETCH tells that.
            match self.session.variables.get(&handle).map(|o| o.nationals.clone()) {
                None => {}
                Some(None) => defines = Some((handle, nationals, raws)),
                Some(Some((defined, defined_raws))) => {
                    for (i, h) in s.into.iter().enumerate() {
                        let raw = defined_raws.get(i) == Some(&true);
                        if raw != raws[i] {
                            return refuse(&raws_differ(&h.name, i + 1, raw, "a cursor variable which its first FETCH puts", "defined"));
                        }
                        let national = defined.get(i) == Some(&true);
                        if national && !nationals[i] && self.takes_bytes(h) {
                            return refuse(&format!(
                                "{}, which takes the bytes of the character set of NLS_LANG, gets the column {} of a cursor variable which its first FETCH puts into a PIC N host variable, \
                                 so that it is defined in the national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)",
                                h.name,
                                i + 1
                            ));
                        }
                        if !national && nationals[i] && self.exact() {
                            if let Err(why) = self.national_lossless(&h.name)? {
                                return wrong(format!("{why}: {text}"));
                            }
                        }
                    }
                }
            }
        }
        // Host tables: those of FETCH, which gets as many rows as they have, are done (G 7-5, 7-6).
        let fetches_tables = matches!(s.action, SqlAction::Fetch { is_rowset: false, .. } | SqlAction::FetchVariable { .. })
            && s.uses.iter().all(|h| h.occurs.is_none())
            && !s.into.is_empty()
            && s.into.iter().all(|h| h.occurs.is_some());
        // Those of SELECT INTO, which gets as many rows as they have (7-5), of INSERT, UPDATE,
        // DELETE and MERGE, which are executed once for all their elements (7-9 to 7-12), and of
        // blocks of PL/SQL, which bind them to PL/SQL tables (6-10 to 6-13).
        let has_tables = descriptor_n.is_none() && s.rows.is_some() || s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some());
        let dml = |t: &str| words(t).first().is_some_and(|w| ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&w.as_str()));
        let selects_tables = matches!(s.action, SqlAction::Execute)
            && !s.into.is_empty()
            && s.into.iter().all(|h| h.occurs.is_some())
            && s.uses.iter().all(|h| h.occurs.is_none())
            && words(&s.text).first().is_some_and(|w| w == "SELECT");
        let changes_tables = s.into.is_empty()
            && match &s.action {
                SqlAction::Execute => dml(without_for(&s.text)),
                SqlAction::ExecutePrepared { .. } => other.is_some_and(dml),
                _ => false,
            };
        // FOR n of a descriptor is for EXECUTE, OPEN and FETCH (10-7, 11-33). EXECUTE of INSERT,
        // UPDATE, DELETE or MERGE is executed once for each element, as with host tables (7-9 to
        // 7-12); FETCH gets n rows. What n values for each bind variable of a query mean, no guide
        // tells: FOR is not allowed in a SELECT, as "its meaning is unclear" (7-13), and of OPEN the
        // guides tell only the size (10-7).
        if let Some(n) = descriptor_n.filter(|&n| n > 1) {
            match &s.action {
                SqlAction::ExecutePrepared { .. } if changes_tables => {}
                SqlAction::Fetch { .. } if !self.program.cursor.is_some_and(|c| c.scrolls) => {}
                SqlAction::Open { .. } => {
                    return refuse(&format!("FOR {n} OPEN with a descriptor or an SQLDA, which gives each bind variable of the query {n} values: what the query does with them no guide tells, as FOR in a SELECT is not allowed because \"its meaning is unclear\" (Pro*COBOL Programmer's Guide 10.2, 7-13, 10-7)"));
                }
                SqlAction::Fetch { .. } => return refuse("FOR with a descriptor or an SQLDA in a FETCH of a scrollable cursor"),
                _ => return refuse("FOR with a descriptor or an SQLDA for a statement other than EXECUTE of INSERT, UPDATE, DELETE or MERGE, OPEN or FETCH"),
            }
        }
        // A block of PL/SQL: CALL, EXECUTE of one, or dynamic SQL which executes one.
        let call_text = match &s.action {
            SqlAction::Call => Some(match words(&s.text).first().map(String::as_str) {
                Some("EXECUTE") => s.sent().splitn(2, ' ').nth(1).unwrap_or_default().to_string(),
                _ => s.sent().to_string(),
            }),
            _ => None,
        };
        let block = call_text.as_deref().is_some_and(is_plsql_block)
            || matches!(s.action, SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. }) && other.is_some_and(is_plsql_block);
        // Dynamic SQL binds host tables to PL/SQL tables only with ARRAYLEN ... EXECUTE; without
        // it "the PL/SQL block will be executed multiple times, with the actual number determined
        // by the minimum dimension of ARRAYLEN used", and "the host array cannot be bound to a
        // PL/SQL table" (6-13): once for each element, as many times as the smallest table has,
        // or ARRAYLEN says (see `row_count`). The IR takes care that then no host table has
        // ARRAYLEN ... EXECUTE.
        let dynamic_block = matches!(s.action, SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. });
        let repeated = block && has_tables && dynamic_block && s.uses.iter().any(|h| h.occurs.is_some() && !h.arraylen.as_ref().is_some_and(|a| a.execute));
        let block_tables = block && has_tables && !repeated;
        if has_tables && !fetches_tables && !selects_tables && !changes_tables && !block_tables && !repeated {
            let call = dynamic_block && other.is_some_and(is_call);
            let write = if call { "; for a CALL write the block BEGIN ...; END; in its place" } else { "" };
            return refuse(&format!("host tables other than those of FETCH, SELECT INTO, INSERT, UPDATE, DELETE, MERGE and blocks of PL/SQL{write}"));
        }
        // The rows of INSERT, UPDATE, DELETE and MERGE with tables: as many as `answered` took the
        // values of, one for each element; a scalar is the same in each (7-10).
        // With FOR n of a descriptor, n rows, from the n elements of each value (10-7, 11-33).
        let table_rows = match (changes_tables && has_tables, descriptor_n) {
            (true, _) => Some(self.row_count(s, None)? as usize),
            (false, Some(n)) if changes_tables && n > 1 => Some(n),
            _ => None,
        };
        // How many times a block of dynamic SQL without ARRAYLEN ... EXECUTE is executed (6-13).
        let repeated_rows = match repeated {
            true => Some(self.row_count(s, None)? as usize),
            false => None,
        };
        // How many rows SELECT INTO tables can take: the smallest table (7-5, 7-7).
        let select_rows = match selects_tables {
            true => Some(self.row_count(s, None)? as usize),
            false => None,
        };
        // The elements of each host table of a block of PL/SQL: all those of the shortest table,
        // or the dimension of ARRAYLEN (6-11, 6-12).
        let block_rows = match block_tables {
            true => Some(self.row_count(s, None)? as usize),
            false => None,
        };
        // EXEC SQL VAR: what INTO gets goes through the external datatype as with an answer
        // (G 4-34 to 4-38). What is sent is its text or its number, which is what the database
        // takes of the characters and numbers of DISPLAY, DECIMAL and the others, and of the
        // bytes of NUMBER and VARNUM, which are a number (4-7, 4-8); RAW, LONG RAW, VARRAW and
        // LONG VARRAW as the hexadecimal characters of their bytes, which the database makes the
        // same RAW where it wants one, and the same characters where it wants characters (SQL
        // Language Reference 23, "Implicit Data Conversion", RAW and character data); ROWID as the
        // text of the ROWID which it holds (see `host_value`); DATE and BOOLEAN as a DATE and a
        // BOOLEAN of the database (`BindKind`), from the 7 bytes of DATE (4-4) and the value of
        // BOOLEAN (Pro*COBOL Programmer's Guide 23, 4.1.2.24). A host table of them in a block of
        // PL/SQL would be bound to a PL/SQL table of characters, which is not done.
        let dated = |h: &Host<M::Place>| h.external.as_ref().is_some_and(|e| matches!(e.kind, ExternalType::Date | ExternalType::Boolean));
        if block_tables && s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some() && dated(h)) {
            return refuse("a host table of EXEC SQL VAR DATE or BOOLEAN in a block of PL/SQL");
        }
        // A table of locators in a block would be a PL/SQL table of LOBs, of which Table 6-1 (6-11)
        // tells nothing.
        if block_tables && s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some() && is_lob(h)) {
            return refuse("a host table of locators of LOBs in a block of PL/SQL, as Table 6-1 of the Pro*COBOL Programmer's Guide 10.2 (6-11) has no PL/SQL table of LOBs");
        }
        // A host table of RAW, VARRAW and LONG VARRAW is a PL/SQL table of RAW (T0656). LONG RAW is no row of
        // Table 6-1, nor of Table 7-1 of the Pro*C/C++ Programmer's Guide 19c (tests/oracle-refused/raw-table-block.cbl).
        let is_long_raw = |h: &Host<M::Place>| h.external.as_ref().is_some_and(|e| matches!(e.kind, ExternalType::LongRaw));
        if block_tables && s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some() && is_long_raw(h)) {
            return refuse("a host table of EXEC SQL VAR LONG RAW in a block of PL/SQL, as Table 6-1 of the Pro*COBOL Programmer's Guide 10.2 (6-11) has host tables of RAW, VARRAW and LONG VARRAW, but none of LONG RAW");
        }
        if self.session.database.is_none() {
            // Only statements of `[database]` come here (`to_the_database`).
            self.session.database = Some(database::open(self.description).or_else(wrong)?);
        }
        // The host variables of the values, for whether they are numbers.
        let hosts: Vec<&Host<M::Place>> = match (&s.action, self.program.cursor.map(|c| &c.query)) {
            (SqlAction::Open { .. }, Some(Query::Text { uses, .. })) if s.uses.is_empty() => uses.iter().collect(),
            _ => s.uses.iter().collect(),
        };
        // The binds of each host variable: one value for a scalar, and for a host table one for
        // each element which is used (7-5, 7-10, 6-11).
        let table_n = table_rows.or(repeated_rows).or(block_rows);
        // The values of USING DESCRIPTOR and of an SQLDA, which `answered` took from it, one for
        // each bind variable of the statement (10-18, 11-6).
        let kinds_given = match (&s.using_ansi, &s.using_oracle) {
            (Some(d), _) => Some(self.ansi_kinds(s.oracle.unwrap_or_default(), d)?),
            (_, Some(d)) => Some(self.oracle_kinds(d)?),
            _ => None,
        };
        if kinds_given.is_some() && block {
            return refuse("a block of PL/SQL with a descriptor or an SQLDA");
        }
        // The texts go to the database as the bytes of the host variables, in the character set
        // of NLS_LANG, in which the connection is made (Pro*COBOL Programmer's Guide 12.2, 4-33,
        // 4-34; GUID-372A5104). Those of PIC N go as national texts, an NVARCHAR2 of the
        // AL16UTF16 which the item holds, as CHARSET_PICN=NCHAR_CHARSET, the default, converts the
        // PIC N bind buffer according to the National Character Set of the server (Pro*COBOL
        // Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2 on 4-34).
        let texts = Texts::of(self.description);
        // What comes back: bytes, with a connection in the character set of NLS_LANG (see `Back`).
        let back = Back { texts, bytes: self.exact() };
        // The value of a bind of `kind`. A PIC N item is a national text: it is a host variable of
        // its own (its kind is `National`), as a descriptor refuses it as DATA for every TYPE
        // (`ansi_external`) and the SQLDA of Method 4 has no PIC N buffers.
        let bind_of = |v: Option<&HostSent>, kind: BindKind, declared: u32| -> Done<Bind> {
            let Some(v) = v else { return Ok(Bind { value: None, kind, declared }) };
            match &v.bytes {
                _ if v.national => Ok(Bind { value: Some(national_chars(&v.text)), kind: BindKind::National, declared: 0 }),
                Some(b) => Ok(Bind { value: Some(b.clone()), kind, declared }),
                None if v.text.is_ascii() => Ok(Bind { value: Some(Chars::from(v.text.as_str())), kind, declared }),
                // Only the text of a LOB of the answers is no bytes of an item, which no database gets.
                None => wrong(format!("not supported with a database: a text which is not the bytes of a host variable: {text}")),
            }
        };
        let columns: Vec<Vec<Bind>> = if let Some(kinds) = &kinds_given {
            // With FOR n, n values of each item, one after the other (`ansi_values`,
            // `oracle_values`): the n elements of a column, as those of a host table.
            let n = descriptor_n.unwrap_or(1);
            if kinds.len() * n != values.len() {
                return refuse("a descriptor whose items are not one for one with their values");
            }
            values
                .chunks(n)
                .zip(kinds)
                .map(|(elements, &kind)| elements.iter().map(|(_, v)| bind_of(v.as_ref(), kind, 0)).collect::<Done<Vec<Bind>>>())
                .collect::<Done<_>>()?
        } else {
            let each = |h: &Host<M::Place>| if table_n.is_some() && h.occurs.is_some() { table_n.expect("it has tables") } else { 1 };
            if hosts.iter().map(|h| each(h)).sum::<usize>() != values.len() {
                return refuse("host variables which are not one for one with their values");
            }
            let mut at = 0;
            let mut columns = Vec::new();
            for h in &hosts {
                let k = each(h);
                // A locator of a LOB is sent as the locator which it is: the handle of its LOB of
                // the database, which the database keeps (13-5, 13-8).
                if is_lob(h) {
                    let kind = BindKind::Locator(lob_type(h.handle.expect("it is a locator of a LOB")));
                    // Of a table, the locator of each element which is used (7-10).
                    let mut column = Vec::new();
                    for j in 0..k {
                        let one = if h.occurs.is_some() && table_n.is_some() { h.occurrence(j as u64 + 1) } else { (*h).clone() };
                        column.push(Bind { value: Some(Chars::from(self.handle_of(&one)?.to_string())), kind, declared: 0 });
                    }
                    columns.push(column);
                    at += k;
                    continue;
                }
                // EXEC SQL VAR DATE and BOOLEAN are sent as such: the text of `host_value`. A PIC N
                // item, which has no VAR (4-34), is a national text, NULL too.
                let national = h.external.is_none() && matches!(&h.value, HostValue::Item(p) if self.m.kind(p).is_national());
                // A PIC X item with PICX=CHARF, and EXEC SQL VAR CHARF, are a CHAR (`char_kind`).
                // EXEC SQL VAR RAW, LONG RAW, VARRAW and LONG VARRAW are sent as a RAW, of their
                // bytes, which Oracle takes with no conversion (Pro*COBOL Programmer's Guide 10.2,
                // Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22), and not as characters.
                let kind = match (self.char_kind(h)?, h.external.as_ref().map(|e| e.kind)) {
                    _ if national => BindKind::National,
                    (_, Some(e)) if e.is_raw() => BindKind::Raw,
                    (Some(c), _) => c,
                    (None, Some(ExternalType::Date)) => BindKind::Date,
                    (None, Some(ExternalType::Boolean)) => BindKind::Boolean,
                    (None, Some(ExternalType::Number | ExternalType::Varnum)) => BindKind::Number,
                    (None, _) => BindKind::of_number(self.is_number(h)),
                };
                // A VARCHAR has the length which its length field has before the block (6-1, 6-2, 6-8).
                let varchar = matches!(h.value, HostValue::Varying { .. }) || h.external.as_ref().is_some_and(|e| e.kind.varying().is_some());
                let declared = if kind == BindKind::Text && !varchar { self.declared(h)? } else { 0 };
                let mut column = Vec::new();
                for (j, (_, v)) in values[at..at + k].iter().enumerate() {
                    let bind = match (&h.external, v) {
                        (Some(e), Some(_)) if e.kind.is_raw() => {
                            let one = if k > 1 { h.occurrence(j as u64 + 1) } else { (*h).clone() };
                            let (data, most) = self.external_data(&one, e)?;
                            // The most of its data, where it has a length field (`short_raw`).
                            let declared = if varchar { most as u32 } else { 0 };
                            Bind { value: Some(Chars::from(data.iter().map(|b| format!("{b:02X}")).collect::<String>())), kind, declared }
                        }
                        _ => bind_of(v.as_ref(), kind, declared)?,
                    };
                    column.push(bind);
                }
                columns.push(column);
                at += k;
            }
            columns
        };
        let binds: Vec<Bind> = columns.iter().map(|c| c[0].clone()).collect();
        // The type of each host table of a block (6-11, Table 6-1): a PIC X one is CHARF, or
        // VARCHAR2 with PICX=VARCHAR2; with EXEC SQL VAR VARCHAR2, STRING, VARCHAR and LONG VARCHAR, and a VARCHAR, it is
        // VARCHAR2 too, whatever PICX is (Developer's Guide 26, 6.6, Table 6-1).
        let varchar2 = s.oracle.is_some_and(|o| o.picx == Picx::Varchar2);
        // A CHARF one is a CHAR of the bytes of its element (`BindKind::Char`): "Oracle reads the
        // number of bytes specified for the input host variable" (Pro*COBOL Programmer's Guide 19c,
        // 4.1.2.2 GUID-C6E97CC3), "this can only be mapped to PL/SQL tables of type CHAR" (6.6
        // GUID-F737A34F; T0387). CHARZ and LONG are a table of CHAR too (Table 6-1), of 2000 characters or 32767 bytes.
        let as_varchar2 = |h: &Host<M::Place>| match h.external.as_ref().map(|e| e.kind) {
            None => matches!(h.value, HostValue::Varying { .. }),
            Some(e) => matches!(e, ExternalType::String | ExternalType::Varchar | ExternalType::LongVarchar),
        };
        let kinds: Vec<TableKind> = hosts
            .iter()
            .enumerate()
            .map(|(i, h)| match () {
                _ if is_raw(h) => TableKind::Raw,
                _ if self.is_number(h) => TableKind::Number,
                _ if varchar2 || h.external.as_ref().is_some_and(|e| matches!(e.kind, ExternalType::Varchar2)) => TableKind::Varchar2,
                _ if as_varchar2(h) => TableKind::Varchar2,
                _ => match columns.get(i).and_then(|c| c.first()).map(|b| b.kind) {
                    Some(BindKind::Char(n)) => TableKind::Charf(n),
                    _ => TableKind::Char,
                },
            })
            .collect();
        // A host table of PIC N is CHARF (12.2, Table 4-6 on 4-12), which Table 6-1 passes to a
        // PL/SQL table of CHAR, but with CHARSET_PICN=NCHAR_CHARSET its elements are national
        // texts (26, 14.8.5), and a PL/SQL table of national texts is not bound yet.
        if block_rows.is_some() && hosts.iter().zip(&columns).any(|(h, c)| h.occurs.is_some() && c.iter().any(|b| b.kind == BindKind::National)) {
            return refuse("a host table of PIC N in a block of PL/SQL, whose elements go as national texts (Pro*COBOL Developer's Guide 26, 14.8.5), as a PL/SQL table of them is not bound yet");
        }
        // For INSERT, UPDATE, DELETE and MERGE with tables, and a block executed once for each
        // element, one row of binds for each element.
        let rows_of_binds: Vec<Vec<Bind>> = match table_rows.or(repeated_rows) {
            Some(n) => (0..n).map(|r| columns.iter().map(|c| c[if c.len() == 1 { 0 } else { r }].clone()).collect()).collect(),
            None => Vec::new(),
        };
        // The text for the database, and for each of its bind variables which host variable it is.
        // Those of a static statement go by their names; those of dynamic SQL by their places, one
        // for each host variable of USING.
        let is_dynamic = matches!(s.action, SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. })
            || matches!(s.action, SqlAction::Open { .. }) && self.program.cursor.is_some_and(|c| matches!(c.query, Query::Prepared(_)));
        let to_bind = |text: &str| -> Done<(String, Vec<usize>)> {
            let (t, names) = if is_dynamic { bound_dynamic(text) } else { bound(text) }.or_else(wrong)?;
            let at: Option<Vec<usize>> = match is_dynamic {
                true => (names.len() == binds.len()).then(|| (0..names.len()).collect()),
                // The second use of a name is the second host variable of that name, which can have another indicator, or be the second
                // FILLER of a group; where the statement has it only once among its host variables, that one.
                false => names
                    .iter()
                    .enumerate()
                    .map(|(k, n)| {
                        let before = names[..k].iter().filter(|x| x.eq_ignore_ascii_case(n)).count();
                        let mut own = hosts.iter().enumerate().filter(|(_, h)| h.name.trim_start_matches(':').eq_ignore_ascii_case(n)).map(|(i, _)| i);
                        let first = own.next()?;
                        Some(if before == 0 { first } else { own.nth(before - 1).unwrap_or(first) })
                    })
                    .collect(),
            };
            match at {
                Some(at) => Ok((t, at)),
                None if is_dynamic => wrong(refused_at(super::decide("USQ123", s), not_one_for_one(text, &names, &hosts.iter().map(|h| h.name.as_str()).collect::<Vec<_>>(), text))),
                None => wrong(format!("not supported with a database yet: host variables which are not those of the statement: {text}")),
            }
        };
        let chosen = |at: &[usize]| -> Vec<Bind> { at.iter().map(|&i| binds[i].clone()).collect() };
        let chosen_rows = |at: &[usize]| -> Vec<Vec<Bind>> { rows_of_binds.iter().map(|r| at.iter().map(|&i| r[i].clone()).collect()).collect() };
        // What a block of PL/SQL gave back, for the host variables: NULL is `None` (6-2, 14-30).
        // `reads`: which of them the block only reads (`raw_reads`).
        let levels = self.unspecified.clone();
        let sets = |t: &str, reads: &[bool], at: &[usize], given: &[Bind]| -> Done<Vec<(ItemName, Option<Value>)>> {
            let mut sets = Vec::new();
            let gives = gives(t);
            for (k, (&i, after)) in at.iter().zip(given).enumerate() {
                // A locator of a LOB is no item of the program which a value goes into: the
                // statements of LOBs work on its LOB.
                if is_lob(hosts[i]) {
                    continue;
                }
                let of_name = |j: usize| hosts[at[j]].name.eq_ignore_ascii_case(&hosts[i].name);
                if !is_taken(k, given, |j| of_name(j).then(|| &binds[at[j]]), &gives, reads, &levels, &hosts[i].name, &text)? || raw_kept(reads, k, &binds[i], after) {
                    continue;
                }
                let value = match &after.value {
                    None => None,
                    Some(v) => Some(back.value(v, after.kind).or_else(wrong)?),
                };
                sets.push((item_name(&hosts[i].name), value));
            }
            Ok(sets)
        };
        // FOR stands before the verb, which tells what the statement does (Pro*COBOL Programmer's Guide 10.2, 7-12).
        let w = words(without_for(&s.text));
        let first = w.first().map_or("", String::as_str);
        let has = |word: &str| w.iter().any(|x| x == word);
        // The connection: the default one, or that of the name of AT, in the runtime context of
        // CONTEXT USE, each of which has its own (Pro*COBOL Programmer's Guide 10.2, 3-3 to 3-6,
        // 12-7). AT of CONNECT is before it or after the user (3-3, 3-4, E-12); OPEN, FETCH and
        // CLOSE are at that of the DECLARE of their cursor (3-5), which is `self.at` for OPEN and
        // the connection of the cursor for FETCH and CLOSE.
        let named = match (&self.at, first == "CONNECT") {
            (Some((_, name)), _) => Some(name.to_uppercase()),
            (None, true) => match connect_at(&s.text) {
                None => None,
                Some(Named::Literal(name)) => Some(name.to_uppercase()),
                Some(Named::Host(name)) => {
                    let at = hosts.iter().position(|h| h.name.trim_start_matches(':').eq_ignore_ascii_case(&name));
                    // The name is the characters of the host variable, as AT of other statements.
                    match at.and_then(|i| values.get(i)).and_then(|(_, v)| v.as_ref()) {
                        Some(v) => Some(v.text.trim().to_uppercase()),
                        None => return wrong(format!("the database of AT :{name} is NULL: {text}")),
                    }
                }
            },
            (None, false) => None,
        };
        let context = self.context.map_or(String::new(), |c| c.to_string());
        let connection = format!("{context}@{}", named.unwrap_or_default());
        // A cursor is one in each runtime context (12-7).
        let key = matches!(s.action, SqlAction::Open { .. } | SqlAction::Fetch { .. } | SqlAction::Close { .. }).then(|| self.cursor_key());
        let cursor = key.as_ref().map(|k| cursor_name(self.context, k));
        let is_open = key.as_ref().is_some_and(|k| self.session.open.get(k).is_some_and(|o| o.ended_by.is_none()));
        let select_error = s.oracle.is_none_or(|o| o.select_error);
        // A scrollable cursor after a FETCH beyond its rows, which is nowhere that is known.
        let lost = is_open && key.as_ref().is_some_and(|k| self.session.open.get(k).is_some_and(|o| o.at.is_empty()));
        // Where FETCH ABSOLUTE and RELATIVE move a scrollable cursor.
        let offset = match &s.action {
            SqlAction::Fetch { from: FetchFrom::Absolute(n) | FetchFrom::Relative(n), .. } => self.sql_number(n)?,
            _ => 0,
        };
        let declared = self.program.cursor;
        // The value which CALL ... INTO gets: a RAW for a RAW host variable, as its bytes (Table 4-9 on 4-31).
        let returns_kind = match s.into.first() {
            Some(h) if is_raw(h) => BindKind::Raw,
            h => BindKind::of_number(h.is_some_and(|h| self.is_number(h))),
        };
        // A cursor FOR UPDATE which COMMIT or ROLLBACK closed: the database tells what its FETCH is, "a Fetch out of Sequence
        // error" (G 3-16), as no row of it is fetched ahead (`rows_ahead`).
        let ended_for_update = match (&key, &cursor) {
            (Some(k), Some(c)) if !self.session.ahead_failed.contains_key(c) => self.session.open.get(k).is_some_and(|o| o.ended_by.is_some() && o.for_update),
            _ => false,
        };
        let source = self.program.source;
        let nothing_found = not_found(self.description, s);
        let mode = s.oracle.map(|o| o.mode);
        let into_numbers: Vec<bool> = s.into.iter().map(|h| self.is_number(h)).collect();
        // The names of those which a text of a column goes into as a number (`columns_of`).
        let text_numbers: Vec<Option<&str>> = s.into.iter().map(|h| self.takes_text_number(s, h).then_some(&*h.name)).collect();
        // The host variables of INTO of PIC N, which get the texts of the database in the national
        // character set, as Pro*COBOL defines their buffers with CHARSET_PICN=NCHAR_CHARSET, the
        // default (Pro*COBOL Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4-34).
        let into_nationals: Vec<bool> = s.into.iter().map(|h| self.is_national(h)).collect();
        let into_bytes: Vec<bool> = s.into.iter().map(|h| self.takes_bytes(h)).collect();
        // The host variables of INTO of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW and LONG VARRAW,
        // which get a RAW column as its bytes (`is_raw`).
        let into_raws: Vec<bool> = s.into.iter().map(is_raw).collect();
        // A FETCH into tables gets as many rows as the smallest of them has, or ARRAYLEN says.
        // FOR n FETCH into a descriptor or an SQLDA gets n rows (10-7, 11-33).
        let fetches_n = matches!(s.action, SqlAction::Fetch { .. }).then_some(descriptor_n).flatten();
        let rows_wanted = match fetches_n {
            Some(n) => n,
            None if fetches_tables => self.row_count(s, None)? as usize,
            None => 1,
        };
        let into_ansi = s.into_ansi.is_some();
        let database = self.session.database.as_mut().expect("it is opened");
        database.at(&connection);
        database.out_char(decide_at("UPL001", &self.unspecified));
        database.undefined_into(decide_at("UPL002", &self.unspecified));
        database.call_not_found(decide_at("UPL003", &self.unspecified));
        database.territory_formats(decide_at("UPL004", &self.unspecified));
        database.using_in_out(decide_at("UPL005", &self.unspecified));
        // Bytes which would not reach a database of the character set of the client as they are
        // (GUID-372A5104), now that it is known which database that is.
        self.as_they_are()?;
        self.codes_kept(s, codes)?;
        // The items of a descriptor of FETCH ... INTO which get a RAW column as its bytes (`ansi_raws`),
        // and so the buffers of an SQLDA of Method 4 (`oracle_raws`).
        let ansi_raws: Vec<bool> = match (&s.into_ansi, &s.into_oracle, &s.action) {
            (Some(d), _, SqlAction::Fetch { .. }) => self.ansi_raws(s.oracle.unwrap_or_default(), d)?,
            (None, Some(d), SqlAction::Fetch { .. }) => self.oracle_raws(d)?,
            _ => Vec::new(),
        };
        // What the items of the INTO descriptor of RETURNING get, as the host variables of a static one.
        let returned: Vec<Returning> = match (&s.into_ansi, is_returning) {
            (Some(d), true) => self.ansi_returned(s.oracle.unwrap_or_default(), d)?,
            _ => Vec::new(),
        };
        let database = &mut **self.session.database.as_mut().expect("it is opened");
        let db = &mut InText { db: database, texts, codes: codes.clone(), connection: &connection, can_ask: &mut self.session.can_ask };
        let answered: Answered<Answer> = match &s.action {
            SqlAction::Execute if first == "CONNECT" => {
                if has("ALTER") {
                    return refuse("ALTER AUTHORIZATION");
                }
                // The user, the password and the database are given to the connection as the
                // characters of their host variables (`Database::connect`), without the trailing
                // blanks, which a PIC X of the guide's examples has with PICX=CHARF, the default (3-2).
                let value = |i: usize| values.get(i).and_then(|(_, v)| v.as_ref()).map(|v| v.text.trim_end_matches(' ').to_string()).unwrap_or_default();
                let (user, password) = if has("IDENTIFIED") {
                    (value(0), value(1))
                } else {
                    // USERNAME/PASSWORD in one host variable (Pro*COBOL Programmer's Guide 10.2, 3-2).
                    let both = value(0);
                    match both.split_once('/') {
                        Some((user, password)) => (user.to_string(), password.to_string()),
                        None => (both, String::new()),
                    }
                };
                let using = has("USING").then(|| value(binds.len().saturating_sub(1)));
                db.connect(&user, &password, using.as_deref()).map(|()| done(None))
            }
            SqlAction::Execute if first == "COMMIT" || first == "ROLLBACK" => {
                if has("TO") || has("FORCE") || has("COMMENT") {
                    // ROLLBACK TO SAVEPOINT, COMMIT COMMENT, and COMMIT and ROLLBACK FORCE of an
                    // in-doubt distributed transaction, which the database executes as they are
                    // (G E-11, E-56). RELEASE is not of the database: it comes only after COMMENT
                    // (E-11; not with TO and FORCE, E-56), and then disconnects after the commit.
                    let text = s.text.trim_end();
                    let release = has("RELEASE") && text.get(text.len().saturating_sub(7)..).is_some_and(|w| w.eq_ignore_ascii_case("RELEASE"));
                    let text = if release { text[..text.len() - 7].trim_end() } else { text };
                    let (t, _) = to_bind(text)?;
                    db.execute(&t, &mut []).and_then(|_| if release { db.disconnect() } else { Ok(()) }).map(|()| done(None))
                } else {
                    let ended = if first == "COMMIT" { db.commit() } else { db.rollback() };
                    ended.and_then(|()| if has("RELEASE") { db.disconnect() } else { Ok(()) }).map(|()| done(None))
                }
            }
            SqlAction::Execute if !s.into.is_empty() => {
                if has("RETURNING") || has("RETURN") {
                    // INSERT, UPDATE or DELETE with RETURNING ... INTO (G 5-7): its host variables
                    // of INTO are bind variables which get what it returns, as SELECT INTO gets
                    // its row. For more rows than one each would be a bind array (SQL Language
                    // Reference 23, returning_clause), and what host variables which are not
                    // tables get then, the Guide does not tell (5-7, E-24, E-42, E-65).
                    let (t, at) = to_bind(without_for(s.sent()))?;
                    let marks: Vec<String> = (1..=into_numbers.len()).map(|k| format!(":{}", at.len() + k)).collect();
                    let t = format!("{} INTO {}", t.trim_end(), marks.join(", "));
                    let returning: Vec<Returning> = into_numbers
                        .iter()
                        .enumerate()
                        .map(|(j, &number)| match lob_into.get(j).and_then(|l| l.as_ref()) {
                            Some(LobInto { handles, kind }) => Returning::Lob(handles[0], *kind),
                            // A RAW host variable gets a RAW as its bytes, as SELECT INTO does
                            // (`into_raws`; Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22).
                            None if into_raws[j] => Returning::Raw,
                            None if number => Returning::Number,
                            None if into_nationals[j] => Returning::National,
                            None => Returning::Text,
                        })
                        .collect();
                    return returned_row(db, &t, &chosen(&at), &returning, first, nothing_found, mode, &text);
                }
                let (t, at) = to_bind(without_for(s.sent()))?;
                // As many rows as it can take, a row or as many as the smallest table has (7-5), and
                // one more, to tell whether there are too many. A column of locators of LOBs is
                // fetched as locators, and each row which a locator takes keeps its LOB for it.
                let most = select_rows.unwrap_or(1);
                let locators: Vec<bool> = lob_into.iter().map(Option::is_some).collect();
                let opened = db.open(SELECTED, &t, &chosen(&at), 0, false, &locators, &into_nationals, &into_raws);
                let rows = match opened {
                    Ok(()) => columns_of(db, SELECTED, &text_numbers, &text)?.map(|columns| {
                        let (rows, ended) = db.fetch(SELECTED, most + 1, &lob_into);
                        let decimal = with_decimal(db, SELECTED, columns, &rows, &text_numbers).map(|c| self.columns = c);
                        (rows, ended.and(decimal))
                    }),
                    Err(e) => Err(e),
                };
                let _ = db.close(SELECTED);
                let rows = match rows {
                    Ok((rows, Ok(()))) => rows,
                    Ok((rows, Err(e))) if select_rows.is_some() => return stopped_at(back, rows, most, e, &text),
                    // Before the first row, as where the table is not there.
                    Err(e) if select_rows.is_some() => return stopped_at(back, Vec::new(), most, e, &text),
                    Ok((_, Err(e))) | Err(e) => return finish(back, Err(e), &text),
                };
                match rows.len() {
                    // Without tables: no row is NOT FOUND, which `answered` makes of no rows.
                    0 if select_rows.is_none() => Ok(Answer::of_database(Some(rows), Vec::new(), Ending::default())),
                    // No row is NOT FOUND, with tables as without them.
                    0 if select_rows.is_some() => Ok(Answer::of_database(Some(rows), Vec::new(), Ending { code: nothing_found, ..Ending::default() })),
                    n if n <= most && (n == most || select_rows.is_none()) => Ok(Answer::of_database(Some(rows), Vec::new(), Ending::default())),
                    // Fewer rows than the tables have: what SQLLIB gives then no guide tells.
                    n if n < most => return wrong(format!("{}: {text}", fewer_rows(n, most))),
                    // SELECT_ERROR=NO: the rows which the database gave first (14-40).
                    _ if !select_error => {
                        let mut rows = rows;
                        rows.truncate(most);
                        Ok(Answer::of_database(Some(rows), Vec::new(), Ending::default()))
                    }
                    // SQL-02112, SQLSTATE 21000 (Table 8-4; SELECT_ERROR, 14-40; 7-5): no host
                    // variable gets a value, and no locator a LOB.
                    _ => {
                        for handle in lob_into.iter().flatten().flat_map(|l| &l.handles) {
                            if let Err(e) = db.lob(LobOp::Forget(*handle)) {
                                return finish(back, Err(e), &text);
                            }
                        }
                        Ok(Answer::of_database(None, Vec::new(), Ending { code: -2112, state: Some("21000".into()), ..Ending::default() }))
                    }
                }
            }
            SqlAction::Execute => {
                let (mut t, at) = to_bind(without_for(s.sent()))?;
                let mut given = chosen(&at);
                // CURRENT OF is the row which the cursor fetched last (G 4-6, 5-12): the ROWID
                // which its FETCH got. "If no fetch has been done or if the cursor is not open,
                // the CURRENT OF clause results in an error and processes no rows" (5-12): that
                // of SQLLIB, SQL-02118 "Invalid row for a WHERE CURRENT OF operation" (Database
                // Error Messages; a FETCH which found no row leaves none either), SQLSTATE 24000
                // (Table 8-4).
                if table_rows.is_some() {
                    // "You cannot use host tables with the CURRENT OF clause" (7-5).
                    if current_of(&t).is_some() {
                        return wrong(format!("not allowed: host tables with CURRENT OF (Pro*COBOL Programmer's Guide 10.2, 7-5): {text}"));
                    }
                    let first = words(&t).into_iter().next().unwrap_or_default();
                    return finish(back, many(db, &t, &chosen_rows(&at), &first, nothing_found, mode), &text);
                }
                if let Some((from, to, name)) = current_of(&t) {
                    let open = self.session.open.iter().find(|(k, o)| k.0 == source && is_cursor(&k.1, &name) && o.ended_by.is_none());
                    let Some(rowid) = open.and_then(|(k, _)| self.session.current_rows.get(k)) else {
                        let message = Some("SQL-02118: Invalid row for a WHERE CURRENT OF operation".into());
                        return Ok(Answer::of_database(None, Vec::new(), Ending { code: -2118, state: Some("24000".into()), message, ..Ending::default() }));
                    };
                    t = format!("{}ROWID = CHARTOROWID(:{}){}", &t[..from], given.len() + 1, &t[to..]);
                    given.push(Bind { value: Some(Chars::from(rowid.as_str())), kind: BindKind::Text, declared: 0 });
                }
                let changes = ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&first);
                match db.execute(&t, &mut given) {
                    Err(e) => Err(e),
                    Ok(n) if changes => Ok(changed(first, n, nothing_found, mode)),
                    Ok(_) => Ok(compiled(db, &self.unspecified, !is_dynamic && makes_subprogram(&t), &text)?),
                }
            }
            // A block of PL/SQL, or CALL, which gives back the values of its host variables. CALL
            // is the CALL of SQL, as it is (G E-9): with INTO, the value which the function returns
            // is one more bind variable, and the row which `returned` puts into it.
            // A block of PL/SQL with host tables, which the database binds to PL/SQL tables
            // (G 6-10 to 6-13): the elements of each host table are those of its PL/SQL table in
            // and out, and the PL/SQL table gives back as many as it has after the block.
            SqlAction::Call if block_rows.is_some() || !variables.is_empty() => {
                let raw = call_text.expect("it is a block of PL/SQL");
                let (mut t, names) = bound(&raw).or_else(wrong)?;
                let returns = match s.into.as_slice() {
                    [] => None,
                    [one] => Some(one),
                    _ => return refuse("CALL ... INTO with more than one host variable"),
                };
                let is = |h: &Host<M::Place>, n: &str| h.name.trim_start_matches(':').eq_ignore_ascii_case(n);
                let mut places = Vec::new();
                for n in &names {
                    match hosts.iter().position(|h| is(h, n)) {
                        Some(i) => places.push(Some(i)),
                        None if returns.is_some_and(|h| is(h, n)) => places.push(None),
                        None => return wrong(format!("not supported with a database yet: host variables which are not those of the statement: {text}")),
                    }
                }
                if returns.is_some() {
                    t = format!("{} INTO :{}", t.trim_end(), places.len() + 1);
                    places.push(None);
                }
                let mut given: Vec<Bound> = places.iter().map(|p| match p {
                    Some(i) if variables.contains_key(&hosts[*i].name) => Bound::Cursor(variables[&hosts[*i].name].clone()),
                    Some(i) if hosts[*i].occurs.is_some() => table_of(kinds[*i], &columns[*i]),
                    Some(i) => Bound::One(binds[*i].clone()),
                    None => Bound::One(Bind { value: None, kind: returns_kind, declared: 0 }),
                }).collect();
                let mut reads = match table_reads(db, &t, &given, &[]) {
                    Ok(reads) => reads,
                    Err(e) => return finish(back, Err(e), &text),
                };
                let mut answers = Answers::new(self.description, &mut *self.given, names.clone());
                match executed_block(db, &self.unspecified, &t, &mut given, &mut reads, &mut answers, &text)? {
                    Err(e) => Err(e),
                    Ok(_) => {
                        let sets = table_sets(back, &t, &self.unspecified, &reads, &places, &columns, &given, &hosts, &text)?;
                        let row = match places.iter().position(Option::is_none).map(|i| &given[i]) {
                            None => None,
                            Some(Bound::One(Bind { value: None, .. })) => Some(vec![vec![Cell::Null]]),
                            Some(Bound::One(Bind { value: Some(v), kind, .. })) => Some(vec![vec![Cell::Value(back.value(v, *kind).or_else(wrong)?)]]),
                            Some(Bound::Table { .. } | Bound::Cursor(_)) => return refuse("CALL ... INTO which returns a host table"),
                        };
                        // Its cursor variables are open, as `open_variables` takes them, with the
                        // rows in the database.
                        let mut a = Answer::of_database(row, sets, Ending::default());
                        a.opens = places.iter().flatten().filter(|&&i| variables.contains_key(&hosts[i].name)).map(|&i| (item_name(&hosts[i].name), Rc::from(Vec::new()))).collect();
                        a.undefined = undefined_hosts(db, |k| places[k], &hosts);
                        Ok(a)
                    }
                }
            }
            SqlAction::Call => {
                let t = match first {
                    "EXECUTE" => s.sent().splitn(2, ' ').nth(1).unwrap_or_default().to_string(),
                    _ => s.sent().to_string(),
                };
                let (mut t, names) = bound(&t).or_else(wrong)?;
                let returns = match s.into.as_slice() {
                    [] => None,
                    [one] => Some(one),
                    _ => return refuse("CALL ... INTO with more than one host variable"),
                };
                // For each bind variable, which host variable of the statement it is; `None` for
                // that of INTO.
                let is = |h: &Host<M::Place>, n: &str| h.name.trim_start_matches(':').eq_ignore_ascii_case(n);
                let mut places = Vec::new();
                for n in &names {
                    match hosts.iter().position(|h| is(h, n)) {
                        Some(i) => places.push(Some(i)),
                        None if returns.is_some_and(|h| is(h, n)) => places.push(None),
                        None => return wrong(format!("not supported with a database yet: host variables which are not those of the statement: {text}")),
                    }
                }
                // `bound` takes INTO away, as that of a query; here it is one more bind variable.
                if returns.is_some() {
                    t = format!("{} INTO :{}", t.trim_end(), places.len() + 1);
                    places.push(None);
                }
                let mut given: Vec<Bind> = places.iter().map(|p| match p {
                    Some(i) => binds[*i].clone(),
                    None => Bind { value: None, kind: returns_kind, declared: 0 },
                }).collect();
                let mut reads = match raw_reads(db, &t, &given.iter().map(Some).collect::<Vec<_>>(), &[]) {
                    Ok(reads) => reads,
                    Err(e) => return finish(back, Err(e), &text),
                };
                let mut answers = Answers::new(self.description, &mut *self.given, names.clone());
                match executed_call(db, &self.unspecified, &t, &mut given, &mut reads, &mut answers, &text)? {
                    Err(e) => Err(e),
                    Ok(_) => {
                        let (at, gave): (Vec<usize>, Vec<Bind>) = places.iter().zip(&given).filter_map(|(p, b)| Some(((*p)?, b.clone()))).unzip();
                        let row = match places.iter().position(Option::is_none).map(|i| &given[i]) {
                            None => None,
                            Some(Bind { value: None, .. }) => Some(vec![vec![Cell::Null]]),
                            Some(Bind { value: Some(v), kind, .. }) => Some(vec![vec![Cell::Value(back.value(v, *kind).or_else(wrong)?)]]),
                        };
                        let mut a = Answer::of_database(row, sets(&t, &reads, &at, &gave)?, Ending::default());
                        a.undefined = undefined_hosts(db, |k| places[k], &hosts);
                        Ok(a)
                    }
                }
            }
            // `other`: the text which the database parses, or executes as a data definition statement
            // (`Executing::parses_at_prepare`, `defines_at_prepare`); any other text waits for EXECUTE.
            SqlAction::Prepare { .. } => match other {
                None => Ok(done(None)),
                Some(prepared) => {
                    if defines_at_prepare(prepared) {
                        let (t, names) = bound_dynamic(prepared).or_else(wrong)?;
                        let mut answers = Answers::new(self.description, &mut *self.given, names);
                        match db.execute_answered(&t, &mut [], &mut answers) {
                            Err(e) => Err(e),
                            Ok(_) => Ok(compiled(db, &self.unspecified, false, &text)?),
                        }
                    } else {
                        db.parse(&parsed_dynamic(prepared).or_else(wrong)?).map(|()| done(None))
                    }
                }
            },
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => {
                let (t, at) = to_bind(other.unwrap_or_default())?;
                // The host variable of each bind variable of a block or CALL, of which USING can have one more than once. The values of a
                // descriptor or an SQLDA are no host variables: a block with one is refused above, and a CALL below where it gives a value.
                let gives_back = gives_back(&t);
                let by_descriptor = kinds_given.is_some();
                let of_using: Vec<&str> = if gives_back && !by_descriptor { at.iter().map(|&i| hosts[i].name.as_str()).collect() } else { Vec::new() };
                if gives_back {
                    refuse_two_places(&t, &of_using, &self.unspecified, &text)?;
                }
                if is_returning {
                    let marks: Vec<String> = (1..=returned.len()).map(|k| format!(":{}", at.len() + k)).collect();
                    let t = format!("{} INTO {}", t.trim_end(), marks.join(", "));
                    let first = words(&t).into_iter().next().unwrap_or_default();
                    return returned_row(db, &t, &chosen(&at), &returned, &first, nothing_found, mode, &text);
                }
                if table_rows.is_some() {
                    let first = words(&t).into_iter().next().unwrap_or_default();
                    return finish(back, many(db, &t, &chosen_rows(&at), &first, nothing_found, mode), &text);
                }
                if repeated_rows.is_some() {
                    // Once for each element (6-13), each time with its elements; all host variables
                    // are tables, as the IR refuses scalars with them (7-10). What a time gives back
                    // goes to its elements. An error stops it there, with the elements of the times
                    // before set, as "processing stops at the row that caused the error" (7-6).
                    let mut items = Vec::new();
                    let mut ending = Ending::default();
                    // A block binds its CHARF elements as a CHAR of their bytes, with USQ051.
                    let rows = chosen_rows(&at);
                    let charf = gives_back && rows.iter().any(|r| charf_given(r, &t));
                    usq051_before(db, &self.unspecified, charf, &text)?;
                    // Asked once for all the times, where one of them has a short RAW or a NULL.
                    let asked: Vec<&Bind> = (0..at.len()).filter_map(|k| rows.iter().map(|r| &r[k]).find(|b| asks_parameter(b)).or(rows.first().map(|r| &r[k]))).collect();
                    let mut reads = match raw_reads(db, &t, &asked.into_iter().map(Some).collect::<Vec<_>>(), &of_using) {
                        Ok(reads) => reads,
                        Err(e) => return finish(back, Err(e), &text),
                    };
                    let gives = gives(&t);
                    let mut undefined = Vec::new();
                    for (r, row) in rows.into_iter().enumerate() {
                        let mut given = row.clone();
                        let executed = db.execute(&t, &mut given);
                        joined(&mut reads, db);
                        usq051_after(&self.unspecified, db.texts, charf, &executed, &text)?;
                        // A text bind cut by the interpreter is USQ056, before the elements take the cut values.
                        usq056_after(db, &self.unspecified, &text)?;
                        usq068_after(db, &self.unspecified, &text)?;
                        match executed {
                            Ok(_) => {}
                            Err(Failed::Database { code, message, offset }) => {
                                ending = back.ending(code, message, offset);
                                break;
                            }
                            Err(e) => return finish(back, Err(e), &text),
                        }
                        undefined.extend(undefined_hosts(db, |k| Some(at[k]), &hosts));
                        for (k, (&i, after)) in at.iter().zip(&given).enumerate() {
                            let of_name = |j: usize| hosts[at[j]].name.eq_ignore_ascii_case(&hosts[i].name);
                            if !is_taken(k, &given, |j| of_name(j).then(|| &row[j]), &gives, &reads, &self.unspecified, &hosts[i].name, &text)? || raw_kept(&reads, k, &row[k], after) {
                                continue;
                            }
                            let value = match &after.value {
                                None => None,
                                Some(v) => Some(back.value(v, after.kind).or_else(wrong)?),
                            };
                            items.push((item_name_at(&hosts[i].name, r as u64 + 1), value));
                        }
                    }
                    let mut a = Answer::of_database(None, items, ending);
                    a.undefined = undefined;
                    return Ok(a);
                }
                if block_rows.is_some() {
                    // The host variables of USING, one for each bind variable of the block, the
                    // host tables as PL/SQL tables (G 6-10 to 6-13, 9-21).
                    let places: Vec<Option<usize>> = at.iter().map(|&i| Some(i)).collect();
                    let mut given: Vec<Bound> = at.iter().map(|&i| match hosts[i].occurs {
                        Some(_) => table_of(kinds[i], &columns[i]),
                        None => Bound::One(binds[i].clone()),
                    }).collect();
                    let names = bound_dynamic(other.unwrap_or_default()).map(|(_, n)| n).unwrap_or_default();
                    let mut reads = match table_reads(db, &t, &given, &of_using) {
                        Ok(reads) => reads,
                        Err(e) => return finish(back, Err(e), &text),
                    };
                    let mut answers = Answers::new(self.description, &mut *self.given, names);
                    return match executed_block(db, &self.unspecified, &t, &mut given, &mut reads, &mut answers, &text)? {
                        Err(e) => finish(back, Err(e), &text),
                        Ok(_) => {
                            let mut a = Answer::of_database(None, table_sets(back, &t, &self.unspecified, &reads, &places, &columns, &given, &hosts, &text)?, Ending::default());
                            a.undefined = undefined_hosts(db, |k| places[k], &hosts);
                            Ok(a)
                        }
                    };
                }
                let mut given = chosen(&at);
                // The bind variables of a block of dynamic SQL go by their own names.
                let names = bound_dynamic(other.unwrap_or_default()).map(|(_, n)| n).unwrap_or_default();
                // What a CALL gives back into a descriptor is not done yet (9-23): only one whose parameters are all IN runs.
                let mut not_compiled = false;
                if gives_back && by_descriptor {
                    not_compiled = match only_read_by_call(db, &t, &given) {
                        Ok(OnlyRead::Yes) => false,
                        Ok(OnlyRead::NotCompiled) => true,
                        Ok(OnlyRead::No(k)) => {
                            return refuse(&format!(
                                "a CALL with a descriptor or an SQLDA which gives the place-holder :{} a value, or may give it one: {NAME_IN_USING}",
                                names.get(k).map_or("", String::as_str)
                            ));
                        }
                        Ok(OnlyRead::NoSqlOnly(_)) => {
                            return refuse(&format!(
                                "a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and {NAME_IN_USING}"
                            ));
                        }
                        Err(e) => return finish(back, Err(e), &text),
                    };
                }
                let reads = match gives_back && !by_descriptor {
                    true => raw_reads(db, &t, &given.iter().map(Some).collect::<Vec<_>>(), &of_using),
                    false => Ok(Vec::new()),
                };
                let mut reads = match reads {
                    Ok(reads) => reads,
                    Err(e) => return finish(back, Err(e), &text),
                };
                let mut answers = Answers::new(self.description, &mut *self.given, names);
                // A block or CALL, which ODPI-C takes for PL/SQL: its CHARF host variables go as a CHAR of
                // their bytes (`Oracle::bind_one`), with USQ051.
                let executed = match gives_back {
                    true => executed_call(db, &self.unspecified, &t, &mut given, &mut reads, &mut answers, &text)?,
                    // USQ133 (`Executing::executes_query`): executed, and none of its rows is fetched.
                    false if s.oracle.is_some() && is_query(&t) => db.open(EXECUTED_QUERY, &t, &given, 0, false, &[], &[], &[]).map(|()| {
                        let _ = db.close(EXECUTED_QUERY);
                        0
                    }),
                    false => db.execute_answered(&t, &mut given, &mut answers),
                };
                match executed {
                    Err(e) => Err(e),
                    Ok(_) if not_compiled => return wrong(format!("{}: {text}", ran_all_the_same(NAME_IN_USING))),
                    // Nothing comes back: each parameter is IN.
                    Ok(_) if gives_back && by_descriptor => Ok(done(None)),
                    Ok(n) if !gives_back => {
                        let first = words(&t).into_iter().next().unwrap_or_default();
                        Ok(match ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&first.as_str()) {
                            true => changed(&first, n, nothing_found, mode),
                            false => compiled(db, &self.unspecified, false, &text)?,
                        })
                    }
                    Ok(_) => {
                        let mut a = Answer::of_database(None, sets(&t, &reads, &at, &given)?, Ending::default());
                        a.undefined = undefined_hosts(db, |k| Some(at[k]), &hosts);
                        Ok(a)
                    }
                }
            }
            SqlAction::Open { .. } => {
                let c = declared.expect("the statement is for a cursor");
                // `other` is the query as the program has it, for messages and answers.
                let (mut t, at) = to_bind(c.query.sent().or(other).unwrap_or_default())?;
                // CURRENT OF makes Pro*COBOL add FOR UPDATE (3-16); each row brings its ROWID,
                // which the FETCH keeps for CURRENT OF.
                if c.current_of {
                    t = match with_rowid(&t) {
                        Ok(t) => t,
                        Err(why) => return wrong(format!("{why}: {text}")),
                    };
                }
                let cursor = cursor.expect("it is a cursor");
                let _ = db.close(&cursor);
                if let Some(k) = &key {
                    self.session.current_rows.remove(k);
                    self.session.ahead_doubt.remove(k);
                }
                let ahead = match rows_ahead(c, is_for_update(&t), s.oracle.unwrap_or_default()) {
                    Ok(n) => n,
                    Err(why) => {
                        if let Some(k) = &key {
                            self.session.ahead_doubt.insert(k.clone(), why);
                        }
                        0
                    }
                };
                self.session.ahead_failed.remove(&cursor);
                let opened = db.open(&cursor, &t, &chosen(&at), ahead, c.scrolls, &c.locators, &c.nationals, &c.raws);
                if let (Some(k), Err(Failed::Database { code, .. })) = (&key, &opened) {
                    // An error of a row fetched ahead is one of a text which the database takes, and not of those of the execution itself.
                    if ahead > 0 && !NOT_OF_A_ROW.contains(code) && !matches!(db.describe(&t), Err(Failed::Database { .. })) {
                        self.session.ahead_failed.insert(cursor.clone(), ahead_failed(*code, ahead));
                        // One which was open is no more: the OPEN closed it first.
                        if self.session.open.get(k).is_some_and(|o| o.ended_by.is_none()) {
                            super::no_longer_open(&mut self.session.open, &mut self.session.released, k);
                        }
                    }
                }
                opened.map(|()| Answer::of_database(Some(Vec::new()), Vec::new(), Ending::default()))
            }
            SqlAction::Fetch { from, .. } => {
                // A scrollable cursor is moved by the database, which tells where it is (OCI
                // Programmer's Guide 19c, OCIStmtFetch2): see `Database::scroll`.
                let to = match from {
                    _ if !declared.is_some_and(|c| c.scrolls) => None,
                    FetchFrom::Next => Some(Scroll::Next),
                    FetchFrom::Prior => Some(Scroll::Prior),
                    FetchFrom::First => Some(Scroll::First),
                    FetchFrom::Last => Some(Scroll::Last),
                    FetchFrom::Current => Some(Scroll::Current),
                    FetchFrom::Absolute(_) => Some(Scroll::Absolute(offset)),
                    FetchFrom::Relative(_) => Some(Scroll::Relative(offset)),
                    FetchFrom::Before | FetchFrom::After => {
                        return wrong(format!("not supported: FETCH BEFORE and AFTER, which are of Db2 and not of Pro*COBOL (Programmer's Guide 23, 5.6.1.3): {text}"));
                    }
                };
                if lost && matches!(to, Some(Scroll::Next | Scroll::Prior | Scroll::Current | Scroll::Relative(_))) {
                    let name = key.as_ref().map_or("", |k| k.1.as_str());
                    return wrong(format!("{}: {text}", beyond_rows(name)));
                }
                // OPEN got each column which a FETCH of the cursor puts into PIC N in the national
                // character set (`Cursor::nationals`), as characters, which a host variable that
                // takes the bytes of NLS_LANG would get converted by Cobaltite, not by Oracle as
                // Pro*COBOL has them: refused, before anything is fetched.
                if let Some(c) = declared {
                    // So does a FETCH into a descriptor of ANSI dynamic SQL or an SQLDA, whose items
                    // would get those characters converted by Cobaltite as well.
                    if (s.into_ansi.is_some() || s.into_oracle.is_some()) && c.nationals.contains(&true) {
                        return refuse("FETCH into a descriptor or an SQLDA from a cursor which another FETCH puts into a PIC N host variable, so that OPEN gets those columns in the national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)");
                    }
                    // And each column which a FETCH puts into a RAW host variable, which OPEN gets as
                    // bytes (`Cursor::raws`), where any other host variable takes the hexadecimal
                    // characters (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31, note 3).
                    if (s.into_ansi.is_some() || s.into_oracle.is_some()) && c.raws.contains(&true) {
                        return refuse("FETCH into a descriptor or an SQLDA from a cursor which another FETCH puts into a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, so that OPEN gets a RAW column as its bytes (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31)");
                    }
                    for (i, h) in s.into.iter().enumerate() {
                        let raw = c.raws.get(i) == Some(&true);
                        if raw && !into_raws[i] {
                            return refuse(&raws_differ(&h.name, i + 1, true, "a cursor which another FETCH puts", "opened"));
                        }
                        if c.nationals.get(i) == Some(&true) && !into_nationals[i] && into_bytes[i] {
                            return refuse(&format!(
                                "{}, which takes the bytes of the character set of NLS_LANG, gets the column {} of a cursor which another FETCH puts into a PIC N host variable, \
                                 so that OPEN gets it in the national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5)",
                                h.name,
                                i + 1
                            ));
                        }
                    }
                }
                let cursor = cursor.expect("it is a cursor");
                let mut position = None;
                let ahead_doubt = key.as_ref().and_then(|k| self.session.ahead_doubt.get(k)).cloned();
                // Items of a RAW type of a descriptor, and buffers of such a SELDVTYP of an SQLDA (11-7),
                // get a RAW column as its bytes, as RAW host variables
                // do (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22; TYPE
                // 15, 23, 24 and 95, Table 10-3 on 10-9): their TYPE is known only now, after OPEN
                // defined the columns, so the database is told before each FETCH whose items differ
                // from the last (`Database::nationals`), which gives those RAW columns as bytes again.
                // Every FETCH of the cursor is told, so that one into host variables, or into a descriptor
                // or an SQLDA without such items (`ansi_raws` none), gets the hexadecimal characters again.
                if let (Some(k), true) = (&key, is_open) {
                    let asked = self.session.open.get(k).and_then(|o| o.nationals.as_ref()).map(|(_, r)| r.clone()).unwrap_or_default();
                    if ansi_raws != asked && (ansi_raws.contains(&true) || asked.contains(&true)) {
                        let nationals = declared.map(|c| c.nationals.clone()).unwrap_or_default();
                        if let Err(e) = db.nationals(&cursor, &nationals, &ansi_raws) {
                            return finish(back, Err(e), &text);
                        }
                        if let Some(o) = self.session.open.get_mut(k) {
                            o.nationals = Some((nationals, ansi_raws.clone()));
                        }
                    }
                }
                let current_of = declared.is_some_and(|c| c.current_of);
                let fetched = if !is_open && !ended_for_update {
                    // Not opened, closed by CLOSE, or closed by COMMIT or ROLLBACK as the options of the
                    // precompiler have it (see `closes_cursors`): the point USQ077, which only `unguaranteed`
                    // lets come here (`Executing::not_closed`). Its ORA-01001 is Cobaltite's, not the
                    // database's, which is not asked.
                    let _ = db.close(&cursor);
                    Err(Failed::Database { code: 1001, message: INVALID_CURSOR.into(), offset: None })
                } else if let Err(e) = match ended_for_update {
                    // The database tells first that the cursor has ended.
                    true => Ok(()),
                    false => columns_of(db, &cursor, &text_numbers, &text)?.map(|c| self.columns = c),
                } {
                    // No row was fetched: the next FETCH gets the one which this FETCH did not (oci-18.txt).
                    if fetches_tables || fetches_n.is_some() {
                        return stopped_at(back, Vec::new(), rows_wanted, e, &text);
                    }
                    Err(e)
                } else if let Some(to) = to {
                    let row = db.scroll(&cursor, to, &lob_into);
                    if let Err(e) = &row {
                        ahead_settled(ahead_doubt.as_deref(), e, &self.unspecified, &text)?;
                    }
                    let rows = row.map(|row| match row {
                        Some((cells, at)) => {
                            position = Some(at);
                            vec![cells]
                        }
                        None => Vec::new(),
                    });
                    rows.and_then(|rows| {
                        self.columns = with_decimal(db, &cursor, self.columns.take(), &rows, &text_numbers)?;
                        Ok(rows)
                    })
                } else {
                    let (rows, ended) = db.fetch(&cursor, rows_wanted, &lob_into);
                    let decimal = with_decimal(db, &cursor, self.columns.take(), &rows, &text_numbers).map(|c| self.columns = c);
                    if let Err(e) = &ended {
                        ahead_settled(ahead_doubt.as_deref(), e, &self.unspecified, &text)?;
                    }
                    match (rows, ended.and(decimal)) {
                        (mut rows, Err(e)) if fetches_tables || fetches_n.is_some() => {
                            if let (true, Some(k)) = (current_of, &key) {
                                take_rowids(&mut self.session.current_rows, k, &mut rows);
                            }
                            return stopped_at(back, rows, rows_wanted, e, &text);
                        }
                        (rows, ended) => ended.map(|()| rows),
                    }
                };
                fetched.map(|mut rows| {
                    if let (true, Some(k)) = (current_of, &key) {
                        take_rowids(&mut self.session.current_rows, k, &mut rows);
                    }
                    // The number of the row, for SQLERRD(3).
                    let at = position.and_then(|at| i32::try_from(at).ok());
                    // Fewer rows than the tables have: the last batch, with NOT FOUND (G 7-7, 8-6).
                    // And INTO a descriptor of ANSI after the last row, which `answered` takes as rows for
                    // tables (FOR of 10-19): "no data found" (G 11-27, as with Method 4).
                    // With FOR n of a descriptor as with tables: fewer rows than n are the last batch.
                    let ended = (fetches_tables || fetches_n.is_some()) && rows.len() < rows_wanted || into_ansi && rows.is_empty();
                    let code = if ended { nothing_found } else { 0 };
                    Answer::of_database(Some(rows), Vec::new(), Ending { code, rows: at, ..Ending::default() })
                })
            }
            SqlAction::Close { .. } => {
                let cursor = cursor.expect("it is a cursor");
                if let Some(k) = &key {
                    self.session.current_rows.remove(k);
                }
                db.close(&cursor).map(|()| done(None))
            }
            // DESCRIBE INPUT and DESCRIBE BIND VARIABLES tell what the text of the statement has,
            // which needs no database (10-15, 11-11).
            SqlAction::Describe { .. } if s.describes_ansi.as_ref().is_some_and(|(_, is_input)| *is_input) || s.describes_oracle.as_ref().is_some_and(|(_, is_bind)| *is_bind) => Ok(done(None)),
            // DESCRIBE OUTPUT and DESCRIBE SELECT LIST: the columns as the database describes the
            // query, which it does not execute (11-25).
            SqlAction::Describe { .. } => {
                let (t, _) = bound(other.unwrap_or_default()).or_else(wrong)?;
                let described = match db.describe(&t) {
                    Ok(d) => d,
                    Err(e) => return finish(back, Err(e), &text),
                };
                let mut columns = Vec::new();
                for (name, d) in described {
                    // NCHAR and NVARCHAR2 are an Oracle extension of ANSI dynamic SQL ("Support for
                    // object types, NCHAR columns, and LOBs", 10.4; Table 10-5 on 10-13). For the SQLDA
                    // of Method 4 the guides tell SELDVLN in bytes for CHAR only (11-8) and nothing of
                    // national columns (Pro*COBOL Programmer's Guide 10.2, 23 and 26, chapter 11).
                    if d.national && s.describes_oracle.is_some() {
                        return refuse(&format!("DESCRIBE SELECT LIST of the NCHAR or NVARCHAR2 column {name}, of which the guides tell nothing for the SQLDA of Method 4 (Pro*COBOL Programmer's Guide 23, 11-8; NCHAR columns are an extension of ANSI dynamic SQL, 10.4)"));
                    }
                    let length = match d.code {
                        // VARCHAR2, CHAR and RAW: the maximum length in bytes (11-6, 10-12), and a
                        // NUMBER the 22 bytes which OCI describes it with (OCI Developer's Guide
                        // 19c, Table 8-13).
                        1 | 2 | 23 | 96 => d.size,
                        // A DATE is "fixed at 7 bytes" (Pro*COBOL Programmer's Guide 10.2, Table 4-1
                        // on 4-2).
                        12 => 7,
                        // LONG, ROWID and LONG RAW: no guide tells their LENGTH or SELDVLN (10-12,
                        // 11-6, 11-7, Table 4-1 on 4-2), nor OCI_ATTR_DATA_SIZE (Table 8-13).
                        code => return refuse(&format!("DESCRIBE of the column {name} of the internal datatype {code}, whose length no guide tells (Pro*COBOL Programmer's Guide 10.2, 10-12, 11-6, 4-2)")),
                    };
                    // OCTET_LENGTH: the length in bytes; for NCHAR and NVARCHAR2 the LENGTH is in
                    // characters (10-12, 10-13).
                    let octet_length = d.octets.unwrap_or(length);
                    // INTERNAL_LENGTH "has the same value as the length member of the Oracle
                    // descriptor area" (10-13): that of a NUMBER has its precision and scale in its
                    // two low bytes (11-7), and that of a national column is its size in bytes.
                    let internal_length = match (d.code, d.precision, d.scale) {
                        (2, Some(p), Some(s)) => ((p & 0xFF) << 8) | (s & 0xFF),
                        _ if d.national => octet_length,
                        _ => length,
                    };
                    // NATIONAL_CHARACTER: 2 for NCHAR and NVARCHAR2, 1 for a character column, 0
                    // for the others (10-13, Table 10-5).
                    let national = if d.national { 2 } else { i64::from(matches!(d.code, 1 | 96)) };
                    let oracle = crate::OracleColumn {
                        kind: d.code,
                        length,
                        precision: d.precision,
                        scale: d.scale,
                        nullable: Some(i64::from(d.nullable)),
                        octet_length: Some(octet_length),
                        internal_length: Some(internal_length),
                        // Which name it is, no guide tells (10-13).
                        character_set: None,
                        national: Some(national),
                    };
                    columns.push(crate::Column { name, name_chars: back.bytes.then(|| d.name.clone()), kind: 0, length: 0, precision_scale: None, ccsid: None, oracle: Some(oracle) });
                }
                let mut a = Answer::of_database(None, Vec::new(), Ending::default());
                a.columns = Some(columns);
                Ok(a)
            }
            // FETCH of a cursor variable gets its rows "as you would from a static cursor" (G 6-25):
            // with tables as many as they have, and NOT FOUND when fewer come (7-6). One which no
            // block opened is no cursor of the database, which tells that it is not open.
            SqlAction::FetchVariable { .. } => {
                let cursor = variable.expect("it is of a cursor variable");
                // The first FETCH defines the columns into PIC N and into RAW host variables (see
                // `defines`).
                let defined = match &defines {
                    Some((_, nationals, raws)) if nationals.contains(&true) || raws.contains(&true) => db.nationals(&cursor, nationals, raws),
                    _ => Ok(()),
                };
                if let (Some((handle, nationals, raws)), Ok(())) = (defines, &defined) {
                    if let Some(open) = self.session.variables.get_mut(&handle) {
                        open.nationals = Some((nationals, raws));
                    }
                }
                let got = match defined {
                    Ok(()) => {
                        let columns = columns_of(db, &cursor, &text_numbers, &text)?;
                        columns.map(|columns| {
                            let (rows, ended) = db.fetch(&cursor, rows_wanted, &[]);
                            let decimal = with_decimal(db, &cursor, columns, &rows, &text_numbers).map(|c| self.columns = c);
                            (rows, ended.and(decimal))
                        })
                    }
                    Err(e) => Err(e),
                };
                let fetched = match got {
                    Err(e) if fetches_tables => return stopped_at(back, Vec::new(), rows_wanted, e, &text),
                    Ok((rows, Err(e))) if fetches_tables => return stopped_at(back, rows, rows_wanted, e, &text),
                    Ok((rows, ended)) => ended.map(|()| rows),
                    Err(e) => Err(e),
                };
                fetched.map(|rows| {
                    let code = if fetches_tables && rows.len() < rows_wanted { nothing_found } else { 0 };
                    Answer::of_database(Some(rows), Vec::new(), Ending { code, ..Ending::default() })
                })
            }
            SqlAction::CloseVariable { .. } => db.close(&variable.expect("it is of a cursor variable")).map(|()| done(None)),
            _ => return refuse("this statement"),
        };
        // The ROWID of the last row which it changed, which CALL "SQLROWIDGET" gives (4-27).
        let rowid = db.last_rowid();
        finish(back, answered.map(|mut a| {
            a.ending.rowid = rowid;
            a
        }), &text)
    }

    /// For each item of the descriptor `d` which USING gives the values of, what its value is
    /// sent as, by the external datatype of the item (see [`sent_kind`]).
    fn ansi_kinds(&self, o: OracleOptions, d: &AnsiDescriptor<M::Place>) -> Done<Vec<BindKind>> {
        let key = self.ansi_key(d)?;
        let Some(area) = self.session.descriptors.get(&key) else { return wrong(format!("the descriptor {} is not allocated", key.1)) };
        let mut out = Vec::new();
        for (i, entry) in area.items.iter().enumerate() {
            let what = format!("the DATA of VALUE {} of the descriptor {}", i + 1, key.1);
            let Some(AnsiData::Value(host, _) | AnsiData::Ref(host)) = &entry.data else { return Err(ansi_not_set(&what)) };
            let host = self.ansi_typed(o, entry.kind, host, d.is_little);
            let (code, length) = self.ansi_external(o, &what, &host.occurrence(1), entry)?;
            out.push(sent_kind(code, length, &what)?);
        }
        Ok(out)
    }

    /// For each item of the INTO descriptor `d` of RETURNING, whose REF DATA is a host variable (`Executing::returning_into`), what it
    /// gets, as INTO of a static RETURNING has it.
    fn ansi_returned(&self, o: OracleOptions, d: &AnsiDescriptor<M::Place>) -> Done<Vec<Returning>> {
        let key = self.ansi_key(d)?;
        let Some(area) = self.session.descriptors.get(&key) else { return wrong(format!("the descriptor {} is not allocated", key.1)) };
        let mut out = Vec::new();
        for (i, entry) in area.items.iter().enumerate() {
            let what = format!("the DATA of VALUE {} of the descriptor {}", i + 1, key.1);
            let Some(AnsiData::Value(host, _) | AnsiData::Ref(host)) = &entry.data else { return Err(ansi_not_set(&what)) };
            let host = self.ansi_typed(o, entry.kind, host, d.is_little);
            let (code, _) = self.ansi_external(o, &what, &host.occurrence(1), entry)?;
            out.push(match code {
                15 | 23 | 24 | 95 => Returning::Raw,
                _ if self.is_number(&host) => Returning::Number,
                _ if self.is_national(&host) => Returning::National,
                _ => Returning::Text,
            });
        }
        Ok(out)
    }

    /// For each item of the descriptor `d` of FETCH ... INTO which has DATA, whether its external
    /// datatype is VARRAW (15), RAW (23), LONG RAW (24) or LONG VARRAW (95), whose host variable
    /// gets a RAW column as its bytes (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31). An
    /// item without DATA keeps the value for GET DESCRIPTOR (`ansi_put_rows`) by its TYPE, which is
    /// "the external type of your host variable" (10-12): one of those four, or their negatives with
    /// TYPE_CODE=ANSI (10-3), gets the bytes too (`is_raw_type`). A descriptor which is not
    /// allocated has none: the FETCH tells that.
    fn ansi_raws(&self, o: OracleOptions, d: &AnsiDescriptor<M::Place>) -> Done<Vec<bool>> {
        let key = self.ansi_key(d)?;
        let Some(area) = self.session.descriptors.get(&key) else { return Ok(Vec::new()) };
        let mut out = Vec::new();
        for (i, entry) in area.items.iter().enumerate() {
            let Some(AnsiData::Value(host, _) | AnsiData::Ref(host)) = &entry.data else {
                out.push(entry.kind.is_some_and(|c| is_raw_type(o, c)));
                continue;
            };
            let what = format!("the DATA of VALUE {} of the descriptor {}", i + 1, key.1);
            let host = self.ansi_typed(o, entry.kind, host, d.is_little);
            let (code, _) = self.ansi_external(o, &what, &host.occurrence(1), entry)?;
            out.push(matches!(code, 15 | 23 | 24 | 95));
        }
        Ok(out)
    }

    /// For each buffer of the SQLDA `d` of Method 4 of FETCH ... USING DESCRIPTOR, whether SELDVTYP,
    /// without the bit of the NULL status, is VARRAW (15), RAW (23), LONG RAW (24) or LONG VARRAW
    /// (95), whose formats are those of EXEC SQL VAR (Pro*COBOL Programmer's Guide 10.2, Table 11-2
    /// on 11-12), which get a RAW column as its bytes (Table 4-9 on 4-31).
    fn oracle_raws(&self, d: &OracleSqlda<M::Place>) -> Done<Vec<bool>> {
        let mut out = Vec::new();
        for j in 1..=self.sqlda_room(d)? {
            let code = self.sqlda_value(&d.kind.occurrence(j))? & 0x7FFF;
            out.push(matches!(code, 15 | 23 | 24 | 95));
        }
        Ok(out)
    }

    /// The same for the bind variables of the SQLDA `d` of Method 4, by BNDDVTYP.
    fn oracle_kinds(&self, d: &OracleSqlda<M::Place>) -> Done<Vec<BindKind>> {
        let mut out = Vec::new();
        for j in 1..=self.sqlda_room(d)? {
            let code = (self.sqlda_value(&d.kind.occurrence(j))? & 0x7FFF) as i32;
            // BNDDVLN: the length of the buffer of the value (11-6). A negative one never comes
            // here: `oracle_values` (sql.rs), which reads the values of the SQLDA before any
            // statement goes to the database, refuses it ("BNDDVLN(j) is n").
            let length = usize::try_from(self.sqlda_number(&d.vlen.occurrence(j))?).unwrap_or(0);
            out.push(sent_kind(code, length, &format!("the bind variable {j} of the SQLDA, of BNDDVTYP({j})"))?);
        }
        Ok(out)
    }

    /// A PIC N host variable, without VAR (4-34), which is no handle.
    fn is_national(&self, h: &Host<M::Place>) -> bool {
        h.handle.is_none() && h.external.is_none() && matches!(&h.value, HostValue::Item(p) if self.m.kind(p).is_national())
    }

    pub(super) fn is_number(&self, h: &Host<M::Place>) -> bool {
        // The item of a handle has a number or a pointer, which is not what is sent (see
        // `handle_value`).
        if h.handle.is_some() {
            return false;
        }
        match &h.value {
            HostValue::Item(p) => matches!(self.m.kind(p), Kind::Number(_) | Kind::Floating(_)),
            HostValue::Varying { .. } => false,
        }
    }

    /// The declared length in bytes of the text of a host variable (`Bind::declared`, T0571): of a VARCHAR
    /// that of its string field (Pro*COBOL Programmer's Guide 10.2, 4-21), else that of the item, for a
    /// host table that of one element.
    fn declared(&self, h: &Host<M::Place>) -> Done<u32> {
        let bytes = match &h.value {
            HostValue::Item(p) => self.m.size(p)?,
            HostValue::Varying { text, .. } => self.m.size(text)?,
        };
        Ok(u32::try_from(bytes).unwrap_or(u32::MAX))
    }

    /// The CHAR which Pro*COBOL sends a host variable as, if it does (`BindKind::Char`): a `PIC X`
    /// item with PICX=CHARF, the default, and one of EXEC SQL VAR ... IS CHARF, or CHAR, which is
    /// CHARF then ("depends on the settings of the option PICX", 4-4), of the size of the item (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25,
    /// 4-34 to 4-37). With PICX=VARCHAR2 a `PIC X` is a VARCHAR2 (`BindKind::Text`).
    /// The elements of a host table too, each a CHAR of the size of one (14-25 gives PICX for every
    /// `PIC X`; T0352).
    fn char_kind(&self, h: &Host<M::Place>) -> Done<Option<BindKind>> {
        let HostValue::Item(p) = &h.value else { return Ok(None) };
        if h.handle.is_some() || !matches!(self.m.kind(p), Kind::Text | Kind::RightText) {
            return Ok(None);
        }
        let charf = match h.external.as_ref().map(|e| e.kind) {
            None => self.keeps_blanks,
            Some(ExternalType::Char) => self.keeps_blanks,
            Some(ExternalType::CharF) => true,
            Some(_) => false,
        };
        if !charf {
            return Ok(None);
        }
        let size = self.m.size(p)?;
        Ok(Some(BindKind::Char(u32::try_from(size.max(1)).unwrap_or(u32::MAX))))
    }
}

/// What a value of the external datatype `code` (Pro*COBOL Programmer's Guide 10.2, Table 11-2 on
/// 11-12) is sent to the database as, by the type of its BNDDVTYP or TYPE of a descriptor, whose
/// buffer has `length` bytes:
/// - a NUMBER (`BindKind::Number`) for the numbers NUMBER (2), INTEGER (3), FLOAT (4), VARNUM
///   (6), DECIMAL (7) and DISPLAY (91), which are made a number;
/// - a VARCHAR2 (`BindKind::Text`) for the characters VARCHAR2 (1), STRING (5), LONG (8),
///   VARCHAR (9), LONG VARCHAR (94) and CHARZ (97), and for ROWID (11): the database makes a ROWID
///   of the text which the host variable holds, as it does for EXEC SQL VAR ... IS ROWID (4-6,
///   4-7, 4-25);
/// - a CHAR of `length` bytes (`BindKind::Char`) for CHARF (96), with its trailing blanks, as a
///   `PIC X` with PICX=CHARF and EXEC SQL VAR ... IS CHARF go (4-23, `char_kind`, T0352);
/// - a DATE (`BindKind::Date`) for DATE (12), from its 7 bytes (4-4, Table 4-3);
/// - a RAW (`BindKind::Raw`) for RAW (23), LONG RAW (24), VARRAW (15) and LONG VARRAW (95), as the
///   hexadecimal characters of their bytes, which `descriptor_value` gives (4-6 to 4-8).
/// The others are not sent yet.
fn sent_kind(code: i32, length: usize, what: &str) -> Done<BindKind> {
    match code {
        2 | 3 | 4 | 6 | 7 | 91 => Ok(BindKind::Number),
        1 | 5 | 8 | 9 | 94 | 97 | 11 => Ok(BindKind::Text),
        96 => Ok(BindKind::Char(u32::try_from(length.max(1)).unwrap_or(u32::MAX))),
        12 => Ok(BindKind::Date),
        15 | 23 | 24 | 95 => Ok(BindKind::Raw),
        _ => wrong(format!("not supported with a database yet: {what}, of the external datatype {code}, which is sent as its bytes")),
    }
}

/// The types of the columns of the open cursor `cursor`, where one of them goes into a numeric host variable (`numbers`, with its name):
/// ORA-00932 for one of a type which Oracle does not convert to a number (Pro*COBOL Programmer's Guide 10.2, 4-31). It comes before the
/// rows, as the server has it, so no host variable gets anything, also none before that column
/// (design/probes/procobol-sqlca/oci-17.txt), and the cursor stays at its row: a FETCH into a text gets that row (oci-18.txt). `None` where there is no such host variable, and where the database does not tell the
/// types: a text is refused then where it is put.
fn columns_of(db: &mut InText<'_>, cursor: &str, numbers: &[Option<&str>], text: &str) -> Done<Answered<Option<Columns>>> {
    if numbers.iter().all(Option::is_none) {
        return Ok(Ok(None));
    }
    let columns = match db.columns(cursor, false) {
        Ok(Some(columns)) => columns,
        other => return Ok(other),
    };
    for (name, &of) in numbers.iter().zip(&columns.types) {
        let Some(name) = name else { continue };
        if let Some(message) = column_of_no_number(columns.release, of, name, text).or_else(wrong)? {
            return Ok(Err(Failed::Database { code: 932, message: message.as_str().into(), offset: None }));
        }
    }
    Ok(Ok(Some(columns)))
}

/// `columns` with the decimal character of the session, where a text of `rows` for a numeric host variable has a character which it can be.
fn with_decimal(db: &mut InText<'_>, cursor: &str, columns: Option<Columns>, rows: &[Vec<Cell>], numbers: &[Option<&str>]) -> Answered<Option<Columns>> {
    let can_be_decimal = |b: u8| b.is_ascii() && !matches!(b, b'0'..=b'9' | b'+' | b'-' | b'E' | b'e' | b' ' | b'\t' | b'\n');
    let has_one = rows.iter().flat_map(|row| row.iter().zip(numbers)).filter(|(_, name)| name.is_some()).any(|(cell, _)| match cell {
        Cell::Value(Value::Text(t)) => t.bytes().any(can_be_decimal),
        Cell::Value(Value::Chars(c)) => c.0.iter().copied().any(can_be_decimal),
        _ => false,
    });
    if columns.is_none() || !has_one {
        return Ok(columns);
    }
    db.columns(cursor, true)
}

/// The database with the texts of statements as characters, as [`Executing`] has them still:
/// the text of a statement is encoded with [`Texts`], in the character set in which the
/// connection is made, with the codes of its characters ([`Sql::codes`], `nls::encode_coded`).
/// The values of the host variables go as their bytes, and what comes back stays bytes: values,
/// messages and the names of columns (T0271).
struct InText<'d> {
    db: &'d mut dyn Database,
    texts: Texts,
    codes: Codes,
    /// The connection of the statement, and of each connection whether its user can ask for the parameters of a CALL ([`InText::can_ask`]).
    connection: &'d str,
    can_ask: &'d mut HashMap<String, bool>,
}

impl InText<'_> {
    /// The bytes of the text of a statement: with the codes which it has for some characters,
    /// and as [`Texts::put`] gives those of the others.
    fn chars(&self, text: &str) -> Answered<Chars> {
        nls::encode_coded(self.texts.0, text, &self.codes, |t| self.texts.put(t).map(|c| c.0)).map(Chars).map_err(Failed::Refused)
    }

    /// How what this database gives back is taken.
    fn back(&self) -> Back {
        Back { texts: self.texts, bytes: self.db.carries_bytes() }
    }

    /// See [`Database::charsets_differ`].
    fn charsets_differ(&self) -> bool {
        self.db.charsets_differ()
    }

    /// The failure as the database gave it, with its message as bytes (see [`Back::ending`]), and with `text`, the text of
    /// SQL which it parsed, in which the offset of its error counts; `None` where the call had no text, or one whose
    /// offset is not of a parse error (`execute_many`, whose offset is that of a row: `dpiErrorInfo.offset` of ODPI-C).
    fn failed(&self, f: Failed, text: Option<&str>) -> Failed {
        match f {
            Failed::Database { code, message, offset } => {
                let offset = offset.zip(text).map(|(o, t)| super::database::Offset { at: o.at, text: Some(t.to_string()) });
                Failed::Database { code, message, offset }
            }
            other => other,
        }
    }

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        // Another user may have other rights.
        self.can_ask.remove(self.connection);
        self.db.connect(user, password, using).map_err(|f| self.failed(f, None))
    }

    fn execute(&mut self, text: &str, binds: &mut [Bind]) -> Answered<u64> {
        let sent = self.chars(text)?;
        self.db.execute(&sent, binds).map_err(|f| self.failed(f, Some(text)))
    }

    fn execute_answered(&mut self, text: &str, binds: &mut [Bind], answers: &mut dyn cobaltite_plsql::Sql) -> Answered<u64> {
        let sent = self.chars(text)?;
        self.db.execute_answered(&sent, binds, answers).map_err(|f| self.failed(f, Some(text)))
    }

    fn execute_block_answered(&mut self, text: &str, binds: &mut [Bound], answers: &mut dyn cobaltite_plsql::Sql) -> Answered<u64> {
        let sent = self.chars(text)?;
        self.db.execute_block_answered(&sent, binds, answers).map_err(|f| self.failed(f, Some(text)))
    }

    /// Whether the user of the connection can have the database compile a block ([`compiled_only`]), for which it needs the right to execute
    /// DBMS_SQL: asked with a block which compiles, once for each connection.
    fn can_ask(&mut self) -> Answered<bool> {
        if let Some(&can) = self.can_ask.get(self.connection) {
            return Ok(can);
        }
        let can = compiled_so(self.execute(&compiling("BEGIN NULL; END;"), &mut []))?;
        self.can_ask.insert(self.connection.to_string(), can);
        Ok(can)
    }

    /// [`Database::parameters_of_call`].
    fn parameters_of_call(&mut self, text: &str, binds: &[Bind]) -> Answered<Parameters> {
        let sent = self.chars(text)?;
        self.db.parameters_of_call(&sent, binds)
    }

    /// Whether the database compiles the block `text`, which does nothing, with `binds`; `false` where it cannot be asked. An error of
    /// the database which is not of its text is `Err` ([`compiled_so`]).
    fn compiles(&mut self, text: &str, binds: &[Bound]) -> Answered<bool> {
        if !self.db.compiles_blocks() {
            return Ok(false);
        }
        compiled_so(self.chars(text).and_then(|sent| self.db.execute_block(&sent, &mut binds.to_vec())))
    }

    fn execute_many(&mut self, text: &str, rows: &[Vec<Bind>]) -> (u64, Answered<()>) {
        let text = match self.chars(text) {
            Ok(text) => text,
            Err(e) => return (0, Err(e)),
        };
        let (n, done) = self.db.execute_many(&text, rows);
        (n, done.map_err(|f| self.failed(f, None)))
    }

    fn returning(&mut self, text: &str, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let sent = self.chars(text)?;
        self.db.returning(&sent, binds, into).map_err(|f| self.failed(f, Some(text)))
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool]) -> Answered<()> {
        let sent = self.chars(text)?;
        self.db.open(cursor, &sent, binds, ahead, scrollable, locators, nationals, raws).map_err(|f| self.failed(f, Some(text)))
    }

    fn nationals(&mut self, cursor: &str, nationals: &[bool], raws: &[bool]) -> Answered<()> {
        self.db.nationals(cursor, nationals, raws).map_err(|f| self.failed(f, None))
    }

    /// Has the database parse a text ([`Database::parse`]).
    fn parse(&mut self, text: &str) -> Answered<()> {
        let sent = self.chars(text)?;
        self.db.parse(&sent).map_err(|f| self.failed(f, Some(text)))
    }

    /// The columns, each with its name as it is shown (its bytes stay in [`Described::name`]).
    fn describe(&mut self, text: &str) -> Answered<Vec<(String, Described)>> {
        let sent = self.chars(text)?;
        let described = self.db.describe(&sent).map_err(|f| self.failed(f, Some(text)))?;
        Ok(described.into_iter().map(|d| (self.texts.shown(&d.name), d)).collect())
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>> {
        self.db.scroll(cursor, to, into).map_err(|f| self.failed(f, None))
    }

    fn columns(&mut self, cursor: &str, decimal: bool) -> Answered<Option<Columns>> {
        self.db.columns(cursor, decimal).map_err(|f| self.failed(f, None))
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> super::database::Fetched {
        let (rows, ended) = self.db.fetch(cursor, n, into);
        (rows, ended.map_err(|f| self.failed(f, None)))
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.db.close(cursor).map_err(|f| self.failed(f, None))
    }

    fn commit(&mut self) -> Answered<()> {
        self.db.commit().map_err(|f| self.failed(f, None))
    }

    fn rollback(&mut self) -> Answered<()> {
        self.db.rollback().map_err(|f| self.failed(f, None))
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.db.disconnect().map_err(|f| self.failed(f, None))
    }

    /// A statement of LOBs without texts, as forgetting a locator.
    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        self.db.lob(op).map_err(|f| self.failed(f, None))
    }

    fn last_rowid(&self) -> Option<String> {
        self.db.last_rowid()
    }
}

/// A host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, which gets a RAW
/// column as its bytes, with no conversion (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31;
/// 23, 4.1.2.15, 4.1.2.22): its column is defined as RAW (`Database::open`).
fn is_raw<P>(h: &Host<P>) -> bool {
    h.handle.is_none() && h.external.as_ref().is_some_and(|e| e.kind.is_raw())
}

/// Why a FETCH is refused which puts the column `n` into `name` otherwise than another FETCH of the
/// same cursor (`of`), which `defined` its RAW columns: as bytes for a RAW host variable (`raw`), as
/// the hexadecimal characters of the other host variables otherwise (Pro*COBOL Programmer's Guide
/// 10.2, Table 4-9 on 4-31, note 3). The one would get what is for the other.
fn raws_differ(name: &str, n: usize, raw: bool, of: &str, defined: &str) -> String {
    const RAWS: &str = "host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW";
    let (this, other, comes, takes) = if raw {
        (format!("which is no {RAWS}"), "one", "as its bytes", "hexadecimal characters")
    } else {
        (format!("a {RAWS}"), "a host variable of another kind", "as hexadecimal characters", "its bytes")
    };
    format!("{name}, {this}, gets the column {n} of {of} into {other}, so that a RAW column is {defined} to come {comes}, where {name} takes {takes} (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31)")
}

/// The name of the cursor of the database of the declared cursor `key` (its source and name) in the runtime context
/// `context`, which is unique in the run: a cursor is one in each runtime context (12-7).
pub(super) fn cursor_name(context: Option<u64>, (source, name): &(usize, String)) -> String {
    format!("{} {source} {name}", context.map_or(String::new(), |c| c.to_string()))
}

/// The name of the cursor of the database of the cursor variable of a handle, which is unique in
/// the run (see [`Database`]).
pub(super) fn variable_cursor(handle: u64) -> String {
    format!("cursor variable {handle}")
}

/// It ended well: with the rows which it changed, for SQLERRD(3).
fn done(rows: Option<u64>) -> Answer {
    let rows = rows.map(|n| i32::try_from(n).unwrap_or(i32::MAX));
    Answer::of_database(None, Vec::new(), Ending { rows, ..Ending::default() })
}

/// The answer to a statement `text` which may have made a unit of PL/SQL: where that does not compile,
/// "Oracle9i generates a warning, not an error" (Pro*COBOL Programmer's Guide 10.2, 6-16), SQLWARN5 and
/// with it SQLWARN0 (8-8, 8-9), and SQLSTATE has the class of a warning, 01000 (Table 8-4). `settled`: it is
/// a static CREATE of a procedure, function, package or package body, which 8-9 names. For any other statement
/// the flag is the point USQ120; the database has executed the statement then, as only its warning tells it.
fn compiled(db: &mut InText<'_>, levels: &[(String, String)], settled: bool, text: &str) -> Done<Answer> {
    let mut a = done(None);
    if db.db.compiled_with_errors() {
        if !settled {
            let decide = |code: &str| decide_at(code, levels);
            decided(decide("USQ120"), format!(
                "not supported: the database executed and committed this statement with the warning ORA-24344, \"success with compilation \
                 error\", and no manual tells what SQLWARN and SQLSTATE have then: SQLWARN5 is for a static EXEC SQL CREATE of a PROCEDURE, \
                 FUNCTION, PACKAGE or PACKAGE BODY (Pro*COBOL Programmer's Guide 10.2, 8-9): {}",
                short(text)
            ))?;
        }
        a.ending.warnings.push(5);
        a.ending.state = Some("01000".into());
    }
    Ok(a)
}

/// How many rows the OPEN of the cursor fetches ahead ([`OracleOptions::rows_ahead`]): none where only host tables
/// take them ("PREFETCH values have no effect when doing array fetches, regardless of which value is assigned", 10.2, 14-26).
/// And none of a cursor FOR UPDATE, as CURRENT OF makes one too: "If you try to fetch from a FOR UPDATE cursor after a commit, Oracle9i
/// generates a Fetch out of Sequence error" (3-16), whatever ended the transaction, also a block or a procedure which it calls, so
/// that no row may be left at the client then. `Err` is why it is not known.
fn rows_ahead<P>(c: &Cursor<P>, for_update: bool, o: OracleOptions) -> Result<u32, String> {
    match o.rows_ahead() {
        Ok(0) => Ok(0),
        _ if for_update => Ok(0),
        _ if c.table_fetches && !c.row_fetches => Ok(0),
        Err(why) => Err(why),
        Ok(n) if c.scrolls => Err(format!("PREFETCH={n} for a scrollable cursor, of whose rows ahead no page tells which row's error comes when")),
        Ok(n) if c.table_fetches => Err(format!("PREFETCH={n} for a cursor which both FETCH statements for one row and FETCH statements for host tables take rows from")),
        Ok(n) if !c.row_fetches => Err(format!("PREFETCH={n} for a cursor which no FETCH of this program takes rows from")),
        Ok(n) => Ok(n),
    }
}

/// Errors of the execution of a query which are not of a row that it fetches ahead, though the database takes its text: locks, limits
/// of the session, an interrupt, packages whose state is lost, and a bind variable which is too long (ORA-01461).
const NOT_OF_A_ROW: [i32; 8] = [54, 60, 1000, 1013, 1461, 4021, 4068, 30006];

/// How an OPEN ended which fetched `ahead` rows ahead, for the message of a FETCH or CLOSE after it (`Executing::not_closed`).
fn ahead_failed(code: i32, ahead: u32) -> String {
    format!(
        "its OPEN, which fetches rows ahead and has their errors, ended with ORA-{:05} (PREFETCH={ahead}, 14-26; test SQLCODE after OPEN, or set PREFETCH=0)",
        code.abs()
    )
}

/// An error of a row at a FETCH of a cursor whose rows ahead are not known (`doubt`, [`rows_ahead`]) could have come at an
/// earlier statement, its OPEN or another FETCH: the point USQ121. The program is then told the error at this FETCH.
/// ORA-24390, "Unsupported scrollable cursor operation", is not of a row but of this FETCH of a query with a LONG column, for which
/// PREFETCH is off (10.2, 5-13, 14-26); so is ORA-01002.
fn ahead_settled(doubt: Option<&str>, e: &Failed, levels: &[(String, String)], text: &str) -> Done<()> {
    let (Some(why), Failed::Database { code, .. }) = (doubt, e) else { return Ok(()) };
    if matches!(*code, 1002 | 24390) {
        return Ok(());
    }
    decided(decide_at("USQ121", levels), format!(
        "not supported: the database gave the error ORA-{:05} for a row of this FETCH, and no manual tells at which statement the program \
         gets it, as the rows are fetched ahead: {why} (Pro*COBOL Programmer's Guide 10.2, 5-13, 14-26). PREFETCH=0 fetches each row \
         when it is wanted: {}",
        code.abs(),
        short(text)
    ))
}

/// The text of a statement without `FOR :n` or `FOR n` before it, which tells how many elements
/// of its tables it is for (Pro*COBOL Programmer's Guide 10.2, 7-12) and is not for the
/// database.
pub(super) fn without_for(text: &str) -> &str {
    let t = text.trim_start();
    let Some(rest) = t.get(..3).filter(|w| w.eq_ignore_ascii_case("FOR")).map(|_| &t[3..]) else { return text };
    if !rest.starts_with(char::is_whitespace) {
        return text;
    }
    let rest = rest.trim_start();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '$' | '#');
    let mut end = rest.char_indices().skip(1).find(|&(_, c)| !is_name(c)).map_or(rest.len(), |(i, _)| i);
    // `:GROUP.ITEM` (4-18), which can have blanks or a new line at the point (2-9).
    while let Some(item) = rest[end..].trim_start().strip_prefix('.').map(str::trim_start).filter(|item| rest.starts_with(':') && item.starts_with(is_name)) {
        end = rest.len() - item.trim_start_matches(is_name).len();
    }
    match rest.starts_with(':') || rest.starts_with(|c: char| c.is_ascii_digit()) {
        true => rest[end..].trim_start(),
        false => text,
    }
}

/// What the database gave, as an answer: an error of the database is its SQLCODE, SQLSTATE and
/// message; one which is not supported stops the run.
fn finish(back: Back, answered: Answered<Answer>, text: &str) -> Done<Answer> {
    match answered {
        Ok(a) => Ok(a),
        Err(Failed::Refused(why)) => wrong(format!("{why}: {text}")),
        Err(Failed::Database { code, message, offset }) => {
            let ending = back.ending(code, message, offset);
            Ok(Answer::of_database(None, Vec::new(), ending))
        }
    }
}

/// The ROWID which a FETCH of a cursor of CURRENT OF gets behind the columns, also as CHAR data, which is ASCII (SQL Language
/// Reference 23, "ROWID Pseudocolumn").
fn rowid_of(cell: Cell) -> Option<String> {
    match cell {
        Cell::Value(Value::Text(rowid)) => Some(rowid),
        Cell::Value(Value::Chars(c)) if c.ascii().is_some() => Some(String::from_utf8_lossy(&c.0).into_owned()),
        _ => None,
    }
}

/// Takes the ROWID behind the columns, which is none of them, from each row of a FETCH of a cursor of CURRENT OF, and keeps that of the
/// last: CURRENT OF is "the latest row returned by a FETCH" (Pro*COBOL Programmer's Guide 10.2, 7-13). Without a row there is none.
fn take_rowids(current_rows: &mut HashMap<(usize, String), String>, cursor: &(usize, String), rows: &mut [Vec<Cell>]) {
    current_rows.remove(cursor);
    for row in rows {
        match row.pop().and_then(rowid_of) {
            Some(rowid) => current_rows.insert(cursor.clone(), rowid),
            None => current_rows.remove(cursor),
        };
    }
}

/// FETCH or SELECT INTO with host tables of `most` elements which an error stopped after `rows`: "An error is detected while processing a
/// row" is one of the cases in which "fewer rows are returned", and SQLERRD(3) has the rows returned (Pro*COBOL
/// Programmer's Guide 10.2, 7-6; 8-9: "the number of rows processed successfully"). For FETCH `Executing` adds those of
/// the fetches before. The error can be of the row after the last element, which only tells whether there are too many.
fn stopped_at(back: Back, mut rows: Vec<Vec<Cell>>, most: usize, e: Failed, text: &str) -> Done<Answer> {
    rows.truncate(most);
    let mut answer = finish(back, Err(e), text)?;
    answer.ending.rows = i32::try_from(rows.len()).ok();
    answer.rows = Some(rows.into());
    Ok(answer)
}

/// The point USQ051 of behaviour no manual settles: what becomes of a value which a block of PL/SQL
/// (or CALL) gives a CHARF host variable, or an element of a host table of CHARF, and which is
/// longer than its bytes. The guide says it is cut with no exception and that the indicator gets
/// its length (Pro*COBOL Programmer's Guide 19c, 6.1.3.2 GUID-EDB24807, 6.5.2 GUID-DB2A26EF); bound
/// as it says, a CHAR of the bytes of the host variable or element (4.1.2.2 GUID-C6E97CC3, 6.6
/// GUID-F737A34F), Oracle Database Free 23.26.4 does otherwise, and the OCI guide leaves the size
/// PL/SQL gives the bind open (19c, GUID-2A4C92CD; T0384, T0387):
/// - NLS_LANG in the character set of the database: ORA-06502. For a host table also with a shorter
///   value, when a session with a larger bind parsed the block first (another character set, or a CHAR(2000)
///   of Cobaltite before T0387): Oracle shares that cursor, whose bind PL/SQL keeps at the larger size
///   ("host bind array too small"; measured in V$SQL_BIND_METADATA, T0387;
///   description oracle.rs, `a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`).
///   Cobaltite cannot tell it from another ORA-06502 of the block, so one which ends a block with
///   such a bind is the point ([`usq051_after`]).
/// - NLS_LANG in another one: the value comes back cut to the bytes, the indicator 0, with no sign
///   of it. Cobaltite cannot tell whether that happened, so a block with such a bind is the point
///   before it runs (this function).
///
/// At `measured` both go as Oracle did, with the notice. `charf`: the block has such a bind.
fn usq051_before(db: &InText<'_>, levels: &[(String, String)], charf: bool, text: &str) -> Done<()> {
    if !(charf && db.charsets_differ()) {
        return Ok(());
    }
    longer_charf(levels, format!(
        "not supported: a CHARF host variable or host table in a block of PL/SQL, with NLS_LANG in another character set than the \
         database: Oracle Database Free 23.26.4 gives back a value which the block gives it and which is longer than its bytes cut to \
         them, with the indicator 0, and Cobaltite cannot tell whether that happened; {}: {}",
        USQ051_WHY,
        short(text)
    ))
}

/// See [`usq051_before`]: after the block, which `done` tells how it ended. Only an ORA-06502 whose
/// text is that of a buffer too small ([`too_small`]) is the point; another one, such as a number
/// which TO_NUMBER cannot read, is the error of the block, which the program gets in SQLCODE.
fn usq051_after<T>(levels: &[(String, String)], texts: Texts, charf: bool, done: &Answered<T>, text: &str) -> Done<()> {
    let message = match done {
        Err(Failed::Database { code: 6502, message, .. }) if charf => texts.message(message),
        _ => return Ok(()),
    };
    let which = match too_small(&message) {
        Some(false) => return Ok(()),
        Some(true) => "a buffer or host bind array too small, which Oracle Database Free 23.26.4 gives",
        None => "in a language whose texts of ORA-06502 Cobaltite does not know (it knows those of English and Japanese), so that it \
                 cannot tell whether it is that of a buffer or host bind array too small, which Oracle Database Free 23.26.4 gives",
    };
    longer_charf(levels, format!(
        "not supported: the block of PL/SQL with a CHARF host variable or host table ended with ORA-06502 of {which}, with NLS_LANG in \
         the character set of the database, when the block gives one of them a value longer than its bytes, and for a host table also \
         with a shorter value when the database shares a cursor of the block which a larger bind parsed first; Cobaltite cannot tell \
         it from a variable of the block itself too small; {}: {}",
        USQ051_WHY,
        short(text)
    ))
}

/// Whether the text of an ORA-06502 is that of a buffer or host bind array too small, as Oracle
/// Database Free 23.26.4 gives it for a CHARF bind given a longer value (ledger T0384-afc.out,
/// T0387-afcm.out; in English, and in Japanese with NLS_LANG JAPANESE_JAPAN): `Some(true)`; another
/// ORA-06502 of those languages, `Some(false)`; a text of another language, `None`.
fn too_small(message: &str) -> Option<bool> {
    const TOO_SMALL: &[&str] = &["character string buffer too small", "host bind array too small", "文字列バッファが小さすぎます", "ホスト・バインド配列が小さ過ぎます"];
    const ORA_06502: &[&str] = &["numeric or value error", "value or conversion error", "数値または値のエラー", "値または変換エラー"];
    if TOO_SMALL.iter().any(|t| message.contains(t)) {
        Some(true)
    } else if ORA_06502.iter().any(|t| message.contains(t)) {
        Some(false)
    } else {
        None
    }
}

const USQ051_WHY: &str = "the Pro*COBOL Programmer's Guide (19c, 6.1.3.2 GUID-EDB24807, 6.5.2 GUID-DB2A26EF) says a longer value is cut with \
                          no exception and the indicator gets its length, and the OCI Programmer's Guide (19c, GUID-2A4C92CD) does not tell \
                          how large PL/SQL makes the bind";

/// Whether the block `t` may give a value to one of `binds` which is CHARF, which a block of PL/SQL
/// binds as a CHAR of its bytes ([`given_values`]).
fn charf_given(binds: &[Bind], t: &str) -> bool {
    let given = given_values(t);
    binds.iter().enumerate().any(|(i, b)| matches!(b.kind, BindKind::Char(_)) && given.get(i).copied().unwrap_or(true))
}

/// The point USQ056 of behaviour no manual settles: a value which a block of PL/SQL (or CALL) gives a
/// text bind variable, longer than the bind of the client, where NLS_LANG is not the database
/// character set. The database path binds it as a VARCHAR2 of 8191 characters of the client
/// (`TEXT_BIND` of oracle.rs), and Oracle Database Free 23.26.4 gives the value back cut to the
/// whole characters within those bytes, without an error (T0455; oracle.rs, `the_size_of_a_text_bind_in_each_character_set_t0455`);
/// the OCI guide leaves the size open (19c, GUID-2A4C92CD). The interpreter of
/// PL/SQL cuts it so and tells it ([`Database::text_cut`]): refused by default after the block, before
/// any host variable gets a value; with `measured` as Oracle did, with the notice. Through Oracle
/// itself (`plsql = "database"`) Cobaltite does not see the cut, only a value so long that it may be
/// one ([`Database::text_maybe_cut`], `Oracle::cut_given`): the same point, after the block, as the
/// cut leaves nothing else to see before or after it (T0506).
fn usq056_after(db: &mut InText<'_>, levels: &[(String, String)], text: &str) -> Done<()> {
    let decide = |code: &str| decide_at(code, levels);
    if let Some((long, bind)) = db.db.text_maybe_cut() {
        return decided(decide("USQ056"), format!(
            "not supported: a block of PL/SQL gave a text bind variable a value which came back with {long} bytes, with NLS_LANG in \
             another character set than the database: Oracle Database Free 23.26.4 gives a value longer than the {bind} bytes of the \
             bind of the client back cut to the whole characters within them, without an error, so that this value may be one cut, \
             and no manual tells how large that bind is (OCI Programmer's Guide 19c, GUID-2A4C92CD): {}",
            short(text)
        ));
    }
    let Some((long, cut)) = db.db.text_cut() else { return Ok(()) };
    decided(decide("USQ056"), format!(
        "not supported: a block of PL/SQL gave a text bind variable a value of {long} bytes, with NLS_LANG in another character set than \
         the database: Oracle Database Free 23.26.4 gives it back cut to the {cut} bytes of the bind of the client, without an error, \
         and no manual tells how large that bind is (OCI Programmer's Guide 19c, GUID-2A4C92CD): {}",
        short(text)
    ))
}

/// The point USQ068 of behaviour no manual settles: a value which a block of PL/SQL (or CALL) gives a
/// national bind variable (PIC N), longer than the bind of the client. The database path binds it as
/// an NVARCHAR2 of 8191 characters in the UTF-8 of the connection, and Oracle Database Free 23.26.4
/// gives a longer value back cut to whole characters, without an error, in every character set (T0535;
/// oracle.rs, `Oracle::national_given`); the OCI guide leaves the size open (19c, GUID-2A4C92CD).
/// Cobaltite sees only a value so long that it may be a cut one: refused by default after the block,
/// before any host variable gets a value; with `measured` the value as Oracle gave it, with the notice.
fn usq068_after(db: &mut InText<'_>, levels: &[(String, String)], text: &str) -> Done<()> {
    // The message names the 4 bytes below the bind, not the length which came back: Java, whose driver gives the whole
    // value, knows that length only in the character sets in which it cuts as OCI does (T0535).
    let Some((_, bind)) = db.db.national_maybe_cut() else { return Ok(()) };
    let below = bind - 4;
    decided(decide_at("USQ068", levels), format!(
        "not supported: a block of PL/SQL gave a national bind variable a value which came back with more than {below} bytes of UTF-8: Oracle \
         Database Free 23.26.4 gives a value longer than the {bind} bytes of the bind of the client back cut to whole characters, \
         without an error, in every character set, so that this value may be one cut, and no manual tells how large that bind is \
         (OCI Programmer's Guide 19c, GUID-2A4C92CD): {}",
        short(text)
    ))
}

/// The host variables which a block of the interpreter of PL/SQL left without a defined value (UPL002), by the place of each bind variable.
fn undefined_hosts<P>(db: &mut InText<'_>, place: impl Fn(usize) -> Option<usize>, hosts: &[&Host<P>]) -> Vec<String> {
    db.db.undefined_binds().into_iter().filter_map(|k| place(k).map(|i| hosts[i].name.clone())).collect()
}

/// The host table of `kind` whose elements have the binds `column`, for a block of PL/SQL.
fn table_of(kind: TableKind, column: &[Bind]) -> Bound {
    Bound::Table { kind, elements: column.iter().map(|b| b.value.clone()).collect(), declared: column.first().map_or(0, |b| b.declared) }
}

/// After a block or CALL: sets those of `reads` ([`raw_reads`]) which the interpreter of PL/SQL tells as only read (`Database::read_binds`), so
/// that [`is_taken`] and [`raw_kept`] see one list. The interpreter compiles a block once: a question before it would take the answers of the
/// description which the block needs.
fn joined(reads: &mut Vec<bool>, db: &mut InText<'_>) {
    let told = db.db.read_binds();
    reads.resize(reads.len().max(told.len()), false);
    for (read, told) in reads.iter_mut().zip(told) {
        *read |= told;
    }
}

/// A block of PL/SQL with host tables, executed, with the point USQ051 ([`usq051_before`]).
fn executed_block(db: &mut InText<'_>, levels: &[(String, String)], t: &str, given: &mut [Bound], reads: &mut Vec<bool>, answers: &mut dyn cobaltite_plsql::Sql, text: &str) -> Done<Answered<u64>> {
    let values = given_values(t);
    let charf = given.iter().enumerate().any(|(i, b)| {
        values.get(i).copied().unwrap_or(true)
            && match b {
                Bound::Table { kind: TableKind::Charf(_), .. } => true,
                Bound::One(b) => matches!(b.kind, BindKind::Char(_)),
                Bound::Table { .. } | Bound::Cursor(_) => false,
            }
    });
    usq051_before(db, levels, charf, text)?;
    let done = db.execute_block_answered(t, given, answers);
    joined(reads, db);
    usq051_after(levels, db.texts, charf, &done, text)?;
    usq056_after(db, levels, text)?;
    usq068_after(db, levels, text)?;
    Ok(done)
}

/// A block of PL/SQL or CALL without host tables, executed, with the point USQ051
/// ([`usq051_before`]).
fn executed_call(db: &mut InText<'_>, levels: &[(String, String)], t: &str, given: &mut [Bind], reads: &mut Vec<bool>, answers: &mut dyn cobaltite_plsql::Sql, text: &str) -> Done<Answered<u64>> {
    let charf = charf_given(given, t);
    usq051_before(db, levels, charf, text)?;
    let done = db.execute_answered(t, given, answers);
    joined(reads, db);
    usq051_after(levels, db.texts, charf, &done, text)?;
    usq056_after(db, levels, text)?;
    usq068_after(db, levels, text)?;
    Ok(done)
}


/// Whether the bind variable `k` (from 0) of a block of PL/SQL (or CALL) is a RAW which the block only
/// reads (`reads`, of [`raw_reads`]) and which came back as it was sent: its host variable gets nothing.
/// Else a VARRAW IN whose length field is less than its data would get its own bytes, and the rest of its
/// data would be the point USQ078, though the block gave it no value (T0526). One of no bytes is NULL for
/// PL/SQL, and may come back as either. So too any other one which was sent as NULL: nothing is returned for it, so that it does not
/// fill a VARCHAR2 with blanks ("If a NULL is returned", Pro*COBOL Programmer's Guide 10.2, 4-8; `Executing::null_into`).
fn raw_kept(reads: &[bool], k: usize, before: &Bind, after: &Bind) -> bool {
    fn bytes(b: &Bind) -> Option<&Chars> {
        b.value.as_ref().filter(|v| !v.0.is_empty())
    }
    (after.kind == BindKind::Raw || bytes(after).is_none()) && bytes(after) == bytes(before) && reads.get(k) == Some(&true)
}

/// Whether the host variable of the bind variable `k` takes the value which that came back with. USING may give one host variable for more
/// than one place-holder of a block of dynamic SQL ("each appearance must correspond to a host variable", Pro*COBOL Programmer's Guide
/// 10.2, 9-22; `USING :INTTAB, :II, :INTTAB`, 6-14). "Output (column) values are assigned to output host variables" (9-22): a place-holder
/// which the block only reads (`reads`, of [`raw_reads`]) gives none. Where one is left, or all have one value, the host variable takes
/// it. Else no page says which one it keeps, and `Err` has the place-holder which the point USQ125 takes: the last one in the text of those
/// which the block surely gives a value (`gives`) or which came back with another one than was sent. `sent`: the bind variable `j` as it
/// was sent, where it is of the host variable of `k`.
fn one_value<'b>(k: usize, given: &[Bind], sent: impl Fn(usize) -> Option<&'b Bind>, gives: &[Gives], reads: &[bool]) -> Result<bool, usize> {
    let all = (0..given.len()).filter_map(|j| sent(j).map(|before| (j, before)));
    let own: Vec<(usize, &Bind)> = all.filter(|&(j, _)| reads.get(j) != Some(&true)).collect();
    // The block only reads each of them.
    let Some(&(first, _)) = own.first() else { return Ok(true) };
    if own.iter().all(|&(j, _)| same_value(&given[first], &given[j])) {
        return Ok(own.iter().any(|&(j, _)| j == k));
    }
    let written = |&&(j, before): &&(usize, &Bind)| gives.get(j) == Some(&Gives::Surely) || !same_value(before, &given[j]);
    Err(own.iter().rev().find(written).map_or(first, |&(j, _)| j))
}

/// Whether the host variable `host` of the bind variable `k` takes the value which that came back with ([`one_value`]). Where its
/// place-holders came back with different ones, it is the point USQ125: refused, or the value of one of them, asked once for the
/// host variable.
#[allow(clippy::too_many_arguments)]
fn is_taken<'b>(k: usize, given: &[Bind], sent: impl Fn(usize) -> Option<&'b Bind>, gives: &[Gives], reads: &[bool], levels: &[(String, String)], host: &str, text: &str) -> Done<bool> {
    let last = match one_value(k, given, &sent, gives, reads) {
        Ok(taken) => return Ok(taken),
        Err(last) => last,
    };
    if (0..k).all(|j| sent(j).is_none()) {
        let written = |j: usize| gives.get(j) == Some(&Gives::Surely) || sent(j).is_some_and(|before| !same_value(before, &given[j]));
        let unchanged = (0..given.len()).any(|j| sent(j).is_some() && reads.get(j) != Some(&true) && !written(j));
        decided(decide_at("USQ125", levels), two_values(host, unchanged, text))?;
    }
    Ok(k == last)
}

/// Whether the text of a block tells that it gives the host variable of the bind variable `k` a value at another place-holder before `k` too
/// (the point USQ125). `hosts`: the host variable of each bind variable.
fn given_before(gives: &[Gives], hosts: &[&str], k: usize) -> bool {
    let surely = |j: usize| gives.get(j) == Some(&Gives::Surely);
    surely(k) && (0..k).any(|j| surely(j) && hosts[j].eq_ignore_ascii_case(hosts[k]))
}

/// Before a block of dynamic SQL (or CALL) `t` runs: refuses, by the point USQ125, one whose text gives a host variable of USING a value at two
/// place-holders ([`given_before`]), so that the database does nothing. Where the policy accepts the point, [`is_taken`] takes a value after the block.
fn refuse_two_places(t: &str, hosts: &[&str], levels: &[(String, String)], text: &str) -> Done<()> {
    let gives = gives(t);
    let Some(k) = (0..hosts.len()).find(|&k| given_before(&gives, hosts, k)) else { return Ok(()) };
    match decide_at("USQ125", levels) {
        Ok(Decision::Accept { .. }) => Ok(()),
        refused => decided(refused, two_places(hosts[k], text)),
    }
}

/// Whether two values of the same host variable are one: numbers by what they are, those of a CHAR without the blanks at their end,
/// which it has or not. Those of the others count, as the length field of a VARCHAR tells them.
fn same_value(a: &Bind, b: &Bind) -> bool {
    let of = |b: &Bind| b.value.as_ref().map(|v| v.0.as_slice()).filter(|v| !v.is_empty()).map(<[u8]>::to_vec);
    match (of(a), of(b)) {
        (Some(x), Some(y)) if a.kind == BindKind::Number => {
            let number = |v: &[u8]| std::str::from_utf8(v).ok().and_then(super::database::oracle_number);
            x == y || matches!((number(&x), number(&y)), (Some(x), Some(y)) if x.compare(y).is_eq())
        }
        (Some(x), Some(y)) if !matches!(a.kind, BindKind::Char(_)) => x == y,
        (Some(x), Some(y)) => {
            let end = |v: &[u8]| v.iter().rposition(|c| *c != b' ').map_or(0, |i| i + 1);
            x[..end(&x)] == y[..end(&y)]
        }
        (None, None) => true,
        _ => false,
    }
}

/// The refusal of [`refuse_two_places`], before the block.
fn two_places(host: &str, text: &str) -> String {
    format!("not supported: the block gives {host} a value at more than one place-holder, as USING has it for each of them (Pro*COBOL Programmer's Guide 10.2, 9-22), and no page says which value it keeps: give each of them its own host variable; the block was not executed: {text}")
}

/// The refusal of [`is_taken`], after the block. `unchanged`: one of them came back as it was sent, which an OUT parameter may do too. "Oracle9i rolls back changes automatically if your program terminates abnormally" (10.2, 3-14).
fn two_values(host: &str, unchanged: bool, text: &str) -> String {
    let gave = if unchanged { "a value at one place-holder, and may have given it that which came back as it was sent at another" } else { "two values" };
    format!("not supported: the block gave {host} {gave}, as USING has it for more than one place-holder (Pro*COBOL Programmer's Guide 10.2, 9-22), and no page says which one it keeps: give each of them its own host variable; the block was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT: {text}")
}

/// Why the place-holders `names` of the statement `prepared`, one for each appearance, and the host variables `hosts` of USING are not one for
/// one (the point USQ123); `text`: the statement which has USING. Where a place-holder appears more than once and USING has one host variable
/// for each name, what to write: the same one again, but where the block gives, or may give, it a value at two appearances ([`gives`]), as
/// one host variable cannot keep both (USQ125).
pub(super) fn not_one_for_one(prepared: &str, names: &[String], hosts: &[&str], text: &str) -> String {
    let mut distinct: Vec<&String> = Vec::new();
    for n in names {
        if !distinct.contains(&n) {
            distinct.push(n);
        }
    }
    let count = |n: &String| names.iter().filter(|m| *m == n).count();
    let again: Vec<&String> = distinct.iter().copied().filter(|n| count(n) > 1).collect();
    if again.is_empty() || distinct.len() != hosts.len() {
        return format!("not supported: bind variables which are not one for one with the host variables of USING, for which the manual does not tell what happens (Pro*COBOL Programmer's Guide 10.2, 9-11): {text}");
    }
    let is_block = gives_back(prepared);
    let gives = match bound_dynamic(prepared) {
        Ok((t, _)) if is_block => gives(&t),
        _ => Vec::new(),
    };
    let given = |n: &String| names.iter().zip(&gives).filter(|(m, g)| *m == n && **g != Gives::Not).count();
    let several: Vec<String> = again.iter().filter(|n| given(n) > 1).map(|n| format!(":{n}")).collect();
    let write = match several.is_empty() {
        true => {
            let using: Vec<&str> = names.iter().map(|n| hosts[distinct.iter().position(|d| *d == n).expect("it is one of them")]).collect();
            format!("write USING {}", using.join(", "))
        }
        false => format!(
            "give a host variable for each appearance, and a different one for each to which the block gives, or as an argument of a call may give, a value, as for {}",
            several.join(", ")
        ),
    };
    format!(
        "not supported: the place-holder {}, and each appearance must correspond to a host variable of USING, which has {} (Pro*COBOL Programmer's Guide 10.2, 9-11, 9-22): {write}; no page says what happens otherwise: {text}",
        again.iter().map(|n| format!(":{n} appears {} times", count(n))).collect::<Vec<_>>().join(", "),
        hosts.len()
    )
}

/// Whether `b` is a VARRAW or LONG VARRAW whose length field is less than the most of its data (`declared`).
/// Its value is two hexadecimal characters for each byte.
fn short_raw(b: &Bind) -> bool {
    b.kind == BindKind::Raw && b.value.as_ref().is_some_and(|v| v.0.len() / 2 < b.declared as usize)
}

/// Whether it counts for `b`, as an argument of a call, if its parameter is IN: a short RAW, and a text sent as NULL, which only a parameter
/// OUT or IN OUT returns ([`raw_kept`]).
fn asks_parameter(b: &Bind) -> bool {
    short_raw(b) || b.kind == BindKind::Text && b.value.is_none()
}

/// The scalars of `given`, `None` for a host table and a cursor variable.
fn scalars(given: &[Bound]) -> Vec<Option<&Bind>> {
    given.iter().map(|b| if let Bound::One(b) = b { Some(b) } else { None }).collect()
}

/// For each bind variable of the block of PL/SQL (or CALL) `t`, whether the block only reads it: by its
/// text ([`gives`]), and for a short VARRAW ([`short_raw`]) which is an argument of a call by its
/// parameter, IN or not; so too for one whose host variable USING gives for another place-holder which may get
/// a value ([`one_value`]; `hosts`: the host variable of each, nothing for a static block). No text tells that, so the database is asked before the block runs: it compiles,
/// and does not execute, the block with an expression in the place of the bind variable
/// ([`compiled_only`]; with a host table in the block, [`table_reads`]). Where it does not compile, or cannot be asked (a cursor variable
/// in the block, the interpreter of PL/SQL), the variable counts as one which gets a value, and the rest
/// of its data is the point USQ078 after the block (T0526). An error of the database which is not of the text of the
/// question is one of the statement ([`compiled_so`]). The interpreter of PL/SQL tells it after the block ([`joined`]).
fn raw_reads(db: &mut InText<'_>, t: &str, given: &[Option<&Bind>], hosts: &[&str]) -> Answered<Vec<bool>> {
    let gives = gives(t);
    let kinds: Option<Vec<BindKind>> = given.iter().map(|b| b.map(|b| b.kind)).collect();
    given
        .iter()
        .enumerate()
        .map(|(k, b)| match gives.get(k) {
            Some(Gives::Not) => Ok(true),
            Some(Gives::Perhaps) if b.is_some_and(asks_parameter) || given_again(&gives, hosts, k) => match &kinds {
                Some(kinds) if db.db.compiles_blocks() => match as_expression(db, t, kinds, k)? {
                    // The CALL of SQL takes a function which only SQL has, so that it runs; the question, a block of PL/SQL, tells nothing of
                    // the parameter. Refused before the CALL runs, as a NULL text or a short VARRAW may not be only read.
                    Expression::SqlOnly if is_call(t) => Err(Failed::Refused(SQL_ONLY_READ.into())),
                    told => Ok(told == Expression::Fits),
                },
                _ => Ok(false),
            },
            _ => Ok(false),
        })
        .collect()
}

/// What the answer to a question which has the database compile a block tells: that it compiles, or that it does not, by ORA-06550, "line
/// string, column string", the error of a text of PL/SQL which does not compile (Database Error Messages 19). Any other error, such as a
/// lost connection, tells nothing of the parameter, and is the program's. What cannot be asked (`Refused`) is not known, as where it does not compile.
fn compiled_so(asked: Answered<u64>) -> Answered<bool> {
    Ok(told_of_expression(asked)? == Expression::Fits)
}

/// What the database tells of a block with an expression in the place of a bind variable ([`compiled_only`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Expression {
    /// It compiles: the bind variable is only read.
    Fits,
    /// PLS-00363, "expression cannot be used as an assignment target" (Database Error Messages 19): the bind variable gets a value.
    IsAssigned,
    /// PLS-00204, "function or pseudo-column 'DECODE' may be used inside a SQL statement only" (Database Error Messages 19): the text has a
    /// function which only SQL has, so that the block of PL/SQL of the question cannot compile it, and tells nothing of a parameter. A SQL CALL
    /// takes it, so that it runs (measured: design/probes/procobol-calls/call-parse.txt).
    SqlOnly,
    /// Another error of the compilation, ORA-06550.
    NotCompiled,
    /// There is no such question.
    NotAsked,
}

/// [`compiled_so`] with what its error tells.
fn told_of_expression(asked: Answered<u64>) -> Answered<Expression> {
    match asked {
        Ok(_) => Ok(Expression::Fits),
        Err(Failed::Database { code: 6550, message, .. }) => {
            let has = |what: &str| message.0.windows(what.len()).any(|w| w == what.as_bytes());
            Ok(if has(PLS_00363) {
                Expression::IsAssigned
            } else if has(PLS_00204) {
                Expression::SqlOnly
            } else {
                Expression::NotCompiled
            })
        }
        Err(Failed::Refused(_)) => Ok(Expression::NotAsked),
        // Its offset would be one in the text of the question.
        Err(Failed::Database { code, message, .. }) => Err(Failed::Database { code, message, offset: None }),
    }
}

const PLS_00363: &str = "PLS-00363";
const PLS_00204: &str = "PLS-00204";

/// The refusal of a CALL with a host variable whose parameter the question does not tell, as the text has a function which only SQL has
/// (PLS-00204), before the CALL runs.
const SQL_ONLY_READ: &str = "not supported with a database yet: whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE";

/// Has the database compile the block or CALL `t` with an expression in the place of the bind variable `k`.
fn as_expression(db: &mut InText<'_>, t: &str, kinds: &[BindKind], k: usize) -> Answered<Expression> {
    match compiled_only(t, kinds, Some(k)) {
        Some(asked) => told_of_expression(db.execute(&asked, &mut [])),
        None => Ok(Expression::NotAsked),
    }
}

/// What the parameter of a bind variable of a CALL is ([`mode_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParameterMode {
    In,
    /// OUT, IN OUT, or the value of a function.
    Gives,
    /// The CALL compiles, or may do so, and nothing tells the parameter.
    Unknown,
    /// The same, as the text has a function which only SQL has (`Expression::SqlOnly`): the CALL of SQL takes it, and the question, a block of
    /// PL/SQL, tells nothing. Refused before the CALL runs, with CASE as the remedy.
    UnknownSqlOnly,
    /// The CALL does not compile: executed, it has the SQLCODE of the database.
    NotCompiled,
}

/// What the parameter of the bind variable `k` of the CALL `t` is: by the text (`gives`, [`gives`]), and for an argument of a routine by
/// questions which have the database compile, and not execute, the block of the CALL. Where the first one does not compile for another
/// reason than an assignment target or a function which only SQL has, `BEGIN NULL; END;` in its place tells whether this user can ask at all,
/// as the question needs DBMS_SQL ([`InText::can_ask`]). Then the same question with a variable for each bind variable tells whether the CALL
/// compiles: PLS-00363 can be of another argument too, as of the literal in `CALL P(1, :A)`.
fn mode_of(db: &mut InText<'_>, t: &str, gives: &[Gives], kinds: &[BindKind], k: usize) -> Answered<ParameterMode> {
    match gives.get(k) {
        Some(Gives::Not) => return Ok(ParameterMode::In),
        Some(Gives::Surely) => return Ok(ParameterMode::Gives),
        Some(Gives::Perhaps) | None => {}
    }
    let where_it_compiles = match as_expression(db, t, kinds, k)? {
        Expression::Fits => return Ok(ParameterMode::In),
        Expression::NotAsked => return Ok(ParameterMode::Unknown),
        Expression::SqlOnly => return Ok(ParameterMode::UnknownSqlOnly),
        Expression::IsAssigned => ParameterMode::Gives,
        Expression::NotCompiled if !db.can_ask()? => return Ok(ParameterMode::Unknown),
        Expression::NotCompiled => ParameterMode::Unknown,
    };
    let Some(asked) = compiled_only(t, kinds, None) else { return Ok(where_it_compiles) };
    Ok(match told_of_expression(db.execute(&asked, &mut []))? {
        Expression::Fits | Expression::NotAsked => where_it_compiles,
        Expression::SqlOnly => ParameterMode::UnknownSqlOnly,
        Expression::IsAssigned | Expression::NotCompiled => ParameterMode::NotCompiled,
    })
}

/// Whether a CALL gives none of its bind variables a value ([`only_read_by_call`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnlyRead {
    Yes,
    /// This one, from 0, gets a value, or may get one.
    No(usize),
    /// This one, from 0, may get one, and the database does not tell its parameter, as the text has a function which only SQL has.
    NoSqlOnly(usize),
    /// It does not compile.
    NotCompiled,
}

/// Whether the CALL `t` with the bind variables `given` only reads them, before it runs: first by its text, which needs no question, then by
/// its parameters, which the interpreter of PL/SQL tells itself.
fn only_read_by_call(db: &mut InText<'_>, t: &str, given: &[Bind]) -> Answered<OnlyRead> {
    let gives = gives(t);
    if let Some(k) = gives.iter().position(|g| *g == Gives::Surely) {
        return Ok(OnlyRead::No(k));
    }
    if gives.iter().all(|g| *g == Gives::Not) {
        return Ok(OnlyRead::Yes);
    }
    match db.parameters_of_call(t, given)? {
        Parameters::Read(reads) => return Ok(reads.iter().position(|read| !read).map_or(OnlyRead::Yes, OnlyRead::No)),
        Parameters::NotCompiled => return Ok(OnlyRead::NotCompiled),
        Parameters::NotTold => {}
    }
    let kinds: Vec<BindKind> = given.iter().map(|b| b.kind).collect();
    for k in 0..given.len() {
        match mode_of(db, t, &gives, &kinds, k)? {
            ParameterMode::In => {}
            ParameterMode::Gives | ParameterMode::Unknown => return Ok(OnlyRead::No(k)),
            ParameterMode::UnknownSqlOnly => return Ok(OnlyRead::NoSqlOnly(k)),
            ParameterMode::NotCompiled => return Ok(OnlyRead::NotCompiled),
        }
    }
    Ok(OnlyRead::Yes)
}

/// What to write in the place of a CALL with a descriptor which gives a value.
const NAME_IN_USING: &str = "name the host variables in USING";

/// The refusal of a CALL which succeeded although the database told that it does not compile, as where its routine was created between the
/// two. "Oracle9i rolls back changes automatically if your program terminates abnormally" (Pro*COBOL Programmer's Guide 10.2, 3-14).
fn ran_all_the_same(remedy: &str) -> String {
    format!("not supported: what the CALL gave its parameters, as the database compiled it when it ran, but not when it was asked: {remedy}; the CALL was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT")
}

/// Whether USING gives the host variable of the bind variable `k` for another place-holder too which may get a value.
fn given_again(gives: &[Gives], hosts: &[&str], k: usize) -> bool {
    hosts.get(k).is_some_and(|host| (0..hosts.len()).any(|j| j != k && hosts[j].eq_ignore_ascii_case(host) && gives.get(j).is_some_and(|g| *g != Gives::Not)))
}

/// [`raw_reads`] for a block or CALL with host tables or cursor variables. [`compiled_only`] cannot declare a host table: a PL/SQL table
/// fits only a parameter of its own type, but one which is a bind variable fits each. So the database gets the same bind variables, with
/// a block which does not execute `t` ([`not_reached`]). It is asked for a host variable which USING gives twice, and for a text or a host
/// table of texts of which something was sent as NULL ([`asks_bound`]). A host table is only read where each of its places only reads it.
fn table_reads(db: &mut InText<'_>, t: &str, given: &[Bound], hosts: &[&str]) -> Answered<Vec<bool>> {
    let mut reads = raw_reads(db, t, &scalars(given), hosts)?;
    let gives = gives(t);
    for (k, reads) in reads.iter_mut().enumerate() {
        if !*reads && gives.get(k) == Some(&Gives::Perhaps) && (given_again(&gives, hosts, k) || asks_bound(&given[k])) {
            let cursors: Vec<bool> = given.iter().map(|b| matches!(b, Bound::Cursor(_))).collect();
            let others: Vec<Bound> = given.iter().filter(|b| !matches!(b, Bound::Cursor(_))).cloned().collect();
            *reads = db.compiles(&without_cursors(&as_block(t, given.len()), k, &cursors), &others)?;
        }
    }
    Ok(reads)
}

/// [`asks_parameter`] for `b`, or whether it is a host table of VARCHAR2 with an element sent as NULL, which only what a block returns fills
/// with blanks ([`raw_kept`]). The elements of the other host tables keep what they have.
fn asks_bound(b: &Bound) -> bool {
    match b {
        Bound::One(b) => asks_parameter(b),
        Bound::Table { kind: TableKind::Varchar2, elements, .. } => elements.iter().any(Option::is_none),
        Bound::Table { .. } | Bound::Cursor(_) => false,
    }
}

/// The question [`not_reached`] for the bind variable `k` (from 0) without the cursor variables (`cursors`), which it would take as
/// opened by it: they are local variables, and the others have the numbers which are left.
fn without_cursors(t: &str, k: usize, cursors: &[bool]) -> String {
    let number = |i: usize| i - cursors.iter().take(i).filter(|c| **c).count();
    let is_cursor = |i: usize| i > 0 && cursors.get(i - 1) == Some(&true);
    let declared: String = (1..=cursors.len()).filter(|&i| is_cursor(i)).map(|i| format!("COBALTITE_B{i} SYS_REFCURSOR; ")).collect();
    let text = with_binds(t, |i| if is_cursor(i) { format!("COBALTITE_B{i}") } else { format!(":{}", number(i)) });
    format!("{}{declared}{}", if declared.is_empty() { "" } else { "DECLARE " }, not_reached(&text, number(k + 1) - 1))
}

/// The CALL `t` with `n` bind variables as a statement of PL/SQL, `CALL f(...) INTO :n` as `executing` writes it; a block as it is.
fn as_block(t: &str, n: usize) -> String {
    if !is_call(t) {
        return t.trim_end().to_string();
    }
    let t = without_comments(t);
    let routine = t.trim().get("CALL".len()..).unwrap_or_default().trim().trim_end_matches(';').trim_end();
    // INTO as the program has it in dynamic SQL: in any case, and with any blanks.
    let function = routine.strip_suffix(&format!(":{n}")).map(str::trim_end).and_then(|t| {
        let at = t.len().checked_sub("INTO".len())?;
        let is_word = t[..at].chars().next_back().is_none_or(|c| c.is_whitespace() || c == ')');
        (is_word && t[at..].eq_ignore_ascii_case("INTO")).then(|| t[..at].trim_end())
    });
    match function {
        Some(function) => format!(":{n} := {function};"),
        None => format!("{routine};"),
    }
}

/// `text` with a blank for each of its comments, which stand before CALL, between its words and at its end. Not in quotes.
pub(super) fn without_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let end = skipped(&chars, i);
        match (chars[i], chars.get(i + 1)) {
            ('-', Some('-')) | ('/', Some('*')) => out.push(' '),
            _ => out.extend(&chars[i..end]),
        }
        i = end;
    }
    out
}

/// The block `t` in a branch which is not taken, with the bind variable `k` (from 0) in parentheses: an expression, and the actual
/// parameter of OUT and IN OUT "must be a variable" (PL/SQL Language Reference 19, Table 8-2), so that it compiles only where `t` just reads `k`.
/// An element of a host table is one only in a CASE, as Oracle takes `(:1(2))` for IN OUT; a method such as `:1.COUNT` reads the table. It is nested, so without its autonomy ([`not_autonomous`]).
fn not_reached(t: &str, k: usize) -> String {
    let body = in_parentheses(not_autonomous(t).trim_end(), k + 1);
    format!("BEGIN IF SYSDATE IS NULL THEN {body}\nEND IF; END;")
}

/// A block of PL/SQL which has the database compile, but not execute, the block of PL/SQL (or CALL) `t`
/// with bind variables of `kinds`, the one `k` (from 0) as an expression of its type and the others, or without `k` all, as
/// local variables. The actual parameter of OUT and IN OUT "must be a variable" (PL/SQL Language Reference
/// 19, Table 8-2), PLS-00363, so that it compiles only where `t` just reads `k`. DBMS_SQL.PARSE parses a
/// statement, and runs only DDL statements (PL/SQL Packages and Types Reference 19, GUID-9723D6EA). `None`
/// for a text longer than a literal of PL/SQL, 32767 bytes. The block is nested in one with the local variables, so
/// without its autonomy ([`not_autonomous`]).
fn compiled_only(t: &str, kinds: &[BindKind], k: Option<usize>) -> Option<String> {
    let t = &not_autonomous(t);
    let mut declared = String::new();
    for (i, kind) in kinds.iter().enumerate().filter(|&(i, _)| Some(i) != k) {
        let data_type = match kind {
            BindKind::Number => "NUMBER",
            BindKind::Text => "VARCHAR2(32767)",
            BindKind::Char(_) => "CHAR(2000)",
            BindKind::National => "NVARCHAR2(2000)",
            BindKind::Date => "DATE",
            BindKind::Boolean => "BOOLEAN",
            BindKind::Raw => "RAW(32767)",
            // No bind variable has it.
            BindKind::Zoned(_) => return None,
            BindKind::Locator(LobType::Blob) => "BLOB",
            BindKind::Locator(LobType::Clob) => "CLOB",
            BindKind::Locator(LobType::Nclob) => "NCLOB",
            BindKind::Locator(LobType::Bfile) => "BFILE",
        };
        declared += &format!("COBALTITE_B{} {data_type}; ", i + 1);
    }
    let body = as_block(t, kinds.len());
    // No literal where another overloaded subprogram could take it (PL/SQL Language Reference 19, "Overloaded Subprograms").
    let expression = match k.map(|k| kinds[k]) {
        // Without one: each bind variable is a local variable.
        None => "",
        Some(BindKind::Number) => "TO_NUMBER('0')",
        Some(BindKind::Text) => "TO_CHAR(0)",
        Some(BindKind::Char(_)) => "'0'",
        Some(BindKind::National) => "TO_NCHAR(0)",
        Some(BindKind::Date) => "SYSDATE",
        Some(BindKind::Boolean) => "TRUE",
        Some(BindKind::Raw) => "HEXTORAW('00')",
        Some(BindKind::Zoned(_)) => return None,
        Some(BindKind::Locator(LobType::Blob)) => "EMPTY_BLOB()",
        Some(BindKind::Locator(LobType::Clob)) => "EMPTY_CLOB()",
        Some(BindKind::Locator(LobType::Nclob)) => "TO_NCLOB('0')",
        Some(BindKind::Locator(LobType::Bfile)) => "BFILENAME('0', '0')",
    };
    let body = with_binds(&body, |i| if k.is_some_and(|k| i == k + 1) { expression.to_string() } else { format!("COBALTITE_B{i}") });
    let declare = if declared.is_empty() { "" } else { "DECLARE " };
    let quoted = format!("{declare}{declared}BEGIN {body}\nEND;").replace('\'', "''");
    (quoted.len() <= 32767).then(|| compiling(&quoted))
}

/// The block which has the database compile the block `quoted`, a text of PL/SQL as a literal has it, and not execute it.
fn compiling(quoted: &str) -> String {
    format!(
        "DECLARE C INTEGER := DBMS_SQL.OPEN_CURSOR; BEGIN DBMS_SQL.PARSE(C, '{quoted}', DBMS_SQL.NATIVE); DBMS_SQL.CLOSE_CURSOR(C); \
         EXCEPTION WHEN OTHERS THEN DBMS_SQL.CLOSE_CURSOR(C); RAISE; END;"
    )
}

/// The block `text` with blanks for each PRAGMA AUTONOMOUS_TRANSACTION, which a nested block cannot have, only a "schema-level (not nested)
/// anonymous PL/SQL block" and a subprogram (PL/SQL Language Reference 19, "AUTONOMOUS_TRANSACTION Pragma"). It does not change which
/// parameters are OUT, and what is asked with this text is not executed. Not in quotes and comments, which can be between its words.
fn not_autonomous(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    // The words and signs of the text, and where they are.
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '#');
    let mut i = 0;
    while i < chars.len() {
        let next = chars.get(i + 1);
        let end = match chars[i] {
            '-' if next == Some(&'-') => (i..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len()),
            '/' if next == Some(&'*') => (i + 2..chars.len()).find(|&j| chars[j] == '*' && chars.get(j + 1) == Some(&'/')).map_or(chars.len(), |j| j + 2),
            c if c.is_whitespace() => i + 1,
            c => {
                let end = match c {
                    '\'' | '"' => literal_end(&chars, i),
                    c if is_word(c) => (i..chars.len()).find(|&j| !is_word(chars[j])).unwrap_or(chars.len()),
                    _ => i + 1,
                };
                pieces.push((i, end));
                end
            }
        };
        i = end;
    }
    let is = |chars: &[char], (from, to): (usize, usize), word: &str| chars[from..to].iter().collect::<String>().eq_ignore_ascii_case(word);
    for three in pieces.windows(3) {
        if is(&chars, three[0], "PRAGMA") && is(&chars, three[1], "AUTONOMOUS_TRANSACTION") && is(&chars, three[2], ";") {
            // The lines stay.
            chars[three[0].0..three[2].1].iter_mut().filter(|c| **c != '\n').for_each(|c| *c = ' ');
        }
    }
    chars.into_iter().collect()
}

/// The text `text` of [`bound`] with each place of the bind variable `:n` as an expression: in parentheses, and in a CASE with its subscript if it has one, but not before a method.
fn in_parentheses(text: &str, n: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let name: Vec<char> = format!(":{n}").chars().collect();
    let blank = |i: usize| (i..chars.len()).find(|&j| !chars[j].is_whitespace()).unwrap_or(chars.len());
    // What goes before each character, and at the end.
    let mut signs = vec![String::new(); chars.len() + 1];
    let mut i = 0;
    while i < chars.len() {
        let end = i + name.len();
        if !chars[i..].starts_with(&name) || chars.get(end).is_some_and(char::is_ascii_digit) {
            i = skipped(&chars, i);
            continue;
        }
        i = end;
        let next = blank(end);
        let (mut to, mut open, mut close) = (end, "(", ")");
        match chars.get(next) {
            Some('.') if chars.get(next + 1) != Some(&'.') => continue,
            Some('(') => {
                let (mut depth, mut j) = (0, next);
                while j < chars.len() {
                    match chars[j] {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    j = skipped(&chars, j);
                    if depth == 0 {
                        break;
                    }
                }
                (to, open, close) = (j, "(CASE WHEN 1 = 1 THEN ", " END)");
            }
            _ => {}
        }
        signs[end - name.len()].push_str(open);
        // Before what is there: the parentheses of a place in the subscript end first.
        signs[to].insert_str(0, close);
    }
    let mut out = String::new();
    for (sign, c) in signs.iter().zip(chars.iter().map(Some).chain([None])) {
        out += sign;
        out.extend(c);
    }
    out
}

/// The end of the quoted text or comment which begins at `i`, else the next character.
fn skipped(chars: &[char], i: usize) -> usize {
    match (chars[i], chars.get(i + 1)) {
        ('\'' | '"', _) => literal_end(chars, i),
        ('-', Some('-')) => (i..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len()),
        ('/', Some('*')) => (i + 2..chars.len()).find(|&j| chars[j] == '*' && chars.get(j + 1) == Some(&'/')).map_or(chars.len(), |j| j + 2),
        _ => i + 1,
    }
}

/// The text `text` of [`bound`] with `of(n)` for each bind variable `:n` outside of quotes and comments.
fn with_binds(text: &str, of: impl Fn(usize) -> String) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let digits = chars[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        let end = match chars[i] {
            ':' if digits > 0 => {
                let end = i + 1 + digits;
                out += &chars[i + 1..end].iter().collect::<String>().parse::<usize>().map_or_else(|_| chars[i..end].iter().collect::<String>(), &of);
                i = end;
                continue;
            }
            _ => skipped(&chars, i),
        };
        out.extend(&chars[i..end]);
        i = end;
    }
    out
}

/// Whether a block gives a bind variable a value, as its text tells ([`gives`]), from the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Gives {
    Not,
    /// It is an argument of a call, whose parameter may be OUT.
    Perhaps,
    Surely,
}

/// Whether the block of PL/SQL (or CALL) `text` may give each of its bind variables a value ([`gives`]).
pub(super) fn given_values(text: &str) -> Vec<bool> {
    gives(text).into_iter().map(|g| g != Gives::Not).collect()
}

/// For each bind variable of the block of PL/SQL (or CALL) `text`, in the order in which OCI takes
/// them by position (each name once, from its first place), whether the block may give it a value:
/// it is followed, after its indicator and a subscript, by `:=`; it follows INTO (of SELECT, FETCH,
/// RETURNING, EXECUTE IMMEDIATE) or OUT (of USING); or it is an argument of a call which is no
/// function of SQL that only reads its arguments (a procedure or function may have OUT
/// parameters), also by a quoted name ("MyProc"), one of a schema or package, or one with a database link. Elsewhere, as in an expression or VALUES, the block only reads it. What is not
/// known counts as given a value, so that USQ051 refuses rather than misses a cut (`usq051_before`).
/// The functions of UTL_RAW have only IN parameters (PL/SQL Packages and Types Reference 19, UTL_RAW).
fn gives(text: &str) -> Vec<Gives> {
    gives_at(text, &mut Vec::new())
}

/// A place of a bind variable in a block, by its name: what it gives ([`gives`]), and whether the block reads
/// the variable there, as USING IN OUT too.
struct Use {
    name: String,
    gives: Gives,
    reads: bool,
}

/// Whether the block `text` only gives the elements of its host table `name` values, by :=, INTO or OUT, in each
/// place, so that Oracle takes the table for OUT (measured on Oracle Database Free 23.26.4, T0656). Not where one is an
/// argument of a call, whose parameter the text does not tell.
pub(super) fn only_given(text: &str, name: &str) -> bool {
    let mut uses = Vec::new();
    gives_at(text, &mut uses);
    let name = name.trim_start_matches(':').to_uppercase();
    // A method, :T.COUNT, reads the table.
    let method = format!("{name}.");
    let mut of = uses.iter().filter(|u| u.name == name || u.name.starts_with(&method)).peekable();
    of.peek().is_some() && of.all(|u| u.name == name && u.gives == Gives::Surely && !u.reads)
}

/// [`gives`], with each place of each bind variable into `uses`, in the order of the text.
fn gives_at(text: &str, uses: &mut Vec<Use>) -> Vec<Gives> {
    use cobaltite_runtime::sql::{PLSQL_BEFORE_OPERAND as BEFORE_OPERAND, PLSQL_NO_CALL as NO_CALL, PLSQL_READ_ONLY as READ_ONLY};
    // Words after which a bind variable is no longer one of INTO.
    const END_INTO: &[&str] = &[
        "BEGIN", "ELSE", "END", "FROM", "GROUP", "HAVING", "LOOP", "ORDER", "RETURNING", "SELECT", "SET", "THEN", "USING", "VALUES", "WHEN",
        "WHERE",
    ];
    #[derive(PartialEq)]
    enum Token {
        Word(String),
        Bind(String, bool),
        Assign,
        Open,
        Close,
        End,
        /// A quoted identifier.
        Quoted,
        /// The dot or @ (of a database link) of a name which is not in one piece.
        Joint,
        /// A text literal.
        Text,
        Other,
    }
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '#' || c == '-' || !c.is_ascii();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            _ if c.is_whitespace() => i += 1,
            '\'' | '"' => {
                i = literal_end(&chars, i);
                tokens.push(if c == '"' { Token::Quoted } else { Token::Text });
            }
            // The range of a loop, which joins no name.
            '.' if chars.get(i + 1) == Some(&'.') => {
                tokens.push(Token::Other);
                i += 2;
            }
            '.' | '@' => {
                tokens.push(Token::Joint);
                i += 1;
            }
            '-' if chars.get(i + 1) == Some(&'-') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            ':' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Assign);
                i += 2;
            }
            ':' if chars.get(i + 1).is_some_and(|&c| is_name(c) && c != '-') => {
                // After another one, with a blank or none (Pro*COBOL Programmer's Guide 10.2, 2-5, 4-19), or after INDICATOR after one, it is its
                // indicator.
                let n = tokens.len();
                let indicator = matches!(tokens.last(), Some(Token::Bind(_, false)))
                    || (n >= 2 && matches!(&tokens[n - 1], Token::Word(w) if w == "INDICATOR") && matches!(tokens[n - 2], Token::Bind(..)));
                let end = host_name_end(&chars, i + 1);
                tokens.push(Token::Bind(chars[i + 1..end].iter().collect::<String>().to_uppercase(), indicator));
                i = end;
            }
            '(' => {
                tokens.push(Token::Open);
                i += 1;
            }
            ')' => {
                tokens.push(Token::Close);
                i += 1;
            }
            ';' => {
                tokens.push(Token::End);
                i += 1;
            }
            _ if is_name(c) && c != '-' => {
                let mut end = i + chars[i..].iter().take_while(|&&c| is_name(c) || c == '.').count();
                // A hyphen at the end is the sign in `1-(:A)`, which is no call.
                while chars[end - 1] == '-' {
                    end -= 1;
                }
                tokens.push(Token::Word(chars[i..end].iter().collect::<String>().to_uppercase()));
                i = end;
            }
            _ => {
                tokens.push(Token::Other);
                i += 1;
            }
        }
    }
    let mut names: Vec<String> = Vec::new();
    let mut given: Vec<Gives> = Vec::new();
    // For each open parenthesis, whether it is the arguments of a call which may give values.
    let mut calls: Vec<bool> = Vec::new();
    // And whether it can be a call or the index of a collection.
    let mut holds: Vec<bool> = Vec::new();
    let mut into = false;
    let mut into_depth = 0;
    // In a statement of SQL or a query, how many parentheses are open around it: a function which SQL calls has no OUT parameter (ORA-06572,
    // Database Error Messages 19), so that only INTO gives a value there. But the text does not tell a function from a collection of PL/SQL,
    // whose index PL/SQL works out before (measured at Oracle Database Free 23.26.4): a call in the parentheses of another name, ARR(F(:A)), counts as one of PL/SQL.
    let mut sql: Option<usize> = None;
    let word = |p: Option<usize>| match p.and_then(|p| tokens.get(p)) {
        Some(Token::Word(w)) => w.as_str(),
        _ => "",
    };
    // Whether the word at p is a piece of a longer name, such as "S".LENGTH or P@LINK, but not the first.
    let is_piece = |p: usize| match p.checked_sub(1).map(|q| &tokens[q]) {
        Some(Token::Joint) => true,
        Some(Token::Word(w)) => w.ends_with('.') && !w.ends_with(".."),
        _ => false,
    };
    // SELECT, INSERT and UPDATE are reserved words; DELETE and MERGE are not, so only where a statement surely begins. WITH begins no more than
    // the SELECT after it does, and is also in TIMESTAMP WITH TIME ZONE.
    let begins_sql = |p: usize, w: &str| {
        !is_piece(p)
            && match w {
                "SELECT" | "INSERT" | "UPDATE" => true,
                "DELETE" | "MERGE" => {
                    word(Some(p + 1)) == if w == "DELETE" { "FROM" } else { "INTO" }
                        && (p == 0 || tokens[p - 1] == Token::End || matches!(word(Some(p - 1)), "BEGIN" | "THEN" | "ELSE" | "LOOP"))
                }
                _ => false,
            }
    };
    // The clause USING (:A) of EXECUTE IMMEDIATE and OPEN comes after an operand, a call of a name USING does not.
    let is_using = |p: usize| match p.checked_sub(1).map(|q| &tokens[q]) {
        Some(Token::Bind(..) | Token::Close | Token::Quoted | Token::Text) => true,
        Some(Token::Word(w)) => !NO_CALL.contains(&w.as_str()) && !BEFORE_OPERAND.contains(&w.as_str()),
        _ => false,
    };
    for (p, token) in tokens.iter().enumerate() {
        if let Token::Word(w) = token {
            if sql.is_none() && begins_sql(p, w) {
                sql = Some(calls.len());
            }
            // The parentheses of a query are neither a call nor an index.
            if w == "SELECT" && p > 0 && tokens[p - 1] == Token::Open {
                calls.pop();
                calls.push(false);
                holds.pop();
                holds.push(false);
            }
        }
        match token {
            Token::Open => {
                // The last piece of a name of more pieces is that of no function of SQL.
                let joined = p > 0 && is_piece(p - 1);
                let call = match p.checked_sub(1).map(|q| &tokens[q]) {
                    Some(Token::Quoted) => true,
                    Some(Token::Word(w)) if w == "USING" && !joined => !is_using(p - 1),
                    Some(Token::Word(w)) => joined || !NO_CALL.contains(&w.as_str()) && !READ_ONLY.contains(&w.as_str()),
                    _ => false,
                };
                calls.push(call);
                holds.push(call || matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Close | Token::Bind(..))));
            }
            Token::Close => {
                calls.pop();
                holds.pop();
                sql = sql.filter(|depth| calls.len() >= *depth);
            }
            Token::End => {
                into = false;
                sql = None;
            }
            Token::Word(w) if w == "INTO" => {
                into = true;
                into_depth = calls.len();
            }
            // LIMIT of FETCH ... BULK COLLECT INTO (PL/SQL Language Reference 19, "FETCH Statement"), whose number the block reads. It is no
            // reserved word, so a target can have the name, after INTO or a comma (T0686).
            Token::Word(w) if w == "LIMIT" && !matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Text | Token::Other)) && !matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "INTO") => into = false,
            Token::Word(w) if END_INTO.contains(&w.as_str()) => into = false,
            Token::Bind(name, false) => {
                // After its indicator (:X:I or :X INDICATOR :I) and a subscript, :=.
                let mut q = p + 1;
                if matches!(tokens.get(q), Some(Token::Bind(_, true))) {
                    q += 1;
                } else if matches!(tokens.get(q), Some(Token::Word(w)) if w == "INDICATOR") && matches!(tokens.get(q + 1), Some(Token::Bind(..))) {
                    q += 2;
                }
                if tokens.get(q) == Some(&Token::Open) {
                    let mut depth = 0;
                    while let Some(t) = tokens.get(q) {
                        q += 1;
                        match t {
                            Token::Open => depth += 1,
                            Token::Close if depth == 1 => break,
                            Token::Close => depth -= 1,
                            _ => {}
                        }
                    }
                }
                let out = matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "OUT");
                let in_index = |depth: usize| calls.len() > depth && holds[depth..calls.len() - 1].contains(&true);
                let gets = match () {
                    _ if tokens.get(q) == Some(&Token::Assign) || into || out => Gives::Surely,
                    _ if calls.last() == Some(&true) && sql.is_none_or(in_index) => Gives::Perhaps,
                    _ => Gives::Not,
                };
                // In the subscript of a variable of INTO, INTO :A(:B(1)), it is read.
                let subscript = into && calls.len() > into_depth;
                let in_out = out && matches!(p.checked_sub(2).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "IN");
                uses.push(Use { name: name.clone(), gives: gets, reads: gets == Gives::Not || in_out || subscript });
                match names.iter().position(|n| n == name) {
                    Some(at) => given[at] = given[at].max(gets),
                    None => {
                        names.push(name.clone());
                        given.push(gets);
                    }
                }
            }
            _ => {}
        }
    }
    given
}
/// The decision at USQ051 (`executed_block`): the refusal at `place`, or nothing after the notice
/// of the value measured on Oracle Database Free.
fn longer_charf(levels: &[(String, String)], place: String) -> Done<()> {
    let decide = |code: &str| decide_at(code, levels);
    decided(decide("USQ051"), place)
}

/// The decision `d` at a point: the refusal at `place`, or nothing after the notice of the value
/// measured on Oracle Database Free.
fn decided(d: Result<Decision<'static>, String>, place: String) -> Done<()> {
    match d {
        Err(defect) => wrong(format!("{place} ({defect})")),
        Ok(d) => match d.noted() {
            Ok(_) => Ok(()),
            Err(r) => wrong(r.with(&place)),
        },
    }
}

/// SELECT INTO host tables which found fewer rows than the smallest table has, but some. FETCH
/// then is NOT FOUND, "The end of the active set is reached" (Pro*COBOL Programmer's Guide 10.2,
/// 7-6; Pro*C/C++ Programmer's Guide 19c, 8.4.3); for SELECT INTO no guide tells what SQLLIB
/// gives, and the answers ask for its `sqlcode` too (see `several_rows`).
fn fewer_rows(n: usize, most: usize) -> String {
    format!(
        "not supported: SELECT INTO host tables of {most} rows which finds {n}, as no guide tells what Pro*COBOL gives then \
         (Pro*COBOL Programmer's Guide 8.1.5 to 26, \"Selecting into Tables\", 10.2, 7-5; Pro*C/C++ Programmer's Guide \
         19c, 8.4; OCI Programmer's Guide 19c, OCIStmtExecute)"
    )
}

/// INSERT, UPDATE, DELETE or MERGE with host tables, executed once for all `rows` (Pro*COBOL
/// Programmer's Guide 10.2, 7-9 to 7-12): SQLERRD(3) has the rows which it processed, also those
/// before the row which stopped it with an error, as "Processing stops at the row that caused the
/// error, so SQLERRD(3) gives the number of rows processed successfully" (7-6).
fn many(db: &mut InText<'_>, t: &str, rows: &[Vec<Bind>], first: &str, not_found: i32, mode: Option<Mode>) -> Answered<Answer> {
    let (n, done) = db.execute_many(t, rows);
    match done {
        Ok(()) => Ok(changed(first, n, not_found, mode)),
        Err(Failed::Database { code, message, offset }) => {
            let ending = Ending { rows: i32::try_from(n).ok(), ..db.back().ending(code, message, offset) };
            Ok(Answer::of_database(None, Vec::new(), ending))
        }
        Err(e) => Err(e),
    }
}

/// It ended well, with the rows which INSERT, UPDATE, DELETE or MERGE changed, `first` the first
/// word of its text. UPDATE and DELETE of no rows are NOT FOUND, as "Oracle9i cannot find a row
/// that meets your WHERE-clause search condition" (Pro*COBOL Programmer's Guide 10.2, 8-7), "the
/// DELETE statement sets the NOT FOUND condition, because no rows meet the search condition" (8-15);
/// INSERT of no rows is +100 with MODE=ANSI, ANSI14 or ANSI13 (8-7), and so with MODE=ORACLE not.
/// MERGE of no rows: the manual does not tell it (it has no MERGE), and it ends well.
fn changed(first: &str, n: u64, not_found: i32, mode: Option<Mode>) -> Answer {
    let mut a = done(Some(n));
    if n == 0 {
        match first {
            "UPDATE" | "DELETE" => a.ending.code = not_found,
            "INSERT" if mode.is_some_and(|m| m != Mode::Oracle) => a.ending.code = 100,
            _ => {}
        }
    }
    a
}

fn item_name(host: &str) -> ItemName {
    let text = host.trim_start_matches(':').to_string();
    ItemName { name: text.to_uppercase(), text, groups: Vec::new(), subscripts: Vec::new() }
}

/// The name of element `n` (from 1) of a host table, as an answer writes it: `"EMP-NAME(1)"`.
fn item_name_at(host: &str, n: u64) -> ItemName {
    let one = item_name(host);
    ItemName { text: format!("{}({n})", one.text), name: one.name, groups: one.groups, subscripts: vec![n] }
}

/// What a block of PL/SQL with host tables gave back, for its host variables: one item for a
/// scalar, and for a host table an item for each element which its PL/SQL table has after the
/// block, as `"EMP-NAME(1)"`. A host table of the block which is not bound to a parameter keeps
/// its elements, as none comes back. `columns`: what each host variable sent, for [`raw_kept`].
#[allow(clippy::too_many_arguments)]
fn table_sets<P>(back: Back, t: &str, levels: &[(String, String)], reads: &[bool], places: &[Option<usize>], columns: &[Vec<Bind>], given: &[Bound], hosts: &[&Host<P>], text: &str) -> Done<Vec<(ItemName, Option<Value>)>> {
    let mut sets = Vec::new();
    // What the element `n` (from 0) of the bind variable `j` was sent as and came back as, where it is of the host variable `i`.
    let one = |i: usize, j: usize, n: usize| -> Option<(&Bind, Bind)> {
        let at = places[j].filter(|&at| hosts[at].name.eq_ignore_ascii_case(&hosts[i].name))?;
        let before = columns[at].get(n)?;
        match &given[j] {
            Bound::Cursor(_) => None,
            Bound::One(b) => (n == 0).then(|| (before, b.clone())),
            Bound::Table { elements, .. } => Some((before, Bind { value: elements.get(n)?.clone(), ..before.clone() })),
        }
    };
    let gives = gives(t);
    let taken = |i: usize, k: usize, n: usize| -> Done<bool> {
        let all: Vec<Option<(&Bind, Bind)>> = (0..places.len()).map(|j| one(i, j, n)).collect();
        let Some((_, own)) = &all[k] else { return Ok(true) };
        let after: Vec<Bind> = all.iter().map(|b| b.as_ref().map_or_else(|| own.clone(), |(_, a)| a.clone())).collect();
        is_taken(k, &after, |j| all[j].as_ref().map(|(b, _)| *b), &gives, reads, levels, &hosts[i].name, text)
    };
    for (k, (p, b)) in places.iter().zip(given).enumerate() {
        let Some(i) = p else { continue };
        let host = hosts[*i].name.as_str();
        match b {
            // The database keeps it, as the cursor of its name.
            Bound::Cursor(_) => {}
            Bound::One(_) if !taken(*i, k, 0)? => {}
            Bound::One(b) if raw_kept(reads, k, &columns[*i][0], b) => {}
            Bound::One(b) => {
                let value = match &b.value {
                    None => None,
                    Some(v) => Some(back.value(v, b.kind).or_else(wrong)?),
                };
                sets.push((item_name(host), value));
            }
            Bound::Table { kind, elements, .. } => {
                let kind = match kind {
                    TableKind::Number => BindKind::Number,
                    TableKind::Raw => BindKind::Raw,
                    TableKind::Char | TableKind::Charf(_) | TableKind::Varchar2 => BindKind::Text,
                };
                for (j, e) in elements.iter().enumerate() {
                    let after = Bind { value: e.clone(), kind, declared: 0 };
                    if !taken(*i, k, j)? || columns[*i].get(j).is_some_and(|before| raw_kept(reads, k, before, &after)) {
                        continue;
                    }
                    let value = match e {
                        None => None,
                        Some(v) => Some(back.value(v, kind).or_else(wrong)?),
                    };
                    sets.push((item_name_at(host, j as u64 + 1), value));
                }
            }
        }
    }
    Ok(sets)
}

/// INSERT, UPDATE or DELETE with RETURNING ... INTO, whose text ends with the bind variables of INTO, one for each of `returning`:
/// the row which it returned, and how it ended.
#[allow(clippy::too_many_arguments)]
fn returned_row(db: &mut InText<'_>, t: &str, binds: &[Bind], returning: &[Returning], first: &str, nothing_found: i32, mode: Option<Mode>, text: &str) -> Done<Answer> {
    let back = db.back();
    let (count, rows) = match db.returning(t, binds, returning) {
        Ok(r) => r,
        Err(Failed::Database { code, message, offset }) => {
            let ending = back.ending(code, message, offset);
            return Ok(Answer::of_database(None, Vec::new(), ending));
        }
        Err(Failed::Refused(why)) => return wrong(format!("{why}: {text}")),
    };
    let ending = changed(first, count, nothing_found, mode).ending;
    match rows.as_slice() {
        [] if ending.code != 0 => Ok(Answer::of_database(None, Vec::new(), ending)),
        [one] => {
            let mut row = Vec::new();
            for (v, r) in one.iter().zip(returning) {
                row.push(match (v, r) {
                    (None, _) => Cell::Null,
                    (Some(v), Returning::Number) => Cell::Value(back.value(v, BindKind::Number).or_else(wrong)?),
                    (Some(v), Returning::Text) => Cell::Value(back.value(v, BindKind::Text).or_else(wrong)?),
                    (Some(v), Returning::National) => Cell::Value(back.value(v, BindKind::National).or_else(wrong)?),
                    (Some(v), Returning::Boolean) => Cell::Boolean(v.ascii().is_some_and(|t| t.eq_ignore_ascii_case("TRUE"))),
                    (Some(v), Returning::Raw) => Cell::Value(Value::Bytes(v.0.clone())),
                    (Some(_), Returning::Lob(..)) => Cell::Value(Value::Text(String::new())),
                    (Some(_), Returning::Date) => unreachable!("a DATE is asked for by a block of the interpreter only"),
                });
            }
            Ok(Answer::of_database(Some(vec![row]), Vec::new(), ending))
        }
        // No row without NOT FOUND: only MERGE does that (Oracle Database Free 23ai,
        // docs/unspecified-behaviour.md, USQ013 retired), whose RETURNING the grammar
        // does not take; UPDATE and DELETE of no row end with NOT FOUND above.
        [] => wrong(format!("RETURNING returned no row and the statement did not end with NOT FOUND, which only MERGE does, whose RETURNING Cobaltite does not take: a defect of Cobaltite: {text}")),
        // The server returns them all, ODPI-C with no error: see `RETURNING_ROWS`.
        _ => wrong(format!("{RETURNING_ROWS}: {text}")),
    }
}

/// How what the database gives back is taken (T0271 S2b). With a connection in the character set
/// of NLS_LANG (`bytes`, `Executing::exact`) a text is its bytes (`Value::Chars`), which go into a
/// host variable as they are, and so is the message of an error (Pro*COBOL Programmer's Guide
/// 12.2, 4-33; 10.2, 8-9). Otherwise, with a connection in UTF-8 (no NLS_LANG, or one which is not
/// supported) or the interpreter of PL/SQL, whose texts are characters, a text is its characters,
/// decoded strictly from the bytes of `texts`, which the program takes as it takes its own: one
/// which is not ASCII is refused without NLS_LANG, and with the interpreter what would not come
/// back as the same bytes is refused (`Executing::host_bytes`, `Executing::fetched_text`).
#[derive(Clone, Copy)]
struct Back {
    texts: Texts,
    bytes: bool,
}

impl Back {
    /// What a bind variable of `kind` got back, as a value; a number is ASCII, and a national text
    /// its characters, from its AL16UTF16 (`BindKind::National`); a RAW its bytes, from the hexadecimal
    /// characters of the bind (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; T0526).
    fn value(self, chars: &Chars, kind: BindKind) -> Result<Value, String> {
        let number = kind == BindKind::Number;
        match (number, chars.ascii()) {
            _ if kind == BindKind::National => national_text(chars).map(Value::Text),
            (_, t) if kind == BindKind::Raw => {
                t.and_then(super::database::raw_bytes).map(Value::Bytes).ok_or_else(|| format!("internal error: the RAW which a block of PL/SQL gave back came as {chars:?}, which is not hexadecimal (Back::value)"))
            }
            (false, _) if self.bytes => Ok(Value::Chars(chars.clone())),
            (false, _) => self.texts.received(chars).map(Value::Text),
            (true, Some(t)) => super::database::oracle_value(t).ok_or_else(|| format!("the number {t} which a block of PL/SQL gave back is no NUMBER of Oracle (SQL Language Reference 23, 2-12)")),
            (true, None) => Err(format!("the number {chars:?} which a block of PL/SQL gave back is no NUMBER of Oracle (SQL Language Reference 23, 2-12)")),
        }
    }

    /// An error of the database: its SQLCODE, SQLSTATE, and its message as it is shown, and as
    /// its bytes, which SQLERRMC and CALL "SQLGLM" then get as they are; without them the message
    /// is encoded as a text of the program (`message_start_in`).
    /// With the offset of the parse error which the database gave, where it is known in which text (SQLERRD(5), see
    /// `Executing::parse_offset`).
    fn ending(self, code: i32, message: Chars, offset: Option<super::database::Offset>) -> Ending {
        let offset = offset.and_then(|o| o.text.map(|t| (o.at, t)));
        Ending {
            code: -code,
            state: Some(state_of_ora(code).into()),
            message: Some(self.texts.message(&message)),
            message_chars: self.bytes.then_some(message),
            offset: offset.as_ref().map(|(at, _)| *at),
            offset_in: offset.map(|(_, t)| t),
            ..Ending::default()
        }
    }
}

/// The words of a text outside quotes, with where each is and how deep in parentheses, and
/// where the commas outside parentheses are.
fn words_at(text: &str) -> (Vec<(usize, usize, String)>, Vec<usize>) {
    let (mut words, mut commas) = (Vec::new(), Vec::new());
    let (mut depth, mut quote, mut start) = (0usize, None::<char>, None::<usize>);
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '#');
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        if is_word(c) {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            if depth == 0 {
                words.push((s, i, text[s..i].to_ascii_uppercase()));
            }
        }
        match c {
            '\'' | '"' => quote = Some(c),
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => commas.push(i),
            _ => {}
        }
    }
    (words, commas)
}

/// The query of a cursor of CURRENT OF, with FOR UPDATE, which Pro*COBOL adds (G 3-16), and with
/// the ROWID of each row as its last column. It is for one table ([`of_one_table`]).
fn with_rowid(query: &str) -> Result<String, String> {
    of_one_table(query)?;
    let (words, _) = words_at(query);
    let Some(&(at, _, _)) = words.iter().find(|w| w.2 == "FROM") else {
        return Err("not supported with a database yet: CURRENT OF a cursor whose query has no FROM".into());
    };
    let for_update = words.windows(2).any(|w| w[0].2 == "FOR" && w[1].2 == "UPDATE");
    let more = if for_update { "" } else { " FOR UPDATE" };
    Ok(format!("{}, ROWIDTOCHAR(ROWID) {}{more}", query[..at].trim_end(), query[at..].trim_end()))
}

/// Whether the query of a cursor of CURRENT OF is of one table: "You cannot use the CURRENT OF
/// clause with a cursor declared with a join since internally, the CURRENT OF mechanism uses the
/// ROWID pseudocolumn and there is no way to specify which table the ROWID relates to" (Pro*COBOL
/// Programmer's Guide 10.2, 5-12). A list of tables after FROM is a join too, and so are UNION,
/// INTERSECT, MINUS and EXCEPT, whose rows have no one table either.
pub(super) fn of_one_table(query: &str) -> Result<(), String> {
    let (words, commas) = words_at(query);
    let ends = ["WHERE", "GROUP", "ORDER", "FOR", "CONNECT", "START", "HAVING", "MODEL", "WINDOW", "FETCH", "OFFSET"];
    let Some(from) = words.iter().position(|w| w.2 == "FROM") else { return Ok(()) };
    let end = words[from + 1..].iter().position(|w| ends.contains(&w.2.as_str())).map_or(query.len(), |i| words[from + 1 + i].0);
    let (at, _, _) = words[from];
    let several = commas.iter().any(|&c| c > at && c < end) || words.iter().any(|w| ["JOIN", "UNION", "INTERSECT", "MINUS", "EXCEPT"].contains(&w.2.as_str()));
    match several {
        true => Err("not allowed: CURRENT OF a cursor of more than one table, as its ROWID is not of one table (Pro*COBOL Programmer's Guide 10.2, 5-12)".into()),
        false => Ok(()),
    }
}

/// Whether CURRENT OF `name` is of the cursor which goes by `key`: "only the first 31 characters are significant" (Pro*COBOL
/// Programmer's Guide 10.2, 5-9), as the name in the text of the statement is whole.
pub(super) fn is_cursor(key: &str, name: &str) -> bool {
    key.eq_ignore_ascii_case(name) || key.chars().count() == 31 && key.eq_ignore_ascii_case(&name.chars().take(31).collect::<String>())
}

/// Where `CURRENT OF name` is in a text, and the name.
pub(super) fn current_of(text: &str) -> Option<(usize, usize, String)> {
    let (words, _) = words_at(text);
    words.windows(3).find(|w| w[0].2 == "CURRENT" && w[1].2 == "OF").map(|w| (w[0].0, w[2].1, w[2].2.clone()))
}

/// The name of AT in a CONNECT.
#[derive(Debug, PartialEq, Eq)]
enum Named {
    Literal(String),
    /// The name of a host variable, without its colon.
    Host(String),
}

/// AT of CONNECT after the user and the password, `CONNECT ... AT { name | :host } USING ...`
/// (Pro*COBOL Programmer's Guide 10.2, 3-4, 3-5, E-12); `None` without it.
fn connect_at(text: &str) -> Option<Named> {
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '$' | '#');
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            // A literal, which has no AT.
            q @ ('\'' | '"') => {
                i += 1;
                while i < chars.len() && chars[i] != q {
                    i += 1;
                }
                i += 1;
            }
            c if is_name(c) || c == ':' => {
                let start = i;
                i += 1;
                while i < chars.len() && is_name(chars[i]) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if !word.eq_ignore_ascii_case("AT") {
                    continue;
                }
                while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                    i += 1;
                }
                let host = chars.get(i) == Some(&':');
                let from = if host { i + 1 } else { i };
                let end = from + chars[from..].iter().take_while(|&&c| is_name(c)).count();
                let name: String = chars[from..end].iter().collect();
                return Some(if host { Named::Host(name) } else { Named::Literal(name) });
            }
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ROWID behind the columns goes from each row of a FETCH, and CURRENT OF is "the latest row returned by a FETCH statement"
    /// (Pro*COBOL Programmer's Guide 10.2, 7-13); a FETCH of no row leaves none (5-12). At a database, also in Java:
    /// `current_of_after_a_fetch_of_host_tables_7_13`.
    #[test]
    fn the_row_of_current_of_is_the_last_of_a_fetch_7_13() {
        let text = |t: &str| Cell::Value(Value::Text(t.into()));
        let (cursor, other) = ((0, "C1".to_string()), (0, "C2".to_string()));
        let mut current = HashMap::from([(cursor.clone(), "AAA0".to_string()), (other.clone(), "BBB0".to_string())]);
        let mut rows = vec![vec![text("1"), text("AAA1")], vec![text("2"), text("AAA2")], vec![text("3"), text("AAA3")]];
        take_rowids(&mut current, &cursor, &mut rows);
        assert!(rows.iter().all(|r| r.len() == 1), "a ROWID is left behind the columns");
        assert_eq!(current.get(&cursor).map(String::as_str), Some("AAA3"));
        take_rowids(&mut current, &cursor, &mut []);
        assert_eq!(current.get(&cursor), None);
        assert_eq!(current.get(&other).map(String::as_str), Some("BBB0"));
    }

    /// Which bind variables of a block of PL/SQL it may give a value (`given_values`), for USQ051
    /// with NLS_LANG in another character set than the database (Pro*COBOL Programmer's Guide 19c,
    /// 6.1.3.2 GUID-EDB24807; T0387): `:=`, INTO, OUT and the arguments of a call may; an
    /// expression, VALUES, a function of SQL which only reads, strings and comments do not.
    /// T0526: the block which asks the database, by compiling only, whether a bind variable is an IN argument: DBMS_SQL.PARSE
    /// runs only DDL statements (PL/SQL Packages and Types Reference 19, GUID-9723D6EA), and the actual parameter of OUT and IN
    /// OUT must be a variable (PL/SQL Language Reference 19, Table 8-2). Quotes and comments stay. The same cases in Java:
    /// `binds_a_block_may_give_values_in_java_guid_edb24807`; at a database `a_raw_in_a_block_or_call_t0526`.
    #[test]
    fn a_block_compiled_and_not_executed_guid_9723d6ea() {
        let asked = |inner: &str| {
            Some(format!(
                "DECLARE C INTEGER := DBMS_SQL.OPEN_CURSOR; BEGIN DBMS_SQL.PARSE(C, '{inner}', DBMS_SQL.NATIVE); DBMS_SQL.CLOSE_CURSOR(C); \
                 EXCEPTION WHEN OTHERS THEN DBMS_SQL.CLOSE_CURSOR(C); RAISE; END;"
            ))
        };
        assert_eq!(
            compiled_only("BEGIN P(:1, :2, 'it''s :1'); /* :1 */ END;", &[BindKind::Raw, BindKind::Number], Some(0)),
            asked("DECLARE COBALTITE_B2 NUMBER; BEGIN BEGIN P(HEXTORAW(''00''), COBALTITE_B2, ''it''''s :1''); /* :1 */ END;\nEND;")
        );
        assert_eq!(
            compiled_only("CALL F(:1) INTO :2", &[BindKind::Raw, BindKind::Text], Some(0)),
            asked("DECLARE COBALTITE_B2 VARCHAR2(32767); BEGIN COBALTITE_B2 := F(HEXTORAW(''00''));\nEND;")
        );
        assert_eq!(compiled_only("CALL P(:1)", &[BindKind::Raw], Some(0)), asked("BEGIN P(HEXTORAW(''00''));\nEND;"));
        assert_eq!(compiled_only(&format!("BEGIN P(:1); /* {} */ END;", "x".repeat(32767)), &[BindKind::Raw], Some(0)), None);
        assert_eq!(gives("BEGIN P(:A); :B := F(:C); G(UPPER(:D)); END;"), [Gives::Perhaps, Gives::Surely, Gives::Perhaps, Gives::Not]);
    }

    /// One host variable of USING for more than one place-holder of a block (Pro*COBOL Programmer's Guide 10.2, 9-22, 6-14): it takes the value
    /// of the one which the block does not only read, or of all where they have one; no page says which of two (USQ125).
    #[test]
    fn one_host_variable_for_two_place_holders_usq125_9_22() {
        let bind = |kind: BindKind, v: &str| Bind { value: (!v.is_empty()).then(|| Chars::from(v)), kind, declared: 0 };
        // `reads`: what the database told of arguments of a call, beside what the text tells.
        let both = |text: &str, kind: BindKind, sent: &str, after: [&str; 2], reads: [bool; 2]| {
            let sent = bind(kind, sent);
            let after = after.map(|v| bind(kind, v));
            let gives = gives(text);
            let reads = [0, 1].map(|k| reads[k] || gives[k] == Gives::Not);
            [0, 1].map(|k| one_value(k, &after, |_| Some(&sent), &gives, &reads))
        };
        let number = |text: &str, after: [&str; 2]| both(text, BindKind::Number, "5", after, [false, false]);
        let twice = "BEGIN :1 := 5; :2 := 7; END;";
        // The first one is written with the value which was sent.
        assert_eq!(number(twice, ["5", "7"]), [Err(1), Err(1)]);
        assert_eq!(number("BEGIN :1 := 7; :2 := 5; END;", ["7", "5"]), [Err(1), Err(1)]);
        assert_eq!(number(twice, ["7", "7.0"]), [Ok(true), Ok(true)]);
        assert_eq!(number(twice, ["5", ""]), [Err(1), Err(1)]);
        // One is only read: the other one has the value.
        assert_eq!(number("BEGIN :1 := 40 + :2; END;", ["45", "5"]), [Ok(true), Ok(false)]);
        assert_eq!(number("BEGIN IF :1 = 5 THEN :2 := 6; END IF; END;", ["5", "6"]), [Ok(false), Ok(true)]);
        assert_eq!(number("BEGIN :1 := 0 + :2; END;", ["5", "5"]), [Ok(true), Ok(false)]);
        assert_eq!(number("BEGIN INSERT INTO T VALUES (:1, :2); END;", ["5", "5"]), [Ok(true), Ok(true)]);
        // Arguments of a call: IN and OUT, as the database tells; where it does not, no page says which value.
        let call = |after: [&str; 2], reads: [bool; 2]| both("BEGIN P(:1, :2); END;", BindKind::Number, "5", after, reads);
        assert_eq!(call(["5", "6"], [true, false]), [Ok(false), Ok(true)]);
        assert_eq!(call(["6", "5"], [false, true]), [Ok(true), Ok(false)]);
        assert_eq!(call(["6", "5"], [false, false]), [Err(0), Err(0)]);
        assert_eq!(call(["5", "5"], [false, false]), [Ok(true), Ok(true)]);
        // The blanks at the end count but for a CHAR.
        assert_eq!(both(twice, BindKind::Char(5), "A", ["B", "B    "], [false, false]), [Ok(true), Ok(true)]);
        assert_eq!(both(twice, BindKind::Text, "A", ["B", "B "], [false, false]), [Err(1), Err(1)]);
        // Another host variable has nothing to do with it.
        let (a, b, after) = (bind(BindKind::Number, "5"), bind(BindKind::Number, "6"), [bind(BindKind::Number, "1"), bind(BindKind::Number, "2")]);
        assert_eq!(one_value(0, &after, |j| (j == 0).then_some(&a), &gives(twice), &[false, false]), Ok(true));
        assert_eq!(one_value(1, &after, |j| (j == 1).then_some(&b), &gives(twice), &[false, false]), Ok(true));
        // Refused by default, with what happened to the changes of the block; taken once with `unguaranteed`.
        let sent = bind(BindKind::Number, "5");
        let given = [bind(BindKind::Number, "6"), bind(BindKind::Number, "7")];
        let levels = |level: &str| [("USQ125".to_string(), level.to_string())];
        let taken = |k: usize, level: &str| is_taken(k, &given, |_| Some(&sent), &gives("BEGIN P(:1, :2); END;"), &[false, false], &levels(level), ":A", "EXECUTE S1 USING :A, :A");
        for level in ["refuse", "measured"] {
            assert!(taken(0, level).is_err());
        }
        for unchanged in [false, true] {
            assert!(two_values(":A", unchanged, "T").contains("the block was executed: what it committed stays in the database, and its other changes are rolled back"));
        }
        // One which came back as it was sent may be of a parameter which only reads it, where the database did not tell.
        let refused = |given: &[Bind]| match is_taken(0, given, |_| Some(&sent), &gives("BEGIN P(:1, :2); END;"), &[false, false], &levels("refuse"), ":A", "T") {
            Err(Wrong::Text(why)) => why,
            _ => panic!("taken"),
        };
        assert!(refused(&given).contains("the block gave :A two values, as USING"));
        assert!(refused(&[sent.clone(), given[1].clone()]).contains("the block gave :A a value at one place-holder, and may have given it that which came back as it was sent at another, as USING"));
        assert!(matches!((taken(0, "unguaranteed"), taken(1, "unguaranteed")), (Ok(false), Ok(true))));
        // Two which the text gives a value are refused before the block; a call and a place-holder which is only read are not.
        let before = |text: &str, hosts: [&str; 2], level: &str| refuse_two_places(text, &hosts, &levels(level), "T").is_ok();
        for level in ["refuse", "measured"] {
            assert!(!before(twice, [":A", ":a"], level));
            assert!(!before("BEGIN SELECT A, B INTO :1, :2 FROM T; END;", [":A", ":A"], level));
        }
        assert!(before(twice, [":A", ":A"], "unguaranteed"));
        assert!(before(twice, [":A", ":B"], "refuse"));
        for text in ["BEGIN :1 := :2 + 1; END;", "BEGIN P(:1, :2); END;", "BEGIN P(:1); :2 := 1; END;"] {
            assert!(before(text, [":A", ":A"], "refuse"), "{text}");
        }
        assert!(two_places(":A", "T").contains("the block was not executed"));
    }

    /// The question whether a parameter takes a host table which is no variable (PL/SQL Language Reference 19, Table 8-2): the block is not executed.
    #[test]
    fn asked_with_host_tables_table_8_2() {
        assert_eq!(not_reached("BEGIN P(:1, ':1', :2); /* :1 */ END; ", 0), "BEGIN IF SYSDATE IS NULL THEN BEGIN P((:1), ':1', :2); /* :1 */ END;\nEND IF; END;");
        assert_eq!(not_reached("DECLARE X NUMBER; BEGIN P(:1, :2); END; -- :2", 1), "BEGIN IF SYSDATE IS NULL THEN DECLARE X NUMBER; BEGIN P(:1, (:2)); END; -- :2\nEND IF; END;");
        // An element is an expression only in a CASE: Oracle Database Free 23.26.4 takes `(T(2))` for a parameter IN OUT, though not `(T)`.
        assert_eq!(
            not_reached("BEGIN P(:1(2), :1 (:1(1) + F(')', 1)), :1.COUNT, :10); END;", 0),
            "BEGIN IF SYSDATE IS NULL THEN BEGIN P((CASE WHEN 1 = 1 THEN :1(2) END), (CASE WHEN 1 = 1 THEN :1 ((CASE WHEN 1 = 1 THEN :1(1) END) + F(')', 1)) END), :1.COUNT, :10); END;\nEND IF; END;"
        );
        assert_eq!(not_reached("BEGIN P(:1(:1)); END;", 0), "BEGIN IF SYSDATE IS NULL THEN BEGIN P((CASE WHEN 1 = 1 THEN :1((:1)) END)); END;\nEND IF; END;");
        // A cursor variable is a local one, and CALL a statement of PL/SQL.
        assert_eq!(
            without_cursors("BEGIN OPEN :1 FOR SELECT 1 FROM T; P(:2, :3); END;", 2, &[true, false, false]),
            "DECLARE COBALTITE_B1 SYS_REFCURSOR; BEGIN IF SYSDATE IS NULL THEN BEGIN OPEN COBALTITE_B1 FOR SELECT 1 FROM T; P(:1, (:2)); END;\nEND IF; END;"
        );
        assert_eq!(without_cursors(&as_block("CALL F(:1) INTO :2", 2), 0, &[false, false]), "BEGIN IF SYSDATE IS NULL THEN :2 := F((:1));\nEND IF; END;");
        // Asked for a NULL which goes as a text, by itself or in a host table of VARCHAR2.
        let table = |kind: TableKind, elements: &[Option<&str>]| Bound::Table { kind, elements: elements.iter().map(|e| e.map(Chars::from)).collect(), declared: 4 };
        assert!(asks_bound(&table(TableKind::Varchar2, &[Some("a"), None])) && !asks_bound(&table(TableKind::Varchar2, &[Some("a")])));
        assert!(!asks_bound(&table(TableKind::Charf(4), &[None])) && !asks_bound(&table(TableKind::Number, &[None])));
        // A nested block cannot be autonomous (19, "AUTONOMOUS_TRANSACTION Pragma").
        assert_eq!(
            not_reached("DECLARE pragma /* ; */ Autonomous_Transaction ; X CHAR(40) := 'PRAGMA AUTONOMOUS_TRANSACTION;'; BEGIN P(:1); END;", 0),
            format!("BEGIN IF SYSDATE IS NULL THEN DECLARE {} X CHAR(40) := 'PRAGMA AUTONOMOUS_TRANSACTION;'; BEGIN P((:1)); END;\nEND IF; END;", " ".repeat(39))
        );
        assert_eq!(not_autonomous("DECLARE PRAGMA\nAUTONOMOUS_TRANSACTION; -- PRAGMA AUTONOMOUS_TRANSACTION;"), format!("DECLARE {}\n{} -- PRAGMA AUTONOMOUS_TRANSACTION;", " ".repeat(6), " ".repeat(23)));
        assert_eq!(not_autonomous("DECLARE PRAGMA SERIALLY_REUSABLE; BEGIN NULL; END;"), "DECLARE PRAGMA SERIALLY_REUSABLE; BEGIN NULL; END;");
        let gives = gives("BEGIN P(:1, :2); :3 := 1; END;");
        assert!(given_again(&gives, &[":A", ":a", ":B"], 0) && !given_again(&gives, &[":A", ":C", ":B"], 0));
    }

    /// A stand-in for the database: the questions which it was asked, and its answer to each.
    struct Stand<'a>(Vec<String>, &'a dyn Fn(&str) -> Answered<u64>);

    impl Database for Stand<'_> {
        fn at(&mut self, _: &str) {}
        fn connect(&mut self, _: &str, _: &str, _: Option<&str>) -> Answered<()> {
            Ok(())
        }
        fn execute(&mut self, text: &Chars, _: &mut [Bind]) -> Answered<u64> {
            let text = text.ascii().expect("the questions are ASCII").to_string();
            let answer = (self.1)(&text);
            self.0.push(text);
            answer
        }
        fn compiles_blocks(&self) -> bool {
            true
        }
        fn execute_block(&mut self, _: &Chars, _: &mut [Bound]) -> Answered<u64> {
            unreachable!("only questions")
        }
        fn execute_many(&mut self, _: &Chars, _: &[Vec<Bind>]) -> (u64, Answered<()>) {
            unreachable!("only questions")
        }
        fn returning(&mut self, _: &Chars, _: &[Bind], _: &[Returning]) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
            unreachable!("only questions")
        }
        fn open(&mut self, _: &str, _: &Chars, _: &[Bind], _: u32, _: bool, _: &[bool], _: &[bool], _: &[bool]) -> Answered<()> {
            unreachable!("only questions")
        }
        fn nationals(&mut self, _: &str, _: &[bool], _: &[bool]) -> Answered<()> {
            unreachable!("only questions")
        }
        fn describe(&mut self, _: &Chars) -> Answered<Vec<Described>> {
            unreachable!("only questions")
        }
        fn parse(&mut self, _: &Chars) -> Answered<()> {
            unreachable!("only questions")
        }
        fn connected(&mut self) -> Answered<()> {
            unreachable!("only questions")
        }
        fn scroll(&mut self, _: &str, _: Scroll, _: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>> {
            unreachable!("only questions")
        }
        fn fetch(&mut self, _: &str, _: usize, _: &[Option<LobInto>]) -> super::super::database::Fetched {
            unreachable!("only questions")
        }
        fn close(&mut self, _: &str) -> Answered<()> {
            unreachable!("only questions")
        }
        fn commit(&mut self) -> Answered<()> {
            unreachable!("only questions")
        }
        fn rollback(&mut self) -> Answered<()> {
            unreachable!("only questions")
        }
        fn disconnect(&mut self) -> Answered<()> {
            unreachable!("only questions")
        }
        fn last_rowid(&self) -> Option<String> {
            None
        }
        fn lob(&mut self, _: LobOp) -> Answered<LobDone> {
            unreachable!("only questions")
        }
    }

    /// Whether a CALL gives the place-holders of a descriptor a value (Pro*COBOL Programmer's Guide 10.2, 9-23), by its text, and by the database, which
    /// compiles the CALL with an expression in the place of the bind variable (PL/SQL Language Reference 19, Table 8-2). A question which fails is no
    /// CALL which fails: a user who may not execute DBMS_SQL cannot ask, which is found out once for each connection. PCN-015, PCN-031, PCN-032,
    /// PCN-060, PCN-063 to PCN-066, PCN-070; Java has the same cases (`the_parameters_of_a_call_in_java_9_23_table_8_2` of cobaltite-java).
    #[test]
    fn the_parameters_of_a_call_9_23_table_8_2() {
        let not = |pls: &str| Err(Failed::Database { code: 6550, message: format!("ORA-06550: line 1, column 7:\n{pls}").as_str().into(), offset: None });
        let no_right = |_: &str| not("PLS-00201: identifier 'DBMS_SQL' must be declared");
        let read = |_: &str| Ok(0);
        let out = |t: &str| if t.contains("TO_CHAR(0)") { not("PLS-00363: expression 'TO_CHAR' cannot be used as an assignment target") } else { Ok(0) };
        // A literal at a parameter OUT, `CALL P(1, :1)`: PLS-00363 with an expression in the place of the bind variable and without one.
        let literal = |t: &str| if t.contains("'BEGIN NULL; END;'") { Ok(0) } else { not("PLS-00363: expression '1' cannot be used as an assignment target") };
        let not_there = |t: &str| if t.contains("'BEGIN NULL; END;'") { Ok(0) } else { not("PLS-00201: identifier 'P' must be declared") };
        let doubt = |t: &str| if t.contains("TO_CHAR(0)") { not("PLS-00201: identifier 'P' must be declared") } else { Ok(0) };
        // A function which only SQL has, as DECODE (PCN-072): the question, a block of PL/SQL, has PLS-00204, and the CALL of SQL takes it.
        let decode = |_: &str| not("PLS-00204: function or pseudo-column 'DECODE' may be used inside a SQL statement only");
        let lost = |_: &str| Err(Failed::Database { code: 3113, message: "ORA-03113".into(), offset: None });
        // What is told, and by how many questions, twice at one connection and then after another CONNECT.
        let of = |answers: &dyn Fn(&str) -> Answered<u64>, call: &str, binds: usize| {
            let given = vec![Bind { value: Some("zz".into()), kind: BindKind::Text, declared: 4 }; binds];
            let (mut stand, mut can_ask) = (Stand(Vec::new(), answers), HashMap::new());
            let mut told = Vec::new();
            for time in 0..3 {
                let asked = stand.0.len();
                let db = &mut InText { db: &mut stand, texts: Texts(None), codes: Codes::default(), connection: "@", can_ask: &mut can_ask };
                if time == 2 {
                    db.connect("A", "B", None).unwrap();
                }
                let only = only_read_by_call(db, call, &given).map_err(|e| matches!(e, Failed::Database { code: 3113, .. }));
                told.push((only, stand.0.len() - asked));
            }
            told
        };
        let no = |k: usize| Ok(OnlyRead::No(k));
        let no_sql_only = |k: usize| Ok(OnlyRead::NoSqlOnly(k));
        let p = "CALL P(:1)";
        assert_eq!(of(&read, p, 1), [(Ok(OnlyRead::Yes), 1), (Ok(OnlyRead::Yes), 1), (Ok(OnlyRead::Yes), 1)]);
        assert_eq!(of(&out, p, 1), [(no(0), 2), (no(0), 2), (no(0), 2)]);
        assert_eq!(of(&literal, "CALL P(1, :1)", 1), [(Ok(OnlyRead::NotCompiled), 2), (Ok(OnlyRead::NotCompiled), 2), (Ok(OnlyRead::NotCompiled), 2)]);
        assert_eq!(of(&decode, "CALL P(DECODE(1, 1, 2), :1)", 1), [(no_sql_only(0), 1), (no_sql_only(0), 1), (no_sql_only(0), 1)]);
        assert_eq!(of(&no_right, p, 1), [(no(0), 2), (no(0), 1), (no(0), 2)]);
        assert_eq!(of(&not_there, p, 1), [(Ok(OnlyRead::NotCompiled), 3), (Ok(OnlyRead::NotCompiled), 2), (Ok(OnlyRead::NotCompiled), 3)]);
        assert_eq!(of(&doubt, p, 1), [(no(0), 3), (no(0), 2), (no(0), 3)]);
        assert_eq!(of(&lost, p, 1), [(Err(true), 1), (Err(true), 1), (Err(true), 1)]);
        // Two connections, one with the right and one without: each has its own answer, and CONNECT at one leaves that of the other.
        let given = [Bind { value: Some("zz".into()), kind: BindKind::Text, declared: 4 }];
        let (mut with, mut without, mut can_ask) = (Stand(Vec::new(), &not_there), Stand(Vec::new(), &no_right), HashMap::new());
        let mut told = Vec::new();
        for (connection, connects) in [("@A", false), ("@B", false), ("@A", false), ("@B", false), ("@A", true), ("@B", false), ("@A", false)] {
            let stand = if connection == "@A" { &mut with } else { &mut without };
            let asked = stand.0.len();
            let db = &mut InText { db: stand, texts: Texts(None), codes: Codes::default(), connection, can_ask: &mut can_ask };
            if connects {
                db.connect("A", "B", None).unwrap();
            }
            let only = only_read_by_call(db, p, &given).unwrap();
            told.push((only, if connection == "@A" { with.0.len() } else { without.0.len() } - asked));
        }
        let (a, b) = (OnlyRead::NotCompiled, OnlyRead::No(0));
        assert_eq!(told, [(a, 3), (b, 2), (a, 2), (b, 1), (a, 3), (b, 1), (a, 2)]);
        // By the text alone: the value of a function, and an expression.
        assert_eq!(of(&no_right, "CALL F(:1) INTO :2", 2)[0], (no(1), 0));
        assert_eq!(of(&no_right, "CALL P(UPPER(:1))", 1)[0], (Ok(OnlyRead::Yes), 0));
        assert_eq!(of(&read, "CALL P(:1, :2)", 2)[0], (Ok(OnlyRead::Yes), 2));
        // Too long for a question.
        assert_eq!(of(&no_right, &format!("CALL P(:1, '{}')", "x".repeat(32767)), 1)[0], (no(0), 0));
        // The CALL as the text of dynamic SQL has it, with comments, another case and other blanks.
        for (call, block) in [
            ("/* a */ call f(:1) into\n :2 -- b", ":2 := f(:1);"),
            ("CALL F(:1)INTO :2", ":2 := F(:1);"),
            ("CALL P(:1, 'INTO :2') ;", "P(:1, 'INTO :2');"),
            ("CALL P(q'[-- it's]', :1, :2)", "P(q'[-- it's]', :1, :2);"),
            ("BEGIN P(:1); END; ", "BEGIN P(:1); END;"),
        ] {
            assert_eq!(as_block(call, 2), block, "{call}");
        }
        assert_eq!(
            ran_all_the_same(NAME_IN_USING),
            "not supported: what the CALL gave its parameters, as the database compiled it when it ran, but not when it was asked: name the host variables in USING; the CALL was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT"
        );
    }

    /// Only ORA-06550, the error of a text of PL/SQL which does not compile (Database Error Messages 19), tells that a parameter takes no
    /// expression (PL/SQL Language Reference 19, Table 8-2); another error is the program's. PLS-00204 is a function which only SQL has, as
    /// DECODE: the block of the question cannot compile it, and tells no parameter (PCN-072).
    #[test]
    fn only_a_compile_error_tells_of_a_parameter_table_8_2() {
        let error = |code: i32| Failed::Database { code, message: Chars::utf8("M"), offset: None };
        let pls = |text: &str| Failed::Database { code: 6550, message: Chars::utf8(text), offset: None };
        assert_eq!(compiled_so(Ok(0)), Ok(true));
        assert_eq!(compiled_so(Err(error(6550))), Ok(false));
        assert_eq!(compiled_so(Err(Failed::Refused("W".into()))), Ok(false));
        assert_eq!(told_of_expression(Err(pls("PLS-00363: expression 'TO_CHAR' cannot be used as an assignment target"))), Ok(Expression::IsAssigned));
        assert_eq!(told_of_expression(Err(pls("PLS-00204: function or pseudo-column 'DECODE' may be used inside a SQL statement only"))), Ok(Expression::SqlOnly));
        assert_eq!(told_of_expression(Err(pls("PLS-00201: identifier 'P' must be declared"))), Ok(Expression::NotCompiled));
        for code in [3113, 4068, 1013] {
            assert_eq!(compiled_so(Err(error(code))), Err(error(code)));
        }
    }

    /// A CALL whose text has a function which only SQL has, as DECODE (PCN-072): the question, a block of PL/SQL, has PLS-00204, so that a
    /// NULL text or a short VARRAW may not be only read: refused before the CALL runs, with CASE as the remedy. A block with DECODE is no
    /// CALL, and keeps false; a CALL with a value asks nothing.
    #[test]
    fn a_call_with_a_function_which_only_sql_has_table_8_2() {
        let decode = |_: &str| Err(Failed::Database { code: 6550, message: Chars::utf8("ORA-06550:\nPLS-00204: function or pseudo-column 'DECODE' may be used inside a SQL statement only"), offset: None });
        let asked = |text: &str, value: Option<&str>| {
            let b = Bind { value: value.map(Into::into), kind: BindKind::Text, declared: 4 };
            let (mut stand, mut can_ask) = (Stand(Vec::new(), &decode), HashMap::new());
            let db = &mut InText { db: &mut stand, texts: Texts(None), codes: Codes::default(), connection: "@", can_ask: &mut can_ask };
            let told = raw_reads(db, text, &[Some(&b)], &[]);
            (told, stand.0.len())
        };
        let refusal = "not supported with a database yet: whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE";
        assert_eq!(asked("CALL P(DECODE(1, 1, 2), :1)", None), (Err(Failed::Refused(refusal.into())), 1));
        assert_eq!(asked("CALL P(DECODE(1, 1, 2), :1)", Some("zz")), (Ok(vec![false]), 0));
        assert_eq!(asked("BEGIN P(DECODE(1, 1, 2), :1); END;", None), (Ok(vec![false]), 1));
    }

    /// The question whether a parameter takes an expression, for a bind variable of each type (PL/SQL Language Reference 19, Table 8-2).
    #[test]
    fn asked_for_each_type_table_8_2() {
        let of = |kind: BindKind| compiled_only("BEGIN P(:1); END;", &[kind], Some(0)).unwrap();
        for (kind, expression) in [
            (BindKind::Number, "TO_NUMBER(''0'')"),
            (BindKind::Text, "TO_CHAR(0)"),
            (BindKind::Char(3), "''0''"),
            (BindKind::National, "TO_NCHAR(0)"),
            (BindKind::Date, "SYSDATE"),
            (BindKind::Boolean, "TRUE"),
            (BindKind::Locator(LobType::Clob), "EMPTY_CLOB()"),
        ] {
            assert!(of(kind).contains(&format!("BEGIN P({expression}); END;")), "{}", of(kind));
        }
    }

    /// What the refusal of another number of host variables says where a place-holder appears more than once (Pro*COBOL Programmer's Guide
    /// 10.2, 9-11, 9-22; USQ123).
    #[test]
    fn a_place_holder_which_appears_twice_9_22() {
        let of = |prepared: &str, names: &[&str], hosts: &[&str]| not_one_for_one(prepared, &names.iter().map(|n| n.to_string()).collect::<Vec<_>>(), hosts, "T");
        // One appearance gets a value: the same host variable again.
        let one = of("BEGIN :P := :P + 1; END;", &["P", "P"], &[":X"]);
        assert!(one.contains("the place-holder :P appears 2 times") && one.contains("9-22") && one.contains("write USING :X, :X; no page"), "{one}");
        let two = of("DELETE FROM T WHERE :P = :Q OR :P = :Q OR :P = 1", &["P", "Q", "P", "Q", "P"], &[":A", ":B"]);
        assert!(two.contains("the place-holder :P appears 3 times, :Q appears 2 times") && two.contains("write USING :A, :B, :A, :B, :A;"), "{two}");
        // Two appearances get one, or may: different ones.
        for prepared in ["BEGIN :P := 1; :P := 2; END;", "BEGIN F(:P, :P); END;"] {
            let several = of(prepared, &["P", "P"], &[":X"]);
            assert!(!several.contains("write USING") && several.contains("a different one for each to which the block gives, or as an argument of a call may give, a value, as for :P;"), "{several}");
        }
        for (names, hosts) in [(&["P", "Q"][..], &[":A"][..]), (&["P", "P", "Q"], &[":A"]), (&["P"], &[":A", ":B"]), (&["P", "P"], &[":A", ":B", ":C"])] {
            assert!(of("BEGIN NULL; END;", names, hosts).starts_with("not supported: bind variables which are not one for one with the host variables of USING"));
        }
    }

    #[test]
    fn binds_a_block_may_give_values_guid_edb24807() {
        assert_eq!(given_values("BEGIN INSERT INTO T VALUES (:K, :H2); END;"), [false, false]);
        assert_eq!(given_values("BEGIN :1 := 'Q'; :2 := LENGTH(:1); END;"), [true, true]);
        assert_eq!(given_values("BEGIN :T(2) := :T(1); END;"), [true]);
        assert_eq!(given_values("BEGIN :X:XI := 'A'; :Y INDICATOR :YI := 'B'; END;"), [true, true]);
        assert_eq!(given_values("BEGIN SELECT REGEXP_SUBSTR(DUMP(:TXT, 1016), 'A') INTO :OUT FROM DUAL; END;"), [false, true]);
        assert_eq!(given_values("BEGIN SELECT A INTO :V FROM T WHERE B = :W; END;"), [true, false]);
        assert_eq!(given_values("BEGIN P(:A, UPPER(:B)); :C := F(:D); END;"), [true, false, true, true]);
        assert_eq!(given_values("BEGIN EXECUTE IMMEDIATE 'X' USING :A, OUT :B, IN OUT :C; END;"), [false, true, true]);
        assert_eq!(given_values("CALL PROC(:A)"), [true]);
        // A range and a difference without blanks (PL/SQL Language Reference 19, Example 12-28).
        assert_eq!(given_values("BEGIN FOR I IN :A..:B LOOP :C := :D-:A; END LOOP; END;"), [false, false, true, false]);
        assert_eq!(given_values("BEGIN FOR I IN :1..:2 LOOP :3 := :4-:1; END LOOP; END;"), [false, false, true, false]);
        assert_eq!(given_values("BEGIN :C := :A-(:B); :D := 1-(:A); END;"), [true, false, false, true]);
        assert_eq!(given_values("BEGIN :A := UTL_RAW.CONCAT(UTL_RAW.SUBSTR(:B, 1, 2), :C); END;"), [true, false, false]);
        assert_eq!(given_values("BEGIN :A := UTL_RAW.REVERSE(:B); :C := UTL_RAW.COMPARE(:D, UTL_RAW.BIT_XOR(:E, :F)); END;"), [true, false, true, false, false, false]);
        assert_eq!(given_values("BEGIN IF (:A = ':B := 1') THEN NULL; END IF; -- :C := 1\n /* :D := 2 */ END;"), [false]);
        // Names which are quoted, qualified or of a database link, and a comment or an end of line before the parenthesis (T0662).
        assert_eq!(given_values("BEGIN \"MyProc\"(:A, UPPER(:B)); END;"), [true, false]);
        assert_eq!(given_values("BEGIN S.\"MyProc\"(:A); \"S\".LENGTH(:B); S . \"P\" (:C); S.\nLENGTH(:D); END;"), [true, true, true, true]);
        assert_eq!(given_values("BEGIN P@LINK(:A); \"P\"@\"Link\"(:B); S.P@REPLACE(:C); END;"), [true, true, true]);
        assert_eq!(given_values("BEGIN \"MyProc\" /* ( */ -- (\n (:A); LENGTH\n(:B); \"P\"(A => :C); END;"), [true, false, true]);
        assert_eq!(given_values("CALL \"MyProc\"(:A)"), [true]);
        assert_eq!(given_values("BEGIN FOR I IN 1 .. LENGTH(:A) LOOP NULL; END LOOP; FOR I IN N.. LENGTH(:B) LOOP NULL; END LOOP; END;"), [false, false]);
        // Functions of SQL which only read (SQL Language Reference 23, "LISTAGG", "SYS_CONNECT_BY_PATH"; T0626).
        assert_eq!(given_values("BEGIN SELECT LISTAGG(X, :A) WITHIN GROUP (ORDER BY X), MAX(SYS_CONNECT_BY_PATH(X, :B)) INTO :C, :D FROM T CONNECT BY 1 = 0; END;"), [false, false, true, true]);
        assert_eq!(given_values("BEGIN IF :A IN (:B) OR 'P' = (:C) THEN NULL; END IF; INSERT INTO \"T\" (\"C\") VALUES (:D); END;"), [false, false, false, false]);
        // The number of LIMIT, which FETCH ... BULK COLLECT INTO reads (PL/SQL Language Reference 19, "FETCH Statement"); a target with the
        // name LIMIT, which is no reserved word, ends no INTO (T0686).
        assert_eq!(given_values("BEGIN FETCH C BULK COLLECT INTO :A, :B LIMIT :V(1); END;"), [true, true, false]);
        assert_eq!(given_values("BEGIN FETCH C BULK COLLECT INTO X LIMIT :V; END;"), [false]);
        assert_eq!(given_values("BEGIN SELECT A, B INTO LIMIT, :A FROM T; SELECT A, B, C INTO X, LIMIT, :B FROM T; END;"), [true, true]);
        // What SQL calls has no OUT parameter (ORA-06572, Database Error Messages 19), to the end of the statement or of the query.
        assert_eq!(given_values("BEGIN SELECT ANY_VALUE(:A), MY_F(:B, S.G(:C)) INTO :D FROM TABLE(H(:E)); END;"), [false, false, true, true, false]);
        // S.G(:C) above and these: MY_F, ARR and A(1) can be collections of PL/SQL, whose index is not of SQL.
        assert_eq!(given_values("BEGIN INSERT INTO T VALUES (ARR(F(:A)), ARR(:B), A(1)(F(:C)), :V(F(:D))); END;"), [true, false, true, false, true]);
        assert_eq!(given_values("BEGIN INSERT INTO T (SELECT F(:A) FROM U UNION (SELECT F(:B) FROM U)); END;"), [false, false]);
        // WITH in a data type and a condition begins no query.
        assert_eq!(given_values("DECLARE T TIMESTAMP WITH TIME ZONE := F(:A); BEGIN NULL; END;"), [true]);
        assert_eq!(given_values("DECLARE FUNCTION G RETURN TIMESTAMP WITH LOCAL TIME ZONE IS BEGIN P(:B); RETURN NULL; END; BEGIN NULL; END;"), [true]);
        assert_eq!(given_values("BEGIN IF X IS JSON WITH UNIQUE KEYS THEN P(:A); END IF; EXECUTE IMMEDIATE MERGE INTO X USING F(:B); X := TRIM(DELETE FROM F(:C)); END;"), [true; 3]);
        assert_eq!(given_values("BEGIN MERGE INTO T USING (SELECT F(:A) C FROM U) S ON (T.K = S.C) WHEN MATCHED THEN UPDATE SET V = G(:B); P(:C); END;"), [false, false, true]);
        assert_eq!(given_values("BEGIN SELECT 1 INTO N FROM T JOIN U USING (C) WHERE F(:A) = 1; DELETE FROM T WHERE K = F(:B); UPDATE T SET A = F(:C); INSERT INTO T VALUES (F(:D)); END;"), [false; 4]);
        assert_eq!(given_values("BEGIN FOR R IN (SELECT F(:A) C FROM T) LOOP P(:B); END LOOP; OPEN C FOR WITH Q AS (SELECT F(:C) C FROM T) SELECT C FROM Q; P(:D); END;"), [false, true, false, true]);
        assert_eq!(given_values("BEGIN P(CURSOR(SELECT F(:A), :B FROM T), :C); UPDATE T SET A = F(:D) RETURNING G(A) INTO :E; END;"), [false, false, true, false, true]);
        // Names of the block, as no reserved words: ANY_VALUE, USING, DELETE and MERGE.
        assert_eq!(given_values("BEGIN ANY_VALUE(:A); USING(:B); DELETE(:C); MERGE(:D); X := USING(:E); IF USING(:F) THEN USING(:G); END IF; END;"), [true; 7]);
        assert_eq!(given_values("BEGIN T.DELETE(:A); \"S\".SELECT(:B); IF DELETE THEN P(:C); END IF; FETCH MERGE INTO X; END;"), [true; 3]);
        // The clause USING, whose binds are IN if nothing is before them ("EXECUTE IMMEDIATE Statement" and "OPEN FOR Statement" of the PL/SQL
        // Language Reference 19), and words before a parenthesis.
        assert_eq!(given_values("BEGIN EXECUTE IMMEDIATE 'X' USING (:A), OUT :B; OPEN C FOR S USING (:C); EXECUTE IMMEDIATE :D USING (:E); EXECUTE IMMEDIATE F(:F) USING (:G), G(:H); END;"), [false, true, false, false, false, true, false, true]);
        assert_eq!(
            given_values("BEGIN OPEN C FOR USING(:A); EXECUTE IMMEDIATE USING(:B) USING (:C); FETCH C BULK COLLECT INTO T LIMIT USING(:D); IF X LIKE Y ESCAPE USING(:E) THEN NULL; END IF; FOR I IN REVERSE USING(:F) .. 9 LOOP NULL; END LOOP; END;"),
            [true, true, false, true, true, true]
        );
        assert_eq!(given_values("DECLARE N NUMBER DEFAULT (:A); BEGIN IF N BETWEEN (:B) AND (:C) OR N LIKE (:D) THEN NULL; END IF; END;"), [false; 4]);
        // A quote in q'...' is a character (SQL Language Reference 19, "Text Literals"; T0686).
        assert_eq!(given_values("BEGIN :A := q'[it's]'; :B := NQ'!it's :X!'; IF :C = q'<'>' THEN NULL; END IF; END;"), [true, true, false]);
    }

    /// The host tables whose elements a block only gives values, which Oracle takes for OUT (Pro*COBOL Programmer's Guide 10.2, 6-10 to
    /// 6-13; measured on Oracle Database Free 23.26.4, T0656). The same cases in Java: `binds_a_block_may_give_values_in_java_guid_edb24807`.
    #[test]
    fn host_tables_which_a_block_only_gives_values_6_10() {
        for text in [
            "BEGIN :V(2) := 'A'; END;",
            "BEGIN :V:I(2) := :W(1); END;",
            "BEGIN :V :I(2) := :W(1); END;",
            "BEGIN SELECT A INTO :V(2) FROM T; END;",
            "BEGIN FETCH C BULK COLLECT INTO :V LIMIT :W(1); END;",
            "BEGIN EXECUTE IMMEDIATE 'X' USING OUT :V(2); END;",
        ] {
            assert!(only_given(text, "V") && only_given(text, ":v"), "{text}");
        }
        for text in [
            "BEGIN :V(2) := :V(1); END;",
            "BEGIN IF :V(3) IS NULL THEN :V(2) := 'A'; END IF; END;",
            "BEGIN FETCH C BULK COLLECT INTO :W LIMIT :V(1); END;",
            "BEGIN SELECT A INTO :W(:V(1)) FROM T; END;",
            "BEGIN EXECUTE IMMEDIATE 'X' USING IN OUT :V(2); END;",
            // The text does not tell the parameter of a call.
            "BEGIN P(:V(2)); END;",
            "BEGIN :V(2) := 'A'; :N := :V.COUNT; END;",
            "BEGIN :W(2) := 'A'; END;",
            // SQL reads what it gives to a function (ORA-06572).
            "BEGIN SELECT A INTO :V(2) FROM T WHERE F(:V(1)) = 1; END;",
        ] {
            assert!(!only_given(text, "V"), "{text}");
        }
    }

    /// `with_binds` leaves what is in a text literal, also in q'...', whose quotes are characters (SQL Language Reference 19, "Text
    /// Literals"; T0686).
    #[test]
    fn binds_beside_literals_with_quotes_text_literals() {
        let put = |text: &str| with_binds(text, |n| format!("<{n}>"));
        assert_eq!(put("BEGIN :1 := q'[it's :2]'; :2 := 'it''s :1'; END;"), "BEGIN <1> := q'[it's :2]'; <2> := 'it''s :1'; END;");
        assert_eq!(put("BEGIN \"a:1\" := :12; /* :1 */ :3 := 'é'; END; -- :4"), "BEGIN \"a:1\" := <12>; /* :1 */ <3> := 'é'; END; -- :4");
    }

    /// The texts of ORA-06502 which are USQ051 (`usq051_after`), as Oracle Database Free 23.26.4
    /// gave them in English and Japanese (ledger T0384-afc.out, T0387-afcm.out; 19c, 6.1.3.2
    /// GUID-EDB24807), and others which are not.
    #[test]
    fn ora_06502_of_a_buffer_too_small_guid_edb24807() {
        assert_eq!(too_small("ORA-06502: PL/SQL: value or conversion error: character string buffer too small"), Some(true));
        assert_eq!(too_small("ORA-06502: PL/SQL: value or conversion error: host bind array too small"), Some(true));
        assert_eq!(too_small("ORA-06502: PL/SQL: 値または変換エラー: 文字列バッファが小さすぎます。が発生しました"), Some(true));
        assert_eq!(too_small("ORA-06502: PL/SQL: 値または変換エラー: ホスト・バインド配列が小さ過ぎます。が発生しました"), Some(true));
        assert_eq!(too_small("ORA-06502: PL/SQL: value or conversion error: character to number conversion error\nORA-06512: at line 1"), Some(false));
        assert_eq!(too_small("ORA-06502: PL/SQL: numeric or value error: character to number conversion error"), Some(false));
        assert_eq!(too_small("ORA-06502: PL/SQL : erreur numérique ou erreur sur une valeur"), None);
    }

    /// CONNECT with AT after the user, by a name or a host variable (Pro*COBOL Programmer's Guide
    /// 10.2, 3-4, 3-5, E-12).
    #[test]
    fn at_of_connect() {
        let named = |n: &str| Some(Named::Literal(n.to_string()));
        assert_eq!(connect_at("CONNECT :USERNAME IDENTIFIED BY :PASSWORD AT DBNAME USING :DB-STRING"), named("DBNAME"));
        assert_eq!(connect_at("CONNECT :USERNAME IDENTIFIED BY :PASSWORD AT :DB-NAME USING :DB-STRING"), Some(Named::Host("DB-NAME".into())));
        assert_eq!(connect_at("connect :USR-PWD at Db1 using :S"), named("Db1"));
        // A host variable whose name has AT in it is no AT.
        assert_eq!(connect_at("CONNECT :AT-USER IDENTIFIED BY :PWD-AT USING :S"), None);
        assert_eq!(connect_at("CONNECT :USR-PWD"), None);
    }

    /// FOR of a statement with host tables is not for the database (Pro*COBOL Programmer's Guide
    /// 10.2, 7-12).
    #[test]
    fn for_of_host_tables() {
        assert_eq!(without_for("FOR :N INSERT INTO T VALUES (:A)"), "INSERT INTO T VALUES (:A)");
        assert_eq!(without_for("for :ROW-COUNT delete from T where K = :K"), "delete from T where K = :K");
        assert_eq!(without_for("FOR 3 UPDATE T SET A = :A"), "UPDATE T SET A = :A");
        assert_eq!(without_for("FOR :CTL.N INSERT INTO T VALUES (:A)"), "INSERT INTO T VALUES (:A)");
        assert_eq!(without_for("FOR :A.B.N-1\n DELETE FROM T WHERE K = :K"), "DELETE FROM T WHERE K = :K");
        assert_eq!(without_for("FOR :CTL .\n N UPDATE T SET A = :A"), "UPDATE T SET A = :A");
        assert_eq!(without_for("INSERT INTO FORMS VALUES (:A)"), "INSERT INTO FORMS VALUES (:A)");
        assert_eq!(without_for("FORALL"), "FORALL");
    }
}

/// The type of the LOB of a locator, of a handle of SQL-BLOB, SQL-CLOB, SQL-NCLOB or SQL-BFILE.
pub(super) fn lob_kind(kind: HandleKind) -> Option<LobKind> {
    match kind {
        HandleKind::Blob => Some(LobKind::Blob),
        HandleKind::Clob => Some(LobKind::Clob),
        HandleKind::Nclob => Some(LobKind::Nclob),
        HandleKind::Bfile => Some(LobKind::Bfile),
        _ => None,
    }
}

/// The same as a bind variable of [`BindKind::Locator`], of a handle of a locator of a LOB.
pub(super) fn lob_type(kind: HandleKind) -> LobType {
    match kind {
        HandleKind::Blob => LobType::Blob,
        HandleKind::Clob => LobType::Clob,
        HandleKind::Nclob => LobType::Nclob,
        HandleKind::Bfile => LobType::Bfile,
        _ => unreachable!("{kind:?} is no locator of a LOB"),
    }
}
