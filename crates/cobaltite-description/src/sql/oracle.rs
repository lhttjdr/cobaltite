//! [`Database`] by Oracle Database, through ODPI-C (the `oracle` crate). It needs the Oracle
//! client libraries, such as Instant Client, when it connects.

use std::collections::HashMap;

use oracle::sql_type::{Bfile, Blob, Clob, Lob, Nclob, OracleType, RefCursor, Timestamp, ToSql};
use oracle::{Connection, ErrorKind, FetchMode, ResultSet, Row, SqlValue, Statement, StatementBuilder};

use super::database::{Answered, Bind, BindKind, Bound, LobData, LobDone, LobInto, LobKind, LobOp, LobType, Database, Described, Failed, Returning, Scroll, SessionNls, TableKind};
use crate::{Cell, Value};

pub struct Oracle {
    /// `connect` of `[database]`, where CONNECT without USING connects.
    connect: String,
    /// The major version of `kind = "oracle:23"`, which the server has to have.
    version: Option<u16>,
    /// The connections, each a session of its own, by their names (see [`Database::at`]).
    connections: HashMap<String, Connection>,
    /// That of the statements now.
    current: String,
    /// The open cursors.
    cursors: HashMap<String, OpenCursor>,
    /// The ROWID which the last statement gave (see [`Database::last_rowid`]).
    rowid: Option<String>,
    /// The LOB of each locator of the program which has one, by its handle, with the name of the
    /// connection where it was got.
    lobs: HashMap<u64, (String, LobRef)>,
    /// The locators of ALLOCATE before the connection where they are: their empty LOBs are made
    /// when it connects (13-5).
    pending: Vec<(u64, LobKind)>,
    /// The language and territory which each session gets after CONNECT, see [`SessionNls`];
    /// `None` for those of the instance.
    nls: Option<SessionNls>,
    /// The character set of the database of each connection, by its name.
    charsets: HashMap<String, String>,
}

/// An open cursor.
struct OpenCursor {
    /// The name of the connection where it was opened.
    at: String,
    rows: ResultSet<'static, Row>,
}

impl Oracle {
    pub fn new(connect: String, version: Option<u16>) -> Oracle {
        Oracle {
            connect,
            version,
            connections: HashMap::new(),
            current: String::new(),
            cursors: HashMap::new(),
            rowid: None,
            lobs: HashMap::new(),
            pending: Vec::new(),
            nls: None,
            charsets: HashMap::new(),
        }
    }

    /// With the sessions in the language and territory of `nls`, or of the instance with `None`.
    pub fn with_nls(mut self, nls: Option<SessionNls>) -> Oracle {
        self.nls = nls;
        self
    }

    fn connection(&self) -> Answered<&Connection> {
        // As the database says when a statement is executed without a connection.
        self.connections.get(&self.current).ok_or_else(|| Failed::Database { code: 1012, message: "ORA-01012: not logged on".into() })
    }

    /// The value of a bind variable. A locator of a LOB is the LOB of the database which it
    /// holds, or NULL of its type when it holds none (Pro*COBOL Programmer's Guide 10.2, 13-5,
    /// 13-8).
    fn bound(&self, b: &Bind) -> Answered<Sent> {
        let refused = |what: &str| Failed::Refused(format!("{} is no {what} for the database", b.value.as_deref().unwrap_or_default()));
        Ok(match b.kind {
            BindKind::Text => Sent { value: SentValue::Text(b.value.clone()), oratype: OracleType::Varchar2(TEXT_BIND) },
            BindKind::Number => Sent { value: SentValue::Text(b.value.clone()), oratype: OracleType::Number(0, 0) },
            BindKind::Date => {
                let value = match b.value.as_deref() {
                    None => None,
                    Some(t) => Some(timestamp_of(t).ok_or_else(|| refused("DATE"))?),
                };
                Sent { value: SentValue::Date(value), oratype: OracleType::Date }
            }
            BindKind::Boolean => {
                let value = match b.value.as_deref() {
                    None => None,
                    Some("TRUE") => Some(true),
                    Some("FALSE") => Some(false),
                    Some(_) => return Err(refused("BOOLEAN")),
                };
                Sent { value: SentValue::Boolean(value), oratype: OracleType::Boolean }
            }
            BindKind::Raw => {
                let value = match b.value.as_deref() {
                    None => None,
                    Some(t) => Some(raw_bytes(t).ok_or_else(|| refused("RAW"))?),
                };
                let size = value.as_ref().map_or(1, |bytes| bytes.len().max(1)) as u32;
                Sent { value: SentValue::Raw(value), oratype: OracleType::Raw(size) }
            }
            BindKind::Locator(kind) => {
                let handle: u64 = b.value.as_deref().and_then(|v| v.parse().ok()).ok_or_else(|| refused("locator of a LOB"))?;
                match self.lobs.get(&handle) {
                    Some((_, lob)) => Sent { value: SentValue::Lob(lob.clone()), oratype: lob_oratype(lob.kind()) },
                    None => Sent { value: SentValue::Null, oratype: lob_oratype(lob_kind_of(kind)) },
                }
            }
        })
    }

    fn cursor(&mut self, cursor: &str) -> Answered<&mut OpenCursor> {
        match self.cursors.get_mut(cursor) {
            Some(c) => Ok(c),
            None => Err(Failed::Database { code: 1001, message: "ORA-01001: invalid cursor".into() }),
        }
    }

    /// Those of the connection now, which end with it.
    fn forget_cursors(&mut self) {
        let current = &self.current;
        self.cursors.retain(|_, c| c.at != *current);
        self.lobs.retain(|_, (at, _)| at != current);
    }
}

fn failed(e: oracle::Error) -> Failed {
    match e.db_error().filter(|_| e.kind() == ErrorKind::OciError) {
        // Those of ODPI-C, DPI-, are not of the database.
        Some(d) => Failed::Database { code: d.code(), message: d.message().trim_end().to_string() },
        None => Failed::Refused(format!("the Oracle client failed: {e}")),
    }
}

/// The characters of a text bind variable. The client sizes a VARCHAR2 in characters of up to 4
/// bytes, and PL/SQL takes a bind of more than 32767 bytes as a LONG, into which a DATE is
/// PLS-00382 (measured on Oracle Free 23.26.4: 8191 takes one, 8192 not). It takes 4 x 8191 =
/// 32764 bytes, and a longer value is ORA-06502. A value longer than its host variable is dealt
/// with when it is given back (`Executing::fitted`; Pro*COBOL Programmer's Guide 26, 6.1.3.2).
const TEXT_BIND: u32 = 8191;

/// A bind variable as the database takes it, of the type which a block of PL/SQL can also give
/// back: a text, a NUMBER made from it, a DATE or a BOOLEAN (`BindKind`), or a LOB of the
/// database, or NULL of the type of a locator which has no LOB.
struct Sent {
    value: SentValue,
    oratype: OracleType,
}

enum SentValue {
    Text(Option<String>),
    Date(Option<Timestamp>),
    Boolean(Option<bool>),
    /// The bytes of a RAW, which `Bind` has as hexadecimal characters.
    Raw(Option<Vec<u8>>),
    Lob(LobRef),
    Null,
}

impl ToSql for Sent {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(self.oratype.clone())
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        match &self.value {
            SentValue::Text(v) => v.as_deref().to_sql(val),
            SentValue::Date(v) => v.to_sql(val),
            SentValue::Boolean(v) => v.to_sql(val),
            SentValue::Raw(v) => match v {
                Some(bytes) => (bytes, &self.oratype).to_sql(val),
                None => val.set_null(),
            },
            SentValue::Lob(l) => l.to_sql(val),
            SentValue::Null => val.set_null(),
        }
    }
}

/// A LOB of the database as a bind variable, and its type.
impl ToSql for LobRef {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(lob_oratype(self.kind()))
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        match self {
            LobRef::Blob(l) => l.to_sql(val),
            LobRef::Clob(l) => l.to_sql(val),
            LobRef::Nclob(l) => l.to_sql(val),
            LobRef::Bfile(l) => l.to_sql(val),
        }
    }
}

/// The type of a bind variable of a LOB.
fn lob_oratype(kind: LobKind) -> OracleType {
    match kind {
        LobKind::Blob => OracleType::BLOB,
        LobKind::Clob => OracleType::CLOB,
        LobKind::Nclob => OracleType::NCLOB,
        LobKind::Bfile => OracleType::BFILE,
    }
}

/// The type of a LOB of `LobType`, as a bind variable's.
fn lob_kind_of(kind: LobType) -> LobKind {
    match kind {
        LobType::Blob => LobKind::Blob,
        LobType::Clob => LobKind::Clob,
        LobType::Nclob => LobKind::Nclob,
        LobType::Bfile => LobKind::Bfile,
    }
}

/// A DATE as `Bind` has it, `YYYY-MM-DD HH:MI:SS` with `-` before a year BC.

/// The bytes which a RAW bind variable gives as hexadecimal characters (the two digits of each
/// byte); `None` if it is not that.
fn raw_bytes(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

/// A DATE as `Bind` has it, `YYYY-MM-DD HH:MI:SS` with `-` before a year BC.
fn timestamp_of(text: &str) -> Option<Timestamp> {
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let (date, time) = rest.split_once(' ')?;
    let mut d = date.split('-').map(|p| p.parse::<u32>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.split(':').map(|p| p.parse::<u32>().ok());
    let (h, mi, s) = (t.next()??, t.next()??, t.next()??);
    if d.next().is_some() || t.next().is_some() {
        return None;
    }
    Timestamp::new(sign * i32::try_from(y).ok()?, m, day, h, mi, s, 0).ok()
}

/// What a block of PL/SQL gave back to the bind variable `i` (from 1), as `Bind` has it.
fn given_back(statement: &Statement, i: usize, b: &Bind) -> Answered<Option<String>> {
    match b.kind {
        BindKind::Date => {
            let t: Option<Timestamp> = statement.bind_value(i).map_err(failed)?;
            Ok(t.map(|t| {
                let sign = if t.year() < 0 { "-" } else { "" };
                format!("{sign}{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.year().abs(), t.month(), t.day(), t.hour(), t.minute(), t.second())
            }))
        }
        // A locator is a LOB of the database, which a block leaves as it was: its handle stays.
        BindKind::Locator(_) => Ok(b.value.clone()),
        // A RAW which a block gave back, as hexadecimal characters.
        BindKind::Raw => {
            let v: Option<Vec<u8>> = statement.bind_value(i).map_err(failed)?;
            Ok(v.map(|bytes| bytes.iter().map(|b| format!("{b:02X}")).collect()))
        }
        _ => statement.bind_value(i).map_err(failed),
    }
}

/// How the rows of a cursor are fetched: of a query, and of a cursor variable which a block opens,
/// which takes them from the statement of the block.
fn for_rows(builder: &mut StatementBuilder) {
    for_rows_into(builder, Vec::new());
}

/// The same, with the columns which go into locators of LOBs, `true` from the first: those are
/// fetched as LOBs.
fn for_rows_into(builder: &mut StatementBuilder, locators: Vec<bool>) {
    if locators.contains(&true) {
        builder.lob_locator();
    }
    // Each row is fetched when it is wanted: none before, and one at a time.
    builder.prefetch_rows(0).fetch_array_size(1);
    // A date, a time, an interval, RAW or a BLOB into a character host variable: Oracle
    // converts it to characters, a DATE and the others with the NLS formats of the session
    // (Pro*COBOL Programmer's Guide 10.2, 4-36, "Explicit Control Over DATE String Format";
    // 23, 4.12), RAW and LONG RAW as hexadecimal characters (23, 4.13.5). Defining the columns
    // as texts makes the database do that conversion; a BLOB has none to characters (SQL
    // Language Reference 23, Table 2-9), so the database refuses it. LONG RAW is defined as
    // LONG, whose buffer grows with it, as it can be longer than a VARCHAR2.
    builder.define(move |i, t| match t {
        _ if locators.get(i as usize - 1) == Some(&true) => None,
        OracleType::Date
        | OracleType::Timestamp(_)
        | OracleType::TimestampTZ(_)
        | OracleType::TimestampLTZ(_)
        | OracleType::IntervalDS(..)
        | OracleType::IntervalYM(_)
        | OracleType::BLOB
        | OracleType::Raw(_) => Some(OracleType::Varchar2(4000)),
        // A BINARY_FLOAT or a BINARY_DOUBLE into a character host variable is converted by the
        // database, as SELECT of one into a VARCHAR2 does (measured on Oracle Database Free
        // 23.26.4: 1.5f is '1.5E+000', 0.1d '1.0000000000000001E-001', NaN 'Nan', infinity 'Inf');
        // the 17 digits of a BINARY_DOUBLE and 9 of a BINARY_FLOAT give the value back exactly.
        OracleType::BinaryFloat | OracleType::BinaryDouble => Some(OracleType::Varchar2(4000)),
        OracleType::LongRaw => Some(OracleType::Long),
        _ => None,
    });
}

/// The cells of the row `r` (from 0) of a statement: the columns of `into` which are locators of
/// LOBs get the LOBs of the row (an empty text, or NULL), which go to `kept` with the handle of the
/// locator of that row, for the caller to keep; a row beyond the handles keeps none.
fn row_cells(row: &Row, r: usize, into: &[Option<LobInto>], kept: &mut Vec<(u64, Option<LobRef>)>) -> Answered<Vec<Cell>> {
    let mut cells = Vec::new();
    for i in 0..row.sql_values().len() {
        match into.get(i).and_then(|o| o.as_ref()) {
            None => cells.push(cell(row, i)?),
            Some(LobInto { handles, kind }) => {
                let lob = LobRef::of_column(row, i, *kind)?;
                cells.push(if lob.is_some() { Cell::Value(Value::Text(String::new())) } else { Cell::Null });
                if let Some(&handle) = handles.get(r) {
                    kept.push((handle, lob));
                }
            }
        }
    }
    Ok(cells)
}

fn cell(row: &Row, i: usize) -> Answered<Cell> {
    let v = &row.sql_values()[i];
    if v.is_null().map_err(failed)? {
        return Ok(Cell::Null);
    }
    let t = v.oracle_type().map_err(failed)?.clone();
    match t {
        OracleType::Number(..) | OracleType::Float(_) | OracleType::Int64 => {
            let text: String = v.get().map_err(failed)?;
            match super::database::oracle_number(&text) {
                Some(d) => Ok(Cell::Value(Value::Number(d))),
                None => Err(Failed::Refused(format!("the number {text} of the column {} of a row is no NUMBER of Oracle (SQL Language Reference 23, 2-12)", i + 1))),
            }
        }
        OracleType::BinaryFloat | OracleType::BinaryDouble => Ok(Cell::Value(Value::Text(v.get().map_err(failed)?))),
        // A CLOB and an NCLOB come whole, as the crate fetches them as LONG: their text, which is cut
        // to its host variable as any text is (4-19).
        OracleType::Varchar2(_)
        | OracleType::NVarchar2(_)
        | OracleType::Char(_)
        | OracleType::NChar(_)
        | OracleType::Long
        | OracleType::Rowid
        | OracleType::CLOB
        | OracleType::NCLOB => Ok(Cell::Value(Value::Text(v.get().map_err(failed)?))),
        // TRUE or FALSE of Oracle 23, which a PIC 9 or a PIC X host variable gets (Pro*COBOL
        // Programmer's Guide 23, 5.4).
        OracleType::Boolean => Ok(Cell::Boolean(v.get().map_err(failed)?)),
        // Dates, times, intervals, RAW and BLOB are defined as texts (`open`), so that the database
        // converts them as it does for a character host variable; these are the rest.
        other => Err(Failed::Refused(format!("not supported with a database yet: the column {} of the type {other}; TO_CHAR makes it a text", i + 1))),
    }
}

impl Database for Oracle {
    fn at(&mut self, connection: &str) {
        connection.clone_into(&mut self.current);
        self.rowid = None;
    }

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        // USING of the program before connect of [database].
        let at = using.unwrap_or(&self.connect).to_string();
        self.forget_cursors();
        let c = Connection::connect(user, password, &at).map_err(failed)?;
        if let Some(version) = self.version {
            let (server, _) = c.server_version().map_err(failed)?;
            if server.major() != i32::from(version) {
                let major = server.major();
                return Err(Failed::Refused(format!(
                    "the database at {at} is Oracle Database {server}, of major version {major}, but kind of [database] is \"oracle:{version}\""
                )));
            }
        }
        // The language and territory of NLS_LANG of the description, or else of the instance, not
        // those of the environment of the process, which OCI took; and the character set of the
        // database, in one round trip (`session_block`).
        let charset: String = {
            let mut s = c.statement(&super::database::session_block(self.nls.as_ref())).build().map_err(failed)?;
            s.bind(1, &OracleType::Varchar2(128)).map_err(failed)?;
            s.execute(&[]).map_err(failed)?;
            s.bind_value(1).map_err(failed)?
        };
        self.charsets.insert(self.current.clone(), charset);
        self.connections.insert(self.current.clone(), c);
        // The empty LOBs of ALLOCATE which came before the connection (13-5).
        let pending = std::mem::take(&mut self.pending);
        for (handle, kind) in pending {
            self.create_empty(handle, kind)?;
        }
        Ok(())
    }

    fn execute(&mut self, text: &str, binds: &mut [Bind]) -> Answered<u64> {
        let c = self.connection()?;
        let mut statement = c.statement(text).build().map_err(failed)?;
        for (i, b) in binds.iter().enumerate() {
            let sent = self.bound(b)?;
            statement.bind(i + 1, &sent).map_err(failed)?;
        }
        statement.execute(&[]).map_err(failed)?;
        if statement.is_plsql() {
            for (i, b) in binds.iter_mut().enumerate() {
                b.value = given_back(&statement, i + 1, b)?;
            }
        }
        let n = statement.row_count().map_err(failed)?;
        let rowid = statement.last_row_id().map_err(failed)?;
        drop(statement);
        self.rowid = rowid;
        Ok(n)
    }

    fn execute_block(&mut self, text: &str, binds: &mut [Bound]) -> Answered<u64> {
        let c = self.connection()?;
        // A cursor variable which it opens takes how its rows are fetched from the statement.
        let mut builder = c.statement(text);
        for_rows(&mut builder);
        let mut statement = builder.build().map_err(failed)?;
        for (i, b) in binds.iter().enumerate() {
            match b {
                Bound::One(b) => {
                    let sent = self.bound(b)?;
                    statement.bind(i + 1, &sent).map_err(failed)?;
                }
                Bound::Cursor(_) => statement.bind(i + 1, &OracleType::RefCursor).map_err(failed)?,
                Bound::Table { kind, elements } => {
                    let values: Vec<Option<&str>> = elements.iter().map(|e| e.as_deref()).collect();
                    // Sizes below the 32767 bytes of a variable which is not a dynamic bind, with
                    // up to 4 bytes for a character.
                    let t = match kind {
                        TableKind::Number => OracleType::Number(0, 0),
                        TableKind::Char => OracleType::Char(2000),
                        TableKind::Varchar2 => OracleType::Varchar2(8000),
                    };
                    statement.bind_array(i + 1, &values, &t).map_err(failed)?;
                }
            }
        }
        statement.execute(&[]).map_err(failed)?;
        let mut opened = Vec::new();
        for (i, b) in binds.iter_mut().enumerate() {
            match b {
                Bound::One(b) => b.value = given_back(&statement, i + 1, b)?,
                Bound::Table { elements, .. } => *elements = statement.array_value(i + 1).map_err(failed)?,
                // One which the block did not open is NULL, and a FETCH from it gets what the
                // database says of a cursor which is not open.
                Bound::Cursor(name) => {
                    if let Some(cursor) = statement.bind_value::<_, Option<RefCursor>>(i + 1).map_err(failed)? {
                        opened.push((name.clone(), cursor.into_result_set()));
                    }
                }
            }
        }
        let n = statement.row_count().map_err(failed)?;
        let rowid = statement.last_row_id().map_err(failed)?;
        drop(statement);
        self.rowid = rowid;
        for (name, rows) in opened {
            self.cursors.insert(name, OpenCursor { at: self.current.clone(), rows });
        }
        Ok(n)
    }

    fn execute_many(&mut self, text: &str, rows: &[Vec<Bind>]) -> (u64, Answered<()>) {
        let c = match self.connection() {
            Ok(c) => c,
            Err(e) => return (0, Err(e)),
        };
        // One more than the rows, so that appending the last does not execute it already.
        let mut batch = match c.batch(text, rows.len() + 1).build() {
            Ok(b) => b,
            Err(e) => return (0, Err(failed(e))),
        };
        for row in rows {
            let values = match row.iter().map(|b| self.bound(b)).collect::<Answered<Vec<Sent>>>() {
                Ok(v) => v,
                Err(e) => return (0, Err(e)),
            };
            let params: Vec<&dyn ToSql> = values.iter().map(|s| s as &dyn ToSql).collect();
            if let Err(e) = batch.append_row(&params) {
                return (0, Err(failed(e)));
            }
        }
        let done = batch.execute().map_err(failed);
        match batch.row_count() {
            Ok(n) => (n, done),
            Err(e) => (0, done.and(Err(failed(e)))),
        }
    }

    fn returning(&mut self, text: &str, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        let c = self.connection()?;
        let mut statement = c.statement(text).build().map_err(failed)?;
        for (i, b) in binds.iter().enumerate() {
            let sent = self.bound(b)?;
            statement.bind(i + 1, &sent).map_err(failed)?;
        }
        for (j, r) in into.iter().enumerate() {
            let t = match r {
                Returning::Number => OracleType::Number(0, 0),
                Returning::Text => OracleType::Varchar2(32767),
                Returning::Boolean => OracleType::Boolean,
                Returning::Lob(_, kind) => lob_oratype(*kind),
            };
            statement.bind(binds.len() + j + 1, &t).map_err(failed)?;
        }
        statement.execute(&[]).map_err(failed)?;
        // What each bind variable of INTO got, a value for each row: for a locator of a LOB the
        // LOB of the row, which the database keeps for its handle.
        enum Column {
            Text(Vec<Option<String>>),
            Lob(Vec<Option<LobRef>>, u64),
        }
        let mut columns = Vec::new();
        let mut n = 0;
        for (j, r) in into.iter().enumerate() {
            let i = binds.len() + j + 1;
            let column = match r {
                Returning::Lob(handle, kind) => {
                    let lobs: Vec<Option<LobRef>> = match kind {
                        LobKind::Blob => statement.returned_values::<_, Option<Blob>>(i).map_err(failed)?.into_iter().map(|l| l.map(LobRef::Blob)).collect(),
                        LobKind::Clob => statement.returned_values::<_, Option<Clob>>(i).map_err(failed)?.into_iter().map(|l| l.map(LobRef::Clob)).collect(),
                        LobKind::Nclob => statement.returned_values::<_, Option<Nclob>>(i).map_err(failed)?.into_iter().map(|l| l.map(LobRef::Nclob)).collect(),
                        LobKind::Bfile => statement.returned_values::<_, Option<Bfile>>(i).map_err(failed)?.into_iter().map(|l| l.map(LobRef::Bfile)).collect(),
                    };
                    Column::Lob(lobs, *handle)
                }
                Returning::Boolean => Column::Text(
                    statement.returned_values::<_, Option<bool>>(i).map_err(failed)?.into_iter().map(|b| b.map(|x| if x { "TRUE".to_string() } else { "FALSE".to_string() })).collect(),
                ),
                _ => Column::Text(statement.returned_values::<_, Option<String>>(i).map_err(failed)?),
            };
            n = n.max(match &column {
                Column::Text(c) => c.len(),
                Column::Lob(c, _) => c.len(),
            });
            columns.push(column);
        }
        let count = statement.row_count().map_err(failed)?;
        let rowid = statement.last_row_id().map_err(failed)?;
        drop(statement);
        self.rowid = rowid;
        let at = self.current.clone();
        let mut rows = Vec::with_capacity(n);
        for r in 0..n {
            let mut row = Vec::with_capacity(columns.len());
            for col in &columns {
                match col {
                    Column::Text(c) => row.push(c[r].clone()),
                    Column::Lob(lobs, handle) => match &lobs[r] {
                        Some(lob) => {
                            self.lobs.insert(*handle, (at.clone(), lob.clone()));
                            row.push(Some(String::new()));
                        }
                        None => {
                            self.lobs.remove(handle);
                            row.push(None);
                        }
                    },
                }
            }
            rows.push(row);
        }
        Ok((count, rows))
    }

    /// As [`Oracle::returning`], with what a block of PL/SQL does when RETURNING INTO a scalar
    /// gets more rows than `kept` (1 for a statement of its own, 0 for the later iterations of
    /// a FORALL): ORA-01422 "DML Returning: Too many rows", and the statement's changes undone
    /// (measured on Oracle Free 23.26.4).
    fn returning_plsql(&mut self, text: &str, binds: &[Bind], into: &[Returning], kept: u64) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        self.connection()?.execute("SAVEPOINT CB_PLSQL_RETURNING", &[]).map_err(failed)?;
        let (count, rows) = self.returning(text, binds, into)?;
        if count.max(rows.len() as u64) > kept {
            self.connection()?.execute("ROLLBACK TO CB_PLSQL_RETURNING", &[]).map_err(failed)?;
        }
        Ok((count, rows))
    }

    /// As [`Oracle::returning`], with what a block of PL/SQL does when RETURNING BULK COLLECT
    /// INTO gets more rows than its varray holds: ORA-22165, which the caller raises, and the
    /// statement's changes undone (measured on Oracle Free 23.26.4: a DELETE of two rows into
    /// VARRAY(1) leaves both rows).
    fn returning_plsql_bulk(&mut self, text: &str, binds: &[Bind], into: &[Returning], held: Option<u64>) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        let Some(held) = held else { return self.returning(text, binds, into) };
        self.connection()?.execute("SAVEPOINT CB_PLSQL_RETURNING", &[]).map_err(failed)?;
        let (count, rows) = self.returning(text, binds, into)?;
        if count.max(rows.len() as u64) > held {
            self.connection()?.execute("ROLLBACK TO CB_PLSQL_RETURNING", &[]).map_err(failed)?;
        }
        Ok((count, rows))
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind], scrollable: bool, locators: &[bool]) -> Answered<()> {
        let c = self.connection()?;
        let mut builder = c.statement(text);
        for_rows_into(&mut builder, locators.to_vec());
        if scrollable {
            builder.scrollable();
        }
        let statement = builder.build().map_err(failed)?;
        let values = binds.iter().map(|b| self.bound(b)).collect::<Answered<Vec<Sent>>>()?;
        let params: Vec<&dyn ToSql> = values.iter().map(|s| s as &dyn ToSql).collect();
        let rows = statement.into_result_set(&params).map_err(failed)?;
        self.cursors.insert(cursor.to_string(), OpenCursor { at: self.current.clone(), rows });
        Ok(())
    }

    fn describe(&mut self, text: &str) -> Answered<Vec<Described>> {
        let c = self.connection()?;
        let mut statement = c.statement(text).build().map_err(failed)?;
        let columns = statement.describe_only().map_err(failed)?;
        let mut out = Vec::new();
        for (i, column) in columns.iter().enumerate() {
            let t = column.oracle_type();
            // The codes of Table 11-1 (Pro*COBOL Programmer's Guide 10.2, 11-11; the same in the
            // guides of 10.2 to 26), and the size which OCI gives: in bytes for strings and raws, and
            // 22 for a NUMBER (OCI Developer's Guide 19c, Table 8-13, OCI_ATTR_DATA_SIZE).
            let (code, size, precision, scale, national) = match *t {
                OracleType::Varchar2(n) => (1, n as i64, None, None, false),
                OracleType::Number(p, s) => (2, 22, Some(p as i64), Some(s as i64), false),
                OracleType::Long => (8, 0, None, None, false),
                OracleType::Rowid => (11, 0, None, None, false),
                OracleType::Date => (12, 0, None, None, false),
                OracleType::Raw(n) => (23, n as i64, None, None, false),
                OracleType::LongRaw => (24, 0, None, None, false),
                OracleType::Char(n) => (96, n as i64, None, None, false),
                // DBMS_SQL.DESCRIBE_COLUMNS: BINARY_FLOAT is 100 and BINARY_DOUBLE 101, with 4 and
                // 8 bytes (measured on Oracle Database Free 23.26.4).
                OracleType::BinaryFloat => (100, 4, None, None, false),
                OracleType::BinaryDouble => (101, 8, None, None, false),
                // NCHAR and NVARCHAR2 are SQLT_AFC (96) and SQLT_CHR (1) in OCI with the national
                // character set, and have their LENGTH in characters (Pro*COBOL Programmer's Guide
                // 10.2, Table 10-4 on 10-12, 10-13, Table 11-1 on 11-11): NATIONAL_CHARACTER is 2.
                OracleType::NChar(n) => (96, n as i64, None, None, true),
                OracleType::NVarchar2(n) => (1, n as i64, None, None, true),
                OracleType::IntervalYM(p) => (182, 0, Some(p as i64), Some(0), false),
                OracleType::IntervalDS(d, f) => (183, 0, Some(d as i64), Some(f as i64), false),
                // TIMESTAMP is 180 and BOOLEAN 252 (measured on Oracle Free 23.26.4); the
                // fractional precision of a TIMESTAMP is in `precision`, and the size in bytes
                // of the column, which only `col_maxlen` gives, is not told by the guides here
                // for LATEST OCI attributes.
                OracleType::Timestamp(n) => (180, 0, Some(i64::from(n)), None, false),
                OracleType::Boolean => (252, 0, None, None, false),
                // A FLOAT is a NUMBER whose scale is -127 (Table 8-13), for which SQLPRC and SQLPR2
                // give different precisions (Pro*COBOL Programmer's Guide 10.2, 11-14, Table 11-4).
                OracleType::Float(_) => {
                    return Err(Failed::Refused(format!("not supported with a database yet: DESCRIBE of the column {} of the type FLOAT, whose precision SQLPRC and SQLPR2 give differently (Pro*COBOL Programmer's Guide 10.2, 11-14)", i + 1)));
                }
                _ => {
                    return Err(Failed::Refused(format!("not supported: DESCRIBE of the column {} of the type {t}, which is not one of the internal datatypes of Table 11-1 (Pro*COBOL Programmer's Guide 10.2, 11-11; the same in the guides of 10.2 to 26)", i + 1)));
                }
            };
            let octets = national.then_some(i64::from(column.size_in_bytes()));
            out.push(Described { name: column.name().to_string(), code, size, precision, scale, nullable: column.nullable(), national, octets });
        }
        Ok(out)
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>> {
        let at = self.current.clone();
        let mut kept = Vec::new();
        let offset = |n: i64| i32::try_from(n).map_err(|_| Failed::Refused(format!("not supported: the row {n}, beyond those which OCI can number")));
        // CURRENT is RELATIVE 0 (OCI Programmer's Guide 19c, OCIStmtFetch2).
        let mode = match to {
            Scroll::Next => FetchMode::Next,
            Scroll::Prior => FetchMode::Prior,
            Scroll::First => FetchMode::First,
            Scroll::Last => FetchMode::Last,
            Scroll::Current => FetchMode::Relative(0),
            Scroll::Absolute(n) => FetchMode::Absolute(offset(n)?),
            Scroll::Relative(n) => FetchMode::Relative(offset(n)?),
        };
        let got = {
            let OpenCursor { rows, .. } = self.cursor(cursor)?;
            match rows.scroll(mode) {
                None => Ok(None),
                // Beyond the rows OCI gives OER(1403), "not all rows requested ... could be fetched"
                // (OCIStmtFetch2), which ODPI-C makes its DPI-1027.
                Some(Err(e)) if e.kind() == ErrorKind::DpiError && e.db_error().is_some_and(|d| d.message().starts_with("DPI-1027")) => Ok(None),
                Some(Err(e)) => Err(failed(e)),
                Some(Ok(row)) => {
                    let cells = row_cells(&row, 0, into, &mut kept)?;
                    Ok(Some((cells, rows.row_count().map_err(failed)?)))
                }
            }
        }?;
        self.keep_lobs(&at, kept);
        Ok(got)
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> Answered<Vec<Vec<Cell>>> {
        let at = self.current.clone();
        let mut out = Vec::new();
        let mut kept = Vec::new();
        {
            let OpenCursor { rows, .. } = self.cursor(cursor)?;
            while out.len() < n {
                match rows.next() {
                    None => break,
                    Some(row) => {
                        let row = row.map_err(failed)?;
                        out.push(row_cells(&row, out.len(), into, &mut kept)?);
                    }
                }
            }
        }
        self.keep_lobs(&at, kept);
        Ok(out)
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.cursors.remove(cursor);
        Ok(())
    }

    fn commit(&mut self) -> Answered<()> {
        self.connection()?.commit().map_err(failed)
    }

    fn rollback(&mut self) -> Answered<()> {
        self.connection()?.rollback().map_err(failed)
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.forget_cursors();
        match self.connections.remove(&self.current) {
            Some(c) => c.close().map_err(failed),
            None => Ok(()),
        }
    }

    fn last_rowid(&self) -> Option<String> {
        self.rowid.clone()
    }

    fn charset(&self) -> Option<String> {
        self.charsets.get(&self.current).filter(|_| self.connections.contains_key(&self.current)).cloned()
    }

    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        match op {
            LobOp::Forget(handle) => {
                self.lobs.remove(&handle);
                self.pending.retain(|(h, _)| *h != handle);
                Ok(LobDone::Nothing)
            }
            LobOp::Initialize(handle, kind) => {
                self.lobs.remove(&handle);
                if self.connections.contains_key(&self.current) {
                    self.create_empty(handle, kind)?;
                } else {
                    // Before the connection: the empty LOB is made when it is there.
                    self.pending.push((handle, kind));
                }
                Ok(LobDone::Nothing)
            }
            LobOp::Assign { from, to, kind } => {
                // As PL/SQL assigns a locator: a temporary LOB is copied (13-9).
                self.lob_block("BEGIN :1 := :2; END;", &[(to, kind), (from, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::CreateTemporary(handle, kind) => {
                self.lobs.remove(&handle);
                self.lob_block("BEGIN DBMS_LOB.CREATETEMPORARY(:1, TRUE); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::FreeTemporary(handle) => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.FREETEMPORARY(:1); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                // The locator is not initialized then (13-13).
                self.lobs.remove(&handle);
                Ok(LobDone::Nothing)
            }
            LobOp::Length(handle) => Ok(LobDone::Count(self.held(handle)?.size().map_err(failed)?)),
            LobOp::ChunkSize(handle) => Ok(LobDone::Count(self.held(handle)?.chunk_size().map_err(failed)? as u64)),
            LobOp::IsOpen(handle) => self.lob_flag("DBMS_LOB.ISOPEN", handle),
            LobOp::IsTemporary(handle) => self.lob_flag("DBMS_LOB.ISTEMPORARY", handle),
            LobOp::FileExists(handle) => self.lob_flag("DBMS_LOB.FILEEXISTS", handle),
            LobOp::FileName(handle) => match self.held(handle)? {
                LobRef::Bfile(f) => {
                    let (d, n) = f.directory_and_file_name().map_err(failed)?;
                    Ok(LobDone::Names(d, n))
                }
                _ => Err(Failed::Refused("DIRECTORY and FILENAME of a LOB which is not a BFILE".into())),
            },
            LobOp::Read { handle, at, amount } => {
                let kind = self.kind_of(handle)?;
                let text = matches!(kind, LobKind::Clob | LobKind::Nclob);
                // DBMS_LOB.READ gives at most 32767 bytes, a character up to 4.
                let piece: u64 = if text { 8191 } else { 32767 };
                let (mut chars, mut bytes) = (String::new(), Vec::new());
                let mut done = 0;
                while done < amount {
                    let want = piece.min(amount - done);
                    let buffer = match kind {
                        LobKind::Clob => OracleType::Varchar2(32767),
                        LobKind::Nclob => OracleType::NVarchar2(32767),
                        _ => OracleType::Raw(32767),
                    };
                    let more: [&dyn ToSql; 3] = [&(&want, &OracleType::Number(0, 0)), &(&(at + done), &OracleType::Number(0, 0)), &buffer];
                    let got = self.lob_block("BEGIN DBMS_LOB.READ(:1, :2, :3, :4); END;", &[(handle, kind)], &more, |s| {
                        let n: u64 = s.bind_value(2)?;
                        if text {
                            chars.push_str(&s.bind_value::<_, Option<String>>(4)?.unwrap_or_default());
                        } else {
                            bytes.extend(s.bind_value::<_, Option<Vec<u8>>>(4)?.unwrap_or_default());
                        }
                        Ok(n)
                    })?;
                    done += got;
                    if got < want {
                        break;
                    }
                }
                Ok(LobDone::Data(if text { LobData::Text(chars) } else { LobData::Bytes(bytes) }))
            }
            LobOp::Write { handle, at, data } => {
                let kind = self.kind_of(handle)?;
                // DBMS_LOB.WRITE takes at most 32767 bytes.
                let pieces: Vec<(u64, Box<dyn ToSql>)> = match data {
                    LobData::Text(t) => {
                        let chars: Vec<char> = t.chars().collect();
                        {
                        let t = if kind == LobKind::Nclob { OracleType::NVarchar2(32767) } else { OracleType::Varchar2(32767) };
                        chars.chunks(8191).map(|c| (c.len() as u64, Box::new(Typed(c.iter().collect::<String>(), t.clone())) as Box<dyn ToSql>)).collect()
                    }
                    }
                    LobData::Bytes(b) => b.chunks(32767).map(|c| (c.len() as u64, Box::new(c.to_vec()) as Box<dyn ToSql>)).collect(),
                };
                let mut written = 0;
                for (n, piece) in &pieces {
                    let number = |v: &u64| -> Box<dyn ToSql> { Box::new(*v) };
                    match at {
                        Some(at) => {
                            let (count, offset) = (number(n), number(&(at + written)));
                            let more: [&dyn ToSql; 3] = [count.as_ref(), offset.as_ref(), piece.as_ref()];
                            self.lob_block("BEGIN DBMS_LOB.WRITE(:1, :2, :3, :4); END;", &[(handle, kind)], &more, |_| Ok(()))?;
                        }
                        None => {
                            let count = number(n);
                            let more: [&dyn ToSql; 2] = [count.as_ref(), piece.as_ref()];
                            self.lob_block("BEGIN DBMS_LOB.WRITEAPPEND(:1, :2, :3); END;", &[(handle, kind)], &more, |_| Ok(()))?;
                        }
                    }
                    written += n;
                }
                Ok(LobDone::Count(written))
            }
            LobOp::Trim { handle, length } => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.TRIM(:1, :2); END;", &[(handle, kind)], &[&length], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Open { handle, write } => {
                let kind = self.kind_of(handle)?;
                let text = if write { "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READWRITE); END;" } else { "BEGIN DBMS_LOB.OPEN(:1, DBMS_LOB.LOB_READONLY); END;" };
                self.lob_block(text, &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Close(handle) => {
                let kind = self.kind_of(handle)?;
                self.lob_block("BEGIN DBMS_LOB.CLOSE(:1); END;", &[(handle, kind)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Append { from, to } => {
                let kind = self.kind_of(to)?;
                self.lob_block("BEGIN DBMS_LOB.APPEND(:1, :2); END;", &[(to, kind), (from, self.kind_of(from)?)], &[], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Copy { from, to, amount, from_at, to_at } | LobOp::Load { from, to, amount, from_at, to_at } => {
                let load = matches!(op, LobOp::Load { .. });
                // Up to the end of the source, without an error (13-10, 13-14).
                let left = self.held(from)?.size().map_err(failed)?.saturating_sub(from_at - 1);
                let amount = amount.min(left);
                if amount == 0 {
                    return Ok(LobDone::Nothing);
                }
                let text = if load { "BEGIN DBMS_LOB.LOADFROMFILE(:1, :2, :3, :4, :5); END;" } else { "BEGIN DBMS_LOB.COPY(:1, :2, :3, :4, :5); END;" };
                let lobs = [(to, self.kind_of(to)?), (from, self.kind_of(from)?)];
                self.lob_block(text, &lobs, &[&amount, &to_at, &from_at], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::Erase { handle, amount, at } => {
                let kind = self.kind_of(handle)?;
                let n = self.lob_block("BEGIN DBMS_LOB.ERASE(:1, :2, :3); END;", &[(handle, kind)], &[&(&amount, &OracleType::Number(0, 0)), &at], |s| s.bind_value::<_, u64>(2))?;
                Ok(LobDone::Count(n))
            }
            LobOp::FileSet { handle, directory, filename } => {
                self.lobs.remove(&handle);
                self.lob_block("BEGIN :1 := BFILENAME(:2, :3); END;", &[(handle, LobKind::Bfile)], &[&directory, &filename], |_| Ok(()))?;
                Ok(LobDone::Nothing)
            }
            LobOp::FileCloseAll => {
                self.connection()?.execute("BEGIN DBMS_LOB.FILECLOSEALL; END;", &[]).map_err(failed)?;
                Ok(LobDone::Nothing)
            }
        }
    }
}

/// A text bound as the type which it has here.
struct Typed(String, OracleType);

impl ToSql for Typed {
    fn oratype(&self, _conn: &Connection) -> oracle::Result<OracleType> {
        Ok(self.1.clone())
    }

    fn to_sql(&self, val: &mut SqlValue) -> oracle::Result<()> {
        self.0.to_sql(val)
    }
}

/// The LOB of a locator, which the database gave. A copy is another handle of the same LOB (the
/// crate adds a reference to it).
#[derive(Clone)]
enum LobRef {
    Blob(Blob),
    Clob(Clob),
    Nclob(Nclob),
    Bfile(Bfile),
}

impl LobRef {
    fn kind(&self) -> LobKind {
        match self {
            LobRef::Blob(_) => LobKind::Blob,
            LobRef::Clob(_) => LobKind::Clob,
            LobRef::Nclob(_) => LobKind::Nclob,
            LobRef::Bfile(_) => LobKind::Bfile,
        }
    }

    fn size(&self) -> oracle::Result<u64> {
        match self {
            LobRef::Blob(l) => l.size(),
            LobRef::Clob(l) => l.size(),
            LobRef::Nclob(l) => l.size(),
            LobRef::Bfile(l) => l.size(),
        }
    }

    fn chunk_size(&self) -> oracle::Result<usize> {
        match self {
            LobRef::Blob(l) => l.chunk_size(),
            LobRef::Clob(l) => l.chunk_size(),
            LobRef::Nclob(l) => l.chunk_size(),
            LobRef::Bfile(l) => l.chunk_size(),
        }
    }

    fn of_column(row: &Row, i: usize, kind: LobKind) -> Answered<Option<LobRef>> {
        let got = match kind {
            LobKind::Blob => row.get::<_, Option<Blob>>(i).map(|l| l.map(LobRef::Blob)),
            LobKind::Clob => row.get::<_, Option<Clob>>(i).map(|l| l.map(LobRef::Clob)),
            LobKind::Nclob => row.get::<_, Option<Nclob>>(i).map(|l| l.map(LobRef::Nclob)),
            LobKind::Bfile => row.get::<_, Option<Bfile>>(i).map(|l| l.map(LobRef::Bfile)),
        };
        got.map_err(failed)
    }

    /// Binds the LOB, or a NULL of its type, to the bind variable `i` (from 1).
    fn bind(statement: &mut Statement, i: usize, kind: LobKind, lob: Option<&LobRef>) -> oracle::Result<()> {
        match lob {
            Some(LobRef::Blob(l)) => statement.bind(i, l),
            Some(LobRef::Clob(l)) => statement.bind(i, l),
            Some(LobRef::Nclob(l)) => statement.bind(i, l),
            Some(LobRef::Bfile(l)) => statement.bind(i, l),
            None => statement.bind(
                i,
                &match kind {
                    LobKind::Blob => OracleType::BLOB,
                    LobKind::Clob => OracleType::CLOB,
                    LobKind::Nclob => OracleType::NCLOB,
                    LobKind::Bfile => OracleType::BFILE,
                },
            ),
        }
    }

    /// What the bind variable `i` has after a block of PL/SQL.
    fn back(statement: &Statement, i: usize, kind: LobKind) -> oracle::Result<Option<LobRef>> {
        Ok(match kind {
            LobKind::Blob => statement.bind_value::<_, Option<Blob>>(i)?.map(LobRef::Blob),
            LobKind::Clob => statement.bind_value::<_, Option<Clob>>(i)?.map(LobRef::Clob),
            LobKind::Nclob => statement.bind_value::<_, Option<Nclob>>(i)?.map(LobRef::Nclob),
            LobKind::Bfile => statement.bind_value::<_, Option<Bfile>>(i)?.map(LobRef::Bfile),
        })
    }
}

impl Oracle {
    /// Keeps the LOB, or its absence, for each handle of a row which the database gave on the
    /// connection `at`: a NULL takes the LOB away from its locator.
    fn keep_lobs(&mut self, at: &str, kept: Vec<(u64, Option<LobRef>)>) {
        for (handle, lob) in kept {
            self.pending.retain(|(h, _)| *h != handle);
            match lob {
                Some(lob) => self.lobs.insert(handle, (at.to_string(), lob)),
                None => self.lobs.remove(&handle),
            };
        }
    }

    /// Makes the empty LOB which ALLOCATE gives (Pro*COBOL Programmer's Guide 10.2, 13-5): an
    /// empty locator, which is of no table. An NCLOB is the CAST of EMPTY_CLOB(): TO_NCLOB of it
    /// makes a temporary LOB, which ISTEMPORARY would report as one (measured).
    fn create_empty(&mut self, handle: u64, kind: LobKind) -> Answered<()> {
        let text = match kind {
            LobKind::Blob => "BEGIN :1 := EMPTY_BLOB(); END;",
            LobKind::Clob => "BEGIN :1 := EMPTY_CLOB(); END;",
            LobKind::Nclob => "BEGIN :1 := CAST(EMPTY_CLOB() AS NCLOB); END;",
            LobKind::Bfile => return Err(Failed::Refused("a BFILE has no empty LOB: ALLOCATE gives it none, as the LOB FILE SET does".into())),
        };
        self.lob_block(text, &[(handle, kind)], &[], |_| Ok(()))?;
        Ok(())
    }

    /// The LOB of a locator, which must have one.
    fn held(&self, handle: u64) -> Answered<&LobRef> {
        match self.lobs.get(&handle) {
            Some((_, lob)) => Ok(lob),
            None => Err(Failed::Refused("a locator of a LOB which has none of the database".into())),
        }
    }

    fn kind_of(&self, handle: u64) -> Answered<LobKind> {
        Ok(self.held(handle)?.kind())
    }

    /// A function of DBMS_LOB which gives 1 for true.
    fn lob_flag(&mut self, function: &str, handle: u64) -> Answered<LobDone> {
        let kind = self.kind_of(handle)?;
        let text = format!("BEGIN IF {function}(:1) = 1 THEN :2 := 1; ELSE :2 := 0; END IF; END;");
        let n = self.lob_block(&text, &[(handle, kind)], &[&OracleType::Number(0, 0)], |s| s.bind_value::<_, i64>(2))?;
        Ok(LobDone::Flag(n == 1))
    }

    /// A block of PL/SQL with the LOBs of `lobs` as its first bind variables, IN OUT, and then
    /// `more`, on the connection where the first was got, or the current one. Each locator
    /// gets what its bind variable has after it; `after` takes the other values. ODPI-C binds by
    /// position in the order in which the names first appear in `text`, so they appear there in
    /// the order of the bind variables.
    fn lob_block<T>(&mut self, text: &str, lobs: &[(u64, LobKind)], more: &[&dyn ToSql], after: impl FnOnce(&Statement) -> oracle::Result<T>) -> Answered<T> {
        let at = lobs.iter().find_map(|(h, _)| self.lobs.get(h).map(|(at, _)| at.clone())).unwrap_or_else(|| self.current.clone());
        let Some(c) = self.connections.get(&at) else {
            return Err(Failed::Database { code: 1012, message: "ORA-01012: not logged on".into() });
        };
        let mut statement = c.statement(text).build().map_err(failed)?;
        for (i, (handle, kind)) in lobs.iter().enumerate() {
            LobRef::bind(&mut statement, i + 1, *kind, self.lobs.get(handle).map(|(_, l)| l)).map_err(failed)?;
        }
        for (j, value) in more.iter().enumerate() {
            statement.bind(lobs.len() + j + 1, *value).map_err(failed)?;
        }
        statement.execute(&[]).map_err(failed)?;
        let got = after(&statement).map_err(failed)?;
        let back = lobs.iter().enumerate().map(|(i, (_, kind))| LobRef::back(&statement, i + 1, *kind)).collect::<oracle::Result<Vec<_>>>().map_err(failed)?;
        drop(statement);
        for ((handle, _), lob) in lobs.iter().zip(back) {
            match lob {
                Some(lob) => self.lobs.insert(*handle, (at.clone(), lob)),
                None => self.lobs.remove(handle),
            };
        }
        Ok(got)
    }
}

/// The cases of PL/SQL of crates/cobaltite-plsql/tests/cases, run by Oracle Database: what a case
/// expects is what Oracle does, so that the interpreter, which runs the same cases, does that.
/// Cases which the interpreter refuses are not for Oracle.
#[cfg(test)]
mod plsql_cases {
    use std::fs;
    use std::path::Path;

    use cobaltite_plsql::cases::{check, read, setup, Expect};

    use super::super::interpreted::Interpreted;
    use super::*;

    /// Each case by Oracle Database; those with `database = true` by the interpreter as well,
    /// whose SQL goes to a connection of its own, after `setup` of their file made the tables.
    /// `COBALTITE_ORACLE_VERSION` is the major version of the database, 23 if not set, for the
    /// cases of another release; with `COBALTITE_ORACLE_PROBE` set, only the cases which Oracle
    /// runs are run, without the tables and the interpreter, to see what another release gives.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn cases_of_plsql_by_oracle() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let version: u16 = std::env::var("COBALTITE_ORACLE_VERSION").ok().and_then(|v| v.parse().ok()).unwrap_or(23);
        let mut db = Oracle::new(at.clone(), Some(version));
        db.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut second = Oracle::new(at, Some(version));
        second.connect("COBALTITE", "COBALTITE", None).unwrap();
        let mut interpreter = Interpreted::new(Some(Box::new(second)), version);
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-plsql/tests/cases");
        let mut files: Vec<_> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        let mut wrong = Vec::new();
        let mut count = 0;
        let probe = std::env::var("COBALTITE_ORACLE_PROBE").is_ok();
        for file in &files {
            let source = fs::read_to_string(file).unwrap();
            let (before, after) = setup(&source).unwrap();
            if !probe {
                for s in &before {
                    db.execute(s, &mut []).unwrap_or_else(|e| panic!("{}: {s}: {e:?}", file.display()));
                }
                db.commit().unwrap();
            }
            let shown = file.file_name().unwrap().to_string_lossy().to_string();
            for case in read(&source).unwrap() {
                if case.database {
                    if probe {
                        continue;
                    }
                    count += 1;
                    let mut binds = case.binds.clone();
                    let result = interpreter.execute(&case.block, &mut binds);
                    if let Err(why) = check(&case, &result, &binds) {
                        wrong.push(format!("the interpreter: {shown} / {} ({}): {why}", case.name, case.manual));
                    }
                    interpreter.rollback().unwrap();
                }
                if !case.oracle || matches!(case.expect, Expect::Refused(_)) {
                    continue;
                }
                count += 1;
                let mut binds = case.binds.clone();
                let result = db.execute(&case.block, &mut binds);
                if let Err(why) = check(&case, &result, &binds) {
                    wrong.push(format!("Oracle: {shown} / {} ({}): {why}", case.name, case.manual));
                }
                db.rollback().unwrap();
            }
            if !probe {
                for s in &after {
                    db.execute(s, &mut []).unwrap_or_else(|e| panic!("{}: {s}: {e:?}", file.display()));
                }
            }
        }
        assert!(wrong.is_empty(), "{} of {count} runs are not as the cases say:\n{}", wrong.len(), wrong.join("\n\n"));
    }

    /// CONNECT checks the major version of `kind = "oracle:V"` against that of the server, and
    /// refuses another (input.md, "A database for Pro*COBOL"): measured with Oracle AI Database
    /// 26ai Free, release 23.26, of major version 23; with `kind = "oracle"` there is no check.
    #[test]
    #[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
    fn the_version_of_kind_is_that_of_the_server() {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let e = Oracle::new(at.clone(), Some(19)).connect("COBALTITE", "COBALTITE", None).unwrap_err();
        assert!(matches!(&e, Failed::Refused(m) if m.contains(", of major version 23, but kind of [database] is \"oracle:19\"")), "{e:?}");
        Oracle::new(at.clone(), Some(23)).connect("COBALTITE", "COBALTITE", None).unwrap();
        Oracle::new(at.clone(), None).connect("COBALTITE", "COBALTITE", None).unwrap();
        // USING of the program before connect: a connect string which is nowhere is not tried.
        Oracle::new("//nowhere.invalid:1521/X".into(), Some(23)).connect("COBALTITE", "COBALTITE", Some(&at)).unwrap();
    }
}
