//! An interpreter of PL/SQL: the blocks of `EXEC SQL EXECUTE ... END-EXEC` of Pro*COBOL, by the
//! PL/SQL Language Reference ("LR") of each release, 23 first, as Oracle Database Free 23 is what
//! it is checked against. Whatever a block does which the interpreter does not do yet, or which
//! the manual does not tell, is refused, never guessed.
//!
//! A block comes as Pro*COBOL gives it to the database: its host variables are bind variables
//! `:1`, `:2` and so on, in the order of their first place, with their values in [`Bind`]s, which
//! the block changes to what it gives back. Its statements of SQL go to a [`Sql`], which is the
//! same database as that of the program; without one only blocks without SQL run.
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
pub use run::{run, Options, Session};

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

/// What executes the statements of SQL of a block: the database of the program. Nothing yet,
/// as the units with SQL come later; [`NoSql`] is that of a run without a database.
pub trait Sql {}

/// Without a database: a block with SQL is refused.
pub struct NoSql;

impl Sql for NoSql {}
