//! A database which executes the SQL statements of Pro*COBOL, in place of the answers of a
//! description of the input: `[database]` there.
//!
//! [`Database`] is what is asked of it, statement by statement. A cursor is opened without
//! fetching anything, and each FETCH gets its own rows from it, so that an error of a row, and
//! what its select list does, such as NEXTVAL of a sequence, comes with the FETCH of that row, as
//! with Pro*COBOL. A SELECT INTO is a cursor of its own, from which one row more than it can take
//! is fetched, to tell whether there are too many. A block of PL/SQL is one statement: whatever
//! executes it, Oracle Database or one day an interpreter of PL/SQL which gives its own SQL
//! statements to another [`Database`], it gives back the values of its host variables.
//!
//! The text which the database gets is that of the program, with each host variable, and its
//! indicator, replaced by a bind variable `:1`, `:2` and so on, in their order; and without the
//! INTO of a query, whose host variables get the rows.

use crate::{Cell, LongNumber, Value};
use cobaltite_runtime::Decimal;

pub use cobaltite_plsql_base::{BindKind, LobType};

/// A text which a [`Database`] takes or gives: the bytes of the character set in which its
/// connection is made, that of NLS_LANG for the connection of the program, as OCI makes it for
/// Pro*COBOL (Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34; Database Globalization Support
/// Guide 19, "Should the NLS_LANG Setting Match the Database Character Set?", GUID-372A5104), and
/// UTF-8 for the inner connection of the interpreter of PL/SQL. They are not the bytes of a RAW,
/// which are `Value::Bytes`; the database converts them where its own character set is another.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Chars(pub Vec<u8>);

impl Chars {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The text, if it is ASCII, which is the same bytes in every character set of the client.
    pub fn ascii(&self) -> Option<&str> {
        match self.0.is_ascii() {
            true => std::str::from_utf8(&self.0).ok(),
            false => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The bytes of a text for a connection in UTF-8, as the inner one of the interpreter of
    /// PL/SQL. For a connection in the character set of NLS_LANG a text is encoded in it
    /// ([`Texts::put`]); only ASCII is the same bytes there (`From<&str>`).
    pub fn utf8(text: impl AsRef<str>) -> Chars {
        Chars(text.as_ref().as_bytes().to_vec())
    }
}

/// The bytes of a text which is ASCII, such as the digits of a NUMBER or a statement of
/// Cobaltite: the same in every character set of the client. Any other text is
/// [`Chars::utf8`] or encoded with [`Texts::put`].
impl From<&str> for Chars {
    fn from(text: &str) -> Chars {
        debug_assert!(text.is_ascii(), "Chars::from takes ASCII; for UTF-8 use Chars::utf8: {text:?}");
        Chars(text.as_bytes().to_vec())
    }
}

impl From<String> for Chars {
    fn from(text: String) -> Chars {
        debug_assert!(text.is_ascii(), "Chars::from takes ASCII; for UTF-8 use Chars::utf8: {text:?}");
        Chars(text.into_bytes())
    }
}

/// ASCII as its text, anything else as its bytes in hexadecimal, as `X'8790'`.
impl std::fmt::Debug for Chars {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.ascii() {
            Some(t) => write!(f, "{t:?}"),
            None => write!(f, "X'{}'", hex(&self.0)),
        }
    }
}

/// A bind variable for the database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    /// `None` for NULL. A text as its [`Chars`]; a national text (`BindKind::National`) as the
    /// bytes of AL16UTF16 which its PIC N host variable has ([`national_chars`]), whatever the
    /// character set of the connection; the others as the ASCII texts which `Bind` of
    /// cobaltite-plsql-base has: a NUMBER as its digits, a DATE as `YYYY-MM-DD HH:MI:SS` (with `-`
    /// before a year BC), a BOOLEAN as `TRUE` or `FALSE`, a RAW as the hexadecimal characters of
    /// its bytes, a locator of a LOB as its handle in the program.
    pub value: Option<Chars>,
    /// What the database takes it as.
    pub kind: BindKind,
    /// The declared length in bytes of the host variable of a text (`BindKind::Text`) which is a
    /// `PIC X`, up to which a block of PL/SQL or CALL can give it a value, also where the one which
    /// goes in is shorter, as its trailing blanks do not go (Pro*COBOL Programmer's Guide 10.2,
    /// VARCHAR2 on 4-7 and 4-8, 4-23; T0571). 0 where only the value sizes the bind: a VARCHAR,
    /// whose length field the program sets to its maximum before the block (6-1, 6-2, 6-8), and
    /// the other kinds. For a RAW of EXEC SQL VAR VARRAW or LONG VARRAW the most of its data, which
    /// sizes no bind, but tells whether the length field is less (`short_raw`, T0526).
    pub declared: u32,
}

impl Bind {
    /// It is a NUMBER.
    pub fn is_number(&self) -> bool {
        self.kind == BindKind::Number
    }
}

/// Why the column `n` (from 1), a LONG, a LONG RAW or a CLOB, is refused for a PIC N host
/// variable: Pro*COBOL gets it in the national character set (CHARSET_PICN=NCHAR_CHARSET, the
/// default: Pro*COBOL Developer's Guide 26, 14.8.5), but it is not defined in it, as an NVARCHAR2 is
/// (`oracle::national_define`), and comes in the character set of NLS_LANG, which lacks characters
/// that the database may have. The same in Java (`CobolDatabase.nationalRefused`).
pub fn national_refused(n: usize) -> String {
    format!(
        "not supported with a database yet: the column {n}, a LONG, a LONG RAW or a CLOB, into a PIC N host variable, which Pro*COBOL gets in the \
         national character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), while it comes in the character \
         set of NLS_LANG here; TO_NCHAR makes it national"
    )
}

/// The bytes of a national text (`BindKind::National`): AL16UTF16, which is UTF-16 with the high
/// byte first, as a PIC N host variable holds it here (`cobaltite_runtime::characters_of_national`;
/// Pro*COBOL Programmer's Guide 12.2, 4.9 on 4-32: "AL16UTF16 can be used with PIC N").
pub fn national_chars(text: &str) -> Chars {
    Chars(text.encode_utf16().flat_map(u16::to_be_bytes).collect())
}

/// The characters of the bytes of a national text ([`national_chars`]), strictly: an odd number of
/// bytes, or half of a surrogate pair alone, is refused, as it is no character.
pub fn national_text(chars: &Chars) -> Result<String, String> {
    let bytes = chars.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err(format!("the national text X'{}' has an odd number of bytes, so that it is no AL16UTF16", hex(bytes)));
    }
    let units: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect();
    String::from_utf16(&units).map_err(|_| format!("the national text X'{}' has half of a surrogate pair alone, so that it is no AL16UTF16", hex(bytes)))
}

/// Why a statement failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// ORA-n: the number, and the message with ORA-n in front, as the database gave it, in the
    /// character set of the connection.
    /// `offset` is the offset of a parse error which the database gave (`dpiErrorInfo.offset` of ODPI-C), for SQLERRD(5) of
    /// Pro*COBOL (Programmer's Guide 19, 8.3.3.4, p. 8-7), with the text which it parsed where [`Offset::text`] has it.
    Database { code: i32, message: Chars, offset: Option<Offset> },
    /// What is not supported, which is refused: a message of Cobaltite.
    Refused(String),
}

/// Where the database found the error of a statement: the offset which it gives, in bytes of `text`, the text of SQL which
/// it parsed (`dpiErrorInfo.offset` of ODPI-C, 0 also for an error which is no parse error). `text` is `None` where it is
/// not known which text the database had, as for a FETCH or a statement with host tables (whose offset is that of a
/// row), and the offset is then not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offset {
    pub at: u32,
    pub text: Option<String>,
}

pub type Answered<T> = Result<T, Failed>;

/// What a fetch of rows gave: the rows, and whether it ended well. With an error the rows are those before its row.
pub type Fetched = (Vec<Vec<Cell>>, Answered<()>);

/// The rows of a fetch for a caller to whom those before the row of an error are of no use.
pub fn all_rows((rows, ended): Fetched) -> Answered<Vec<Vec<Cell>>> {
    ended.map(|()| rows)
}

/// Where a FETCH moves a scrollable cursor (Pro*COBOL Programmer's Guide 23, 5.6.1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    Next,
    Prior,
    First,
    Last,
    Current,
    Absolute(i64),
    Relative(i64),
}

/// A bind variable of a block of PL/SQL with host tables: one host variable, or a host table
/// bound to a PL/SQL table parameter (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    /// One host variable, as a [`Bind`].
    One(Bind),
    /// A host table: one value for each element which is passed, `None` for NULL, of the type
    /// which Pro*COBOL binds it as. `declared`: the bytes of an element of the host table for a text
    /// which is no VARCHAR, else 0, as [`Bind::declared`] (T0569).
    Table { kind: TableKind, elements: Vec<Option<Chars>>, declared: u32 },
    /// A cursor variable of SQL-CURSOR, a REF CURSOR which the block, or the procedure which it
    /// calls, opens (Pro*COBOL Programmer's Guide 10.2, 6-23, 6-24). It is passed not open, and
    /// after the block it is the cursor of this name, from which [`Database::fetch`] fetches until
    /// [`Database::close`] (6-25).
    Cursor(String),
}

/// The type which Pro*COBOL binds a host table to PL/SQL as: a numeric one as a NUMBER, and a
/// `PIC X` one as its external datatype, CHARF by default and VARCHAR2 with PICX=VARCHAR2, which
/// "can only be mapped to PL/SQL tables of type CHAR" and VARCHAR2 (Pro*COBOL Programmer's Guide
/// 10.2, 6-11, Table 6-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    Number,
    /// A CHAR of 2000 characters, or of 32767 bytes where they need more: a text of EXEC SQL VAR CHARZ or LONG
    /// (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1).
    Char,
    /// CHARF, a CHAR whose elements have this many bytes, those of an element of the host table:
    /// "Oracle reads the number of bytes specified for the input host variable" (Pro*COBOL
    /// Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3; 6.6 GUID-F737A34F; T0387).
    Charf(u32),
    Varchar2,
    /// A RAW, whose elements are the hexadecimal characters of their bytes, as [`BindKind::Raw`]: a host
    /// table of EXEC SQL VAR ... IS RAW, VARRAW or LONG VARRAW (Table 6-1; T0656).
    Raw,
}

/// The type of the LOB of a locator (Pro*COBOL Programmer's Guide 10.2, 13-2, 13-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LobKind {
    Blob,
    Clob,
    Nclob,
    Bfile,
}

/// A column of INTO which locators of LOBs get: the handle of the locator of each row, from the
/// first, one for a scalar and one for each element of a host table (Pro*COBOL Programmer's Guide
/// 10.2, 7-5, 13-5, 13-6). A row beyond them gets no LOB.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LobInto {
    pub handles: Vec<u64>,
    pub kind: LobKind,
}

/// What a LOB holds: the bytes of a BLOB or a BFILE; the characters of a CLOB in the character
/// set of the connection, as any text ([`Chars`]); those of an NCLOB, which the client gets in
/// UTF-8 (the national character set, Pro*COBOL Programmer's Guide 12.2, 4-33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LobData {
    Bytes(Vec<u8>),
    Chars(Chars),
    National(String),
}

/// A statement of LOBs, for the LOBs of the database, each by the handle of its locator
/// (Pro*COBOL Programmer's Guide 10.2, 13-8 to 13-19). An offset counts from 1, an offset and
/// an amount in characters of a CLOB or an NCLOB, and in bytes of a BLOB or a BFILE.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LobOp {
    /// The locator is freed, or gets another LOB: the database keeps nothing for it.
    Forget(u64),
    /// ALLOCATE: the LOB of the locator is empty, and of no table (13-5).
    Initialize(u64, LobKind),
    /// ASSIGN: `to` gets a copy of the locator `from` (13-9).
    Assign { from: u64, to: u64, kind: LobKind },
    /// CREATE TEMPORARY and FREE TEMPORARY (13-10, 13-13).
    CreateTemporary(u64, LobKind),
    FreeTemporary(u64),
    /// The attributes of DESCRIBE (Table 13-3).
    Length(u64),
    ChunkSize(u64),
    IsOpen(u64),
    IsTemporary(u64),
    FileExists(u64),
    FileName(u64),
    /// READ: up to `amount` from `at` (13-15).
    Read { handle: u64, at: u64, amount: u64 },
    /// WRITE: at `at`, or at the end with APPEND (13-17).
    Write { handle: u64, at: Option<u64>, data: LobData },
    Trim { handle: u64, length: u64 },
    /// OPEN, READ WRITE or READ ONLY, and CLOSE (13-9, 13-14).
    Open { handle: u64, write: bool },
    Close(u64),
    /// APPEND: `from` at the end of `to` (13-8).
    Append { from: u64, to: u64 },
    /// COPY and LOAD FROM FILE: `amount` from `from_at` of `from` to `to_at` of `to` (13-10,
    /// 13-14), where `from` is a BFILE for LOAD.
    Copy { from: u64, to: u64, amount: u64, from_at: u64, to_at: u64 },
    Load { from: u64, to: u64, amount: u64, from_at: u64, to_at: u64 },
    /// ERASE: `amount` from `at`; what it erased (13-11).
    Erase { handle: u64, amount: u64, at: u64 },
    /// FILE SET and FILE CLOSE ALL (13-12, 13-13).
    FileSet { handle: u64, directory: String, filename: String },
    FileCloseAll,
}

/// What a host variable of INTO of RETURNING ... INTO gets (Pro*COBOL Programmer's Guide 10.2,
/// 5-7): a NUMBER, a text, or the LOB of a locator, by the handle of the locator (13-5, 13-8).
/// `National` for a PIC N host variable, which gets the text in the national character set, as
/// its AL16UTF16 ([`BindKind::National`]; CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide
/// 26, 14.8.5). `Raw` for a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG
/// VARRAW, which gets a RAW as its bytes, with no conversion (Pro*COBOL Programmer's Guide 10.2,
/// Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22): its bind variable is a RAW, and what it gives back
/// are the bytes, not a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Returning {
    Number,
    Text,
    National,
    Boolean,
    Raw,
    /// A DATE, as `Bind` has it.
    Date,
    Lob(u64, LobKind),
}

/// What a [`LobOp`] gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LobDone {
    Nothing,
    Count(u64),
    Flag(bool),
    Data(LobData),
    /// The alias of the DIRECTORY and the FILENAME of a BFILE.
    Names(String, String),
}

/// See [`Database::columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Columns {
    /// The major version of the server.
    pub release: i32,
    /// The decimal character of the session, the first of NLS_NUMERIC_CHARACTERS, where it was asked for.
    pub decimal: Option<char>,
    pub types: Vec<ColumnType>,
}

/// What a column is for a numeric host variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    /// CHAR, VARCHAR2, NCHAR or NVARCHAR2, whose text may be a number.
    Text,
    /// A type which Oracle does not convert to a number (ORA-00932), by its name in the text of that error.
    NoNumber(&'static str),
    /// A type, by its name, of which it is not known whether Oracle converts it, or how it is named in the text of that error.
    Unknown(&'static str),
    /// NUMBER and any other type whose cells say what they are: a text is one of BINARY_FLOAT or BINARY_DOUBLE.
    Other,
}

/// A column of the select list of a query, as the database describes it without executing the
/// query (OCI Developer's Guide 19c, Table 8-13, "Attributes of Columns of Tables or Views").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Described {
    /// In the character set of the connection, as any text ([`Chars`]).
    pub name: Chars,
    /// The internal datatype of Pro*COBOL Programmer's Guide 10.2, Table 11-1 on 11-11.
    pub code: i32,
    /// The maximum size in bytes, OCI_ATTR_DATA_SIZE: of strings and raws, and 22 for a NUMBER;
    /// 0 for the others, of which Table 8-13 does not tell it. For NCHAR and NVARCHAR2, the
    /// length in characters instead, as `OCTET_LENGTH` gives the bytes (Pro*COBOL Programmer's
    /// Guide 10.2, Table 10-4 on 10-12, 10-13).
    pub size: i64,
    /// Of a NUMBER, as the database gives them: a precision of 0 for one without a precision
    /// (OCI_ATTR_PRECISION, OCI_ATTR_SCALE).
    pub precision: Option<i64>,
    pub scale: Option<i64>,
    /// Whether it can be NULL (OCI_ATTR_IS_NULL).
    pub nullable: bool,
    /// NCHAR or NVARCHAR2, whose `size` is in characters: NATIONAL_CHARACTER is 2 for them, and
    /// 1 for the other character columns (10-13, Table 10-5).
    pub national: bool,
    /// For a national column, its size in bytes (OCI_ATTR_DATA_SIZE), for OCTET_LENGTH.
    pub octets: Option<i64>,
}

/// What a database tells of the bind variables of a CALL which it did not execute ([`Database::parameters_of_call`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parameters {
    /// It has to be asked for each bind variable.
    NotTold,
    /// For each bind variable whether the CALL only reads it.
    Read(Vec<bool>),
    /// The CALL does not compile.
    NotCompiled,
}

/// What executes the statements, one after the other, in a transaction until COMMIT or
/// ROLLBACK. `cursor` is the name of a cursor, unique in the run.
///
/// A program can have several connections at the same time, each with its own transaction: the
/// default one and one for each name of AT, in each runtime context (Pro*COBOL Programmer's Guide
/// 10.2, 3-3 to 3-6, 12-7). [`Database::at`] chooses the one which the statements after it are
/// for; a cursor stays with the connection where it was opened.
pub trait Database {
    /// The connection of the statements from now on, by a name which tells its runtime context
    /// and its name of AT apart.
    fn at(&mut self, connection: &str);
    /// CONNECT: at `using`, or at the default database if it is `None`.
    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()>;
    /// A statement which is not a query. A block of PL/SQL, or CALL, changes `binds` to what it
    /// gives back. The rows which it changed, for SQLERRD(3).
    fn execute(&mut self, text: &Chars, binds: &mut [Bind]) -> Answered<u64>;
    /// Whether the last statement of [`Database::execute`] made a unit of PL/SQL which does not
    /// compile: the database keeps it as invalid and tells a warning, ORA-24344 "success with
    /// compilation error" (Database Error Messages 19), and no error. Taken.
    fn compiled_with_errors(&mut self) -> bool {
        false
    }
    /// A block of PL/SQL or another statement, as [`Database::execute`]; the interpreter of
    /// PL/SQL without a database takes the statements of SQL of a block to `answers`, the answers
    /// of the description of the input.
    fn execute_answered(&mut self, text: &Chars, binds: &mut [Bind], answers: &mut dyn cobaltite_plsql::Sql) -> Answered<u64> {
        let _ = answers;
        self.execute(text, binds)
    }
    /// A block of PL/SQL, or CALL, with host tables or cursor variables: one [`Bound`] for each bind variable of
    /// `text`, in order. They are bound to PL/SQL tables of `INDEX BY BINARY_INTEGER` (Pro*COBOL
    /// Programmer's Guide 10.2, 6-10 to 6-13), and the block changes each table to the elements
    /// which the PL/SQL table has after it. The rows which it changed (SQLERRD(3)): 1 for a block.
    fn execute_block(&mut self, text: &Chars, binds: &mut [Bound]) -> Answered<u64>;
    /// A block of PL/SQL or CALL with host tables, as [`Database::execute_block`]; the interpreter
    /// of PL/SQL without a database takes the statements of SQL of a block to `answers`, the
    /// answers of the description of the input, as [`Database::execute_answered`] does.
    fn execute_block_answered(&mut self, text: &Chars, binds: &mut [Bound], answers: &mut dyn cobaltite_plsql::Sql) -> Answered<u64> {
        let _ = answers;
        self.execute_block(text, binds)
    }
    /// Whether [`Database::execute_block`] has a database compile the block, which can so be asked for the parameters of a
    /// call ([`super::to_database`]); the interpreter of PL/SQL finds an argument which no parameter OUT takes only as it calls.
    fn compiles_blocks(&self) -> bool {
        false
    }
    /// INSERT, UPDATE, DELETE or MERGE with host tables: one execution for all `rows`, each with
    /// the binds of one element of the tables (Pro*COBOL Programmer's Guide 10.2, 7-9 to 7-12).
    /// The rows which it processed, also when it stopped at an error, which is then the second
    /// (7-6).
    fn execute_many(&mut self, text: &Chars, rows: &[Vec<Bind>]) -> (u64, Answered<()>);
    /// INSERT, UPDATE or DELETE with RETURNING ... INTO, whose bind variables are `binds` and
    /// then one for each host variable of INTO ([`Returning`]): the rows which it changed, and
    /// for each of them what it returned, NULL as `None`; a locator as an empty text for a LOB.
    fn returning(&mut self, text: &Chars, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<Chars>>>)>;
    /// As [`Database::returning`] for the RETURNING INTO statement of a block of PL/SQL (LR 23,
    /// ch. 14, "RETURNING INTO Clause"): when the statement returned more rows than `kept`,
    /// which PL/SQL tells as ORA-01422, the statement's changes are undone, as PL/SQL rolls back
    /// a statement which fails, and `count` with no row is given back for the caller to raise
    /// it. `kept` is 1 for a statement of its own and for the first iteration of a FORALL, and 0
    /// for the later iterations of a FORALL (measured on Oracle AI Database 26ai Free 23.26.4).
    fn returning_plsql(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], _kept: u64) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        self.returning(text, binds, into)
    }
    /// As [`Database::returning`] for RETURNING BULK COLLECT INTO collections (LR 23, ch. 13,
    /// "BULK COLLECT Clause"): every row which the statement processed, with no ORA-01422 for
    /// more than one, and the statement's changes kept, unless it processed more rows than
    /// `held`, the rows which the target collections hold (the smallest LIMIT of a varray among
    /// them): then PL/SQL raises ORA-22165 and the changes are undone, as PL/SQL undoes a
    /// statement which fails (measured on Oracle Free 23.26.4). Without a savepoint to go back
    /// to, the default keeps them.
    fn returning_plsql_bulk(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], _held: Option<u64>) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        self.returning(text, binds, into)
    }
    /// Opens a cursor for a query, and fetches `ahead` rows with it and with each FETCH which finds none of them
    /// left (PREFETCH, `OracleOptions::rows_ahead`), so that an error of a row comes where its batch is fetched;
    /// none for LONG and LOB columns; `scrollable` for one whose rows
    /// [`Database::scroll`] fetches in any order; `locators` for the columns which are locators
    /// of LOBs, `true` from the first (see `Cursor::locators`), which it must get as locators;
    /// `nationals` for those which go into PIC N host variables (see `Cursor::nationals`), which it
    /// gets in the national character set, as text (`Value::Text`), so that a character which the
    /// character set of NLS_LANG lacks is not replaced (Pro*COBOL Developer's Guide 26, 14.8.5);
    /// `raws` for those which go into host variables of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW
    /// or LONG VARRAW (see `Cursor::raws`), of which it gets a RAW column as its bytes
    /// (`Value::Bytes`), and not as the hexadecimal characters of a character host variable
    /// (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22).
    fn open(&mut self, cursor: &str, text: &Chars, binds: &[Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool]) -> Answered<()>;
    /// Opens a cursor for a query of a block which the interpreter runs: as [`Database::open`], but DATE and TIMESTAMP columns come as
    /// they are (`Cell::Datetime`), with the time of day and the century, which the default formats of the session may not have, as the
    /// database gives them to the variables of a block. Gives which columns have a time zone, whose texts are by the formats of the session,
    /// by their places.
    fn open_of_block(&mut self, cursor: &str, text: &Chars, binds: &[Bind]) -> Answered<Vec<Option<cobaltite_plsql_base::Zoned>>> {
        self.open(cursor, text, binds, 0, false, &[], &[], &[]).map(|()| Vec::new())
    }
    /// Defines the columns of the cursor variable `cursor`, from which nothing has been fetched,
    /// which go into PIC N host variables, `true` from the first, in the national character set,
    /// and those which go into RAW host variables (`raws`) as bytes, as [`Database::open`] does
    /// for those of a cursor: the block which opened it defined its columns before the program
    /// fetched (Pro*COBOL Developer's Guide 26, 14.8.5). Nothing for a cursor variable which is
    /// not open: its FETCH tells that.
    /// For a cursor which OPEN defined, from the next FETCH on, the RAW columns of `raws` which it
    /// defined as texts come as their bytes, for the items of a RAW type of a descriptor or an SQLDA (`nationals`
    /// as OPEN had them).
    fn nationals(&mut self, cursor: &str, nationals: &[bool], raws: &[bool]) -> Answered<()>;
    /// The columns of the select list of `text`, which is not executed and whose bind variables
    /// need no values: none if it is no query (Pro*COBOL Programmer's Guide 10.2, 11-25).
    fn describe(&mut self, text: &Chars) -> Answered<Vec<Described>>;
    /// Has the database parse a statement without executing it, whose place-holders have no values yet: PREPARE
    /// (Pro*COBOL Programmer's Guide 10.2, 9-14). A data definition statement would be executed by it.
    fn parse(&mut self, text: &Chars) -> Answered<()>;
    /// Whether there is a session at the connection in use: ORA-01012 if not.
    fn connected(&mut self) -> Answered<()>;
    /// The row of a scrollable cursor where `to` moves it, and its number, counted from 1; `None`
    /// when there is none there. The columns of `into` which are locators of LOBs, by their handles,
    /// get the LOBs of the row, which the database keeps for the handle of the row: a column of a
    /// locator as NULL, or an empty text (Pro*COBOL Programmer's Guide 10.2, 7-5, 13-5, 13-8).
    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>>;
    /// The next `n` rows of an open cursor, each fetched when it is wanted; fewer when there are
    /// no more, and with an error those before its row, as "processing stops at the row that caused the
    /// error" (Pro*COBOL Programmer's Guide 10.2, 7-6). `into` as of [`Database::scroll`].
    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> Fetched;
    /// What decides how the texts of the rows of an open cursor go into numeric host variables: the types of its columns, and with
    /// `decimal` the decimal character of the session. `None` where it is not known.
    fn columns(&mut self, _cursor: &str, _decimal: bool) -> Answered<Option<Columns>> {
        Ok(None)
    }
    /// The numbers of the warnings which the database gave with the statements and rows since this was
    /// asked last, ORA-24344 and ORA-24347 (SQLWARN5 and SQLWARN2 of the SQLCA, Pro*COBOL Programmer's
    /// Guide 10.2, 8-9). Taken, so that the next statement starts without one.
    fn warnings(&mut self) -> Vec<i32> {
        Vec::new()
    }
    fn close(&mut self, cursor: &str) -> Answered<()>;
    fn commit(&mut self) -> Answered<()>;
    fn rollback(&mut self) -> Answered<()>;
    /// RELEASE of COMMIT and ROLLBACK: after that, it is not connected.
    fn disconnect(&mut self) -> Answered<()>;
    /// The ROWID of the last row which the last statement inserted, updated, deleted or selected,
    /// as the database gives it; `None` if it gave none.
    fn last_rowid(&self) -> Option<String>;
    /// A statement of LOBs.
    fn lob(&mut self, op: LobOp) -> Answered<LobDone>;
    /// The character set of the database of the connection now (NLS_CHARACTERSET of
    /// NLS_DATABASE_PARAMETERS), `None` without one, or for one which is no Oracle Database.
    fn charset(&self) -> Option<String> {
        None
    }
    /// The bytes of its texts ([`Chars`]) reach the database as they are, and those of the
    /// database come back as they are, as OCI does for Pro*COBOL: Oracle Database connected to in
    /// the character set of NLS_LANG (see `Executing::exact`). Not so for the interpreter of
    /// PL/SQL, which has characters.
    fn carries_bytes(&self) -> bool {
        false
    }
    /// The character set the connection now has on the client side, that of NLS_LANG, is not that of
    /// its database. OCI then gives a CHAR bind of a block of PL/SQL a larger size than its bytes,
    /// and cuts what is longer than them when it comes back, with no sign of it (measured on Oracle
    /// Database Free 23.26.4, T0384, T0387; USQ051). False for one which is no Oracle Database.
    fn charsets_differ(&self) -> bool {
        false
    }
    /// The decision at UPL001, before each statement: whether the interpreter of PL/SQL takes the length of the argument for a parameter
    /// OUT or IN OUT of CHAR whose argument is a text of another type, which no manual tells. The others do nothing with it: Oracle
    /// has a length for it.
    fn out_char(&mut self, _decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {}
    /// The decision at UPL002, before each statement: whether the interpreter of PL/SQL takes what a statement left in a variable of
    /// INTO whose value the pages call undefined. The others do nothing with it: Oracle has a value there.
    fn undefined_into(&mut self, _decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {}
    /// The decision at UPL003, before each statement: whether the interpreter of PL/SQL takes a CALL whose subprogram ends with a
    /// NO_DATA_FOUND which no handler took as Oracle Database Free does. The others do nothing with it: Oracle answers there.
    fn call_not_found(&mut self, _decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {}
    /// The decision at UPL004, before each statement: whether the interpreter of PL/SQL, where no database tells the session, takes the
    /// default formats and characters of a territory which no manual gives, as Oracle Database Free does. The others do nothing with it.
    fn territory_formats(&mut self, _decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {}
    /// The decision at UPL005, before each statement: what the interpreter of PL/SQL gives the program of a host variable which a block has in
    /// USING IN OUT of EXECUTE IMMEDIATE. The others do nothing with it: Oracle has a value there.
    fn using_in_out(&mut self, _decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {}
    /// The program executed `text` without error, by an answer of the description: the interpreter of PL/SQL, which has no database then,
    /// does not know the settings of the session which an ALTER SESSION changes.
    fn session_changed(&mut self, _text: &str) {}
    /// After a block of the interpreter of PL/SQL: which of its bind variables, from 0, have no defined value (UPL002), where that
    /// is refused. Taken, so that a second call gives none.
    fn undefined_binds(&mut self) -> Vec<usize> {
        Vec::new()
    }
    /// After a block of the interpreter of PL/SQL (or CALL): for each of its bind variables whether the block only reads it, or gives it only to
    /// parameters IN, by its text. Taken, so that a second call gives none. A database tells none: it is asked before the block
    /// (`to_database::raw_reads`).
    fn read_binds(&mut self) -> Vec<bool> {
        Vec::new()
    }
    /// Before the CALL `text`: what the interpreter of PL/SQL, which compiles it and does not execute it, tells of its bind variables. A database
    /// is asked for each of them (`to_database::mode_of`).
    fn parameters_of_call(&mut self, _text: &Chars, _binds: &[Bind]) -> Answered<Parameters> {
        Ok(Parameters::NotTold)
    }
    /// After a block of the interpreter of PL/SQL: the bytes of a value which it gave a text bind
    /// variable, and the bytes of the bind of the client to which it cut it, as Oracle does where
    /// NLS_LANG is not the database character set (USQ056, `to_database::usq056_after`). Taken, so
    /// that the next block starts without one. `None` for the others.
    fn text_cut(&mut self) -> Option<(usize, u32)> {
        None
    }
    /// After a block of PL/SQL (or CALL) which Oracle Database executed, where NLS_LANG is not the
    /// database character set: the bytes of a value which it gave back to a text bind variable
    /// and which may be one cut to the bind of the client, and the bytes of that bind (USQ056,
    /// `to_database::usq056_after`; oracle.rs, `Oracle::cut_given`). Taken, so that the next block
    /// starts without one. `None` for the others.
    fn text_maybe_cut(&mut self) -> Option<(usize, u32)> {
        None
    }
    /// After a block of PL/SQL (or CALL) which Oracle Database executed, in any character set: the
    /// bytes in UTF-8 of a value which it gave back to a national bind variable and which may be one
    /// cut to the bind of the client, and the bytes of that bind (USQ068, `to_database::usq068_after`;
    /// oracle.rs, `Oracle::national_given`). Taken, so that the next block starts without one. `None`
    /// for the others.
    fn national_maybe_cut(&mut self) -> Option<(usize, u32)> {
        None
    }
}

/// The language and territory of each session, from NLS_LANG of the description of the input,
/// which a database sets after CONNECT, so that neither the environment of the process (which
/// OCI, and so ODPI-C, reads) nor the locale of the JVM (which the JDBC driver takes) decides
/// them (Database Globalization Support Guide 19, "Choosing a Locale with the NLS_LANG
/// Environment Variable", GUID-86A29834; Database Installation Guide 19, GUID-78A71337: JDBC
/// maps the locale of the JVM).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionNls {
    pub language: String,
    pub territory: String,
}

/// Where the guide tells what NLS_LANG is.
const NLS_LANG_PAGE: &str = "Database Globalization Support Guide 19, \"Choosing a Locale with the NLS_LANG Environment Variable\", GUID-86A29834";

/// [`SessionNls`] of the environment of a description; `None` for the values of the instance:
///
/// - NLS_LANG `language_territory.charset`: those, of which the character set is not for the
///   session but for the host variables (see `nls`);
/// - without the language (`_JAPAN.JA16SJIS`): AMERICAN, as "If the language is not specified,
///   then the value defaults to AMERICAN"; with only the character set (`.JA16SJIS`) AMERICAN
///   and its territory AMERICA (NLS_LANG FAQ of Oracle, item 5; SQL*Plus User's Guide 19, 11.2,
///   GUID-EABC3386: "derived from the language value, and so is set to AMERICA");
/// - NLS_LANG not set (`false`), or not in the description: the session keeps the values of the
///   instance, NLS_LANGUAGE and NLS_TERRITORY of NLS_INSTANCE_PARAMETERS ("Overriding Language
///   and Territory Specifications", GUID-1344B558; Database Reference 19, NLS_LANGUAGE
///   GUID-0DD64F19, NLS_TERRITORY GUID-161ABCAF: overridden only "if the client is OCI-based and
///   the NLS_LANG client setting (environment variable) is defined");
/// - without the territory (`JAPANESE.JA16SJIS`, `JAPANESE_.JA16SJIS`) it is refused: "the value
///   is derived from the language value", and no guide says which territory that is.
pub fn session_nls(description: &crate::Description) -> Result<Option<SessionNls>, String> {
    let found = description.environment.iter().find(|(n, _)| cobaltite_runtime::outside::is_same_variable(n, "NLS_LANG"));
    let Some((_, Some(value))) = found else { return Ok(None) };
    let locale = value.rsplit_once('.').map_or(value.as_str(), |(l, _)| l).trim();
    if locale.is_empty() {
        return Ok(Some(SessionNls { language: "AMERICAN".into(), territory: "AMERICA".into() }));
    }
    let without_territory = || {
        format!(
            "not supported: NLS_LANG = {value:?} without a territory, which is then \"derived from the language value\" ({NLS_LANG_PAGE}), \
             but no guide says which territory that is: NLS_LANG has to be language_territory.charset, such as JAPANESE_JAPAN.JA16SJIS"
        )
    };
    let Some((language, territory)) = locale.split_once('_') else { return Err(without_territory()) };
    let (language, territory) = (language.trim(), territory.trim());
    if territory.is_empty() {
        return Err(without_territory());
    }
    let language = if language.is_empty() { "AMERICAN" } else { language };
    // The names of Oracle have letters and blanks (Globalization Support Guide 19 and 23, Tables
    // A-1 and A-3); digits and hyphens are taken too, nothing which could end the quotes.
    let named = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-'));
    if !named(language) || !named(territory) {
        return Err(format!(
            "NLS_LANG = {value:?} has no language and territory of Oracle, whose names have letters and blanks only (Database Globalization \
             Support Guide 19, Tables A-1 and A-3), as language_territory.charset ({NLS_LANG_PAGE})"
        ));
    }
    Ok(Some(SessionNls { language: language.to_ascii_uppercase(), territory: territory.to_ascii_uppercase() }))
}

/// The block which a database executes after CONNECT, in one round trip: it sets the language
/// and territory of the session, to `nls` or to those of the instance (see [`session_nls`]), and
/// gives the character set of the database into its one bind variable (Globalization Support
/// Guide 19, "Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session",
/// GUID-7ADAF88C; "Should the NLS_LANG Setting Match the Database Character Set?",
/// GUID-372A5104).
pub fn session_block(nls: Option<&SessionNls>) -> String {
    let set = match nls {
        Some(n) => format!("L := '{}'; T := '{}';", n.language, n.territory),
        None => "SELECT MAX(DECODE(PARAMETER, 'NLS_LANGUAGE', VALUE)), MAX(DECODE(PARAMETER, 'NLS_TERRITORY', VALUE)) INTO L, T \
                 FROM NLS_INSTANCE_PARAMETERS;"
            .to_string(),
    };
    format!(
        "DECLARE L VARCHAR2(128); T VARCHAR2(128); BEGIN {set} \
         EXECUTE IMMEDIATE 'ALTER SESSION SET NLS_LANGUAGE = ''' || L || ''' NLS_TERRITORY = ''' || T || ''''; \
         SELECT VALUE INTO :CS FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET'; END;"
    )
}

/// The database of `[database]` of a description, before CONNECT: Oracle Database at `connect`,
/// with the interpreter of PL/SQL of the version of `kind` for its blocks if it says
/// `plsql = "interpreter"`, which without `connect` executes only the blocks. Its sessions have
/// the language and territory of [`session_nls`].
pub fn open(description: &crate::Description) -> Result<Box<dyn Database>, String> {
    let d = description.database.as_ref().ok_or("the description of the input has no [database]")?;
    let database = match &d.connect {
        Some(connect) => Some(logged(oracle(connect, d.version, session_nls(description)?, client(description, d.plsql))?)?),
        None => None,
    };
    match (d.plsql, database) {
        (crate::Plsql::Interpreter, database) => {
            let version = d.version.expect("plsql = \"interpreter\" has the version of kind");
            // Without NLS_LANG it is AMERICAN_AMERICA (Database Globalization Support Guide 19, "Choosing a Locale with the NLS_LANG
            // Environment Variable").
            let nls = session_nls(description).map(|n| n.unwrap_or(SessionNls { language: "AMERICAN".into(), territory: "AMERICA".into() }));
            Ok(Box::new(super::interpreted::Interpreted::new(database, version).with_client(Texts::of(description).0).with_session(nls)))
        }
        (_, Some(database)) => Ok(database),
        (_, None) => unreachable!("without connect only the blocks of plsql = \"interpreter\" are for the database"),
    }
}

/// The character set of NLS_LANG, in which Oracle Database is connected to, as OCI is for
/// Pro*COBOL (Pro*COBOL Programmer's Guide 12.2, 4-33; Globalization Support Guide 19,
/// GUID-372A5104); `None` where the description does not tell it, or tells one which is not
/// supported: the connection is then in UTF-8, and CHAR data and the messages of errors come as
/// characters (`Value::Text`), which the program takes as its own texts, and refuses where they
/// are not ASCII and the set is not told (`Executing::host_bytes`, `message_start_in`). Also
/// `None` with `plsql = "interpreter"`: the interpreter of PL/SQL has characters, not bytes, so
/// its database is connected to in UTF-8, and what would not stay the same bytes is refused
/// (`Executing::as_they_are`, `Executing::fetched_text`).
fn client(description: &crate::Description, plsql: crate::Plsql) -> Option<(String, super::nls::Charset)> {
    if plsql == crate::Plsql::Interpreter {
        return None;
    }
    super::client_charset_of(description, false).ok().flatten()
}

/// How the texts of a program which are characters go to the database of its description, as
/// [`Chars`], and come back: in the character set of NLS_LANG, in which the connection of the
/// program is made (see [`client`]; with `plsql = "interpreter"` the interpreter takes them in it),
/// and in UTF-8 where the description tells none or one which is not supported. The values of host
/// variables, and what the database gives for them, are bytes, which do not pass here (T0271).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texts(pub(crate) Option<super::nls::Charset>);

impl Texts {
    pub fn of(description: &crate::Description) -> Texts {
        Texts(super::client_charset_of(description, false).ok().flatten().map(|(_, c)| c))
    }

    /// The bytes of a text for the database.
    pub fn put(self, text: &str) -> Result<Chars, String> {
        match self.0 {
            None => Ok(Chars::utf8(text)),
            Some(c) => c.encode(text).map(Chars).map_err(|ch| {
                format!(
                    "not supported: the character {ch} (U+{:04X}) in a text for the database, which the character set of NLS_LANG, in which \
                     it is sent, does not have",
                    u32::from(ch)
                )
            }),
        }
    }

    /// The characters of a text which a database gave that is not connected to in the bytes of
    /// NLS_LANG (see `Back` of to_database.rs): those of UTF-8, or of the texts of the interpreter
    /// of PL/SQL, which it encodes strictly in the set of NLS_LANG. Bytes which are no character
    /// of it are refused.
    pub fn received(self, chars: &Chars) -> Result<String, String> {
        match self.0 {
            None => String::from_utf8(chars.0.clone()).map_err(|e| format!("the Oracle client gave a text which is not UTF-8: {e}")),
            Some(c) => c.decode(&chars.0).map_err(|why| format!("not supported: a text which the database gave, which is not of the character set of NLS_LANG: {why}")),
        }
    }

    /// The text of bytes which the database gave, as what is only shown: a code which is no
    /// character of the set is U+FFFD, as the Oracle client shows it.
    pub fn shown(self, chars: &Chars) -> String {
        match self.0 {
            None => String::from_utf8_lossy(&chars.0).into_owned(),
            Some(c) => c.decode_shown(&chars.0),
        }
    }

    /// The message of an error which the database gave, as it is shown (see [`Texts::shown`]).
    pub fn message(self, chars: &Chars) -> String {
        self.shown(chars)
    }
}

/// COBALTITE_DATABASE_LOG: a file into which what is asked of the database is written (see [`Logged`]).
fn logged(inner: Box<dyn Database>) -> Result<Box<dyn Database>, String> {
    match std::env::var_os("COBALTITE_DATABASE_LOG") {
        Some(file) => {
            let out = std::fs::OpenOptions::new().create(true).append(true).open(&file).map_err(|e| format!("the log of the database {}: {e}", file.to_string_lossy()))?;
            Ok(Box::new(Logged { inner, out }))
        }
        None => Ok(inner),
    }
}

#[cfg(feature = "oracle")]
fn oracle(connect: &str, version: Option<u16>, nls: Option<SessionNls>, client: Option<(String, super::nls::Charset)>) -> Result<Box<dyn Database>, String> {
    Ok(Box::new(super::oracle::Oracle::new(connect.to_string(), version).with_nls(nls).with_client(client)))
}

#[cfg(not(feature = "oracle"))]
fn oracle(_: &str, _: Option<u16>, _: Option<SessionNls>, _: Option<(String, super::nls::Charset)>) -> Result<Box<dyn Database>, String> {
    Err("not supported: the description of the input has connect of [database], but this was built without Oracle (the cargo feature \"oracle\")".into())
}

/// Each thing which is asked of `inner`, written as a line of JSON into the file of the
/// environment variable COBALTITE_DATABASE_LOG, so that a test sees what is sent to the
/// database: the Java runtime writes the same with the system property cobaltite.database.log
/// (crates/cobaltite-java/src/CobolDatabase.java), and the two have to send the same.
struct Logged {
    inner: Box<dyn Database>,
    out: std::fs::File,
}

/// A value of the log.
enum Json<'a> {
    Null,
    Text(&'a str),
    Owned(String),
    /// A text for the database: see [`chars_json`].
    Chars(&'a Chars),
    Bool(bool),
    Number(u64),
    List(Vec<Json<'a>>),
}

impl Json<'_> {
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Number(n) => out.push_str(&n.to_string()),
            Json::Text(t) => quote(t, out),
            Json::Owned(t) => quote(t, out),
            Json::Chars(c) => match c.ascii() {
                Some(t) => quote(t, out),
                None => Json::List(vec![Json::Text("bytes"), Json::Owned(hex(&c.0))]).write(out),
            },
            Json::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
        }
    }
}

/// A text as a JSON string.
fn quote(t: &str, out: &mut String) {
    out.push('"');
    for c in t.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn text_or_null(v: Option<&str>) -> Json<'_> {
    v.map_or(Json::Null, Json::Text)
}

/// A text for the database in the log: one which is ASCII as a JSON string, any other as
/// `["bytes", "<hex>"]`, the bytes which the database gets (see [`Chars`]), so that a log is the
/// same whatever the character set (and the Java runtime writes the same).
fn chars_json(v: Option<&Chars>) -> Json<'_> {
    v.map_or(Json::Null, Json::Chars)
}

/// The name of a `BindKind` in the log: Text, Char, National, Number, Date, Boolean, Raw, or the kind of
/// a LOB.
fn kind_name(kind: BindKind) -> &'static str {
    match kind {
        BindKind::Text => "Text",
        BindKind::Char(_) => "Char",
        BindKind::National => "National",
        BindKind::Number => "Number",
        BindKind::Date => "Date",
        BindKind::Boolean => "Boolean",
        BindKind::Raw => "Raw",
        BindKind::Zoned(_) => "Zoned",
        BindKind::Locator(kind) => lob_kind_name(match kind {
            LobType::Blob => LobKind::Blob,
            LobType::Clob => LobKind::Clob,
            LobType::Nclob => LobKind::Nclob,
            LobType::Bfile => LobKind::Bfile,
        }),
    }
}

/// The name of the kind of a LOB in the log: Blob, Clob, Nclob or Bfile.
fn lob_kind_name(kind: LobKind) -> &'static str {
    match kind {
        LobKind::Blob => "Blob",
        LobKind::Clob => "Clob",
        LobKind::Nclob => "Nclob",
        LobKind::Bfile => "Bfile",
    }
}

/// A bind as its value and the name of its kind. A national text is always `["bytes", "<hex>"]`,
/// of its bytes of AL16UTF16, as ASCII is no text of one byte for each character in it.
fn bind_json(b: &Bind) -> Json<'_> {
    let value = match (&b.value, b.kind) {
        (Some(c), BindKind::National) => Json::List(vec![Json::Text("bytes"), Json::Owned(hex(&c.0))]),
        (v, _) => chars_json(v.as_ref()),
    };
    Json::List(vec![value, Json::Text(kind_name(b.kind))])
}

fn binds_json(binds: &[Bind]) -> Json<'_> {
    Json::List(binds.iter().map(bind_json).collect())
}

/// A flag for each column, from the first: `Database::open` and `Database::nationals`.
fn flags_json(flags: &[bool]) -> Json<'static> {
    Json::List(flags.iter().map(|&b| Json::Bool(b)).collect())
}

/// The locator of each column of INTO: `null`, or the kind of its LOB and the handles of its
/// locator, one for a scalar and one for each element of a host table.
fn locators_json(into: &[Option<LobInto>]) -> Json<'_> {
    Json::List(
        into.iter()
            .map(|o| match o {
                None => Json::Null,
                Some(LobInto { handles, kind }) => Json::List(vec![
                    Json::Text(lob_kind_name(*kind)),
                    Json::List(handles.iter().map(|&h| Json::Number(h)).collect()),
                ]),
            })
            .collect(),
    )
}

/// Bytes as hexadecimal, two digits for each.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// A statement of LOBs as the log writes it: its name, and its fields.
fn lob_json(op: &LobOp) -> Vec<Json<'_>> {
    match *op {
        LobOp::Forget(handle) => vec![Json::Text("Forget"), Json::Number(handle)],
        LobOp::Initialize(handle, kind) => vec![Json::Text("Initialize"), Json::Number(handle), Json::Text(lob_kind_name(kind))],
        LobOp::Assign { from, to, kind } => vec![Json::Text("Assign"), Json::Number(from), Json::Number(to), Json::Text(lob_kind_name(kind))],
        LobOp::CreateTemporary(handle, kind) => vec![Json::Text("CreateTemporary"), Json::Number(handle), Json::Text(lob_kind_name(kind))],
        LobOp::FreeTemporary(handle) => vec![Json::Text("FreeTemporary"), Json::Number(handle)],
        LobOp::Length(handle) => vec![Json::Text("Length"), Json::Number(handle)],
        LobOp::ChunkSize(handle) => vec![Json::Text("ChunkSize"), Json::Number(handle)],
        LobOp::IsOpen(handle) => vec![Json::Text("IsOpen"), Json::Number(handle)],
        LobOp::IsTemporary(handle) => vec![Json::Text("IsTemporary"), Json::Number(handle)],
        LobOp::FileExists(handle) => vec![Json::Text("FileExists"), Json::Number(handle)],
        LobOp::FileName(handle) => vec![Json::Text("FileName"), Json::Number(handle)],
        LobOp::Read { handle, at, amount } => vec![Json::Text("Read"), Json::Number(handle), Json::Number(at), Json::Number(amount)],
        LobOp::Write { ref handle, ref at, ref data } => {
            let data = match data {
                LobData::Bytes(b) => Json::List(vec![Json::Text("Bytes"), Json::Owned(hex(b))]),
                LobData::Chars(c) => Json::List(vec![Json::Text("Text"), Json::Chars(c)]),
                // An NCLOB in UTF-8, as the client sends it.
                LobData::National(t) => Json::List(vec![Json::Text("Text"), Json::Text(t)]),
            };
            vec![Json::Text("Write"), Json::Number(*handle), at.map_or(Json::Null, Json::Number), data]
        }
        LobOp::Trim { handle, length } => vec![Json::Text("Trim"), Json::Number(handle), Json::Number(length)],
        LobOp::Open { handle, write } => vec![Json::Text("Open"), Json::Number(handle), Json::Bool(write)],
        LobOp::Close(handle) => vec![Json::Text("Close"), Json::Number(handle)],
        LobOp::Append { from, to } => vec![Json::Text("Append"), Json::Number(from), Json::Number(to)],
        LobOp::Copy { from, to, amount, from_at, to_at } => {
            vec![Json::Text("Copy"), Json::Number(from), Json::Number(to), Json::Number(amount), Json::Number(from_at), Json::Number(to_at)]
        }
        LobOp::Load { from, to, amount, from_at, to_at } => {
            vec![Json::Text("Load"), Json::Number(from), Json::Number(to), Json::Number(amount), Json::Number(from_at), Json::Number(to_at)]
        }
        LobOp::Erase { handle, amount, at } => vec![Json::Text("Erase"), Json::Number(handle), Json::Number(amount), Json::Number(at)],
        LobOp::FileSet { ref handle, ref directory, ref filename } => vec![Json::Text("FileSet"), Json::Number(*handle), Json::Text(directory), Json::Text(filename)],
        LobOp::FileCloseAll => vec![Json::Text("FileCloseAll")],
    }
}

impl Logged {
    fn log(&mut self, items: Vec<Json>) {
        use std::io::Write;
        let mut line = String::new();
        Json::List(items).write(&mut line);
        line.push('\n');
        // The log is for tests: one which cannot be written shows in what they compare.
        let _ = self.out.write_all(line.as_bytes());
    }
}

impl Database for Logged {
    fn at(&mut self, connection: &str) {
        self.log(vec![Json::Text("at"), Json::Text(connection)]);
        self.inner.at(connection)
    }

    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        self.log(vec![Json::Text("connect"), Json::Text(user), text_or_null(using)]);
        self.inner.connect(user, password, using)
    }

    fn execute(&mut self, text: &Chars, binds: &mut [Bind]) -> Answered<u64> {
        self.log(vec![Json::Text("execute"), Json::Chars(text), binds_json(binds)]);
        self.inner.execute(text, binds)
    }

    fn execute_block(&mut self, text: &Chars, binds: &mut [Bound]) -> Answered<u64> {
        let all = binds
            .iter()
            .map(|b| match b {
                Bound::One(b) => bind_json(b),
                Bound::Cursor(name) => Json::List(vec![Json::Text("cursor"), Json::Text(name)]),
                Bound::Table { kind, elements, .. } => {
                    let kind = match kind {
                        TableKind::Number => "Number",
                        TableKind::Char | TableKind::Charf(_) => "Char",
                        TableKind::Varchar2 => "Varchar2",
                        TableKind::Raw => "Raw",
                    };
                    Json::List(vec![Json::Text(kind), Json::List(elements.iter().map(|e| chars_json(e.as_ref())).collect())])
                }
            })
            .collect();
        self.log(vec![Json::Text("execute_block"), Json::Chars(text), Json::List(all)]);
        self.inner.execute_block(text, binds)
    }

    fn execute_many(&mut self, text: &Chars, rows: &[Vec<Bind>]) -> (u64, Answered<()>) {
        self.log(vec![Json::Text("execute_many"), Json::Chars(text), Json::List(rows.iter().map(|r| binds_json(r)).collect())]);
        self.inner.execute_many(text, rows)
    }

    fn returning(&mut self, text: &Chars, binds: &[Bind], into: &[Returning]) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        let kinds: Vec<Json> = into
            .iter()
            .map(|r| match r {
                Returning::Number => Json::Bool(true),
                Returning::Text => Json::Bool(false),
                Returning::National => Json::Text("National"),
                Returning::Boolean => Json::Text("boolean"),
                Returning::Date => Json::Text("date"),
                Returning::Raw => Json::Text("Raw"),
                Returning::Lob(_, kind) => Json::Text(lob_kind_name(*kind)),
            })
            .collect();
        self.log(vec![Json::Text("returning"), Json::Chars(text), binds_json(binds), Json::List(kinds)]);
        self.inner.returning(text, binds, into)
    }

    fn returning_plsql(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], kept: u64) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        self.inner.returning_plsql(text, binds, into, kept)
    }

    fn returning_plsql_bulk(&mut self, text: &Chars, binds: &[Bind], into: &[Returning], held: Option<u64>) -> Answered<(u64, Vec<Vec<Option<Chars>>>)> {
        self.inner.returning_plsql_bulk(text, binds, into, held)
    }

    fn open(&mut self, cursor: &str, text: &Chars, binds: &[Bind], ahead: u32, scrollable: bool, locators: &[bool], nationals: &[bool], raws: &[bool]) -> Answered<()> {
        let which = Json::List(locators.iter().map(|&b| Json::Bool(b)).collect());
        let mut entry = vec![Json::Text("open"), Json::Text(cursor), Json::Chars(text), binds_json(binds), Json::Bool(scrollable), which];
        // The columns into PIC N, and then those into RAW host variables, only where there are
        // some, so that the log of others stays as it was.
        if nationals.contains(&true) || raws.contains(&true) {
            entry.push(flags_json(nationals));
        }
        if raws.contains(&true) {
            entry.push(flags_json(raws));
        }
        self.log(entry);
        self.inner.open(cursor, text, binds, ahead, scrollable, locators, nationals, raws)
    }

    fn open_of_block(&mut self, cursor: &str, text: &Chars, binds: &[Bind]) -> Answered<Vec<Option<cobaltite_plsql_base::Zoned>>> {
        self.log(vec![Json::Text("open"), Json::Text(cursor), Json::Chars(text), binds_json(binds), Json::Bool(false), Json::List(Vec::new())]);
        self.inner.open_of_block(cursor, text, binds)
    }

    fn nationals(&mut self, cursor: &str, nationals: &[bool], raws: &[bool]) -> Answered<()> {
        let mut entry = vec![Json::Text("nationals"), Json::Text(cursor), flags_json(nationals)];
        if raws.contains(&true) {
            entry.push(flags_json(raws));
        }
        self.log(entry);
        self.inner.nationals(cursor, nationals, raws)
    }

    // Not logged: it is no statement of the program.
    fn columns(&mut self, cursor: &str, decimal: bool) -> Answered<Option<Columns>> {
        self.inner.columns(cursor, decimal)
    }

    fn describe(&mut self, text: &Chars) -> Answered<Vec<Described>> {
        self.log(vec![Json::Text("describe"), Json::Chars(text)]);
        self.inner.describe(text)
    }

    fn parse(&mut self, text: &Chars) -> Answered<()> {
        self.log(vec![Json::Text("parse"), Json::Chars(text)]);
        self.inner.parse(text)
    }

    // Nothing is asked of the database.
    fn connected(&mut self) -> Answered<()> {
        self.inner.connected()
    }

    fn scroll(&mut self, cursor: &str, to: Scroll, into: &[Option<LobInto>]) -> Answered<Option<(Vec<Cell>, u64)>> {
        let to_text = match to {
            Scroll::Absolute(n) => format!("Absolute {n}"),
            Scroll::Relative(n) => format!("Relative {n}"),
            other => format!("{other:?}"),
        };
        self.log(vec![Json::Text("scroll"), Json::Text(cursor), Json::Text(&to_text), locators_json(into)]);
        self.inner.scroll(cursor, to, into)
    }

    fn warnings(&mut self) -> Vec<i32> {
        self.inner.warnings()
    }

    fn fetch(&mut self, cursor: &str, n: usize, into: &[Option<LobInto>]) -> Fetched {
        self.log(vec![Json::Text("fetch"), Json::Text(cursor), Json::Number(n as u64), locators_json(into)]);
        self.inner.fetch(cursor, n, into)
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.log(vec![Json::Text("close"), Json::Text(cursor)]);
        self.inner.close(cursor)
    }

    fn commit(&mut self) -> Answered<()> {
        self.log(vec![Json::Text("commit")]);
        self.inner.commit()
    }

    fn rollback(&mut self) -> Answered<()> {
        self.log(vec![Json::Text("rollback")]);
        self.inner.rollback()
    }

    fn lob(&mut self, op: LobOp) -> Answered<LobDone> {
        let mut items = vec![Json::Text("lob")];
        items.extend(lob_json(&op));
        self.log(items);
        self.inner.lob(op)
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.log(vec![Json::Text("disconnect")]);
        self.inner.disconnect()
    }

    fn last_rowid(&self) -> Option<String> {
        self.inner.last_rowid()
    }

    fn charset(&self) -> Option<String> {
        self.inner.charset()
    }

    fn carries_bytes(&self) -> bool {
        self.inner.carries_bytes()
    }

    fn charsets_differ(&self) -> bool {
        self.inner.charsets_differ()
    }

    fn out_char(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        self.inner.out_char(decided)
    }
    fn undefined_into(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        self.inner.undefined_into(decided)
    }
    fn call_not_found(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        self.inner.call_not_found(decided)
    }
    fn territory_formats(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        self.inner.territory_formats(decided)
    }
    fn using_in_out(&mut self, decided: Result<cobaltite_rules::unspecified::Decision<'static>, String>) {
        self.inner.using_in_out(decided)
    }
    fn session_changed(&mut self, text: &str) {
        self.inner.session_changed(text)
    }
    fn undefined_binds(&mut self) -> Vec<usize> {
        self.inner.undefined_binds()
    }
    fn read_binds(&mut self) -> Vec<bool> {
        self.inner.read_binds()
    }
    fn parameters_of_call(&mut self, text: &Chars, binds: &[Bind]) -> Answered<Parameters> {
        self.inner.parameters_of_call(text, binds)
    }

    fn compiles_blocks(&self) -> bool {
        self.inner.compiles_blocks()
    }

    fn compiled_with_errors(&mut self) -> bool {
        self.inner.compiled_with_errors()
    }

    fn text_cut(&mut self) -> Option<(usize, u32)> {
        self.inner.text_cut()
    }

    fn text_maybe_cut(&mut self) -> Option<(usize, u32)> {
        self.inner.text_maybe_cut()
    }

    fn national_maybe_cut(&mut self) -> Option<(usize, u32)> {
        self.inner.national_maybe_cut()
    }
}

/// Where the literal or quoted identifier which begins at `i` of `chars`, a quote, ends: after its closing
/// quote. A text literal after Q or NQ ends with its own delimiter and a quote, and a quote in it is a
/// character: q'[it's]' (SQL Language Reference 19, "Text Literals").
pub(super) fn literal_end(chars: &[char], i: usize) -> usize {
    let c = chars[i];
    let word = chars[..i].iter().rev().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '#')).count();
    let q = c == '\'' && matches!(chars[i - word..i], ['q' | 'Q'] | ['n' | 'N', 'q' | 'Q']);
    if let (true, Some(open)) = (q, chars.get(i + 1)) {
        let close = match open {
            '[' => ']',
            '{' => '}',
            '<' => '>',
            '(' => ')',
            other => *other,
        };
        return (i + 2..chars.len()).find(|&j| chars[j] == close && chars.get(j + 1) == Some(&'\'')).map_or(chars.len(), |j| j + 2);
    }
    let mut j = i + 1;
    while j < chars.len() {
        if chars[j] == c {
            if chars.get(j + 1) != Some(&c) {
                return j + 1;
            }
            j += 1;
        }
        j += 1;
    }
    chars.len()
}

/// Each `PATTERN (...)` of a MATCH_RECOGNIZE in the text of a statement, from its word to its closing parenthesis, where `?` is a
/// quantifier and no placeholder (row_pattern_quantifier::= of SELECT, SQL Language Reference 26, page 62 of chapter 19). As
/// `CobolDatabase.rowPatterns` in Java.
pub(super) fn row_patterns(chars: &[char]) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    // The depths of the parentheses in which the PATTERN of a MATCH_RECOGNIZE is still to come.
    let mut awaited: Vec<usize> = Vec::new();
    // Where the word of the pattern is which is read, and the depth of its parenthesis.
    let mut pattern: Option<(usize, usize)> = None;
    let mut depth = 0usize;
    // The word before, in upper case, and where it is.
    let mut last = (String::new(), 0);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1);
        match c {
            '\'' | '"' => {
                i = literal_end(chars, i);
                last.0.clear();
                continue;
            }
            '-' if next == Some(&'-') => {
                i = (i..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len());
                continue;
            }
            '/' if next == Some(&'*') => {
                i = (i + 2..chars.len()).find(|&j| chars[j] == '*' && chars.get(j + 1) == Some(&'/')).map_or(chars.len(), |j| j + 2);
                continue;
            }
            _ if c.is_alphabetic() || c == '_' => {
                let end = (i..chars.len()).find(|&j| !(chars[j].is_alphanumeric() || matches!(chars[j], '_' | '$' | '#'))).unwrap_or(chars.len());
                last = (chars[i..end].iter().collect::<String>().to_uppercase(), i);
                i = end;
                continue;
            }
            '(' => {
                if last.0 == "MATCH_RECOGNIZE" {
                    awaited.push(depth + 1);
                } else if last.0 == "PATTERN" && pattern.is_none() && awaited.last() == Some(&depth) {
                    awaited.pop();
                    pattern = Some((last.1, depth));
                }
                depth += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                if let Some((start, _)) = pattern.filter(|p| p.1 == depth) {
                    out.push(start..i + 1);
                    pattern = None;
                }
            }
            _ => {}
        }
        if !c.is_whitespace() {
            last.0.clear();
        }
        i += 1;
    }
    out
}

/// Whether `c` is a character of the name of a host variable.
fn is_host_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '$' | '#') || !c.is_ascii()
}

/// Where the name of a host variable, qualified or not, ends which begins at `start` of `chars`, after its colon. The two dots of a range do not
/// belong to it, as in `FORALL i IN :lower..:upper` (PL/SQL Language Reference 19, Example 12-28), nor a hyphen at the end, the sign in `:A-:B`.
pub(super) fn host_name_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && (is_host_char(chars[i]) || chars[i] == '.' && chars.get(i + 1).is_some_and(|&c| is_host_char(c) && c != '-')) {
        i += 1;
    }
    while i > start && chars[i - 1] == '-' {
        i -= 1;
    }
    i
}

/// The text of a statement for the database, from the text in the program: each host variable,
/// with its indicator, is a bind variable `:1`, `:2` and so on, and the INTO of a query is left
/// out. Also the names of the host variables of the bind variables, in upper case and without
/// their colons. In SQL each is a bind variable of its own, as the database binds them by their
/// places; in a block of PL/SQL, where it binds them by their names, a host variable is one bind
/// variable wherever it is, INTO is its own, and a colon before `=` is that of `:=`. A block ends
/// with a semicolon, which the text in the program does not have, and so does the text of a stored
/// unit ([`ends_with_semicolon`]).
pub fn bound(text: &str) -> Result<(String, Vec<String>), String> {
    bound_text(text, super::is_plsql_block(text) || ends_with_semicolon(text), false, false)
}

/// [`bound`] for a database through ODBC (OpenESQL): only a block and CREATE PACKAGE get a semicolon at the end and have bind
/// variables by name. That of other units is for Oracle ([`ends_with_semicolon`]).
pub(super) fn bound_odbc(text: &str) -> Result<(String, Vec<String>), String> {
    bound_text(text, super::is_plsql_block(text) || stored_unit(text) == Some(Unit::Package), false, false)
}

/// [`bound`] for the text of dynamic SQL, which goes as the program has it. That of a stored unit
/// keeps its end, with the semicolon or without it; a trigger has no bind variables ([`makes_trigger`]). INTO of a CALL is part of the
/// statement, and its host variable one of USING (Pro*COBOL Programmer's Guide 10.2, 6-16, 9-22); that of a query is left out.
/// Also in a block each appearance of a place-holder is a bind variable of its own: "if the same place-holder appears two or more
/// times in the PREPAREd string, each appearance must correspond to a host variable in the USING clause" (Pro*COBOL Programmer's
/// Guide 10.2, 9-22).
pub(super) fn bound_dynamic(text: &str) -> Result<(String, Vec<String>), String> {
    if makes_trigger(text) {
        return Ok((text.to_string(), Vec::new()));
    }
    bound_text(text, super::is_plsql_block(text), super::is_call(text), true)
}

/// [`bound_dynamic`] for PREPARE, which only parses the text: the INTO of RETURNING stays, without which it is ORA-00925.
pub(super) fn parsed_dynamic(text: &str) -> Result<String, String> {
    if makes_trigger(text) {
        return Ok(text.to_string());
    }
    bound_text(text, super::is_plsql_block(text), super::words(text).first().is_some_and(|w| w != "SELECT" && w != "WITH"), true).map(|(t, _)| t)
}

/// Whether the text of a dynamic statement creates a trigger. The names after its colons, `:NEW.A` or `:OLD.A`, are its rows and no
/// bind variables (PL/SQL Language Reference 19, ch. 10, "Correlation Names and Pseudorecords").
pub(super) fn makes_trigger(text: &str) -> bool {
    stored_unit(text) == Some(Unit::Trigger)
}

/// `into_stays`: INTO with its host variables is part of the statement, not of the program. `each`: each appearance of a name in a
/// block is a bind variable of its own, as in SQL.
fn bound_text(text: &str, block: bool, into_stays: bool, each: bool) -> Result<(String, Vec<String>), String> {
    let chars: Vec<char> = text.chars().collect();
    let is_name = is_host_char;
    let mut out = String::with_capacity(text.len());
    let (mut i, mut depth) = (0, 0usize);
    let mut names: Vec<String> = Vec::new();
    // A host variable, with its indicator: where it ends.
    let host = |mut i: usize| -> usize {
        let name = |i: usize| host_name_end(&chars, i);
        i = name(i + 1);
        // :X:I, or :X INDICATOR :I (Pro*COBOL Programmer's Guide 10.2, 4-19).
        if chars.get(i) == Some(&':') && chars.get(i + 1).is_some_and(|&c| is_name(c)) {
            return name(i + 1);
        }
        let mut j = i;
        while chars.get(j).is_some_and(|c| c.is_whitespace()) {
            j += 1;
        }
        // :X :I, of a static statement: the indicator is "prefixed with a colon and appended to its associated host variable" (2-5), and
        // the parts of a statement can have blanks between them. In the text of dynamic SQL each is a place-holder.
        if !each && chars.get(j) == Some(&':') && chars.get(j + 1).is_some_and(|&c| is_name(c) && c != '-') {
            return name(j + 1);
        }
        let word: String = chars[j..].iter().take_while(|&&c| is_name(c)).collect();
        if word.eq_ignore_ascii_case("INDICATOR") {
            let mut k = j + word.len();
            while chars.get(k).is_some_and(|c| c.is_whitespace()) {
                k += 1;
            }
            if chars.get(k) == Some(&':') {
                return name(k + 1);
            }
        }
        i
    };
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' | '"' => {
                let j = literal_end(&chars, i);
                out.extend(&chars[i..j]);
                i = j;
            }
            '(' => {
                depth += 1;
                out.push(c);
                i += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                out.push(c);
                i += 1;
            }
            ':' if chars.get(i + 1).is_some_and(|&c| is_name(c) && c != '-') => {
                let end = host_name_end(&chars, i + 1);
                let name = chars[i + 1..end].iter().collect::<String>().to_uppercase();
                let n = match names.iter().position(|n| block && !each && *n == name) {
                    Some(at) => at + 1,
                    None => {
                        names.push(name);
                        names.len()
                    }
                };
                out.push_str(&format!(":{n}"));
                i = host(i);
                // A range: Oracle takes `:1..:2` for no range (PLS-00103), but `:1 ..:2`.
                if chars.get(i) == Some(&'.') && chars.get(i + 1) == Some(&'.') {
                    out.push(' ');
                }
            }
            _ if !block && !into_stays && depth == 0 && is_word(&chars, i, "INTO") => {
                // INTO :A, :B of a query: up to the next word which is not a host variable.
                let mut j = i + 4;
                let mut hosts = 0;
                loop {
                    while chars.get(j).is_some_and(|c| c.is_whitespace() || *c == ',') {
                        j += 1;
                    }
                    if chars.get(j) != Some(&':') {
                        break;
                    }
                    j = host(j);
                    hosts += 1;
                }
                if hosts == 0 {
                    out.push_str("INTO");
                    i += 4;
                } else {
                    i = j;
                    out.push(' ');
                }
            }
            _ => {
                let word_start = i == 0 || !is_name(chars[i - 1]);
                if word_start && is_name(c) {
                    let end = i + chars[i..].iter().take_while(|&&c| is_name(c)).count();
                    out.extend(&chars[i..end]);
                    i = end;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
        }
    }
    if block && !out.trim_end().ends_with(';') {
        out.push(';');
    }
    Ok((out, names))
}

/// A unit of PL/SQL which `CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE]` makes ([`stored_unit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    /// A PROCEDURE or FUNCTION.
    Subprogram,
    /// A PACKAGE or PACKAGE BODY.
    Package,
    Trigger,
    Type,
    TypeBody,
}

/// The unit of PL/SQL of a text which creates one (PL/SQL Language Reference 19, ch. 15).
fn stored_unit(text: &str) -> Option<Unit> {
    let w = crate::words(text);
    let is = |i: usize, word: &str| w.get(i).is_some_and(|x| x == word);
    if !is(0, "CREATE") {
        return None;
    }
    let mut i = 1;
    if is(i, "OR") && is(i + 1, "REPLACE") {
        i += 2;
    }
    if is(i, "EDITIONABLE") || is(i, "NONEDITIONABLE") {
        i += 1;
    }
    match w.get(i)?.as_str() {
        "PROCEDURE" | "FUNCTION" => Some(Unit::Subprogram),
        "PACKAGE" => Some(Unit::Package),
        "TRIGGER" => Some(Unit::Trigger),
        "TYPE" if is(i + 1, "BODY") => Some(Unit::TypeBody),
        "TYPE" => Some(Unit::Type),
        _ => None,
    }
}

/// Whether the text of a static statement creates a unit of PL/SQL which ends with the semicolon of
/// its last END, which the statement does not have, as the grammar leaves the last `;` before
/// END-EXEC outside it. Pro*COBOL embeds CREATE FUNCTION, PROCEDURE and PACKAGE as PL/SQL
/// (Pro*COBOL Programmer's Guide 10.2, 6-15, 6-16; 23, 6.8.1). Without the semicolon Oracle Database
/// Free 23.26.4 makes an invalid unit, but not of a TYPE, and it takes a trigger whose body is CALL
/// only without it.
fn ends_with_semicolon(text: &str) -> bool {
    match stored_unit(text) {
        Some(Unit::Subprogram | Unit::Package | Unit::TypeBody) => true,
        Some(Unit::Trigger) => trigger_block(text),
        Some(Unit::Type) | None => false,
    }
}

/// Whether `text` creates a procedure, function, package or package body, the units whose errors of compilation SQLWARN5 is
/// for (Pro*COBOL Programmer's Guide 10.2, 8-9).
pub(super) fn makes_subprogram(text: &str) -> bool {
    matches!(stored_unit(text), Some(Unit::Subprogram | Unit::Package))
}

/// Whether the body of the trigger `text` is a block or a compound trigger, not CALL: BEGIN, DECLARE or COMPOUND TRIGGER after
/// the ON of its event, outside of parentheses (PL/SQL Language Reference 19, ch. 15, CREATE TRIGGER). Before ON, and in WHEN (...),
/// such words are names of columns.
fn trigger_block(text: &str) -> bool {
    let w = crate::words(text);
    let (mut depth, mut on) = (0usize, false);
    for (i, word) in w.iter().enumerate() {
        match word.as_str() {
            "(" => depth += 1,
            ")" => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            "ON" => on = true,
            "BEGIN" | "DECLARE" if on => return true,
            "COMPOUND" if on && w.get(i + 1).is_some_and(|x| x == "TRIGGER") => return true,
            _ => {}
        }
    }
    false
}

fn is_word(chars: &[char], i: usize, word: &str) -> bool {
    let is_name = |c: &char| c.is_ascii_alphanumeric() || *c == '-' || *c == '_';
    let w: Vec<char> = word.chars().collect();
    (i == 0 || !is_name(&chars[i - 1]))
        && chars.len() >= i + w.len()
        && chars[i..i + w.len()].iter().zip(&w).all(|(a, b)| a.eq_ignore_ascii_case(b))
        && chars.get(i + w.len()).is_none_or(|c| !is_name(c))
}

/// The bytes which a RAW bind variable gives as hexadecimal characters (the two digits of each
/// byte); `None` if it is not that.
pub(super) fn raw_bytes(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

/// The parts of a number as a text, digits with a point, or with an exponent as in `1.5E+125`: whether it is below 0, its digits
/// from the first which is not 0, and how many of them are after the point, which is below 0 for zeros left out. `None` if it is no
/// number.
fn parts_of_number(text: &str) -> Option<(bool, String, i64)> {
    let t = text.trim();
    let (negative, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (mantissa, exponent) = match t.find(['E', 'e']) {
        Some(i) => (&t[..i], t[i + 1..].parse::<i32>().ok()?),
        None => (t, 0),
    };
    let (before, after) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if before.is_empty() && after.is_empty() || !before.bytes().chain(after.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digits = format!("{before}{after}").trim_start_matches('0').to_string();
    Some((negative, digits, (after.len() as i64).checked_sub(exponent as i64)?))
}

/// Whether a number written as a text is 0 or from 1.0 x 10^-130 to below 1.0 x 10^126 without its sign, as a NUMBER is (SQL Language
/// Reference 23, 2-12).
pub fn is_in_range(text: &str) -> bool {
    parts_of_number(text).is_some_and(|(_, digits, scale)| digits.is_empty() || (-129..=126).contains(&(digits.len() as i64 - scale)))
}

/// A NUMBER of Oracle of up to 38 digits as the client gives it as a text. It has an absolute value from 1.0 x
/// 10^-130 to below 1.0 x 10^126 (SQL Language Reference 23, ch. 2, "NUMBER Data Type", 2-12), for
/// which a [`Decimal`] has room: the digits in its value, the exponent in its scale, which is below 0
/// only when 38 digits cannot hold the number with its zeros. `None` if it is no such number: one of 39 or 40 digits is
/// a [`long_number`].
pub fn oracle_number(text: &str) -> Option<Decimal> {
    let (negative, mut digits, mut scale) = parts_of_number(text)?;
    if digits.is_empty() {
        return Some(Decimal::ZERO);
    }
    while digits.len() > 38 && digits.ends_with('0') {
        digits.pop();
        scale -= 1;
    }
    if digits.len() > 38 {
        return None;
    }
    if scale < 0 && digits.len() as i64 - scale <= 38 {
        digits.extend(std::iter::repeat('0').take(scale.unsigned_abs() as usize));
        scale = 0;
    }
    let value: i128 = digits.parse().ok()?;
    Some(Decimal::new(if negative { -value } else { value }, i32::try_from(scale).ok()?))
}

/// A NUMBER of Oracle as the client gives it as a text, with all its digits: [`oracle_number`], or a [`long_number`].
pub fn oracle_value(text: &str) -> Option<Value> {
    oracle_number(text).map(Value::Number).or_else(|| long_number(text).map(Value::Long))
}

/// A NUMBER of Oracle with all its digits: up to 20 digits of base 100, which are pairs of decimal digits from the point to both
/// sides, so 39 or 40 decimal digits "depending on the position of the decimal point" (SQL Language Reference 10.2, 2-10; the same in
/// 19 and 23, NUMBER Data Type), from 1.0 x 10^-130 to below 1.0 x 10^126 (23, 2-12). `None` for 0, and if it is no such number.
pub fn long_number(text: &str) -> Option<LongNumber> {
    let (negative, digits, scale) = parts_of_number(text)?;
    let kept = digits.trim_end_matches('0');
    let scale = scale - (digits.len() - kept.len()) as i64;
    // Where the point is, from the left of the digits.
    let point = kept.len() as i64 - scale;
    // The first digit is alone in its pair where a pair ends at an odd place.
    let alone = point.rem_euclid(2) as usize;
    if kept.is_empty() || !(-129..=126).contains(&point) || (kept.len() + alone).div_ceil(2) > 20 {
        return None;
    }
    let first = &kept[..kept.len().min(38)];
    let value: i128 = first.parse().ok()?;
    let cut = Decimal::new(if negative { -value } else { value }, i32::try_from(scale - (kept.len() - first.len()) as i64).ok()?);
    let sign = if negative { "-" } else { "" };
    let text = if point <= 0 {
        format!("{sign}0.{}{kept}", "0".repeat(point.unsigned_abs() as usize))
    } else if scale <= 0 {
        format!("{sign}{kept}{}", "0".repeat(scale.unsigned_abs() as usize))
    } else {
        let (before, after) = kept.split_at(point as usize);
        format!("{sign}{before}.{after}")
    };
    Some(LongNumber { cut, is_cut: first.len() < kept.len(), text })
}

/// The SQLSTATE of an error of the database, by Table 8-4 of the Pro*COBOL Programmer's Guide
/// (26, "How Errors Map to SQLSTATE Codes"; the same in 10.2, 8-23 to 8-26). Single numbers come
/// before the ranges which have them, as 01405 of 22002 is in 01401 to 01489 of 72000. Any other
/// is 99999 ("all others").
pub fn state_of_ora(code: i32) -> &'static str {
    const SINGLE: &[(i32, &str)] = &[
        (0, "00000"),
        (1095, "02000"),
        (1403, "02000"),
        (1427, "21000"),
        (1401, "22001"),
        (1406, "22001"),
        (1405, "22002"),
        (1426, "22003"),
        (1438, "22003"),
        (1455, "22003"),
        (1457, "22003"),
        (1476, "22012"),
        (911, "22019"),
        (1425, "22019"),
        (1411, "22022"),
        (1025, "22023"),
        (1488, "22023"),
        (1424, "22025"),
        (1400, "23000"),
        (1, "23000"),
        (1410, "24000"),
        (8006, "24000"),
        (22, "42000"),
        (251, "42000"),
        (1031, "42000"),
        (1402, "44000"),
    ];
    const RANGES: &[(i32, i32, &str)] = &[
        (1479, 1480, "22024"),
        (1001, 1003, "24000"),
        (2091, 2092, "40000"),
        (2290, 2299, "23000"),
        (1490, 1493, "42000"),
        (2420, 2424, "42000"),
        (4000, 4019, "22023"),
        (3000, 3099, "0A000"),
        (1800, 1899, "22008"),
        (900, 999, "42000"),
        (1700, 1799, "42000"),
        (1900, 2099, "42000"),
        (2140, 2289, "42000"),
        (2450, 2499, "42000"),
        (3276, 3299, "42000"),
        (4040, 4059, "42000"),
        (4070, 4099, "42000"),
        (370, 429, "60000"),
        (600, 899, "60000"),
        (6430, 6449, "60000"),
        (7200, 7999, "60000"),
        (9700, 9999, "60000"),
        (18, 35, "61000"),
        (50, 68, "61000"),
        (2376, 2399, "61000"),
        (4020, 4039, "61000"),
        (100, 120, "62000"),
        (440, 569, "62000"),
        (150, 159, "63000"),
        (2700, 2899, "63000"),
        (3100, 3199, "63000"),
        (6200, 6249, "63000"),
        (200, 369, "64000"),
        (1100, 1250, "64000"),
        (6500, 6599, "65000"),
        (6000, 6149, "66000"),
        (6250, 6429, "66000"),
        (6600, 6999, "66000"),
        (12100, 12299, "66000"),
        (12500, 12599, "66000"),
        (430, 439, "67000"),
        (570, 599, "69000"),
        (7000, 7199, "69000"),
        (1000, 1099, "72000"),
        (1401, 1489, "72000"),
        (1495, 1499, "72000"),
        (1500, 1699, "72000"),
        (2400, 2419, "72000"),
        (2425, 2449, "72000"),
        (4060, 4069, "72000"),
        (8000, 8190, "72000"),
        (12000, 12019, "72000"),
        (12300, 12499, "72000"),
        (12700, 21999, "72000"),
        (10000, 10999, "90000"),
    ];
    if let Some((_, state)) = SINGLE.iter().find(|(c, _)| *c == code) {
        return state;
    }
    RANGES.iter().filter(|(from, to, _)| (*from..=*to).contains(&code)).min_by_key(|(from, to, _)| to - from).map_or("99999", |(_, _, state)| state)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each appearance of a place-holder in a dynamic block is a bind variable of its own (Pro*COBOL Programmer's Guide 10.2, 9-22);
    /// in a static block a host variable is one, however often it occurs.
    #[test]
    fn place_holders_of_a_dynamic_block_9_22() {
        let text = "BEGIN :P := 40 + :P; F(:Q, :P); END;";
        let names = |n: &[&str]| n.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(bound_dynamic(text).unwrap(), ("BEGIN :1 := 40 + :2; F(:3, :4); END;".to_string(), names(&["P", "P", "Q", "P"])));
        assert_eq!(bound(text).unwrap(), ("BEGIN :1 := 40 + :1; F(:2, :1); END;".to_string(), names(&["P", "Q"])));
    }

    /// The end of the text of a unit of PL/SQL (Pro*COBOL Programmer's Guide 10.2, 6-15, 6-16; PL/SQL Language Reference 19, ch. 15): a static
    /// one gets the semicolon of its END, a type and a trigger with CALL none; the text of dynamic SQL stays as it is, with `:NEW` of a trigger.
    #[test]
    fn the_end_of_a_unit_of_plsql_6_15() {
        for head in [
            "CREATE PROCEDURE P IS BEGIN NULL;",
            "CREATE OR REPLACE FUNCTION F RETURN NUMBER AS BEGIN RETURN 1;",
            "create or replace noneditionable package P as N NUMBER;",
            "CREATE EDITIONABLE PACKAGE BODY P AS",
            "CREATE TYPE BODY T AS MEMBER FUNCTION F RETURN NUMBER IS BEGIN RETURN 1; END;",
            "CREATE TRIGGER R AFTER INSERT ON T BEGIN NULL;",
            "CREATE TRIGGER R FOR INSERT ON T COMPOUND TRIGGER AFTER STATEMENT IS BEGIN NULL; END AFTER STATEMENT;",
            "CREATE TRIGGER R AFTER INSERT ON T DECLARE N NUMBER; BEGIN NULL;",
            // CALL is no reserved word: a column in the event and in the condition, and a table.
            "CREATE TRIGGER R AFTER UPDATE OF CALL ON T BEGIN NULL;",
            "CREATE TRIGGER R AFTER INSERT ON T FOR EACH ROW WHEN (NEW.CALL = 1) BEGIN NULL;",
            "CREATE TRIGGER R AFTER INSERT ON CALL BEGIN NULL;",
        ] {
            let text = format!("{head} END");
            assert_eq!(bound(&text).unwrap(), (format!("{text};"), Vec::new()));
            assert_eq!(bound_dynamic(&text).unwrap(), (text.clone(), Vec::new()));
            assert_eq!(bound_dynamic(&format!("{text};")).unwrap(), (format!("{text};"), Vec::new()));
        }
        for text in ["CREATE TYPE T AS OBJECT (A NUMBER)", "CREATE TRIGGER R AFTER INSERT ON T CALL P", "CREATE TRIGGER R AFTER UPDATE OF COMPOUND ON T CALL P", "CREATE TABLE T (A NUMBER)", "CREATE OR REPLACE VIEW V AS SELECT 1 A FROM DUAL"] {
            assert_eq!(bound(text).unwrap(), (text.to_string(), Vec::new()));
            assert_eq!(bound_dynamic(text).unwrap(), (text.to_string(), Vec::new()));
        }
        let trigger = "CREATE TRIGGER R BEFORE INSERT ON T FOR EACH ROW BEGIN :NEW.A := :OLD.A; END;";
        assert_eq!(bound_dynamic(trigger).unwrap(), (trigger.to_string(), Vec::new()));
        assert_eq!(crate::sql::binds(trigger), (Vec::new(), Vec::new(), false));
    }

    /// The text of a static CREATE for a database through ODBC goes without a semicolon of ours: that of `bound` is what Oracle needs
    /// (Pro*COBOL Programmer's Guide 10.2, 6-15, 6-16). Host variables stay one bind variable for each place.
    #[test]
    fn a_unit_through_odbc_goes_as_it_is() {
        for text in [
            "CREATE PROCEDURE P AS BEGIN SELECT 1; END",
            "CREATE FUNCTION F () RETURNS INT BEGIN RETURN 1; END",
            "CREATE TRIGGER R AFTER INSERT ON T FOR EACH ROW BEGIN SET @A = 1; END",
        ] {
            assert_eq!(bound_odbc(text).unwrap(), (text.to_string(), Vec::new()));
            assert_eq!(bound(text).unwrap().0, format!("{text};"));
        }
        assert_eq!(bound_odbc("CREATE PROCEDURE P AS SELECT :A, :A").unwrap(), ("CREATE PROCEDURE P AS SELECT :1, :2".to_string(), vec!["A".to_string(), "A".to_string()]));
        assert_eq!(bound_odbc("BEGIN P(:A, :A); END").unwrap(), ("BEGIN P(:1, :1); END;".to_string(), vec!["A".to_string()]));
    }

    #[test]
    fn host_variables_are_bind_variables() {
        let (text, names) = bound("SELECT ENAME, SAL INTO :EMP-NAME, :SALARY:SAL-IND FROM EMP WHERE EMPNO = :emp-number").unwrap();
        assert_eq!(text, "SELECT ENAME, SAL  FROM EMP WHERE EMPNO = :1");
        assert_eq!(names, ["EMP-NUMBER"]);
        let (text, names) = bound("UPDATE EMP SET SAL = :SAL INDICATOR :SAL-IND, COMM = ':X' WHERE EMPNO = :ID OR MGR = :ID").unwrap();
        assert_eq!(text, "UPDATE EMP SET SAL = :1, COMM = ':X' WHERE EMPNO = :2 OR MGR = :3");
        assert_eq!(names, ["SAL", "ID", "ID"]);
        // Q'...' and NQ'...' end with their own delimiter, and a quote in them is a character; the Q of another word is none
        // (SQL Language Reference 19, "Text Literals"; T0686).
        let (text, names) = bound("BEGIN :A := q'[it's :X]'; :B := Nq'!it's :Y!'; :C := SQ'it'; :D := q'(')'; END;").unwrap();
        assert_eq!(text, "BEGIN :1 := q'[it's :X]'; :2 := Nq'!it's :Y!'; :3 := SQ'it'; :4 := q'(')'; END;");
        assert_eq!(names, ["A", "B", "C", "D"]);
        // The indicator after a blank or a new line (Pro*COBOL Programmer's Guide 10.2, 2-5, 4-19), also in a block, where `:A := :B` has none.
        let (text, names) = bound("INSERT INTO T VALUES (:K :K-I, :V\n:V-I, :W INDICATOR:W-I)").unwrap();
        assert_eq!((text.as_str(), names), ("INSERT INTO T VALUES (:1, :2, :3)", ["K", "V", "W"].map(String::from).to_vec()));
        let (text, names) = bound("BEGIN P(:V :I); :A := :B; :A:=:B; FOR J IN :N..:K LOOP NULL; END LOOP; END;").unwrap();
        assert_eq!(text, "BEGIN P(:1); :2 := :3; :2:=:3; FOR J IN :4 ..:5 LOOP NULL; END LOOP; END;");
        assert_eq!(names, ["V", "A", "B", "N", "K"]);
        // The text of dynamic SQL is the program's own: each is a place-holder.
        // INTO of a CALL is part of it, and its host variable one of USING (6-16, 9-22); that of a query is left out.
        assert_eq!(bound_dynamic("call F(:A) into :B").unwrap(), ("call F(:1) into :2".to_string(), vec!["A".to_string(), "B".to_string()]));
        assert_eq!(bound_dynamic("SELECT A INTO :B FROM T WHERE C = :C").unwrap().1, ["C"]);
        let (text, names) = bound_dynamic("INSERT INTO T VALUES (:A :B)").unwrap();
        assert_eq!((text.as_str(), names), ("INSERT INTO T VALUES (:1 :2)", ["A", "B"].map(String::from).to_vec()));
        // INTO of INSERT is not that of a query.
        let (text, _) = bound("INSERT INTO EMP (EMPNO) VALUES (:ID)").unwrap();
        assert_eq!(text, "INSERT INTO EMP (EMPNO) VALUES (:1)");
        // In a block of PL/SQL INTO and := are its own, and a host variable is one bind variable.
        let (text, names) = bound("BEGIN SELECT COUNT(*) INTO :N FROM EMP; :M := :N + 1; END").unwrap();
        assert_eq!(text, "BEGIN SELECT COUNT(*) INTO :1 FROM EMP; :2 := :1 + 1; END;");
        assert_eq!(names, ["N", "M"]);
        // The bounds of a range (PL/SQL Language Reference 19, Example 12-28), and a difference without blanks.
        let (text, names) = bound("BEGIN FORALL i IN :lower..:upper DELETE FROM E WHERE D = :depts(i); :R.N := :A-:B:C; :A- :B-1..9; :X--Y\n; END;").unwrap();
        assert_eq!(text, "BEGIN FORALL i IN :1 ..:2 DELETE FROM E WHERE D = :3(i); :4 := :5-:6; :5- :7 ..9; :8\n; END;");
        assert_eq!(names, ["LOWER", "UPPER", "DEPTS", "R.N", "A", "B", "B-1", "X--Y"]);
        // With another colon after the difference.
        let (text, names) = bound("BEGIN P(:A-:B,:C); :N := :A-:B-:C; :S := :A-:B||':'; END;").unwrap();
        assert_eq!(text, "BEGIN P(:1-:2,:3); :4 := :1-:2-:3; :5 := :1-:2||':'; END;");
        assert_eq!(names, ["A", "B", "C", "N", "S"]);
        // With parentheses after the minus.
        let (text, names) = bound("BEGIN :C := :G.A-(:B); P(:G.A-(:C)); END;").unwrap();
        assert_eq!(text, "BEGIN :1 := :2-(:3); P(:2-(:1)); END;");
        assert_eq!(names, ["C", "G.A", "B"]);
    }

    /// `[database]`, which cannot be there with answers (docs/using/input/databases.md, "A database for Pro*COBOL").
    #[test]
    fn a_description_with_a_database() {
        let read = |t: &str| crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new(""));
        use crate::{Database, Plsql, Server};
        let database = |t: &str| read(&format!("[database]\n{t}")).map(|d| d.database.unwrap());
        let refused = |t: &str| read(&format!("[database]\n{t}")).unwrap_err().message;
        // With connect the database executes the blocks too, by default.
        let d = database("kind = \"oracle\"\nconnect = \"//h:1521/X\"").unwrap();
        assert_eq!(d, Database { server: Server::Oracle, version: None, connect: Some("//h:1521/X".into()), plsql: Plsql::Database, session: None });
        // The major version of the server (Oracle AI Database 26ai is release 23.26).
        let d = database("kind = \"oracle:23\"\nconnect = \"//h:1521/X\"").unwrap();
        assert_eq!(d.version, Some(23));
        // Without connect the answers stand for the database, also for the blocks by default.
        let d = database("kind = \"oracle\"").unwrap();
        assert_eq!(d, Database { server: Server::Oracle, version: None, connect: None, plsql: Plsql::Mock, session: None });
        assert_eq!(database("kind = \"oracle\"\nconnect = \"//h:1521/X\"\nplsql = \"mock\"").unwrap().plsql, Plsql::Mock);
        // The interpreter of PL/SQL for the blocks, with connect or without, of the version of kind:
        // 19, 21, 23 and 26.
        for v in [19, 21, 23, 26] {
            let d = database(&format!("kind = \"oracle:{v}\"\nplsql = \"interpreter\"")).unwrap();
            assert_eq!(d, Database { server: Server::Oracle, version: Some(v), connect: None, plsql: Plsql::Interpreter, session: None });
            assert_eq!(database(&format!("kind = \"oracle:{v}\"\nconnect = \"//h:1521/X\"\nplsql = \"interpreter\"")).unwrap().plsql, Plsql::Interpreter);
        }
        // What is refused.
        let e = refused("kind = \"oracle\"\nplsql = \"database\"");
        assert!(e.contains("plsql \"database\" needs connect"), "{e}");
        let e = refused("kind = \"oracle\"\nplsql = \"interpreter\"");
        assert!(
            e.contains("plsql \"interpreter\" needs the version of Oracle in kind, which can be \"oracle:19\", \"oracle:21\", \"oracle:23\", \"oracle:26\""),
            "{e}"
        );
        let e = refused("kind = \"oracle:18\"\nplsql = \"interpreter\"");
        assert!(
            e.contains("not supported: the interpreter of PL/SQL for Oracle Database 18; it is for \"oracle:19\", \"oracle:21\", \"oracle:23\", \"oracle:26\" only"),
            "{e}"
        );
        let e = refused("kind = \"oracle:20\"\nplsql = \"interpreter\"");
        assert!(e.contains("for Oracle Database 20; it is for \"oracle:19\", \"oracle:21\", \"oracle:23\", \"oracle:26\" only"), "{e}");
        let e = refused("kind = \"oracle\"\ndefault = \"//h:1521/X\"");
        assert!(e.contains("database has no default: where CONNECT connects is connect"), "{e}");
        let e = refused("kind = \"oracle\"\nplsql = \"both\"");
        assert!(e.contains("plsql both is not known: it can be \"database\", \"interpreter\" or \"mock\""), "{e}");
        for kind in ["oracle:23.26", "oracle:023", "oracle:", "oracle:0", "oracle:x"] {
            let e = refused(&format!("kind = \"{kind}\""));
            assert!(e.contains(&format!("the kind of database {kind} is not known: the version after \"oracle:\" is the major version")), "{e}");
        }
        let e = refused("kind = \"informix\"");
        assert!(e.contains("the kind of database informix is not known"), "{e}");
        let e = refused("connect = \"//h:1521/X\"");
        assert!(e.contains("database needs kind"), "{e}");
        // Answers with connect only for the blocks of plsql = "mock"; without connect they are the database.
        let e = read("other-sql = { sqlcode = 0 }\n[database]\nkind = \"oracle\"\nconnect = \"//h:1521/X\"").unwrap_err();
        assert!(e.message.contains("database with connect cannot be there with sql or other-sql"), "{e}");
        let e = read("other-sql = { sqlcode = 0 }\n[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\nplsql = \"interpreter\"").unwrap_err();
        assert!(e.message.contains("database with connect cannot be there with sql or other-sql"), "{e}");
        read("other-sql = { sqlcode = 0 }\n[database]\nkind = \"oracle\"\nconnect = \"//h:1521/X\"\nplsql = \"mock\"").unwrap();
        read("other-sql = { sqlcode = 0 }\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"").unwrap();
    }

    /// `[database]` of OpenESQL through ODBC: `kind` names the server, as no directive chooses the
    /// database, which is that of the data source of CONNECT (bcj1764777205979, HRDBRHSQLO12 of
    /// Visual COBOL 11.0, qqt1742952490982 of 12.0); `connect` is the default data source
    /// (input.md, "A database through ODBC").
    #[test]
    fn a_description_with_a_database_through_odbc_bcj1764777205979() {
        let read = |t: &str| crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new(""));
        use crate::{Database, Plsql, Server};
        let database = |t: &str| read(&format!("[database]\n{t}")).map(|d| d.database.unwrap());
        let refused = |t: &str| read(&format!("[database]\n{t}")).unwrap_err().message;
        for (kind, server) in [("sqlserver", Server::SqlServer), ("postgresql", Server::PostgreSql), ("mysql", Server::MySql), ("db2", Server::Db2)] {
            // Without connect: CONNECT names the data source.
            let d = database(&format!("kind = \"{kind}\"")).unwrap();
            assert_eq!(d, Database { server, version: None, connect: None, plsql: Plsql::Database, session: None });
            assert!(server.is_odbc());
            let d = database(&format!("kind = \"{kind}\"\nconnect = \"DSN=PG\"")).unwrap();
            assert_eq!(d.connect.as_deref(), Some("DSN=PG"));
            // The database answers every statement: no answers beside it.
            let e = read(&format!("other-sql = {{ sqlcode = 0 }}\n[database]\nkind = \"{kind}\"")).unwrap_err();
            assert!(e.message.contains("a database of OpenESQL through ODBC cannot be there with sql or other-sql"), "{e}");
            // plsql and session are of Pro*COBOL.
            let e = refused(&format!("kind = \"{kind}\"\nplsql = \"database\""));
            assert!(e.contains("plsql is for the blocks of PL/SQL of Pro*COBOL"), "{e}");
            let e = refused(&format!("kind = \"{kind}\"\nsession = {{ user = \"A\" }}"));
            assert!(e.contains("session is for the interpreter of PL/SQL of Pro*COBOL"), "{e}");
        }
        assert!(!Server::Oracle.is_odbc());
        // A version of SQL Server, for its T-SQL one day.
        assert_eq!(database("kind = \"sqlserver:2022\"").unwrap().version, Some(2022));
        for kind in ["sqlserver:", "sqlserver:x", "sqlserver:02022"] {
            let e = refused(&format!("kind = \"{kind}\""));
            assert!(e.contains(&format!("the kind of database {kind} is not known: the version after \"sqlserver:\" is that of SQL Server")), "{e}");
        }
        let e = refused("kind = \"postgresql:16\"");
        assert!(e.contains("only \"sqlserver\" has a version"), "{e}");
    }

    /// The language and territory of the sessions, from NLS_LANG of the description and never from
    /// the environment of the process or the locale of the JVM (Database Globalization Support
    /// Guide 19, "Choosing a Locale with the NLS_LANG Environment Variable", GUID-86A29834;
    /// without NLS_LANG those of the instance, "Overriding Language and Territory
    /// Specifications", GUID-1344B558, Database Reference 19 GUID-0DD64F19, GUID-161ABCAF; set in
    /// one block, "Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a
    /// Session", GUID-7ADAF88C).
    #[test]
    fn session_language_and_territory_from_nls_lang_guid_86a29834() {
        let nls = |t: &str| session_nls(&crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new("")).unwrap());
        let of = |l: &str, t: &str| Some(SessionNls { language: l.into(), territory: t.into() });
        assert_eq!(nls("environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }"), Ok(of("JAPANESE", "JAPAN")));
        assert_eq!(nls("environment = { NLS_LANG = \"japanese_japan.ja16sjis\" }"), Ok(of("JAPANESE", "JAPAN")));
        assert_eq!(nls("environment = { NLS_LANG = \"JAPANESE_JAPAN\" }"), Ok(of("JAPANESE", "JAPAN")));
        assert_eq!(nls("environment = { NLS_LANG = \"SIMPLIFIED CHINESE_CHINA.ZHS16GBK\" }"), Ok(of("SIMPLIFIED CHINESE", "CHINA")));
        assert_eq!(nls("environment = { NLS_LANG = \"AMERICAN_UNITED KINGDOM.AL32UTF8\" }"), Ok(of("AMERICAN", "UNITED KINGDOM")));
        // "If the language is not specified, then the value defaults to AMERICAN."
        assert_eq!(nls("environment = { NLS_LANG = \"_JAPAN.JA16SJIS\" }"), Ok(of("AMERICAN", "JAPAN")));
        // Only the character set: AMERICAN_AMERICA (NLS_LANG FAQ item 5; SQL*Plus 19, GUID-EABC3386).
        assert_eq!(nls("environment = { NLS_LANG = \".JA16SJIS\" }"), Ok(of("AMERICAN", "AMERICA")));
        // Not set, or not in the description: those of the instance (GUID-1344B558).
        assert_eq!(nls("environment = { NLS_LANG = false }"), Ok(None));
        assert_eq!(nls(""), Ok(None));
        // One block: the values, or those of NLS_INSTANCE_PARAMETERS, and the character set of the database.
        let block = session_block(of("JAPANESE", "JAPAN").as_ref());
        assert!(block.contains("L := 'JAPANESE'; T := 'JAPAN';") && block.contains("ALTER SESSION SET NLS_LANGUAGE = ''' || L || ''' NLS_TERRITORY = ''' || T"), "{block}");
        assert!(block.contains("SELECT VALUE INTO :CS FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET'"), "{block}");
        assert!(session_block(None).contains("FROM NLS_INSTANCE_PARAMETERS"));
        // Without the territory, which "is derived from the language value", no guide says which.
        for v in ["JAPANESE.JA16SJIS", "JAPANESE_.JA16SJIS", "JAPANESE"] {
            let e = nls(&format!("environment = {{ NLS_LANG = \"{v}\" }}")).unwrap_err();
            assert!(e.starts_with(&format!("not supported: NLS_LANG = \"{v}\" without a territory")), "{e}");
        }
        // Names of Tables A-1 and A-3 have letters and blanks: a quote or a period is none.
        for v in ["JAPANESE_JA'PAN.JA16SJIS", "JAPANESE_JA.PAN.JA16SJIS"] {
            let e = nls(&format!("environment = {{ NLS_LANG = \"{v}\" }}")).unwrap_err();
            assert!(e.contains("has no language and territory of Oracle"), "{e}");
        }
    }

    /// `[database.session]`: the values of USER, UID and SYS_CONTEXT('USERENV', parameter) for
    /// the interpreter of PL/SQL without a database (docs/using/input/interpreters.md, "The interpreter of PL/SQL").
    /// Oracle Database is connected to in the character set of NLS_LANG, as OCI is for Pro*COBOL
    /// (Globalization Support Guide 19, GUID-372A5104), but in UTF-8 for the interpreter of
    /// PL/SQL, which has characters; and without NLS_LANG, or with one which is not supported.
    #[test]
    fn the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104() {
        use crate::Plsql;
        let read = |t: &str| crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new("")).unwrap();
        let sjis = read("environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }");
        assert_eq!(client(&sjis, Plsql::Database).map(|(n, _)| n).as_deref(), Some("JA16SJIS"));
        assert_eq!(client(&sjis, Plsql::Mock).map(|(n, _)| n).as_deref(), Some("JA16SJIS"));
        assert!(client(&sjis, Plsql::Interpreter).is_none());
        assert!(client(&read(""), Plsql::Database).is_none());
        assert!(client(&read("environment = { NLS_LANG = \"AMERICAN_AMERICA.WE8ISO8859P1\" }"), Plsql::Database).is_none());
        assert_eq!(client(&read("environment = { NLS_LANG = false }"), Plsql::Database).map(|(n, _)| n).as_deref(), Some("US7ASCII"));
        // Characters of the private use planes 15 and 16 stand for nothing else (T0271 S2b): the
        // answers can have them, and a set which lacks them refuses them when they are put.
        let answers = |set: &str| crate::Description::parse(&format!("format = 1\nenvironment = {{ NLS_LANG = \"{set}\" }}\n[[sql]]\nstatement = \"SELECT A INTO :A FROM T\"\nrows = [[\"\\U00100041\"]]\n"), "in.toml", std::path::Path::new(""));
        assert!(answers("JAPANESE_JAPAN.JA16SJIS").is_ok());
        assert!(answers("AMERICAN_AMERICA.AL32UTF8").is_ok());
    }

    #[test]
    fn session_values_of_the_description() {
        use crate::{Plsql, SessionValues};
        let read = |t: &str| crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new(""));
        let session = |t: &str| read(&format!("{t}")).map(|d| d.database.unwrap().session.unwrap());
        let refused = |t: &str| read(&format!("{t}")).unwrap_err().message;
        let interpreter = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
        // The keys, in a table or inline; a parameter of userenv in any case, false for NULL.
        let s = session(&format!("{interpreter}[database.session]\nuser = \"COBALTITE\"\nuid = 136\n[database.session.userenv]\ncurrent_schema = \"APP\"\nPROXY_USER = false\n")).unwrap();
        assert_eq!(s, SessionValues { user: Some("COBALTITE".into()), uid: Some(136), userenv: [("CURRENT_SCHEMA".to_string(), Some("APP".to_string())), ("PROXY_USER".to_string(), None)].into_iter().collect() });
        let s = session(&format!("{interpreter}session = {{ user = \"A\", uid = 1, userenv = {{ sid = \"7\" }} }}\n")).unwrap();
        assert_eq!(s, SessionValues { user: Some("A".into()), uid: Some(1), userenv: [("SID".to_string(), Some("7".to_string()))].into_iter().collect() });
        // An empty session, and the values it does not give.
        assert_eq!(session(&format!("{interpreter}session = {{}}\n")).unwrap(), SessionValues::default());
        assert_eq!(read(interpreter).unwrap().database.unwrap().session, None);
        // With connect the database answers; without plsql = "interpreter" the interpreter does not run the blocks.
        let e = refused("[database]\nkind = \"oracle:23\"\nconnect = \"//h:1521/X\"\nplsql = \"interpreter\"\n[database.session]\nuser = \"A\"\n");
        assert!(e.contains("database with connect cannot be there with session: the database answers the session functions then"), "{e}");
        for t in ["[database]\nkind = \"oracle:23\"\n[database.session]\nuser = \"A\"\n", "[database]\nkind = \"oracle:23\"\nplsql = \"mock\"\nsession = { user = \"A\" }\n"] {
            let e = refused(t);
            assert!(e.contains("session needs plsql = \"interpreter\""), "{e}");
        }
        // What is refused in [database.session].
        let e = refused(&format!("{interpreter}session = \"A\"\n"));
        assert!(e.contains("session must be a table"), "{e}");
        let e = refused(&format!("{interpreter}[database.session]\nfoo = \"A\"\n"));
        assert!(e.contains("foo is not something which session has"), "{e}");
        let e = refused(&format!("{interpreter}[database.session]\nuser = 1\n"));
        assert!(e.contains("user must be a text"), "{e}");
        let e = refused(&format!("{interpreter}[database.session]\nuid = \"1\"\n"));
        assert!(e.contains("uid must be an integer, and not too large"), "{e}");
        let e = refused(&format!("{interpreter}[database.session]\nuserenv = \"x\"\n"));
        assert!(e.contains("userenv must be a table"), "{e}");
        let e = refused(&format!("{interpreter}[database.session.userenv]\nSID = 1\n"));
        assert!(e.contains("userenv.SID must be a text"), "{e}");
        // The parameters of USERENV of SYS_CONTEXT (SQL Language Reference 23, Table 18); measured:
        // any other name, also CONNECTION_CLASS of the table on Free 23.26.4, is ORA-02003.
        for (name, shown) in [("NOPE", "NOPE"), ("\" CURRENT_SCHEMA \"", " CURRENT_SCHEMA "), ("CONNECTION_CLASS", "CONNECTION_CLASS")] {
            let e = refused(&format!("{interpreter}[database.session.userenv]\n{name} = \"x\"\n"));
            assert!(e.contains(&format!("'{shown}' is not a parameter of USERENV: SYS_CONTEXT('USERENV', '{shown}') raises ORA-02003")), "{e}");
        }
        let e = refused(&format!("{interpreter}[database.session.userenv]\nsid = \"1\"\nSID = \"2\"\n"));
        assert!(e.contains("userenv has SID more than once"), "{e}");
        assert_eq!(read(interpreter).unwrap().database.unwrap().plsql, Plsql::Interpreter);
    }

    /// A national text (`BindKind::National`) is the AL16UTF16 of its PIC N host variable, which
    /// can be used with PIC N (Pro*COBOL Programmer's Guide 12.2, 4.9 on 4-32), and which goes as
    /// an NVARCHAR2 (Developer's Guide 26, 14.8.5): UTF-16 with the high byte first, read strictly.
    #[test]
    fn national_texts_are_al16utf16_4_32() {
        assert_eq!(national_chars("A\u{3042}\u{1F600}"), Chars(vec![0x00, 0x41, 0x30, 0x42, 0xD8, 0x3D, 0xDE, 0x00]));
        assert_eq!(national_text(&Chars(vec![0x00, 0x41, 0x30, 0x42, 0xD8, 0x3D, 0xDE, 0x00])).as_deref(), Ok("A\u{3042}\u{1F600}"));
        assert_eq!(national_text(&Chars(Vec::new())).as_deref(), Ok(""));
        let e = national_text(&Chars(vec![0x00, 0x41, 0x30])).unwrap_err();
        assert!(e.contains("X'004130' has an odd number of bytes"), "{e}");
        let e = national_text(&Chars(vec![0xDE, 0x00, 0x00, 0x41])).unwrap_err();
        assert!(e.contains("X'DE000041' has half of a surrogate pair alone"), "{e}");
    }

    /// The texts of a database are the bytes of the character set of its connection, that of
    /// NLS_LANG for the program (Pro*COBOL Programmer's Guide 12.2, 4-33; GUID-372A5104): the log
    /// of COBALTITE_DATABASE_LOG writes one which is ASCII as a string and any other as its bytes,
    /// so that X'8790' of JA16SJIS is X'8790' there, and not a character which stands for it.
    #[test]
    fn texts_are_bytes_of_the_connection_guid_372a5104() {
        let national = |t: &str| {
            let mut out = String::new();
            bind_json(&Bind { value: Some(national_chars(t)), kind: BindKind::National, declared: 0 }).write(&mut out);
            out
        };
        // A national text, of PIC N, is the bytes of its AL16UTF16 in the log, ASCII too (T0282).
        assert_eq!(national("A\u{E9}"), r#"[["bytes","004100E9"],"National"]"#);
        assert_eq!(national("\u{1F600}"), r#"[["bytes","D83DDE00"],"National"]"#);
        let json = |v: Option<&Chars>| {
            let mut out = String::new();
            chars_json(v).write(&mut out);
            out
        };
        assert_eq!(json(Some(&Chars::from("SELECT 'A\"B' FROM DUAL"))), r#""SELECT 'A\"B' FROM DUAL""#);
        assert_eq!(json(Some(&Chars(vec![0x87, 0x90]))), r#"["bytes","8790"]"#);
        assert_eq!(json(Some(&Chars(vec![b'A', 0x82, 0xA0]))), r#"["bytes","4182A0"]"#);
        assert_eq!(json(None), "null");
        assert_eq!(format!("{:?}", Chars::from("ABC")), r#""ABC""#);
        assert_eq!(format!("{:?}", Chars(vec![0x87, 0x90])), "X'8790'");
        // The texts of the program in the character set of NLS_LANG, and in UTF-8 without it.
        let read = |t: &str| crate::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new("")).unwrap();
        let sjis = Texts::of(&read("environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }"));
        assert_eq!(sjis.put("\u{3042}A"), Ok(Chars(vec![0x82, 0xA0, b'A'])));
        assert_eq!(sjis.shown(&Chars(vec![0x82, 0xA0, b'A'])), "\u{3042}A");
        // What is only shown has U+FFFD for bytes which are no character; no code stands for
        // other bytes inside any more (T0271 S2b): U+2252 is sent as its own code, X'81E0'.
        assert_eq!(sjis.shown(&Chars(vec![0x87, 0x90, 0x85])), "\u{2252}\u{FFFD}");
        assert_eq!(sjis.put("\u{2252}"), Ok(Chars(vec![0x81, 0xE0])));
        assert_eq!(sjis.put("\u{108790}"), Ok(Chars(vec![0x81, 0x48])));
        let utf8 = Texts::of(&read(""));
        assert_eq!(utf8.put("\u{3042}"), Ok(Chars("\u{3042}".as_bytes().to_vec())));
        assert_eq!(utf8.shown(&Chars(vec![0x82, 0xA0])), "\u{FFFD}\u{FFFD}");
        assert_eq!(utf8.message(&Chars(vec![b'O', 0xFF])), "O\u{FFFD}");
        let e = Texts::of(&read("environment = { NLS_LANG = false }")).put("\u{3042}").unwrap_err();
        assert!(e.starts_with("not supported: the character \u{3042} (U+3042) in a text for the database"), "{e}");
    }

    /// Pro*COBOL Programmer's Guide 26, Table 8-4 (error-handling-and-diagnostics.html of the
    /// Japanese one, whose table has its rows where they belong).
    #[test]
    fn sqlstate_by_table_8_4() {
        assert_eq!(state_of_ora(1403), "02000");
        assert_eq!(state_of_ora(1), "23000");
        assert_eq!(state_of_ora(1405), "22002");
        assert_eq!(state_of_ora(1476), "22012");
        assert_eq!(state_of_ora(1427), "21000");
        assert_eq!(state_of_ora(942), "42000");
        assert_eq!(state_of_ora(1450), "72000");
        assert_eq!(state_of_ora(1002), "24000");
        assert_eq!(state_of_ora(6502), "65000");
        assert_eq!(state_of_ora(30000), "99999");
    }

    /// The NUMBERs of Oracle, of up to 38 digits and from 1.0 x 10^-130 to below 1.0 x 10^126 (SQL
    /// Language Reference 23, 2-12), as the client writes them.
    #[test]
    fn numbers_of_oracle_as_texts() {
        let n = |t: &str| oracle_number(t).map(|d| (d.value, d.scale));
        assert_eq!(n("12.50"), Some((1250, 2)));
        assert_eq!(n("-.5"), Some((-5, 1)));
        assert_eq!(n("100"), Some((100, 0)));
        assert_eq!(n("1.5E+3"), Some((1500, 0)));
        assert_eq!(n("1E-130"), Some((1, 130)));
        assert_eq!(n("9.9999999999999999999999999999999999999E+125"), Some((99999999999999999999999999999999999999, -88)));
        assert_eq!(n("-1.0E+125"), Some((-10, -124)));
        assert_eq!(n("0.000000000000000000000000000000000000000000012"), Some((12, 45)));
        assert_eq!(n("12345678901234567890123456789012345678"), Some((12345678901234567890123456789012345678, 0)));
        assert_eq!(n("0"), Some((0, 0)));
        assert_eq!(n("123456789012345678901234567890123456789"), None);
        assert_eq!(n("1.2.3"), None);
        assert_eq!(n("E5"), None);
    }

    /// A NUMBER has "up to 20 base-100 digits, which is equivalent to 39 or 40 decimal digits depending on the position of the decimal
    /// point" (SQL Language Reference 10.2, 2-10): not its length decides, but how many pairs it has from the point to both sides.
    /// PHV-227.
    #[test]
    fn numbers_of_oracle_of_20_pairs_of_digits_2_10() {
        let n = |t: &str| long_number(t).map(|n| (n.cut.value, n.cut.scale, n.is_cut, n.text));
        let threes = |count: usize| "3".repeat(count).parse::<i128>().unwrap();
        // 1/3, as ODPI-C and as a BigDecimal write it, and -1/3.
        let third = "3".repeat(40);
        for text in [format!(".{third}"), format!("0.{third}"), format!("3.{}E-1", &third[1..])] {
            assert_eq!(n(&text), Some((threes(38), 38, true, format!("0.{third}"))), "{text}");
        }
        assert_eq!(n(&format!("-.{third}")), Some((-threes(38), 38, true, format!("-0.{third}"))));
        // Cut, not rounded: 2/3.
        assert_eq!(n(&format!(".{}7", "6".repeat(39))).map(|n| n.0 % 100), Some(66));
        // 12/7 has one digit before the point, alone in its pair: 39 digits.
        let sevenths = "1.71428571428571428571428571428571428571";
        assert_eq!(n(sevenths), Some((17142857142857142857142857142857142857, 37, true, sevenths.into())));
        // 40 digits with an odd count before the point have 21 pairs, and 41 digits always have.
        assert_eq!(n(&format!("{sevenths}4")), None);
        assert_eq!(n(&format!("0.{third}3")), None);
        assert_eq!(n(&format!("0.0{third}")), None);
        assert_eq!(n(&format!("0.0{}", &third[1..])).map(|n| n.3), Some(format!("0.0{}", &third[1..])));
        // Its zeros are no digits, and it has an exponent as each NUMBER.
        assert_eq!(n(&format!("{third}00")), Some((threes(38), -4, true, format!("{third}00"))));
        assert_eq!(n("1E-130").map(|n| (n.0, n.1, n.2)), Some((1, 130, false)));
        assert_eq!(n("1E+125").map(|n| (n.0, n.1, n.2)), Some((1, -125, false)));
        assert_eq!((n("1E-131"), n("1E+126"), n("0"), n("1.2.3")), (None, None, None, None));
        // What a Decimal holds is a Number, and only the rest is long.
        assert!(matches!(oracle_value("12.50"), Some(Value::Number(_))));
        assert!(matches!(oracle_value(&format!(".{third}")), Some(Value::Long(_))));
        assert!(oracle_value(&format!(".{third}3")).is_none());
    }
}
