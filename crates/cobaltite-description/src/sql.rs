//! EXEC SQL. There is no database: a [`Description`] of the input has the answers. Nothing
//! here knows what a statement does, only its text. The interpreter and compiled programs both
//! execute statements with [`execute`], each with its own storage, which [`Memory`] reaches.

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use cobaltite_runtime::calls::written;
use cobaltite_runtime::sql::{is_plsql_block, literal_end, only_given, plsql_block_start, AnsiDescriptor, AnsiGet, AnsiItem, AnsiSet, AreasUse, Codes, Cursor, Descriptor, External, ExternalType, FetchFrom, HandleKind, Host, HostValue, HostWay, Occurrence, OracleSqlda, Query, Sql, SqlAction, SqlArea, SqlForm, SqlFormKind, SqlNumber, SqlOutcome, SqlRows, SqlText, SqldaOrder, SQLDA_ORDER};
use cobaltite_runtime::pointer::RecordNumber;
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::unknown::PART;
use cobaltite_rules::oracle::{Dbms, Mode, OracleOptions, Picx};
use cobaltite_rules::options::OpenEsqlOptions;
use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_runtime::{charset, display_as, is_little, Decimal, Floating, Kind, Number, Signs, Repr, SignPlace, Style};

use crate::given::{give, give_text_bytes};
use crate::{words, Answer, Cell, Column, Datetime, Description, Ending, MapMessage, Value};
use database::Chars;

pub mod database;
mod connections;
mod date_options;
mod datetime;
mod records;
mod lob;
mod nls;
mod open_esql_errors;
mod variables;
#[cfg(feature = "oracle")]
mod oracle;
/// For tests which make what programs need in the database (cobaltite-cli tests/oracle.rs).
#[cfg(feature = "oracle")]
pub use oracle::Oracle;
mod interpreted;
mod sizes;
mod to_database;
pub mod odbc;
mod to_odbc;

/// The storage of programs, as the interpreter or compiled programs have it.
pub trait Memory {
    type Place: Clone + Occurrence;
    fn name<'a>(&'a self, p: &'a Self::Place) -> &'a str;
    fn kind<'a>(&'a self, p: &'a Self::Place) -> &'a Kind;
    /// Where the place is, which can be wrong, as for a parameter which is not there, or for
    /// bytes which are not known.
    fn bytes(&self, p: &Self::Place) -> Result<&[u8], Wrong>;
    /// How many bytes the place has, without reading them: they can be undefined or not known,
    /// as those of a place which is only written. [`Memory::bytes`] checks what it reads.
    fn size(&self, p: &Self::Place) -> Result<usize, Wrong> {
        Ok(self.bytes(p)?.len())
    }
    /// `length` bytes of the place from `offset` on, which are read and checked as [`Memory::bytes`]
    /// checks them, without the rest: the text of VARCHAR as far as its length goes.
    fn bytes_part(&self, p: &Self::Place, offset: usize, length: usize) -> Result<&[u8], Wrong> {
        let all = self.bytes(p)?;
        all.get(offset..offset + length).ok_or_else(|| Wrong::Text(format!("{} has {} bytes, not {}", self.name(p), all.len(), offset + length)))
    }
    /// The same for bytes which are put there: only they are known then, and no longer undefined.
    fn bytes_mut_part(&mut self, p: &Self::Place, offset: usize, length: usize) -> Result<&mut [u8], Wrong> {
        let name = self.name(p).to_string();
        let all = self.bytes_mut(p)?;
        let size = all.len();
        all.get_mut(offset..offset + length).ok_or_else(|| Wrong::Text(format!("{name} has {size} bytes, not {}", offset + length)))
    }
    /// What is put there is known.
    fn bytes_mut(&mut self, p: &Self::Place) -> Result<&mut [u8], Wrong>;
    /// The bytes of a place which are the text of a dynamic statement, with the parts which
    /// are not known, from its start. Only the interpreter has such parts, see
    /// `cobaltite_runtime::unknown`.
    fn text_bytes(&self, p: &Self::Place) -> Result<(&[u8], Vec<Range<usize>>), Wrong> {
        Ok((self.bytes(p)?, Vec::new()))
    }
    /// What is in the place is not known any more, for this reason: after a statement whose
    /// text [`Memory::text_bytes`] did not give all of, and in a host variable.
    fn not_known(&mut self, _p: &Self::Place, _why: &str) -> Result<(), Wrong> {
        Ok(())
    }
    /// The same for `length` bytes of the place from `offset` on, before anything is put into the
    /// rest of it: the rest of the data of a VARRAW after the bytes it got (the point USQ078). A
    /// compiled program, which keeps no such marks, refuses it there.
    fn not_known_part(&mut self, p: &Self::Place, offset: usize, length: usize, why: &str) -> Result<(), Wrong>;
    /// Whether [`Memory::mark_not_known`] and [`Memory::mark_not_known_part`] can be used: in the interpreter, and in a compiled run whose code follows
    /// what it marks (`cobaltite_ir::unknown::can_arise`).
    fn follows_not_known(&self) -> bool;
    /// What is in the place is not known any more, and using it ends the program: fields of the SQLCA and the ORACA, and
    /// the host variables which a block of PL/SQL leaves undefined.
    fn mark_not_known(&mut self, p: &Self::Place, why: &str) -> Result<(), Wrong> {
        self.not_known(p, why)
    }
    /// The same for `length` bytes of the place from `offset` on: the flags of SQLWARN.
    fn mark_not_known_part(&mut self, p: &Self::Place, offset: usize, length: usize, why: &str) -> Result<(), Wrong> {
        self.not_known_part(p, offset, length, why)
    }
    /// The value of an item of hexadecimal floating point.
    fn hexadecimal(&self, p: &Self::Place) -> Result<Decimal, Wrong>;
    /// The place with so many bytes at the address which the pointer at `pointer` has.
    fn at_address(&self, pointer: &Self::Place, size: usize, kind: Kind, name: &str) -> Result<Self::Place, Wrong>;
    /// The place with so many bytes at an address which is a number, as the addresses of the
    /// SQLDA of Oracle dynamic SQL Method 4 are, which `CALL "SQLADR"` sets (Pro*COBOL
    /// Programmer's Guide 11-10).
    fn at_number_address(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result<Self::Place, Wrong>;
    /// The binary items of so many bytes which the programs of the run have at the address which the pointer at `pointer` has, as
    /// far as they are known (`cobaltite_ir::Program::numbers_of_records`).
    fn number_at(&self, pointer: &Self::Place, size: usize) -> Result<Vec<RecordNumber>, Wrong>;
    /// `size` bytes of a place which [`Memory::at_address`] gave, from `offset` on.
    fn part_of(&self, p: &Self::Place, offset: usize, size: usize, kind: Kind) -> Self::Place;
    /// The first of `count` places of `size` bytes, one after the other from the start of a
    /// place which [`Memory::at_address`] gave: [`Occurrence::occurrence`] gives the others.
    fn table(&self, p: &Self::Place, count: u64, size: usize, kind: Kind) -> Self::Place;
    /// The same place, which stays it after this statement, for what a descriptor of ANSI
    /// dynamic SQL keeps of SET DESCRIPTOR until a later statement uses it (Pro*COBOL
    /// Programmer's Guide 10.2, 10-4, 10-5). `occurs`: the number of elements, if it is a table
    /// whose [`Occurrence::occurrence`] gives them. It is where the host variable is now: "Reference
    /// semantics uses the addresses of your host variables" (10-6), so that of a parameter is its argument in
    /// this CALL, whatever a later one has, and SET ADDRESS OF does not move it.
    fn lasting(&self, p: &Self::Place, occurs: Option<u64>) -> Result<Self::Place, Wrong>;
    /// Whether the storage of a place which [`Memory::lasting`] gave is still there. It is gone after a CANCEL, and
    /// that of a call, as LOCAL-STORAGE and what it was passed BY CONTENT, after its end. [`Memory::size`] tells its size all the same.
    fn is_there(&self, p: &Self::Place) -> bool;
}

/// What SQLTYPE says of the order of the bytes behind an SQLVAR (design/openesql-sqlda.md).
struct SqldaEntry {
    /// Which SQLVAR it is, from 1.
    number: u64,
    /// As the program has it, with its flags.
    sqltype: i128,
    /// 8192: the item is COMP.
    is_comp: bool,
    /// 4096: the indicator is COMP.
    has_comp_indicator: bool,
    /// The bytes of the integer, or of the length item of level 49 of [`SqldaEntry::is_varying`]; `None` for another type.
    integer: Option<usize>,
    is_varying: bool,
}

impl SqldaEntry {
    /// SQLTYPE without what it says of the indicator, so that an item has one warning whether it has one or not.
    fn of_item(&self) -> i128 {
        (if self.has_comp_indicator { self.sqltype & !COMP_INDICATOR } else { self.sqltype }) & !1
    }
}

/// What the host-variable arrays of an SQLDA are for. See "Field descriptions of an occurrence
/// of a base SQLVAR" in the SQL Reference of Db2 for z/OS: the flag in bytes 5 and 6 of SQLNAME.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arrays {
    /// OPEN, and EXECUTE without FOR n ROWS, which needs it for them (EXECUTE).
    None,
    /// FETCH of one row: "data is returned only for the first entry of the host-variable-array"
    /// (FETCH).
    First,
    /// FETCH of a rowset, whose targets are arrays (FETCH).
    All,
    /// EXECUTE with FOR n ROWS: the last SQLVAR is for the number of rows, with its own flag,
    /// and is not one of the values (EXECUTE).
    Counted,
}

/// What a statement which was executed had, for those who look at the statements.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    /// If it is a PREPARE or EXECUTE IMMEDIATE: the statement which the program
    /// has put together.
    pub dynamic: Option<String>,
    /// If it is an EXECUTE, EXECUTE IMMEDIATE or FETCH: the dynamic statement
    /// which is executed, or the one which the row comes from.
    pub executes: Option<String>,
    /// The host variables which it uses, and what was in them, without passwords. `None` for NULL.
    pub values: Vec<(String, Option<String>)>,
    /// One of the values has the text of a statement with a password (`password::has_secret`).
    pub has_secret: bool,
    /// `None` if the description does not have what it needs, so that the
    /// program did not get any further, or if it is [`Seen::partial`].
    pub code: Option<i32>,
    /// Only part of the text of the statement which it executes is known, with
    /// `cobaltite_runtime::unknown::PART` for the rest, so what it does is not known.
    pub partial: bool,
    /// How it ended, as the program got it: after the error map of OpenESQL. `None` where
    /// [`Seen::code`] is, and for one which only the precompiler executes, such as ALLOCATE
    /// DESCRIPTOR, it is there.
    pub ending: Option<Ending>,
}

/// What a host variable sends (T0271): its characters, for the answers of the description and
/// for [`Seen`], and the bytes which go to a database, those which the item holds in the
/// character set of NLS_LANG, in which Pro*COBOL sends them as they are (Pro*COBOL Programmer's
/// Guide 12.2, 4-33, 4-34; Database Globalization Support Guide 19, GUID-372A5104).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HostSent {
    pub(crate) text: String,
    /// `None` for characters which the item does not hold in that character set: those of a PIC N
    /// item (`national`), and the text of a LOB of the answers, which no database gets.
    pub(crate) bytes: Option<Chars>,
    /// Of a PIC N item: its characters go to a database as a national text, an NVARCHAR2 of
    /// AL16UTF16, which is how the item holds them here (`BindKind::National`; Pro*COBOL
    /// Developer's Guide 26, 14.8.5).
    pub(crate) national: bool,
}

impl HostSent {
    /// Characters which are not the bytes of an item, as the digits of a number. ASCII is the same
    /// bytes in each character set of the client.
    fn of_text(text: String) -> HostSent {
        let bytes = text.is_ascii().then(|| Chars::from(text.as_str()));
        HostSent { text, bytes, national: false }
    }
}

/// The values of the host variables of a statement, by their names: `None` for NULL.
type Values = Vec<(String, Option<HostSent>)>;

/// Their characters, as [`Seen::values`] and the answers of the description have them.
fn texts_of(values: &[(String, Option<HostSent>)]) -> Vec<(String, Option<String>)> {
    values.iter().map(|(n, v)| (n.clone(), v.as_ref().map(|s| s.text.clone()))).collect()
}

/// What the statements of all programs have left behind.
/// The places are those of the program which the statements of a descriptor are in.
pub struct Session<P = ()> {
    /// The text of each prepared statement, with the codes of its characters ([`Sql::codes`]) and
    /// why the bytes of some of them are not known ([`LastStatement::not_known`]), by its source
    /// and name. All programs of a
    /// source can use it, as the documents of the precompilers tell: for Db2 "Scope of a
    /// statement name" at PREPARE, for Pro*COBOL DECLARE STATEMENT, for HiRDB the notes of
    /// PREPARE.
    prepared: HashMap<(usize, String), (String, Codes, Option<String>)>,
    /// Pro*COBOL: the database of AT (`None` for the default one) at which each of them was prepared, and those
    /// which COMMIT or ROLLBACK ... RELEASE of that database freed, until PREPARE again (`Executing::frees`).
    prepared_at: HashMap<(usize, String), Option<String>>,
    freed: std::collections::HashSet<(usize, String)>,
    /// Pro*COBOL: the statements whose last PREPARE ended with an error, so that nothing is parsed for them
    /// (`Executing::not_parsed`), and those whose PREPARE executed a data definition statement
    /// (`Executing::defines_at_prepare`), with what followed, until PREPARE again.
    unparsed: std::collections::HashSet<(usize, String)>,
    defined: HashMap<(usize, String), Defined>,
    /// Pro*COBOL: the prepared statements at whose connection a transaction ended after their PREPARE (`Executing::not_parsed`).
    ended: HashMap<(usize, String), Ended>,
    /// Pro*COBOL: the prepared statements which were executed with RELEASE_CURSOR=YES after their PREPARE, or whose cursor was
    /// closed which was opened with it (`Executing::not_parsed`).
    released: std::collections::HashSet<(usize, String)>,
    /// The cursors which are open, in the same way.
    open: HashMap<(usize, String), Open>,
    /// Pro*COBOL: the cursors which CLOSE closed and which were not opened again, with the database of AT of each (`None`
    /// for the default one), whose CLOSE again is settled (`Executing::not_closed`). RELEASE of that database forgets them.
    closed: HashMap<(usize, String), Option<String>>,
    /// The descriptors of ANSI dynamic SQL of Pro*COBOL, by their scope (`None` for GLOBAL)
    /// and their name.
    descriptors: HashMap<(Option<usize>, String), AnsiArea<P>>,
    /// How the last statement ended.
    pub outcome: Option<SqlOutcome>,
    /// Why it is not known how the last statement ended: only part of its text was known.
    pub unknown: Option<String>,
    /// Why it is not known whether the last statement ended with a warning: a block gave a longer text than its host variable
    /// ([`Executing::give_back`]).
    pub cut_by_block: Option<String>,
    /// Why it is not known which flags of SQLWARN the last statement of Pro*COBOL set, the point USQ115
    /// ([`Executing::flags_in_doubt`]).
    pub flags_not_known: Option<String>,
    /// Pro*COBOL: the handles which ALLOCATE and CONTEXT ALLOCATE gave, which are not freed,
    /// with what each is for; and the last one which was given.
    handles: HashMap<u64, HandleKind>,
    /// The locators of LOBs and the ROWIDs, by their handles, and the LOBs (13-3, 4-25).
    locators: HashMap<u64, lob::Locator>,
    /// The sessions of the database, by the runtime context and the name of AT (`None` for the
    /// default ones), in which a BFILE was opened, and those where that is not known (FILE CLOSE
    /// ALL, `Executing::session_changed`).
    files_opened: std::collections::HashSet<(Option<u64>, Option<String>)>,
    files_unknown: std::collections::HashSet<(Option<u64>, Option<String>)>,
    /// Those which COMMIT or ROLLBACK ... RELEASE ended, and no CONNECT began again.
    files_released: std::collections::HashSet<(Option<u64>, Option<String>)>,
    lobs: Vec<lob::Lob>,
    rowids: HashMap<u64, Option<String>>,
    /// The ROWID of the last row which a statement inserted, updated or selected, by the handle of
    /// its runtime context, 0 for the default one, which CALL "SQLROWIDGET" gives (4-27). An error
    /// for one which is not known, with why.
    last_rowids: HashMap<u64, Result<String, String>>,
    /// The cursor variables which blocks of PL/SQL opened, by their handles (6-23 to 6-25).
    variables: HashMap<u64, Open>,
    /// How many transactions have ended, by their session (`file_session`): a locator of a LOB of a
    /// table is not for a later one (13-3).
    transactions: HashMap<lob::SessionKey, u64>,
    /// The sessions of the database, by the runtime context and the name of AT (`file_session`), whose
    /// transaction ran a statement which may have locked rows (`lob::cannot_lock`), or one known only in part:
    /// the database looks at the lock of the row of a LOB when the LOB is written, whichever statement
    /// took it (`Executing::copied_into`, T0508).
    locks_maybe: std::collections::HashSet<(Option<u64>, Option<String>)>,
    last_handle: u64,
    /// What is of each runtime context of Pro*COBOL, while another one is used: each has its
    /// own connections, and so its own statements, cursors and descriptors (12-6).
    contexts: HashMap<u64, Contexted<P>>,
    /// ENABLE THREADS was executed, and an executable statement was (E-27).
    threads: bool,
    /// The full text of the message of the last error, which CALL "SQLGLM" gives (Pro*COBOL
    /// Programmer's Guide 10.2, 8-9).
    pub last_message: Option<String>,
    /// That message as the database gave it, in the bytes of the character set of the connection
    /// (`Ending::message_chars`), if it did.
    pub last_message_chars: Option<database::Chars>,
    /// The most recently parsed SQL statement, which CALL "SQLGLS" gives (Pro*COBOL Programmer's
    /// Guide 10.2, 8-16).
    pub last_statement: Option<LastStatement>,
    executed: bool,
    /// The database of `[database]` of the description of the input, once a statement is for it.
    database: Option<Box<dyn database::Database>>,
    /// The driver manager of ODBC, for a `[database]` of OpenESQL through ODBC.
    odbc: Option<Box<dyn odbc::Odbc>>,
    /// The levels of behaviour no manual settles of the last statement which went through ODBC
    /// ([`Sql::unspecified`]), for the end of the run ([`Session::odbc_ends`]).
    odbc_levels: Vec<(String, String)>,
    /// What SET OPTION set of LOGINTIME and QUERYTIME, also before the first CONNECT.
    odbc_waits: odbc::Waits,
    /// What SET OPTION set of APPLICATION and HOST, for each CONNECT after it.
    odbc_client: odbc::Client,
    /// OpenESQL: what SET OPTION set of dates and times in each source file, and in the run unit, the last one of each
    /// option in any source file. Which of the two a statement goes by is the point USQ098 where they differ.
    source_dates: HashMap<usize, date_options::DateOptions>,
    run_dates: date_options::DateOptions,
    /// The names of the connections as CONNECT wrote them, by the names of [`odbc::Odbc`].
    odbc_names: HashMap<String, String>,
    /// The diagnostic records which the driver gave to the statement which is executed.
    odbc_records: Vec<odbc::Diagnostic>,
    /// What GET DIAGNOSTICS gives: of the last statement through ODBC but GET DIAGNOSTICS itself.
    odbc_diagnosed: Option<to_odbc::Diagnosed>,
    /// After GET DIAGNOSTICS, which leaves the SQLCODE of the statement before it: why it is not known whether WHENEVER acts
    /// again on what that statement met ([`Session::outcome`]).
    odbc_kept: Option<String>,
    /// OpenESQL: the host variables of USING of the last OPEN of each cursor of a prepared call of a stored
    /// procedure, for its CLOSE.
    called_cursors: HashMap<(usize, String), CalledCursor<P>>,
    /// With a database: the ROWID of the row which each cursor of CURRENT OF fetched last, as a text. The cursors are
    /// those of the runtime context which is used.
    current_rows: HashMap<(usize, String), String>,
    /// With a database: why it is not known how many rows the OPEN of a cursor fetches ahead (USQ121), of the runtime context which is used.
    ahead_doubt: HashMap<(usize, String), String>,
    /// With a database: how the OPEN of a cursor (`to_database::cursor_name`) ended which fetched rows ahead and is not open for it.
    ahead_failed: HashMap<String, String>,
    /// With a database: for each connection whether its user can have the database compile a block, once that was asked
    /// (`to_database::InText::can_ask`).
    can_ask: HashMap<String, bool>,
    /// OpenESQL: what SET AUTOCOMMIT set last, by the database (`None` for the default one), instead of what
    /// the directives AUTOCOMMIT and TRANSACTION say (HRDBRHSQLO06).
    autocommit: HashMap<Option<String>, bool>,
    /// OpenESQL: the databases where BEGIN TRANSACTION started a transaction in autocommit mode, which the next
    /// COMMIT or ROLLBACK ends (HRDBRHSQLO06, GUID-89019343).
    begun: std::collections::HashSet<Option<String>>,
    /// OpenESQL: the current connection, by its name (`Some(None)` for the one without a name), or `None` when a
    /// host variable chose it.
    connection: Option<Option<String>>,
    /// OpenESQL with the answers of a description: the connections which are left.
    connections: connections::Connections,
}

/// What followed the PREPARE which executed a data definition statement (`Executing::not_parsed`).
#[derive(Clone, Copy, Default)]
struct Defined {
    /// An EXECUTE, or an OPEN of a cursor for it.
    executed: bool,
}

/// What ended a transaction at the connection of a prepared statement of Pro*COBOL, after its PREPARE.
#[derive(Clone)]
struct Ended {
    by: String,
    /// Whether a program with MODE=ANSI did it, this time or before.
    ansi: bool,
}

/// What a runtime context of Pro*COBOL has of a [`Session`].
struct Contexted<P> {
    prepared: HashMap<(usize, String), (String, Codes, Option<String>)>,
    prepared_at: HashMap<(usize, String), Option<String>>,
    freed: std::collections::HashSet<(usize, String)>,
    unparsed: std::collections::HashSet<(usize, String)>,
    defined: HashMap<(usize, String), Defined>,
    ended: HashMap<(usize, String), Ended>,
    released: std::collections::HashSet<(usize, String)>,
    open: HashMap<(usize, String), Open>,
    closed: HashMap<(usize, String), Option<String>>,
    descriptors: HashMap<(Option<usize>, String), AnsiArea<P>>,
    current_rows: HashMap<(usize, String), String>,
    ahead_doubt: HashMap<(usize, String), String>,
}

impl<P> Default for Contexted<P> {
    fn default() -> Contexted<P> {
        Contexted { prepared: HashMap::new(), prepared_at: HashMap::new(), freed: Default::default(), unparsed: Default::default(), defined: Default::default(), ended: Default::default(), released: Default::default(), open: HashMap::new(), closed: HashMap::new(), descriptors: HashMap::new(), current_rows: HashMap::new(), ahead_doubt: HashMap::new() }
    }
}

impl<P> Default for Session<P> {
    fn default() -> Session<P> {
        Session {
            prepared: HashMap::new(),
            prepared_at: HashMap::new(),
            freed: Default::default(),
            unparsed: Default::default(),
            defined: Default::default(),
            ended: Default::default(),
            released: Default::default(),
            open: HashMap::new(),
            closed: HashMap::new(),
            descriptors: HashMap::new(),
            outcome: None,
            unknown: None,
            cut_by_block: None,
            flags_not_known: None,
            handles: HashMap::new(),
            last_handle: 0,
            locators: HashMap::new(),
            files_opened: Default::default(),
            files_unknown: Default::default(),
            files_released: Default::default(),
            lobs: Vec::new(),
            rowids: HashMap::new(),
            last_rowids: HashMap::new(),
            variables: HashMap::new(),
            transactions: HashMap::new(),
            locks_maybe: Default::default(),
            contexts: HashMap::new(),
            threads: false,
            executed: false,
            database: None,
            odbc: None,
            odbc_levels: Vec::new(),
            odbc_waits: odbc::Waits::default(),
            odbc_client: odbc::Client::default(),
            source_dates: HashMap::new(),
            run_dates: Default::default(),
            odbc_names: HashMap::new(),
            odbc_records: Vec::new(),
            odbc_diagnosed: None,
            odbc_kept: None,
            called_cursors: HashMap::new(),
            current_rows: HashMap::new(),
            ahead_doubt: HashMap::new(),
            ahead_failed: HashMap::new(),
            can_ask: HashMap::new(),
            autocommit: HashMap::new(),
            begun: std::collections::HashSet::new(),
            connection: Some(None),
            connections: Default::default(),
            last_message: None,
            last_message_chars: None,
            last_statement: None,
        }
    }
}

/// The handle in an argument of CALL "SQLROWIDGET": a number for SQL-CONTEXT, an address for
/// SQL-ROWID, as `Executing::handle_of` reads them.
/// Whether a CALL names one of the routines of Pro*COBOL: SQLADR, SQLPRC, SQLPR2, SQLNUL, SQLGLM,
/// SQLGLS (Pro*COBOL Programmer's Guide 10.2, 8-9, 8-16, 11-4, 11-17) and SQLROWIDGET (4-29).
pub fn is_oracle_routine(name: &str) -> bool {
    matches!(name.trim().to_uppercase().as_str(), "SQLADR" | "SQLPRC" | "SQLPR2" | "SQLNUL" | "SQLGLM" | "SQLGLS" | "SQLROWIDGET")
}

pub fn handle_in(kind: &Kind, bytes: &[u8], what: &str) -> Result<u64, String> {
    match kind {
        Kind::Number(_) => {
            let n = statements::integer_of(kind, bytes, what)?;
            // One which is no handle is none which was allocated.
            Ok(u64::try_from(n).unwrap_or(u64::MAX))
        }
        Kind::Pointer(pointer) => {
            let mut all = [0u8; 8];
            let n = bytes.len().min(8);
            if pointer.is_little {
                all[..n].copy_from_slice(&bytes[..n]);
                Ok(u64::from_le_bytes(all))
            } else {
                all[8 - n..].copy_from_slice(&bytes[bytes.len() - n..]);
                Ok(u64::from_be_bytes(all))
            }
        }
        _ => Err(format!("CALL \"SQLROWIDGET\": {what} is not a handle of SQL-CONTEXT or SQL-ROWID (Pro*COBOL Programmer's Guide 10.2, 4-27)")),
    }
}

/// The runtime context of CALL "SQLROWIDGET", in an item of SQL-CONTEXT which is passed BY
/// REFERENCE or BY CONTENT. The default context is no item: a null address, which NULL or
/// OMITTED passes, or 0 BY VALUE (4-27), see [`default_context_in`].
pub fn context_in(kind: &Kind, bytes: &[u8]) -> Result<u64, String> {
    match kind {
        Kind::Number(_) => handle_in(kind, bytes, "the runtime context"),
        _ => Err("not supported: CALL \"SQLROWIDGET\" with other than an item of SQL-CONTEXT for the runtime context, or a null address or 0 BY VALUE for the default one (Pro*COBOL Programmer's Guide 10.2, 4-27)".into()),
    }
}

/// The first argument of CALL "SQLROWIDGET" passed BY VALUE: "If your compiler does not allow
/// using the figurative constant NULL in a CALL statement, you can declare a variable with
/// picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause" (Pro*COBOL Programmer's
/// Guide 10.2, 4-27; the same in 26ai, 4.8.1). That is the default context; the guide gives no
/// other value, which is refused.
pub fn default_context_in(kind: &Kind, bytes: &[u8]) -> Result<(), String> {
    let page = "Pro*COBOL Programmer's Guide 10.2, 4-27";
    match kind {
        Kind::Number(_) if statements::integer_of(kind, bytes, "the runtime context")? == 0 => Ok(()),
        Kind::Number(_) => Err(format!("not supported: CALL \"SQLROWIDGET\" with a runtime context BY VALUE which is not 0: the guide passes only 0 so, for the default context ({page})")),
        _ => Err(format!("not supported: CALL \"SQLROWIDGET\" with a runtime context BY VALUE which is not a number of value 0: the guide passes only S9(9) COMP VALUE 0 so, for the default context ({page})")),
    }
}

impl<P> Session<P> {
    /// CALL "SQLROWIDGET" USING context rowid: puts into the universal ROWID `rowid` that of the
    /// last row inserted, updated or selected in the runtime context `context`, or in the default
    /// one for `None`: "To use the default context, pass the figurative constant NULL as the first
    /// parameter" (0, which is no handle, stands for it in `last_rowids`). Both "must be declared
    /// and allocated before the call" (Pro*COBOL Programmer's Guide 10.2, 4-27). An item of
    /// SQL-CONTEXT which holds 0, as after CONTEXT FREE (E-15), is no context which is allocated,
    /// not the default one.
    pub fn rowid_get(&mut self, context: Option<u64>, rowid: u64) -> Result<(), String> {
        let page = "Pro*COBOL Programmer's Guide 10.2, 4-27";
        if context.is_some_and(|c| self.handles.get(&c) != Some(&HandleKind::Context)) {
            return Err(format!("not supported: CALL \"SQLROWIDGET\" with a runtime context which is not allocated: the manual says that it has to be, but not what happens then ({page})"));
        }
        let context = context.unwrap_or(0);
        if self.handles.get(&rowid) != Some(&HandleKind::Rowid) {
            return Err(format!("not supported: CALL \"SQLROWIDGET\" with a universal ROWID which is not allocated: the manual says that it has to be, but not what happens then ({page})"));
        }
        match self.last_rowids.get(&context) {
            Some(Ok(last)) => {
                self.rowids.insert(rowid, Some(last.clone()));
                Ok(())
            }
            Some(Err(why)) => Err(format!("not supported: CALL \"SQLROWIDGET\" after {why}: the manual does not say which ROWID it gives then ({page})")),
            None => Err(format!("not supported: CALL \"SQLROWIDGET\" before any row was inserted, updated or selected in the runtime context: the manual does not say what it gives then ({page})")),
        }
    }

    /// Puts what is of a runtime context in place of what is of the one in use.
    fn swap_context(&mut self, other: &mut Contexted<P>) {
        std::mem::swap(&mut self.prepared, &mut other.prepared);
        std::mem::swap(&mut self.prepared_at, &mut other.prepared_at);
        std::mem::swap(&mut self.freed, &mut other.freed);
        std::mem::swap(&mut self.unparsed, &mut other.unparsed);
        std::mem::swap(&mut self.defined, &mut other.defined);
        std::mem::swap(&mut self.ended, &mut other.ended);
        std::mem::swap(&mut self.released, &mut other.released);
        std::mem::swap(&mut self.open, &mut other.open);
        std::mem::swap(&mut self.closed, &mut other.closed);
        std::mem::swap(&mut self.descriptors, &mut other.descriptors);
        std::mem::swap(&mut self.current_rows, &mut other.current_rows);
        std::mem::swap(&mut self.ahead_doubt, &mut other.ahead_doubt);
    }

    /// After `by` ended a transaction at `database`: the statements which were prepared there, but for `own`, the one whose PREPARE
    /// ended it. Only without MODE=ANSI the guide says that they need no other PREPARE (Pro*COBOL Programmer's Guide 10.2, 9-10).
    fn statements_ended(&mut self, database: Option<&str>, by: &str, ansi: bool, own: Option<&(usize, String)>) {
        for (key, _) in self.prepared_at.iter().filter(|(key, at)| Some(*key) != own && same_connection(at.as_deref(), database)) {
            let before = self.ended.get(key).is_some_and(|e| e.ansi);
            self.ended.insert(key.clone(), Ended { by: by.to_string(), ansi: ansi || before });
        }
    }

    /// After a unit of work, which ended by this: the cursors which may be closed then. With
    /// Pro*COBOL (`oracle`) COMMIT and ROLLBACK close the cursors which are FOR UPDATE, or of
    /// CURRENT OF; with CLOSE_ON_COMMIT=YES all others too, but not those WITH HOLD (Pro*COBOL
    /// Programmer's Guide 10.2, 3-11, 3-12, 5-11, 14-11). From 11.2 on ROLLBACK closes those WITH HOLD as well,
    /// unless CWH_SQL99=NO (11.2, What's New xxvii). MODE=ANSI implies CLOSE_ON_COMMIT=YES. With MODE=ANSI14 and no
    /// CLOSE_ON_COMMIT the pages disagree whether they close the others (`OracleOptions::close_on_commit_open`): those
    /// are marked as `Open::unsettled`, the point USQ080. `database`: that of the unit, which
    /// ends the transaction there only, as in `Open::database`; `None` for all databases.
    fn closes_cursors(&mut self, by: &'static str, all: bool, oracle: Option<OracleOptions>, open_esql: Option<OpenEsqlOptions>, database: Option<&Option<String>>) {
        // OpenESQL: AT names the connection, which may be the current one as well (COMMIT, vky1742952484548 of Visual COBOL 12.0).
        let here = open_esql.map(|_| self.connection_at(database.and_then(Option::as_ref)));
        for open in self.open.values_mut() {
            // Only CLOSE_ON_COMMIT closes it, and the pages disagree whether that is YES.
            let mut unsettled = false;
            let closes = match oracle {
                // OpenESQL: CLOSE_ON_COMMIT=NO and CLOSE_ON_ROLLBACK=NO keep them open, and so does BEHAVIOR=UNOPTIMIZED
                // whatever they say (GUID-A6D23CA1, GUID-773F494B), but ANSI92ENTRY closes those which are not WITH
                // HOLD when a transaction ends (HRDBRHSQLO05).
                None if open_esql.is_some() => {
                    let o = open_esql.unwrap_or_default();
                    let by_option = match () {
                        _ if o.unoptimized => false,
                        _ if all => o.close_on_rollback,
                        _ => o.close_on_commit && !open.holds,
                    };
                    by_option || (o.ansi92_entry && !open.holds)
                }
                None => all || !open.holds,
                // CWH_SQL99=YES, the default from 11.2 on: ROLLBACK closes those WITH HOLD too
                // (Programmer's Guide 11.2, What's New xxvii, E-18; 26, Table 14-2, E.14).
                Some(o) => {
                    let certain = open.for_update || (all && open.holds && o.cwh_sql99);
                    unsettled = !certain && o.close_on_commit_open && closed_by_options(by);
                    certain || (o.close_on_commit && (all || !open.holds))
                }
            };
            let is_there = match &here {
                Some(here) => connections::may_be(here, &open.connection),
                None => database.is_none_or(|d| *d == open.database),
            };
            if closes && is_there {
                open.closed |= here.as_ref().is_some_and(|h| h.is_some() && *h == open.connection);
                // Pro*COBOL: a statement which closes it as the options have it replaces one which only may have closed
                // it (REQUEST BEGIN or END, `closed_by_options`), so that OPEN and CLOSE after it are settled (T0559); and
                // one which closes it for certain replaces one of which the pages disagree (T0575).
                let replaces = oracle.is_some()
                    && closed_by_options(by)
                    && open.ended_by.is_some_and(|old| old != RELEASED && (!closed_by_options(old) || (open.unsettled && !unsettled)));
                if open.ended_by.is_none() || replaces {
                    open.ended_by = Some(by);
                    open.unsettled = unsettled;
                }
            }
        }
        // Whether a cursor variable is still open after it, the manual does not say: its query is
        // in PL/SQL, where FOR UPDATE closes it, and Pro*COBOL does not see it.
        for open in self.variables.values_mut() {
            if database.is_none_or(|d| *d == open.database) {
                open.ended_by.get_or_insert(by);
            }
        }
    }

    /// OpenESQL through ODBC at the end of the run: changes which no COMMIT or ROLLBACK ended are
    /// rolled back. No page of OpenESQL says what happens to them when the run ends: INIT=PROT
    /// rolls back at an abnormal end (ibk1742952485065, nbj1742952474252), and the pages of
    /// AUTOCOMMIT and SET AUTOCOMMIT only say that they "must be explicitly committed (or rolled
    /// back)" (HRDBRHSQLO06, obl1742952483734). So this is the point USQ055: refused by default,
    /// after the rollback; with `unguaranteed` the rollback is taken with a warning.
    pub fn odbc_ends(&mut self) -> Result<(), String> {
        let Some(db) = self.odbc.as_ref() else { return Ok(()) };
        // What each connection may have changed, by what the server says or the statements said
        // (`Odbc::changes`): an UPDATE or DELETE of no row is not a change for PostgreSQL, a
        // query which called a function that writes is.
        let mut names = db.names();
        names.sort();
        let pending: Vec<(String, odbc::Changes)> = names.into_iter().filter_map(|n| db.changes(&n).map(|c| (n, c))).collect();
        // Dropping the driver rolls back what is open and disconnects (`Drop` of odbc/driver.rs).
        self.odbc = None;
        if pending.is_empty() {
            return Ok(());
        }
        let place = format!("not supported: the run ended with {}, which were rolled back, as no page of OpenESQL says what happens to them then", odbc::uncommitted(&pending));
        match decide_at("USQ055", &self.odbc_levels) {
            Ok(Decision::Accept { notice, .. }) => {
                cobaltite_rules::unspecified::note(&notice);
                Ok(())
            }
            decision => Err(refused_at(decision, place)),
        }
    }

    /// EXEC CICS SYNCPOINT is for the database as well.
    pub fn ends_unit(&mut self, rolls_back: bool) {
        self.closes_cursors(if rolls_back { "SYNCPOINT ROLLBACK" } else { "SYNCPOINT" }, rolls_back, None, None, None);
    }

    /// Whether the last statement ended so, for WHENEVER.
    pub fn ended(&self, outcome: SqlOutcome) -> bool {
        self.outcome == Some(outcome)
    }

    /// The same, and why that is not known if it is not.
    pub fn ended_if_known(&self, outcome: SqlOutcome) -> Result<bool, String> {
        let ended = self.ended(outcome);
        let warned = self.cut_by_block.as_ref().or(self.flags_not_known.as_ref()).filter(|_| outcome == SqlOutcome::Warning && self.outcome.is_none());
        match self.unknown.as_ref().or(warned).or(self.odbc_kept.as_ref().filter(|_| ended)) {
            Some(why) => Err(format!("WHENEVER looks at how the last SQL statement ended, which is not known, as it is {why}")),
            None => Ok(ended),
        }
    }
}

thread_local! {
    /// What the run warns of besides the points of behaviour no manual settles, each once.
    static WARNINGS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Tells of `what` at the end of the run, once however often it is given ([`take_warnings`]).
fn warn(what: &'static str) {
    WARNINGS.with(|w| {
        let mut w = w.borrow_mut();
        if !w.contains(&what) {
            w.push(what);
        }
    });
}

/// The warning of SET TRACELEVEL 1 to 6 of OpenESQL, once in a run, with the answers of a description as with a database.
const NO_TRACE: &str = "SET TRACELEVEL of OpenESQL writes no trace file: Cobaltite does not write its traces (dkf1742952517148 of Visual COBOL 12.0)";

/// Whether a statement of OpenESQL is SET TRACELEVEL with a level which writes to a trace file, 1 to 6; 0 and OFF turn the trace
/// off, and DEFAULT takes the level of the directive TRACELEVEL again (SET TRACELEVEL, dkf1742952517148 of Visual COBOL 12.0).
fn asks_for_traces(text: &str) -> bool {
    match &words(text)[..] {
        [set, trace, level] => set == "SET" && trace == "TRACELEVEL" && ["1", "2", "3", "4", "5", "6"].contains(&level.as_str()),
        _ => false,
    }
}

/// The warnings of the SQL statements which this thread executed since this was last called: `run`, and a compiled program,
/// tell them after the program.
pub fn take_warnings() -> Vec<&'static str> {
    WARNINGS.with(|w| std::mem::take(&mut *w.borrow_mut()))
}

/// The answers which were never given, as what of the description was not used. `given` tells
/// how often each was given.
pub fn unused<'a>(description: &'a Description, given: &'a [usize]) -> impl Iterator<Item = String> + 'a {
    description.sql.iter().zip(given).filter(|(_, n)| **n == 0).map(|(a, _)| format!("the answer in line {}", a.line))
}

/// The host variables `uses`, those which get a value back by their `ways` before the others: an answer names what it sets, and of an item
/// which stands for two parameters the one which comes back is meant, with its indicator.
fn given_first<P: Clone>(uses: &[Host<P>], ways: &[HostWay]) -> Vec<Host<P>> {
    let of = |wanted: bool| uses.iter().enumerate().filter(move |(i, _)| ways.get(*i).is_some_and(|w| w.comes_back()) == wanted).map(|(_, h)| h.clone());
    of(true).chain(of(false)).collect()
}

/// See [`Session::called_cursors`].
struct CalledCursor<P> {
    /// With places which stay ([`Memory::lasting`]).
    uses: Vec<Host<P>>,
    /// The way of each.
    ways: Vec<HostWay>,
}

struct Open {
    /// Of the prepared statement, if it is for one.
    text: Option<String>,
    /// The name of that statement.
    statement: Option<String>,
    rows: Rc<[Vec<Cell>]>,
    /// Where it can be. There is more than one if the documents do not agree.
    at: Vec<At>,
    /// The rows of the last rowset.
    size: i64,
    /// All which were fetched.
    fetched: usize,
    /// COMMIT does not close it.
    holds: bool,
    /// For Pro*COBOL: its query is FOR UPDATE, or it is of CURRENT OF, so that COMMIT and
    /// ROLLBACK close it.
    for_update: bool,
    /// It can have been closed by this.
    ended_by: Option<&'static str>,
    /// OpenESQL: `ended_by` closed it for certain, by the options and at its own connection.
    closed: bool,
    /// Pro*COBOL with MODE=ANSI14 and no CLOSE_ON_COMMIT: whether `ended_by` closed it is the point USQ080, which its next
    /// OPEN, FETCH or CLOSE meets (`Executing::commit_settled`).
    unsettled: bool,
    /// Pro*COBOL: its last FETCH ended at a row whose number the host variable cannot hold ([`Executing::after_a_stop`]).
    stopped: bool,
    /// OpenESQL: the result sets after this one, for GET NEXT RESULT SET.
    result_sets: std::collections::VecDeque<Rc<[Vec<Cell>]>>,
    /// The name of the database of Pro*COBOL which it is at, if it is not the default one.
    database: Option<String>,
    /// OpenESQL: the text by which the answer of its OPEN was found, with its AT before it: that of the DECLARE, or of the prepared
    /// statement as it was then. DESCRIBE CURSOR finds the columns of its first result set by it; `None` after GET NEXT RESULT SET.
    query: Option<String>,
    /// OpenESQL: its connection, as [`Session::connection`].
    connection: Option<Option<String>>,
    /// Of a cursor variable with a database: the host variables of its first FETCH which are PIC N,
    /// whose columns that FETCH defined in the national character set (`Database::nationals`),
    /// and those which are of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW, whose
    /// RAW columns it defined as bytes; `None` before it. Of a cursor which a FETCH into a
    /// descriptor asked to give RAW columns as bytes (`ansi_raws` of to_database.rs): the same, with
    /// the items of a RAW type.
    nationals: Option<(Vec<bool>, Vec<bool>)>,
    /// Pro*COBOL: its statement is no query, which OPEN executed (`Executing::executed_by_open`).
    executed: bool,
    /// Pro*COBOL: its statement was prepared again after the OPEN, so its rows are not those of the cursor any more
    /// (`Executing::prepared_again`, `Executing::not_closed`).
    stale: bool,
    /// Pro*COBOL: it was opened with RELEASE_CURSOR=YES, so CLOSE releases its prepared statement (`Executing::releases`).
    releases: bool,
}

/// The rows which a cursor is on, from 1 on. Both are 0 before the first row, and one
/// more than there are rows after the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct At {
    first: i64,
    last: i64,
}

impl At {
    fn row(n: i64) -> At {
        At { first: n, last: n }
    }
}

/// [`FetchFrom`] with the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    Next,
    Prior,
    First,
    Last,
    Current,
    Before,
    After,
    Absolute(i64),
    Relative(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    All,
    /// There are no more rows.
    NotAll,
    /// Not as many as a rowset before this one needs.
    NotAllBefore,
}

/// What a FETCH gets: the first and the last row, which is less if there are none, and
/// where the cursor is then. `size` is that of a rowset.
///
/// As in the description of FETCH in the SQL Reference of Db2 for z/OS. The other
/// precompilers do not tell as much. A FETCH after the end leaves the cursor where it is
/// by the tables there, and puts it after the last row by "Cursor positioning".
fn fetched(at: At, start: Start, size: Option<i64>, total: i64) -> Result<(At, Found, Vec<At>), &'static str> {
    let (before, after) = (At::row(0), At::row(total + 1));
    let none = |to: Vec<At>| Ok((At { first: 1, last: 0 }, Found::NotAll, to));
    let is_off = at.first < 1 || at.first > total;
    let n = size.unwrap_or(1);
    let from = match start {
        Start::Before => return Ok((At { first: 1, last: 0 }, Found::All, vec![before])),
        Start::After => return Ok((At { first: 1, last: 0 }, Found::All, vec![after])),
        Start::Next => {
            // A single row is relative to the first one of a rowset.
            let last = if size.is_some() { at.last } else { at.first };
            if last >= total {
                return none(vec![at, after]);
            }
            last + 1
        }
        Start::Prior => {
            if at.first <= 1 {
                return none(vec![at, before]);
            }
            let first = at.first - n;
            let rows = At { first: first.max(1), last: at.first - 1 };
            return Ok((rows, if first < 1 { Found::NotAllBefore } else { Found::All }, vec![rows]));
        }
        Start::First | Start::Last if total == 0 => return none(vec![at, before, after]),
        Start::First => 1,
        Start::Last => {
            let first = total + 1 - n;
            let rows = At { first: first.max(1), last: total };
            return Ok((rows, if first < 1 { Found::NotAll } else { Found::All }, vec![rows]));
        }
        Start::Current | Start::Relative(0) if is_off => return none(vec![at]),
        Start::Current => at.first,
        Start::Absolute(0) if size.is_some() => return Err("a rowset cannot start at row 0"),
        Start::Absolute(n) if n >= 0 => n,
        Start::Absolute(n) if size.is_some() && total + 1 + n < 1 => return Err("a rowset cannot start before the first row"),
        Start::Absolute(n) => total + 1 + n,
        // The cursor can be before the first or after the last row, and stays there.
        Start::Relative(n) if is_off && (at.first < 1) == (n < 0) => return none(vec![at]),
        Start::Relative(n) => at.first + n,
    };
    match from {
        from if from < 1 => none(vec![before]),
        from if from > total => none(vec![after]),
        from => {
            let last = from + n - 1;
            let rows = At { first: from, last: last.min(total) };
            Ok((rows, if last > total { Found::NotAll } else { Found::All }, vec![rows]))
        }
    }
}

/// The rows which are put into host variables, and how the statement ended.
#[derive(Default)]
struct Result2 {
    rows: Vec<Vec<Cell>>,
    ending: Ending,
    /// For SQLERRD(3), if it tells how many rows there are.
    count: Option<usize>,
    /// For SQLERRD(2), the rows of the result table of a scrollable cursor, or why it is
    /// not known whether Db2 tells them.
    total: Option<Result<i64, String>>,
    /// What DESCRIBE tells.
    columns: Option<Vec<Column>>,
    /// It is what there is for any other statement.
    is_other: bool,
}

/// What comes after `FOR :N`.
/// Whether a text of SQL is a CALL of a routine.
fn is_call(text: &str) -> bool {
    words(text).first().is_some_and(|w| w == "CALL")
}

/// Whether a text gives its host variables values back as a statement of PL/SQL does: a block, or a CALL, for which the same holds
/// (Pro*COBOL Programmer's Guide 10.2, 6-16).
fn gives_back(text: &str) -> bool {
    is_plsql_block(text) || is_call(text)
}

/// Whether two names of AT are the same connection; `None` is the default one.
fn same_connection(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (a, b) => a == b,
    }
}

/// Whether the words of a block of PL/SQL show that it ends the transaction: COMMIT or ROLLBACK, but not FORCE or TO a savepoint, or a
/// text after EXECUTE IMMEDIATE which does it or defines data. It counts wherever it is in the block, reached or not, but not in an
/// autonomous part (`autonomous_parts`). What a stored subprogram or a text in a variable does is not seen.
fn block_ends_transaction(words: &[String]) -> bool {
    let Some(from) = plsql_block_start(words) else { return false };
    let autonomous = autonomous_parts(words, from);
    (from..words.len()).filter(|i| !autonomous.iter().any(|part| part.contains(i))).any(|i| match words[i].as_str() {
        // The name of a field or of a host variable is none.
        "COMMIT" | "ROLLBACK" if i > 0 && matches!(words[i - 1].as_str(), "." | ":") => false,
        "COMMIT" | "ROLLBACK" => !words[i..].iter().take_while(|w| *w != ";").any(|w| w == "FORCE" || w == "TO"),
        "IMMEDIATE" if i > from && words[i - 1] == "EXECUTE" => words.get(i + 1).and_then(|w| w.strip_prefix('\'')).is_some_and(|text| {
            let text = self::words(text.trim_end_matches('\''));
            definition(&text).is_some() || block_ends_transaction(&text) || {
                let first = text.first().map(String::as_str);
                matches!(first, Some("COMMIT" | "ROLLBACK")) && !text.iter().any(|w| ["SAVEPOINT", "TO", "FORCE"].contains(&w.as_str()))
            }
        }),
        _ => false,
    })
}

/// The parts of a block of PL/SQL, whose words start at `from`, which have PRAGMA AUTONOMOUS_TRANSACTION: the block itself, or a
/// subprogram which is declared in it. Their COMMIT and ROLLBACK end only their own transaction, and the one which called them goes on
/// (PL/SQL Language Reference 19, chapter 6, "Autonomous Transactions", Example 6-45). A subprogram declared within such a part belongs
/// to it.
fn autonomous_parts(words: &[String], from: usize) -> Vec<std::ops::Range<usize>> {
    struct Unit {
        start: usize,
        autonomous: bool,
        // How many BEGIN, IF, CASE and LOOP are open; 0 in the declarations.
        depth: usize,
    }
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    let mut parts = Vec::new();
    let mut units: Vec<Unit> = Vec::new();
    let mut i = from;
    while i < words.len() {
        let before = if i > from { word(i - 1) } else { "" };
        // The name of a field, a label or a host variable is no keyword.
        let is_name = matches!(before, "." | ":");
        let starts = i == from || matches!(before, ";" | "DECLARE" | "IS" | "AS" | "BEGIN" | "THEN" | "ELSE" | "LOOP" | ">");
        match (units.last_mut(), word(i)) {
            (_, "DECLARE") if starts => units.push(Unit { start: i, autonomous: false, depth: 0 }),
            (None, "BEGIN") => units.push(Unit { start: i, autonomous: false, depth: 1 }),
            (None, _) => {}
            (Some(unit), "BEGIN") if unit.depth == 0 && starts => unit.depth = 1,
            (Some(unit), "PRAGMA") if unit.depth == 0 && starts => unit.autonomous |= word(i + 1) == "AUTONOMOUS_TRANSACTION",
            (Some(unit), "PROCEDURE" | "FUNCTION") if unit.depth == 0 && starts => {
                // Its heading, up to IS or AS outside of parentheses; one which ends before has its body later.
                let (mut end, mut open) = (i, 0usize);
                while end < words.len() && !(open == 0 && matches!(word(end), "IS" | "AS" | ";")) {
                    match word(end) {
                        "(" => open += 1,
                        ")" => open = open.saturating_sub(1),
                        _ => {}
                    }
                    end += 1;
                }
                if matches!(word(end), "IS" | "AS") {
                    units.push(Unit { start: i, autonomous: false, depth: 0 });
                }
                i = end;
            }
            (Some(unit), "BEGIN" | "IF" | "CASE" | "LOOP") if unit.depth > 0 && !is_name => unit.depth += 1,
            (Some(unit), "END") if unit.depth > 0 && !is_name => {
                if matches!(word(i + 1), "IF" | "CASE" | "LOOP") {
                    i += 1;
                }
                unit.depth -= 1;
                if unit.depth == 0 {
                    if unit.autonomous {
                        parts.push(unit.start..i + 1);
                    }
                    units.pop();
                }
            }
            _ => {}
        }
        i += 1;
    }
    parts
}

/// Whether PREPARE of a text executes it: a data definition statement without place-holders. "SQL data definition
/// statements such as CREATE are executed when they are PREPAREd" (Programmer's Guide to the Oracle Precompilers 1.8, ch. 10;
/// Pro*COBOL Precompiler Programmer's Guide 8.0.3, ch. 11), "executed once the PREPARE is completed" (Pro*COBOL Programmer's
/// Guide 10.2, 9-4). ALTER SESSION and ALTER SYSTEM are none (SQL Language Reference 19, chapter 10): EXECUTE executes them.
fn defines_at_prepare(text: &str) -> bool {
    let w = words(text);
    let is = |i: usize, of: &[&str]| w.get(i).is_some_and(|w| of.contains(&w.as_str()));
    is(0, &DEFINITIONS) && !(is(0, &["ALTER"]) && is(1, &["SESSION", "SYSTEM"])) && database::bound_dynamic(text).is_ok_and(|(_, names)| names.is_empty())
}

/// Whether a statement which ends well processes rows of which the guides of Pro*COBOL do not say whether SQLERRD(3)
/// counts them (USQ119): CALL of a stored subprogram, CREATE of a materialized view AS a query, EXPLAIN PLAN.
fn processes_rows_not_told(text: &str) -> bool {
    matches!(words(text).first().map(String::as_str), Some("CALL" | "EXPLAIN")) || creates_as_query(text, "MATERIALIZED")
}

/// Whether a text is CREATE TABLE ... AS a query, whose rows SQLERRD(3) counts (see `Executing::oracle_count`).
fn creates_table_as_query(text: &str) -> bool {
    creates_as_query(text, "TABLE")
}

/// CREATE of this kind of object, by the first word of the text which names a kind, AS a query.
fn creates_as_query(text: &str, kind: &str) -> bool {
    let w = words(text);
    let object = w.iter().find(|w| matches!(w.as_str(), "TABLE" | "MATERIALIZED" | "VIEW" | "PROCEDURE" | "FUNCTION" | "PACKAGE" | "TRIGGER" | "TYPE" | "INDEX"));
    w.first().is_some_and(|w| w == "CREATE")
        && object.is_some_and(|o| o == kind)
        && w.windows(2).any(|p| p[0] == "AS" && matches!(p[1].as_str(), "SELECT" | "WITH" | "("))
}

/// Whether a text is CREATE or DROP of a stored PROCEDURE, FUNCTION or PACKAGE, which the
/// interpreter of PL/SQL keeps of its session.
fn is_stored_ddl(text: &str) -> bool {
    let w = words(text);
    match w.first().map(String::as_str) {
        Some("CREATE") => {
            let mut i = 1;
            if w.get(i).map(String::as_str) == Some("OR") && w.get(i + 1).map(String::as_str) == Some("REPLACE") {
                i += 2;
            }
            if matches!(w.get(i).map(String::as_str), Some("EDITIONABLE" | "NONEDITIONABLE")) {
                i += 1;
            }
            matches!(w.get(i).map(String::as_str), Some("PROCEDURE" | "FUNCTION" | "PACKAGE"))
        }
        Some("DROP") => {
            let mut i = 1;
            if w.get(i).map(String::as_str) == Some("PUBLIC") {
                i += 1;
            }
            matches!(w.get(i).map(String::as_str), Some("PROCEDURE" | "FUNCTION" | "PACKAGE"))
        }
        _ => false,
    }
}

/// What became of a row for the host variables of INTO ([`Executing::put_row`]).
enum Put {
    /// Each host variable has its value.
    All,
    /// A NULL for a host variable without an indicator: ORA-01405.
    Null,
    /// A number which its host variable cannot hold: the number of the error of Oracle. The host variables before it have
    /// their values, and those after it are as they were.
    TooLarge(i32),
    /// A text which is no number for a numeric host variable: how the statement ends. The item is as it was.
    NoNumber(Box<Ending>),
}

/// What a text of a column is as a number for a numeric host variable of Pro*COBOL.
enum TextNumber {
    Is(Value),
    Not,
    /// It was not measured, and no page tells it.
    Unknown,
}

/// The text of a column of characters as a number: "Oracle automatically converts" it where it "represent[s] a valid number" (Pro*COBOL
/// Programmer's Guide 10.2, 4-31). Which texts are one, the guide shows only by 1234, 65543 and 10F: the others here are those measured
/// with the client of Oracle Database Free 23.26.4 (design/probes/procobol-sqlca/oci-10.txt, "C13 C14 C15", oci-17.txt and oci-18.txt), with
/// blanks, tabs and line feeds around them. `decimal` is the decimal character of the session: "your system might be configured to recognize a comma (,)
/// instead of a period (.)" (4-31), and then a period is none. A character which is not ASCII is in no number, whatever it is: a full-width
/// digit and U+3000 neither. The same in Java (`numberOfText`).
fn number_of_text(text: &str, decimal: char) -> TextNumber {
    let is_of_numbers = |c: char| matches!(c, '0'..='9' | '+' | '-' | 'E' | 'e' | ' ' | '\t' | '\n') || c == decimal;
    // Oracle leaves out a tab and a line feed, and not X'00' and X'0D'. The others were not measured.
    let is_other_control = |c: char| c.is_ascii_control() && !matches!(c, '\0' | '\t' | '\n' | '\r');
    if text.chars().any(|c| !is_of_numbers(c) && !is_other_control(c)) {
        return TextNumber::Not;
    }
    if text.chars().any(is_other_control) {
        return TextNumber::Unknown;
    }
    let t = &*text.trim_matches([' ', '\t', '\n']).replace(decimal, ".");
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (mantissa, exponent) = t.split_once(['E', 'e']).map_or((t, None), |(m, e)| (m, Some(e)));
    // A tab or a line feed inside was not measured; a blank there makes it none.
    if t.contains(['\t', '\n']) {
        return TextNumber::Unknown;
    }
    let unsigned = mantissa.strip_prefix(['+', '-']).unwrap_or(mantissa);
    let (whole, after) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let is_exponent = |e: &str| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && digits(e)
    };
    // As '5-', '1E', '1.2.3', '+-5' and '1 2'.
    if whole.is_empty() && after.is_empty() || !digits(whole) || !digits(after) || !exponent.is_none_or(is_exponent) {
        return TextNumber::Not;
    }
    // One which no NUMBER holds goes into COMP-2 for some numbers, by no rule which is known.
    let value = if database::is_in_range(t) { database::oracle_value(t) } else { None };
    value.map_or(TextNumber::Unknown, TextNumber::Is)
}

/// Refuses `what` for the numeric host variable `name` from a release of Oracle whose error was not measured.
fn measured_release(release: i32, what: String, name: &str, statement: &str) -> Result<(), String> {
    if release >= 23 {
        return Ok(());
    }
    Err(format!(
        "not supported yet: {what} into {name}, which is a number, from Oracle Database {release}: the Pro*COBOL Programmer's Guide 10.2 says that it \
         cannot be converted (4-31), but not which error it is, which is known for Oracle Database 23 only: {statement}"
    ))
}

/// The message of ORA-00932 for a column of the type `column` for the numeric host variable `name`; `None` for a type which may be converted;
/// a refusal for one of which it is not known.
/// The server refuses the statement by the types, so also for a NULL and where there is no row (design/probes/procobol-sqlca/oci-17.txt; for a
/// cursor, whose columns are defined by the FETCH, oci-18.txt).
fn column_of_no_number(release: i32, column: database::ColumnType, name: &str, statement: &str) -> Result<Option<String>, String> {
    let of = match column {
        database::ColumnType::NoNumber(of) => of,
        database::ColumnType::Unknown(of) => {
            return Err(format!(
                "not supported yet: a column of the type {of} into {name}, which is a number: what Oracle gives for it is not known here; TO_NUMBER in the \
                 query makes a text a number: {statement}"
            ));
        }
        database::ColumnType::Text | database::ColumnType::Other => return Ok(None),
    };
    measured_release(release, format!("a column of the type {of}"), name, statement)?;
    Ok(Some(format!("ORA-00932: expression is of data type {of}, which is incompatible with expected data type NUMBER")))
}

/// The text `text` of the column `column` (from 0) of a query for the numeric host variable `name`, see [`Executing::text_as_number`]. The
/// error is that of Oracle Database Free 23.26.4 (design/probes/procobol-sqlca/oci-10.txt), and is refused for an older release, where it
/// is not known.
fn number_of_column(columns: &database::Columns, column: usize, text: &str, name: &str, statement: &str) -> Result<Result<Value, Ending>, String> {
    if columns.types.get(column) != Some(&database::ColumnType::Text) {
        return Err(format!(
            "not supported yet: a column of the type BINARY_FLOAT or BINARY_DOUBLE into {name}, which is a number: by which rule \
             Oracle converts it is not known; TO_NUMBER in the query makes it one: {statement}"
        ));
    }
    // It was asked for where a text of the rows has a character which it can be (`to_database::with_decimal`).
    match number_of_text(text, columns.decimal.unwrap_or('.')) {
        TextNumber::Is(number) => Ok(Ok(number)),
        TextNumber::Not => {
            measured_release(columns.release, format!("the text \"{text}\""), name, statement)?;
            let why = "not supported yet: SQLERRMC after ORA-03400, as the text of ORA-03400 names the external datatype of the host variable, and which \
                       name each has in it was measured for the client only (design/probes/procobol-sqlca/oci-17.txt)";
            Ok(Err(Ending { code: -3400, state: Some(database::state_of_ora(3400).into()), message_not_known: Some(why.into()), ..Ending::default() }))
        }
        TextNumber::Unknown => Err(format!(
            "not supported yet: the text \"{text}\" into {name}, which is a number: the Pro*COBOL Programmer's Guide 10.2 does not tell what \
             becomes of one beyond the range of a NUMBER, or with such a control character (4-31), and by which rule Oracle converts it is not known: {statement}"
        )),
    }
}

/// How a statement ends whose host variable cannot hold a number, with the error `code` of Oracle, whose text is the same in the Error
/// Messages manuals of 8.0.5 to 21 (8.1.5 to 9.2 print it without the colon) and in Oracle Database Free 23.26.4.
fn too_large(code: i32) -> Ending {
    let text = match code {
        1426 => "numeric overflow",
        1455 => "converting column overflows integer datatype",
        1457 => "converting column overflows decimal datatype",
        24353 => "user buffer too small to accommodate COBOL display type",
        24355 => "attempt to store a negative number in an Unsigned Display type.",
        _ => unreachable!("no error of a number"),
    };
    Ending { code: -code, state: Some(database::state_of_ora(code).into()), message: Some(format!("ORA-{code:05}: {text}")), ..Ending::default() }
}

/// Pro*COBOL: whether the client of Oracle rounds a NUMBER for an item of this kind, and does not cut it. It does for a DISPLAY item with
/// its sign in a digit (OVERPUNCH, 154 and 172), after the digits (DISPLAY TRAILING, 152) or without one (UNSIGNED DISPLAY, 153), and not
/// for one with its sign before the digits (DISPLAY, 91), by the datatypes of Table 4-6 of the Pro*COBOL Programmer's Guide 10.2 (4-12).
/// The guides do not say it: measured with the client of Oracle Database Free 23.26.4 (design/probes/procobol-sqlca/oci-13.txt).
fn rounds_decimals(k: &Number) -> bool {
    matches!(k.repr, Repr::Zoned(place) if !(k.signed && place == SignPlace::Leading))
}

/// Pro*COBOL: a NUMBER for a numeric host variable without the digits after the point which it has
/// no room for. An INTEGER, which COMP and COMP-5 are, gets the digits after the point "truncated",
/// and a DECIMAL, which COMP-3 is, is "truncated to the declared length" when "significant digits are
/// lost during data conversion" (Pro*COBOL Programmer's Guide 10.2 and 12.2, 4-5; Table 4-6 on 4-12
/// for the COBOL types). The page of DISPLAY says nothing of it: the client of Oracle Database Free 23.26.4 cuts for the one with its sign
/// before the digits (design/probes/procobol-sqlca/oci-4.txt), and rounds for the others ([`rounds_decimals`]), half away from zero. A
/// number below one unit of the last place becomes 0 there, but from 0.9995 units, which make 1 (oci-13.txt). Digits before the
/// point which do not fit stay an error of Oracle, see [`Executing::put_row`].
fn without_decimals(n: Decimal, k: &Number) -> Decimal {
    if k.scale < 0 || n.scale <= k.scale {
        return n;
    }
    if rounds_decimals(k) {
        let Some(rounded) = decimal_at_scale(n, k.scale) else { return n };
        // It takes three digits after the unit, and rounds there.
        let is_one = || decimal_at_scale(n, k.scale + 3).is_some_and(|n| n.value.abs() >= 1000);
        return if rounded.value.abs() == 1 && !is_one() { Decimal::new(0, k.scale) } else { rounded };
    }
    let text = written(n);
    let (whole, after) = text.split_once('.').unwrap_or((&text, ""));
    Decimal::parse(&format!("{whole}.{}", &after[..(k.scale as usize).min(after.len())])).unwrap_or(n)
}

/// Whether an external datatype is one of numbers as COBOL has them, INTEGER, DECIMAL and DISPLAY with their variants (Pro*COBOL
/// Programmer's Guide 10.2, Table 4-2 on 4-3).
fn is_number_type(kind: ExternalType) -> bool {
    use ExternalType::{Decimal, Display, DisplayTrailing, Integer, OverpunchLeading, OverpunchTrailing, Unsigned, UnsignedDisplay};
    matches!(kind, Integer | Unsigned | Decimal | Display | DisplayTrailing | OverpunchLeading | OverpunchTrailing | UnsignedDisplay)
}

/// How many digits the number of a text has, without the zeros before the first and after the last of them.
fn digits_of(number: &str) -> usize {
    let digits: String = number.chars().filter(char::is_ascii_digit).collect();
    digits.trim_matches('0').len()
}

/// What [`Executing::ansi_lengths`] finds.
struct AnsiLengths {
    /// Whether the item has a RAW type.
    is_raw: bool,
    /// The value cut to the LENGTH of the item, and its characters before, for one counted in characters.
    national: Option<(Value, usize)>,
    /// The length of the value, for one which has a length.
    text: Option<usize>,
    /// RETURNED_LENGTH, where it is told.
    returned: Option<i64>,
}

/// Whether a statement with INTO is an INSERT, UPDATE or DELETE with RETURNING, perhaps after `FOR :n`, and no query: the three are
/// reserved words of Oracle, so that no column of a SELECT has such a name.
fn changes_rows(text: &str) -> bool {
    text.split_whitespace().take(3).any(|w| ["INSERT", "UPDATE", "DELETE"].iter().any(|d| w.eq_ignore_ascii_case(d)))
}

/// A number as Oracle gave it, for the messages about it, and nothing for any other value.
fn shown_number(value: &Value) -> String {
    match value {
        Value::Long(n) => n.text.clone(),
        Value::Number(n) => {
            let text = written(*n);
            if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
        }
        _ => String::new(),
    }
}

/// Why a NUMBER of 39 or 40 digits ([`Value::Long`]) does not go into a host variable of this kind yet, which needs all its digits and
/// not the first 38; `None` for one which takes the number cut, and for one which takes no number.
fn long_not_yet(kind: &Kind, external: Option<ExternalType>) -> Option<String> {
    let floating = "which is hexadecimal floating point and is made from all its digits (Pro*COBOL Programmer's Guide 10.2, 4-5)";
    let characters = "which gets it as characters (Pro*COBOL Programmer's Guide 10.2, 4-8)";
    match (external, kind) {
        // The binary one is made from the first 9 of its digits of base 100 ([`cobaltite_runtime::as_oracle`]).
        (Some(ExternalType::Float) | None, Kind::Floating(f)) if f.is_hexadecimal() => Some(floating.into()),
        (Some(e @ (ExternalType::Number | ExternalType::Varnum)), _) => {
            Some(format!("which is {} and gets its digits of base 100 (Pro*COBOL Programmer's Guide 8.0.5, 4-13, 4-19)", e.name()))
        }
        (Some(e), _) if e.is_text() => Some(characters.into()),
        (None, Kind::Text | Kind::RightText) => Some(characters.into()),
        _ => None,
    }
}

/// Pro*COBOL: the characters of a NUMBER for a character host variable with room for `room` of
/// them. "The length of the character host variable determines precision. If the host variable is
/// too short for the number, scientific notation is used. For example, if you select the column
/// value 123456789 into a host variable of length 6, Oracle returns the value 1.2E08" (Programmer's
/// Guide 12.2, 4-8; the same in the Precompilers 1.8 guide and the guides of 8.0.5 to 26); it is
/// then blank-padded, as any value on output (4-8). So a number whose digits fit is written with
/// them, and one which does not as the example is, d.d...Edd, with as many digits as there is room
/// for. A number between -1 and 1 has no 0 before its point, .5 and -.5 (measured with the client of Oracle Database Free 23.26.4,
/// design/probes/procobol-sqlca/oci-4.txt; the guides do not say it). What else the guides do not show is refused: whether the digits
/// left out are rounded or cut where that makes a difference, an exponent of three digits, and a host variable too short for the form
/// of the example.
fn number_as_characters(n: Decimal, room: usize) -> Result<String, String> {
    let mut text = written(n);
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    let sign = usize::from(n.is_negative());
    if text[sign..].starts_with("0.") {
        text.remove(sign);
    }
    let magnitude = &text[sign..];
    if text.len() <= room {
        return Ok(text);
    }
    let whole = magnitude.split('.').next().unwrap_or_default().len();
    if whole + sign <= room {
        return Err("the guides tell that the length decides the precision, but not whether the digits after the point which do not fit are rounded or cut".into());
    }
    let exponent = whole - 1;
    if exponent > 99 {
        return Err("the guides do not show an exponent of three digits".into());
    }
    let Some(after) = room.checked_sub(sign + 5).filter(|&a| a >= 1) else {
        return Err("it is too short even for the form of the example, d.dEdd, and the guides do not show a shorter one".into());
    };
    let digits: Vec<u8> = magnitude.bytes().filter(u8::is_ascii_digit).collect();
    if digits.get(1 + after).is_some_and(|&d| d >= b'5') {
        return Err("the guides do not show whether the digits left out are rounded or cut".into());
    }
    let mut mantissa: String = digits.iter().skip(1).take(after).map(|&d| d as char).collect();
    while mantissa.len() < after {
        mantissa.push('0');
    }
    Ok(format!("{}{}.{mantissa}E{exponent:02}", if sign == 1 { "-" } else { "" }, digits[0] as char))
}

/// A number in the internal format of Oracle, which the external types NUMBER and VARNUM have:
/// an exponent byte, whose high-order bit is set for positive numbers, with the base-100
/// exponent in the low-order 7 bits with an offset of 65, then up to 20 base-100 digits, each
/// plus 1, or for negative numbers taken from 101 and then 102 unless there are 20 (Pro*COBOL
/// Programmer's Guide 8.0.5, 4-13; the examples of Table 4-13 of 10.2). Zero is the byte 128.
fn oracle_number_bytes(n: Decimal) -> Result<Vec<u8>, String> {
    if n.is_zero() {
        return Ok(vec![128]);
    }
    let magnitude = n.value.unsigned_abs().to_string();
    // Where the decimal point is, from the left of the digits.
    let mut point = magnitude.len() as i64 - n.scale as i64;
    let mut digits = magnitude.into_bytes();
    if point.rem_euclid(2) == 1 {
        digits.insert(0, b'0');
        point += 1;
    }
    if digits.len() % 2 == 1 {
        digits.push(b'0');
    }
    let mut pairs: Vec<u8> = digits.chunks(2).map(|p| (p[0] - b'0') * 10 + (p[1] - b'0')).collect();
    let mut exponent = point / 2 - 1;
    while pairs.first() == Some(&0) {
        pairs.remove(0);
        exponent -= 1;
    }
    while pairs.last() == Some(&0) {
        pairs.pop();
    }
    if pairs.len() > 20 {
        return Err(format!("{} has more digits than the 20 base-100 digits of a NUMBER of Oracle", written(n)));
    }
    if !(-65..=62).contains(&exponent) {
        return Err(format!("{} is out of the range of a NUMBER of Oracle", written(n)));
    }
    let mut out = Vec::with_capacity(pairs.len() + 2);
    if n.is_negative() {
        out.push((62 - exponent) as u8);
        out.extend(pairs.iter().map(|d| 101 - d));
        if pairs.len() < 20 {
            out.push(102);
        }
    } else {
        out.push((193 + exponent) as u8);
        out.extend(pairs.iter().map(|d| d + 1));
    }
    Ok(out)
}

/// The number of the bytes of the internal format of Oracle, of [`oracle_number_bytes`].
fn oracle_number_of(bytes: &[u8]) -> Result<Decimal, String> {
    let shown = || bytes.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ");
    let Some((&first, rest)) = bytes.split_first() else { return Err("there are no bytes of a NUMBER of Oracle".into()) };
    if first == 128 {
        return Ok(Decimal::new(0, 0));
    }
    let negative = first & 0x80 == 0;
    let (exponent, digits): (i64, Vec<u8>) = if negative {
        let end = rest.iter().position(|&b| b == 102).unwrap_or(rest.len());
        let digits = rest[..end].iter().map(|&b| if (2..=101).contains(&b) { Some(101 - b) } else { None }).collect::<Option<Vec<_>>>();
        (62 - first as i64, digits.ok_or_else(|| format!("the bytes {} are not a NUMBER of Oracle", shown()))?)
    } else {
        let digits = rest.iter().map(|&b| if (1..=100).contains(&b) { Some(b - 1) } else { None }).collect::<Option<Vec<_>>>();
        (first as i64 - 193, digits.ok_or_else(|| format!("the bytes {} are not a NUMBER of Oracle", shown()))?)
    };
    if digits.is_empty() || digits.len() > 20 {
        return Err(format!("the bytes {} are not a NUMBER of Oracle", shown()));
    }
    // The digits are a whole number, times 100 to the power of the exponent less their count less one.
    let too_large = || format!("the NUMBER of Oracle of the bytes {} is too large", shown());
    let mut value: i128 = 0;
    for &d in &digits {
        value = value.checked_mul(100).and_then(|v| v.checked_add(d as i128)).ok_or_else(too_large)?;
    }
    let mut scale = 2 * (digits.len() as i64 - 1 - exponent);
    while scale < 0 {
        value = value.checked_mul(10).ok_or_else(too_large)?;
        scale += 1;
    }
    let mut n = Decimal::new(if negative { -value } else { value }, scale as i32);
    while n.scale > 0 && n.value % 10 == 0 {
        n = Decimal::new(n.value / 10, n.scale - 1);
    }
    Ok(n)
}

/// A date in the 7 bytes of the DATE of Oracle: century and year in excess-100 notation, month,
/// day, and hour, minute and second in excess-1 notation (Pro*COBOL Programmer's Guide 10.2,
/// Table 4-3 on 4-4). The text is `YYYY-MM-DD`, with ` HH:MI:SS` after it or not; a year before
/// the Common Era is negative.
fn oracle_date_bytes(text: &str) -> Result<[u8; 7], String> {
    let bad = || format!("{text:?} is not a date, which is YYYY-MM-DD or YYYY-MM-DD HH:MI:SS");
    let (date, time) = text.trim().split_once(' ').unwrap_or((text.trim(), "00:00:00"));
    let (negative, date) = match date.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, date),
    };
    let numbers = |t: &str, n: usize| -> Option<Vec<i64>> {
        let parts: Vec<i64> = t.split(|c| c == '-' || c == ':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
        (parts.len() == n).then_some(parts)
    };
    let (Some(d), Some(t)) = (numbers(date, 3), numbers(time.trim(), 3)) else { return Err(bad()) };
    let year = if negative { -d[0] } else { d[0] };
    let fits = (-4712..=9999).contains(&year) && year != 0 && (1..=12).contains(&d[1]) && (1..=31).contains(&d[2]);
    if !fits || !(0..24).contains(&t[0]) || !(0..60).contains(&t[1]) || !(0..60).contains(&t[2]) {
        return Err(bad());
    }
    // "Dates before the Common Era (B.C.E.) are less than 100. ... For [January 1, 4712 B.C.E.],
    // the century byte is 53 and the year byte is 88."
    let (century, year) = if year < 0 { (100 - year.abs() / 100, 100 - year.abs() % 100) } else { (100 + year / 100, 100 + year % 100) };
    Ok([century as u8, year as u8, d[1] as u8, d[2] as u8, (t[0] + 1) as u8, (t[1] + 1) as u8, (t[2] + 1) as u8])
}

/// The text of the 7 bytes of a DATE of Oracle, of [`oracle_date_bytes`].
fn oracle_date_of(bytes: &[u8]) -> Result<String, String> {
    let shown = || bytes.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ");
    let [c, y, month, day, hour, minute, second] = bytes else { return Err(format!("a DATE of Oracle has 7 bytes, not {}", bytes.len())) };
    let year = if *c < 100 { -((100 - *c as i64) * 100 + (100 - *y as i64)) } else { (*c as i64 - 100) * 100 + (*y as i64 - 100) };
    let fits = (-4712..=9999).contains(&year) && year != 0 && (1..=12).contains(month) && (1..=31).contains(day);
    if !fits || !(1..=24).contains(hour) || !(1..=60).contains(minute) || !(1..=60).contains(second) {
        return Err(format!("the bytes {} are not a DATE of Oracle", shown()));
    }
    let sign = if year < 0 { "-" } else { "" };
    Ok(format!("{sign}{:04}-{month:02}-{day:02} {:02}:{:02}:{:02}", year.abs(), hour - 1, minute - 1, second - 1))
}

/// The external datatype of a buffer of Oracle dynamic SQL Method 4 whose code is in SELDVTYP or
/// BNDDVTYP, other than the characters and INTEGER, with the kind of its `len` bytes. Their
/// formats are those of EXEC SQL VAR: "For more information about the datatypes and their
/// formats, see 'The Oracle Database 10g Datatypes'" (Table 11-2 on 11-12), and the length field
/// of VARCHAR and the like is in the buffer (its note 2).
/// `format`: the precision and scale of the conversion format string in SELDFMT or BNDDFMT, which
/// is only for packed decimals (11-7, 11-8).
/// `is_little`: the length field of VARCHAR (9), VARRAW (15), LONG VARCHAR (94) and LONG VARRAW
/// (95) is in the order of the bytes of the machine, see `OracleSqlda::is_little`.
/// `binary_floats`: FLOAT (4) is COMP-1 or COMP-2 of the program, "the length of COMP-1 numbers
/// on your system" (11-14): binary, or hexadecimal with the rules of IBM.
fn method4_type(code: u16, len: usize, field: &str, format: Option<(u32, i32)>, is_little: bool, binary_floats: bool) -> Result<(External, Kind), String> {
    let text = |kind| Ok((External { kind, length: None, precision: None, scale: None, conv_buffer: None, little_prefix: is_little }, Kind::Text));
    match code {
        7 => {
            let Some((precision, scale)) = format else {
                return Err(format!("not supported: the external datatype 7 (DECIMAL) in {field} without a conversion format string, which gives its precision and scale (Pro*COBOL Programmer's Guide 11-7, 11-8)"));
            };
            if !(0..=precision as i32).contains(&scale) || !(1..=38).contains(&precision) {
                return Err(format!("not supported: the format {precision:02}.{scale:+03} of {field}, which is no PIC S9(n)V9(m) COMP-3 (Pro*COBOL Programmer's Guide 11-7, 11-12)"));
            }
            if len != precision as usize / 2 + 1 {
                return Err(format!("{field}: a packed decimal of {precision} digits has {} bytes, not {len}", precision / 2 + 1));
            }
            let number = Number { repr: Repr::Packed, digits: precision, scale, signed: true, signs: Signs::Ascii };
            Ok((External { kind: ExternalType::Decimal, length: None, precision: Some(precision as i64), scale: Some(scale as i64), conv_buffer: None, little_prefix: false }, Kind::Number(number)))
        }
        2 => text(ExternalType::Number),
        6 => text(ExternalType::Varnum),
        9 => text(ExternalType::Varchar),
        11 => text(ExternalType::Rowid),
        12 => text(ExternalType::Date),
        15 => text(ExternalType::Varraw),
        23 => text(ExternalType::Raw),
        24 => text(ExternalType::LongRaw),
        94 => text(ExternalType::LongVarchar),
        95 => text(ExternalType::LongVarraw),
        4 => {
            let floating = match len {
                4 if binary_floats => Floating::Short,
                8 if binary_floats => Floating::Long,
                4 => Floating::HexadecimalShort,
                8 => Floating::HexadecimalLong,
                _ => return Err(format!("not supported: {field} is {len} for the external datatype 4 (FLOAT), which is COMP-1 or COMP-2: 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)")),
            };
            Ok((External { kind: ExternalType::Float, length: None, precision: None, scale: None, conv_buffer: None, little_prefix: false }, Kind::Floating(floating)))
        }
        5 | 97 => Err(format!("not supported: the external datatype {code} in {field}, which is \"for use in an EXEC SQL VAR statement only\" (Pro*COBOL Programmer's Guide, Table 11-2 on 11-12)")),
        68 => Err(format!("not supported: the external datatype 68 (UNSIGNED) in {field}, which Table 11-2 on 11-12 has as \"not supported\"")),
        91 => Err(format!("not supported: the external datatype 91 (DISPLAY) in {field}: its scale is not in the SQLDA of Method 4, whose conversion format strings are only for packed decimals (Pro*COBOL Programmer's Guide 11-7, 11-12)")),
        _ => Err(format!("not supported: the external datatype {code} in {field} (Pro*COBOL Programmer's Guide, Table 11-2 on 11-12)")),
    }
}

/// Whether the TYPE `c` of an item of an ANSI descriptor is VARRAW (15), RAW (23), LONG RAW (24)
/// or LONG VARRAW (95), whose data are the bytes of a RAW (Pro*COBOL Programmer's Guide 10.2,
/// Table 4-9 on 4-31): their Oracle codes (Table 11-2 on 11-12), and their negatives with
/// TYPE_CODE=ANSI, which has no ANSI code for them (Table 10-1 on 10-3).
fn is_raw_type(o: OracleOptions, c: i32) -> bool {
    let code = if o.type_code_ansi { -c } else { c };
    matches!(code, 15 | 23 | 24 | 95)
}

/// The start of a text with at most `size` bytes, cut at a character.
fn prefix_bytes(text: &str, size: usize) -> &str {
    let mut end = text.len().min(size);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The SQL function code of a statement, of Table 8-8 of the Pro*COBOL Programmer's Guide 10.2
/// and Table A-1 of the Oracle Call Interface Programmer's Guide. `0` if there is none, as the
/// manual says for CONNECT, COMMIT, FETCH, ROLLBACK and RELEASE.
fn sql_function_code(text: &str) -> i32 {
    let w = words(text);
    let at = |i: usize| w.get(i).map(String::as_str).unwrap_or_default();
    let word = |i: usize| {
        let mut i = i;
        while matches!(at(i), "OR" | "REPLACE" | "PUBLIC" | "UNIQUE" | "GLOBAL" | "TEMPORARY" | "LOCAL") && at(i + 1) != "" {
            i += 1;
        }
        at(i)
    };
    match at(0) {
        "SELECT" | "WITH" => 4,
        "INSERT" => 3,
        "UPDATE" => 5,
        "DELETE" => 9,
        "COMMIT" | "ROLLBACK" | "CONNECT" | "FETCH" | "RELEASE" => 0,
        "SAVEPOINT" => 56,
        "GRANT" => 28,
        "REVOKE" => 29,
        "COMMENT" => 38,
        "AUDIT" => 39,
        "NOAUDIT" => 40,
        "RENAME" => 37,
        "LOCK" => 35,
        "EXPLAIN" => 27,
        "ANALYZE" => match at(1) {
            "TABLE" => 62,
            "INDEX" => 63,
            "CLUSTER" => 64,
            _ => 0,
        },
        "TRUNCATE" => match at(1) {
            "CLUSTER" => 86,
            _ => 85,
        },
        "SET" => match at(1) {
            "ROLE" => 2,
            "TRANSACTION" => 33,
            "CONSTRAINTS" => 90,
            _ => 0,
        },
        "EXECUTE" => 34,
        "BEGIN" | "DECLARE" | "CALL" => 34,
        "CREATE" => match word(1) {
            "TABLE" => 1,
            "CLUSTER" => 18,
            "VIEW" => 10,
            "ROLE" => 12,
            "SEQUENCE" => 13,
            "SCHEMA" => 17,
            "USER" => 19,
            "INDEX" => 20,
            "PROCEDURE" => 24,
            "SYNONYM" => 30,
            "DATABASE" => 44,
            "TABLESPACE" => 49,
            "TRIGGER" => 59,
            "PROFILE" => 65,
            "TYPE" => {
                let i = [1, 2, 3].into_iter().find(|&i| at(i) == "TYPE").unwrap_or(1);
                if at(i + 1) == "BODY" { 81 } else { 77 }
            }
            "FUNCTION" => 91,
            "PACKAGE" => {
                let i = [1, 2, 3].into_iter().find(|&i| at(i) == "PACKAGE").unwrap_or(1);
                if at(i + 1) == "BODY" { 97 } else { 94 }
            }
            "LIBRARY" => 84,
            "BITMAPFILE" => 87,
            "DIRECTORY" => 157,
            "JAVA" => 160,
            "OPERATOR" => 163,
            "INDEXTYPE" => 164,
            "SUMMARY" => 171,
            "DIMENSION" => 174,
            "CONTEXT" => 177,
            "OUTLINE" => 180,
            _ => 0,
        },
        "ALTER" => match at(1) {
            "SEQUENCE" => 14,
            "PROCEDURE" => 25,
            "TABLE" => 26,
            "INDEX" => 41,
            "DATABASE" => 45,
            "TABLESPACE" => 50,
            "SESSION" => 52,
            "USER" => 53,
            "TRACING" => 58,
            "TRIGGER" => 60,
            "PROFILE" => 67,
            "ROLE" => 79,
            "TYPE" => {
                let i = [1, 2].into_iter().find(|&i| at(i) == "TYPE").unwrap_or(1);
                if at(i + 1) == "BODY" { 82 } else { 80 }
            }
            "VIEW" => 88,
            "FUNCTION" => 92,
            "PACKAGE" => {
                let i = [1, 2].into_iter().find(|&i| at(i) == "PACKAGE").unwrap_or(1);
                if at(i + 1) == "BODY" { 98 } else { 95 }
            }
            "JAVA" => 161,
            "INDEXTYPE" => 166,
            "SUMMARY" => 172,
            "DIMENSION" => 175,
            "OPERATOR" => 183,
            "OUTLINE" => 179,
            _ => 0,
        },
        "DROP" => match word(1) {
            "ROLE" => 6,
            "VIEW" => 7,
            "TABLE" => 8,
            "USER" => 11,
            "SEQUENCE" => 16,
            "INDEX" => 21,
            "CLUSTER" => 22,
            "PROCEDURE" => 68,
            "PROFILE" => 66,
            "SYNONYM" => 31,
            "DATABASE" => 43,
            "TABLESPACE" => 51,
            "TRIGGER" => 61,
            "TYPE" => {
                let i = [1, 2, 3].into_iter().find(|&i| at(i) == "TYPE").unwrap_or(1);
                if at(i + 1) == "BODY" { 83 } else { 78 }
            }
            "FUNCTION" => 93,
            "PACKAGE" => {
                let i = [1, 2, 3].into_iter().find(|&i| at(i) == "PACKAGE").unwrap_or(1);
                if at(i + 1) == "BODY" { 99 } else { 96 }
            }
            "LIBRARY" => 84,
            "BITMAPFILE" => 89,
            "DIRECTORY" => 158,
            "JAVA" => 162,
            "INDEXTYPE" => 165,
            "OPERATOR" => 167,
            "SUMMARY" => 173,
            "DIMENSION" => 176,
            "CONTEXT" => 178,
            "OUTLINE" => 181,
            _ => 0,
        },
        _ => 0,
    }
}

/// `n` with this scale, rounded to the nearest (half away from zero), as the scale of DECIMAL
/// and DISPLAY in EXEC SQL VAR means (Pro*COBOL Programmer's Guide 10.2, 4-34).
fn decimal_at_scale(n: Decimal, scale: i32) -> Option<Decimal> {
    if scale >= n.scale {
        let f = 10i128.checked_pow((scale - n.scale) as u32)?;
        Some(Decimal::new(n.value.checked_mul(f)?, scale))
    } else {
        // Beyond the 38 digits of a number nothing is left of it, not even to round.
        let Some(f) = 10i128.checked_pow((n.scale - scale) as u32) else { return Some(Decimal::new(0, scale)) };
        let half = f / 2;
        let value = if n.value >= 0 { (n.value + half) / f } else { (n.value - half) / f };
        Some(Decimal::new(value, scale))
    }
}

/// The signed number in the length field of VARCHAR, VARRAW, LONG VARCHAR or LONG VARRAW, in
/// the order of the bytes of the machine: the high-order byte first, or the lowest first if
/// `little`, on a little-endian machine (see `External::little_prefix`).
fn signed_prefix(bytes: &[u8], little: bool) -> i64 {
    let mut n = 0i64;
    let mut take = |b: u8| n = (n << 8) | i64::from(b);
    if little {
        bytes.iter().rev().for_each(|&b| take(b));
    } else {
        bytes.iter().for_each(|&b| take(b));
    }
    let bits = bytes.len() * 8;
    if bits < 64 && n & (1i64 << (bits - 1)) != 0 {
        n -= 1i64 << bits;
    }
    n
}

fn write_prefix(n: i64, bytes: &mut [u8], little: bool) {
    let mut n = n;
    let mut put = |b: &mut u8| {
        *b = n as u8;
        n >>= 8;
    };
    if little {
        bytes.iter_mut().for_each(&mut put);
    } else {
        bytes.iter_mut().rev().for_each(&mut put);
    }
}

/// A statement of OpenESQL which makes, chooses or ends a connection (CONNECT, SET CONNECTION, DISCONNECT of
/// Visual COBOL 11.0): the name of the connection, upper case, `None` within for the one without a name, and
/// `None` for one named by a host variable.
enum Change {
    Connect(Option<Option<String>>),
    /// CONNECT without AS but with AT, which names the connection there (`Executing::at`) and does not make it
    /// the current one.
    ConnectAt,
    Set(Option<Option<String>>),
    Disconnect(Disconnected),
}

enum Disconnected {
    Current,
    All,
    Named(Option<String>),
    Host,
}

/// The name of a connection as AT, AS and SET CONNECTION have it, which may be in quotes.
fn connection_name(name: &str) -> String {
    name.trim().trim_matches(|c| c == '\'' || c == '"').trim().to_uppercase()
}

fn connection_change(w: &[String]) -> Option<Change> {
    let named = |i: usize| match w.get(i).map(String::as_str) {
        Some(":") => None,
        Some("DEFAULT") | None => Some(None),
        Some(name) => Some(Some(connection_name(name))),
    };
    let disconnect = |i: usize| match w.get(i).map(String::as_str) {
        None | Some("CURRENT") => Disconnected::Current,
        Some("ALL") => Disconnected::All,
        _ => match named(i) {
            Some(key) => Disconnected::Named(key),
            None => Disconnected::Host,
        },
    };
    match w.first().map(String::as_str) {
        // CONNECT RESET ends the current connection, or the one which it names, or all (CONNECT).
        Some("CONNECT") if w.get(1).is_some_and(|x| x == "RESET") => Some(Change::Disconnect(disconnect(2))),
        Some("CONNECT") => Some(match w.iter().position(|x| x == "AS") {
            Some(i) => Change::Connect(named(i + 1)),
            None if w.iter().any(|x| x == "AT") => Change::ConnectAt,
            None => Change::Connect(Some(None)),
        }),
        Some("SET") if w.get(1).is_some_and(|x| x == "CONNECTION") => Some(Change::Set(named(2))),
        Some("DISCONNECT") => Some(Change::Disconnect(disconnect(1))),
        _ => None,
    }
}

/// How many rows one execution of an INSERT adds: one for each parenthesis after VALUES, or after SET, which has one row without them
/// (insert_values_clause and insert_set_clause of INSERT, SQL Language Reference 23ai, chapter 18). `None` for one with a query.
fn rows_of_insert(words: &[String]) -> Option<usize> {
    if words.first().is_none_or(|w| w != "INSERT") || words.iter().any(|w| w == "SELECT") {
        return None;
    }
    let mut depth = 0;
    let change = |w: &str| match w {
        "(" => 1,
        ")" => -1,
        _ => 0,
    };
    let clause = words.iter().enumerate().position(|(i, w)| {
        depth += change(w);
        depth == 0 && (w == "VALUES" || w == "SET") && words[i - 1] != ":"
    })?;
    let mut rows = 0;
    let mut rest = &words[clause + 1..];
    while rest.first().is_some_and(|w| w == "(") {
        let mut depth = 0;
        let end = rest.iter().position(|w| {
            depth += change(w);
            depth == 0
        });
        rows += 1;
        rest = match end {
            Some(end) if rest.get(end + 1).is_some_and(|w| w == ",") => &rest[end + 2..],
            _ => break,
        };
    }
    Some(rows.max(1))
}

fn without_count(words: &[String]) -> &[String] {
    const STARTS: [&str; 6] = ["INSERT", "UPDATE", "DELETE", "FETCH", "EXECUTE", "OPEN"];
    if !words.first().is_some_and(|w| w == "FOR") {
        return words;
    }
    // The name of the host variable can have such a word in it.
    let joins = |i: usize| words.get(i).is_some_and(|w| w == "-" || w == ":");
    let start = (2..words.len()).find(|&i| STARTS.contains(&words[i].as_str()) && !joins(i - 1) && !joins(i + 1));
    start.map_or(words, |i| &words[i..])
}

/// Whether this is what an answer is for.
fn is_value(wanted: &Cell, value: &Option<String>) -> bool {
    match (wanted, value) {
        (Cell::Null, value) => value.is_none(),
        (Cell::Value(_), None) => false,
        (Cell::Value(Value::Number(n)), Some(v)) => Decimal::parse(v.trim()).is_some_and(|v| v.compare(*n).is_eq()),
        (Cell::Value(Value::Text(t)), Some(v)) => t.trim_end_matches(' ') == v.trim_end_matches(' '),
        // `{ hex = "..." }`, for RAW: the same bytes.
        (Cell::Value(Value::Bytes(b)), Some(v)) => raw_text(b) == *v,
        (Cell::Value(Value::Chars(_) | Value::Long(_)), _) => unreachable!("there are none in what an answer is for"),
        (Cell::Datetime(d), Some(v)) => d.iso() == v.trim_end_matches(' '),
        (Cell::Datetime(_), None) => false,
        // The database takes a text of Table 2-6 or a number for a BOOLEAN (SQL Language Reference 23,
        // Boolean Data Type).
        (Cell::Boolean(b), Some(v)) => boolean_of(v) == Some(*b),
        (Cell::Boolean(_), None) => false,
    }
}

/// The bytes of a RAW host variable as the answers of a description compare them (Pro*COBOL Programmer's
/// Guide 10.2, 4-6: RAW is "binary data", sent as it is): the text whose bytes in UTF-8 they are, else each
/// byte B as U+100000 + B, of the private use plane 16, which no text of the answers has
/// ([`private_planes_in_answers`]). So bytes such as X'0102ABFF' are a value of their own, equal only to
/// `{ hex = "0102ABFF" }`, not U+FFFD, which other bytes would be too.
pub(crate) fn raw_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|&b| char::from_u32(0x100000 + u32::from(b)).expect("a character of plane 16")).collect(),
    }
}

/// `bytes` of a host variable of characters without the blanks at their end, which Pro*COBOL takes
/// away from what it sends as VARCHAR2, a `PIC X` with PICX=VARCHAR2 (Pro*COBOL Programmer's Guide
/// 10.2, 4-23, 14-25): from the bytes, before the database converts them, so before Cobaltite reads
/// their characters. So a first byte of JA16SJIS before the blanks is at the end of what is sent,
/// where Oracle drops it (X'82A08220' is あ, `sjis_lead_without_trail` of nls.rs, T0342). The blank is
/// X'20' in each character set of NLS_LANG which Cobaltite takes, which are all ASCII at X'20' and have
/// no code of more bytes with it (EBCDIC ones are refused, `nls::Charset::of`).
fn without_blanks(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1)]
}

/// A value as a message shows it: the bytes of [`raw_text`] as X'..', others as they are.
fn shown_raw(value: &str) -> String {
    let is_byte = |c: char| (0x100000..=0x1000FF).contains(&u32::from(c));
    if value.is_empty() || !value.chars().all(is_byte) {
        return value.to_string();
    }
    format!("X'{}'", value.chars().map(|c| format!("{:02X}", u32::from(c) - 0x100000)).collect::<String>())
}

/// TRUE or FALSE of a text, as the database takes it: the literals of Table 2-6 in any case and
/// without the spaces around them, and numbers, of which 0 is FALSE and others TRUE (SQL Language
/// Reference 23, Boolean Data Type).
fn boolean_of(text: &str) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "true" | "yes" | "on" | "1" | "t" | "y" => Some(true),
        "false" | "no" | "off" | "0" | "f" | "n" => Some(false),
        t => Decimal::parse(t).map(|d| !d.compare(Decimal::new(0, 0)).is_eq()),
    }
}

type Done<T> = Result<T, Wrong>;

fn wrong<T>(text: String) -> Done<T> {
    Err(Wrong::Text(text))
}

/// The start of a text, for messages, with `***` for a password in it.
fn short(text: &str) -> String {
    let text = &*cobaltite_rules::password::in_statement(text);
    let start: String = text.chars().take(100).collect();
    if start.len() < text.len() { format!("{start}...") } else { start }
}

/// The decision at the point `code` of behaviour no manual settles (docs/unspecified-behaviour.md,
/// `unspecified/sql.toml` of cobaltite-rules), at the level which `levels` give it: those of
/// [`Sql::unspecified`], which cobaltite-ir resolved from the policy of the source file of the
/// statement. `refusedAt` of `CobolSql.java` decides alike. A level there which the policy does not
/// take is a defect of Cobaltite (cobaltite-ir writes only levels which it resolved), and the place
/// is refused with it.
fn decide_at(code: &str, levels: &[(String, String)]) -> Result<Decision<'static>, String> {
    let mut policy = Policy::default();
    if let Some((_, level)) = levels.iter().find(|(c, _)| c == code) {
        policy.take(&format!("{code}={level}")).map_err(|_| format!("{code}: the statement carries the level \"{level}\", which is not a level of the policy, which is a defect of Cobaltite"))?;
    }
    Ok(registry().decide(code, &policy))
}

/// Whether the text of a statement of dynamic SQL is a query.
fn is_query(text: &str) -> bool {
    words(text).first().is_some_and(|w| ["SELECT", "WITH", "("].contains(&w.as_str()))
}

/// [`decide_at`] with the levels of `s`.
fn decide<P>(code: &str, s: &Sql<P>) -> Result<Decision<'static>, String> {
    decide_at(code, &s.unspecified)
}

impl<M: Memory> Executing<'_, '_, M> {
    /// [`decide_at`] with the levels of the statement which is executed.
    fn decide(&self, code: &str) -> Result<Decision<'static>, String> {
        decide_at(code, &self.unspecified)
    }
}

/// What SQLERRD(3) of Pro*COBOL has after a statement (`Executing::oracle_count`).
enum Rows {
    Set(i128),
    /// Not known, with why: the program ends where it looks at it.
    Unknown(String),
}

/// What SQLERRD(5) has after a statement (`Executing::parse_offset`).
enum Offset {
    Set(u32),
    /// Not known, with why: the program ends where it looks at it.
    Unknown(String),
}

/// The text of a place which refuses at a point of behaviour no manual settles, with what the
/// registry adds: its code, class, the search and how the user could accept it. For the points
/// whose place takes no value (no `values` in `unspecified/sql.toml`): a point which got one
/// before its place can take it is refused with a defect of Cobaltite. USQ006 to USQ008 take
/// theirs (`measured_lob` of lob.rs).
fn refused_at(decision: Result<Decision, String>, place: String) -> String {
    match decision {
        Err(defect) => format!("{place} ({defect})"),
        Ok(Decision::Refuse(r)) => r.with(&place),
        Ok(Decision::Accept { notice, .. }) => format!("{place} ({}: the value {} cannot be taken here yet, which is a defect of Cobaltite)", notice.code, notice.value),
    }
}

/// OpenESQL: what is added to SQLTYPE for a COMP item, and to an odd one for a COMP indicator (cck1742952470485 of Visual COBOL
/// 12.0, BKDBDBDATAS021 of 11.0).
const COMP_ITEM: i128 = 8192;
const COMP_INDICATOR: i128 = 4096;

/// The item to warn of, of those which the programs have at an address: the first, if none has the order of bytes which is taken.
/// Without one, or with one of each order (a REDEFINES), nothing is certain.
fn of_other_order(items: Vec<RecordNumber>, is_little: bool) -> Option<RecordNumber> {
    if items.iter().any(|n| n.is_little == is_little) { None } else { items.into_iter().next() }
}

/// For the warnings of an SQLDA: the USAGE which SQLTYPE is for, and what to do for the item `name`. `flag` is what OpenESQL has for COMP,
/// `has_flag` whether SQLTYPE has it, and `page` that of Db2.
fn other_usage(order: SqldaOrder, name: &str, has_flag: bool, flag: i128, page: &str) -> (&'static str, String) {
    const OPEN_ESQL: &str = "cck1742952470485 of Visual COBOL 12.0";
    match (order, has_flag) {
        (SqldaOrder::OpenEsql, true) => ("COMP", format!("take {flag} away from SQLTYPE, or declare {name} COMP ({OPEN_ESQL})")),
        (SqldaOrder::OpenEsql, false) => ("COMP-5", format!("add {flag} to SQLTYPE, or declare {name} COMP-5 ({OPEN_ESQL})")),
        _ => ("COMP-5", format!("declare {name} COMP-5 ({page} of the Db2 7 Application Development Guide)")),
    }
}

/// Accepts the value of USQ142 or USQ143, which [`Executing::in_sqlda`] has taken already, or refuses at `place`.
fn takes_comp5(decision: Result<Decision, String>, place: String) -> Done<()> {
    match decision {
        Ok(Decision::Accept { value: "comp-5", notice }) => {
            cobaltite_rules::unspecified::note(&notice);
            Ok(())
        }
        decision => wrong(refused_at(decision, place)),
    }
}

/// The end of the refusals of USQ142: why the order is not known, and what to do.
fn told_by_precompiler(order: SqldaOrder, names: &str, remedy: &str) -> String {
    match order {
        SqldaOrder::HiRdb => "as HiRDB has data codes of its own (UAP Development Guide, 8.2.11 and Appendix B.1), and its SQLDA is not executed yet: name the host variables in USING or INTO instead of the SQLDA".into(),
        _ => format!("which depends on the precompiler: name it ({names}), or {remedy}"),
    }
}

/// The text of ORA-01405 in the Oracle Database Error Messages of a release of Pro*COBOL (see
/// `OracleOptions::release`), or why it is not known. The same text is in those of 8.0.5 (15-112),
/// 8.1.5 (3-60), 8.1.6, 8.1.7, 9.0, 9.2 (3-73), 12.1 (59-44), 12.2 (68-47), 18 (72-47) and 19 (72-58);
/// those of 10.1, 10.2, 11.1 and 11.2 do not have ORA-01405, and the manuals before and after them
/// agree. That of 21 (72-59) has another text, which its page of error help has only for 26ai, with
/// that of 19 for 21c. The format, with a colon after the number, is that of 12.2, 1-2.
fn fetched_null(release: u16) -> Result<&'static str, &'static str> {
    match release {
        800..=1999 => Ok("ORA-01405: fetched column value is NULL"),
        2600.. => Ok("ORA-01405: The fetched column returned a NULL value."),
        2000..=2099 => Err("is not known: there is no Error Messages manual of 20, and those of 19 and 21 do not agree"),
        2100..=2199 => Err("is not known: the Error Messages manual of 21 (72-59) has \"The fetched column returned a NULL value.\", its page of error help for 21c \"fetched column value is NULL\""),
        2200..=2599 => Err("is not known: there is no Error Messages manual of 23, and that of 21 does not agree with its page of error help"),
        _ => Err("is not known: the oldest Error Messages manual here is that of 8.0.5"),
    }
}

/// What a statement is executed in.
pub struct Program<'a, P> {
    /// Which source the program is of: prepared statements and cursors are of all its
    /// programs.
    pub source: usize,
    /// The cursor of an OPEN, FETCH or CLOSE.
    pub cursor: Option<&'a Cursor<P>>,
    /// For an OPEN with USING of a cursor with a query: the host variables of its query
    /// where it is declared, see `cobaltite_ir::declared_uses`.
    pub declared: Option<Vec<String>>,
    /// The communications area of the program.
    pub area: &'a SqlArea<P>,
    /// What of the areas any program looks at.
    pub uses: AreasUse,
}

/// What a statement is executed with.
pub struct With<'a, M: Memory> {
    pub memory: &'a mut M,
    pub description: &'a Description,
    pub session: &'a mut Session<M::Place>,
    /// How often each answer was given.
    pub given: &'a mut [usize],
    /// What the statement had, for those who look at it.
    pub seen: Option<&'a mut Option<Seen>>,
}

/// The first words of the data definition statements of Pro*COBOL (Pro*COBOL Programmer's Guide
/// 10.2, Table 2-1; SQL Language Reference 19 and 23, chapter 10, "Data Definition Language (DDL)
/// Statements"), which commit before and after themselves. EXPLAIN PLAN is none.
const DEFINITIONS: [&str; 15] = [
    "ALTER", "ANALYZE", "ASSOCIATE", "AUDIT", "COMMENT", "CREATE", "DISASSOCIATE", "DROP", "FLASHBACK", "GRANT", "NOAUDIT", "PURGE", "RENAME", "REVOKE",
    "TRUNCATE",
];

/// The first word of the data definition statement of these words, which commits; `None` for any
/// other statement. ALTER SESSION, ALTER SYSTEM and SET ROLE, session and system control statements,
/// do not commit (SQL Language Reference 19, chapter 10; in Table 2-1 of the Pro*COBOL Programmer's
/// Guide 10.2 they are "To control sessions"); nor does CREATE PRIVATE TEMPORARY TABLE but with ON
/// COMMIT PRESERVE DEFINITION (chapter 15, CREATE TABLE), and DROP TABLE and TRUNCATE TABLE of a private
/// temporary table ([`private_temporary`]).
fn definition(words: &[String]) -> Option<&'static str> {
    let of = DEFINITIONS.iter().copied().find(|&d| words.first().is_some_and(|w| w == d))?;
    let commits = match (of, words.get(1).map(String::as_str)) {
        ("ALTER", Some("SESSION" | "SYSTEM")) => false,
        ("CREATE", Some("PRIVATE")) => words.windows(2).any(|w| w[0] == "PRESERVE" && w[1] == "DEFINITION"),
        ("DROP" | "TRUNCATE", Some("TABLE")) => !private_temporary(&words[2..]),
        _ => true,
    };
    commits.then_some(of)
}

/// Whether the words after DROP TABLE or TRUNCATE TABLE name a private temporary table: one whose name begins with the prefix
/// `ORA$PTT_`, the default of PRIVATE_TEMP_TABLE_PREFIX (SQL Language Reference 19, CREATE TABLE). DROP TABLE of one "will not commit an existing
/// transaction", nor does TRUNCATE TABLE (SQL Language Reference 19 and 23, DROP TABLE and TRUNCATE TABLE). With another prefix the
/// name does not tell it, and the statement counts as one which commits.
fn private_temporary(words: &[String]) -> bool {
    let mut w = words;
    if w.len() > 2 && w[0] == "IF" && w[1] == "EXISTS" {
        w = &w[2..];
    }
    if w.get(1).is_some_and(|s| s == ".") {
        w = &w[2..];
    }
    w.first().is_some_and(|name| name.trim_matches('"').starts_with("ORA$PTT_"))
}

/// Executes a statement.
pub fn execute<M: Memory>(w: With<M>, program: &Program<M::Place>, s: &Sql<M::Place>) -> Done<()> {
    let With { memory, description, session, given, seen } = w;
    // What SET OPTION set of dates and times stands in place of the directives of the source file.
    let directives = s.open_esql;
    let mut run_dates = None;
    let mut set = None;
    if let Some(o) = directives.filter(|_| session.run_dates != date_options::DateOptions::default()) {
        let own = session.source_dates.get(&program.source).copied().unwrap_or_default().over(o);
        let run = session.run_dates.over(o);
        run_dates = (run != own).then_some(run);
        set = (own != o).then(|| Sql { open_esql: Some(own), ..s.clone() });
    }
    let s = set.as_ref().unwrap_or(s);
    // INIT is for the first SQL program of a run unit, once: "Do not set INIT for SQL programs called by other SQL programs"
    // (ibk1742952485065 of Visual COBOL 12.0).
    if s.init && session.executed {
        let place = "not supported: INIT of the SQL directive in a program which starts after a statement of EXEC SQL was executed, by another program or at an earlier start of its own, as INIT is for \"the first SQL program executed in a run unit\", else it \"could cause your program to terminate abnormally\" (ibk1742952485065 of Visual COBOL 12.0), and no page says what the connection is then";
        return wrong(refused_at(decide("USQ111", s), place.to_string()));
    }
    let cuts_at_null = s.open_esql.is_some_and(|o| !o.allow_null_char);
    let detects_dates = s.open_esql.filter(|o| o.detect_date);
    let refuses_bytes = s.open_esql.is_some_and(|o| !o.picx_binary);
    let keeps_blanks = s.oracle.is_some_and(|o| o.picx == Picx::Charf);
    let mut x = Executing { m: memory, description, session, given, program, seen: None, at: None, context: None, truncated: false, null_of_open_esql: false, code_told: false, answer_refused: false, block_compiled: false, by_database: false, parsed: None, cuts_at_null, detects_dates, dates: s.open_esql, directives, run_dates, refuses_bytes, keeps_blanks, encoding: s.encoding.clone(), oracle: s.oracle.is_some(), changed: Default::default(), unspecified: s.unspecified.clone(), procedure_ran: None, asked: Default::default(), to_driver: false, columns: None };
    let result = x.in_context(s).and_then(|()| x.oraca(s)).map_err(|e| x.after_procedure(e));
    x.session.executed = true;
    if let Some(out) = seen {
        *out = x.seen;
    }
    result
}

struct Executing<'a, 'b, M: Memory> {
    m: &'a mut M,
    description: &'a Description,
    session: &'a mut Session<M::Place>,
    given: &'a mut [usize],
    program: &'b Program<'b, M::Place>,
    seen: Option<Seen>,
    /// The database of Pro*COBOL at which it is executed: AT as it is written, which an answer
    /// is for, and the name of the database.
    at: Option<(String, String)>,
    /// The runtime context of Pro*COBOL which CONTEXT USE gives, by its handle, if there is one.
    context: Option<u64>,
    /// For Pro*COBOL: a text was cut to fit its host variable, see [`Executing::fitted`].
    truncated: bool,
    /// With a database: a block compiled an object with errors, ORA-24344.
    block_compiled: bool,
    /// FETCH of OpenESQL got a NULL for a host variable without an indicator, see [`Executing::null_fetched`].
    null_of_open_esql: bool,
    /// An answer of the description tells the SQLCODE of the statement ([`Answer::tells_code`]).
    code_told: bool,
    /// An answer which fits the statement is refused ([`Lookup::Refused`]), so `other-sql` does not answer it.
    answer_refused: bool,
    /// The values of the statement come from the database of `[database]`, not from an answer of the description
    /// (`Executing::giver`).
    by_database: bool,
    /// The text which the statement had Oracle parse, as CALL "SQLGLS" gives it, if it did.
    parsed: Option<String>,
    /// OpenESQL without ALLOWNULLCHAR: a PIC X host variable is sent up to its first NUL.
    cuts_at_null: bool,
    /// OpenESQL with DETECTDATE, for the dates, times and timestamps in PIC X host variables which are sent.
    detects_dates: Option<OpenEsqlOptions>,
    /// OpenESQL: the options of the statement, by whose DATE, TIME and TSTAMPSEP a host variable of SQL TYPE IS DATE, TIME or
    /// TIMESTAMP is read, with DETECTDATE or without.
    dates: Option<OpenEsqlOptions>,
    /// OpenESQL: the options as the directives have them, without what SET OPTION set.
    directives: Option<OpenEsqlOptions>,
    /// OpenESQL: the options with what SET OPTION set last in any source file of the run unit, where that is not what was set
    /// in the source file of the statement: which of them it goes by is the point USQ098.
    run_dates: Option<OpenEsqlOptions>,
    /// OpenESQL without PICXBINARY: a PIC X host variable which is not SQL TYPE IS BINARY gets no bytes of a
    /// binary column, as the page does not tell what it gets then (GUID-4C913416).
    refuses_bytes: bool,
    /// Pro*COBOL with PICX=CHARF, the default: a `PIC X` host variable is sent as CHARF, with its
    /// trailing blanks, and with PICX=VARCHAR2 as VARCHAR2, without them (Pro*COBOL Programmer's
    /// Guide 10.2, 4-23, 14-25; `BindKind::Char`).
    keeps_blanks: bool,
    /// The encoding of the source when it is not UTF-8, see [`Sql::encoding`].
    encoding: Option<String>,
    /// For Pro*COBOL: the text of host variables is in the character set of the client, see [`nls`].
    oracle: bool,
    /// For Pro*COBOL: why the bytes of a host variable of the statement would not reach the
    /// database as they are, if they would not, which is refused where the database has the
    /// character set of the client ([`Executing::as_they_are`]).
    changed: std::cell::RefCell<Option<String>>,
    /// The levels other than refuse of the points of behaviour no manual settles, see [`Sql::unspecified`].
    unspecified: Vec<(String, String)>,
    /// OpenESQL through ODBC: a stored procedure ran in the statement, or at the OPEN of the cursor which it closes, and whether
    /// its connection commits each statement: what a refusal after it says ([`Executing::after_procedure`]).
    procedure_ran: Option<bool>,
    /// OpenESQL through ODBC: the error which the server had for the statement when it was asked for the types of its
    /// parameters, and which is then the answer to the statement ([`Executing::from_odbc`]).
    asked: std::cell::RefCell<Option<Vec<odbc::Diagnostic>>>,
    /// OpenESQL through ODBC: the values of the statement are parameters for the driver, whose types decide what a group of two
    /// items at level 49 sends (`param`), its bytes to a binary column.
    to_driver: bool,
    /// Pro*COBOL: the types of the columns of the rows of the statement, where one of them goes into a numeric host variable and the
    /// database told them ([`Executing::text_as_number`]).
    columns: Option<database::Columns>,
}

/// Where the guides tell which character set the text of host variables is in.
const CHARSET_PAGES: &str = "Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34";

/// The text of ORA-01012 in Oracle Database Error Messages 8.0.5 (15-73), 19 and 21 (72-15), which `unguaranteed` gives
/// for a statement after RELEASE (USQ067, `Executing::logged_off`).
const NOT_LOGGED_ON: &str = "ORA-01012: not logged on";

/// The text of ORA-01001 in Oracle Database Error Messages 19 (72-13) and 21 (72-14), which `unguaranteed` gives for a
/// FETCH of a closed cursor with the database (USQ077, `Executing::not_closed`).
const INVALID_CURSOR: &str = "ORA-01001: invalid cursor";

/// The text of SQL-02114 in Oracle Database Error Messages 19 (154-2) and 21 (158-2), of a CLOSE of a closed cursor with
/// MODE=ANSI or ANSI14 (`Executing::not_closed`).
const CLOSED_AGAIN: &str = "SQL-02114: Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor";

/// The text of SQL-02117 in Oracle Database Error Messages 19 (154-3) and 21 (158-3), of an OPEN of an open cursor with
/// MODE=ANSI, ANSI14 or ANSI13 (`Executing::opened_again`).
const OPENED_AGAIN: &str = "SQL-02117: Invalid SQL Cursor usage: trying to OPEN an OPENed cursor";

/// The text of SQL-02122 in Oracle Database Error Messages 10.2 (58-3) and 19 (154-3) (`Executing::opened_elsewhere`).
const OPEN_ELSEWHERE: &str = "SQL-02122: Invalid OPEN or PREPARE for this database connection";

/// The text of ORA-01003 in Oracle Database Error Messages 19 (72-14) (`Executing::not_parsed`).
const NOT_PARSED: &str = "ORA-01003: no statement parsed";

/// Takes a cursor out of the open ones, whatever closed it. Opened with RELEASE_CURSOR=YES, its prepared statement is released with it,
/// unless another PREPARE replaced it since (USQ129). Every removal of an open cursor goes through this.
fn no_longer_open(
    open: &mut HashMap<(usize, String), Open>,
    released: &mut std::collections::HashSet<(usize, String)>,
    key: &(usize, String),
) -> Option<Open> {
    let closed = open.remove(key)?;
    if let Some(name) = closed.statement.as_ref().filter(|_| closed.releases && !closed.stale) {
        released.insert((key.0, name.clone()));
    }
    Some(closed)
}

/// Why a FETCH or CURRENT OF (`what`) of a cursor is refused whose statement was prepared again after its OPEN
/// (`Open::stale`).
fn stale_cursor(statement: &str, cursor: &str, what: &str) -> String {
    format!("not supported: {statement}, as the statement of the cursor {cursor} was prepared again after the cursor was opened: the program has to open the cursor again (Pro*COBOL Programmer's Guide 10.2, C-6), and no page says what {what} before that gives")
}

/// Whether the query `text` has a FOR UPDATE clause (Pro*COBOL Programmer's Guide 10.2, 3-15).
fn is_for_update(text: &str) -> bool {
    words(text).windows(2).any(|w| w[0] == "FOR" && w[1] == "UPDATE")
}

/// Whether `by`, which ended a cursor of Pro*COBOL (`Open::ended_by`), closed it as the options of the precompiler have
/// it: COMMIT, ROLLBACK and a data definition statement, which commits (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12,
/// 14-11). REQUEST BEGIN may replace the connection and REQUEST END rolls back only a transaction which is not
/// committed (26, 5.10), SYNCPOINT is of CICS, and the commit of autocommit mode of OpenESQL: after them a cursor only may
/// be closed, and RELEASE frees it (`Executing::not_freed`).
fn closed_by_options(by: &str) -> bool {
    !(by.starts_with("REQUEST ") || by.starts_with("SYNCPOINT") || by == "the commit of autocommit mode" || by == RELEASED)
}

/// How [`Open::ended_by`] tells a cursor which COMMIT or ROLLBACK ... RELEASE freed (`Executing::frees`).
const RELEASED: &str = "RELEASE";

/// Why bytes of the client which would change on the way to the database, or from it, are refused.
const SAME_CHARSET: &str = "the character set of NLS_LANG is that of the database, so Oracle converts nothing and keeps the bytes as they \
     are (Database Globalization Support Guide 19, \"Should the NLS_LANG Setting Match the Database Character Set?\", GUID-372A5104), \
     while Cobaltite sends and gets characters, which the database converts";

/// The value of an environment variable of the description: `None` if it does not have it,
/// `Some(None)` if it is not set there.
fn variable<'d>(description: &'d Description, name: &str) -> Option<Option<&'d str>> {
    let found = description.environment.iter().find(|(n, _)| cobaltite_runtime::outside::is_same_variable(n, name));
    found.map(|(_, v)| v.as_deref())
}

/// See [`Executing::chars_got`]: the characters of the bytes `chars` of a text of the database,
/// in the set of NLS_LANG (`None`: UTF-8), strictly.
fn text_received(set: Option<(String, nls::Charset)>, chars: &Chars, name: &str) -> Result<String, String> {
    let Some((set, c)) = set else {
        return String::from_utf8(chars.0.clone()).map_err(|e| format!("the Oracle client gave a text for {name} which is not UTF-8: {e}"));
    };
    let refused = |what: String| {
        Err(format!(
            "not supported: the bytes {what} which the database gives for {name}, which are no character of {set}, the character set \
             of NLS_LANG, or one which has other bytes, so that the character is not known ({CHARSET_PAGES})"
        ))
    };
    let text = match c.decode(&chars.0) {
        Ok(text) => text,
        Err(_) => return refused(format!("X'{}'", nls::hex(&chars.0))),
    };
    if let Some((code, _, _)) = c.first_changed(&chars.0) {
        return refused(format!("X'{}'", nls::hex(&code)));
    }
    if text.contains('\u{FFFD}') && c.replaces_no_character() {
        return refused(format!("in X'{}'", nls::hex(&chars.0)));
    }
    Ok(text)
}

/// See [`Executing::client_charset`].
fn client_charset_of(description: &Description, national: bool) -> Result<Option<(String, nls::Charset)>, String> {
    if national {
        match variable(description, "NLS_NCHAR") {
            Some(Some(v)) => return nls::Charset::of(v).map(|c| Some((v.trim().to_ascii_uppercase(), c))),
            Some(None) => {}
            None => return Ok(None),
        }
    }
    match variable(description, "NLS_LANG") {
        Some(Some(v)) => nls::Charset::of_nls_lang(v).map(Some),
        Some(None) => Ok(Some(("US7ASCII".to_string(), nls::Charset::UsAscii))),
        None => Ok(None),
    }
}

/// The most recently parsed SQL statement, which CALL "SQLGLS" gives (Pro*COBOL Programmer's Guide
/// 10.2, 8-16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastStatement {
    pub text: String,
    /// The codes of those of its characters which the bytes of the text have at another code than
    /// the one which the character set of NLS_LANG gives them ([`Sql::codes`]), such as X'8790'
    /// of Shift_JIS for U+2252: Pro*COBOL has the bytes of the source, or of the host variable of
    /// dynamic SQL, not the characters.
    pub codes: Codes,
    /// Why the bytes of some of its characters are not known ([`Sql::bytes_not_known`], or two
    /// codes of one character in the host variable of dynamic SQL).
    pub not_known: Option<String>,
    /// Its SQL function code (8-17).
    pub code: i32,
}

/// The start of the text of the last statement with at most `limit` bytes, which CALL "SQLGLS"
/// puts into SQLSTM, with STMLEN its length (Pro*COBOL Programmer's Guide 10.2, 8-16, 8-17): the
/// bytes which Pro*COBOL has for it, those of the source or of the host variable, in the
/// character set of NLS_LANG (12.2, 4-33; Database Globalization Support Guide 19,
/// GUID-50BE1BB8), with the codes of [`LastStatement::codes`] (GUID-372A5104), cut before a
/// character, as MSG-TEXT of SQLGLM ([`message_start_in`]).
pub fn statement_start_in(description: &Description, last: &LastStatement, limit: usize) -> Result<Vec<u8>, String> {
    statement_bytes_in(description, last, limit, "CALL \"SQLGLS\" gives")
}

/// The bytes of [`statement_start_in`], which ORASTXTC of the ORACA holds too (Pro*COBOL
/// Programmer's Guide 19, 8.4.5.8, 8-22). `gives` names in the messages what has them.
fn statement_bytes_in(description: &Description, last: &LastStatement, limit: usize, gives: &str) -> Result<Vec<u8>, String> {
    let text = &last.text;
    if text.is_ascii() {
        return Ok(text.as_bytes()[..text.len().min(limit)].to_vec());
    }
    let Some((set, charset)) = client_charset_of(description, false)? else {
        return Err(format!(
            "the description of the input does not tell NLS_LANG, the character set of the bytes of the text of a statement ({CHARSET_PAGES}), \
             and the text which {gives} has characters other than ASCII: {}",
            short(text)
        ));
    };
    let mut out = Vec::new();
    for c in text.chars() {
        let code = match last.codes.of(c) {
            Some(code) => code.to_vec(),
            None => charset.encode_char(c).map_err(|ch| {
                format!("not supported: the character {ch} (U+{:04X}) in the text which {gives}, which {set}, the character set of NLS_LANG, does not have", u32::from(ch))
            })?,
        };
        if out.len() + code.len() > limit {
            break;
        }
        // Where the bytes of some characters are not known, those of a character which the set
        // has at more than one code and which has no code here; the bytes before it are known.
        if let Some(why) = last.not_known.as_ref().filter(|_| last.codes.of(c).is_none() && !charset.several_codes(c).is_empty()) {
            return Err(format!("{gives} what is not known: the bytes of the text of {}, which Pro*COBOL has, as {why}", short(text)));
        }
        out.extend(code);
    }
    Ok(out)
}

/// The bytes of the name of the file which has the statement, at most `limit`, cut before a
/// character, which ORASFNMC of the ORACA holds and ORASFNML counts (Pro*COBOL Programmer's Guide
/// 19, 8.4.5.9, 8-23: "This string field holds the filename. At most, the first 70 characters are
/// stored", in the PIC X(70) of Figure 8-3, 8-20). The Guide does not say in which bytes. The name
/// is that of the file which Pro*COBOL precompiled, which only the program it generated has when
/// SQLLIB fills the ORACA, not the database, so it is not converted to NLS_LANG: the bytes of its
/// characters in `encoding`, the encoding of the source (`None`: UTF-8), as a literal of the
/// program has them (T0319). Where a character which goes into the field has no code there, or
/// more than one (as U+2252, X'81E0' and X'8790' of Shift_JIS), or is not known (U+FFFD), the
/// bytes are not known; a character after the field does not matter.
fn file_name_bytes(file: &str, encoding: Option<&str>, limit: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for c in file.chars() {
        if out.len() >= limit {
            break;
        }
        let code = match c {
            _ if c.is_ascii() => vec![c as u8],
            '\u{FFFD}' => {
                return Err(format!(
                    "ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file {file}, which has a character which \
                     Cobaltite does not know (U+FFFD)"
                ))
            }
            _ => cobaltite_core::util::encode_with(c.encode_utf8(&mut [0; 4]), encoding).map_err(|_| {
                format!(
                    "ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file {file}, as {}, the encoding of the \
                     source, has no code for its character {c} (U+{:04X}), or more than one",
                    encoding.unwrap_or("UTF-8"),
                    u32::from(c)
                )
            })?,
        };
        if out.len() + code.len() > limit {
            break;
        }
        out.extend(code);
    }
    Ok(out)
}

/// The start of the message of an error of Pro*COBOL with at most `limit` bytes in the character
/// set of the client, that of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33), cut before a
/// character: what SQLERRMC gets, with SQLERRML its length (19, 8.3.4.4, 8-11), and MSG-TEXT of
/// CALL "SQLGLM", with MSG-LENGTH (10.2, 8-9, 8-10). `chars`: the message as the database gave
/// it, in the bytes of the connection, which are cut as they are (`Ending::message_chars`);
/// without them `message` is encoded strictly, as that of the answers of the description.
pub fn message_start_in(description: &Description, message: &str, chars: Option<&database::Chars>, limit: usize) -> Result<Vec<u8>, String> {
    if let Some(chars) = chars {
        let set = if chars.0.is_ascii() { None } else { client_charset_of(description, false)?.map(|(_, c)| c) };
        let (n, _) = nls::fitting(set, &chars.0, limit);
        return Ok(chars.0[..n].to_vec());
    }
    // Only a message which is not ASCII needs the character set.
    let charset = if message.is_ascii() { None } else { client_charset_of(description, false)? };
    let mut out = Vec::new();
    for c in message.chars() {
        let code = match &charset {
            _ if c.is_ascii() => vec![c as u8],
            Some((set, charset)) => charset.encode_char(c).map_err(|ch| {
                format!("not supported: the character {ch} (U+{:04X}) in the message of an error, which {set}, the character set of NLS_LANG, does not have", u32::from(ch))
            })?,
            None => {
                return Err(format!(
                    "the description of the input does not tell NLS_LANG, the character set in which Pro*COBOL gives the text of host \
                     variables and of messages ({CHARSET_PAGES}), and the message of an error has characters other than ASCII: {message}"
                ))
            }
        };
        if out.len() + code.len() > limit {
            break;
        }
        out.extend(code);
    }
    Ok(out)
}

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {

    /// The character set of the client for a host variable of PIC X, or with `national` of PIC N:
    /// that of NLS_LANG, AMERICAN_AMERICA.US7ASCII if it is not set (Database Globalization
    /// Support Guide 19, 23, "Choosing a Locale with the NLS_LANG Environment Variable"); for PIC N
    /// that of NLS_NCHAR, and if it is not set that of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34). `None` if the
    /// description does not tell it.
    fn client_charset(&self, national: bool) -> Done<Option<(String, nls::Charset)>> {
        client_charset_of(self.description, national).map_err(Wrong::Text)
    }

    /// Why a text which is not ASCII cannot be taken without the character set of the client.
    fn not_told(&self, national: bool, name: &str) -> Wrong {
        let (variable, example) = if national { ("NLS_NCHAR", "AL16UTF16") } else { ("NLS_LANG", "JAPANESE_JAPAN.JA16SJIS") };
        Wrong::Text(format!(
            "the description of the input does not tell {variable}, the character set in which Pro*COBOL takes the text of host \
             variables ({CHARSET_PAGES}), and {name} has characters other than ASCII: give it in `environment`, such as \
             `environment = {{ {variable} = \"{example}\" }}`, or `{variable} = false` for one which is not set; NLS_LANG is then \
             AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19, 23, \"Choosing a Locale with the NLS_LANG \
             Environment Variable\"), and NLS_NCHAR that of NLS_LANG"
        ))
    }

    /// The characters of a host variable of PIC X, from the bytes which it has in the character
    /// set of the client. For another precompiler than Pro*COBOL, with an encoding other than
    /// UTF-8 those which are not ASCII are refused, as the code page of its client is not known.
    /// A first byte of JA16SJIS before blanks at the end is refused, as it is not known whether
    /// they go ([`Executing::chars_sent`] for bytes which go as they are).
    fn chars(&self, bytes: &[u8], name: &str) -> Done<String> {
        self.chars_as(bytes, name, false)
    }

    /// As [`Executing::chars`], for the bytes which go to the database, blanks at their end too:
    /// a first byte of JA16SJIS before those blanks is one U+FFFD with the first blank, as Oracle
    /// converts it (`nls::Charset::decode_sent`, T0453).
    fn chars_sent(&self, bytes: &[u8], name: &str) -> Done<String> {
        self.chars_as(bytes, name, true)
    }

    fn chars_as(&self, bytes: &[u8], name: &str, sent: bool) -> Done<String> {
        if !self.oracle {
            self.only_ascii(bytes, name)?;
            return Ok(String::from_utf8_lossy(bytes).into_owned());
        }
        match self.client_charset(false)? {
            // The bytes reach the database as they are ([`Executing::exact`]), but this text is
            // parsed by Cobaltite, as SQL, and sent as its characters: a code which would not
            // come back from its character is refused, as its bytes would be lost.
            Some((set, c)) if self.exact() => {
                let text = c.decode_as(bytes, sent).map_err(|why| Wrong::Text(format!("{name} has a text which is not of {set}, the character set of NLS_LANG: {why}")))?;
                match c.first_changed(bytes) {
                    Some((code, ch, _)) => wrong(format!(
                        "not supported: the bytes X'{}' in {name}, which {set} reads as U+{:04X}, whose code is other bytes, in a text which \
                         Cobaltite sends as its characters (Database Globalization Support Guide 19, GUID-372A5104)",
                        nls::hex(&code),
                        u32::from(ch)
                    )),
                    None if text.contains('\u{FFFD}') && c.replaces_no_character() => {
                        wrong(format!("not supported: {name} has bytes which are no character of {set}, the character set of NLS_LANG, in a text which Cobaltite sends as its characters"))
                    }
                    None => Ok(text),
                }
            }
            Some((set, c)) => {
                let text = c.decode_as(bytes, sent).map_err(|why| Wrong::Text(format!("{name} has a text which is not of {set}, the character set of NLS_LANG: {why}")))?;
                if !bytes.is_ascii() && self.changed.borrow().is_none() {
                    if let Some((code, ch, back)) = c.first_changed(bytes) {
                        let back = back.map_or("nothing, as it is refused".to_string(), |b| format!("X'{}'", nls::hex(&b)));
                        *self.changed.borrow_mut() = Some(format!(
                            "not supported: the bytes X'{}' in {name}, which {set} reads as U+{:04X}, which Cobaltite sends, and which the \
                             database stores as {back}: {SAME_CHARSET}",
                            nls::hex(&code),
                            u32::from(ch)
                        ));
                    }
                }
                Ok(text)
            }
            None if bytes.is_ascii() => Ok(String::from_utf8_lossy(bytes).into_owned()),
            None => Err(self.not_told(false, name)),
        }
    }

    /// Pro*COBOL with a database which Cobaltite connects to in the character set of NLS_LANG, as
    /// OCI does: the bytes of host variables go to it as they are, and those of the database come
    /// back as they are; the database converts them where its character set is another
    /// (Globalization Support Guide 19, GUID-372A5104): the values of host variables go as their
    /// bytes ([`HostSent`]), and the texts of CHAR data come as theirs (`Value::Chars`). Not so
    /// for the interpreter of PL/SQL, which takes characters, nor for the answers of the
    /// description.
    fn exact(&self) -> bool {
        self.oracle && self.session.database.as_ref().is_some_and(|d| d.carries_bytes())
    }

    /// Whether the database of the connection now has `set`, the character set of the client.
    fn same_charset(&self, set: &str) -> bool {
        self.session.database.as_ref().and_then(|d| d.charset()).is_some_and(|d| d.eq_ignore_ascii_case(set))
    }

    /// Refuses a statement of Pro*COBOL whose bytes in the source are not known
    /// ([`Sql::bytes_not_known`]), such as U+2252, which X'81E0' and X'8790' of Shift_JIS both are,
    /// at a database which has the character set of the client: Pro*COBOL sends the bytes of the
    /// source, which it keeps as they are (GUID-372A5104), while Cobaltite sends characters. Where
    /// the character sets differ the database converts either to the same character; without a
    /// database the answers are for the characters.
    fn source_bytes_kept(&self, s: &Sql<M::Place>) -> Done<()> {
        let Some(why) = s.bytes_not_known.as_ref().filter(|_| s.oracle.is_some()) else { return Ok(()) };
        if self.session.database.as_ref().and_then(|d| d.charset()).is_none() {
            return Ok(());
        }
        match self.client_charset(false)? {
            Some((set, _)) if self.same_charset(&set) => wrong(format!("not supported: {}, as {why}, and Pro*COBOL sends the bytes of the source: {SAME_CHARSET}", short(&s.text))),
            Some(_) => Ok(()),
            None => Err(self.not_told(false, "the text of the statement")),
        }
    }

    /// Refuses a statement of Pro*COBOL whose text from the source, which it sends, has a
    /// character other than ASCII, where NLS_LANG is not a character set whose bytes are those of
    /// the source. Pro*COBOL does not convert the text: it sends the bytes of the source, which
    /// Oracle takes as bytes of the character set of NLS_LANG (Database Globalization Support Guide
    /// 19, GUID-50BE1BB8; for Pro*C/C++ GUID-302CBDBC), while Cobaltite has the characters.
    /// - UTF8 or AL32UTF8: Pro*COBOL does not support a source which is not ASCII then (Pro*COBOL
    ///   Programmer's Guide 19, 4.9, GUID-E8EED541), even one in UTF-8.
    /// - Another set which is not that of the source ([`nls::Charset::is_that_of`]): no page tells
    ///   what becomes of such a text (docs/evidence/sql.md, procobol-sql-text-not-nls).
    /// - NLS_LANG not told: the set is not known ([`Executing::not_told`]).
    ///
    /// The texts are those which go to the database: that of a static statement without its host
    /// variables and INTO ([`database::bound`]), the query of the cursor of OPEN and the literal
    /// of PREPARE and EXECUTE IMMEDIATE. The text of a host variable of dynamic SQL is its bytes,
    /// read in the set of NLS_LANG as Pro*COBOL sends them ([`Executing::statement_chars`]).
    fn text_in_nls_lang(&self, s: &Sql<M::Place>) -> Done<()> {
        if s.oracle.is_none() {
            return Ok(());
        }
        let sent = |text: &str| -> Done<String> { database::bound(text).map(|(t, _)| t).map_err(Wrong::Text) };
        let (text, what) = match &s.action {
            SqlAction::Execute | SqlAction::Call => (sent(s.sent())?, "its text".to_string()),
            SqlAction::Open { .. } => match &self.cursor().query {
                query @ Query::Text { .. } => (sent(query.sent().unwrap_or_default())?, format!("the query of the cursor {}", self.cursor().name)),
                Query::Prepared(_) => return Ok(()),
            },
            SqlAction::Prepare { from: SqlText::Literal(t), .. } | SqlAction::ExecuteImmediate { from: SqlText::Literal(t) } => (t.clone(), "its text".to_string()),
            _ => return Ok(()),
        };
        let Some(c) = text.chars().find(|c| !c.is_ascii()) else { return Ok(()) };
        let Some((set, charset)) = self.client_charset(false)? else { return Err(self.not_told(false, &what)) };
        let source = s.encoding.as_deref().unwrap_or("UTF-8");
        let has = format!("{what} has the character {c} (U+{:04X}) from the source, which is in {source}, and NLS_LANG has {set}", u32::from(c));
        if charset.is_unicode() {
            return wrong(format!(
                "not supported: {}, as {has}: Pro*COBOL does not support source code written with Unicode, and with UTF8 the source has to have \
                 only ASCII (Pro*COBOL Programmer's Guide 19, 4.9, GUID-E8EED541); it sends the text in the bytes of the source, which Oracle takes \
                 as those of NLS_LANG (Database Globalization Support Guide 19, GUID-302CBDBC, GUID-50BE1BB8)",
                short(&s.text)
            ));
        }
        if !charset.is_that_of(s.encoding.as_deref()) {
            return wrong(format!(
                "not supported: {}, as {has}: Pro*COBOL does not convert the text, but sends the bytes of the source, which Oracle takes as \
                 those of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8), and no page tells what becomes of characters \
                 other than ASCII then (docs/evidence/sql.md, procobol-sql-text-not-nls)",
                short(&s.text)
            ));
        }
        Ok(())
    }

    /// Refuses a statement whose text has codes ([`Sql::codes`]) at a database which takes
    /// characters, the interpreter of PL/SQL, if the database has the character set of the
    /// client: Pro*COBOL sends the bytes of the text, which it keeps as they are (GUID-372A5104),
    /// while the interpreter has the characters. Where the character sets differ the database
    /// converts each code to the same character; Oracle itself takes the bytes.
    fn codes_kept(&self, s: &Sql<M::Place>, codes: &Codes) -> Done<()> {
        let Some((c, code)) = codes.0.first().filter(|_| !self.exact()) else { return Ok(()) };
        match self.client_charset(false)? {
            Some((set, _)) if self.same_charset(&set) => wrong(format!(
                "not supported: {}, whose text has the character {c} (U+{:04X}) as X'{}', which Pro*COBOL sends, while the interpreter of \
                 PL/SQL has the character: {SAME_CHARSET}",
                short(&s.text),
                u32::from(*c),
                nls::hex(code)
            )),
            _ => Ok(()),
        }
    }

    /// Refuses the statement, at the connection where it is executed, if the database has the
    /// character set of the client and a host variable has bytes which would not reach it as
    /// they are (see [`Executing::chars`]).
    fn as_they_are(&self) -> Done<()> {
        let Some(why) = self.changed.borrow_mut().take() else { return Ok(()) };
        if self.exact() {
            return Ok(());
        }
        match self.client_charset(false)? {
            Some((set, _)) if self.same_charset(&set) => wrong(why),
            _ => Ok(()),
        }
    }

    /// Refuses a text which the database gives for a host variable, if the database has the
    /// character set of the client: Oracle gives the bytes which the database has as they are,
    /// and from the characters these are known only where one code is read as them
    /// (GUID-372A5104). Only for what comes from the database, not for the program's own text,
    /// as that of the ORACA.
    fn fetched_text(&self, text: &str, name: &str) -> Done<()> {
        if !self.oracle || text.is_ascii() || self.exact() {
            return Ok(());
        }
        let Some((set, c)) = self.client_charset(false)? else { return Ok(()) };
        if !self.same_charset(&set) {
            return Ok(());
        }
        for ch in text.chars().filter(|ch| !ch.is_ascii()) {
            let codes = c.several_codes(ch);
            if ch == '\u{FFFD}' || !codes.is_empty() {
                let which = if codes.is_empty() {
                    "bytes which are no character of it, which Cobaltite gets as U+FFFD".to_string()
                } else {
                    let all: Vec<String> = codes.iter().map(|b| format!("X'{}'", nls::hex(b))).collect();
                    format!("U+{:04X}, which it has at {}, and Cobaltite gets only the character", u32::from(ch), all.join(", "))
                };
                return wrong(format!("not supported: what the database has for {name}: {which}, so that the bytes are not known: {SAME_CHARSET}"));
            }
        }
        Ok(())
    }

    /// The bytes of a text for a host variable of PIC X in the character set of the client, see
    /// [`Executing::chars`].
    fn host_bytes(&self, text: &str, name: &str) -> Done<Vec<u8>> {
        if !self.oracle {
            self.only_ascii(text.as_bytes(), name)?;
            return Ok(text.as_bytes().to_vec());
        }
        match self.client_charset(false)? {
            Some((set, c)) => self.host_bytes_of(&set, c, text, name),
            None if text.is_ascii() => Ok(text.as_bytes().to_vec()),
            None => Err(self.not_told(false, name)),
        }
    }

    fn host_bytes_of(&self, set: &str, c: nls::Charset, text: &str, name: &str) -> Done<Vec<u8>> {
        c.encode(text).map_err(|ch| {
            Wrong::Text(format!(
                "not supported: the character {ch} (U+{:04X}) for {name}, which {set}, the character set of NLS_LANG, does not have{}",
                u32::from(ch),
                match c {
                    nls::Charset::ShiftJis { .. } => format!(", or which {} puts as bytes which are no character of it (X'EAA5' to X'EAFC')", nls::ORACLE_FREE),
                    _ => String::new(),
                }
            ))
        })
    }

    /// As much of a text as fits into `size` bytes in the character set of the client, with all
    /// its bytes, and how many it has.
    fn cut_text(&self, text: &str, size: usize, name: &str) -> Done<(String, usize)> {
        let length = self.host_bytes(text, name)?.len();
        let mut used = 0;
        let mut cut = String::new();
        for c in text.chars() {
            let n = if c.is_ascii() { 1 } else { self.host_bytes(c.encode_utf8(&mut [0; 4]), name)?.len() };
            if used + n > size {
                break;
            }
            used += n;
            cut.push(c);
        }
        Ok((cut, length))
    }

    /// A PIC N host variable holds national characters in UTF-16 here, which is AL16UTF16, so
    /// that the character set of NLS_NCHAR, or of NLS_LANG, has to be that (Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34).
    fn national_charset(&self, is_ascii: bool, name: &str) -> Done<()> {
        if !self.oracle {
            return Ok(());
        }
        match self.client_charset(true)? {
            Some((_, nls::Charset::Al16Utf16)) => Ok(()),
            Some((set, _)) => wrong(format!(
                "not supported: the text of {name}, a PIC N host variable, which holds national characters in UTF-16 here (AL16UTF16), \
                 while the character set of NLS_NCHAR, or of NLS_LANG without it, is {set} ({CHARSET_PAGES})"
            )),
            None if is_ascii => Ok(()),
            None => Err(self.not_told(true, name)),
        }
    }

    /// The characters of a text of CHAR data which the database gave as the bytes of NLS_LANG
    /// (`Value::Chars`), for a host variable which takes characters: a number, PIC N, or an
    /// external datatype of its own format. Strictly: bytes which are no character of the set,
    /// or a code which is not the only one of its character, are refused, as the character which
    /// a PIC N host variable would hold is not known then, while Pro*COBOL takes national data
    /// in the character set of NLS_NCHAR (Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34).
    fn chars_got(&self, chars: &Chars, name: &str) -> Done<String> {
        if let Some(text) = chars.ascii() {
            return Ok(text.to_string());
        }
        text_received(self.client_charset(false)?, chars, name).map_err(Wrong::Text)
    }

    /// Whether the character set of NLS_LANG has every character of the database: a set of Unicode,
    /// or that of the database, which Oracle does not convert to (GUID-372A5104). Where it has not,
    /// Oracle puts another character for one which it lacks (é is `e` in JA16SJIS, see `nls`).
    /// `Err` with why not, for [`Executing::national_received`] and a later FETCH of a cursor
    /// variable into PIC N of a column which its first did not define in the national character set.
    fn national_lossless(&self, name: &str) -> Done<Result<(), String>> {
        let client = self.client_charset(false)?;
        let lossless = match &client {
            Some((_, nls::Charset::Al32Utf8 | nls::Charset::Utf8)) => true,
            Some((set, _)) => self.same_charset(set),
            None => false,
        };
        if lossless {
            return Ok(Ok(()));
        }
        let set = client.map_or_else(|| "US7ASCII".to_string(), |(set, _)| set);
        let database = self.session.database.as_ref().and_then(|d| d.charset()).unwrap_or_else(|| "not known".to_string());
        Ok(Err(format!(
            "not supported with a database yet: CHAR data for {name}, a PIC N host variable, which Pro*COBOL gets in the national \
             character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), but which comes here from a cursor \
             variable or into a descriptor in {set}, the character set of NLS_LANG, to which Oracle converts it from {database}, the \
             character set of the database, with another character for one which {set} lacks; TO_NCHAR makes it national"
        )))
    }

    /// CHAR data which the database gave in the character set of NLS_LANG (`Value::Chars`), for a
    /// PIC N host variable. Pro*COBOL gets it in the national character set (CHARSET_PICN=
    /// NCHAR_CHARSET, the default: Pro*COBOL Developer's Guide 26, 14.8.5; Programmer's Guide 12.2,
    /// 4-34), as Cobaltite does where it defines the column (`oracle::national_define`); what comes
    /// otherwise, from a cursor variable whose first FETCH did not define the column (refused
    /// before by FETCH where it would not be exact) or into a descriptor, is taken only where
    /// NLS_LANG lacks no character of the database ([`Executing::national_lossless`]).
    fn national_received(&self, chars: &Chars, name: &str) -> Done<String> {
        if self.oracle && self.exact() {
            self.national_lossless(name)?.map_err(Wrong::Text)?;
        }
        self.chars_got(chars, name)
    }

    /// A value which the database gave, for a host variable which does not take the bytes of a
    /// text as they are (see [`Executing::chars_got`]): `Value::Chars` becomes a text; any other
    /// value stays.
    fn as_received(&self, h: &Host<M::Place>, value: &Value) -> Done<Value> {
        let Value::Chars(chars) = value else { return Ok(value.clone()) };
        if self.takes_bytes(h) {
            return Ok(value.clone());
        }
        let place = match &h.value {
            HostValue::Item(p) => p,
            HostValue::Varying { text, .. } => text,
        };
        if h.external.is_none() && self.m.kind(place).is_national() {
            return Ok(Value::Text(self.national_received(chars, &h.name)?));
        }
        Ok(Value::Text(self.chars_got(chars, &h.name)?))
    }

    /// The characters of a text of the database as its bytes, as they are shown in messages:
    /// U+FFFD for a code which is no character of NLS_LANG (see [`database::Texts::shown`]).
    fn shown(&self, chars: &Chars) -> String {
        match chars.ascii() {
            Some(t) => t.to_string(),
            None => database::Texts(self.client_charset(false).ok().flatten().map(|(_, c)| c)).shown(chars),
        }
    }

    /// Whether a host variable takes the bytes of a text as they are: PIC X and VARCHAR, and the
    /// external datatypes of characters and RAW (Pro*COBOL Programmer's Guide 10.2, 4-4 to 4-8).
    fn takes_bytes(&self, h: &Host<M::Place>) -> bool {
        let place = match &h.value {
            HostValue::Item(p) => p,
            HostValue::Varying { text, .. } => text,
        };
        match &h.external {
            Some(e) => e.kind.is_text() || e.kind.is_raw(),
            None => {
                let kind = self.m.kind(place);
                !kind.is_national() && !matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_))
            }
        }
    }

    /// For another precompiler than Pro*COBOL: see [`Executing::chars`].
    fn only_ascii(&self, bytes: &[u8], name: &str) -> Done<()> {
        match &self.encoding {
            Some(e) if !bytes.is_ascii() => wrong(format!("not supported: characters other than ASCII in {name}, as the source is in {e}, and the code page in which the database client takes the text of host variables is not known")),
            _ => Ok(()),
        }
    }

    /// In the runtime context of Pro*COBOL which CONTEXT USE gives, if there is one.
    fn in_context(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let Some(h) = &s.context else { return self.sql(s) };
        let handle = self.handle_of(h)?;
        if self.session.handles.get(&handle) != Some(&HandleKind::Context) {
            let text = short(&s.text);
            return wrong(format!("not supported: {text}, as the runtime context in {} of CONTEXT USE is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 12-6, E-15)", h.name));
        }
        let mut state = self.session.contexts.remove(&handle).unwrap_or_default();
        self.session.swap_context(&mut state);
        self.context = Some(handle);
        let result = self.sql(s);
        self.context = None;
        self.session.swap_context(&mut state);
        self.session.contexts.insert(handle, state);
        result
    }

    /// The handle in a host variable of a handle: a number for SQL-CONTEXT, else a pointer.
    fn handle_of(&self, h: &Host<M::Place>) -> Done<u64> {
        let HostValue::Item(p) = &h.value else { unreachable!("a handle is one item") };
        match self.m.kind(p) {
            Kind::Number(_) => Ok(self.number(p)?.to_integer().and_then(|n| u64::try_from(n).ok()).unwrap_or(0)),
            Kind::Pointer(pointer) => {
                let bytes = self.m.bytes(p)?;
                let mut all = [0u8; 8];
                let n = bytes.len().min(8);
                if pointer.is_little {
                    all[..n].copy_from_slice(&bytes[..n]);
                    Ok(u64::from_le_bytes(all))
                } else {
                    all[8 - n..].copy_from_slice(&bytes[bytes.len() - n..]);
                    Ok(u64::from_be_bytes(all))
                }
            }
            _ => unreachable!("a handle is a number or a pointer"),
        }
    }

    fn put_handle(&mut self, h: &Host<M::Place>, handle: u64) -> Done<()> {
        let HostValue::Item(p) = &h.value else { unreachable!("a handle is one item") };
        let value = match self.m.kind(p) {
            Kind::Number(_) => Value::Number(Decimal::new(handle as i128, 0)),
            Kind::Pointer(pointer) => {
                let size = self.m.size(p)?;
                let bytes = if pointer.is_little { handle.to_le_bytes() } else { handle.to_be_bytes() };
                let bytes = if pointer.is_little { bytes[..size.min(8)].to_vec() } else { bytes[8 - size.min(8)..].to_vec() };
                Value::Bytes(bytes)
            }
            _ => unreachable!("a handle is a number or a pointer"),
        };
        self.set_place(p, &value)
    }

    /// ALLOCATE, FREE, CONTEXT ALLOCATE, CONTEXT FREE and ENABLE THREADS of Pro*COBOL, which
    /// do not ask the database.
    fn handle_statement(&mut self, s: &Sql<M::Place>) -> Done<Result2> {
        let text = short(&s.text);
        match &s.action {
            SqlAction::EnableThreads => {
                if self.session.threads {
                    return wrong(format!("not supported: {text} for the second time: the manual says that it is executed only once, and that more than one is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 12-6, E-27)"));
                }
                if self.session.executed {
                    return wrong(format!("not supported: {text} after another executable SQL statement: the manual says that it must be before all others, but not what happens else (Pro*COBOL Programmer's Guide 10.2, 12-6, E-27)"));
                }
                self.session.threads = true;
            }
            SqlAction::Allocate { host, kind } => {
                // A table is taken as far as FOR says, or whole (13-6).
                for h in self.each_of(s, host)? {
                    self.session.last_handle += 1;
                    let handle = self.session.last_handle;
                    self.session.handles.insert(handle, *kind);
                    self.allocated(handle, *kind);
                    self.put_handle(&h, handle)?;
                    // With a database an internal LOB of ALLOCATE is empty there (13-5): it has
                    // an LOB of the database, which is of no table.
                    if self.lobs_on_database() {
                        if let Some(lob) = to_database::lob_kind(*kind).filter(|k| *k != database::LobKind::Bfile) {
                            if self.session.database.is_none() {
                                self.session.database = Some(database::open(self.description).or_else(wrong)?);
                            }
                            match self.on_database(s, database::LobOp::Initialize(handle, lob))? {
                                Ok(_) => self.set_held(handle, true),
                                Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
                            }
                        }
                    }
                }
            }
            SqlAction::Free { host, kind } => {
                for h in self.each_of(s, host)? {
                    let handle = self.handle_of(&h)?;
                    if self.session.handles.get(&handle) != Some(kind) {
                        let pages = if *kind == HandleKind::Context { "E-15" } else { "E-37" };
                        return wrong(format!("not supported: {text}, as {} is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, {pages})", h.name));
                    }
                    self.session.handles.remove(&handle);
                    self.session.locators.remove(&handle);
                    self.session.rowids.remove(&handle);
                    self.session.variables.remove(&handle);
                    // And the cursor of the database which a block opened for it.
                    if let Some(db) = self.session.database.as_mut() {
                        let _ = db.close(&to_database::variable_cursor(handle));
                        // And the LOB of the database of a locator.
                        let _ = db.lob(database::LobOp::Forget(handle));
                    }
                    // CONTEXT FREE puts a null pointer into it (E-15); of FREE the manual does not say so.
                    if *kind == HandleKind::Context {
                        self.session.contexts.remove(&handle);
                        self.session.last_rowids.remove(&handle);
                        self.put_handle(&h, 0)?;
                    }
                }
            }
            _ => unreachable!("it is a statement of a handle"),
        }
        Ok(Result2::default())
    }

    fn sql(&mut self, s: &Sql<M::Place>) -> Done<()> {
        // GET DIAGNOSTICS through ODBC tells of the statement before it, and "has no effect on the SQLCA or SQLSTATE,
        // SQLCODE" (ykl1742952515265 of Visual COBOL 12.0), so it ends apart; another statement replaces what it tells.
        let through_odbc = s.open_esql.is_some() && self.description.database.as_ref().is_some_and(|d| d.server.is_odbc());
        if through_odbc {
            if matches!(s.action, SqlAction::Execute) && to_odbc::is_diagnostics(&s.text) {
                return self.odbc_diagnostics(s);
            }
            self.session.odbc_diagnosed = None;
            self.session.odbc_kept = None;
            self.session.odbc_records.clear();
        }
        // What only changes a descriptor of ANSI dynamic SQL, or a handle of Pro*COBOL, does not
        // ask the database.
        let local = match s.action {
            SqlAction::AllocateDescriptor { .. } | SqlAction::DeallocateDescriptor { .. } | SqlAction::SetDescriptor { .. } | SqlAction::GetDescriptor { .. } => {
                Some(self.ansi_statement(s)?)
            }
            SqlAction::Allocate { .. } | SqlAction::Free { .. } | SqlAction::EnableThreads => Some(self.handle_statement(s)?),
            // A statement of LOBs reads or changes a LOB, so it needs a session (`Executing::logged_off`).
            SqlAction::Lob(ref l) => match {
                // Each takes AT (10.2, E-42 to E-50), whose database its session and its BFILEs are of.
                self.take_at(s, s.at.as_ref())?;
                self.logged_off(s, self.at.as_ref().map(|(_, name)| name.clone()))?
            } {
                Some(result) => Some(result),
                None => Some(self.lob_statement(s, l)?),
            },
            _ => None,
        };
        if let Some(result) = local {
            return self.ended_here(s, result);
        }
        let through;
        let (sqlda, mut entries) = (s.through.as_ref(), Vec::new());
        let s = match &s.through {
            None => s,
            Some((d, is_into)) => {
                let arrays = match &s.action {
                    SqlAction::Fetch { is_rowset: true, .. } => Arrays::All,
                    SqlAction::Fetch { .. } => Arrays::First,
                    SqlAction::ExecutePrepared { .. } if s.rows.is_some() => Arrays::Counted,
                    _ => Arrays::None,
                };
                let hosts;
                (hosts, entries) = self.in_sqlda(d, arrays, s.open_esql.is_some())?;
                // The number of rows must not be more than any of them has (FETCH).
                let most = hosts.iter().filter_map(|h| h.occurs).min();
                let rows = match (&s.rows, most) {
                    (rows, None) => rows.clone(),
                    (rows, Some(most)) => Some(SqlRows { most: Some(most), wanted: rows.as_ref().and_then(|r| r.wanted.clone()) }),
                };
                let (uses, into) = if *is_into { (s.uses.clone(), hosts) } else { ([s.uses.clone(), hosts].concat(), s.into.clone()) };
                through = Sql { uses, into, rows, through: None, ..s.clone() };
                &through
            }
        };
        if let Some(result) = self.none_processed(s, through_odbc)? {
            if through_odbc {
                // What GET DIAGNOSTICS tells of EXECUTE is that of the statement which it executes.
                let executed = match &s.action {
                    SqlAction::ExecutePrepared { name } => self.session.prepared.get(&(self.program.source, name.clone())).map(|(text, ..)| words(text)),
                    _ => None,
                };
                self.odbc_diagnosed(s, without_count(&executed.unwrap_or_else(|| words(&s.text))), &result)?;
            }
            return self.ended_here(s, result);
        }
        let of_for = self.for_of_pro_cobol(s)?;
        let (s, for_n) = match &of_for {
            Some((counted, n)) => (counted, Some(*n)),
            None => (s, None),
        };
        // FOR of 0 (and below 0 in the release 8.0), with which nothing is executed.
        let executes_none = for_n.is_some_and(|n| n <= 0);
        let description = self.description;
        // The codes of the characters of the text which it sends ([`Sql::codes`]): a text of
        // dynamic SQL has its own.
        let mut codes = s.codes.clone();
        // Why the bytes of some of its characters are not known ([`LastStatement::not_known`]).
        let mut not_known = s.bytes_not_known.clone();
        let dynamic = match &s.action {
            SqlAction::Prepare { from, .. } | SqlAction::ExecuteImmediate { from } => {
                let (text, its, why) = self.statement_text(s, from)?;
                (codes, not_known) = (its, why);
                Some(text)
            }
            _ => None,
        };
        // With the answers of a description an answer cannot stand for SET OPTION, which sets what the statements after it go
        // by; through ODBC `dynamic_allowed` refuses it.
        if let Some(text) = dynamic.as_deref().filter(|_| s.open_esql.is_some() && !through_odbc) {
            let w = words(text);
            if w.first().is_some_and(|w| w == "SET") && w.get(1).is_some_and(|w| w == "OPTION") {
                let verb = if matches!(s.action, SqlAction::Prepare { .. }) { "PREPARE" } else { "EXECUTE IMMEDIATE" };
                return wrong(format!("not supported yet: {verb} of SET OPTION, which is done only as a static statement (SET OPTION, zao1742952516965 of Visual COBOL 12.0): {}", short(&s.text)));
            }
        }
        // For how many rows it uses tables.
        let used = match (&s.rows, &s.action) {
            (None, _) | (_, SqlAction::Fetch { .. }) => None,
            _ if executes_none => None,
            (Some(_), _) if !s.into.is_empty() => None,
            (Some(_), _) => Some(self.row_count(s, None)?),
        };
        self.to_driver = through_odbc
            && match &s.action {
                SqlAction::ExecutePrepared { .. } | SqlAction::Open { .. } | SqlAction::Call => true,
                SqlAction::Execute => words(to_database::without_for(&s.text)).first().is_some_and(|w| ["SELECT", "INSERT", "UPDATE", "DELETE"].contains(&w.as_str())),
                _ => false,
            };
        if let Some(text) = self.dynamic_call_of(s).filter(|_| s.open_esql.is_some() && !executes_none) {
            self.ways_are_read(&text, &short(&s.text))?;
        }
        if let Some((d, is_into)) = sqlda {
            self.orders_of_sqlda(s, d, &entries, *is_into, used)?;
        }
        let mut values = match through_odbc && matches!(s.action, SqlAction::Call) {
            true => self.call_values(&s.uses, used)?,
            false if executes_none => Vec::new(),
            false => match self.dynamic_call_of(s).filter(|_| through_odbc) {
                Some(text) => self.dynamic_call_values(&text, &s.uses, used)?,
                None if s.open_esql.is_some() => self.host_values(&Self::asked_uses(&s.uses, &self.ways_of(s)), used)?,
                None => self.host_values(&s.uses, used)?,
            },
        };
        // What else it can be found by: the statement which it executes.
        let mut other = None;
        match &s.action {
            SqlAction::ExecuteImmediate { .. } => other = dynamic.clone(),
            // A database through ODBC prepares the text itself (`from_odbc`).
            SqlAction::Prepare { .. } if s.describes.is_some() || self.description.database.as_ref().is_some_and(|d| d.server.is_odbc()) => other = dynamic.clone(),
            // PREPARE of Pro*COBOL parses the text at the database, or executes a data definition statement.
            SqlAction::Prepare { .. } => other = dynamic.as_ref().filter(|t| self.parses_at_prepare(s, t)).cloned(),
            // Without a connection through ODBC they are -19701, whether the statement is prepared or not
            // (`from_odbc`): PREPARE before CONNECT was that too, and prepared nothing.
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } if self.unconnected(name) || self.is_unparsed(s, name) => {}
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } => (other, codes, not_known) = self.prepared(name).map(|(t, c, n)| (Some(t), c, n))?,
            SqlAction::Open { .. } => {
                // The host variable of FOR is not one of USING.
                let own = match s.rows.as_ref().and_then(|r| r.wanted.as_ref()) {
                    Some(SqlNumber::Host(_)) => s.uses.split_last().map_or(&s.uses[..], |(_, rest)| rest),
                    _ => &s.uses[..],
                };
                match &self.cursor().query {
                    Query::Prepared(name) if self.unconnected(name) || self.is_unparsed(s, name) => {}
                    Query::Prepared(name) => (other, codes, not_known) = self.prepared(name).map(|(t, c, n)| (Some(t), c, n))?,
                    Query::Text { text, uses, .. } if own.is_empty() => {
                        // Of a stored procedure of OpenESQL, what only comes back is not read: through ODBC the result and the
                        // parameters with OUT; with the answers the result, as `with` can have the parameters.
                        let is_call = s.open_esql.is_some() && to_odbc::is_open_esql_call(text);
                        // The result is known by its place: the same item can be a parameter too.
                        values.extend(match is_call {
                            true if through_odbc => self.call_values(uses, None)?,
                            true => {
                                let others: Vec<_> = uses.iter().filter(|h| h.way != HostWay::Result).cloned().collect();
                                let ways: Vec<_> = others.iter().map(|h| h.way).collect();
                                self.host_values(&Self::asked_uses(&others, &ways), None)?
                            }
                            false => self.host_values(uses, None)?,
                        });
                        other = Some(text.clone());
                    }
                    // USING gives the values of the host variables of the query, one for one. A table
                    // gives those of its elements, which go by the name of the host variable of the
                    // query (G 7-12, 9-21).
                    Query::Text { text, .. } => {
                        let name = &self.cursor().name;
                        let Some(declared) = &self.program.declared else { return wrong(format!("the declaration of the cursor {name} is not found")) };
                        if declared.len() != own.len() {
                            let (m, n) = (own.len(), declared.len());
                            return wrong(format!("not supported: OPEN {name} with {m} host variables in USING, but its query has {n}"));
                        }
                        let mut given = values.iter();
                        let mut renamed = Vec::with_capacity(values.len());
                        for (name, h) in declared.iter().zip(own) {
                            let count = if h.occurs.is_some() { used.unwrap_or(1) } else { 1 };
                            for i in 1..=count {
                                let Some((_, value)) = given.next() else { break };
                                let name = if h.occurs.is_some() { format!("{name}({i})") } else { name.clone() };
                                renamed.push((name, value.clone()));
                            }
                        }
                        renamed.extend(given.cloned());
                        values = renamed;
                        other = Some(text.clone());
                    }
                }
            }
            SqlAction::DescribeCursor { .. } => other = self.session.open.get(&self.cursor_key()).filter(|o| o.ended_by.is_none()).and_then(|o| o.query.clone()),
            _ => {}
        }
        // A cursor is at the database of its DECLARE, whose host variable has its value when the
        // cursor is opened.
        let at = match &s.action {
            SqlAction::Open { .. } => &self.cursor().at,
            _ => &s.at,
        };
        values.extend(self.take_at(s, at.as_ref())?);
        // After RELEASE only CONNECT begins a session again (`Executing::logged_off`). FETCH, CLOSE, GET NEXT RESULT SET and
        // DESCRIBE CURSOR have no AT: they are at the database of their cursor, which OPEN took (3-5).
        let session_at = match &s.action {
            action if action.at_its_cursor() => self.cursor_database(),
            _ => self.at.as_ref().map(|(_, name)| name.clone()),
        };
        if !words(&s.text).first().is_some_and(|w| w == "CONNECT") {
            if let Some(result) = self.logged_off(s, session_at)? {
                self.prepare_failed(s);
                return self.ended_here(s, result);
            }
        }
        self.not_freed(s)?;
        if let Some(result) = self.not_closed(s)? {
            return self.ended_here(s, result);
        }
        // OPEN of a statement which is no query executes it, as EXECUTE does.
        let executed = self.executed_by_open(s, other.as_deref());
        let (s, opens) = match &executed {
            Some(e) => (e, true),
            None => (s, false),
        };
        if let Some(result) = self.not_parsed(s)? {
            if opens && result.ending.code >= 0 {
                self.opened_by_execution(self.releases(s));
            }
            return self.ended_here(s, result);
        }
        if for_n.is_some() && matches!(s.action, SqlAction::Open { .. }) && other.as_deref().is_some_and(|t| !t.contains(PART)) {
            return wrong(format!(
                "not allowed: {}, as FOR of OPEN is only for a prepared statement which OPEN executes as EXECUTE does, not for a query (Pro*COBOL Programmer's Guide 10.2, E-52); leave FOR out",
                short(&s.text)
            ));
        }
        if let Some(result) = self.executes_query(s, other.as_deref(), for_n.is_some())? {
            return self.ended_here(s, result);
        }
        if let Some(n) = for_n.filter(|_| executes_none) {
            return self.executes_none(s, n, opens || matches!(s.action, SqlAction::Open { .. }));
        }
        if let Some(result) = self.no_descriptor(s)? {
            if opens || matches!(s.action, SqlAction::Open { .. }) {
                self.open_failed();
            }
            return self.ended_here(s, result);
        }
        // What the database does not parse at PREPARE needs a connection too (3-1).
        if s.oracle.is_some() && matches!(s.action, SqlAction::Prepare { .. }) && other.is_none() {
            if let Some(ending) = self.not_connected()? {
                self.session.last_message = ending.message.clone();
                self.session.last_message_chars = None;
                self.prepare_failed(s);
                return self.ended_here(s, Result2 { ending, ..Result2::default() });
            }
        }
        // Whether this PREPARE executes a data definition statement.
        let defines = matches!(s.action, SqlAction::Prepare { .. }) && s.oracle.is_some() && other.as_deref().is_some_and(defines_at_prepare);
        // The values of a descriptor of ANSI dynamic SQL, for the bind variables of the statement.
        let for_rows = match s.rows.as_ref().and_then(|r| r.wanted.as_ref()) {
            Some(n) => Some(self.sql_number(n)?),
            None => None,
        };
        let (inputs, _, _) = binds(other.as_deref().unwrap_or_default());
        let is_dynamic = matches!(s.action, SqlAction::ExecutePrepared { .. })
            || matches!(&s.action, SqlAction::Open { .. }) && matches!(self.cursor().query, Query::Prepared(_));
        if let Some(d) = &s.using_ansi {
            let o = s.oracle.unwrap_or_default();
            if matches!(s.action, SqlAction::Open { .. }) && !matches!(self.cursor().query, Query::Prepared(_)) {
                return wrong(format!("not supported: {}, as its cursor is not declared for a prepared statement (Pro*COBOL Programmer's Guide 10.2, 10-18)", short(&s.text)));
            }
            values = self.ansi_values(o, d, other.as_deref().unwrap_or_default(), &inputs, for_rows)?;
        } else if let Some(d) = &s.using_oracle {
            if matches!(s.action, SqlAction::Open { .. }) && !matches!(self.cursor().query, Query::Prepared(_)) {
                return wrong(format!("not supported: {}, as its cursor is not declared for a prepared statement (Pro*COBOL Programmer's Guide 11-22)", short(&s.text)));
            }
            values = self.oracle_values(d, other.as_deref().unwrap_or_default(), used)?;
        } else if s.oracle.is_some() && is_dynamic && !inputs.is_empty() && s.uses.is_empty() {
            let place = format!("not supported: {}, as the statement has bind variables but no USING: the manual says that this is an error at runtime, but not which (Pro*COBOL Programmer's Guide 10.2, 10-18)", short(&s.text));
            return wrong(refused_at(decide("USQ123", s), place));
        }
        if s.oracle.is_some() && is_dynamic {
            self.returning_into(s, other.as_deref().unwrap_or_default(), for_rows)?;
            // "Each place-holder ... must correspond to a host variable in the USING clause" (9-11), also where the answers tell what the
            // statement gives. Of a text known in part it is not known (`Executing::not_known`).
            // With a descriptor or an SQLDA, whose items are counted before, a host variable is only that of FOR.
            let by_descriptor = s.using_ansi.is_some() || s.using_oracle.is_some();
            if let Some(text) = other.as_deref().filter(|t| !by_descriptor && !s.uses.is_empty() && !t.contains(PART)) {
                if let Ok((_, names)) = database::bound_dynamic(text) {
                    if names.len() != s.uses.len() {
                        let hosts: Vec<&str> = s.uses.iter().map(|h| h.name.as_str()).collect();
                        return wrong(refused_at(decide("USQ123", s), to_database::not_one_for_one(text, &names, &hosts, &short(&s.text))));
                    }
                }
            }
        }
        let executes = match &s.action {
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => other.clone(),
            SqlAction::Fetch { .. } => self.session.open.get(&self.cursor_key()).and_then(|o| o.text.clone()),
            _ => None,
        };
        // What it executes is only known in part, so there is no answer for it.
        let partial = other.as_ref().is_some_and(|t| t.contains(PART));
        let given = texts_of(&values);
        let has_secret = cobaltite_rules::password::has_secret(&given);
        let shown = cobaltite_rules::password::in_values(&s.text, other.as_deref(), given);
        self.seen = Some(Seen { dynamic: dynamic.clone(), executes, values: shown, has_secret, code: None, partial, ending: None });
        if partial {
            // What it does is not known: it may lock rows (`Executing::copied_into`, T0508).
            if s.oracle.is_some() {
                self.lock_may_be_held();
            }
            self.session.cut_by_block = None;
            self.session.flags_not_known = None;
            return self.not_known(s, other.as_deref().unwrap_or_default());
        }
        self.session.unknown = None;
        self.session.cut_by_block = None;
        self.session.flags_not_known = None;
        self.source_bytes_kept(s)?;
        self.text_in_nls_lang(s)?;
        // Pro*COBOL: what must be done before a transaction is committed (13-7, 13-9), and which locators it can read (13-3).
        if s.oracle.is_some() {
            self.locators_of_session(s, other.as_deref(), used)?;
            let w = match &s.action {
                SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => words(other.as_deref().unwrap_or_default()),
                _ if defines => words(other.as_deref().unwrap_or_default()),
                _ => words(&s.text),
            };
            let commits = w.first().is_some_and(|f| f == "COMMIT" && !w.iter().any(|x| x == "FORCE")) || definition(&w).is_some();
            if commits {
                self.before_commit(s)?;
            }
        }
        // Only the database tells whether it executes this; an answer cannot stand for it.
        if let Some(why) = s.for_the_database.as_ref().filter(|_| !self.to_the_database(s, other.as_deref())) {
            return wrong(format!("not supported without a database: {}, as {why}, of which the manual tells nothing, so only the database of [database] decides", short(&s.text)));
        }
        if let Some(why) = s.open_esql.and_then(|_| self.autocommit_refused(&s.text)) {
            return wrong(format!("not supported: {}, {why}", short(&s.text)));
        }
        let setting = self.date_setting(s)?;
        let mut result = self.answered(s, other.as_deref(), &codes, &values)?;
        self.by_database = result.ending.from_database;
        if let Some(why) = s.refused_by_database.as_ref().filter(|_| result.ending.code >= 0) {
            let code = result.ending.code;
            let from = "SQL Language Reference 23, CREATE VIEW and DELETE";
            return wrong(format!("the answer gives SQLCODE {code}, but the database refuses this statement, as {why} ({from}), so it has to be an error: {}", short(&s.text)));
        }
        // Pro*COBOL: SQLERRMC "holds the message text for the error code stored in SQLCODE" (Pro*COBOL
        // Programmer's Guide 12.2, 8-9; the same in 8.0.5 and 26), and the code of the end of the rows
        // is +1403, or +100 with MODE=ANSI, "no data found" (8-13): "ORA-01403: no data found" in
        // Oracle Database Error Messages 8.0.5 (15-111), 11.2 (3-39), 12.2 (68-47) and 21 (72-59), in
        // the form of "Message Format" (12.2, 1-2); 8.1.5 to 9.2 print it without the colon, 10.1 to
        // 11.1 have no entry. An answer or the database may give its own.
        if s.oracle.is_some() && result.ending.message.is_none() && result.ending.code == not_found(self.description, s) {
            result.ending.message = Some("ORA-01403: no data found".into());
        }
        if let Some(message) = &result.ending.message {
            self.session.last_message = Some(message.clone());
            self.session.last_message_chars = result.ending.message_chars.clone();
        }
        // The text of the SQL statement which CALL "SQLGLS" gives (Pro*COBOL Programmer's Guide
        // 10.2, 8-16).
        let parsed = match &s.action {
            SqlAction::Prepare { .. } | SqlAction::ExecuteImmediate { .. } => dynamic.clone().or_else(|| other.clone()).unwrap_or_else(|| s.text.clone()),
            SqlAction::ExecutePrepared { .. } | SqlAction::Describe { .. } | SqlAction::Open { .. } => other.clone().unwrap_or_else(|| s.text.clone()),
            _ => s.text.clone(),
        };
        let function = sql_function_code(&parsed);
        self.session.last_statement = Some(LastStatement { text: parsed.clone(), codes: codes.clone(), not_known: not_known.clone(), code: function });
        self.parsed = Some(parsed);
        self.truncated = false;
        if !s.into.is_empty() {
            let is_table = s.into.iter().any(|h| h.occurs.is_some());
            // A row which has another number of columns than there are host variables: "The number of items
            // returned is the lesser of the two", with SQLWARN3 (Pro*COBOL Programmer's Guide 10.2, 8-9).
            if s.oracle.is_some() && result.rows.iter().any(|r| r.len() > s.into.len()) && !result.ending.warnings.contains(&3) {
                result.ending.warnings.push(3);
            }
            // What is refused in any row is refused before a host variable gets anything, up to where Pro*COBOL stops.
            for (i, row) in result.rows.iter().enumerate() {
                if !matches!(self.put_row(s, is_table.then_some(i as u64 + 1), row, true)?, Put::All) {
                    break;
                }
            }
            let mut stopped = None;
            for (i, row) in result.rows.iter().enumerate() {
                match self.put_row(s, is_table.then_some(i as u64 + 1), row, false)? {
                    Put::All => {}
                    other => {
                        stopped = Some((i, other));
                        break;
                    }
                }
            }
            if std::mem::take(&mut self.null_of_open_esql) {
                self.null_fetched(s, &mut result)?;
                stopped = None;
            }
            match stopped {
                None | Some((_, Put::All)) => {}
                Some((_, Put::Null)) => {
                    let warnings = std::mem::take(&mut result.ending.warnings);
                    result = self.null_without_indicator(s)?;
                    result.ending.warnings = warnings;
                }
                Some((i, error @ (Put::TooLarge(_) | Put::NoNumber(_)))) => {
                    // "Processing stops at the row that caused the error, so SQLERRD(3) gives the number of rows
                    // processed successfully" (7-6): with those of the FETCHes before, a running total (8-6). For
                    // others than host tables it is undefined after an error (8-9), the point USQ118 (`oracle_count`).
                    let count = result.count.filter(|_| is_table).map(|n| n - (result.rows.len() - i));
                    let warnings = std::mem::take(&mut result.ending.warnings);
                    let ended = match error {
                        Put::TooLarge(code) => too_large(code),
                        Put::NoNumber(ending) => *ending,
                        Put::All | Put::Null => unreachable!("no error of a number"),
                    };
                    let ending = Ending { warnings, from_database: result.ending.from_database, ..ended };
                    result = Result2 { ending, count, ..Result2::default() };
                    self.stopped_at_a_row(s)?;
                }
            }
        }
        // Or into the items of a descriptor of ANSI dynamic SQL.
        if let (Some(d), Some(o)) = (&s.into_ansi, s.oracle) {
            if !self.ansi_put_rows(s, o, d, &result.rows, for_rows)? {
                result = self.null_without_indicator(s)?;
            }
        }
        // Or into the buffers which the SQLDA of Oracle dynamic SQL Method 4 addresses.
        if let Some(d) = &s.into_oracle {
            let is_table = s.rows.is_some();
            let mut is_null = false;
            // As for host variables: first what is refused in any row.
            for is_check in [true, false] {
                for (i, row) in result.rows.iter().enumerate() {
                    if !self.oracle_put_row(s, d, is_table.then_some(i as u64 + 1), row, is_check)? {
                        is_null = true;
                        break;
                    }
                }
            }
            if is_null {
                result = self.null_without_indicator(s)?;
            }
        }
        let code = result.ending.code;
        if let Some(setting) = setting.filter(|_| code >= 0) {
            self.session.source_dates.entry(self.program.source).or_default().take(setting);
            self.session.run_dates.take(setting);
        }
        if s.open_esql.is_some() && code >= 0 && asks_for_traces(&s.text) {
            warn(NO_TRACE);
        }
        let what = match &s.action {
            SqlAction::Prepare { .. } | SqlAction::Describe { .. } | SqlAction::DescribeCursor { .. } => words(&s.text),
            _ => words(other.as_deref().unwrap_or(&s.text)),
        };
        let what = without_count(&what);
        let is = |words: &[String], word: &str| words.first().is_some_and(|w| w == word);
        let has = |word: &str| what.iter().any(|w| w == word);
        // Each of them is a row, or as many as the statement has, whatever there is for other statements.
        if let (Some(n), Some(rows)) = (used.filter(|_| code == 0), rows_of_insert(what)) {
            if result.is_other || result.ending.rows.is_none() {
                result.ending.rows = Some(n as i32 * rows as i32);
            }
        }
        // The ROWID of the last row which it inserted, updated or selected, in its runtime
        // context, which CALL "SQLROWIDGET" gives (4-27). That of a statement which found no
        // row, or ended with an error, the manual does not tell.
        if s.oracle.is_some() {
            let of_rows = matches!(s.action, SqlAction::Fetch { .. } | SqlAction::FetchVariable { .. }) || ["INSERT", "UPDATE", "DELETE", "MERGE", "SELECT"].iter().any(|w| is(what, w));
            if of_rows || result.ending.rowid.is_some() {
                let text = short(&s.text);
                let last = match &result.ending.rowid {
                    _ if code < 0 => Err(format!("{text}, which ended with an error")),
                    _ if code == not_found(description, s) => Err(format!("{text}, which found no row")),
                    Some(rowid) => Ok(rowid.clone()),
                    None if self.description.database.is_some() => Err(format!("{text}, for which the database gave no ROWID")),
                    None => Err(format!("{text}, whose answer in the description of the input has no `rowid`")),
                };
                self.session.last_rowids.insert(self.context.unwrap_or(0), last);
            }
        }
        if let (Some(d), true) = (&s.describes, code >= 0) {
            let Some(columns) = &result.columns else {
                return wrong(format!("the description of the input needs an answer with `columns` for {}", short(&s.text)));
            };
            self.describe(d, columns)?;
        }
        if let (Some((d, is_input)), true) = (&s.describes_ansi, code >= 0) {
            if let Some(error) = self.ansi_describe(s, d, *is_input, other.as_deref().unwrap_or_default(), result.columns.as_deref())? {
                result = self.ansi_error(error);
            }
        }
        if let (Some((d, is_bind)), true) = (&s.describes_oracle, code >= 0) {
            self.oracle_describe(s, d, *is_bind, other.as_deref().unwrap_or_default(), result.columns.as_deref())?;
        }
        if through_odbc {
            self.odbc_diagnosed(s, what, &result)?;
        }
        // What the program gets, and WHENEVER goes by, is what the error map makes of it.
        self.map_errors(s, &mut result.ending)?;
        let doubts = self.flags_in_doubt(s, &mut result.ending);
        self.tell(&result, what, s, doubts)?;
        let ending = result.ending.clone();
        // For Pro*COBOL SQLWARNING is also when SQLWARN0 is set (8-11): a text was cut, or the answer
        // sets a flag.
        let warned = s.oracle.is_some() && (self.truncated || !result.ending.warnings.is_empty());
        self.session.outcome = outcome(description, s, &result.ending, warned)?;
        if let (SqlAction::Prepare { .. }, Some(_), true) = (&s.action, s.oracle, code < 0) {
            self.prepare_failed(s);
        } else if let SqlAction::Prepare { name, .. } = &s.action {
            let key = (self.program.source, name.clone());
            self.session.freed.remove(&key);
            self.session.unparsed.remove(&key);
            self.session.defined.remove(&key);
            self.session.ended.remove(&key);
            self.session.released.remove(&key);
            if defines {
                self.session.defined.insert(key.clone(), Defined::default());
            }
            if s.oracle.is_some() {
                self.prepared_again(name);
            }
            match dynamic {
                Some(text) if code >= 0 => {
                    self.session.prepared_at.insert(key.clone(), self.at.as_ref().map(|(_, name)| name.clone()));
                    self.session.prepared.insert(key, (text, codes, not_known))
                }
                _ => {
                    self.session.prepared_at.remove(&key);
                    self.session.prepared.remove(&key)
                }
            };
        }
        // Whether cursors are still open after this depends on the database. ROLLBACK TO a
        // savepoint, with the word SAVEPOINT or without it as Pro*COBOL has it, and ROLLBACK
        // FORCE of Pro*COBOL do not end the current transaction (Pro*COBOL Programmer's Guide
        // 10.2, E-56, E-57); nor does COMMIT FORCE, which "commits only the specified transaction
        // and does not affect your current transaction" (3-17, E-11). There a data definition
        // statement commits before and after itself, whether it fails or not (3-11, E-57).
        // A statement which may have locked rows (T0508; `Executing::copied_into`).
        if s.oracle.is_some() && !lob::cannot_lock(what) {
            self.lock_may_be_held();
        }
        let definition = match defines {
            true => definition(&words(other.as_deref().unwrap_or_default())),
            false => definition(what),
        }
        .filter(|_| s.oracle.is_some());
        let ended_by = match () {
            // "transaction rolled back" (Database Error Messages 19, 73-63), whatever the statement was.
            _ if s.oracle.is_some() && code == -2091 => Some("ROLLBACK"),
            _ if definition.is_some() => definition,
            _ if code < 0 => None,
            _ if is(what, "COMMIT") && !has("FORCE") => Some("COMMIT"),
            _ if is(what, "ROLLBACK") && !what.iter().any(|w| ["SAVEPOINT", "TO", "FORCE"].contains(&w.as_str())) => Some("ROLLBACK"),
            _ => None,
        };
        if let Some(by) = ended_by {
            let database = self.at.as_ref().map(|(_, name)| name.clone());
            self.session.closes_cursors(by, by == "ROLLBACK", s.oracle, s.open_esql, Some(&database));
            self.transaction_ended(database, by == "ROLLBACK");
        }
        // What ended the transaction for the prepared statements of the connection (`Executing::not_parsed`): also a block whose text
        // shows it, unless it did not compile (ORA-06550), and REQUEST END, which rolls back (26, 5.10).
        if let Some(o) = s.oracle {
            let by = match ended_by {
                Some(_) if code == -2091 => Some("the rollback of ORA-02091".to_string()),
                Some(by) => Some(by.to_string()),
                None if code != -6550 && block_ends_transaction(what) => Some("a block of PL/SQL with COMMIT, ROLLBACK or a data definition statement in its text".to_string()),
                None if code >= 0 && is(what, "REQUEST") && has("END") => Some("REQUEST END".to_string()),
                None => None,
            };
            if let Some(by) = by {
                let own = match &s.action {
                    SqlAction::Prepare { name, .. } => Some((self.program.source, name.clone())),
                    _ => None,
                };
                self.session.statements_ended(self.at.as_ref().map(|(_, name)| name.as_str()), &by, o.mode == Mode::Ansi, own.as_ref());
            }
        }
        if let Some(o) = s.open_esql {
            if code >= 0 && !through_odbc {
                self.connections_after(s, what, &texts_of(&values));
            }
            self.autocommits(o, what, code, ended_by.is_some());
        }
        // REQUEST END rolls back a transaction which is not committed, and REQUEST BEGIN replaces the
        // connection by a new one if a planned maintenance was notified or the connection does not
        // answer (Pro*COBOL Programmer's Guide 26, 5.10). Whether either happens only the database
        // knows: so the cursors may be closed, as by ROLLBACK after REQUEST END and all of them after
        // REQUEST BEGIN, and the locators of LOBs of tables are no more known to be for them. ROLLBACK discards a LOB which is open (10.2, 13-9), so
        // whether one still is is not known.
        if s.oracle.is_some() && is(what, "REQUEST") && code >= 0 {
            let by = if has("BEGIN") { "REQUEST BEGIN" } else { "REQUEST END" };
            if self.lob_is_open() {
                let why = "which may roll back the transaction or replace the connection (Pro*COBOL Programmer's Guide 26, 5.10), and ROLLBACK discards an open LOB (10.2, 13-9), but whether that happens only the database knows";
                return wrong(format!("not supported: {by} while a LOB is open, {why}"));
            }
            let database = self.at.as_ref().map(|(_, name)| name.clone());
            // A new connection has none of the cursors of the old one.
            let oracle = if by == "REQUEST BEGIN" { None } else { s.oracle };
            self.session.closes_cursors(by, true, oracle, None, Some(&database));
            self.transaction_ended(database, false);
            // REQUEST BEGIN replaces the connection only when it cannot be used (26, 5.10); else the transaction goes
            // on, with the rows it locked: whether one is locked only the database knows (`Executing::copied_into`,
            // `Executing::opened_without_transaction`, T0523). REQUEST END rolls it back.
            if by == "REQUEST BEGIN" {
                self.lock_may_be_held();
            }
        }
        // A session of the database begins with CONNECT and ends with COMMIT or ROLLBACK ...
        // RELEASE; REQUEST BEGIN may replace it (26, 5.10): what FILE CLOSE ALL depends on
        // (`Executing::session_changed`).
        if s.oracle.is_some() && code >= 0 {
            let database = self.at.as_ref().map(|(_, name)| name.clone());
            if is(what, "CONNECT") {
                self.session_changed(database, lob::SessionChange::Began);
            } else if (is(what, "COMMIT") || is(what, "ROLLBACK")) && has("RELEASE") {
                self.frees(&database);
                self.session_changed(database, lob::SessionChange::Ended);
            } else if is(what, "REQUEST") && has("BEGIN") {
                self.session_changed(database, lob::SessionChange::Maybe);
            }
        }
        if opens && code >= 0 {
            self.opened_by_execution(self.releases(s));
        }
        // Executed with RELEASE_CURSOR=YES: "the parsed statement lost" (Pro*COBOL Programmer's Guide 10.2, C-8), whether it ended well
        // or not. That of a cursor is lost with its CLOSE, or with an OPEN which ended with an error, after which none is open. A data
        // definition statement is executed by PREPARE (USQ122).
        let ran = match &s.action {
            SqlAction::ExecutePrepared { name } if !opens || code < 0 => Some(name.clone()),
            SqlAction::Open { .. } if code < 0 => match &self.cursor().query {
                Query::Prepared(name) => Some(name.clone()),
                Query::Text { .. } => None,
            },
            _ => None,
        };
        if let Some(key) = ran.map(|name| (self.program.source, name)) {
            if code != -1012 && self.releases(s) && !self.session.defined.contains_key(&key) {
                self.session.released.insert(key);
            }
        }
        if s.oracle.is_some() && code < 0 && (opens || matches!(s.action, SqlAction::Open { .. })) {
            self.open_failed();
        }
        if let Some(seen) = &mut self.seen {
            seen.code = Some(code);
            seen.ending = Some(ending);
        }
        Ok(())
    }

    /// Pro*COBOL: OPEN of a cursor of a prepared statement which is no query, as the EXECUTE of that statement: "With
    /// non-queries, OPENing the cursor executes the dynamic SQL statement" (Pro*COBOL Programmer's Guide 10.2, 11-22), with
    /// the host variables or the descriptor of USING (11-25). SQLERRD(3) is the rows processed (8-9), which Sample Programs
    /// 10 and 12 show after it. `None` for a query, whose rows OPEN identifies.
    fn executed_by_open(&self, s: &Sql<M::Place>, other: Option<&str>) -> Option<Sql<M::Place>> {
        if s.oracle.is_none() || !matches!(s.action, SqlAction::Open { .. }) {
            return None;
        }
        let Query::Prepared(name) = &self.cursor().query else { return None };
        // Without a text the PREPARE failed (`Executing::not_parsed`), whatever its text was. Of a text known only in part
        // OPEN tells that (`Executing::not_known`): it may be a query.
        let text = other?;
        if words(text).is_empty() || is_query(text) || text.contains(PART) {
            return None;
        }
        Some(Sql { action: SqlAction::ExecutePrepared { name: name.clone() }, at: self.cursor().at.clone(), ..s.clone() })
    }

    /// The cursor is open after `Executing::executed_by_open`: CLOSE closes it, and it has no rows for a FETCH
    /// (`Executing::not_closed`).
    fn opened_by_execution(&mut self, releases: bool) {
        let key = self.cursor_key();
        // Of a query which it was open for, with MODE=ORACLE (Table 6-4).
        if let Some(db) = self.session.database.as_mut() {
            let _ = db.close(&to_database::cursor_name(self.context, &key));
        }
        let statement = match &self.cursor().query {
            Query::Prepared(name) => Some(name.clone()),
            Query::Text { .. } => None,
        };
        let (holds, database) = (self.cursor().holds, self.at.as_ref().map(|(_, name)| name.clone()));
        let open = Open {
            text: None,
            statement,
            rows: Rc::new([]),
            at: vec![At::row(0)],
            size: 1,
            fetched: 0,
            holds,
            for_update: false,
            ended_by: None,
            closed: false,
            unsettled: false,
            stopped: false,
            database,
            query: None,
            connection: None,
            result_sets: Default::default(),
            nationals: None,
            executed: true,
            stale: false,
            releases,
        };
        self.session.closed.remove(&key);
        self.session.open.insert(key, open);
    }

    /// OpenESQL: what SET OPTION of dates and times sets when it ends well (`date_options`), or `None` for another statement.
    /// Refused before anything of it runs: the points USQ099, DEFAULT where the directive gave another format than its
    /// default, and USQ100, TIME EXTERNAL; and what the pages do not have.
    fn date_setting(&self, s: &Sql<M::Place>) -> Done<Option<date_options::Setting>> {
        let Some(directives) = self.directives.filter(|_| matches!(s.action, SqlAction::Execute)) else { return Ok(None) };
        match date_options::asked(&s.text, &directives) {
            None => Ok(None),
            Some(date_options::Asked::Set(setting)) => Ok(Some(setting)),
            Some(date_options::Asked::Not(why)) => wrong(why),
            Some(date_options::Asked::Default(setting, place)) => match self.decide("USQ099") {
                Ok(Decision::Accept { notice, .. }) => {
                    cobaltite_rules::unspecified::note(&notice);
                    Ok(Some(setting))
                }
                decision => wrong(refused_at(decision, place)),
            },
            // Through ODBC the driver is asked (to_odbc.rs).
            Some(date_options::Asked::ByServer(_)) if self.description.database.as_ref().is_some_and(|d| d.server.is_odbc()) => Ok(Some(date_options::Setting::DetectDateByServer)),
            Some(date_options::Asked::ByServer(why)) => wrong(why),
            Some(date_options::Asked::External(place)) => wrong(refused_at(self.decide("USQ100"), place)),
        }
    }

    /// OpenESQL: `name` gets or sends otherwise (`what`) a date, a time or a timestamp by what SET OPTION set in another
    /// source file than by what is set in the source file of the statement: the point USQ098. Accepted, the source file.
    fn dates_of_the_source(&self, name: &str, what: &str) -> Done<()> {
        match self.decide("USQ098") {
            Ok(Decision::Accept { notice, .. }) => {
                cobaltite_rules::unspecified::note(&notice);
                Ok(())
            }
            decision => {
                let place = format!(
                    "not supported: a date, a time or a timestamp {what} {}, for which SET OPTION in another source file of the run unit set another DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP or DETECTDATE than there is in this one, as no page says whether SET OPTION is for its source file, as the directives are, or for the run unit (SET OPTION, zao1742952516965 of Visual COBOL 12.0)",
                    name.trim_start_matches(':')
                );
                wrong(refused_at(decision, place))
            }
        }
    }

    /// OpenESQL: a statement with FOR :host_integer of 0 or less: "If the value of the FOR clause variable is less than or
    /// equal to zero, no rows are processed" (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0 and Enterprise Developer 2.3;
    /// dbhost.htm of Net Express and Server Express), so nothing is executed. Which SQLCODE it gives no page says, the point USQ103:
    /// refused; accepted, 100 and 02000 with SQLERRD(3) 0. `None` where there are rows to process, and for a FETCH of a cursor
    /// which is not open, which is refused further on. Through ODBC without a connection it is -19701 as any other.
    fn none_processed(&mut self, s: &Sql<M::Place>, through_odbc: bool) -> Done<Option<Result2>> {
        let Some(wanted) = s.open_esql.and(s.rows.as_ref()).and_then(|r| r.wanted.as_ref()) else { return Ok(None) };
        if matches!(s.action, SqlAction::Fetch { .. }) && self.session.open.get(&self.cursor_key()).is_none_or(|o| o.ended_by.is_some()) {
            return Ok(None);
        }
        let n = self.sql_number(wanted)?;
        if n > 0 {
            return Ok(None);
        }
        if through_odbc && self.session.odbc.as_deref().is_none_or(|o| o.names().is_empty()) {
            let answer = self.own_code(s, -19701, "NULL connection name")?;
            return Ok(Some(Result2 { ending: answer.ending, ..Result2::default() }));
        }
        match self.decide("USQ103") {
            Ok(Decision::Accept { notice, .. }) => {
                cobaltite_rules::unspecified::note(&notice);
                let ending = Ending { code: 100, state: Some("02000".into()), rows: Some(0), ..Ending::default() };
                Ok(Some(Result2 { ending, count: Some(0), ..Result2::default() }))
            }
            decision => {
                let place = format!(
                    "not supported: FOR with the value {n}, with which no rows are processed (BKDBDBHOSTU002 of Visual COBOL 11.0), as no page of OpenESQL gives the SQLCODE of a statement which processes none for that: {}",
                    short(&s.text)
                );
                wrong(refused_at(decision, place))
            }
        }
    }

    /// Pro*COBOL: a statement with FOR and without a descriptor or an SQLDA, as it is executed, and the number of FOR; `None` for another.
    ///
    /// - The number is taken here, and its host variable is no more one of those of USING, whose place-holders go by their places (9-11).
    ///   Those of a static statement go by their names, so there it stays.
    /// - FOR "limits the number of times the statement is executed" where it has tables (10.2, E-30, E-41): with single items the statement
    ///   is executed once, as without FOR.
    /// - Below 0 from 8.1 on "will result in unpredictable behavior" (10.2, 7-13), so it is refused. The release 8.0 has it with 0: "no
    ///   rows are processed" (8.0.5, 10-12).
    fn for_of_pro_cobol(&self, s: &Sql<M::Place>) -> Done<Option<(Sql<M::Place>, i64)>> {
        let Some(o) = s.oracle else { return Ok(None) };
        let by_descriptor = s.using_ansi.is_some() || s.into_ansi.is_some() || s.using_oracle.is_some() || s.into_oracle.is_some();
        let Some(rows) = s.rows.as_ref().filter(|_| !by_descriptor) else { return Ok(None) };
        let Some(wanted) = &rows.wanted else { return Ok(None) };
        let n = self.sql_number(wanted)?;
        if n < 0 && o.release >= 801 {
            return wrong(format!("not supported: {}, as FOR has the value {n}, and a negative one \"will result in unpredictable behavior\" (Pro*COBOL Programmer's Guide 10.2, 7-13)", short(&s.text)));
        }
        let mut uses = s.uses.clone();
        if matches!(s.action, SqlAction::ExecutePrepared { .. } | SqlAction::Open { .. }) && matches!(wanted, SqlNumber::Host(_)) {
            // It is the last one (`Lowerer::sql` of cobaltite-ir).
            uses.pop();
        }
        let has_tables = uses.iter().chain(&s.into).any(|h| h.occurs.is_some());
        let rows = has_tables.then(|| SqlRows { most: rows.most, wanted: Some(SqlNumber::Constant(n)) });
        Ok(Some((Sql { uses, rows, ..s.clone() }, n)))
    }

    /// Pro*COBOL: the end of a statement whose FOR is `n`, 0 or less: "no rows are processed" (Programmer's Guide 8.0.5, 10-12), so
    /// nothing is sent, and the host variables and the place of a cursor stay. What the SQLCA has then no page tells, the point USQ138:
    /// refused, the program goes on and ends where it looks at the SQLCA, or here if WHENEVER does; accepted, 0 with SQLSTATE 00000 and
    /// SQLERRD(3) 0. An OPEN is refused at every level, as no page tells whether the cursor is open.
    fn executes_none(&mut self, s: &Sql<M::Place>, n: i64, is_open: bool) -> Done<()> {
        if is_open {
            let text = short(&s.text);
            return wrong(format!("not supported: {text}, as FOR has the value {n}, with which nothing is executed (Pro*COBOL Programmer's Guide 8.0.5, 10-12), and no page tells whether the cursor is open then, so no level of USQ138 accepts it"));
        }
        let decision = self.decide("USQ138");
        if let Ok(Decision::Accept { value, notice }) = &decision {
            if *value == "success-of-no-rows" {
                cobaltite_rules::unspecified::note(notice);
                let ending = Ending { rows: Some(0), ..Ending::default() };
                return self.ended_here(s, Result2 { ending, count: Some(0), ..Result2::default() });
            }
        }
        let place = format!("{}, which was not executed, as FOR has the value {n} (\"no rows are processed\", Pro*COBOL Programmer's Guide 8.0.5, 10-12), and what the SQLCA has then no page tells", short(&s.text));
        let why = refused_at(decision, place);
        self.seen = Some(Seen::default());
        self.session.unknown = Some(why.clone());
        self.session.cut_by_block = None;
        self.session.flags_not_known = None;
        self.session.outcome = None;
        let (area, uses): (&SqlArea<M::Place>, _) = (self.program.area, self.program.uses);
        // SQLCODE is not among what `AreasUse` tells: it is marked in any case (`cobaltite_ir::unknown::can_arise`).
        let numbers = [(&area.code, true), (&area.own_code, true), (&area.state, uses.state), (&area.own_state, uses.state), (&area.count, uses.count), (&area.total, uses.total), (&area.offset, uses.offset), (&area.warnings, uses.warnings)];
        let message = area.message.iter().flat_map(|(length, text)| [(length, uses.message), (text, uses.message)]);
        for (p, looks) in numbers.into_iter().filter_map(|(p, looks)| Some((p.as_ref()?, looks))).chain(message) {
            self.sqlca_not_known(p, looks, &why)?;
        }
        if uses.reserved {
            for p in &area.reserved {
                self.set_place(p, &Value::Number(Decimal::new(0, 0)))?;
            }
        }
        Ok(())
    }

    /// `self.at` of the database of AT `at`, if any: its name as it is written, or the characters of its host variable,
    /// whose name and value are given back for the values of the statement.
    fn take_at(&mut self, s: &Sql<M::Place>, at: Option<&SqlText<M::Place>>) -> Done<Option<(String, Option<HostSent>)>> {
        let (at, value) = match at {
            None => (None, None),
            Some(SqlText::Literal(name)) => (Some((format!("AT {name}"), name.clone())), None),
            Some(SqlText::Host(h)) => {
                let Some(name) = self.host_value(h)? else {
                    return wrong(format!("the database of AT {} is NULL: {}", h.name, short(&s.text)));
                };
                let named = name.text.trim().to_uppercase();
                (Some((format!("AT {}", h.name), named)), Some((h.name.clone(), Some(name))))
            }
        };
        // An empty name is the default connection (Pro*COBOL Programmer's Guide 10.2, E-56).
        self.at = at.filter(|(_, name)| s.oracle.is_none() || !name.is_empty());
        Ok(value)
    }

    /// OpenESQL: an OPEN which failed has closed the cursor if it was open, as NOCHECKDUPCURSOR "automatically closes the cursor and
    /// then re-opens it" (ssm1742952490517 of Visual COBOL 12.0); -19516, "Cursor is duplicated", closes nothing. The driver may have it
    /// open still, where the server gave the error before the OPEN went to it (`from_odbc`).
    fn closed_by_failed_open(&mut self, key: &(usize, String)) {
        if let Some(open) = self.session.open.get_mut(key).filter(|o| !o.closed) {
            (open.ended_by, open.closed) = (Some(connections::FAILED_OPEN), true);
        }
        if let Some(db) = self.session.odbc.as_deref_mut() {
            db.close(&format!("{} {}", key.0, key.1));
        }
    }

    /// Why DESCRIBE CURSOR is refused, where its cursor is not open for certain ([`connections::not_described`]).
    fn not_described(&self, s: &Sql<M::Place>) -> Option<String> {
        if !matches!(s.action, SqlAction::DescribeCursor { .. }) {
            return None;
        }
        let key = self.cursor_key();
        let ended = match self.session.open.get(&key) {
            Some(open) => Some((open.ended_by?, open.closed)),
            None => None,
        };
        Some(connections::not_described(&key.1, ended, &short(&s.text)))
    }

    /// The database of the cursor of FETCH, CLOSE or GET NEXT RESULT SET: that which OPEN took, or that of its DECLARE
    /// when it is not open and names it as it is written; `None` for the default one.
    fn cursor_database(&self) -> Option<String> {
        match self.session.open.get(&self.cursor_key()) {
            Some(open) => open.database.clone(),
            None => match &self.cursor().at {
                Some(SqlText::Literal(name)) => Some(name.clone()),
                _ => None,
            },
        }
    }

    /// The end of a statement which got `result` without the answers and the database: one which only changes a
    /// descriptor of ANSI dynamic SQL or a handle, a statement of LOBs, or one after RELEASE ([`Executing::logged_off`]).
    fn ended_here(&mut self, s: &Sql<M::Place>, mut result: Result2) -> Done<()> {
        let what = words(&s.text);
        self.seen = Some(Seen { dynamic: None, executes: None, values: Vec::new(), has_secret: false, code: None, partial: false, ending: None });
        self.session.unknown = None;
        self.session.cut_by_block = None;
        self.session.flags_not_known = None;
        self.map_errors(s, &mut result.ending)?;
        self.tell(&result, &what, s, Vec::new())?;
        if let Some(seen) = &mut self.seen {
            seen.ending = Some(result.ending.clone());
        }
        self.session.outcome = outcome(self.description, s, &result.ending, false)?;
        Ok(())
    }

    /// Pro*COBOL: a statement at the database `at` (AT, `None` for the default one) of the runtime context, after COMMIT or
    /// ROLLBACK ... RELEASE logged off that database and before CONNECT logged on again. RELEASE "logs off the
    /// database" (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12), and a program "must log on to Oracle before querying or
    /// manipulating data" (3-1), but no page says what such a statement gives: the point USQ067, refused before anything
    /// is sent. With `unguaranteed` it ends with ORA-01012 "not logged on", whose cause is "A host language program
    /// issued an Oracle call ... without being logged on to Oracle" (Oracle Database Error Messages 8.0.5, 15-73; 19 and
    /// 21, 72-15), and executes nothing; that text is of NLS_LANG in AMERICAN, so with another language it is refused
    /// at every level. `None` when the session is there.
    ///
    /// The statements which need no session do not ask: CONNECT, which logs on (3-1), and those which only allocate or
    /// free memory or move values between a descriptor and host variables, ALLOCATE, FREE, CONTEXT ALLOCATE, CONTEXT
    /// FREE, ENABLE THREADS and the statements of descriptors of ANSI dynamic SQL (Table E-2, E-3), which the examples
    /// of 12-8 execute before CONNECT, as ENABLE THREADS has to be the first executable statement (12-6). The
    /// declarations, WHENEVER and CONTEXT USE do not reach run time.
    fn logged_off(&mut self, s: &Sql<M::Place>, at: Option<String>) -> Done<Option<Result2>> {
        if s.oracle.is_none() || !self.session.files_released.contains(&(self.context, at)) {
            return Ok(None);
        }
        let place = format!(
            "not supported: {}, as COMMIT or ROLLBACK ... RELEASE logged off the database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and no CONNECT followed: a program must log on before it queries or changes data (3-1), but no page says what a statement gives then",
            short(&s.text)
        );
        match self.decide("USQ067") {
            Ok(Decision::Accept { value, notice }) if value == "ora-01012" => {
                let language = database::session_nls(self.description).or_else(wrong)?.map(|n| n.language);
                if let Some(language) = language.filter(|l| l != "AMERICAN") {
                    return wrong(format!("{place} (USQ067: the text of ORA-01012 is that of the Error Messages manual, \"{NOT_LOGGED_ON}\"; its text in {language}, which NLS_LANG asks for, is not known)"));
                }
                cobaltite_rules::unspecified::note(&notice);
                let ending = Ending { code: -1012, state: Some(database::state_of_ora(1012).into()), message: Some(NOT_LOGGED_ON.into()), ..Ending::default() };
                self.session.last_message = Some(NOT_LOGGED_ON.into());
                self.session.last_message_chars = None;
                Ok(Some(Result2 { ending, ..Result2::default() }))
            }
            decision => wrong(refused_at(decision, place)),
        }
    }

    /// Pro*COBOL: COMMIT or ROLLBACK ... RELEASE of the database `database` (`None` for the default one) in the
    /// runtime context in use "logs off the database" and frees its cursors (Pro*COBOL Programmer's Guide 10.2,
    /// 3-11, 3-12), and with Method 2 a statement has to be prepared again after "you log off and reconnect" (9-10).
    /// So the cursors open at that database are marked as freed by RELEASE, and the statements prepared at it as
    /// freed, until OPEN or PREPARE again (`Executing::not_freed`). Their entries are kept, so that until CONNECT a
    /// statement of them is still the point USQ067 at their database. The cursor variables need nothing more:
    /// COMMIT and ROLLBACK already leave them closed or not as only an answer of the description can tell
    /// (`Session::closes_cursors`), and the database forgets them with the connection.
    fn frees(&mut self, database: &Option<String>) {
        for open in self.session.open.values_mut().filter(|o| o.database == *database) {
            open.ended_by = Some(RELEASED);
            open.unsettled = false;
        }
        // A cursor which CLOSE closed is no more known to the session either: its CLOSE after CONNECT is that of a cursor
        // which was not opened (`Executing::not_closed`).
        self.session.closed.retain(|_, at| at != database);
        let freed: Vec<(usize, String)> = self.session.open.iter().filter(|(_, o)| o.ended_by == Some(RELEASED)).map(|(k, _)| k.clone()).collect();
        for key in freed {
            self.session.current_rows.remove(&key);
        }
        let prepared: Vec<(usize, String)> = self.session.prepared_at.iter().filter(|(_, at)| *at == database).map(|(k, _)| k.clone()).collect();
        self.session.freed.extend(prepared);
    }

    /// Pro*COBOL: refuses a statement of a cursor or a prepared statement which RELEASE freed (`Executing::frees`) and
    /// which was not opened or prepared again: FETCH and CLOSE of such a cursor, EXECUTE and DESCRIBE of such a
    /// statement and OPEN of a cursor for it. A cursor variable is not marked by RELEASE: COMMIT and ROLLBACK already
    /// leave it to an answer of the description (`Session::closes_cursors`).
    /// The guide says that RELEASE frees them (3-11, 3-12) and that the statement is prepared again (9-10), but no
    /// page says what such a statement gives then, so it is refused before anything is sent, with or without an
    /// answer, at every level of behaviour no manual settles.
    fn not_freed(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let what = match &s.action {
            SqlAction::Fetch { .. } | SqlAction::Close { .. } => {
                let key = self.cursor_key();
                match self.session.open.get(&key) {
                    Some(Open { ended_by: Some(RELEASED), .. }) => Some(format!("the cursor {} was open", key.1)),
                    _ => None,
                }
            }
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } => self.freed_statement(name),
            SqlAction::Open { .. } => match &self.cursor().query {
                Query::Prepared(name) => self.freed_statement(name),
                Query::Text { .. } => None,
            },
            _ => None,
        };
        match what {
            Some(what) => wrong(format!(
                "not supported: {}, as {what} before COMMIT or ROLLBACK ... RELEASE, which frees the cursors and the prepared statements of the database (Pro*COBOL Programmer's Guide 10.2, 3-11; a statement must be prepared again after the program logs on again, 9-10), but no page says what a statement of them gives then",
                short(&s.text)
            )),
            None => Ok(()),
        }
    }

    /// Pro*COBOL: FETCH or CLOSE of a cursor which is not open in the runtime context.
    ///
    /// A CLOSE of a cursor which is closed already, by CLOSE or by COMMIT or ROLLBACK as the options of the precompiler
    /// have it (`Session::closes_cursors`; 3-11, 3-12, 14-11), is settled, and executes nothing:
    /// - with MODE=ANSI or ANSI14 it is SQL-02114 "Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor" (Oracle
    ///   Database Error Messages 19, 154-2; 21, 158-2: "An attempt was made to CLOSE a cursor that was already CLOSEd
    ///   with MODE={ANSI|ANSI14}"; Pro*COBOL Programmer's Guide 10.2, 14-22), SQLSTATE 24000 (Table 8-4 on 8-24);
    /// - with MODE=ORACLE or ANSI13 it ends with 0: "A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}"
    ///   (the same pages), and "close an already CLOSEd cursor" is "no error" with MODE=ORACLE (Programmer's Guide to the
    ///   Oracle Precompilers 1.8, Table 6-4).
    ///
    /// Of a cursor which COMMIT or ROLLBACK closed it closes the statement of the database too (`closed_settled`). An OPEN
    /// of an open cursor is `Executing::opened_again`'s.
    ///
    /// The rest is the point USQ077, refused before anything goes to the answers or the database: a FETCH of a cursor
    /// which is not open, and a CLOSE of one which was never opened or whose OPEN failed, which no page calls closed.
    /// "You cannot fetch from a closed cursor" (Pro*COBOL Programmer's Guide 10.2, 5-11; "Rows cannot be fetched from a
    /// closed cursor", E-10), but no page says what such a FETCH gives, and SQLLIB cannot be measured on Oracle Database
    /// Free. With `unguaranteed` the statement goes on as before: with the database a FETCH ends with ORA-01001
    /// "invalid cursor" (Oracle Database Error Messages 19, 72-13; 21, 72-14), which Cobaltite gives without asking the
    /// database (`from_database`), and a CLOSE with 0; with the answers it takes the answer of the description. A CLOSE
    /// of a cursor never opened with MODE=ANSI or ANSI14 is refused at every level: SQL-02114 or 0 would both be guesses.
    ///
    /// Not the point: a cursor which RELEASE freed (`Executing::not_freed`), and a FETCH of a cursor FOR UPDATE (or of
    /// CURRENT OF) which COMMIT or ROLLBACK closed, which is the "Fetch out of Sequence error" (3-16), and a
    /// cursor which REQUEST BEGIN or END may have closed (`closed_by_options`), for which the answers still decide.
    fn not_closed(&mut self, s: &Sql<M::Place>) -> Done<Option<Result2>> {
        let Some(o) = s.oracle else { return Ok(None) };
        self.commit_settled(s)?;
        self.after_a_stop(s)?;
        if matches!(s.action, SqlAction::Open { .. }) {
            return self.opened_again(s, o.mode);
        }
        let is_fetch = matches!(s.action, SqlAction::Fetch { .. });
        // CURRENT OF is the row which the last FETCH got, of the statement before (`Executing::prepared_again`).
        if let Some((_, _, name)) = Some(&s.text).filter(|_| matches!(s.action, SqlAction::Execute)).and_then(|t| to_database::current_of(t)) {
            let source = self.program.source;
            if self.session.open.iter().any(|(k, o)| k.0 == source && to_database::is_cursor(&k.1, &name) && o.ended_by.is_none() && o.stale) {
                return wrong(stale_cursor(&short(&s.text), &name, "CURRENT OF"));
            }
        }
        if !is_fetch && !matches!(s.action, SqlAction::Close { .. }) {
            return Ok(None);
        }
        let key = self.cursor_key();
        // An OPEN which ended with the error of a row fetched ahead (PREFETCH): a program which does not test it comes here.
        let failed = self.session.ahead_failed.get(&to_database::cursor_name(self.context, &key)).map(|how| format!("the cursor {} is not open: {how}", key.1));
        let ended = match self.session.open.get(&key) {
            _ if is_fetch && failed.is_some() => None,
            Some(Open { ended_by: None, executed: true, .. }) if is_fetch => {
                return wrong(format!(
                    "not supported: {}, as OPEN executed the statement of the cursor {}, which is no query (Pro*COBOL Programmer's Guide 10.2, 11-22): FETCH returns the rows of a query (11-27), and no page says what it gives here",
                    short(&s.text),
                    key.1
                ));
            }
            Some(Open { ended_by, stale: true, .. }) if is_fetch && ended_by.is_none_or(|by| by != RELEASED && !closed_by_options(by)) => {
                return wrong(stale_cursor(&short(&s.text), &key.1, "a FETCH"));
            }
            Some(Open { ended_by: None, .. }) => return Ok(None),
            Some(Open { ended_by: Some(RELEASED), .. }) => return Ok(None),
            Some(Open { for_update: true, .. }) if is_fetch => return Ok(None),
            // REQUEST BEGIN and END, SYNCPOINT and the commit of autocommit mode only may have closed it: the answers say
            // whether (`Session::closes_cursors`).
            Some(Open { ended_by: Some(by), .. }) if !closed_by_options(by) => return Ok(None),
            Some(Open { ended_by: Some(by), .. }) => Some(format!("{by} closed the cursor {} as the options of the precompiler have it (3-11, 3-12, 14-11)", key.1)),
            None if self.session.closed.contains_key(&key) => Some(format!("CLOSE closed the cursor {}", key.1)),
            None => None,
        };
        let strict = matches!(o.mode, Mode::Ansi | Mode::Ansi14);
        if !is_fetch && ended.is_some() {
            self.closed_settled(&key);
            if !strict {
                return Ok(Some(Result2::default()));
            }
            let ending = Ending { code: -2114, state: Some("24000".into()), message: Some(CLOSED_AGAIN.into()), ..Ending::default() };
            self.session.last_message = Some(CLOSED_AGAIN.into());
            self.session.last_message_chars = None;
            return Ok(Some(Result2 { ending, ..Result2::default() }));
        }
        let why = ended.or(failed).unwrap_or_else(|| format!("the cursor {} is not open: it was not opened, or its OPEN failed", key.1));
        let place = format!(
            "not supported: {}, as {why}: a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives",
            short(&s.text)
        );
        if !is_fetch && strict {
            return wrong(format!("{place}; with MODE=ANSI and ANSI14 a CLOSE of a closed cursor is SQL-02114 (Database Error Messages 19, 154-2), but whether one never opened is closed no page says"));
        }
        match self.decide("USQ077") {
            Ok(Decision::Accept { value, notice }) if value == "ora-01001" => {
                if is_fetch && self.to_the_database(s, None) {
                    let language = database::session_nls(self.description).or_else(wrong)?.map(|n| n.language);
                    if let Some(language) = language.filter(|l| l != "AMERICAN") {
                        return wrong(format!("{place} (USQ077: the text of ORA-01001 is that of the Error Messages manual, \"{INVALID_CURSOR}\"; its text in {language}, which NLS_LANG asks for, is not known)"));
                    }
                }
                cobaltite_rules::unspecified::note(&notice);
                Ok(None)
            }
            decision => wrong(refused_at(decision, place)),
        }
    }

    /// Pro*COBOL: OPEN, FETCH or CLOSE of a cursor which was open at a COMMIT or ROLLBACK with MODE=ANSI14 (or ISO14) and no
    /// CLOSE_ON_COMMIT, neither FOR UPDATE nor of CURRENT OF. The pages of each guide since 8.0 disagree whether that closed
    /// it, and the statement gives something else either way (SQL-02117 or an OPEN, a row or a FETCH of a closed cursor, 0
    /// or SQL-02114): the point USQ080, refused before anything goes to the answers or the database.
    /// - Closed: "If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed" (Pro*COBOL
    ///   Developer's Guide 26, 3.6, LNPCB-GUID-F6D78EC6), and the same of ROLLBACK (3.7, LNPCB-GUID-C323E4D2).
    /// - Open: MODE=ANSI14 sets CLOSE_ON_COMMIT=NO (Table 14-1, LNPCB-GUID-B8F5D2F9), which keeps it open (14.8.6,
    ///   LNPCB-GUID-839B1E64).
    ///
    /// With `unguaranteed` it is closed, as chapter 3 says of these two statements and as with MODE=ANSI. A CLOSE_ON_COMMIT
    /// of the program settles it (14.8.6).
    fn commit_settled(&mut self, s: &Sql<M::Place>) -> Done<()> {
        if !matches!(s.action, SqlAction::Open { .. } | SqlAction::Fetch { .. } | SqlAction::Close { .. }) {
            return Ok(());
        }
        let key = self.cursor_key();
        let by = match self.session.open.get(&key) {
            Some(Open { ended_by: Some(by), unsettled: true, .. }) => *by,
            _ => return Ok(()),
        };
        let place = format!(
            "not supported: {}, as the pages disagree whether {by} closed the cursor {} with MODE=ANSI14 (or ISO14) and no CLOSE_ON_COMMIT: COMMIT and ROLLBACK close all explicit cursors (Pro*COBOL Developer's Guide 26, 3.6, 3.7), but CLOSE_ON_COMMIT is NO, which keeps them open (Table 14-1, 14.8.6); CLOSE_ON_COMMIT=YES or NO settles it",
            short(&s.text),
            key.1
        );
        match self.decide("USQ080") {
            Ok(Decision::Accept { value, notice }) if value == "closed" => {
                cobaltite_rules::unspecified::note(&notice);
                if let Some(open) = self.session.open.get_mut(&key) {
                    open.unsettled = false;
                }
                Ok(())
            }
            decision => wrong(refused_at(decision, place)),
        }
    }

    /// Pro*COBOL: the settled CLOSE of a cursor which COMMIT or ROLLBACK closed as the options of the precompiler have it
    /// (`Executing::not_closed`) closes it as a CLOSE does: the statement of the cursor of the database, which the driver
    /// kept until then, is closed, and the cursor is one which CLOSE closed. Of a cursor which CLOSE closed, that CLOSE
    /// did this already.
    fn closed_settled(&mut self, key: &(usize, String)) {
        let Some(open) = no_longer_open(&mut self.session.open, &mut self.session.released, key) else { return };
        self.session.current_rows.remove(key);
        self.session.closed.insert(key.clone(), open.database);
        if let Some(db) = self.session.database.as_mut() {
            let _ = db.close(&to_database::cursor_name(self.context, key));
        }
    }

    /// Pro*COBOL: OPEN of a cursor which is open in the runtime context.
    /// - At another connection than the one where it is open, with MODE=ORACLE, it is SQL-02122 (`Executing::opened_elsewhere`).
    /// - With MODE=ORACLE it opens it again, "to avoid re-parsing" (Pro*COBOL Programmer's Guide 10.2, 14-22; 5-11, C-5),
    ///   and "open an already OPENed cursor" is "no error" (Programmer's Guide to the Oracle Precompilers 1.8, Table 6-4):
    ///   `None`, the statement goes on.
    /// - With MODE=ANSI, ANSI14 or ANSI13 it is SQL-02117 "Invalid SQL Cursor usage: trying to OPEN an OPENed cursor",
    ///   SQLSTATE 24000, and nothing goes to the answers or the database: "An attempt was made to OPEN a cursor that was
    ///   already OPENed with MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE" (Oracle
    ///   Database Error Messages 19, 154-3; 21, 158-3); error -2117 with MODE=ANSI (Precompilers 1.8, Table 6-4); 24000
    ///   (Pro*COBOL Programmer's Guide 10.2, Table 8-4 on 8-24). The statement ends with an error, so the cursor stays
    ///   open where it was.
    ///
    /// A cursor which REQUEST BEGIN or END may have closed (`closed_by_options`) may be open or not, which no answer tells:
    /// with MODE=ANSI, ANSI14 or ANSI13 its OPEN is refused at every level, as SQL-02117 and opening it would both be
    /// guesses, unless a COMMIT or ROLLBACK after it closed it as the options have it (`Session::closes_cursors`). A cursor
    /// which RELEASE freed is `Executing::not_freed`'s.
    fn opened_again(&mut self, s: &Sql<M::Place>, mode: Mode) -> Done<Option<Result2>> {
        let key = self.cursor_key();
        let elsewhere = self.session.open.get(&key).is_some_and(|o| self.is_elsewhere(o));
        if matches!(mode, Mode::Oracle) {
            return if elsewhere { self.opened_elsewhere(s, &key) } else { Ok(None) };
        }
        match self.session.open.get(&key) {
            Some(Open { ended_by: None, .. }) if elsewhere => wrong(format!(
                "not supported: {}, as the cursor {} is open at another connection: with MODE=ANSI, ANSI14 and ANSI13 both SQL-02117, of an OPEN of an open cursor, and SQL-02122, of an OPEN at another connection, are for it (Database Error Messages 19, 154-3), and no page says which it is",
                short(&s.text),
                key.1
            )),
            Some(Open { ended_by: None, .. }) => {
                let ending = Ending { code: -2117, state: Some("24000".into()), message: Some(OPENED_AGAIN.into()), ..Ending::default() };
                self.session.last_message = Some(OPENED_AGAIN.into());
                self.session.last_message_chars = None;
                Ok(Some(Result2 { ending, ..Result2::default() }))
            }
            Some(Open { ended_by: Some(by), .. }) if *by != RELEASED && !closed_by_options(by) => wrong(format!(
                "not supported: {}, as {by} may have closed the cursor {}: with MODE=ANSI, ANSI14 and ANSI13 an OPEN of an open cursor is SQL-02117 (Database Error Messages 19, 154-3), but whether the cursor is still open no page says",
                short(&s.text),
                key.1
            )),
            _ => Ok(None),
        }
    }

    /// Whether a cursor is at another connection than that of AT of the statement. The names of AT are the same in
    /// any case of their letters.
    fn is_elsewhere(&self, open: &Open) -> bool {
        match (&open.database, self.at.as_ref().map(|(_, name)| name)) {
            (None, None) => false,
            (Some(a), Some(b)) => !a.eq_ignore_ascii_case(b),
            _ => true,
        }
    }

    /// Pro*COBOL: OPEN of the cursor `key`, which was opened at another connection, or PREPARE of its statement there. It is
    /// SQL-02122 "Invalid OPEN or PREPARE for this database connection", whose cause is "An attempt was made to execute an
    /// OPEN or a PREPARE statement using a cursor that is currently open for another database connection" (Database Error
    /// Messages 10.2, 58-3; 19, 154-3), SQLSTATE 82117 (Pro*COBOL Programmer's Guide 10.2, Table 8-4 on 8-27). Nothing goes to
    /// the answers or the database, and the cursor and the statement stay as they were. `None` where the cursor is closed. One
    /// which may be closed (REQUEST BEGIN or END, or the point USQ080) is refused, as both would be guesses.
    fn opened_elsewhere(&mut self, s: &Sql<M::Place>, key: &(usize, String)) -> Done<Option<Result2>> {
        match self.session.open.get(key) {
            Some(Open { ended_by: None, .. }) => {
                let ending = Ending { code: -2122, state: Some("82117".into()), message: Some(OPEN_ELSEWHERE.into()), ..Ending::default() };
                self.session.last_message = Some(OPEN_ELSEWHERE.into());
                self.session.last_message_chars = None;
                Ok(Some(Result2 { ending, ..Result2::default() }))
            }
            Some(Open { ended_by: Some(by), unsettled, .. }) if *by != RELEASED && (*unsettled || !closed_by_options(by)) => wrong(format!(
                "not supported: {}, as {by} may have closed the cursor {}, which was opened at another connection: while it is open this is SQL-02122 (Database Error Messages 19, 154-3), but whether it still is no page says",
                short(&s.text),
                key.1
            )),
            _ => Ok(None),
        }
    }

    /// Whether PREPARE of `text` with Pro*COBOL goes to the database, which parses it: "PREPARE parses the SQL statement"
    /// (Pro*COBOL Programmer's Guide 10.2, 9-14, E-55). It does with `connect`, but not for what the database does not
    /// execute either, the blocks of PL/SQL and the stored subprograms of `plsql = "mock"` and `"interpreter"`, whose
    /// errors come at EXECUTE, nor for a text known only in part.
    fn parses_at_prepare(&self, s: &Sql<M::Place>, text: &str) -> bool {
        let Some(d) = self.description.database.as_ref().filter(|d| s.oracle.is_some() && d.connect.is_some()) else { return false };
        let own = match d.plsql {
            crate::Plsql::Database => false,
            crate::Plsql::Mock => is_plsql_block(text) || is_stored_ddl(text),
            crate::Plsql::Interpreter => gives_back(text) || is_stored_ddl(text),
        };
        !own && !text.contains(PART)
    }

    /// Whether the last PREPARE of the statement `name` of Pro*COBOL ended with an error.
    fn is_unparsed(&self, s: &Sql<M::Place>, name: &str) -> bool {
        s.oracle.is_some() && self.session.unparsed.contains(&(self.program.source, name.to_string()))
    }

    /// Pro*COBOL: what a PREPARE before the statement, or an open cursor for the statement of a PREPARE, already settles, so
    /// that nothing goes to the answers or the database.
    /// - EXECUTE, DESCRIBE and OPEN of a statement whose PREPARE ended with an error: ORA-01003 "no statement parsed", "a
    ///   host language program call referenced a cursor with no associated parsed SQL statement", of DESCRIBE, BIND and
    ///   EXECUTE among others (Database Error Messages 19, 72-14), SQLSTATE 24000 (Pro*COBOL Programmer's Guide 10.2,
    ///   Table 8-4). Without a connection it is ORA-01012, as of any other statement.
    /// - EXECUTE of a data definition statement, which PREPARE executed (`defines_at_prepare`), at the connection of that
    ///   PREPARE: 0, and nothing is executed, the first time (DBMS_SQL of the PL/SQL Packages Reference 19 has PARSE and then
    ///   EXECUTE of one, "run by the parse call"). Whether another EXECUTE runs it again is the point USQ122, and so is the
    ///   first one after the end of a transaction with MODE=ANSI (9-10). At another connection, which AT with a host
    ///   variable can name by then (3-6), nothing has executed it, and no page says what EXECUTE gives there: refused,
    ///   never 0 with nothing done.
    /// - EXECUTE, DESCRIBE and OPEN of any other statement at another connection than that of its PREPARE: without a
    ///   connection there ORA-01012, else the point USQ126.
    /// - EXECUTE, DESCRIBE and OPEN of a statement which is no query after the end of a transaction with MODE=ANSI
    ///   (`Executing::ended_with_ansi`): the point USQ127. A query is opened again without another PREPARE (C-6), and
    ///   its EXECUTE is as before the COMMIT.
    /// - EXECUTE, DESCRIBE and OPEN of a statement which was executed with RELEASE_CURSOR=YES after its PREPARE, or whose cursor,
    ///   opened with it, was closed by CLOSE or may have been by the end of a transaction: the point USQ129 (9-4, C-8).
    /// - PREPARE of the statement of a cursor which is open at another connection (`Executing::opened_elsewhere`).
    fn not_parsed(&mut self, s: &Sql<M::Place>) -> Done<Option<Result2>> {
        if s.oracle.is_none() {
            return Ok(None);
        }
        let name = match &s.action {
            SqlAction::Prepare { name, .. } => {
                let of = |k: &(usize, String), o: &Open| k.0 == self.program.source && o.statement.as_ref() == Some(name) && self.is_elsewhere(o);
                let mut keys: Vec<_> = self.session.open.iter().filter(|(k, o)| of(k, o)).map(|(k, _)| k.clone()).collect();
                keys.sort();
                for key in keys {
                    if let Some(result) = self.opened_elsewhere(s, &key)? {
                        return Ok(Some(result));
                    }
                }
                return Ok(None);
            }
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } => name,
            SqlAction::Open { .. } => match &self.cursor().query {
                Query::Prepared(name) => name,
                Query::Text { .. } => return Ok(None),
            },
            _ => return Ok(None),
        };
        let key = (self.program.source, name.clone());
        if self.session.unparsed.contains(&key) {
            let ending = match self.not_connected()? {
                Some(ending) => ending,
                None => Ending { code: -1003, state: Some(database::state_of_ora(1003).into()), message: Some(NOT_PARSED.into()), ..Ending::default() },
            };
            self.session.last_message = ending.message.clone();
            self.session.last_message_chars = None;
            if matches!(s.action, SqlAction::Open { .. }) {
                self.open_failed();
            }
            return Ok(Some(Result2 { ending, ..Result2::default() }));
        }
        let at = self.at.as_ref().map(|(_, name)| name.as_str());
        let prepared_at = self.session.prepared_at.get(&key).cloned();
        let is_here = prepared_at.as_ref().is_none_or(|p| same_connection(p.as_deref(), at));
        let named = |at: Option<&str>| at.map_or("the default connection".to_string(), |name| format!("the connection {name}"));
        let (there, here) = (named(prepared_at.flatten().as_deref()), named(at));
        if !is_here {
            if let Some(ending) = self.not_connected()? {
                self.session.last_message = ending.message.clone();
                self.session.last_message_chars = None;
                if matches!(s.action, SqlAction::Open { .. }) {
                    self.open_failed();
                }
                return Ok(Some(Result2 { ending, ..Result2::default() }));
            }
        }
        let ended = self.ended_with_ansi(s, &key);
        let executes = matches!(s.action, SqlAction::ExecutePrepared { .. });
        match self.session.defined.get(&key) {
            Some(_) if is_here && !executes => return Ok(None),
            None => {
                if !is_here {
                    let place = format!(
                        "not supported: {}, as the statement {} was prepared at {there} and AT names {here} now (Pro*COBOL Programmer's Guide 10.2, 3-6, 9-21), and no page says what this gives; prepare it again at this connection",
                        short(&s.text),
                        key.1
                    );
                    match self.decide("USQ126") {
                        Ok(Decision::Accept { value, notice }) if value == "there" => cobaltite_rules::unspecified::note(&notice),
                        decision => return wrong(refused_at(decision, place)),
                    }
                }
                let is_query = self.session.prepared.get(&key).is_some_and(|(text, ..)| is_query(text));
                if let Some(by) = ended.filter(|_| !is_query) {
                    let place = format!(
                        "not supported: {}, as {by} ended the transaction after the PREPARE of {}: only without MODE=ANSI \"you need not re-prepare the SQL statement after a COMMIT or ROLLBACK\" (Pro*COBOL Programmer's Guide 10.2, 9-10), and no page says what this gives with it; prepare the statement again after each COMMIT or ROLLBACK",
                        short(&s.text),
                        key.1
                    );
                    match self.decide("USQ127") {
                        Ok(Decision::Accept { value, notice }) if value == "executed" => cobaltite_rules::unspecified::note(&notice),
                        decision => return wrong(refused_at(decision, place)),
                    }
                }
                let closed = |(k, o): (&(usize, String), &Open)| k.0 == key.0 && o.releases && !o.stale && o.ended_by.is_some() && o.statement.as_ref() == Some(&key.1);
                if self.session.released.contains(&key) || self.session.open.iter().any(closed) {
                    let place = format!(
                        "not supported: {}, as the statement {} was executed after its PREPARE with RELEASE_CURSOR=YES, with which \"the statement has to be prepared again before each execution\" (Pro*COBOL Programmer's Guide 10.2, 9-4), and no page says what this gives without it; prepare the statement again, or leave out RELEASE_CURSOR=YES",
                        short(&s.text),
                        key.1
                    );
                    match self.decide("USQ129") {
                        Ok(Decision::Accept { value, notice }) if value == "executed" => cobaltite_rules::unspecified::note(&notice),
                        decision => return wrong(refused_at(decision, place)),
                    }
                }
                return Ok(None);
            }
            Some(_) if !is_here => {
                return wrong(format!(
                    "not supported: {}, as PREPARE executed the data definition statement {} (Pro*COBOL Programmer's Guide 10.2, 9-4) at another connection: AT names this one now (3-6), where nothing executed it, and no page says what this gives; prepare it at this connection to execute it here",
                    short(&s.text),
                    key.1
                ));
            }
            Some(d) if !d.executed && ended.is_none() => {}
            Some(d) => {
                let why = match d.executed {
                    true => "an EXECUTE or OPEN of it followed already: no page says whether another one executes it again".to_string(),
                    false => format!("{} ended the transaction, after which MODE=ANSI needs another PREPARE (9-10): no page says whether EXECUTE without it executes the statement again", ended.unwrap_or_default()),
                };
                let place = format!(
                    "not supported: {}, as PREPARE executed the data definition statement {} (Pro*COBOL Programmer's Guide 10.2, 9-4) and {why}; prepare it again, or use EXECUTE IMMEDIATE, to execute it again",
                    short(&s.text),
                    key.1
                );
                match self.decide("USQ122") {
                    Ok(Decision::Accept { value, notice }) if value == "nothing" => cobaltite_rules::unspecified::note(&notice),
                    decision => return wrong(refused_at(decision, place)),
                }
            }
        }
        self.session.defined.entry(key).or_default().executed = true;
        Ok(Some(Result2::default()))
    }

    /// Pro*COBOL: whether RELEASE_CURSOR=YES holds for the statement, in a version which wants another PREPARE then
    /// (`OracleOptions::of_version`). HOLD_CURSOR changes nothing of it: RELEASE_CURSOR=YES overrides it (10.2, Table C-1).
    fn releases(&self, s: &Sql<M::Place>) -> bool {
        s.oracle.is_some_and(|o| o.release_cursor && !o.prepared_once)
    }

    /// Pro*COBOL: EXECUTE or EXECUTE IMMEDIATE whose text `other` is a query, which the guides forbid (10.2, 9-3, 9-6, 9-10)
    /// without telling what it gives: the point USQ133, asked before anything goes to the database, whether the database or the answers
    /// of a description are to execute it. Without a connection it is ORA-01012, as of any other statement. For host tables and FOR,
    /// which execute the statement once for each row, no level accepts it. INTO DESCRIPTOR has a refusal of its own
    /// (`Executing::returning_into`).
    fn executes_query(&mut self, s: &Sql<M::Place>, other: Option<&str>, has_for: bool) -> Done<Option<Result2>> {
        let executes = matches!(s.action, SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. });
        if s.oracle.is_none() || !executes || s.into_ansi.is_some() || !other.is_some_and(is_query) {
            return Ok(None);
        }
        if let Some(ending) = self.not_connected()? {
            self.session.last_message = ending.message.clone();
            self.session.last_message_chars = None;
            return Ok(Some(Result2 { ending, ..Result2::default() }));
        }
        let place = format!(
            "not supported: {}, as it executes a query, which EXECUTE and EXECUTE IMMEDIATE must not (Pro*COBOL Programmer's Guide 10.2, 9-3, 9-6, 9-10), and no page says what this gives; use a cursor for the prepared statement",
            short(&s.text)
        );
        if s.rows.is_some() || has_for {
            return wrong(format!("{place}; with FOR or host tables no level of USQ133 accepts it"));
        }
        match self.decide("USQ133") {
            Ok(Decision::Accept { value, notice }) if value == "discarded" => cobaltite_rules::unspecified::note(&notice),
            decision => return wrong(refused_at(decision, place)),
        }
        Ok(None)
    }

    /// Pro*COBOL: what ended a transaction at the connection of the statement `key` after its PREPARE, if the program of this
    /// statement or the one which ended it has MODE=ANSI: no page says which of them counts. The guides before 8.1 say of every
    /// program that no other PREPARE is needed (8.0.5, 11-14).
    fn ended_with_ansi(&self, s: &Sql<M::Place>, key: &(usize, String)) -> Option<String> {
        let o = s.oracle.filter(|o| o.release >= 801)?;
        self.session.ended.get(key).filter(|e| e.ansi || o.mode == Mode::Ansi).map(|e| e.by.clone())
    }

    /// Pro*COBOL: what the session knows of the statement of a PREPARE which ended with an error: nothing is parsed
    /// (`Executing::not_parsed`), also where an earlier PREPARE of it was good. Of another statement nothing.
    fn prepare_failed(&mut self, s: &Sql<M::Place>) {
        let (SqlAction::Prepare { name, .. }, Some(_)) = (&s.action, s.oracle) else { return };
        let key = (self.program.source, name.clone());
        self.session.freed.remove(&key);
        self.session.defined.remove(&key);
        self.session.ended.remove(&key);
        self.session.released.remove(&key);
        self.session.prepared_at.remove(&key);
        self.session.prepared.remove(&key);
        self.session.unparsed.insert(key);
        self.prepared_again(name);
    }

    /// Pro*COBOL: after an OPEN which ended with an error, where the cursor was open before: it gave no rows, and those of the
    /// OPEN before it are not its, so the cursor is one whose OPEN failed, as where it was not open before (USQ077). Opened before
    /// with RELEASE_CURSOR=YES, its statement was executed and is no more held by an open cursor (USQ129).
    fn open_failed(&mut self) {
        let key = self.cursor_key();
        no_longer_open(&mut self.session.open, &mut self.session.released, &key);
        self.session.current_rows.remove(&key);
    }

    /// Pro*COBOL: the open cursors for the statement `name`, which a PREPARE replaced: "re-prepare the SQL statement and re-open
    /// the cursor if the SQL statement changes" (Pro*COBOL Programmer's Guide 10.2, C-6).
    fn prepared_again(&mut self, name: &str) {
        let source = self.program.source;
        for (_, open) in self.session.open.iter_mut().filter(|(k, o)| k.0 == source && o.statement.as_deref() == Some(name)) {
            open.stale = true;
        }
    }

    /// `Some` with why, when RELEASE freed the prepared statement `name` (`Executing::frees`).
    fn freed_statement(&self, name: &str) -> Option<String> {
        self.session.freed.contains(&(self.program.source, name.to_string())).then(|| format!("the statement {name} was prepared"))
    }

    /// Pro*COBOL with ORACA=YES: what the ORACA has after the statement (Pro*COBOL Programmer's
    /// Guide 10.2, 8-17 to 8-21). The flags of DEBUG, ORADBGF, ORACCHF and ORAHCHF, only have
    /// SQLLIB check its own memory, so they change nothing here.
    fn oraca(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let program = self.program;
        let Some(area) = program.area.oraca.as_ref().filter(|_| s.oracle.is_some_and(|o| o.oraca)) else { return Ok(()) };
        let first = words(&s.text).into_iter().next().unwrap_or_default();
        let ends_transaction = matches!(first.as_str(), "COMMIT" | "ROLLBACK");
        // "They are automatically set by every COMMIT or ROLLBACK statement your program issues"
        // (8-20), from the cursor cache of SQLLIB, which is not here.
        if ends_transaction {
            let why = "the statistics of the cursor cache in the ORACA, which COMMIT and ROLLBACK set from what SQLLIB did (Pro*COBOL Programmer's Guide 10.2, 8-20)";
            self.area_not_known(&area.statistics.iter().collect::<Vec<_>>(), program.uses.oraca_statistics, why)?;
        }
        // "Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT, are not saved in the
        // ORACA" (8-20).
        if ends_transaction || first == "CONNECT" || matches!(s.action, SqlAction::Fetch { .. }) {
            return Ok(());
        }
        // ORASTXTF: "0 Never save ... 1 ... on SQLERROR only. 2 ... on SQLERROR or SQLWARNING.
        // 3 Always save the SQL statement text" (8-19).
        let flag = self.number(&area.flag)?;
        let error = self.session.outcome == Some(SqlOutcome::Error);
        let warning = self.session.outcome == Some(SqlOutcome::Warning);
        let flag = flag.to_integer();
        let saved = match flag {
            Some(0) => return Ok(()),
            Some(1) => error,
            Some(2) => error || warning,
            Some(3) => true,
            _ => return wrong(format!("ORASTXTF is {}, and the Pro*COBOL Programmer's Guide 10.2 only tells what 0 to 3 do (8-19)", flag.map_or("not a whole number".to_string(), |n| n.to_string()))),
        };
        let places = [&area.text.0, &area.text.1, &area.file.0, &area.file.1, &area.line];
        let reads = program.uses.oraca_text;
        // How it ended is not known, so neither is whether the text is saved, nor what it is.
        if let Some(why) = self.session.unknown.clone() {
            return self.area_not_known(&places, reads, &format!("the ORACA after {why}"));
        }
        if let (Some(why), Some(2), false) = (self.session.cut_by_block.clone().or_else(|| self.session.flags_not_known.clone()), flag, saved) {
            return self.area_not_known(&places, reads, &format!("the ORACA after {why}"));
        }
        if !saved {
            return Ok(());
        }
        // The text which Oracle parsed, as CALL "SQLGLS" gives it: of a statement as it is
        // written, of the query of a cursor which OPEN opens, or of the statement which PREPARE,
        // EXECUTE IMMEDIATE and EXECUTE have. The samples of methods 2 and 3 save the text on
        // SQLERROR and show it, which only helps if an error of EXECUTE or of OPEN of the prepared
        // statement has it saved (9-11 to 9-17). Whether CLOSE, DESCRIBE and the like have Oracle
        // parse something, or only SQLLIB does them, the Guide does not say.
        // REQUEST BEGIN and REQUEST END mark a request for SQLLIB (Pro*COBOL Programmer's Guide 26, 5.10).
        let parses = matches!(s.action, SqlAction::Execute | SqlAction::Call | SqlAction::Prepare { .. } | SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } | SqlAction::Open { .. })
            && first != "REQUEST";
        let (Some(_), true) = (self.parsed.as_ref(), parses) else {
            let why = format!("the ORACA after {}, as the Pro*COBOL Programmer's Guide 10.2 does not say whether Oracle parses it, and so whether its text is saved (8-20)", short(&s.text));
            let why = refused_at(decide("USQ028", s), why);
            return self.area_not_known(&places, reads, &why);
        };
        let Some(last) = self.session.last_statement.clone() else { unreachable!("a statement which Oracle parsed is the last one") };
        let Some((file, line)) = s.source.clone() else { unreachable!("a statement with ORACA=YES has its source") };
        // ORASTXTC "holds the text of the current SQL statement. At most, the first 70 characters
        // of text are saved", ORASTXTL "the length of the current SQL statement" (Pro*COBOL
        // Programmer's Guide 19, 8.4.5.8, 8-22; 10.2, 8-20): the bytes which CALL "SQLGLS" gives,
        // those of the source or of the host variable in the character set of NLS_LANG, cut
        // before a character (T0315), and the number of bytes of the whole text. Where they are
        // not known, or a character is not in the set, the fields are not known.
        let gives = "ORASTXTC of the ORACA holds";
        let size = self.m.size(&area.text.1)?.min(70);
        match statement_bytes_in(self.description, &last, size, gives) {
            Ok(bytes) => {
                let name = self.m.name(&area.text.1).to_string();
                let kind = self.m.kind(&area.text.1).clone();
                give_text_bytes(&name, &kind, self.m.bytes_mut(&area.text.1)?, &bytes, &last.text)?;
                match statement_bytes_in(self.description, &last, usize::MAX, "ORASTXTL of the ORACA counts") {
                    Ok(all) => self.set_place(&area.text.0, &Value::Number(Decimal::new(all.len() as i128, 0)))?,
                    Err(why) => self.area_not_known(&[&area.text.0], reads, &why)?,
                }
            }
            Err(why) => self.area_not_known(&[&area.text.0, &area.text.1], reads, &why)?,
        }
        // ORASFNML "the length of the filename stored in ORASFNMC", of which "At most, the first
        // 70 characters are stored" (19, 8.4.5.9, 8-23, in the PIC X(70) of Figure 8-3, 8-20):
        // the bytes of the name in the encoding of the source, cut before a character, and their
        // number (T0319, see [`file_name_bytes`]). Where they are not known, neither field is.
        let size = self.m.size(&area.file.1)?.min(70);
        match file_name_bytes(&file, self.encoding.as_deref(), size) {
            Ok(bytes) => {
                // A name in ASCII as before, as a text (so also with CHARSET"EBCDIC").
                match String::from_utf8(bytes.clone()).ok().filter(|t| t.is_ascii()) {
                    Some(text) => self.set_place(&area.file.1, &Value::Text(text))?,
                    None => {
                        let name = self.m.name(&area.file.1).to_string();
                        let kind = self.m.kind(&area.file.1).clone();
                        give_text_bytes(&name, &kind, self.m.bytes_mut(&area.file.1)?, &bytes, &file)?;
                    }
                }
                self.set_place(&area.file.0, &Value::Number(Decimal::new(bytes.len() as i128, 0)))?;
            }
            Err(why) => self.area_not_known(&[&area.file.0, &area.file.1], reads, &why)?,
        }
        // ORASLNR "the line at (or near) which the current SQL statement can be found" (10.2,
        // 8-20).
        self.set_place(&area.line, &Value::Number(Decimal::new(line as i128, 0)))
    }

    /// A field of the SQLCA whose contents are not known after the statement, as `why` says, for a program which looks at
    /// it (`looks`), at the SQLCA as a whole, or moves or passes that: the program ends where it looks at the field, also in a
    /// copy or in a program which got it. Where none of the programs does so, the field stays as it is: a mark ends other
    /// statements which can use any storage too.
    fn sqlca_not_known(&mut self, p: &M::Place, looks: bool, why: &str) -> Done<()> {
        let uses = self.program.uses;
        match looks || uses.whole || uses.passes {
            true => self.area_not_known(&[p], true, why),
            false => Ok(()),
        }
    }

    /// Fields of the SQLCA or the ORACA whose contents are not known: they are marked, and the program ends where it looks at
    /// one. The code of a compiled program follows marks only if a program of the run can look at such a field
    /// (`cobaltite_ir::unknown::can_arise`); then `looks` is not set either, and nothing has to be marked.
    fn area_not_known(&mut self, places: &[&M::Place], looks: bool, why: &str) -> Done<()> {
        if !self.m.follows_not_known() {
            return match looks {
                // No program reaches this: `can_arise` asks the same uses of the areas as the callers.
                true => wrong(format!("internal error: the code of the program does not look for what is not known: {why}")),
                false => Ok(()),
            };
        }
        for p in places {
            self.m.mark_not_known(p, why)?;
        }
        Ok(())
    }

    /// A host variable whose value is not known after the statement: the program goes on, and ends where it looks at it. A
    /// compiled program whose code does not follow that ([`Memory::follows_not_known`]) ends at the statement.
    fn host_not_known(&mut self, h: &Host<M::Place>, why: &str) -> Done<()> {
        match &h.value {
            HostValue::Item(p) => self.item_not_known(p, why),
            HostValue::Varying { length, text } => {
                self.item_not_known(length, why)?;
                self.item_not_known(text, why)
            }
        }
    }

    fn item_not_known(&mut self, p: &M::Place, why: &str) -> Done<()> {
        match self.m.follows_not_known() {
            true => self.m.mark_not_known(p, why)?,
            false => self.m.not_known(p, why)?,
        }
        Ok(())
    }

    /// The cursor of an OPEN, FETCH or CLOSE.
    fn cursor(&self) -> &'b Cursor<M::Place> {
        self.program.cursor.expect("the statement is for a cursor")
    }

    /// Whether the statement `name` is not prepared while OpenESQL has no connection, to the database through
    /// ODBC or by the statements of the run: -19701 is for "attempting to execute an Embedded SQL statement before a CONNECT has executed
    /// successfully, or after all connections have been disconnected" (SQLCODE Values, hqm1742952528237 of
    /// the messages of Visual COBOL 12.0).
    fn unconnected(&self, name: &str) -> bool {
        let through_odbc = self.description.database.as_ref().is_some_and(|d| d.server.is_odbc());
        let none = if through_odbc { self.session.odbc.as_deref().is_none_or(|o| o.names().is_empty()) } else { self.session.connections.none };
        none && !self.session.prepared.contains_key(&(self.program.source, name.to_string()))
    }

    /// The text of a prepared statement, with the codes of its characters and why the bytes of
    /// some of them are not known.
    fn prepared(&self, name: &str) -> Done<(String, Codes, Option<String>)> {
        match self.session.prepared.get(&(self.program.source, name.to_string())) {
            Some(text) => Ok(text.clone()),
            None => {
                self.prepared_before_its_connection_ended(name, &format!("a use of the statement {name}"))?;
                wrong(format!("the statement {name} is not prepared"))
            }
        }
    }

    /// Which of the open cursors the cursor of the statement is.
    fn cursor_key(&self) -> (usize, String) {
        (self.program.source, self.cursor().name.clone())
    }

    fn number(&self, p: &M::Place) -> Done<Decimal> {
        let bytes = self.m.bytes(p)?;
        match self.m.kind(p) {
            Kind::Number(n) => n.get(bytes).map_err(|f| Wrong::Text(statements::why_not_read(f, self.m.name(p), bytes))),
            _ => unreachable!("it is a number"),
        }
    }

    /// An integer in an SQL statement.
    fn sql_number(&self, n: &SqlNumber<M::Place>) -> Done<i64> {
        match n {
            SqlNumber::Constant(n) => Ok(*n),
            SqlNumber::Host(h) => {
                let HostValue::Item(p) = &h.value else { unreachable!("is a number") };
                let n = self.number(p)?.to_integer().and_then(|n| i64::try_from(n).ok());
                n.map_or_else(|| wrong(format!("{} is too large", h.name)), Ok)
            }
        }
    }

    /// The dimension of the tables which EXEC SQL ARRAYLEN gives, which can be less than the
    /// declared one (Pro*COBOL Programmer's Guide 10.2, 6-12, 6-13).
    fn arraylen_most(&self, s: &Sql<M::Place>) -> Done<Option<u64>> {
        let mut most = None;
        for h in s.uses.iter().chain(&s.into) {
            let Some(occurs) = h.occurs else { continue };
            let Some(a) = &h.arraylen else { continue };
            let n = self.number(&a.dimension)?.to_integer().and_then(|n| u64::try_from(n).ok());
            let Some(n) = n else {
                return wrong(format!("the dimension {} of ARRAYLEN is not a whole number", self.m.name(&a.dimension)));
            };
            if n == 0 {
                return wrong(format!("the dimension {} of ARRAYLEN is 0, but it has to be at least 1", self.m.name(&a.dimension)));
            }
            let n = n.min(occurs);
            most = Some(most.map_or(n, |m: u64| m.min(n)));
        }
        Ok(most)
    }

    /// For how many rows a statement is. `otherwise`: if it has a rowset, but does not
    /// tell that.
    fn row_count(&self, s: &Sql<M::Place>, otherwise: Option<i64>) -> Done<u64> {
        let Some(rows) = &s.rows else { return Ok(otherwise.unwrap_or(1) as u64) };
        let dimension = self.arraylen_most(s)?;
        let text = short(&s.text);
        let n = match (&rows.wanted, otherwise, rows.most) {
            (Some(n), ..) => {
                let mut n = self.sql_number(n)?;
                // OpenESQL: FOR :host_integer is "the maximum number of host array elements processed"
                // (INSERT HRDBRHESQL0K, SELECT INTO HRDBRHESQL0T, FETCH HRDBRHESQL0I of Visual COBOL 11.0),
                // so a larger one is the size of the tables, in each statement with FOR: the number processed is
                // the smallest of the dimensions and FOR (ホスト配列, BKDBDBHOSTU002). 0 or less: `none_processed`.
                // Pro*COBOL: "determined by the smaller of" the smallest table and FOR (10.2, E-24, E-35, E-42, E-65), but for the
                // tables of locators of ALLOCATE and FREE, whose pages have no such sentence (13-6).
                let is_handle = matches!(s.action, SqlAction::Allocate { .. } | SqlAction::Free { .. });
                if let Some(most) = rows.most.filter(|_| s.open_esql.is_some() || s.oracle.is_some() && !is_handle) {
                    n = n.min(i64::try_from(most).unwrap_or(i64::MAX));
                }
                // Another precompiler, or ALLOCATE and FREE.
                match (n > 0 && rows.most.is_some_and(|most| n as u64 > most), dimension) {
                    (true, _) => return wrong(format!("there are {n} rows, but a table only has {}: {text}", rows.most.unwrap_or_default())),
                    (false, Some(d)) => n.min(d as i64),
                    (false, None) => n,
                }
            }
            (None, Some(n), _) => dimension.map_or(n, |d| n.min(d as i64)),
            (None, None, most) => {
                let most = most.expect("it has tables or tells the number");
                dimension.map_or(most as i64, |d| most.min(d) as i64)
            }
        };
        match u64::try_from(n).ok().filter(|n| (1..=32767).contains(n)) {
            None => wrong(format!("the number of rows is {n}, and has to be from 1 to 32767: {text}")),
            Some(n) if rows.most.is_some_and(|most| n > most) => {
                wrong(format!("there are {n} rows, but a table only has {}: {text}", rows.most.unwrap_or_default()))
            }
            Some(n) => Ok(n),
        }
    }

    // -- answers -------------------------------------------------------------

    fn answered(&mut self, s: &Sql<M::Place>, other: Option<&str>, codes: &Codes, values: &[(String, Option<HostSent>)]) -> Done<Result2> {
        let description = self.description;
        self.answer_refused = false;
        // OPEN of an open cursor of OpenESQL, before the database runs the query: with ANSI92ENTRY -19516 and 07005
        // (pih1742952490398 of Visual COBOL 12.0), without it by CHECKDUPCURSOR -19516 and 24000 (ssm1742952490517). The text of
        // -19516 is "Cursor is duplicated" (SQLCODE Values, hqm1742952528237).
        if let (SqlAction::Open { .. }, Some(o)) = (&s.action, s.open_esql.filter(|o| o.check_dup_cursor || o.ansi92_entry)) {
            if let Some(Open { ended_by: None, .. }) = self.session.open.get(&self.cursor_key()) {
                let state = if o.ansi92_entry { "07005" } else { "24000" };
                return Ok(Result2 { ending: Ending { code: -19516, state: Some(state.into()), message: Some("Cursor is duplicated".into()), ..Ending::default() }, ..Result2::default() });
            }
        }
        // "You cannot use the CURRENT OF clause with a cursor declared with a join", as its ROWID
        // is not of one table (Pro*COBOL Programmer's Guide 10.2, 5-12).
        if matches!(s.action, SqlAction::Open { .. }) && s.oracle.is_some() && self.cursor().current_of {
            if let Some(Err(why)) = other.map(to_database::of_one_table) {
                return wrong(format!("{why}: {}", short(&s.text)));
            }
        }
        // Some databases open it again: so does Pro*COBOL with MODE=ORACLE, while with the other
        // modes the OPEN ended with SQL-02117 already (`Executing::opened_again`). OpenESQL closes it and
        // opens it again (NOCHECKDUPCURSOR, ssm1742952490517 of Visual COBOL 12.0), or gave an error above.
        // Refused before the database runs the query.
        if matches!(s.action, SqlAction::Open { .. }) {
            let key = self.cursor_key();
            let opens_again = s.oracle.is_some() || s.open_esql.is_some();
            if let (Some(Open { ended_by: None, .. }), false) = (self.session.open.get(&key), opens_again) {
                return wrong(format!("the cursor {} is open already, and what happens then is not supported", key.1));
            }
        }
        // DESCRIBE BIND VARIABLES FOR of OpenESQL describes the input parameters (HRDBRHESQL0C of
        // Visual COBOL 11.0), while the answers of a description of the input describe columns:
        // only a database through ODBC runs it (SQLDescribeParam, see `from_odbc`).
        if matches!(s.action, SqlAction::Describe { bind: true, .. }) && !self.description.database.as_ref().is_some_and(|d| d.server.is_odbc()) {
            let why = "as it describes the input parameters (HRDBRHESQL0C), and the answers of a description of the input describe columns";
            return wrong(format!("not supported without a database through ODBC: DESCRIBE BIND VARIABLES FOR, {why}: {}", short(&s.text)));
        }
        let from_database: Answer;
        let by_answer = !self.to_the_database(s, other);
        let answer = match !by_answer {
            // The answers are for the characters of the values.
            false => match self.answer(s, other, &texts_of(values)) {
                // An answer which tells the SQLCODE decides; one of rows, and `other-sql`, are for a statement which has its connection.
                answer if !self.answer_refused && s.open_esql.is_some() && !answer.as_ref().is_ok_and(|a| a.tells_code) => match self.by_its_connection(s, &texts_of(values))? {
                    Some(a) => {
                        from_database = a;
                        Ok(&from_database)
                    }
                    None => {
                        if answer.is_err() {
                            self.without_an_answer(s, other)?;
                        }
                        answer
                    }
                },
                answer => answer,
            },
            // What the database refuses is refused: the rows which an OPEN left in the session
            // are none, and a FETCH would else get NOT FOUND from them.
            true => {
                // Those of a statement of the runtime itself are not of this one.
                if let Some(db) = self.session.database.as_mut() {
                    db.warnings();
                }
                let mut given = self.from_database(s, other, codes, values)?;
                let warnings = self.session.database.as_mut().map(|db| db.warnings()).unwrap_or_default();
                // The client of Oracle hides ORA-24347 behind the end of the rows, ORA-01403 (design/probes/procobol-sqlca).
                if given.ending.code == 0 {
                    given.ending.warnings.extend(flags_of(&warnings));
                    // One which `to_database::compiled` did not take is of a block.
                    self.block_compiled = warnings.contains(&24344) && !given.ending.warnings.contains(&5);
                }
                from_database = given;
                Ok(&from_database)
            }
        };
        // An ALTER SESSION which the description answers changes what the blocks of the interpreter go by, and nothing tells to what.
        let text = other.unwrap_or(&s.text);
        if by_answer && description.database.as_ref().is_some_and(|d| d.plsql == crate::Plsql::Interpreter) && cobaltite_plsql::is_alter_session(text) {
            let code = match &answer {
                Ok(a) => a.ending.code,
                Err(_) => description.other_sql.as_ref().map_or(0, |e| e.code),
            };
            if code >= 0 {
                if self.session.database.is_none() {
                    self.session.database = Some(database::open(description).or_else(wrong)?);
                }
                let connection = format!("{}@{}", self.context.map_or(String::new(), |c| c.to_string()), self.at.as_ref().map_or(String::new(), |(_, name)| name.to_uppercase()));
                let db = self.session.database.as_mut().expect("it is opened");
                db.at(&connection);
                db.session_changed(text);
            }
        }
        // Dates, times and timestamps are for OpenESQL, whose pages tell how PIC X host variables get them.
        if let Ok(a) = &answer {
            let rows = a.rows.iter().chain(&a.result_sets).flat_map(|r| r.iter()).chain(a.opens.iter().flat_map(|(_, r)| r.iter()));
            if s.open_esql.is_none() && rows.flatten().any(|c| matches!(c, Cell::Datetime(_))) {
                return wrong(format!("the answer in line {} of the description of the input has a date, a time or a timestamp, which are for OpenESQL: {}", a.line, short(&s.text)));
            }
            // TRUE and FALSE are of the BOOLEAN of Oracle 23, into host variables (Pro*COBOL Programmer's
            // Guide 23, 5.4); of descriptors the guide tells BOOLEAN for C only (9.18).
            let rows = a.rows.iter().chain(&a.result_sets).flat_map(|r| r.iter()).chain(a.opens.iter().flat_map(|(_, r)| r.iter()));
            if rows.flatten().any(|c| matches!(c, Cell::Boolean(_))) {
                if s.oracle.is_none() {
                    return wrong(format!("the answer in line {} of the description of the input has true or false, which are for the BOOLEAN of Pro*COBOL: {}", a.line, short(&s.text)));
                }
                if s.into_ansi.is_some() || s.into_oracle.is_some() {
                    let why = "as the Pro*COBOL Programmer's Guide 23 tells BOOLEAN of descriptors for C only (9.18)";
                    return wrong(format!("not supported: the answer in line {} of the description of the input has true or false for a descriptor, {why}: {}", a.line, short(&s.text)));
                }
            }
        }
        let only = |ending: &Ending| Ok(Result2 { ending: ending.clone(), ..Result2::default() });
        let for_others = || Result2 { ending: description.other_sql.clone().unwrap_or_default(), is_other: true, ..Result2::default() };
        // A CALL of Pro*COBOL gives values back as a block does (10.2, 6-16, 9-22); that of OpenESQL is `calls_dynamically`.
        let dynamic_call = s.oracle.is_some() && other.is_some_and(is_call);
        let dynamic_block = matches!(s.action, SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. }) && (dynamic_call || other.is_some_and(is_plsql_block));
        // CLOSE of the cursor of a stored procedure of OpenESQL gives the parameters which come back and the result: OPEN
        // (HRDBRHESQL0L of Visual COBOL 11.0) and BKDBDBESQLS017 tell of "the output host variables" that they are updated
        // "when the cursor of a call of a stored procedure is closed".
        let closes_call = match (&s.action, s.open_esql) {
            (SqlAction::Close { .. }, Some(_)) => match &self.cursor().query {
                Query::Text { text, uses, .. } if to_odbc::is_open_esql_call(text) => match &answer {
                    Ok(a) if by_answer => Some(self.answered_uses(a, uses, &uses.iter().map(|h| h.way).collect::<Vec<_>>(), &s.text)?),
                    _ => Some(uses.clone()),
                },
                Query::Text { .. } => None,
                // Into the host variables of USING of its OPEN.
                Query::Prepared(_) => {
                    let key = self.cursor_key();
                    if by_answer && answer.as_ref().is_ok_and(|a| a.sets_hosts()) {
                        self.call_storage(&key, &s.text)?;
                    }
                    match (self.session.called_cursors.remove(&key), &answer) {
                        (Some(c), Ok(a)) if by_answer => Some(self.answered_uses(a, &c.uses, &c.ways, &s.text)?),
                        (c, _) => c.map(|c| c.uses),
                    }
                }
            },
            _ => None,
        };
        // A call of a stored procedure in dynamic SQL gives its values back as a static one (cdz1742952471651 of Visual COBOL 12.0).
        // One which gives something back needs an answer, which tells what.
        let calls_dynamically = s.open_esql.is_some()
            && matches!(s.action, SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. })
            && other.is_some_and(|t| odbc::dynamic_call(t).is_some() && match &answer {
                Ok(a) => a.sets_hosts(),
                Err(_) => odbc::marker_ways(t).iter().any(|w| w.comes_back()),
            });
        self.code_told = by_answer && answer.as_ref().is_ok_and(|a| a.tells_code);
        if let Ok(a) = &answer {
            // "Processing stops at the row that caused the error" (Pro*COBOL Programmer's Guide 10.2, 7-6, 8-8): the rows before it.
            let has_tables = s.oracle.is_some() && s.into.iter().any(|h| h.occurs.is_some()) && !matches!(s.action, SqlAction::Open { .. });
            if a.line != 0 && a.ending.code < 0 && a.rows.is_some() && !has_tables {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has rows and an error, which only SELECT INTO and FETCH of Pro*COBOL into host tables have, the rows before the error (Programmer's Guide 10.2, 7-6, 8-8): {text}", a.line));
            }
            if !a.sets.is_empty() && !matches!(s.action, SqlAction::Call) && !dynamic_block && !calls_dynamically && closes_call.is_none() {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has `sets`, which is only for CALL: {text}", a.line));
            }
            // Cursor variables are opened by blocks of PL/SQL, and not in dynamic SQL (6-23, 6-27).
            if !a.opens.is_empty() && !matches!(s.action, SqlAction::Call) {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has `opens`, which is only for a block of PL/SQL or CALL, as cursor variables are not supported in dynamic SQL (Pro*COBOL Programmer's Guide 10.2, 6-27): {text}", a.line));
            }
        }
        match s.action {
            _ if s.describes.is_some() || s.describes_ansi.is_some() || s.describes_oracle.is_some() => match answer {
                Ok(a) => Ok(Result2 { ending: a.ending.clone(), columns: a.columns.clone(), ..Result2::default() }),
                // DESCRIBE INPUT and DESCRIBE BIND VARIABLES tell what the text of the statement
                // has, which needs no answer.
                Err(_) if !self.answer_refused && s.describes_ansi.as_ref().is_some_and(|(_, is_input)| *is_input) && description.other_sql.is_some() => Ok(for_others()),
                Err(_) if !self.answer_refused && s.describes_oracle.as_ref().is_some_and(|(_, is_bind)| *is_bind) && description.other_sql.is_some() => Ok(for_others()),
                Err(e) => match self.not_described(s) {
                    Some(why) => wrong(format!("{why}; the description of the input needs an answer for {}", short(&s.text))),
                    None => Err(e),
                },
            },
            SqlAction::Open { .. } => {
                let key = self.cursor_key();
                let a = answer?;
                if a.ending.code < 0 {
                    // -19516, which an answer can tell too, says that the cursor is open (ssm1742952490517).
                    if s.open_esql.is_some() && a.ending.code != -19516 {
                        self.closed_by_failed_open(&key);
                    }
                    return only(&a.ending);
                }
                let Some(rows) = &a.rows else { return lacks(a, "rows", "a cursor is opened") };
                let c = self.cursor();
                let text = other.filter(|_| matches!(c.query, Query::Prepared(_))).map(str::to_string);
                // CURRENT OF makes Pro*COBOL add FOR UPDATE (3-16).
                let for_update = s.oracle.is_some() && (c.current_of || other.is_some_and(is_for_update));
                let statement = match &c.query {
                    Query::Prepared(name) => Some(name.clone()),
                    Query::Text { .. } => None,
                };
                let database = self.at.as_ref().map(|(_, name)| name.clone());
                let result_sets = a.result_sets.iter().cloned().collect();
                let connection = self.session.connection_at(database.as_ref());
                let query = other.filter(|_| s.open_esql.is_some()).map(|text| match &self.at {
                    Some((at, _)) => format!("{at} {text}"),
                    None => text.to_string(),
                });
                let open = Open { text, statement, rows: rows.clone(), at: vec![At::row(0)], size: 1, fetched: 0, holds: c.holds, for_update, ended_by: None, closed: false, unsettled: false, stopped: false, database, query, connection, result_sets, nationals: None, executed: false, stale: false, releases: self.releases(s) };
                self.session.closed.remove(&key);
                // A database through ODBC has kept them (`from_odbc`).
                if by_answer && s.open_esql.is_some() {
                    self.session.called_cursors.remove(&key);
                    if let Some(text) = other.filter(|t| matches!(self.cursor().query, Query::Prepared(_)) && odbc::dynamic_call(t).is_some()) {
                        let ways = odbc::marker_ways(text);
                        let uses = s.uses.iter().map(|h| self.lasting_host(h)).collect::<Done<Vec<_>>>()?;
                        self.session.called_cursors.insert(key.clone(), CalledCursor { uses, ways });
                    }
                }
                self.session.open.insert(key, open);
                only(&a.ending)
            }
            SqlAction::Fetch { ref from, is_rowset, .. } => {
                let key = self.cursor_key();
                let name = &key.1;
                let is_table = s.into.iter().any(|h| h.occurs.is_some()) || s.into_ansi.is_some() || (s.into_oracle.is_some() && s.rows.is_some());
                let size = match self.session.open.get(&key) {
                    _ if !is_rowset => None,
                    open => Some(open.map_or(1, |o| o.size)),
                };
                let n = (is_rowset || is_table).then(|| self.row_count(s, size)).transpose()?.map(|n| n as i64);
                let start = match from {
                    FetchFrom::Next => Start::Next,
                    FetchFrom::Prior => Start::Prior,
                    FetchFrom::First => Start::First,
                    FetchFrom::Last => Start::Last,
                    FetchFrom::Current => Start::Current,
                    FetchFrom::Before => Start::Before,
                    FetchFrom::After => Start::After,
                    FetchFrom::Absolute(n) => Start::Absolute(self.sql_number(n)?),
                    FetchFrom::Relative(n) => Start::Relative(self.sql_number(n)?),
                };
                let c = self.cursor();
                // SQLERRD(1) and SQLERRD(2) as the rows of the cursor are of Db2; of Pro*COBOL they are reserved for future
                // use (Programmer's Guide 19 and 23, 8.3.4.5, p. 8-9; the point USQ057), and of OpenESQL they are refused
                // when the program is lowered.
                let may_count = c.scrolls && c.counts_rows != Some(false) && s.oracle.is_none() && s.open_esql.is_none();
                let scrolls = c.scrolls;
                if let Ok(a) = answer {
                    // OpenESQL: some rows, but fewer than the elements of the tables, of which no page gives
                    // the SQLCODE (the point USQ089): the answer has to tell it.
                    if let (Some(n), Some(_), false) = (n, s.open_esql, a.tells_code) {
                        let given = a.rows.as_ref().map_or(0, |r| r.len());
                        if (1..n as usize).contains(&given) {
                            return lacks(a, "sqlcode", "there are less rows than in the tables, and no page of OpenESQL gives the SQLCODE then (USQ089)");
                        }
                    }
                    let mut result = match n {
                        _ if s.into.is_empty() && s.into_ansi.is_none() && s.into_oracle.is_none() => match a.rows {
                            Some(_) => return no_place_for_rows(a.line, s),
                            None => Result2 { ending: a.ending.clone(), ..Result2::default() },
                        },
                        None => single_row(s, a, description)?,
                        Some(n) => several_rows(s, a, n as usize, description)?,
                    };
                    if scrolls && s.oracle.is_some() && a.line == 0 {
                        // Where the database says that the cursor is; after a FETCH beyond its rows
                        // not known (`beyond_rows`).
                        if let Some(o) = self.session.open.get_mut(&key) {
                            match a.ending.rows {
                                Some(p) => o.at = vec![At::row(p as i64)],
                                None if result.ending.code == not_found(description, s) => o.at.clear(),
                                None => {}
                            }
                        }
                    }
                    // An error at a row of host tables: the rows before it count (7-6), those of the database or of an
                    // answer which has them and no `row-count`.
                    let stopped = result.ending.code < 0 && s.oracle.is_some() && n.is_some() && !scrolls && has_rows_before(a);
                    // OpenESQL keeps the count of `several_rows`, "the number of rows actually fetched" by this
                    // FETCH (FETCH, HRDBRHESQL0I of Visual COBOL 11.0).
                    if (n.is_some() || s.oracle.is_some()) && s.open_esql.is_none() && (!s.into.is_empty() || s.into_ansi.is_some() || s.into_oracle.is_some()) && !is_rowset && (result.ending.code >= 0 || s.oracle.is_some() && result.count.is_some()) {
                        // That of Oracle and HiRDB is for all which were fetched so far; with
                        // Pro*COBOL also without tables (Pro*COBOL Programmer's Guide 10.2, 8-6).
                        let open = self.session.open.get_mut(&key);
                        let at = a.ending.rows.filter(|_| scrolls && s.oracle.is_some());
                        let all = open.map_or(result.rows.len(), |o| {
                            // A scrollable cursor of Pro*COBOL with a database: the largest number of a row
                            // which it processed (Pro*C/C++ Programmer's Guide 19c, 8.4.4); the database tells
                            // the number of the row where it is now.
                            match at {
                                Some(at) => o.fetched = o.fetched.max(at as usize),
                                None => o.fetched += result.rows.len(),
                            }
                            o.fetched
                        });
                        result.count = Some(all);
                        if at.is_some() || stopped {
                            // It is where the cursor is, or the rows of this FETCH alone, not SQLERRD(3).
                            result.ending.rows = None;
                        }
                    }
                    if may_count {
                        let why = format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) after this FETCH is not known, as it has its own answer in the description of the input: {}", short(&s.text));
                        result.total = Some(Err(why));
                    }
                    return Ok(result);
                }
                let counts_rows = c.counts_rows;
                if self.not_open_with_ansi92(s, &key) {
                    return Ok(Result2 { ending: open_esql_errors::not_open(&s.text), ..Result2::default() });
                }
                let ended_by = self.session.open.get(&key).and_then(|o| o.ended_by).filter(|_| s.open_esql.is_some());
                if let Some(why) = ended_by.and_then(|by| connections::closed_with_connection(name, by, &short(&s.text), true)) {
                    return wrong(why);
                }
                match self.session.open.get_mut(&key) {
                    None => wrong(format!("the cursor {name} is not open, and the description of the input has no answer for {}", short(&s.text))),
                    Some(Open { ended_by: Some(by), .. }) => wrong(format!(
                        "whether the cursor {name} is still open after {by} depends on the database: the description of the input needs an answer for {}",
                        short(&s.text)
                    )),
                    // A scrollable cursor of Pro*COBOL (Programmer's Guide 23, 5.6.1.3), by the OCI
                    // which its runtime uses, as the guide points there: rows are numbered from 1,
                    // CURRENT is RELATIVE 0, and a FETCH which does not get its row is NOT FOUND, OER(1403)
                    // (OCI Programmer's Guide 19c, "About Using Scrollable Cursors in OCI" and
                    // OCIStmtFetch2). SQLERRD(3) is the largest number of a row which it processed (Pro*C/C++
                    // Programmer's Guide 19c, 8.4.4, of the same runtime). Where it is after a FETCH beyond
                    // its rows, none of them tells.
                    Some(open) if s.oracle.is_some() && scrolls => {
                        if n.is_some() {
                            return wrong(format!("not supported yet: host tables with a scrollable cursor of Pro*COBOL: {}", short(&s.text)));
                        }
                        let here = open.at.first().map(|at| at.last);
                        let total = open.rows.len() as i64;
                        let row = match (start, here) {
                            (Start::First, _) => 1,
                            (Start::Last, _) => total,
                            (Start::Absolute(k), _) => k,
                            (Start::Before | Start::After, _) => {
                                return wrong(format!("not supported: FETCH BEFORE and AFTER, which are of Db2 and not of Pro*COBOL (Programmer's Guide 23, 5.6.1.3): {}", short(&s.text)));
                            }
                            (_, None) => {
                                return wrong(format!("{}: the description of the input needs an answer for {}", beyond_rows(name), short(&s.text)));
                            }
                            (Start::Next, Some(p)) => p + 1,
                            (Start::Prior, Some(p)) => p - 1,
                            (Start::Current, Some(p)) => p,
                            (Start::Relative(k), Some(p)) => p + k,
                        };
                        let (rows, ending) = if (1..=total).contains(&row) {
                            open.at = vec![At::row(row)];
                            open.fetched = open.fetched.max(row as usize);
                            (vec![open.rows[row as usize - 1].clone()], Ending::default())
                        } else {
                            open.at.clear();
                            (Vec::new(), Ending { code: not_found(description, s), ..Ending::default() })
                        };
                        Ok(Result2 { rows, ending, count: Some(open.fetched), ..Result2::default() })
                    }
                    Some(open) => {
                        let total = open.rows.len() as i64;
                        let all = open.at.iter().map(|&at| fetched(at, start, n, total)).collect::<Result<Vec<_>, _>>();
                        let all = match all {
                            Ok(all) => all,
                            Err(why) => return wrong(format!("not supported: {why}: {}", short(&s.text))),
                        };
                        let (rows, found, _) = all[0];
                        if all.iter().any(|x| (x.0, x.1) != (rows, found)) {
                            return wrong(format!(
                                "where the cursor {name} is after a FETCH beyond its rows is not certain: the description of the input needs an answer for {}",
                                short(&s.text)
                            ));
                        }
                        // OpenESQL: "If there are no more rows to fetch SQLCODE is set to 100" (FETCH, HRDBRHESQL0I
                        // of Visual COBOL 11.0, wyi1742952484157 of 12.0); of a FETCH into tables which gets some
                        // rows, but fewer than their elements, no page gives the SQLCODE: the point USQ089, before
                        // the host variables get anything.
                        let got = (rows.last - rows.first + 1).max(0);
                        if let (Some(n), Some(_), Found::NotAll) = (n, s.open_esql, found) {
                            if (1..n).contains(&got) {
                                let place = format!(
                                    "not supported: a FETCH into host tables of {n} elements which gets fewer rows, {got}, as the page of FETCH of OpenESQL gives 100 when there are no more rows to fetch, but no page gives the SQLCODE of one which gets some, but fewer (FETCH, HRDBRHESQL0I of Visual COBOL 11.0); an answer in the description of the input can give it with its sqlcode: {}",
                                    short(&s.text)
                                );
                                return wrong(refused_at(decide("USQ089", s), place));
                            }
                        }
                        open.at.clear();
                        for at in all.into_iter().flat_map(|x| x.2) {
                            // Without ROWSET it is on the last one of several rows.
                            let at = if is_rowset { at } else { At::row(at.last) };
                            if !open.at.contains(&at) {
                                open.at.push(at);
                            }
                        }
                        if !matches!(start, Start::Before | Start::After) {
                            open.size = n.filter(|_| is_rowset).unwrap_or(1);
                        }
                        let rows = open.rows[rows.first as usize - 1..rows.last as usize].to_vec();
                        open.fetched += rows.len();
                        let ending = match found {
                            Found::All => Ending::default(),
                            Found::NotAll => Ending { code: not_found(description, s), ..Ending::default() },
                            Found::NotAllBefore => Ending { code: 20237, state: Some("02504".into()), ..Ending::default() },
                        };
                        let count = match n {
                            // OpenESQL: the rows which it got (FETCH of Visual COBOL 11.0).
                            _ if s.open_esql.is_some() => Some(rows.len()),
                            Some(_) if is_rowset => Some(rows.len()),
                            _ if n.is_some() || s.oracle.is_some() => Some(open.fetched),
                            _ => None,
                        };
                        // After the last row, and after FETCH LAST, the description of FETCH in the
                        // SQL Reference of Db2 for z/OS has the rows of the result table in
                        // SQLERRD1 and SQLERRD2. On the last row by another FETCH it is not clear.
                        let after = open.at == [At::row(total + 1)];
                        let is_last = start == Start::Last && found == Found::All;
                        let on_last = open.at.iter().any(|at| at.last >= total);
                        let total = match counts_rows {
                            Some(true) if after || is_last => Some(Ok(total)),
                            Some(true) if on_last => Some(Err(format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) when a FETCH other than LAST ends on the last row is not clear: {}", short(&s.text)))),
                            None if after || is_last || on_last => {
                                let why = format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) is not known, as it is neither INSENSITIVE nor SENSITIVE STATIC: {}", short(&s.text));
                                Some(Err(refused_at(decide("USQ029", s), why)))
                            }
                            _ => None,
                        };
                        Ok(Result2 { rows, ending, count, total, ..Result2::default() })
                    }
                }
            }
            SqlAction::FetchVariable { ref host } => self.fetch_variable(s, host, answer),
            SqlAction::CloseVariable { ref host } => {
                let handle = self.cursor_handle(s, host)?;
                let open = self.session.variables.remove(&handle);
                match (answer, open) {
                    (Ok(a), _) => only(&a.ending),
                    (_, Some(Open { ended_by: None, .. })) => Ok(Result2::default()),
                    (Err(e), _) => if description.other_sql.is_some() && !self.answer_refused { Ok(for_others()) } else { Err(e) },
                }
            }
            // The next result set, before its first row; 100 and 02000 when there is none (Visual COBOL
            // 11.0, GET NEXT RESULT SET; ストアド プロシージャおよび結果セットの操作).
            SqlAction::NextResultSet { .. } => {
                // The driver has the result sets (`from_odbc`).
                if description.database.as_ref().is_some_and(|d| d.server.is_odbc()) {
                    return only(&answer?.ending);
                }
                if let Ok(a) = &answer {
                    if a.rows.is_some() {
                        return wrong(format!("the answer in line {} of the description of the input has rows, but the result sets of a cursor are in `result-sets` of the answer of its OPEN", a.line));
                    }
                    if a.ending.code < 0 {
                        return only(&a.ending);
                    }
                }
                let key = self.cursor_key();
                let Some(open) = self.session.open.get_mut(&key).filter(|o| o.ended_by.is_none()) else {
                    return wrong(format!("the cursor {} is not open, and what GET NEXT RESULT SET does then is not supported", key.1));
                };
                open.query = None;
                match open.result_sets.pop_front() {
                    Some(rows) => {
                        (open.rows, open.at, open.size, open.fetched) = (rows, vec![At::row(0)], 1, 0);
                        Ok(Result2::default())
                    }
                    None => Ok(Result2 { ending: Ending { code: not_found(description, s), state: Some("02000".into()), ..Ending::default() }, ..Result2::default() }),
                }
            }
            SqlAction::Close { .. } => {
                if let (Some(uses), Ok(a)) = (closes_call, &answer) {
                    let of_call = Sql { uses, ..s.clone() };
                    if a.sets_hosts() && !self.set_by_call(&of_call, a)? {
                        return self.null_without_indicator(s);
                    }
                }
                let key = self.cursor_key();
                if let (Err(_), Some(Open { ended_by: Some(by), .. }), true) = (&answer, self.session.open.get(&key), s.open_esql.is_some()) {
                    if let Some(why) = connections::closed_with_connection(&key.1, by, &short(&s.text), false) {
                        return wrong(why);
                    }
                }
                let open = no_longer_open(&mut self.session.open, &mut self.session.released, &key);
                let database = open.as_ref().map(|o| o.database.clone());
                let result = match (answer, open) {
                    (Ok(a), _) => only(&a.ending),
                    (_, Some(Open { ended_by: None, .. })) => Ok(Result2::default()),
                    (Err(e), _) => if description.other_sql.is_some() && !self.answer_refused { Ok(for_others()) } else { Err(e) },
                };
                // Pro*COBOL: a cursor which CLOSE closed, whose CLOSE again is settled (`Executing::not_closed`).
                if let (Some(database), Ok(r), Some(_)) = (database, &result, s.oracle) {
                    if r.ending.code >= 0 {
                        self.session.closed.insert(key, database);
                    }
                }
                result
            }
            // It can set something, which has to be told. With INTO it receives the value which the
            // function returns as well (G E-9, 6-16).
            SqlAction::Call if !s.uses.is_empty() || !s.into.is_empty() => {
                let a = answer?;
                if a.rows.is_some() && s.into.is_empty() {
                    return wrong(format!("the answer in line {} of the description of the input has rows, but CALL needs `sets`", a.line));
                }
                let ordered = match by_answer && s.open_esql.is_some() && !a.sets.is_empty() {
                    true => Some(Sql { uses: self.answered_uses(a, &s.uses, &self.ways_of(s), &s.text)?, ..s.clone() }),
                    false => None,
                };
                if a.sets_hosts() && !self.set_by_call(ordered.as_ref().unwrap_or(s), a)? {
                    return self.null_without_indicator(s);
                }
                self.open_variables(s, a)?;
                if s.into.is_empty() {
                    return only(&a.ending);
                }
                returned(s, a, description)
            }
            SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. } if calls_dynamically => {
                let a = answer?;
                if a.rows.is_some() {
                    return wrong(format!("the answer in line {} of the description of the input has rows, but a call of a stored procedure in dynamic SQL gives its values back with `sets`: {}", a.line, short(&s.text)));
                }
                // Those of a database through ODBC are by their places.
                let ordered = Sql { uses: self.answered_uses(a, &s.uses, &self.ways_of(s), &s.text)?, ..s.clone() };
                if !self.set_by_call(if by_answer { &ordered } else { s }, a)? {
                    return self.null_without_indicator(s);
                }
                only(&a.ending)
            }
            // A PL/SQL block of dynamic SQL Method 2 takes its host variables all in USING, and
            // assigns the output ones there too (Pro*COBOL Programmer's Guide 10.2, 9-22).
            SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. } if dynamic_block => {
                // `other-sql` is for a CALL which gives nothing back, as it has no place-holders. One with a host table no database takes.
                let has_place_holders = !s.uses.is_empty() || s.using_ansi.is_some() || s.using_oracle.is_some();
                let by_others = dynamic_call && description.other_sql.is_some() && (!has_place_holders || s.uses.iter().any(|h| h.occurs.is_some()));
                let a = match answer {
                    Err(_) if by_others => return Ok(for_others()),
                    answer => answer?,
                };
                if a.rows.is_some() {
                    let what = if dynamic_call { "CALL" } else { "a block of PL/SQL" };
                    return wrong(format!("the answer in line {} of the description of the input has rows, but {what} gives its values back with `sets`: {}", a.line, short(&s.text)));
                }
                if !a.sets.is_empty() && !self.set_by_dynamic_call(s, other.unwrap_or_default(), a)? {
                    return self.null_without_indicator(s);
                }
                only(&a.ending)
            }
            _ if s.into.iter().any(|h| h.occurs.is_some()) => {
                let (a, n) = (answer?, self.row_count(s, None)? as usize);
                let given = a.rows.as_ref().map_or(n, |r| r.len());
                if (1..n).contains(&given) && !a.tells_code && s.open_esql.is_none() {
                    // The documents do not have it.
                    return lacks(a, "sqlcode", "there are less rows than in the tables");
                }
                let mut result = several_rows(s, a, n, description)?;
                // The rows of an answer before its error (7-6).
                if s.oracle.is_some() && result.ending.code < 0 && has_rows_before(a) {
                    result.ending.rows = i32::try_from(result.rows.len()).ok();
                }
                Ok(result)
            }
            // Pro*COBOL tells the rows of SELECT INTO in SQLERRD(3) (8-6).
            // The row of RETURNING goes into the INTO descriptor of EXECUTE and OPEN (10-17, 10-18).
            _ if !s.into.is_empty() || s.into_ansi.is_some() => single_row(s, answer?, description).map(|r| {
                let count = (s.oracle.is_some() && r.ending.code >= 0).then_some(r.rows.len());
                Result2 { count: r.count.or(count), ..r }
            }),
            _ => match answer {
                Ok(a) if a.rows.is_some() => match (&s.action, s.open_esql) {
                    (SqlAction::ExecuteImmediate { .. }, Some(_)) => Ok(open_esql_errors::rows_discarded(a)),
                    _ => no_place_for_rows(a.line, s),
                },
                Ok(a) => only(&a.ending),
                Err(e) => if description.other_sql.is_some() && !self.answer_refused { Ok(for_others()) } else { Err(e) },
            },
        }
    }

    /// OpenESQL: the connection which a statement is for, as far as its autocommit mode goes: that of AT, or the
    /// current one (`Some(None)` for the one made by CONNECT without AS). `None` when that is not known, after
    /// CONNECT, SET CONNECTION or DISCONNECT named it by a host variable.
    fn connection_key(&self) -> Option<Option<String>> {
        match &self.at {
            Some((_, name)) => Some(Some(connection_name(name))),
            None => self.session.connection.clone(),
        }
    }

    /// OpenESQL: whether a statement is committed after it (HRDBRHSQLO06, GUID-89019343). SET AUTOCOMMIT sets
    /// the mode of one connection, and a new connection starts with that of the directives.
    fn commits_each(&self, o: OpenEsqlOptions) -> bool {
        match self.connection_key() {
            Some(key) => !self.session.begun.contains(&key) && self.session.autocommit.get(&key).copied().unwrap_or(o.commits_each()),
            // Nothing is then set for any connection (see `autocommit_refused`).
            None => o.commits_each(),
        }
    }

    /// OpenESQL, before a statement: why it is refused, as the autocommit mode of the connections would no more
    /// be followed. SET AUTOCOMMIT and BEGIN TRANSACTION are for one connection (HRDBRHSQLO06), so they are
    /// refused while the current one is not known; and CONNECT, SET CONNECTION and DISCONNECT with a host
    /// variable are refused once one connection has a mode of its own.
    fn autocommit_refused(&self, text: &str) -> Option<&'static str> {
        let w = words(text);
        let is = |a: &str, b: &str| w.first().is_some_and(|x| x == a) && w.get(1).is_some_and(|x| x == b);
        let sets = is("SET", "AUTOCOMMIT") || is("BEGIN", "TRAN") || is("BEGIN", "TRANSACTION");
        if sets && self.session.connection.is_none() {
            return Some("as the current connection was chosen by a host variable, whose autocommit mode is not followed here (SET AUTOCOMMIT, HRDBRHSQLO06)");
        }
        let by_host = match connection_change(&w) {
            Some(Change::Connect(None) | Change::Set(None) | Change::Disconnect(Disconnected::Host)) => true,
            _ => false,
        };
        if by_host && !(self.session.autocommit.is_empty() && self.session.begun.is_empty()) {
            return Some("as it names a connection by a host variable after SET AUTOCOMMIT or BEGIN TRANSACTION gave a connection its own autocommit mode, which is then not followed here (SET AUTOCOMMIT, HRDBRHSQLO06)");
        }
        None
    }

    /// OpenESQL after a statement: SET AUTOCOMMIT sets the autocommit mode of the connection, which overrides
    /// AUTOCOMMIT; in it BEGIN TRANSACTION starts a transaction which the next COMMIT or ROLLBACK ends, after
    /// which the connection is in autocommit mode again; and each other statement is committed after it
    /// (HRDBRHSQLO06, GUID-89019343). A connection which CONNECT makes starts with the mode of the directives,
    /// and one which DISCONNECT ends loses its own. Whether the commit of autocommit mode closes the cursors which
    /// are open no page tells, so a FETCH of one then needs its own answer, as after COMMIT.
    fn autocommits(&mut self, o: OpenEsqlOptions, what: &[String], code: i32, ends: bool) {
        // What failed changed no connection; the cursors are marked then as for any other statement.
        if let Some(change) = connection_change(what).filter(|_| code >= 0) {
            let session = &mut self.session;
            match change {
                Change::Connect(key) => {
                    if let Some(k) = &key {
                        session.autocommit.remove(k);
                        session.begun.remove(k);
                    }
                    session.connection = key;
                }
                Change::Set(key) => session.connection = key,
                Change::ConnectAt => {
                    if let Some((_, name)) = &self.at {
                        let key = Some(connection_name(name));
                        session.autocommit.remove(&key);
                        session.begun.remove(&key);
                    }
                }
                Change::Disconnect(Disconnected::All) => {
                    session.autocommit.clear();
                    session.begun.clear();
                    session.connection = Some(None);
                }
                Change::Disconnect(Disconnected::Current) => {
                    if let Some(key) = session.connection.clone() {
                        session.autocommit.remove(&key);
                        session.begun.remove(&key);
                    }
                }
                Change::Disconnect(Disconnected::Named(key)) => {
                    session.autocommit.remove(&key);
                    session.begun.remove(&key);
                }
                // Nothing is set for any connection then (`autocommit_refused`).
                Change::Disconnect(Disconnected::Host) => {}
            }
            return;
        }
        let is = |a: &str, b: &str| what.first().is_some_and(|w| w == a) && what.get(1).is_some_and(|w| w == b);
        let key = self.connection_key();
        if is("SET", "AUTOCOMMIT") {
            if let (Some(key), true) = (key, code >= 0) {
                // ON or OFF, with = before it or without (SET AUTOCOMMIT).
                self.session.autocommit.insert(key, what.iter().skip(2).any(|w| w.ends_with("ON")));
            }
            return;
        }
        if ends {
            if let Some(key) = key {
                self.session.begun.remove(&key);
            }
            return;
        }
        let commits = self.commits_each(o);
        if is("BEGIN", "TRAN") || is("BEGIN", "TRANSACTION") {
            if let (Some(key), true) = (key, commits && code >= 0) {
                self.session.begun.insert(key);
            }
            return;
        }
        // All open cursors are marked, of every connection, and also those WITH HOLD and those which
        // CLOSE_ON_COMMIT=NO or BEHAVIOR=UNOPTIMIZED keep open after COMMIT: those pages are about the statement
        // COMMIT (GUID-A6D23CA1), and no page tells that the commit of autocommit mode is one, nor which connection
        // a cursor without AT is on after SET CONNECTION. A mark only asks the description for the answer of the
        // next FETCH, so marking more than is closed refuses more, but never gives a wrong row.
        if commits {
            for open in self.session.open.values_mut() {
                open.ended_by.get_or_insert("the commit of autocommit mode");
            }
        }
    }

    /// Whether the database of `[database]` executes a statement, and not the answers of the
    /// description (docs/using/input/databases.md, "A database for Pro*COBOL"): with `connect` each statement but the
    /// blocks of PL/SQL of `plsql = "mock"`; without it only the blocks, and CALL, of `plsql = "interpreter"`.
    fn to_the_database(&self, s: &Sql<M::Place>, other: Option<&str>) -> bool {
        let Some(d) = &self.description.database else {
            return false;
        };
        // A database of OpenESQL through ODBC answers every statement (input.md, "A database
        // through ODBC").
        if d.server.is_odbc() {
            return true;
        }
        let block = match s.action {
            // CALL of SQL, and CREATE or DROP of stored subprograms and packages, are the
            // interpreter's when it has the blocks: with plsql = "interpreter" it keeps them.
            SqlAction::Call => gives_back(&s.text),
            // A CALL in dynamic SQL too, but with plsql = "mock" it stays with the database of `connect`.
            SqlAction::ExecutePrepared { .. } | SqlAction::ExecuteImmediate { .. } => {
                other.is_some_and(|t| is_plsql_block(t) || is_stored_ddl(t) || d.plsql == crate::Plsql::Interpreter && is_call(t))
            }
            SqlAction::Execute => is_stored_ddl(&s.text),
            _ => false,
        };
        match block {
            true => d.plsql != crate::Plsql::Mock,
            false => d.connect.is_some(),
        }
    }

    /// Finds the next answer for a statement, by its text or by the one which
    /// it executes, and by what is in its host variables.
    fn answer(&mut self, s: &Sql<M::Place>, other: Option<&str>, values: &[(String, Option<String>)]) -> Done<&'a Answer> {
        match find_answer(self.description, self.given, s, self.at.as_ref().map(|(at, _)| at.as_str()), other, values) {
            Lookup::Found(a) => Ok(a),
            Lookup::Missing(text) => wrong(text),
            Lookup::Refused(text) => {
                self.answer_refused = true;
                wrong(text)
            }
        }
    }

    // -- host variables ------------------------------------------------------

    /// TRUE or FALSE of a BOOLEAN column into a host variable: a PIC 9 gets 1 or 0, a PIC X "a true
    /// or false value" (Pro*COBOL Programmer's Guide 23, 5.4; Table 4-3 has PIC 9(1) and PIC X(5) for
    /// BOOLEAN). That value is the text of CAST to CHAR(n): 'TRUE' if n is at least 4 and 'FALSE' if
    /// it is at least 5, with spaces after it, and an error otherwise; to VARCHAR(n) without the
    /// spaces (SQL Language Reference 23, Boolean Data Type).
    fn put_boolean(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, b: bool) -> Done<()> {
        if s.oracle.is_none() {
            return wrong(format!("the description of the input has true or false for {}, which are for the BOOLEAN of Pro*COBOL: {}", h.name, short(&s.text)));
        }
        if let Some(e) = h.external.as_ref().filter(|e| e.kind != ExternalType::Boolean) {
            let why = "as the Pro*COBOL Programmer's Guide 23 tells what a PIC X and a PIC 9 get from a BOOLEAN (5.4), and not what other external datatypes do";
            return wrong(format!("not supported: true or false of the description of the input for {}, which is VAR {}, {why}: {}", h.name, e.kind.name(), short(&s.text)));
        }
        let plain = Host { external: None, ..h.clone() };
        let (place, varying) = match &h.value {
            HostValue::Item(p) => (p, false),
            HostValue::Varying { text, .. } => (text, true),
        };
        match self.m.kind(place) {
            Kind::Number(_) if !varying => self.set_host(&plain, &Value::Number(Decimal::new(b as i128, 0))),
            Kind::Text | Kind::RightText => {
                let word = if b { "TRUE" } else { "FALSE" };
                let size = self.m.size(place)?;
                if size < word.len() {
                    return wrong(format!(
                        "{} has {size} bytes, too few for {word}: a CAST of BOOLEAN to CHAR(n) or VARCHAR(n) is an error then (SQL Language \
                         Reference 23, Boolean Data Type), whose number the manuals do not give; the description of the input can give it as \
                         `sqlcode`: {}",
                        h.name,
                        short(&s.text)
                    ));
                }
                let text = if varying { word.to_string() } else { format!("{word:<size$}") };
                self.set_host(&plain, &Value::Text(text))
            }
            _ => {
                let why = "as the Pro*COBOL Programmer's Guide 23 tells what a PIC X and a PIC 9 get from a BOOLEAN (5.4), and not what others do";
                wrong(format!("not supported: true or false of the description of the input for {}, which is neither, {why}: {}", h.name, short(&s.text)))
            }
        }
    }

    /// What a host variable of VAR ... IS BOOLEAN gives the database: "TRUE" or "true", "FALSE" or
    /// "false"; an integer other than 0 is TRUE and 0 is FALSE (Pro*COBOL Programmer's Guide 23,
    /// 4.1.2.24).
    fn boolean_in(&self, h: &Host<M::Place>) -> Done<String> {
        let truth = match &h.value {
            HostValue::Item(p) if matches!(self.m.kind(p), Kind::Number(_)) => {
                let n = self.number(p)?;
                match n.to_integer() {
                    Some(i) => i != 0,
                    None => {
                        let why = "and a BOOLEAN takes TRUE, true, FALSE, false or an integer (Pro*COBOL Programmer's Guide 23, 4.1.2.24)";
                        return wrong(format!("{} has {}, which is not an integer, {why}", h.name, written(n)));
                    }
                }
            }
            value => {
                let text = self.host_text(value)?;
                match text.trim_end_matches(' ') {
                    "TRUE" | "true" => true,
                    "FALSE" | "false" => false,
                    t => match t.parse::<i128>() {
                        Ok(n) => n != 0,
                        Err(_) => {
                            let why = "the values of a BOOLEAN (Pro*COBOL Programmer's Guide 23, 4.1.2.24)";
                            return wrong(format!("{} has {t:?}, which is not TRUE, true, FALSE, false or an integer, {why}", h.name));
                        }
                    },
                }
            }
        };
        Ok(if truth { "TRUE" } else { "FALSE" }.to_string())
    }

    /// The value of a host variable of a descriptor or of the SQLDA of Method 4 whose TYPE gives
    /// it an external datatype, for a bind variable: what [`Self::host_value`] gives, except
    /// RAW, LONG RAW, VARRAW and LONG VARRAW, which are their bytes as hexadecimal characters,
    /// which the database makes the same RAW, as EXEC SQL VAR sends them (Pro*COBOL Programmer's
    /// Guide 10.2, 4-6 to 4-8, Table 11-2 on 11-12; the same for VAR, 4-34 to 4-36).
    fn descriptor_value(&self, h: &Host<M::Place>) -> Done<Option<HostSent>> {
        if let Some(e) = &h.external {
            if e.kind.is_raw() {
                if let Some(i) = &h.indicator {
                    if self.number(i)?.is_negative() {
                        return Ok(None);
                    }
                }
                let (data, _) = self.external_data(h, e)?;
                return Ok(Some(HostSent::of_text(data.iter().map(|b| format!("{b:02X}")).collect())));
            }
        }
        self.host_value(h)
    }

    /// What is in a host variable: its characters, and the bytes which go to a database (see
    /// [`HostSent`]). The elements of a host table go as a host variable of their kind does: a
    /// `PIC X` with its trailing blanks with PICX=CHARF (Pro*COBOL Programmer's Guide 10.2, 14-25; T0352).
    fn host_value(&self, h: &Host<M::Place>) -> Done<Option<HostSent>> {
        if let Some(value) = self.handle_value(h)? {
            return Ok(value.map(HostSent::of_text));
        }
        if let Some(i) = &h.indicator {
            if self.number(i)?.is_negative() {
                return Ok(None);
            }
        }
        if h.external.as_ref().is_some_and(|e| e.kind == ExternalType::Boolean) {
            return self.boolean_in(h).map(|b| Some(HostSent::of_text(b)));
        }
        // SQL TYPE IS BINARY(n), VARBINARY(n) and LONG-VARBINARY(n) of OpenESQL go as their bytes, those of VARBINARY as
        // far as the length item tells: "OpenESQL does not perform data conversion" (tkm1742952540666 and
        // tvg1742952540748 of Visual COBOL 12.0), so that they are no characters of a code page and no NUL ends them
        // ("Use SQL TYPE host variables", of the same pages). The answers compare them as those of RAW ([`raw_text`]);
        // through ODBC the driver gets the bytes themselves (`param`).
        if h.binary && h.external.is_none() {
            return self.data_bytes(h).map(|b| Some(HostSent::of_text(raw_text(b))));
        }
        if let (Some(form), HostValue::Item(p)) = (h.form, &h.value) {
            if form.kind.is_record() {
                let name = h.name.trim_start_matches(':');
                return records::sent(form, self.m.bytes(p)?).map(|t| Some(HostSent::of_text(t))).or_else(|why| wrong(format!("{name} cannot be sent, as {why}")));
            }
            // The trailing spaces are not sent "except for the first space if the value is all spaces" (vae1742952543366 of Visual COBOL 12.0).
            if form.kind == SqlFormKind::CharVarying && self.m.bytes(p)?.iter().all(|&b| b == b' ') {
                return Ok(Some(HostSent::of_text(" ".to_string())));
            }
            if form.kind == SqlFormKind::Datetime {
                return self.datetime_text(p).map(Some);
            }
        }
        // The driver may get the bytes of a group of two items at level 49 (`param`, which refuses text of an unknown code page).
        if let (true, HostValue::Varying { .. }, None, None) = (self.to_driver, &h.value, &h.external, h.form) {
            let bytes = self.data_bytes(h)?;
            if self.only_ascii(bytes, &h.name).is_err() {
                return Ok(Some(HostSent::of_text(raw_text(bytes))));
            }
        }
        if let Some(e) = &h.external {
            if matches!(
                e.kind,
                ExternalType::Decimal
                    | ExternalType::Display
                    | ExternalType::DisplayTrailing
                    | ExternalType::Unsigned
                    | ExternalType::UnsignedDisplay
                    | ExternalType::OverpunchLeading
                    | ExternalType::OverpunchTrailing
                    | ExternalType::Integer
                    | ExternalType::Float
            ) {
                if let HostValue::Item(p) = &h.value {
                    match self.m.kind(p) {
                        Kind::Number(_) => return Ok(Some(HostSent::of_text(written(self.number_sent(p, e.kind == ExternalType::Unsigned)?)))),
                        Kind::Floating(f) if f.is_hexadecimal() => return Ok(Some(HostSent::of_text(written(self.m.hexadecimal(p)?)))),
                        Kind::Floating(f) if self.oracle => return Ok(Some(HostSent::of_text(f.with_15_digits(self.m.bytes(p)?)?))),
                        Kind::Floating(_) => {
                            let shown = display_as(Style::Readable, self.m.kind(p), self.m.bytes(p)?)?;
                            return Ok(Some(HostSent::of_text(String::from_utf8_lossy(&shown).trim().to_string())));
                        }
                        Kind::ExternalFloat(_) => {
                            return wrong(format!("not yet: EXEC SQL with the external floating-point host variable {}", self.m.name(p)));
                        }
                        _ => {}
                    }
                }
            }
            let (data, _) = self.external_data(h, e)?;
            let name = || self.m.name(match &h.value {
                HostValue::Item(p) => p,
                HostValue::Varying { text, .. } => text,
            });
            // NUMBER takes all bytes of the host variable, VARNUM as many as its first byte says
            // (Pro*COBOL Programmer's Guide 8.0.5, 4-13, 4-19), DATE 7 (10.2, 4-4).
            let internal = match e.kind {
                ExternalType::Number => Some(oracle_number_of(data).map(written)),
                ExternalType::Varnum => {
                    let n = data.first().map_or(0, |&n| n as usize);
                    if n == 0 || n > data.len().saturating_sub(1) {
                        return wrong(format!("the length byte of the VARNUM {} is {n}, which is not from 1 to {}", name(), data.len().saturating_sub(1)));
                    }
                    Some(oracle_number_of(&data[1..=n]).map(written))
                }
                ExternalType::Date => Some(oracle_date_of(data)),
                _ => None,
            };
            match internal {
                Some(Ok(text)) => return Ok(Some(HostSent::of_text(text))),
                Some(Err(why)) => return wrong(format!("{}: {why}", name())),
                None => {}
            }
            let text = match e.kind {
                // CHARF does not strip trailing blanks on input (G 4-23), and CHAR is it or VARCHAR2 by PICX (4-4); LONG does
                // not either (measured: design/probes/procobol-sqlca/oci-14.txt); STRING and CHARZ are terminated by LOW-VALUE (4-7).
                ExternalType::CharF | ExternalType::Long => self.sent_chars(data, name(), false)?,
                ExternalType::Char => self.sent_chars(data, name(), !self.keeps_blanks)?,
                ExternalType::Varchar2 | ExternalType::Varchar | ExternalType::LongVarchar => {
                    self.sent_chars(data, name(), true)?
                }
                ExternalType::String | ExternalType::CharZ => {
                    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
                    self.sent_chars(&data[..end], name(), e.kind == ExternalType::String)?
                }
                // RAW sends bytes as they are (G 4-6), which the answers of the description compare as
                // bytes, see [`raw_text`]: those of a text in UTF-8 are that text, and `with` gives any
                // bytes with `{ hex = "..." }`.
                ExternalType::Raw | ExternalType::LongRaw | ExternalType::Varraw | ExternalType::LongVarraw => HostSent::of_text(match std::str::from_utf8(data) {
                    Ok(text) => text.to_string(),
                    // With a database the statements go to it, which gets the hexadecimal characters
                    // of the bytes (`to_database`), as here.
                    Err(_) if self.description.database.as_ref().is_some_and(|d| d.connect.is_some()) => nls::hex(data),
                    Err(_) => raw_text(data),
                }),
                // The manuals tell nothing of its bytes: "you can assume nothing about its
                // contents" (G 10.2, 4-7); 8.0.5 says that its size is system-specific (4-14).
                // Here it holds the text of the ROWID, which a statement puts there filled with
                // spaces, as the database gives a ROWID as a text (Table 4-7 on 4-14, note 6),
                // and that text without the spaces goes back.
                // The text of a ROWID is ASCII ("base 64", SQL Language Reference, ROWID Pseudocolumn).
                ExternalType::Rowid if data.is_ascii() => HostSent::of_text(String::from_utf8(data.to_vec()).expect("it is ASCII").trim_end_matches(' ').to_string()),
                ExternalType::Rowid => return wrong(format!("not supported: {} of ROWID has the bytes X'{}', which no ROWID has: it is the text which a statement put into it, in ASCII", name(), nls::hex(data))),
                _ => self.sent_chars(data, name(), true)?,
            };
            return Ok(Some(text));
        }
        match &h.value {
            HostValue::Varying { .. } => self.host_sent(&h.value).map(Some),
            HostValue::Item(p) => match self.m.kind(p) {
                Kind::Number(_) => Ok(Some(HostSent::of_text(written(self.number_sent(p, false)?)))),
                Kind::Floating(f) if f.is_hexadecimal() => Ok(Some(HostSent::of_text(written(self.m.hexadecimal(p)?)))),
                Kind::Floating(f) if self.oracle => Ok(Some(HostSent::of_text(f.with_15_digits(self.m.bytes(p)?)?))),
                Kind::Floating(_) => {
                    let shown = display_as(Style::Readable, self.m.kind(p), self.m.bytes(p)?)?;
                    Ok(Some(HostSent::of_text(String::from_utf8_lossy(&shown).trim().to_string())))
                }
                Kind::ExternalFloat(_) => wrong(format!("not yet: EXEC SQL with the external floating-point host variable {}", self.m.name(p))),
                // OpenESQL without ALLOWNULLCHAR sends the characters up to the first NUL of a
                // PIC X host variable (HRDBRHSQLO04 of Visual COBOL 11.0).
                // With DETECTDATE a date, a time or a timestamp in it is sent as ISO 8601 has it (HRDBRHSQLO0J).
                Kind::Text | Kind::RightText if self.cuts_at_null || self.detects_dates.is_some() || self.run_dates.is_some_and(|o| o.detect_date) => {
                    let bytes = self.m.bytes(p)?;
                    let end = bytes.iter().position(|&b| b == 0).filter(|_| self.cuts_at_null).unwrap_or(bytes.len());
                    let sent = self.sent_chars(&bytes[..end], self.m.name(p), true)?;
                    // With whether the database decides if it is sent so (DETECTDATE=SERVER), where that makes a difference.
                    let found = |o: Option<OpenEsqlOptions>| o.and_then(|o| datetime::detected(&sent.text, &o).map(|date| (o.detect_by_server && date != sent.text, date)));
                    let in_run = found(self.run_dates.filter(|o| o.detect_date));
                    let found = found(self.detects_dates);
                    if self.run_dates.is_some() && in_run != found {
                        self.dates_of_the_source(self.m.name(p), "which may be in")?;
                    }
                    Ok(Some(match found {
                        Some((false, date)) => HostSent::of_text(date),
                        // The type of the parameter decides ([`Self::date_sent`]).
                        Some((true, _)) if self.description.database.as_ref().is_some_and(|d| d.server.is_odbc()) => sent,
                        Some((true, _)) => {
                            return wrong(format!(
                                "not supported: {} with DETECTDATE=SERVER and the answers of a description, as it has the form of a date, a time or a timestamp, and OpenESQL asks the database whether it is for a column of one (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0), which they do not tell",
                                self.m.name(p)
                            ))
                        }
                        None => sent,
                    }))
                }
                _ => self.host_sent(&h.value).map(Some),
            },
        }
    }

    /// The text of a host variable of SQL TYPE IS DATE, TIME, TIMESTAMP or TIMESTAMP-OFFSET: in the form which DATE, TIME and TSTAMPSEP
    /// tell it is sent as ISO 8601 has it, as "Datetime processing of SQLTYPE host variables is now independent of DETECTDATE"
    /// (xcz1742952523748 of Visual COBOL 12.0), so that the database is not asked for the type either; else as it is.
    fn datetime_text(&self, p: &M::Place) -> Done<HostSent> {
        let bytes = self.m.bytes(p)?;
        let end = bytes.iter().position(|&b| b == 0).filter(|_| self.cuts_at_null).unwrap_or(bytes.len());
        let sent = self.sent_chars(&bytes[..end], self.m.name(p), true)?;
        let found = |o: Option<OpenEsqlOptions>| o.and_then(|o| datetime::detected(&sent.text, &o));
        let date = found(self.dates);
        if self.run_dates.is_some() && found(self.run_dates) != date {
            self.dates_of_the_source(self.m.name(p), "which may be in")?;
        }
        Ok(date.map_or(sent, HostSent::of_text))
    }

    /// Puts the text of a date, a time or a timestamp in ISO 8601 into a host variable of DATE-RECORD, TIME-RECORD,
    /// TIMESTAMP-RECORD or TIMESTAMP-OFFSET-RECORD.
    fn set_record(&mut self, h: &Host<M::Place>, p: &M::Place, form: SqlForm, value: &Value) -> Done<()> {
        let name = h.name.trim_start_matches(':');
        let text = match value {
            Value::Text(t) => t.clone(),
            Value::Chars(c) => String::from_utf8_lossy(&c.0).into_owned(),
            Value::Number(_) | Value::Long(_) | Value::Bytes(_) => return wrong(format!("not supported: a value which is no date or time for {name}, a record of a date or a time (SQL Data Types, uie1742952528511 of Visual COBOL 12.0)")),
        };
        let Some(got) = records::received(form, &text) else {
            return wrong(format!("not supported: {text:?} for {name}, as no page says what a record gets for a value which is not of its type (SQL Data Types, uie1742952528511 of Visual COBOL 12.0)"));
        };
        if got.loses_fraction {
            return wrong(format!("not supported: {text} for {name}, as a TIME-RECORD has no item for the fraction of a second, and no page says what becomes of one (guj1742952543923 of Visual COBOL 12.0)"));
        }
        if got.has_negative_minutes {
            match self.decide("USQ136") {
                // They have the sign of the hour already.
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => {
                    let place = format!("not supported: {text} for {name}, as no page says whether the minutes of an offset before UTC are negative in the item -TZ-MIN (iht1742952544101 of Visual COBOL 12.0)");
                    return wrong(refused_at(decision, place));
                }
            }
        }
        if got.has_fraction {
            match self.decide("USQ135") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => {
                    let place = format!("not supported: {text} for {name}, as its fraction is \"right justified when returned\", and no page says of how many digits (rkz1742952528124 of Visual COBOL 12.0)");
                    return wrong(refused_at(decision, place));
                }
            }
        }
        let bytes = self.m.bytes_mut_part(p, 0, got.bytes.len())?;
        bytes.copy_from_slice(&got.bytes);
        Ok(())
    }

    /// The bytes of the data of a host variable: all of an item, as SQL TYPE IS BINARY(n), and of VARBINARY(n),
    /// LONG-VARBINARY(n) and a group of two items at level 49 as many as the length item tells.
    fn data_bytes(&self, h: &Host<M::Place>) -> Done<&[u8]> {
        match &h.value {
            HostValue::Item(p) => self.m.bytes(p),
            HostValue::Varying { length, text } => {
                let size = self.m.size(text)?;
                match self.number(length)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= size) {
                    Some(n) => self.m.bytes_part(text, 0, n),
                    None => wrong(format!("the length of {} is not from 0 to {size}", h.name.trim_start_matches(':'))),
                }
            }
        }
    }

    /// The number of a host variable which is sent. Of Pro*COBOL one without a sign has the numbers of an unsigned integer in 2 and
    /// 4 bytes only, as in [`Executing::oracle_integer`]: a larger number in 8 bytes is refused, as no page tells which one Oracle gets.
    /// `is_unsigned`: it is of `EXEC SQL VAR ... IS UNSIGNED`.
    fn number_sent(&self, p: &M::Place, is_unsigned: bool) -> Done<Decimal> {
        let n = self.number(p)?;
        if let (true, false, Kind::Number(k)) = (self.oracle, is_unsigned, self.m.kind(p)) {
            let size = self.m.size(p)?;
            if !k.signed && is_little(k).is_some() && !matches!(size, 2 | 4) && (Number { repr: Repr::WholeBinary, signed: true, ..*k }).cuts(size, n, false) {
                return wrong(format!(
                    "not supported: {} from {}, which has no sign and {size} bytes: Pro*COBOL has an unsigned integer of 2 or 4 bytes only (readme \
                     of Pro*COBOL 8.0.5, w28.htm), and INTEGER is \"a signed, 2-byte, 4-byte, or 8-byte binary number\" (Pro*COBOL Programmer's \
                     Guide 10.2, 4-5), so that no page tells which number Oracle gets",
                    written(n),
                    self.m.name(p)
                ));
            }
        }
        Ok(n)
    }

    /// The bytes which a host variable sends, and how many there are with the length field of
    /// VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW.
    fn external_data<'d>(&'d self, h: &'d Host<M::Place>, e: &External) -> Done<(&'d [u8], usize)> {
        match &h.value {
            // Only the bytes which are sent are read, and checked (see `Memory::bytes_part`).
            HostValue::Varying { length, text } => {
                let size = self.m.size(text)?;
                let n = self.number(length)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= size);
                match n {
                    Some(n) => Ok((self.m.bytes_part(text, 0, n)?, size)),
                    None => wrong(format!("the length of {} is not from 0 to {}", self.m.name(text), size)),
                }
            }
            HostValue::Item(p) => {
                let size = self.m.size(p)?;
                match e.kind.varying() {
                    None => Ok((self.m.bytes(p)?, size)),
                    Some(k) => {
                        if size < k {
                            return wrong(format!("{} has {} bytes, but {} needs a {k}-byte length field", self.m.name(p), size, e.kind.name()));
                        }
                        let n = signed_prefix(self.m.bytes_part(p, 0, k)?, e.little_prefix);
                        let cap = size - k;
                        if n < 0 || n as usize > cap {
                            return wrong(format!("the length field of {} is {n}, which is not from 0 to {cap}", self.m.name(p)));
                        }
                        Ok((self.m.bytes_part(p, k, n as usize)?, cap))
                    }
                }
            }
        }
    }

    /// `rows`: how many of the tables are used.
    fn host_values(&self, all: &[Host<M::Place>], rows: Option<u64>) -> Done<Values> {
        let mut out = Vec::new();
        for h in all {
            match rows.filter(|_| h.occurs.is_some()) {
                None => out.push((h.name.clone(), self.host_value(h)?)),
                Some(n) => {
                    for (i, h) in (1..=n).map(|i| (i, h.occurrence(i))) {
                        let value = self.host_value(&h)?;
                        if value.is_none() && h.shares_indicator {
                            self.one_indicator_for_a_row(&h.name, &format!("the indicator of row {i} is below 0"))?;
                        }
                        out.push((h.name.clone(), value));
                    }
                }
            }
        }
        Ok(out)
    }

    /// Pro*COBOL: the point USQ139, one elementary table of indicators for a table of groups ([`Host::shares_indicator`]), where it
    /// matters which column an element is for. `name` is that of a column, `what` tells the row.
    fn one_indicator_for_a_row(&self, name: &str, what: &str) -> Done<()> {
        match self.decide("USQ139") {
            Ok(Decision::Accept { value: "each-column", notice }) => {
                cobaltite_rules::unspecified::note(&notice);
                Ok(())
            }
            decision => {
                let group = name.rsplit_once('.').map_or(name, |(group, _)| group);
                let place = format!(
                    "not supported: {what} of {group}, a table of groups with one table of indicators, which is allowed (Pro*COBOL Programmer's Guide 10.2, 7-16), but no page tells for which of its columns an element is; use a table of groups with an indicator for each column"
                );
                wrong(refused_at(decision, place))
            }
        }
    }

    /// The characters of bytes of a host variable which go to the database as they are: with a
    /// database which takes them so ([`Executing::exact`]) they are the characters which the
    /// database reads them as ([`nls::Charset::decode_sent`], as `bytes` are those which go):
    /// X'4182' of JA16SJIS is A, as Oracle drops a first byte at the end (measured,
    /// `oracle_sjis.rs`, T0335; GUID-372A5104), and a first byte before sent blanks is one U+FFFD
    /// with the first blank (T0453). Bytes which `decode_sent` refuses are only shown, for what is
    /// recorded of the statement, each code which is no character of the set as U+FFFD
    /// ([`nls::Charset::decode_shown`]). Java reads them so too (`sentChars` of CobolSql.java,
    /// T0454; `tests/oracle-sjis/lobwrite-4182`). Otherwise as [`Executing::chars_sent`].
    pub(super) fn sent_text(&self, bytes: &[u8], name: &str) -> Done<String> {
        if !self.exact() || bytes.is_ascii() {
            return self.chars_sent(bytes, name);
        }
        match self.client_charset(false)? {
            Some((_, c)) => Ok(c.decode_sent(bytes).unwrap_or_else(|_| c.decode_shown(bytes))),
            None => Err(self.not_told(false, name)),
        }
    }

    /// What a host variable of characters sends: the bytes of `bytes` as they are, in the
    /// character set of NLS_LANG, in which Pro*COBOL sends them (Pro*COBOL Programmer's Guide
    /// 12.2, 4-33; GUID-372A5104), with the characters which they are ([`Executing::chars`],
    /// which refuses what is not taken). `trim`: without the blanks at the end, which are taken
    /// away from the bytes before their characters are read ([`without_blanks`]).
    fn sent_chars(&self, bytes: &[u8], name: &str, trim: bool) -> Done<HostSent> {
        let bytes = if trim { without_blanks(bytes) } else { bytes };
        let text = self.sent_text(bytes, name)?;
        Ok(HostSent { text, bytes: Some(Chars(bytes.to_vec())), national: false })
    }

    /// As [`Executing::host_text`], with the bytes which go to a database (see [`HostSent`]).
    fn host_sent(&self, value: &HostValue<M::Place>) -> Done<HostSent> {
        match value {
            HostValue::Item(p) if self.m.kind(p).is_national() => self.host_text(value).map(|text| HostSent { text, bytes: None, national: true }),
            // CHARF keeps the trailing blanks, VARCHAR2 strips them (PICX, 4-23, 14-25).
            HostValue::Item(p) => self.sent_chars(self.m.bytes(p)?, self.m.name(p), !self.keeps_blanks),
            HostValue::Varying { length, text } => {
                let n = self.number(length)?;
                let size = self.m.size(text)?;
                match n.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= size) {
                    Some(n) => self.sent_chars(self.m.bytes_part(text, 0, n)?, self.m.name(text), false),
                    None => wrong(format!("the length of {} is not from 0 to {}", self.m.name(text), size)),
                }
            }
        }
    }

    /// The characters. Blanks at the end of an item of fixed length do not count; they are taken
    /// away from its bytes before its characters are read ([`without_blanks`]).
    fn host_text(&self, value: &HostValue<M::Place>) -> Done<String> {
        match value {
            // PIC N holds national characters, which are UTF-16 (see `cobaltite_runtime::national`).
            // Only a bind variable takes it (`host_sent`), a national text: the precompiler refuses PIC N
            // for the DIRECTORY and FILENAME of LOB FILE SET (Pro*COBOL Programmer's Guide 10.2, 13-7,
            // 13-15), for CHARACTER_SET_NAME of SET DESCRIPTOR, and for VAR, so for BOOLEAN (4-34).
            HostValue::Item(p) if self.m.kind(p).is_national() => {
                let bytes = self.m.bytes(p)?;
                match cobaltite_runtime::characters_of_national(bytes) {
                    Ok(text) => {
                        self.national_charset(text.is_ascii(), self.m.name(p))?;
                        // "If a string consists only of double-byte spaces", one is sent (Pro*COBOL Programmer's Guide 10.2, 4-30).
                        let text = String::from_utf8_lossy(&text);
                        let sent = text.trim_end_matches(' ');
                        Ok(if sent.is_empty() && self.oracle && !text.is_empty() { " ".into() } else { sent.to_string() })
                    }
                    Err(_) => wrong(format!("{} has no national characters", self.m.name(p))),
                }
            }
            HostValue::Item(p) => {
                let bytes = self.m.bytes(p)?;
                self.chars(without_blanks(bytes), self.m.name(p))
            }
            // Only the characters as far as its length goes are read, and checked.
            HostValue::Varying { length, text } => {
                let n = self.number(length)?;
                let size = self.m.size(text)?;
                let n = n.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= size);
                match n {
                    Some(n) => self.chars(self.m.bytes_part(text, 0, n)?, self.m.name(text)),
                    None => wrong(format!("the length of {} is not from 0 to {}", self.m.name(text), size)),
                }
            }
        }
    }

    /// With [`PART`] for each part which is not known.
    fn dynamic_text(&self, from: &SqlText<M::Place>) -> Done<String> {
        match from {
            SqlText::Literal(t) => Ok(t.clone()),
            SqlText::Host(h) => Ok(self.partial_text(&h.value, None)?.trim_end().to_string()),
        }
    }

    /// The text of a statement of dynamic SQL, with [`PART`] for each part which is not known,
    /// and the codes of its characters ([`Sql::codes`]): those of the statement `s` for a literal,
    /// and those of the bytes of a host variable ([`Executing::statement_chars`]); and why the
    /// bytes of some of them are not known ([`LastStatement::not_known`]).
    fn statement_text(&self, s: &Sql<M::Place>, from: &SqlText<M::Place>) -> Done<(String, Codes, Option<String>)> {
        match from {
            SqlText::Literal(t) => Ok((t.clone(), s.codes.clone(), s.bytes_not_known.clone())),
            SqlText::Host(h) => {
                let mut codes = Codes::default();
                let text = self.partial_text(&h.value, Some(&mut codes))?.trim_end().to_string();
                // A character with two codes goes as the character (see `statement_chars`), so
                // that which bytes the text has for it is not kept.
                let why = codes.0.iter().find(|(_, code)| code.is_empty()).map(|(c, _)| {
                    format!("{} has the character {c} (U+{:04X}) at more than one code", h.name, u32::from(*c))
                });
                codes.0.retain(|(_, code)| !code.is_empty());
                Ok((text, codes, why))
            }
        }
    }

    /// Whether the database keeps the bytes of the text of a statement as they are: it has the
    /// character set of NLS_LANG (GUID-372A5104), as [`Executing::source_bytes_kept`] tells.
    fn keeps_bytes(&self) -> Done<bool> {
        if self.session.database.as_ref().and_then(|d| d.charset()).is_none() {
            return Ok(false);
        }
        match self.client_charset(false)? {
            Some((set, _)) => Ok(self.same_charset(&set)),
            None => Err(self.not_told(false, "the text of the statement")),
        }
    }

    /// The characters of bytes of the text of a statement of dynamic SQL, which Cobaltite reads:
    /// for Pro*COBOL in the character set of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33),
    /// with the code of each character which does not come back from it as it is added to
    /// `codes` ([`nls::Charset::decode_coded`]), so that the text goes to a database with the
    /// bytes of the host variable, which one with the character set of NLS_LANG keeps as they are
    /// (GUID-372A5104). Bytes which are no character are refused. Two codes of one character in a
    /// text are refused only at a database which keeps them apart, one of the character set of
    /// NLS_LANG; another converts both to the same character, and the answers are for the
    /// characters, so that the character goes then (its code empty here until
    /// [`Executing::statement_text`] takes it out), as with the text of a static statement
    /// ([`Executing::source_bytes_kept`]).
    fn statement_chars(&self, bytes: &[u8], name: &str, codes: &mut Codes) -> Done<String> {
        let set = if self.oracle { self.client_charset(false)? } else { None };
        let Some((_, c)) = set else { return self.chars(bytes, name) };
        let (text, got, mut two) = c.decode_coded(bytes, name).map_err(Wrong::Text)?;
        for (ch, code) in got.0 {
            match codes.add(ch, &code) {
                Ok(()) => {}
                Err(had) => {
                    if !had.is_empty() && !code.is_empty() {
                        two.get_or_insert_with(|| nls::two_codes(ch, &had, &code, name));
                    }
                    codes.0.iter_mut().filter(|(k, _)| *k == ch).for_each(|(_, code)| code.clear());
                }
            }
        }
        match two {
            Some(why) if self.keeps_bytes()? => wrong(format!("{why}: {SAME_CHARSET}")),
            _ => Ok(text),
        }
    }

    /// As [`Executing::host_text`], with [`PART`] for each part which is not known; with `codes`
    /// as the text of a statement ([`Executing::statement_chars`]).
    fn partial_text(&self, value: &HostValue<M::Place>, mut codes: Option<&mut Codes>) -> Done<String> {
        let (bytes, unknown, n) = match value {
            HostValue::Item(p) => {
                let (bytes, unknown) = self.m.text_bytes(p)?;
                (bytes, unknown, None)
            }
            HostValue::Varying { length, text } => {
                let n = self.number(length)?;
                let (bytes, unknown) = self.m.text_bytes(text)?;
                match n.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= bytes.len()) {
                    Some(n) => (bytes, unknown, Some(n)),
                    None => return wrong(format!("the length of {} is not from 0 to {}", self.m.name(text), bytes.len())),
                }
            }
        };
        let bytes = &bytes[..n.unwrap_or(bytes.len())];
        let name = self.m.name(match value {
            HostValue::Item(p) => p,
            HostValue::Varying { text, .. } => text,
        });
        let mut part = |bytes: &[u8]| match codes.as_deref_mut() {
            Some(codes) => self.statement_chars(bytes, name, codes),
            None => self.chars(bytes, name),
        };
        let mut out = String::new();
        let mut at = 0;
        for r in unknown.iter().filter(|r| r.start < bytes.len()) {
            out.push_str(&part(&bytes[at..r.start])?);
            out.push(PART);
            at = r.end.min(bytes.len());
        }
        out.push_str(&part(&bytes[at..])?);
        Ok(if n.is_some() { out } else { out.trim_end_matches(' ').to_string() })
    }

    /// After a statement of which only part of the text of what it executes is known: what it
    /// does is not known, nor how it ends, so that the program cannot look at that. A cursor
    /// for such a statement cannot be opened, as what it fetches would not be known either.
    fn not_known(&mut self, s: &Sql<M::Place>, text: &str) -> Done<()> {
        if matches!(s.action, SqlAction::Open { .. } | SqlAction::Describe { .. })
            || s.describes.is_some()
            || s.describes_ansi.is_some()
            || s.describes_oracle.is_some()
            || s.using_oracle.is_some()
            || s.into_oracle.is_some()
        {
            let text = cobaltite_rules::password::in_statement(text);
            return wrong(format!("not supported: {}, as only part of the text of the statement is known: {text}", short(&s.text)));
        }
        let why = format!("an SQL statement of which only part of the text is known: {}", short(&s.text));
        let area: &SqlArea<M::Place> = self.program.area;
        let message = area.message.iter().flat_map(|(a, b)| [a, b]);
        let own = area.own_code.iter().chain(&area.own_state);
        for p in area.code.iter().chain(&area.state).chain(&area.count).chain(&area.total).chain(&area.offset).chain(&area.warnings).chain(message).chain(own) {
            self.m.not_known(p, &why)?;
        }
        // SQLERRD(1), (2), (4) and (6) of Pro*COBOL: 0 where USQ057 is accepted, whatever the statement did, as in `tell`.
        if self.program.uses.reserved {
            for p in &area.reserved {
                self.set_place(p, &Value::Number(Decimal::new(0, 0)))?;
            }
        }
        for h in &s.into {
            for n in 1..=h.occurs.unwrap_or(1) {
                let h = if h.occurs.is_some() { h.occurrence(n) } else { h.clone() };
                let places = match &h.value {
                    HostValue::Item(p) => vec![p],
                    HostValue::Varying { length, text } => vec![length, text],
                };
                for p in places.into_iter().chain(&h.indicator) {
                    self.m.not_known(p, &why)?;
                }
            }
        }
        self.session.outcome = None;
        self.session.unknown = Some(why);
        Ok(())
    }

    /// What DESCRIBE puts into an SQLDA. See "SQLDA contents returned for DESCRIBE OUTPUT"
    /// in the SQL Reference of Db2 for z/OS.
    fn describe(&mut self, d: &Descriptor<M::Place>, columns: &[Column]) -> Done<()> {
        let number = |n: i128| Value::Number(Decimal::new(n, 0));
        let room = self.number(&d.room)?.to_integer().unwrap_or(-1);
        if room < 0 {
            return wrong(format!("SQLN is {room}, but it has to tell how many SQLVAR there are"));
        }
        self.set_place(&d.id, &Value::Text("SQLDA".into()))?;
        self.set_place(&d.length, &number(room * 44 + 16))?;
        self.set_place(&d.count, &number(columns.len() as i128))?;
        if columns.len() as i128 > room {
            return Ok(());
        }
        for (i, c) in columns.iter().enumerate() {
            let n = i as u64 + 1;
            self.set_place(&d.kind.occurrence(n), &number(c.kind as i128))?;
            // DECIMAL of an answer has its `length` as [precision, scale], that is precision * 256 + scale.
            let decimal = (c.kind & !1 == 484).then(|| ((c.length >> 8) as u8, (c.length & 0xFF) as u8));
            match c.precision_scale.or(decimal) {
                // "The first byte contains the precision, and the second the scale" (HRDBRHESQL18;
                // SQLLEN in the SQL Reference of Db2 for z/OS), whatever the order of the bytes of
                // the number, as `in_sqlda` reads them.
                Some((precision, scale)) => {
                    let size = d.size.occurrence(n);
                    let bytes = self.m.bytes_mut(&size)?;
                    if bytes.len() != 2 {
                        return wrong(format!("SQLLEN has {} bytes, but DESCRIBE puts the precision and the scale of {} into its first two", bytes.len(), c.name));
                    }
                    bytes.copy_from_slice(&[precision, scale]);
                }
                None => self.set_place(&d.size.occurrence(n), &number(c.length as i128))?,
            }
            let HostValue::Varying { length, text } = d.name.occurrence(n) else { unreachable!("is a VARCHAR") };
            // Longer ones are cut.
            let room = self.m.size(&text)?;
            let name: String = c.name.chars().scan(0, |size, c| {
                *size += c.len_utf8();
                (*size <= room).then_some(c)
            }).collect();
            self.set_place(&length, &number(name.len() as i128))?;
            self.set_place(&text, &Value::Text(name))?;
            // Bytes 1 and 2 are X'0000', bytes 3 and 4 the CCSID; for others it is not set.
            if let Some(ccsid) = c.ccsid {
                let Some(codes) = &d.codes else { return wrong(format!("the SQLDA has no SQLDATA, where DESCRIBE puts the CCSID of {}", c.name)) };
                let codes = codes.occurrence(n);
                let size = self.m.size(&codes)?;
                if size != 4 {
                    return wrong(format!("SQLDATA has {size} bytes, but DESCRIBE puts 4 there"));
                }
                let [high, low] = ccsid.to_be_bytes();
                self.m.bytes_mut(&codes)?.copy_from_slice(&[0, 0, high, low]);
            }
        }
        Ok(())
    }

    // -- the SQLDA of Oracle dynamic SQL Method 4 -------------------------------------

    /// A number of the SQLDA of Oracle dynamic SQL Method 4, as an integer.
    fn sqlda_value(&self, p: &M::Place) -> Done<i128> {
        match self.number(p)?.to_integer() {
            Some(n) => Ok(n),
            None => wrong(format!("{} is not an integer", self.m.name(p))),
        }
    }

    /// The same, as the i64 which users of it want.
    fn sqlda_number(&self, p: &M::Place) -> Done<i64> {
        match i64::try_from(self.sqlda_value(p)?) {
            Ok(n) => Ok(n),
            Err(_) => wrong(format!("{} is too large", self.m.name(p))),
        }
    }

    /// SQLDNUM, which has to be from 0 to the occurrences of the table of the SQLDA
    /// (Pro*COBOL Programmer's Guide 11-5).
    fn sqlda_room(&self, d: &OracleSqlda<M::Place>) -> Done<u64> {
        let room = self.sqlda_number(&d.room)?;
        if room < 0 || room > d.dimension as i64 {
            return wrong(format!(
                "SQLDNUM is {room}, but it has to be from 0 to {}, the number of occurrences of the table of the SQLDA (Pro*COBOL Programmer's Guide 11-5)",
                d.dimension
            ));
        }
        Ok(room as u64)
    }

    /// The number of complete characters which the bytes `bytes` of a name have in the character set of
    /// the client: a code of `nls::code_at` is counted only when `Charset::decode` reads it.
    fn sqlda_name_characters(&self, bytes: &[u8]) -> Done<usize> {
        if bytes.is_ascii() {
            return Ok(bytes.len());
        }
        let set = self.client_charset(false)?.map(|(_, set)| set);
        let (mut at, mut chars) = (0, 0);
        while at < bytes.len() {
            let n = nls::code_at(set, &bytes[at..]);
            let code = &bytes[at..at + n];
            let reads = match set {
                Some(set) => set.decode(code).is_ok(),
                // UTF-8 when the description does not tell NLS_LANG, as `nls::code_at` takes it (`None`).
                None => std::str::from_utf8(code).is_ok(),
            };
            if reads {
                chars += 1;
            }
            at += n;
        }
        Ok(chars)
    }

    /// What DESCRIBE puts into the buffer of a name and into the table of its lengths, planned before
    /// anything of the SQLDA is written.
    fn sqlda_put_name_bytes(&self, address: &M::Place, max: &M::Place, j: u64, name: &[u8], what: &str, table: &str, read: bool) -> Done<SqldaName> {
        let most = self.sqlda_number(&max.occurrence(j))?;
        if most < 0 {
            return wrong(format!("{what}: the length of its buffer is {most}"));
        }
        let mut notice = None;
        if name.len() > most as usize && read {
            let place = format!(
                "not supported: {what} is {} bytes, but its buffer has {most}: the manual does not tell whether {table} gets the number of characters of the cut name or of the whole name (Pro*COBOL Programmer's Guide 10.2, 11-9, 11-10; Pro*C/C++ Programmer's Guide 19, 15.3.8, 15.3.9, 15.3.11, 15.3.12)",
                name.len()
            );
            match self.decide("USQ160") {
                Ok(Decision::Accept { value: "cut", notice: n }) => notice = Some(n),
                decision => return wrong(refused_at(decision, place)),
            }
        }
        let addr = self.sqlda_number(&address.occurrence(j))?;
        if addr == 0 {
            return wrong(format!("{what}: the address of its buffer is 0, and CALL \"SQLADR\" has not set it (Pro*COBOL Programmer's Guide 11-10)"));
        }
        let stored = name[..name.len().min(most as usize)].to_vec();
        let chars = self.sqlda_name_characters(&stored)? as i128;
        Ok(SqldaName { stored, chars, addr, most, notice })
    }

    /// Writes the name of one item into the buffer whose address `plan` has, and its length into
    /// `length` (Pro*COBOL Programmer's Guide 11-6, 11-9, 11-10). No later byte of the buffer is touched.
    fn put_sqlda_name(&mut self, length: &M::Place, j: u64, plan: &SqldaName, what: &str) -> Done<()> {
        if !plan.stored.is_empty() {
            let p = self.m.at_number_address(plan.addr as u64, plan.most as usize, Kind::Text, what)?;
            self.m.bytes_mut_part(&p, 0, plan.stored.len())?.copy_from_slice(&plan.stored);
        }
        self.set_place(&length.occurrence(j), &Value::Number(Decimal::new(plan.chars, 0)))
    }

    /// What DESCRIBE puts into the SQLDA of Oracle dynamic SQL Method 4 (Pro*COBOL
    /// Programmer's Guide 11-4 to 11-10, 11-19 to 11-27). `is_bind`: DESCRIBE BIND VARIABLES.
    /// Checks every item before it writes anything, so that a refusal leaves the SQLDA as it was.
    fn oracle_describe(&mut self, s: &Sql<M::Place>, d: &OracleSqlda<M::Place>, is_bind: bool, text: &str, columns: Option<&[Column]>) -> Done<()> {
        let room = self.sqlda_room(d)?;
        let number = |n: i128| Value::Number(Decimal::new(n, 0));
        if is_bind {
            let (names, strange) = oracle_binds(text);
            if strange {
                return wrong(format!(
                    "not supported: DESCRIBE BIND VARIABLES FOR {}: Oracle dynamic SQL Method 4 does not support DML RETURNING (Pro*COBOL Programmer's Guide 11-1)",
                    short(text)
                ));
            }
            let found = names.len();
            let mut plans: Vec<(u64, SqldaName, bool, Option<SqldaName>)> = Vec::new();
            let mut notices = Vec::new();
            for (i, (name, indicator)) in names.iter().take(room as usize).enumerate() {
                let j = i as u64 + 1;
                // In the character set of NLS_LANG, as the text of host variables (4-33).
                let bytes = self.host_bytes(name, "the name of a bind variable")?;
                let plan = self.sqlda_put_name_bytes(&d.name, &d.name_max, j, &bytes, "the name of a bind variable", "CUR-VNAMEL", d.name_len_read)?;
                if let Some(n) = &plan.notice {
                    notices.push(n.clone());
                }
                let has_indicator = d.indicator_name.is_some() && d.indicator_name_max.is_some() && d.indicator_name_len.is_some();
                let indicator_plan = match (indicator, has_indicator) {
                    (Some(text), true) => {
                        let bytes = self.host_bytes(text, "the name of an indicator variable")?;
                        let plan = self.sqlda_put_name_bytes(
                            d.indicator_name.as_ref().expect("checked above"),
                            d.indicator_name_max.as_ref().expect("checked above"),
                            j,
                            &bytes,
                            "the name of an indicator variable",
                            "BNDDI-CUR-VNAMEL",
                            d.indicator_name_len_read,
                        )?;
                        if let Some(n) = &plan.notice {
                            notices.push(n.clone());
                        }
                        Some(plan)
                    }
                    _ => None,
                };
                plans.push((j, plan, indicator.is_some(), indicator_plan));
            }
            // Everything passed: write SQLDFND, the notices and the items.
            self.set_place(&d.found, &number(if found as u64 > room { -(found as i128) } else { found as i128 }))?;
            for n in &notices {
                cobaltite_rules::unspecified::note(n);
            }
            for (j, plan, has_indicator, indicator_plan) in &plans {
                self.put_sqlda_name(&d.name_len, *j, plan, "the name of a bind variable")?;
                // "DESCRIBE BIND VARIABLES sets the table of datatype codes to zeros" (11-11).
                self.set_place(&d.kind.occurrence(*j), &number(0))?;
                if let Some(length) = &d.indicator_name_len {
                    match (has_indicator, indicator_plan) {
                        (true, Some(plan)) => self.put_sqlda_name(length, *j, plan, "the name of an indicator variable")?,
                        _ => self.set_place(&length.occurrence(*j), &number(0))?,
                    }
                }
            }
            // The tables are set as far as SQLDNUM: after the variables found, the type and the lengths of the
            // names are 0 (11-11, and Figure 11-5 on 11-23: SQLDNUM 3, SQLDFND 1, "set by DESCRIBE").
            for j in found as u64 + 1..=room {
                self.set_place(&d.kind.occurrence(j), &number(0))?;
                self.set_place(&d.name_len.occurrence(j), &number(0))?;
                if let Some(length) = &d.indicator_name_len {
                    self.set_place(&length.occurrence(j), &number(0))?;
                }
            }
            Ok(())
        } else {
            let Some(columns) = columns else {
                return wrong(format!("the description of the input needs an answer with `columns` for {}", short(&s.text)));
            };
            let found = columns.len();
            let mut plans: Vec<(u64, SqldaName, i16, i128)> = Vec::new();
            let mut notices = Vec::new();
            for (i, c) in columns.iter().take(room as usize).enumerate() {
                let j = i as u64 + 1;
                let Some(o) = &c.oracle else {
                    return wrong(format!(
                        "the description of the input needs `oracle-type` and `oracle-length` for the column {} of {}, which DESCRIBE SELECT LIST puts into the SQLDA (Pro*COBOL Programmer's Guide 11-11, Table 11-1)",
                        c.name,
                        short(&s.text)
                    ));
                };
                let Some(nullable) = o.nullable else {
                    return wrong(format!(
                        "the description of the input needs `nullable` for the column {} of {}, which DESCRIBE SELECT LIST puts in the high bit of SELDVTYP (Pro*COBOL Programmer's Guide 11-15)",
                        c.name,
                        short(&s.text)
                    ));
                };
                let bytes = match &c.name_chars {
                    // As the database gave it, in the character set of NLS_LANG (4-33).
                    Some(chars) => chars.0.clone(),
                    None => self.host_bytes(&c.name, "the name of a select-list item")?,
                };
                let plan = self.sqlda_put_name_bytes(&d.name, &d.name_max, j, &bytes, "the name of a select-list item", "CUR-VNAMEL", d.name_len_read)?;
                if let Some(n) = &plan.notice {
                    notices.push(n.clone());
                }
                let code = (o.kind & 0x7FFF) as u16;
                let typed = if nullable != 0 { code | 0x8000 } else { code };
                let length: i128 = if o.kind == 2 {
                    let (Some(precision), Some(scale)) = (o.precision, o.scale) else {
                        return wrong(format!(
                            "the description of the input needs `precision` and `scale` for the NUMBER column {} of {}, which DESCRIBE SELECT LIST puts into SELDVLN for SQLPRC (Pro*COBOL Programmer's Guide 11-7, 11-14)",
                            c.name,
                            short(&s.text)
                        ));
                    };
                    i128::from(((precision & 0xFF) << 8) | (scale & 0xFF))
                } else {
                    o.length as i128
                };
                plans.push((j, plan, typed as i16, length));
            }
            self.set_place(&d.found, &number(if found as u64 > room { -(found as i128) } else { found as i128 }))?;
            for n in &notices {
                cobaltite_rules::unspecified::note(n);
            }
            for (j, plan, typed, length) in &plans {
                self.put_sqlda_name(&d.name_len, *j, plan, "the name of a select-list item")?;
                self.set_place(&d.kind.occurrence(*j), &number(*typed as i128))?;
                self.set_place(&d.vlen.occurrence(*j), &number(*length))?;
            }
            Ok(())
        }
    }

    /// The precision and scale of the conversion format string of item `j` of the SQLDA `d` of
    /// Method 4, "PP.+SS or PP.-SS", if SELDFMTL(j) or BNDDFMTL(j) is not zero. It is only read for
    /// DECIMAL (7): "You can currently use it only for COBOL packed decimals" (Pro*COBOL
    /// Programmer's Guide 11-7, 11-8). `prefix` is SEL or BND.
    fn method4_format(&self, d: &OracleSqlda<M::Place>, j: u64, prefix: &str, code: u16) -> Done<Option<(u32, i32)>> {
        if code != 7 {
            return Ok(None);
        }
        let n = self.sqlda_number(&d.fmt_len.occurrence(j))?;
        if n == 0 {
            return Ok(None);
        }
        let what = format!("the conversion format of {prefix}DFMT({j})");
        let Some(at) = u64::try_from(self.sqlda_number(&d.fmt.occurrence(j))?).ok().filter(|&a| a != 0) else {
            return wrong(format!("{what} has no address: CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-7)"));
        };
        let Ok(size) = usize::try_from(n) else { return wrong(format!("{prefix}DFMTL({j}) is {n}")) };
        let p = self.m.at_number_address(at, size, Kind::Text, &what)?;
        let text = String::from_utf8_lossy(self.m.bytes(&p)?).trim().to_string();
        let parsed = text.split_once('.').and_then(|(pp, ss)| {
            let sign = ss.chars().next().filter(|c| matches!(c, '+' | '-'))?;
            let (p, s): (u32, i32) = (pp.parse().ok()?, ss[1..].parse().ok()?);
            Some((p, if sign == '-' { -s } else { s }))
        });
        match parsed {
            Some(f) => Ok(Some(f)),
            None => wrong(format!("{what} is {text:?}, which is not PP.+SS or PP.-SS (Pro*COBOL Programmer's Guide 11-7)")),
        }
    }

    /// The bind values which the SQLDA `d` addresses, for OPEN or EXECUTE of the prepared
    /// statement `text` (Pro*COBOL Programmer's Guide 11-6, 11-7, 11-11 to 11-13). `rows`: for
    /// how many rows, with FOR n of host tables; `None` or 1 without it.
    fn oracle_values(&self, d: &OracleSqlda<M::Place>, text: &str, rows: Option<u64>) -> Done<Values> {
        let room = self.sqlda_room(d)?;
        let (names, strange) = oracle_binds(text);
        if strange {
            return wrong(format!(
                "not supported: {} has RETURNING ... INTO: Oracle dynamic SQL Method 4 does not support DML RETURNING (Pro*COBOL Programmer's Guide 11-1)",
                short(text)
            ));
        }
        if names.len() as u64 != room {
            let place = format!(
                "not supported: {} has {} bind variables, but SQLDNUM is {room}: the manual does not tell what happens then (Pro*COBOL Programmer's Guide 11-5, 11-6)",
                short(text),
                names.len()
            );
            return wrong(refused_at(self.decide("USQ031"), place));
        }
        let elements = rows.unwrap_or(1);
        // INTEGER (3) and the indicators: in the order of the bytes of the machine, see `OracleSqlda::is_little`.
        let binary = |digits| Kind::Number(Number { repr: Repr::Native { is_little: d.is_little }, digits, scale: 0, signed: true, signs: Signs::Ascii });
        let mut out = Vec::new();
        for j in 1..=room {
            let (name, _) = &names[j as usize - 1];
            let code = (self.sqlda_value(&d.kind.occurrence(j))? & 0x7FFF) as u16;
            let len = self.sqlda_number(&d.vlen.occurrence(j))?;
            if len < 0 {
                return wrong(format!("BNDDVLN({j}) is {len}"));
            }
            let addr = self.sqlda_number(&d.value.occurrence(j))?;
            let ind_addr = self.sqlda_number(&d.indicator.occurrence(j))?;
            for n in 1..=elements {
                let shown = if rows.is_some() { format!(":{name}({n})") } else { format!(":{name}") };
                let at = addr + (n as i64 - 1) * len;
                let ind_at = if ind_addr == 0 { 0 } else { ind_addr + (n as i64 - 1) * METHOD_4_INDICATOR };
                let null = if ind_at != 0 {
                    let p = self.m.at_number_address(ind_at as u64, METHOD_4_INDICATOR as usize, binary(4), "the indicator of a bind variable")?;
                    self.sqlda_value(&p)? == -1
                } else {
                    false
                };
                let value = if null {
                    None
                } else {
                    let what = format!("the data buffer of the bind variable {name}");
                    let Some(at) = u64::try_from(at).ok().filter(|&a| a != 0) else {
                        return wrong(format!("{what} has no address in BNDDV({j}): CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-6)"));
                    };
                    Some(match code {
                        // The external datatypes which are characters: VARCHAR2 (1), LONG (8) and
                        // CHARF (96) (Table 11-2 on 11-12): VARCHAR2 strips the trailing blanks,
                        // LONG and CHARF keep them (4-23), as with EXEC SQL VAR.
                        1 | 8 | 96 => {
                            let p = self.m.at_number_address(at, len as usize, Kind::Text, &what)?;
                            self.sent_chars(self.m.bytes(&p)?, self.m.name(&p), code == 1)?
                        }
                        3 => {
                            let size = len as usize;
                            let digits = match size {
                                2 => 4,
                                4 => 9,
                                8 => 18,
                                _ => return wrong(format!("not supported: BNDDVLN({j}) is {len} for the external datatype 3 (INTEGER), which has to be the size of PIC S9(n) COMP: 2, 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)")),
                            };
                            let p = self.m.at_number_address(at, size, binary(digits), &what)?;
                            HostSent::of_text(written(self.number(&p)?))
                        }
                        other => {
                            let (e, kind) = match method4_type(other, len as usize, &format!("BNDDVTYP({j})"), self.method4_format(d, j, "BND", other)?, d.is_little, d.binary_floats) {
                                Ok(t) => t,
                                Err(why) => return wrong(why),
                            };
                            let p = self.m.at_number_address(at, len as usize, kind, &what)?;
                            let h = Host { name: name.clone(), value: HostValue::Item(p), indicator: None, occurs: None, external: Some(e), arraylen: None, handle: None, binary: false, form: None, shares_indicator: false, way: HostWay::In };
                            self.descriptor_value(&h)?.unwrap_or_else(|| HostSent::of_text(String::new()))
                        }
                    })
                };
                out.push((shown, value));
            }
        }
        Ok(out)
    }

    /// Puts a row into the buffers which the SQLDA `d` of Oracle dynamic SQL Method 4 addresses,
    /// for FETCH (Pro*COBOL Programmer's Guide 11-6 to 11-9, 11-27, 11-28). `occurrence`: which
    /// row, with FOR n of host tables, from 1. Gives false if it is a NULL for an item whose
    /// indicator has no address, as [`Executing::put_row`] does. `is_check`: only refuses, as there.
    fn oracle_put_row(&mut self, s: &Sql<M::Place>, d: &OracleSqlda<M::Place>, occurrence: Option<u64>, row: &[Cell], is_check: bool) -> Done<bool> {
        let room = self.sqlda_room(d)? as usize;
        if row.len() != room {
            return wrong(format!("a row of {} has {} values, but SQLDNUM is {room}: {}", self.giver(), row.len(), short(&s.text)));
        }
        // INTEGER (3) and the indicators: in the order of the bytes of the machine, see `OracleSqlda::is_little`.
        let binary = |digits| Kind::Number(Number { repr: Repr::Native { is_little: d.is_little }, digits, scale: 0, signed: true, signs: Signs::Ascii });
        let n_row = occurrence.unwrap_or(1);
        for j in 1..=room as u64 {
            let cell = &row[j as usize - 1];
            let what = format!("select-list item {j}");
            let bits = (self.sqlda_value(&d.kind.occurrence(j))? & 0xFFFF) as u16;
            if bits & 0x8000 != 0 {
                return wrong(format!(
                    "not supported: SELDVTYP({j}) has the high-order bit of the NULL status set, which SQLNUL has to clear before a FETCH (Pro*COBOL Programmer's Guide 11-8, 11-15)"
                ));
            }
            let code = bits & 0x7FFF;
            let len = self.sqlda_number(&d.vlen.occurrence(j))?;
            if len < 0 {
                return wrong(format!("SELDVLN({j}) is {len}"));
            }
            let addr = self.sqlda_number(&d.value.occurrence(j))?;
            let ind_addr = self.sqlda_number(&d.indicator.occurrence(j))?;
            let at = addr + (n_row as i64 - 1) * len;
            let ind_at = if ind_addr == 0 { 0 } else { ind_addr + (n_row as i64 - 1) * METHOD_4_INDICATOR };
            let mut truncated: Option<i128> = None;
            if let Cell::Value(value) = cell {
                let Some(at) = u64::try_from(at).ok().filter(|&a| a != 0) else {
                    return wrong(format!("{what} has no address in SELDV({j}): CALL \"SQLADR\" has to set it (Pro*COBOL Programmer's Guide 11-6)"));
                };
                let kind = match code {
                    1 | 8 | 96 => Some(Kind::Text),
                    3 => Some(binary(18)),
                    // The others have theirs from `method4_type`.
                    _ => None,
                };
                let given = is_check.then(|| shown_number(value));
                let given = given.as_deref();
                let number = kind.map_or(Ok(None), |kind| self.number_for(&what, &kind, None, value))?;
                let value = number.as_ref().unwrap_or(value);
                match code {
                    // The external datatypes which are characters: VARCHAR2 (1), LONG (8) and
                    // CHARF (96). "Oracle, using the lengths stored in SELDVLN, left-justifies
                    // CHAR or VARCHAR2 data, and right-justifies NUMBER data" (11-28).
                    1 | 8 | 96 => {
                        let size = len as usize;
                        // A text of the database as its bytes, cut before a character (4-19).
                        let (tail, length, right) = match value {
                            Value::Chars(c) => {
                                let set = if c.0.is_ascii() { None } else { self.client_charset(false)?.map(|(_, set)| set) };
                                let (n, _) = nls::fitting(set, &c.0, size);
                                (c.0[..n].to_vec(), c.0.len(), false)
                            }
                            Value::Text(_) | Value::Number(_) => {
                                let (text, right) = match value {
                                    Value::Text(t) => (t.clone(), false),
                                    Value::Number(n) => (written(*n), true),
                                    _ => unreachable!("a text or a number"),
                                };
                                if matches!(value, Value::Text(_)) {
                                    self.fetched_text(&text, &what)?;
                                }
                                // A number is not cut: it is written shorter, as for a host variable of characters (4-8).
                                let text = match value {
                                    Value::Number(n) if text.len() > size => match number_as_characters(*n, size) {
                                        Ok(shorter) => shorter,
                                        Err(why) => {
                                            return wrong(format!(
                                                "not supported: the number {text} for {what}, whose buffer has room for {size} characters (SELDVLN({j})), as {why} \
                                                 (Pro*COBOL Programmer's Guide 12.2, 4-8, which only shows 123456789 as 1.2E08 in 6): {}",
                                                short(&s.text)
                                            ))
                                        }
                                    },
                                    _ => text,
                                };
                                // In the character set of the client.
                                let (cut, length) = self.cut_text(&text, size, &what)?;
                                (self.host_bytes(&cut, &what)?, length, right)
                            }
                            Value::Long(_) => unreachable!("`number_for` refused it or made a number of it"),
                            Value::Bytes(_) => {
                                return wrong(format!("not supported: bytes for {what}, which is of the external datatype {code} (Pro*COBOL Programmer's Guide 11-12)"))
                            }
                        };
                        // Cut as a column into any host variable is: with SQLWARN1 and SQLSTATE 01004, "if a truncated column value was
                        // assigned to an output host variable" (8-8, 8-9; Table 8-4), and with the same refusals where there is no
                        // indicator, here no address in SELDI (4-20, 5-5; 7-4).
                        if length > size {
                            if let Some(o) = s.oracle {
                                let shown = match value {
                                    Value::Chars(c) => self.shown(c),
                                    Value::Text(t) => t.clone(),
                                    _ => unreachable!("a number is not cut"),
                                };
                                self.cut_refused(s, &format!("the buffer of {what} (SELDV({j}), SELDI({j}))"), ind_at != 0, o, &shown, size, "bytes", occurrence.is_some(), false)?;
                            }
                            truncated = Some(length as i128);
                            self.truncated |= !is_check;
                        }
                        let (take, tail) = (tail.len(), &tail[..]);
                        let mut bytes = vec![b' '; size];
                        if right {
                            bytes[size - take..].copy_from_slice(tail);
                        } else {
                            bytes[..take].copy_from_slice(tail);
                        }
                        let p = self.m.at_number_address(at, size, Kind::Text, &what)?;
                        if !is_check {
                            self.m.bytes_mut(&p)?.copy_from_slice(&bytes);
                        }
                    }
                    3 => {
                        let size = len as usize;
                        let digits = match size {
                            2 => 4,
                            4 => 9,
                            8 => 18,
                            _ => return wrong(format!(
                                "not supported: SELDVLN({j}) is {len} for the external datatype 3 (INTEGER), which has to be the size of PIC S9(n) COMP: 2, 4 or 8 bytes (Pro*COBOL Programmer's Guide 11-12)"
                            )),
                        };
                        let p = self.m.at_number_address(at, size, binary(digits), &what)?;
                        self.give_as(what.clone(), &p, value, false, given)?;
                    }
                    other => {
                        let (e, kind) = match method4_type(other, len as usize, &format!("SELDVTYP({j})"), self.method4_format(d, j, "SEL", other)?, d.is_little, d.binary_floats) {
                            Ok(t) => t,
                            Err(why) => return wrong(why),
                        };
                        let p = self.m.at_number_address(at, len as usize, kind, &what)?;
                        self.set_external_host(&what, &p, &e, value, given)?;
                        if let (Some(given), ExternalType::Decimal, Some(scale)) = (given, e.kind, e.scale) {
                            self.decimal_of_sqlda(s, &what, value, scale as i32, given)?;
                        }
                    }
                }
            }
            if ind_at != 0 {
                // A VARCHAR2 is filled with blanks ([`Executing::null_into`]).
                if let (Cell::Null, 1, false, Some(at)) = (cell, code, is_check, u64::try_from(at).ok().filter(|&a| a != 0)) {
                    let p = self.m.at_number_address(at, len as usize, Kind::Text, &what)?;
                    self.m.bytes_mut(&p)?.fill(b' ');
                }
                let value: i128 = match cell {
                    Cell::Null => -1,
                    // Inferred from 5-3, which tells what an indicator variable gets: the length of the column, and -2 where
                    // it is too large (above 32767); 11-8 has only "a positive integer (the value was truncated)". It is in
                    // bytes: only that of a multibyte host variable, a PIC N (4-23), is "in characters", and dynamic SQL
                    // does not take those ("No Dynamic SQL", 4-29).
                    _ => indicated_length(truncated.unwrap_or(0)),
                };
                let p = self.m.at_number_address(ind_at as u64, METHOD_4_INDICATOR as usize, binary(4), &format!("the indicator of {what}"))?;
                if !is_check {
                    self.set_place(&p, &Value::Number(Decimal::new(value, 0)))?;
                }
            } else if matches!(cell, Cell::Null) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The point USQ128: a number for the item `what` of an SQLDA of Method 4 which is DECIMAL (7) and whose format has a smaller
    /// `scale` than the number, so that decimals are lost. "Scale specifies where rounding will occur. For example, a scale of 2 means
    /// the value is rounded to the nearest hundredth (3.456 becomes 3.46)" (Pro*COBOL Programmer's Guide 10.2, 11-14, to which 11-7
    /// sends for the format), but a DECIMAL "is truncated to the declared length" (4-5), and no page names this case.
    /// `unguaranteed` rounds.
    fn decimal_of_sqlda(&self, s: &Sql<M::Place>, what: &str, value: &Value, scale: i32, given: &str) -> Done<()> {
        let loses = match value {
            Value::Long(n) => n.is_cut || decimal_at_scale(n.cut, scale).is_none_or(|r| r.compare(n.cut).is_ne()),
            Value::Number(n) => decimal_at_scale(*n, scale).is_some_and(|r| r.compare(*n).is_ne()),
            _ => false,
        };
        if !loses {
            return Ok(());
        }
        let place = format!(
            "not supported: the number {given} for {what}, a DECIMAL whose format has {scale} decimals: the Pro*COBOL Programmer's Guide 10.2 \
             says that the scale tells where a number is rounded (11-14, 11-7), but also that a DECIMAL is truncated (4-5), and no page \
             tells which of them holds here; round it in the query, as ROUND(X, {scale}): {}",
            short(&s.text)
        );
        match self.decide("USQ128") {
            Err(defect) => wrong(format!("{place} ({defect})")),
            Ok(d) => match d.noted() {
                Ok(_) => Ok(()),
                Err(r) => wrong(r.with(&place)),
            },
        }
    }

    /// The host variables which an SQLDA describes for OPEN, EXECUTE or FETCH. See "Field
    /// descriptions of an occurrence of a base SQLVAR" and "SQLTYPE and SQLLEN fields of the
    /// SQLDA" in the SQL Reference of Db2 for z/OS.
    ///
    /// The types are those of "Equivalent SQL and COBOL data types" in the Application
    /// Programming and SQL Guide of Db2 for z/OS. An SQLNAME of 8 bytes which starts with
    /// X'0000' tells in its bytes 5 and 6 whether there is a host-variable array, and in bytes
    /// 7 and 8 how many elements it has; SQLDATA and SQLIND are where its first element and that
    /// of its indicators are (EXECUTE). The elements follow each other, as in an array.
    ///
    /// In which order the bytes of the integers are, `Descriptor::order` and the flags of SQLTYPE tell, which only OpenESQL has
    /// (`has_flags`): 8192 for a COMP item, and 4096 with an odd SQLTYPE for a COMP indicator (cck1742952470485 of Visual COBOL 12.0).
    /// [`Self::orders_of_sqlda`] then refuses what no page tells.
    fn in_sqlda(&self, d: &Descriptor<M::Place>, arrays: Arrays, has_flags: bool) -> Done<(Vec<Host<M::Place>>, Vec<SqldaEntry>)> {
        let (room, count) = (self.number(&d.room)?.to_integer().unwrap_or(-1), self.number(&d.count)?.to_integer().unwrap_or(-1));
        if count < 0 || count > room {
            return wrong(format!("SQLD is {count}, but it has to be from 0 to SQLN, which is {room}"));
        }
        // SQLD has one more, for the number of rows (EXECUTE).
        if arrays == Arrays::Counted {
            if count < 1 {
                return wrong("SQLD is 0, but with FOR n ROWS the last SQLVAR is for the number of rows".to_string());
            }
            if self.flag(d, count as u64)?.map(|f| f.0) != Some(0x0002) {
                return wrong(format!("SQLVAR({count}) is for the number of rows of FOR n ROWS, so its SQLNAME has to have the flag X'0002'"));
            }
        }
        let values = if arrays == Arrays::Counted { count - 1 } else { count };
        let (data, indicator) = d.data.as_ref().expect("only an SQLDA with them is used so");
        let (mut out, mut entries) = (Vec::new(), Vec::new());
        for n in 1..=values as u64 {
            let name = format!("SQLVAR({n})");
            let number = |p: &M::Place| Ok::<_, Wrong>(self.number(&p.occurrence(n))?.to_integer().unwrap_or(-1));
            let (sqltype, length) = (number(&d.kind)?, number(&d.size)?);
            let has_comp_indicator = has_flags && sqltype > 0 && sqltype % 2 == 1 && sqltype & COMP_INDICATOR != 0;
            let without = if has_comp_indicator { sqltype & !COMP_INDICATOR } else { sqltype };
            let is_comp = has_flags && sqltype > 0 && without & COMP_ITEM != 0 && matches!(without & !COMP_ITEM & !1, 500 | 496 | 492 | 448 | 456);
            let code = if is_comp { without & !COMP_ITEM } else { without };
            let binary = |digits, is_comp: bool| {
                let repr = if is_comp || d.order == SqldaOrder::Big { Repr::WholeBinary } else { Repr::Native { is_little: true } };
                Kind::Number(Number { repr, digits, scale: 0, signed: true, signs: Signs::Ascii })
            };
            // For DECIMAL "the first byte contains the precision, and the second the scale"
            // (HRDBRHESQL18 of OpenESQL; SQLLEN in the SQL Reference of Db2 for z/OS), whatever the
            // order of the bytes of the number, which differs between BINARY and COMP-5.
            let (precision, scale) = match self.m.bytes(&d.size.occurrence(n))? {
                [first, second] => (u32::from(*first), i32::from(*second)),
                _ => ((length >> 8) as u32, (length & 0xFF) as i32),
            };
            let decimal = |repr| match precision {
                1..=31 if scale as u32 <= precision => Ok(Kind::Number(Number { repr, digits: precision, scale, signed: true, signs: Signs::Ascii })),
                _ => wrong(format!("SQLLEN of {name} has the precision {precision} and the scale {scale}")),
            };
            let floating = |short, long| Kind::Floating(if length == 4 { short } else { long });
            let (kind, size, varying) = match code & !1 {
                // 454/455 are fixed-length character as 452/453 are (dbdata.htm of Server Express 2.2 SP1; classic/dbdata.htm of
                // Server Express 4.0 SP2; fnw1742952544182 of Visual COBOL 12.0, ESQL-CHAR-FIXED).
                452 | 454 if length > 0 => (Kind::Text, length as usize, false),
                // 448 up to 255 bytes, 456 for more.
                448 if (1..=255).contains(&length) => (Kind::Text, length as usize, true),
                456 if length > 255 => (Kind::Text, length as usize, true),
                500 => (binary(4, is_comp), 2, false),
                496 => (binary(9, is_comp), 4, false),
                492 => (binary(18, is_comp), 8, false),
                484 => (decimal(Repr::Packed)?, precision as usize / 2 + 1, false),
                504 => (decimal(Repr::Zoned(SignPlace::Leading))?, precision as usize + 1, false),
                // COMP-1 and COMP-2.
                480 if d.binary_floats && matches!(length, 4 | 8) => (floating(Floating::Short, Floating::Long), length as usize, false),
                480 if matches!(length, 4 | 8) => (floating(Floating::HexadecimalShort, Floating::HexadecimalLong), length as usize, false),
                452 | 448 | 454 | 456 | 480 => return wrong(format!("SQLLEN of {name} is {length}")),
                _ => return wrong(format!("not supported: SQLTYPE {} in {name}", sqltype & !1)),
            };
            let elements = match (self.flag(d, n)?, arrays) {
                (None | Some((0x0000, _)), Arrays::All) => {
                    return wrong(format!("{name} is not a host-variable array, which a FETCH of a rowset needs: the flag in its SQLNAME is not X'0001'"));
                }
                (None | Some((0x0000, _)), _) => None,
                (Some((0x0001, dimension)), _) if dimension < 1 => {
                    return wrong(format!("{name} is a host-variable array of {dimension} elements, but it needs at least 1"));
                }
                (Some((0x0001, _)), Arrays::None) => {
                    return wrong(format!("{name} is a host-variable array, which only a FETCH, or an EXECUTE with FOR n ROWS, can have"));
                }
                (Some((0x0001, _)), Arrays::First) => None,
                (Some((0x0001, dimension)), _) => Some(dimension as u64),
                (Some((flag, _)), _) => return wrong(format!("not supported: the flag X'{flag:04X}' in the SQLNAME of {name}")),
            };
            // The first element, and those after it.
            let place = |pointer: &M::Place, size: usize, kind: Kind, name: &str| match elements {
                None => self.m.at_address(pointer, size, kind, name),
                Some(count) => {
                    let all = self.m.at_address(pointer, size * count as usize, Kind::Text, name)?;
                    Ok(self.m.table(&all, count, size, kind))
                }
            };
            let pointer = data.occurrence(n);
            let value = match varying {
                false => HostValue::Item(place(&pointer, size, kind, &name)?),
                true => {
                    let all = place(&pointer, size + 2, Kind::Text, &name)?;
                    let length = self.m.part_of(&all, 0, 2, binary(4, is_comp));
                    HostValue::Varying { length, text: self.m.part_of(&all, 2, size, Kind::Text) }
                }
            };
            let integer = if varying { Some(2) } else { Some(size).filter(|_| matches!(code & !1, 500 | 496 | 492)) };
            entries.push(SqldaEntry { number: n, sqltype, is_comp, has_comp_indicator, integer, is_varying: varying });
            let indicator = match sqltype % 2 {
                0 => None,
                _ => Some(place(&indicator.occurrence(n), 2, binary(4, has_comp_indicator), &format!("the indicator of {name}"))?),
            };
            out.push(Host { name, value, indicator, occurs: elements, external: None, arraylen: None, handle: None, binary: false, form: None, shares_indicator: false, way: HostWay::In });
        }
        Ok((out, entries))
    }

    /// The order of the bytes behind the SQLVARs which [`Self::in_sqlda`] gave, before anything is sent or fetched: refuses it
    /// where no page tells it and it matters (the points USQ142 and USQ143), and warns where the item which a program has there
    /// is of the other order (design/openesql-sqlda.md, "Steps"). They are the last of the host variables of `s`. `rows`: how many
    /// elements of its tables an EXECUTE takes.
    fn orders_of_sqlda(&self, s: &Sql<M::Place>, d: &Descriptor<M::Place>, entries: &[SqldaEntry], is_into: bool, rows: Option<u64>) -> Done<()> {
        if d.order == SqldaOrder::Big {
            return Ok(());
        }
        let all = if is_into { &s.into } else { &s.uses };
        let before = all.len() - entries.len();
        // The parameters of a prepared call of OpenESQL, which can come back.
        let ways = if is_into || s.open_esql.is_none() { Vec::new() } else { self.ways_of(s) };
        for (i, (e, h)) in entries.iter().zip(&all[before..]).enumerate() {
            let way = ways.get(before + i).copied().unwrap_or_default();
            let (is_sent, is_filled) = (!is_into && way.is_sent(), is_into || way.comes_back());
            let elements: Vec<Host<M::Place>> = match h.occurs {
                None => vec![h.clone()],
                Some(count) => (1..=rows.map_or(count, |n| n.min(count))).map(|n| h.occurrence(n)).collect(),
            };
            if is_sent {
                self.order_of_indicator(d, e, h, &elements)?;
            }
            let Some(size) = e.integer else { continue };
            match d.order {
                SqldaOrder::OpenEsql => {
                    if !e.is_varying || d.settled_length && !e.is_comp {
                        // The integer, and a length of a release which settles it (or, with 8192, where USQ143 is accepted).
                        self.warn_of_order(d, e, h, size)?;
                    } else if is_filled || self.differs_by_order(&elements)? {
                        // What is sent is a question only where its bytes are another number in the other order. NULL sends no number.
                        self.order_not_told(d, e, h)?;
                        // Accepted, the length is taken in an order: a COMP-5 item with 8192 is of the other one.
                        self.warn_of_order(d, e, h, size)?;
                    }
                }
                SqldaOrder::Db2 | SqldaOrder::Big => self.warn_of_order(d, e, h, size)?,
                SqldaOrder::HiRdb | SqldaOrder::Open => {
                    if is_filled || self.differs_by_order(&elements)? {
                        // What is sent is a question only where its bytes are another number in the other order. NULL sends no number.
                        self.order_not_told(d, e, h)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether the integer, or the length, of one of these host variables which is not NULL is another number in the other order.
    fn differs_by_order(&self, elements: &[Host<M::Place>]) -> Done<bool> {
        for h in elements {
            let is_null = match &h.indicator {
                Some(p) => self.number(p)?.value < 0,
                None => false,
            };
            let (HostValue::Item(p) | HostValue::Varying { length: p, .. }) = &h.value;
            if !is_null {
                let bytes = self.m.bytes(p)?;
                if !bytes.iter().eq(bytes.iter().rev()) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The indicators of what is sent, of which only the sign counts: where one is below 0 in one order of its bytes and not in the
    /// other, NULL goes for a value or a value for NULL.
    fn order_of_indicator(&self, d: &Descriptor<M::Place>, e: &SqldaEntry, h: &Host<M::Place>, elements: &[Host<M::Place>]) -> Done<()> {
        for p in elements.iter().filter_map(|h| h.indicator.as_ref()) {
            let &[first, last] = self.m.bytes(p)? else { continue };
            if (first ^ last) & 0x80 == 0 {
                continue;
            }
            if matches!(d.order, SqldaOrder::HiRdb | SqldaOrder::Open) {
                let remedy = "MOVE 0 to it for a value and -1 for NULL";
                let place = format!(
                    "not supported: the order of the bytes of the indicator of {}, which is NULL in one order and not in the other, in an SQLDA on a little-endian machine, {}",
                    h.name,
                    told_by_precompiler(d.order, "OpenESQL or Db2", remedy)
                );
                return takes_comp5(self.decide("USQ142"), place);
            }
            let (_, indicators) = d.data.as_ref().expect("only an SQLDA with them is used so");
            let Some(item) = of_other_order(self.m.number_at(&indicators.occurrence(e.number), 2)?, !e.has_comp_indicator) else { return Ok(()) };
            let (of, remedy) = other_usage(d.order, &item.name, e.has_comp_indicator, COMP_INDICATOR, "db2a0179.htm");
            // The same words for each value, so that one item has one warning.
            let text = format!(
                "the indicator of {} is at {}, which is {}, but its SQLTYPE is for a {of} indicator, so NULL is sent for a value which is below 0 in the other order of its bytes, such as 200, and a value for NULL, such as -2767: {remedy}",
                h.name, item.name, item.usage
            );
            cobaltite_rules::unspecified::tell(SQLDA_ORDER, text);
            return Ok(());
        }
        Ok(())
    }

    /// Warns where the program has an item of the other order at the address of the integer, or of the length, and none of the same.
    fn warn_of_order(&self, d: &Descriptor<M::Place>, e: &SqldaEntry, h: &Host<M::Place>, size: usize) -> Done<()> {
        let (data, _) = d.data.as_ref().expect("only an SQLDA with them is used so");
        let Some(item) = of_other_order(self.m.number_at(&data.occurrence(e.number), size)?, !e.is_comp) else { return Ok(()) };
        let text = if d.order == SqldaOrder::OpenEsql && e.is_varying {
            // OpenESQL, a length of a release which settles it or accepted at `unguaranteed` (design/openesql-sqlda.md).
            let base = (if e.has_comp_indicator { e.sqltype & !COMP_INDICATOR } else { e.sqltype }) & !COMP_ITEM;
            match e.is_comp {
                true => format!(
                    "the length of {} is at {}, which is {}, but its SQLTYPE {} with 8192 is for a COMP length, so its bytes are taken in the other order: take 8192 away from SQLTYPE, or declare {} COMP",
                    h.name, item.name, item.usage, base, item.name
                ),
                false => format!(
                    "the length of {} is at {}, which is {}, but its SQLTYPE {} is for a COMP-5 length, so its bytes are taken in the other order: declare {} COMP-5 (HRDBRHESQL18 of Enterprise Developer 2.3)",
                    h.name, item.name, item.usage, base, item.name
                ),
            }
        } else {
            let (of, remedy) = other_usage(d.order, &item.name, e.is_comp, COMP_ITEM, "db2a0180.htm");
            let (what, number) = if e.is_varying { ("length item", "length") } else { ("item", "number") };
            format!("{} is at {}, which is {}, but its SQLTYPE {} is for a {of} {what}, so the bytes of the {number} are taken in the other order: {remedy}", h.name, item.name, item.usage, e.of_item())
        };
        cobaltite_rules::unspecified::tell(SQLDA_ORDER, text);
        Ok(())
    }

    /// The points USQ142 and USQ143 of the integer, or the length, of an SQLVAR.
    fn order_not_told(&self, d: &Descriptor<M::Place>, e: &SqldaEntry, h: &Host<M::Place>) -> Done<()> {
        let name = &h.name;
        // The fixed-length character code of the release group and the parity of the refused SQLTYPE (448 and 456 even, 449 and 457 odd).
        let fixed = d.fixed_length_code + (e.sqltype & 1) as u16;
        if d.order == SqldaOrder::OpenEsql {
            let base = (if e.has_comp_indicator { e.sqltype & !COMP_INDICATOR } else { e.sqltype }) & !COMP_ITEM;
            let place = if d.settled_length {
                format!(
                    "not supported: the length item of {name}, SQLTYPE {base}, with 8192, as no page has 8192 for a length: take 8192 away and declare the length COMP-5 (HRDBRHESQL18 of Enterprise Developer 2.3), or set SQLTYPE to {fixed} and describe a PIC X item"
                )
            } else if e.is_comp {
                format!(
                    "not supported: the length item of {name}, SQLTYPE {base}, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and the pages of this release do not tell which one the SQLTYPE means (those from Server Express 2.0 on have COMP-5, HRDBRHESQL18 of Enterprise Developer 2.3), and no page has 8192 for a length: set SQLTYPE to {fixed} and describe a PIC X item"
                )
            } else {
                format!(
                    "not supported: the length item of {name}, SQLTYPE {base}, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and the pages of this release do not tell which one the SQLTYPE means (those from Server Express 2.0 on have COMP-5, HRDBRHESQL18 of Enterprise Developer 2.3): set SQLTYPE to {fixed} and describe a PIC X item"
                )
            };
            return takes_comp5(self.decide("USQ143"), place);
        }
        let (what, names, remedy) = match e.is_varying {
            true => ("the length item of ", "Db2; with OpenESQL it depends on the release, USQ143 before Server Express 2.0 and with 8192".to_string(), format!("describe a PIC X item, SQLTYPE {fixed}")),
            false => ("", "OpenESQL or Db2".to_string(), "describe a COMP-3 item, SQLTYPE 484".to_string()),
        };
        let place = format!(
            "not supported: the order of the bytes of {what}{name}, SQLTYPE {}, in an SQLDA on a little-endian machine, {}",
            e.sqltype,
            told_by_precompiler(d.order, &names, &remedy)
        );
        takes_comp5(self.decide("USQ142"), place)
    }

    /// The flag in bytes 5 and 6 of the SQLNAME of SQLVAR `n`, and the number in bytes 7 and 8,
    /// if it has one: if SQLNAME has 8 bytes, of which the first two are X'0000'. Both are
    /// halfwords of the mainframe, with the high-order byte first.
    fn flag(&self, d: &Descriptor<M::Place>, n: u64) -> Done<Option<(u16, i16)>> {
        let HostValue::Varying { length, text } = d.name.occurrence(n) else { unreachable!("is a VARCHAR") };
        let bytes = self.m.bytes(&text)?;
        if self.number(&length)?.to_integer() != Some(8) || bytes.len() < 8 || bytes[..2] != [0, 0] {
            return Ok(None);
        }
        Ok(Some((u16::from_be_bytes([bytes[4], bytes[5]]), i16::from_be_bytes([bytes[6], bytes[7]]))))
    }

    /// The text which a PIC X host variable of OpenESQL gets for a date, a time or a timestamp of the database, a column or a
    /// parameter of a stored procedure which comes back, as DATE, TIME and TSTAMPSEP tell (GUID-E8BBD698).
    fn datetime_for(&self, s: &Sql<M::Place>, h: &Host<M::Place>, d: &Datetime) -> Done<String> {
        let Some(o) = s.open_esql else {
            return wrong(format!("the description of the input has {{ date }}, {{ time }} or {{ timestamp }} for {}, which are for OpenESQL: {}", h.name, short(&s.text)));
        };
        // A record gets its items from that text (`set_record`).
        if h.form.is_some_and(|f| f.kind.is_record()) {
            return Ok(d.iso());
        }
        let is_picx = h.external.is_none() && matches!(&h.value, HostValue::Item(p) if matches!(self.m.kind(p), Kind::Text | Kind::RightText));
        if !is_picx {
            let from = if self.session.odbc.is_some() { "which the database gives" } else { "as { date }, { time } or { timestamp } of the description of the input" };
            return wrong(format!("not supported: {} {from}, as the pages of OpenESQL tell what PIC X host variables get, but {} is not one: {}", d.iso(), h.name, short(&s.text)));
        }
        if self.run_dates.is_some_and(|run| datetime::shown(d, &run) != datetime::shown(d, &o)) {
            self.dates_of_the_source(&h.name, "for")?;
        }
        let text = datetime::shown(d, &o).map_err(Wrong::Text)?;
        // Through ODBC the value is the database's, which OpenESQL would cut, with
        // SQLWARN1, as for a text (to_odbc.rs); not done yet.
        if let (HostValue::Item(p), true) = (&h.value, self.session.odbc.is_some()) {
            let (n, size) = (self.host_bytes(&text, &h.name)?.len(), self.m.size(p)?);
            if n > size {
                let name = h.name.trim_start_matches(':');
                return wrong(format!("not supported with a database through ODBC yet: the {} which the database gives for {name}, which as DATE, TIME and TSTAMPSEP show it has {n} bytes, and {name} has {size}, as cutting it is not done yet: {}", d.iso(), short(&s.text)));
            }
        }
        Ok(text)
    }

    /// `occurrence`: which one of the tables, if they are.
    /// Puts a row into the host variables. `false` if Pro*COBOL stops at a NULL for a host
    /// variable without an indicator, see [`Executing::null_without_indicator`].
    ///
    /// `is_check`: puts nothing, and only refuses what putting the row would refuse, so that a statement does so for all its rows
    /// before a host variable gets anything. For another database than Oracle that is a NUMBER which only Oracle has.
    fn put_row(&mut self, s: &Sql<M::Place>, occurrence: Option<u64>, row: &[Cell], is_check: bool) -> Done<Put> {
        if s.oracle.is_some() && row.len() < s.into.len() {
            let from = if self.session.database.is_some() { "the query" } else { "a row in the description of the input" };
            let place = format!(
                "not supported: {from} has {} columns, but there are {} host variables: the Pro*COBOL Programmer's Guide 10.2 says that the \
                 lesser number of items is returned, with SQLWARN3 (8-9), but its sample program 8 that this is an error (9-17), and Oracle \
                 Database Free 23.26.4 gives ORA-01007 to a program which defines more: {}",
                row.len(),
                s.into.len(),
                short(&s.text)
            );
            return wrong(refused_at(self.decide("USQ116"), place));
        }
        // More columns than host variables: the first ones, with SQLWARN3 (8-9), see where it is called.
        if row.len() != s.into.len() && s.oracle.is_none() {
            let text = format!("a row of {} has {} values, but there are {} host variables: {}", self.giver(), row.len(), s.into.len(), short(&s.text));
            return wrong(text);
        }
        if is_check && !self.oracle {
            for (h, cell) in s.into.iter().zip(row) {
                if let Cell::Value(v @ Value::Long(_)) = cell {
                    self.host_number(h, v)?;
                }
            }
            return Ok(Put::All);
        }
        // What the columns before gave the one indicator of a row of a table of groups.
        let mut shared: Option<i128> = None;
        let mut same = |this: &Self, h: &Host<M::Place>, indicated: i128| -> Done<()> {
            if !is_check || !h.shares_indicator {
                return Ok(());
            }
            match shared.replace(indicated) {
                Some(before) if before != indicated => {
                    this.one_indicator_for_a_row(&h.name, &format!("the columns of row {} have the indicators {before} and {indicated}", occurrence.unwrap_or(1)))
                }
                _ => Ok(()),
            }
        };
        for (column, (h, cell)) in s.into.iter().zip(row).enumerate() {
            let one = occurrence.map(|n| h.occurrence(n));
            let h = one.as_ref().unwrap_or(h);
            let converted;
            let cell = match self.text_as_number(s, h, column, cell)? {
                None => cell,
                Some(Ok(number)) => {
                    converted = Cell::Value(number);
                    &converted
                }
                Some(Err(ending)) => return Ok(Put::NoNumber(Box::new(ending))),
            };
            let is_handle = h.handle.is_some_and(|k| k.is_lob() || k == HandleKind::Rowid);
            if is_check && (is_handle || matches!(cell, Cell::Datetime(_) | Cell::Boolean(_))) {
                same(self, h, if matches!(cell, Cell::Null) { -1 } else { 0 })?;
                continue;
            }
            if !is_check && self.put_handle_value(s, h, cell)? {
                continue;
            }
            let indicated = match cell {
                Cell::Null if is_check && h.indicator.is_none() && s.oracle.is_some_and(|o| o.unsafe_null) => continue,
                // With UNSAFE_NULL=YES "the value of the host variable is undefined" (5-4).
                Cell::Null if h.indicator.is_none() && s.oracle.is_some_and(|o| o.unsafe_null) => {
                    let why = "a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)";
                    self.host_not_known(h, why)?;
                    0
                }
                Cell::Null if h.indicator.is_none() && s.oracle.is_some() => return Ok(Put::Null),
                // FETCH of OpenESQL tells of it in SQLCODE, SQLSTATE and SQLWARN2 ([`Executing::null_fetched`]), not what the
                // host variable then has; with the error of ANSI92ENTRY "no further columns are processed" (wyi1742952484157).
                Cell::Null if h.indicator.is_none() && s.open_esql.is_some() && matches!(s.action, SqlAction::Fetch { .. }) => {
                    let why = "a NULL without an indicator, after which the page of FETCH of OpenESQL does not tell what the host variable has (wyi1742952484157)";
                    match &h.value {
                        HostValue::Item(p) => self.m.not_known(p, why)?,
                        HostValue::Varying { length, text } => {
                            self.m.not_known(length, why)?;
                            self.m.not_known(text, why)?;
                        }
                    }
                    self.null_of_open_esql = true;
                    if s.open_esql.is_some_and(|o| o.ansi92_entry) && !self.code_told {
                        return Ok(Put::Null);
                    }
                    0
                }
                // Through ODBC the NULL is the database's (to_odbc.rs).
                Cell::Null if h.indicator.is_none() && self.session.odbc.is_some() => {
                    return wrong(format!("not supported with a database through ODBC yet: NULL for {}, which has no indicator, as what OpenESQL gives then is not done yet: {}", h.name, short(&s.text)));
                }
                Cell::Null if h.indicator.is_none() => {
                    return wrong(format!("the description of the input has NULL for {}, which has no indicator", h.name));
                }
                Cell::Null => {
                    if !is_check {
                        self.null_into(h)?;
                    }
                    -1
                }
                Cell::Datetime(d) => {
                    let text = self.datetime_for(s, h, d)?;
                    self.set_host(h, &Value::Text(text))?;
                    0
                }
                Cell::Boolean(b) => {
                    self.put_boolean(s, h, *b)?;
                    0
                }
                Cell::Value(v) => match self.as_characters(s, h, &self.as_received(h, v)?)? {
                    v => match self.fitted(s, h, &v, occurrence.is_some(), false)? {
                    Some((cut, length)) => {
                        let indicated = self.cut_indicated(h, length, is_check)?;
                        self.put_host(h, &cut, is_check.then_some(""))?;
                        self.truncated |= !is_check;
                        indicated
                    }
                    None => {
                        let given = is_check.then(|| match cell {
                            Cell::Value(v) => shown_number(v),
                            _ => String::new(),
                        });
                        if let (Some(_), Value::Number(n)) = (s.oracle, &v) {
                            if let Some(code) = self.too_large_for(s, h, *n, given.as_deref())? {
                                return Ok(Put::TooLarge(code));
                            }
                        }
                        match self.put_host(h, &v, given.as_deref()) {
                            // Through ODBC the number is the database's (to_odbc.rs).
                            Err(Wrong::Text(why)) if self.session.odbc.is_some() && matches!(v, Value::Number(_)) && why.contains("does not fit into") => {
                                return wrong(format!("not supported with a database through ODBC yet: the number which the database gives: {why}, as what OpenESQL does then is not done yet: {}", short(&s.text)));
                            }
                            r => r?,
                        }
                        0
                    }
                    },
                },
            };
            if let Some(i) = &h.indicator {
                same(self, h, indicated)?;
                let shown = is_check.then(|| indicated.to_string());
                self.give_as(self.m.name(i).to_string(), i, &Value::Number(Decimal::new(indicated, 0)), false, shown.as_deref())?;
            }
        }
        Ok(Put::All)
    }

    /// Whether a text of a query goes into the host variable `h` as a number (Pro*COBOL Programmer's Guide 10.2, 4-31): a numeric item without
    /// `EXEC SQL VAR`, or with one of a type of numbers.
    fn takes_text_number(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> bool {
        let HostValue::Item(p) = &h.value else { return false };
        s.oracle.is_some() && h.handle.is_none() && match self.m.kind(p) {
            Kind::Number(_) => h.external.as_ref().is_none_or(|e| is_number_type(e.kind)),
            Kind::Floating(f) => !f.is_hexadecimal() && h.external.as_ref().is_none_or(|e| e.kind == ExternalType::Float),
            _ => false,
        }
    }

    /// Pro*COBOL: a text which the column `column` (from 0) of a query gave for a numeric host variable, as the number which Oracle makes
    /// of it, or how the statement ends: ORA-03400 of Oracle 23 for a text which is none ([`number_of_text`]). A column of a type which is
    /// not converted ended the statement before ([`column_of_no_number`]). `None` for any other cell, and where the types are not known, as with the answers of a
    /// description: the text is refused where it is put.
    fn text_as_number(&self, s: &Sql<M::Place>, h: &Host<M::Place>, column: usize, cell: &Cell) -> Done<Option<Result<Value, Ending>>> {
        let Some(columns) = self.columns.as_ref().filter(|_| self.takes_text_number(s, h)) else { return Ok(None) };
        let text = match cell {
            Cell::Value(Value::Text(t)) => t.clone(),
            Cell::Value(Value::Chars(c)) => self.shown(c),
            _ => return Ok(None),
        };
        number_of_column(columns, column, &text, &h.name, &short(&s.text)).map(Some).map_err(Wrong::Text)
    }

    /// Pro*COBOL: the error of Oracle for the number `n` of a column which the host variable `h` cannot hold, "you cannot convert"
    /// it (Pro*COBOL Programmer's Guide 10.2, 4-31), SQLSTATE 22003 (Table 8-4 on 8-24); `None` for one which it can hold. An
    /// INTEGER, which binary items are, gives ORA-01455, and a DECIMAL or a DISPLAY, which COMP-3 and DISPLAY are, ORA-01457
    /// (measured with the client of Oracle Database Free 23.26.4, design/probes/procobol-sqlca). It leaves in an INTEGER the low-order bytes
    /// of the number, where a doubleword holds it, and the others as they were; the indicator stays as it was too. A DISPLAY which is
    /// rounded ([`rounds_decimals`]) gives ORA-24353, "User supplied buffer for a COBOL display type was too small to accommodate fetched
    /// number", with colons in the item where only the rounding makes the number too long, and one without a sign ORA-24355 for a
    /// number below 0, whose digits it gets (Error Messages manuals of 8.0.5 to 21; oci-13.txt). COMP-1 gives ORA-01426 (oci-10.txt).
    ///
    /// A number below 0 for a DECIMAL without a sign is refused: none of the guides tells what it becomes.
    /// `check`: see [`Executing::give_as`].
    fn too_large_for(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, n: Decimal, check: Option<&str>) -> Done<Option<i32>> {
        let HostValue::Item(p) = &h.value else { return Ok(None) };
        let mut k = match self.m.kind(p).clone() {
            Kind::Number(k) => k,
            Kind::Floating(f) if !f.is_hexadecimal() && h.external.as_ref().is_none_or(|e| e.kind == ExternalType::Float) => {
                // Beyond the largest one, or below the smallest one with all its digits; COMP-2 holds each NUMBER.
                let holds = f == Floating::Long
                    || n.is_zero()
                    || (f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX)).contains(&cobaltite_runtime::as_oracle(&n.into()).abs());
                return Ok((!holds).then_some(1426));
            }
            _ => return Ok(None),
        };
        let mut n = n;
        // The datatype of EXEC SQL VAR, with the scale which it has (4-35), as `set_external_host` puts it.
        if let Some(e) = &h.external {
            if !is_number_type(e.kind) {
                return Ok(None);
            }
            if let Some(rounded) = e.scale.and_then(|scale| decimal_at_scale(n, scale as i32)) {
                n = rounded;
            }
            k.signed &= e.kind != ExternalType::Unsigned;
        }
        let size = self.m.size(p)?;
        if rounds_decimals(&k) {
            let of = |n: Decimal| Decimal::new(n.value.abs(), n.scale);
            let rounded = of(without_decimals(n, &k));
            let (code, bytes) = if k.cuts(size, rounded, false) {
                let digits = size - usize::from(k.signed && k.repr == Repr::Zoned(SignPlace::Trailing));
                let (cut, colon) = (without_decimals(n, &Number { signed: true, repr: Repr::Zoned(SignPlace::Leading), ..k }), charset::local(b':'));
                (24353, (!k.cuts(size, of(cut), false)).then(|| vec![colon; digits]))
            } else if !k.signed && n.is_negative() {
                if changes_rows(&s.text) {
                    // Measured for a query only.
                    self.needs_a_sign(&h.name, p)?;
                }
                let mut bytes = vec![0; size];
                k.put(&mut bytes, rounded, false, true);
                (24355, Some(bytes))
            } else {
                return Ok(None);
            };
            if let (Some(bytes), None) = (bytes, check) {
                self.m.bytes_mut(p)?[..bytes.len()].copy_from_slice(&bytes);
            }
            return Ok(Some(code));
        }
        let little = is_little(&k);
        if !k.signed && n.is_negative() && little.is_none() && !without_decimals(n, &k).is_zero() {
            return wrong(format!(
                "not supported: {} into {}, which has no sign: the Pro*COBOL Programmer's Guide 10.2 lists the datatype of such an item (4-12), and \
                 no page gives it a number below 0; declare it with a sign: {}",
                check.map_or_else(|| written(n), str::to_string),
                h.name,
                short(&s.text)
            ));
        }
        // An item whose bytes hold a number beyond its PICTURE is the point USQ097 (`oracle_integer`).
        let held = Number { repr: Repr::WholeBinary, ..k.clone() };
        match little {
            None => Ok(k.cuts(size, without_decimals(n, &k), false).then_some(1457)),
            Some(little) if k.scale == 0 && matches!(size, 2 | 4 | 8) && (k.signed || !n.is_negative()) => {
                let whole = without_decimals(n, &k);
                if !held.cuts(size, whole, false) {
                    return Ok(None);
                }
                let kept = whole.to_integer().filter(|&v| if k.signed { i64::try_from(v).is_ok() } else { u64::try_from(v).is_ok() });
                if let Some(v) = kept.filter(|_| check.is_none()) {
                    let bytes = v.to_le_bytes();
                    let target = self.m.bytes_mut(p)?;
                    for (i, b) in target.iter_mut().enumerate() {
                        *b = bytes[if little { i } else { size - 1 - i }];
                    }
                }
                Ok(Some(1455))
            }
            Some(_) => Ok(None),
        }
    }

    /// Pro*COBOL: a FETCH ended at a row whose number its host variable cannot hold, or whose text is no number, which the client of Oracle finds and not the
    /// database: the cursor is still open, and which row its next FETCH gets is the point USQ117 ([`Executing::after_a_stop`]).
    fn stopped_at_a_row(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let open = match &s.action {
            SqlAction::Fetch { .. } => {
                let key = self.cursor_key();
                self.session.open.get_mut(&key)
            }
            SqlAction::FetchVariable { host } => {
                let handle = self.cursor_handle(s, host)?;
                self.session.variables.get_mut(&handle)
            }
            _ => None,
        };
        if let Some(open) = open {
            open.stopped = true;
        }
        Ok(())
    }

    /// The point USQ117: a FETCH of a cursor whose last FETCH ended with ORA-01455, ORA-01457 or ORA-03400. The Pro*COBOL Programmer's Guide
    /// tells only that "processing stops at the row that caused the error" (10.2, 7-6). The client of Oracle Database Free 23.26.4
    /// goes on at another row for each number of rows it fetched ahead and of elements of the tables.
    fn after_a_stop(&mut self, s: &Sql<M::Place>) -> Done<()> {
        let stopped = match &s.action {
            SqlAction::Fetch { .. } => self.session.open.get(&self.cursor_key()).is_some_and(|o| o.stopped),
            SqlAction::FetchVariable { host } => {
                let handle = self.cursor_handle(s, host)?;
                self.session.variables.get(&handle).is_some_and(|o| o.stopped)
            }
            _ => false,
        };
        if !stopped {
            return Ok(());
        }
        let place = format!(
            "not supported: a FETCH after one which ended at a row whose number its host variable cannot hold or whose text is no number for it, as no \
             page tells which row it gets: \"processing stops at the row that caused the error\" (Pro*COBOL Programmer's Guide 10.2, 7-6); \
             CLOSE and OPEN the cursor again: {}",
            short(&s.text)
        );
        wrong(refused_at(self.decide("USQ117"), place))
    }

    /// The host variable, indicator or length field `name` of Pro*COBOL, a binary number of `size` bytes, gets the number `n` of
    /// Oracle: as which kind of number it is stored, if not as its own.
    ///
    /// Oracle puts an INTEGER there, "a signed, 2-byte, 4-byte, or 8-byte binary number" (Pro*COBOL Programmer's Guide 10.2, 4-5),
    /// at the address of the item (9-2). So:
    /// - an item without a sign takes no number below 0, and up to 65535 in 2 bytes and 4294967295 in 4: "unsigned comp will be
    ///   treated as a 2 or 4 byte unsigned integer" (readme of Pro*COBOL 8.0.5, w28.htm; those of 10.1, ch09.htm, and 11.1). In other
    ///   sizes, 8 bytes, it takes up to the most of a signed integer (4-5), but for `EXEC SQL VAR ... IS UNSIGNED` (`is_unsigned`).
    /// - an item whose numbers COBOL cuts to its PICTURE (`Repr::Binary`): beyond its PICTURE, but within its bytes (4-31), the number
    ///   is the point USQ097, as no page tells what the program then sees. `unguaranteed` stores it whole.
    ///
    /// `given`: the number as Oracle gave it, before its decimals were cut, which the messages name; `None`: `n`.
    fn oracle_integer(&self, name: &str, k: &Number, size: usize, n: Decimal, is_unsigned: bool, given: Option<&str>) -> Done<Option<Number>> {
        if is_little(k).is_none() {
            return Ok(None);
        }
        let shown = given.map_or_else(|| written(n), str::to_string);
        let by_bytes = |signed: bool| Number { repr: Repr::WholeBinary, signed, ..*k };
        let holds = |signed: bool| !by_bytes(signed).cuts(size, n, false);
        if !k.signed && n.is_negative() {
            return wrong(format!(
                "not supported: {} into {name}, which has no sign: Pro*COBOL treats such an item as \"a 2 or 4 byte unsigned integer\" (readme \
                 of Pro*COBOL 8.0.5, w28.htm), and no page gives it a number below 0; declare it with a sign",
                shown
            ));
        }
        if !k.signed && !is_unsigned && !matches!(size, 2 | 4) && holds(false) && !holds(true) {
            return wrong(format!(
                "not supported: {} into {name}, which has no sign and {size} bytes: Pro*COBOL has an unsigned integer of 2 or 4 bytes only (readme \
                 of Pro*COBOL 8.0.5, w28.htm), and INTEGER is \"a signed, 2-byte, 4-byte, or 8-byte binary number\" (Pro*COBOL Programmer's \
                 Guide 10.2, 4-5), so that no page gives it a number above the most of a signed one",
                shown
            ));
        }
        if k.repr != Repr::Binary || !k.cuts(size, n, false) || !holds(k.signed) {
            return Ok(None);
        }
        let place = format!(
            "not supported: {} into {name}, whose {size} bytes hold it but whose PICTURE is too short for it: Oracle puts an integer at the \
             address of the item (Pro*COBOL Programmer's Guide 10.2, 4-5, 4-31, 9-2), but COBOL cuts such an item to its PICTURE, and no page \
             tells what the program then finds in it; COMP-5 takes it",
            shown
        );
        match self.decide("USQ097") {
            Err(defect) => wrong(format!("{place} ({defect})")),
            Ok(d) => match d.noted() {
                Ok(_) => Ok(Some(by_bytes(k.signed))),
                Err(r) => wrong(r.with(&place)),
            },
        }
    }

    /// For Pro*COBOL, a text which is longer than its host variable of characters: as much of
    /// it as fits, and how long it is, which the indicator gets (Pro*COBOL Programmer's Guide
    /// 10.2, 4-4, 4-19, 8-9). Without an indicator the manual does not agree with itself.
    /// `is_table`: it is an element of a host table, which has rows of its own.
    fn fitted(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, value: &Value, is_table: bool, from_block: bool) -> Done<Option<(Value, i128)>> {
        // A text of the database as its bytes (`Value::Chars`) is cut by them, before a
        // character; its characters are for the messages.
        let (shown, chars) = match value {
            Value::Text(_) => (None, None),
            Value::Chars(c) => (Some(self.shown(c)), Some(c)),
            Value::Bytes(b) => return self.fitted_bytes(s, h, b, is_table, from_block),
            _ => return Ok(None),
        };
        let t = match (value, &shown) {
            (Value::Text(t), _) => t,
            (_, Some(t)) => t,
            _ => unreachable!("a text"),
        };
        // These have their own format, not the text (G 4-4, 4-6, 4-8).
        if h.external.as_ref().is_some_and(|e| matches!(e.kind, ExternalType::Date | ExternalType::Number | ExternalType::Varnum)) {
            return Ok(None);
        }
        let place = match &h.value {
            HostValue::Item(p) => p,
            HostValue::Varying { text, .. } => text,
        };
        let kind = self.m.kind(place);
        let is_external_text = h.external.as_ref().is_some_and(|e| e.kind.is_text() || e.kind.is_raw());
        let Some(o) = s.oracle else { return Ok(None) };
        if !is_external_text && matches!(kind, Kind::Number(_) | Kind::Floating(_)) {
            return Ok(None);
        }
        // PIC N and PIC G count in characters, and so does the indicator then (4-30).
        let national = !is_external_text && kind.is_national();
        let size = match (&h.value, &h.external) {
            _ if national => self.m.size(place)? / 2,
            (HostValue::Item(_), Some(e)) if e.kind.varying().is_some() => self.m.size(place)?.saturating_sub(e.kind.varying().unwrap_or(0)),
            (HostValue::Item(_), Some(e)) if matches!(e.kind, ExternalType::String | ExternalType::CharZ) => self.m.size(place)?.saturating_sub(1),
            _ => self.m.size(place)?,
        };
        // Bytes in the character set of the client, but for RAW, whose bytes are not converted (4-7).
        let as_it_is = t.is_ascii() || h.external.as_ref().is_some_and(|e| e.kind.is_raw());
        let length = match chars {
            Some(c) => c.0.len(),
            None if national => t.encode_utf16().count(),
            None if as_it_is => t.len(),
            None => self.host_bytes(t, &h.name)?.len(),
        };
        let unit = if national { "characters" } else { "bytes" };
        if length <= size {
            if from_block || matches!(s.action, SqlAction::Call) {
                self.short_length_field(s, h, length, unit)?;
            }
            return Ok(None);
        }
        // A block cuts a text ([`Executing::give_back`]); of a RAW the guides do not tell that.
        if from_block && !h.external.as_ref().is_some_and(|e| e.kind.is_raw()) {
            self.padded_to_the_bind(s, h, t, length, size)?;
        } else {
            self.cut_refused(s, &h.name, h.indicator.is_some(), o, t, size, unit, is_table, from_block)?;
        }
        if let Some(c) = chars {
            let set = if c.0.is_ascii() { None } else { self.client_charset(false)?.map(|(_, set)| set) };
            let (n, _) = nls::fitting(set, &c.0, size);
            return Ok(Some((Value::Chars(Chars(c.0[..n].to_vec())), length as i128)));
        }
        let cut: String = if national {
            let mut n = 0;
            t.chars().take_while(|c| {
                n += c.len_utf16();
                n <= size
            }).collect()
        } else if !as_it_is {
            self.cut_text(t, size, &h.name)?.0
        } else {
            let end = (0..=size).rev().find(|&n| t.is_char_boundary(n)).unwrap_or(0);
            t[..end].to_string()
        };
        Ok(Some((Value::Text(cut), length as i128)))
    }

    /// For Pro*COBOL, the bytes of a RAW which are more than its host variable of RAW, VARRAW, LONG
    /// RAW or LONG VARRAW holds (a group of VARRAW or LONG VARRAW too), which gets them with no
    /// conversion (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31): as many as fit, and how
    /// many there are, which the indicator gets. "If a value is truncated when fetched into a host
    /// variable, no error is generated", with a warning (10.2, 4-18; 7-4 for DBMS=V7 and V8), and the
    /// indicator gets "the original length of the column value" (4-19), the same rules as for a text
    /// (see [`Executing::fitted`]). Fewer bytes than a fixed RAW or LONG RAW are `set_external_host`'s.
    fn fitted_bytes(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, b: &[u8], is_table: bool, from_block: bool) -> Done<Option<(Value, i128)>> {
        let Some(o) = s.oracle else { return Ok(None) };
        let Some(e) = h.external.as_ref().filter(|e| e.kind.is_raw()) else { return Ok(None) };
        let size = match &h.value {
            HostValue::Item(p) => self.m.size(p)?.saturating_sub(e.kind.varying().unwrap_or(0)),
            HostValue::Varying { text, .. } => self.m.size(text)?,
        };
        if b.len() <= size {
            if from_block || matches!(s.action, SqlAction::Call) {
                self.short_length_field(s, h, b.len(), "bytes")?;
                // USQ070 and USQ078, which `set_host` has too: here before any host variable of the block gets a value.
                match (&h.value, e.kind.varying()) {
                    (HostValue::Item(_), None) if b.len() < size => return self.raw_shorter(&h.name, b.len(), size, e).map(|()| None),
                    (HostValue::Item(_), None) => {}
                    (HostValue::Item(p), Some(k)) => self.varraw_rest(&h.name, p, k, size, b.len(), e)?,
                    (HostValue::Varying { text, .. }, _) => self.varraw_rest(&h.name, text, 0, size, b.len(), e)?,
                }
            }
            return Ok(None);
        }
        self.cut_refused(s, &h.name, h.indicator.is_some(), o, &String::from_utf8_lossy(b), size, "bytes", is_table, from_block)?;
        Ok(Some((Value::Bytes(b[..size].to_vec()), b.len() as i128)))
    }

    /// The point USQ096: a block of PL/SQL or CALL (INTO too) gave `h`, a VARCHAR or another host variable with a length
    /// field, a value of `length` (in `unit`), which its declared length holds, but which is longer than the length field was
    /// before the statement. "For output variables, set the length field to the maximum length allowed by the string field"
    /// (Pro*COBOL Programmer's Guide 19c, 6.1.2, GUID-9F511045; 6.4.3, GUID-823348E3; 10.2, 6-1, 6-8), which holds for CALL
    /// too (10.2, 6-16; 19c, 6.8.2.2); no page tells what a program gets which did not: the value whole, cut at the length
    /// field, or an error. It is known only once the block has run. `unguaranteed` takes the value whole.
    fn short_length_field(&self, s: &Sql<M::Place>, h: &Host<M::Place>, length: usize, unit: &str) -> Done<()> {
        let before = match (&h.value, &h.external) {
            (HostValue::Varying { length, .. }, _) => self.number(length)?.to_integer(),
            (HostValue::Item(p), Some(e)) => match e.kind.varying() {
                Some(k) => Some(i128::from(signed_prefix(self.m.bytes_part(p, 0, k)?, e.little_prefix))),
                None => None,
            },
            _ => None,
        };
        let Some(before) = before.filter(|&n| n < length as i128) else { return Ok(()) };
        let place = format!(
            "not supported: the block or CALL gave {}, whose length field was {before} before it, a value of {length} {unit}: \"For output \
             variables, set the length field to the maximum length allowed by the string field\" (Pro*COBOL Programmer's Guide 19c, 6.1.2 \
             GUID-9F511045, 6.4.3 GUID-823348E3; 10.2, 6-1, 6-8; for CALL 6-16), and no page tells what a longer value than that becomes. \
             Move the declared length to the length field before the statement: {}",
            h.name,
            short(&s.text)
        );
        match self.decide("USQ096") {
            Err(defect) => wrong(format!("{place} ({defect})")),
            Ok(d) => match d.noted() {
                Ok(_) => Ok(()),
                Err(r) => wrong(r.with(&place)),
            },
        }
    }

    /// The indicator gets "the original length of the string" which a block gives (Pro*COBOL Programmer's Guide 26, 6.1.3.2), here
    /// `length` of the text `t`. Where only blanks are cut, and the value is as long as the shortest bind of a text of Cobaltite, the length
    /// can be that of the bind and not that of the program: a parameter OUT CHAR pads its value to the bind
    /// (docs/evidence/plsql.md, plsql-char-parameters). Then no indicator gets it.
    fn padded_to_the_bind(&self, s: &Sql<M::Place>, h: &Host<M::Place>, t: &str, length: usize, size: usize) -> Done<()> {
        const SHORTEST_BIND: usize = 8191;
        let blanks = t.len() - t.trim_end_matches(' ').len();
        if h.indicator.is_none() || length < SHORTEST_BIND || length - blanks.min(length) > size {
            return Ok(());
        }
        wrong(format!(
            "not supported: the block or CALL gives {}, which has {size}, a text of {length} with only blanks after what fits, and its indicator \
             the length of the text (Pro*COBOL Programmer's Guide 26, 6.1.3.2), but Cobaltite binds a text with {SHORTEST_BIND} characters or \
             more, to which PL/SQL pads a CHAR, so that this length is not that of Oracle's own bind. Leave out the indicator, or give the host variable a \
             CHAR variable of the length wanted: {}",
            h.name,
            short(&s.text)
        ))
    }

    /// What the indicator of `h` gets for a value which was cut from `length` (characters or bytes, see
    /// [`Executing::fitted`]): that length, or -2 where it is too large for the indicator, a 2-byte
    /// integer (Pro*COBOL Programmer's Guide 10.2, 4-19: "the original column value could not be
    /// determined"; 5-3: "could not assign the original length of the column value to the indicator
    /// variable because the number was too large"; "an indicator variable must be declared as a 2-byte
    /// integer"). It is put before the host variable gets the value, so that an indicator whose
    /// PICTURE does not hold the length stops the program before anything is written. `is_check`: it is only looked at.
    fn cut_indicated(&mut self, h: &Host<M::Place>, length: i128, is_check: bool) -> Done<i128> {
        if let Some(i) = &h.indicator {
            self.put_cut_length(i, length, is_check)?;
        }
        Ok(indicated_length(length))
    }

    /// Puts what [`indicated_length`] makes of `length` into the indicator `i`, see [`Executing::cut_indicated`].
    fn put_cut_length(&mut self, i: &M::Place, length: i128, is_check: bool) -> Done<()> {
        let (name, value) = (self.m.name(i).to_string(), Value::Number(Decimal::new(indicated_length(length), 0)));
        self.give_as(name, i, &value, false, is_check.then(|| indicated_length(length).to_string()).as_deref())
    }

    /// What gives the values of the statement, for the messages about them.
    fn giver(&self) -> &'static str {
        if self.by_database { "the database" } else { "the description of the input" }
    }

    /// Where a value longer than its host variable `name` of `size` (in `unit`), or than its buffer of an SQLDA of
    /// Method 4, is refused instead of cut, see [`Executing::fitted`]: `t` is how the messages show it.
    #[allow(clippy::too_many_arguments)]
    fn cut_refused(&self, s: &Sql<M::Place>, name: &str, has_indicator: bool, o: OracleOptions, t: &str, size: usize, unit: &str, is_table: bool, from_block: bool) -> Done<()> {
        // Of a RAW: the guides tell only of a "truncated string value" that a block cuts it (Pro*COBOL Programmer's Guide 26, 6.1.3.2 and
        // 6.5.2; the same in those of 8.0.5, 10.2, 12.2 and 19).
        if from_block {
            return wrong(format!(
                "not supported: the block gives {t:?} to {}, which has {size} {unit}: the Pro*COBOL Programmer's Guide (26, 6.1.3.2 \
                 and 6.5.2; 8.0.5, 10.2, 12.2, 19) tells of a text that it is cut with no exception and that the indicator gets its length, \
                 but not of a RAW: {}",
                name,
                short(&s.text)
            ));
        }
        // With DBMS=V7 or V8 that is no error, also in a host table (7-4, of the guides from 8.1 on); that of 8.0.5 says that a host table
        // without an indicator table stops with ORA-01406 then (10-6).
        if !has_indicator && is_table && o.dbms != Dbms::Native && o.release < 801 {
            return wrong(format!(
                "not supported: {} has {t:?} for {}, which has {size} {unit} and no indicator: with DBMS=V7 or V8 and the release 8.0 \
                 it stops a host table without an indicator table with ORA-01406 (Pro*COBOL Programmer's Guide 8.0.5, 10-6), which is not \
                 done yet; from 8.1 on a truncation is no error (10.2, 7-4): {}",
                self.giver(),
                name,
                short(&s.text)
            ));
        }
        // With MODE=ANSI, ANSI14 and ANSI13 that is no error (4-20, 14-22).
        if !has_indicator && o.dbms == Dbms::Native && o.mode == Mode::Oracle {
            return wrong(format!(
                "not supported: {} has {t:?} for {}, which has {size} {unit} and no indicator: the \
                 Pro*COBOL Programmer's Guide says on page 4-20 that this is an error with MODE=ORACLE, on 5-5 that it is not: {}",
                self.giver(),
                name,
                short(&s.text)
            ));
        }
        Ok(())
    }

    /// Pro*COBOL with UNSAFE_NULL=NO, its default, stops at a NULL for a host variable without
    /// an indicator, with ORA-01405 and SQLSTATE 22002 (Pro*COBOL Programmer's Guide 10.2, 14-30,
    /// 7-4, 7-7), and SQLERRMC has the text of ORA-01405 of the release, see [`fetched_null`].
    /// SQLERRD(3) is not known then: after a statement which failed it is undefined, but for an
    /// operation on host tables, where it is the number of rows processed successfully (8-9),
    /// which the manual does not tell of the row with the NULL. The program ends where it looks at it
    /// ([`Executing::sqlca_not_known`]), and so for the text where that is not known.
    fn null_without_indicator(&self, s: &Sql<M::Place>) -> Done<Result2> {
        let (start, end) = ("not supported: a NULL for a host variable without an indicator ends with ORA-01405, and the program uses", short(&s.text));
        let why = "SQLERRD, whose third element is undefined after a statement which failed, and for host tables the number of rows processed successfully, which the manual does not tell of the row with the NULL (Pro*COBOL Programmer's Guide 10.2, 8-9)";
        let rows = refused_at(self.decide("USQ032"), format!("{start} {why}: {end}"));
        let (message, message_not_known) = match fetched_null(s.oracle.unwrap_or_default().release) {
            Ok(text) => (Some(text.to_string()), None),
            Err(why) => {
                let why = refused_at(self.decide("USQ017"), format!("{start} SQLERRM, whose text {why}: {end}"));
                (None, Some(why))
            }
        };
        // An error of SQLLIB, for which there is no offset of a parse error: `parse_offset` as for one of the database.
        let ending = Ending { code: -1405, state: Some("22002".into()), message, message_not_known, rows_not_known: Some(rows), from_database: true, ..Ending::default() };
        Ok(Result2 { ending, ..Result2::default() })
    }

    fn set_place(&mut self, p: &M::Place, value: &Value) -> Done<()> {
        self.give(self.m.name(p).to_string(), p, value)
    }

    /// Puts a value into a place, with the name for messages.
    fn give(&mut self, name: String, p: &M::Place, value: &Value) -> Done<()> {
        self.give_as(name, p, value, false, None)
    }

    /// The bytes of the place `p`, or with `is_check` others of that size, `scratch`, so that nothing is put into it.
    fn target<'t>(&'t mut self, p: &M::Place, is_check: bool, scratch: &'t mut Vec<u8>) -> Done<&'t mut [u8]> {
        if !is_check {
            return self.m.bytes_mut(p);
        }
        scratch.resize(self.m.size(p)?, 0);
        Ok(scratch.as_mut_slice())
    }

    /// [`Executing::give`], with `is_unsigned` for a host variable of `EXEC SQL VAR ... IS UNSIGNED` ([`Executing::oracle_integer`]).
    ///
    /// `check`: nothing is put into the place, only what would be refused is, and it has the number as it was given, for the messages.
    fn give_as(&mut self, name: String, p: &M::Place, value: &Value, is_unsigned: bool, check: Option<&str>) -> Done<()> {
        let mut kind = self.m.kind(p).clone();
        if matches!(kind, Kind::ExternalFloat(_)) {
            return wrong(format!("not yet: EXEC SQL with the external floating-point host variable {name}"));
        }
        if self.oracle {
            // The text is put at the left, with blanks behind it, whatever the item is (Pro*COBOL Programmer's Guide 10.2, 4-4, 4-24).
            kind = match kind {
                Kind::RightText => Kind::Text,
                Kind::RightNational => Kind::National,
                kind => kind,
            };
        }
        let mut scratch = Vec::new();
        if let Value::Long(_) = value {
            let number = self.number_for(&name, &kind, None, value)?;
            return self.give_as(name, p, number.as_ref().expect("a long number becomes another one"), is_unsigned, check);
        }
        // A text of the database goes into a character item as its bytes, which have to fit
        // (see [`Executing::fitted`]); into others as its characters.
        if let Value::Chars(c) = value {
            // With CHARSET"EBCDIC" converted where it is ASCII, or refused (see `give`).
            if cobaltite_runtime::charset::ebcdic() && !kind.is_national() && !matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_)) {
                return give(&name, &kind, self.target(p, check.is_some(), &mut scratch)?, value);
            }
            if !kind.is_national() && !matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_)) {
                let shown = self.shown(c);
                return give_text_bytes(&name, &kind, self.target(p, check.is_some(), &mut scratch)?, &c.0, &shown);
            }
            let text = if kind.is_national() { self.national_received(c, &name)? } else { self.chars_got(c, &name)? };
            return self.give_as(name, p, &Value::Text(text), false, check);
        }
        if let Value::Text(t) = value {
            if !t.is_ascii() && !kind.is_national() && !matches!(kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_)) {
                let bytes = self.host_bytes(t, &name)?;
                return give_text_bytes(&name, &kind, self.target(p, check.is_some(), &mut scratch)?, &bytes, t);
            }
        }
        if let (true, Value::Number(n), Kind::Number(k)) = (self.oracle, value, &kind) {
            let size = self.m.size(p)?;
            if let Some(whole) = self.oracle_integer(&name, k, size, *n, is_unsigned, check)? {
                return give(&name, &Kind::Number(whole), self.target(p, check.is_some(), &mut scratch)?, value);
            }
        }
        if let (true, Value::Number(n), Kind::Floating(f)) = (self.oracle, value, &kind) {
            f.put_as_oracle(self.target(p, check.is_some(), &mut scratch)?, &(*n).into())?;
            return Ok(());
        }
        give(&name, &kind, self.target(p, check.is_some(), &mut scratch)?, value)
    }

    /// A NUMBER as the item `name` of this kind and external datatype takes it; `None` if `value` stays as it is.
    ///
    /// - Pro*COBOL: without the decimals which a numeric item has no room for ([`without_decimals`]); with a scale of
    ///   `EXEC SQL VAR`, `External::scale`, it is rounded there instead (`set_external_host`; 4-35).
    /// - A [`Value::Long`] is the number itself where a [`Decimal`] holds it, and cut to its first 38 digits for a numeric item, which has
    ///   no more than those: cutting it twice is cutting it once. Items which need all its digits are refused ([`long_not_yet`]),
    ///   and so is one of another database than Oracle.
    fn number_for(&self, name: &str, kind: &Kind, external: Option<&External>, value: &Value) -> Done<Option<Value>> {
        let n = match value {
            Value::Long(n) if !self.oracle => return wrong(format!("in the description of the input, {} for {name}: {}", n.text, crate::TOO_MANY_DIGITS)),
            Value::Long(n) => match long_not_yet(kind, external.map(|e| e.kind)).filter(|_| n.is_cut) {
                Some(why) => return wrong(format!("not supported yet: the number {} of {} digits into {name}, {why}", n.text, digits_of(&n.text))),
                None => n.cut,
            },
            Value::Number(n) if self.oracle => *n,
            _ => return Ok(None),
        };
        Ok(Some(Value::Number(match kind {
            Kind::Number(k) if external.is_none_or(|e| e.scale.is_none() && is_number_type(e.kind)) => without_decimals(n, k),
            _ => n,
        })))
    }

    /// [`Executing::number_for`] of a host variable.
    fn host_number(&self, h: &Host<M::Place>, value: &Value) -> Done<Option<Value>> {
        let place = match &h.value {
            HostValue::Item(p) => p,
            HostValue::Varying { text, .. } => text,
        };
        self.number_for(&h.name, self.m.kind(place), h.external.as_ref(), value)
    }

    /// Pro*COBOL: a NUMBER for a character host variable is converted to its characters, which
    /// then go into it as a text does; any other value is as it is. See [`number_as_characters`].
    fn as_characters(&mut self, s: &Sql<M::Place>, h: &Host<M::Place>, given: &Value) -> Done<Value> {
        let number = self.host_number(h, given)?;
        let value = number.as_ref().unwrap_or(given);
        let Value::Number(n) = value else { return Ok(value.clone()) };
        if s.oracle.is_none() {
            return Ok(value.clone());
        }
        let room = match (&h.value, &h.external) {
            (HostValue::Item(p), None) if matches!(self.m.kind(p), Kind::Text | Kind::RightText) => self.m.size(p)?,
            (HostValue::Varying { text, .. }, None) => self.m.size(text)?,
            // CHARZ and STRING end with a terminator, of which the guide does not say whether it counts.
            (HostValue::Item(p), Some(e)) if e.kind.is_text() && !matches!(e.kind, ExternalType::CharZ | ExternalType::String) => {
                self.m.size(p)?.saturating_sub(e.kind.varying().unwrap_or(0))
            }
            // A numeric item keeps the sign of a number whose digits it cuts (`Executing::put_host`).
            _ => {
                return Ok(match given {
                    Value::Long(n) => Value::Number(n.cut),
                    given => given.clone(),
                })
            }
        };
        match number_as_characters(*n, room) {
            Ok(text) => Ok(Value::Text(text)),
            Err(why) => wrong(format!(
                "not supported: the number {} of the description of the input into {}, which has room for {room} characters, as {why} \
                 (Pro*COBOL Programmer's Guide 12.2, 4-8, which only shows 123456789 as 1.2E08 in 6; the same in the Precompilers \
                 1.8 guide and the guides of 8.0.5 to 26): {}",
                written(*n),
                h.name,
                short(&s.text)
            )),
        }
    }

    fn set_host(&mut self, h: &Host<M::Place>, value: &Value) -> Done<()> {
        self.put_host(h, value, None)
    }

    /// Pro*COBOL: a number below 0 which left 0 in the DISPLAY item `p` with a sign leaves it negative, as -000 (measured with the client
    /// of Oracle Database Free 23.26.4, design/probes/procobol-sqlca/oci-9.txt and oci-13.txt; a DECIMAL gets 0C).
    fn keep_sign(&mut self, p: &M::Place, check: Option<&str>) -> Done<()> {
        let Kind::Number(k) = self.m.kind(p).clone() else { return Ok(()) };
        if !matches!(k.repr, Repr::Zoned(_)) {
            return Ok(());
        }
        if check.is_none() && self.number(p)?.is_zero() {
            let bytes = self.m.bytes_mut(p)?;
            let separate = matches!(k.repr, Repr::Zoned(SignPlace::Leading | SignPlace::Trailing));
            let zeros = vec![charset::local(b'0'); bytes.len() - usize::from(separate)];
            k.put(bytes, Decimal::new(-1, k.scale), false, false);
            k.put_characters(bytes, &zeros)?;
        }
        Ok(())
    }

    /// Pro*COBOL: a number below 0 for the DISPLAY item `p` without a sign ends the statement with ORA-24355 ([`Executing::too_large_for`]);
    /// where that is not done yet, it is refused.
    fn needs_a_sign(&self, name: &str, p: &M::Place) -> Done<()> {
        match self.m.kind(p) {
            Kind::Number(k) if matches!(k.repr, Repr::Zoned(_)) && !k.signed => wrong(format!(
                "not supported: a number below 0 into {name}, which has no sign: Oracle ends the statement with ORA-24355, \"attempt to store a \
                 negative number in an Unsigned Display type\", which is done here for a query only; declare it with a sign"
            )),
            _ => Ok(()),
        }
    }

    /// Pro*COBOL: what a NULL with an indicator does to the host variable `h`: a VARCHAR2 is filled with blanks, "If a NULL is returned,
    /// Oracle9i fills the host variable with blanks" (Pro*COBOL Programmer's Guide 10.2, 4-8); a CHARF keeps what it has (4-4). A PIC X, and
    /// one of VAR IS CHAR, is the one or the other by PICX (4-4).
    fn null_into(&mut self, h: &Host<M::Place>) -> Done<()> {
        let HostValue::Item(p) = &h.value else { return Ok(()) };
        let is_text = matches!(self.m.kind(p), Kind::Text | Kind::RightText);
        let fills = match h.external.as_ref().map(|e| e.kind) {
            None | Some(ExternalType::Char) => !self.keeps_blanks,
            Some(ExternalType::Varchar2) => true,
            Some(_) => false,
        };
        if self.oracle && is_text && fills && h.handle.is_none() {
            self.m.bytes_mut(p)?.fill(charset::local(b' '));
        }
        Ok(())
    }

    /// [`Executing::set_host`]; `check`: see [`Executing::give_as`].
    fn put_host(&mut self, h: &Host<M::Place>, value: &Value, check: Option<&str>) -> Done<()> {
        if let (Some(form), HostValue::Item(p)) = (h.form.filter(|f| f.kind.is_record()), &h.value) {
            return self.set_record(h, p, form, value);
        }
        // The length fields have a length, not the number of `check`.
        let length_check = |n: usize| check.map(|_| n.to_string());
        let is_negative = match value {
            Value::Number(n) => n.is_negative(),
            Value::Long(n) => n.cut.is_negative(),
            _ => false,
        };
        let number = self.host_number(h, value)?;
        let value = number.as_ref().unwrap_or(value);
        if let Value::Text(t) = value {
            let place = match &h.value {
                HostValue::Item(p) => p,
                HostValue::Varying { text, .. } => text,
            };
            // A PIC N host variable holds the characters, which the database gives it in the
            // national character set (14.8.5): no bytes of NLS_LANG have to be known for it.
            if self.m.kind(place).is_national() && h.external.is_none() {
                self.national_charset(t.is_ascii(), &h.name)?;
            } else {
                self.fetched_text(t, &h.name)?;
                if self.m.kind(place).is_national() {
                    self.national_charset(t.is_ascii(), &h.name)?;
                }
            }
        }
        match &h.value {
            HostValue::Item(p) => {
                if let Some(e) = &h.external {
                    let keeps_sign = is_negative && is_number_type(e.kind);
                    if keeps_sign {
                        self.needs_a_sign(&h.name, p)?;
                    }
                    self.set_external_host(&h.name, p, e, value, check)?;
                    if keeps_sign {
                        self.keep_sign(p, check)?;
                    }
                    Ok(())
                } else if let (true, true, Kind::Number(_)) = (is_negative, self.oracle, self.m.kind(p)) {
                    self.needs_a_sign(&h.name, p)?;
                    self.give_as(h.name.clone(), p, value, false, check)?;
                    self.keep_sign(p, check)
                } else {
                    let is_text = matches!(self.m.kind(p), Kind::Text | Kind::RightText);
                    if matches!(value, Value::Bytes(_)) && self.refuses_bytes && is_text && !h.binary {
                        let why = "as without PICXBINARY its page (GUID-4C913416) does not tell what a PIC X host variable gets from a binary column";
                        let place = format!("not supported: bytes of the description of the input for {}, which is not SQL TYPE IS BINARY, {why}", h.name);
                        return wrong(refused_at(self.decide("USQ033"), place));
                    }
                    self.give_as(h.name.clone(), p, value, false, check)
                }
            }
            HostValue::Varying { length, text } => {
                // A group of EXEC SQL VAR ... IS VARRAW or LONG VARRAW, a length item and the data
                // (Pro*COBOL Programmer's Guide 10.2, 4-6, 4-8; 23, 4.1.2.22), gets the bytes of a
                // RAW with no conversion (Table 4-9 on 4-31), or those of a text as they are (4-7),
                // and their number in its length item; the rest of the data is the point USQ078, as
                // with a PIC X(n) of VARRAW (`set_external_host`).
                if let Some(e) = h.external.as_ref().filter(|e| e.kind.is_raw()) {
                    let data = match value {
                        Value::Bytes(b) => b.clone(),
                        Value::Text(t) => t.as_bytes().to_vec(),
                        Value::Chars(c) => c.0.clone(),
                        Value::Number(_) | Value::Long(_) => return wrong(format!("in the description of the input, {} needs a text", h.name)),
                    };
                    let cap = self.m.size(text)?;
                    if data.len() > cap {
                        return wrong(format!("{:?} is too long for {}, which has {cap} bytes of {}", String::from_utf8_lossy(&data), h.name, e.kind.name()));
                    }
                    if check.is_none() {
                        self.varraw_rest(&h.name, text, 0, cap, data.len(), e)?;
                        self.m.bytes_mut_part(text, 0, data.len())?.copy_from_slice(&data);
                    }
                    return self.give_as(length_field_of(&h.name), length, &Value::Number(Decimal::new(data.len() as i128, 0)), false, length_check(data.len()).as_deref());
                }
                // SQL TYPE IS VARBINARY(n) and LONG-VARBINARY(n) of OpenESQL get the bytes as they are, "OpenESQL does not perform data
                // conversion", and the rest of the data "is padded with null (x"00") bytes" (Variable-length Binary Strings,
                // tvg1742952540748 of Visual COBOL 12.0, GUID-F8175EF7 of 11.0);
                // the length item their number, "the valid length" (可変長文字列, of the same form). A value longer than the
                // data is cut before, with SQLWARN1, where the database gives it (`fitted_cell`).
                // So does a group of two items at level 49 which gets a binary column: the pages have it among the forms for
                // VARBINARY (varbin-field3).
                if (h.binary || self.directives.is_some() && h.form.is_none() && matches!(value, Value::Bytes(_))) && h.external.is_none() {
                    let data = match value {
                        Value::Bytes(b) => b.clone(),
                        Value::Text(t) => self.host_bytes(t, &h.name)?,
                        Value::Chars(c) => c.0.clone(),
                        Value::Number(_) | Value::Long(_) => return wrong(format!("in the description of the input, {} needs bytes or a text", h.name)),
                    };
                    let cap = self.m.size(text)?;
                    if data.len() > cap {
                        return wrong(format!("the {} bytes for {} are more than the {cap} of its data", data.len(), h.name));
                    }
                    let mut filled = data.clone();
                    filled.resize(cap, 0);
                    if check.is_none() {
                        self.m.bytes_mut_part(text, 0, cap)?.copy_from_slice(&filled);
                    }
                    return self.give_as(self.m.name(length).to_string(), length, &Value::Number(Decimal::new(data.len() as i128, 0)), false, length_check(data.len()).as_deref());
                }
                let n = match value {
                    Value::Text(t) => self.host_bytes(t, &h.name)?.len(),
                    Value::Chars(c) => c.0.len(),
                    _ => return wrong(format!("in the description of the input, {} needs a text", h.name)),
                };
                self.give_as(h.name.clone(), text, value, false, check)?;
                self.give_as(length_field_of(&h.name), length, &Value::Number(Decimal::new(n as i128, 0)), false, length_check(n).as_deref())
            }
        }
    }

    /// Puts a value into a host variable which EXEC SQL VAR gave an external datatype
    /// (Pro*COBOL Programmer's Guide 10.2, 4-34 to 4-38).
    /// `check`: see [`Executing::give_as`].
    fn set_external_host(&mut self, name: &str, p: &M::Place, e: &External, value: &Value, check: Option<&str>) -> Done<()> {
        // A text of the database of a character type (`Value::Chars`) is its bytes; for NUMBER,
        // VARNUM and DATE, which have their own format, its characters.
        let received;
        let number = self.number_for(name, self.m.kind(p), Some(e), value)?;
        let value = number.as_ref().unwrap_or(value);
        let value = match value {
            Value::Chars(c) if matches!(e.kind, ExternalType::Number | ExternalType::Varnum | ExternalType::Date) => {
                received = Value::Text(self.chars_got(c, name)?);
                &received
            }
            _ => value,
        };
        let text_data = match value {
            Value::Text(t) if !e.kind.is_raw() => Some(self.host_bytes(t, name)?),
            Value::Text(t) => Some(t.as_bytes().to_vec()),
            Value::Chars(c) => Some(c.0.clone()),
            _ => None,
        };
        let data_of = |value: &Value| -> Done<Vec<u8>> {
            match value {
                Value::Text(_) | Value::Chars(_) => Ok(text_data.clone().unwrap_or_default()),
                Value::Bytes(b) => Ok(b.clone()),
                Value::Number(_) | Value::Long(_) => wrong(format!("in the description of the input, {name} needs a text, not a number")),
            }
        };
        if let Some(prefix) = e.kind.varying() {
            let size = self.m.size(p)?;
            if size < prefix {
                return wrong(format!("{name} has {size} bytes, but {} needs at least {} with its length field", e.kind.name(), prefix + 1));
            }
            let cap = size - prefix;
            let data = data_of(value)?;
            if data.len() > cap {
                return wrong(format!("{:?} is too long for {name}, which has {cap} bytes of {}", String::from_utf8_lossy(&data), e.kind.name()));
            }
            if check.is_some() {
                return Ok(());
            }
            // VARRAW and LONG VARRAW: the rest of the data after the bytes it got is the point USQ078.
            if e.kind.is_raw() {
                self.varraw_rest(name, p, prefix, cap, data.len(), e)?;
                let bytes = self.m.bytes_mut_part(p, 0, prefix + data.len())?;
                write_prefix(data.len() as i64, &mut bytes[..prefix], e.little_prefix);
                bytes[prefix..].copy_from_slice(&data);
                return Ok(());
            }
            let fill = b' ';
            let bytes = self.m.bytes_mut(p)?;
            write_prefix(data.len() as i64, &mut bytes[..prefix], e.little_prefix);
            bytes[prefix..prefix + data.len()].copy_from_slice(&data);
            bytes[prefix + data.len()..].fill(fill);
            return Ok(());
        }
        if matches!(e.kind, ExternalType::String | ExternalType::CharZ) {
            let size = self.m.size(p)?;
            if size == 0 {
                return wrong(format!("{name} has no byte for the LOW-VALUE which {} adds", e.kind.name()));
            }
            let cap = size - 1;
            let data = data_of(value)?;
            if data.len() > cap {
                return wrong(format!("{:?} is too long for {name}, which has {cap} bytes and one for LOW-VALUE", String::from_utf8_lossy(&data)));
            }
            if check.is_some() {
                return Ok(());
            }
            let bytes = self.m.bytes_mut(p)?;
            // "A NULL terminator is placed after the last character returned" (Oracle Call Interface Programmer's Guide 19, STRING), and the
            // rest stays as it was (design/probes/procobol-sqlca/oci-10.txt).
            bytes[..data.len()].copy_from_slice(&data);
            bytes[data.len()] = 0;
            return Ok(());
        }
        // NUMBER and VARNUM get only the bytes of the number, with its length before it for
        // VARNUM, and the rest is left as it was (Pro*COBOL Programmer's Guide 8.0.5, 4-13,
        // 4-19); DATE gets 7 bytes (10.2, 4-4). Bytes of the description are put as they are.
        if matches!(e.kind, ExternalType::Number | ExternalType::Varnum | ExternalType::Date) && !matches!(value, Value::Bytes(_)) {
            let internal = match (e.kind, value) {
                (ExternalType::Date, Value::Text(t)) => oracle_date_bytes(t).map(|d| d.to_vec()),
                (ExternalType::Date, _) => Err("a DATE needs a text, YYYY-MM-DD or YYYY-MM-DD HH:MI:SS".to_string()),
                (_, Value::Number(n)) => oracle_number_bytes(*n),
                (_, Value::Text(t)) => Decimal::parse(t.trim()).ok_or_else(|| format!("{t:?} is not a number")).and_then(oracle_number_bytes),
                (_, Value::Bytes(_) | Value::Chars(_) | Value::Long(_)) => unreachable!("is not bytes, a text of the database is its characters here, and `number_for` refused a long number"),
            };
            let mut data = match internal {
                Ok(d) => d,
                Err(why) => return wrong(format!("{name}: {why}")),
            };
            if e.kind == ExternalType::Varnum {
                data.insert(0, data.len() as u8);
            }
            let size = self.m.size(p)?;
            if data.len() > size {
                return wrong(format!("{name} has {size} bytes, but the {} needs {}", e.kind.name(), data.len()));
            }
            if e.kind == ExternalType::Date && size != 7 {
                return wrong(format!("{name} has {size} bytes, but a DATE has 7"));
            }
            if check.is_none() {
                self.m.bytes_mut_part(p, 0, data.len())?.copy_from_slice(&data);
            }
            return Ok(());
        }
        if e.kind.is_text() || e.kind.is_raw() || matches!(e.kind, ExternalType::Date | ExternalType::Number | ExternalType::Rowid | ExternalType::Varnum) {

            let size = self.m.size(p)?;
            match value {
                Value::Bytes(b) => {
                    // Fewer bytes than a fixed RAW or LONG RAW holds: no page tells what the rest of it
                    // gets (Pro*COBOL Programmer's Guide 10.2, 4-6, Table 4-9 on 4-31, 4-18, 4-19),
                    // more than it holds are cut before (`fitted_bytes`).
                    if b.len() < size && e.kind.is_raw() {
                        return self.raw_shorter(name, b.len(), size, e);
                    }
                    if b.len() != size {
                        return wrong(format!("{name} has {size} bytes, not {}", b.len()));
                    }
                    if check.is_none() {
                        self.m.bytes_mut(p)?.copy_from_slice(b);
                    }
                }
                Value::Text(_) | Value::Chars(_) => {
                    let data = text_data.as_deref().unwrap_or_default();
                    if data.len() > size {
                        let t = match value {
                            Value::Chars(c) => self.shown(c),
                            Value::Text(t) => t.clone(),
                            _ => unreachable!("a text"),
                        };
                        return wrong(format!("{t:?} is too long for {name}, which has {size} bytes"));
                    }
                    // A text or a column of characters of fewer bytes than a fixed RAW or LONG RAW: USQ070 too.
                    if data.len() < size && e.kind.is_raw() {
                        return self.raw_shorter(name, data.len(), size, e);
                    }
                    if check.is_some() {
                        return Ok(());
                    }
                    let fill = if e.kind.is_raw() { 0 } else { b' ' };
                    let bytes = self.m.bytes_mut(p)?;
                    bytes.fill(fill);
                    bytes[..data.len()].copy_from_slice(data);
                }
                Value::Number(_) | Value::Long(_) => return wrong(format!("{name} needs a text, not a number")),
            }
            return Ok(());
        }
        if let (Some(scale), Value::Number(n)) = (e.scale, value) {
            if let Some(rounded) = decimal_at_scale(*n, scale as i32) {
                return self.give_as(name.to_string(), p, &Value::Number(rounded), e.kind == ExternalType::Unsigned, check);
            }
        }
        self.give_as(name.to_string(), p, value, e.kind == ExternalType::Unsigned, check)
    }

    /// The point USQ070: `n` bytes, of a RAW or of characters, for the fixed RAW or LONG RAW host
    /// variable `name` of `size` bytes, whose rest no page tells (Pro*COBOL Programmer's Guide 10.2,
    /// 4-6, Table 4-9 on 4-31, 4-18, 4-19). Refused before the host variable gets anything.
    fn raw_shorter(&self, name: &str, n: usize, size: usize, e: &External) -> Done<()> {
        let place = format!(
            "not supported: {n} bytes for {name}, which has {size} bytes of {}, as the Pro*COBOL Programmer's Guide (10.2, 4-6, \
             Table 4-9 on 4-31, 4-18, 4-19) does not tell what the rest of it gets",
            e.kind.name()
        );
        wrong(refused_at(self.decide("USQ070"), place))
    }

    /// The point USQ078: a VARRAW or LONG VARRAW host variable `name` (`p` the place of its data at
    /// `offset`, which has `cap` bytes) got `n` bytes, and no page tells what the rest of its data
    /// gets (Pro*COBOL Programmer's Guide 10.2, 4-8, 4-18, 4-19; 23, 4.1.2.22, 4.6.4.2): it is not
    /// known, so a program which uses it ends there; a compiled program, which keeps no such marks,
    /// is refused here, before the host variable gets anything.
    fn varraw_rest(&mut self, name: &str, p: &M::Place, offset: usize, cap: usize, n: usize, e: &External) -> Done<()> {
        if n >= cap {
            return Ok(());
        }
        let place = format!(
            "the {} bytes of the data of {name} after the {n} which its {} got, as the Pro*COBOL Programmer's Guide (10.2, 4-8, \
             4-18, 4-19; 23, 4.1.2.22, 4.6.4.2) does not tell what they get",
            cap - n,
            e.kind.name()
        );
        let why = refused_at(self.decide("USQ078"), place);
        self.m.not_known_part(p, offset + n, cap - n, &why)
    }

    /// What a stored procedure sets. `false` if a NULL ends it with ORA-01405, see
    /// [`Executing::give_back`].
    fn set_by_call(&mut self, s: &Sql<M::Place>, a: &Answer) -> Done<bool> {
        // A CALL of OpenESQL with tables is for each of their rows, so its answer can set the elements
        // of those rows, as "NAMES(2)" (ストアド プロシージャおよび結果セットの操作, BKDBDBESQLS017 of
        // Visual COBOL 11.0). A block of PL/SQL of Pro*COBOL binds host tables to PL/SQL tables,
        // also OUT and IN OUT (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-12, sample 9 on 6-18),
        // so its answer sets their elements too.
        let open_esql = s.open_esql.is_some();
        let rows = match (&s.open_esql, &s.rows) {
            (Some(_), Some(_)) => Some(self.row_count(s, None)?),
            (None, Some(_)) if s.oracle.is_some() => Some(self.row_count(s, None)?),
            _ => None,
        };
        // Those of a database through ODBC, by their places.
        let mut given: Vec<_> = a.back.iter().map(|(i, k, value)| (k.map_or_else(|| s.uses[*i].clone(), |k| s.uses[*i].occurrence(k)), value.clone())).collect();
        let mut elements = Vec::new();
        for (item, value) in &a.sets {
            let is_it = |h: &&Host<M::Place>| h.name.trim_start_matches(':').eq_ignore_ascii_case(item.text.trim_start_matches(':'));
            let element = |h: &&Host<M::Place>| h.occurs.is_some() && h.name.trim_start_matches(':').eq_ignore_ascii_case(&item.name) && item.groups.is_empty();
            if let (Some(n), [i], Some(at)) = (rows, &item.subscripts[..], s.uses.iter().position(|h| element(&h))) {
                if *i == 0 || *i > n {
                    let what = if open_esql { format!("as the CALL is for the rows 1 to {n}") } else { format!("as {n} elements of the host table are passed to the block (Pro*COBOL Programmer's Guide 10.2, 6-11, 6-12)") };
                    return wrong(format!("this cannot set {}, {what}: {}", item.text, short(&s.text)));
                }
                elements.push((at, *i));
                given.push((s.uses[at].occurrence(*i), value.clone()));
                continue;
            }
            let Some(h) = s.uses.iter().find(is_it) else {
                return wrong(format!("this cannot set {}, as it is not one of its host variables: {}", item.text, short(&s.text)));
            };
            if h.occurs.is_some() {
                let why = "an answer sets the elements of a host table of a block, as \"NAMES(1)\" (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-12), not the table itself";
                return wrong(format!("not supported: an answer which sets the host table {}, as {why}: {}", item.text, short(&s.text)));
            }
            given.push((h.clone(), value.clone()));
        }
        if s.oracle.is_some() {
            given.extend(Self::elements_before(s, &elements, |at| only_given(s.sent(), &s.uses[at].name)));
        }
        self.rounded_by_block(s.sent(), &mut given);
        let all = self.give_back(s, &given)?;
        self.undefined_by_block(s, a)?;
        Ok(all)
    }

    /// The elements of host tables which come back NULL with those which an answer of a block of PL/SQL sets
    /// (`set`: the host variable of `s.uses` and its element, from 1): where the block only gives the elements of a
    /// table values (`only_given`), Oracle takes the table for OUT, and gives NULL for each element before the last
    /// which gets one, and leaves those after it (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13; measured on
    /// Oracle Database Free 23.26.4, T0656). Where only the parameter of a call would tell, the answer does:
    /// it has NULL for them, or nothing.
    fn elements_before(s: &Sql<M::Place>, set: &[(usize, u64)], only_given: impl Fn(usize) -> bool) -> Vec<(Host<M::Place>, Option<Value>)> {
        let mut nulls = Vec::new();
        for (at, h) in s.uses.iter().enumerate() {
            let of: std::collections::BTreeSet<u64> = set.iter().filter(|(k, _)| *k == at).map(|(_, i)| *i).collect();
            let Some(&last) = of.last() else { continue };
            if only_given(at) {
                nulls.extend((1..last).filter(|i| !of.contains(i)).map(|i| (h.occurrence(i), None)));
            }
        }
        nulls
    }

    /// What a block of PL/SQL of dynamic SQL gives back through USING: a name is that of a
    /// host variable of USING, or the placeholder of the text which it stands for. `false` as
    /// with [`Executing::set_by_call`].
    fn set_by_dynamic_call(&mut self, s: &Sql<M::Place>, text: &str, a: &Answer) -> Done<bool> {
        let (inputs, _, _) = binds(text);
        // A block with host tables, of ARRAYLEN ... EXECUTE (Pro*COBOL Programmer's Guide 10.2,
        // 6-13): its answer sets the elements of the host tables.
        let rows = match &s.rows {
            Some(_) if s.oracle.is_some() => Some(self.row_count(s, None)?),
            _ => None,
        };
        let mut given = Vec::new();
        let mut elements = Vec::new();
        for (item, value) in &a.sets {
            let element = |h: &&Host<M::Place>| h.occurs.is_some() && h.name.trim_start_matches(':').eq_ignore_ascii_case(&item.name) && item.groups.is_empty();
            if let (Some(n), [i], Some(at)) = (rows, &item.subscripts[..], s.uses.iter().position(|h| element(&h))) {
                if *i == 0 || *i > n {
                    return wrong(format!("this cannot set {}, as {n} elements of the host table are passed to the block (Pro*COBOL Programmer's Guide 10.2, 6-11, 6-13): {}", item.text, short(&s.text)));
                }
                elements.push((at, *i));
                given.push((s.uses[at].occurrence(*i), value.clone()));
                continue;
            }
            let wanted = item.text.trim_start_matches(':');
            let by_name = s.uses.iter().find(|h| h.name.trim_start_matches(':').eq_ignore_ascii_case(wanted));
            let by_placeholder = || {
                let at = inputs.iter().position(|n| n.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(wanted)))?;
                s.uses.get(at)
            };
            let Some(h) = by_name.or_else(by_placeholder) else {
                return wrong(format!("this cannot set {}, as it is not one of its host variables: {}", item.text, short(&s.text)));
            };
            if h.occurs.is_some() {
                let why = "an answer sets the elements of a host table of a block, as \"INTTAB(1)\" (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13), not the table itself";
                return wrong(format!("not supported: an answer which sets the host table {}, as {why}: {}", item.text, short(&s.text)));
            }
            given.push((h.clone(), value.clone()));
        }
        // The bind variables of the block, one for each appearance, are the host variables of USING in their order (9-22).
        let names = database::bound_dynamic(text).map(|(_, n)| n).unwrap_or_default();
        given.extend(Self::elements_before(s, &elements, |at| names.get(at).is_some_and(|n| only_given(text, n))));
        self.rounded_by_block(text, &mut given);
        let all = self.give_back(s, &given)?;
        self.undefined_by_block(s, a)?;
        Ok(all)
    }

    /// The host variables whose value the pages call undefined after a block of the interpreter of PL/SQL ([`Answer::undefined`], UPL002)
    /// are not known: a program ends where it looks at one.
    fn undefined_by_block(&mut self, s: &Sql<M::Place>, a: &Answer) -> Done<()> {
        for h in s.uses.iter().filter(|h| a.undefined.contains(&h.name)) {
            let what = format!("what the block of PL/SQL left in {}, as {}", h.name, cobaltite_plsql::UNDEFINED_INTO);
            let why = refused_at(self.decide("UPL002"), what);
            if !self.m.follows_not_known() {
                return wrong(format!("not supported in a compiled program: {why}"));
            }
            let all = match h.occurs {
                Some(n) => (1..=n).map(|i| h.occurrence(i)).collect(),
                None => vec![h.clone()],
            };
            for h in &all {
                match &h.value {
                    HostValue::Item(p) => self.m.mark_not_known(p, &why)?,
                    HostValue::Varying { length, text } => {
                        self.m.mark_not_known(length, &why)?;
                        self.m.mark_not_known(text, &why)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Pro*COBOL: the numbers which a block of PL/SQL, `text`, gives to host variables of DECIMAL or DISPLAY, rounded at their scale. In
    /// the block such a host variable is a NUMBER(p,s), whose scale "determines where rounding occurs" (PL/SQL User's Guide 10.2, 3-3),
    /// so the value is rounded before it is converted, which cuts (Pro*COBOL Programmer's Guide 10.2, 4-5). An INTEGER has no scale
    /// and is cut, and CALL is no block: it cuts as a query does. All measured with the client of Oracle Database Free 23.26.4
    /// (design/probes/procobol-sqlca/oci-11.txt).
    fn rounded_by_block(&self, text: &str, given: &mut [(Host<M::Place>, Option<Value>)]) {
        if !self.oracle || is_call(text) {
            return;
        }
        for (h, value) in given {
            let HostValue::Item(p) = &h.value else { continue };
            let Kind::Number(k) = self.m.kind(p) else { continue };
            // An item of VAR with a scale is rounded there (`set_external_host`), one of characters has all digits.
            if is_little(k).is_some() || h.external.as_ref().is_some_and(|e| e.scale.is_some() || !is_number_type(e.kind)) {
                continue;
            }
            let n = match value {
                Some(Value::Number(n)) => *n,
                // The digit which decides is among the first 38: an item has at most 38 digits, and this one more decimals than it.
                Some(Value::Long(n)) => n.cut,
                _ => continue,
            };
            if k.scale >= 0 && n.scale > k.scale {
                if let Some(rounded) = decimal_at_scale(n, k.scale) {
                    *value = Some(Value::Number(rounded));
                }
            }
        }
    }

    /// Puts what a CALL or a block of PL/SQL gives back into its host variables, and 0 into their
    /// indicators. A longer text than the host variable is cut: "PL/SQL does not raise an exception when a truncated string value is
    /// assigned to a host variable. However, if you use an indicator variable, PL/SQL sets it to the original length of the string"
    /// (Pro*COBOL Programmer's Guide 26, 6.1.3.2; the same in 8.0.3 to 23, in the Precompilers 1.8, chapter 5, and in the PL/SQL User's Guide
    /// 2.3, chapter 9). None tells whether SQLWARN1 and SQLSTATE 01004 tell it then, as they do for a column, so that these are not known
    /// ([`Session::cut_by_block`]). A locator of a LOB, or a ROWID, as `put_handle_value` does (13-7). A NULL
    /// leaves the host variable and sets its indicator to -1 (Pro*COBOL Programmer's Guide 10.2,
    /// 6-2). Without an indicator it is ORA-01405 whatever UNSAFE_NULL is (14-30): `false`, and
    /// the host variables which get NULL are left, as with FETCH. The manual does not tell what
    /// the others get then, so none is set, and they are not known.
    fn give_back(&mut self, s: &Sql<M::Place>, given: &[(Host<M::Place>, Option<Value>)]) -> Done<bool> {
        // Through ODBC the NULL is the database's, for a host variable with an indicator (`given_back`).
        if given.iter().any(|(_, v)| v.is_none()) && s.oracle.is_none() && self.session.odbc.is_none() {
            return wrong(format!("not supported: {{ null = true }} in `sets`, which is for Pro*COBOL (Pro*COBOL Programmer's Guide 10.2, 6-2): {}", short(&s.text)));
        }
        if given.iter().any(|(h, v)| v.is_none() && h.indicator.is_none()) {
            let why = "what the other host variables of a block get when a NULL for one without an indicator ends it with ORA-01405, which the manual does not tell (Pro*COBOL Programmer's Guide 10.2, 14-30)";
            let why = &refused_at(self.decide("USQ034"), why.to_string());
            for (h, _) in given.iter().filter(|(_, v)| v.is_some()) {
                self.host_not_known(h, why)?;
            }
            return Ok(false);
        }
        // What is refused is refused before any of them gets a value, and with the length fields as they were before the
        // statement, also where one host variable is given twice (`Executing::short_length_field`).
        let mut cuts = Vec::with_capacity(given.len());
        for (h, value) in given {
            cuts.push(match value {
                Some(value) if s.oracle.is_some() && h.handle.is_none() => {
                    let given = shown_number(value);
                    let value = self.as_received(h, value)?;
                    let cut = self.fitted(s, h, &value, false, true)?;
                    if let Some((_, length)) = &cut {
                        self.cut_indicated(h, *length, true)?;
                    }
                    self.put_host(h, cut.as_ref().map_or(&value, |(cut, _)| cut), Some(&given))?;
                    cut
                }
                _ => None,
            });
        }
        for ((h, value), cut) in given.iter().zip(cuts) {
            let Some(value) = value else {
                if self.put_handle_value(s, h, &Cell::Null)? {
                    continue;
                }
                self.null_into(h)?;
                let i = h.indicator.as_ref().expect("a NULL without an indicator is ORA-01405");
                self.set_place(i, &Value::Number(Decimal::new(-1, 0)))?;
                continue;
            };
            if self.put_handle_value(s, h, &Cell::Value(value.clone()))? {
                continue;
            }
            if let Some((cut, length)) = cut {
                self.cut_indicated(h, length, false)?;
                self.set_host(h, &cut)?;
                self.session.cut_by_block = Some(format!(
                    "a block or CALL which gave {} a longer text than it holds: the Pro*COBOL Programmer's Guide (26, 6.1.3.2 and 6.5.2; 8.0.5, \
                     10.2, 12.2, 19) tells that it is cut with no exception and that the indicator gets its length, but not whether SQLWARN and \
                     SQLSTATE 01004 tell it: {}",
                    h.name,
                    short(&s.text)
                ));
                continue;
            }
            let value = &self.as_received(h, value)?;
            self.set_host(h, value)?;
            if let Some(i) = &h.indicator {
                self.set_place(i, &Value::Number(Decimal::new(0, 0)))?;
            }
        }
        Ok(true)
    }

    // -- the communications area ---------------------------------------------

    /// ERRORMAP of OpenESQL: when SQLCODE is not 0 or SQLSTATE not 00000, the first record of the map which is
    /// for them and the message replaces them, and the message as the record tells (SQL エラー マッピング,
    /// GUID-7736738D of Visual COBOL 11.0).
    fn map_errors(&self, s: &Sql<M::Place>, ending: &mut Ending) -> Done<()> {
        let Some(name) = &s.error_map else { return Ok(()) };
        let Some(records) = self.description.error_maps.get(name) else {
            return wrong(format!("the description of the input has no error map {name}, which ERRORMAP names, in `error-maps`"));
        };
        let state = match &ending.state {
            Some(state) => Some(state.clone()),
            None if ending.code == 0 => Some("00000".to_string()),
            None if ending.code == not_found(self.description, s) => Some("02000".to_string()),
            None => None,
        };
        if ending.code == 0 && state.as_deref() == Some("00000") {
            return Ok(());
        }
        if let Some(r) = records.iter().find(|r| r.is_for(ending.code, state.as_deref(), ending.message.as_deref())) {
            ending.code = r.new_code;
            ending.state = Some(r.new_state.clone());
            match &r.message {
                MapMessage::Kept => {}
                MapMessage::Cleared => (ending.message, ending.message_not_known) = (Some(String::new()), None),
                MapMessage::Text(text) => (ending.message, ending.message_not_known) = (Some(text.clone()), None),
            }
        }
        Ok(())
    }

    /// Pro*COBOL: SQLERRD(3) after a statement which ended well and does not tell it otherwise.
    /// "The rows-processed count is zeroed after an OPEN statement" (Pro*COBOL Programmer's Guide
    /// 10.2, 8-9; 23, 8-9; the same in 8.0.5, and in the Programmer's Guide to the Oracle
    /// Precompilers 1.8, chapters 4 and 8). After a block of PL/SQL "the rows-processed count,
    /// SQLERRD(3), is set to 1, not the actual number of rows fetched" (10.2, 8-9; 23, 8-11); the
    /// guides tell it for a block which fetches several rows, and 1 for every block is a reading.
    /// CONNECT, COMMIT, ROLLBACK, SAVEPOINT, PREPARE and CLOSE: a reading which the manuals do not
    /// tell (Pro*COBOL 8.0.5, 9.2, 10.2, 12.2 and 23, Pro*C/C++ 11.2, Precompilers 1.8 were
    /// checked): they process no rows, and SQLERRD(3) has "the number of rows processed by the most
    /// recently executed SQL statement" (10.2, 8-9), so 0; a definition statement, LOCK TABLE and SET
    /// TRANSACTION likewise. Two points of behaviour no manual settles, whose level says what it has:
    /// - after a statement which failed it is "undefined, with one exception. If the error occurred
    ///   during a table operation, processing stops at the row that caused the error, so SQLERRD(3)
    ///   gives the number of rows processed successfully" (8-9): USQ118. The rows of a table operation
    ///   come with its error; an answer has to have them, in `row-count` or as `rows`. A block is none,
    ///   nor is a statement with host tables of which the database has no row, as FETCH of a closed cursor;
    /// - after CALL, CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN, which process rows of
    ///   which the guides do not say whether they count: USQ119.
    /// PREPARE of a data definition statement, which the database executes then (9-4), has what that statement has, and
    /// its EXECUTE, which executes nothing, 0.
    /// After CREATE TABLE ... AS SELECT it has the rows processed: that they were "not updated in
    /// sqlca.sqlerrd" for such a text in a host variable is a defect corrected in 8.1.5 (bug 414298,
    /// README of Pro*COBOL 10.1 and 11.1); that a static statement does the same is a reading. `row-count` of
    /// an answer gives them; the library of the database does not.
    fn oracle_count(&self, result: &Result2, s: &Sql<M::Place>) -> Done<Option<Rows>> {
        if s.oracle.is_none() || result.count.is_some() {
            return Ok(None);
        }
        let first = |t: &str| words(t).into_iter().next().unwrap_or_default();
        // PREPARE executes a data definition statement at the database (9-4): its rows are those of that statement.
        let executes = match (&s.action, &self.seen) {
            (SqlAction::Prepare { .. }, Some(seen)) => seen.dynamic.as_deref().filter(|t| self.parses_at_prepare(s, t) && defines_at_prepare(t)),
            (_, seen) => seen.as_ref().and_then(|seen| seen.executes.as_deref()),
        };
        let text = short(&s.text);
        if result.ending.code >= 0 && matches!(s.action, SqlAction::Call | SqlAction::Execute | SqlAction::Prepare { .. } | SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. }) {
            let executed = if matches!(s.action, SqlAction::Call | SqlAction::Execute) { Some(s.text.as_str()) } else { executes };
            if executed.is_some_and(creates_table_as_query) {
                return Ok(Some(match result.ending.rows {
                    Some(n) => Rows::Set(n as i128),
                    None => {
                        let from = match result.ending.from_database {
                            true => "the library of the database, which does not tell",
                            false => "the description of the input, which has no `row-count`,",
                        };
                        Rows::Unknown(format!("{from} the rows which a CREATE TABLE ... AS SELECT processed (README of Pro*COBOL 10.1 and 11.1, bug 414298), for {text}"))
                    }
                }));
            }
        }
        if result.ending.rows.is_some() {
            return Ok(result.ending.rows.filter(|_| result.ending.code < 0).map(|n| Rows::Set(n as i128)));
        }
        // What a prepared statement or EXECUTE IMMEDIATE executes, not `EXECUTE S USING ...`.
        let is_block = is_plsql_block(match &s.action {
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => executes.unwrap_or(&s.text),
            _ => &s.text,
        });
        if result.ending.code < 0 {
            let has_tables = s.rows.is_some() || s.uses.iter().chain(&s.into).any(|h| h.occurs.is_some());
            if has_tables && !is_block && !result.ending.from_database {
                return Ok(Some(Rows::Unknown(format!("the description of the input, which has no `row-count`, the rows before that of the error (Pro*COBOL Programmer's Guide 10.2, 7-6, 8-9), for {text}"))));
            }
            let place = format!(
                "not supported: the program looks at SQLERRD(3) after {text}, which failed with SQLCODE {}, after which the guide calls it \
                 undefined (Pro*COBOL Programmer's Guide 10.2, 8-9)",
                result.ending.code
            );
            return self.rows_at(self.decide("USQ118"), &place).map(Some);
        }
        let executed = match &s.action {
            SqlAction::Open { .. } | SqlAction::Close { .. } => return Ok(Some(Rows::Set(0))),
            SqlAction::Prepare { .. } => match executes {
                Some(t) => t,
                None => return Ok(Some(Rows::Set(0))),
            },
            // PREPARE executed it, so this executes nothing (`Executing::not_parsed`).
            SqlAction::ExecutePrepared { name } if executes.is_none() && self.session.defined.contains_key(&(self.program.source, name.clone())) => return Ok(Some(Rows::Set(0))),
            SqlAction::Call if is_block => return Ok(Some(Rows::Set(1))),
            SqlAction::Call | SqlAction::Execute => &s.text,
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => match executes {
                Some(t) if is_plsql_block(t) => return Ok(Some(Rows::Set(1))),
                Some(t) => t,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        if processes_rows_not_told(executed) {
            let place = format!(
                "not supported: the program looks at SQLERRD(3) after {text}, of which the guide does not say which rows count as \
                 processed (Pro*COBOL Programmer's Guide 10.2, 8-9)"
            );
            return self.rows_at(self.decide("USQ119"), &place).map(Some);
        }
        Ok(match first(executed).as_str() {
            "CONNECT" | "COMMIT" | "ROLLBACK" | "SAVEPOINT" | "CREATE" | "ALTER" | "DROP" | "TRUNCATE" | "GRANT" | "REVOKE" | "COMMENT" | "RENAME"
            | "ANALYZE" | "AUDIT" | "NOAUDIT" | "ASSOCIATE" | "DISASSOCIATE" | "FLASHBACK" | "PURGE" | "LOCK" | "SET" => Some(Rows::Set(0)),
            _ => None,
        })
    }

    /// SQLERRD(3) at a point whose accepted value is 0. The warning is counted only where the program looks at SQLERRD(3),
    /// or uses the SQLCA as a whole.
    fn rows_at(&self, decision: Result<Decision<'static>, String>, place: &str) -> Done<Rows> {
        let uses = self.program.uses;
        match decision {
            Err(defect) => wrong(format!("{place} ({defect})")),
            Ok(Decision::Refuse(r)) => Ok(Rows::Unknown(r.with(place))),
            Ok(_) if !uses.count && !uses.passes && !uses.whole => Ok(Rows::Set(0)),
            Ok(d) => Ok(match d.noted() {
                Ok(_) => Rows::Set(0),
                Err(r) => Rows::Unknown(r.with(place)),
            }),
        }
    }

    /// SQLERRD(5) of Pro*COBOL after the statement `s`, which ended with `ending`, if it is known: "If Oracle finds an
    /// error, an offset is stored in the SQLCA variable SQLERRD(5) ... The offset specifies the character position in the
    /// SQL statement at which the parse error begins. The first character occupies position zero", and "If your SQL
    /// statement does not cause a parse error, Oracle sets SQLERRD(5) to zero" (Pro*COBOL Programmer's Guide 19, 8.3.3.4
    /// "Parse Error Offset", p. 8-7 and 8-8). So 0 after a statement which Oracle parses and which ends without an
    /// error, `parse-offset` of an answer, and the offset of the database where it counts in the statement as the program
    /// has it (its text went as it is, in ASCII; or 0, where the text which went starts as the statement does).
    ///
    /// The guides leave open, the point USQ076. Refused, SQLERRD(5) is not known after the statement, and the program
    /// ends where it looks at it, also in a copy of the SQLCA as a whole (a compiled program, which cannot keep it apart,
    /// ends at the statement if it looks at SQLERRD(5) itself: `AreasUse::offset`). Accepted, the warning is
    /// counted only where the program looks at them, or uses the SQLCA as a whole:
    /// - the offset of the database in another text, as where host variables went as bind variables: the guide counts
    ///   in "the SQL statement", and the text which the precompiler gives Oracle is in no guide;
    /// - a statement which Oracle may not parse: "Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT"
    ///   (10.2, 8-20), and the others of the point USQ028 (CLOSE, DESCRIBE, ...);
    /// - an error for which the database gave no offset: one of SQLLIB, of host tables (whose offset is that of a row),
    ///   or of the interpreter of PL/SQL.
    ///
    /// `unguaranteed` takes the offset which the database gave, and 0 where it gave none.
    fn parse_offset(&self, ending: &Ending, s: &Sql<M::Place>) -> Done<Offset> {
        let uses = self.program.uses;
        let (reads, passes) = (uses.offset, uses.passes || uses.whole);
        let text = short(&s.text);
        let page = "Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7";
        let first = words(&s.text).into_iter().next().unwrap_or_default();
        let parses = matches!(
            s.action,
            SqlAction::Execute | SqlAction::Call | SqlAction::Prepare { .. } | SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } | SqlAction::Open { .. }
        ) && !matches!(first.as_str(), "CONNECT" | "COMMIT" | "ROLLBACK" | "REQUEST");
        let point = |place: String, value: u32| -> Done<Offset> {
            match self.decide("USQ076") {
                Err(defect) => wrong(format!("{place} ({defect})")),
                Ok(Decision::Refuse(r)) => Ok(Offset::Unknown(r.with(&place))),
                // Accepted where the program does not look at it: nothing to warn about.
                Ok(_) if !reads && !passes => Ok(Offset::Set(value)),
                Ok(d) => match d.noted() {
                    Ok(_) => Ok(Offset::Set(value)),
                    Err(r) => Ok(Offset::Unknown(r.with(&place))),
                },
            }
        };
        match (ending.offset, &ending.offset_in) {
            // `parse-offset` of an answer, in the statement itself.
            (Some(n), None) if ending.code >= 0 && n != 0 => {
                wrong(format!("the answer gives parse-offset {n}, but the statement ends without an error, after which SQLERRD(5) is 0 ({page}): {text}"))
            }
            (Some(n), None) => Ok(Offset::Set(n)),
            (Some(n), Some(sent)) => {
                let statement = self.parsed.as_deref().unwrap_or_default();
                if sent == statement && sent.is_ascii() || n == 0 && sent.chars().next() == statement.chars().next() {
                    return Ok(Offset::Set(n));
                }
                point(
                    format!(
                        "not supported: the program looks at SQLERRD(5) after {text}, which failed with a parse error at the offset {n} \
                         of the text which Cobaltite gave the database, {}, which is not the statement as the program has it, while the \
                         guide counts the offset in the SQL statement ({page}) and no guide tells the text which Pro*COBOL gives Oracle",
                        short(sent)
                    ),
                    n,
                )
            }
            (None, _) if !parses => point(
                format!(
                    "not supported: the program looks at SQLERRD(5) after {text}, of which the guide does not say whether Oracle parses \
                     it (\"Statements parsed by Pro*COBOL, such as CONNECT, FETCH, and COMMIT\", 10.2, 8-20), and so whether Oracle \
                     sets SQLERRD(5) ({page})"
                ),
                0,
            ),
            (None, _) if ending.code >= 0 => Ok(Offset::Set(0)),
            (None, _) if ending.from_database => point(
                format!(
                    "not supported: the program looks at SQLERRD(5) after {text}, which failed with an error for which the database gave \
                     no offset of a parse error (one of SQLLIB, of host tables or of the interpreter of PL/SQL), so that what Oracle \
                     stores there is not known ({page})"
                ),
                0,
            ),
            // An answer without `parse-offset`: a defect of the description where the program looks at SQLERRD(5).
            (None, _) => {
                let why = format!(
                    "the program uses SQLERRD(5), so the description of the input needs `parse-offset` for {text}, which ended with the SQLCODE {} ({page})",
                    ending.code
                );
                match reads {
                    true => wrong(why),
                    false => Ok(Offset::Unknown(why)),
                }
            }
        }
    }

    /// The point USQ115: which flags of SQLWARN after the statement `s` of Pro*COBOL are not known, each with why. Those which
    /// the release 8.0 has otherwise are put into `ending` or taken from it. Nothing where the point is accepted, with no flag.
    ///
    /// - UPDATE and DELETE without WHERE: 5-8, 9-10 and E-66 of the Programmer's Guide 10.2 (the same in those from 8.1.5 to 26) tell of a warning,
    ///   "SQLWARN(5)" or "the fifth component", which counted from 1 is SQLWARN4, while 8-9 says that SQLWARN4 "is no longer in use" and has
    ///   SQLWARN5 for CREATE only. The client of Oracle Database Free 23.26.4 gives no ORA-24348 for them. With the release 8.0 it is SQLWARN4
    ///   (8.0.5, 9-25). PREPARE is where the program checks it, and "EXECUTE resets the SQLWARN warning flags" (9-10).
    /// - INSERT, UPDATE, DELETE, MERGE and a CREATE which executes its query, with a group function: 8-9 has SQLWARN2 for NULLs which it left
    ///   out, but the client of Oracle gives ORA-24347 only with the rows of a query, so that whether there were some is not known.
    /// - A block which compiled an object with errors: 8-9 names static CREATE statements for SQLWARN5, and only SQLCODE and SQLERRM after a block.
    /// - SQLWARN2 and SQLWARN5 with the release 8.0: "not currently in use" (8.0.5, 9-20), and described as in the later guides (9-25).
    fn flags_in_doubt(&self, s: &Sql<M::Place>, ending: &mut Ending) -> Vec<FlagsInDoubt> {
        let mut out = Vec::new();
        let Some(o) = s.oracle.filter(|_| ending.code == 0) else { return out };
        let mut doubt = |flags: Vec<u8>, state: bool, text: String| {
            let uses = self.program.uses;
            match self.decide("USQ115") {
                Ok(Decision::Accept { notice, .. }) => {
                    if uses.warnings || state && uses.state {
                        cobaltite_rules::unspecified::note(&notice);
                    }
                }
                decision => out.push(FlagsInDoubt { flags, state, why: refused_at(decision, text) }),
            }
        };
        let is_8_0 = o.release < 801;
        let not_in_use: Vec<u8> = ending.warnings.iter().copied().filter(|n| is_8_0 && ending.from_database && matches!(n, 2 | 5)).collect();
        if !not_in_use.is_empty() {
            // The warning itself is one: Table 8-4 has its SQLSTATE.
            if not_in_use.contains(&2) && ending.state.is_none() {
                ending.state = Some("01003".into());
            }
            ending.warnings.retain(|n| !not_in_use.contains(n));
            doubt(not_in_use, false, format!("SQLWARN after a warning of the database with the release 8.0, whose guide says that SQLWARN2 and SQLWARN5 are not in use (8.0.5, 9-20) and what sets them (9-25): {}", short(&s.text)));
        }
        if self.block_compiled {
            doubt(vec![5], true, format!(
                "SQLWARN and SQLSTATE after a block which compiled an object with errors, as the Pro*COBOL Programmer's Guide 10.2 has SQLWARN5 for CREATE of a procedure, function, \
                 package or package body, and only SQLCODE and SQLERRM to rely on after a block (8-9): {}",
                short(&s.text)
            ));
        }
        let own = words(self.parsed.as_deref().unwrap_or(&s.text));
        let own = without_count(&own);
        let first = own.first().map_or("", |w| w.as_str());
        let (executes, prepares) = (matches!(s.action, SqlAction::Execute | SqlAction::ExecuteImmediate { .. }), matches!(s.action, SqlAction::Prepare { .. }));
        if (executes || prepares) && matches!(first, "UPDATE" | "DELETE") && !has_where(own) && !ending.warnings.contains(&4) {
            match is_8_0 {
                true => ending.warnings.push(4),
                false => doubt(vec![4, 5], false, format!(
                    "SQLWARN after {first} without WHERE, as the Pro*COBOL Programmer's Guide 10.2 tells of a warning in \"SQLWARN(5)\" (5-8, E-66), and that SQLWARN4 is no longer in \
                     use and SQLWARN5 is for CREATE (8-9): {}",
                    short(&s.text)
                )),
            }
        }
        let changes = matches!(first, "INSERT" | "UPDATE" | "DELETE" | "MERGE") || creates_with_rows(own);
        // PREPARE executes a data definition statement at the database, and EXECUTE after it nothing (9-4), as in `oracle_count`.
        let runs = executes || match &s.action {
            SqlAction::Prepare { .. } => self.seen.as_ref().and_then(|seen| seen.dynamic.as_deref()).is_some_and(|t| self.parses_at_prepare(s, t) && defines_at_prepare(t)),
            SqlAction::ExecutePrepared { name } => self.seen.as_ref().is_some_and(|seen| seen.executes.is_some()) || !self.session.defined.contains_key(&(self.program.source, name.clone())),
            _ => false,
        };
        if runs && changes && has_group_function(own) && !ending.warnings.contains(&2) {
            doubt(vec![2], false, format!(
                "SQLWARN after {first} with a group function, as SQLWARN2 is for NULLs which it left out (Pro*COBOL Programmer's Guide 10.2, 8-9), which the client of Oracle tells \
                 only of a query: {}",
                short(&s.text)
            ));
        }
        out
    }

    /// Tells the program how a statement ended. `what` is its text.
    fn tell(&mut self, result: &Result2, what: &[String], s: &Sql<M::Place>, doubts: Vec<FlagsInDoubt>) -> Done<()> {
        let ending = &result.ending;
        let area: &SqlArea<M::Place> = self.program.area;
        // Another program can look at it as well, as it is GLOBAL or passed on.
        let uses = self.program.uses;
        let is_not_found = ending.code == not_found(self.description, s);
        if let Some(p) = &area.code {
            self.set_place(p, &Value::Number(Decimal::new(ending.code as i128, 0)))?;
        }
        let cut_by_block = self.session.cut_by_block.clone().filter(|_| ending.code == 0);
        // WHENEVER SQLWARNING acts whatever they are where another flag is set.
        let is_warned = self.truncated || !ending.warnings.is_empty();
        self.session.flags_not_known = doubts.first().filter(|_| !is_warned).map(|d| d.why.clone());
        let state_in_doubt = doubts.iter().find(|d| d.state && ending.state.is_none()).map(|d| d.why.clone());
        let mut state_is_known = true;
        if let (Some(p), Some(why), None) = (&area.state, &cut_by_block, &ending.state) {
            self.sqlca_not_known(p, uses.state, why)?;
            state_is_known = false;
        } else if let (Some(p), Some(why)) = (&area.state, &state_in_doubt) {
            self.sqlca_not_known(p, uses.state, why)?;
            state_is_known = false;
        } else if let Some(p) = &area.state {
            let state = match &ending.state {
                Some(s) => Some(s.as_str()),
                // A warning when a text was cut (Pro*COBOL Programmer's Guide 10.2, 7-4), which is
                // "string data - right truncation" in its Table 8-4 on 8-23.
                None if ending.code == 0 && self.truncated && s.oracle.is_some() => Some("01004"),
                // "Null value eliminated in set function", of the same table.
                None if ending.code == 0 && s.oracle.is_some() && ending.warnings.contains(&2) => Some("01003"),
                // The class "warning" of the same table, for the others.
                None if ending.code == 0 && s.oracle.is_some() && !ending.warnings.is_empty() => Some("01000"),
                None if ending.code == 0 => Some("00000"),
                None if is_not_found => Some("02000"),
                None => None,
            };
            match state {
                Some(state) => self.set_place(p, &Value::Text(state.to_string()))?,
                // Of an error which the page of OpenESQL gives no SQLSTATE for the description cannot tell it.
                None if uses.state && !(ending.from_database && s.open_esql.is_some()) => {
                    let text = format!("the program uses SQLSTATE, so the description of the input needs `sqlstate` with the SQLCODE {} for {}", ending.code, short(&s.text));
                    return wrong(text);
                }
                None => {
                    let text = short(&s.text);
                    let why = match ending.from_database {
                        true => format!("SQLSTATE after {text}, which ended with SQLCODE {}, for which the pages of OpenESQL give no SQLSTATE (hqm1742952528237, ezh1742952515167 of Visual COBOL 12.0)", ending.code),
                        false => format!("the description of the input, which has no `sqlstate` with the SQLCODE {} for {text}", ending.code),
                    };
                    self.sqlca_not_known(p, uses.state, &why)?;
                    // The program's own with GEN-SQLCA, which has the same value.
                    if let Some(own) = &area.own_state {
                        self.sqlca_not_known(own, uses.state, &why)?;
                    }
                    state_is_known = false;
                }
            }
        }
        // [MF] With GEN-SQLCA the program's own SQLCODE and SQLSTATE get the values of those of the SQLCA after each
        // statement (BKDBDBESQLS015 of Visual COBOL 11.0, GUID-F3AFCCF2; Db2 12 SQL Reference SC27-8859-02, "SQL
        // standard language", p. 334-335): SQLCODE the number which the SQLCA got, SQLSTATE its five bytes, which
        // the lowering checks are five in both.
        if let Some(p) = &area.own_code {
            self.set_place(p, &Value::Number(Decimal::new(ending.code as i128, 0)))?;
        }
        // One which is not known was marked so above.
        if let (Some(from), Some(to), true) = (&area.state, &area.own_state, state_is_known) {
            let bytes = self.m.bytes(from)?.to_vec();
            let into = self.m.bytes_mut(to)?;
            if into.len() != bytes.len() {
                return wrong(format!("SQLSTATE of the program has {} bytes, not the {} of that of the SQLCA", into.len(), bytes.len()));
            }
            into.copy_from_slice(&bytes);
        }
        let changes_rows = what.first().is_some_and(|w| ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&w.as_str()));
        let oracle_count = self.oracle_count(result, s)?;
        if let (Some(p), Some(why)) = (&area.count, &ending.rows_not_known) {
            self.sqlca_not_known(p, uses.count, why)?;
        } else if let Some(p) = area.count.as_ref().filter(|_| too_many_for_tables(s, ending)) {
            let why = format!("SQLERRD(3) after SQL-02112 of SELECT INTO host tables, which the manuals do not tell: after an error it is \"undefined\", but for one \"during a table operation\" it has the rows processed before the row of the error, and they do not tell whether SQL-02112 is such an error, nor at which row (Pro*COBOL Programmer's Guide 23, 7-6, 8-9; Programmer's Guide to the Oracle Precompilers 1.8, chapter 8, \"SQLERRD\"): {}", short(&s.text));
            let why = refused_at(decide("USQ035", s), why);
            self.sqlca_not_known(p, uses.count, &why)?;
        } else if let (Some(p), Some(n)) = (&area.count, result.count) {
            let n = ending.rows.map_or(n as i128, |n| n as i128);
            self.set_place(p, &Value::Number(Decimal::new(n, 0)))?;
        } else if let (Some(p), Some(rows)) = (&area.count, oracle_count) {
            match rows {
                Rows::Set(n) => self.set_place(p, &Value::Number(Decimal::new(n, 0)))?,
                Rows::Unknown(why) => self.sqlca_not_known(p, uses.count, &why)?,
            }
        } else if let Some(p) = area.count.as_ref().filter(|_| changes_rows && !matches!(s.action, SqlAction::Open { .. })) {
            let count = ending.rows.or((ending.code < 0 || is_not_found).then_some(0));
            match count {
                Some(n) => self.set_place(p, &Value::Number(Decimal::new(n as i128, 0)))?,
                None if uses.count => {
                    let text = format!("the program uses SQLERRD, so the description of the input needs `row-count` for {}", short(&s.text));
                    return wrong(text);
                }
                None => {
                    let why = format!("the description of the input, which has no `row-count` for {}", short(&s.text));
                    self.sqlca_not_known(p, false, &why)?;
                }
            }
        }
        match &result.total {
            // The SQLCA of the SQL Reference of Db2 for z/OS says that each of SQLERRD(1) and
            // SQLERRD(2) contains the number, other documents that they are one doubleword.
            Some(Ok(_)) if uses.first => {
                let text = "the program looks at SQLERRD(1), and whether it has the rows of the result table or the high-order part of their number is not clear";
                return wrong(format!("{text}: {}", short(&s.text)));
            }
            Some(Ok(n)) => {
                if let Some(p) = &area.total {
                    self.set_place(p, &Value::Number(Decimal::new(*n as i128, 0)))?;
                }
            }
            Some(Err(why)) if uses.total => return wrong(format!("the program looks at SQLERRD(1) or SQLERRD(2), and {why}")),
            _ => {}
        }
        // SQLERRD(1), (2), (4) and (6) of Pro*COBOL, "reserved for future use" (Programmer's Guide 19 and 23, 8.3.4.5,
        // p. 8-9): a program looks at them only where the point USQ057 is accepted, with 0 in them.
        if uses.reserved {
            for p in &area.reserved {
                self.set_place(p, &Value::Number(Decimal::new(0, 0)))?;
            }
        }
        if let Some(p) = &area.offset {
            match self.parse_offset(ending, s)? {
                Offset::Set(n) => self.set_place(p, &Value::Number(Decimal::new(n as i128, 0)))?,
                Offset::Unknown(why) => self.sqlca_not_known(p, uses.offset, &why)?,
            }
        }
        if let (Some((length_place, text)), Some(why)) = (&area.message, &ending.message_not_known) {
            self.sqlca_not_known(length_place, uses.message, why)?;
            self.sqlca_not_known(text, uses.message, why)?;
        } else if let Some((length_place, text)) = &area.message {
            let message = ending.message.as_deref().unwrap_or_default();
            // Its size only: what is in it may not be known, and is replaced.
            let size = self.m.size(text)?;
            // SQLERRMC has the start of the message, and SQLERRML its length, in bytes of the
            // character set of the client, that of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33),
            // cut before a character: SQLERRMC "can store up to 70 characters", SQLERRML "holds the
            // length of the message text stored in SQLERRMC" (19, 8.3.4.4, 8-11).
            let name = self.m.name(text).to_string();
            if self.oracle {
                let bytes = message_start_in(self.description, message, ending.message_chars.as_ref(), size).map_err(Wrong::Text)?;
                let kind = self.m.kind(text).clone();
                give_text_bytes(&name, &kind, self.m.bytes_mut(text)?, &bytes, message)?;
                self.set_place(length_place, &Value::Number(Decimal::new(bytes.len() as i128, 0)))?;
            } else {
                let stored = prefix_bytes(message, size);
                self.set_place(text, &Value::Text(stored.to_string()))?;
                self.set_place(length_place, &Value::Number(Decimal::new(stored.len() as i128, 0)))?;
            }
        }
        // MFSQLMESSAGETEXT of OpenESQL gets the whole message whenever SQLCODE is not 0, and is left as it is
        // otherwise (BKDBDBESQLS015 of Visual COBOL 11.0).
        if let (Some(p), None, Some(why)) = (&area.long_message, &ending.message, &ending.message_not_known) {
            // A compiled program keeps no mark, and refuses it.
            self.sqlca_not_known(p, true, why)?;
        } else if let Some(p) = area.long_message.as_ref().filter(|_| ending.code != 0) {
            self.set_place(p, &Value::Text(ending.message.clone().unwrap_or_default()))?;
        }
        // SQLWARN0 and SQLWARN1 are 'W' when a text was cut, SQLWARN2 to SQLWARN5 as the answer or the
        // database says (`to_database::compiled`, `flags_of`), and SQLWARN0 with any of them (Pro*COBOL Programmer's Guide 10.2, 8-8, 8-9).
        if !ending.warnings.is_empty() && s.oracle.is_none() && s.open_esql.is_none() {
            return wrong(format!("`sqlwarn` in the description of the input is for Pro*COBOL and OpenESQL, whose flags it sets: {}", short(&s.text)));
        }
        // SQLWARN5 is a flag of Pro*COBOL (8-9); the SQLCA of OpenESQL has it among those which "are reserved" (iaf1742952518103 of
        // Enterprise Developer 12.0).
        if ending.warnings.contains(&5) && s.oracle.is_none() {
            return wrong(format!("`sqlwarn` in the description of the input has 5, which is for Pro*COBOL only: SQLWARN5 of OpenESQL is reserved (iaf1742952518103): {}", short(&s.text)));
        }
        if let (Some(p), Some(why)) = (&area.warnings, &cut_by_block) {
            self.sqlca_not_known(p, uses.warnings, why)?;
        } else if let Some(p) = &area.warnings {
            let size = self.m.size(p)?;
            let mut flags = vec![b' '; 8];
            if self.truncated {
                flags[1] = b'W';
            }
            for &n in &ending.warnings {
                flags[n as usize] = b'W';
            }
            if flags[1..].contains(&b'W') {
                flags[0] = b'W';
            }
            // An SQLCA may have fewer flags than these: those of a text cut are then left out.
            if let Some(&n) = ending.warnings.iter().find(|&&n| n as usize >= size) {
                return wrong(format!("the answer sets SQLWARN{n}, but the SQLWARN of the program has only {size} flags"));
            }
            let text = String::from_utf8(flags[..size.min(8)].to_vec()).expect("it is ASCII");
            self.set_place(p, &Value::Text(text.trim_end().to_string()))?;
            // Those in doubt, and SQLWARN0, which any of them would set.
            for (i, d) in doubts.iter().enumerate().filter(|_| uses.warnings || uses.whole || uses.passes) {
                // The first says why, as for WHENEVER SQLWARNING.
                let zero = (i == 0 && !is_warned).then_some(0u8);
                for n in d.flags.iter().copied().chain(zero).filter(|&n| (n as usize) < size && !ending.warnings.contains(&n)) {
                    if !self.m.follows_not_known() {
                        // No program reaches this, as in `area_not_known`.
                        return wrong(format!("internal error: the code of the program does not look for what is not known: {}", d.why));
                    }
                    self.m.mark_not_known_part(p, n as usize, 1, &d.why)?;
                }
            }
        }
        Ok(())
    }
}

/// Flags of SQLWARN which are not known after a statement, and SQLSTATE with them if `state` ([`Executing::flags_in_doubt`]).
struct FlagsInDoubt {
    flags: Vec<u8>,
    state: bool,
    why: String,
}

/// Whether an UPDATE or DELETE has a WHERE of its own, outside parentheses.
fn has_where(words: &[String]) -> bool {
    let mut depth = 0;
    words.iter().enumerate().any(|(i, w)| {
        match w.as_str() {
            "(" => depth += 1,
            ")" => depth -= 1,
            _ => {}
        }
        depth == 0 && w == "WHERE" && !(i > 0 && matches!(words[i - 1].as_str(), ":" | "."))
    })
}

/// The aggregate functions of the SQL Language Reference, 10.2 to 26 ("Aggregate Functions"), but those which never leave out a NULL:
/// "All aggregate functions except COUNT(*), GROUPING, and GROUPING_ID ignore nulls" (26, chapter 7; 10.2, 5-8), and GROUP_ID, which has no argument.
const GROUP_FUNCTIONS: &[&str] = &[
    "ANY_VALUE", "APPROX_COUNT", "APPROX_COUNT_DISTINCT", "APPROX_COUNT_DISTINCT_AGG", "APPROX_COUNT_DISTINCT_DETAIL",
    "APPROX_MEDIAN", "APPROX_PERCENTILE", "APPROX_PERCENTILE_AGG", "APPROX_PERCENTILE_DETAIL", "APPROX_RANK",
    "APPROX_SUM", "AVG", "BIT_AND_AGG", "BIT_OR_AGG", "BIT_XOR_AGG", "BOOLEAN_AND_AGG", "BOOLEAN_OR_AGG", "CHECKSUM",
    "COLLECT", "CORR", "CORR_K", "CORR_S", "COUNT", "COVAR_POP", "COVAR_SAMP", "CUME_DIST", "DENSE_RANK", "EVERY",
    "JSON_ARRAYAGG", "JSON_OBJECTAGG", "KURTOSIS_POP", "KURTOSIS_SAMP", "LISTAGG", "MAX", "MEDIAN", "MIN",
    "PERCENTILE_CONT", "PERCENTILE_DISC", "PERCENT_RANK", "RANK", "REGR_AVGX", "REGR_AVGY", "REGR_COUNT",
    "REGR_INTERCEPT", "REGR_R2", "REGR_SLOPE", "REGR_SXX", "REGR_SXY", "REGR_SYY", "SKEWNESS_POP", "SKEWNESS_SAMP",
    "STATS_BINOMIAL_TEST", "STATS_CROSSTAB", "STATS_F_TEST", "STATS_KS_TEST", "STATS_MODE", "STATS_MW_TEST",
    "STATS_ONE_WAY_ANOVA", "STATS_T_TEST_INDEP", "STATS_T_TEST_INDEPU", "STATS_T_TEST_ONE", "STATS_T_TEST_PAIRED",
    "STATS_WSR_TEST", "STDDEV", "STDDEV_POP", "STDDEV_SAMP", "SUM", "SYS_OP_ZONE_ID", "SYS_XMLAGG", "VARIANCE",
    "VAR_POP", "VAR_SAMP", "XMLAGG",
];

/// Whether a statement is CREATE TABLE ... AS SELECT or a CREATE MATERIALIZED VIEW which executes its query: not BUILD DEFERRED, and not
/// ON PREBUILT TABLE, which registers a table that has the rows, "to avoid the expense of executing the query" (SQL Language Reference 19, ch. 14).
fn creates_with_rows(words: &[String]) -> bool {
    let head = &words[..words.len().min(4)];
    let is = |w: &str| head.iter().any(|h| h == w);
    let deferred = words.windows(2).any(|w| w[0] == "BUILD" && w[1] == "DEFERRED" || w[0] == "PREBUILT" && w[1] == "TABLE");
    head.first().is_some_and(|w| w == "CREATE") && (is("TABLE") || is("MATERIALIZED") && !deferred) && words.iter().any(|w| w == "SELECT")
}

/// Whether a statement has a group function which leaves out NULLs. One with OVER is an analytic function, which gives a row for each
/// row ("Analytic Functions", SQL Language Reference 10.2, 5-10); a name after a dot is one of a schema or a package.
fn has_group_function(words: &[String]) -> bool {
    let word = |i: usize| words.get(i).map_or("", |w| w.as_str());
    // The word after the parenthesis which closes that at `i`.
    let after = |mut i: usize| {
        let mut depth = 0;
        while i < words.len() {
            match word(i) {
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
            i += 1;
            if depth == 0 {
                break;
            }
        }
        i
    };
    (0..words.len()).any(|i| {
        if !GROUP_FUNCTIONS.contains(&word(i)) || word(i + 1) != "(" || i > 0 && matches!(word(i - 1), "." | ":" | "INTO") || word(i) == "COUNT" && word(i + 2) == "*" {
            return false;
        }
        let mut next = after(i + 1);
        loop {
            next = match (word(next), word(next + 1)) {
                ("FILTER" | "KEEP", "(") => after(next + 1),
                ("WITHIN", "GROUP") => after(next + 2),
                ("IGNORE" | "RESPECT", "NULLS") => next + 2,
                (other, _) => return other != "OVER",
            };
        }
    })
}

/// The flags of SQLWARN for the warnings which the database gave with a statement (`Database::warnings`): SQLWARN2 for
/// ORA-24347, NULLs which a group function left out (Pro*COBOL Programmer's Guide 10.2, 8-9), of a row which a SELECT INTO or a
/// FETCH gets. In a block and in a statement which is no query the client of Oracle gets none, whatever its queries find. SQLWARN5
/// for ORA-24344 is of `to_database::compiled`.
fn flags_of(warnings: &[i32]) -> Vec<u8> {
    if warnings.contains(&24347) { vec![2] } else { Vec::new() }
}

/// Rows for a statement without INTO. Line 0 is an answer of a database, not of the description.
fn no_place_for_rows<T, P>(line: u32, s: &Sql<P>) -> Done<T> {
    let from = match line {
        0 => "the database".to_string(),
        n => format!("the answer in line {n} of the description of the input"),
    };
    wrong(format!("{from} has rows, but this statement does not get any: {}", short(&s.text)))
}

fn lacks<T>(a: &Answer, what: &str, when: &str) -> Done<T> {
    wrong(format!("the answer in line {} of the description of the input needs `{what}`, as {when}", a.line))
}

/// Whether the rows of an answer with an error for host tables are those before the row of the error (Pro*COBOL Programmer's
/// Guide 10.2, 7-6), and SQLERRD(3) counts them: always with the database, with the description where it has no `row-count`,
/// which is SQLERRD(3) itself.
fn has_rows_before(a: &Answer) -> bool {
    match a.line {
        0 => a.ending.rows.is_some(),
        _ => a.rows.is_some() && a.ending.rows.is_none(),
    }
}

/// Whether `s` is a `SELECT` or `WITH ... SELECT` of OpenESQL, which the rule of its SELECT INTO host tables applies to
/// (SELECT INTO, ahi1742952516498 of Visual COBOL 11.0/12.0; `WITH ... SELECT ... INTO` host tables is a SELECT; `FOR :n`
/// before it is the maximum number of elements processed, ホスト配列 BKDBDBHOSTU002). `None` for FETCH and the others.
fn open_esql_select<P>(s: &Sql<P>) -> bool {
    if s.open_esql.is_none() {
        return false;
    }
    let all = words(&s.text);
    if all.first().is_some_and(|w| w == "FOR") {
        all.iter().skip(1).any(|w| w == "SELECT" || w == "WITH")
    } else {
        all.first().is_some_and(|w| w == "SELECT" || w == "WITH")
    }
}

/// How a SELECT INTO host tables of OpenESQL ends when it finds more rows than the elements it is for: the row of the
/// directive table of SELECT INTO (`ahi1742952516498`, `HRDBRHSQLO0B`, `HRDBRHSQLO05`), with `SQLERRD(3)` n.
fn open_esql_tables_more<P>(s: &Sql<P>) -> Ending {
    let o = s.open_esql.unwrap_or_default();
    match o.check_singleton {
        None if !o.ansi92_entry => Ending { code: 1, state: Some("21000".into()), warnings: vec![4], ..Ending::default() },
        Some(false) => Ending { code: 0, state: Some("00000".into()), warnings: Vec::new(), ..Ending::default() },
        Some(true) => Ending { code: -811, state: Some("21000".into()), warnings: vec![4], ..Ending::default() },
        None => Ending { code: -1, state: Some("21000".into()), warnings: vec![4], ..Ending::default() },
    }
}

/// How a SELECT INTO host tables of OpenESQL ends when it finds `given` rows, fewer than the `n` elements it is for:
/// no page gives its SQLCODE, the point USQ086 (`0-00000` at `unguaranteed`, no warning). Refused at the default and at
/// `measured`. `text` is the statement, shortened.
fn open_esql_tables_fewer<P>(s: &Sql<P>, given: usize, n: usize, text: &str) -> Done<Ending> {
    let place = format!(
        "not supported: a SELECT INTO which finds {given} rows for the {n} elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0): {text}"
    );
    match decide("USQ086", s) {
        Ok(d) => match d.noted() {
            Ok(_) => Ok(Ending { code: 0, state: Some("00000".into()), warnings: Vec::new(), ..Ending::default() }),
            Err(r) => wrong(r.with(&place)),
        },
        Err(defect) => wrong(format!("{place} ({defect})")),
    }
}

/// For a statement which has INTO with tables, for `n` rows.
fn several_rows<P>(s: &Sql<P>, a: &Answer, n: usize, description: &Description) -> Done<Result2> {
    let mut ending = a.ending.clone();
    let select_open_esql = open_esql_select(s);
    let rows = match a.rows.as_deref() {
        None if ending.code < 0 || ending.code == not_found(description, s) => &[],
        None => return lacks(a, "rows", "this statement gets rows"),
        Some(all) if all.len() > n => {
            if let Some(first) = selected_anyway(s, a, n)? {
                let rows = first.to_vec();
                let count = (ending.code >= 0).then_some(rows.len());
                return Ok(Result2 { rows, ending, count, ..Result2::default() });
            }
            if select_open_esql {
                let rows = all[..n].to_vec();
                if !a.tells_code {
                    // A fresh ending: an answer without `sqlcode` tells no ending (the decision of opentp1-openesql.md).
                    ending = open_esql_tables_more(s);
                }
                let count = (ending.code >= 0 || !a.tells_code).then_some(rows.len());
                return Ok(Result2 { rows, ending, count, ..Result2::default() });
            }
            let text = short(&s.text);
            return wrong(format!("the answer in line {} of the description of the input has {} rows, but this statement gets {n}: {text}", a.line, all.len()));
        }
        Some(all) => all,
    };
    if rows.len() < n && !a.tells_code {
        if select_open_esql && !rows.is_empty() {
            ending = open_esql_tables_fewer(s, rows.len(), n, &short(&s.text))?;
        } else {
            ending.code = not_found(description, s);
        }
    }
    // Pro*COBOL: those before the row of an error are "the number of rows processed successfully" (Programmer's Guide 10.2, 7-6).
    // OpenESQL keeps n rows in the tables with the directives which give a negative SQLCODE (-811, -1), and SQLERRD(3) is n.
    let count = (ending.code >= 0 || s.oracle.is_some() && a.rows.is_some() || s.open_esql.is_some() && !rows.is_empty()).then_some(rows.len());
    Ok(Result2 { rows: rows.to_vec(), ending, count, ..Result2::default() })
}

/// For a statement which has INTO.
fn single_row<P>(s: &Sql<P>, a: &Answer, description: &Description) -> Done<Result2> {
    let ending = a.ending.clone();
    match a.rows.as_deref() {
        Some([]) if ending.code == 0 => Ok(Result2 { ending: Ending { code: not_found(description, s), ..ending }, ..Result2::default() }),
        None if ending.code < 0 || ending.code == not_found(description, s) => Ok(Result2 { ending, ..Result2::default() }),
        None => lacks(a, "rows", "this statement gets a row"),
        Some([one]) => Ok(Result2 { rows: vec![one.clone()], ending, ..Result2::default() }),
        // SELECT INTO of OpenESQL keeps the first row, and without CHECKSINGLETON, NOCHECKSINGLETON
        // and ANSI92ENTRY gives +1, 21000 and SQLWARN4; with NOCHECKSINGLETON 0 and 00000 (SELECT INTO
        // and HRDBRHSQLO0B of Visual COBOL 11.0). CHECKSINGLETON gives -811, ANSI92ENTRY without
        // either -1, each with 21000 and SQLWARN4 (HRDBRHSQLO0B, HRDBRHSQLO05), but the pages do not
        // tell what the host variables get then.
        Some([first, ..]) if !a.tells_code && words(&s.text).first().is_some_and(|w| w == "SELECT") && s.open_esql.is_some() => {
            let o = s.open_esql.unwrap_or_default();
            let ending = match o.check_singleton {
                None if !o.ansi92_entry => Ending { code: 1, state: Some("21000".into()), warnings: vec![4], ..ending },
                Some(false) => Ending { code: 0, state: Some("00000".into()), warnings: Vec::new(), ..ending },
                checks => {
                    let (code, by) = if checks == Some(true) { (-811, "CHECKSINGLETON") } else { (-1, "ANSI92ENTRY") };
                    return wrong(format!(
                        "not supported: the answer in line {} of the description of the input has {} rows for a SELECT INTO, which \
                         with {by} gives {code}, 21000 and SQLWARN4, but the pages of OpenESQL do not tell what the host variables get \
                         then; give the answer with its sqlcode: {}",
                        a.line,
                        a.rows.as_ref().map_or(0, |r| r.len()),
                        short(&s.text)
                    ));
                }
            };
            Ok(Result2 { rows: vec![first.clone()], ending, ..Result2::default() })
        }
        // RETURNING ... INTO of more rows than one, with the answers as with a database.
        Some([_, _, ..]) if s.oracle.is_some() && words(&s.text).first().is_some_and(|w| ["INSERT", "UPDATE", "DELETE"].contains(&w.as_str())) => {
            wrong(format!("{RETURNING_ROWS}: {}", short(&s.text)))
        }
        Some(all) => match selected_anyway(s, a, 1)? {
            Some(first) => Ok(Result2 { rows: first.to_vec(), ending, ..Result2::default() }),
            None => wrong(format!("the answer in line {} of the description of the input has {} rows, but this statement gets one: {}", a.line, all.len(), short(&s.text))),
        },
    }
}

/// With SELECT_ERROR=NO, a SELECT ... INTO which finds more rows than its host variables can
/// hold gives no error: with ORDER BY the first rows, without it rows which are not known
/// (Pro*COBOL Programmer's Guide 10.2, 14-27, 5-5, 7-6). `n`: how many it holds. `None` if
/// that is not so, and the rows of the answer are then too many.
fn selected_anyway<'a, P>(s: &Sql<P>, a: &'a Answer, n: usize) -> Done<Option<&'a [Vec<Cell>]>> {
    let Some(rows) = a.rows.as_deref() else { return Ok(None) };
    let all = words(&s.text);
    let is_select = all.first().is_some_and(|w| w == "SELECT" || w == "WITH");
    if s.oracle.is_none_or(|o| o.select_error) || !is_select || rows.len() <= n {
        return Ok(None);
    }
    if !all.windows(2).any(|w| w[0] == "ORDER" && w[1] == "BY") {
        return wrong(format!(
            "not supported: the answer in line {} of the description of the input has {} rows, but this statement gets {n}: with \
             SELECT_ERROR=NO and without ORDER BY a random row is selected (Pro*COBOL Programmer's Guide 10.2, 14-27), so give the \
             rows which it gets: {}",
            a.line,
            rows.len(),
            short(&s.text)
        ));
    }
    Ok(Some(&rows[..n]))
}

/// For a CALL ... INTO: the value which the function returns (G E-9, 6-16). What happens when
/// there is none is not told, so the SQLCODE is the one of the answer.
fn returned<P>(s: &Sql<P>, a: &Answer, description: &Description) -> Done<Result2> {
    let ending = a.ending.clone();
    match a.rows.as_deref() {
        Some([one]) => Ok(Result2 { rows: vec![one.clone()], ending, ..Result2::default() }),
        Some([]) => Ok(Result2 { ending, ..Result2::default() }),
        None if ending.code < 0 || ending.code == not_found(description, s) => Ok(Result2 { ending, ..Result2::default() }),
        None => lacks(a, "rows", "this statement gets a row"),
        Some(all) => wrong(format!("the answer in line {} of the description of the input has {} rows, but this statement gets one: {}", a.line, all.len(), short(&s.text))),
    }
}

/// What [`find_answer`] tells: the answer for the statement; no answer, which `other-sql` may give; or a refusal about
/// an answer which fits the statement, which `other-sql` must not hide.
enum Lookup<'d> {
    Found(&'d Answer),
    Missing(String),
    Refused(String),
}

/// Finds the next answer for a statement, by its text or by the one which it executes, and
/// by what is in its host variables, and counts it in `given`.
/// `at`: AT of Pro*COBOL, as it is written, which goes before the text; also before what the
/// statement executes, and before FOR :n of the rows.
fn find_answer<'d, P>(
    description: &'d Description,
    given: &mut [usize],
    s: &Sql<P>,
    at: Option<&str>,
    other: Option<&str>,
    values: &[(String, Option<String>)],
) -> Lookup<'d> {
    let at_words = at.map(words).unwrap_or_default();
    let with_at = |w: &[String]| [&at_words[..], w].concat();
    let written = words(&s.text);
    let (own, uncounted) = (with_at(&written), with_at(without_count(&written)));
    let other_words = other.map(|t| with_at(&words(t)));
    let has_secret = cobaltite_rules::password::has_secret(values);
    let own_text = cobaltite_rules::password::in_statement_with(&s.text, has_secret);
    let shown = match at {
        Some(at) => format!("{at} {own_text}"),
        None => own_text,
    };
    let s_text = short(&shown);
    // DESCRIBE INPUT and DESCRIBE BIND VARIABLES tell nothing of the select list: an answer with
    // columns is not for them, even when it is for the text of the same prepared statement.
    let describes = s.describes.is_some()
        || s.describes_ansi.as_ref().is_some_and(|(_, is_input)| !*is_input)
        || s.describes_oracle.as_ref().is_some_and(|(_, is_bind)| !*is_bind);
    let fits = |a: &Answer| {
        let is_own = a.fits(&own) || a.fits(&uncounted);
        let is_other = other_words.as_ref().is_some_and(|t| a.fits(t));
        // The rows of a query are not for DESCRIBE, nor are its columns for OPEN.
        match (describes, a.columns.is_some()) {
            (true, true) | (false, false) => is_own || is_other,
            (true, false) => is_own && a.rows.is_none(),
            (false, true) => false,
        }
    };
    let mut other_values = 0;
    let mut found = Vec::new();
    for (i, a) in description.sql.iter().enumerate().filter(|(_, a)| fits(a)) {
        let mut is_it = true;
        for (name, wanted) in &a.with {
            let is_name = |n: &str| n.trim_start_matches(':').eq_ignore_ascii_case(name);
            let Some((_, value)) = values.iter().find(|(n, _)| is_name(n)) else {
                let text = s_text.clone();
                return Lookup::Missing(format!("the answer in line {} of the description of the input has {name} in `with`, which this does not use: {text}", a.line));
            };
            // Pro*COBOL takes the first use.
            if s.oracle.is_none() && values.iter().any(|(n, v)| is_name(n) && v != value) {
                return Lookup::Refused(format!("not supported: the answer in line {} of the description of the input has {name} in `with`, which stands for several uses whose values differ, as `with` does not tell which it means; use an item with a name of its own for each: {s_text}", a.line));
            }
            is_it &= is_value(wanted, value);
        }
        if is_it { found.push((i, a)) } else { other_values += 1 }
    }
    let all = || found.iter().copied();
    if let Some((i, a)) = all().find(|(i, a)| a.repeats || given[*i] == 0) {
        given[i] += 1;
        return Lookup::Found(a);
    }
    let mut text = match all().count() {
        0 if other_values > 0 => {
            let values = cobaltite_rules::password::in_values(&s.text, other, values.to_vec());
            let shown: Vec<_> = values.iter().map(|(name, v)| format!("{name} = {}", v.as_deref().map_or("NULL".to_string(), shown_raw))).collect();
            format!("the description of the input has no answer with {} for {}", shown.join(", "), s_text)
        }
        0 => format!("the description of the input has no answer for {}", s_text),
        n => format!("the description of the input has an answer for this {n} times, but not once more: {}", s_text),
    };
    if let Some(other) = other {
        text += &format!(", which is {}", short(&cobaltite_rules::password::in_statement_with(other, has_secret)));
    }
    Lookup::Missing(text)
}

/// SQL-02112 of SELECT INTO host tables of Pro*COBOL, after which what SQLERRD(3) has is not known.
fn too_many_for_tables<P>(s: &Sql<P>, ending: &Ending) -> bool {
    s.oracle.is_some() && ending.code == -2112 && !matches!(s.action, SqlAction::Fetch { .. }) && s.into.iter().any(|h| h.occurs.is_some())
}

/// The SQLCODE at the end of the rows: what the description says, or else END_OF_FETCH of
/// Pro*COBOL, or +100 (Pro*COBOL Programmer's Guide 10.2, 14-14).
fn not_found<P>(description: &Description, s: &Sql<P>) -> i32 {
    description.not_found.unwrap_or(s.oracle.map_or(100, |o| o.end_of_fetch))
}

/// Which condition of WHENEVER the SQLCODE `code` is. `warned`: SQLWARN0 is set, which is SQLWARNING
/// only for Pro*COBOL (8-11). For OpenESQL SQLWARNING is +1, and another positive SQLCODE than
/// that and NOT FOUND is none of them (WHENEVER, HRDBRHESQL12 of Visual COBOL 11.0).
///
/// With TESTSQLSTATE it is the class of SQLSTATE: 00 none, 01 SQLWARNING, 02 NOT FOUND, any other SQLERROR, as its
/// example has them (GUID-299C4668); NOT FOUND is refused when the program is lowered, as the example has no code
/// for it.
fn outcome<P>(description: &Description, s: &Sql<P>, ending: &Ending, warned: bool) -> Done<Option<SqlOutcome>> {
    let code = ending.code;
    if s.open_esql.is_some_and(|o| o.test_sqlstate) {
        let state = match &ending.state {
            Some(state) => state.clone(),
            None if code == 0 => "00000".to_string(),
            None if code == not_found(description, s) => "02000".to_string(),
            None => {
                return wrong(format!("with TESTSQLSTATE WHENEVER looks at SQLSTATE, which the answer with SQLCODE {code} does not give: add `sqlstate`"))
            }
        };
        return Ok(match &state[..2.min(state.len())] {
            "00" => None,
            "01" => Some(SqlOutcome::Warning),
            "02" => Some(SqlOutcome::NotFound),
            _ => Some(SqlOutcome::Error),
        });
    }
    Ok(match code {
        0 if warned => Some(SqlOutcome::Warning),
        0 => None,
        c if c == not_found(description, s) => Some(SqlOutcome::NotFound),
        c if c < 0 => Some(SqlOutcome::Error),
        1 => Some(SqlOutcome::Warning),
        _ if s.open_esql.is_some() => None,
        _ => Some(SqlOutcome::Warning),
    })
}

// -- ANSI dynamic SQL of Pro*COBOL ---------------------------------------------

/// One name which DESCRIBE puts into an SQLDA of Method 4: the bytes stored, the number of their
/// complete characters, the address and length of its buffer, and the notice of USQ160 if any.
struct SqldaName {
    stored: Vec<u8>,
    chars: i128,
    addr: i64,
    most: i64,
    notice: Option<cobaltite_rules::unspecified::Notice>,
}

/// A descriptor of ANSI dynamic SQL, which the session keeps (Pro*COBOL Programmer's Guide
/// 10.2, chapter 10).
struct AnsiArea<P> {
    /// WITH MAX of ALLOCATE DESCRIPTOR.
    most: i64,
    /// The array size of FOR n of ALLOCATE DESCRIPTOR, if it had one.
    array: Option<i64>,
    /// COUNT.
    count: i64,
    items: Vec<AnsiEntry<P>>,
}

/// The errors of SQLLIB for the statements of descriptors, with their texts (Database Error Messages 10.2, 58-6, 58-7; 19,
/// 154-7). Table 8-4 (Pro*COBOL Programmer's Guide 10.2, 8-23) has no SQLSTATE for them.
const NOT_ALLOCATED: (i32, &str) = (-2145, "SQL-02145: Invalid dynamic descriptor");
const ALLOCATED: (i32, &str) = (-2146, "SQL-02146: Attempt to allocate an existing descriptor");
const VALUE_RANGE: (i32, &str) = (-2147, "SQL-02147: ANSI Dynamic occurrence value out of range");
const COUNT_RANGE: (i32, &str) = (-2148, "SQL-02148: ANSI Dynamic count value out of range");
const NO_LENGTH: (i32, &str) = (-2150, "SQL-02150: Encountered zero length in ANSI dynamic SET statement");

struct AnsiEntry<P> {
    kind: Option<i32>,
    length: Option<i64>,
    octet_length: Option<i64>,
    precision: Option<i64>,
    scale: Option<i64>,
    nullable: Option<i64>,
    name: Option<String>,
    /// For a column of the database, its name as the bytes of the connection (`Column::name_chars`).
    name_chars: Option<Chars>,
    character_set: Option<String>,
    national: Option<i64>,
    internal_length: Option<i64>,
    /// What SET DESCRIPTOR put there: a copy of the values of the host variable when it was
    /// set, or the host variable itself, which may be a table.
    data: Option<AnsiData<P>>,
    indicator: Option<AnsiNumber<P>>,
    returned_length: Option<Host<P>>,
    /// What a FETCH put there, which GET DESCRIPTOR gets: one for each row.
    fetched: Vec<Fetched>,
}

enum AnsiData<P> {
    Value(Host<P>, Vec<Option<HostSent>>),
    Ref(Host<P>),
}

enum AnsiNumber<P> {
    Value(Vec<i64>),
    Ref(Host<P>),
}

/// What a FETCH put into an item.
#[derive(Clone)]
enum Fetched {
    Null,
    Value {
        value: Value,
        /// What INDICATOR gives: 0, or the length of the value in the database if it was cut, and -2 if that
        /// length is too large for a 2-byte integer ([`indicated_length`]).
        indicator: i64,
        /// What RETURNED_LENGTH gives, for the types for which it is defined.
        returned_length: Option<i64>,
    },
}

impl<P> Default for AnsiEntry<P> {
    fn default() -> AnsiEntry<P> {
        AnsiEntry {
            kind: None,
            length: None,
            octet_length: None,
            precision: None,
            scale: None,
            nullable: None,
            name: None,
            name_chars: None,
            character_set: None,
            national: None,
            internal_length: None,
            data: None,
            indicator: None,
            returned_length: None,
            fetched: Vec::new(),
        }
    }
}

impl<P> AnsiEntry<P> {
    /// Whether the value which a FETCH keeps in the item counts in characters: "LENGTH ... In characters for NCHAR, and
    /// otherwise in bytes", "NATIONAL_CHARACTER = 2 if the column is an NCHAR or NVARCHAR2 column" (Pro*COBOL Programmer's
    /// Guide 10.2, 10-12, 10-13). With DATA, LENGTH is that of the host variable, in bytes.
    fn is_in_characters(&self) -> bool {
        self.national == Some(2) && self.data.is_none()
    }

    /// How many elements the data, the indicator or the returned length of the item has, if it
    /// has any.
    fn elements(&self, item: AnsiItem) -> Option<i64> {
        let of = |h: &Host<P>| h.occurs.map(|n| n as i64);
        match item {
            AnsiItem::Data => match &self.data {
                Some(AnsiData::Value(_, v)) => Some(v.len() as i64),
                Some(AnsiData::Ref(h)) => of(h),
                None => None,
            },
            AnsiItem::Indicator => match &self.indicator {
                Some(AnsiNumber::Value(v)) => Some(v.len() as i64),
                Some(AnsiNumber::Ref(h)) => of(h),
                None => None,
            },
            AnsiItem::ReturnedLength => self.returned_length.as_ref().and_then(of),
            _ => None,
        }
    }

    /// Whether what varies from row to row has `n` elements, as a statement with FOR n wants
    /// (10-7).
    fn fits(&self, n: i64, what: &str) -> Done<()> {
        for item in [AnsiItem::Data, AnsiItem::Indicator, AnsiItem::ReturnedLength] {
            if let Some(size) = self.elements(item).filter(|size| *size != n) {
                let text = format!("not supported: {what}, as its {} has {size} elements, but there are {n}: the manual says that the sizes must be the same (Pro*COBOL Programmer's Guide 10.2, 10-7)", ansi_item_name(item));
                return wrong(text);
            }
        }
        Ok(())
    }
}

/// The bytes of an indicator whose address is in SELDI or BNDDI of the SQLDA of Oracle dynamic SQL Method 4, and
/// from one row to the next with FOR n: these "buffers ... store indicator-variable values" (Pro*COBOL Programmer's
/// Guide 10.2, 11-8), and "an indicator variable must be declared as a 2-byte integer" (5-3); SEL-DI and BND-DI are
/// PIC S9(4) COMP in Figure 11-1 (11-4), the example of 11-29 and Sample Program 10 (11-32, 11-33). With FOR n they are
/// an array of short (Pro*C/C++ Programmer's Guide 19c, 15.6.19, GUID-94EB52EA). A PIC S9(9) table, as the example of
/// 11-18 has it, is the point USQ095, decided at CALL "SQLADR" (`sqladr_indicator` of cobaltite-ir).
const METHOD_4_INDICATOR: i64 = 2;

/// A length field in messages: its place has the name of the group.
fn length_field_of(name: &str) -> String {
    format!("the length field of {name}")
}

/// What an indicator, a 2-byte integer, shows of a value cut from `length`: the length, or -2 where it is too
/// large for it (Pro*COBOL Programmer's Guide 10.2, 4-19, 5-3), see [`Executing::cut_indicated`].
fn indicated_length(length: i128) -> i128 {
    if length > i128::from(i16::MAX) { -2 } else { length }
}

/// What a FETCH puts into the row `i` of an item, or into its only row.
fn ansi_put<P>(entry: &mut AnsiEntry<P>, fetched: Fetched, i: usize, is_array: bool) {
    if is_array {
        if entry.fetched.len() <= i {
            entry.fetched.resize(i + 1, Fetched::Null);
        }
        entry.fetched[i] = fetched;
    } else {
        entry.fetched = vec![fetched];
    }
}

/// The place of the element `at` of a host variable for a number.
fn ansi_place<P: Occurrence>(h: &Host<P>, at: u64) -> P {
    match h.occurrence(at).value {
        HostValue::Item(p) => p,
        HostValue::Varying { length, .. } => length,
    }
}

fn ansi_number(n: i64) -> Value {
    Value::Number(Decimal::new(n as i128, 0))
}

fn ansi_not_set(what: &str) -> Wrong {
    Wrong::Text(format!("not supported: {what}, which is not set"))
}

/// The name of an item of a descriptor, as the manual writes it.
fn ansi_item_name(item: AnsiItem) -> &'static str {
    match item {
        AnsiItem::Type => "TYPE",
        AnsiItem::Length => "LENGTH",
        AnsiItem::OctetLength => "OCTET_LENGTH",
        AnsiItem::ReturnedLength => "RETURNED_LENGTH",
        AnsiItem::ReturnedOctetLength => "RETURNED_OCTET_LENGTH",
        AnsiItem::Precision => "PRECISION",
        AnsiItem::Scale => "SCALE",
        AnsiItem::Nullable => "NULLABLE",
        AnsiItem::Indicator => "INDICATOR",
        AnsiItem::Data => "DATA",
        AnsiItem::Name => "NAME",
        AnsiItem::CharacterSetName => "CHARACTER_SET_NAME",
        AnsiItem::NationalCharacter => "NATIONAL_CHARACTER",
        AnsiItem::InternalLength => "INTERNAL_LENGTH",
    }
}

/// The bind variables of the text of a statement: those of the statement itself, and those after
/// RETURNING ... INTO, which the INTO descriptor of EXECUTE and OPEN gets (10-17, 10-18). A
/// question mark has no name. A colon or a question mark in a string, in a quoted name or in a comment is not one, nor is
/// the question mark of a pattern (`database::row_patterns`).
/// The last is whether there is one between RETURNING and INTO, where the manual has none. A trigger has none: see `database::makes_trigger`.
fn binds(text: &str) -> (Vec<Option<String>>, Vec<Option<String>>, bool) {
    if database::makes_trigger(text) {
        return (Vec::new(), Vec::new(), false);
    }
    let b: Vec<char> = text.chars().collect();
    let patterns = database::row_patterns(&b);
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#' | '-');
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    let mut strange = false;
    let mut returning = false;
    let mut into = false;
    let mut depth = 0usize;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '\'' | '"' => i = literal_end(&b, i),
            '-' if b.get(i + 1) == Some(&'-') => {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            }
            '/' if b.get(i + 1) == Some(&'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
            }
            '(' => {
                depth += 1;
                i += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            ':' if b.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$' | '#')) => {
                let mut end = i + 1;
                while end < b.len() && is_word(b[end]) {
                    end += 1;
                }
                let name: String = b[i + 1..end].iter().collect::<String>().trim_end_matches('-').to_string();
                if into {
                    outputs.push(Some(name));
                } else if returning {
                    strange = true;
                } else {
                    inputs.push(Some(name));
                }
                i = end;
            }
            '?' if patterns.iter().any(|p| p.contains(&i)) => i += 1,
            '?' => {
                if into {
                    outputs.push(None);
                } else if returning {
                    strange = true;
                } else {
                    inputs.push(None);
                }
                i += 1;
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut end = i;
                while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == '_') {
                    end += 1;
                }
                let word: String = b[i..end].iter().collect::<String>().to_uppercase();
                if depth == 0 && (word == "RETURNING" || word == "RETURN") {
                    returning = true;
                }
                if depth == 0 && returning && word == "INTO" {
                    into = true;
                }
                i = end;
            }
            _ => i += 1,
        }
    }
    (inputs, outputs, strange)
}

/// The placeholders of a dynamic SQL statement for Oracle dynamic SQL Method 4: their names,
/// and those of their indicators, as `:NAME:IND` writes them, which DESCRIBE BIND VARIABLES
/// puts into BNDDI-VNAME (Pro*COBOL Programmer's Guide 11-9). `strange`: it has RETURNING ...
/// INTO, which Method 4 does not support (11-1).
fn oracle_binds(text: &str) -> (Vec<(String, Option<String>)>, bool) {
    let b: Vec<char> = text.chars().collect();
    let patterns = database::row_patterns(&b);
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#' | '-');
    let is_name_start = |c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '$' | '#');
    let name_from = |from: usize, b: &[char]| -> (String, usize) {
        let mut end = from;
        while end < b.len() && is_word(b[end]) {
            end += 1;
        }
        (b[from..end].iter().collect::<String>().trim_end_matches('-').to_string(), end)
    };
    let mut inputs: Vec<(String, Option<String>)> = Vec::new();
    let mut strange = false;
    let mut returning = false;
    let mut depth = 0usize;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '\'' | '"' => i = literal_end(&b, i),
            '-' if b.get(i + 1) == Some(&'-') => {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            }
            '/' if b.get(i + 1) == Some(&'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
            }
            '(' => {
                depth += 1;
                i += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            ':' if b.get(i + 1).is_some_and(|&c| is_name_start(c)) => {
                let (name, mut end) = name_from(i + 1, &b);
                if returning {
                    strange = true;
                } else {
                    // An indicator right after the name, without a space, is not another placeholder.
                    let mut indicator = None;
                    if b.get(end) == Some(&':') && b.get(end + 1).is_some_and(|&c| is_name_start(c)) {
                        let (ind, after) = name_from(end + 1, &b);
                        indicator = Some(ind);
                        end = after;
                    }
                    inputs.push((name, indicator));
                }
                i = end;
            }
            '?' if patterns.iter().any(|p| p.contains(&i)) => i += 1,
            '?' => {
                if returning {
                    strange = true;
                } else {
                    inputs.push(("?".to_string(), None));
                }
                i += 1;
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut end = i;
                while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == '_') {
                    end += 1;
                }
                let word: String = b[i..end].iter().collect::<String>().to_uppercase();
                if depth == 0 && (word == "RETURNING" || word == "RETURN") {
                    returning = true;
                }
                i = end;
            }
            _ => i += 1,
        }
    }
    (inputs, strange)
}

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// The key of a descriptor in the session: by its scope and its name.
    fn ansi_key(&self, d: &AnsiDescriptor<M::Place>) -> Done<(Option<usize>, String)> {
        let name = self.dynamic_text(&d.name)?;
        if name.contains(PART) {
            return wrong(format!("not supported: the name of a descriptor is not known: {name}"));
        }
        Ok((if d.global { None } else { Some(self.program.source) }, name))
    }

    /// Takes the descriptor out of the session, to put it back after.
    fn ansi_area(&mut self, key: &(Option<usize>, String)) -> Done<AnsiArea<M::Place>> {
        self.session.descriptors.remove(key).map_or_else(|| wrong(format!("the descriptor {} is not allocated", key.1)), Ok)
    }

    /// Whether the descriptor was allocated for that many elements (10-7).
    fn ansi_array(&self, area: &AnsiArea<M::Place>, a: i64, what: &str) -> Done<()> {
        match area.array {
            Some(most) if (1..=most).contains(&a) => Ok(()),
            Some(most) => wrong(format!("not supported: {what} with FOR {a}, as the descriptor was allocated for {most} (Pro*COBOL Programmer's Guide 10.2, 10-7)")),
            None => wrong(format!("not supported: {what} with FOR {a}, as the descriptor was allocated without FOR (Pro*COBOL Programmer's Guide 10.2, 10-7)")),
        }
    }

    /// The number in a host variable for a number of a descriptor.
    fn ansi_host_number(&self, h: &Host<M::Place>) -> Done<i64> {
        self.sql_number(&SqlNumber::Host(h.clone()))
    }

    /// The end of a statement with one of the errors of descriptors.
    fn ansi_error(&mut self, (code, text): (i32, &str)) -> Result2 {
        self.session.last_message = Some(text.into());
        self.session.last_message_chars = None;
        Result2 { ending: Ending { code, message: Some(text.into()), ..Ending::default() }, ..Result2::default() }
    }

    /// `Some` when a descriptor which the statement names, in USING, INTO or DESCRIBE, is not allocated: "An attempt to access an
    /// unallocated or invalid descriptor was encountered" (SQL-02145, Database Error Messages 19, 154-7), before the database is asked.
    fn no_descriptor(&mut self, s: &Sql<M::Place>) -> Done<Option<Result2>> {
        let is_describe = s.describes_ansi.is_some();
        for d in s.using_ansi.iter().chain(&s.into_ansi).chain(s.describes_ansi.iter().map(|(d, _)| d)) {
            let key = self.ansi_key(d)?;
            match self.session.descriptors.get(&key) {
                Some(area) if !is_describe => self.ansi_storage(area, &short(&s.text), &key.1)?,
                Some(_) => {}
                None => return Ok(Some(self.ansi_error(NOT_ALLOCATED))),
            }
        }
        Ok(None)
    }

    /// The way of each host variable of a call of OpenESQL: of a static one as the lowering found it, of EXECUTE USING and OPEN USING of a
    /// prepared one as its text has it.
    fn ways_of(&self, s: &Sql<M::Place>) -> Vec<HostWay> {
        match self.dynamic_call_of(s) {
            Some(text) => odbc::marker_ways(&text),
            None => s.uses.iter().map(|h| h.way).collect(),
        }
    }

    /// Refuses CLOSE of the cursor `key` of a prepared call before it gives a value to storage which is gone.
    fn call_storage(&self, key: &(usize, String), text: &str) -> Done<()> {
        let Some(c) = self.session.called_cursors.get(key) else { return Ok(()) };
        match c.uses.iter().zip(&c.ways).find(|(h, way)| way.comes_back() && !self.host_is_there(h)) {
            None => Ok(()),
            Some((h, _)) => wrong(format!(
                "not supported: CLOSE of the cursor {}, as its OPEN kept the address of {} for what the stored procedure gives back, whose storage is gone (CANCEL, or the end of the call which it was of), and no page says what an address which leads nowhere gives; close the cursor before: {}",
                key.1,
                h.name,
                short(text)
            )),
        }
    }

    /// Whether the storage of a host variable which stays ([`Self::lasting_host`]) is still there.
    fn host_is_there(&self, h: &Host<M::Place>) -> bool {
        let value = match &h.value {
            HostValue::Item(p) => self.m.is_there(p),
            HostValue::Varying { length, text } => self.m.is_there(length) && self.m.is_there(text),
        };
        value && h.indicator.as_ref().is_none_or(|p| self.m.is_there(p))
    }

    /// Refuses a statement whose descriptor has REF of a host variable whose storage is gone, before it does anything: the address
    /// leads nowhere, and no page says what comes of it (docs/evidence/sql.md, procobol-ref-data-address).
    fn ansi_storage(&self, area: &AnsiArea<M::Place>, statement: &str, name: &str) -> Done<()> {
        let is_there = |h: &Host<M::Place>| self.host_is_there(h);
        for (i, entry) in area.items.iter().enumerate() {
            let data = match &entry.data {
                Some(AnsiData::Ref(h)) => Some(h),
                _ => None,
            };
            let indicator = match &entry.indicator {
                Some(AnsiNumber::Ref(h)) => Some(h),
                _ => None,
            };
            for (item, host) in [("DATA", data), ("INDICATOR", indicator), ("RETURNED_LENGTH", entry.returned_length.as_ref())] {
                if let Some(h) = host.filter(|h| !is_there(h)) {
                    return wrong(format!(
                        "not supported: {statement}, as SET DESCRIPTOR {name} VALUE {} REF {item} kept the address of {}, whose storage is gone (CANCEL, or the end of the call which it was of): the FETCH or EXECUTE uses the address of the host variable (Pro*COBOL Programmer's Guide 10.2, 10-6), and no page says what one which leads nowhere gives",
                        i + 1,
                        h.name
                    ));
                }
            }
        }
        Ok(())
    }

    /// EXECUTE, and OPEN which executes, of a prepared statement: "The INTO clause implements the RETURNING clause for INSERT, UPDATE
    /// and DELETE" (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), so the items of the INTO descriptor are the host variables of
    /// RETURNING, one for one. "DML returning clauses require the REF form of SET DESCRIPTOR" (10-14).
    fn returning_into(&self, s: &Sql<M::Place>, text: &str, rows: Option<i64>) -> Done<()> {
        // What it is is not known of a text known in part (`Executing::not_known`).
        if text.contains(PART) {
            return Ok(());
        }
        let changes = words(text).first().is_some_and(|w| ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&w.as_str()));
        let outputs = if changes { binds(text).1 } else { Vec::new() };
        let what = short(&s.text);
        let Some(d) = &s.into_ansi else {
            if outputs.is_empty() {
                return Ok(());
            }
            return wrong(format!(
                "not supported: {what}, as its statement has RETURNING ... INTO, whose host variables only the INTO descriptor of ANSI dynamic SQL gets (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), and no page says what USING does with them: {}",
                short(text)
            ));
        };
        if outputs.is_empty() {
            return wrong(format!(
                "not supported: {what}, as INTO DESCRIPTOR is for the host variables of RETURNING of INSERT, UPDATE and DELETE (Pro*COBOL Programmer's Guide 10.2, 10-17, 10-18), and the statement has none: {}",
                short(text)
            ));
        }
        if rows.is_some() {
            return wrong(format!("not supported yet: {what}, as RETURNING into a descriptor is done for one row only, without FOR"));
        }
        let key = self.ansi_key(d)?;
        let Some(area) = self.session.descriptors.get(&key) else { return wrong(format!("the descriptor {} is not allocated", key.1)) };
        if outputs.len() as i64 != area.count {
            let place = format!("not supported: {} has {} host variables in RETURNING, but the descriptor {} has COUNT {}: the manual does not tell what happens then (Pro*COBOL Programmer's Guide 10.2, 10-18)", short(text), outputs.len(), key.1, area.count);
            return wrong(refused_at(self.decide("USQ041"), place));
        }
        for (i, entry) in area.items.iter().enumerate() {
            match &entry.data {
                Some(AnsiData::Ref(h)) if h.handle.is_some() => {
                    return wrong(format!("not supported yet: {what}, as VALUE {} of the descriptor {} has REF DATA of {}, which is no host variable of characters or a number", i + 1, key.1, h.name));
                }
                Some(AnsiData::Ref(_)) => {}
                _ => {
                    return wrong(format!(
                        "not supported: {what}, as VALUE {} of the descriptor {} has no REF DATA, which RETURNING requires (Pro*COBOL Programmer's Guide 10.2, 10-14): no page says what it gives without it",
                        i + 1,
                        key.1
                    ));
                }
            }
        }
        Ok(())
    }

    /// ALLOCATE, DEALLOCATE, SET and GET DESCRIPTOR.
    fn ansi_statement(&mut self, s: &Sql<M::Place>) -> Done<Result2> {
        let ok = Result2::default();
        match &s.action {
            SqlAction::AllocateDescriptor { name, most, array } => {
                let key = self.ansi_key(name)?;
                // "A runtime error is generated if the descriptor has been previously allocated, but not deallocated" (10-10).
                if self.session.descriptors.contains_key(&key) {
                    return Ok(self.ansi_error(ALLOCATED));
                }
                let array = array.as_ref().map(|a| self.sql_number(a)).transpose()?;
                if array.is_some_and(|a| a < 1) {
                    return wrong(format!("not supported: ALLOCATE DESCRIPTOR {} with FOR {array:?}, which has to be at least 1", key.1));
                }
                self.session.descriptors.insert(key, AnsiArea { most: *most, array, count: 0, items: Vec::new() });
                Ok(ok)
            }
            SqlAction::DeallocateDescriptor { name } => {
                let key = self.ansi_key(name)?;
                // "A runtime error results when a descriptor with the same name and scope has not been allocated, or has already
                // been allocated and deallocated" (10-11).
                match self.session.descriptors.remove(&key) {
                    None => Ok(self.ansi_error(NOT_ALLOCATED)),
                    Some(_) => Ok(ok),
                }
            }
            SqlAction::SetDescriptor { name, set } => {
                let key = self.ansi_key(name)?;
                match self.session.descriptors.get(&key) {
                    None => return Ok(self.ansi_error(NOT_ALLOCATED)),
                    Some(_) => {}
                }
                let mut area = self.ansi_area(&key)?;
                let r = self.ansi_set(s.oracle.unwrap_or_default(), &key, &mut area, set, name.is_little);
                self.session.descriptors.insert(key, area);
                Ok(r?.map_or(ok, |error| self.ansi_error(error)))
            }
            SqlAction::GetDescriptor { name, get } => {
                let key = self.ansi_key(name)?;
                match self.session.descriptors.get(&key) {
                    None => return Ok(self.ansi_error(NOT_ALLOCATED)),
                    Some(_) => {}
                }
                let area = self.ansi_area(&key)?;
                let r = self.ansi_get(s, &key, &area, get, name.is_little);
                self.session.descriptors.insert(key, area);
                r
            }
            _ => unreachable!("it is a statement of a descriptor"),
        }
    }

    /// The host variable, with places which stay after this statement: see [`Memory::lasting`].
    fn lasting_host(&self, h: &Host<M::Place>) -> Done<Host<M::Place>> {
        let lasting = |p: &M::Place| self.m.lasting(p, h.occurs);
        let value = match &h.value {
            HostValue::Item(p) => HostValue::Item(lasting(p)?),
            HostValue::Varying { length, text } => HostValue::Varying { length: lasting(length)?, text: lasting(text)? },
        };
        let indicator = h.indicator.as_ref().map(lasting).transpose()?;
        Ok(Host { value, indicator, ..h.clone() })
    }

    /// What SET DESCRIPTOR sets. `Some` with the error it ends with, and then it sets nothing.
    fn ansi_set(&mut self, o: OracleOptions, key: &(Option<usize>, String), area: &mut AnsiArea<M::Place>, set: &AnsiSet<M::Place>, is_little: bool) -> Done<Option<(i32, &'static str)>> {
        match set {
            AnsiSet::Count(number) => {
                let n = self.sql_number(number)?;
                // "The count in a dynamic GET or SET statement is less than one or greater than MAX given for descriptor allocation"
                // (Database Error Messages 19, 154-7).
                if n < 1 || n > area.most {
                    return Ok(Some(COUNT_RANGE));
                }
                area.count = n;
                area.items.resize_with(n as usize, AnsiEntry::default);
            }
            AnsiSet::Value { number, array, items } => {
                let n = self.sql_number(number)?;
                // "The value clause in a dynamic GET or SET statement is less than one or greater than MAX given for descriptor
                // allocation" (Database Error Messages 19, 154-7).
                if n < 1 || n > area.most {
                    return Ok(Some(VALUE_RANGE));
                }
                if n > area.count {
                    let place = format!("not supported: SET DESCRIPTOR {} VALUE {n}, as the manual does not tell what happens when it is above COUNT {} (Pro*COBOL Programmer's Guide 10.2, 10-11)", key.1, area.count);
                    return wrong(refused_at(self.decide("USQ037"), place));
                }
                let array = array.as_ref().map(|a| self.sql_number(a)).transpose()?;
                let what = format!("SET DESCRIPTOR {} VALUE {n}", key.1);
                if let Some(a) = array {
                    self.ansi_array(area, a, &what)?;
                }
                let count = array.unwrap_or(1) as u64;
                // "An invalid length of zero was encountered in an ANSI dynamic statement" (Database Error Messages 19, 154-7).
                for (_, _, host) in items.iter().filter(|(i, ..)| *i == AnsiItem::Length) {
                    if self.ansi_host_number(host)? == 0 {
                        return Ok(Some(NO_LENGTH));
                    }
                }
                let entry = &mut area.items[(n - 1) as usize];
                for (item, is_ref, host) in items {
                    // DATA, INDICATOR and RETURNED_LENGTH are kept for later statements.
                    let host = &if *is_ref || *item == AnsiItem::Data { self.lasting_host(host)? } else { host.clone() };
                    match item {
                        AnsiItem::Type => entry.kind = Some(self.ansi_host_number(host)? as i32),
                        AnsiItem::Length => entry.length = Some(self.ansi_host_number(host)?),
                        AnsiItem::Precision => entry.precision = Some(self.ansi_host_number(host)?),
                        AnsiItem::Scale => entry.scale = Some(self.ansi_host_number(host)?),
                        AnsiItem::NationalCharacter => entry.national = Some(self.ansi_host_number(host)?),
                        AnsiItem::CharacterSetName => entry.character_set = Some(self.host_text(&host.value)?),
                        AnsiItem::Data => {
                            entry.data = Some(if *is_ref {
                                AnsiData::Ref(host.clone())
                            } else {
                                // The values are taken as TYPE says, if it is set before DATA.
                                let typed = self.ansi_typed(o, entry.kind, host, is_little);
                                let mut values = Vec::new();
                                for at in 1..=count {
                                    values.push(self.descriptor_value(&self.ansi_sent(o, entry.kind, &typed).occurrence(at))?);
                                }
                                AnsiData::Value(typed, values)
                            })
                        }
                        AnsiItem::Indicator => {
                            entry.indicator = Some(if *is_ref {
                                AnsiNumber::Ref(host.clone())
                            } else {
                                let mut values = Vec::new();
                                for at in 1..=count {
                                    values.push(self.ansi_host_number(&host.occurrence(at))?);
                                }
                                AnsiNumber::Value(values)
                            })
                        }
                        AnsiItem::ReturnedLength => entry.returned_length = Some(host.clone()),
                        _ => unreachable!("the IR leaves out what cannot be set"),
                    }
                }
            }
        }
        Ok(None)
    }

    /// What GET DESCRIPTOR gets, and how the statement ends.
    fn ansi_get(&mut self, s: &Sql<M::Place>, key: &(Option<usize>, String), area: &AnsiArea<M::Place>, get: &AnsiGet<M::Place>, is_little: bool) -> Done<Result2> {
        let o = s.oracle.unwrap_or_default();
        let ok = Result2::default();
        match get {
            AnsiGet::Count(h) => {
                self.set_host(h, &ansi_number(area.count))?;
                Ok(ok)
            }
            AnsiGet::Value { number, array, items } => {
                let n = self.sql_number(number)?;
                // "item_number must be greater than 0" (10-11): SQL-02147.
                if n < 1 {
                    return Ok(self.ansi_error(VALUE_RANGE));
                }
                // One above WITH MAX is SQL-02147 too, "in a dynamic GET or SET statement ... greater than MAX" (Database Error Messages 19,
                // 154-7), and "no data found", as it is above COUNT (10-11): no page says which of them GET gives.
                if n > area.most {
                    let place = format!(
                        "not supported: GET DESCRIPTOR {} VALUE {n}, above its WITH MAX {}: that is SQL-02147 by the Database Error Messages 19, 154-7, and \"no data found\" by the Pro*COBOL Programmer's Guide 10.2, 10-11, as it is above COUNT too, and no page says which",
                        key.1, area.most
                    );
                    match self.decide("USQ124") {
                        Ok(Decision::Accept { value: "no-data-found", notice }) => cobaltite_rules::unspecified::note(&notice),
                        decision => return wrong(refused_at(decision, place)),
                    }
                }
                // "If item_number is greater than COUNT, the 'no data found' condition is returned" (10-11).
                if n > area.count {
                    return Ok(Result2 { ending: Ending { code: not_found(self.description, s), state: Some("02000".into()), ..Ending::default() }, ..Result2::default() });
                }
                let array = array.as_ref().map(|a| self.sql_number(a)).transpose()?;
                if let Some(a) = array {
                    self.ansi_array(area, a, &format!("GET DESCRIPTOR {} VALUE {n}", key.1))?;
                }
                let count = array.unwrap_or(1) as u64;
                let entry = &area.items[(n - 1) as usize];
                let asks_indicator = items.iter().any(|(i, _)| *i == AnsiItem::Indicator);
                // The value which a FETCH kept in an item without DATA is that of its TYPE, which is
                // to be "the external type of your host variable" (10-12): the bytes of a RAW for
                // VARRAW, RAW, LONG RAW and LONG VARRAW (`is_raw_type`), characters for the others.
                // What GET gives to a host variable of EXEC SQL VAR ... IS RAW and the like from
                // another TYPE, or to another host variable from one of them, the manual does not
                // say (Table 4-9 on 4-31 converts columns, not items). Before anything is got.
                if entry.data.is_none() && !entry.fetched.is_empty() {
                    for (_, host) in items.iter().filter(|(i, _)| *i == AnsiItem::Data) {
                        let item_raw = entry.kind.is_some_and(|c| is_raw_type(o, c));
                        let host_raw = host.handle.is_none() && host.external.as_ref().is_some_and(|e| e.kind.is_raw());
                        if item_raw != host_raw {
                            let (kind, takes) = match item_raw {
                                true => ("a RAW type", "is no host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW"),
                                false => ("no RAW type", "is a host variable of EXEC SQL VAR ... IS RAW, VARRAW, LONG RAW or LONG VARRAW"),
                            };
                            let place = format!(
                                "not supported: GET DESCRIPTOR {} VALUE {n} DATA into {}, as the item has TYPE {}, {kind}, and {} {takes}: the manual says that the TYPE is to be \
                                 the external type of the host variable, but not what GET DESCRIPTOR gives otherwise (Pro*COBOL Programmer's Guide 10.2, 10-12; Table 4-9 on 4-31)",
                                key.1,
                                host.name,
                                entry.kind.unwrap_or_default(),
                                host.name
                            );
                            return wrong(refused_at(self.decide("USQ071"), place));
                        }
                    }
                }
                // The bytes of a value which counts in characters: RETURNED_OCTET_LENGTH is "in bytes" (10-12), but not of
                // which character set; that of a host variable depends on PIC X or PIC N (26, 4.10.7), and the item has none.
                // Before anything is got. Where the FETCH gave no length, it is USQ038 as for RETURNED_LENGTH.
                let has_length = entry.fetched.iter().take(count as usize).any(|f| matches!(f, Fetched::Value { returned_length: Some(_), .. }));
                if entry.is_in_characters() && has_length && items.iter().any(|(i, _)| *i == AnsiItem::ReturnedOctetLength) {
                    let place = format!(
                        "not supported: GET DESCRIPTOR {} VALUE {n} RETURNED_OCTET_LENGTH, as the item has NATIONAL_CHARACTER 2 and no DATA: the manual says that it is the \
                         length in bytes (Pro*COBOL Programmer's Guide 10.2, 10-12), but not in which character set, which depends on the host variable, PIC X or PIC N \
                         (Pro*COBOL Developer's Guide 26, 4.10.7)",
                        key.1
                    );
                    return wrong(refused_at(self.decide("USQ093"), place));
                }
                for (item, host) in items {
                    let what = format!("{} of VALUE {n} of the descriptor {}", ansi_item_name(*item), key.1);
                    match array {
                        Some(a) => entry.fits(a, &what)?,
                        None => entry.fits(1, &what)?,
                    }
                    for at in 1..=count {
                        let h = if host.occurs.is_some() { host.occurrence(at) } else { host.clone() };
                        let name = if count > 1 { format!("GET DESCRIPTOR {} VALUE {n} {} of the element {at}", key.1, ansi_item_name(*item)) } else { format!("GET DESCRIPTOR {} VALUE {n} {}", key.1, ansi_item_name(*item)) };
                        if let Some(r) = self.ansi_get_item(s, o, entry, *item, &h, entry.fetched.get(at as usize - 1), asks_indicator, &name, is_little)? {
                            return Ok(r);
                        }
                    }
                }
                Ok(ok)
            }
        }
    }

    /// What GET DESCRIPTOR gets for one element of an item. `Some` if the statement ends so.
    #[allow(clippy::too_many_arguments)]
    fn ansi_get_item(&mut self, s: &Sql<M::Place>, o: OracleOptions, entry: &AnsiEntry<M::Place>, item: AnsiItem, host: &Host<M::Place>, fetched: Option<&Fetched>, asks_indicator: bool, what: &str, is_little: bool) -> Done<Option<Result2>> {
        let number = |v: Option<i64>| v.map(ansi_number).ok_or_else(|| ansi_not_set(what));
        match item {
            AnsiItem::Type => {
                let v = number(entry.kind.map(i64::from))?;
                self.set_host(host, &v)?;
            }
            AnsiItem::Length => {
                let v = number(entry.length)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::OctetLength => {
                let v = number(entry.octet_length)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::Precision => {
                let v = number(entry.precision)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::Scale => {
                let v = number(entry.scale)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::Nullable => {
                let v = number(entry.nullable)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::NationalCharacter => {
                let v = number(entry.national)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::InternalLength => {
                let v = number(entry.internal_length)?;
                self.set_host(host, &v)?;
            }
            AnsiItem::Name => {
                let v = entry.name.clone().ok_or_else(|| ansi_not_set(what))?;
                // That of a column of the database as its bytes (Pro*COBOL Programmer's Guide 12.2, 4-33).
                let v = match &entry.name_chars {
                    Some(chars) => self.as_received(host, &Value::Chars(chars.clone()))?,
                    None => Value::Text(v),
                };
                self.set_host(host, &v)?;
            }
            AnsiItem::CharacterSetName => {
                let v = entry.character_set.clone().ok_or_else(|| ansi_not_set(what))?;
                self.set_host(host, &Value::Text(v))?;
            }
            AnsiItem::Indicator => {
                let v = match fetched {
                    Some(Fetched::Null) => -1,
                    Some(Fetched::Value { indicator, .. }) => *indicator,
                    None => match &entry.indicator {
                        Some(AnsiNumber::Value(v)) => v.first().copied().unwrap_or(0),
                        Some(AnsiNumber::Ref(h)) => self.number(&ansi_place(h, 1))?.to_integer().and_then(|n| i64::try_from(n).ok()).unwrap_or(0),
                        None => return Err(ansi_not_set(what)),
                    },
                };
                self.set_host(host, &ansi_number(v))?;
            }
            AnsiItem::Data => match fetched {
                // "If data = NULL, but the indicator was not requested, an error is generated at runtime" (10-12).
                Some(Fetched::Null) if !asks_indicator => return Ok(Some(self.null_without_indicator(s)?)),
                Some(Fetched::Null) => {}
                Some(Fetched::Value { value, .. }) => {
                    if matches!(entry.data, Some(AnsiData::Ref(_))) {
                        return wrong(format!("not supported: {what}, as the item has REF DATA, which has the value in its host variable already (Pro*COBOL Programmer's Guide 10.2, 10-6)"));
                    }
                    if entry.data.is_none() {
                        // The value which the FETCH kept in the item, by its TYPE and LENGTH, goes
                        // into the host variable of GET as into any host variable (10-4, 10-12):
                        // characters left-justified, numbers as characters for a PIC X, cut with
                        // SQLWARN1 if they do not fit (Sample Program 12 gets a column of LENGTH 10
                        // into a PIC X(80), 10-24, 10-25).
                        let v = self.as_characters(s, host, &self.as_received(host, value)?)?;
                        match self.fitted(s, host, &v, false, false)? {
                            Some((cut, _)) => {
                                self.set_host(host, &cut)?;
                                self.truncated = true;
                            }
                            None => self.set_host(host, &v)?,
                        }
                        return Ok(None);
                    }
                    let host = &self.ansi_typed(o, entry.kind, host, is_little);
                    self.ansi_external(o, what, host, entry)?;
                    self.set_host(host, &self.as_received(host, value)?)?;
                }
                None => return wrong(format!("not supported: {what} before a FETCH")),
            },
            AnsiItem::ReturnedLength | AnsiItem::ReturnedOctetLength => {
                let v = match fetched {
                    Some(Fetched::Value { returned_length, .. }) => returned_length.ok_or_else(|| {
                        Wrong::Text(refused_at(self.decide("USQ038"), format!("not supported: {what}, as it is undefined for fixed-length character types, and not told for others (Pro*COBOL Programmer's Guide 10.2, 10-12, 10-19)")))
                    })?,
                    _ => return wrong(format!("not supported: {what} before a FETCH")),
                };
                self.set_host(host, &ansi_number(v))?;
            }
        }
        Ok(None)
    }

    /// Whether the TYPE and the LENGTH of an item are those of the host variable of its data,
    /// as Table 11-2 on page 11-12 and the datatypes of chapter 4 have them. Without them, which
    /// only TYPE_CODE=ORACLE allows (10-3), they are those of the host variable. The type code
    /// is that of Oracle, and the length that of the data.
    /// The host variable of the DATA of an item, with the external datatype which its TYPE gives it,
    /// where that has a format of bytes which PIC X(n) can hold: VARCHAR (9) and VARRAW (15) with a
    /// length field of two bytes, LONG VARCHAR (94) and LONG VARRAW (95) with one of four, RAW
    /// (23) and LONG RAW (24) as they are (Pro*COBOL Programmer's Guide 10.2, 4-6 to 4-8, Table 11-2
    /// on 11-12), DATE (12) in its 7 bytes (4-4, Table 4-3) and ROWID (11) as its text (4-6). It is
    /// then converted as EXEC SQL VAR would have it (4-34). Others are as they were.
    /// `is_little`: the order of the bytes of the machine (`AnsiDescriptor::is_little`), in which SQLLIB
    /// reads and writes the length field of 9, 15, 94 and 95: "Oracle libraries expect binary numbers to
    /// be stored in Little Endian format (machine format)" (Pro*COBOL Programmer's Guide 19c, F.1.2,
    /// GUID-5EBBE48C).
    fn ansi_typed(&self, o: OracleOptions, kind: Option<i32>, host: &Host<M::Place>, is_little: bool) -> Host<M::Place> {
        let HostValue::Item(p) = &host.value else { return host.clone() };
        if host.external.is_some() || !matches!(self.m.kind(p), Kind::Text) {
            return host.clone();
        }
        // With TYPE_CODE=ANSI an Oracle type is the negative of its code (10-3).
        let code = kind.map(|c| if o.type_code_ansi { -c } else { c });
        let external = match code {
            // NUMBER (2) is PIC X(n) in Table 11-2 on 11-12: its bytes are the internal format of
            // Oracle (4-7), as with EXEC SQL VAR ... IS NUMBER.
            Some(2) => ExternalType::Number,
            Some(9) => ExternalType::Varchar,
            Some(11) => ExternalType::Rowid,
            Some(12) => ExternalType::Date,
            Some(15) => ExternalType::Varraw,
            Some(23) => ExternalType::Raw,
            Some(24) => ExternalType::LongRaw,
            Some(94) => ExternalType::LongVarchar,
            Some(95) => ExternalType::LongVarraw,
            _ => return host.clone(),
        };
        let little_prefix = external.varying().is_some() && is_little;
        Host { external: Some(External { kind: external, length: None, precision: None, scale: None, conv_buffer: None, little_prefix }), ..host.clone() }
    }

    /// The host variable of a descriptor as its value is sent: `host` of [`Self::ansi_typed`], and a
    /// `PIC X` whose TYPE makes it VARCHAR2 (1), LONG (8) or CHARF (96), as [`Self::ansi_external`]
    /// reads TYPE, as that external datatype, so that VARCHAR2 strips the trailing blanks and LONG
    /// and CHARF keep them whatever PICX says (Pro*COBOL Programmer's Guide 10.2, 4-23, Table 10-1 on
    /// 10-3, Table 11-2 on 11-12), as with EXEC SQL VAR and the SQLDA of Method 4 (T0352). Without
    /// TYPE, PICX decides, as it decides the code too (96, or 1 with PICX=VARCHAR2).
    fn ansi_sent(&self, o: OracleOptions, kind: Option<i32>, host: &Host<M::Place>) -> Host<M::Place> {
        let HostValue::Item(p) = &host.value else { return host.clone() };
        if host.external.is_some() || !matches!(self.m.kind(p), Kind::Text | Kind::RightText) {
            return host.clone();
        }
        let code = match (o.type_code_ansi, kind) {
            (_, None) => None,
            // CHARACTER (1) of ANSI is VARCHAR2 (1) of Oracle (`ansi_external`).
            (true, Some(c)) if c > 0 => (c == 1).then_some(1),
            (true, Some(c)) => c.checked_neg(),
            (false, Some(c)) => Some(c),
        };
        let external = match code {
            Some(1) => ExternalType::Varchar2,
            Some(8) => ExternalType::Long,
            Some(96) => ExternalType::CharF,
            _ => return host.clone(),
        };
        Host { external: Some(External { kind: external, length: None, precision: None, scale: None, conv_buffer: None, little_prefix: false }), ..host.clone() }
    }

    fn ansi_external(&self, o: OracleOptions, what: &str, host: &Host<M::Place>, entry: &AnsiEntry<M::Place>) -> Done<(i32, usize)> {
        if let Some(e) = &host.external {
            return self.ansi_external_var(o, what, host, e, entry);
        }
        let no = |why: String| wrong(format!("not supported: {what}, as {why}"));
        let HostValue::Item(p) = &host.value else { return no("it is a VARCHAR, which is not supported".into()) };
        let size = self.m.size(p)?;
        let (is_text, is_binary, is_packed, is_floating, is_display) = match self.m.kind(p) {
            Kind::Text | Kind::RightText => (true, false, false, false, false),
            Kind::Number(n) => (
                false,
                matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. }) && n.scale == 0 && matches!(size, 2 | 4 | 8),
                n.repr == Repr::Packed,
                false,
                n.repr == Repr::Zoned(SignPlace::Leading),
            ),
            Kind::Floating(_) => (false, false, false, true, false),
            _ => (false, false, false, false, false),
        };
        let code = match (o.type_code_ansi, entry.kind) {
            (true, None) => return no("TYPE is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)".into()),
            (false, None) => {
                if is_text {
                    // PICX=VARCHAR2 makes PIC X VARCHAR2 (1), as it was before Pro*COBOL 8.0 (4-23, 14-25).
                    if o.picx == Picx::Varchar2 { 1 } else { 96 }
                } else if is_binary {
                    3
                } else if is_packed {
                    7
                } else if is_floating {
                    4
                } else if is_display {
                    91
                } else {
                    return no("TYPE is not set, and it cannot be derived from the host variable".into());
                }
            }
            (true, Some(c)) if c > 0 => match c {
                1 if is_text => 1,
                4 if is_binary => 3,
                3 if is_packed => 7,
                6 if is_floating => 4,
                1 => return no("CHARACTER (1) is for a character string".into()),
                4 => return no("INTEGER (4) is for a binary integer of 2, 4 or 8 bytes".into()),
                3 => return no("DECIMAL (3) is for COMP-3".into()),
                6 => return no("FLOAT (6) is for COMP-1 or COMP-2".into()),
                2 | 5 | 7 | 8 | 9 | 12 => {
                    let place = format!("not supported: {what}, as the manual does not say which COBOL datatype the ANSI type {c} of Table 10-1 on page 10-3 is for");
                    return wrong(refused_at(self.decide("USQ039"), place));
                }
                _ => return no(format!("{c} is not a type code of Table 10-1 on page 10-3")),
            },
            (_, Some(c)) => {
                let c = if o.type_code_ansi { c.checked_neg().unwrap_or(0) } else { c };
                // VARCHAR2 (1) for a PIC X(n) with any MODE: Table 11-2 on 11-12 tells which COBOL
                // datatype goes with a code ("PIC X(n) when MODE=ANSI" is the one which is VARCHAR2
                // without anything else), not which codes may be set; "you must set the type to be
                // the external type of your host variable" (10-12), and Sample Program 12, with
                // DYNAMIC=ANSI only, sets 1 for a PIC X(80) (10-22 to 10-25), as the samples of Method 4
                // do (11-16). The same in the guides of 8.1.5 to 26.
                match c {
                    1 | 8 | 11 | 96 if is_text => c,
                    3 if is_binary => 3,
                    7 if is_packed => 7,
                    4 if is_floating => 4,
                    91 if is_display => 91,
                    1 | 8 | 11 | 96 => return no(format!("the Oracle type {c} is for PIC X(n) (Table 11-2 on page 11-12)")),
                    3 => return no("INTEGER (3) is for PIC S9(n) COMP or COMP-5, of 2, 4 or 8 bytes".into()),
                    7 => return no("DECIMAL (7) is for COMP-3".into()),
                    4 => return no("FLOAT (4) is for COMP-1 or COMP-2".into()),
                    91 => return no("DISPLAY (91) is for a number with a sign of its own before it".into()),
                    2 => return no("NUMBER (2) is for PIC X(n), which holds its bytes (Table 11-2 on page 11-12, 4-7)".into()),
                    5 | 97 => return no(format!("the Oracle type {c} is for an EXEC SQL VAR statement only (Table 11-2 on page 11-12)")),
                    9 | 15 | 23 | 24 | 94 | 95 => return no(format!("the Oracle type {c} is for the bytes of PIC X(n) (4-6 to 4-8)")),
                    6 | 12 => return no(format!("the Oracle type {c} has the internal format of Oracle, which no COBOL datatype has (Table 4-3 on 4-4)")),
                    68 => return no("UNSIGNED (68) is not supported (Table 11-2 on page 11-12)".into()),
                    _ => return no(format!("{c} is not a type code of Table 11-2 on page 11-12")),
                }
            }
        };
        let length = match entry.length {
            Some(l) if l == size as i64 => size,
            Some(l) => return no(format!("LENGTH is {l}, but the host variable has {size} bytes")),
            None if o.type_code_ansi => return no("LENGTH is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)".into()),
            None => size,
        };
        Ok((code, length))
    }

    /// The TYPE and LENGTH of a host variable which EXEC SQL VAR gave an external datatype
    /// (Pro*COBOL Programmer's Guide 10.2, 4-34 to 4-36, Table 11-2 on 11-12).
    fn ansi_external_var(&self, o: OracleOptions, what: &str, host: &Host<M::Place>, e: &External, entry: &AnsiEntry<M::Place>) -> Done<(i32, usize)> {
        let no = |why: String| wrong(format!("not supported: {what}, as {why}"));
        let size = match &host.value {
            HostValue::Item(p) => self.m.size(p)?,
            HostValue::Varying { length, text } => self.m.size(length)? + self.m.size(text)?,
        };
        let prefix = match &host.value {
            HostValue::Varying { length, .. } => self.m.size(length)? as u64,
            _ => e.kind.varying().unwrap_or(0) as u64,
        };
        let effective = match e.kind.varying() {
            Some(_) => e.length.map_or(size as u64, |l| l + prefix),
            None => e.length.unwrap_or(size as u64),
        };
        let code = match (o.type_code_ansi, entry.kind) {
            (true, None) => return no("TYPE is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)".into()),
            (false, None) => match e.kind.code() {
                Some(c) => c,
                None => return no(format!("Table 4-2 gives VAR {} no code (Pro*COBOL Programmer's Guide 23)", e.kind.name())),
            },
            (true, Some(c)) if c > 0 => match c {
                1 if e.kind.is_text() || e.kind.is_raw() => 1,
                4 if matches!(e.kind, ExternalType::Integer | ExternalType::Unsigned) => 3,
                3 if e.kind == ExternalType::Decimal => 7,
                6 if e.kind == ExternalType::Float => 4,
                1 => return no(format!("CHARACTER (1) is for a character string, not for VAR {}", e.kind.name())),
                4 => return no(format!("INTEGER (4) is for a binary integer, not for VAR {}", e.kind.name())),
                3 => return no(format!("DECIMAL (3) is for COMP-3, not for VAR {}", e.kind.name())),
                6 => return no(format!("FLOAT (6) is for COMP-1 or COMP-2, not for VAR {}", e.kind.name())),
                2 | 5 | 7 | 8 | 9 | 12 => {
                    let place = format!("not supported: {what}, as the manual does not say which COBOL datatype the ANSI type {c} of Table 10-1 on page 10-3 is for");
                    return wrong(refused_at(self.decide("USQ039"), place));
                }
                _ => return no(format!("{c} is not a type code of Table 10-1 on page 10-3")),
            },
            (_, Some(c)) => {
                let c = if o.type_code_ansi { c.checked_neg().unwrap_or(0) } else { c };
                let compatible = Some(c) == e.kind.code() || (matches!(c, 1 | 8 | 11 | 96) && e.kind.is_text());
                if !compatible {
                    return no(format!("TYPE is {c}, which is not the external datatype {} of VAR", e.kind.name()));
                }
                c
            }
        };
        let length = match entry.length {
            Some(l) if l as u64 == effective => effective,
            Some(l) => return no(format!("LENGTH is {l}, but the host variable has {effective} bytes")),
            None if o.type_code_ansi => return no("LENGTH is not set, which TYPE_CODE=ANSI needs (Pro*COBOL Programmer's Guide 10.2, 10-3)".into()),
            None => effective,
        };
        Ok((code, length as usize))
    }

    /// The values of the items of a descriptor, for the bind variables of a statement, by their
    /// names. `None` for NULL. `rows`: FOR n of the statement.
    fn ansi_values(&self, o: OracleOptions, d: &AnsiDescriptor<M::Place>, text: &str, names: &[Option<String>], rows: Option<i64>) -> Done<Values> {
        let key = self.ansi_key(d)?;
        let area = self.session.descriptors.get(&key).map_or_else(|| wrong(format!("the descriptor {} is not allocated", key.1)), Ok)?;
        if names.len() as i64 != area.count {
            let place = format!("not supported: {} has {} bind variables, but the descriptor {} has COUNT {}: the manual does not tell what happens then (Pro*COBOL Programmer's Guide 10.2, 10-18)", short(text), names.len(), key.1, area.count);
            return wrong(refused_at(self.decide("USQ041"), place));
        }
        let mut out = Vec::new();
        for (i, (entry, name)) in area.items.iter().zip(names).enumerate() {
            let what = format!("the DATA of VALUE {} of the descriptor {}", i + 1, key.1);
            let Some(data) = &entry.data else { return Err(ansi_not_set(&what)) };
            let host = match data {
                AnsiData::Value(h, _) | AnsiData::Ref(h) => h,
            };
            let host = &self.ansi_typed(o, entry.kind, host, d.is_little);
            self.ansi_external(o, &what, &host.occurrence(1), entry)?;
            let count = match rows {
                Some(a) => {
                    self.ansi_array(area, a, &what)?;
                    entry.fits(a, &what)?;
                    a
                }
                None => {
                    entry.fits(1, &what)?;
                    1
                }
            };
            for at in 1..=count as u64 {
                let value = match data {
                    AnsiData::Value(_, v) => v.get(at as usize - 1).cloned().flatten(),
                    AnsiData::Ref(_) => self.descriptor_value(&self.ansi_sent(o, entry.kind, host).occurrence(at))?,
                };
                let is_null = match &entry.indicator {
                    Some(AnsiNumber::Value(v)) => v.get(at as usize - 1).is_some_and(|n| *n < 0),
                    Some(AnsiNumber::Ref(h)) => self.number(&ansi_place(h, at))?.is_negative(),
                    None => false,
                };
                let name = match (name, count) {
                    (Some(n), 1) => n.clone(),
                    (Some(n), _) => format!("{n}({at})"),
                    (None, 1) => format!("?{}", i + 1),
                    (None, _) => format!("?{}({at})", i + 1),
                };
                out.push((name, if is_null { None } else { value }));
            }
        }
        Ok(out)
    }

    /// As much of a text as has `room` characters of UTF-16, as a PIC N host variable has them ([`Executing::fitted`]),
    /// and how many it has. `None` for a value which is no text.
    fn national_fitting(&self, value: &Value, room: usize) -> Done<Option<(Value, usize)>> {
        let (mut end, mut fits, mut length) = (0, true, 0);
        let mut one = |bytes: usize, units: usize| {
            length += units;
            fits = fits && length <= room;
            if fits {
                end += bytes;
            }
        };
        Ok(match value {
            Value::Text(t) => {
                t.chars().for_each(|c| one(c.len_utf8(), c.len_utf16()));
                Some((Value::Text(t[..end].to_string()), length))
            }
            // The bytes of the character set of the client: only a code of four bytes is a surrogate pair.
            Value::Chars(c) => {
                let set = if c.0.is_ascii() { None } else { self.client_charset(false)?.map(|(_, set)| set) };
                let mut at = 0;
                while at < c.0.len() {
                    let n = nls::code_at(set, &c.0[at..]);
                    one(n, if n == 4 { 2 } else { 1 });
                    at += n;
                }
                Some((Value::Chars(Chars(c.0[..end].to_vec())), length))
            }
            _ => None,
        })
    }

    /// The lengths of a value for an item of an ANSI descriptor, whose external type is `code` and whose LENGTH is `length`. LENGTH, and so
    /// the cut, the indicator and RETURNED_LENGTH, are "in characters for NCHAR, and otherwise in bytes" (Pro*COBOL Programmer's Guide
    /// 10.2, 10-12): those of the character set of the client, as in a host variable of PIC X, but for a RAW type, whose text is taken as
    /// it is ([`Executing::fitted`]).
    fn ansi_lengths(&mut self, entry: &AnsiEntry<M::Place>, v: &Value, code: i32, length: usize, of: &str) -> Done<AnsiLengths> {
        let is_raw = matches!(code, 15 | 23 | 24 | 95);
        let national = if entry.is_in_characters() && !is_raw { self.national_fitting(v, length)? } else { None };
        let text = match v {
            _ if national.is_some() => national.as_ref().map(|(_, n)| *n),
            Value::Text(t) if is_raw || t.is_ascii() => Some(t.len()),
            Value::Text(t) => Some(self.host_bytes(t, of)?.len()),
            // A text of the database as its bytes.
            Value::Chars(c) => Some(c.0.len()),
            // The bytes of a RAW for an item of a RAW type (`ansi_raws` of to_database.rs), whose LENGTH is that of its data in
            // bytes (10-12).
            Value::Bytes(b) if is_raw => Some(b.len()),
            _ => None,
        };
        // "It is undefined for fixed-length character types" (10-12, 10-19).
        let returned = text.filter(|&n| matches!(code, 1 | 8) && n <= length).map(|n| n as i64);
        Ok(AnsiLengths { is_raw, national, text, returned })
    }

    /// Puts rows into the items of a descriptor. `false` if a NULL has no indicator, as for a
    /// host variable. `array`: FOR n of the statement.
    fn ansi_put_rows(&mut self, s: &Sql<M::Place>, o: OracleOptions, d: &AnsiDescriptor<M::Place>, rows: &[Vec<Cell>], array: Option<i64>) -> Done<bool> {
        let key = self.ansi_key(d)?;
        let mut area = self.ansi_area(&key)?;
        let r = (|| -> Done<bool> {
            if let Some(a) = array {
                self.ansi_array(&area, a, &format!("the descriptor {}", key.1))?;
                if rows.len() as i64 > a {
                    return wrong(format!("not supported: {} rows for the descriptor {}, which has FOR {a}: {}", rows.len(), key.1, short(&s.text)));
                }
            }
            // After an accepted DESCRIBE above WITH MAX (USQ161), COUNT is below 0 and there are no items:
            // no host variable is set, the cursor advances and the statement ends as the FETCH itself did.
            if area.count < 0 {
                return Ok(true);
            }
            // What the data of each item is for, which does not change from row to row.
            let mut kinds = Vec::new();
            for (j, entry) in area.items.iter().enumerate() {
                let what = format!("the DATA of VALUE {} of the descriptor {}", j + 1, key.1);
                // Without DATA the value stays in the item, by its TYPE and LENGTH, set or from
                // DESCRIBE OUTPUT, for GET DESCRIPTOR: "If there are output values in your
                // statement, set them before doing a FETCH" and "After the FETCH of the output
                // descriptor, use GET DESCRIPTOR to access the returned data" (Pro*COBOL Programmer's
                // Guide 10.2, 10-4); ANSI value semantics "makes a copy", which only REF DATA does
                // not (10-5). Sample Program 12 sets only TYPE and LENGTH before its FETCH (10-24).
                let Some(host) = entry.data.as_ref().map(|d| match d {
                    AnsiData::Value(h, _) | AnsiData::Ref(h) => h,
                }) else {
                    let (Some(c), Some(l)) = (entry.kind, entry.length) else {
                        return wrong(format!("not supported: {what}, as neither DATA nor TYPE and LENGTH are set, which the FETCH needs (Pro*COBOL Programmer's Guide 10.2, 10-4)"));
                    };
                    // The Oracle code, for RETURNED_LENGTH: with TYPE_CODE=ANSI the negative of
                    // one, and CHARACTER VARYING (12) is VARCHAR2 (10-3).
                    let code = match (o.type_code_ansi, c) {
                        (true, 12) => 1,
                        (true, c) if c < 0 => -c,
                        (true, _) => 96,
                        (false, c) => c,
                    };
                    kinds.push((code, usize::try_from(l).unwrap_or(0)));
                    match array {
                        Some(a) => entry.fits(a, &what)?,
                        None => entry.fits(1, &what)?,
                    }
                    continue;
                };
                let host = &self.ansi_typed(o, entry.kind, host, d.is_little);
                kinds.push(self.ansi_external(o, &what, &host.occurrence(1), entry)?);
                match array {
                    Some(a) => entry.fits(a, &what)?,
                    None => entry.fits(1, &what)?,
                }
            }
            // As for host variables: first what is refused for REF DATA in any row, up to a NULL which ends the FETCH.
            'rows: for (i, row) in rows.iter().enumerate() {
                let at = if array.is_some() { i as u64 + 1 } else { 1 };
                if row.len() as i64 != area.count {
                    return wrong(format!("a row of {} has {} values, but the descriptor {} has COUNT {}: {}", self.giver(), row.len(), key.1, area.count, short(&s.text)));
                }
                for (j, (entry, cell)) in area.items.iter().zip(row).enumerate() {
                    if let (Cell::Value(v), Some(_)) = (cell, &entry.returned_length) {
                        let of = format!("VALUE {} of the descriptor {}", j + 1, key.1);
                        let (code, length) = kinds[j];
                        if self.ansi_lengths(entry, v, code, length, &of)?.returned.is_none() {
                            let place = format!("not supported: RETURNED_LENGTH of {of}, as it is undefined for fixed-length character types, and not told for others (Pro*COBOL Programmer's Guide 10.2, 10-12, 10-19)");
                            return wrong(refused_at(decide("USQ038", s), place));
                        }
                    }
                    match (cell, &entry.data) {
                        (Cell::Null, Some(AnsiData::Ref(_))) if entry.indicator.is_none() && !o.unsafe_null => break 'rows,
                        (Cell::Value(v), Some(AnsiData::Ref(h))) => {
                            let mut h = self.ansi_typed(o, entry.kind, h, d.is_little).occurrence(at);
                            // REF INDICATOR is the indicator of the host variable of REF DATA (10-6, 10-7).
                            if let Some(AnsiNumber::Ref(i)) = &entry.indicator {
                                h.indicator = Some(ansi_place(i, at));
                            }
                            let given = shown_number(v);
                            let v = self.as_received(&h, v)?;
                            let cut = self.fitted(s, &h, &v, array.is_some(), false)?;
                            self.put_host(&h, cut.as_ref().map_or(&v, |(cut, _)| cut), Some(&given))?;
                        }
                        _ => {}
                    }
                }
            }
            for (i, row) in rows.iter().enumerate() {
                let at = if array.is_some() { i as u64 + 1 } else { 1 };
                for (j, (entry, cell)) in area.items.iter_mut().zip(row).enumerate() {
                    let (code, length) = kinds[j];
                    if matches!((cell, &entry.data), (Cell::Null, Some(AnsiData::Ref(_)))) && entry.indicator.is_none() {
                        // REF DATA is the host variable itself (10-6): as for one without an indicator. Any other item
                        // keeps the NULL, and only GET of its DATA without INDICATOR is the error (10-12, 10-13).
                        if !o.unsafe_null {
                            return Ok(false);
                        }
                        if let Some(AnsiData::Ref(h)) = &entry.data {
                            let p = ansi_place(h, at);
                            let why = "a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)";
                            self.item_not_known(&p, why)?;
                        }
                        ansi_put(entry, Fetched::Null, i, array.is_some());
                        continue;
                    }
                    match cell {
                        Cell::Datetime(_) => unreachable!("answers with dates are refused without OpenESQL"),
                        Cell::Boolean(_) => unreachable!("answers with true or false are refused for descriptors"),
                        Cell::Null => {
                            if let Some(AnsiData::Ref(h)) = &entry.data {
                                let h = self.ansi_typed(o, entry.kind, h, d.is_little).occurrence(at);
                                self.null_into(&h)?;
                            }
                            ansi_put(entry, Fetched::Null, i, array.is_some());
                            if let Some(AnsiNumber::Ref(h)) = &entry.indicator {
                                let p = ansi_place(h, at);
                                self.set_place(&p, &ansi_number(-1))?;
                            }
                        }
                        Cell::Value(v) => {
                            let text = match v {
                                Value::Text(t) => Some(t),
                                _ => None,
                            };
                            let of = format!("VALUE {} of the descriptor {}", j + 1, key.1);
                            let AnsiLengths { is_raw, national, text: text_length, returned: returned_length } = self.ansi_lengths(entry, v, code, length, &of)?;
                            let is_cut = text_length.is_some_and(|n| n > length);
                            // Refused above where there is none.
                            if let (Some(h), Some(n)) = (&entry.returned_length, returned_length) {
                                self.set_place(&ansi_place(h, at), &ansi_number(n))?;
                            }
                            if let Some(AnsiData::Ref(h)) = &entry.data {
                                let mut h = self.ansi_typed(o, entry.kind, h, d.is_little).occurrence(at);
                                // REF INDICATOR is the indicator of the host variable of REF DATA (10-6, 10-7).
                                if let Some(AnsiNumber::Ref(i)) = &entry.indicator {
                                    h.indicator = Some(ansi_place(i, at));
                                }
                                let v = &self.as_received(&h, v)?;
                                let indicated = match self.fitted(s, &h, v, array.is_some(), false)? {
                                    Some((cut, length)) => {
                                        let indicated = self.cut_indicated(&h, length, false)?;
                                        self.set_host(&h, &cut)?;
                                        self.truncated = true;
                                        indicated
                                    }
                                    None => {
                                        self.set_host(&h, v)?;
                                        0
                                    }
                                };
                                if let Some(i) = &h.indicator {
                                    self.set_place(i, &ansi_number(indicated as i64))?;
                                }
                                ansi_put(entry, Fetched::Value { value: v.clone(), indicator: indicated as i64, returned_length }, i, array.is_some());
                            } else {
                                // The value is kept for GET DESCRIPTOR, cut to the length of the item.
                                let value = match (text, is_cut) {
                                    (_, true) if national.is_some() => {
                                        self.truncated = true;
                                        national.map_or_else(|| v.clone(), |(cut, _)| cut)
                                    }
                                    (_, true) if matches!(v, Value::Chars(_)) => {
                                        let Value::Chars(c) = v else { unreachable!("bytes of a text") };
                                        let set = if c.0.is_ascii() { None } else { self.client_charset(false)?.map(|(_, set)| set) };
                                        let (n, _) = nls::fitting(set, &c.0, length);
                                        self.truncated = true;
                                        Value::Chars(Chars(c.0[..n].to_vec()))
                                    }
                                    (_, true) if matches!(v, Value::Bytes(_)) => {
                                        let Value::Bytes(b) = v else { unreachable!("the bytes of a RAW") };
                                        self.truncated = true;
                                        Value::Bytes(b[..length].to_vec())
                                    }
                                    (Some(t), true) => {
                                        self.truncated = true;
                                        Value::Text(if is_raw { prefix_bytes(t, length).to_string() } else { self.cut_text(t, length, &of)?.0 })
                                    }
                                    _ => v.clone(),
                                };
                                let cut_from = if is_cut { text_length.map_or(0, |n| n as i128) } else { 0 };
                                if let Some(AnsiNumber::Ref(h)) = &entry.indicator {
                                    self.put_cut_length(&ansi_place(h, at), cut_from, false)?;
                                }
                                let indicator = indicated_length(cut_from) as i64;
                                ansi_put(entry, Fetched::Value { value, indicator, returned_length }, i, array.is_some());
                            }
                        }
                    }
                }
            }
            Ok(true)
        })();
        self.session.descriptors.insert(key, area);
        r
    }

    /// What DESCRIBE INPUT | OUTPUT puts into a descriptor (Pro*COBOL Programmer's Guide 10.2,
    /// 10-15, 10-16).
    /// `Some` with the error it ends with.
    fn ansi_describe(&mut self, s: &Sql<M::Place>, d: &AnsiDescriptor<M::Place>, is_input: bool, text: &str, columns: Option<&[Column]>) -> Done<Option<(i32, &'static str)>> {
        let key = self.ansi_key(d)?;
        let mut area = self.ansi_area(&key)?;
        let r = (|| -> Done<Option<(i32, &'static str)>> {
            let items: Vec<AnsiEntry<M::Place>> = if is_input {
                // "Only COUNT and NAME are implemented for bind variables in this version" (10-16).
                let (names, outputs, strange) = binds(text);
                if !outputs.is_empty() || strange {
                    let place = format!("not supported: DESCRIBE INPUT of {}, which has RETURNING ... INTO: the manual does not say whether its bind variables are those of the input descriptor (Pro*COBOL Programmer's Guide 10.2, 10-15)", short(text));
                    return wrong(refused_at(decide("USQ043", s), place));
                }
                names.into_iter().map(|name| AnsiEntry { name, ..AnsiEntry::default() }).collect()
            } else {
                let Some(columns) = columns else {
                    return wrong(format!("the description of the input needs an answer with `columns` for {}", short(&s.text)));
                };
                let mut items = Vec::new();
                for c in columns {
                    let Some(o) = &c.oracle else {
                        return wrong(format!("the description of the input needs `oracle-type` and `oracle-length` for the column {} of {}", c.name, short(&s.text)));
                    };
                    // "The default size is set at 128" (10-20): in bytes of the character set of
                    // the client, cut before a character, for a name which the database gave.
                    let name_chars = match &c.name_chars {
                        Some(chars) => {
                            let set = if chars.0.is_ascii() { None } else { self.client_charset(false)?.map(|(_, set)| set) };
                            let (n, _) = nls::fitting(set, &chars.0, 128);
                            Some(Chars(chars.0[..n].to_vec()))
                        }
                        None => None,
                    };
                    let name: String = match &name_chars {
                        Some(chars) => self.shown(chars),
                        None => c.name.chars().scan(0, |size, c| {
                            *size += c.len_utf8();
                            (*size <= 128).then_some(c)
                        }).collect(),
                    };
                    items.push(AnsiEntry {
                        name_chars,
                        kind: Some(o.kind),
                        length: Some(o.length),
                        octet_length: o.octet_length,
                        precision: o.precision,
                        scale: o.scale,
                        nullable: o.nullable,
                        name: Some(name),
                        character_set: o.character_set.clone(),
                        national: o.national,
                        internal_length: o.internal_length,
                        ..AnsiEntry::default()
                    });
                }
                items
            };
            if items.len() as i64 > area.most {
                let n = items.len();
                let place = if is_input {
                    format!(
                        "not supported: DESCRIBE INPUT of {n} place-holders into the descriptor {}, which has WITH MAX {}: Sample Program 12 reads a COUNT below 0 after it, and no page tells what the descriptor holds then (Pro*COBOL Programmer's Guide 10.2, 10-22 to 10-23)",
                        key.1, area.most
                    )
                } else {
                    format!(
                        "not supported: DESCRIBE OUTPUT of {n} columns into the descriptor {}, which has WITH MAX {}: the pages disagree on what it leaves (Pro*COBOL Programmer's Guide 10.2, 10-22 to 10-23, Sample Program 12: COUNT below 0; Database Error Messages 19, 154-7: SQL-02149)",
                        key.1, area.most
                    )
                };
                match self.decide("USQ161") {
                    Ok(Decision::Accept { value: "minus-n", notice }) => {
                        cobaltite_rules::unspecified::note(&notice);
                        area.count = -(n as i64);
                        area.items = Vec::new();
                        return Ok(None);
                    }
                    decision => return wrong(refused_at(decision, place)),
                }
            }
            area.count = items.len() as i64;
            area.items = items;
            Ok(None)
        })();
        self.session.descriptors.insert(key, area);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which texts of a column are a number for a numeric host variable, and the errors of the others (Pro*COBOL Programmer's Guide 10.2,
    /// 4-31): each line of texts-into-numbers.tsv. In Java: `texts_into_numbers_as_in_rust_4_31` of cobaltite-java.
    #[test]
    fn texts_into_numbers_4_31() {
        let mut lines = 0;
        for line in include_str!("sql/texts-into-numbers.tsv").lines().filter(|l| !l.starts_with('#')) {
            let [column, release, decimal, text, expected] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
            let of = match column {
                "CHAR" | "VARCHAR2" | "NVARCHAR2" => database::ColumnType::Text,
                "DATE" => database::ColumnType::NoNumber("DATE"),
                "RAW" => database::ColumnType::NoNumber("BINARY"),
                "ROWID" | "UROWID" => database::ColumnType::Unknown("ROWID or UROWID"),
                "LONG" => database::ColumnType::Unknown("LONG"),
                "CLOB" | "NCLOB" => database::ColumnType::NoNumber("CLOB"),
                "BFILE" => database::ColumnType::NoNumber("BFILE"),
                _ => database::ColumnType::Other,
            };
            let columns = database::Columns { release: release.parse().unwrap(), decimal: decimal.chars().next(), types: vec![of] };
            // Bytes as the database gives them: the character set of NLS_LANG, and each byte in hexadecimal.
            let text = match text.strip_prefix('|').and_then(|t| t.strip_suffix('|')) {
                Some(t) => t.to_string(),
                None => {
                    let (set, bytes) = text.split_once(' ').unwrap();
                    let bytes = bytes.split(' ').map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
                    database::Texts(Some(nls::Charset::of(set).unwrap())).shown(&database::Chars(bytes))
                }
            };
            let got = column_of_no_number(columns.release, of, ":N", "SELECT").map(|m| match m {
                Some(message) => {
                    let name = message.strip_prefix("ORA-00932: expression is of data type ").and_then(|m| m.strip_suffix(", which is incompatible with expected data type NUMBER"));
                    Some(format!("ORA 932 {}", name.unwrap()))
                }
                None => None,
            });
            let got = got.and_then(|of_type| match of_type {
                Some(got) => Ok(got),
                None => number_of_column(&columns, 0, &text, ":N", "SELECT").map(|n| match n {
                    Ok(Value::Number(n)) => format!("= {}", written(n)),
                    Ok(v) => format!("{v:?}"),
                    Err(e) => {
                        assert_eq!((e.state.as_deref(), &e.message), (Some("99999"), &None));
                        assert!(e.message_not_known.is_some());
                        format!("ORA {}", -e.code)
                    }
                }),
            });
            let got = got.unwrap_or_else(|why| match expected.strip_prefix("refused: ") {
                Some(part) if why.contains(part) => expected.to_string(),
                _ => why,
            });
            assert_eq!(got, expected, "{line}");
            lines += 1;
        }
        assert_eq!(lines, 72);
    }

    /// Which `?` of a dynamic statement is a placeholder: not that of a PATTERN of MATCH_RECOGNIZE, a quantifier
    /// (row_pattern_quantifier::= of SELECT, SQL Language Reference 26, page 62 of chapter 19), nor one in a text literal, a quoted
    /// name or a comment ("Text Literals", "Comments"). In `run` and in Java:
    /// `question_marks_of_dynamic_sql_which_are_no_placeholders` of cobaltite-interp.
    #[test]
    fn question_marks_which_are_no_placeholders() {
        for (text, count) in [
            ("SELECT * FROM T MATCH_RECOGNIZE (PATTERN (A? (B?? | C{2,3}?)) DEFINE A AS A.K = ?) WHERE K = ?", 2),
            ("select * from t match_recognize (measures f(?) as n pattern /* ? */ (a?) define a as a.k = 1)", 1),
            ("SELECT * FROM (SELECT * FROM T MATCH_RECOGNIZE (PATTERN (A?) DEFINE A AS K = ?)) MATCH_RECOGNIZE (PATTERN (B?) DEFINE B AS K = ?)", 2),
            ("SELECT PATTERN (?) FROM T", 1),
            ("SELECT * FROM T MATCH_RECOGNIZE (PATTERN (A) DEFINE A AS PATTERN (?) = 1)", 1),
            ("SELECT '?', 'it''s ?', q'[it's ?]', nq'!?'!', \"?\" FROM T -- ?\nWHERE /* ? */ K = ?", 1),
            // The parenthesis of a pattern which has no end: no pattern.
            ("SELECT * FROM T MATCH_RECOGNIZE (PATTERN (A?", 1),
        ] {
            assert_eq!(binds(text), (vec![None; count], vec![], false), "{text}");
            assert_eq!(oracle_binds(text), (vec![("?".to_string(), None); count], false), "{text}");
        }
    }

    /// A level which a statement carries and the policy does not know is refused at its place as a
    /// defect of Cobaltite, not a panic (docs/unspecified-behaviour.md); a known one is taken.
    #[test]
    fn unknown_level_of_a_statement_is_a_defect() {
        let text = refused_at(decide_at("USQ031", &[("USQ031".into(), "often".into())]), "not supported: X".into());
        assert_eq!(text, "not supported: X (USQ031: the statement carries the level \"often\", which is not a level of the policy, which is a defect of Cobaltite)");
        assert!(matches!(decide_at("USQ031", &[("USQ031".into(), "unguaranteed".into())]), Ok(Decision::Refuse(_))));
    }

    /// What the database gives as the bytes of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33)
    /// goes into a host variable of characters strictly (T0271 S2b): bytes which are no character,
    /// or a code which is not the only one of its character, are refused, as the character is not
    /// known. A PIC N host variable is sent as a national text (`BindKind::National`, T0282).
    #[test]
    fn pic_n_with_the_bytes_of_nls_lang_4_33() {
        let s = nls::Charset::ShiftJis { tilde: false };
        let sjis = || Some(("JA16SJIS".to_string(), s));
        assert_eq!(text_received(sjis(), &Chars(b"\x82\xA0\x81\xE0".to_vec()), "N").as_deref(), Ok("\u{3042}\u{2252}"));
        let e = text_received(sjis(), &Chars(b"\x82\xA0\x87\x90".to_vec()), "N").unwrap_err();
        assert!(e.starts_with("not supported: the bytes X'8790' which the database gives for N, which are no character of JA16SJIS"), "{e}");
        let e = text_received(sjis(), &Chars(b"A\x85".to_vec()), "N").unwrap_err();
        assert!(e.contains("the bytes X'85' which the database gives for N"), "{e}");
        // UTF-8: U+FFFD of its own bytes X'EFBFBD' is a character.
        assert_eq!(text_received(Some(("AL32UTF8".into(), nls::Charset::Al32Utf8)), &Chars("\u{FFFD}".as_bytes().to_vec()), "N").as_deref(), Ok("\u{FFFD}"));
    }

    /// SQLERRMC and CALL "SQLGLM" get the message of an error in the bytes of NLS_LANG, cut before
    /// a character (Pro*COBOL Programmer's Guide 12.2, 4-33; 19, 8.3.4.4, 8-11; 10.2, 8-9, 8-10):
    /// the bytes which the database gave as they are, X'8790' too; a message of the answers of
    /// the description encoded strictly, where a character of the private use planes is only a
    /// character which JA16SJIS does not have, which Oracle puts as its replacement character
    /// X'8148' (the module sql/nls.rs).
    #[test]
    fn messages_in_the_bytes_of_nls_lang_8_9() {
        let d = Description::parse("format = 1\nenvironment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }", "in.toml", std::path::Path::new("")).unwrap();
        let given = Chars(b"ORA-1: \x82\xA0\x87\x90\x85".to_vec());
        assert_eq!(message_start_in(&d, "", Some(&given), 70).unwrap(), b"ORA-1: \x82\xA0\x87\x90\x85");
        assert_eq!(message_start_in(&d, "", Some(&given), 10).unwrap(), b"ORA-1: \x82\xA0");
        assert_eq!(message_start_in(&d, "", Some(&given), 8).unwrap(), b"ORA-1: ");
        assert_eq!(message_start_in(&d, "ORA-1: \u{3042}", None, 70).unwrap(), b"ORA-1: \x82\xA0");
        assert_eq!(message_start_in(&d, "ORA-1: \u{100041}", None, 70).unwrap(), b"ORA-1: \x81\x48");
    }

    /// The examples of Table 4-13 on 4-38 of the Pro*COBOL Programmer's Guide 10.2.
    #[test]
    fn numbers_of_oracle() {
        let cases: [(i128, &[u8]); 6] = [
            (5, &[193, 6]),
            (-5, &[62, 96, 102]),
            (2767, &[194, 28, 68]),
            (-2767, &[61, 74, 34, 102]),
            (100000, &[195, 11]),
            (1234567, &[196, 2, 24, 46, 68]),
        ];
        for (n, bytes) in cases {
            assert_eq!(oracle_number_bytes(Decimal::new(n, 0)).as_deref(), Ok(bytes), "{n}");
            assert_eq!(oracle_number_of(bytes).map(written), Ok(n.to_string()), "{n}");
        }
        assert_eq!(oracle_number_bytes(Decimal::new(0, 0)), Ok(vec![128]));
        assert_eq!(oracle_number_bytes(Decimal::new(125, 2)), Ok(vec![193, 2, 26]));
        assert_eq!(oracle_number_of(&[193, 2, 26]).map(written).as_deref(), Ok("1.25"));
        assert_eq!(oracle_number_bytes(Decimal::new(5, 3)), Ok(vec![191, 51]));
        assert_eq!(oracle_number_of(&[191, 51]).map(written).as_deref(), Ok("0.005"));
        assert!(oracle_number_of(&[193, 0]).is_err());
    }

    /// Table 4-3 on 4-4, and the epoch, January 1, 4712 B.C.E.
    #[test]
    fn dates_of_oracle() {
        assert_eq!(oracle_date_bytes("1994-10-17 13:23:12"), Ok([119, 194, 10, 17, 14, 24, 13]));
        assert_eq!(oracle_date_of(&[119, 194, 10, 17, 14, 24, 13]).as_deref(), Ok("1994-10-17 13:23:12"));
        assert_eq!(oracle_date_bytes("-4712-01-01"), Ok([53, 88, 1, 1, 1, 1, 1]));
        assert_eq!(oracle_date_of(&[53, 88, 1, 1, 1, 1, 1]).as_deref(), Ok("-4712-01-01 00:00:00"));
        assert!(oracle_date_bytes("1994-13-01").is_err());
    }

    /// A NUMBER into a character host variable (Pro*COBOL Programmer's Guide 12.2, 4-8): the digits
    /// if they fit, else the form of the example, 123456789 as 1.2E08 in 6 characters; refused where
    /// the guides do not show it.
    #[test]
    fn numbers_as_characters() {
        let d = |t: &str| Decimal::parse(t).unwrap();
        assert_eq!(number_as_characters(d("123456789"), 6).as_deref(), Ok("1.2E08"));
        assert_eq!(number_as_characters(d("123412345"), 8).as_deref(), Ok("1.234E08"));
        assert!(number_as_characters(d("123456789"), 8).is_err());
        assert_eq!(number_as_characters(d("100000000"), 6).as_deref(), Ok("1.0E08"));
        assert_eq!(number_as_characters(d("-123456789"), 7).as_deref(), Ok("-1.2E08"));
        assert_eq!(number_as_characters(d("123456789"), 9).as_deref(), Ok("123456789"));
        assert_eq!(number_as_characters(d("3"), 5).as_deref(), Ok("3"));
        assert_eq!(number_as_characters(d("0"), 1).as_deref(), Ok("0"));
        assert_eq!(number_as_characters(d("12.50"), 4).as_deref(), Ok("12.5"));
        assert_eq!(number_as_characters(d("-1.25"), 5).as_deref(), Ok("-1.25"));
        // Without a 0 before the point (oci-4.txt).
        assert_eq!(number_as_characters(d("0.5"), 5).as_deref(), Ok(".5"));
        assert_eq!(number_as_characters(d("-0.5"), 5).as_deref(), Ok("-.5"));
        // Not shown: digits after the point cut or rounded, 125000000 in 6 as
        // 1.2E08 or 1.3E08, and a host variable shorter than d.dEdd.
        assert!(number_as_characters(d("1.25"), 3).is_err());
        assert!(number_as_characters(d("125000000"), 6).is_err());
        assert!(number_as_characters(d("123456789"), 5).is_err());
    }

    /// Digits after the point which a numeric host variable has no room for (Pro*COBOL Programmer's
    /// Guide 10.2 and 12.2, 4-5): cut for INTEGER and DECIMAL, and for DISPLAY as measured (oci-4.txt, oci-13.txt).
    #[test]
    fn numbers_without_decimals() {
        let d = |t: &str| Decimal::parse(t).unwrap();
        let number = |repr: Repr, scale: i32| Number { repr, digits: 7, scale, signed: true, signs: Signs::default() };
        let cut = |n: &str, repr: Repr, scale: i32| {
            let d = without_decimals(d(n), &number(repr, scale));
            (d.value, d.scale)
        };
        assert_eq!(cut("1.239", Repr::Packed, 2), (123, 2));
        assert_eq!(cut("-12.9", Repr::Binary, 0), (-12, 0));
        assert_eq!(cut("1.20", Repr::Zoned(SignPlace::Trailing), 1), (12, 1));
        assert_eq!(cut("1.5", Repr::Packed, 2), (15, 1));
        // A DISPLAY with its sign before the digits is cut (91), the others are rounded (152, 154, 172; oci-13.txt).
        assert_eq!(cut("1.29", Repr::Zoned(SignPlace::Leading), 1), (12, 1));
        for place in [SignPlace::Trailing, SignPlace::First, SignPlace::Last] {
            for (n, scale, expected) in [
                ("1.29", 1, 13), ("1.25", 1, 13), ("-1.25", 1, -13), ("1.24", 1, 12), ("2.5", 0, 3), ("99.9", 0, 100), ("0.015", 2, 2),
                ("0.5", 0, 0), ("0.9994", 0, 0), ("-0.9994", 0, 0), ("0.9995", 0, 1), ("-0.9995", 0, -1), ("0.9899999999", 0, 0),
                ("0.0051", 2, 0), ("0.009994", 2, 0), ("0.009995", 2, 1),
            ] {
                assert_eq!(cut(n, Repr::Zoned(place), scale), (expected, scale), "{place:?} {n}");
            }
        }
        // The first 38 digits of 1E-20/3.
        let tiny = Decimal::new(33333333333333333333333333333333333333, 58);
        assert_eq!(without_decimals(tiny, &number(Repr::Packed, 4)).value, 0);
        assert_eq!(decimal_at_scale(tiny, 2).map(|d| (d.value, d.scale)), Some((0, 2)));
    }
}

/// RETURNING ... INTO of more rows than one into host variables which are not tables. The server
/// returns each row (into bind arrays, SQL Language Reference 23, returning_clause; ODPI-C gets them
/// all, with no error), and what the host variables get then is of SQLLIB, which no Pro*COBOL
/// Programmer's Guide tells: 8.0.5 has no RETURNING; 8.1.5 to 26 were checked, "DML Returning
/// Clause" (10.2, 5-7; 23, 5.3.3) and DELETE, INSERT and UPDATE of Appendix E (10.2, E-24, E-42,
/// E-65). Nor do the Pro*C/C++ guides of the same runtime (DML Returning Clause of 19c and 23ai, Host
/// Arrays of 8.0 to 19c), where SELECT_ERROR and SQL-02112 are for SELECT only; OCI (9.2, 19c, "Array
/// Interface for DML RETURNING Statements") gives OCI_SUCCESS_WITH_INFO for it, but not what SQLLIB
/// makes of that. The full list: docs/using/input/README.md.
pub(crate) const RETURNING_ROWS: &str = "not supported: RETURNING of more than one row into host variables which are not tables, as no Pro*COBOL Programmer's Guide (8.1.5 to 26; 10.2, 5-7, E-24, E-42, E-65) tells what they get then";

/// Where a scrollable cursor of Pro*COBOL is after a FETCH which does not get its row: OCI gives
/// OER(1403) (OCI Programmer's Guide 19c, OCIStmtFetch2) and tells no more; nor do the Pro*C/C++
/// Programmer's Guide 19c (6.6.1.3, 8.4.4) and the Pro*COBOL Programmer's Guide 23 (5.6.1.3).
/// With a database it is not Oracle's either: ODPI-C, by which Cobaltite reaches it, keeps its own
/// count of the rows, which such a FETCH leaves as it was, and makes NEXT, PRIOR, CURRENT and
/// RELATIVE from that count (dpiStmt_scroll), so that Oracle Free gave NOT FOUND for CURRENT and
/// then row 4 for PRIOR after a NEXT beyond the 5 rows.
pub(crate) fn beyond_rows(name: &str) -> String {
    format!("not supported: where the cursor {name} is after a FETCH beyond its rows, which no guide tells (OCI Programmer's Guide 19c, OCIStmtFetch2; Pro*C/C++ Programmer's Guide 19c, 6.6.1.3; Pro*COBOL Programmer's Guide 23, 5.6.1.3)")
}
