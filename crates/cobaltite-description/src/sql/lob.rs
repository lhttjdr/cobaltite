//! The LOBs of Pro*COBOL: the locators which ALLOCATE gives, what SELECT puts into them, and the
//! statements of LOBs (Pro*COBOL Programmer's Guide 10.2, chapter 13). Where the manual says
//! that something is an error but not which, the statement is not supported.

use super::*;
use cobaltite_runtime::sql::{LobAttribute, LobPiece, LobRole, LobStatement, LobVerb};
use cobaltite_rules::unspecified::Notice;

mod database;

/// A locator of a LOB or a BFILE, by its handle.
pub(super) struct Locator {
    kind: HandleKind,
    /// The LOB which it is for, if it is of an internal LOB which is initialized.
    lob: Option<usize>,
    /// Of a BFILE: the alias of its DIRECTORY and its FILENAME, if it is initialized.
    file: Option<(String, String)>,
    /// Of a BFILE: it was opened by this locator (Table 13-3, ISOPEN).
    is_open: bool,
    /// ENABLE BUFFERING, and whether something was written through the buffers since FLUSH.
    buffering: bool,
    unflushed: bool,
    /// The session of the database in which a statement gave it its LOB or file: it is for no other (13-3, 13-7).
    of: Option<SessionKey>,
    /// The session of the database in which that was written: its COMMIT needs the FLUSH (13-7).
    written_in: SessionKey,
    /// A READ by polling goes on from this offset.
    reading: Option<u64>,
    /// A WRITE by polling: where the next piece goes, what was written and what was wanted.
    writing: Option<Writing>,
    /// With a database: it has a LOB of the database, which keeps it by the handle.
    database: bool,
}

/// A session of the database: the runtime context and the name of AT (`Executing::file_session`). Each
/// context has its own connections (12-6, 12-7), and a transaction is of one session.
pub(super) type SessionKey = (Option<u64>, Option<String>);

struct Writing {
    at: u64,
    written: u64,
    wanted: u64,
}

impl Locator {
    fn new(kind: HandleKind, lob: Option<usize>) -> Locator {
        Locator { kind, lob, file: None, is_open: false, buffering: false, unflushed: false, of: None, written_in: (None, None), reading: None, writing: None, database: false }
    }
}

/// The value of an internal LOB: bytes of a BLOB, characters of a CLOB or an NCLOB.
pub(super) struct Lob {
    units: Vec<u32>,
    origin: Origin,
    /// OPEN, READ WRITE or READ ONLY (13-14).
    open: Option<bool>,
    /// The session of the database in which it was opened: its COMMIT needs the CLOSE, and its
    /// ROLLBACK discards the LOB (13-9).
    opened_in: SessionKey,
    /// FREE TEMPORARY freed it.
    freed: bool,
}

/// What a statement did to the session of the database (`Executing::session_changed`).
#[derive(Clone, Copy)]
pub(super) enum SessionChange {
    /// CONNECT began one.
    Began,
    /// COMMIT or ROLLBACK ... RELEASE ended it (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12).
    Ended,
    /// REQUEST BEGIN may have replaced it (26, 5.10).
    Maybe,
}

#[derive(Clone, PartialEq)]
enum Origin {
    /// ALLOCATE made it empty (13-5).
    Allocated,
    /// CREATE TEMPORARY (13-10).
    Temporary,
    /// A statement got it from a table: in this session of the database, before so many of its
    /// transactions ended, and whether the statement locked its row (13-3, 13-5).
    Table { session: SessionKey, ended: u64, locked: bool },
}

/// In the words of the manual.
fn kind_name(kind: HandleKind) -> &'static str {
    match kind {
        HandleKind::Blob => "BLOB",
        HandleKind::Clob => "CLOB",
        HandleKind::Nclob => "NCLOB",
        HandleKind::Bfile => "BFILE",
        HandleKind::Rowid => "ROWID",
        HandleKind::Cursor => "cursor variable",
        HandleKind::Context => "runtime context",
    }
}

/// What fills a gap in a LOB, and what ERASE writes: zero bytes or spaces (13-10, 13-12).
fn filler(kind: HandleKind) -> u32 {
    if kind == HandleKind::Blob { 0 } else { ' ' as u32 }
}

/// The units of a value: bytes for a BLOB, characters for a CLOB.
fn units_of(kind: HandleKind, value: &Value) -> Option<Vec<u32>> {
    match (kind, value) {
        (HandleKind::Blob, Value::Bytes(b)) => Some(b.iter().map(|&b| b as u32).collect()),
        (HandleKind::Blob, Value::Text(t)) => Some(t.bytes().map(|b| b as u32).collect()),
        (_, Value::Text(t)) => Some(t.chars().map(|c| c as u32).collect()),
        _ => None,
    }
}

/// A text of characters, or bytes.
fn text_of_units(units: &[u32]) -> String {
    units.iter().filter_map(|&u| char::from_u32(u)).collect()
}

fn bytes_of_units(units: &[u32]) -> Vec<u8> {
    units.iter().map(|&u| u as u8).collect()
}

/// Bytes as a value of the description: hexadecimal, two digits for each.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// Writes `units` at the offset `at` (from 1), with fillers before them if it is after the end.
fn write_at(data: &mut Vec<u32>, at: u64, units: &[u32], fill: u32) {
    let start = (at - 1) as usize;
    if data.len() < start {
        data.resize(start, fill);
    }
    let end = start + units.len();
    if data.len() < end {
        data.resize(end, fill);
    }
    data[start..end].copy_from_slice(units);
}

/// The text of ORA-22293, which Oracle Database Free 23.26.4 gives for OPEN of a LOB which is open
/// already (USQ007; measured with NLS_LANG in AMERICAN, T0380).
const LOB_OPENED: &str = "ORA-22293: LOB already opened in the same transaction";

/// The text of ORA-22289 which Oracle Database Free 23.26.4 gave for DBMS_LOB.FILECLOSEALL with no
/// BFILE open (measured with NLS_LANG in AMERICAN, T0380).
const NONE_OPEN: &str = "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file or LOB";

/// The text of ORA-22292, which the Database Error Messages give for OPEN READ WRITE of a LOB "before a
/// transaction was started" (19, 84-11; 10.2, 14-43), as Oracle Database Free 23.26.4 gave it with NLS_LANG in
/// AMERICAN (T0523).
const NO_TRANSACTION: &str = "ORA-22292: cannot open a LOB in read/write mode without a transaction";

/// The text of ORA-22994, which the Database Error Messages give when "the source offset for a LOB COPY or
/// LOB LOADFROMFILE is beyond the end of the source LOB" (19, 84-38), as Oracle Database Free 23.26.4 gave
/// it with NLS_LANG in AMERICAN (T0524).
const OFFSET_BEYOND: &str = "ORA-22994: source offset is beyond the end of the source LOB";

/// The text of ORA-21560 which Oracle Database Free 23.26.4 gave for DBMS_LOB.LOADFROMFILE and COPY of an
/// amount of 0, its third argument (measured with NLS_LANG in AMERICAN, T0380, T0481).
const NO_AMOUNT: &str = "ORA-21560: argument at position 3 is null, invalid, or out of range";

/// The texts of ORA-22294 and ORA-22920 which Oracle Database Free 23.26.4 gave for DBMS_LOB.COPY and
/// LOADFROMFILE of more than 0 into a LOB opened READ ONLY and into a row which is not locked
/// (USQ060, USQ061; measured with NLS_LANG in AMERICAN, T0508).
const READ_ONLY_WRITTEN: &str = "ORA-22294: cannot update a LOB opened in read-only mode";
const NOT_LOCKED: &str = "ORA-22920: row containing the LOB value is not locked prior to update";
/// The text of ORA-24823 which Oracle Database Free 23.26.4 gave for DBMS_LOB.COPY and LOADFROMFILE into a
/// temporary LOB opened READ ONLY (USQ062; measured with NLS_LANG in AMERICAN, T0508).
const TEMPORARY_READ_ONLY: &str = "ORA-24823: The write operation is not allowed for read-only LOB";

/// Whether a statement of Pro*COBOL, by its words (those of the query of a cursor for OPEN, of the
/// prepared text for EXECUTE), cannot lock rows: a query without FOR UPDATE, FETCH, CLOSE, the
/// statements of LOBs, ALLOCATE, FREE, CONNECT, COMMIT, ROLLBACK, SAVEPOINT, DESCRIBE and PREPARE.
/// Any other may, and the database looks at the lock of the row of a LOB when the LOB is written,
/// whichever statement of the transaction took it: measured on Oracle Database Free 23.26.4, a
/// locator got without FOR UPDATE could be written after a SELECT ... FOR UPDATE or an UPDATE of its
/// row, before or after it was got, and not after a SELECT ... FOR UPDATE of another row (T0508).
pub(super) fn cannot_lock(what: &[String]) -> bool {
    let for_update = what.windows(2).any(|p| p[0] == "FOR" && p[1] == "UPDATE");
    match what.first().map(String::as_str) {
        Some("SELECT") => !for_update,
        Some("FETCH" | "CLOSE" | "LOB" | "ALLOCATE" | "FREE" | "CONNECT" | "COMMIT" | "ROLLBACK" | "SAVEPOINT" | "DESCRIBE" | "PREPARE") => true,
        _ => false,
    }
}

/// The ending of the error ORA-`code` of the database, with its SQLSTATE as with a database
/// (`state_of_ora`).
fn oracle_ending(code: i32, message: String) -> Ending {
    Ending { code: -code, state: Some(crate::sql::database::state_of_ora(code).into()), message: Some(message), ..Ending::default() }
}

/// The most LOBs which may be open at once (13-14).
const OPEN_LOBS: usize = 32;
/// The most BFILEs: the default of SESSION_MAX_OPEN_FILES, which the database may have otherwise.
const OPEN_FILES: usize = 10;
/// The longest alias of a DIRECTORY and FILENAME (13-13).
const ALIAS: usize = 30;
const FILENAME: usize = 255;
/// Amounts and offsets are from 0 to 4 gigabytes (13-7).
const MOST: u64 = 4 * 1024 * 1024 * 1024;

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// The host variables of a handle which a statement is for: those of a table as far as FOR
    /// says, or all of it (13-6).
    pub(super) fn each_of(&self, s: &Sql<M::Place>, host: &Host<M::Place>) -> Done<Vec<Host<M::Place>>> {
        match host.occurs {
            None => Ok(vec![host.clone()]),
            Some(_) => Ok((1..=self.row_count(s, None)?).map(|i| host.occurrence(i)).collect()),
        }
    }

    /// What a new handle of ALLOCATE has: an empty LOB for a BLOB, CLOB or NCLOB, while a BFILE
    /// is initialized by FILE SET or by a statement which gets it (13-5, 13-6).
    pub(super) fn allocated(&mut self, handle: u64, kind: HandleKind) {
        match kind {
            HandleKind::Blob | HandleKind::Clob | HandleKind::Nclob => {
                // With a database it has no LOB until a statement gives it one.
                if self.lobs_on_database() {
                    self.session.locators.insert(handle, Locator::new(kind, None));
                    return;
                }
                self.session.lobs.push(Lob { units: Vec::new(), origin: Origin::Allocated, open: None, opened_in: (None, None), freed: false });
                let lob = self.session.lobs.len() - 1;
                self.session.locators.insert(handle, Locator::new(kind, Some(lob)));
            }
            HandleKind::Bfile => {
                self.session.locators.insert(handle, Locator::new(kind, None));
            }
            HandleKind::Rowid => {
                self.session.rowids.insert(handle, None);
            }
            HandleKind::Cursor | HandleKind::Context => {}
        }
    }

    /// Refuses what the manual calls an error without telling which.
    fn lob_error<T>(&self, s: &Sql<M::Place>, why: &str, pages: &str) -> Done<T> {
        wrong(format!("not supported: {}, as {why}: the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, {pages})", short(&s.text)))
    }

    /// The handle in a host variable of a LOB or a ROWID, which must have been allocated.
    fn allocated_handle(&self, s: &Sql<M::Place>, h: &Host<M::Place>, kind: HandleKind) -> Done<u64> {
        let handle = self.handle_of(h)?;
        if self.session.handles.get(&handle) != Some(&kind) {
            return wrong(format!("not supported: {}, as {} is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 13-5, E-7)", short(&s.text), h.name));
        }
        Ok(handle)
    }

    // -- the values of handles in other statements ---------------------------

    /// What the database gets for a host variable of a LOB or a ROWID: the text of a CLOB, the
    /// bytes of a BLOB in hexadecimal, `directory/filename` of a BFILE; NULL if it is not
    /// initialized. `None` for other handles.
    pub(super) fn handle_value(&self, h: &Host<M::Place>) -> Done<Option<Option<String>>> {
        let Some(kind) = h.handle else { return Ok(None) };
        let handle = self.handle_of(h)?;
        let not_allocated = || wrong(format!("{} is not allocated, so it has no value", h.name));
        match kind {
            HandleKind::Rowid => match self.session.rowids.get(&handle) {
                Some(rowid) => Ok(Some(rowid.clone())),
                None => not_allocated(),
            },
            HandleKind::Blob | HandleKind::Clob | HandleKind::Nclob | HandleKind::Bfile => {
                let Some(locator) = self.session.locators.get(&handle).filter(|l| l.kind == kind) else { return not_allocated() };
                if kind == HandleKind::Bfile {
                    return Ok(Some(locator.file.as_ref().map(|(d, f)| format!("{d}/{f}"))));
                }
                let Some(lob) = locator.lob.map(|i| &self.session.lobs[i]) else { return Ok(Some(None)) };
                if lob.freed {
                    return wrong(format!("the temporary LOB of {} was freed, so it has no value", h.name));
                }
                if locator.unflushed {
                    return wrong(format!("not supported: {} was written through the LOB Buffering Subsystem and not flushed: the manual says that a statement other than ASSIGN, READ and WRITE is an error then, but not which (Pro*COBOL Programmer's Guide 10.2, 13-7)", h.name));
                }
                Ok(Some(Some(if kind == HandleKind::Blob { hex(&bytes_of_units(&lob.units)) } else { text_of_units(&lob.units) })))
            }
            HandleKind::Cursor | HandleKind::Context => Ok(None),
        }
    }

    /// Puts what a row has into a host variable of a LOB or a ROWID, which was allocated, as a
    /// locator of what the statement got: the text of a CLOB, a text or `{ hex = ".." }` for a
    /// BLOB, `directory/filename` for a BFILE. NULL is a locator which is not initialized, and
    /// needs no indicator (13-8). Returns false if it is not of these.
    pub(super) fn put_handle_value(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, cell: &Cell) -> Done<bool> {
        let Some(kind) = h.handle.filter(|k| k.is_lob() || *k == HandleKind::Rowid) else { return Ok(false) };
        let handle = self.allocated_handle(s, h, kind)?;
        // SELECT into a locator for which buffering is enabled is an error, and so is a block of
        // PL/SQL which sets one that was written through the buffers: such a locator may only be
        // an IN parameter (13-7). That a block or procedure may set a locator at all, as an OUT
        // or IN OUT parameter, is what this rule implies.
        if let Some(locator) = self.session.locators.get(&handle) {
            let is_select = words(&s.text).first().is_some_and(|w| w == "SELECT");
            if locator.buffering && is_select || locator.unflushed {
                return self.lob_error(s, &format!("buffering is enabled for {}, which it sets", h.name), "13-7");
            }
        }
        // With a database the LOB is that which the database keeps for the handle (`Database::fetch`).
        if kind != HandleKind::Rowid && self.lobs_on_database() {
            let mut locator = Locator::new(kind, None);
            locator.database = !matches!(cell, Cell::Null);
            locator.of = locator.database.then(|| self.session_of_statement());
            self.session.locators.insert(handle, locator);
            if let Some(i) = &h.indicator {
                self.set_place(i, &Value::Number(Decimal::new(if matches!(cell, Cell::Null) { -1 } else { 0 }, 0)))?;
            }
            return Ok(true);
        }
        let value = match cell {
            Cell::Null => None,
            Cell::Value(v) => Some(v),
            Cell::Datetime(_) => unreachable!("answers with dates are refused without OpenESQL"),
            Cell::Boolean(_) => return wrong(format!("in the description of the input, {} is a locator, which true or false is not for", h.name)),
        };
        if kind == HandleKind::Rowid {
            let rowid = match value {
                None => None,
                Some(Value::Text(t)) => Some(t.clone()),
                // A ROWID which the database gave as CHAR data is ASCII (SQL Language Reference
                // 23, "ROWID Pseudocolumn").
                Some(Value::Chars(c)) => match c.ascii() {
                    Some(t) => Some(t.to_string()),
                    None => return wrong(format!("not supported: the ROWID {c:?} for {}, which is not ASCII", h.name)),
                },
                Some(_) => return wrong(format!("in the description of the input, the ROWID for {} needs a text", h.name)),
            };
            self.session.rowids.insert(handle, rowid);
        } else if kind == HandleKind::Bfile {
            let file = match value {
                None => None,
                Some(Value::Text(t)) => match t.split_once('/') {
                    Some((d, f)) => Some((d.to_string(), f.to_string())),
                    None => return wrong(format!("in the description of the input, the BFILE for {} needs a text \"directory/filename\"", h.name)),
                },
                Some(_) => return wrong(format!("in the description of the input, the BFILE for {} needs a text \"directory/filename\"", h.name)),
            };
            let mut locator = Locator::new(kind, None);
            locator.of = file.is_some().then(|| self.session_of_statement());
            locator.file = file;
            self.session.locators.insert(handle, locator);
        } else {
            let lob = match value {
                None => None,
                Some(v) => {
                    let Some(units) = units_of(kind, v) else {
                        let what = if kind == HandleKind::Blob { "a text or bytes" } else { "a text" };
                        return wrong(format!("in the description of the input, the {} for {} needs {what}", kind_name(kind), h.name));
                    };
                    // The row of a LOB which is changed must be locked, by FOR UPDATE, or by the
                    // INSERT or UPDATE whose RETURNING gives it (13-5).
                    let w = words(&s.text);
                    let locked = w.windows(2).any(|p| p[0] == "FOR" && p[1] == "UPDATE") || w.first().is_some_and(|f| f == "INSERT" || f == "UPDATE");
                    let session = self.session_of_statement();
                    let ended = self.session.transactions.get(&session).copied().unwrap_or(0);
                    self.session.lobs.push(Lob { units, origin: Origin::Table { session, ended, locked }, open: None, opened_in: (None, None), freed: false });
                    Some(self.session.lobs.len() - 1)
                }
            };
            let mut locator = Locator::new(kind, lob);
            locator.of = lob.is_some().then(|| self.session_of_statement());
            self.session.locators.insert(handle, locator);
        }
        if let Some(i) = &h.indicator {
            self.set_place(i, &Value::Number(Decimal::new(if value.is_some() { 0 } else { -1 }, 0)))?;
        }
        Ok(true)
    }

    /// Before COMMIT, or a data definition statement, which commits: all LOBs of the session must be
    /// closed, and what was written through the buffers flushed (13-7, 13-9). Those of another
    /// connection or runtime context are of another transaction.
    pub(super) fn before_commit(&self, s: &Sql<M::Place>) -> Done<()> {
        if self.lob_is_open() {
            return self.lob_error(s, "a LOB is open", "13-9");
        }
        if self.session.locators.values().any(|l| l.unflushed && l.written_in == self.session_of_statement()) {
            return self.lob_error(s, "a LOB was written through the LOB Buffering Subsystem and not flushed", "13-7");
        }
        Ok(())
    }

    /// Whether a LOB is open in the session of the statement (13-9).
    pub(super) fn lob_is_open(&self) -> bool {
        let session = self.session_of_statement();
        self.session.lobs.iter().any(|l| l.open.is_some() && l.opened_in == session)
    }

    /// After a transaction of a session ended: the locators of LOBs of tables got in it are no more
    /// for them (13-3), and ROLLBACK discards the LOBs which are open in it (13-9).
    pub(super) fn transaction_ended(&mut self, database: Option<String>, rolls_back: bool) {
        let key = self.file_session(database);
        self.session.locks_maybe.remove(&key);
        if rolls_back {
            for lob in self.session.lobs.iter_mut().filter(|l| l.opened_in == key) {
                lob.open = None;
            }
        }
        *self.session.transactions.entry(key).or_default() += 1;
    }

    /// A statement of the session of the statement may have locked rows (T0508; `copied_into`).
    pub(super) fn lock_may_be_held(&mut self) {
        let key = self.session_of_statement();
        self.session.locks_maybe.insert(key);
    }

    /// The session of the database of the statement: that of its runtime context and of AT.
    fn file_session(&self, database: Option<String>) -> SessionKey {
        // AT takes a name in upper and lower case as the same (`same_connection`).
        (self.context, database.map(|name| name.to_uppercase()))
    }

    /// Refuses a locator which a statement in another session of the database got: "LOB locators cannot be saved in one transaction or
    /// session and used again in a later transaction or session" (Pro*COBOL Programmer's Guide 10.2, 13-3), and "Distributed LOBs are not
    /// supported" (13-7). What ALLOCATE alone gave is of no session.
    fn locator_of_session(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> Done<()> {
        if !h.handle.is_some_and(|k| k.is_lob()) {
            return Ok(());
        }
        let here = self.session_of_statement();
        let Some(of) = self.handle_of(h).ok().and_then(|handle| self.session.locators.get(&handle)?.of.clone()) else { return Ok(()) };
        if of == here {
            return Ok(());
        }
        let named = |at: &Option<String>| at.as_ref().map_or("the default connection".to_string(), |name| format!("the connection {name}"));
        let (there, now) = (named(&of.1), named(&here.1));
        let (there, now) = if of.0 == here.0 { (there, now) } else { (format!("{there} of another runtime context"), format!("{now} of this one")) };
        wrong(format!(
            "not supported: {}, as {} has a locator which was got at {there}, and the statement is at {now}: a locator is not for another session, and LOBs of another connection are not supported (Pro*COBOL Programmer's Guide 10.2, 13-3, 13-7)",
            short(&s.text),
            h.name
        ))
    }

    /// `locator_of_session` for the host variables which a statement reads. `text`: that of dynamic SQL, whose host variables after
    /// RETURNING ... INTO it sets. `rows`: how many elements of tables FOR takes. A block of PL/SQL and CALL may set each of theirs, so they are not looked at.
    pub(super) fn locators_of_session(&self, s: &Sql<M::Place>, text: Option<&str>, rows: Option<u64>) -> Done<()> {
        let sets = |t: &str| super::is_plsql_block(t) || words(t).first().is_some_and(|w| w == "CALL");
        if sets(&s.text) || text.is_some_and(sets) || matches!(s.action, SqlAction::Call) {
            return Ok(());
        }
        let read = match text {
            Some(t) if !s.uses.is_empty() => super::binds(t).0.len().min(s.uses.len()),
            _ => s.uses.len(),
        };
        let of_cursor: &[Host<M::Place>] = match &s.action {
            SqlAction::Open { .. } if s.uses.is_empty() => match &self.cursor().query {
                Query::Text { uses, .. } => uses,
                Query::Prepared(_) => &[],
            },
            _ => &[],
        };
        for h in s.uses[..read].iter().chain(of_cursor) {
            match h.occurs.filter(|_| h.handle.is_some()) {
                Some(all) => (1..=rows.unwrap_or(all).min(all)).try_for_each(|n| self.locator_of_session(s, &h.occurrence(n)))?,
                None => self.locator_of_session(s, h)?,
            }
        }
        Ok(())
    }

    /// The session of the database which has the LOB: for one of a table that in which it was got,
    /// else that of the statement.
    fn session_of_lob(&self, i: usize) -> SessionKey {
        match &self.session.lobs[i].origin {
            Origin::Table { session, .. } => session.clone(),
            _ => self.session_of_statement(),
        }
    }

    /// The session of the database of the statement.
    fn session_of_statement(&self) -> SessionKey {
        self.file_session(self.at.as_ref().map(|(_, name)| name.clone()))
    }

    /// A session of the database began (CONNECT), ended (COMMIT or ROLLBACK ... RELEASE) or may
    /// have been replaced (REQUEST BEGIN): FILE CLOSE ALL gives ORA-22289 only in a session in which
    /// no BFILE was opened (measured on Oracle Database Free 23.26.4, T0471: not after a BFILE was
    /// opened and closed, nor after an OPEN which failed), so after REQUEST BEGIN it is not known
    /// whether one was, if one was before; after RELEASE there is no session until CONNECT, and
    /// each statement which needs one is the point USQ067 (`Executing::logged_off`, T0522).
    pub(super) fn session_changed(&mut self, database: Option<String>, change: SessionChange) {
        let key = self.file_session(database);
        let opened = self.session.files_opened.remove(&key);
        match change {
            SessionChange::Began => {
                self.session.files_unknown.remove(&key);
                self.session.files_released.remove(&key);
            }
            SessionChange::Ended => {
                self.session.files_unknown.remove(&key);
                self.session.files_released.insert(key);
            }
            SessionChange::Maybe if opened => {
                self.session.files_unknown.insert(key);
            }
            SessionChange::Maybe => {}
        }
    }

    // -- the statements of LOBs ----------------------------------------------

    fn role<'l>(l: &'l LobStatement<M::Place>, role: LobRole) -> Option<&'l Host<M::Place>> {
        l.hosts.iter().find(|(r, _)| *r == role).map(|(_, h)| h)
    }

    /// An amount, an offset or a length: from 0 to 4 gigabytes (13-7).
    fn lob_number(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> Done<u64> {
        let HostValue::Item(p) = &h.value else { unreachable!("it is an integer") };
        match self.number(p)?.to_integer().and_then(|n| u64::try_from(n).ok()).filter(|&n| n <= MOST) {
            Some(n) => Ok(n),
            None => self.lob_error(s, &format!("{} is not from 0 to 4 gigabytes", h.name), "13-7"),
        }
    }

    /// An offset, 1 if it is not given (13-8).
    fn offset(&self, s: &Sql<M::Place>, h: Option<&Host<M::Place>>) -> Done<u64> {
        let Some(h) = h else { return Ok(1) };
        match self.lob_number(s, h)? {
            0 => self.lob_error(s, &format!("the offset {} is 0, and the first position is 1", h.name), "13-10, 13-15"),
            n => Ok(n),
        }
    }

    fn put_number(&mut self, h: &Host<M::Place>, n: u64) -> Done<()> {
        let HostValue::Item(p) = &h.value else { unreachable!("it is an integer") };
        self.set_place(p, &Value::Number(Decimal::new(n as i128, 0)))
    }

    /// The handle of a locator, which must be allocated, and its kind.
    fn locator(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> Done<(u64, HandleKind)> {
        let kind = h.handle.expect("the IR allows only locators");
        Ok((self.allocated_handle(s, h, kind)?, kind))
    }

    /// The LOB of a locator of an internal LOB, which must be initialized and valid.
    fn internal(&self, s: &Sql<M::Place>, h: &Host<M::Place>, what: &str) -> Done<(u64, usize)> {
        let (handle, kind) = self.locator(s, h)?;
        if kind == HandleKind::Bfile {
            return self.lob_error(s, &format!("{} is a BFILE, which {what} is not for", h.name), "13-8 to 13-17");
        }
        let Some(i) = self.session.locators[&handle].lob else {
            return self.lob_error(s, &format!("the LOB of {} is not initialized", h.name), "13-10, 13-15");
        };
        let lob = &self.session.lobs[i];
        if lob.freed {
            return self.lob_error(s, &format!("the temporary LOB of {} was freed", h.name), "13-13");
        }
        if let Origin::Table { session, ended, .. } = &lob.origin {
            if self.session.transactions.get(session).copied().unwrap_or(0) != *ended {
                let text = format!("not supported: {}, as the LOB of {} is of a table, and the transaction in which it was got ended: the manual says that its locator is then not for it, but not what happens (Pro*COBOL Programmer's Guide 10.2, 13-3)", short(&s.text), h.name);
                return wrong(text);
            }
        }
        Ok((handle, i))
    }

    /// The same, for a statement which changes the LOB: it must not be opened READ ONLY, and
    /// the row of a LOB of a table must be locked (13-5, 13-14). Of what ALLOCATE made empty,
    /// which is of no table, the manual does not say whether it can be changed.
    fn changed(&self, s: &Sql<M::Place>, h: &Host<M::Place>, what: &str) -> Done<(u64, usize)> {
        let (handle, i) = self.changed_by_none(s, h, what)?;
        let lob = &self.session.lobs[i];
        if let Origin::Table { locked: false, .. } = &lob.origin {
            let text = format!("not supported: {}, as the row of the LOB of {} is not locked, which the statement which got it does by FOR UPDATE: the manual says that it must be, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 13-5)", short(&s.text), h.name);
            return wrong(text);
        }
        if lob.open == Some(false) {
            return self.lob_error(s, &format!("the LOB of {} is open READ ONLY", h.name), "13-15");
        }
        Ok((handle, i))
    }

    /// The target of COPY or LOAD of an amount of 0, which the database refuses with ORA-21560
    /// before it looks at the lock of the row or at a LOB opened READ ONLY: DBMS_LOB.COPY and
    /// LOADFROMFILE, the equivalents (13-4, Table 13-1), raise INVALID_ARGVAL for an amount below 1
    /// (PL/SQL Packages and Types Reference 19, DBMS_LOB, GUID-092C14BA, GUID-25F5EE35), and on
    /// Oracle Database Free 23.26.4 did so rather than ORA-22920 or ORA-22294 (T0481). What ALLOCATE
    /// made empty is still refused (USQ004): no statement gives the database such a LOB.
    fn changed_by_none(&self, s: &Sql<M::Place>, h: &Host<M::Place>, what: &str) -> Done<(u64, usize)> {
        let (handle, i) = self.internal(s, h, what)?;
        if self.session.lobs[i].origin == Origin::Allocated {
            let text = format!("not supported: {}, as the LOB of {} is the empty one which ALLOCATE gave, which is of no table: the manual does not say whether it can be changed (Pro*COBOL Programmer's Guide 10.2, 13-5)", short(&s.text), h.name);
            return wrong(refused_at(self.decide("USQ004"), text));
        }
        Ok((handle, i))
    }

    /// The target `i` of COPY or LOAD of more than 0, after `changed_by_none` (T0508). A LOB opened
    /// READ ONLY and the row of a LOB of a table which is not locked are errors which the manual
    /// does not name (13-5, 13-15), nor DBMS_LOB, its equivalent (13-4, Table 13-1; PL/SQL Packages
    /// and Types Reference 19, DBMS_LOB, OPEN GUID-28A86576: "an error is returned"). DBMS_LOB.COPY and
    /// LOADFROMFILE on Oracle Database Free 23.26.4 gave ORA-22294 for the first and ORA-22920 for the
    /// second, the mode before the lock, for COPY also from an offset after the end of the source, before
    /// ORA-22994 (13-10 says only that reaching its end is no error): the points USQ060 and USQ061, refused by default and taken at
    /// measured with their notice. A temporary LOB opened READ ONLY is USQ062 (`temporary_read_only`).
    /// A row not locked by the statement which got the LOB, when another statement of the session's
    /// transaction may have locked it (`cannot_lock`), is refused at every level: the database looks
    /// at the lock of the row. `Ok(None)`: nothing stops it.
    fn copied_into(&self, s: &Sql<M::Place>, h: &Host<M::Place>, i: usize) -> Done<Option<Result2>> {
        if let Some(ended) = self.temporary_read_only(s, h, i)? {
            return Ok(Some(ended));
        }
        let lob = &self.session.lobs[i];
        let read_only = lob.open == Some(false);
        let unlocked = matches!(lob.origin, Origin::Table { locked: false, .. });
        if !read_only && !unlocked {
            return Ok(None);
        }
        let why = if read_only { format!("the LOB of {} is open READ ONLY", h.name) } else { format!("the row of the LOB of {} is not locked", h.name) };
        if let (false, Origin::Table { session, .. }) = (read_only, &lob.origin) {
            if self.session.locks_maybe.contains(session) {
                return wrong(format!("not supported: {}, as {why} by the statement which got it, but another statement of the transaction may have locked it, and the database looks at the lock of the row when the LOB is written, whichever statement took it (measured on Oracle Database Free 23.26.4): whether it is locked only the database knows", short(&s.text)));
            }
        }
        let notice = if read_only {
            let place = format!("not supported: {}, as {why}: the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 13-15)", short(&s.text));
            self.measured_lob("USQ060", self.decide("USQ060"), place, "ora-22294", Some(READ_ONLY_WRITTEN))?
        } else {
            let place = format!("not supported: {}, as {why}, which the statement which got it does by FOR UPDATE: the manual says that it must be, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 13-5)", short(&s.text));
            self.measured_lob("USQ061", self.decide("USQ061"), place, "ora-22920", Some(NOT_LOCKED))?
        };
        cobaltite_rules::unspecified::note(&notice);
        let (code, message) = if read_only { (22294, READ_ONLY_WRITTEN) } else { (22920, NOT_LOCKED) };
        Ok(Some(Result2 { ending: oracle_ending(code, message.to_string()), ..Result2::default() }))
    }

    /// A temporary LOB opened READ ONLY, into which COPY and LOAD write: the manual calls it an error
    /// without saying which (13-15), and DBMS_LOB on Oracle Database Free 23.26.4 gave ORA-24823, not
    /// ORA-22294 as for a LOB of a table, also before ORA-22289 of a BFILE which is not open (T0508):
    /// the point USQ062, refused by default and taken at measured with its notice.
    fn temporary_read_only(&self, s: &Sql<M::Place>, h: &Host<M::Place>, i: usize) -> Done<Option<Result2>> {
        let lob = &self.session.lobs[i];
        if lob.open != Some(false) || lob.origin != Origin::Temporary {
            return Ok(None);
        }
        let place = format!("not supported: {}, as the temporary LOB of {} is open READ ONLY: the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 13-15)", short(&s.text), h.name);
        let notice = self.measured_lob("USQ062", self.decide("USQ062"), place, "ora-24823", Some(TEMPORARY_READ_ONLY))?;
        cobaltite_rules::unspecified::note(&notice);
        Ok(Some(Result2 { ending: oracle_ending(24823, TEMPORARY_READ_ONLY.to_string()), ..Result2::default() }))
    }

    /// OPEN READ WRITE of the LOB `i` of a table whose row the statement which got it did not lock. The
    /// database gives ORA-22292 for it "before a transaction was started", one which DML or SELECT FOR UPDATE
    /// starts (Database Error Messages 19, 84-11; 10.2, 14-43), also when the LOB is open already, before
    /// ORA-22293. Measured on Oracle Database Free 23.26.4 (T0523), that transaction is one which changed or
    /// locked a row: OPEN READ WRITE worked after an UPDATE of a row or a SELECT FOR UPDATE, of another table
    /// or row too, and gave ORA-22292 with no transaction, after SAVEPOINT, an UPDATE of no row, an INSERT
    /// which failed, LOCK TABLE, SET TRANSACTION READ ONLY, a data definition statement, or writes into a
    /// temporary LOB; a temporary LOB opened READ WRITE with no transaction. So with no statement since the
    /// transaction ended which may lock rows (`cannot_lock`) it is ORA-22292; after one, whether it locked a
    /// row only the database knows, and it is refused at every level. `Ok(None)`: nothing stops it.
    fn opened_without_transaction(&self, s: &Sql<M::Place>, h: &Host<M::Place>, i: usize) -> Done<Option<Result2>> {
        let Origin::Table { session, locked: false, .. } = &self.session.lobs[i].origin else { return Ok(None) };
        if self.session.locks_maybe.contains(session) {
            return wrong(format!("not supported: {}, as the row of the LOB of {} is not locked by the statement which got it, and the database opens a LOB READ WRITE only in a transaction which changed or locked a row (Database Error Messages 19, 84-11; measured on Oracle Database Free 23.26.4): another statement of the transaction may have, but whether it did only the database knows", short(&s.text), h.name));
        }
        self.documented_by(s, 22292, NO_TRANSACTION, "Database Error Messages 19, 84-11").map(Some)
    }

    /// Only ASSIGN, READ and WRITE work with a locator for which buffering is enabled, and
    /// not when another locator buffers the same LOB (13-7).
    fn not_buffered(&self, s: &Sql<M::Place>, h: &Host<M::Place>, handle: u64) -> Done<()> {
        let lob = self.session.locators[&handle].lob;
        let buffered = |l: &Locator| l.buffering && (lob.is_none() || l.lob == lob);
        if self.session.locators[&handle].buffering || lob.is_some() && self.session.locators.values().any(buffered) {
            return self.lob_error(s, &format!("buffering is enabled for {} or for its LOB", h.name), "13-7");
        }
        Ok(())
    }

    /// The file of an initialized BFILE, as the description has it, if it is there.
    fn file(&self, s: &Sql<M::Place>, h: &Host<M::Place>, handle: u64) -> Done<(String, String, Option<&'a crate::Bfile>)> {
        let Some((d, f)) = self.session.locators[&handle].file.clone() else {
            return self.lob_error(s, &format!("the BFILE of {} is not initialized", h.name), "13-14, 13-15");
        };
        let description: &'a Description = self.description;
        let found = description.bfiles.iter().find(|b| b.directory == d && b.filename == f);
        Ok((d, f, found))
    }

    /// The length of the buffer of READ and WRITE in bytes: WITH LENGTH, else that of the host
    /// variable (13-16).
    fn buffer_room(&self, s: &Sql<M::Place>, l: &LobStatement<M::Place>, buffer: &Host<M::Place>) -> Done<usize> {
        let room = match &buffer.value {
            HostValue::Varying { text, .. } => self.m.size(text)?,
            HostValue::Item(p) => {
                let size = self.m.size(p)?;
                size - buffer.external.as_ref().and_then(|e| e.kind.varying()).unwrap_or(0).min(size)
            }
        };
        match Self::role(l, LobRole::Length) {
            None => Ok(room),
            Some(h) => match self.lob_number(s, h)? as usize {
                n if n > room => wrong(format!("not supported: {}, as WITH LENGTH {} is {n}, but {} has {room} bytes", short(&s.text), h.name, buffer.name)),
                n => Ok(n),
            },
        }
    }

    /// The bytes in the buffer of WRITE: as much as WITH LENGTH says, else that of VARCHAR or
    /// of its length field, else all of it. A CLOB goes to a database as these bytes, which are
    /// in the character set of the client (Pro*COBOL Programmer's Guide 12.2, 4-33).
    pub(super) fn buffer_bytes(&self, s: &Sql<M::Place>, l: &LobStatement<M::Place>, buffer: &Host<M::Place>) -> Done<Vec<u8>> {
        let given = Self::role(l, LobRole::Length).is_some();
        let room = self.buffer_room(s, l, buffer)?;
        Ok(match (&buffer.value, &buffer.external) {
            (HostValue::Varying { text, .. }, _) if given => self.m.bytes_part(text, 0, room)?.to_vec(),
            (HostValue::Varying { .. }, _) => self.host_sent(&buffer.value)?.bytes.map(|b| b.0).unwrap_or_default(),
            (HostValue::Item(p), Some(e)) => {
                let k = e.kind.varying().unwrap_or(0);
                if given || k == 0 { self.m.bytes_part(p, k, room)?.to_vec() } else { self.external_data(buffer, e)?.0.to_vec() }
            }
            (HostValue::Item(p), None) => self.m.bytes_part(p, 0, room)?.to_vec(),
        })
    }

    /// The data in the buffer of WRITE (see [`Self::buffer_bytes`]): the bytes of a BLOB, the
    /// characters of a CLOB.
    fn buffer_data(&self, s: &Sql<M::Place>, l: &LobStatement<M::Place>, buffer: &Host<M::Place>, kind: HandleKind) -> Done<Vec<u32>> {
        let bytes = self.buffer_bytes(s, l, buffer)?;
        if kind == HandleKind::Blob {
            return Ok(bytes.iter().map(|&b| b as u32).collect());
        }
        // In the character set of the client (Pro*COBOL Programmer's Guide 12.2, 4-33).
        let text = self.sent_text(&bytes, &buffer.name)?;
        Ok(text.chars().map(|c| c as u32).collect())
    }

    /// Puts what READ read into the buffer: a CLOB padded with spaces, the length of VARCHAR
    /// set; the rest of the buffer is left for a BLOB.
    fn put_buffer(&mut self, buffer: &Host<M::Place>, data: &[u8], is_text: bool) -> Done<()> {
        let n = data.len();
        match &buffer.value {
            HostValue::Varying { length, text } => {
                self.m.bytes_mut_part(text, 0, n)?.copy_from_slice(data);
                self.set_place(length, &Value::Number(Decimal::new(n as i128, 0)))
            }
            HostValue::Item(p) => {
                let k = buffer.external.as_ref().and_then(|e| e.kind.varying()).unwrap_or(0);
                // Only what is put there is known: the rest of the buffer of a BLOB stays as it is.
                let end = if is_text && k == 0 { self.m.size(p)? } else { k + n };
                let bytes = self.m.bytes_mut_part(p, 0, end)?;
                if k > 0 {
                    write_prefix(n as i64, &mut bytes[..k], buffer.external.as_ref().is_some_and(|e| e.little_prefix));
                }
                bytes[k..k + n].copy_from_slice(data);
                if is_text && k == 0 {
                    bytes[k + n..].fill(b' ');
                }
                Ok(())
            }
        }
    }

    /// The statements of LOBs (13-8 to 13-19).
    pub(super) fn lob_statement(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let source = Self::role(l, LobRole::Source);
        let target = Self::role(l, LobRole::Target);
        // Locators of different databases cannot be mixed (13-7).
        let databases: Vec<&SessionKey> =
            [source, target].into_iter().flatten().filter_map(|h| self.handle_of(h).ok()).filter_map(|handle| self.session.locators.get(&handle)?.of.as_ref()).collect();
        if databases.windows(2).any(|d| d[0] != d[1]) {
            return self.lob_error(s, "its locators are of different databases", "13-7");
        }
        // Those which the statement does not set.
        let read = match l.verb {
            LobVerb::CreateTemporary | LobVerb::FileSet => [None, None],
            LobVerb::Assign => [source, None],
            _ => [source, target],
        };
        for h in read.into_iter().flatten() {
            self.locator_of_session(s, h)?;
        }
        if self.lobs_on_database() {
            return self.lob_on_database(s, l);
        }
        let mut result = Result2::default();
        // Only ASSIGN, READ and WRITE work with buffering, and those for buffering.
        let with_buffering = matches!(l.verb, LobVerb::Assign | LobVerb::Read | LobVerb::Write { .. } | LobVerb::EnableBuffering | LobVerb::DisableBuffering | LobVerb::FlushBuffer);
        if !with_buffering && !matches!(l.verb, LobVerb::Describe) {
            for h in [source, target].into_iter().flatten() {
                let (handle, _) = self.locator(s, h)?;
                self.not_buffered(s, h, handle)?;
            }
        }
        match l.verb {
            LobVerb::Append => {
                let (src, dst) = (source.expect("APPEND has a source"), target.expect("APPEND has a target"));
                self.same_kind(s, src, dst, "13-8")?;
                let (_, from) = self.internal(s, src, "APPEND")?;
                let (_, to) = self.changed(s, dst, "APPEND")?;
                let units = self.session.lobs[from].units.clone();
                self.session.lobs[to].units.extend(units);
            }
            LobVerb::Assign => {
                let (src, dst) = (source.expect("ASSIGN has a source"), target.expect("ASSIGN has a target"));
                self.same_kind(s, src, dst, "13-9")?;
                let (from, _) = self.locator(s, src)?;
                let (to, kind) = self.locator(s, dst)?;
                if self.session.locators[&from].unflushed {
                    return self.lob_error(s, &format!("{} was written through the LOB Buffering Subsystem and not flushed", src.name), "13-7, 13-9");
                }
                if kind != HandleKind::Bfile {
                    self.internal(s, src, "ASSIGN")?;
                }
                // Both refer to the same LOB, or file; a BFILE is open only by the locator which
                // opened it (13-9, 13-14).
                let (lob, file) = (self.session.locators[&from].lob, self.session.locators[&from].file.clone());
                let mut locator = Locator::new(kind, lob);
                locator.file = file;
                locator.of = self.session.locators[&from].of.clone();
                locator.buffering = self.session.locators[&to].buffering;
                self.session.locators.insert(to, locator);
            }
            LobVerb::Close => {
                let src = source.expect("CLOSE has a source");
                let (handle, kind) = self.locator(s, src)?;
                if kind == HandleKind::Bfile {
                    let (.., found) = self.file(s, src, handle)?;
                    // No error if the BFILE exists but is not open (13-9).
                    if !self.session.locators[&handle].is_open && found.is_none() {
                        return self.lob_error(s, &format!("the BFILE of {} is not open, and is not in `bfiles` of the description of the input", src.name), "13-9");
                    }
                    self.session.locators.get_mut(&handle).expect("it is allocated").is_open = false;
                } else {
                    let (_, i) = self.internal(s, src, "CLOSE")?;
                    if self.session.lobs[i].open.is_none() {
                        return self.lob_error(s, &format!("the LOB of {} is not open", src.name), "13-9");
                    }
                    self.session.lobs[i].open = None;
                }
            }
            LobVerb::Copy => {
                let (src, dst) = (source.expect("COPY has a source"), target.expect("COPY has a target"));
                self.same_kind(s, src, dst, "13-10")?;
                let amount = self.lob_number(s, Self::role(l, LobRole::Amount).expect("COPY has an amount"))?;
                let from_at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
                let to_at = self.offset(s, Self::role(l, LobRole::TargetAt))?;
                let (_, from) = self.internal(s, src, "COPY")?;
                // An amount of 0: DBMS_LOB.COPY, the equivalent of COPY (13-4, Table 13-1), raises
                // INVALID_ARGVAL, ORA-21560, for an amount below 1 (PL/SQL Packages and Types Reference
                // 19, DBMS_LOB, GUID-092C14BA, GUID-4D20E628), and did so on Oracle Database Free
                // 23.26.4, also into a row not locked or a LOB opened READ ONLY (T0481).
                if amount == 0 {
                    self.changed_by_none(s, dst, "COPY")?;
                    return self.documented_error(s, 21560, NO_AMOUNT);
                }
                let (to_handle, to) = self.changed_by_none(s, dst, "COPY")?;
                // It stops at the end of the source without an error (13-10).
                let units: Vec<u32> = self.session.lobs[from].units.iter().skip((from_at - 1) as usize).take(amount as usize).copied().collect();
                // Into a LOB opened READ ONLY or a row not locked (USQ060, USQ061, measured).
                if let Some(ended) = self.copied_into(s, dst, to)? {
                    return Ok(ended);
                }
                // From an offset after the end of the source: ORA-22994 (Database Error Messages 19, 84-38); 13-10
                // says only that reaching the end while copying is no error. DBMS_LOB.COPY on Oracle Database Free
                // 23.26.4 gave it after the mode and the lock of the target, and took the offset 1 of an empty
                // source, copying nothing and writing no fillers after the end of the target (T0524).
                let length = self.session.lobs[from].units.len() as u64;
                if from_at > length.max(1) {
                    return self.documented_by(s, 22994, OFFSET_BEYOND, "Database Error Messages 19, 84-38");
                }
                if !units.is_empty() {
                    let fill = filler(self.session.locators[&to_handle].kind);
                    write_at(&mut self.session.lobs[to].units, to_at, &units, fill);
                }
            }
            LobVerb::CreateTemporary => {
                let src = source.expect("CREATE TEMPORARY has a source");
                let (handle, kind) = self.locator(s, src)?;
                if kind == HandleKind::Bfile {
                    return self.lob_error(s, &format!("{} is a BFILE, and a temporary LOB is a BLOB, CLOB or NCLOB", src.name), "13-10");
                }
                self.session.lobs.push(Lob { units: Vec::new(), origin: Origin::Temporary, open: None, opened_in: (None, None), freed: false });
                let lob = self.session.lobs.len() - 1;
                let buffering = self.session.locators[&handle].buffering;
                let mut locator = Locator::new(kind, Some(lob));
                locator.buffering = buffering;
                locator.of = Some(self.session_of_statement());
                self.session.locators.insert(handle, locator);
            }
            LobVerb::Describe => result = self.lob_describe(s, l)?,
            LobVerb::DisableBuffering | LobVerb::EnableBuffering => {
                let src = source.expect("it has a source");
                let enable = l.verb == LobVerb::EnableBuffering;
                let (handle, _) = self.internal(s, src, if enable { "ENABLE BUFFERING" } else { "DISABLE BUFFERING" })?;
                let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
                if !enable && locator.unflushed {
                    let text = format!("not supported: {}, as what was written through the buffers of {} is not flushed, which DISABLE BUFFERING does not do: the manual does not say what becomes of it (Pro*COBOL Programmer's Guide 10.2, 13-11)", short(&s.text), src.name);
                    return wrong(refused_at(self.decide("USQ005"), text));
                }
                locator.buffering = enable;
            }
            LobVerb::Erase => {
                let src = source.expect("ERASE has a source");
                let amount_host = Self::role(l, LobRole::Amount).expect("ERASE has an amount");
                let amount = self.lob_number(s, amount_host)?;
                let at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
                let (handle, i) = self.changed(s, src, "ERASE")?;
                let fill = filler(self.session.locators[&handle].kind);
                let units = &mut self.session.lobs[i].units;
                let start = ((at - 1) as usize).min(units.len());
                let end = start.saturating_add(amount as usize).min(units.len());
                units[start..end].fill(fill);
                self.put_number(amount_host, (end - start) as u64)?;
            }
            LobVerb::FileCloseAll => {
                // DBMS_LOB.FILECLOSEALL, its equivalent (13-4, Table 13-1), raises UNOPENED_FILE,
                // ORA-22289, when "No file has been opened in the session" (PL/SQL Packages and
                // Types Reference 19, DBMS_LOB, GUID-027FBE8C, GUID-35960696): measured on Oracle
                // Database Free 23.26.4, not when one was opened and closed since (T0471).
                let key = self.file_session(self.at.as_ref().map(|(_, name)| name.clone()));
                // After RELEASE and before CONNECT no statement of LOBs comes here (USQ067, `Executing::logged_off`).
                if self.session.files_unknown.contains(&key) {
                    return wrong(format!("not supported: {}, as REQUEST BEGIN may have replaced the connection (Pro*COBOL Programmer's Guide 26, 5.10) in whose session a BFILE was opened, and the database gives ORA-22289 for FILE CLOSE ALL only in a session in which none was (PL/SQL Packages and Types Reference 19, DBMS_LOB), but whether that happened only the database knows", short(&s.text)));
                }
                if !self.session.files_opened.contains(&key) {
                    return self.documented_error(s, 22289, NONE_OPEN);
                }
                for locator in self.session.locators.values_mut() {
                    locator.is_open = false;
                }
            }
            LobVerb::FileSet => {
                let file = target.expect("FILE SET has a file");
                let (handle, kind) = self.locator(s, file)?;
                if kind != HandleKind::Bfile {
                    return self.lob_error(s, &format!("{} is not a BFILE", file.name), "13-13");
                }
                let alias = self.host_text(&Self::role(l, LobRole::Directory).expect("FILE SET has an alias").value)?;
                let filename = self.host_text(&Self::role(l, LobRole::Filename).expect("FILE SET has a file name").value)?;
                if alias.len() > ALIAS || filename.len() > FILENAME {
                    return self.lob_error(s, "the alias of the DIRECTORY is longer than 30 bytes, or the FILENAME longer than 255", "13-13");
                }
                let mut locator = Locator::new(kind, None);
                locator.file = Some((alias, filename));
                locator.of = Some(self.session_of_statement());
                self.session.locators.insert(handle, locator);
            }
            LobVerb::FlushBuffer => {
                let src = source.expect("FLUSH BUFFER has a source");
                let (handle, _) = self.internal(s, src, "FLUSH BUFFER")?;
                let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
                if !locator.buffering {
                    return self.lob_error(s, &format!("buffering is not enabled for {}", src.name), "13-13");
                }
                locator.unflushed = false;
            }
            LobVerb::FreeTemporary => {
                let src = source.expect("FREE TEMPORARY has a source");
                let (handle, i) = self.internal(s, src, "FREE TEMPORARY")?;
                if self.session.lobs[i].origin != Origin::Temporary {
                    return self.lob_error(s, &format!("the LOB of {} is not temporary", src.name), "13-13");
                }
                self.session.lobs[i].freed = true;
                self.session.lobs[i].open = None;
                // The locator is not initialized then (13-13).
                self.session.locators.get_mut(&handle).expect("it is allocated").lob = None;
                self.session.locators.get_mut(&handle).expect("it is allocated").of = None;
            }
            LobVerb::Load => {
                let (file, dst) = (source.expect("LOAD has a file"), target.expect("LOAD has a target"));
                let amount = self.lob_number(s, Self::role(l, LobRole::Amount).expect("LOAD has an amount"))?;
                let from_at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
                let to_at = self.offset(s, Self::role(l, LobRole::TargetAt))?;
                let (handle, kind) = self.locator(s, file)?;
                if kind != HandleKind::Bfile {
                    return self.lob_error(s, &format!("{} is not a BFILE", file.name), "13-7, 13-14");
                }
                // An amount of 0: DBMS_LOB.LOADFROMFILE, the equivalent of LOAD (13-4, Table 13-1),
                // raises INVALID_ARGVAL, ORA-21560, for an amount below 1 (PL/SQL Packages and Types
                // Reference 19, DBMS_LOB, GUID-25F5EE35, GUID-4D20E628), and did so on Oracle Database
                // Free 23.26.4 with the BFILE opened or not: before ORA-22289 of one which is not open,
                // also of a file which does not exist, and into a row not locked or a LOB opened READ
                // ONLY (T0481).
                if amount == 0 {
                    self.file(s, file, handle)?;
                    self.changed_by_none(s, dst, "LOAD")?;
                    return self.documented_error(s, 21560, NO_AMOUNT);
                }
                let (content, unopened) = self.open_file(s, file, handle, "LOAD", "LOADFROMFILE")?;
                let (to_handle, to) = self.changed_by_none(s, dst, "LOAD")?;
                // No conversion of characters (13-14); it stops at the end of the file. Into a CLOB or an
                // NCLOB the bytes are AL16UTF16, pairs of bytes, big-endian, as the database took them
                // (measured; see docs/using/input/README.md), and a byte left over is dropped.
                let bytes: Vec<u8> = content.iter().skip((from_at - 1) as usize).take(amount as usize).copied().collect();
                // A temporary LOB opened READ ONLY: ORA-24823 before ORA-22289 (USQ062, measured, T0508).
                if let Some(ended) = self.temporary_read_only(s, dst, to)? {
                    return Ok(ended);
                }
                // A BFILE which its locator did not open (USQ008, measured): ORA-22289, also when
                // nothing is left to load, and before a LOB opened READ ONLY or a row not locked
                // (measured, T0508).
                if let Some((ending, notice)) = unopened {
                    cobaltite_rules::unspecified::note(&notice);
                    return Ok(Result2 { ending, ..Result2::default() });
                }
                // From an offset after the end of the file, also the offset 1 of an empty one: ORA-22994 (Database
                // Error Messages 19, 84-38); 13-14 says only that reaching the end while loading is no error.
                // DBMS_LOB.LOADFROMFILE on Oracle Database Free 23.26.4 gave it after ORA-24823 and ORA-22289, and
                // before ORA-22294 and ORA-22920 of the target (T0508, T0524).
                if from_at > content.len() as u64 {
                    return self.documented_by(s, 22994, OFFSET_BEYOND, "Database Error Messages 19, 84-38");
                }
                // Into a LOB opened READ ONLY or a row not locked (USQ060, USQ061, measured).
                if let Some(ended) = self.copied_into(s, dst, to)? {
                    return Ok(ended);
                }
                let to_kind = self.session.locators[&to_handle].kind;
                let units: Vec<u32> = if to_kind == HandleKind::Blob {
                    bytes.iter().map(|&b| b as u32).collect()
                } else {
                    let pairs: Vec<u16> = bytes.chunks_exact(2).map(|p| u16::from_be_bytes([p[0], p[1]])).collect();
                    String::from_utf16_lossy(&pairs).chars().map(|c| c as u32).collect()
                };
                write_at(&mut self.session.lobs[to].units, to_at, &units, filler(to_kind));
            }
            LobVerb::Open { write } => {
                let src = source.expect("OPEN has a source");
                let (handle, kind) = self.locator(s, src)?;
                if kind == HandleKind::Bfile {
                    if write {
                        return self.lob_error(s, "a BFILE cannot be written, so it cannot be opened READ WRITE", "13-14");
                    }
                    let (d, f, found) = self.file(s, src, handle)?;
                    if found.is_none() {
                        return wrong(format!("not supported: {}, as the file {f} of the DIRECTORY {d} is not in `bfiles` of the description of the input: the manual says that the database tells it, but not how (Pro*COBOL Programmer's Guide 10.2, 13-6, 13-15)", short(&s.text)));
                    }
                    if self.session.locators[&handle].is_open {
                        // USQ006, measured: no error; the BFILE stays open by its locator, as one of
                        // SESSION_MAX_OPEN_FILES, and one CLOSE closes it.
                        let place = format!("not supported: {}, as {} opened its BFILE already: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-14)", short(&s.text), src.name);
                        cobaltite_rules::unspecified::note(&self.measured_lob("USQ006", self.decide("USQ006"), place, "no-error", None)?);
                        return Ok(result);
                    }
                    if self.session.locators.values().filter(|l| l.is_open).count() >= OPEN_FILES {
                        return wrong(format!("not supported: {}, as {OPEN_FILES} BFILEs are open, which is as many as the database allows by default with SESSION_MAX_OPEN_FILES", short(&s.text)));
                    }
                    self.session.locators.get_mut(&handle).expect("it is allocated").is_open = true;
                    // A BFILE was opened in this session (FILE CLOSE ALL).
                    let key = self.file_session(self.at.as_ref().map(|(_, name)| name.clone()));
                    self.session.files_unknown.remove(&key);
                    self.session.files_opened.insert(key);
                } else {
                    let (_, i) = self.internal(s, src, "OPEN")?;
                    if write {
                        if let Some(ended) = self.opened_without_transaction(s, src, i)? {
                            return Ok(ended);
                        }
                    }
                    if self.session.lobs[i].open.is_some() {
                        // USQ007, measured: ORA-22293, whatever the two modes; the LOB stays open as it was.
                        let place = format!("not supported: {}, as the LOB of {} is open already: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-14)", short(&s.text), src.name);
                        cobaltite_rules::unspecified::note(&self.measured_lob("USQ007", self.decide("USQ007"), place, "ora-22293", Some(LOB_OPENED))?);
                        return Ok(Result2 { ending: oracle_ending(22293, LOB_OPENED.to_string()), ..Result2::default() });
                    }
                    if self.session.lobs.iter().filter(|l| l.open.is_some()).count() >= OPEN_LOBS {
                        return self.lob_error(s, "32 LOBs are open, and that is the most", "13-14");
                    }
                    let session = self.session_of_lob(i);
                    self.session.lobs[i].open = Some(write);
                    self.session.lobs[i].opened_in = session;
                }
            }
            LobVerb::Read => result = self.lob_read(s, l)?,
            LobVerb::Trim => {
                let src = source.expect("TRIM has a source");
                let length = self.lob_number(s, Self::role(l, LobRole::Length).expect("TRIM has a length"))?;
                let (_, i) = self.changed(s, src, "TRIM")?;
                let now = self.session.lobs[i].units.len();
                if length as usize > now {
                    return self.lob_error(s, &format!("the new length is {length}, more than the {now} of the LOB"), "13-17");
                }
                self.session.lobs[i].units.truncate(length as usize);
            }
            LobVerb::Write { append, piece } => self.lob_write(s, l, append, piece)?,
        }
        Ok(result)
    }

    /// APPEND, ASSIGN and COPY are for LOBs of one type (13-8 to 13-10).
    fn same_kind(&self, s: &Sql<M::Place>, a: &Host<M::Place>, b: &Host<M::Place>, pages: &str) -> Done<()> {
        if a.handle != b.handle {
            let (x, y) = (kind_name(a.handle.expect("a locator")), kind_name(b.handle.expect("a locator")));
            return self.lob_error(s, &format!("{} is a {x}, but {} is a {y}", a.name, b.name), pages);
        }
        Ok(())
    }

    /// The content of the file of a BFILE, which must be in the description, and which READ reads
    /// only when the locator opened it (13-15, 13-16). One which it did not open is the point
    /// USQ008: refused by default; with the value measured on Oracle Database Free, the ending of
    /// ORA-22289 for the `operation` of DBMS_LOB which the database names (FILEREAD for READ,
    /// LOADFROMFILE for LOAD), which the caller gives with the notice of the point, also when
    /// nothing is left to read or load (measured too).
    fn open_file(&self, s: &Sql<M::Place>, h: &Host<M::Place>, handle: u64, what: &str, operation: &str) -> Done<(&'a [u8], Option<(Ending, Notice)>)> {
        let (d, f, found) = self.file(s, h, handle)?;
        let mut unopened = None;
        if !self.session.locators[&handle].is_open {
            let text = format!("not supported: {}, as {} did not open its BFILE: the manual says that a BFILE which READ reads must be, and does not say it of {what} (Pro*COBOL Programmer's Guide 10.2, 13-14, 13-16)", short(&s.text), h.name);
            let message = format!("ORA-22289: cannot perform {operation} operation on an unopened file or LOB");
            let notice = self.measured_lob("USQ008", self.decide("USQ008"), text, "ora-22289", Some(&message))?;
            unopened = Some((oracle_ending(22289, message), notice));
        }
        match found {
            Some(b) => Ok((&b.content, unopened)),
            None => wrong(format!("the file {f} of the DIRECTORY {d} is not in `bfiles` of the description of the input")),
        }
    }

    /// The ending of an error which DBMS_LOB documents for the equivalent of a statement (Pro*COBOL
    /// Programmer's Guide 10.2, 13-4: the statements of LOBs are "a functional equivalent to the
    /// PL/SQL interface", Table 13-1; PL/SQL Packages and Types Reference 19, DBMS_LOB), with the
    /// `message` which Oracle Database Free 23.26.4 gave with NLS_LANG in AMERICAN. With another
    /// language of NLS_LANG its text is not known, and the statement is refused before it is done.
    fn documented_error(&self, s: &Sql<M::Place>, code: i32, message: &str) -> Done<Result2> {
        self.documented_by(s, code, message, "PL/SQL Packages and Types Reference 19, DBMS_LOB; Pro*COBOL Programmer's Guide 10.2, 13-4")
    }

    /// The same for an error which the pages `documents` give for the statement.
    fn documented_by(&self, s: &Sql<M::Place>, code: i32, message: &str, documents: &str) -> Done<Result2> {
        let language = crate::sql::database::session_nls(self.description).or_else(wrong)?.map(|n| n.language);
        if let Some(language) = language.filter(|l| l != "AMERICAN") {
            return wrong(format!("not supported: {}, as the database gives ORA-{code} for it ({documents}): Oracle Database Free 23.26.4 gave \"{message}\" with NLS_LANG in AMERICAN; its text in {language}, which NLS_LANG asks for, was not measured", short(&s.text)));
        }
        Ok(Result2 { ending: oracle_ending(code, message.to_string()), ..Result2::default() })
    }

    /// The decision at the point `code` of a LOB statement which the database answers (USQ006 to
    /// USQ008, USQ060 to USQ062, `unspecified/sql.toml`), as `decided` (each caller asks with the literal code, which
    /// the registry test finds): the notice of the value measured on Oracle Database Free,
    /// which has to be `value`, for the caller to note when the statement takes that value, or the
    /// refusal at `place`. `message` is the text of
    /// the error which the database gave, if any, measured with NLS_LANG in AMERICAN: with another
    /// language of NLS_LANG its text is not known, and the place refuses at every level.
    fn measured_lob(&self, code: &str, decided: Result<Decision<'static>, String>, place: String, value: &str, message: Option<&str>) -> Done<Notice> {
        match decided {
            Err(defect) => wrong(format!("{place} ({defect})")),
            Ok(Decision::Refuse(r)) => wrong(r.with(&place)),
            Ok(Decision::Accept { value: taken, notice }) => {
                if taken != value {
                    return wrong(format!("{place} ({code}: the value {taken} cannot be taken here, which is a defect of Cobaltite)"));
                }
                if let Some(message) = message {
                    let language = crate::sql::database::session_nls(self.description).or_else(wrong)?.map(|n| n.language);
                    if let Some(language) = language.filter(|l| l != "AMERICAN") {
                        let version = notice.source.as_ref().map_or(String::new(), |s| format!(" {}", s.version));
                        return wrong(format!("{place} ({code}: Oracle Database Free{version} gave \"{message}\" with NLS_LANG in AMERICAN; its text in {language}, which NLS_LANG asks for, was not measured)"));
                    }
                }
                Ok(notice)
            }
        }
    }

    /// READ, in one piece, or by polling: when the amount is 0 or more than fits into the
    /// buffer, each READ gives the next piece, and that which reaches the end gives NOT FOUND,
    /// with the amount of the last piece (13-15).
    fn lob_read(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let src = Self::role(l, LobRole::Source).expect("READ has a source");
        let buffer = Self::role(l, LobRole::Buffer).expect("READ has a buffer");
        let amount_host = Self::role(l, LobRole::Amount).expect("READ has an amount");
        let amount = self.lob_number(s, amount_host)?;
        let at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
        let room = self.buffer_room(s, l, buffer)?;
        let (handle, kind) = self.locator(s, src)?;
        let mut unopened = None;
        let units: Vec<u32> = if kind == HandleKind::Bfile {
            let (content, closed) = self.open_file(s, src, handle, "READ", "FILEREAD")?;
            unopened = closed;
            content.iter().map(|&b| b as u32).collect()
        } else {
            let (_, i) = self.internal(s, src, "READ")?;
            self.session.lobs[i].units.clone()
        };
        let reading = self.session.locators[&handle].reading;
        let polling = reading.is_some() || amount == 0 || amount as usize > room;
        let start = reading.unwrap_or(at);
        let left = units.len().saturating_sub((start - 1) as usize);
        // As many as fit into the buffer, a character of a CLOB in its bytes of UTF-8.
        let wanted = if polling { left } else { left.min(amount as usize) };
        // A BFILE which its locator did not open (USQ008, measured): ORA-22289, also beyond its end
        // (`lob_read_on_database`); the amount and the buffer stay as they are.
        if let Some((ending, notice)) = unopened {
            cobaltite_rules::unspecified::note(&notice);
            return Ok(Result2 { ending, ..Result2::default() });
        }
        let mut taken = 0;
        let mut data = Vec::new();
        for &u in units.iter().skip((start - 1) as usize).take(wanted) {
            if kind == HandleKind::Blob || kind == HandleKind::Bfile {
                if data.len() == room {
                    break;
                }
                data.push(u as u8);
            } else {
                let c = char::from_u32(u).unwrap_or(char::REPLACEMENT_CHARACTER);
                let b = if c.is_ascii() { vec![c as u8] } else { self.host_bytes(c.encode_utf8(&mut [0; 4]), &buffer.name)? };
                if data.len() + b.len() > room {
                    break;
                }
                data.extend_from_slice(&b);
            }
            taken += 1;
        }
        if taken == 0 && wanted > 0 {
            return wrong(format!("not supported: {}, as {} has no room for a character", short(&s.text), buffer.name));
        }
        let at_end = taken == left;
        let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
        locator.reading = if polling && !at_end { Some(start + taken as u64) } else { None };
        let is_text = kind == HandleKind::Clob || kind == HandleKind::Nclob;
        if taken > 0 {
            self.put_buffer(buffer, &data, is_text)?;
        }
        self.put_number(amount_host, taken as u64)?;
        // The end is NOT FOUND when polling, or when there was nothing to read (13-15).
        if left == 0 || polling && at_end {
            let ending = Ending { code: not_found(self.description, s), message: Some("ORA-01403: no data found".into()), ..Ending::default() };
            return Ok(Result2 { ending, ..Result2::default() });
        }
        Ok(Result2::default())
    }

    /// WRITE, in one piece, or by polling with FIRST, NEXT and LAST, after which the amount is
    /// what was written; less than what FIRST wanted is an error (13-17).
    fn lob_write(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>, append: bool, piece: LobPiece) -> Done<()> {
        let dst = Self::role(l, LobRole::Target).expect("WRITE has a target");
        let buffer = Self::role(l, LobRole::Buffer).expect("WRITE has a buffer");
        let amount_host = Self::role(l, LobRole::Amount).expect("WRITE has an amount");
        let amount = self.lob_number(s, amount_host)?;
        let given_at = Self::role(l, LobRole::TargetAt);
        let (handle, kind) = self.locator(s, dst)?;
        if kind == HandleKind::Bfile {
            return self.lob_error(s, "a BFILE cannot be written", "13-14");
        }
        let (_, i) = self.changed(s, dst, "WRITE")?;
        let data = self.buffer_data(s, l, buffer, kind)?;
        let length = self.session.lobs[i].units.len() as u64;
        let writing = self.session.locators[&handle].writing.as_ref().map(|w| (w.at, w.written, w.wanted));
        let at = match (piece, writing) {
            (LobPiece::One | LobPiece::First, Some(_)) => {
                let place = format!("not supported: {}, as a WRITE by polling is not ended by LAST: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)", short(&s.text));
                return wrong(refused_at(self.decide("USQ001"), place));
            }
            (LobPiece::Next | LobPiece::Last, None) => {
                let place = format!("not supported: {}, as there is no WRITE FIRST before it: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)", short(&s.text));
                return wrong(refused_at(self.decide("USQ002"), place));
            }
            (LobPiece::Next | LobPiece::Last, Some(_)) if given_at.is_some() => {
                let place = format!("not supported: {}, as it has an offset, which the manual does not have for NEXT and LAST, whose data follow those of the WRITE before (Pro*COBOL Programmer's Guide 10.2, 13-20)", short(&s.text));
                return wrong(refused_at(self.decide("USQ003"), place));
            }
            (_, Some((at, ..))) => at,
            _ if append => length + 1,
            _ => self.offset(s, given_at)?,
        };
        let units: &[u32] = match piece {
            LobPiece::One if data.len() < amount as usize => {
                return self.lob_error(s, &format!("the buffer has {} units, less than the amount {amount}", data.len()), "13-17");
            }
            LobPiece::One => &data[..amount as usize],
            _ => &data,
        };
        let buffering = self.session.locators[&handle].buffering;
        // Through the buffers only at the end, or before it (13-7).
        if buffering && at > length + 1 {
            return self.lob_error(s, "with buffering it writes after the end of the LOB, which would need fillers", "13-7");
        }
        write_at(&mut self.session.lobs[i].units, at, units, filler(kind));
        let n = units.len() as u64;
        let session = self.session_of_lob(i);
        let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
        if buffering {
            locator.unflushed = true;
            locator.written_in = session;
        }
        match piece {
            LobPiece::One => self.put_number(amount_host, n)?,
            LobPiece::First => locator.writing = Some(Writing { at: at + n, written: n, wanted: amount }),
            LobPiece::Next => locator.writing = Some(Writing { at: at + n, written: writing.map_or(0, |w| w.1) + n, wanted: writing.map_or(0, |w| w.2) }),
            LobPiece::Last => {
                locator.writing = None;
                let (written, wanted) = (writing.map_or(0, |w| w.1) + n, writing.map_or(0, |w| w.2));
                self.put_number(amount_host, written)?;
                if written < wanted {
                    return self.lob_error(s, &format!("it wrote {written} in all, less than the amount {wanted} of WRITE FIRST"), "13-17");
                }
            }
        }
        Ok(())
    }

    /// DESCRIBE: each attribute into its host variable; SQLERRD(3) tells how many (13-18, 13-19).
    fn lob_describe(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let src = Self::role(l, LobRole::Source).expect("DESCRIBE has a source");
        let (handle, kind) = self.locator(s, src)?;
        let into: Vec<&Host<M::Place>> = l.hosts.iter().filter(|(r, _)| *r == LobRole::Into).map(|(_, h)| h).collect();
        let is_file = kind == HandleKind::Bfile;
        for (&attribute, &h) in l.attributes.iter().zip(&into) {
            let name = match attribute {
                LobAttribute::ChunkSize => "CHUNKSIZE",
                LobAttribute::Directory => "DIRECTORY",
                LobAttribute::FileExists => "FILEEXISTS",
                LobAttribute::FileName => "FILENAME",
                LobAttribute::IsOpen => "ISOPEN",
                LobAttribute::IsTemporary => "ISTEMPORARY",
                LobAttribute::Length => "LENGTH",
            };
            let for_files = matches!(attribute, LobAttribute::Directory | LobAttribute::FileExists | LobAttribute::FileName);
            let for_internal = matches!(attribute, LobAttribute::ChunkSize | LobAttribute::IsTemporary);
            if for_files && !is_file || for_internal && is_file {
                let what = if is_file { "BLOBs, CLOBs and NCLOBs" } else { "BFILEs" };
                return self.lob_error(s, &format!("{name} is only for {what}, and {} is a {}", src.name, kind_name(kind)), "Table 13-3");
            }
            let value: Value = match attribute {
                LobAttribute::ChunkSize => {
                    return wrong(format!("not supported: {}, as CHUNKSIZE is what the database chooses (Pro*COBOL Programmer's Guide 10.2, Table 13-3)", short(&s.text)));
                }
                LobAttribute::Directory | LobAttribute::FileName => {
                    let (d, f, _) = self.file(s, src, handle)?;
                    Value::Text(if attribute == LobAttribute::Directory { d } else { f })
                }
                LobAttribute::FileExists => Value::Number(Decimal::new(self.file(s, src, handle)?.2.is_some() as i128, 0)),
                LobAttribute::IsOpen if is_file => Value::Number(Decimal::new(self.session.locators[&handle].is_open as i128, 0)),
                LobAttribute::IsOpen => {
                    let (_, i) = self.internal(s, src, "DESCRIBE")?;
                    Value::Number(Decimal::new(self.session.lobs[i].open.is_some() as i128, 0))
                }
                LobAttribute::IsTemporary => {
                    let (_, i) = self.internal(s, src, "DESCRIBE")?;
                    Value::Number(Decimal::new((self.session.lobs[i].origin == Origin::Temporary) as i128, 0))
                }
                LobAttribute::Length if is_file => {
                    let (d, f, found) = self.file(s, src, handle)?;
                    match found {
                        Some(b) => Value::Number(Decimal::new(b.content.len() as i128, 0)),
                        None => return wrong(format!("the file {f} of the DIRECTORY {d} is not in `bfiles` of the description of the input")),
                    }
                }
                LobAttribute::Length => {
                    self.not_buffered(s, src, handle)?;
                    let (_, i) = self.internal(s, src, "DESCRIBE")?;
                    Value::Number(Decimal::new(self.session.lobs[i].units.len() as i128, 0))
                }
            };
            self.put_attribute(h, &value)?;
        }
        Ok(Result2 { count: Some(l.attributes.len()), ..Result2::default() })
    }

    /// The name of an attribute of DESCRIBE, and whether it is only for BFILEs, or only for the
    /// others (Table 13-3).
    fn attribute(attribute: LobAttribute) -> (&'static str, Option<bool>) {
        match attribute {
            LobAttribute::ChunkSize => ("CHUNKSIZE", Some(false)),
            LobAttribute::Directory => ("DIRECTORY", Some(true)),
            LobAttribute::FileExists => ("FILEEXISTS", Some(true)),
            LobAttribute::FileName => ("FILENAME", Some(true)),
            LobAttribute::IsOpen => ("ISOPEN", None),
            LobAttribute::IsTemporary => ("ISTEMPORARY", Some(false)),
            LobAttribute::Length => ("LENGTH", None),
        }
    }

    /// Puts an attribute of DESCRIBE into its host variable: a text which is cut has its length
    /// in the indicator (13-19).
    fn put_attribute(&mut self, h: &Host<M::Place>, value: &Value) -> Done<()> {
        let mut indicated = 0;
        match value {
            Value::Text(t) => {
                let room = match &h.value {
                    HostValue::Varying { text, .. } => self.m.size(text)?,
                    HostValue::Item(p) => self.m.size(p)?,
                };
                if t.len() > room {
                    indicated = t.len() as i128;
                    let end = (0..=room).rev().find(|&n| t.is_char_boundary(n)).unwrap_or(0);
                    self.set_host(h, &Value::Text(t[..end].to_string()))?;
                    self.truncated = true;
                } else {
                    self.set_host(h, value)?;
                }
            }
            _ => self.set_host(h, value)?,
        }
        if let Some(i) = &h.indicator {
            self.set_place(i, &Value::Number(Decimal::new(indicated, 0)))?;
        }
        Ok(())
    }
}