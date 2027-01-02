//! What an EXEC SQL statement is, as the interpreter and compiled programs both have it:
//! its text, what it does, and the host variables which it uses and sets. `P` is a place in
//! storage, which is `cobaltite_ir::Place` for the interpreter and an index into what the
//! code gives with the statement for compiled programs. What it does with an answer of a
//! description of the input is in `cobaltite_description::sql`.

use serde::{Deserialize, Serialize};

/// The same place in another occurrence of its innermost table.
pub trait Occurrence: Sized {
    fn occurrence(&self, n: u64) -> Self;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sql<P> {
    /// As it is written, without EXEC SQL and AT, and with single spaces.
    pub text: String,
    /// Pro*COBOL: the same text with the items of a group in place of the group, `:G.K, :G.V` for `:G`, if it has one: "the
    /// semantics of substituting the group item with elementary items" (Pro*COBOL Programmer's Guide 10.2, 4-17). It is what a
    /// database gets; messages and answers have the text of the program.
    #[serde(default)]
    pub substituted: Option<String>,
    pub action: SqlAction<P>,
    /// What it uses. Not the text of a dynamic statement, nor what is in the
    /// declaration of a cursor.
    pub uses: Vec<Host<P>>,
    /// What it puts a row into, or several ones if these are tables.
    pub into: Vec<Host<P>>,
    /// If it is for several rows at once.
    pub rows: Option<SqlRows<P>>,
    /// What gets to know the columns of a prepared statement.
    pub describes: Option<Box<Descriptor<P>>>,
    /// Where OPEN and EXECUTE find their host variables, or where FETCH puts a row, which
    /// is `true` then.
    pub through: Option<(Box<Descriptor<P>>, bool)>,
    /// Its step in the flow of the program, see `cobaltite_semantics::Flow`.
    pub step: usize,
    /// The database of Pro*COBOL at which it is executed, by its name or a host variable which
    /// has the name: that of AT, or that of DECLARE STATEMENT for the statement which it
    /// prepares or executes.
    pub at: Option<SqlText<P>>,
    /// For Pro*COBOL: the options of its precompiler, which tell what it does where Db2 does
    /// something else (Pro*COBOL Programmer's Guide 10.2, chapter 14).
    pub oracle: Option<cobaltite_rules::oracle::OracleOptions>,
    /// For OpenESQL of Micro Focus, which has its own outcomes of WHENEVER (HRDBRHESQL12 of
    /// Visual COBOL 11.0), with what the options of its SQL directive change.
    #[serde(default)]
    pub open_esql: Option<cobaltite_rules::options::OpenEsqlOptions>,
    /// ERRORMAP of OpenESQL: the name of the error map which changes the SQLCODE, SQLSTATE and message
    /// which the program gets (GUID-E6B632EE, GUID-7736738D of Visual COBOL 11.0).
    #[serde(default)]
    pub error_map: Option<String>,
    /// OpenESQL: it is no statement of the program, but the CONNECT which INIT of the SQL directive makes at its start
    /// (ibk1742952485065 of Visual COBOL 12.0).
    #[serde(default)]
    pub init: bool,
    /// For Pro*COBOL with DYNAMIC=ANSI: DESCRIBE INPUT | OUTPUT ... USING DESCRIPTOR, and
    /// whether it is INPUT.
    pub describes_ansi: Option<(AnsiDescriptor<P>, bool)>,
    /// For Pro*COBOL with DYNAMIC=ANSI: USING [SQL] DESCRIPTOR of EXECUTE and OPEN.
    pub using_ansi: Option<AnsiDescriptor<P>>,
    /// For Pro*COBOL with DYNAMIC=ANSI: INTO [SQL] DESCRIPTOR of EXECUTE, OPEN and FETCH.
    pub into_ansi: Option<AnsiDescriptor<P>>,
    /// For Pro*COBOL: the SQLDA of Oracle dynamic SQL Method 4 which DESCRIBE ... INTO names,
    /// with `true` if it is DESCRIBE BIND VARIABLES (Pro*COBOL Programmer's Guide, chapter 11).
    pub describes_oracle: Option<(OracleSqlda<P>, bool)>,
    /// For Pro*COBOL: USING DESCRIPTOR of OPEN and EXECUTE with an SQLDA of Oracle dynamic SQL
    /// Method 4.
    pub using_oracle: Option<OracleSqlda<P>>,
    /// For Pro*COBOL: USING DESCRIPTOR of FETCH with an SQLDA of Oracle dynamic SQL Method 4.
    pub into_oracle: Option<OracleSqlda<P>>,
    /// For Pro*COBOL: the runtime context of the CONTEXT USE before it, `None` for DEFAULT or
    /// without one (Pro*COBOL Programmer's Guide 10.2, 12-6, E-15).
    pub context: Option<Host<P>>,
    /// For Pro*COBOL with ORACA=YES: the name of the file which has the statement, without its
    /// folder, and the line on which its EXEC SQL starts, for ORASFNM and ORASLNR (8-20).
    pub source: Option<(String, i32)>,
    /// Why the database refuses it, which can be told from its text, so that its answer must be
    /// an error: the subquery which is its table cannot be changed (see `target_subquery` of
    /// cobaltite-ir).
    #[serde(default)]
    pub refused_by_database: Option<String>,
    /// Why the manual does not tell whether the database executes it, which only the database
    /// of `[database]` decides: without one it is refused (see `target_subquery` of cobaltite-ir).
    #[serde(default)]
    pub for_the_database: Option<String>,
    /// The encoding of the source, which `--encoding` gives, when it is not UTF-8: that of the
    /// literals in storage, but not known to be that in which the database client takes the text
    /// of host variables (for Pro*COBOL that of NLS_LANG or NLS_NCHAR, 12.2, 4-33, 4-34).
    #[serde(default)]
    pub encoding: Option<String>,
    /// Why the bytes which the source has for its text are not known, if they are not, although
    /// [`Sql::codes`] has the codes which the reader recorded: a character which more than one
    /// code of the encoding of the source is, such as U+2252, which X'81E0' and X'8790' of
    /// Shift_JIS both are, in a text not read from a file in that encoding (as an editor gives
    /// it), or such a character at two codes in the statement (see `codes_of_text` of
    /// cobaltite-ir). Pro*COBOL sends the bytes of the source, which a database with the character
    /// set of NLS_LANG keeps as they are (Database Globalization Support Guide 19, GUID-372A5104),
    /// so the statement is refused there.
    #[serde(default)]
    pub bytes_not_known: Option<String>,
    /// For Pro*COBOL: the code which the source has for each character of its text, and of the
    /// query of the cursor of OPEN, which its encoding has at more than one code (such as X'8790'
    /// of Shift_JIS for U+2252, whose other code is X'81E0'), where it is not the one which the
    /// character set of the client gives the character. Pro*COBOL sends the bytes of the source,
    /// which a database with the character set of NLS_LANG keeps as they are (Database
    /// Globalization Support Guide 19, GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4-33), so
    /// the text goes to it with these codes. Empty for a source in UTF-8 (cobaltite-ir fills it).
    #[serde(default)]
    pub codes: Codes,
    /// The levels of the points of EXEC SQL (`USQ`) of behaviour no manual settles
    /// (docs/unspecified-behaviour.md) which are not `refuse`, as the policy of its source file
    /// gives them when it is lowered: code and level (`measured` or `unguaranteed`). A point which
    /// is not here is refused. Interpreted, compiled and Java programs read it alike: `decide` of
    /// cobaltite-description and `Statement.unspecified` of `CobolSql.java`.
    #[serde(default)]
    pub unspecified: Vec<(String, String)>,
}

/// The codes of some characters of the text of a statement ([`Sql::codes`]): for each of them
/// one code, the bytes which the text has for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Codes(pub Vec<(char, Vec<u8>)>);

impl Codes {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The code of `c`, if it has one here.
    pub fn of(&self, c: char) -> Option<&[u8]> {
        self.0.iter().find(|(k, _)| *k == c).map(|(_, code)| code.as_slice())
    }

    /// Adds the code of `c`. `Err` with the code which it has already, if that is another one: a
    /// text has one code for each character.
    pub fn add(&mut self, c: char, code: &[u8]) -> Result<(), Vec<u8>> {
        match self.of(c) {
            Some(had) if had == code => Ok(()),
            Some(had) => Err(had.to_vec()),
            None => {
                self.0.push((c, code.to_vec()));
                Ok(())
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SqlAction<P> {
    /// What is written.
    Execute,
    /// CALL, which can set the host variables it is given.
    Call,
    Prepare { name: String, from: SqlText<P> },
    ExecutePrepared { name: String },
    ExecuteImmediate { from: SqlText<P> },
    /// An index into the cursors of the program; so in the next ones.
    Open { cursor: usize },
    /// `is_rowset`: as Db2 does it, with ROWSET.
    Fetch { cursor: usize, from: FetchFrom<P>, is_rowset: bool },
    Close { cursor: usize },
    /// OpenESQL: GET NEXT RESULT SET, the next result set of the cursor (Visual COBOL 11.0,
    /// GET NEXT RESULT SET).
    NextResultSet { cursor: usize },
    /// OpenESQL: DESCRIBE CURSOR, the columns of the result set of an open cursor (DESCRIBE, elf1742952514882 of Enterprise
    /// Developer 12.0). The SQLDA is `Sql::describes`.
    DescribeCursor { cursor: usize },
    /// DESCRIBE. `bind`: DESCRIBE BIND VARIABLES FOR of OpenESQL, which describes the input
    /// parameters instead of the result columns (DESCRIBE, HRDBRHESQL0C of Visual COBOL 11.0).
    Describe {
        name: String,
        #[serde(default)]
        bind: bool,
    },
    /// ALLOCATE DESCRIPTOR of Pro*COBOL, with at most `most` items.
    AllocateDescriptor { name: AnsiDescriptor<P>, most: i64, array: Option<SqlNumber<P>> },
    DeallocateDescriptor { name: AnsiDescriptor<P> },
    SetDescriptor { name: AnsiDescriptor<P>, set: AnsiSet<P> },
    GetDescriptor { name: AnsiDescriptor<P>, get: AnsiGet<P> },
    /// Pro*COBOL: ALLOCATE of a cursor variable, a ROWID or a locator of a LOB, or CONTEXT
    /// ALLOCATE of a runtime context, which puts a new handle into it (G E-7, E-14).
    Allocate { host: Host<P>, kind: HandleKind },
    /// FREE of the same, and CONTEXT FREE, which puts a null pointer into it (G E-37, E-15).
    Free { host: Host<P>, kind: HandleKind },
    /// Pro*COBOL: ENABLE THREADS (G 12-6, E-27).
    EnableThreads,
    /// Pro*COBOL: a statement of LOBs (G 13-8 to 13-19, E-42 to E-50).
    Lob(LobStatement<P>),
    /// Pro*COBOL: FETCH of a cursor variable, which a block of PL/SQL opened (G 6-24).
    FetchVariable { host: Host<P> },
    /// CLOSE of a cursor variable (G 6-25).
    CloseVariable { host: Host<P> },
}

/// What a handle of Pro*COBOL is for: the pseudotype of its host variable (G Table 4-6, 4-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandleKind {
    Context,
    Cursor,
    Rowid,
    Blob,
    Clob,
    Nclob,
    Bfile,
}

impl HandleKind {
    pub fn is_lob(self) -> bool {
        matches!(self, HandleKind::Blob | HandleKind::Clob | HandleKind::Nclob | HandleKind::Bfile)
    }
}

/// `LOB verb ...`, with its host variables in their order, each for what it is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LobStatement<P> {
    pub verb: LobVerb,
    pub hosts: Vec<(LobRole, Host<P>)>,
    /// Those of DESCRIBE, for its host variables of `LobRole::Into` in their order.
    pub attributes: Vec<LobAttribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LobVerb {
    Append,
    Assign,
    Close,
    Copy,
    CreateTemporary,
    Describe,
    DisableBuffering,
    EnableBuffering,
    Erase,
    FileCloseAll,
    FileSet,
    FlushBuffer,
    FreeTemporary,
    Load,
    /// READ WRITE, or READ ONLY, the default.
    Open { write: bool },
    Read,
    Trim,
    Write { append: bool, piece: LobPiece },
}

/// How WRITE gives its data: in one piece, or by polling (G 13-17, 13-20).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LobPiece {
    One,
    First,
    Next,
    Last,
}

/// What a host variable of a statement of LOBs is: `amt`, `src`, `src_offset`, `dst` (also
/// `file` of FILE SET), `dst_offset`, `buffer`, `buflen` (also `newlen` of TRIM), the alias
/// and the file name of FILE SET, and what DESCRIBE puts an attribute into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LobRole {
    Amount,
    Source,
    SourceAt,
    Target,
    TargetAt,
    Buffer,
    Length,
    Directory,
    Filename,
    Into,
}

/// The attributes of DESCRIBE (G Table 13-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LobAttribute {
    ChunkSize,
    Directory,
    FileExists,
    FileName,
    IsOpen,
    IsTemporary,
    Length,
}

/// Which row a FETCH gets, or which rowset.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum FetchFrom<P> {
    Next,
    Prior,
    First,
    Last,
    Current,
    /// These two do not get any row.
    Before,
    After,
    Absolute(SqlNumber<P>),
    Relative(SqlNumber<P>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SqlNumber<P> {
    Constant(i64),
    Host(Host<P>),
}

/// How many rows a statement is for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlRows<P> {
    /// The occurrences of the shortest of its tables, if it has any.
    pub most: Option<u64>,
    /// What the statement says itself.
    pub wanted: Option<SqlNumber<P>>,
}

/// An SQLDA of Db2. Its variables are given for the first column.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Descriptor<P> {
    /// SQLDAID, SQLDABC and SQLN
    pub id: P,
    pub length: P,
    pub room: P,
    /// SQLD
    pub count: P,
    /// SQLTYPE, SQLLEN and SQLNAME
    pub kind: P,
    pub size: P,
    pub name: HostValue<P>,
    /// SQLDATA and SQLIND, the addresses of a host variable and of its indicator. Only for
    /// OPEN, EXECUTE and FETCH.
    pub data: Option<(P, P)>,
    /// SQLDATA of whatever type, where DESCRIBE puts the CCSID of a string column.
    pub codes: Option<P>,
    /// COMP-1 and COMP-2 of the program are binary floating point, not hexadecimal: what
    /// SQLTYPE 480 is in it.
    pub binary_floats: bool,
    /// In which order of bytes the integers behind SQLDATA and SQLIND are.
    pub order: SqldaOrder,
    /// Whether the length item of level 49 of SQLTYPE 448 and 456 is COMP-5 in this release: true for `Db2`, and for `OpenEsql`
    /// where the rules are Micro Focus from Server Express 2.0 on; false where it is the point USQ143 (design/openesql-sqlda.md).
    pub settled_length: bool,
    /// The SQLTYPE of a fixed-length character item of this release's table: 452, or 454 in the group of Server Express 2.2 and
    /// Server Express 4.0 SP2; 452 for Db2 and rules without a release of Micro Focus (design/openesql-sqlda.md).
    pub fixed_length_code: u16,
}

/// The ID of the warning of an item behind an SQLDA whose bytes are in the other order (`cobaltite_semantics::ids::RUN_SQLDA_ORDER`).
pub const SQLDA_ORDER: &str = "run.sql.sqlda-order";

/// In which order of bytes OPEN, EXECUTE and FETCH take the integers which an SQLDA describes, the length item of level 49 and
/// the indicator. The precompiler decides, not the dialect (design/openesql-sqlda.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SqldaOrder {
    /// The rules are big-endian: COMP and COMP-5 are one, whatever the precompiler is.
    Big,
    /// COMP-5, and COMP where SQLTYPE has 8192, or 4096 for the indicator (cck1742952470485 of Visual COBOL 12.0).
    OpenEsql,
    /// COMP-5 (Table 33 and "Indicator Variables in COBOL" of the Db2 7 Application Development Guide, db2a0180.htm and
    /// db2a0179.htm). There are no flags.
    Db2,
    /// HiRDB has data codes of its own (UAP Development Guide, 8.2.11 and Appendix B.1), and its SQLDA is not executed yet: the point USQ142.
    HiRdb,
    /// No precompiler is told: the point USQ142.
    Open,
}

/// An SQLDA of Oracle dynamic SQL Method 4, which the program declares in COBOL (Pro*COBOL
/// Programmer's Guide, Figure 11-1 on 11-4). The items which hold addresses are numbers, which
/// `CALL "SQLADR"` sets. The places are those of the first item of the table: [`Occurrence`]
/// gives the others.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OracleSqlda<P> {
    /// SQLDNUM: the most items which DESCRIBE can put there.
    pub room: P,
    /// SQLDFND: what DESCRIBE found, and its negative if there are more than SQLDNUM.
    pub found: P,
    /// How many occurrences the table of the items (SELDVAR or BNDDVAR) has.
    pub dimension: u64,
    /// SELDV / BNDDV: the address of the data buffer.
    pub value: P,
    /// SELDFMT / BNDDFMT: the address of the conversion format.
    pub fmt: P,
    /// SELDVLN / BNDDVLN: the length of the data buffer, or for NUMBER its precision and scale.
    pub vlen: P,
    /// SELDFMTL / BNDDFMTL: the length of the conversion format.
    pub fmt_len: P,
    /// SELDVTYP / BNDDVTYP: the datatype code, and for a select-list column the NULL status.
    pub kind: P,
    /// SELDI / BNDDI: the address of the indicator.
    pub indicator: P,
    /// SELDH-VNAME / BNDDH-VNAME: the address of the buffer of the name.
    pub name: P,
    /// SELDH-MAX-VNAMEL / BNDDH-MAX-VNAMEL: how long that buffer is.
    pub name_max: P,
    /// SELDH-CUR-VNAMEL / BNDDH-CUR-VNAMEL: the length of the name which DESCRIBE put there.
    pub name_len: P,
    /// SELDI-VNAME / BNDDI-VNAME: the address, the length and the maximum length of the
    /// buffer of the indicator's name, if the SQLDA has them.
    pub indicator_name: Option<P>,
    pub indicator_name_max: Option<P>,
    pub indicator_name_len: Option<P>,
    /// Whether the program reads the table `SELDH-CUR-VNAMEL`/`BNDDH-CUR-VNAMEL` of this SQLDA
    /// after the `DESCRIBE` (the point USQ160, docs/unspecified-behaviour.md).
    #[serde(default)]
    pub name_len_read: bool,
    /// Whether the program reads the table `BNDDI-CUR-VNAMEL` of this SQLDA after the `DESCRIBE`.
    #[serde(default)]
    pub indicator_name_len_read: bool,
    /// The buffers of the external datatype INTEGER (3) and the indicators which the SQLDA
    /// addresses are in the order of the bytes of the machine, which the rules tell
    /// (`run.byte-order`): with the lowest byte first if this is true. "For byte-swapped
    /// platforms, use COMP5 instead of COMP when declaring a SQLDA" (Pro*COBOL Programmer's
    /// Guide 10.2, 11-3), and Table 11-2 has COMP5 for INTEGER there (26, GUID-55C667BD).
    /// The same order for the length fields of VARCHAR (9), VARRAW (15), LONG VARCHAR (94)
    /// and LONG VARRAW (95), which Pro*COBOL declares `PIC S9(4) COMP` (10.2, 4-21), COMP-5
    /// with `COMP-5=yes`; with `COMP-5=no` "precompiled files generally do not run on Intel
    /// platforms" (Getting Started for Windows 10.2, 2-2).
    pub is_little: bool,
    /// COMP-1 and COMP-2 of the program are binary floating point, not hexadecimal: what a
    /// buffer of FLOAT (4) is, "the length of COMP-1 numbers on your system" (10.2, 11-14).
    pub binary_floats: bool,
}

/// A descriptor of ANSI dynamic SQL of Pro*COBOL (Programmer's Guide 10.2, chapter 10), by
/// its scope and its name.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnsiDescriptor<P> {
    /// GLOBAL: known to all files of the application. LOCAL, the default: only in the file in
    /// which it is allocated (10-2).
    pub global: bool,
    /// A literal, or a host variable which has the name.
    pub name: SqlText<P>,
    /// The machine has the lowest byte first, as the rules tell (`run.byte-order`, without which no
    /// program runs). SQLLIB reads and writes the length field of the DATA of an item of TYPE VARCHAR
    /// (9), VARRAW (15), LONG VARCHAR (94) and LONG VARRAW (95) in the order of the machine: "Oracle
    /// libraries expect binary numbers to be stored in Little Endian format (machine format)" (Pro*COBOL
    /// Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), see `External::little_prefix`.
    pub is_little: bool,
}

/// What a descriptor has for an item (Tables 10-4 and 10-5 on page 10-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnsiItem {
    Type,
    Length,
    OctetLength,
    ReturnedLength,
    ReturnedOctetLength,
    Precision,
    Scale,
    Nullable,
    Indicator,
    Data,
    Name,
    CharacterSetName,
    NationalCharacter,
    InternalLength,
}

/// What SET DESCRIPTOR sets: COUNT, or the items of one VALUE, each with whether it is REF.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AnsiSet<P> {
    Count(SqlNumber<P>),
    Value { number: SqlNumber<P>, array: Option<SqlNumber<P>>, items: Vec<(AnsiItem, bool, Host<P>)> },
}

/// What GET DESCRIPTOR gets: COUNT, or the items of one VALUE.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AnsiGet<P> {
    Count(Host<P>),
    Value { number: SqlNumber<P>, array: Option<SqlNumber<P>>, items: Vec<(AnsiItem, Host<P>)> },
}

/// Where the text of a dynamic statement is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SqlText<P> {
    Literal(String),
    Host(Host<P>),
}

/// A host variable.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Host<P> {
    /// As it is written, with the colon.
    pub name: String,
    pub value: HostValue<P>,
    /// Is negative for NULL.
    pub indicator: Option<P>,
    /// How many there are, if it is a table. The last subscript of its places tells
    /// which one it is, and is 1 here.
    pub occurs: Option<u64>,
    /// What EXEC SQL VAR gave it (Pro*COBOL Programmer's Guide 10.2, 4-34 to 4-36).
    pub external: Option<External>,
    /// What EXEC SQL ARRAYLEN says how many elements of a table are used (G 6-12, 6-13).
    pub arraylen: Option<ArrayLen<P>>,
    /// Pro*COBOL: it is of a pseudotype, SQL-BLOB and the others, so it holds a handle (G Table 4-6).
    pub handle: Option<HandleKind>,
    /// It is declared SQL TYPE IS BINARY, which gets the bytes of a binary column as they are.
    #[serde(default)]
    pub binary: bool,
    /// What its SQL TYPE of OpenESQL has it sent and received as, if not as an item of its picture.
    #[serde(default)]
    pub form: Option<SqlForm>,
    /// Pro*COBOL: its indicator is the one elementary table of a table of groups, which has an element for each row and
    /// not for each column (Pro*COBOL Programmer's Guide 10.2, 7-16): the point USQ139.
    #[serde(default)]
    pub shares_indicator: bool,
    /// Which way its value goes in a call of a stored procedure of OpenESQL. It belongs to the use, not to the item: one item can
    /// stand for two parameters, each with a way and an indicator of its own; the items of a group have that of the group.
    #[serde(default)]
    pub way: HostWay,
}

/// See [`Host::way`]: the word behind the parameter, IN or INPUT without one (CALL, iaq1742951816041 of Visual COBOL 12.0; EXECSP,
/// gmc1742952483983).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostWay {
    #[default]
    In,
    /// OUT and OUTPUT.
    Out,
    InOut,
    /// The host variable before `=`, which gets the result.
    Result,
}

impl HostWay {
    /// Whether it gets a value back.
    pub fn comes_back(self) -> bool {
        self != HostWay::In
    }

    /// Whether its value before the call is sent.
    pub fn is_sent(self) -> bool {
        matches!(self, HostWay::In | HostWay::InOut)
    }
}

/// See [`Host::form`]. The pages are those of Visual COBOL 12.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SqlForm {
    pub kind: SqlFormKind,
    /// The COMP-5 items of a record have the lowest byte first (`run.byte-order`).
    pub is_little: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SqlFormKind {
    /// CHAR-VARYING(n): PIC X(n), sent without the spaces at its end, as SQL_VARCHAR (vae1742952543366).
    CharVarying,
    /// LONG-VARCHAR(n): a length item and the text, which is never the bytes of a binary column, as a group of two items at
    /// level 49 may be (nlr1742952543465).
    LongVarchar,
    /// DATE, TIME, TIMESTAMP and TIMESTAMP-OFFSET: PIC X, whose text is found as a date or a time without DETECTDATE
    /// (xcz1742952523748).
    Datetime,
    /// The groups of binary items: DATE-RECORD (ick1742952543825), TIME-RECORD (guj1742952543923), TIMESTAMP-RECORD
    /// (rkz1742952528124) and TIMESTAMP-OFFSET-RECORD (iht1742952544101).
    DateRecord,
    TimeRecord,
    TimestampRecord,
    TimestampOffsetRecord,
}

impl SqlFormKind {
    /// It is one of the groups, a single host variable of several items.
    pub fn is_record(self) -> bool {
        !matches!(self, SqlFormKind::CharVarying | SqlFormKind::LongVarchar | SqlFormKind::Datetime)
    }
}

impl<P: Occurrence> Host<P> {
    /// One of a table.
    pub fn occurrence(&self, n: u64) -> Host<P> {
        Host {
            name: format!("{}({n})", self.name),
            value: self.value.occurrence(n),
            indicator: self.indicator.as_ref().map(|p| p.occurrence(n)),
            occurs: None,
            external: self.external.clone(),
            arraylen: None,
            handle: self.handle,
            binary: self.binary,
            form: self.form,
            shares_indicator: self.shares_indicator,
            way: self.way,
        }
    }
}

/// The dimension of a host table from EXEC SQL ARRAYLEN.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArrayLen<P> {
    /// The host variable which stores the dimension.
    pub dimension: P,
    /// With the keyword EXECUTE (G 6-13).
    pub execute: bool,
}

/// The external datatypes which EXEC SQL VAR assigns (G Table 4-2 on 4-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExternalType {
    /// Of 23 (Pro*COBOL Programmer's Guide 23, Table 4-2 and 5.4), which gives it no code.
    Boolean,
    Char,
    CharF,
    CharZ,
    Date,
    Decimal,
    Display,
    DisplayTrailing,
    Float,
    Integer,
    Long,
    LongRaw,
    LongVarchar,
    LongVarraw,
    Number,
    OverpunchLeading,
    OverpunchTrailing,
    Raw,
    Rowid,
    String,
    Unsigned,
    UnsignedDisplay,
    Varchar,
    Varchar2,
    Varnum,
    Varraw,
}

impl ExternalType {
    /// The code of Table 4-2 on page 4-3. CHAR is 96 here, as PICX=CHARF is the default (4-23).
    /// BOOLEAN has none in the table (Pro*COBOL Programmer's Guide 23 and 26, Table 4-2).
    pub fn code(self) -> Option<i32> {
        Some(match self {
            ExternalType::Boolean => return None,
            ExternalType::Char | ExternalType::CharF => 96,
            ExternalType::CharZ => 97,
            ExternalType::Date => 12,
            ExternalType::Decimal => 7,
            ExternalType::Display => 91,
            ExternalType::DisplayTrailing => 152,
            ExternalType::Float => 4,
            ExternalType::Integer => 3,
            ExternalType::Long => 8,
            ExternalType::LongRaw => 24,
            ExternalType::LongVarchar => 94,
            ExternalType::LongVarraw => 95,
            ExternalType::Number => 2,
            ExternalType::OverpunchLeading => 172,
            ExternalType::OverpunchTrailing => 154,
            ExternalType::Raw => 23,
            ExternalType::Rowid => 11,
            ExternalType::String => 5,
            ExternalType::Unsigned => 68,
            ExternalType::UnsignedDisplay => 153,
            ExternalType::Varchar => 9,
            ExternalType::Varchar2 => 1,
            ExternalType::Varnum => 6,
            ExternalType::Varraw => 15,
        })
    }

    /// The name of Table 4-2.
    pub fn name(self) -> &'static str {
        match self {
            ExternalType::Boolean => "BOOLEAN",
            ExternalType::Char => "CHAR",
            ExternalType::CharF => "CHARF",
            ExternalType::CharZ => "CHARZ",
            ExternalType::Date => "DATE",
            ExternalType::Decimal => "DECIMAL",
            ExternalType::Display => "DISPLAY",
            ExternalType::DisplayTrailing => "DISPLAY TRAILING",
            ExternalType::Float => "FLOAT",
            ExternalType::Integer => "INTEGER",
            ExternalType::Long => "LONG",
            ExternalType::LongRaw => "LONG RAW",
            ExternalType::LongVarchar => "LONG VARCHAR",
            ExternalType::LongVarraw => "LONG VARRAW",
            ExternalType::Number => "NUMBER",
            ExternalType::OverpunchLeading => "OVERPUNCH LEADING",
            ExternalType::OverpunchTrailing => "OVERPUNCH TRAILING",
            ExternalType::Raw => "RAW",
            ExternalType::Rowid => "ROWID",
            ExternalType::String => "STRING",
            ExternalType::Unsigned => "UNSIGNED",
            ExternalType::UnsignedDisplay => "UNSIGNED DISPLAY",
            ExternalType::Varchar => "VARCHAR",
            ExternalType::Varchar2 => "VARCHAR2",
            ExternalType::Varnum => "VARNUM",
            ExternalType::Varraw => "VARRAW",
        }
    }

    /// The bytes of the length field which the host variable has, or `None` if it has none.
    pub fn varying(self) -> Option<usize> {
        match self {
            ExternalType::Varchar | ExternalType::Varraw => Some(2),
            ExternalType::LongVarchar | ExternalType::LongVarraw => Some(4),
            _ => None,
        }
    }

    /// Whether it is a character string which is not numeric.
    pub fn is_text(self) -> bool {
        matches!(
            self,
            ExternalType::Char
                | ExternalType::CharF
                | ExternalType::CharZ
                | ExternalType::Long
                | ExternalType::LongVarchar
                | ExternalType::String
                | ExternalType::Varchar
                | ExternalType::Varchar2
        )
    }

    /// Whether it is binary data.
    pub fn is_raw(self) -> bool {
        matches!(self, ExternalType::Raw | ExternalType::LongRaw | ExternalType::Varraw | ExternalType::LongVarraw)
    }
}

/// What EXEC SQL VAR gives a host variable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct External {
    pub kind: ExternalType,
    /// The length or precision and scale which the VAR statement gives.
    pub length: Option<u64>,
    pub precision: Option<i64>,
    pub scale: Option<i64>,
    /// CONVBUFSZ, which only tells the runtime how large its conversion buffer is (4-36).
    pub conv_buffer: Option<u64>,
    /// The length field of VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW has its lowest byte
    /// first: on a little-endian machine, as SQLLIB reads it in the order of the bytes of the
    /// machine, "Oracle libraries expect binary numbers to be stored in Little Endian format
    /// (machine format)" (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C). For EXEC SQL VAR
    /// and the buffers of Oracle dynamic SQL Method 4 alike (see `OracleSqlda::is_little`).
    pub little_prefix: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HostValue<P> {
    Item(P),
    /// VARCHAR: a group of two items, for the length and the text.
    Varying { length: P, text: P },
}

impl<P: Occurrence> HostValue<P> {
    pub fn occurrence(&self, n: u64) -> HostValue<P> {
        match self {
            HostValue::Item(p) => HostValue::Item(p.occurrence(n)),
            HostValue::Varying { length, text } => HostValue::Varying { length: length.occurrence(n), text: text.occurrence(n) },
        }
    }
}

/// The functions of SQL and of UTL_RAW which only read their arguments, so that a block of PL/SQL gives no host variable a value by them
/// (`gives` of `cobaltite_description`, and the translation to Java).
pub const PLSQL_READ_ONLY: &[&str] = &[
    "ABS", "ASCII", "ASCIISTR", "AVG", "CAST", "CEIL", "CHR", "COALESCE", "CONCAT", "CONVERT", "COUNT", "DECODE", "DUMP", "FLOOR",
    "GREATEST", "HEXTORAW", "INITCAP", "INSTR", "INSTRB", "LEAST", "LENGTH", "LENGTHB", "LISTAGG", "LOWER", "LPAD", "LTRIM", "MAX", "MIN",
    "MOD", "NULLIF", "NVL", "NVL2", "POWER", "RAWTOHEX", "REGEXP_INSTR", "REGEXP_LIKE", "REGEXP_REPLACE", "REGEXP_SUBSTR",
    "REPLACE", "ROUND", "RPAD", "RTRIM", "SIGN", "SQRT", "SUBSTR", "SUBSTRB", "SUM", "SYS_CONNECT_BY_PATH", "TO_CHAR", "TO_DATE", "TO_MULTI_BYTE",
    "TO_NCHAR", "TO_NUMBER", "TO_SINGLE_BYTE", "TO_TIMESTAMP", "TRANSLATE", "TRIM", "TRUNC", "UNISTR", "UPPER", "VSIZE",
    "UTL_RAW.BIT_AND", "UTL_RAW.BIT_COMPLEMENT", "UTL_RAW.BIT_OR", "UTL_RAW.BIT_XOR", "UTL_RAW.CAST_FROM_BINARY_DOUBLE",
    "UTL_RAW.CAST_FROM_BINARY_FLOAT", "UTL_RAW.CAST_FROM_BINARY_INTEGER", "UTL_RAW.CAST_FROM_NUMBER", "UTL_RAW.CAST_TO_BINARY_DOUBLE",
    "UTL_RAW.CAST_TO_BINARY_FLOAT", "UTL_RAW.CAST_TO_BINARY_INTEGER", "UTL_RAW.CAST_TO_NUMBER", "UTL_RAW.CAST_TO_NVARCHAR2",
    "UTL_RAW.CAST_TO_RAW", "UTL_RAW.CAST_TO_VARCHAR2", "UTL_RAW.COMPARE", "UTL_RAW.CONCAT", "UTL_RAW.CONVERT", "UTL_RAW.COPIES",
    "UTL_RAW.LENGTH", "UTL_RAW.OVERLAY", "UTL_RAW.REVERSE", "UTL_RAW.SUBSTR", "UTL_RAW.TRANSLATE", "UTL_RAW.TRANSLITERATE",
    "UTL_RAW.XRANGE",
];

/// Words of PL/SQL and SQL before a parenthesis which is no call: BETWEEN, BY, DEFAULT, DISTINCT, HAVING, LIKE and TABLE too are reserved words of
/// PL/SQL (Table D-1 of the PL/SQL Language Reference 19), so no names of subprograms.
pub const PLSQL_NO_CALL: &[&str] = &[
    "ALL", "AND", "ANY", "BETWEEN", "BY", "CASE", "DEFAULT", "DISTINCT", "ELSE", "ELSIF", "EXISTS", "FROM", "HAVING", "IF", "IN", "LIKE", "NOT",
    "ON", "OR", "RETURN", "SELECT", "SOME", "TABLE", "THEN", "VALUES", "WHEN", "WHERE", "WHILE",
];

/// More words of PL/SQL after which an operand or a statement begins, so that USING after them is a name and not the clause of EXECUTE
/// IMMEDIATE or OPEN: USING is no reserved word (Tables D-1 and D-2 of the PL/SQL Language Reference 19).
pub const PLSQL_BEFORE_OPERAND: &[&str] = &["BEGIN", "ESCAPE", "FOR", "IMMEDIATE", "IS", "LIMIT", "LOOP", "MOD", "OUT", "REM", "REVERSE"];

/// DECLARE CURSOR
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cursor<P> {
    pub name: String,
    pub query: Query<P>,
    /// WITH HOLD: COMMIT does not close it.
    pub holds: bool,
    /// SCROLL
    pub scrolls: bool,
    /// OpenESQL: the scroll option which DECLARE CURSOR names, `SCROLL`, `KEYSET`, `DYNAMIC`, `STATIC` or
    /// `FORWARD`, which a database through ODBC asks the driver for (DECLARE CURSOR,
    /// vrs1742952484075 of Visual COBOL 12.0); `None` without one, also when BEHAVIOR makes it scroll.
    #[serde(default)]
    pub scroll_option: Option<String>,
    /// OpenESQL: whether BEHAVIOR makes it updatable (`Some(true)`) or read only (HRDBRHSQLO08,
    /// BKDBDBESQL08F001), which gives the concurrency and, when BEHAVIOR makes it scroll, the type of
    /// database cursor which a database through ODBC asks the driver for; `None` when not known: with
    /// UNOPTIMIZED, or a concurrency of its DECLARE CURSOR other than READ ONLY.
    #[serde(default)]
    pub updates: Option<bool>,
    /// OpenESQL: the concurrency which DECLARE CURSOR names, `LOCK` (also for LOCKCC), `OPTIMISTIC`,
    /// `OPTCC`, `OPTCCVAL`, `READONLY` (also for READ ONLY) or `FASTFORWARD` (vrs1742952484075 of Visual
    /// COBOL 12.0).
    #[serde(default)]
    pub concurrency: Option<String>,
    /// OpenESQL: the name as DECLARE CURSOR writes it, which OpenESQL makes the cursor name of ODBC
    /// (UPDATE (Positioned) bmh1742952517431, DELETE (Positioned) fut1742952514698 of Visual COBOL 12.0).
    #[serde(default)]
    pub written: String,
    /// OpenESQL: SENSITIVE (`Some(true)`) or INSENSITIVE of DECLARE CURSOR (vrs1742952484075).
    #[serde(default)]
    pub sensitive: Option<bool>,
    /// Whether a FETCH after the last row tells how many rows there are, in SQLERRD(1) and
    /// SQLERRD(2): for INSENSITIVE and SENSITIVE STATIC. An ASENSITIVE one can be either,
    /// so it is not known. See FETCH and DECLARE CURSOR in the SQL Reference of Db2 for z/OS.
    pub counts_rows: Option<bool>,
    /// WITH ROWSET POSITIONING
    pub has_rowsets: bool,
    /// Another program of the same source declares it.
    pub is_foreign: bool,
    /// The database of its DECLARE, as in `Sql`. OPEN, FETCH and CLOSE have none of their own.
    pub at: Option<SqlText<P>>,
    /// An UPDATE or DELETE of the source has CURRENT OF it, which makes Pro*COBOL add FOR UPDATE
    /// to its query (Pro*COBOL Programmer's Guide 10.2, 3-16).
    pub current_of: bool,
    /// Pro*COBOL: for each column, from the first, whether a FETCH of the program puts it into a
    /// locator of a LOB (G 13-5), so that OPEN gets it from the database as one.
    #[serde(default)]
    pub locators: Vec<bool>,
    /// Pro*COBOL: for each column, from the first, whether a FETCH of the program puts it into a
    /// PIC N host variable, so that OPEN gets it from the database in the national character set
    /// (CHARSET_PICN=NCHAR_CHARSET, the default: Pro*COBOL Developer's Guide 26, 14.8.5).
    #[serde(default)]
    pub nationals: Vec<bool>,
    /// Pro*COBOL: for each column, from the first, whether a FETCH of the program puts it into a
    /// host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, so that OPEN gets
    /// a RAW column as its bytes, which those take as they are (Pro*COBOL Programmer's Guide 10.2,
    /// Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22), and not as the hexadecimal characters which a
    /// character host variable gets (note 3 of Table 4-9).
    #[serde(default)]
    pub raws: Vec<bool>,
    /// Pro*COBOL: whether a FETCH of the program is for one row, and whether one is for host tables or has
    /// FOR, for which PREFETCH has "no effect" (Pro*COBOL Programmer's Guide 10.2, 14-26).
    #[serde(default)]
    pub row_fetches: bool,
    #[serde(default)]
    pub table_fetches: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Query<P> {
    /// What is used by it gets its value when the cursor is opened. It is only opened in
    /// another program than the one which declares it if it does not use anything.
    Text {
        text: String,
        /// Pro*COBOL: the text for a database, with each name of a host variable in one piece, as [`Sql::substituted`].
        #[serde(default)]
        substituted: Option<String>,
        uses: Vec<Host<P>>,
    },
    /// The name of a prepared statement.
    Prepared(String),
}

/// The SQL communications area of a program, as far as it has one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlArea<P> {
    pub code: Option<P>,
    /// SQLSTATE
    pub state: Option<P>,
    /// SQLERRD(3), the number of rows.
    pub count: Option<P>,
    /// SQLERRD(2), the rows of the result table of a scrollable cursor.
    pub total: Option<P>,
    /// SQLERRD(1), (2), (4) and (6) of Pro*COBOL, which its guides reserve for future use (Programmer's Guide 19
    /// and 23, 8.3.4.5, p. 8-9). When a program looks at them (`reads_reserved`, accepted at the point USQ057 with
    /// `unguaranteed`), every statement leaves 0 in them.
    #[serde(default)]
    pub reserved: Vec<P>,
    /// SQLERRD(5) of Pro*COBOL, the offset of a parse error: "If Oracle finds an error, an offset is stored in the
    /// SQLCA variable SQLERRD(5)", and "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to
    /// zero" (Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7 and 8-8).
    #[serde(default)]
    pub offset: Option<P>,
    /// SQLERRML and SQLERRMC
    pub message: Option<(P, P)>,
    /// SQLWARN
    pub warnings: Option<P>,
    /// MFSQLMESSAGETEXT of OpenESQL, an item of its own which gets the message whenever SQLCODE is
    /// not 0 (BKDBDBESQLS015 of Visual COBOL 11.0).
    pub long_message: Option<P>,
    /// [MF] The program's own SQLCODE and SQLSTATE with GEN-SQLCA of OpenESQL, which get the values of
    /// `code` and `state` after each statement (BKDBDBESQLS015 of Visual COBOL 11.0, GUID-F3AFCCF2; Db2 12
    /// SQL Reference SC27-8859-02, "SQL standard language", p. 334-335).
    pub own_code: Option<P>,
    pub own_state: Option<P>,
    /// The program has these names in it, so they have to be right. It can be
    /// for the area of another one.
    pub uses_state: bool,
    pub uses_count: bool,
    /// SQLERRM, SQLERRML or SQLERRMC.
    pub uses_message: bool,
    /// The program moves all of the SQLCA at once, passes it to another program or gets it from one, or looks at all of it
    /// in another way, as DISPLAY SQLCA. What a statement leaves unknown in it is then marked so, also in a
    /// compiled program (`cobaltite_ir::unknown::can_arise`).
    #[serde(default)]
    pub passes_sqlca: bool,
    #[serde(default)]
    pub looks_at_sqlca: bool,
    /// SQLERRD(1) or SQLERRD(2), or SQLERRD(1) alone, can be what the program looks at.
    pub reads_total: bool,
    pub reads_first: bool,
    /// SQLERRD(1), (2), (4) or (6) of Pro*COBOL: see `reserved`.
    #[serde(default)]
    pub reads_reserved: bool,
    /// SQLERRD(5) of Pro*COBOL, or SQLERRD with a subscript which is not a number: see `offset`.
    #[serde(default)]
    pub reads_offset: bool,
    /// SQLWARN or one of its flags.
    #[serde(default)]
    pub reads_warnings: bool,
    /// The program has the names of the text, the file or the line of the ORACA, or of its
    /// statistics of the cursor cache, or of all of it.
    pub reads_oraca_text: bool,
    pub reads_oraca_statistics: bool,
    /// For Pro*COBOL: the ORACA, if a statement of the program has ORACA=YES.
    pub oraca: Option<OracaArea<P>>,
}

/// The Oracle communications area of Pro*COBOL, as far as it is filled (Pro*COBOL Programmer's Guide
/// 10.2, 8-17 to 8-21).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OracaArea<P> {
    /// ORASTXTF: when the text is saved.
    pub flag: P,
    /// ORASTXTL and ORASTXTC
    pub text: (P, P),
    /// ORASFNML and ORASFNMC
    pub file: (P, P),
    /// ORASLNR
    pub line: P,
    /// ORAHOC, ORAMOC, ORACOC, ORANOR, ORANPR and ORANEX: the statistics of the cursor cache.
    pub statistics: Vec<P>,
}

impl<P> Default for SqlArea<P> {
    fn default() -> SqlArea<P> {
        SqlArea {
            code: None,
            state: None,
            count: None,
            total: None,
            reserved: Vec::new(),
            offset: None,
            message: None,
            warnings: None,
            long_message: None,
            own_code: None,
            own_state: None,
            uses_state: false,
            uses_count: false,
            uses_message: false,
            passes_sqlca: false,
            looks_at_sqlca: false,
            reads_total: false,
            reads_first: false,
            reads_reserved: false,
            reads_offset: false,
            reads_warnings: false,
            reads_oraca_text: false,
            reads_oraca_statistics: false,
            oraca: None,
        }
    }
}

/// What the areas of all programs have in them, which a statement has to set right as one of
/// them can be looked at: [`SqlArea::uses_state`] and the like of any of them.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct AreasUse {
    pub state: bool,
    pub count: bool,
    pub message: bool,
    #[serde(default)]
    pub passes: bool,
    #[serde(default)]
    pub whole: bool,
    pub total: bool,
    pub first: bool,
    pub reserved: bool,
    pub offset: bool,
    #[serde(default)]
    pub warnings: bool,
    pub oraca_text: bool,
    pub oraca_statistics: bool,
}

impl AreasUse {
    pub fn of<'a, P: 'a>(areas: impl IntoIterator<Item = &'a SqlArea<P>>) -> AreasUse {
        let mut out = AreasUse::default();
        for a in areas {
            out.state |= a.uses_state;
            out.count |= a.uses_count;
            out.message |= a.uses_message;
            out.passes |= a.passes_sqlca;
            out.whole |= a.looks_at_sqlca;
            out.total |= a.reads_total;
            out.first |= a.reads_first;
            out.reserved |= a.reads_reserved;
            out.offset |= a.reads_offset;
            out.warnings |= a.reads_warnings;
            out.oraca_text |= a.reads_oraca_text;
            out.oraca_statistics |= a.reads_oraca_statistics;
        }
        out
    }
}

/// How a statement ended, for WHENEVER.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SqlOutcome {
    NotFound,
    Error,
    Warning,
}

// -- the same with other places ------------------------------------------------------

impl<P> Sql<P> {
    /// Each of the places of the statement, in the order of the fields.
    pub fn each_place<'a>(&'a self, f: &mut impl FnMut(&'a P)) {
        self.map(f);
    }

    /// Each place which the statement can set, but for the areas of the program such as the SQLCA. Where that depends on
    /// what is executed, as for the host variables of a block of PL/SQL (Pro*COBOL Programmer's Guide 10.2, chapter 6), all
    /// of them.
    pub fn each_changed<'a>(&'a self, f: &mut impl FnMut(&'a P)) {
        let mut host = |h: &'a Host<P>| {
            h.map(f);
        };
        self.into.iter().for_each(&mut host);
        if self.can_set_what_it_uses() {
            self.uses.iter().for_each(&mut host);
        }
        match &self.action {
            SqlAction::Allocate { host: h, .. } | SqlAction::Free { host: h, .. } | SqlAction::FetchVariable { host: h } | SqlAction::CloseVariable { host: h } => host(h),
            SqlAction::Lob(l) => l.hosts.iter().for_each(|(_, h)| host(h)),
            SqlAction::GetDescriptor { get: AnsiGet::Count(h), .. } => host(h),
            SqlAction::GetDescriptor { get: AnsiGet::Value { items, .. }, .. } => items.iter().for_each(|(_, h)| host(h)),
            // REF DATA, REF INDICATOR and REF RETURNED_LENGTH: a later FETCH with the descriptor sets them (10.2, 10-6, 10-7).
            SqlAction::SetDescriptor { set: AnsiSet::Value { items, .. }, .. } => items.iter().filter(|(_, is_ref, _)| *is_ref).for_each(|(_, _, h)| host(h)),
            _ => {}
        }
        self.describes.iter().for_each(|d| {
            d.map(f);
        });
        self.through.iter().for_each(|(d, _)| {
            d.map(f);
        });
        for d in self.describes_oracle.iter().map(|(d, _)| d).chain(&self.using_oracle).chain(&self.into_oracle) {
            d.map(f);
        }
    }

    /// The text for a database: [`Sql::substituted`], or that of the program.
    pub fn sent(&self) -> &str {
        self.substituted.as_deref().unwrap_or(&self.text)
    }

    /// Whether this statement of OpenESQL goes on after a NULL for a host variable without an indicator, and leaves in it what is not known:
    /// FETCH, whose page gives SQLCODE, SQLSTATE and SQLWARN2, not the contents (wyi1742952484157 of Visual COBOL 12.0). A compiled program looks
    /// for such items where one of its statements does (`cobaltite_ir::unknown::can_arise`).
    pub fn goes_on_after_null(&self) -> bool {
        self.open_esql.is_some() && matches!(self.action, SqlAction::Fetch { .. })
    }

    /// Whether the host variables which are not after INTO can be set: not those of a plain statement of SQL, nor of OPEN.
    fn can_set_what_it_uses(&self) -> bool {
        const PLAIN: [&str; 13] = ["SELECT", "WITH", "VALUES", "INSERT", "UPDATE", "DELETE", "MERGE", "SET", "LOCK", "CONNECT", "COMMIT", "ROLLBACK", "SAVEPOINT"];
        match self.action {
            SqlAction::Execute => !self.text.split(|c: char| !c.is_ascii_alphanumeric()).next().is_some_and(|w| PLAIN.iter().any(|p| p.eq_ignore_ascii_case(w))),
            SqlAction::Call | SqlAction::ExecutePrepared { .. } => true,
            _ => false,
        }
    }

    /// The same statement with the places which `f` gives for those of this one, in the order
    /// of the fields.
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> Sql<Q> {
        Sql {
            text: self.text.clone(),
            substituted: self.substituted.clone(),
            action: self.action.map(f),
            uses: self.uses.iter().map(|h| h.map(f)).collect(),
            into: self.into.iter().map(|h| h.map(f)).collect(),
            rows: self.rows.as_ref().map(|r| SqlRows { most: r.most, wanted: r.wanted.as_ref().map(|n| n.map(f)) }),
            describes: self.describes.as_ref().map(|d| Box::new(d.map(f))),
            through: self.through.as_ref().map(|(d, is_into)| (Box::new(d.map(f)), *is_into)),
            step: self.step,
            at: self.at.as_ref().map(|t| t.map(f)),
            oracle: self.oracle,
            open_esql: self.open_esql,
            error_map: self.error_map.clone(),
            init: self.init,
            describes_ansi: self.describes_ansi.as_ref().map(|(d, is_input)| (d.map(f), *is_input)),
            using_ansi: self.using_ansi.as_ref().map(|d| d.map(f)),
            into_ansi: self.into_ansi.as_ref().map(|d| d.map(f)),
            describes_oracle: self.describes_oracle.as_ref().map(|(d, is_bind)| (d.map(f), *is_bind)),
            using_oracle: self.using_oracle.as_ref().map(|d| d.map(f)),
            into_oracle: self.into_oracle.as_ref().map(|d| d.map(f)),
            context: self.context.as_ref().map(|h| h.map(f)),
            source: self.source.clone(),
            refused_by_database: self.refused_by_database.clone(),
            for_the_database: self.for_the_database.clone(),
            encoding: self.encoding.clone(),
            bytes_not_known: self.bytes_not_known.clone(),
            codes: self.codes.clone(),
            unspecified: self.unspecified.clone(),
        }
    }
}

impl<P> OracleSqlda<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> OracleSqlda<Q> {
        OracleSqlda {
            room: f(&self.room),
            found: f(&self.found),
            dimension: self.dimension,
            value: f(&self.value),
            fmt: f(&self.fmt),
            vlen: f(&self.vlen),
            fmt_len: f(&self.fmt_len),
            kind: f(&self.kind),
            indicator: f(&self.indicator),
            name: f(&self.name),
            name_max: f(&self.name_max),
            name_len: f(&self.name_len),
            indicator_name: self.indicator_name.as_ref().map(&mut *f),
            indicator_name_max: self.indicator_name_max.as_ref().map(&mut *f),
            indicator_name_len: self.indicator_name_len.as_ref().map(&mut *f),
            name_len_read: self.name_len_read,
            indicator_name_len_read: self.indicator_name_len_read,
            is_little: self.is_little,
            binary_floats: self.binary_floats,
        }
    }
}

impl<P> AnsiDescriptor<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> AnsiDescriptor<Q> {
        AnsiDescriptor { global: self.global, name: self.name.map(f), is_little: self.is_little }
    }
}

impl<P> AnsiSet<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> AnsiSet<Q> {
        match self {
            AnsiSet::Count(n) => AnsiSet::Count(n.map(f)),
            AnsiSet::Value { number, array, items } => AnsiSet::Value {
                number: number.map(f),
                array: array.as_ref().map(|n| n.map(f)),
                items: items.iter().map(|(i, r, h)| (*i, *r, h.map(f))).collect(),
            },
        }
    }
}

impl<P> AnsiGet<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> AnsiGet<Q> {
        match self {
            AnsiGet::Count(h) => AnsiGet::Count(h.map(f)),
            AnsiGet::Value { number, array, items } => {
                AnsiGet::Value { number: number.map(f), array: array.as_ref().map(|n| n.map(f)), items: items.iter().map(|(i, h)| (*i, h.map(f))).collect() }
            }
        }
    }
}

impl<P> SqlAction<P> {

    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> SqlAction<Q> {
        match self {
            SqlAction::Execute => SqlAction::Execute,
            SqlAction::Call => SqlAction::Call,
            SqlAction::Prepare { name, from } => SqlAction::Prepare { name: name.clone(), from: from.map(f) },
            SqlAction::ExecutePrepared { name } => SqlAction::ExecutePrepared { name: name.clone() },
            SqlAction::ExecuteImmediate { from } => SqlAction::ExecuteImmediate { from: from.map(f) },
            SqlAction::Open { cursor } => SqlAction::Open { cursor: *cursor },
            SqlAction::Fetch { cursor, from, is_rowset } => SqlAction::Fetch { cursor: *cursor, from: from.map(f), is_rowset: *is_rowset },
            SqlAction::Close { cursor } => SqlAction::Close { cursor: *cursor },
            SqlAction::NextResultSet { cursor } => SqlAction::NextResultSet { cursor: *cursor },
            SqlAction::DescribeCursor { cursor } => SqlAction::DescribeCursor { cursor: *cursor },
            SqlAction::Describe { name, bind } => SqlAction::Describe { name: name.clone(), bind: *bind },
            SqlAction::AllocateDescriptor { name, most, array } => {
                SqlAction::AllocateDescriptor { name: name.map(f), most: *most, array: array.as_ref().map(|n| n.map(f)) }
            }
            SqlAction::DeallocateDescriptor { name } => SqlAction::DeallocateDescriptor { name: name.map(f) },
            SqlAction::SetDescriptor { name, set } => SqlAction::SetDescriptor { name: name.map(f), set: set.map(f) },
            SqlAction::GetDescriptor { name, get } => SqlAction::GetDescriptor { name: name.map(f), get: get.map(f) },
            SqlAction::Allocate { host, kind } => SqlAction::Allocate { host: host.map(f), kind: *kind },
            SqlAction::Free { host, kind } => SqlAction::Free { host: host.map(f), kind: *kind },
            SqlAction::EnableThreads => SqlAction::EnableThreads,
            SqlAction::FetchVariable { host } => SqlAction::FetchVariable { host: host.map(f) },
            SqlAction::CloseVariable { host } => SqlAction::CloseVariable { host: host.map(f) },
            SqlAction::Lob(l) => SqlAction::Lob(LobStatement {
                verb: l.verb,
                hosts: l.hosts.iter().map(|(role, h)| (*role, h.map(f))).collect(),
                attributes: l.attributes.clone(),
            }),
        }
    }

    /// The cursor which it is for: an index into the cursors of the program.
    pub fn cursor(&self) -> Option<usize> {
        match self {
            SqlAction::Open { cursor }
            | SqlAction::Fetch { cursor, .. }
            | SqlAction::Close { cursor }
            | SqlAction::NextResultSet { cursor }
            | SqlAction::DescribeCursor { cursor } => Some(*cursor),
            _ => None,
        }
    }

    /// Whether it is a statement at its open cursor, which has no AT and goes to the connection of the cursor.
    pub fn at_its_cursor(&self) -> bool {
        matches!(self, SqlAction::Fetch { .. } | SqlAction::Close { .. } | SqlAction::NextResultSet { .. } | SqlAction::DescribeCursor { .. })
    }
}

impl<P> FetchFrom<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> FetchFrom<Q> {
        match self {
            FetchFrom::Next => FetchFrom::Next,
            FetchFrom::Prior => FetchFrom::Prior,
            FetchFrom::First => FetchFrom::First,
            FetchFrom::Last => FetchFrom::Last,
            FetchFrom::Current => FetchFrom::Current,
            FetchFrom::Before => FetchFrom::Before,
            FetchFrom::After => FetchFrom::After,
            FetchFrom::Absolute(n) => FetchFrom::Absolute(n.map(f)),
            FetchFrom::Relative(n) => FetchFrom::Relative(n.map(f)),
        }
    }
}

impl<P> SqlNumber<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> SqlNumber<Q> {
        match self {
            SqlNumber::Constant(n) => SqlNumber::Constant(*n),
            SqlNumber::Host(h) => SqlNumber::Host(h.map(f)),
        }
    }
}

impl<P> Descriptor<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> Descriptor<Q> {
        Descriptor {
            id: f(&self.id),
            length: f(&self.length),
            room: f(&self.room),
            count: f(&self.count),
            kind: f(&self.kind),
            size: f(&self.size),
            name: self.name.map(f),
            data: self.data.as_ref().map(|(d, i)| (f(d), f(i))),
            codes: self.codes.as_ref().map(&mut *f),
            binary_floats: self.binary_floats,
            order: self.order,
            settled_length: self.settled_length,
            fixed_length_code: self.fixed_length_code,
        }
    }
}

impl<P> SqlText<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> SqlText<Q> {
        match self {
            SqlText::Literal(t) => SqlText::Literal(t.clone()),
            SqlText::Host(h) => SqlText::Host(h.map(f)),
        }
    }
}

impl<P> Host<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> Host<Q> {
        Host {
            name: self.name.clone(),
            value: self.value.map(f),
            indicator: self.indicator.as_ref().map(&mut *f),
            occurs: self.occurs,
            external: self.external.clone(),
            arraylen: self.arraylen.as_ref().map(|a| ArrayLen { dimension: f(&a.dimension), execute: a.execute }),
            handle: self.handle,
            binary: self.binary,
            form: self.form,
            shares_indicator: self.shares_indicator,
            way: self.way,
        }
    }
}

impl<P> HostValue<P> {
    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> HostValue<Q> {
        match self {
            HostValue::Item(p) => HostValue::Item(f(p)),
            HostValue::Varying { length, text } => HostValue::Varying { length: f(length), text: f(text) },
        }
    }
}

impl<P> Query<P> {
    /// The text for a database, as [`Sql::sent`]; `None` for a prepared statement.
    pub fn sent(&self) -> Option<&str> {
        match self {
            Query::Text { text, substituted, .. } => Some(substituted.as_deref().unwrap_or(text)),
            Query::Prepared(_) => None,
        }
    }
}

impl<P> Cursor<P> {
    /// Each of the places of the cursor, in the order of the fields.
    pub fn each_place<'a>(&'a self, f: &mut impl FnMut(&'a P)) {
        self.map(f);
    }

    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> Cursor<Q> {
        let query = match &self.query {
            Query::Text { text, substituted, uses } => Query::Text { text: text.clone(), substituted: substituted.clone(), uses: uses.iter().map(|h| h.map(f)).collect() },
            Query::Prepared(name) => Query::Prepared(name.clone()),
        };
        let Cursor { holds, scrolls, counts_rows, has_rowsets, is_foreign, current_of, row_fetches, table_fetches, .. } = *self;
        let locators = self.locators.clone();
        let nationals = self.nationals.clone();
        let raws = self.raws.clone();
        let at = self.at.as_ref().map(|t| t.map(f));
        Cursor { name: self.name.clone(), query, holds, scrolls, scroll_option: self.scroll_option.clone(), updates: self.updates, concurrency: self.concurrency.clone(), written: self.written.clone(), sensitive: self.sensitive, counts_rows, has_rowsets, is_foreign, at, current_of, locators, nationals, raws, row_fetches, table_fetches }
    }
}

impl<P> SqlArea<P> {
    /// Each of the places of the area, in the order of the fields.
    pub fn each_place<'a>(&'a self, f: &mut impl FnMut(&'a P)) {
        self.map(f);
    }

    pub fn map<'a, Q>(&'a self, f: &mut impl FnMut(&'a P) -> Q) -> SqlArea<Q> {
        SqlArea {
            code: self.code.as_ref().map(&mut *f),
            state: self.state.as_ref().map(&mut *f),
            count: self.count.as_ref().map(&mut *f),
            total: self.total.as_ref().map(&mut *f),
            reserved: self.reserved.iter().map(&mut *f).collect(),
            offset: self.offset.as_ref().map(&mut *f),
            message: self.message.as_ref().map(|(l, t)| (f(l), f(t))),
            warnings: self.warnings.as_ref().map(&mut *f),
            long_message: self.long_message.as_ref().map(&mut *f),
            own_code: self.own_code.as_ref().map(&mut *f),
            own_state: self.own_state.as_ref().map(&mut *f),
            uses_state: self.uses_state,
            uses_count: self.uses_count,
            uses_message: self.uses_message,
            passes_sqlca: self.passes_sqlca,
            looks_at_sqlca: self.looks_at_sqlca,
            reads_total: self.reads_total,
            reads_first: self.reads_first,
            reads_reserved: self.reads_reserved,
            reads_offset: self.reads_offset,
            reads_warnings: self.reads_warnings,
            reads_oraca_text: self.reads_oraca_text,
            reads_oraca_statistics: self.reads_oraca_statistics,
            oraca: self.oraca.as_ref().map(|o| OracaArea {
                flag: f(&o.flag),
                text: (f(&o.text.0), f(&o.text.1)),
                file: (f(&o.file.0), f(&o.file.1)),
                line: f(&o.line),
                statistics: o.statistics.iter().map(&mut *f).collect(),
            }),
        }
    }
}

/// Whether a block gives a bind variable a value, as its text tells ([`gives`]), from the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gives {
    Not,
    /// It is an argument of a call, whose parameter may be OUT.
    Perhaps,
    Surely,
}

/// Whether the block of PL/SQL (or CALL) `text` may give each of its bind variables a value ([`gives`]).
pub fn given_values(text: &str) -> Vec<bool> {
    gives(text).into_iter().map(|g| g != Gives::Not).collect()
}

/// For each bind variable of the block of PL/SQL (or CALL) `text`, in the order in which OCI takes
/// them by position (each name once, from its first place), whether the block may give it a value:
/// it is followed, after its indicator and a subscript, by `:=`; it follows INTO (of SELECT, FETCH,
/// RETURNING, EXECUTE IMMEDIATE) or OUT (of USING); or it is an argument of a call which is no
/// function of SQL that only reads its arguments (a procedure or function may have OUT
/// parameters), also by a quoted name ("MyProc"), one of a schema or package, or one with a database link. Elsewhere, as in an expression or VALUES, the block only reads it. What is not
/// known counts as given a value, so that USQ051 refuses rather than misses a cut (`usq051_before`).
/// The functions of UTL_RAW have only IN parameters (PL/SQL Packages and Types Reference 19, UTL_RAW).
pub fn gives(text: &str) -> Vec<Gives> {
    gives_at(text, &mut Vec::new())
}

/// A place of a bind variable in a block, by its name: what it gives ([`gives`]), and whether the block reads
/// the variable there, as USING IN OUT too.
struct Use {
    name: String,
    gives: Gives,
    reads: bool,
}

/// Whether the block `text` only gives the elements of its host table `name` values, by :=, INTO or OUT, in each
/// place, so that Oracle takes the table for OUT (measured on Oracle Database Free 23.26.4, T0656). Not where one is an
/// argument of a call, whose parameter the text does not tell.
pub fn only_given(text: &str, name: &str) -> bool {
    let mut uses = Vec::new();
    gives_at(text, &mut uses);
    let name = name.trim_start_matches(':').to_uppercase();
    // A method, :T.COUNT, reads the table.
    let method = format!("{name}.");
    let mut of = uses.iter().filter(|u| u.name == name || u.name.starts_with(&method)).peekable();
    of.peek().is_some() && of.all(|u| u.name == name && u.gives == Gives::Surely && !u.reads)
}

/// [`gives`], with each place of each bind variable into `uses`, in the order of the text.
fn gives_at(text: &str, uses: &mut Vec<Use>) -> Vec<Gives> {
    use crate::sql::{PLSQL_BEFORE_OPERAND as BEFORE_OPERAND, PLSQL_NO_CALL as NO_CALL, PLSQL_READ_ONLY as READ_ONLY};
    // Words after which a bind variable is no longer one of INTO.
    const END_INTO: &[&str] = &[
        "BEGIN", "ELSE", "END", "FROM", "GROUP", "HAVING", "LOOP", "ORDER", "RETURNING", "SELECT", "SET", "THEN", "USING", "VALUES", "WHEN",
        "WHERE",
    ];
    #[derive(PartialEq)]
    enum Token {
        Word(String),
        Bind(String, bool),
        Assign,
        Open,
        Close,
        End,
        /// A quoted identifier.
        Quoted,
        /// The dot or @ (of a database link) of a name which is not in one piece.
        Joint,
        /// A text literal.
        Text,
        Other,
    }
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '#' || c == '-' || !c.is_ascii();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            _ if c.is_whitespace() => i += 1,
            '\'' | '"' => {
                i = literal_end(&chars, i);
                tokens.push(if c == '"' { Token::Quoted } else { Token::Text });
            }
            // The range of a loop, which joins no name.
            '.' if chars.get(i + 1) == Some(&'.') => {
                tokens.push(Token::Other);
                i += 2;
            }
            '.' | '@' => {
                tokens.push(Token::Joint);
                i += 1;
            }
            '-' if chars.get(i + 1) == Some(&'-') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            ':' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Assign);
                i += 2;
            }
            ':' if chars.get(i + 1).is_some_and(|&c| is_name(c) && c != '-') => {
                // After another one, with a blank or none (Pro*COBOL Programmer's Guide 10.2, 2-5, 4-19), or after INDICATOR after one, it is its
                // indicator.
                let n = tokens.len();
                let indicator = matches!(tokens.last(), Some(Token::Bind(_, false)))
                    || (n >= 2 && matches!(&tokens[n - 1], Token::Word(w) if w == "INDICATOR") && matches!(tokens[n - 2], Token::Bind(..)));
                let end = host_name_end(&chars, i + 1);
                tokens.push(Token::Bind(chars[i + 1..end].iter().collect::<String>().to_uppercase(), indicator));
                i = end;
            }
            '(' => {
                tokens.push(Token::Open);
                i += 1;
            }
            ')' => {
                tokens.push(Token::Close);
                i += 1;
            }
            ';' => {
                tokens.push(Token::End);
                i += 1;
            }
            _ if is_name(c) && c != '-' => {
                let mut end = i + chars[i..].iter().take_while(|&&c| is_name(c) || c == '.').count();
                // A hyphen at the end is the sign in `1-(:A)`, which is no call.
                while chars[end - 1] == '-' {
                    end -= 1;
                }
                tokens.push(Token::Word(chars[i..end].iter().collect::<String>().to_uppercase()));
                i = end;
            }
            _ => {
                tokens.push(Token::Other);
                i += 1;
            }
        }
    }
    let mut names: Vec<String> = Vec::new();
    let mut given: Vec<Gives> = Vec::new();
    // For each open parenthesis, whether it is the arguments of a call which may give values.
    let mut calls: Vec<bool> = Vec::new();
    // And whether it can be a call or the index of a collection.
    let mut holds: Vec<bool> = Vec::new();
    let mut into = false;
    let mut into_depth = 0;
    // In a statement of SQL or a query, how many parentheses are open around it: a function which SQL calls has no OUT parameter (ORA-06572,
    // Database Error Messages 19), so that only INTO gives a value there. But the text does not tell a function from a collection of PL/SQL,
    // whose index PL/SQL works out before (measured at Oracle Database Free 23.26.4): a call in the parentheses of another name, ARR(F(:A)), counts as one of PL/SQL.
    let mut sql: Option<usize> = None;
    let word = |p: Option<usize>| match p.and_then(|p| tokens.get(p)) {
        Some(Token::Word(w)) => w.as_str(),
        _ => "",
    };
    // Whether the word at p is a piece of a longer name, such as "S".LENGTH or P@LINK, but not the first.
    let is_piece = |p: usize| match p.checked_sub(1).map(|q| &tokens[q]) {
        Some(Token::Joint) => true,
        Some(Token::Word(w)) => w.ends_with('.') && !w.ends_with(".."),
        _ => false,
    };
    // SELECT, INSERT and UPDATE are reserved words; DELETE and MERGE are not, so only where a statement surely begins. WITH begins no more than
    // the SELECT after it does, and is also in TIMESTAMP WITH TIME ZONE.
    let begins_sql = |p: usize, w: &str| {
        !is_piece(p)
            && match w {
                "SELECT" | "INSERT" | "UPDATE" => true,
                "DELETE" | "MERGE" => {
                    word(Some(p + 1)) == if w == "DELETE" { "FROM" } else { "INTO" }
                        && (p == 0 || tokens[p - 1] == Token::End || matches!(word(Some(p - 1)), "BEGIN" | "THEN" | "ELSE" | "LOOP"))
                }
                _ => false,
            }
    };
    // The clause USING (:A) of EXECUTE IMMEDIATE and OPEN comes after an operand, a call of a name USING does not.
    let is_using = |p: usize| match p.checked_sub(1).map(|q| &tokens[q]) {
        Some(Token::Bind(..) | Token::Close | Token::Quoted | Token::Text) => true,
        Some(Token::Word(w)) => !NO_CALL.contains(&w.as_str()) && !BEFORE_OPERAND.contains(&w.as_str()),
        _ => false,
    };
    for (p, token) in tokens.iter().enumerate() {
        if let Token::Word(w) = token {
            if sql.is_none() && begins_sql(p, w) {
                sql = Some(calls.len());
            }
            // The parentheses of a query are neither a call nor an index.
            if w == "SELECT" && p > 0 && tokens[p - 1] == Token::Open {
                calls.pop();
                calls.push(false);
                holds.pop();
                holds.push(false);
            }
        }
        match token {
            Token::Open => {
                // The last piece of a name of more pieces is that of no function of SQL.
                let joined = p > 0 && is_piece(p - 1);
                let call = match p.checked_sub(1).map(|q| &tokens[q]) {
                    Some(Token::Quoted) => true,
                    Some(Token::Word(w)) if w == "USING" && !joined => !is_using(p - 1),
                    Some(Token::Word(w)) => joined || !NO_CALL.contains(&w.as_str()) && !READ_ONLY.contains(&w.as_str()),
                    _ => false,
                };
                calls.push(call);
                holds.push(call || matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Close | Token::Bind(..))));
            }
            Token::Close => {
                calls.pop();
                holds.pop();
                sql = sql.filter(|depth| calls.len() >= *depth);
            }
            Token::End => {
                into = false;
                sql = None;
            }
            Token::Word(w) if w == "INTO" => {
                into = true;
                into_depth = calls.len();
            }
            // LIMIT of FETCH ... BULK COLLECT INTO (PL/SQL Language Reference 19, "FETCH Statement"), whose number the block reads. It is no
            // reserved word, so a target can have the name, after INTO or a comma (T0686).
            Token::Word(w) if w == "LIMIT" && !matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Text | Token::Other)) && !matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "INTO") => into = false,
            Token::Word(w) if END_INTO.contains(&w.as_str()) => into = false,
            Token::Bind(name, false) => {
                // After its indicator (:X:I or :X INDICATOR :I) and a subscript, :=.
                let mut q = p + 1;
                if matches!(tokens.get(q), Some(Token::Bind(_, true))) {
                    q += 1;
                } else if matches!(tokens.get(q), Some(Token::Word(w)) if w == "INDICATOR") && matches!(tokens.get(q + 1), Some(Token::Bind(..))) {
                    q += 2;
                }
                if tokens.get(q) == Some(&Token::Open) {
                    let mut depth = 0;
                    while let Some(t) = tokens.get(q) {
                        q += 1;
                        match t {
                            Token::Open => depth += 1,
                            Token::Close if depth == 1 => break,
                            Token::Close => depth -= 1,
                            _ => {}
                        }
                    }
                }
                let out = matches!(p.checked_sub(1).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "OUT");
                let in_index = |depth: usize| calls.len() > depth && holds[depth..calls.len() - 1].contains(&true);
                let gets = match () {
                    _ if tokens.get(q) == Some(&Token::Assign) || into || out => Gives::Surely,
                    _ if calls.last() == Some(&true) && sql.is_none_or(in_index) => Gives::Perhaps,
                    _ => Gives::Not,
                };
                // In the subscript of a variable of INTO, INTO :A(:B(1)), it is read.
                let subscript = into && calls.len() > into_depth;
                let in_out = out && matches!(p.checked_sub(2).map(|q| &tokens[q]), Some(Token::Word(w)) if w == "IN");
                uses.push(Use { name: name.clone(), gives: gets, reads: gets == Gives::Not || in_out || subscript });
                match names.iter().position(|n| n == name) {
                    Some(at) => given[at] = given[at].max(gets),
                    None => {
                        names.push(name.clone());
                        given.push(gets);
                    }
                }
            }
            _ => {}
        }
    }
    given
}

/// Where the literal or quoted identifier which begins at `i` of `chars`, a quote, ends: after its closing
/// quote. A text literal after Q or NQ ends with its own delimiter and a quote, and a quote in it is a
/// character: q'[it's]' (SQL Language Reference 19, "Text Literals").
pub fn literal_end(chars: &[char], i: usize) -> usize {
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

/// Whether `c` is a character of the name of a host variable.
pub fn is_host_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '$' | '#') || !c.is_ascii()
}

/// Where the name of a host variable, qualified or not, ends which begins at `start` of `chars`, after its colon. The two dots of a range do not
/// belong to it, as in `FORALL i IN :lower..:upper` (PL/SQL Language Reference 19, Example 12-28), nor a hyphen at the end, the sign in `:A-:B`.
pub fn host_name_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && (is_host_char(chars[i]) || chars[i] == '.' && chars.get(i + 1).is_some_and(|&c| is_host_char(c) && c != '-')) {
        i += 1;
    }
    while i > start && chars[i - 1] == '-' {
        i -= 1;
    }
    i
}

/// Stands for any words in the statement of an answer.
const ANYTHING: &str = "...";

/// The words and signs of an SQL statement. Those outside of quotes are in
/// upper case, so that statements are the same if these are.
pub fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '#' | '$' | '@');
        let length = match c {
            '"' | '\'' => rest[1..].find(c).map_or(rest.len(), |i| i + 2),
            // A comment, also a hint of Oracle, is not a word: see `SqlComments` of `cobaltite_cobol`.
            '/' if rest.starts_with("/*") => rest[2..].find("*/").map_or(rest.len(), |i| i + 4),
            // And from "--" up to the end of the line.
            '-' if rest.starts_with("--") => rest.find('\n').unwrap_or(rest.len()),
            _ if rest.starts_with(ANYTHING) => ANYTHING.len(),
            _ if is_word(c) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            _ => c.len_utf8(),
        };
        let (word, after) = rest.split_at(length);
        match c {
            _ if c.is_whitespace() => {}
            '/' if word.starts_with("/*") => {}
            '-' if word.starts_with("--") => {}
            '"' | '\'' => out.push(word.to_string()),
            _ => out.push(word.to_uppercase()),
        }
        rest = after;
    }
    // Only programs which are not COBOL need it.
    if out.last().is_some_and(|w| w == ";") {
        out.pop();
    }
    out
}


/// The index of `BEGIN` or `DECLARE` in the words of a text of dynamic SQL, after an optional
/// first `EXECUTE` and zero or more labels `<< label >>` of the block (PL/SQL Language Reference 19
/// and 26, "Block"). `None` when the text is no block.
pub fn plsql_block_start(words: &[String]) -> Option<usize> {
    let mut i = usize::from(words.first().is_some_and(|w| w == "EXECUTE"));
    loop {
        match words.get(i).map(String::as_str) {
            Some("BEGIN" | "DECLARE") => return Some(i),
            Some("<") if words.get(i + 1).map(String::as_str) == Some("<") => {
                let labelled = words.get(i + 2).is_some_and(|w| is_label_word(w))
                    && words.get(i + 3).map(String::as_str) == Some(">")
                    && words.get(i + 4).map(String::as_str) == Some(">");
                if !labelled {
                    return None;
                }
                i += 5;
            }
            _ => return None,
        }
    }
}

/// Whether a token of [`words`] is a regular or a quoted identifier of a label.
fn is_label_word(w: &str) -> bool {
    if let Some(inner) = w.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return !inner.is_empty() && !inner.contains('"');
    }
    let mut chars = w.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => w.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '#' | '@')),
        _ => false,
    }
}

/// Whether a text of dynamic SQL is a block of PL/SQL, which begins with BEGIN or DECLARE, possibly
/// after an EXECUTE of embedded SQL and labels `<< label >>`.
pub fn is_plsql_block(text: &str) -> bool {
    plsql_block_start(&words(text)).is_some()
}
