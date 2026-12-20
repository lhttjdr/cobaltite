//! What the grammars, the database of Pro*COBOL and the interpreter of PL/SQL share, so that the
//! grammars do not depend on the interpreter: the reserved words of PL/SQL, which the grammar of
//! EXEC SQL refuses as names, and the values of host variables and the failures of statements,
//! which the database and the interpreter both take and give.

pub mod reserved;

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
