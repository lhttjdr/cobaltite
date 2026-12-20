//! An interpreter of PL/SQL: the blocks of `EXEC SQL EXECUTE ... END-EXEC` of Pro*COBOL, by the
//! PL/SQL Language Reference ("LR") of each release, 23 first, as Oracle Database Free 23 is what
//! it is checked against. Whatever a block does which the interpreter does not do yet, or which
//! the manual does not tell, is refused, never guessed.
//!
//! A block comes as Pro*COBOL gives it to the database: its host variables are bind variables
//! `:1`, `:2` and so on, in the order of their first place, with their values in [`Bind`]s, which
//! the block changes to what it gives back. Its statements of SQL go to a [`Sql`]: the database of
//! the program, or the answers of the description of the input which stand for it.
//!
//! The text is read when the block is executed, as a block of dynamic SQL is only known then:
//! [`lexer`] and [`parser`] make an [`ast`], which [`run`] executes. The grammar of the
//! compiler, SQL.kg, is the authority on what is PL/SQL; a test sees to it that this parser takes
//! nothing which that grammar does not.

pub mod ast;
pub mod cases;
pub mod convert;
pub mod datetime;
pub mod lexer;
pub mod number;
pub mod parser;
pub mod reserved;
mod run;
pub mod value;

pub use number::Number;
pub use run::{run, Options};

/// A value of a host variable for a statement, or which a block of PL/SQL gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    /// As a text, `None` for NULL.
    pub value: Option<String>,
    /// It is of a numeric host variable, and so a NUMBER for the database.
    pub number: bool,
}

/// Why a statement failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// ORA-n: the number, and the message, with ORA-n in front.
    Database { code: i32, message: String },
    /// What is not supported, which is refused.
    Refused(String),
}

pub type Answered<T> = Result<T, Failed>;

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
    /// which it is.
    pub binds: &'t [(String, Bind)],
    /// A query, whose rows are wanted.
    pub query: bool,
}

/// What executes the statements of SQL of a block: the database of the program, or the answers
/// of the description of the input which stand for it. [`NoSql`] is that of a run without either.
pub trait Sql {
    /// Parses a statement, as the compilation of the block does (LR 23, Appendix B, "PL/SQL Name
    /// Resolution": the names in it are those of SQL first). `Err` if it cannot be parsed here,
    /// which is so without a database.
    fn parse(&mut self, text: &str) -> Answered<Checked>;
    fn execute(&mut self, statement: &Statement) -> Answered<Executed>;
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
