//! [`Database`] whose blocks of PL/SQL the interpreter of cobaltite-plsql executes: with a database,
//! when `[database]` has `plsql = "interpreter"`, the other statements go to that database; without
//! one, it executes only the blocks which have no answer in the description of the input, and
//! their SQL is refused (input.md, "PL/SQL without Oracle").

use std::collections::HashMap;

use cobaltite_plsql::{NoSql, Options, Session};

use super::database::{Answered, Bind, Bound, Database, Described, Failed, Scroll};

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

/// The release of Oracle for the interpreter, from that of Pro*COBOL (major * 100 + minor): only
/// 23 and 26, whose reserved words are the same (Table D-1 of the PL/SQL Language Reference 23
/// and 26), and which the cases of the interpreter are checked for, against Oracle AI Database
/// 26ai Free.
pub fn version_of(release: u16) -> Result<String, String> {
    match release {
        2300 => Ok("23".into()),
        2600 => Ok("26".into()),
        r => Err(format!(
            "not supported yet in PL/SQL: blocks of Pro*COBOL {}.{}, as the interpreter of PL/SQL is checked for 23 and 26 only",
            r / 100,
            r % 100
        )),
    }
}

impl Interpreted {
    pub fn new(inner: Option<Box<dyn Database>>, release: u16) -> Result<Interpreted, String> {
        Ok(Interpreted { inner, options: Options { version: version_of(release)? }, sessions: HashMap::new(), connection: String::new() })
    }

    fn inner(&mut self) -> Answered<&mut Box<dyn Database>> {
        self.inner.as_mut().ok_or_else(|| Failed::Refused("not supported without a database: statements of SQL, which only blocks of PL/SQL without an answer are executed without".into()))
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

    fn returning(&mut self, text: &str, binds: &[Bind], into: &[bool]) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        self.inner()?.returning(text, binds, into)
    }

    fn describe(&mut self, text: &str) -> Answered<Vec<Described>> {
        // A query is the database's to describe.
        self.inner()?.describe(text)
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind], scrollable: bool) -> Answered<()> {
        self.inner()?.open(cursor, text, binds, scrollable)
    }

    fn scroll(&mut self, cursor: &str, to: Scroll) -> Answered<Option<(Vec<crate::Cell>, u64)>> {
        self.inner()?.scroll(cursor, to)
    }

    fn fetch(&mut self, cursor: &str, n: usize) -> Answered<Vec<Vec<crate::Cell>>> {
        self.inner()?.fetch(cursor, n)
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
}
