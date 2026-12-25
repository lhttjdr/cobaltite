//! [`Odbc`] by the driver manager of ODBC, unixODBC or that of Windows, through the functions of
//! ODBC 3 (odbc-sys). Texts go to the driver and come back as SQL_C_CHAR, in the encoding of the
//! client, which is UTF-8 on the build machines.

use std::collections::{HashMap, HashSet};
use std::ptr::null_mut;

use odbc_sys::{
    AttrOdbcVersion, CDataType, CompletionType, ConnectionAttribute, DriverConnectOption, EnvironmentAttribute, HDbc, HStmt, Handle, HandleType, Len, Nullability, ParamType,
    Pointer, SqlDataType, SqlReturn, ULen, NULL_DATA,
};

use super::{Column, ColumnKind, Diagnostic, Called, Odbc, OdbcError, Odbced, Param};

/// The parameters of a statement, which the driver reads from where they are bound.
struct Bound {
    buffers: Vec<Vec<u8>>,
    lengths: Vec<Len>,
}

struct Cursor {
    statement: HStmt,
    connection: String,
    kinds: Vec<ColumnKind>,
    _params: Bound,
}

pub struct Driver {
    environment: Handle,
    connections: HashMap<String, HDbc>,
    current: Option<String>,
    cursors: HashMap<String, Cursor>,
    /// The connections in autocommit mode.
    autocommits: HashSet<String>,
    /// The connections where a statement which changes rows or definitions ran without
    /// autocommit since the last COMMIT or ROLLBACK.
    pending: HashSet<String>,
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
        out.push(Diagnostic { state: String::from_utf8_lossy(&state[..5]).into_owned(), native, message: String::from_utf8_lossy(&message[..length]).into_owned() });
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

/// A NUL-terminated copy, whose length ODBC takes as SQL_NTS.
fn text(t: &str) -> Vec<u8> {
    let mut v = t.as_bytes().to_vec();
    v.push(0);
    v
}

const NTS: i32 = -3;

impl Driver {
    pub fn new() -> Result<Driver, String> {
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
        Ok(Driver { environment, connections: HashMap::new(), current: None, cursors: HashMap::new(), autocommits: HashSet::new(), pending: HashSet::new() })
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

    /// Binds the parameters, which stay where they are until the statement is freed.
    fn bind(statement: HStmt, params: &[Param]) -> Odbced<Bound> {
        let mut bound = Bound { buffers: Vec::with_capacity(params.len()), lengths: vec![0; params.len()] };
        for p in params {
            bound.buffers.push(p.value.as_deref().unwrap_or_default().as_bytes().to_vec());
        }
        for (i, p) in params.iter().enumerate() {
            let length = bound.buffers[i].len();
            bound.lengths[i] = if p.value.is_some() { length as Len } else { NULL_DATA };
            // A number as SQL_DECIMAL of its digits, a text as SQL_CHAR or SQL_VARCHAR.
            let (sql_type, size, digits) = match (&p.value, p.number) {
                (Some(v), true) => {
                    let whole = v.trim_start_matches(['-', '+']);
                    let all = whole.chars().filter(char::is_ascii_digit).count().max(1);
                    let scale = whole.split_once('.').map_or(0, |(_, f)| f.len());
                    (SqlDataType::DECIMAL, all as ULen, scale as i16)
                }
                (None, true) => (SqlDataType::DECIMAL, 1, 0),
                (_, false) => (if p.fixed { SqlDataType::CHAR } else { SqlDataType::VARCHAR }, length.max(1) as ULen, 0),
            };
            let buffer = bound.buffers[i].as_mut_ptr() as Pointer;
            // SAFETY: the buffer and its length stay in `bound`, which lives as long as the statement.
            let r = unsafe {
                odbc_sys::SQLBindParameter(statement, (i + 1) as u16, ParamType::Input, CDataType::Char, sql_type, size, digits, buffer, length as Len, &mut bound.lengths[i])
            };
            checked(r, HandleType::Stmt, statement.as_handle())?;
        }
        Ok(bound)
    }

    /// Executes `text` on a new statement, which the caller frees.
    fn executed(&self, text: &str, params: &[Param]) -> Odbced<(HStmt, String, Bound, Called)> {
        let (statement, connection) = self.statement()?;
        let free = || {
            // SAFETY: the handle which `statement` gave.
            let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Stmt, statement.as_handle()) };
        };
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
}

impl Odbc for Driver {
    fn connect(&mut self, name: &str, connection: &str, autocommit: bool) -> Odbced<(String, Called)> {
        let mut handle = Handle::null();
        // SAFETY: a connection handle of the environment, kept until it is disconnected.
        let r = unsafe { odbc_sys::SQLAllocHandle(HandleType::Dbc, self.environment, &mut handle) };
        if !succeeded(r) {
            return Err(OdbcError::Driver(diagnostics(HandleType::Env, self.environment)));
        }
        let dbc = handle.as_hdbc();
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
        // SAFETY: an open connection.
        let r = unsafe { odbc_sys::SQLDisconnect(dbc) };
        let done = checked(r, HandleType::Dbc, dbc.as_handle())?;
        // SAFETY: disconnected; not used again.
        let _ = unsafe { odbc_sys::SQLFreeHandle(HandleType::Dbc, dbc.as_handle()) };
        self.connections.remove(name);
        self.autocommits.remove(name);
        self.pending.remove(name);
        if self.current.as_deref() == Some(name) {
            self.current = None;
        }
        Ok(done)
    }

    fn execute(&mut self, text: &str, params: &[Param]) -> Odbced<Called> {
        let (statement, connection, _bound, mut done) = self.executed(text, params)?;
        if !self.autocommits.contains(&connection) {
            self.pending.insert(connection);
        }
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
        self.close(cursor);
        let (statement, connection, bound, done) = self.executed(text, params)?;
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
        self.cursors.insert(cursor.to_string(), Cursor { statement, connection, kinds, _params: bound });
        Ok(done)
    }

    fn fetch(&mut self, cursor: &str) -> Odbced<(Option<Vec<Column>>, Called)> {
        let Some(c) = self.cursors.get(cursor) else {
            return Err(OdbcError::Refused(format!("the cursor {cursor} is not open")));
        };
        let statement = c.statement;
        // SAFETY: an open cursor.
        let r = unsafe { odbc_sys::SQLFetch(statement) };
        let done = checked(r, HandleType::Stmt, statement.as_handle())?;
        if done.no_data {
            return Ok((None, done));
        }
        let mut row = Vec::new();
        for (i, &kind) in c.kinds.iter().enumerate() {
            let mut value: Vec<u8> = Vec::new();
            let mut null = false;
            loop {
                let mut buffer = vec![0u8; 8192];
                let mut indicator: Len = 0;
                // SAFETY: the buffer is as long as is passed.
                let r = unsafe { odbc_sys::SQLGetData(statement, (i + 1) as u16, CDataType::Char, buffer.as_mut_ptr() as Pointer, buffer.len() as Len, &mut indicator) };
                match r.0 {
                    100 => break,
                    0 | 1 => {
                        if indicator == NULL_DATA {
                            null = true;
                            break;
                        }
                        // Without the NUL at the end: the length of the indicator when it fits,
                        // also with SUCCESS_WITH_INFO of another warning; all of the buffer but
                        // the NUL when the rest comes in the next call (01004) or the length is
                        // not known.
                        let room = buffer.len() - 1;
                        let got = if (0..=room as Len).contains(&indicator) { indicator as usize } else { room };
                        value.extend_from_slice(&buffer[..got]);
                        if r.0 == 0 {
                            break;
                        }
                    }
                    _ => {
                        checked(r, HandleType::Stmt, statement.as_handle())?;
                        break;
                    }
                }
            }
            row.push(Column { value: (!null).then(|| String::from_utf8_lossy(&value).into_owned()), kind });
        }
        Ok((Some(row), done))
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
        self.pending.remove(&name);
        Ok(done)
    }

    fn pending(&self) -> Vec<String> {
        let mut names: Vec<String> = self.pending.iter().cloned().collect();
        names.sort();
        names
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        let cursors: Vec<String> = self.cursors.keys().cloned().collect();
        for c in cursors {
            self.close(&c);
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
