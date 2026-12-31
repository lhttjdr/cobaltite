//! An interpreter of PL/SQL: the blocks of `EXEC SQL EXECUTE ... END-EXEC` of Pro*COBOL, by the
//! PL/SQL Language Reference ("LR") of each release, 23 first, as Oracle Database Free 23 is what
//! it is checked against. Whatever a block does which the interpreter does not do yet, or which
//! the manual does not tell, is refused, never guessed.
//!
//! A block comes as Pro*COBOL gives it to the database: its host variables are bind variables
//! `:1`, `:2` and so on, in the order of their first place, with their values in [`Bind`]s (or,
//! for host tables, in [`BlockBind::Table`]s), which the block changes to what it gives back. Its
//! statements of SQL go to a [`Sql`]: the database of the program, or the answers of the
//! description of the input which stand for it.
//!
//! The text is read when the block is executed, as a block of dynamic SQL is only known then:
//! [`lexer`] and [`parser`] make an [`ast`], which [`run`] executes. The grammar of the
//! compiler, SQL.kg, is the authority on what is PL/SQL; a test sees to it that this parser takes
//! nothing which that grammar does not.

pub mod ast;
mod case_map;
mod charset;
pub mod cases;
pub mod convert;
pub mod datetime;
mod elementary;
pub mod lexer;
mod math;
pub mod number;
pub mod parser;
mod run;
pub mod value;
pub mod zones;

pub use convert::{measured_taken, Basis, SessionFormats};
pub use charset::{DatabaseCharset, Encode};
pub use number::Number;
pub use run::{clock_columns, create, database_error, drop_object, is_alter_session, only_the_database_has, parameters_read, run, run_block, BlockBind, CALL_NOT_FOUND, Options, OUT_CHAR, Session, TableKind, UNDEFINED_INTO, USERENV, USING_IN_OUT, UsingInOut};
// Shared with the grammars and the database, which do not depend on the interpreter.
pub use cobaltite_plsql_base::{reserved, Answered, Bind, BindKind, Failed, LobType, Zoned};

/// What the database tells of a statement of SQL which it parsed, without executing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checked {
    /// It is one; for a query, the type code of each column (DBMS_SQL.DESCRIBE_COLUMNS: 1
    /// VARCHAR2, 2 NUMBER, 96 CHAR, 12 DATE and the others).
    Statement { columns: Vec<i32> },
    /// ORA-n, its message, and the offset in the text, in bytes from 0, where it is
    /// (DBMS_SQL.LAST_ERROR_POSITION).
    Error { code: i32, message: String, offset: usize },
}

/// What a statement of SQL did: the rows of a query, at most two, as a SELECT INTO needs no more
/// to know whether it has one; or the rows which INSERT, UPDATE, DELETE or MERGE processed.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Executed {
    pub rows: Vec<Vec<Bind>>,
    pub count: u64,
}

/// A statement of SQL of a block, for the database of the program.
pub struct Statement<'t> {
    /// The text for the database: its bind variables `:1`, `:2` and so on, one for each value,
    /// and no INTO of a SELECT.
    pub text: &'t str,
    /// The text as the block has it, with its INTO and its own bind variables, which an answer
    /// of the description of the input is for.
    pub written: &'t str,
    /// The value of each bind variable of `text`, and the name of the bind variable of the block
    /// which it is. For a dynamic statement, the names are those of its placeholders, in order.
    pub binds: &'t [(String, Bind)],
    /// A query, whose rows are wanted.
    pub query: bool,
    /// A statement of dynamic SQL (EXECUTE IMMEDIATE, OPEN FOR a string): its text is not the
    /// block's, its placeholders are positional, and an answer of the description of the input
    /// finds its bind variables by those placeholder names, not by host variables.
    pub dynamic: bool,
}

/// What a statement of SQL with RETURNING INTO gives back, for each column returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnKind {
    Number,
    Text,
    Boolean,
    /// A DATE, as `BindKind::Date` has it.
    Date,
}

impl ReturnKind {
    /// For a target of a text or date type.
    pub(crate) fn of(ty: &value::Type) -> ReturnKind {
        match ty {
            value::Type::Date => ReturnKind::Date,
            _ => ReturnKind::Text,
        }
    }
}

/// A column of a query of SQL: its name, and its type code as DBMS_SQL.DESCRIBE_COLUMNS gives
/// it (1 VARCHAR2, 2 NUMBER, 96 CHAR, 12 DATE and the others).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub code: i32,
    /// The maximum length in bytes (OCI_ATTR_DATA_SIZE, from a database; from a description's
    /// oracle-length); of a national text, in characters.
    pub size: i64,
    /// Of a NUMBER, its precision and scale when given.
    pub precision: Option<i64>,
    pub scale: Option<i64>,
    /// A text of the national character set, NCHAR (96) or NVARCHAR2 (1): NATIONAL_CHARACTER 2
    /// (Pro*COBOL Programmer's Guide 10.2, Table 10-4 on 10-12).
    pub national: bool,
}

/// What executes the statements of SQL of a block: the database of the program, or the answers
/// of the description of the input which stand for it. [`NoSql`] is that of a run without either.
pub trait Sql {
    /// Parses a statement, as the compilation of the block does (LR 23, Appendix B, "PL/SQL Name
    /// Resolution": the names in it are those of SQL first). `Err` if it cannot be parsed here,
    /// which is so without a database.
    fn parse(&mut self, text: &str) -> Answered<Checked>;
    fn execute(&mut self, statement: &Statement) -> Answered<Executed>;
    /// Executes a query and gives all its rows, for BULK COLLECT (LR 23, ch. 13), where
    /// [`Sql::execute`] need give at most two. `count` is the number of rows.
    fn execute_bulk(&mut self, statement: &Statement) -> Answered<Executed> {
        self.execute(statement)
    }
    /// The columns of a query of SQL, by name and type, for a cursor FOR loop.
    fn describe(&mut self, _text: &str) -> Answered<Vec<Column>> {
        Err(Failed::Refused(WITHOUT.into()))
    }
    /// Opens a cursor for `statement`, a query, with the values of its bind variables; the handle
    /// is for [`Sql::fetch`] and [`Sql::close`]. `Err` if no database is there, or if the query
    /// fails.
    fn open(&mut self, _statement: &Statement) -> Answered<u64> {
        Err(Failed::Refused(WITHOUT.into()))
    }
    /// The next row of the cursor, or `None` when there are no more rows.
    fn fetch(&mut self, _cursor: u64) -> Answered<Option<Vec<Bind>>> {
        Err(Failed::Refused(WITHOUT.into()))
    }
    fn close(&mut self, _cursor: u64) -> Answered<()> {
        Err(Failed::Refused(WITHOUT.into()))
    }
    /// Executes `statement` with a RETURNING INTO clause: the placeholders of `text` which
    /// `binds` do not fill are those of the RETURNING INTO clause, one for each kind in `kinds`;
    /// gives the rows which the statement processed and, for each of them, the values returned.
    /// `kept` is the rows which it may return without being undone, as PL/SQL undoes a statement
    /// which fails: 1 for a statement of its own and for the first iteration of a FORALL, 0 for
    /// the later iterations of a FORALL (measured on Oracle AI Database 26ai Free 23.26.4: the
    /// second iteration which returns a row raises ORA-01422 and its changes are undone).
    fn execute_returning(&mut self, _statement: &Statement, _kinds: &[ReturnKind], _kept: u64) -> Answered<(u64, Vec<Vec<Bind>>)> {
        Err(Failed::Refused(WITHOUT.into()))
    }
    /// Executes `statement` with a RETURNING BULK COLLECT INTO clause (LR 23, ch. 13, "BULK
    /// COLLECT Clause"; ch. 14, "RETURNING INTO Clause"): as [`Sql::execute_returning`], with the
    /// values of every row which the statement processed, which are put into collections. More
    /// than one row is not an error.
    /// `held` is the rows which the targets hold, the smallest LIMIT of a varray among them: with
    /// more the statement is undone, as PL/SQL undoes a statement which fails (ORA-22165, measured
    /// on Oracle Free 23.26.4).
    fn execute_returning_bulk(&mut self, statement: &Statement, kinds: &[ReturnKind], _held: Option<u64>) -> Answered<(u64, Vec<Vec<Bind>>)> {
        self.execute_returning(statement, kinds, u64::MAX)
    }

    /// The value of a session function: USER, UID, SYS_GUID, or SYS_CONTEXT(namespace, attribute)
    /// for the namespace USERENV (SQL Language Reference 23, chapter 7). The database has it; the
    /// description of the input in `[database.session]`; [`NoSql`] refuses it.
    fn session(&mut self, ask: SessionAsk<'_>) -> Answered<SessionValue> {
        Err(Failed::Refused(format!(
            "not supported without a database: {}, which only the database or [database.session] of the description of the input gives",
            ask.named()
        )))
    }

    /// SESSIONTIMEZONE of the database for the time zones of a block, as text: an offset such
    /// as '+02:00', or a region name. A new session of Oracle Database Free 23.26.4 has '+00:00'
    /// (measured), which is the answer without a database.
    fn session_timezone(&mut self) -> Answered<String> {
        Ok("+00:00".into())
    }
    /// DBTIMEZONE of the database, as text; '+00:00' for a new session of Oracle Database Free
    /// 23.26.4 (measured).
    fn database_timezone(&mut self) -> Answered<String> {
        Ok("+00:00".into())
    }
    /// SYSTIMESTAMP of the database as `YYYY-MM-DD HH24:MI:SS.FF9 TZH:TZM`: the clock and the time zone "of the system on which the
    /// database resides" (SQL Language Reference 19, ch. 7, SYSTIMESTAMP), which is not DBTIMEZONE. `None` without a database: the clock of
    /// this machine, in +00:00.
    fn system_time(&mut self) -> Answered<Option<String>> {
        Ok(None)
    }

    /// The formats, characters and date language of the session (NLS_SESSION_PARAMETERS), which conversions without a format go by.
    /// `None` without a database: those of [`Options::formats`].
    fn formats(&mut self) -> Answered<Option<SessionFormats>> {
        Ok(None)
    }

    /// Whether the database has a unit, or another object, of the name `name` of a block, `X` or `X.Y`, which the interpreter does
    /// not have; `false` without a database.
    fn knows(&mut self, _name: &str) -> Answered<bool> {
        Ok(false)
    }

    /// The type (OBJECT_TYPE of ALL_OBJECTS, such as `PROCEDURE` or `TABLE`) of the object of the current schema whose name a CREATE of a
    /// procedure, function or package named `name` would take, which is as in the dictionary; `None` where there is none, and without a
    /// database.
    fn owns(&mut self, _name: &str) -> Answered<Option<String>> {
        Ok(None)
    }

    /// A block begins, also one of EXECUTE IMMEDIATE within another: [`Sql::end_block`] ends the innermost.
    fn begin_block(&mut self) {}

    /// The block ended. One which `failed`, with an exception which no handler took or with a refusal, leaves nothing of what it changed
    /// since its last COMMIT or ROLLBACK, as the database undoes a statement which fails (measured on Oracle Database Free 23.26.4).
    fn end_block(&mut self, _failed: bool) -> Answered<()> {
        Ok(())
    }
}

/// What a session function asks of the database or of `[database.session]` of the description of
/// the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionAsk<'a> {
    /// USER: the name of the session user.
    User,
    /// UID: the integer which identifies the session user.
    Uid,
    /// SYS_GUID: 16 bytes which only the database makes.
    Guid,
    /// SYS_CONTEXT(namespace, attribute), with both as the block writes them: the namespace
    /// USERENV has the fixed parameters of [`USERENV`], which the interpreter checks; another
    /// namespace is the database's (its contexts are created there).
    Context { namespace: &'a str, attribute: &'a str },
}

impl SessionAsk<'_> {
    /// The function as a message names it.
    pub fn named(&self) -> String {
        match self {
            SessionAsk::User => "USER".into(),
            SessionAsk::Uid => "UID".into(),
            SessionAsk::Guid => "SYS_GUID".into(),
            SessionAsk::Context { namespace, attribute } => format!("SYS_CONTEXT('{namespace}', '{attribute}')"),
        }
    }
}

/// The value of a session function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionValue {
    /// NULL.
    Null,
    Text(String),
    Integer(i64),
    /// The 16 bytes of SYS_GUID.
    Raw([u8; 16]),
}

/// Without a database: a block with SQL is refused.
pub struct NoSql;

const WITHOUT: &str = "not supported without a database: statements of SQL in a block of PL/SQL";

impl Sql for NoSql {
    fn parse(&mut self, _text: &str) -> Answered<Checked> {
        Err(Failed::Refused(WITHOUT.into()))
    }

    fn execute(&mut self, _statement: &Statement) -> Answered<Executed> {
        Err(Failed::Refused(WITHOUT.into()))
    }
}
