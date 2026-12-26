//! [`Odbc`] by the driver manager of ODBC, unixODBC or that of Windows, through the functions of
//! ODBC 3 (odbc-sys). Texts go to the driver and come back as SQL_C_CHAR, in the encoding of the
//! client, which is UTF-8 on the build machines.

use std::collections::{HashMap, HashSet};
use std::ptr::null_mut;

use odbc_sys::{
    AttrOdbcVersion, CDataType, CompletionType, ConnectionAttribute, DriverConnectOption, EnvironmentAttribute, FetchOrientation, FreeStmtOption, HDbc, HStmt, Handle, HandleType, InfoType, Len,
    Nullability, ParamType, Pointer, SqlDataType, SqlReturn, StatementAttribute, ULen, NULL_DATA,
};

use super::{Called, Changes, Column, ColumnKind, Concurrent, Described, Diagnostic, Odbc, OdbcError, Odbced, Opening, Orientation, Param, Raw, Scrolling, Waits};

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
    _params: Bound,
}

/// A statement which PREPARE prepared, with the number of the columns of its result set.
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
        let name = self.current.clone().ok_or_else(|| OdbcError::Refused("no connection".into()))?;
        let dbc = self.connections[&name];
        let mut handle = Handle::null();
        // SAFETY: a statement handle of an open connection, freed by the caller.
        let r = unsafe { odbc_sys::SQLAllocHandle(HandleType::Stmt, dbc.as_handle(), &mut handle) };
        if !succeeded(r) {
            return Err(OdbcError::Driver(diagnostics(HandleType::Dbc, dbc.as_handle())));
        }
        Ok((handle.as_hstmt(), name))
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
            let buffer = bound.buffers[i].as_mut_ptr() as Pointer;
            // SAFETY: the buffer and its length stay in `bound`, which lives as long as the statement.
            let r = unsafe {
                odbc_sys::SQLBindParameter(statement, (i + 1) as u16, ParamType::Input, c_type, sql_type, size, digits, buffer, length as Len, &mut bound.lengths[i])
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
        self.executed_as(text, params, None)
    }

    /// As `executed`, with the attributes of the statement set as `how` asks before it runs, in the
    /// order sensitivity, cursor type, concurrency: a driver which does not take one, or takes it with
    /// another value (SQL_SUCCESS_WITH_INFO, 01S02 "Option value changed" of SQLSetStmtAttr in the
    /// ODBC 3 reference), is refused. Then the cursor name, which SQLSetCursorName gives; an error of
    /// that is the error of the statement.
    fn executed_as(&self, text: &str, params: &[Param], how: Option<&Opening>) -> Odbced<(HStmt, String, Bound, Called)> {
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
        let bound = match Driver::bind(statement, params) {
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

    /// Opens a cursor as `how` asks, or as the driver has it without it.
    fn opened(&mut self, cursor: &str, text: &str, params: &[Param], how: Option<&Opening>) -> Odbced<Called> {
        self.close(cursor);
        let (statement, connection, bound, done) = self.executed_as(text, params, how)?;
        let failed = |r: SqlReturn| -> Option<OdbcError> {
            if succeeded(r) {
                return None;
            }
            let e = OdbcError::Driver(diagnostics(HandleType::Stmt, statement.as_handle()));
            // SAFETY: not used again.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
            Some(e)
        };
        let mut count = 0i16;
        // SAFETY: an executed statement.
        if let Some(e) = failed(unsafe { odbc_sys::SQLNumResultCols(statement, &mut count) }) {
            return Err(e);
        }
        let mut kinds = Vec::new();
        for column in 1..=count.max(0) as u16 {
            let mut name = [0u8; 256];
            let (mut name_length, mut sql_type, mut size, mut digits, mut nullable) = (0i16, SqlDataType::UNKNOWN_TYPE, 0 as ULen, 0i16, Nullability::UNKNOWN);
            // SAFETY: the buffers are as long as is passed.
            let r = unsafe { odbc_sys::SQLDescribeCol(statement, column, name.as_mut_ptr(), name.len() as i16, &mut name_length, &mut sql_type, &mut size, &mut digits, &mut nullable) };
            if let Some(e) = failed(r) {
                return Err(e);
            }
            kinds.push(ColumnKind::of_sql_type(sql_type.0));
        }
        self.touch(&connection);
        self.cursors.insert(cursor.to_string(), Cursor { statement, connection, name: how.and_then(|h| h.name.clone()), kinds, doubles: Vec::new(), _params: bound });
        Ok(done)
    }

    /// The row of an open cursor: the next one by SQLFetch without `orientation`, else the one which
    /// SQLFetchScroll gives for it; `None` when there is none there.
    fn fetched(&self, cursor: &str, orientation: Option<Orientation>) -> Odbced<(Option<Vec<Column>>, Called)> {
        let Some(c) = self.cursors.get(cursor) else {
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
            return Ok((None, done));
        }
        let mut row = Vec::new();
        for (i, &kind) in c.kinds.iter().enumerate() {
            if kind == ColumnKind::Float && c.doubles.contains(&i) {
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
        Ok((Some(row), done))
    }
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
        self.opened(cursor, text, params, None)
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
        self.opened(cursor, text, params, Some(how))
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
        let statement = p.statement;
        let mut columns = Vec::with_capacity(p.columns);
        for column in 1..=p.columns as u16 {
            let mut name = [0u8; 256];
            let (mut name_length, mut sql_type, mut size, mut digits, mut nullable) = (0i16, SqlDataType::UNKNOWN_TYPE, 0 as ULen, 0i16, Nullability::UNKNOWN);
            // SAFETY: a prepared statement; the buffers are as long as is passed.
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

    fn described_params(&self, name: &str) -> Odbced<Vec<Described>> {
        let Some(p) = self.prepared.get(name) else {
            return Err(OdbcError::Refused(format!("the statement {name} is not prepared")));
        };
        let statement = p.statement;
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
