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
mod run;
pub mod value;

pub use number::Number;
pub use run::{run, Options, Session};
// Shared with the grammars and the database, which do not depend on the interpreter.
pub use cobaltite_plsql_base::{reserved, Answered, Bind, BindKind, Failed};

/// What executes the statements of SQL of a block: the database of the program. Nothing yet,
/// as the units with SQL come later; [`NoSql`] is that of a run without a database.
pub trait Sql {}

/// Without a database: a block with SQL is refused.
pub struct NoSql;

impl Sql for NoSql {}
