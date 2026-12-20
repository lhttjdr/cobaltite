//! [`Database`] whose blocks of PL/SQL the interpreter of cobaltite-plsql executes, of
//! `plsql = "interpreter"` of `[database]`: with `connect`, the other statements go to that
//! database; without it the answers of the description of the input have them, and only the
//! blocks come here. The SQL in a block is refused yet (input.md, "The interpreter of PL/SQL").

use std::collections::HashMap;

use cobaltite_plsql::{NoSql, Options, Session};

use super::database::{Answered, Bind, Bound, Database, Described, Failed, LobDone, LobKind, LobOp, Returning, Scroll};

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
        if super::is_plsql_block(text) {
            // Its SQL is for the database of the program, which a later unit gives it.
            let session = self.sessions.entry(self.connection.clone()).or_default();
            return cobaltite_plsql::run(text, binds, &mut NoSql, session, &self.options);
        }
        self.inner()?.execute(text, binds)
    }

    fn execute_block(&mut self, _text: &str, binds: &mut [Bound]) -> Answered<u64> {
        // `cobaltite_plsql::run` binds only scalars.
        if binds.iter().any(|b| matches!(b, Bound::Cursor(_))) {
            return Err(Failed::Refused("not supported yet in PL/SQL: a block which a cursor variable is passed to, as the interpreter of PL/SQL has no cursor variables yet".into()));
        }
        Err(Failed::Refused("not supported yet in PL/SQL: a block which a host table is passed to, as the interpreter of PL/SQL has no host tables".into()))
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

    fn describe(&mut self, text: &str) -> Answered<Vec<Described>> {
        // A query is the database's to describe.
        self.inner()?.describe(text)
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind], scrollable: bool, locators: &[bool]) -> Answered<()> {
        self.inner()?.open(cursor, text, binds, scrollable, locators)
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<(u64, LobKind)>]) -> Answered<Option<(Vec<crate::Cell>, u64)>> {
        self.inner()?.scroll(cursor, to, into)
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<(u64, LobKind)>]) -> Answered<Vec<Vec<crate::Cell>>> {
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

    fn select_lobs(&mut self, text: &str, binds: &[Bind], into: &[Option<(u64, LobKind)>], most: usize) -> Answered<Vec<Vec<crate::Cell>>> {
        self.inner()?.select_lobs(text, binds, into, most)
    }

    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        self.inner()?.lob(op)
    }
}
