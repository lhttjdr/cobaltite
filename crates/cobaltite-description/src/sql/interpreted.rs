//! [`Database`] whose blocks of PL/SQL the interpreter of cobaltite-plsql executes, of
//! `plsql = "interpreter"` of `[database]`: with `connect`, the other statements, and the SQL in a
//! block, go to that database; without it the answers of the description of the input have them,
//! and only the blocks come here (docs/using/input/interpreters.md, "The interpreter of PL/SQL").

use std::collections::HashMap;
use std::sync::Arc;

use cobaltite_plsql::{Checked, Column, DatabaseCharset, Executed, NoSql, Options, ReturnKind, Session, SessionAsk, SessionFormats, SessionValue, Sql, Statement};

use cobaltite_plsql_base::{Answered, Bind, BindKind, Failed, Zoned};

use super::database::{self, Bound, Chars, Database, Described, LobData, LobDone, LobInto, LobOp, Returning, Scroll, TableKind};
use super::nls::Charset;
use super::sizes::{given_bytes, long_element, plsql_bytes, table_size, text_bind, widest, DPI_MAX_BASIC_BUFFER_SIZE};
use crate::{words, Cell, Description, Value};

/// The database of `[database]` for the statements of SQL of a block, with the cursors which the
/// block opened and has not closed; their names with the database are those of the handles which
/// this gives (`PL/SQL cursor n`).
///
/// The database undoes a statement which fails, a block as well (measured on Oracle Database Free 23.26.4), but here it gets the
/// statements of a block one by one. So each block, and each block of EXECUTE IMMEDIATE in one, has a savepoint before its first
/// statement which changes anything, and one which fails goes back to it.
struct Inner<'d> {
    db: &'d mut dyn Database,
    next: u64,
    /// How many blocks are running, one within the other.
    blocks: usize,
    /// The savepoints of the transaction which the blocks set since they began, in their order.
    marks: Vec<Mark>,
    /// The columns with a time zone of the queries which are open, by the names of their cursors.
    zoned: HashMap<String, Vec<Option<Zoned>>>,
}

/// A savepoint.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Mark {
    /// Of the interpreter: of the block at this depth, from 1.
    Block(usize),
    /// Of the block, by its name.
    Named(String),
}

/// What a statement does to the transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Control {
    /// COMMIT and ROLLBACK, and with `false` a statement of data definition, which commits only once the database has parsed it.
    Ends(bool),
    Savepoint(String),
    RollbackTo(String),
    /// It may change something, or lock rows.
    Changes,
    None,
}

impl Control {
    fn of(text: &str) -> Control {
        let w = words(text);
        let word = |i: usize| w.get(i).map(String::as_str).unwrap_or_default();
        let after = |i: usize, skipped: &str| i + usize::from(word(i) == skipped);
        match word(0) {
            "COMMIT" => Control::Ends(true),
            "SAVEPOINT" => Control::Savepoint(word(1).into()),
            "ROLLBACK" => match after(1, "WORK") {
                i if word(i) == "TO" => Control::RollbackTo(word(after(i + 1, "SAVEPOINT")).into()),
                _ => Control::Ends(true),
            },
            // FOR UPDATE locks rows.
            "SELECT" | "WITH" if !w.iter().any(|w| w == "UPDATE") => Control::None,
            _ if super::definition(&w).is_some() => Control::Ends(false),
            _ => Control::Changes,
        }
    }
}

impl<'d> Inner<'d> {
    fn new(db: &'d mut dyn Database) -> Inner<'d> {
        Inner { db, next: 0, blocks: 0, marks: Vec::new(), zoned: HashMap::new() }
    }

    fn name(cursor: u64) -> String {
        format!("PL/SQL cursor {cursor}")
    }

    /// Executes a statement which is no query.
    fn control(&mut self, text: &str) -> Answered<()> {
        self.db.execute(&Chars::utf8(text), &mut []).map(|_| ()).map_err(inner_failed)
    }

    /// The savepoint of the block at this depth.
    fn savepoint(block: usize) -> String {
        format!("COBALTITE$BLOCK{block}")
    }

    /// Runs the statement `text` with `run`, between what its effect on the transaction needs: before one which may change something, the
    /// savepoint of each running block which has none.
    fn transacted<T>(&mut self, text: &str, run: impl FnOnce(&mut Self) -> Answered<T>) -> Answered<T> {
        let control = Control::of(text);
        if !matches!(control, Control::None | Control::Ends(true) | Control::RollbackTo(_)) {
            for block in 1..=self.blocks {
                if !self.marks.contains(&Mark::Block(block)) {
                    self.control(&format!("SAVEPOINT {}", Inner::savepoint(block)))?;
                    self.marks.push(Mark::Block(block));
                }
            }
        }
        let done = run(self);
        match (control, done.is_ok()) {
            (Control::Ends(_), true) => self.marks.clear(),
            // One which failed may have ended the transaction all the same: a statement of data definition commits what was there before it,
            // unless the database did not come to execute it, and a COMMIT which a deferred constraint makes fail (ORA-02091) rolls it back.
            (Control::Ends(_), false) => {
                let left = self.text_of("SELECT NVL(DBMS_TRANSACTION.LOCAL_TRANSACTION_ID, '-') FROM DUAL", "the transaction of the session");
                // An error of asking does not hide that of the statement; the savepoints stay, and going back to one which is gone tells it.
                if left.is_ok_and(|t| t == "-") {
                    self.marks.clear();
                }
            }
            (Control::Savepoint(name), true) => {
                let mark = Mark::Named(name);
                self.marks.retain(|m| *m != mark);
                self.marks.push(mark);
            }
            // Those after it are gone; to one of the program, which is before them all, every one.
            (Control::RollbackTo(name), true) => {
                let kept = self.marks.iter().position(|m| *m == Mark::Named(name.clone())).map_or(0, |i| i + 1);
                self.marks.truncate(kept);
            }
            _ => {}
        }
        done
    }

    /// Opens a cursor for a query of a block, and remembers its columns with a time zone.
    fn open_query(&mut self, cursor: &str, text: &str, binds: &[database::Bind]) -> Answered<()> {
        let mut zoned = self.transacted(text, |i| i.db.open_of_block(cursor, &Chars::utf8(text), binds).map_err(inner_failed))?;
        if zoned.contains(&Some(Zoned::Zone)) {
            for (of, now) in zoned.iter_mut().zip(cobaltite_plsql::clock_columns(text)) {
                if now && *of == Some(Zoned::Zone) {
                    *of = Some(Zoned::Now);
                }
            }
        }
        self.zoned.insert(cursor.to_string(), zoned);
        Ok(())
    }

    /// A row of a cursor of [`Inner::open_query`], for the interpreter.
    fn row(&self, cursor: &str, cells: &[Cell]) -> Answered<Vec<Bind>> {
        let zoned = self.zoned.get(cursor);
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let mut b = bind_of(c)?;
                if let Some(of) = zoned.and_then(|z| z.get(i)).copied().flatten() {
                    b.kind = BindKind::Zoned(of);
                }
                Ok(b)
            })
            .collect()
    }

    /// The one text which a query gives; `what` is what it asks for.
    fn text_of(&mut self, query: &str, what: &str) -> Answered<String> {
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, &Chars::utf8(query), &[], 0, false, &[], &[], &[]).map_err(inner_failed)?;
        let rows = database::all_rows(self.db.fetch(SELECTED, 1, &[])).map_err(inner_failed);
        let _ = self.db.close(SELECTED);
        match rows?.into_iter().next().and_then(|r| r.into_iter().next()) {
            Some(Cell::Value(Value::Text(t))) => Ok(t),
            _ => Err(Failed::Refused(format!("not supported yet in PL/SQL: {what} is no text"))),
        }
    }
}

/// A bind of the interpreter for its database, which is connected to in UTF-8; a national text
/// as its AL16UTF16 (`database::national_chars`).
fn to_inner(b: &Bind) -> database::Bind {
    let chars = |t: &str| if b.kind == BindKind::National { database::national_chars(t) } else { Chars::utf8(t) };
    database::Bind { value: b.value.as_deref().map(chars), kind: b.kind, declared: 0 }
}

/// A text which the database in UTF-8 gave.
fn of_utf8(c: Chars) -> Answered<String> {
    String::from_utf8(c.0).map_err(|e| Failed::Refused(format!("the Oracle client gave a text which is not UTF-8: {e}")))
}

fn from_inner(b: database::Bind) -> Answered<Bind> {
    let value = match b.kind {
        BindKind::National => b.value.map(|c| database::national_text(&c).map_err(Failed::Refused)).transpose()?,
        _ => b.value.map(of_utf8).transpose()?,
    };
    Ok(Bind { value, kind: b.kind })
}

/// An error of the database in UTF-8 for the interpreter.
fn failed_inner(f: database::Failed) -> Failed {
    match f {
        database::Failed::Database { code, message, .. } => match of_utf8(message) {
            Ok(message) => Failed::Database { code, message },
            Err(e) => e,
        },
        database::Failed::Refused(why) => Failed::Refused(why),
    }
}

/// The same, as the interpreter takes it for the statements of SQL of a block: see [`without_help`].
fn inner_failed(f: database::Failed) -> Failed {
    without_help(failed_inner(f))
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
        // All its digits, as a NUMBER of PL/SQL has them too.
        Cell::Value(Value::Long(n)) => Ok(Bind { value: Some(n.text.clone()), kind: BindKind::Number }),
        Cell::Boolean(b) => Ok(Bind { value: Some(if *b { "TRUE".into() } else { "FALSE".into() }), kind: BindKind::Boolean }),
        // A DATE or TIMESTAMP column of a statement of a block (`Database::open_of_block`).
        Cell::Datetime(d) => Ok(Bind { value: Some(d.iso()), kind: BindKind::Date }),
        _ => Err(Failed::Refused("not supported yet in PL/SQL: a value of a column which is no text and no number".into())),
    }
}

/// Parses a statement with DBMS_SQL, which executes nothing but DDL, which a block has none of:
/// its error and where it is (DBMS_SQL.LAST_ERROR_POSITION), or the type of each column of a
/// query (DBMS_SQL.DESCRIBE_COLUMNS2) (PL/SQL Packages and Types Reference 23, DBMS_SQL). The bind
/// variables come in the order of their first places. DESCRIBE_COLUMNS2, as the DESC_TAB of
/// DESCRIBE_COLUMNS has a name of 32 bytes at most, longer ones being ORA-06502 (measured on Oracle
/// Free 23.26.4 with a column REGEXP_SUBSTR(DUMP(:TXT, 1016), ...)), while DESC_TAB2 takes 32767.
const PARSE: &str = "DECLARE
  t VARCHAR2(32767) := :1;
  q INTEGER := :2;
  c INTEGER := DBMS_SQL.OPEN_CURSOR;
  n INTEGER;
  d DBMS_SQL.DESC_TAB2;
  k VARCHAR2(4000);
BEGIN
  BEGIN
    DBMS_SQL.PARSE(c, t, DBMS_SQL.NATIVE);
    IF q = 1 THEN
      DBMS_SQL.DESCRIBE_COLUMNS2(c, n, d);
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
        let given = [text_of(Some(text.into())), number(Some(if query { "1" } else { "0" }.into())), number(None), number(None), text_of(None), text_of(None)];
        let mut sent: Vec<database::Bind> = given.iter().map(to_inner).collect();
        self.db.execute(&Chars::utf8(PARSE), &mut sent).map_err(inner_failed)?;
        let binds = sent.into_iter().map(from_inner).collect::<Answered<Vec<_>>>()?;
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
        let binds: Vec<database::Bind> = s.binds.iter().map(|(_, b)| to_inner(b)).collect();
        if !s.query {
            let mut binds = binds;
            let count = self.transacted(s.text, |i| i.db.execute(&Chars::utf8(s.text), &mut binds).map_err(inner_failed))?;
            return Ok(Executed { rows: Vec::new(), count });
        }
        let _ = self.db.close(SELECTED);
        self.open_query(SELECTED, s.text, &binds)?;
        let rows = database::all_rows(self.db.fetch(SELECTED, 2, &[])).map_err(inner_failed);
        let _ = self.db.close(SELECTED);
        let rows = rows?.iter().map(|r| self.row(SELECTED, r)).collect::<Answered<Vec<_>>>()?;
        Ok(Executed { count: rows.len() as u64, rows })
    }

    fn describe(&mut self, text: &str) -> Answered<Vec<Column>> {
        let columns = self.db.describe(&Chars::utf8(text)).map_err(inner_failed)?;
        columns
            .into_iter()
            .map(|c| {
                Ok(Column {
                    name: of_utf8(c.name)?,
                    code: c.code,
                    size: c.size,
                    precision: c.precision.filter(|p| *p > 0),
                    scale: c.scale,
                    national: c.national,
                })
            })
            .collect()
    }

    fn open(&mut self, s: &Statement) -> Answered<u64> {
        self.next += 1;
        let handle = self.next;
        let binds: Vec<database::Bind> = s.binds.iter().map(|(_, b)| to_inner(b)).collect();
        self.open_query(&Inner::name(handle), s.text, &binds)?;
        Ok(handle)
    }

    fn fetch(&mut self, cursor: u64) -> Answered<Option<Vec<Bind>>> {
        let rows = database::all_rows(self.db.fetch(&Inner::name(cursor), 1, &[])).map_err(inner_failed)?;
        match rows.into_iter().next() {
            None => Ok(None),
            Some(row) => self.row(&Inner::name(cursor), &row).map(Some),
        }
    }

    fn close(&mut self, cursor: u64) -> Answered<()> {
        self.zoned.remove(&Inner::name(cursor));
        self.db.close(&Inner::name(cursor)).map_err(inner_failed)
    }

    /// All rows of the query, for BULK COLLECT: fetched a thousand at a time.
    fn execute_bulk(&mut self, s: &Statement) -> Answered<Executed> {
        let binds: Vec<database::Bind> = s.binds.iter().map(|(_, b)| to_inner(b)).collect();
        let _ = self.db.close(SELECTED);
        self.open_query(SELECTED, s.text, &binds)?;
        let mut cells = Vec::new();
        let fetched = loop {
            match database::all_rows(self.db.fetch(SELECTED, 1000, &[])) {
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
        fetched.map_err(inner_failed)?;
        let rows = cells.iter().map(|r| self.row(SELECTED, r)).collect::<Answered<Vec<_>>>()?;
        Ok(Executed { count: rows.len() as u64, rows })
    }

    fn session_timezone(&mut self) -> Answered<String> {
        self.text_of("SELECT SESSIONTIMEZONE FROM DUAL", "SESSIONTIMEZONE, the time zone of the session,")
    }

    fn database_timezone(&mut self) -> Answered<String> {
        self.text_of("SELECT DBTIMEZONE FROM DUAL", "DBTIMEZONE, the time zone of the database,")
    }

    fn system_time(&mut self) -> Answered<Option<String>> {
        self.text_of("SELECT TO_CHAR(SYSTIMESTAMP, 'YYYY-MM-DD HH24:MI:SS.FF9 TZH:TZM') FROM DUAL", "SYSTIMESTAMP, the time of the database,").map(Some)
    }

    fn begin_block(&mut self) {
        self.blocks += 1;
    }

    fn end_block(&mut self, failed: bool) -> Answered<()> {
        let block = Mark::Block(self.blocks);
        self.blocks -= 1;
        let Some(at) = self.marks.iter().position(|m| *m == block) else { return Ok(()) };
        if failed {
            self.control(&format!("ROLLBACK TO SAVEPOINT {}", Inner::savepoint(self.blocks + 1)))?;
            // The savepoints which the block set are still there, before the block's first change (measured on Oracle Database Free
            // 23.26.4: ROLLBACK TO one of them after the block is no error, and undoes nothing before the block).
            for i in at + 1..self.marks.len() {
                if let Mark::Named(name) = &self.marks[i] {
                    let set = format!("SAVEPOINT {name}");
                    self.control(&set)?;
                }
            }
        }
        self.marks.remove(at);
        Ok(())
    }

    fn formats(&mut self) -> Answered<Option<SessionFormats>> {
        const QUERY: &str = "SELECT PARAMETER, VALUE FROM NLS_SESSION_PARAMETERS UNION ALL SELECT 'D', TO_CHAR(DATE '2024-01-07', 'D') FROM DUAL";
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, &Chars::utf8(QUERY), &[], 0, false, &[], &[], &[]).map_err(inner_failed)?;
        let rows = database::all_rows(self.db.fetch(SELECTED, 1000, &[])).map_err(inner_failed);
        let _ = self.db.close(SELECTED);
        let mut values = HashMap::new();
        for row in rows? {
            if let [Cell::Value(Value::Text(name)), Cell::Value(Value::Text(value))] = &row[..] {
                values.insert(name.clone(), value.clone());
            }
        }
        SessionFormats::of_parameters(|name| values.get(name).cloned()).map(Some).map_err(Failed::Refused)
    }

    fn owns(&mut self, name: &str) -> Answered<Option<String>> {
        // The names which procedures, functions and packages share with the other objects of a schema have the namespace 1 (Database
        // Reference 19, ALL_OBJECTS; SQL Language Reference 19, "Database Object Naming Rules").
        let query = format!(
            "SELECT NVL(MAX(OBJECT_TYPE), '-') FROM ALL_OBJECTS WHERE OWNER = SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA') AND NAMESPACE = 1 AND OBJECT_NAME = '{}'",
            name.replace('\'', "''")
        );
        Ok(Some(self.text_of(&query, "the type of an object of the schema")?).filter(|t| t != "-"))
    }

    fn knows(&mut self, name: &str) -> Answered<bool> {
        // A quoted name with other characters is none which the database is asked for.
        if !name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '_' | '$' | '#' | '.')) {
            return Ok(false);
        }
        Ok(match self.parse(&format!("BEGIN {name}; END;"))? {
            Checked::Error { message, .. } => !message.contains("PLS-00201"),
            _ => true,
        })
    }

    fn execute_returning(&mut self, s: &Statement, kinds: &[ReturnKind], kept: u64) -> Answered<(u64, Vec<Vec<Bind>>)> {
        let (binds, into) = returning_binds(s, kinds);
        let got = self.transacted(s.text, |i| i.db.returning_plsql(&Chars::utf8(s.text), &binds, &into, kept).map_err(inner_failed))?;
        returning_rows(kinds, got)
    }

    fn execute_returning_bulk(&mut self, s: &Statement, kinds: &[ReturnKind], held: Option<u64>) -> Answered<(u64, Vec<Vec<Bind>>)> {
        let (binds, into) = returning_binds(s, kinds);
        let got = self.transacted(s.text, |i| i.db.returning_plsql_bulk(&Chars::utf8(s.text), &binds, &into, held).map_err(inner_failed))?;
        returning_rows(kinds, got)
    }

    /// The session functions asked of the database, as a query of DUAL (SQL Language Reference
    /// 23, chapter 7): USER, UID, SYS_GUID as RAWTOHEX (a RAW of 16 bytes) and
    /// SYS_CONTEXT(namespace, attribute).
    fn session(&mut self, ask: SessionAsk<'_>) -> Answered<SessionValue> {
        let text_of = |v: &str| database::Bind { value: Some(Chars::utf8(v)), kind: BindKind::Text, declared: 0 };
        let (text, binds): (&str, Vec<database::Bind>) = match ask {
            SessionAsk::User => ("SELECT USER FROM DUAL", vec![]),
            SessionAsk::Uid => ("SELECT UID FROM DUAL", vec![]),
            SessionAsk::Guid => ("SELECT RAWTOHEX(SYS_GUID()) FROM DUAL", vec![]),
            SessionAsk::Context { namespace, attribute } => (
                "SELECT SYS_CONTEXT(:1, :2) FROM DUAL",
                vec![text_of(namespace), text_of(attribute)],
            ),
        };
        let _ = self.db.close(SELECTED);
        self.db.open(SELECTED, &Chars::utf8(text), &binds, 0, false, &[], &[], &[]).map_err(inner_failed)?;
        let rows = database::all_rows(self.db.fetch(SELECTED, 1, &[])).map_err(inner_failed);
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
fn returning_binds(s: &Statement, kinds: &[ReturnKind]) -> (Vec<database::Bind>, Vec<Returning>) {
    let binds: Vec<database::Bind> = s.binds.iter().map(|(_, b)| to_inner(b)).collect();
    let into: Vec<Returning> = kinds
        .iter()
        .map(|k| match k {
            ReturnKind::Number => Returning::Number,
            ReturnKind::Text => Returning::Text,
            ReturnKind::Boolean => Returning::Boolean,
            ReturnKind::Date => Returning::Date,
        })
        .collect();
    (binds, into)
}

/// The rows of RETURNING INTO as binds of the interpreter.
fn returning_rows(kinds: &[ReturnKind], got: (u64, Vec<Vec<Option<Chars>>>)) -> Answered<(u64, Vec<Vec<Bind>>)> {
    let (count, rows) = got;
    let rows = rows
        .into_iter()
        .map(|row| {
            row.into_iter()
                .zip(kinds)
                .map(|(v, k)| {
                    Ok(Bind {
                        value: v.map(of_utf8).transpose()?,
                        kind: match k {
                            ReturnKind::Number => BindKind::Number,
                            ReturnKind::Text => BindKind::Text,
                            ReturnKind::Boolean => BindKind::Boolean,
                            ReturnKind::Date => BindKind::Date,
                        },
                    })
                })
                .collect()
        })
        .collect::<Answered<_>>()?;
    Ok((count, rows))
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
    /// (docs/using/input/interpreters.md, "The interpreter of PL/SQL"): USER and UID from `user` and `uid`, and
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
    /// The database of `[database]`, if there is one, connected to in UTF-8: its texts are the
    /// bytes of UTF-8 ([`Chars`]).
    inner: Option<Box<dyn Database>>,
    options: Options,
    /// The notice of UPL001 where it is accepted ([`Database::out_char`]).
    out_char: Option<cobaltite_rules::unspecified::Notice>,
    /// The notice of UPL002 where it is accepted ([`Database::undefined_into`]).
    undefined_into: Option<cobaltite_rules::unspecified::Notice>,
    /// The notice of UPL003 where it is accepted ([`Database::call_not_found`]).
    call_not_found: Option<cobaltite_rules::unspecified::Notice>,
    /// The notice of UPL005 where it is accepted ([`Database::using_in_out`]).
    using_in_out: Option<cobaltite_rules::unspecified::Notice>,
    /// The language and territory of a session without `connect`, or why they are not known; `None` for AMERICAN_AMERICA as a new session
    /// of Oracle Database Free has it.
    nls: Option<Result<database::SessionNls, String>>,
    /// The notice of UPL004 where it is accepted ([`Database::territory_formats`]).
    territory: Option<cobaltite_rules::unspecified::Notice>,
    /// What each connection keeps from block to block, as each is a session of its own: the buffer
    /// of DBMS_OUTPUT. A new connection begins a new one.
    sessions: HashMap<String, Session>,
    /// The connection of [`Database::at`].
    connection: String,
    /// The character set of the texts of the program ([`Chars`]), that of NLS_LANG; `None` for
    /// UTF-8 (`database::Texts`).
    client: Program,
    /// Where NLS_LANG is not the database character set, the bytes in NLS_LANG beyond which Oracle
    /// cuts a value which the block gives each of its bind variables ([`Interpreted::bind_sizes`]), and
    /// whether it is a host table of CHAR, whose elements are padded to the bytes of PL/SQL.
    text_cuts: Vec<Option<(u32, bool)>>,
    /// Whether the unit of the last statement did not compile, where that was a CREATE of the interpreter ([`Database::compiled_with_errors`]).
    created: Option<bool>,
    /// The first cut of [`Interpreted::text_given_cut`] since [`Database::text_cut`] took the last.
    cut_taken: Option<(usize, u32)>,
}

impl Interpreted {
    /// For the major version of Oracle of `kind`, one of [`crate::INTERPRETED`], whose cases are
    /// checked against Oracle AI Database 26ai Free, release 23.26.
    pub fn new(inner: Option<Box<dyn Database>>, version: u16) -> Interpreted {
        Interpreted { inner, options: Options { version: version.to_string(), charset: None, text_bind: 32764, ..Options::default() }, out_char: None, undefined_into: None, call_not_found: None, using_in_out: None, nls: None, territory: None, sessions: HashMap::new(), connection: String::new(), client: Program(None), text_cuts: Vec::new(), created: None, cut_taken: None }
    }

    /// With the texts of the program in the character set `client`, that of NLS_LANG, or in
    /// UTF-8 with `None`.
    pub(crate) fn with_client(mut self, client: Option<Charset>) -> Interpreted {
        self.client = Program(client);
        self
    }

    /// With the formats of a session without `connect`: those of the language and territory of NLS_LANG, which a session of the
    /// database would have (`database::session_nls`).
    pub(crate) fn with_session(mut self, nls: Result<database::SessionNls, String>) -> Interpreted {
        self.nls = Some(nls);
        self.formats_of_nls(&cobaltite_plsql::Basis::Unknown);
        self
    }

    /// The formats of [`Interpreted::with_session`]; `measured` is how a part of them is taken which no manual gives (UPL004).
    fn formats_of_nls(&mut self, measured: &dyn Fn(String) -> cobaltite_plsql::Basis) {
        self.options.formats = match &self.nls {
            Some(Ok(n)) => SessionFormats::of_territory(&n.language, &n.territory, measured),
            Some(Err(why)) => SessionFormats::unknown(why),
            None => return,
        };
    }

    /// The character sets of NLS_LANG and of the database, as names of Oracle: without NLS_LANG
    /// AL32UTF8, and without `connect` the interpreter stands for a database in AL32UTF8, as it
    /// counts the bytes of texts in UTF-8.
    fn charsets(&self) -> (&'static str, String) {
        let client = self.client.0.map_or("AL32UTF8", |c| c.name());
        let database = self.inner.as_ref().and_then(|inner| inner.charset()).unwrap_or_else(|| "AL32UTF8".into());
        (client, database)
    }

    /// A block (or CALL) `text` which may give a value to one of its CHARF binds (`charf[i]` for
    /// the bind i; `given_values` of to_database.rs), where NLS_LANG is not the character set of
    /// the database: refused before it runs. The interpreter binds a CHARF host variable or element
    /// of a host table as a CHAR of the bytes of the item, as the database path does (Pro*COBOL
    /// Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F; T0387), and counts the
    /// bytes of a CHAR in the database character set ([`Interpreted::database_charset`], PL/SQL
    /// Language Reference 23, 3-1 and 4-23; T0455), so that NLS_LANG in the set of the database
    /// (JA16SJIS at a database in JA16SJIS, the production setup) runs: the CHAR has the bytes of
    /// the item in that set, as Oracle gives it (T0391 refused it before T0455).
    /// - NLS_LANG in another set than the database: Oracle Database Free 23.26.4 gives PL/SQL a
    ///   larger CHAR (12 bytes for a PIC X(4) with NLS_LANG in JA16SJIS or US7ASCII at a database
    ///   in AL32UTF8, 8 with NLS_LANG in AL32UTF8 or US7ASCII at one in JA16SJIS; ledger
    ///   T0384-afc.out, T0387-afcm.out), which no manual tells (OCI Programmer's Guide 19c,
    ///   GUID-2A4C92CD), and cuts a longer value when it comes back. By default USQ051 refuses the
    ///   block before (to_database.rs, `usq051_before`), so this is the place of `measured`.
    /// A block which only reads such a bind runs: its value is as it came (`LENGTH(:C)` of "AB  "
    /// is 4 in each of the measured cases).
    fn charf_given_unsized(&self, text: &str, charf: &[bool]) -> database::Answered<()> {
        let (client, database) = self.charsets();
        if database.eq_ignore_ascii_case(client) {
            return Ok(());
        }
        let given = super::to_database::given_values(text);
        if !charf.iter().enumerate().any(|(i, c)| *c && given.get(i).copied().unwrap_or(true)) {
            return Ok(());
        }
        Err(database::Failed::Refused(format!(
            "not supported yet in PL/SQL: a CHARF host variable or host table which the block may give a value, with NLS_LANG in {client} \
             and a database in {database}: where NLS_LANG is not the character set of the database Oracle Database Free 23.26.4 gives \
             PL/SQL a larger CHAR than the bytes of the item (12 bytes for a PIC X(4) from JA16SJIS to AL32UTF8) and cuts a longer value \
             to the bytes when it comes back (USQ051), a size which no manual tells (OCI Programmer's Guide 19c, GUID-2A4C92CD)"
        )))
    }

    /// The database character set for the interpreter, which counts the bytes of CHAR and
    /// VARCHAR2 in it (PL/SQL Language Reference 23, 3-1, 4-23; T0455): that of the database of
    /// `connect`, or without it AL32UTF8 ([`Interpreted::charsets`]). Its bytes are those of
    /// [`Charset::encode`], with the mappings of Oracle Free 23.26.4 for the Japanese sets; a
    /// character which does not come back from them as itself (one which a set puts as the code
    /// of another, or as its replacement character) is refused where its bytes count. A set which
    /// [`Charset`] does not have is refused before the block, as the interpreter could not count
    /// the bytes of its texts.
    fn database_charset(&mut self) -> database::Answered<()> {
        let (client, database) = self.charsets();
        self.options.charset = database_charset(&database)?;
        self.options.text_bind = text_bind(client, &database).map_or(32767, |(plsql, _)| plsql);
        self.options.bind_sizes.clear();
        self.text_cuts.clear();
        self.cut_taken = None;
        Ok(())
    }

    /// The sizes of the text bind variables and of the host tables of texts of a block or CALL, before it
    /// runs, as the database path binds them (`Oracle::bind_one`, `Oracle::execute_block`): a text by its
    /// value and the declared length of its host variable ([`given_bytes`]; Pro*COBOL Programmer's Guide
    /// 10.2, VARCHAR2 on 4-7 and 4-8), the elements of a host table by the longest of them and theirs
    /// ([`table_size`]), an element which is too long being refused with the same message; and what PL/SQL
    /// has for them ([`plsql_bytes`]). 0 for the others, and at a database in a set which
    /// is not measured. A text or a RAW which goes with more than 32767 bytes is refused ([`long_bind`]), and
    /// so is one which has more in the database character set ([`Interpreted::grown`]).
    fn bind_sizes<'b>(&mut self, binds: impl Iterator<Item = Texts<'b>>) -> database::Answered<()> {
        let (client, database) = self.charsets();
        let widest = widest(client);
        for (i, b) in binds.enumerate() {
            let char = matches!(b, Texts::Table(TableKind::Char, ..));
            let sized = match b {
                Texts::One(b) if b.kind == BindKind::Text => {
                    let bytes = given_bytes(b, widest);
                    if bytes > DPI_MAX_BASIC_BUFFER_SIZE {
                        return Err(long_bind("text", i + 1, b.value.as_ref().map_or(0, |v| v.0.len())));
                    }
                    plsql_bytes(bytes, client, &database)
                }
                Texts::One(b) if matches!(b.kind, BindKind::Char(_)) => match b.value.as_ref().map_or(0, |v| v.0.len()) {
                    bytes if bytes > DPI_MAX_BASIC_BUFFER_SIZE as usize => return Err(long_bind("CHARF", i + 1, bytes)),
                    _ => None,
                },
                // Two hexadecimal characters for each byte.
                Texts::One(b) if b.kind == BindKind::Raw => match b.value.as_ref().map_or(0, |v| v.0.len() / 2) {
                    bytes if bytes > DPI_MAX_BASIC_BUFFER_SIZE as usize => return Err(long_bind("RAW", i + 1, bytes)),
                    _ => None,
                },
                Texts::Table(kind, elements, declared) => {
                    let bytes = table_size(kind, elements, declared, widest)
                        .map_err(|(j, bytes, most)| database::Failed::Refused(long_element(kind, i + 1, j + 1, bytes, most)))?;
                    match kind {
                        TableKind::Varchar2 | TableKind::Char => plsql_bytes(bytes, client, &database),
                        _ => None,
                    }
                }
                Texts::One(_) | Texts::None => None,
            };
            // After the size in NLS_LANG: a value over both limits is a LONG, for which Oracle runs the block.
            self.grown(i + 1, &b)?;
            let (plsql, cut) = sized.unwrap_or((0, None));
            self.options.bind_sizes.push((plsql, false));
            self.text_cuts.push(cut.map(|n| (n, char)));
        }
        Ok(())
    }

    /// Refuses the text bind variable or host table of texts `b`, the `i`th (from 1), with a value of at most the
    /// 32767 bytes of a VARCHAR2 of PL/SQL in NLS_LANG but of more in the database character set, as 10923
    /// half-width katakana of JA16SJIS, 32769 bytes of AL32UTF8. Oracle Database Free 23.26.4 refuses the bind
    /// of the database path before the block runs, ORA-01460 for a text and an element of a host table. Java
    /// refuses the text too (`CobolDatabase.convertedOver`).
    fn grown(&self, i: usize, b: &Texts<'_>) -> database::Answered<()> {
        let (client, database) = self.charsets();
        if database.eq_ignore_ascii_case(client) {
            return Ok(());
        }
        let (what, values) = match b {
            Texts::One(b) if matches!(b.kind, BindKind::Text | BindKind::Char(_)) => (format!("the value of the text bind variable {i}"), std::slice::from_ref(&b.value)),
            Texts::Table(TableKind::Varchar2 | TableKind::Char | TableKind::Charf(_), elements, _) => (String::new(), *elements),
            _ => return Ok(()),
        };
        let Ok(set) = Charset::of(&database) else { return Ok(()) };
        for (j, value) in values.iter().enumerate() {
            let Some(value) = value.as_ref().filter(|v| v.0.len() <= DPI_MAX_BASIC_BUFFER_SIZE as usize) else { continue };
            // A character which the set does not have is refused where its bytes count (`round_trip`).
            let Ok(bytes) = set.encode(&self.client.text(value)?) else { continue };
            if bytes.len() > DPI_MAX_BASIC_BUFFER_SIZE as usize {
                let what = if what.is_empty() { format!("the element {} of the host table of the bind variable {i}", j + 1) } else { what };
                return Err(database::Failed::Refused(format!(
                    "not supported yet in PL/SQL: {what} of a block of PL/SQL or CALL has {} bytes in the character set of the database, {database}, \
                     more than the 32767 of a VARCHAR2 of PL/SQL (PL/SQL Language Reference 19, \"VARCHAR2 Data Type\"), for which Oracle refuses \
                     the bind (ORA-01460)",
                    bytes.len()
                )));
            }
        }
        Ok(())
    }

    /// A block (or CALL) `text` which may give a value to one of its text bind variables or host
    /// tables of texts (`text[i]` for the bind i; `given_values` of to_database.rs), at a database in a character set for which
    /// [`text_bind`] has no measured size: refused before it runs. A block which only
    /// reads them runs: the value which comes is within the bind which the client makes.
    fn text_given_unsized(&self, text: &str, texts: &[bool]) -> database::Answered<()> {
        let (client, database) = self.charsets();
        if text_bind(client, &database).is_some() {
            return Ok(());
        }
        let given = super::to_database::given_values(text);
        if !texts.iter().enumerate().any(|(i, t)| *t && given.get(i).copied().unwrap_or(true)) {
            return Ok(());
        }
        Err(database::Failed::Refused(format!(
            "not supported yet in PL/SQL: a text bind variable or host table which the block may give a value, with NLS_LANG in {client} and a database \
             in {database}: the bytes which Oracle gives PL/SQL for it, which no manual tells (OCI Programmer's Guide 19c, GUID-2A4C92CD), \
             are measured only at a database in AL32UTF8 or JA16SJIS"
        )))
    }

    /// A value which a block gave a text bind variable or an element of a host table, in the bytes of
    /// NLS_LANG, longer than the bind of the client where NLS_LANG is not the database character set
    /// ([`Interpreted::bind_sizes`]): cut to the whole characters within its bytes, as Oracle Database
    /// Free 23.26.4 gives it back, without an error, which no manual tells (OCI Programmer's Guide 19c,
    /// GUID-2A4C92CD). `binds`: the values of each bind variable. The first such cut is kept for
    /// [`Database::text_cut`], where USQ056 decides (`to_database::usq056_after`): refused by default,
    /// as Oracle did with `measured`.
    fn text_given_cut(&mut self, text: &str, binds: Vec<&mut [Option<Chars>]>) -> database::Answered<()> {
        if self.text_cuts.iter().all(Option::is_none) {
            return Ok(());
        }
        let p = self.client;
        let given = super::to_database::given_values(text);
        for (i, values) in binds.into_iter().enumerate() {
            let Some((cut, char)) = self.text_cuts.get(i).copied().flatten().filter(|_| given.get(i).copied().unwrap_or(true)) else { continue };
            for value in values.iter_mut().flatten().filter(|v| v.0.len() > cut as usize) {
                let long = value.0.len();
                let (mut kept, mut bytes) = (String::new(), 0);
                for c in p.text(value)?.chars() {
                    let n = p.chars(c.encode_utf8(&mut [0; 4]), "a value")?.0.len();
                    if bytes + n > cut as usize {
                        break;
                    }
                    kept.push(c);
                    bytes += n;
                }
                let kept = p.chars(&kept, "a value")?;
                // Of a CHAR the blanks which pad it are no loss.
                if !char || value.0[kept.0.len()..].iter().any(|&b| b != b' ') {
                    self.cut_taken.get_or_insert((long, cut));
                }
                *value = kept;
            }
        }
        Ok(())
    }

    fn inner(&mut self) -> database::Answered<&mut Box<dyn Database>> {
        // Without connect the answers have the other statements (`to_the_database`).
        self.inner.as_mut().ok_or_else(|| database::Failed::Refused(WITHOUT_CONNECT.into()))
    }

    /// UPL001 at `measured`: the notice after a statement in which a parameter OUT CHAR took the length of an argument of another type.
    fn out_char_noted(&mut self) {
        let taken = self.sessions.get_mut(&self.connection).is_some_and(|s| std::mem::take(&mut s.out_char_taken));
        if let (true, Some(notice)) = (taken, &self.out_char) {
            cobaltite_rules::unspecified::note(notice);
        }
        self.undefined_noted();
        self.territory_noted();
        self.using_in_out_noted();
    }

    /// UPL003 at `measured`: the notice after a CALL which ended with a NO_DATA_FOUND that no handler took.
    fn call_not_found_noted(&mut self) {
        let taken = self.sessions.get_mut(&self.connection).is_some_and(|s| std::mem::take(&mut s.call_not_found_taken));
        if let (true, Some(notice)) = (taken, &self.call_not_found) {
            cobaltite_rules::unspecified::note(notice);
        }
    }

    /// UPL005 at `measured` and `unguaranteed`: the notice after a statement whose block had a host variable in USING IN OUT.
    fn using_in_out_noted(&mut self) {
        let taken = self.sessions.get_mut(&self.connection).is_some_and(|s| std::mem::take(&mut s.using_in_out_taken));
        if let (true, Some(notice)) = (taken, &self.using_in_out) {
            cobaltite_rules::unspecified::note(notice);
        }
    }

    /// UPL004 at `measured`: the notice after a statement in which a conversion went by a setting of the territory which no manual gives.
    fn territory_noted(&mut self) {
        if let (true, Some(notice)) = (cobaltite_plsql::measured_taken(), &self.territory) {
            cobaltite_rules::unspecified::note(notice);
        }
    }

    /// UPL002 at `measured`: the notice after a statement in which a block read an undefined variable of INTO, or gave a host variable one.
    fn undefined_noted(&mut self) {
        let Some(s) = self.sessions.get_mut(&self.connection) else { return };
        let taken = std::mem::take(&mut s.undefined_taken);
        if let Some(notice) = &self.undefined_into {
            if taken || !std::mem::take(&mut s.undefined_binds).is_empty() {
                cobaltite_rules::unspecified::note(notice);
            }
        }
    }

    /// A statement with the binds of the interpreter, which has characters: a block, CREATE,
    /// DROP or CALL of a stored subprogram, or another statement, which goes to the database.
    fn run_answered(&mut self, text: &str, binds: &mut [Bind], answers: &mut dyn Sql) -> Answered<u64> {
        let done = self.run_unnoted(text, binds, answers);
        self.call_not_found_noted();
        self.out_char_noted();
        done
    }

    fn run_unnoted(&mut self, text: &str, binds: &mut [Bind], answers: &mut dyn Sql) -> Answered<u64> {
        self.created = None;
        if let Some(kind) = stored_statement(text) {
            let session = self.sessions.entry(self.connection.clone()).or_default();
            return match kind {
                Stored::Create | Stored::Drop => {
                    let done = match (kind, self.inner.as_mut()) {
                        (Stored::Drop, None) => cobaltite_plsql::drop_object(text, session, &self.options),
                        (Stored::Drop, Some(inner)) => match cobaltite_plsql::drop_object(text, session, &self.options) {
                            Err(Failed::Database { code: 4043, message }) => {
                                // The name after the kind, DROP [PUBLIC] PACKAGE BODY X with one word more.
                                let w = words(text);
                                let name = w.iter().skip(1).filter(|w| !matches!(w.as_str(), "PUBLIC" | "PROCEDURE" | "FUNCTION" | "PACKAGE" | "BODY" | ";")).cloned().collect::<String>();
                                match Inner::new(&mut **inner).knows(&name)? {
                                    true => Err(Failed::Refused(cobaltite_plsql::only_the_database_has(&name))),
                                    false => Err(Failed::Database { code: 4043, message }),
                                }
                            }
                            done => done,
                        },
                        (_, Some(inner)) => cobaltite_plsql::create(text, &mut Inner::new(&mut **inner), session, &self.options),
                        (_, None) => cobaltite_plsql::create(text, answers, session, &self.options),
                    };
                    // A statement of data definition commits what was before it (SQL Language Reference 19, COMMIT, "Oracle Database issues
                    // an implicit COMMIT under the following circumstances: Before any syntactically valid data definition language (DDL)
                    // statement, even if the statement results in an error"); one without a name (ORA-04050) does not (measured).
                    let committed = !matches!(done, Err(Failed::Refused(_) | Failed::Database { code: 4050, .. }));
                    if let Some(inner) = self.inner.as_mut().filter(|_| committed) {
                        inner.commit().map_err(failed_inner)?;
                    }
                    self.created = Some(matches!(done, Err(Failed::Database { code: 6550, .. })));
                    match done {
                        // The unit is there, but does not compile: a warning, no error (Pro*COBOL Programmer's Guide 10.2, 6-16).
                        Err(Failed::Database { code: 6550, .. }) if kind == Stored::Create => Ok(0),
                        done => done.map(|()| 0),
                    }
                }
                Stored::Call => {
                    let text = &super::to_database::without_comments(text);
                    let block = call_block(text)?;
                    let name = text.trim()[4..].split('(').next().unwrap_or_default().trim().trim_end_matches(';').trim();
                    if session.is_invalid(name) {
                        let name = name.split('.').next().unwrap_or(name).trim().to_uppercase();
                        return Err(cobaltite_plsql::database_error(6575, &format!("ORA-06575: Package or function {name} is in an invalid state"), &self.options));
                    }
                    let order = bind_order(&block, binds.len());
                    let mut local: Vec<Bind> = order.iter().map(|&i| binds[i].clone()).collect();
                    let sizes = &self.options.bind_sizes;
                    self.options.bind_sizes = order.iter().map(|&i| sizes.get(i).copied().unwrap_or_default()).collect();
                    self.options.call = true;
                    session.undefined_binds.clear();
                    let result = match self.inner.as_mut() {
                        Some(inner) => cobaltite_plsql::run(&block, &mut local, &mut Inner::new(&mut **inner), session, &self.options),
                        None => cobaltite_plsql::run(&block, &mut local, answers, session, &self.options),
                    };
                    self.options.call = false;
                    for (k, &i) in order.iter().enumerate() {
                        binds[i] = local[k].clone();
                    }
                    // By the bind variables of the CALL: the block has them in another order where it is a function with INTO.
                    let reads = std::mem::take(&mut session.read_binds);
                    if !reads.is_empty() {
                        session.read_binds = by_call(&order, &reads, binds.len());
                    }
                    session.undefined_binds.iter_mut().for_each(|k| *k = order[*k]);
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
        let Some(inner) = self.inner.as_mut() else { return Err(Failed::Refused(WITHOUT_CONNECT.into())) };
        let mut sent: Vec<database::Bind> = binds.iter().map(to_inner).collect();
        let done = inner.execute(&Chars::utf8(text), &mut sent).map_err(failed_inner);
        if cobaltite_plsql::is_alter_session(text) {
            self.sessions.entry(self.connection.clone()).or_default().altered();
        }
        for (b, s) in binds.iter_mut().zip(sent) {
            *b = from_inner(s)?;
        }
        done
    }
}

/// A bind variable of a block, for [`Interpreted::bind_sizes`].
#[derive(Clone, Copy)]
enum Texts<'b> {
    One(&'b database::Bind),
    /// A host table: its kind, elements and declared length (`Bound::Table`).
    Table(TableKind, &'b [Option<Chars>], u32),
    None,
}

/// The refusal of a bind variable `i` (from 1) whose value has `bytes` bytes and goes with more than the
/// 32767 of a VARCHAR2 or RAW of PL/SQL: PL/SQL takes it as a LONG, which the interpreter does not have.
/// Oracle Database Free 23.26.4 gives ORA-22998 for LENGTHB of such a text and PLS-00382 for a number or a
/// DATE put into it, and lets the block make it longer than 32767 bytes (T0570). Java refuses it too
/// (`CobolDatabase.sendable`).
fn long_bind(what: &str, i: usize, bytes: usize) -> database::Failed {
    database::Failed::Refused(format!(
        "not supported yet in PL/SQL: the value of the {what} bind variable {i} of a block of PL/SQL or CALL has {bytes} bytes, so that it goes \
         with more than the 32767 bytes of a VARCHAR2 or RAW of PL/SQL (OCI Programmer's Guide 19c, GUID-2A4C92CD), and Oracle takes it as a \
         LONG, which the interpreter of PL/SQL does not have; plsql = \"database\" of [database] runs the block in the database"
    ))
}

/// The values of a bind variable of a block, of a host table those of its elements.
fn values_of(b: &mut Bound) -> &mut [Option<Chars>] {
    match b {
        Bound::One(b) => std::slice::from_mut(&mut b.value),
        Bound::Table { elements, .. } => elements,
        Bound::Cursor(_) => &mut [],
    }
}

/// The database character set of this name for the interpreter ([`Interpreted::database_charset`]):
/// `None` for AL32UTF8, whose bytes are those of the texts of the interpreter.
fn database_charset(name: &str) -> database::Answered<Option<DatabaseCharset>> {
    match Charset::of(name) {
        Ok(Charset::Al32Utf8) => Ok(None),
        Ok(Charset::Al16Utf16) | Err(_) => Err(database::Failed::Refused(format!(
            "not supported yet in PL/SQL: a database in the character set {}, in which the interpreter does not count the bytes of \
             texts (PL/SQL Language Reference 23, 3-1); it does in AL32UTF8, UTF8, US7ASCII, JA16SJIS, JA16SJISTILDE, JA16EUC and \
             JA16EUCTILDE",
            name.trim()
        ))),
        Ok(set) => Ok(Some(DatabaseCharset::new(name.trim().to_ascii_uppercase(), Arc::new(move |s: &str| round_trip(set, s))))),
    }
}

/// The bytes of a text in a database character set ([`Interpreted::database_charset`]), or the first
/// character which does not come back from them as itself: one which the set does not have, which
/// [`Charset::encode`] gives as `Err` or as the replacement character, or one which it puts as the
/// code of another (U+00C0 as X'41' of JA16SJIS). The sets are without states, so a text comes
/// back as itself when each of its characters does.
fn round_trip(set: Charset, s: &str) -> Result<Vec<u8>, char> {
    let bytes = set.encode(s)?;
    if set.decode(&bytes).is_ok_and(|back| back == s) {
        return Ok(bytes);
    }
    for c in s.chars() {
        let one = c.encode_utf8(&mut [0u8; 4]).to_string();
        if !set.encode(&one).is_ok_and(|b| set.decode(&b).is_ok_and(|back| back == one)) {
            return Err(c);
        }
    }
    Ok(bytes)
}

/// Why a statement of SQL is refused without connect.
const WITHOUT_CONNECT: &str = "not supported without connect of [database]: statements of SQL for the database";

/// The texts of the program for the interpreter and its database, which have characters, and
/// back ([`Interpreted::with_client`]): decoded and encoded strictly in the character set of
/// NLS_LANG, as what would not come back as the same bytes is refused before
/// (`Executing::as_they_are`); `None` for UTF-8.
#[derive(Clone, Copy)]
struct Program(Option<Charset>);

impl Program {
    fn text(self, c: &Chars) -> database::Answered<String> {
        match self.0 {
            None => String::from_utf8(c.0.clone()).map_err(|e| database::Failed::Refused(format!("not supported: a text for the interpreter of PL/SQL which is not UTF-8: {e}"))),
            // Strictly: `decode` reads a code of JA16SJIS or JA16EUC which is no character as
            // U+FFFD, as Oracle does, which no host variable of the program has sent; such bytes
            // are refused, as `Executing::chars` records them before (T0249). Read as sent
            // (`decode_sent`): blanks at the end of these bytes go too (T0453). In the other sets
            // U+FFFD is a character of its own bytes, such as X'EFBFBD' of AL32UTF8 (T0288 review).
            Some(set) => match set.decode_sent(&c.0) {
                Ok(text) if !(set.replaces_no_character() && text.contains('\u{FFFD}')) => Ok(text),
                Ok(_) => Err(database::Failed::Refused(format!(
                    "not supported: a text for the interpreter of PL/SQL which is not of the character set of NLS_LANG: it has bytes which are no character of it, in X'{}'",
                    super::nls::hex(&c.0)
                ))),
                Err(why) => Err(database::Failed::Refused(format!("not supported: a text for the interpreter of PL/SQL which is not of the character set of NLS_LANG: {why}"))),
            },
        }
    }

    fn chars(self, text: &str, what: &str) -> database::Answered<Chars> {
        match self.0 {
            None => Ok(Chars::utf8(text)),
            Some(set) => set.encode(text).map(Chars).map_err(|ch| {
                database::Failed::Refused(format!(
                    "not supported: the character {ch} (U+{:04X}) in {what} of the interpreter of PL/SQL, which the character set of NLS_LANG does not have",
                    u32::from(ch)
                ))
            }),
        }
    }

    /// A bind of the program for the interpreter: a national text from its AL16UTF16, which is
    /// not of the character set of NLS_LANG (`database::national_text`).
    fn bind_in(self, b: &database::Bind) -> database::Answered<Bind> {
        let text = |c: &Chars| match b.kind {
            BindKind::National => database::national_text(c).map_err(database::Failed::Refused),
            _ => self.text(c),
        };
        Ok(Bind { value: b.value.as_ref().map(text).transpose()?, kind: b.kind })
    }

    fn bind_out(self, b: Bind) -> database::Answered<database::Bind> {
        let chars = |t: String| match b.kind {
            BindKind::National => Ok(database::national_chars(&t)),
            _ => self.chars(&t, "a value"),
        };
        Ok(database::Bind { value: b.value.map(chars).transpose()?, kind: b.kind, declared: 0 })
    }

    /// An error of the interpreter, with its message in the character set of the program.
    fn failed_out(self, f: Failed) -> database::Failed {
        match f {
            Failed::Database { code, message } => match self.chars(&message, "the message of an error") {
                Ok(message) => database::Failed::Database { code, message, offset: None },
                Err(e) => e,
            },
            Failed::Refused(why) => database::Failed::Refused(why),
        }
    }

    /// A text of the program for the database in UTF-8.
    fn inward(self, c: &Chars) -> database::Answered<Chars> {
        match self.0 {
            None => Ok(c.clone()),
            Some(_) => self.text(c).map(Chars::utf8),
        }
    }

    /// A text of the database in UTF-8 for the program.
    fn outward(self, c: Chars) -> database::Answered<Chars> {
        match self.0 {
            None => Ok(c),
            Some(_) => {
                let text = String::from_utf8(c.0).map_err(|e| database::Failed::Refused(format!("the Oracle client gave a text which is not UTF-8: {e}")))?;
                self.chars(&text, "a text of the database")
            }
        }
    }

    /// The binds of the program for the database in UTF-8; a national text stays AL16UTF16.
    fn binds_in(self, binds: &[database::Bind]) -> database::Answered<Vec<database::Bind>> {
        let inward = |b: &database::Bind, c: &Chars| if b.kind == BindKind::National { Ok(c.clone()) } else { self.inward(c) };
        binds.iter().map(|b| Ok(database::Bind { value: b.value.as_ref().map(|c| inward(b, c)).transpose()?, kind: b.kind, declared: 0 })).collect()
    }

    /// An error of the database in UTF-8, with its message in the character set of the program.
    fn out_failed(self, f: database::Failed) -> database::Failed {
        match f {
            database::Failed::Database { code, message, offset } => match self.outward(message) {
                Ok(message) => database::Failed::Database { code, message, offset },
                Err(e) => e,
            },
            other => other,
        }
    }

    /// What RETURNING gave, for the program: a national text stays AL16UTF16 (`Returning::National`),
    /// and the bytes of a RAW stay as they are (`Returning::Raw`).
    fn rows_out(self, got: (u64, Vec<Vec<Option<Chars>>>), into: &[Returning]) -> database::Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let (count, rows) = got;
        let out = |c: Chars, r: Option<&Returning>| if matches!(r, Some(Returning::National | Returning::Raw)) { Ok(c) } else { self.outward(c) };
        let rows = rows.into_iter().map(|r| r.into_iter().enumerate().map(|(j, v)| v.map(|c| out(c, into.get(j))).transpose()).collect()).collect::<database::Answered<_>>()?;
        Ok((count, rows))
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

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.connect(user, password, using).map_err(|f| p.out_failed(f))?;
        self.sessions.insert(self.connection.clone(), Session::default());
        Ok(())
    }

    fn execute(&mut self, text: &Chars, binds: &mut [database::Bind]) -> database::Answered<u64> {
        self.execute_answered(text, binds, &mut NoSql)
    }

    /// A block: its SQL goes to the database of `[database]`, or without one to the answers of
    /// the description of the input. CREATE and DROP of stored subprograms belong to the
    /// interpreter, and CALL executes one of them (or of a package). The texts of the program
    /// are characters for the interpreter ([`Program`]).
    fn execute_answered(&mut self, text: &Chars, binds: &mut [database::Bind], answers: &mut dyn Sql) -> database::Answered<u64> {
        let p = self.client;
        let text = p.text(text)?;
        if super::is_plsql_block(&text) || stored_statement(&text).is_some() {
            self.database_charset()?;
        }
        if super::is_plsql_block(&text) || matches!(stored_statement(&text), Some(Stored::Call)) {
            let charf: Vec<bool> = binds.iter().map(|b| matches!(b.kind, BindKind::Char(_))).collect();
            self.charf_given_unsized(&text, &charf)?;
            let texts: Vec<bool> = binds.iter().map(|b| b.kind == BindKind::Text).collect();
            self.text_given_unsized(&text, &texts)?;
            self.bind_sizes(binds.iter().map(Texts::One))?;
        }
        let mut local: Vec<Bind> = binds.iter().map(|b| p.bind_in(b)).collect::<database::Answered<_>>()?;
        let done = self.run_answered(&text, &mut local, answers).map_err(|f| p.failed_out(f));
        for (b, l) in binds.iter_mut().zip(local) {
            *b = p.bind_out(l)?;
        }
        if done.is_ok() && (super::is_plsql_block(&text) || matches!(stored_statement(&text), Some(Stored::Call))) {
            self.text_given_cut(&text, binds.iter_mut().map(|b| std::slice::from_mut(&mut b.value)).collect())?;
        }
        done
    }

    fn execute_block(&mut self, text: &Chars, binds: &mut [Bound]) -> database::Answered<u64> {
        self.execute_block_answered(text, binds, &mut NoSql)
    }

    /// A block with host tables (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13): each is a
    /// PL/SQL table of `INDEX BY BINARY_INTEGER` to the interpreter, with its elements of the
    /// type which the database binds them as, and the block gives back as many elements as the
    /// PL/SQL table has.
    fn execute_block_answered(&mut self, text: &Chars, binds: &mut [Bound], answers: &mut dyn Sql) -> database::Answered<u64> {
        if binds.iter().any(|b| matches!(b, Bound::Cursor(_))) {
            return Err(database::Failed::Refused("not supported yet in PL/SQL: a block which a cursor variable is passed to, as the interpreter of PL/SQL has no cursor variables yet".into()));
        }
        let p = self.client;
        let text = p.text(text)?;
        self.database_charset()?;
        let charf: Vec<bool> = binds
            .iter()
            .map(|b| match b {
                Bound::One(b) => matches!(b.kind, BindKind::Char(_)),
                Bound::Table { kind, .. } => matches!(kind, TableKind::Charf(_)),
                Bound::Cursor(_) => false,
            })
            .collect();
        self.charf_given_unsized(&text, &charf)?;
        let texts: Vec<bool> = binds
            .iter()
            .map(|b| match b {
                Bound::One(b) => b.kind == BindKind::Text,
                Bound::Table { kind, .. } => matches!(kind, TableKind::Varchar2 | TableKind::Char),
                Bound::Cursor(_) => false,
            })
            .collect();
        self.text_given_unsized(&text, &texts)?;
        self.bind_sizes(binds.iter().map(|b| match b {
            Bound::One(b) => Texts::One(b),
            Bound::Table { kind, elements, declared } => Texts::Table(*kind, elements, *declared),
            Bound::Cursor(_) => Texts::None,
        }))?;
        let mut given = Vec::new();
        for b in binds.iter() {
            given.push(match b {
                Bound::One(b) => cobaltite_plsql::BlockBind::One(p.bind_in(b)?),
                Bound::Table { kind, elements, .. } => cobaltite_plsql::BlockBind::Table {
                    kind: match kind {
                        TableKind::Number => cobaltite_plsql::TableKind::Number,
                        // A CHAR of the bytes of the element (T0387, T0391).
                        TableKind::Charf(n) => cobaltite_plsql::TableKind::Charf(*n),
                        TableKind::Char => cobaltite_plsql::TableKind::Char,
                        TableKind::Varchar2 => cobaltite_plsql::TableKind::Varchar2,
                        TableKind::Raw => cobaltite_plsql::TableKind::Raw,
                    },
                    elements: elements.iter().map(|e| e.as_ref().map(|c| p.text(c)).transpose()).collect::<database::Answered<_>>()?,
                },
                Bound::Cursor(_) => unreachable!("a cursor variable is refused above"),
            });
        }
        let session = self.sessions.entry(self.connection.clone()).or_default();
        let result = match self.inner.as_mut() {
            Some(inner) => cobaltite_plsql::run_block(&text, &mut given, &mut Inner::new(&mut **inner), session, &self.options),
            None => cobaltite_plsql::run_block(&text, &mut given, answers, session, &self.options),
        };
        self.out_char_noted();
        result.map_err(|f| p.failed_out(f))?;
        for (b, g) in binds.iter_mut().zip(given) {
            match (b, g) {
                (Bound::One(b), cobaltite_plsql::BlockBind::One(g)) => *b = p.bind_out(g)?,
                (Bound::Table { elements, .. }, cobaltite_plsql::BlockBind::Table { elements: given, .. }) => {
                    *elements = given.into_iter().map(|e| e.map(|t| p.chars(&t, "an element of a PL/SQL table")).transpose()).collect::<database::Answered<_>>()?;
                }
                _ => {}
            }
        }
        self.text_given_cut(&text, binds.iter_mut().map(values_of).collect())?;
        Ok(1)
    }

    fn execute_many(&mut self, text: &Chars, rows: &[Vec<database::Bind>]) -> (u64, database::Answered<()>) {
        let p = self.client;
        let sent = p.inward(text).and_then(|t| Ok((t, rows.iter().map(|r| p.binds_in(r)).collect::<database::Answered<Vec<_>>>()?)));
        let (text, rows) = match sent {
            Ok(sent) => sent,
            Err(e) => return (0, Err(e)),
        };
        match self.inner() {
            Ok(inner) => {
                let (n, done) = inner.execute_many(&text, &rows);
                (n, done.map_err(|f| p.out_failed(f)))
            }
            Err(e) => (0, Err(e)),
        }
    }

    fn returning(&mut self, text: &Chars, binds: &[database::Bind], into: &[Returning]) -> database::Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let p = self.client;
        let (text, binds) = (p.inward(text)?, p.binds_in(binds)?);
        let got = self.inner()?.returning(&text, &binds, into).map_err(|f| p.out_failed(f))?;
        p.rows_out(got, into)
    }

    fn returning_plsql(&mut self, text: &Chars, binds: &[database::Bind], into: &[Returning], kept: u64) -> database::Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let p = self.client;
        let (text, binds) = (p.inward(text)?, p.binds_in(binds)?);
        let got = self.inner()?.returning_plsql(&text, &binds, into, kept).map_err(|f| p.out_failed(f))?;
        p.rows_out(got, into)
    }

    fn returning_plsql_bulk(&mut self, text: &Chars, binds: &[database::Bind], into: &[Returning], held: Option<u64>) -> database::Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let p = self.client;
        let (text, binds) = (p.inward(text)?, p.binds_in(binds)?);
        let got = self.inner()?.returning_plsql_bulk(&text, &binds, into, held).map_err(|f| p.out_failed(f))?;
        p.rows_out(got, into)
    }

    /// The blocks of PL/SQL do not come here (`Executing::parses_at_prepare`).
    fn parse(&mut self, text: &Chars) -> database::Answered<()> {
        let p = self.client;
        let text = p.inward(text)?;
        self.inner()?.parse(&text).map_err(|f| p.out_failed(f))
    }

    fn connected(&mut self) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.connected().map_err(|f| p.out_failed(f))
    }

    fn describe(&mut self, text: &Chars) -> database::Answered<Vec<Described>> {
        // A query is the database's to describe.
        let p = self.client;
        let text = p.inward(text)?;
        let described = self.inner()?.describe(&text).map_err(|f| p.out_failed(f))?;
        described.into_iter().map(|d| Ok(Described { name: p.outward(d.name.clone())?, ..d })).collect()
    }

    fn open(&mut self, cursor: &str, text: &Chars, binds: &[database::Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool]) -> database::Answered<()> {
        let p = self.client;
        let (text, binds) = (p.inward(text)?, p.binds_in(binds)?);
        self.inner()?.open(cursor, &text, &binds, ahead, scrollable, locators, nationals, raws).map_err(|f| p.out_failed(f))
    }

    fn nationals(&mut self, cursor: &str, nationals: &[bool], raws: &[bool]) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.nationals(cursor, nationals, raws).map_err(|f| p.out_failed(f))
    }

    fn columns(&mut self, cursor: &str, decimal: bool) -> database::Answered<Option<database::Columns>> {
        let p = self.client;
        self.inner()?.columns(cursor, decimal).map_err(|f| p.out_failed(f))
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> database::Answered<Option<(Vec<crate::Cell>, u64)>> {
        let p = self.client;
        self.inner()?.scroll(cursor, to, into).map_err(|f| p.out_failed(f))
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> database::Fetched {
        let p = self.client;
        let (rows, ended) = match self.inner() {
            Ok(inner) => inner.fetch(cursor, n, into),
            Err(f) => return (Vec::new(), Err(f)),
        };
        (rows, ended.map_err(|f| p.out_failed(f)))
    }

    fn warnings(&mut self) -> Vec<i32> {
        self.inner.as_mut().map(|db| db.warnings()).unwrap_or_default()
    }

    fn close(&mut self, cursor: &str) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.close(cursor).map_err(|f| p.out_failed(f))
    }

    fn commit(&mut self) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.commit().map_err(|f| p.out_failed(f))
    }

    fn rollback(&mut self) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.rollback().map_err(|f| p.out_failed(f))
    }

    fn disconnect(&mut self) -> database::Answered<()> {
        let p = self.client;
        self.inner()?.disconnect().map_err(|f| p.out_failed(f))?;
        self.sessions.remove(&self.connection);
        Ok(())
    }

    fn last_rowid(&self) -> Option<String> {
        self.inner.as_ref().and_then(|inner| inner.last_rowid())
    }

    fn charset(&self) -> Option<String> {
        self.inner.as_ref().and_then(|inner| inner.charset())
    }

    /// NLS_LANG is not the character set of the database of `connect`, or without it of the
    /// database in AL32UTF8 which the interpreter stands for (it counts the bytes of texts in
    /// UTF-8), so that USQ051 is refused before a block as for Oracle (T0391). NLS_LANG and the
    /// database in one other set are the same, as for Oracle; the interpreter refuses what it
    /// cannot count there itself (`charf_given_unsized`).
    fn charsets_differ(&self) -> bool {
        let (client, database) = self.charsets();
        !database.eq_ignore_ascii_case(client)
    }

    fn compiled_with_errors(&mut self) -> bool {
        match self.created.take() {
            Some(errors) => errors,
            None => self.inner.as_mut().is_some_and(|inner| inner.compiled_with_errors()),
        }
    }

    fn text_cut(&mut self) -> Option<(usize, u32)> {
        self.cut_taken.take()
    }

    fn out_char(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        use cobaltite_rules::unspecified::Decision;
        let why = cobaltite_plsql::OUT_CHAR;
        (self.options.out_char, self.out_char) = match decided {
            Err(defect) => (Some(format!("{why} ({defect})")), None),
            Ok(Decision::Refuse(r)) => (Some(r.with(why)), None),
            Ok(Decision::Accept { notice, .. }) => (None, Some(notice)),
        };
    }

    fn undefined_into(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        use cobaltite_rules::unspecified::Decision;
        let why = cobaltite_plsql::UNDEFINED_INTO;
        (self.options.undefined_into, self.undefined_into) = match decided {
            Err(defect) => (Some(format!("{why} ({defect})")), None),
            Ok(Decision::Refuse(r)) => (Some(r.with(why)), None),
            Ok(Decision::Accept { notice, .. }) => (None, Some(notice)),
        };
    }

    fn call_not_found(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        use cobaltite_rules::unspecified::Decision;
        let why = cobaltite_plsql::CALL_NOT_FOUND;
        (self.options.call_not_found, self.call_not_found) = match decided {
            Err(defect) => (Some(format!("{why} ({defect})")), None),
            Ok(Decision::Refuse(r)) => (Some(r.with(why)), None),
            Ok(Decision::Accept { notice, .. }) => (None, Some(notice)),
        };
    }

    fn using_in_out(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        use cobaltite_plsql::UsingInOut;
        use cobaltite_rules::unspecified::Decision;
        let why = cobaltite_plsql::USING_IN_OUT;
        (self.options.using_in_out, self.using_in_out) = match decided {
            Err(defect) => (UsingInOut::Refused(format!("{why} ({defect})")), None),
            Ok(Decision::Refuse(r)) => (UsingInOut::Refused(r.with(why)), None),
            Ok(Decision::Accept { value: "old", notice }) => (UsingInOut::Old, Some(notice)),
            Ok(Decision::Accept { notice, .. }) => (UsingInOut::New, Some(notice)),
        };
    }

    fn territory_formats(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        use cobaltite_plsql::Basis;
        use cobaltite_rules::unspecified::Decision;
        self.territory = None;
        match decided {
            Err(defect) => self.formats_of_nls(&|why| Basis::Unknown(format!("{why} ({defect})"))),
            Ok(Decision::Refuse(r)) => self.formats_of_nls(&|why| Basis::Unknown(r.with(&why))),
            Ok(Decision::Accept { notice, .. }) => {
                self.formats_of_nls(&|_| Basis::Measured);
                self.territory = Some(notice);
            }
        }
    }

    fn session_changed(&mut self, text: &str) {
        self.sessions.entry(self.connection.clone()).or_default().unsettled(text);
    }

    fn undefined_binds(&mut self) -> Vec<usize> {
        self.sessions.get_mut(&self.connection).map(|s| std::mem::take(&mut s.undefined_binds)).unwrap_or_default()
    }

    fn read_binds(&mut self) -> Vec<bool> {
        self.sessions.get_mut(&self.connection).map(|s| std::mem::take(&mut s.read_binds)).unwrap_or_default()
    }

    /// The block which `call_block` writes is compiled. A CALL has no SQL of its own, so no answer of the description is asked for. What does
    /// not compile here has its error, or is refused, when it is executed.
    fn parameters_of_call(&mut self, text: &Chars, binds: &[database::Bind]) -> database::Answered<database::Parameters> {
        let p = self.client;
        let text = super::to_database::without_comments(&p.text(text)?);
        self.database_charset()?;
        let Ok(block) = call_block(&text) else { return Ok(database::Parameters::NotCompiled) };
        let order = bind_order(&block, binds.len());
        let local: Vec<Bind> = order.iter().map(|&i| p.bind_in(&binds[i])).collect::<database::Answered<_>>()?;
        let session = self.sessions.entry(self.connection.clone()).or_default();
        self.options.bind_sizes = Vec::new();
        let told = match self.inner.as_mut() {
            Some(inner) => cobaltite_plsql::parameters_read(&block, &local, &mut Inner::new(&mut **inner), session, &self.options),
            None => cobaltite_plsql::parameters_read(&block, &local, &mut NoSql, session, &self.options),
        };
        Ok(told.map_or(database::Parameters::NotCompiled, |reads| database::Parameters::Read(by_call(&order, &reads, binds.len()))))
    }

    /// A CLOB is written and read through the connection in UTF-8.
    fn lob(&mut self, op: LobOp) -> database::Answered<LobDone> {
        let p = self.client;
        let op = match op {
            LobOp::Write { handle, at, data: LobData::Chars(c) } => LobOp::Write { handle, at, data: LobData::Chars(p.inward(&c)?) },
            other => other,
        };
        match self.inner()?.lob(op).map_err(|f| p.out_failed(f))? {
            LobDone::Data(LobData::Chars(c)) => Ok(LobDone::Data(LobData::Chars(p.outward(c)?))),
            other => Ok(other),
        }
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
    let Some(rest) = t.get(..4).filter(|w| w.eq_ignore_ascii_case("CALL")).map(|_| &t[4..]) else {
        return Err(Failed::Refused(format!("not supported yet in PL/SQL: this statement: {t}")));
    };
    let rest = rest.trim();
    let chars: Vec<char> = rest.chars().collect();
    let (name, args, tail) = match chars.iter().position(|c| *c == '(') {
        Some(open) => {
            let mut depth = 0usize;
            let mut close = None;
            let mut i = open;
            while i < chars.len() {
                match chars[i] {
                    '(' => {
                        depth += 1;
                        i += 1;
                    }
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            close = Some(i);
                            break;
                        }
                        i += 1;
                    }
                    // A text literal, also q'[...]' with a quote in it (SQL Language Reference 19, "Text Literals").
                    '\'' | '"' => i = database::literal_end(&chars, i),
                    _ => i += 1,
                }
            }
            let Some(close) = close else {
                return Err(Failed::Refused(format!("not supported yet in PL/SQL: this CALL without a closing parenthesis: {t}")));
            };
            let part = |range: std::ops::Range<usize>| chars[range].iter().collect::<String>();
            (part(0..open).trim().to_string(), part(open + 1..close), part(close + 1..chars.len()).trim().to_string())
        }
        None => (rest.trim_end_matches(';').trim().to_string(), String::new(), String::new()),
    };
    let tail = tail.trim_end_matches(';').trim();
    if tail.is_empty() {
        Ok(format!("BEGIN {name}({args}); END;"))
    } else if tail.get(..4).is_some_and(|w| w.eq_ignore_ascii_case("INTO")) {
        let target = tail[4..].trim();
        Ok(format!("BEGIN {target} := {name}({args}); END;"))
    } else {
        Err(Failed::Refused(format!("not supported yet in PL/SQL: this CALL: {t}")))
    }
}

/// `reads` of the bind variables of a block in the order `order` ([`bind_order`]), for the `count` ones of its CALL.
fn by_call(order: &[usize], reads: &[bool], count: usize) -> Vec<bool> {
    let mut all = vec![false; count];
    for (&i, &read) in order.iter().zip(reads) {
        all[i] = read;
    }
    all
}

/// Which bind variable of `binds` (from 0) each `:n` of the block is, in the order of their first
/// places, as [`cobaltite_plsql::run`] takes them.
fn bind_order(block: &str, count: usize) -> Vec<usize> {
    let chars: Vec<char> = block.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\'' || chars[i] == '"' {
            i = database::literal_end(&chars, i);
        } else if chars[i] == ':' {
            let mut j = i + 1;
            let mut digits = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                digits.push(chars[j]);
                j += 1;
            }
            if let Ok(n) = digits.parse::<usize>() {
                if (1..=count).contains(&n) && !out.contains(&(n - 1)) {
                    out.push(n - 1);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sjis(t: &str) -> Chars {
        Chars(Charset::ShiftJis { tilde: false }.encode(t).unwrap())
    }

    /// The interpreter of PL/SQL has characters, and the program's texts are the bytes of NLS_LANG
    /// (Pro*COBOL Programmer's Guide 12.2, 4-33; GUID-372A5104): a block gets its binds decoded, and
    /// gives back its values and the message of its error encoded, in JA16SJIS here.
    #[test]
    fn the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104() {
        let mut db = Interpreted::new(None, 23).with_client(Some(Charset::ShiftJis { tilde: false }));
        let mut binds = [database::Bind { value: None, kind: BindKind::Text, declared: 0 }, database::Bind { value: Some(sjis("\u{3042}")), kind: BindKind::Text, declared: 0 }];
        db.execute(&sjis("BEGIN :1 := :2 || '\u{3044}'; END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(sjis("\u{3042}\u{3044}")));
        let e = db.execute(&sjis("BEGIN RAISE_APPLICATION_ERROR(-20001, '\u{3042}'); END;"), &mut []).unwrap_err();
        assert!(matches!(&e, database::Failed::Database { code: 20001, message, .. } if message.0.starts_with(&sjis("ORA-20001: \u{3042}").0)), "{e:?}");
        // Bytes which are no character of the set; a character which it does not have, such as
        // U+00E9 of US7ASCII (JA16SJIS puts its replacement character, as Oracle converts).
        let e = db.execute(&Chars(vec![0x82]), &mut []).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with("not supported: a text for the interpreter of PL/SQL which is not of the character set of NLS_LANG")), "{e:?}");
        // X'85', which `decode` reads as U+FFFD as Oracle does, is refused too, in a value, and
        // in a text for the inner connection, as a piece of a CLOB (T0287 review L4).
        let mut binds = [database::Bind { value: None, kind: BindKind::Text, declared: 0 }, database::Bind { value: Some(Chars(vec![0x41, 0x85])), kind: BindKind::Text, declared: 0 }];
        let e = db.execute(&sjis("BEGIN :1 := :2; END;"), &mut binds).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.contains("it has bytes which are no character of it, in X'4185'")), "{e:?}");
        let program = Program(Some(Charset::ShiftJis { tilde: false }));
        assert!(matches!(program.inward(&Chars(vec![0x85])), Err(database::Failed::Refused(m)) if m.contains("X'85'")));
        assert_eq!(program.inward(&sjis("\u{3042}")).ok(), Some(Chars::utf8("\u{3042}")));
        // U+FFFD of its own bytes X'EFBFBD' in AL32UTF8 is a character, and passes.
        let utf8 = Program(Some(Charset::Al32Utf8));
        assert_eq!(utf8.text(&Chars(vec![0x41, 0xEF, 0xBF, 0xBD])).ok().as_deref(), Some("A\u{FFFD}"));
        let mut db = Interpreted::new(None, 23).with_client(Some(Charset::UsAscii));
        let mut binds = [database::Bind { value: None, kind: BindKind::Text, declared: 0 }];
        let e = db.execute(&Chars::utf8("BEGIN :1 := UNISTR('\\00E9'); END;"), &mut binds).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with("not supported: the character \u{e9} (U+00E9) in a value of the interpreter of PL/SQL")), "{e:?}");
        // Without NLS_LANG the texts are UTF-8.
        let mut db = Interpreted::new(None, 23);
        let mut binds = [database::Bind { value: None, kind: BindKind::Text, declared: 0 }];
        db.execute(&Chars::utf8("BEGIN :1 := '\u{3042}'; END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(Chars::utf8("\u{3042}")));
    }

    /// A database of a character set, for blocks without SQL, which ask it only for the formats of its session.
    struct InSet(&'static str, bool);

    impl Database for InSet {
        fn at(&mut self, _: &str) {}
        fn connect(&mut self, _: &str, _: &str, _: Option<&str>) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn execute(&mut self, _: &Chars, _: &mut [database::Bind]) -> database::Answered<u64> {
            unreachable!("no SQL in these blocks")
        }
        fn execute_block(&mut self, _: &Chars, _: &mut [Bound]) -> database::Answered<u64> {
            unreachable!("no SQL in these blocks")
        }
        fn execute_many(&mut self, _: &Chars, _: &[Vec<database::Bind>]) -> (u64, database::Answered<()>) {
            unreachable!("no SQL in these blocks")
        }
        fn returning(&mut self, _: &Chars, _: &[database::Bind], _: &[Returning]) -> database::Answered<(u64, Vec<Vec<Option<Chars>>>)> {
            unreachable!("no SQL in these blocks")
        }
        fn open(&mut self, _: &str, query: &Chars, _: &[database::Bind], _: u32, _: bool, _: &[bool], _: &[bool], _: &[bool]) -> database::Answered<()> {
            // Whether it asks for an object with the name of a CREATE.
            self.1 = query.ascii().is_some_and(|q| q.contains("FROM ALL_OBJECTS"));
            assert!(self.1 || query.ascii().is_some_and(|q| q.contains("NLS_SESSION_PARAMETERS")), "no SQL in these blocks: {query:?}");
            Ok(())
        }
        fn nationals(&mut self, _: &str, _: &[bool], _: &[bool]) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn parse(&mut self, _: &Chars) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn connected(&mut self) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn describe(&mut self, _: &Chars) -> database::Answered<Vec<Described>> {
            unreachable!("no SQL in these blocks")
        }
        fn scroll(&mut self, _: &str, _: Scroll, _: &[Option<LobInto>]) -> database::Answered<Option<(Vec<Cell>, u64)>> {
            unreachable!("no SQL in these blocks")
        }
        fn fetch(&mut self, _: &str, _: usize, _: &[Option<LobInto>]) -> database::Fetched {
            if self.1 {
                return (vec![vec![Cell::Value(Value::Text("-".into()))]], Ok(()));
            }
            // Those of AMERICA.
            let parameters = [
                ("NLS_CALENDAR", "GREGORIAN"),
                ("NLS_COMP", "BINARY"),
                ("NLS_SORT", "BINARY"),
                ("NLS_NUMERIC_CHARACTERS", ".,"),
                ("NLS_DATE_LANGUAGE", "AMERICAN"),
                ("NLS_DATE_FORMAT", "DD-MON-RR"),
                ("NLS_TIMESTAMP_FORMAT", "DD-MON-RR HH.MI.SSXFF AM"),
                ("NLS_TIMESTAMP_TZ_FORMAT", "DD-MON-RR HH.MI.SSXFF AM TZR"),
                ("NLS_CURRENCY", "$"),
                ("NLS_LENGTH_SEMANTICS", "BYTE"),
                ("D", "1"),
            ];
            (parameters.iter().map(|(n, v)| vec![Cell::Value(Value::Text(n.to_string())), Cell::Value(Value::Text(v.to_string()))]).collect(), Ok(()))
        }
        fn close(&mut self, _: &str) -> database::Answered<()> {
            Ok(())
        }
        fn commit(&mut self) -> database::Answered<()> {
            // Of CREATE.
            Ok(())
        }
        fn rollback(&mut self) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn disconnect(&mut self) -> database::Answered<()> {
            unreachable!("no SQL in these blocks")
        }
        fn last_rowid(&self) -> Option<String> {
            None
        }
        fn lob(&mut self, _: LobOp) -> database::Answered<LobDone> {
            unreachable!("no SQL in these blocks")
        }
        fn charset(&self) -> Option<String> {
            Some(self.0.into())
        }
    }

    /// The interpreter counts the bytes of CHAR and VARCHAR2 in the database character set (PL/SQL
    /// Language Reference 23, 3-1 and 4-23; T0455). With NLS_LANG and the database in JA16SJIS, a
    /// block which gives a CHARF bind a value runs (T0391 refused it): the bind is a CHAR of the 4
    /// bytes of the item in JA16SJIS (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3), so
    /// U+30A2, two bytes there, gets two blanks, three characters. With NLS_LANG in another set the
    /// block is refused before it runs (USQ051 at `measured`, T0391). A character which the set
    /// lacks is refused before the block, in a statement and in an element of a host table
    /// (`run_block`, PL/SQL Language Reference 23, 3-1). A database in a set in which
    /// the interpreter does not count bytes is refused before a block, as a block and as one with
    /// host tables.
    #[test]
    fn a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455() {
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23).with_client(Some(Charset::ShiftJis { tilde: false }));
        let mut binds = [database::Bind { value: Some(sjis("ab  ")), kind: BindKind::Char(4), declared: 0 }, database::Bind { value: None, kind: BindKind::Number, declared: 0 }];
        db.execute(&sjis("BEGIN :1 := '\u{30A2}'; :2 := LENGTH(:1); END;"), &mut binds).unwrap();
        assert_eq!(binds[0].value, Some(sjis("\u{30A2}  ")));
        assert_eq!(binds[1].value, Some(sjis("3")));
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23);
        let mut binds = [database::Bind { value: Some(Chars::utf8("ab  ")), kind: BindKind::Char(4), declared: 0 }];
        let e = db.execute(&Chars::utf8("BEGIN :1 := 'q'; END;"), &mut binds).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.contains("with NLS_LANG in AL32UTF8 and a database in JA16SJIS")), "{e:?}");
        assert_eq!(binds[0].value, Some(Chars::utf8("ab  ")));
        // CREATE of a subprogram with a character which JA16SJIS has as another one (U+00E9 as
        // X'65'), refused before it is compiled.
        let e = db.execute(&Chars::utf8("CREATE OR REPLACE PROCEDURE CBL_E IS V VARCHAR2(5) := '\u{e9}'; BEGIN NULL; END;"), &mut []).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.contains("the character \u{e9} (U+00E9) in the statement, which the database character set JA16SJIS does not have as itself")), "{e:?}");
        // An element of a host table with that character (Pro*COBOL Programmer's Guide 10.2, 6-10
        // to 6-13: a PL/SQL table of elements of its type), refused before the block runs: the
        // block gives the table no value, and the elements stay as they were.
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23);
        let mut binds = [Bound::Table { kind: TableKind::Char, elements: vec![Some(Chars::utf8("a")), Some(Chars::utf8("\u{e9}"))], declared: 0 }];
        let e = db.execute_block(&Chars::utf8("BEGIN :T(1) := 'q'; END;"), &mut binds).unwrap_err();
        assert!(
            matches!(&e, database::Failed::Refused(m) if m.contains("the character \u{e9} (U+00E9) in an element of a host table, which the database character set JA16SJIS does not have as itself")),
            "{e:?}"
        );
        assert!(matches!(&binds[0], Bound::Table { elements, .. } if elements[0] == Some(Chars::utf8("a"))));
        let mut db = Interpreted::new(Some(Box::new(InSet("WE8MSWIN1252", false))), 23);
        let unknown = "not supported yet in PL/SQL: a database in the character set WE8MSWIN1252, in which the interpreter does not count the bytes";
        let e = db.execute(&Chars::utf8("BEGIN NULL; END;"), &mut []).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(unknown)), "{e:?}");
        let e = db.execute_block(&Chars::utf8("BEGIN NULL; END;"), &mut []).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(unknown)), "{e:?}");
    }

    /// A text bind variable has the bytes for PL/SQL which the database path gives it (`text_bind`,
    /// measured on Oracle Database Free 23.26.4; the OCI guide leaves them open, OCI Programmer's
    /// Guide 19c, GUID-2A4C92CD): a longer value is ORA-06502. Where NLS_LANG is not the database
    /// character set, a value longer than the bind of the client is cut to the whole characters
    /// within it, as Oracle does without an error, and the cut is told ([`Database::text_cut`], where
    /// USQ056 decides), as a block and as one with host tables; at a database in
    /// a set which is not measured, a block which may give such a bind a value is refused before it
    /// runs, and one which only reads it runs.
    #[test]
    fn the_bytes_of_a_text_bind_guid_2a4c92cd() {
        let given = |db: &mut Interpreted, client: Option<Charset>, block: &str| {
            let text = client.map_or_else(|| Chars::utf8(block), |c| Chars(c.encode(block).unwrap()));
            let mut binds = [database::Bind { value: None, kind: BindKind::Text, declared: 0 }];
            db.execute(&text, &mut binds).map(|_| binds[0].value.as_ref().map_or(0, |c| c.0.len()))
        };
        let too_long = |r: database::Answered<usize>| matches!(r, Err(database::Failed::Database { code: 6502, .. }));
        let cut = |db: &mut Interpreted, r: database::Answered<usize>, n: usize, to: u32, kept: usize| matches!(r, Ok(k) if k == kept) && db.text_cut() == Some((n, to));
        let rpad = |n: usize| format!("BEGIN :1 := RPAD('a', {n}); END;");
        // Without connect and NLS_LANG, AL32UTF8 for both: 32764 bytes.
        let mut db = Interpreted::new(None, 23);
        assert_eq!(given(&mut db, None, &rpad(32764)), Ok(32764));
        assert!(too_long(given(&mut db, None, &rpad(32765))));
        // NLS_LANG and the database in JA16SJIS: 16382 bytes, 8191 characters of U+30A2.
        let sjis = Some(Charset::ShiftJis { tilde: false });
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23).with_client(sjis);
        assert_eq!(given(&mut db, sjis, &rpad(16382)), Ok(16382));
        assert!(too_long(given(&mut db, sjis, &rpad(16383))));
        let full_width = |n: usize| format!("DECLARE V VARCHAR2(32767); BEGIN FOR I IN 1..{n} LOOP V := V || '\u{30A2}'; END LOOP; :1 := V; END;");
        assert_eq!(given(&mut db, sjis, &full_width(8191)), Ok(16382));
        assert!(too_long(given(&mut db, sjis, &full_width(8192))));
        // NLS_LANG in US7ASCII at AL32UTF8: the client binds 8191 bytes, PL/SQL has 24573.
        let ascii = Some(Charset::UsAscii);
        let mut db = Interpreted::new(None, 23).with_client(ascii);
        assert_eq!(given(&mut db, ascii, &rpad(8191)), Ok(8191));
        let r = given(&mut db, ascii, &rpad(8192));
        assert!(cut(&mut db, r, 8192, 8191, 8191));
        assert_eq!(db.text_cut(), None);
        let r = given(&mut db, ascii, &rpad(24573));
        assert!(cut(&mut db, r, 24573, 8191, 8191));
        assert!(too_long(given(&mut db, ascii, &rpad(24574))));
        let mut binds = [Bound::One(database::Bind { value: None, kind: BindKind::Text, declared: 0 })];
        let r = db.execute_block(&Chars::utf8(&rpad(8192)), &mut binds).map(|_| if let Bound::One(b) = &binds[0] { b.value.as_ref().map_or(0, |c| c.0.len()) } else { 0 });
        assert!(cut(&mut db, r, 8192, 8191, 8191));
        // NLS_LANG in JA16SJISTILDE at JA16SJIS: 16382 bytes of the client, 32764 of PL/SQL.
        let tilde = Some(Charset::ShiftJis { tilde: true });
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23).with_client(tilde);
        let r = given(&mut db, tilde, &rpad(32764));
        assert!(cut(&mut db, r, 32764, 16382, 16382));
        assert!(too_long(given(&mut db, tilde, &rpad(32765))));
        // Without NLS_LANG at JA16SJIS: 32764 bytes of UTF-8, cut to whole characters, 10921 of the
        // 10922 of U+30A2, 32763 bytes, as Oracle gives them.
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23);
        let r = given(&mut db, None, &full_width(10922));
        assert!(cut(&mut db, r, 32766, 32764, 32763));
        // A database in JA16EUC, not measured.
        let euc = Some(Charset::Euc { tilde: false });
        let not_sized = "not supported yet in PL/SQL: a text bind variable or host table which the block may give a value, with NLS_LANG in JA16EUC and a database in JA16EUC";
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16EUC", false))), 23).with_client(euc);
        let e = given(&mut db, euc, &rpad(1)).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(not_sized)), "{e:?}");
        let mut binds = [Bound::One(database::Bind { value: None, kind: BindKind::Text, declared: 0 })];
        let e = db.execute_block(&Chars::utf8(&rpad(1)), &mut binds).unwrap_err();
        assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(not_sized)), "{e:?}");
        // An element of a host table too, but a block which only reads one runs.
        for kind in [TableKind::Varchar2, TableKind::Char] {
            let table = || Bound::Table { kind, elements: vec![Some(Chars::utf8("abc")), None], declared: 9000 };
            let e = db.execute_block(&Chars::utf8("BEGIN :1(1) := RPAD('a', 8001); END;"), &mut [table()]).unwrap_err();
            assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(not_sized)), "{kind:?}: {e:?}");
            let mut binds = [table(), Bound::One(database::Bind { value: None, kind: BindKind::Number, declared: 0 })];
            db.execute_block(&Chars::utf8("DECLARE N NUMBER := INSTR(:1(1), 'c'); BEGIN :2 := N; END;"), &mut binds).unwrap();
            assert!(matches!(&binds[1], Bound::One(b) if b.value == Some(Chars::utf8("3"))));
        }
        let mut binds = [database::Bind { value: Some(Chars::utf8("abc")), kind: BindKind::Text, declared: 0 }, database::Bind { value: None, kind: BindKind::Number, declared: 0 }];
        db.execute(&Chars::utf8("DECLARE N NUMBER := LENGTH(:1); BEGIN :2 := N; END;"), &mut binds).unwrap();
        assert_eq!(binds[1].value, Some(Chars::utf8("3")));
    }

    /// Each bind variable has its own size, by its value and the declared length of its host variable, as the database path
    /// binds it (`given_bytes`, `table_size`; Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-8, 6-10 to 6-13): at NLS_LANG
    /// and a database in JA16SJIS the values at and above it, in ASCII and in U+30A2 (X'8341'), beside a bind of 8191
    /// characters; the binds of a CALL, which names them in another order; and a block of EXECUTE IMMEDIATE, whose binds are not
    /// those of the block around it. In another set a longer value is cut, an element of a host table too (USQ056).
    #[test]
    fn each_bind_has_its_own_size_4_8() {
        let sjis = Some(Charset::ShiftJis { tilde: false });
        let text = |declared: u32| database::Bind { value: Some(Chars::utf8("a")), kind: BindKind::Text, declared };
        let lengths = |binds: &[database::Bind]| binds.iter().map(|b| b.value.as_ref().map_or(0, |c| c.0.len())).collect::<Vec<_>>();
        let in_sjis = |s: &str| Chars(Charset::ShiftJis { tilde: false }.encode(s).unwrap());
        let mut db = Interpreted::new(Some(Box::new(InSet("JA16SJIS", false))), 23).with_client(sjis);
        for n in [16383, 24573, 24574, 32766, 32767] {
            let mut binds = [text(0), text(20000)];
            db.execute(&in_sjis(&format!("BEGIN :1 := 'x'; :2 := RPAD('a', {n}); END;")), &mut binds).unwrap_or_else(|e| panic!("{n}: {e:?}"));
            assert_eq!(lengths(&binds), [1, n]);
        }
        let kanji = |n: usize| in_sjis(&format!("BEGIN :1 := REPLACE(RPAD('a', {n}, 'a'), 'a', '\u{30A2}'); END;"));
        let mut binds = [text(16383)];
        db.execute(&kanji(16383), &mut binds).unwrap();
        assert_eq!(lengths(&binds), [32766]);
        assert!(matches!(db.execute(&kanji(8192), &mut [text(16382)]), Err(database::Failed::Database { code: 6502, .. })));
        // The second bind first in the block which the CALL makes.
        db.execute(&in_sjis("CREATE PROCEDURE GIVES(A IN OUT VARCHAR2, B IN OUT VARCHAR2) IS BEGIN A := RPAD('a', 20000); B := 'q'; END;"), &mut []).unwrap();
        let mut binds = [text(0), text(20000)];
        db.execute(&in_sjis("CALL GIVES(:2, :1)"), &mut binds).unwrap();
        assert_eq!(lengths(&binds), [1, 20000]);
        assert!(matches!(db.execute(&in_sjis("CALL GIVES(:1, :2)"), &mut [text(0), text(20000)]), Err(database::Failed::Database { code: 6502, .. })));
        let mut binds = [database::Bind { value: None, kind: BindKind::Number, declared: 0 }, text(20000)];
        db.execute(&in_sjis("DECLARE V VARCHAR2(20); BEGIN :1 := 1; EXECUTE IMMEDIATE 'BEGIN :1 := ''inner''; END;' USING OUT V; :2 := V; END;"), &mut binds).unwrap();
        assert_eq!(lengths(&binds), [1, 5]);
        // Its own binds have the length of their variables, not the 16382 of a short bind of the client: also of a field, and of a
        // parameter, which has that of its argument; a CHAR which is only OUT has 2000 bytes. A longer value is ORA-06502 also
        // where a shorter one follows.
        for (declared, variable, mode, most) in [
            ("V VARCHAR2(20)", "V", "OUT", 20),
            ("V VARCHAR2(20)", "V", "IN OUT", 20),
            ("TYPE R IS RECORD (F VARCHAR2(20)); V R", "V.F", "IN OUT", 20),
            ("V CHAR(20)", "V", "IN OUT", 20),
            ("V CHAR(20)", "V", "OUT", 2000),
            ("V NCHAR(20)", "V", "OUT", 1000),
        ] {
            for (n, fits) in [(most, true), (most + 1, false)] {
                let r = db.execute(&in_sjis(&format!("DECLARE {declared}; BEGIN EXECUTE IMMEDIATE 'BEGIN :a := RPAD(''x'', {n}); :a := ''y''; END;' USING {mode} {variable}; :1 := 'z'; END;")), &mut [text(0)]);
                assert!(if fits { r.is_ok() } else { matches!(r, Err(database::Failed::Database { code: 6502, .. })) }, "{declared} {mode} {n}: {r:?}");
            }
        }
        for (n, fits) in [(20, true), (21, false)] {
            let r = db.execute(&in_sjis(&format!("DECLARE V VARCHAR2(20); PROCEDURE P(X IN OUT VARCHAR2) IS BEGIN EXECUTE IMMEDIATE 'BEGIN :a := RPAD(''x'', {n}); :a := ''y''; END;' USING OUT X; END; BEGIN P(V); :1 := V; END;")), &mut [text(0)]);
            assert!(if fits { r.is_ok() } else { matches!(r, Err(database::Failed::Database { code: 6502, .. })) }, "{n}: {r:?}");
        }
        let mut binds = [text(32000)];
        db.execute(&in_sjis("BEGIN EXECUTE IMMEDIATE 'BEGIN :a := RPAD(''x'', 20000); END;' USING OUT :1; END;"), &mut binds).unwrap();
        assert_eq!(lengths(&binds), [20000]);
        // Elements of a host table: 16000 bytes, or 32767 by the declared length.
        let mut element = |declared: u32, n: usize| {
            let mut binds = [Bound::Table { kind: TableKind::Varchar2, elements: vec![None, None], declared }];
            let done = db.execute_block(&in_sjis(&format!("BEGIN :1(1) := RPAD('a', {n}); END;")), &mut binds);
            done.map(|_| if let Bound::Table { elements, .. } = &binds[0] { elements[0].as_ref().map_or(0, |c| c.0.len()) } else { 0 })
        };
        assert_eq!([element(0, 16000), element(20000, 16001), element(20000, 32767)], [Ok(16000), Ok(16001), Ok(32767)]);
        assert!(matches!(element(0, 16001), Err(database::Failed::Database { code: 6502, .. })));
        // NLS_LANG in US7ASCII at AL32UTF8: cut to the 8000 bytes of the element, which PL/SQL has three times.
        let mut db = Interpreted::new(None, 23).with_client(Some(Charset::UsAscii));
        let mut binds = [Bound::Table { kind: TableKind::Varchar2, elements: vec![None, None], declared: 0 }];
        db.execute_block(&Chars::utf8("BEGIN :1(1) := 'x'; :1(2) := RPAD('a', 24000); END;"), &mut binds).unwrap();
        assert!(matches!(&binds[0], Bound::Table { elements, .. } if elements[1].as_ref().is_some_and(|c| c.0.len() == 8000)));
        assert_eq!(db.text_cut(), Some((24000, 8000)));
        assert!(matches!(db.execute_block(&Chars::utf8("BEGIN :1(1) := RPAD('a', 24001); END;"), &mut binds), Err(database::Failed::Database { code: 6502, .. })));
        // An element of a table of CHAR is padded to the 6000 bytes of PL/SQL and cut to the 2000 of the client: a point only
        // where more than blanks go.
        for (n, cut) in [(2000, None), (2001, Some((6000, 2000)))] {
            let mut binds = [Bound::Table { kind: TableKind::Char, elements: vec![None], declared: 0 }];
            db.execute_block(&Chars::utf8(&format!("BEGIN :1(1) := RPAD('a', {n}, 'b'); END;")), &mut binds).unwrap();
            assert!(matches!(&binds[0], Bound::Table { elements, .. } if elements[0].as_ref().is_some_and(|c| c.0.len() == 2000)));
            assert_eq!(db.text_cut(), cut);
        }
    }

    /// A text or a RAW which goes with more than the 32767 bytes of a VARCHAR2 or RAW of PL/SQL is a LONG for Oracle (OCI
    /// Programmer's Guide 19c, GUID-2A4C92CD), with ORA-22998 for LENGTHB (oracle.rs,
    /// `a_long_is_refused_from_the_length_at_which_oracle_has_one_t0570`): refused before the block, from 32768 bytes in each
    /// set of NLS_LANG, as the size of the bind counts bytes.
    #[test]
    fn a_value_which_goes_as_a_long_is_refused_guid_2a4c92cd() {
        let run = |client: Option<Charset>, kind: BindKind, value: Vec<u8>| {
            let mut binds = [database::Bind { value: Some(Chars(value)), kind, declared: 0 }];
            Interpreted::new(None, 23).with_client(client).execute(&Chars::utf8("BEGIN IF :1 IS NULL THEN NULL; END IF; END;"), &mut binds)
        };
        let most = 32767;
        for (client, kind) in [(None, BindKind::Text), (Some(Charset::UsAscii), BindKind::Text), (Some(Charset::ShiftJis { tilde: false }), BindKind::Text), (None, BindKind::Raw)] {
            let value = |n: usize| if kind == BindKind::Raw { b"61".repeat(n) } else { b"a".repeat(n) };
            run(client, kind, value(most)).unwrap_or_else(|e| panic!("{kind:?} {most}: {e:?}"));
            let what = if kind == BindKind::Raw { "RAW" } else { "text" };
            let e = run(client, kind, value(most + 1)).unwrap_err();
            let why = format!("not supported yet in PL/SQL: the value of the {what} bind variable 1 of a block of PL/SQL or CALL has {} bytes, so that it goes with more than the 32767", most + 1);
            assert!(matches!(&e, database::Failed::Refused(m) if m.starts_with(&why) && m.ends_with("plsql = \"database\" of [database] runs the block in the database")), "{e:?}");
        }
    }

    /// The database character sets in which the interpreter counts the bytes of CHAR and VARCHAR2
    /// (PL/SQL Language Reference 23, 3-1, 4-23; T0455), by LENGTHB and the blanks of a CHAR(4):
    /// AL32UTF8 and UTF8 have three bytes for U+30A2, JA16SJIS and JA16EUC two (X'8341', X'A5A2'),
    /// JA16EUC two for a half-width katakana (X'8EB1') where JA16SJIS has one; JA16SJISTILDE has
    /// U+FF5E as X'8160'. US7ASCII does not have U+30A2, which is refused. AL16UTF16 is no
    /// database character set, and WE8MSWIN1252 is not one which the interpreter counts in.
    #[test]
    fn the_database_character_sets_of_the_interpreter_t0455() {
        let block = "DECLARE C CHAR(4); BEGIN C := :1; :2 := LENGTHB(:1); :3 := LENGTH(C); END;";
        let run = |set: &str, text: &str| {
            let options = Options { version: "23".into(), charset: database_charset(set).unwrap(), text_bind: 32764, ..Options::default() };
            let mut binds = vec![Bind { value: Some(text.into()), kind: BindKind::Text }, Bind { value: None, kind: BindKind::Number }, Bind { value: None, kind: BindKind::Number }];
            cobaltite_plsql::run(block, &mut binds, &mut NoSql, &mut Session::default(), &options).map(|_| (binds[1].value.clone().unwrap(), binds[2].value.clone().unwrap()))
        };
        let given = |a: &str, b: &str| Ok((a.to_string(), b.to_string()));
        assert!(database_charset("AL32UTF8").unwrap().is_none());
        assert_eq!(run("AL32UTF8", "\u{30A2}"), given("3", "2"));
        assert_eq!(run("UTF8", "\u{30A2}"), given("3", "2"));
        assert_eq!(run("JA16SJIS", "\u{30A2}"), given("2", "3"));
        assert_eq!(run("ja16euc", "\u{30A2}"), given("2", "3"));
        assert_eq!(run("JA16EUCTILDE", "\u{30A2}"), given("2", "3"));
        assert_eq!(run("JA16SJIS", "\u{FF71}"), given("1", "4"));
        assert_eq!(run("JA16EUC", "\u{FF71}"), given("2", "3"));
        assert_eq!(run("JA16SJISTILDE", "\u{FF5E}"), given("2", "3"));
        assert_eq!(run("US7ASCII", "ab"), given("2", "4"));
        let refused = run("US7ASCII", "\u{30A2}").unwrap_err();
        assert!(matches!(&refused, Failed::Refused(m) if m.contains("the character \u{30A2} (U+30A2) in a bind variable, which the database character set US7ASCII does not have as itself")), "{refused:?}");
        for other in ["AL16UTF16", "WE8MSWIN1252"] {
            let e = database_charset(other).unwrap_err();
            assert!(matches!(&e, database::Failed::Refused(m) if m.contains(&format!("a database in the character set {other}, in which the interpreter does not count"))), "{e:?}");
        }
    }

    /// The cases of `cobaltite-plsql/tests/cases-ja16sjis` by the interpreter with the database
    /// character set JA16SJIS (PL/SQL Language Reference 23, 3-1, 4-23; T0455). Oracle Database in
    /// JA16SJIS runs them as well (oracle.rs, `cases_of_plsql_in_ja16sjis_by_oracle`).
    #[test]
    fn cases_in_ja16sjis() {
        use cobaltite_plsql::cases::{check, read};
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-plsql/tests/cases-ja16sjis");
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        // As Oracle has them through a connection in UTF-8: a text bind of 32767 bytes (`text_bind`).
        let options = Options { version: "23".into(), charset: database_charset("JA16SJIS").unwrap(), text_bind: 32767, ..Options::default() };
        assert!(options.charset.is_some());
        let (mut wrong, mut count) = (Vec::new(), 0);
        for file in &files {
            for case in read(&std::fs::read_to_string(file).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", file.display())) {
                count += 1;
                let mut binds = case.binds.clone();
                let result = cobaltite_plsql::run(&case.block, &mut binds, &mut NoSql, &mut Session::default(), &options);
                if let Err(why) = check(&case, &result, &binds) {
                    wrong.push(format!("{} / {} ({}): {why}", file.display(), case.name, case.manual));
                }
            }
        }
        assert!(count > 0, "no cases in {}", folder.display());
        assert!(wrong.is_empty(), "{} of {count} cases are wrong:\n{}", wrong.len(), wrong.join("\n\n"));
    }

    /// `call_block` and `bind_order` read q'[...]' literals with a quote in them as one literal (SQL Language Reference 19,
    /// "Text Literals"), and a non-ASCII text after CALL or INTO is no panic.
    #[test]
    fn call_block_skips_q_quotes_and_non_ascii() {
        assert_eq!(call_block("CALL P(q'[it's :1]', :2)").unwrap(), "BEGIN P(q'[it's :1]', :2); END;");
        assert_eq!(call_block("call F(NQ'!it''s :1!', :2) into :3").unwrap(), "BEGIN :3 := F(NQ'!it''s :1!', :2); END;");
        assert_eq!(bind_order("BEGIN P(q'[it's :1]', :2); :1 := :3; END;", 3), [1, 0, 2]);
        assert_eq!(bind_order("BEGIN P('it''s :1', :2); END;", 3), [1]);
        assert_eq!(call_block("CALL P('é', 'ü')").unwrap(), "BEGIN P('é', 'ü'); END;");
        assert_eq!(call_block("CALL P(\"é\") INTO é").unwrap(), "BEGIN é := P(\"é\"); END;");
        assert!(call_block("CALL P() aéé").is_err());
        assert!(call_block("CÄLL P(:1)").is_err());
    }
}
