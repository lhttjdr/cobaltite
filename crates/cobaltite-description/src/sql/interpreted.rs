//! [`Database`] whose blocks of PL/SQL the interpreter of cobaltite-plsql executes, of
//! `plsql = "interpreter"` of `[database]`: with `connect`, the other statements, and the SQL in a
//! block, go to that database; without it the answers of the description of the input have them,
//! and only the blocks come here (input.md, "The interpreter of PL/SQL").

use std::collections::HashMap;

use cobaltite_plsql::{Checked, Column, Executed, NoSql, Options, ReturnKind, Session, SessionAsk, SessionValue, Sql, Statement};

use super::database::{Answered, Bind, BindKind, Bound, Database, Described, Failed, LobDone, LobInto, LobOp, Returning, Scroll, TableKind};
use crate::{words, Cell, Description, Value};

/// The database of `[database]` for the statements of SQL of a block, with the cursors which the
/// block opened and has not closed; their names with the database are those of the handles which
/// this gives (`PL/SQL cursor n`).
struct Inner<'d> {
    db: &'d mut dyn Database,
    next: u64,
}

impl<'d> Inner<'d> {
    fn new(db: &'d mut dyn Database) -> Inner<'d> {
        Inner { db, next: 0 }
    }

    fn name(cursor: u64) -> String {
        format!("PL/SQL cursor {cursor}")
    }

    /// SESSIONTIMEZONE or DBTIMEZONE of the database which the block runs in, as text.
    fn zone_text(&mut self, query: &str) -> Answered<String> {
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, query, &[], false, &[]).map_err(without_help)?;
        let rows = self.db.fetch(SELECTED, 1, &[]).map_err(without_help);
        let _ = self.db.close(SELECTED);
        match rows?.into_iter().next().and_then(|r| r.into_iter().next()) {
            Some(Cell::Value(Value::Text(t))) => Ok(t),
            _ => Err(Failed::Refused("not supported yet in PL/SQL: the time zone of the session is no text".into())),
        }
    }
}

/// The message of an error of the database without its Help line, which the interpreter adds
/// after the stack of the block.
fn without_help(f: Failed) -> Failed {
    match f {
        Failed::Database { code, message } => {
            let lines: Vec<&str> = message.lines().filter(|l| !l.starts_with("Help: ")).collect();
            Failed::Database { code, message: lines.join("\n") }
        }
        other => other,
    }
}

/// `value / 10^scale` as digits with a point: -1250 and 2 are -12.50.
fn decimal_text(value: i128, scale: i32) -> String {
    let digits = value.unsigned_abs().to_string();
    let sign = if value < 0 { "-" } else { "" };
    if scale <= 0 {
        return format!("{sign}{digits}{}", "0".repeat(scale.unsigned_abs() as usize));
    }
    let scale = scale as usize;
    let digits = format!("{digits:0>width$}", width = scale + 1);
    let (before, after) = digits.split_at(digits.len() - scale);
    format!("{sign}{before}.{after}")
}

/// A value of a column for the interpreter: a text or a number; others are refused.
fn bind_of(c: &Cell) -> Answered<Bind> {
    match c {
        Cell::Null => Ok(Bind { value: None, kind: BindKind::Text }),
        Cell::Value(Value::Text(t)) => Ok(Bind { value: Some(t.clone()), kind: BindKind::Text }),
        Cell::Value(Value::Number(n)) => Ok(Bind { value: Some(decimal_text(n.value, n.scale)), kind: BindKind::Number }),
        Cell::Boolean(b) => Ok(Bind { value: Some(if *b { "TRUE".into() } else { "FALSE".into() }), kind: BindKind::Boolean }),
        _ => Err(Failed::Refused("not supported yet in PL/SQL: a value of a column which is no text and no number".into())),
    }
}

/// Parses a statement with DBMS_SQL, which executes nothing but DDL, which a block has none of:
/// its error and where it is (DBMS_SQL.LAST_ERROR_POSITION), or the type of each column of a
/// query (DBMS_SQL.DESCRIBE_COLUMNS) (PL/SQL Packages and Types Reference 23, DBMS_SQL). The bind
/// variables come in the order of their first places.
const PARSE: &str = "DECLARE
  t VARCHAR2(32767) := :1;
  q INTEGER := :2;
  c INTEGER := DBMS_SQL.OPEN_CURSOR;
  n INTEGER;
  d DBMS_SQL.DESC_TAB;
  k VARCHAR2(4000);
BEGIN
  BEGIN
    DBMS_SQL.PARSE(c, t, DBMS_SQL.NATIVE);
    IF q = 1 THEN
      DBMS_SQL.DESCRIBE_COLUMNS(c, n, d);
      FOR i IN 1 .. n LOOP
        k := k || d(i).col_type || ',';
      END LOOP;
    END IF;
    :3 := -1;
    :4 := 0;
    :5 := NULL;
    :6 := k;
  EXCEPTION
    WHEN OTHERS THEN
      :3 := DBMS_SQL.LAST_ERROR_POSITION;
      :4 := SQLCODE;
      :5 := SQLERRM;
      :6 := NULL;
  END;
  DBMS_SQL.CLOSE_CURSOR(c);
END;";

/// The cursor of a SELECT INTO of a block.
const SELECTED: &str = "PL/SQL SELECT INTO";

impl Sql for Inner<'_> {
    fn parse(&mut self, text: &str) -> Answered<Checked> {
        // A query is a SELECT, or a WITH which leads to one (measured: DBMS_SQL.PARSE and
        // DESCRIBE_COLUMNS take WITH ... SELECT ..., and LOCK TABLE and SET TRANSACTION parse
        // with no column).
        let query = words(text).first().is_some_and(|w| w == "SELECT" || w == "WITH");
        let number = |v: Option<String>| Bind { value: v, kind: BindKind::Number };
        let text_of = |v: Option<String>| Bind { value: v, kind: BindKind::Text };
        let mut binds = [text_of(Some(text.into())), number(Some(if query { "1" } else { "0" }.into())), number(None), number(None), text_of(None), text_of(None)];
        self.db.execute(PARSE, &mut binds).map_err(without_help)?;
        let int = |b: &Bind| b.value.as_deref().and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or_default();
        let code = int(&binds[3]);
        if code != 0 {
            let message = binds[4].value.clone().unwrap_or_default();
            return Ok(Checked::Error { code: -code as i32, message, offset: int(&binds[2]).max(0) as usize });
        }
        let columns = binds[5].value.as_deref().unwrap_or_default().split(',').filter(|c| !c.is_empty()).map(|c| c.trim().parse().unwrap_or(0)).collect();
        Ok(Checked::Statement { columns })
    }

    fn execute(&mut self, s: &Statement) -> Answered<Executed> {
        let binds: Vec<Bind> = s.binds.iter().map(|(_, b)| b.clone()).collect();
        if !s.query {
            let mut binds = binds;
            let count = self.db.execute(s.text, &mut binds).map_err(without_help)?;
            return Ok(Executed { rows: Vec::new(), count });
        }
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, s.text, &binds, false, &[]).map_err(without_help)?;
        let rows = self.db.fetch(SELECTED, 2, &[]).map_err(without_help);
        let _ = self.db.close(SELECTED);
        let rows = rows?.iter().map(|r| r.iter().map(bind_of).collect::<Answered<Vec<_>>>()).collect::<Answered<Vec<_>>>()?;
        Ok(Executed { count: rows.len() as u64, rows })
    }

    fn describe(&mut self, text: &str) -> Answered<Vec<Column>> {
        let columns = self.db.describe(text).map_err(without_help)?;
        Ok(columns
            .into_iter()
            .map(|c| Column {
                name: c.name,
                code: c.code,
                size: c.size,
                precision: c.precision.filter(|p| *p > 0),
                scale: c.scale,
                national: c.national,
            })
            .collect())
    }

    fn open(&mut self, s: &Statement) -> Answered<u64> {
        self.next += 1;
        let handle = self.next;
        let binds: Vec<Bind> = s.binds.iter().map(|(_, b)| b.clone()).collect();
        self.db.open(&Inner::name(handle), s.text, &binds, false, &[]).map_err(without_help)?;
        Ok(handle)
    }

    fn fetch(&mut self, cursor: u64) -> Answered<Option<Vec<Bind>>> {
        let rows = self.db.fetch(&Inner::name(cursor), 1, &[]).map_err(without_help)?;
        match rows.into_iter().next() {
            None => Ok(None),
            Some(row) => Ok(Some(row.iter().map(bind_of).collect::<Answered<Vec<_>>>()?)),
        }
    }

    fn close(&mut self, cursor: u64) -> Answered<()> {
        self.db.close(&Inner::name(cursor)).map_err(without_help)
    }

    /// All rows of the query, for BULK COLLECT: fetched a thousand at a time.
    fn execute_bulk(&mut self, s: &Statement) -> Answered<Executed> {
        let binds: Vec<Bind> = s.binds.iter().map(|(_, b)| b.clone()).collect();
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, s.text, &binds, false, &[]).map_err(without_help)?;
        let mut cells = Vec::new();
        let fetched = loop {
            match self.db.fetch(SELECTED, 1000, &[]) {
                Ok(rows) => {
                    let n = rows.len();
                    cells.extend(rows);
                    if n < 1000 {
                        break Ok(());
                    }
                }
                Err(e) => break Err(e),
            }
        };
        let _ = self.db.close(SELECTED);
        fetched.map_err(without_help)?;
        let rows = cells.iter().map(|r| r.iter().map(bind_of).collect::<Answered<Vec<_>>>()).collect::<Answered<Vec<_>>>()?;
        Ok(Executed { count: rows.len() as u64, rows })
    }

    fn session_timezone(&mut self) -> Answered<String> {
        self.zone_text("SELECT SESSIONTIMEZONE FROM DUAL")
    }

    fn database_timezone(&mut self) -> Answered<String> {
        self.zone_text("SELECT DBTIMEZONE FROM DUAL")
    }

    fn execute_returning(&mut self, s: &Statement, kinds: &[ReturnKind], kept: u64) -> Answered<(u64, Vec<Vec<Bind>>)> {
        let (binds, into) = returning_binds(s, kinds);
        let got = self.db.returning_plsql(s.text, &binds, &into, kept).map_err(without_help)?;
        Ok(returning_rows(kinds, got))
    }

    fn execute_returning_bulk(&mut self, s: &Statement, kinds: &[ReturnKind], held: Option<u64>) -> Answered<(u64, Vec<Vec<Bind>>)> {
        let (binds, into) = returning_binds(s, kinds);
        let got = self.db.returning_plsql_bulk(s.text, &binds, &into, held).map_err(without_help)?;
        Ok(returning_rows(kinds, got))
    }

    /// The session functions asked of the database, as a query of DUAL (SQL Language Reference
    /// 23, chapter 7): USER, UID, SYS_GUID as RAWTOHEX (a RAW of 16 bytes) and
    /// SYS_CONTEXT(namespace, attribute).
    fn session(&mut self, ask: SessionAsk<'_>) -> Answered<SessionValue> {
        let text_of = |v: String| Bind { value: Some(v), kind: BindKind::Text };
        let (text, binds): (&str, Vec<Bind>) = match ask {
            SessionAsk::User => ("SELECT USER FROM DUAL", vec![]),
            SessionAsk::Uid => ("SELECT UID FROM DUAL", vec![]),
            SessionAsk::Guid => ("SELECT RAWTOHEX(SYS_GUID()) FROM DUAL", vec![]),
            SessionAsk::Context { namespace, attribute } => (
                "SELECT SYS_CONTEXT(:1, :2) FROM DUAL",
                vec![text_of(namespace.to_string()), text_of(attribute.to_string())],
            ),
        };
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, text, &binds, false, &[]).map_err(without_help)?;
        let rows = self.db.fetch(SELECTED, 1, &[]).map_err(without_help);
        let _ = self.db.close(SELECTED);
        let cell = rows?.first().and_then(|r| r.first()).cloned().unwrap_or(Cell::Null);
        let value = bind_of(&cell)?.value.filter(|t| !t.is_empty());
        match ask {
            SessionAsk::User => Ok(value.map_or(SessionValue::Null, SessionValue::Text)),
            SessionAsk::Uid => match value {
                None => Ok(SessionValue::Null),
                Some(t) => t
                    .trim()
                    .parse::<i64>()
                    .map(SessionValue::Integer)
                    .map_err(|_| Failed::Refused(format!("not supported yet in PL/SQL: UID of the database, which is {t}"))),
            },
            SessionAsk::Guid => match value.as_deref().map(str::trim) {
                Some(t) if t.len() == 32 && t.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    let mut bytes = [0u8; 16];
                    for (i, b) in bytes.iter_mut().enumerate() {
                        *b = u8::from_str_radix(&t[2 * i..2 * i + 2], 16).map_err(|_| Failed::Refused(format!("not supported yet in PL/SQL: SYS_GUID of the database, which is {t}")))?;
                    }
                    Ok(SessionValue::Raw(bytes))
                }
                other => Err(Failed::Refused(format!("not supported yet in PL/SQL: SYS_GUID of the database, which is {other:?}"))),
            },
            SessionAsk::Context { .. } => Ok(value.map_or(SessionValue::Null, SessionValue::Text)),
        }
    }
}

/// The binds and the kinds of RETURNING INTO for the database.
fn returning_binds(s: &Statement, kinds: &[ReturnKind]) -> (Vec<Bind>, Vec<Returning>) {
    let binds: Vec<Bind> = s.binds.iter().map(|(_, b)| b.clone()).collect();
    let into: Vec<Returning> = kinds
        .iter()
        .map(|k| match k {
            ReturnKind::Number => Returning::Number,
            ReturnKind::Text => Returning::Text,
            ReturnKind::Boolean => Returning::Boolean,
        })
        .collect();
    (binds, into)
}

/// The rows of RETURNING INTO as binds of the interpreter.
fn returning_rows(kinds: &[ReturnKind], got: (u64, Vec<Vec<Option<String>>>)) -> (u64, Vec<Vec<Bind>>) {
    let (count, rows) = got;
    let rows = rows
        .into_iter()
        .map(|row| {
            row.into_iter()
                .zip(kinds)
                .map(|(v, k)| Bind {
                    value: v,
                    kind: match k {
                        ReturnKind::Number => BindKind::Number,
                        ReturnKind::Text => BindKind::Text,
                        ReturnKind::Boolean => BindKind::Boolean,
                    },
                })
                .collect()
        })
        .collect();
    (count, rows)
}

/// The answers of the description of the input for the statements of SQL of a block, which no
/// database executes: one for each, found by its text as the block has it, with the names of the
/// host variables of the program for its bind variables, and by their values (`with`). What a
/// statement gets is its rows, or `row-count`, or its error: `sqlcode` with `message`. Without an
/// answer it is refused.
pub struct Answers<'d> {
    pub description: &'d Description,
    pub given: &'d mut [usize],
    /// The host variable of each bind variable of the block, `:1` first.
    pub names: Vec<String>,
    /// The rows of the cursors which the block opened and has not closed, by handle, with the next
    /// row to fetch.
    pub cursors: HashMap<u64, (Vec<Vec<Bind>>, usize)>,
    pub next_cursor: u64,
}

impl<'d> Answers<'d> {
    pub fn new(description: &'d Description, given: &'d mut [usize], names: Vec<String>) -> Answers<'d> {
        Answers { description, given, names, cursors: HashMap::new(), next_cursor: 0 }
    }

    /// The name of the host variable of a bind variable of the block, or of an element of a host
    /// table as `"T(2)"`, or the bind variable.
    fn name(&self, bind: &str) -> String {
        let (at, rest) = match bind.split_once('(') {
            Some((at, rest)) => (at, Some(rest)),
            None => (bind, None),
        };
        let mapped = at.parse::<usize>().ok().and_then(|i| self.names.get(i.wrapping_sub(1))).map_or(at.to_string(), |n| n.trim_start_matches(':').to_string());
        match rest {
            Some(rest) => format!("{mapped}({rest}"),
            None => mapped,
        }
    }

    /// The text as the block has it, with the names of the host variables.
    fn written(&self, text: &str) -> String {
        let mut out = String::new();
        let mut quote = None;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            out.push(c);
            match (quote, c) {
                (Some(q), _) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '\'' | '"') => quote = Some(c),
                (None, ':') => {
                    let mut digits = String::new();
                    while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                        digits.push(*d);
                        chars.next();
                    }
                    if !digits.is_empty() {
                        out.push_str(&self.name(&digits));
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Finds the answer of `s` and checks the parts which are not for a statement of SQL of a
    /// block; returns the row of the answer and the statement's text as written.
    fn locate(&mut self, s: &Statement) -> Answered<(usize, String)> {
        let written = if s.dynamic { s.written.to_string() } else { self.written(s.written) };
        let w = words(&written);
        let refuse = |why: String| Err(Failed::Refused(format!("{why}: {}", super::short(&written))));
        let values: Vec<(String, Option<String>)> = s
            .binds
            .iter()
            .map(|(n, b)| {
                let name = if s.dynamic { n.to_uppercase() } else { self.name(n).to_uppercase() };
                (name, b.value.clone())
            })
            .collect();
        let mut found = None;
        // An answer with columns only describes (DESCRIBE, and the columns of %ROWTYPE); it is
        // not a row of the answer itself.
        for (i, a) in self.description.sql.iter().enumerate().filter(|(_, a)| a.fits(&w) && a.columns.is_none()) {
            let mut is_it = true;
            for (name, wanted) in &a.with {
                match values.iter().find(|(n, _)| n.replace(' ', "") == *name) {
                    Some((_, v)) => is_it &= super::is_value(wanted, v),
                    None => return refuse(format!("the answer in line {} of the description of the input has {name} in `with`, which this does not use", a.line)),
                }
            }
            if is_it && (a.repeats || self.given[i] == 0) {
                found = Some(i);
                break;
            }
        }
        let Some(i) = found else { return refuse("the description of the input has no answer for this statement of SQL of a block of PL/SQL".into()) };
        self.given[i] += 1;
        let a = &self.description.sql[i];
        if !a.sets.is_empty() || !a.opens.is_empty() || !a.result_sets.is_empty() {
            return refuse(format!("the answer in line {} of the description of the input has sets, opens or result-sets, which are not for a statement of SQL of a block", a.line));
        }
        if a.ending.code < 0 {
            let Some(message) = a.ending.message.clone() else {
                return refuse(format!("the answer in line {} of the description of the input needs the message of its error, which SQLERRM gives", a.line));
            };
            return Err(Failed::Database { code: -a.ending.code, message });
        }
        if a.ending.code != 0 {
            return refuse(format!("the answer in line {} of the description of the input has sqlcode {}: rows tells what a query of a block finds", a.line, a.ending.code));
        }
        Ok((i, written))
    }

    /// Runs the statement of the answer: `all` for BULK COLLECT, which takes all its rows.
    fn run(&mut self, s: &Statement, all: bool) -> Answered<Executed> {
        let (i, written) = self.locate(s)?;
        let w = words(&written);
        let refuse = |why: String| Err(Failed::Refused(format!("{why}: {}", super::short(&written))));
        let a = &self.description.sql[i];
        if s.query {
            let Some(rows) = &a.rows else {
                return refuse(format!("the answer in line {} of the description of the input needs the rows of the query", a.line));
            };
            let mut out = Vec::new();
            for r in rows.iter().take(if all { usize::MAX } else { 2 }) {
                out.push(r.iter().map(bind_of).collect::<Answered<Vec<_>>>()?);
            }
            return Ok(Executed { count: out.len() as u64, rows: out });
        }
        let first = w.first().map_or("", String::as_str);
        let count = match (first, a.ending.rows) {
            ("COMMIT" | "ROLLBACK" | "SAVEPOINT" | "LOCK" | "SET", _) => 0,
            (_, Some(n)) if n >= 0 => n as u64,
            _ => return refuse(format!("the answer in line {} of the description of the input needs row-count, the rows which the statement processed", a.line)),
        };
        Ok(Executed { rows: Vec::new(), count })
    }
}

/// A column of an answer with columns, as the interpreter sees it: the Oracle internal type code
/// of Pro*COBOL Programmer's Guide 10.2, Table 11-1 (1 VARCHAR2, 2 NUMBER, 12 DATE, 96 CHAR),
/// or the SQLTYPE of Db2.
fn described_column(c: &crate::Column) -> Answered<Column> {
    if let Some(o) = &c.oracle {
        return Ok(Column { name: c.name.clone(), code: o.kind, size: o.length, precision: o.precision, scale: o.scale, national: o.national == Some(2) });
    }
    let code = if crate::is_string(c.kind) {
        if matches!(c.kind & !1, 448 | 464 | 468) {
            96
        } else {
            1
        }
    } else if matches!(c.kind & !1, 480 | 484 | 580 | 996) {
        2
    } else if matches!(c.kind, 384 | 385) {
        12
    } else {
        return Err(Failed::Refused(format!("not supported without a database: a column of the type {} of the answer, which is no text, number or date", c.kind)));
    };
    let (precision, scale) = if code == 2 && c.length > 255 {
        let p = c.length / 256;
        (if p > 0 { Some(p as i64) } else { None }, Some((c.length % 256) as i64))
    } else {
        (None, None)
    };
    Ok(Column { name: c.name.clone(), code, size: c.length as i64, precision, scale, national: false })
}

impl Sql for Answers<'_> {
    fn parse(&mut self, _text: &str) -> Answered<Checked> {
        Err(Failed::Refused("not supported without a database: parsing a statement of SQL".into()))
    }

    /// The columns of a query from an answer with `columns`, which give their names, order and
    /// types without a database (for %ROWTYPE and cursor FOR loops).
    fn describe(&mut self, text: &str) -> Answered<Vec<Column>> {
        let written = self.written(text);
        let w = words(&written);
        for a in &self.description.sql {
            if !a.fits(&w) {
                continue;
            }
            let Some(columns) = &a.columns else { continue };
            let mut out = Vec::new();
            for c in columns {
                out.push(described_column(c)?);
            }
            return Ok(out);
        }
        Err(Failed::Refused(format!("not supported without a database: the description of the input has no answer with columns for {}", super::short(&written))))
    }

    fn execute(&mut self, s: &Statement) -> Answered<Executed> {
        self.run(s, false)
    }

    /// All rows of a query, for BULK COLLECT.
    fn execute_bulk(&mut self, s: &Statement) -> Answered<Executed> {
        self.run(s, true)
    }

    fn open(&mut self, s: &Statement) -> Answered<u64> {
        let (i, written) = self.locate(s)?;
        let a = &self.description.sql[i];
        let refuse = |why: String| Err(Failed::Refused(format!("{why}: {}", super::short(&written))));
        let Some(rows) = &a.rows else {
            return refuse(format!("the answer in line {} of the description of the input needs the rows of the query", a.line));
        };
        let rows = rows.iter().map(|r| r.iter().map(bind_of).collect::<Answered<Vec<_>>>()).collect::<Answered<Vec<_>>>()?;
        self.next_cursor += 1;
        let handle = self.next_cursor;
        self.cursors.insert(handle, (rows, 0));
        Ok(handle)
    }

    fn fetch(&mut self, cursor: u64) -> Answered<Option<Vec<Bind>>> {
        let Some((rows, at)) = self.cursors.get_mut(&cursor) else {
            return Err(Failed::Database { code: 1001, message: "ORA-01001: cursor number is invalid or does not exist".into() });
        };
        if *at >= rows.len() {
            return Ok(None);
        }
        let row = rows[*at].clone();
        *at += 1;
        Ok(Some(row))
    }

    fn close(&mut self, cursor: u64) -> Answered<()> {
        if self.cursors.remove(&cursor).is_none() {
            return Err(Failed::Database { code: 1001, message: "ORA-01001: cursor number is invalid or does not exist".into() });
        }
        Ok(())
    }

    fn execute_returning(&mut self, s: &Statement, _kinds: &[ReturnKind], _kept: u64) -> Answered<(u64, Vec<Vec<Bind>>)> {
        let (i, written) = self.locate(s)?;
        let refuse = |why: String| Err(Failed::Refused(format!("{why}: {}", super::short(&written))));
        let a = &self.description.sql[i];
        let Some(rows) = &a.rows else {
            return refuse(format!("the answer in line {} of the description of the input needs the rows of RETURNING INTO", a.line));
        };
        let rows = rows.iter().map(|r| r.iter().map(bind_of).collect::<Answered<Vec<_>>>()).collect::<Answered<Vec<_>>>()?;
        let count = match a.ending.rows {
            Some(n) if n >= 0 => n as u64,
            _ => return refuse(format!("the answer in line {} of the description of the input needs row-count, the rows which the statement processed", a.line)),
        };
        Ok((count, rows))
    }

    /// The session functions from `[database.session]` of the description of the input
    /// (input.md, "The interpreter of PL/SQL"): USER and UID from `user` and `uid`, and
    /// SYS_CONTEXT('USERENV', parameter) from `userenv`, with SESSION_USER the same as USER and
    /// SESSION_USERID the same as UID (SQL Language Reference 23, SYS_CONTEXT, Table 18, and
    /// USER, UID: the session user who logged on). SYS_GUID, another namespace and a parameter
    /// which is not given are refused, with why.
    fn session(&mut self, ask: SessionAsk<'_>) -> Answered<SessionValue> {
        let missing = |why: String| Err(Failed::Refused(format!("not supported without a database: {why}")));
        let Some(s) = self.description.database.as_ref().and_then(|d| d.session.as_ref()) else {
            return missing(format!("{}: the description of the input has no [database.session]", ask.named()));
        };
        match ask {
            SessionAsk::User => match &s.user {
                Some(u) => Ok(SessionValue::Text(u.clone())),
                None => missing("USER: the description of the input has no user in [database.session]".into()),
            },
            SessionAsk::Uid => match s.uid {
                Some(u) => Ok(SessionValue::Integer(u as i64)),
                None => missing("UID: the description of the input has no uid in [database.session]".into()),
            },
            SessionAsk::Guid => missing("SYS_GUID: only the database generates one, and the description of the input gives no value for it".into()),
            SessionAsk::Context { namespace, attribute } => {
                if !namespace.eq_ignore_ascii_case("USERENV") {
                    return missing(format!("SYS_CONTEXT('{namespace}', '{attribute}'): the description of the input has only the namespace USERENV, in userenv of [database.session]"));
                }
                let upper = attribute.to_ascii_uppercase();
                if let Some(v) = s.userenv.get(&upper) {
                    return Ok(v.clone().map_or(SessionValue::Null, SessionValue::Text));
                }
                match upper.as_str() {
                    "SESSION_USER" => match &s.user {
                        Some(u) => Ok(SessionValue::Text(u.clone())),
                        None => missing("SYS_CONTEXT('USERENV', 'SESSION_USER'): the description of the input has no SESSION_USER in userenv and no user in [database.session]".into()),
                    },
                    // SYS_CONTEXT gives a VARCHAR2: the digits of UID.
                    "SESSION_USERID" => match s.uid {
                        Some(u) => Ok(SessionValue::Text(u.to_string())),
                        None => missing("SYS_CONTEXT('USERENV', 'SESSION_USERID'): the description of the input has no SESSION_USERID in userenv and no uid in [database.session]".into()),
                    },
                    _ => missing(format!("SYS_CONTEXT('USERENV', '{upper}'): the description of the input has no {upper} in userenv of [database.session]")),
                }
            }
        }
    }
}

pub struct Interpreted {
    /// The database of `[database]`, if there is one.
    inner: Option<Box<dyn Database>>,
    options: Options,
    /// What each connection keeps from block to block, as each is a session of its own: the buffer
    /// of DBMS_OUTPUT. A new connection begins a new one.
    sessions: HashMap<String, Session>,
    /// The connection of [`Database::at`].
    connection: String,
}

impl Interpreted {
    /// For the major version of Oracle of `kind`, one of [`crate::INTERPRETED`], whose cases are
    /// checked against Oracle AI Database 26ai Free, release 23.26.
    pub fn new(inner: Option<Box<dyn Database>>, version: u16) -> Interpreted {
        Interpreted { inner, options: Options { version: version.to_string() }, sessions: HashMap::new(), connection: String::new() }
    }

    fn inner(&mut self) -> Answered<&mut Box<dyn Database>> {
        // Without connect the answers have the other statements (`to_the_database`).
        self.inner.as_mut().ok_or_else(|| Failed::Refused("not supported without connect of [database]: statements of SQL for the database".into()))
    }
}

impl Database for Interpreted {
    /// The connection is that of the database of `[database]`; without one, only blocks without SQL run here, so there is none to choose.
    fn at(&mut self, connection: &str) {
        self.connection = connection.to_string();
        if let Some(inner) = self.inner.as_mut() {
            inner.at(connection);
        }
    }

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        self.inner()?.connect(user, password, using)?;
        self.sessions.insert(self.connection.clone(), Session::default());
        Ok(())
    }

    fn execute(&mut self, text: &str, binds: &mut [Bind]) -> Answered<u64> {
        self.execute_answered(text, binds, &mut NoSql)
    }

    /// A block: its SQL goes to the database of `[database]`, or without one to the answers of
    /// the description of the input. CREATE and DROP of stored subprograms belong to the
    /// interpreter, and CALL executes one of them (or of a package).
    fn execute_answered(&mut self, text: &str, binds: &mut [Bind], answers: &mut dyn Sql) -> Answered<u64> {
        if let Some(kind) = stored_statement(text) {
            let session = self.sessions.entry(self.connection.clone()).or_default();
            return match kind {
                Stored::Create => match self.inner.as_mut() {
                    Some(inner) => cobaltite_plsql::create(text, &mut Inner::new(&mut **inner), session, &self.options).map(|()| 0),
                    None => cobaltite_plsql::create(text, answers, session, &self.options).map(|()| 0),
                },
                Stored::Drop => cobaltite_plsql::drop_object(text, session, &self.options).map(|()| 0),
                Stored::Call => {
                    let block = call_block(text)?;
                    let order = bind_order(&block, binds.len());
                    let mut local: Vec<Bind> = order.iter().map(|&i| binds[i].clone()).collect();
                    let result = match self.inner.as_mut() {
                        Some(inner) => cobaltite_plsql::run(&block, &mut local, &mut Inner::new(&mut **inner), session, &self.options),
                        None => cobaltite_plsql::run(&block, &mut local, answers, session, &self.options),
                    };
                    for (k, &i) in order.iter().enumerate() {
                        binds[i] = local[k].clone();
                    }
                    match result {
                        Err(Failed::Database { code: 6550, message }) if message.contains("PLS-00201: identifier '") => {
                            // CALL of a subprogram which is not there: ORA-06576, as SQL CALL
                            // gives it (measured on Oracle Database Free 23.26.4).
                            Err(Failed::Database {
                                code: 6576,
                                message: "ORA-06576: not a valid function or procedure name\nHelp: https://docs.oracle.com/error-help/db/ora-06576/".into(),
                            })
                        }
                        other => other,
                    }
                }
            };
        }
        if super::is_plsql_block(text) {
            let session = self.sessions.entry(self.connection.clone()).or_default();
            return match self.inner.as_mut() {
                Some(inner) => cobaltite_plsql::run(text, binds, &mut Inner::new(&mut **inner), session, &self.options),
                None => cobaltite_plsql::run(text, binds, answers, session, &self.options),
            };
        }
        self.inner()?.execute(text, binds)
    }

    fn execute_block(&mut self, text: &str, binds: &mut [Bound]) -> Answered<u64> {
        self.execute_block_answered(text, binds, &mut NoSql)
    }

    /// A block with host tables (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13): each is a
    /// PL/SQL table of `INDEX BY BINARY_INTEGER` to the interpreter, with its elements of the
    /// type which the database binds them as, and the block gives back as many elements as the
    /// PL/SQL table has.
    fn execute_block_answered(&mut self, text: &str, binds: &mut [Bound], answers: &mut dyn Sql) -> Answered<u64> {
        if binds.iter().any(|b| matches!(b, Bound::Cursor(_))) {
            return Err(Failed::Refused("not supported yet in PL/SQL: a block which a cursor variable is passed to, as the interpreter of PL/SQL has no cursor variables yet".into()));
        }
        let mut given: Vec<cobaltite_plsql::BlockBind> = binds
            .iter()
            .map(|b| match b {
                Bound::One(b) => cobaltite_plsql::BlockBind::One(b.clone()),
                Bound::Table { kind, elements } => cobaltite_plsql::BlockBind::Table {
                    kind: match kind {
                        TableKind::Number => cobaltite_plsql::TableKind::Number,
                        TableKind::Char => cobaltite_plsql::TableKind::Char,
                        TableKind::Varchar2 => cobaltite_plsql::TableKind::Varchar2,
                    },
                    elements: elements.clone(),
                },
                Bound::Cursor(_) => unreachable!("a cursor variable is refused above"),
            })
            .collect();
        let session = self.sessions.entry(self.connection.clone()).or_default();
        let result = match self.inner.as_mut() {
            Some(inner) => cobaltite_plsql::run_block(text, &mut given, &mut Inner::new(&mut **inner), session, &self.options),
            None => cobaltite_plsql::run_block(text, &mut given, answers, session, &self.options),
        };
        result?;
        for (b, g) in binds.iter_mut().zip(given) {
            match (b, g) {
                (Bound::One(b), cobaltite_plsql::BlockBind::One(g)) => *b = g,
                (Bound::Table { elements, .. }, cobaltite_plsql::BlockBind::Table { elements: given, .. }) => *elements = given,
                _ => {}
            }
        }
        Ok(1)
    }

    fn execute_many(&mut self, text: &str, rows: &[Vec<Bind>]) -> (u64, Answered<()>) {
        match self.inner() {
            Ok(inner) => inner.execute_many(text, rows),
            Err(e) => (0, Err(e)),
        }
    }

    fn returning(&mut self, text: &str, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        self.inner()?.returning(text, binds, into)
    }

    fn returning_plsql(&mut self, text: &str, binds: &[Bind], into: &[Returning], kept: u64) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        self.inner()?.returning_plsql(text, binds, into, kept)
    }

    fn returning_plsql_bulk(&mut self, text: &str, binds: &[Bind], into: &[Returning], held: Option<u64>) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        self.inner()?.returning_plsql_bulk(text, binds, into, held)
    }

    fn describe(&mut self, text: &str) -> Answered<Vec<Described>> {
        // A query is the database's to describe.
        self.inner()?.describe(text)
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind], scrollable: bool, locators: &[bool]) -> Answered<()> {
        self.inner()?.open(cursor, text, binds, scrollable, locators)
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<crate::Cell>, u64)>> {
        self.inner()?.scroll(cursor, to, into)
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> Answered<Vec<Vec<crate::Cell>>> {
        self.inner()?.fetch(cursor, n, into)
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.inner()?.close(cursor)
    }

    fn commit(&mut self) -> Answered<()> {
        self.inner()?.commit()
    }

    fn rollback(&mut self) -> Answered<()> {
        self.inner()?.rollback()
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.inner()?.disconnect()?;
        self.sessions.remove(&self.connection);
        Ok(())
    }

    fn last_rowid(&self) -> Option<String> {
        self.inner.as_ref().and_then(|inner| inner.last_rowid())
    }

    fn charset(&self) -> Option<String> {
        self.inner.as_ref().and_then(|inner| inner.charset())
    }

    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        self.inner()?.lob(op)
    }
}

/// What a statement is for the stored subprograms and packages of the interpreter: CREATE or
/// DROP of one, or CALL of one.
#[derive(Clone, Copy, PartialEq)]
enum Stored {
    Create,
    Drop,
    Call,
}

fn stored_statement(text: &str) -> Option<Stored> {
    let w = words(text);
    match w.first().map(String::as_str) {
        Some("CALL") => Some(Stored::Call),
        Some("CREATE") => {
            let mut i = 1;
            if w.get(i).map(String::as_str) == Some("OR") && w.get(i + 1).map(String::as_str) == Some("REPLACE") {
                i += 2;
            }
            if matches!(w.get(i).map(String::as_str), Some("EDITIONABLE" | "NONEDITIONABLE")) {
                i += 1;
            }
            matches!(w.get(i).map(String::as_str), Some("PROCEDURE" | "FUNCTION" | "PACKAGE")).then_some(Stored::Create)
        }
        Some("DROP") => {
            let mut i = 1;
            if w.get(i).map(String::as_str) == Some("PUBLIC") {
                i += 1;
            }
            matches!(w.get(i).map(String::as_str), Some("PROCEDURE" | "FUNCTION" | "PACKAGE")).then_some(Stored::Drop)
        }
        _ => None,
    }
}

/// The block of PL/SQL which does `CALL name(arguments) [INTO target]`: a procedure call as a
/// statement, or a function call whose value goes into the target of INTO.
fn call_block(text: &str) -> Result<String, Failed> {
    let t = text.trim();
    if t.len() < 4 || !t[..4].eq_ignore_ascii_case("CALL") {
        return Err(Failed::Refused(format!("not supported yet in PL/SQL: this statement: {t}")));
    }
    let rest = t[4..].trim();
    let (name, args, tail) = match rest.find('(') {
        Some(open) => {
            let mut depth = 0usize;
            let mut quote = false;
            let mut close = None;
            for (i, c) in rest[open..].char_indices() {
                if c == '\'' {
                    quote = !quote;
                } else if !quote && c == '(' {
                    depth += 1;
                } else if !quote && c == ')' {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
            }
            let Some(close) = close else {
                return Err(Failed::Refused(format!("not supported yet in PL/SQL: this CALL without a closing parenthesis: {t}")));
            };
            (rest[..open].trim(), &rest[open + 1..close], rest[close + 1..].trim())
        }
        None => (rest.trim_end_matches(';').trim(), "", ""),
    };
    let tail = tail.trim_end_matches(';').trim();
    if tail.is_empty() {
        Ok(format!("BEGIN {name}({args}); END;"))
    } else if tail.len() >= 4 && tail[..4].eq_ignore_ascii_case("INTO") {
        let target = tail[4..].trim();
        Ok(format!("BEGIN {target} := {name}({args}); END;"))
    } else {
        Err(Failed::Refused(format!("not supported yet in PL/SQL: this CALL: {t}")))
    }
}

/// Which bind variable of `binds` (from 0) each `:n` of the block is, in the order of their first
/// places, as [`cobaltite_plsql::run`] takes them.
fn bind_order(block: &str, count: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut quote = false;
    let mut chars = block.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            quote = !quote;
        } else if !quote && c == ':' {
            let mut digits = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    digits.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            if let Ok(n) = digits.parse::<usize>() {
                if (1..=count).contains(&n) && !out.contains(&(n - 1)) {
                    out.push(n - 1);
                }
            }
        }
    }
    out
}
