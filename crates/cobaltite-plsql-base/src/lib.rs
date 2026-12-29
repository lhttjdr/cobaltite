//! What the grammars, the database of Pro*COBOL and the interpreter of PL/SQL share, so that the
//! grammars do not depend on the interpreter: the reserved words of PL/SQL, which the grammar of
//! EXEC SQL refuses as names, and the values of host variables and the failures of statements,
//! which the database and the interpreter both take and give.

pub mod reserved;

/// A value of a host variable for a statement, or which a block of PL/SQL gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    /// As a text, `None` for NULL: a NUMBER as its digits, a DATE as `YYYY-MM-DD HH:MI:SS` (with
    /// `-` before a year BC), a BOOLEAN as `TRUE` or `FALSE`, a locator of a LOB as its handle in
    /// the program, as digits.
    pub value: Option<String>,
    /// What the database takes it as.
    pub kind: BindKind,
}

/// The type of a bind variable for the database.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BindKind {
    /// A VARCHAR2, which the database converts where it wants another type.
    #[default]
    Text,
    /// A CHAR of this many bytes, with its trailing blanks: a `PIC X` host variable with
    /// PICX=CHARF, the default, and one of `EXEC SQL VAR ... IS CHARF` (or CHAR, which is CHARF
    /// then), which Pro*COBOL sends as CHARF (96), a fixed-length text which keeps its trailing
    /// blanks on input (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25; Table 4-2 on 4-3). The
    /// database compares it blank-padded with a CHAR (SQL Language Reference 23, "Blank-Padded and
    /// Nonpadded Comparison Semantics"), and a block of PL/SQL has it as a CHAR of that size.
    Char(u32),
    /// A NUMBER, of a numeric host variable.
    Number,
    /// A DATE, of a host variable of `EXEC SQL VAR ... IS DATE` (Pro*COBOL Programmer's Guide
    /// 10.2, 4-4, 4-34).
    Date,
    /// A BOOLEAN, of a host variable of `EXEC SQL VAR ... IS BOOLEAN` (Pro*COBOL Programmer's
    /// Guide 23, 4.1.2.24).
    Boolean,
    /// A RAW, of the bytes of a host variable which a descriptor or the SQLDA of Method 4 gives
    /// the external datatype RAW (23), LONG RAW (24), VARRAW (15) or LONG VARRAW (95), as their
    /// hexadecimal characters (Pro*COBOL Programmer's Guide 10.2, Table 11-2 on 11-12).
    Raw,
    /// A locator of a LOB, of its type (Pro*COBOL Programmer's Guide 10.2, 13-5, 13-8).
    Locator(LobType),
    /// An NVARCHAR2, of a PIC N host variable: with CHARSET_PICN=NCHAR_CHARSET, the default, "the
    /// PIC N bind or define buffer is converted according to server-side National Character Set"
    /// (Pro*COBOL Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2 on 4-34). Its
    /// characters are in the client character set of NLS_NCHAR (12.2, 4.9 on 4-32), AL16UTF16 for
    /// PIC N here; `Bind` has them as a text.
    National,
    /// The text, in the default format of the session, of a column with a time zone which a statement of a block got from the
    /// database; no bind variable has this kind.
    Zoned(Zoned),
}

/// What a column with a time zone is, for what its text leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoned {
    /// TIMESTAMP WITH TIME ZONE, by NLS_TIMESTAMP_TZ_FORMAT.
    Zone,
    /// TIMESTAMP WITH LOCAL TIME ZONE, by NLS_TIMESTAMP_FORMAT.
    Local,
    /// SYSTIMESTAMP or CURRENT_TIMESTAMP alone: as `Zone`, but its century is that of now.
    Now,
}

/// The type of a LOB whose locator is a bind variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LobType {
    Blob,
    Clob,
    Nclob,
    Bfile,
}

impl BindKind {
    /// Of a numeric host variable, or not: text.
    pub fn of_number(number: bool) -> BindKind {
        if number { BindKind::Number } else { BindKind::Text }
    }
}

impl Bind {
    /// It is a NUMBER.
    pub fn is_number(&self) -> bool {
        self.kind == BindKind::Number
    }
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
