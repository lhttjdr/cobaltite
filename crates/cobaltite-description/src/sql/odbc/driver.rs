//! [`Odbc`] by the driver manager of ODBC, unixODBC or that of Windows, through the functions of
//! ODBC 3 (odbc-sys). Texts go to the driver and come back as SQL_C_CHAR, in the encoding of the
//! client, which is UTF-8 on the build machines.

use std::collections::{HashMap, HashSet};
use std::ptr::null_mut;

use odbc_sys::{
    AttrOdbcVersion, CDataType, CompletionType, ConnectionAttribute, DriverConnectOption, EnvironmentAttribute, FetchOrientation, FreeStmtOption, HDbc, HStmt, Handle, HandleType, InfoType, Len,
    Nullability, ParamType, Pointer, SqlDataType, SqlReturn, StatementAttribute, ULen, NULL_DATA,
};

use super::{
    numeric_precision, typed, CallText, Called, Changes, Column, ColumnKind, Concurrent, CursorColumns, Declared, Described, Diagnostic, Fitting, Gave, Given, Known, Odbc, OdbcError, Odbced, Opening, Orientation, Own, Param, Raw,
    Receiving, Routine, Scrolling, Waits, Way,
};

// SQLSetCursorName of ODBC 1.0 and later ("SQLSetCursorName", ODBC 3 reference), which odbc-sys does not
// declare; the library of the driver manager, which odbc-sys links, has it.
extern "system" {
    fn SQLSetCursorName(statement: HStmt, name: *const u8, length: i16) -> SqlReturn;
    // Of ODBC 3.0 ("SQLGetDiagField", ODBC 3 reference); odbc-sys has only the one of UTF-16, which would make an application of
    // Unicode of this one.
    fn SQLGetDiagField(kind: HandleType, handle: Handle, record: i16, identifier: i16, value: Pointer, size: i16, length: *mut i16) -> SqlReturn;
}

/// SQL_DIAG_ROW_NUMBER, an SQLLEN, and SQL_DIAG_COLUMN_NUMBER, an SQLINTEGER, of SQLGetDiagField.
const DIAG_ROW_NUMBER: i16 = -1248;
const DIAG_COLUMN_NUMBER: i16 = -1247;

/// The least size of the buffer of a parameter which comes back as characters or bytes, so that a value longer than its host
/// variable comes back whole and is cut by the rules of OpenESQL, not by the driver.
const COMING_BACK: usize = 65536;
/// That of a number, which comes as SQL_C_CHAR: more than the 38 digits of a COBOL number, a sign and a point.
const NUMBER_COMING_BACK: usize = 1024;

/// The value of a parameter which came back in `buffer` with `length`, as a column of a row has it ([`Column`]); the driver
/// puts what is longer than the buffer cut, with its whole length or SQL_NO_TOTAL ("SQLBindParameter", ODBC 3 reference),
/// which is refused.
fn came_back(receiving: Receiving, buffer: &[u8], length: Len) -> Result<Column, String> {
    let kind = match receiving {
        Receiving::Text { .. } => ColumnKind::Text,
        Receiving::Number { .. } => ColumnKind::Number,
        Receiving::Real | Receiving::Double => ColumnKind::Float,
        Receiving::Binary { .. } => ColumnKind::Binary,
    };
    if length == NULL_DATA {
        return Ok(Column { value: None, kind });
    }
    let room = if kind == ColumnKind::Binary { buffer.len() } else { buffer.len() - 1 };
    let used = usize::try_from(length).ok().filter(|n| *n <= room);
    let of_defect = || format!("the driver gave the length {length} for a parameter which came back in a buffer of {} bytes", buffer.len());
    let value = match receiving {
        // A float has a fixed length, whatever the driver says of it.
        Receiving::Real => format!("{:e}", f64::from(f32::from_ne_bytes(buffer[..4].try_into().map_err(|_| of_defect())?))),
        Receiving::Double => format!("{:e}", f64::from_ne_bytes(buffer[..8].try_into().map_err(|_| of_defect())?)),
        Receiving::Number { .. } => String::from_utf8_lossy(&buffer[..used.ok_or_else(of_defect)?]).trim().to_string(),
        Receiving::Text { .. } => String::from_utf8_lossy(&buffer[..used.ok_or_else(of_defect)?]).into_owned(),
        Receiving::Binary { .. } => buffer[..used.ok_or_else(of_defect)?].iter().map(|b| format!("{b:02X}")).collect(),
    };
    Ok(Column { value: Some(value), kind })
}

/// Gives the values of the parameters which came back as text the kind of a binary column where `own`, the columns of a first
/// result set which has one for each of them, has one: SQL_C_CHAR has each byte of a binary value as two hexadecimal digits ("SQL to C: Binary", ODBC 3
/// reference), which are not what the host variable of a binary column gets. Nothing where `own` is no such row. An error for
/// a binary value which came in another form.
fn as_columns(values: &mut [Option<Column>], own: &[ColumnKind]) -> Result<(), String> {
    if values.iter().flatten().count() != own.len() {
        return Ok(());
    }
    for (value, kind) in values.iter_mut().flatten().zip(own) {
        if *kind == ColumnKind::Binary && value.kind == ColumnKind::Text {
            if value.value.as_ref().is_some_and(|v| v.len() % 2 == 1 || !v.bytes().all(|b| b.is_ascii_hexdigit())) {
                return Err("the driver gave the binary value of a parameter in characters which are not its bytes in hexadecimal digits".into());
            }
            value.kind = ColumnKind::Binary;
        }
    }
    Ok(())
}

/// The parameters of a statement, which the driver reads from where they are bound.
struct Bound {
    buffers: Vec<Vec<u8>>,
    lengths: Vec<Len>,
}

struct Cursor {
    statement: HStmt,
    connection: String,
    /// The cursor name of ODBC which it was given.
    name: Option<String>,
    kinds: Vec<ColumnKind>,
    /// The floating point columns which come as SQL_C_DOUBLE ([`Odbc::as_doubles`]).
    doubles: Vec<usize>,
    params: Bound,
    /// What gets the values of the parameters of a call of a stored procedure ([`Odbc::open_call`]).
    receiving: Vec<Option<(Receiving, bool)>>,
    /// The kinds of the columns of its first result set, for [`as_columns`].
    first_kinds: Vec<ColumnKind>,
    /// Whether SQLMoreResults told that there is no other result set.
    at_end: bool,
    /// The row with what comes back of a call at PostgreSQL.
    own: Option<OwnRow>,
    /// The first sizes of the columns of the result set which it is on, with PostgreSQL ([`Driver::first_sizes`]).
    first: Option<FirstSizes>,
    /// Whether it was opened with a concurrency, for which the driver may have described the columns itself.
    concurrent: bool,
}

/// What [`Driver::first_sizes`] found.
#[derive(Clone, Debug)]
struct FirstSizes {
    /// The size of each column, 0 for one of a type which has a size and none declared; `None` where an attribute or a column
    /// gave an error.
    sizes: Option<Vec<u64>>,
    /// The `UnknownSizes` of the connection.
    unknown_sizes: Option<i32>,
    /// Whether the driver may have described the columns itself before.
    parses: bool,
}

/// SQL_ATTR_PGOPT_PARSE and SQL_ATTR_PGOPT_UNKNOWNSIZES of psqlODBC: `Parse` and `UnknownSizes` of the connection string
/// (pgapifunc.h of psqlODBC).
const PGOPT_PARSE: ConnectionAttribute = ConnectionAttribute(65538);
const PGOPT_UNKNOWNSIZES: ConnectionAttribute = ConnectionAttribute(65542);
/// SQL_IS_INTEGER, the length of an attribute of a driver which is an integer (SQLSetConnectAttr, ODBC 3 reference).
const IS_INTEGER: i32 = -6;

/// The row in which PostgreSQL gives the values which come back of a call ([`CallText::for_postgresql`]): the only one of its
/// result.
struct OwnRow {
    /// The column of each value which comes back, or why it is not known.
    columns: Result<Vec<usize>, String>,
    /// Of each `?` whether its value comes back.
    back: Vec<bool>,
    /// The columns which go into COMP-1 and COMP-2.
    doubles: Vec<usize>,
    /// The first row, once it is read, and how many are read; not more than two are counted.
    row: Option<Vec<Column>>,
    rows: i64,
    /// Whether it is known that there are no more than `rows`, or two are read.
    counted: bool,
}

/// A call as it goes to the server of `[database]`.
struct Sent {
    text: String,
    /// Which of its parameters have a `?` there.
    has: Vec<bool>,
    /// Where what comes back stands in the row of PostgreSQL, where a routine fits the call.
    columns: Option<Known>,
    /// Whether the row of PostgreSQL is no result set: that of a function which returns `void`, and where what comes back is
    /// discarded that of each routine which does not return a set.
    is_no_set: bool,
}

impl OwnRow {
    /// Of a call with a value which comes back, on a result with `columns`; `known` is what [`Driver::known_before`] gives.
    fn of(call: &CallText, known: Option<(Vec<usize>, usize)>, receiving: &[Option<(Receiving, bool)>], columns: &[(String, ColumnKind)]) -> Option<OwnRow> {
        let back: Vec<bool> = receiving.iter().map(Option::is_some).collect();
        if !back.contains(&true) {
            return None;
        }
        let names: Vec<String> = columns.iter().map(|(n, _)| n.clone()).collect();
        let at = match known {
            // There is no row, which is why the values are not given ([`OwnRow::give`]).
            _ if columns.is_empty() => Ok(Vec::new()),
            Some((at, count)) if count == columns.len() => Ok(at),
            _ => call.columns(&names),
        };
        let whats = receiving.iter().flatten().map(|(what, _)| *what);
        let doubles = at.iter().flatten().zip(whats).filter(|(_, what)| matches!(what, Receiving::Real | Receiving::Double)).map(|(&i, _)| i).collect();
        Some(OwnRow { columns: at, back, doubles, row: None, rows: 0, counted: false })
    }

    /// Reads what is not read yet of it, up to a second row.
    fn read(&mut self, statement: HStmt, kinds: &[ColumnKind]) -> Odbced<()> {
        while !self.counted {
            // SAFETY: a statement on a result set.
            let done = checked(unsafe { odbc_sys::SQLFetch(statement) }, HandleType::Stmt, statement.as_handle())?;
            if done.no_data {
                self.counted = true;
            } else {
                let row = if self.rows == 0 { Some(Driver::row_of(statement, kinds, &self.doubles)?) } else { None };
                self.seen(row);
            }
        }
        Ok(())
    }

    /// Another row was read, `row` when it is the first.
    fn seen(&mut self, row: Option<Vec<Column>>) {
        self.rows += 1;
        self.row = self.row.take().or(row);
        self.counted |= self.rows > 1;
    }

    /// Puts the value of each `?` into `gave`, or why they are not given: another row than that of the call, or not one row.
    fn give(self, gave: &mut Gave) {
        let columns = match self.columns {
            Ok(columns) => columns,
            Err(why) => {
                gave.not_given = Some(why);
                return;
            }
        };
        let Some(row) = self.row.filter(|_| self.rows == 1) else {
            let rows = if self.rows == 0 { "no row" } else { "more than one row" };
            gave.not_given = Some(format!("a function which gives {rows} for what comes back, which has its values only in one"));
            gave.not_one_row = true;
            return;
        };
        let mut columns = columns.into_iter();
        gave.values = self.back.iter().map(|&back| if back { columns.next().map(|i| row[i].clone()) } else { None }).collect();
    }
}

/// A statement which PREPARE prepared, with the number of the columns of its result set; of a call of a stored procedure only
/// the connection is used ([`Odbc::prepare_call`]).
struct Prepared {
    statement: HStmt,
    connection: String,
    columns: usize,
}

pub struct Driver {
    environment: Handle,
    /// The kind of `[database]`, which tells whether the server can be asked what a transaction
    /// changed (`Driver::wrote`).
    server: crate::Server,
    connections: HashMap<String, HDbc>,
    current: Option<String>,
    cursors: HashMap<String, Cursor>,
    prepared: HashMap<String, Prepared>,
    /// The connections in autocommit mode.
    autocommits: HashSet<String>,
    /// The connections where a statement ran without autocommit since the last COMMIT or
    /// ROLLBACK, with what the statements said they changed (`Odbc::changes`).
    touched: HashMap<String, Changes>,
    /// What SET OPTION set of LOGINTIME and QUERYTIME (`Odbc::wait`).
    waits: Waits,
}

/// SQL_NO_TOTAL of SQLGetData: the length of what is left is not known.
const NO_TOTAL: Len = -4;

/// How many bytes of the buffer of a call of SQLGetData which returned `r` (SQL_SUCCESS 0 or
/// SQL_SUCCESS_WITH_INFO 1) with `indicator` are data, without the NUL at the end, and whether
/// more comes in the next call. A length which fits is that of the indicator, also with
/// SUCCESS_WITH_INFO of another warning; a longer one, and SQL_NO_TOTAL with SUCCESS_WITH_INFO,
/// are data truncated (01004), which fill the buffer but its NUL and go on in the next call;
/// SQL_NO_TOTAL with SQL_SUCCESS is all of the data, up to its NUL ("SQLGetData", ODBC 3
/// reference: the driver NUL-terminates character data). Another negative length is refused.
fn got(r: i16, indicator: Len, buffer: &[u8]) -> Result<(usize, bool), String> {
    let room = buffer.len() - 1;
    match indicator {
        n if (0..=room as Len).contains(&n) => Ok((n as usize, r == 1)),
        n if n > room as Len => Ok((room, true)),
        NO_TOTAL if r == 1 => Ok((room, true)),
        NO_TOTAL => Ok((buffer[..room].iter().position(|&b| b == 0).unwrap_or(room), false)),
        n => Err(format!("the driver gave the length {n} for a column, which is neither a length, SQL_NULL_DATA nor SQL_NO_TOTAL")),
    }
}

/// As [`got`], for SQL_C_BINARY, whose data has no NUL at the end, so that all of the buffer is
/// data: a length which fits is that of the indicator; a longer one, and SQL_NO_TOTAL with
/// SUCCESS_WITH_INFO, fill the buffer and go on in the next call ("SQLGetData", ODBC 3 reference).
/// SQL_NO_TOTAL with SQL_SUCCESS, which tells neither the length nor an end, and another negative
/// length are refused.
fn got_bytes(r: i16, indicator: Len, buffer: &[u8]) -> Result<(usize, bool), String> {
    let room = buffer.len();
    match indicator {
        n if (0..=room as Len).contains(&n) => Ok((n as usize, r == 1)),
        n if n > room as Len => Ok((room, true)),
        NO_TOTAL if r == 1 => Ok((room, true)),
        n => Err(format!("the driver gave the length {n} for a binary column, which is neither a length, SQL_NULL_DATA nor SQL_NO_TOTAL with more to come")),
    }
}

fn succeeded(r: SqlReturn) -> bool {
    r.0 == SqlReturn::SUCCESS.0 || r.0 == SqlReturn::SUCCESS_WITH_INFO.0
}

/// The diagnostic records of a handle, from the first.
fn diagnostics(kind: HandleType, handle: Handle) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for record in 1..=64i16 {
        let mut state = [0u8; 6];
        let mut native = 0i32;
        let mut message = vec![0u8; 4096];
        let mut length = 0i16;
        // SAFETY: the buffers are as long as the lengths which are passed.
        let r = unsafe { odbc_sys::SQLGetDiagRec(kind, handle, record, state.as_mut_ptr(), &mut native, message.as_mut_ptr(), message.len() as i16, &mut length) };
        if !succeeded(r) {
            break;
        }
        let length = (length.max(0) as usize).min(message.len() - 1);
        // "If the handle type is not SQL_HANDLE_STMT", there are none.
        let (mut row, mut column) = (None, None);
        if kind == HandleType::Stmt {
            let (mut r, mut c, mut n) = (0 as Len, 0i32, 0i16);
            // SAFETY: each value has the type which its field has, a number, whose size is not looked at.
            unsafe {
                row = succeeded(SQLGetDiagField(kind, handle, record, DIAG_ROW_NUMBER, &mut r as *mut Len as Pointer, 0, &mut n)).then_some(r as i64);
                column = succeeded(SQLGetDiagField(kind, handle, record, DIAG_COLUMN_NUMBER, &mut c as *mut i32 as Pointer, 0, &mut n)).then_some(i64::from(c));
            }
        }
        out.push(Diagnostic { state: String::from_utf8_lossy(&state[..5]).into_owned(), native, message: String::from_utf8_lossy(&message[..length]).into_owned(), row, column });
    }
    out
}

/// What a call returned, with the records of the handle.
fn checked(r: SqlReturn, kind: HandleType, handle: Handle) -> Odbced<Called> {
    match r.0 {
        0 => Ok(Called::default()),
        1 => Ok(Called { warnings: diagnostics(kind, handle), ..Called::default() }),
        100 => Ok(Called { no_data: true, ..Called::default() }),
        -1 => Err(OdbcError::Driver(diagnostics(kind, handle))),
        other => Err(OdbcError::Refused(format!("the driver returned {other}, which is neither SQL_SUCCESS, SQL_SUCCESS_WITH_INFO, SQL_NO_DATA nor SQL_ERROR"))),
    }
}

/// Whether an attribute of SET OPTION (`what`) was taken as it is. "The SET OPTION statement is not supported by all
/// ODBC drivers" (SET OPTION, zao1742952516965 of Visual COBOL 12.0): an error, or a value which the driver changed
/// (01S02), is an error of the environment, as the driver of this machine cannot do what the program asks for.
fn taken_as_asked(r: SqlReturn, kind: HandleType, handle: Handle, what: &str) -> Odbced<()> {
    match r.0 {
        0 => Ok(()),
        other => Err(OdbcError::Environment(not_taken(other, &diagnostics(kind, handle), what))),
    }
}

/// Why an attribute of SET OPTION, for which the driver returned `code` with `records`, ends the run ([`taken_as_asked`]).
fn not_taken(code: i16, records: &[Diagnostic], what: &str) -> String {
    let why = records.first().map_or(format!("it returned {code}"), |d| format!("SQLSTATE {}, {}", d.state, d.message));
    format!(
        "the ODBC driver does not take SET OPTION {what} as it is ({why}): \"The SET OPTION statement is not supported by all ODBC drivers\" (zao1742952516965 of Visual COBOL 12.0)"
    )
}

/// The LOGINTIME of a CONNECT without SET OPTION: "The default is 10 seconds" (SET OPTION, zao1742952516965 of Visual COBOL
/// 12.0).
const LOGIN_SECONDS: u32 = 10;

/// Whether CONNECT goes on after SQL_ATTR_LOGIN_TIMEOUT, for which the driver returned `code` with `records`: with the
/// default always, as the program asked for nothing; with the `asked` seconds of SET OPTION only if it was taken.
fn login_time_set(asked: Option<u32>, code: i16, records: &[Diagnostic]) -> Odbced<()> {
    match asked {
        Some(seconds) if code != 0 => Err(OdbcError::Environment(not_taken(code, records, &format!("LOGINTIME {seconds}, SQL_ATTR_LOGIN_TIMEOUT")))),
        _ => Ok(()),
    }
}

/// A NUL-terminated copy, whose length ODBC takes as SQL_NTS.
fn text(t: &str) -> Vec<u8> {
    let mut v = t.as_bytes().to_vec();
    v.push(0);
    v
}

const NTS: i32 = -3;

impl Driver {
    pub fn new(server: crate::Server) -> Result<Driver, String> {
        let mut environment = Handle::null();
        // SAFETY: a new environment handle, which is freed in `drop`.
        unsafe {
            if !succeeded(odbc_sys::SQLAllocHandle(HandleType::Env, Handle::null(), &mut environment)) {
                return Err("the driver manager of ODBC gave no environment".into());
            }
            let r = odbc_sys::SQLSetEnvAttr(environment.as_henv(), EnvironmentAttribute::OdbcVersion, AttrOdbcVersion::Odbc3.into(), 0);
            if !succeeded(r) {
                let _ = odbc_sys::SQLFreeHandle(HandleType::Env, environment);
                return Err("the driver manager of ODBC does not take ODBC 3".into());
            }
        }
        Ok(Driver { environment, server, connections: HashMap::new(), current: None, cursors: HashMap::new(), prepared: HashMap::new(), autocommits: HashSet::new(), touched: HashMap::new(), waits: Waits::default() })
    }

    /// A statement handle of the current connection.
    fn statement(&self) -> Odbced<(HStmt, String)> {
        self.statement_at(None)
    }

    /// A statement handle of the connection of the name `at`, of the current one without it.
    fn statement_at(&self, at: Option<&str>) -> Odbced<(HStmt, String)> {
        let name = at.map(str::to_string).or_else(|| self.current.clone()).ok_or_else(|| OdbcError::Refused("no connection".into()))?;
        let Some(&dbc) = self.connections.get(&name) else {
            return Err(OdbcError::Refused(format!("no connection {name}")));
        };
        let mut handle = Handle::null();
        // SAFETY: a statement handle of an open connection, freed by the caller.
        let r = unsafe { odbc_sys::SQLAllocHandle(HandleType::Stmt, dbc.as_handle(), &mut handle) };
        if !succeeded(r) {
            return Err(OdbcError::Driver(diagnostics(HandleType::Dbc, dbc.as_handle())));
        }
        Ok((handle.as_hstmt(), name))
    }

    /// The connection of this name where the server is PostgreSQL.
    fn postgresql_at(&self, name: &str) -> Option<HDbc> {
        (self.server == crate::Server::PostgreSql).then(|| self.connections.get(name).copied()).flatten()
    }

    /// Sets the QUERYTIME of SET OPTION on a statement handle: SQL_ATTR_QUERY_TIMEOUT, the seconds to wait for the
    /// statement to execute, 0 for no limit (SQLSetStmtAttr, ODBC 3 reference), an integer attribute passed as the
    /// pointer. Nothing when the program set none.
    fn waits_for(&self, statement: HStmt) -> Odbced<()> {
        let Some(seconds) = self.waits.query else { return Ok(()) };
        // SAFETY: a statement handle; the value is an integer passed as the pointer.
        let r = unsafe { odbc_sys::SQLSetStmtAttr(statement, StatementAttribute::QueryTimeout, seconds as usize as Pointer, 0) };
        taken_as_asked(r, HandleType::Stmt, statement.as_handle(), &format!("QUERYTIME {seconds}, SQL_ATTR_QUERY_TIMEOUT"))
    }

    /// A statement ran at this connection: without autocommit it may have changed something.
    fn touch(&mut self, connection: &str) {
        if !self.autocommits.contains(connection) {
            self.touched.entry(connection.to_string()).or_insert(Changes::Maybe);
        }
    }

    /// Whether the transaction of the connection of this name wrote anything, as the server says:
    /// PostgreSQL gives a transaction its id when it first writes, which txid_current_if_assigned
    /// gives, NULL before (PostgreSQL 10 and later). `None` when the server cannot be asked, or the
    /// question failed, as in a transaction which an error aborted.
    fn wrote(&self, name: &str) -> Option<bool> {
        if self.server != crate::Server::PostgreSql {
            return None;
        }
        let dbc = *self.connections.get(name)?;
        let mut handle = Handle::null();
        // SAFETY: a statement handle of an open connection, freed before it returns; the buffer
        // is as long as is passed.
        unsafe {
            if !succeeded(odbc_sys::SQLAllocHandle(HandleType::Stmt, dbc.as_handle(), &mut handle)) {
                return None;
            }
            let statement = handle.as_hstmt();
            let t = text("SELECT CASE WHEN txid_current_if_assigned() IS NULL THEN 0 ELSE 1 END");
            let mut answer = None;
            if succeeded(odbc_sys::SQLExecDirect(statement, t.as_ptr(), NTS)) && succeeded(odbc_sys::SQLFetch(statement)) {
                let mut buffer = [0u8; 8];
                let mut indicator: Len = 0;
                let r = odbc_sys::SQLGetData(statement, 1, CDataType::Char, buffer.as_mut_ptr() as Pointer, buffer.len() as Len, &mut indicator);
                if r.0 == 0 && indicator == 1 {
                    answer = match buffer[0] {
                        b'0' => Some(false),
                        b'1' => Some(true),
                        _ => None,
                    };
                }
            }
            let _ = odbc_sys::SQLFreeHandle(HandleType::Stmt, handle);
            answer
        }
    }

    /// A 32-bit value of SQLGetInfo of the current connection.
    fn info(&self, kind: InfoType) -> Odbced<u32> {
        let name = self.current.clone().ok_or_else(|| OdbcError::Refused("no connection".into()))?;
        let dbc = self.connections[&name];
        let mut value = 0u32;
        // SAFETY: the buffer is a u32, as SQLGetInfo writes for these types.
        let r = unsafe { odbc_sys::SQLGetInfo(dbc, kind, &mut value as *mut u32 as Pointer, 4, null_mut()) };
        checked(r, HandleType::Dbc, dbc.as_handle())?;
        Ok(value)
    }

    /// Binds the parameters, which stay where they are until the statement is freed.
    fn bind(statement: HStmt, params: &[Param]) -> Odbced<Bound> {
        Driver::bind_ways(statement, params, &[])
    }

    /// As `bind`, with what gets the value of each parameter which comes back, and whether it is sent too ([`Odbc::call`]):
    /// SQL_PARAM_OUTPUT and SQL_PARAM_INPUT_OUTPUT, of the type of its host variable.
    fn bind_ways(statement: HStmt, params: &[Param], receiving: &[Option<(Receiving, bool)>]) -> Odbced<Bound> {
        let mut bound = Bound { buffers: Vec::with_capacity(params.len()), lengths: vec![0; params.len()] };
        for p in params {
            bound.buffers.push(match &p.raw {
                Some(Raw::Real(v)) => v.to_ne_bytes().to_vec(),
                Some(Raw::Double(v)) => v.to_ne_bytes().to_vec(),
                Some(Raw::Binary(b) | Raw::VarBinary(b) | Raw::LongVarBinary(b)) => b.clone(),
                None => p.value.as_deref().unwrap_or_default().as_bytes().to_vec(),
            });
        }
        for (i, p) in params.iter().enumerate() {
            let length = bound.buffers[i].len();
            bound.lengths[i] = if p.value.is_some() { length as Len } else { NULL_DATA };
            // A number as SQL_DECIMAL of its digits, a text as SQL_CHAR or SQL_VARCHAR; COMP-1, COMP-2
            // and SQL TYPE BINARY as they are (`Raw`): SQL_REAL with the column size 7 and SQL_DOUBLE
            // with 15, their precisions ("Column Size", appendix D of the ODBC 3 reference).
            let (c_type, sql_type, size, digits) = match (&p.raw, &p.value, p.number) {
                (Some(Raw::Real(_)), ..) => (CDataType::Float, SqlDataType::REAL, 7, 0),
                (Some(Raw::Double(_)), ..) => (CDataType::Double, SqlDataType::DOUBLE, 15, 0),
                (Some(Raw::Binary(_)), ..) => (CDataType::Binary, SqlDataType::EXT_BINARY, length.max(1) as ULen, 0),
                (Some(Raw::VarBinary(_)), ..) => (CDataType::Binary, SqlDataType::EXT_VAR_BINARY, length.max(1) as ULen, 0),
                (Some(Raw::LongVarBinary(_)), ..) => (CDataType::Binary, SqlDataType::EXT_LONG_VAR_BINARY, length.max(1) as ULen, 0),
                (None, Some(v), true) => {
                    let whole = v.trim_start_matches(['-', '+']);
                    let all = whole.chars().filter(char::is_ascii_digit).count().max(1);
                    let scale = whole.split_once('.').map_or(0, |(_, f)| f.len());
                    (CDataType::Char, SqlDataType::DECIMAL, all as ULen, scale as i16)
                }
                (None, None, true) => (CDataType::Char, SqlDataType::DECIMAL, 1, 0),
                (None, _, false) => (CDataType::Char, if p.fixed { SqlDataType::CHAR } else { SqlDataType::VARCHAR }, length.max(1) as ULen, 0),
            };
            let (way, c_type, sql_type, size, digits) = match receiving.get(i).copied().flatten() {
                None => (ParamType::Input, c_type, sql_type, size, digits),
                Some((what, sent)) => {
                    let (c_type, sql_type, size, digits, room) = match what {
                        Receiving::Text { size, fixed } => (CDataType::Char, if fixed { SqlDataType::CHAR } else { SqlDataType::VARCHAR }, size.max(1) as ULen, 0, (size * 4 + 1).max(COMING_BACK)),
                        Receiving::Number { digits, scale } => (CDataType::Char, SqlDataType::DECIMAL, digits.max(scale).max(1) as ULen, scale as i16, NUMBER_COMING_BACK),
                        Receiving::Real => (CDataType::Float, SqlDataType::REAL, 7, 0, 4),
                        Receiving::Double => (CDataType::Double, SqlDataType::DOUBLE, 15, 0, 8),
                        Receiving::Binary { size, fixed } => (CDataType::Binary, if fixed { SqlDataType::EXT_BINARY } else { SqlDataType::EXT_VAR_BINARY }, size.max(1) as ULen, 0, size.max(COMING_BACK)),
                    };
                    // What is sent stays at the start of the buffer.
                    let room = room.max(length + 1);
                    bound.buffers[i].resize(if matches!(what, Receiving::Real | Receiving::Double) { room.max(8) } else { room }, 0);
                    if !sent {
                        bound.lengths[i] = NULL_DATA;
                    }
                    (if sent { ParamType::InputOutput } else { ParamType::Output }, c_type, sql_type, size, digits)
                }
            };
            let room = bound.buffers[i].len();
            let buffer = bound.buffers[i].as_mut_ptr() as Pointer;
            // SAFETY: the buffer and its length stay in `bound`, which lives as long as the statement.
            let r = unsafe {
                odbc_sys::SQLBindParameter(statement, (i + 1) as u16, way, c_type, sql_type, size, digits, buffer, room as Len, &mut bound.lengths[i])
            };
            checked(r, HandleType::Stmt, statement.as_handle())?;
        }
        Ok(bound)
    }

    /// Frees the statement prepared as `name`, if there is one.
    fn free_prepared(&mut self, name: &str) {
        if let Some(p) = self.prepared.remove(name) {
            // SAFETY: not used again.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, p.statement.as_handle()) };
        }
    }

    /// What an executed statement gave besides what its call returned: the rows which it changed
    /// (SQLRowCount), or, for one with a result set, whether that gave a row; the result set is
    /// closed, which discards the rest of it.
    fn ended(statement: HStmt, mut done: Called) -> Odbced<(Called, bool)> {
        let mut count = 0i16;
        // SAFETY: an executed statement.
        let r = unsafe { odbc_sys::SQLNumResultCols(statement, &mut count) };
        checked(r, HandleType::Stmt, statement.as_handle())?;
        let mut row = false;
        if count > 0 {
            // SAFETY: an executed statement with a result set.
            let r = unsafe { odbc_sys::SQLFetch(statement) };
            row = !checked(r, HandleType::Stmt, statement.as_handle())?.no_data;
            // SAFETY: the same; its cursor is closed, which discards what is left.
            let _ = unsafe { odbc_sys::SQLFreeStmt(statement, FreeStmtOption::Close) };
        } else if !done.no_data {
            let mut rows: Len = -1;
            // SAFETY: an executed statement.
            let r = unsafe { odbc_sys::SQLRowCount(statement, &mut rows) };
            if succeeded(r) && rows >= 0 {
                done.rows = Some(rows as i64);
            }
        }
        Ok((done, row))
    }

    /// Executes `text` on a new statement, which the caller frees.
    fn executed(&self, text: &str, params: &[Param]) -> Odbced<(HStmt, String, Bound, Called)> {
        self.executed_as(text, params, None, &[])
    }

    /// As `executed`, with the attributes of the statement set as `how` asks before it runs, in the
    /// order sensitivity, cursor type, concurrency: a driver which does not take one, or takes it with
    /// another value (SQL_SUCCESS_WITH_INFO, 01S02 "Option value changed" of SQLSetStmtAttr in the
    /// ODBC 3 reference), is refused. Then the cursor name, which SQLSetCursorName gives; an error of
    /// that is the error of the statement.
    fn executed_as(&self, text: &str, params: &[Param], how: Option<&Opening>, receiving: &[Option<(Receiving, bool)>]) -> Odbced<(HStmt, String, Bound, Called)> {
        let (statement, connection) = self.statement()?;
        let free = || {
            // SAFETY: the handle which `statement` gave.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        };
        if let Err(e) = self.waits_for(statement) {
            free();
            return Err(e);
        }
        let how = how.cloned().unwrap_or_default();
        // SQL_ATTR_CURSOR_SENSITIVITY with SQL_INSENSITIVE (1) or SQL_SENSITIVE (2); SQL_ATTR_CURSOR_TYPE
        // with SQL_CURSOR_KEYSET_DRIVEN (1), SQL_CURSOR_DYNAMIC (2) or SQL_CURSOR_STATIC (3);
        // SQL_ATTR_CONCURRENCY with SQL_CONCUR_LOCK (2), SQL_CONCUR_ROWVER (3) or SQL_CONCUR_VALUES (4):
        // integer attributes passed as the pointer.
        let mut attributes = Vec::new();
        match how.sensitive {
            Some(true) => attributes.push((StatementAttribute::CursorSensitivity, 2usize, "SQL_ATTR_CURSOR_SENSITIVITY = SQL_SENSITIVE, for SENSITIVE")),
            Some(false) => attributes.push((StatementAttribute::CursorSensitivity, 1, "SQL_ATTR_CURSOR_SENSITIVITY = SQL_INSENSITIVE, for INSENSITIVE")),
            None => {}
        }
        match how.scrolling {
            Some(Scrolling::Keyset) => attributes.push((StatementAttribute::CursorType, 1, "SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_KEYSET_DRIVEN, for KEYSET")),
            Some(Scrolling::Dynamic) => attributes.push((StatementAttribute::CursorType, 2, "SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_DYNAMIC, for DYNAMIC")),
            Some(Scrolling::Static) => attributes.push((StatementAttribute::CursorType, 3, "SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_STATIC, for STATIC")),
            None => {}
        }
        match how.concurrency {
            Some(Concurrent::Lock) => attributes.push((StatementAttribute::Concurrency, 2, "SQL_ATTR_CONCURRENCY = SQL_CONCUR_LOCK, for LOCK")),
            Some(Concurrent::OptCc) => attributes.push((StatementAttribute::Concurrency, 3, "SQL_ATTR_CONCURRENCY = SQL_CONCUR_ROWVER, for OPTCC")),
            Some(Concurrent::OptCcVal) => attributes.push((StatementAttribute::Concurrency, 4, "SQL_ATTR_CONCURRENCY = SQL_CONCUR_VALUES, for OPTCCVAL")),
            None => {}
        }
        let asked = attributes.clone();
        for (attribute, value, name) in attributes {
            // SAFETY: a new statement handle; the value is an integer passed as the pointer.
            let r = unsafe { odbc_sys::SQLSetStmtAttr(statement, attribute, value as Pointer, 0) };
            if r.0 != SqlReturn::SUCCESS.0 {
                let said = diagnostics(HandleType::Stmt, statement.as_handle());
                free();
                let why = said.first().map_or(format!("it returned {}", r.0), |d| format!("SQLSTATE {}, {}", d.state, d.message));
                return Err(OdbcError::Refused(format!(
                    "a cursor which the driver is asked for {name}, as it does not take that as it is ({why}), and the pages do not say what OpenESQL does then (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0, BEHAVIOR HRDBRHSQLO08)"
                )));
            }
        }
        // Each one as it is after all are set: a driver may change one which was set before when it
        // takes a later one, without a warning (SQLSetStmtAttr, ODBC 3 reference: setting the cursor type
        // or the concurrency can change the other attributes), so that it would open another cursor than
        // asked.
        let read: Vec<Result<usize, i16>> = asked
            .iter()
            .map(|(attribute, _, _)| {
                let mut now: usize = 0;
                // SAFETY: an integer attribute, which SQLGetStmtAttr writes as a SQLULEN.
                let r = unsafe { odbc_sys::SQLGetStmtAttr(statement, *attribute, &mut now as *mut usize as Pointer, 0, null_mut()) };
                if succeeded(r) { Ok(now) } else { Err(r.0) }
            })
            .collect();
        let asked: Vec<(usize, &str)> = asked.iter().map(|(_, value, name)| (*value, *name)).collect();
        if let Err(e) = kept_as_asked(&asked, &read) {
            free();
            return Err(e);
        }
        if let Some(name) = &how.name {
            let n = self::text(name);
            // SAFETY: the name is NUL-terminated.
            let r = unsafe { SQLSetCursorName(statement, n.as_ptr(), NTS as i16) };
            if let Err(e) = checked(r, HandleType::Stmt, statement.as_handle()) {
                free();
                return Err(e);
            }
        }
        let bound = match Driver::bind_ways(statement, params, receiving) {
            Ok(b) => b,
            Err(e) => {
                free();
                return Err(e);
            }
        };
        let t = self::text(text);
        // SAFETY: the text is NUL-terminated.
        let r = unsafe { odbc_sys::SQLExecDirect(statement, t.as_ptr(), NTS) };
        match checked(r, HandleType::Stmt, statement.as_handle()) {
            Ok(done) => Ok((statement, connection, bound, done)),
            Err(e) => {
                free();
                Err(e)
            }
        }
    }

    /// The kinds of the columns of the result set of an executed statement, none when it has none.
    fn kinds_of(statement: HStmt) -> Odbced<Vec<ColumnKind>> {
        Ok(Driver::columns_of(statement)?.into_iter().map(|(_, kind)| kind).collect())
    }

    /// The names and the kinds of the columns of the result set of an executed statement, none when it has none.
    fn columns_of(statement: HStmt) -> Odbced<Vec<(String, ColumnKind)>> {
        let handle = statement.as_handle();
        let mut count = 0i16;
        // SAFETY: a prepared or executed statement.
        checked(unsafe { odbc_sys::SQLNumResultCols(statement, &mut count) }, HandleType::Stmt, handle)?;
        let mut kinds = Vec::new();
        for column in 1..=count.max(0) as u16 {
            let mut name = [0u8; 256];
            let (mut name_length, mut sql_type, mut size, mut digits, mut nullable) = (0i16, SqlDataType::UNKNOWN_TYPE, 0 as ULen, 0i16, Nullability::UNKNOWN);
            // SAFETY: the buffers are as long as is passed.
            let r = unsafe { odbc_sys::SQLDescribeCol(statement, column, name.as_mut_ptr(), name.len() as i16, &mut name_length, &mut sql_type, &mut size, &mut digits, &mut nullable) };
            checked(r, HandleType::Stmt, handle)?;
            let length = usize::try_from(name_length).unwrap_or(0).min(name.len() - 1);
            kinds.push((String::from_utf8_lossy(&name[..length]).into_owned(), ColumnKind::of_sql_type(sql_type.0)));
        }
        Ok(kinds)
    }

    /// The columns 1 to `count` of the result set of a prepared or executed statement, as SQLDescribeCol gives them.
    fn described_columns(statement: HStmt, count: usize) -> Odbced<Vec<Described>> {
        let mut columns = Vec::with_capacity(count);
        for column in 1..=count as u16 {
            let mut name = [0u8; 256];
            let (mut name_length, mut sql_type, mut size, mut digits, mut nullable) = (0i16, SqlDataType::UNKNOWN_TYPE, 0 as ULen, 0i16, Nullability::UNKNOWN);
            // SAFETY: a prepared or executed statement; the buffers are as long as is passed.
            let r = unsafe { odbc_sys::SQLDescribeCol(statement, column, name.as_mut_ptr(), name.len() as i16, &mut name_length, &mut sql_type, &mut size, &mut digits, &mut nullable) };
            checked(r, HandleType::Stmt, statement.as_handle())?;
            let length = (name_length.max(0) as usize).min(name.len());
            columns.push(Described {
                name: String::from_utf8_lossy(&name[..length]).into_owned(),
                sql_type: sql_type.0,
                size: size as u64,
                digits,
                nullable: if nullable == Nullability::NULLABLE {
                    Some(true)
                } else if nullable == Nullability::NO_NULLS {
                    Some(false)
                } else {
                    None
                },
            });
        }
        Ok(columns)
    }

    /// The size of each column of the result set of an executed statement, asked for with nothing else: psqlODBC keeps the
    /// description of a column of a table from the first question for its type or whether it can be NULL.
    fn sizes_of(statement: HStmt) -> Odbced<Vec<u64>> {
        let mut count = 0i16;
        // SAFETY: an executed statement.
        checked(unsafe { odbc_sys::SQLNumResultCols(statement, &mut count) }, HandleType::Stmt, statement.as_handle())?;
        let mut sizes = Vec::new();
        for column in 1..=count.max(0) as u16 {
            let mut size = 0 as ULen;
            // SAFETY: a null pointer for what is not asked for ("SQLDescribeCol", ODBC 3 reference).
            let r = unsafe { odbc_sys::SQLDescribeCol(statement, column, null_mut(), 0, null_mut(), null_mut(), &mut size, null_mut(), null_mut()) };
            checked(r, HandleType::Stmt, statement.as_handle())?;
            sizes.push(size as u64);
        }
        Ok(sizes)
    }

    /// An integer attribute of psqlODBC of a connection, `None` where the driver does not give it.
    fn attribute_of(connection: HDbc, attribute: ConnectionAttribute) -> Option<i32> {
        let mut value = 0i32;
        // SAFETY: the buffer is an i32, as SQL_IS_INTEGER says.
        let r = unsafe { odbc_sys::SQLGetConnectAttr(connection, attribute, &mut value as *mut i32 as Pointer, IS_INTEGER, null_mut()) };
        succeeded(r).then_some(value)
    }

    /// The first sizes of the columns of the result set which an executed statement of PostgreSQL is on, before any other
    /// SQLDescribeCol of it: with `UnknownSizes` 1 a NUMERIC without a declared precision has the size 0, and a declared one
    /// its own (`getNumericColumnSizeX` of psqlODBC), which nothing else of the driver tells apart. Nothing goes to the server.
    /// An error of the question is none of the statement; one of setting `UnknownSizes` back is, as the connection would go
    /// on with another setting.
    fn first_sizes(statement: HStmt, connection: HDbc, concurrent: bool) -> Odbced<FirstSizes> {
        let unknown_sizes = Driver::attribute_of(connection, PGOPT_UNKNOWNSIZES);
        let parses = concurrent || Driver::attribute_of(connection, PGOPT_PARSE) != Some(0);
        let none = FirstSizes { sizes: None, unknown_sizes, parses };
        let Some(before) = unknown_sizes else { return Ok(none) };
        // No way out between this and where it is set back.
        // SAFETY: an open connection; the value is an integer passed as the pointer.
        let set = unsafe { odbc_sys::SQLSetConnectAttr(connection, PGOPT_UNKNOWNSIZES, 1 as Pointer, IS_INTEGER) };
        let sizes = if succeeded(set) { Driver::sizes_of(statement).ok() } else { None };
        // SAFETY: the same.
        let back = unsafe { odbc_sys::SQLSetConnectAttr(connection, PGOPT_UNKNOWNSIZES, before as isize as Pointer, IS_INTEGER) };
        checked(back, HandleType::Dbc, connection.as_handle())?;
        Ok(FirstSizes { sizes, ..none })
    }

    /// The rows of the result set which a statement is on: 0, 1, or more. SQLRowCount tells it of some drivers, which may
    /// have read the row of the parameters already; of the others at most two rows are read.
    fn rows_of(statement: HStmt) -> Odbced<i64> {
        let mut rows: Len = -1;
        // SAFETY: an executed statement.
        let r = unsafe { odbc_sys::SQLRowCount(statement, &mut rows) };
        let told = if succeeded(r) { rows as i64 } else { -1 };
        let mut read = 0;
        while read < 2 && told < 2 {
            // SAFETY: a statement with a result set, no column of which is bound.
            if checked(unsafe { odbc_sys::SQLFetch(statement) }, HandleType::Stmt, statement.as_handle())?.no_data {
                break;
            }
            read += 1;
        }
        Ok(told.max(read))
    }

    /// The kinds of the columns of the first result with columns from the one which a statement is on, after `called` of the
    /// call of ODBC which came to it: a result without columns is the count of rows of a statement in the procedure or
    /// the batch ("SQLMoreResults", ODBC 3 reference), not a result set. No kinds, and [`Called::no_data`], after the last.
    /// The first sizes of its columns with `postgresql`, the connection there and whether the cursor has a concurrency.
    fn at_result_set(statement: HStmt, mut called: Called, postgresql: Option<(HDbc, bool)>) -> Odbced<(Vec<ColumnKind>, Option<FirstSizes>, Called)> {
        while !called.no_data {
            let first = postgresql.map(|(dbc, concurrent)| Driver::first_sizes(statement, dbc, concurrent)).transpose()?;
            let kinds = Driver::kinds_of(statement)?;
            if !kinds.is_empty() {
                return Ok((kinds, first, called));
            }
            // SAFETY: an executed statement.
            let more = checked(unsafe { odbc_sys::SQLMoreResults(statement) }, HandleType::Stmt, statement.as_handle())?;
            called.warnings.extend(more.warnings);
            called.no_data = more.no_data;
        }
        Ok((Vec::new(), None, called))
    }

    /// What a call of a stored procedure gave which a statement executed, `called` of the last call of ODBC, after the rest
    /// of its result sets; the caller frees the statement. `of_cursor`: the kinds of the columns of the first one, for a call
    /// of a cursor, whose program has read its rows; without it their rows are counted.
    fn rest_of_call(statement: HStmt, bound: &Bound, receiving: &[Option<(Receiving, bool)>], mut called: Called, of_cursor: Option<&[ColumnKind]>) -> Odbced<Gave> {
        let handle = statement.as_handle();
        let mut result_sets = Vec::new();
        let mut own = of_cursor.map(<[ColumnKind]>::to_vec);
        if !called.no_data {
            loop {
                if of_cursor.is_none() {
                    let kinds = Driver::kinds_of(statement)?;
                    if !kinds.is_empty() {
                        own.get_or_insert(kinds);
                        result_sets.push(Driver::rows_of(statement)?);
                    }
                }
                // SAFETY: an executed statement.
                let more = checked(unsafe { odbc_sys::SQLMoreResults(statement) }, HandleType::Stmt, handle)?;
                called.warnings.extend(more.warnings);
                if more.no_data {
                    break;
                }
            }
        }
        let (mut values, mut not_given) = (Vec::new(), None);
        for (i, what) in receiving.iter().enumerate() {
            values.push(match what.map(|(what, _)| came_back(what, &bound.buffers[i], bound.lengths[i])) {
                Some(Ok(value)) => Some(value),
                Some(Err(why)) => {
                    not_given.get_or_insert(why);
                    None
                }
                None => None,
            });
        }
        if not_given.is_none() {
            not_given = as_columns(&mut values, &own.unwrap_or_default()).err();
        }
        Ok(Gave { called, values, not_given, not_one_row: false, result_sets })
    }

    /// Opens a cursor as `how` asks, or as the driver has it without it; that of a call of a stored procedure (`is_call`) on
    /// its first result set, after the counts of rows of the statements of the procedure before it.
    fn opened(&mut self, cursor: &str, text: &str, params: &[Param], how: Option<&Opening>, receiving: &[Option<(Receiving, bool)>], is_call: bool) -> Odbced<Called> {
        self.close(cursor);
        let (statement, connection, bound, done) = self.executed_as(text, params, how, receiving)?;
        let concurrent = how.is_some_and(|h| h.concurrency.is_some());
        let postgresql = self.postgresql_at(&connection).map(|dbc| (dbc, concurrent));
        let first = match is_call {
            // Without a result set the call is done all the same: only the cursor has no rows.
            true => Driver::at_result_set(statement, done.clone(), postgresql).map(|(kinds, first, c)| (kinds, first, Called { no_data: done.no_data, ..c.clone() }, c.no_data)),
            false => postgresql
                .map(|(dbc, concurrent)| Driver::first_sizes(statement, dbc, concurrent))
                .transpose()
                .and_then(|first| Driver::kinds_of(statement).map(|kinds| (kinds, first, done, false))),
        };
        let (kinds, first, done, at_end) = match first {
            Ok(first) => first,
            Err(e) => {
                // SAFETY: not used again.
                let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
                return Err(e);
            }
        };
        self.touch(&connection);
        let first_kinds = kinds.clone();
        self.cursors.insert(cursor.to_string(), Cursor { statement, connection, name: how.and_then(|h| h.name.clone()), kinds, first_kinds, doubles: Vec::new(), params: bound, receiving: receiving.to_vec(), at_end, own: None, first, concurrent });
        Ok(done)
    }

    /// The row of an open cursor: the next one by SQLFetch without `orientation`, else the one which
    /// SQLFetchScroll gives for it; `None` when there is none there.
    fn fetched(&mut self, cursor: &str, orientation: Option<Orientation>) -> Odbced<(Option<Vec<Column>>, Called)> {
        let Some(c) = self.cursors.get_mut(cursor) else {
            return Err(OdbcError::Refused(format!("the cursor {cursor} is not open")));
        };
        let statement = c.statement;
        let r = match orientation {
            // SAFETY: an open cursor.
            None => unsafe { odbc_sys::SQLFetch(statement) },
            Some(o) => {
                let o = match o {
                    Orientation::Next => FetchOrientation::Next,
                    Orientation::Prior => FetchOrientation::Prior,
                    Orientation::First => FetchOrientation::First,
                    Orientation::Last => FetchOrientation::Last,
                };
                // SAFETY: an open cursor; the offset is only for ABSOLUTE and RELATIVE.
                unsafe { odbc_sys::SQLFetchScroll(statement, o, 0) }
            }
        };
        let done = checked(r, HandleType::Stmt, statement.as_handle())?;
        if done.no_data {
            if let Some(own) = &mut c.own {
                own.counted = true;
            }
            return Ok((None, done));
        }
        let row = Driver::row_of(statement, &c.kinds, &c.doubles)?;
        if let Some(own) = &mut c.own {
            own.seen((own.rows == 0).then(|| row.clone()));
        }
        Ok((Some(row), done))
    }

    /// The row which a statement is on, with columns of `kinds`; the floating point ones of `doubles` as SQL_C_DOUBLE.
    fn row_of(statement: HStmt, kinds: &[ColumnKind], doubles: &[usize]) -> Odbced<Vec<Column>> {
        let mut row = Vec::new();
        for (i, &kind) in kinds.iter().enumerate() {
            if kind == ColumnKind::Float && doubles.contains(&i) {
                let mut double = 0f64;
                let mut indicator: Len = 0;
                // SAFETY: the buffer is a f64, as SQL_C_DOUBLE writes.
                let r = unsafe { odbc_sys::SQLGetData(statement, (i + 1) as u16, CDataType::Double, &mut double as *mut f64 as Pointer, 8, &mut indicator) };
                checked(r, HandleType::Stmt, statement.as_handle())?;
                row.push(Column { value: (indicator != NULL_DATA).then(|| format!("{double:e}")), kind });
                continue;
            }
            let mut value: Vec<u8> = Vec::new();
            let mut null = false;
            // A binary column as its bytes, which SQL_C_BINARY gives with no NUL at the end.
            let binary = kind == ColumnKind::Binary;
            loop {
                let mut buffer = vec![0u8; 8192];
                let mut indicator: Len = 0;
                let c_type = if binary { CDataType::Binary } else { CDataType::Char };
                // SAFETY: the buffer is as long as is passed.
                let r = unsafe { odbc_sys::SQLGetData(statement, (i + 1) as u16, c_type, buffer.as_mut_ptr() as Pointer, buffer.len() as Len, &mut indicator) };
                match r.0 {
                    100 => break,
                    0 | 1 => {
                        if indicator == NULL_DATA {
                            null = true;
                            break;
                        }
                        let (n, more) = if binary { got_bytes(r.0, indicator, &buffer) } else { got(r.0, indicator, &buffer) }.map_err(OdbcError::Refused)?;
                        value.extend_from_slice(&buffer[..n]);
                        if !more {
                            break;
                        }
                    }
                    _ => {
                        checked(r, HandleType::Stmt, statement.as_handle())?;
                        break;
                    }
                }
            }
            let text = |v: &[u8]| if binary { v.iter().map(|b| format!("{b:02X}")).collect() } else { String::from_utf8_lossy(v).into_owned() };
            row.push(Column { value: (!null).then(|| text(&value)), kind });
        }
        Ok(row)
    }

    /// A call for the server of `[database]`, of a cursor with `is_cursor`. With `params`, those of the call, PostgreSQL is
    /// told to cast numbers to the types of the parameters: the driver gives SQL_DECIMAL as `numeric`, and PostgreSQL casts
    /// that to an integer only where it is assigned, not to find a routine ("Function Type Resolution" and "pg_cast",
    /// PostgreSQL documentation).
    ///
    /// Of several routines which fit, that which PostgreSQL chooses ([`CallText::chosen`]) is called. Beside another routine of
    /// the name all values are cast to its types, so that it is the exact match and no other one runs ([`CallText::pinned`]).
    /// Where that is not sure, the columns of the row have to tell the routine ([`Driver::known_before`]). An error is also why the call does
    /// not agree with the routine, or with none of them.
    ///
    /// `discards`: nothing is given back, so that the call need not have a host variable for what the routine gives.
    fn text_of_call(&self, call: &CallText, params: Option<&[Param]>, is_cursor: bool, discards: bool) -> Odbced<Sent> {
        if self.server != crate::Server::PostgreSql {
            return Ok(Sent { text: call.escape(), has: vec![true; call.ways.len()], columns: None, is_no_set: false });
        }
        let routines = self.routines(&call.name)?;
        let fitting: Vec<Fitting> = routines.iter().filter_map(|r| call.aligned(r).map(|at| (r, at))).collect();
        let own: Option<Vec<Own>> = params.map(|params| call.own(params));
        let chosen = call.chosen(&fitting, own.as_deref()).map(|n| &fitting[n]);
        let is_procedure = match chosen {
            Some((routine, _)) => routine.is_procedure,
            // None, or several of which only PostgreSQL finds the one: what it says is the answer.
            None => !call.has_result && if fitting.is_empty() { routines.iter().any(|r| r.is_procedure) } else { fitting.iter().any(|(r, _)| r.is_procedure) },
        };
        // The question for the types of the parameters comes before the call, which has the error.
        if let (Some((routine, at)), true) = (chosen, params.is_some() && !discards) {
            call.agrees(routine, at, is_cursor).map_err(OdbcError::Refused)?;
        }
        let given = call.given(is_procedure, chosen.map(|(routine, at)| (*routine, at.as_slice())));
        let (casts, is_sure) = chosen.map_or_else(|| (Vec::new(), false), |chosen| call.pinned(&routines, chosen, &given, own.as_deref()));
        let columns = match chosen {
            _ if discards => None,
            Some((routine, at)) if is_sure => {
                let (at, count) = call.columns_of(routine, at);
                Some(Known::Columns(at, count))
            }
            // The result of the only routine or the columns of its TABLE, for host variables which the call has as OUT: only their
            // number is compared. An INOUT or OUT parameter of it is not for an OUT at another place.
            _ if fitting.is_empty() && routines.len() < 2 && routines.iter().all(|r| r.parameters.iter().all(|p| !matches!(p.mode, 'b' | 'o'))) => None,
            _ => {
                let candidates = call.candidates(&routines, &fitting, &given, is_procedure, is_cursor);
                if let (Some(Err(why)), None, true) = (candidates.first().map(|c| &c.columns), chosen, params.is_some()) {
                    if candidates.iter().all(|c| c.columns.is_err()) {
                        return Err(OdbcError::Refused(why.clone()));
                    }
                }
                Some(Known::Among(candidates))
            }
        };
        let no_set = |r: &Routine| if discards { !r.is_set } else { r.is_void };
        let is_no_set = match chosen {
            Some((routine, _)) => no_set(routine),
            None if discards && fitting.iter().any(|(r, _)| r.is_set) && !fitting.iter().all(|(r, _)| r.is_set) => {
                return Err(OdbcError::Refused(format!("a call of {}, of which several functions fit, one which returns a set and one which does not, as which of them PostgreSQL chooses is not known before it runs, and only the rows of the first are told of with SQLCODE +1; prepare the call, and declare a cursor for it", call.name)));
            }
            None => !fitting.is_empty() && fitting.iter().all(|(r, _)| no_set(r)),
        };
        let mut has: Vec<bool> = call.ways.iter().map(|w| *w != Way::Out).collect();
        for (marker, given) in call.markers().into_iter().zip(&given) {
            if let Some(m) = marker {
                has[m] = *given == Given::Value;
            }
        }
        Ok(Sent { text: call.for_postgresql(is_procedure, &given, &casts), has, columns, is_no_set })
    }

    /// The routines which PostgreSQL has of the name as it is written in a call, in the schema which it names or in those of the
    /// search path; `pg_temp` is the schema of the temporary objects of the session. pg_proc has prokind from PostgreSQL 11 on
    /// ("pg_proc", PostgreSQL documentation), as there are procedures: before, the JSON of its row has none.
    fn routines(&self, name: &str) -> Odbced<Vec<Routine>> {
        let text = "SELECT CAST(p.oid AS TEXT), CASE WHEN pg_catalog.to_jsonb(p) ->> 'prokind' = 'p' THEN 'p' ELSE 'f' END, CAST(p.pronargdefaults AS TEXT), \
            COALESCE(CAST(p.proargmodes[a.i] AS TEXT), 'i'), COALESCE(p.proargnames[a.i], ''), \
            CASE WHEN t.typtype <> 'p' THEN pg_catalog.format_type(t.oid, -1) END, CAST(a.i AS TEXT), CAST(n.nspname AS TEXT), \
            CASE WHEN p.prorettype = CAST('pg_catalog.void' AS pg_catalog.regtype) THEN 'v' ELSE '' END, \
            CASE WHEN b.typtype NOT IN ('d', 'p') THEN pg_catalog.format_type(b.oid, -1) || COALESCE((SELECT pg_catalog.string_agg(pg_catalog.chr(10) || pg_catalog.format_type(c.castsource, -1), '') \
            FROM pg_catalog.pg_cast c WHERE c.casttarget = b.oid AND c.castcontext = 'i'), '') END, \
            CAST(t.typcategory AS TEXT), CASE WHEN t.typispreferred THEN 'p' ELSE '' END, \
            CASE WHEN r.typtype NOT IN ('c', 'd', 'p') OR r.typname = 'void' THEN CAST(p.proname AS TEXT) END, CASE WHEN p.proretset THEN 's' ELSE '' END \
            FROM pg_catalog.pg_proc p JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace \
            CROSS JOIN (SELECT pg_catalog.parse_ident(CAST(? AS TEXT)) AS parts) AS called \
            LEFT JOIN LATERAL pg_catalog.unnest(COALESCE(p.proallargtypes, CAST(p.proargtypes AS oid[]))) WITH ORDINALITY AS a(type, i) ON TRUE \
            LEFT JOIN pg_catalog.pg_type r ON r.oid = p.prorettype \
            LEFT JOIN pg_catalog.pg_type w ON w.oid = a.type \
            LEFT JOIN pg_catalog.pg_type t ON t.oid = CASE WHEN p.proargmodes[a.i] = 'v' THEN w.typelem ELSE w.oid END \
            LEFT JOIN pg_catalog.pg_type b ON b.oid = CASE WHEN t.typtype = 'd' THEN t.typbasetype ELSE t.oid END \
            WHERE CAST(p.proname AS TEXT) = parts[pg_catalog.array_length(parts, 1)] \
            AND CASE WHEN pg_catalog.array_length(parts, 1) = 1 THEN pg_catalog.pg_function_is_visible(p.oid) \
            WHEN parts[pg_catalog.array_length(parts, 1) - 1] = 'pg_temp' THEN n.oid = pg_catalog.pg_my_temp_schema() \
            ELSE CAST(n.nspname AS TEXT) = parts[pg_catalog.array_length(parts, 1) - 1] END \
            ORDER BY p.oid, a.i";
        let (statement, _, _bound, _) = self.executed(text, &[Param { value: Some(name.to_string()), number: false, fixed: false, raw: None, whole: None }])?;
        let read = || -> Odbced<Vec<Routine>> {
            let (mut routines, mut last) = (Vec::new(), None);
            loop {
                // SAFETY: an executed query.
                if checked(unsafe { odbc_sys::SQLFetch(statement) }, HandleType::Stmt, statement.as_handle())?.no_data {
                    return Ok(routines);
                }
                let row: Vec<Option<String>> = Driver::row_of(statement, &[ColumnKind::Text; 14], &[])?.into_iter().map(|c| c.value).collect();
                let of = |i: usize| row[i].clone().unwrap_or_default();
                if last.as_ref() != Some(&of(0)) {
                    last = Some(of(0));
                    // A procedure has `void` too.
                    routines.push(Routine { is_procedure: of(1) == "p", schema: of(7), is_void: of(1) != "p" && of(8) == "v", is_set: of(13) == "s", column: row[12].clone(), defaults: of(2).trim().parse().unwrap_or(0), parameters: Vec::new() });
                }
                // A routine without parameters has one row without them.
                if let (Some(_), Some(routine)) = (&row[6], routines.last_mut()) {
                    routine.parameters.push(Declared {
                        mode: of(3).chars().next().unwrap_or('i'),
                        name: of(4),
                        of_type: row[5].clone(),
                        accepts: row[9].as_ref().map(|types| types.lines().map(str::to_string).collect()),
                        category: of(10).chars().next().unwrap_or('X'),
                        is_preferred: of(11) == "p",
                    });
                }
            }
        };
        let routines = read();
        // SAFETY: not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        routines
    }

    /// The text of a call at PostgreSQL to execute, where each value which comes back stands in its row, and how many columns that has. Where only
    /// PostgreSQL finds the routine, the names of the columns tell it ([`CallText::columns_among`]). They are known once the
    /// statement is prepared with the types of its parameters, so that a call which they do not agree with never runs
    /// ("SQLDescribeCol" and "SQLNumResultCols", ODBC 3 reference: after SQLPrepare and before SQLExecute). An error of
    /// PostgreSQL is that of the call.
    ///
    /// psqlODBC prepares with the types of all parameters open, and gives them with SQLExecDirect. So the text itself has them
    /// ([`typed`]), and the routine which is described is the one which runs.
    fn known_before(&self, call: &CallText, text: String, params: &[Param], known: Option<Known>, receiving: &[Option<(Receiving, bool)>]) -> Odbced<(String, Option<(Vec<usize>, usize)>)> {
        let candidates = match known {
            None => return Ok((text, None)),
            Some(Known::Columns(at, count)) => return Ok((text, Some((at, count)))),
            Some(Known::Among(_)) if receiving.iter().all(Option::is_none) => return Ok((text, None)),
            Some(Known::Among(candidates)) => candidates,
        };
        let text = typed(&text, params);
        let (statement, _) = self.statement()?;
        let t = self::text(&text);
        let described = self.waits_for(statement).and_then(|()| {
            let _bound = Driver::bind(statement, params)?;
            // SAFETY: the text is NUL-terminated, and the parameters stay bound until the columns are read.
            let r = unsafe { odbc_sys::SQLPrepare(statement, t.as_ptr(), NTS) };
            checked(r, HandleType::Stmt, statement.as_handle())?;
            Driver::columns_of(statement)
        });
        // SAFETY: the handle which `statement` gave, not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        let names: Vec<String> = described?.into_iter().map(|(name, _)| name).collect();
        let at = call.columns_among(&candidates, &names).map_err(OdbcError::Refused)?;
        Ok((text, Some((at, names.len()))))
    }

    /// What a call at PostgreSQL gave, which a statement executed: the values which come back in its row; the caller frees the
    /// statement. A row which is no result set ([`Sent::is_no_set`]) is read, so that the routine has run.
    fn given_as_row(statement: HStmt, call: &CallText, known: Option<(Vec<usize>, usize)>, is_no_set: bool, receiving: &[Option<(Receiving, bool)>], called: Called) -> Odbced<Gave> {
        let columns = if called.no_data { Vec::new() } else { Driver::columns_of(statement)? };
        let mut gave = Gave { called, values: vec![None; receiving.len()], ..Gave::default() };
        let kinds: Vec<ColumnKind> = columns.iter().map(|(_, kind)| *kind).collect();
        match OwnRow::of(call, known, receiving, &columns) {
            None if columns.is_empty() => {}
            None if is_no_set => {
                Driver::rows_of(statement)?;
            }
            None => gave.result_sets.push(Driver::rows_of(statement)?),
            Some(mut own) => {
                if !columns.is_empty() {
                    own.read(statement, &kinds)?;
                    gave.result_sets.push(own.rows);
                }
                own.give(&mut gave);
            }
        }
        Ok(gave)
    }
}

/// The parameters which have a `?` in the text of a call ([`Driver::text_of_call`]).
fn with_a_marker(params: &[Param], has: &[bool]) -> Vec<Param> {
    params.iter().zip(has).filter(|(_, has)| **has).map(|(p, _)| p.clone()).collect()
}

impl Odbc for Driver {
    fn wait(&mut self, waits: Waits) {
        self.waits = waits;
    }

    fn connect(&mut self, name: &str, connection: &str, autocommit: bool) -> Odbced<(String, Called)> {
        let mut handle = Handle::null();
        // SAFETY: a connection handle of the environment, kept until it is disconnected.
        let r = unsafe { odbc_sys::SQLAllocHandle(HandleType::Dbc, self.environment, &mut handle) };
        if !succeeded(r) {
            return Err(OdbcError::Driver(diagnostics(HandleType::Env, self.environment)));
        }
        let dbc = handle.as_hdbc();
        // The LOGINTIME of SET OPTION, or its default: SQL_ATTR_LOGIN_TIMEOUT, set before the connection is made
        // (SQLSetConnectAttr, ODBC 3 reference), an integer attribute passed as the pointer.
        let asked = self.waits.login;
        // SAFETY: a new connection handle; the value is an integer passed as the pointer.
        let r = unsafe { odbc_sys::SQLSetConnectAttr(dbc, ConnectionAttribute::LOGIN_TIMEOUT, asked.unwrap_or(LOGIN_SECONDS) as usize as Pointer, 0) };
        if let Err(e) = login_time_set(asked, r.0, &diagnostics(HandleType::Dbc, handle)) {
            // SAFETY: not connected; the handle is not used again.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Dbc, handle) };
            return Err(e);
        }
        let input = text(connection);
        let mut output = vec![0u8; 4096];
        let mut length = 0i16;
        // SAFETY: the input is NUL-terminated and the output as long as is passed.
        let r = unsafe {
            odbc_sys::SQLDriverConnect(dbc, null_mut(), input.as_ptr(), NTS as i16, output.as_mut_ptr(), output.len() as i16, &mut length, DriverConnectOption::NoPrompt)
        };
        let done = match checked(r, HandleType::Dbc, handle) {
            Ok(done) => done,
            Err(e) => {
                // SAFETY: not connected; the handle is not used again.
                let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Dbc, handle) };
                return Err(e);
            }
        };
        // NOAUTOCOMMIT, the default, commits only when the program does; AUTOCOMMIT, TRANSACTION=AUTO
        // and ESQLVERSION=2.0 commit each statement (HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K).
        // SAFETY: SQL_AUTOCOMMIT_OFF is 0 and SQL_AUTOCOMMIT_ON 1, an integer attribute passed as
        // the pointer.
        let r = unsafe { odbc_sys::SQLSetConnectAttr(dbc, ConnectionAttribute::AUTOCOMMIT, usize::from(autocommit) as Pointer, 0) };
        if let Err(e) = checked(r, HandleType::Dbc, handle) {
            // SAFETY: connected; disconnected and freed, and not used again.
            unsafe {
                let _ = odbc_sys::SQLDisconnect(dbc);
                let _ = odbc_sys::SQLFreeHandle(HandleType::Dbc, handle);
            }
            return Err(e);
        }
        let length = (length.max(0) as usize).min(output.len() - 1);
        self.connections.insert(name.to_string(), dbc);
        if autocommit {
            self.autocommits.insert(name.to_string());
        }
        self.current = Some(name.to_string());
        Ok((String::from_utf8_lossy(&output[..length]).into_owned(), done))
    }

    fn has(&self, name: &str) -> bool {
        self.connections.contains_key(name)
    }

    fn names(&self) -> Vec<String> {
        self.connections.keys().cloned().collect()
    }

    fn current(&self) -> Option<String> {
        self.current.clone()
    }

    fn disconnect(&mut self, name: &str) -> Odbced<Called> {
        let Some(&dbc) = self.connections.get(name) else {
            return Err(OdbcError::Refused(format!("no connection {name}")));
        };
        let cursors: Vec<String> = self.cursors.iter().filter(|(_, c)| c.connection == name).map(|(k, _)| k.clone()).collect();
        for c in cursors {
            self.close(&c);
        }
        let prepared: Vec<String> = self.prepared.iter().filter(|(_, p)| p.connection == name).map(|(k, _)| k.clone()).collect();
        for p in prepared {
            self.free_prepared(&p);
        }
        // What it has not committed is rolled back first, which the caller has decided (USQ058).
        if self.touched.contains_key(name) {
            // SAFETY: an open connection.
            let r = unsafe { odbc_sys::SQLEndTran(HandleType::Dbc, dbc.as_handle(), CompletionType::Rollback) };
            checked(r, HandleType::Dbc, dbc.as_handle())?;
            self.touched.remove(name);
        }
        // SAFETY: an open connection.
        let r = unsafe { odbc_sys::SQLDisconnect(dbc) };
        let done = checked(r, HandleType::Dbc, dbc.as_handle())?;
        // SAFETY: disconnected; not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Dbc, dbc.as_handle()) };
        self.connections.remove(name);
        self.autocommits.remove(name);
        if self.current.as_deref() == Some(name) {
            self.current = None;
        }
        Ok(done)
    }

    fn execute(&mut self, text: &str, params: &[Param]) -> Odbced<Called> {
        let (statement, connection, _bound, mut done) = self.executed(text, params)?;
        self.touch(&connection);
        if !done.no_data {
            let mut rows: Len = -1;
            // SAFETY: an executed statement.
            let r = unsafe { odbc_sys::SQLRowCount(statement, &mut rows) };
            if succeeded(r) && rows >= 0 {
                done.rows = Some(rows as i64);
            }
        }
        // SAFETY: not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        Ok(done)
    }

    fn open(&mut self, cursor: &str, text: &str, params: &[Param]) -> Odbced<Called> {
        self.opened(cursor, text, params, None, &[], false)
    }

    fn call(&mut self, call: &CallText, params: &[Param], receiving: &[Option<(Receiving, bool)>]) -> Odbced<Gave> {
        self.run_call(call, params, receiving, false)
    }

    fn call_discarding(&mut self, call: &CallText) -> Odbced<Gave> {
        self.run_call(call, &[], &[], true)
    }
    fn open_call(&mut self, cursor: &str, call: &CallText, params: &[Param], receiving: &[Option<(Receiving, bool)>]) -> Odbced<Called> {
        let Sent { text, has, columns: known, .. } = self.text_of_call(call, Some(params), true, false)?;
        if self.server != crate::Server::PostgreSql {
            return self.opened(cursor, &text, params, None, receiving, true);
        }
        let sent = with_a_marker(params, &has);
        let (text, known) = self.known_before(call, text, &sent, known, receiving)?;
        let done = self.opened(cursor, &text, &sent, None, &[], true)?;
        if let Some(c) = self.cursors.get_mut(cursor) {
            // The program may read the row as the result set too, so that it is not read before.
            let columns = if c.at_end { Vec::new() } else { Driver::columns_of(c.statement)? };
            c.own = OwnRow::of(call, known, receiving, &columns);
        }
        Ok(done)
    }

    fn close_call(&mut self, cursor: &str) -> Odbced<Gave> {
        let Some(c) = self.cursors.get_mut(cursor) else {
            return Err(OdbcError::Refused(format!("the cursor {cursor} is not open")));
        };
        let gave = match c.own.take() {
            Some(mut own) => match if c.at_end { Ok(()) } else { own.read(c.statement, &c.first_kinds) } {
                Ok(()) => {
                    let mut gave = Gave { result_sets: vec![own.rows], ..Gave::default() };
                    own.give(&mut gave);
                    Ok(gave)
                }
                Err(e) => Err(e),
            },
            None => Driver::rest_of_call(c.statement, &c.params, &c.receiving, Called { no_data: c.at_end, ..Called::default() }, Some(&c.first_kinds)),
        };
        self.close(cursor);
        gave
    }

    fn next_results(&mut self, cursor: &str) -> Odbced<Called> {
        let postgresql = self.cursors.get(cursor).and_then(|c| Some((self.postgresql_at(&c.connection)?, c.concurrent)));
        let Some(c) = self.cursors.get_mut(cursor) else {
            return Err(OdbcError::Refused(format!("the cursor {cursor} is not open")));
        };
        if let Some(own) = c.own.as_mut().filter(|_| !c.at_end) {
            own.read(c.statement, &c.first_kinds)?;
        }
        // SAFETY: an open cursor.
        let done = match c.at_end {
            true => Called { no_data: true, ..Called::default() },
            false => checked(unsafe { odbc_sys::SQLMoreResults(c.statement) }, HandleType::Stmt, c.statement.as_handle())?,
        };
        let (kinds, first, done) = Driver::at_result_set(c.statement, done, postgresql)?;
        c.doubles.clear();
        c.at_end = done.no_data;
        c.kinds = kinds;
        c.first = first;
        Ok(done)
    }

    fn autocommits(&self, name: &str) -> bool {
        self.autocommits.contains(name)
    }

    fn fetch(&mut self, cursor: &str) -> Odbced<(Option<Vec<Column>>, Called)> {
        self.fetched(cursor, None)
    }

    fn as_doubles(&mut self, cursor: &str, columns: &[usize]) {
        if let Some(c) = self.cursors.get_mut(cursor) {
            c.doubles = columns.to_vec();
        }
    }

    fn open_as(&mut self, cursor: &str, text: &str, params: &[Param], how: &Opening) -> Odbced<Called> {
        self.opened(cursor, text, params, Some(how), &[], false)
    }

    fn scroll_options(&self) -> Odbced<Vec<Scrolling>> {
        // SQL_SO_KEYSET_DRIVEN (0x2), SQL_SO_DYNAMIC (0x4), SQL_SO_STATIC (0x10).
        let options = self.info(InfoType::ScrollOptions)?;
        Ok([(0x2, Scrolling::Keyset), (0x4, Scrolling::Dynamic), (0x10, Scrolling::Static)].into_iter().filter(|(bit, _)| options & bit != 0).map(|(_, s)| s).collect())
    }

    fn optimistic(&self, scrolling: Option<Scrolling>) -> Odbced<Vec<Concurrent>> {
        let kind = match scrolling {
            None => InfoType::ForwardOnlyCursorAttributes2,
            Some(Scrolling::Keyset) => InfoType::KeysetCursorAttributes2,
            Some(Scrolling::Dynamic) => InfoType::DynamicCursorAttributes2,
            Some(Scrolling::Static) => InfoType::StaticCursorAttributes2,
        };
        // SQL_CA2_OPT_ROWVER_CONCURRENCY (0x4), SQL_CA2_OPT_VALUES_CONCURRENCY (0x8).
        let attributes = self.info(kind)?;
        Ok([(0x4, Concurrent::OptCc), (0x8, Concurrent::OptCcVal)].into_iter().filter(|(bit, _)| attributes & bit != 0).map(|(_, c)| c).collect())
    }

    fn cursor_of(&self, cursor: &str) -> Option<(String, Option<String>)> {
        self.cursors.get(cursor).map(|c| (c.connection.clone(), c.name.clone()))
    }

    fn fetch_scroll(&mut self, cursor: &str, orientation: Orientation) -> Odbced<(Option<Vec<Column>>, Called)> {
        self.fetched(cursor, Some(orientation))
    }

    fn set_current(&mut self, name: &str) -> bool {
        if !self.connections.contains_key(name) {
            return false;
        }
        self.current = Some(name.to_string());
        true
    }

    fn is_open(&self, cursor: &str) -> bool {
        self.cursors.contains_key(cursor)
    }

    fn close(&mut self, cursor: &str) {
        if let Some(c) = self.cursors.remove(cursor) {
            // SAFETY: not used again.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, c.statement.as_handle()) };
        }
    }

    fn end(&mut self, commit: bool) -> Odbced<Called> {
        let name = self.current.clone().ok_or_else(|| OdbcError::Refused("no connection".into()))?;
        let dbc = self.connections[&name];
        let how = if commit { CompletionType::Commit } else { CompletionType::Rollback };
        // SAFETY: an open connection.
        let r = unsafe { odbc_sys::SQLEndTran(HandleType::Dbc, dbc.as_handle(), how) };
        let done = checked(r, HandleType::Dbc, dbc.as_handle())?;
        self.touched.remove(&name);
        Ok(done)
    }

    fn changed(&mut self) {
        if let Some(name) = self.current.clone().filter(|n| !self.autocommits.contains(n)) {
            self.touched.insert(name, Changes::Surely);
        }
    }

    fn committed(&mut self) {
        if let Some(name) = self.current.clone() {
            self.touched.remove(&name);
        }
    }

    fn changes(&self, name: &str) -> Option<Changes> {
        let said = *self.touched.get(name)?;
        match self.wrote(name) {
            Some(true) if said == Changes::Surely => Some(Changes::Surely),
            // Only queries ran: one called a function which writes, or SELECT ... FOR UPDATE
            // locked rows, which also gives the transaction its id.
            Some(true) => Some(Changes::WroteOrLocked),
            Some(false) => None,
            None => Some(said),
        }
    }

    fn prepare(&mut self, name: &str, text: &str) -> Odbced<(Called, usize)> {
        self.free_prepared(name);
        let (statement, connection) = self.statement()?;
        let failed = |e: OdbcError| {
            // SAFETY: the handle which `statement` gave, not used again.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
            Err(e)
        };
        if let Err(e) = self.waits_for(statement) {
            return failed(e);
        }
        let t = self::text(text);
        // SAFETY: the text is NUL-terminated.
        let r = unsafe { odbc_sys::SQLPrepare(statement, t.as_ptr(), NTS) };
        let done = match checked(r, HandleType::Stmt, statement.as_handle()) {
            Ok(done) => done,
            Err(e) => return failed(e),
        };
        let mut count = 0i16;
        // SAFETY: a prepared statement.
        let r = unsafe { odbc_sys::SQLNumResultCols(statement, &mut count) };
        if let Err(e) = checked(r, HandleType::Stmt, statement.as_handle()) {
            return failed(e);
        }
        let columns = count.max(0) as usize;
        self.prepared.insert(name.to_string(), Prepared { statement, connection, columns });
        Ok((done, columns))
    }

    fn prepared(&self, name: &str) -> Option<(usize, String)> {
        self.prepared.get(name).map(|p| (p.columns, p.connection.clone()))
    }

    fn prepare_call(&mut self, name: &str) -> Odbced<()> {
        self.free_prepared(name);
        let (statement, connection) = self.statement()?;
        self.prepared.insert(name.to_string(), Prepared { statement, connection, columns: 0 });
        Ok(())
    }

    fn unprepare(&mut self, name: &str) {
        self.free_prepared(name);
    }

    fn execute_prepared(&mut self, name: &str, params: &[Param]) -> Odbced<(Called, bool)> {
        let Some(p) = self.prepared.get(name) else {
            return Err(OdbcError::Refused(format!("the statement {name} is not prepared")));
        };
        let (statement, connection) = (p.statement, p.connection.clone());
        // QUERYTIME may be another than at PREPARE.
        self.waits_for(statement)?;
        // The parameters of the last EXECUTE are not those of this one.
        // SAFETY: a prepared statement.
        let _ = unsafe { odbc_sys::SQLFreeStmt(statement, FreeStmtOption::ResetParams) };
        let bound = Driver::bind(statement, params)?;
        // SAFETY: a prepared statement whose parameters are bound to `bound`, which lives until the
        // parameters are reset below.
        let r = unsafe { odbc_sys::SQLExecute(statement) };
        let ended = checked(r, HandleType::Stmt, statement.as_handle()).and_then(|done| Driver::ended(statement, done));
        // SAFETY: the same.
        let _ = unsafe { odbc_sys::SQLFreeStmt(statement, FreeStmtOption::ResetParams) };
        drop(bound);
        self.touch(&connection);
        ended
    }

    fn described(&self, name: &str) -> Odbced<Vec<Described>> {
        let Some(p) = self.prepared.get(name) else {
            return Err(OdbcError::Refused(format!("the statement {name} is not prepared")));
        };
        Driver::described_columns(p.statement, p.columns)
    }

    fn described_cursor(&self, cursor: &str) -> Odbced<CursorColumns> {
        let Some(c) = self.cursors.get(cursor) else {
            return Err(OdbcError::Refused(format!("the cursor {cursor} is not open")));
        };
        if c.at_end || c.kinds.is_empty() {
            return Ok(CursorColumns::NoResultSet);
        }
        if c.own.is_some() {
            return Ok(CursorColumns::RowOfCall);
        }
        let columns = Driver::described_columns(c.statement, c.kinds.len())?;
        let precision = |i: usize, d: &Described| {
            let size = c.first.as_ref().and_then(|f| f.sizes.as_ref()?.get(i).copied());
            let unknown_sizes = c.first.as_ref().and_then(|f| f.unknown_sizes);
            numeric_precision(self.server, d.sql_type, d.size, size, unknown_sizes, c.first.as_ref().is_none_or(|f| f.parses))
        };
        Ok(CursorColumns::Columns(columns.into_iter().enumerate().map(|(i, d)| (precision(i, &d), d)).map(|(p, d)| (d, p)).collect()))
    }

    fn described_params(&self, name: &str) -> Odbced<Vec<Described>> {
        let Some(p) = self.prepared.get(name) else {
            return Err(OdbcError::Refused(format!("the statement {name} is not prepared")));
        };
        Driver::params_of(p.statement)
    }

    fn described_params_of(&self, text: &str, at: Option<&str>) -> Odbced<Vec<Described>> {
        let (statement, _) = self.statement_at(at)?;
        let t = self::text(text);
        let described = self.waits_for(statement).and_then(|()| {
            // SAFETY: the text is NUL-terminated.
            let r = unsafe { odbc_sys::SQLPrepare(statement, t.as_ptr(), NTS) };
            checked(r, HandleType::Stmt, statement.as_handle())?;
            Driver::params_of(statement)
        });
        // SAFETY: the handle which `statement_at` gave, not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        described
    }

    fn described_params_of_call(&self, call: &CallText) -> Odbced<Vec<Described>> {
        let Sent { text, has, .. } = self.text_of_call(call, None, false, false)?;
        let mut described = self.described_params_of(&text, None)?.into_iter();
        let not_asked = Described { name: String::new(), sql_type: SqlDataType::UNKNOWN_TYPE.0, size: 0, digits: 0, nullable: None };
        Ok(has.iter().map_while(|&has| if has { described.next() } else { Some(not_asked.clone()) }).collect())
    }
}

impl Driver {
    /// A call which is no cursor ([`Odbc::call`], and with `discards` [`Odbc::call_discarding`]).
    fn run_call(&mut self, call: &CallText, params: &[Param], receiving: &[Option<(Receiving, bool)>], discards: bool) -> Odbced<Gave> {
        let Sent { text, has, columns, is_no_set } = self.text_of_call(call, Some(params), false, discards)?;
        let is_postgresql = self.server == crate::Server::PostgreSql;
        let bound_back = if is_postgresql { &[] } else { receiving };
        let sent = with_a_marker(params, &has);
        let (text, columns) = self.known_before(call, text, &sent, columns, receiving)?;
        let (statement, connection, bound, called) = self.executed_as(&text, &sent, None, bound_back)?;
        self.touch(&connection);
        let gave = match is_postgresql {
            true => Driver::given_as_row(statement, call, columns, is_no_set, receiving, called),
            false => Driver::rest_of_call(statement, &bound, receiving, called, None),
        };
        // SAFETY: not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        gave
    }

    /// The parameters of a prepared statement, as SQLNumParams and SQLDescribeParam give them.
    fn params_of(statement: HStmt) -> Odbced<Vec<Described>> {
        let mut count = 0i16;
        // SAFETY: a prepared statement.
        let r = unsafe { odbc_sys::SQLNumParams(statement, &mut count) };
        checked(r, HandleType::Stmt, statement.as_handle())?;
        let mut params = Vec::with_capacity(count.max(0) as usize);
        for param in 1..=count.max(0) as u16 {
            let (mut sql_type, mut size, mut digits, mut nullable) = (SqlDataType::UNKNOWN_TYPE, 0 as ULen, 0i16, Nullability::UNKNOWN);
            // SAFETY: a prepared statement which has `count` parameters.
            let r = unsafe { odbc_sys::SQLDescribeParam(statement, param, &mut sql_type, &mut size, &mut digits, &mut nullable) };
            checked(r, HandleType::Stmt, statement.as_handle())?;
            let nullable = if nullable == Nullability::NULLABLE {
                Some(true)
            } else if nullable == Nullability::NO_NULLS {
                Some(false)
            } else {
                None
            };
            params.push(Described { name: String::new(), sql_type: sql_type.0, size: size as u64, digits, nullable });
        }
        Ok(params)
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        let cursors: Vec<String> = self.cursors.keys().cloned().collect();
        for c in cursors {
            self.close(&c);
        }
        let prepared: Vec<String> = self.prepared.keys().cloned().collect();
        for p in prepared {
            self.free_prepared(&p);
        }
        // SAFETY: each handle once; a transaction which is open is rolled back first, as the
        // driver may refuse to disconnect with one.
        unsafe {
            for (_, dbc) in self.connections.drain() {
                let _ = odbc_sys::SQLEndTran(HandleType::Dbc, dbc.as_handle(), CompletionType::Rollback);
                let _ = odbc_sys::SQLDisconnect(dbc);
                let _ = odbc_sys::SQLFreeHandle(HandleType::Dbc, dbc.as_handle());
            }
            let _ = odbc_sys::SQLFreeHandle(HandleType::Env, self.environment);
        }
    }
}

/// The attributes of a cursor as the driver has them after all are set (`read`: the value, or what
/// SQLGetStmtAttr returned), against the values asked for with their names: one which the driver did
/// not keep is refused, as the pages do not say what OpenESQL does then.
fn kept_as_asked(asked: &[(usize, &str)], read: &[Result<usize, i16>]) -> Result<(), OdbcError> {
    for ((value, name), now) in asked.iter().zip(read) {
        let got = match now {
            Ok(n) if n == value => continue,
            Ok(n) => format!("it has {n} after the others were set"),
            Err(r) => format!("SQLGetStmtAttr returned {r}"),
        };
        return Err(OdbcError::Refused(format!(
            "a cursor which the driver is asked for {name}, as it does not keep that as it is ({got}), and the pages do not say what OpenESQL does then (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0, BEHAVIOR HRDBRHSQLO08)"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The attributes of a cursor read back after all are set (DECLARE CURSOR vrs1742952484075, BEHAVIOR
    /// HRDBRHSQLO08): all as asked open the cursor; one which the driver changed, or could not read, is
    /// refused with its name. psqlODBC changes none silently, so this is not reached through it.
    #[test]
    fn attributes_read_back_through_odbc_vrs1742952484075() {
        let asked = [(3usize, "SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_STATIC, for STATIC"), (3, "SQL_ATTR_CONCURRENCY = SQL_CONCUR_ROWVER, for OPTCC")];
        assert!(kept_as_asked(&asked, &[Ok(3), Ok(3)]).is_ok());
        assert!(kept_as_asked(&[], &[]).is_ok());
        let refused = |read: &[Result<usize, i16>]| match kept_as_asked(&asked, read) {
            Err(OdbcError::Refused(m)) => m,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            refused(&[Ok(3), Ok(1)]),
            "a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_ROWVER, for OPTCC, as it does not keep that as it is (it has 1 after the others were set), and the pages do not say what OpenESQL does then (DECLARE CURSOR vrs1742952484075 of Visual COBOL 12.0, BEHAVIOR HRDBRHSQLO08)"
        );
        assert!(refused(&[Ok(1), Ok(3)]).starts_with("a cursor which the driver is asked for SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_STATIC, for STATIC, as it does not keep that as it is (it has 1 after"));
        assert!(refused(&[Ok(3), Err(-1)]).contains("for OPTCC, as it does not keep that as it is (SQLGetStmtAttr returned -1)"));
    }

    /// The bytes of a call of SQLGetData by its return and its length ("SQLGetData" of the ODBC 3
    /// reference): a length which fits; one longer than the buffer, and SQL_NO_TOTAL with
    /// SQL_SUCCESS_WITH_INFO (01004), fill the buffer but its NUL and go on; SQL_NO_TOTAL with
    /// SQL_SUCCESS is all of the data, up to its NUL; another negative length is refused.
    /// psqlODBC gives the length of a text, so SQL_NO_TOTAL is tested here.
    #[test]
    fn lengths_of_sqlgetdata_with_sql_no_total() {
        let mut buffer = [0u8; 8];
        buffer[..3].copy_from_slice(b"abc");
        assert_eq!(got(0, 3, &buffer), Ok((3, false)));
        assert_eq!(got(1, 3, &buffer), Ok((3, true)));
        assert_eq!(got(1, 20, &buffer), Ok((7, true)));
        assert_eq!(got(1, NO_TOTAL, &buffer), Ok((7, true)));
        assert_eq!(got(0, NO_TOTAL, &buffer), Ok((3, false)));
        assert_eq!(got(0, NO_TOTAL, b"abcdefgh"), Ok((7, false)));
        assert_eq!(got(0, -7, &buffer), Err("the driver gave the length -7 for a column, which is neither a length, SQL_NULL_DATA nor SQL_NO_TOTAL".into()));
    }

    /// The same for SQL_C_BINARY, which ends with no NUL, so that all of the buffer is data; SQL_NO_TOTAL
    /// with SQL_SUCCESS tells no end and is refused. psqlODBC gives the length of a binary column, so the
    /// others are tested here.
    #[test]
    fn lengths_of_sqlgetdata_of_binary_columns() {
        let buffer = [0u8; 8];
        assert_eq!(got_bytes(0, 3, &buffer), Ok((3, false)));
        assert_eq!(got_bytes(0, 8, &buffer), Ok((8, false)));
        assert_eq!(got_bytes(1, 20, &buffer), Ok((8, true)));
        assert_eq!(got_bytes(1, NO_TOTAL, &buffer), Ok((8, true)));
        assert!(got_bytes(0, NO_TOTAL, &buffer).unwrap_err().contains("for a binary column"));
        assert!(got_bytes(0, -7, &buffer).unwrap_err().contains("the length -7"));
    }

    /// What the driver puts for a parameter which comes back (OUT, INOUT and the result; CALL, iaq1742951816041 of Visual COBOL
    /// 12.0) is the value of a column: text, a number, a floating point value, bytes, and NULL by its length; one whose length
    /// is not in the buffer is refused.
    #[test]
    fn parameters_which_come_back_through_odbc_iaq1742951816041() {
        let text = Receiving::Text { size: 4, fixed: false };
        let of = |value: Option<&str>, kind| Ok(Column { value: value.map(str::to_string), kind });
        assert_eq!(came_back(text, b"ab \0\0", 3), of(Some("ab "), ColumnKind::Text));
        assert_eq!(came_back(text, b"ab \0\0", NULL_DATA), of(None, ColumnKind::Text));
        assert_eq!(came_back(Receiving::Number { digits: 5, scale: 2 }, b"-12.50\0\0", 6), of(Some("-12.50"), ColumnKind::Number));
        assert_eq!(came_back(Receiving::Double, &0.5f64.to_ne_bytes(), 8), of(Some("5e-1"), ColumnKind::Float));
        assert_eq!(came_back(Receiving::Real, &0.5f32.to_ne_bytes(), 4), of(Some("5e-1"), ColumnKind::Float));
        assert_eq!(came_back(Receiving::Binary { size: 3, fixed: true }, &[0x61, 0xFF, 0], 3), of(Some("61FF00"), ColumnKind::Binary));
        // Longer than the buffer, or of no known length.
        for length in [5, NO_TOTAL] {
            assert_eq!(came_back(text, b"abcd\0", length), Err(format!("the driver gave the length {length} for a parameter which came back in a buffer of 5 bytes")));
        }
        // The kind of the column with its value, where the row of the call has one for each.
        let column = |v: &str, kind| Some(Column { value: Some(v.into()), kind });
        let mut values = [None, column("41FF", ColumnKind::Text), column("7", ColumnKind::Number)];
        assert_eq!(as_columns(&mut values, &[ColumnKind::Binary]), Ok(()));
        assert_eq!(values[1], column("41FF", ColumnKind::Text));
        assert_eq!(as_columns(&mut values, &[ColumnKind::Binary, ColumnKind::Number]), Ok(()));
        assert_eq!(values, [None, column("41FF", ColumnKind::Binary), column("7", ColumnKind::Number)]);
        for odd in ["41F", "\\x41"] {
            assert!(as_columns(&mut [column(odd, ColumnKind::Text)], &[ColumnKind::Binary]).unwrap_err().contains("binary value of a parameter"));
        }
    }

    /// A driver which does not take LOGINTIME or QUERYTIME of SET OPTION, or takes another value (01S02), is an error of the
    /// environment, as "The SET OPTION statement is not supported by all ODBC drivers" (zao1742952516965 of Visual COBOL 12.0).
    /// psqlODBC takes both, so it is pinned here. The default of LOGINTIME, 10 seconds, which no program asked for, does not stop
    /// CONNECT where the driver does not take it.
    #[test]
    fn set_option_not_taken_by_the_driver_zao1742952516965() {
        let record = |state: &str| Diagnostic { state: state.into(), message: "No".into(), ..Diagnostic::default() };
        let then = "): \"The SET OPTION statement is not supported by all ODBC drivers\" (zao1742952516965 of Visual COBOL 12.0)";
        let what = "QUERYTIME 5, SQL_ATTR_QUERY_TIMEOUT";
        for (code, records, why) in [(-1, vec![record("HYC00")], "SQLSTATE HYC00, No"), (1, vec![record("01S02")], "SQLSTATE 01S02, No"), (-2, Vec::new(), "it returned -2")] {
            assert_eq!(not_taken(code, &records, what), format!("the ODBC driver does not take SET OPTION {what} as it is ({why}{then}"));
        }
        assert_eq!(LOGIN_SECONDS, 10);
        for (code, records) in [(0, Vec::new()), (-1, vec![record("HYC00")]), (1, vec![record("01S02")])] {
            assert!(matches!(login_time_set(None, code, &records), Ok(())), "{code}");
        }
        assert!(matches!(login_time_set(Some(5), 0, &[]), Ok(())));
        for (code, state) in [(-1, "HYC00"), (1, "01S02")] {
            match login_time_set(Some(5), code, &[record(state)]) {
                Err(OdbcError::Environment(why)) => assert_eq!(why, format!("the ODBC driver does not take SET OPTION LOGINTIME 5, SQL_ATTR_LOGIN_TIMEOUT as it is (SQLSTATE {state}, No{then}")),
                other => panic!("{other:?}"),
            }
        }
    }
}
