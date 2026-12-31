//! A description of the input of a program, as it is in a `.toml` file: what
//! ACCEPT gets, where files are, what the first program is called with, the
//! date and time, what programs do which are not there, and what a database
//! answers.
//!
//! What a description does not tell is an error as soon as a program needs it.
//! Whatever else should happen has to be chosen in the file.

pub mod cics;
pub mod executing;
mod clock;
pub mod dli;
pub mod given;
pub mod markup;
pub mod mq;
pub mod opentp1;
pub mod screens;
pub mod services;
pub mod sql;

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_mcs::{names, Configuration, From, Local, Started};
use cobaltite_rules::{check_format, line_at, Problem};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::screen::Key;
use cobaltite_runtime::Decimal;
pub use cics::{Cics, DataSet, Entered, Forced, Input, Queue, Retrieve};
use toml_edit::{Document, Item, TableLike, Value as Toml};

pub use clock::Time;

/// The date and time for the message control system.
pub fn moment(now: &Now) -> cobaltite_mcs::Moment {
    cobaltite_mcs::Moment { date: (now.date() % 1_000_000) as u32, time: now.time() as u32 }
}

/// The version of the format of descriptions. It goes up when files would mean
/// something else than before.
pub const FORMAT: i64 = 1;

#[derive(Clone, Debug)]
pub struct Description {
    /// What it calls itself, or else its path.
    pub name: String,
    pub accept: Option<Accept>,
    /// What is typed for each ACCEPT on the screen.
    pub keys: Option<Vec<Vec<Key>>>,
    pub now: Option<Clock>,
    /// The seconds which pass each time the program asks for the time.
    pub tick: u32,
    pub communication: Option<Messages>,
    /// What CICS gives.
    pub cics: Option<Cics>,
    /// What IMS gives: the PCBs, the databases and the messages.
    pub ims: Option<Rc<dli::Ims>>,
    /// What the program is called with.
    pub arguments: Option<Vec<String>>,
    /// The environment variables. `None` for one which is not there.
    pub environment: BTreeMap<String, Option<String>>,
    /// What switches are at first; those after them are off.
    pub switches: Option<Vec<bool>>,
    /// The switch for USE FOR DEBUGGING.
    pub debugging: Option<bool>,
    /// The paths of files, by what is after ASSIGN.
    pub files: BTreeMap<String, PathBuf>,
    /// Others are found as without a description.
    pub has_other_files: bool,
    /// PARM of the job control.
    pub parm: Option<String>,
    pub parameters: Vec<Parameter>,
    pub calls: Vec<Call>,
    pub sql: Vec<Answer>,
    /// For SQL statements without an answer, if they do not get anything.
    pub other_sql: Option<Ending>,
    /// The error maps of OpenESQL which ERRORMAP names, each with its records as the .emap file has them
    /// (SQL エラー マッピング, GUID-7736738D of Visual COBOL 11.0).
    pub error_maps: BTreeMap<String, Vec<MapRecord>>,
    /// The files of BFILEs of Pro*COBOL, which the server has (Pro*COBOL Programmer's Guide 10.2, 13-1, 13-6).
    pub bfiles: Vec<Bfile>,
    /// The SQLCODE if there are no more rows, if the description says it.
    pub not_found: Option<i32>,
    /// The database which executes the SQL statements, in place of `sql` and `other-sql`.
    pub database: Option<Database>,
    /// What executes the calls of the MQI of IBM MQ, `[mq]` (communication.md, "IBM MQ: the mode \"ibm-mq\"").
    pub mq: Option<mq::Mq>,
    /// What the programs of Hitachi OpenTP1 give, `[opentp1]` (input/README.md, "OpenTP1").
    pub opentp1: Option<opentp1::OpenTp1>,
    /// Its text and the folder of its paths, from which `cics` is read again in the encoding of the program: see
    /// [`Description::with_cics_in`].
    source: Rc<str>,
    folder: PathBuf,
}

#[derive(Clone, Debug)]
pub enum Accept {
    /// Reads the standard input.
    Standard,
    Lines(Vec<String>),
}

#[derive(Clone, Copy, Debug)]
pub enum Clock {
    Computer,
    /// It stays the same while the program is executed.
    Stopped(Now),
}

/// What is put into an item.
#[derive(Clone, Debug)]
pub enum Value {
    Text(String),
    Number(Decimal),
    /// A NUMBER of Oracle which is not among the numbers of a description for COBOL items: 1/3 has 40 digits.
    Long(LongNumber),
    /// As they are, for any kind of item.
    Bytes(Vec<u8>),
    /// For Pro*COBOL, a text of CHAR data which a database gave: the bytes of the character set
    /// of the connection, that of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33;
    /// GUID-372A5104), which go into a character host variable as they are. The description
    /// itself never has it.
    Chars(sql::database::Chars),
}

/// A NUMBER of Oracle with more digits than a [`Decimal`] keeps: it has "up to 20 base-100 digits, which is equivalent to 39 or 40
/// decimal digits depending on the position of the decimal point" (SQL Language Reference 10.2, 2-10; the same in 19 and 23, NUMBER
/// Data Type). A row of an answer also has one of up to 38 digits so, if it is outside those which COBOL has (1e38, 1e-40).
#[derive(Clone, Debug)]
pub struct LongNumber {
    /// Its first 38 digits, without those after them: cut, not rounded, so that cutting it again for an item is cutting it once.
    pub cut: Decimal,
    /// Whether `cut` lacks digits which it has.
    pub is_cut: bool,
    /// All its digits, without an exponent.
    pub text: String,
}

/// `NAME OF GROUP (1, 2)`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemName {
    /// As it is written.
    pub text: String,
    /// The rest is in upper case.
    pub name: String,
    pub groups: Vec<String>,
    pub subscripts: Vec<u64>,
}

/// What the first program is called with.
#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    /// For all of it.
    pub value: Option<Value>,
    /// For items in it.
    pub values: Vec<(ItemName, Value)>,
    /// What is in the rest of it.
    pub rest: Option<Rest>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Spaces,
    LowValues,
    /// Zeros in numbers, and spaces in others.
    Initialized,
    /// Not known: the bytes which `values` do not give can only be moved on as characters, as
    /// into the text of a dynamic SQL statement, which is then known only in part.
    Unknown,
}

/// What a program does which is not there.
#[derive(Clone, Debug)]
pub struct Call {
    pub program: String,
    /// The line in the file.
    pub line: u32,
    /// It does so every time from here on, not only once.
    pub repeats: bool,
    pub does: Does,
}

#[derive(Clone, Debug)]
pub enum Does {
    /// It sets these items of the program which calls it.
    /// `returns` is for the item after RETURNING.
    Returns { sets: Vec<(ItemName, Value)>, return_code: Option<Decimal>, returns: Option<Value> },
    /// It cannot be called, as for ON EXCEPTION.
    IsMissing,
}

/// What an SQL statement gives.
#[derive(Clone, Debug)]
pub struct Answer {
    /// See [`words`].
    statement: Vec<String>,
    /// It is only for when these are in the host variables. Their names are in upper case.
    pub with: Vec<(String, Cell)>,
    /// The line in the file.
    pub line: u32,
    pub repeats: bool,
    pub rows: Option<Rc<[Vec<Cell>]>>,
    /// What DESCRIBE tells.
    pub columns: Option<Vec<Column>>,
    /// Whether the SQLCODE is written there.
    pub tells_code: bool,
    /// The host variables which a CALL or a block of PL/SQL sets; `None` is NULL, which sets the
    /// indicator to -1 (Pro*COBOL Programmer's Guide 10.2, 6-2).
    pub sets: Vec<(ItemName, Option<Value>)>,
    /// What a stored procedure of OpenESQL gave back through ODBC: the place in the host variables of the statement
    /// (`Sql::uses`) of each which gets a value, and its element from 1 on for one of a host table. One host variable can stand
    /// for several parameters, each with an indicator of its own, which its name would not tell apart.
    pub back: Vec<(usize, Option<u64>, Option<Value>)>,
    /// Those of `sets` whose value the pages call undefined, by the name of the host variable: after a block of the interpreter of PL/SQL
    /// (UPL002, [`sql::database::Database::undefined_binds`]).
    pub undefined: Vec<String>,
    /// Pro*COBOL: the cursor variables which a block of PL/SQL opens, with the rows of their
    /// queries (Pro*COBOL Programmer's Guide 10.2, 6-23 to 6-25).
    pub opens: Vec<(ItemName, Rc<[Vec<Cell>]>)>,
    /// OpenESQL: the result sets after that of `rows`, which GET NEXT RESULT SET gives one after
    /// the other (Visual COBOL 11.0, GET NEXT RESULT SET).
    pub result_sets: Vec<Rc<[Vec<Cell>]>>,
    pub ending: Ending,
}

/// A column of a query, as an SQLDA of Db2 has it.
#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    /// For Pro*COBOL, the name as the database gave it, in the bytes of the character set of the
    /// connection (see [`Value::Chars`]); `None` for the answers of the description.
    pub name_chars: Option<sql::database::Chars>,
    /// SQLTYPE and SQLLEN
    pub kind: i32,
    pub length: i32,
    /// For a DECIMAL column of OpenESQL through ODBC: the precision and the scale, which DESCRIBE puts
    /// into the first and the second byte of SQLLEN (HRDBRHESQL18 of Visual COBOL 11.0).
    pub precision_scale: Option<(u8, u8)>,
    /// For a string column, what DESCRIBE puts into SQLDATA.
    pub ccsid: Option<u16>,
    /// For Pro*COBOL: what DESCRIBE OUTPUT of ANSI dynamic SQL tells about the column.
    pub oracle: Option<OracleColumn>,
}

/// What DESCRIBE OUTPUT of ANSI dynamic SQL of Pro*COBOL tells about a column (Pro*COBOL
/// Programmer's Guide 10.2, Table 10-4 on page 10-12).
#[derive(Clone, Debug)]
pub struct OracleColumn {
    /// The type code which the database gives: an Oracle internal type with TYPE_CODE=ORACLE;
    /// an ANSI code of Table 10-1 on page 10-3, or the negative of an Oracle code, with
    /// TYPE_CODE=ANSI.
    pub kind: i32,
    /// LENGTH: in characters for NCHAR, otherwise in bytes.
    pub length: i64,
    pub precision: Option<i64>,
    pub scale: Option<i64>,
    pub nullable: Option<i64>,
    pub octet_length: Option<i64>,
    pub internal_length: Option<i64>,
    pub character_set: Option<String>,
    pub national: Option<i64>,
}

/// How an SQL statement ends.
#[derive(Clone, Debug, Default)]
pub struct Ending {
    /// SQLCODE
    pub code: i32,
    /// SQLSTATE
    pub state: Option<String>,
    /// SQLERRMC
    pub message: Option<String>,
    /// For Pro*COBOL, the message as the database gave it, in the bytes of the character set of
    /// the connection, which SQLERRMC and CALL "SQLGLM" get as they are (Pro*COBOL Programmer's
    /// Guide 12.2, 4-33); `message` is how it is shown. `None` for the answers of the description,
    /// whose message is encoded when it is put.
    pub message_chars: Option<sql::database::Chars>,
    /// SQLERRD(3)
    pub rows: Option<i32>,
    /// Pro*COBOL: the ROWID of the last row which it inserted, updated or selected, which CALL
    /// "SQLROWIDGET" gives after it (Pro*COBOL Programmer's Guide 10.2, 4-27).
    pub rowid: Option<String>,
    /// SQLERRD(5) of Pro*COBOL, the offset of the parse error of a statement which failed, where it is known
    /// (Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7): `parse-offset` of an answer, or what the database
    /// gave, with the text which it parsed in `offset_in`.
    pub offset: Option<u32>,
    /// The text of SQL which the database parsed, in which `offset` counts; `None` for an answer, whose offset is in
    /// the statement itself.
    pub offset_in: Option<String>,
    /// It is what the database of `[database]` gave (`Answer::of_database`), not an answer of the description.
    pub from_database: bool,
    /// Which of the flags SQLWARN2, SQLWARN3 and SQLWARN4 of the SQLCA of Pro*COBOL are set, by
    /// their numbers (Pro*COBOL Programmer's Guide 10.2, 8-8, 8-9). SQLWARN0 is set with any.
    pub warnings: Vec<u8>,
    /// Why SQLERRD(3), or the text of SQLERRMC, is not known after it, where the program only moves or passes the
    /// SQLCA as a whole: they are marked so (`Executing::tell`). A program which looks at them itself was refused.
    pub rows_not_known: Option<String>,
    pub message_not_known: Option<String>,
}

/// A record of an error map of OpenESQL: `{SC-ret-val|0},{SS-ret-val|0},[msg-substr],SC-repl-val,SS-repl-val,[msg-substr-repl-val]`
/// (GUID-7736738D).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRecord {
    /// The SQLCODE and the SQLSTATE which it is for; 0 and 00000 are for any.
    pub code: Option<i32>,
    pub state: Option<String>,
    /// What the whole message has to have, in its case.
    pub substring: Option<String>,
    pub new_code: i32,
    pub new_state: String,
    pub message: MapMessage,
}

/// What a record of an error map does to the message: nothing if it is left out, spaces and a length of 0
/// with `~`, or another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapMessage {
    Kept,
    Cleared,
    Text(String),
}

impl MapRecord {
    fn of(text: &str) -> Result<MapRecord, String> {
        let fields: Vec<String> = map_fields(text)?.into_iter().map(|(f, quoted)| if quoted { f } else { f.trim().to_string() }).collect();
        if !(5..=6).contains(&fields.len()) {
            return Err(format!("{text:?} has {} values, but a record has 5 or 6", fields.len()));
        }
        let code = |f: &str| f.trim().parse::<i32>().map_err(|_| format!("{f:?} in {text:?} is not an SQLCODE"));
        let state = |f: &str| {
            let f = f.trim();
            if f.chars().count() == 5 { Ok(f.to_string()) } else { Err(format!("{f:?} in {text:?} is not an SQLSTATE of 5 characters")) }
        };
        let (old_code, old_state) = (code(&fields[0])?, state(&fields[1])?);
        // The page tells ~ as what the message becomes, but this one is what is looked for.
        let substring = match fields[2].as_str() {
            "" => None,
            "~" => return Err(format!("~ in {text:?} is where the record has what the message has to have, and its page tells ~ only as what the message becomes (GUID-7736738D)")),
            s => Some(s.to_string()),
        };
        let message = match fields.get(5).map(String::as_str) {
            None | Some("") => MapMessage::Kept,
            Some("~") => MapMessage::Cleared,
            Some(m) => MapMessage::Text(m.to_string()),
        };
        Ok(MapRecord {
            code: (old_code != 0).then_some(old_code),
            state: (old_state != "00000").then_some(old_state),
            substring,
            new_code: code(&fields[3])?,
            new_state: state(&fields[4])?,
            message,
        })
    }

    /// Whether it is for this SQLCODE, SQLSTATE and message.
    pub fn is_for(&self, code: i32, state: Option<&str>, message: Option<&str>) -> bool {
        self.code.is_none_or(|c| c == code)
            && self.state.as_deref().is_none_or(|s| state == Some(s))
            && self.substring.as_deref().is_none_or(|s| message.is_some_and(|m| m.contains(s)))
    }
}

/// The values of a record, separated by commas, and whether each is in quotes: one in single or double
/// quotes may have commas, and is without its quotes.
fn map_fields(text: &str) -> Result<Vec<(String, bool)>, String> {
    let (mut out, mut field, mut quote, mut quoted) = (Vec::new(), String::new(), None, false);
    for c in text.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => field.push(c),
            (None, '\'' | '"') if field.trim().is_empty() && !quoted => {
                field.clear();
                (quote, quoted) = (Some(c), true);
            }
            (None, ',') => out.push((std::mem::take(&mut field), std::mem::take(&mut quoted))),
            (None, c) if quoted && c.is_whitespace() => {}
            (None, c) if quoted => return Err(format!("{text:?} has {c:?} after a value in quotes")),
            (None, c) => field.push(c),
        }
    }
    if quote.is_some() {
        return Err(format!("{text:?} has a quote which is not closed"));
    }
    out.push((field, quoted));
    Ok(out)
}

/// A value in a row.
#[derive(Clone, Debug)]
pub enum Cell {
    Null,
    Value(Value),
    /// A date, a time or a timestamp of the database, for OpenESQL, whose DATE, TIME and TSTAMPSEP tell how
    /// it is put into a PIC X host variable: `{ date = "2026-12-17" }`, `{ time = "13:05:09" }`,
    /// `{ timestamp = "2026-12-17 13:05:09.123456" }` (OpenESQL 日付時刻データ型の処理, GUID-E8BBD698).
    Datetime(Datetime),
    /// TRUE or FALSE of a BOOLEAN column of Oracle 23, for Pro*COBOL: `true`, `false` (Pro*COBOL
    /// Programmer's Guide 23, 5.4).
    Boolean(bool),
}

/// Year, month and day; hour, minute and second; the digits of the fraction of a second, as they are
/// given, as how many there are depends on the platform (GUID-297498B4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Datetime {
    pub date: Option<(u32, u32, u32)>,
    pub time: Option<(u32, u32, u32)>,
    pub fraction: Option<String>,
}

impl Datetime {
    /// As ISO 8601 has it: yyyy-mm-dd, hh:mm:ss, or both with a space between them.
    pub fn iso(&self) -> String {
        let date = self.date.map(|(y, m, d)| format!("{y:04}-{m:02}-{d:02}"));
        let time = self.time.map(|(h, m, s)| format!("{h:02}:{m:02}:{s:02}{}", self.fraction.as_ref().map_or(String::new(), |f| format!(".{f}"))));
        [date, time].into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    /// `2026-12-17`
    pub fn date_of(text: &str) -> Option<(u32, u32, u32)> {
        let b = text.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let (y, m, d) = (number(&text[0..4])?, number(&text[5..7])?, number(&text[8..10])?);
        ((1..=12).contains(&m) && (1..=days_in(y, m)).contains(&d)).then_some((y, m, d))
    }

    /// `13:05:09`
    pub fn time_of(text: &str) -> Option<(u32, u32, u32)> {
        let b = text.as_bytes();
        if b.len() != 8 || b[2] != b':' || b[5] != b':' {
            return None;
        }
        let (h, m, s) = (number(&text[0..2])?, number(&text[3..5])?, number(&text[6..8])?);
        (h < 24 && m < 60 && s < 60).then_some((h, m, s))
    }

    fn of(key: &str, text: &str) -> Option<Datetime> {
        let no_fraction = |date, time| Some(Datetime { date, time, fraction: None });
        match key {
            "date" => no_fraction(Some(Datetime::date_of(text)?), None),
            "time" => no_fraction(None, Some(Datetime::time_of(text)?)),
            "timestamp" => {
                let (date, rest) = text.split_once(' ')?;
                let (time, fraction) = match rest.split_once('.') {
                    Some((time, f)) if !f.is_empty() && f.len() <= 9 && f.bytes().all(|c| c.is_ascii_digit()) => (time, Some(f.to_string())),
                    Some(_) => return None,
                    None => (rest, None),
                };
                Some(Datetime { date: Some(Datetime::date_of(date)?), time: Some(Datetime::time_of(time)?), fraction })
            }
            _ => None,
        }
    }
}

/// Digits only.
pub fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) { None } else { text.parse().ok() }
}

/// In the Gregorian calendar.
pub fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// `{ date = "2026-12-17" }` and the like: `None` if it is not one of them, an error if it is one which is wrong.
fn datetime_cell(v: &Toml) -> Option<Result<Cell, String>> {
    let t = v.as_inline_table().filter(|t| t.len() == 1)?;
    let (key, value) = t.iter().next()?;
    if !["date", "time", "timestamp"].contains(&key) {
        return None;
    }
    let wrong = || format!("{key} must be a text such as {}", match key { "date" => "\"2026-12-17\"", "time" => "\"13:05:09\"", _ => "\"2026-12-17 13:05:09.123456\"" });
    Some(value.as_str().and_then(|text| Datetime::of(key, text)).map(Cell::Datetime).ok_or_else(wrong))
}

/// `"101"`: the first one and the third one are on.
pub fn switches(text: &str) -> Result<Vec<bool>, String> {
    let most = cobaltite_runtime::LAST_SWITCH as usize + 1;
    if text.len() > most {
        return Err(format!("there are only {most}"));
    }
    let one = |c| match c {
        '0' => Ok(false),
        '1' => Ok(true),
        _ => Err("each must be 0 or 1".to_string()),
    };
    text.chars().map(one).collect()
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

/// The database of Pro*COBOL, `[database]`: Oracle Database where `connect` is, which executes
/// the SQL statements, CONNECT connecting where the program says and to `connect` if it does not
/// say where; without `connect` the answers of the description stand for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Database {
    /// The server which `kind` names: Oracle Database for Pro*COBOL, or one of OpenESQL through
    /// ODBC (input.md, "A database through ODBC").
    pub server: Server,
    /// The major version of `kind = "oracle:23"`: that of the server, which CONNECT checks, and
    /// that of the interpreter of PL/SQL; of `kind = "sqlserver:2022"`, the version of SQL Server.
    pub version: Option<u16>,
    /// A connect string, such as `//localhost:1521/FREEPDB1`.
    pub connect: Option<String>,
    /// What executes the blocks of PL/SQL.
    pub plsql: Plsql,
    /// The values of the session functions of the interpreter of PL/SQL, `[database.session]`:
    /// without `connect`, which have no database to ask.
    pub session: Option<SessionValues>,
}

/// The values of the session functions of the interpreter of PL/SQL, `[database.session]` of
/// `[database]`: USER, UID, and SYS_CONTEXT('USERENV', parameter) for each parameter of `userenv`
/// (docs/using/input/interpreters.md, "The interpreter of PL/SQL").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionValues {
    /// USER, the name of the session user; SYS_CONTEXT('USERENV', 'SESSION_USER') is the same
    /// name (SQL Language Reference 23, SYS_CONTEXT, Table 18: "The name of the session user (the
    /// user who logged on)", as USER returns it).
    pub user: Option<String>,
    /// UID, the integer which identifies the session user; SYS_CONTEXT('USERENV',
    /// 'SESSION_USERID') is the same integer (SQL Language Reference 23, SYS_CONTEXT, Table 18:
    /// "The identifier of the session user (the user who logged on)", as UID returns it).
    pub uid: Option<i32>,
    /// SYS_CONTEXT('USERENV', parameter) for each: its name in upper case, `None` for NULL.
    pub userenv: BTreeMap<String, Option<String>>,
}

/// The server of `[database]`, by its `kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Server {
    /// `"oracle"` and `"oracle:V"`: Pro*COBOL.
    Oracle,
    /// The kinds of OpenESQL, whose database is that of an ODBC data source (input.md, "A database
    /// through ODBC"): `"sqlserver"` and `"sqlserver:V"`, `"postgresql"`, `"mysql"`, `"db2"`.
    SqlServer,
    PostgreSql,
    MySql,
    Db2,
}

impl Server {
    /// Whether it is reached through ODBC, for OpenESQL.
    pub fn is_odbc(self) -> bool {
        self != Server::Oracle
    }
}

/// What executes the blocks of PL/SQL, `plsql` of `[database]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plsql {
    /// The database of `connect`, the default with it.
    Database,
    /// The interpreter of PL/SQL, of the version of `kind`.
    Interpreter,
    /// The answers of the description, the default without `connect`.
    Mock,
}

/// The major versions of Oracle which the interpreter of PL/SQL is for: 19, 21, 23 and 26, whose
/// messages are in the 19c and 21c tabs of the error help pages and the measured 26ai (Oracle AI
/// Database 26ai is release 23.26, of major version 23; 23 and 26 have the texts of 26ai), and
/// whose PL/SQL is in the Language Reference of each (docs/evidence/plsql.md#plsql-versions). Releases
/// 20c and before 19 are refused: their texts are not known.
pub const INTERPRETED: &[u16] = &[19, 21, 23, 26];

impl Answer {
    /// What a database gave to a statement.
    pub fn of_database(rows: Option<Vec<Vec<Cell>>>, sets: Vec<(ItemName, Option<Value>)>, ending: Ending) -> Answer {
        let rows = rows.map(Rc::from);
        Answer { statement: Vec::new(), with: Vec::new(), line: 0, repeats: false, rows, columns: None, tells_code: true, sets, back: Vec::new(), undefined: Vec::new(), opens: Vec::new(), result_sets: Vec::new(), ending: Ending { from_database: true, ..ending } }
    }

    /// Whether it sets host variables of a call ([`Answer::sets`], [`Answer::back`]).
    pub fn sets_hosts(&self) -> bool {
        !self.sets.is_empty() || !self.back.is_empty()
    }

    /// Whether it is for a statement with these words.
    pub fn fits(&self, words: &[String]) -> bool {
        fits(&self.statement, words)
    }
}

/// Whether a pattern, which can have [`ANYTHING`] in it, is for these words.
pub fn fits(pattern: &[String], words: &[String]) -> bool {
    let (mut i, mut j) = (0, 0);
    // Where to go on if what comes after the last `...` is not there yet.
    let mut again = None;
    while j < words.len() {
        if pattern.get(i).is_some_and(|w| w == ANYTHING) {
            again = Some((i, j));
            i += 1;
        } else if pattern.get(i) == Some(&words[j]) {
            (i, j) = (i + 1, j + 1);
        } else if let Some((at, from)) = again {
            again = Some((at, from + 1));
            (i, j) = (at + 1, from + 1);
        } else {
            return false;
        }
    }
    pattern[i..].iter().all(|w| w == ANYTHING)
}

/// Why a description cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionError {
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
}

impl fmt::Display for DescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}, line {line}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

impl std::error::Error for DescriptionError {}

type Read<T> = Result<T, Problem>;

impl Description {
    /// Reads a file. The paths in it start from its folder.
    pub fn read(path: &Path) -> Result<Description, DescriptionError> {
        let file = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .map_err(|e| DescriptionError { file: file.clone(), line: None, message: e.to_string() })?;
        Description::parse(&text, &file, path.parent().unwrap_or(Path::new("")))
    }

    /// `file` is what it is called in messages.
    pub fn parse(text: &str, file: &str, folder: &Path) -> Result<Description, DescriptionError> {
        let failed = |(message, span): Problem| {
            DescriptionError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        };
        let document = Document::parse(text).map_err(|e| failed(not_toml(text, &e)))?;
        check_format(document.get("format"), "a description of the input", FORMAT).map_err(failed)?;
        let mut out = Description {
            name: file.to_string(),
            accept: None,
            keys: None,
            now: None,
            tick: 0,
            communication: None,
            cics: None,
            ims: None,
            switches: None,
            debugging: None,
            files: BTreeMap::new(),
            has_other_files: false,
            arguments: None,
            environment: BTreeMap::new(),
            parm: None,
            parameters: Vec::new(),
            calls: Vec::new(),
            sql: Vec::new(),
            other_sql: None,
            error_maps: BTreeMap::new(),
            not_found: None,
            bfiles: Vec::new(),
            database: None,
            mq: None,
            opentp1: None,
            source: Rc::from(text),
            folder: folder.to_path_buf(),
        };
        for (key, item) in document.iter().filter(|(k, _)| *k != "format") {
            out.entry(key, item, text, folder).map_err(failed)?;
        }
        if out.tick > 0 && !matches!(out.now, Some(Clock::Stopped(_))) {
            let place = document.get("tick").and_then(Item::span);
            return Err(failed(("tick is only possible with a date and time as `now`".into(), place)));
        }
        // Without connect the answers stand for the database; with it they can stand only for the
        // blocks of PL/SQL, of plsql = "mock".
        let answers_all = out.database.as_ref().is_some_and(|d| d.connect.is_some() && d.plsql != Plsql::Mock);
        // A database of OpenESQL through ODBC answers every statement, also without connect, where
        // CONNECT names the data source.
        if out.database.as_ref().is_some_and(|d| d.server.is_odbc()) && (!out.sql.is_empty() || out.other_sql.is_some()) {
            let place = document.get("database").and_then(Item::span);
            return Err(failed(("a database of OpenESQL through ODBC cannot be there with sql or other-sql: the database answers every statement".into(), place)));
        }
        if answers_all && (!out.sql.is_empty() || out.other_sql.is_some()) {
            let place = document.get("database").and_then(Item::span);
            return Err(failed(("database with connect cannot be there with sql or other-sql: the database answers every statement, and the interpreter of PL/SQL the blocks of plsql = \"interpreter\"".into(), place)));
        }
        // The process of a service group would need a connection of its own to the queue manager (PCBL0114, (9)).
        if let Some((name, group)) = out.opentp1.as_ref().filter(|_| out.mq.is_some()).and_then(opentp1::OpenTp1::served_elsewhere) {
            let place = document.get("mq").and_then(Item::span);
            return Err(failed((format!("not supported: mq with the program of the service {name} of the group {group}, which is executed by a process of its own (PCBL0114, (9)); a program of the group of [[opentp1.requests]] is executed by the run itself"), place)));
        }
        if out.parm.is_some() && !out.parameters.is_empty() {
            let place = document.get("parm").and_then(Item::span);
            return Err(failed(("parm and parameters cannot both be there: parm is what the program is called with".into(), place)));
        }
        Ok(out)
    }

    /// Reads `cics` again with its texts in `encoding`, that in which the source of the program is read (`None`:
    /// UTF-8), before a task starts. CICS gives the program its data as the program has it: the texts of the
    /// description (records of files and queues, `input`, `commarea`, `retrieve`, `tctua`, `load`, `templates`)
    /// are the bytes of their characters in that encoding, as the literals of the program, so that the lengths of
    /// records and the places of keys are counted in them. A character which the encoding has no code for, or
    /// more than one, is refused naming it. `web.body` stays UTF-8: it is what a client sends, not the program.
    /// Only a description with such texts which are not ASCII is read again (UTF-8 included, whose lengths are
    /// checked then); ASCII has the same bytes in every encoding of a source. The transactions which were added
    /// to `cics.transactions` after it was read stay.
    pub fn with_cics_in(&mut self, encoding: Option<&str>) -> Result<(), DescriptionError> {
        let Some(old) = self.cics.as_ref().filter(|c| c.texts_not_yet) else { return Ok(()) };
        let transactions = old.transactions.clone();
        let text = self.source.clone();
        let failed = |(message, span): Problem| DescriptionError { file: self.name.clone(), line: span.map(|s| line_at(&text, &s)), message };
        let document = Document::parse(&*text).map_err(|e| failed(not_toml(&text, &e)))?;
        let Some(item) = document.get("cics") else { return Ok(()) };
        let mut read = cics::cics(table("cics", item).map_err(failed)?, &text, &self.folder, cics::Enc::In(encoding)).map_err(failed)?;
        read.transactions = transactions;
        self.cics = Some(read);
        Ok(())
    }

    /// Reads `ims` again with its texts in `encoding`, that in which the source of the program is read (`None`:
    /// UTF-8), before the program starts, as [`Description::with_cics_in`] does for `cics`. The texts of the segments
    /// of `records` and of `messages` are what DL/I gives the program in its I/O area, and what it compares with the
    /// keys of the qualifications a program gives: the bytes of their characters in that encoding, as the literals of
    /// the program have them in character data (GUID-12D27CD2, which is about the encoding of `PIC X` data, the I/O
    /// area being such data; it says nothing of DL/I, and `reference/` has no manual of IMS), so that the lengths of
    /// segments are counted in them. A
    /// character which the encoding has no code for, or more than one, is refused naming it. Only a description with
    /// such texts which are not ASCII is read again.
    pub fn with_ims_in(&mut self, encoding: Option<&str>) -> Result<(), DescriptionError> {
        if !self.has_ims_texts_not_yet() {
            return Ok(());
        }
        let text = self.source.clone();
        let failed = |(message, span): Problem| DescriptionError { file: self.name.clone(), line: span.map(|s| line_at(&text, &s)), message };
        let document = Document::parse(&*text).map_err(|e| failed(not_toml(&text, &e)))?;
        let Some(item) = document.get("ims") else { return Ok(()) };
        let read = dli::ims(table("ims", item).map_err(failed)?, item, &text, cics::Enc::In(encoding)).map_err(failed)?;
        self.ims = Some(Rc::new(read));
        Ok(())
    }

    /// Whether `ims` has texts which are not ASCII, whose bytes depend on the encoding of the source: see
    /// [`Description::with_ims_in`].
    pub fn has_ims_texts_not_yet(&self) -> bool {
        self.ims.as_ref().is_some_and(|i| i.texts_not_yet)
    }

    /// Whether the standard input is for the program. With a description which has the lines
    /// itself nobody is there to answer.
    pub fn has_operator(&self) -> bool {
        matches!(self.accept, Some(Accept::Standard))
    }

    /// What ACCEPT gets, when `accepted` lines were taken before; `None` if it reads the
    /// standard input. The line is in `encoding`, that in which the source of the program is read,
    /// see [`given::text_bytes`].
    pub fn accepted_line_in(&self, accepted: &mut usize, encoding: Option<&str>) -> Result<Option<Vec<u8>>, String> {
        match &self.accept {
            Some(Accept::Standard) => Ok(None),
            None => Err("there is no `accept` in the description of the input".into()),
            Some(Accept::Lines(all)) => match all.get(*accepted) {
                Some(line) => {
                    let bytes = given::text_bytes(&format!("the value {} for ACCEPT", *accepted + 1), line, encoding)?;
                    *accepted += 1;
                    Ok(Some(bytes))
                }
                None => Err(format!("the description of the input has {} values for ACCEPT, but this is another one", all.len())),
            },
        }
    }

    /// The values for ACCEPT which were not needed, if `accepted` were.
    pub fn unused_lines(&self, accepted: usize) -> Option<String> {
        match &self.accept {
            Some(Accept::Lines(all)) if accepted < all.len() => Some(format!("{} of the {} values for ACCEPT", all.len() - accepted, all.len())),
            _ => None,
        }
    }

    /// The value of the environment variable `shown` (its name as characters), as the program gets it: `None` if
    /// it is not set. It is in `encoding`, that in which the source of the program is read, see
    /// [`given::text_bytes`]. A variable which the description does not have is refused.
    pub fn variable_in(&self, shown: &str, encoding: Option<&str>) -> Result<Option<Vec<u8>>, String> {
        use cobaltite_runtime::outside::{is_same_variable, not_described};
        match self.environment.iter().find(|(n, _)| is_same_variable(n, shown)) {
            Some((name, Some(value))) => given::text_bytes(&format!("environment.{name}"), value, encoding).map(Some),
            Some((_, None)) => Ok(None),
            None => Err(not_described(shown)),
        }
    }

    /// The `arguments`, as the program gets them, `None` without: each in `encoding`, that in which the source of
    /// the program is read, see [`given::text_bytes`].
    pub fn arguments_in(&self, encoding: Option<&str>) -> Result<Option<Vec<Vec<u8>>>, String> {
        let Some(all) = &self.arguments else { return Ok(None) };
        all.iter().enumerate().map(|(i, a)| given::text_bytes(&format!("the argument {}", i + 1), a, encoding)).collect::<Result<_, _>>().map(Some)
    }

    /// Where a file is. `None` if the environment tells that.
    pub fn file(&self, assigned: &str) -> Result<Option<PathBuf>, String> {
        let files = &self.files;
        let other_case = || files.iter().find(|(name, _)| name.eq_ignore_ascii_case(assigned)).map(|(_, path)| path);
        match files.get(assigned).or_else(other_case) {
            None if !self.has_other_files => Err(format!("the description of the input does not tell where the file {assigned} is")),
            path => Ok(path.cloned()),
        }
    }

    /// The message control system for a program with a CD, with the messages which
    /// it gets. `None` if the description has none. `now`: the time of the
    /// computer. The texts of the messages are in `encoding`, that in which the source of the
    /// programs is read, see [`given::text_bytes`].
    pub fn communication(&self, now: &dyn Fn() -> Now, encoding: Option<&str>) -> Result<Option<Local>, String> {
        let Some(c) = &self.communication else { return Ok(None) };
        let now = match self.now {
            Some(Clock::Stopped(now)) => now,
            Some(Clock::Computer) => now(),
            None => return Err(format!("{}: communication needs `now`, as messages have the time when they arrived", self.name)),
        };
        let configuration = Configuration::read(&c.configuration).map_err(|e| e.to_string())?;
        let mut local = Local::new(&configuration, moment(&now), c.started.clone())?;
        for m in &c.messages {
            // They were read as texts, so they are UTF-8.
            let text = |s: &Vec<u8>| String::from_utf8(s.clone()).expect("a text of the description");
            let segments = m.segments.iter().map(|s| given::text_bytes("a message of `communication`", &text(s), encoding)).collect::<Result<Vec<_>, _>>()?;
            for _ in 0..m.times {
                let put = local.put(m.to.clone(), &m.source, segments.clone(), m.ends_group);
                put.map_err(|e| format!("{}: the message {:?} cannot be put in: {e}", self.name, String::from_utf8_lossy(&m.segments[0])))?;
            }
        }
        Ok(Some(local))
    }

    fn entry(&mut self, key: &str, item: &Item, source: &str, folder: &Path) -> Read<()> {
        match key {
            "name" => self.name = text(key, item)?,
            "accept" => {
                self.accept = Some(match item.as_array() {
                    Some(all) => Accept::Lines(all.iter().map(|v| text_in(key, v)).collect::<Read<_>>()?),
                    None => choice(key, item, &[("standard-input", Accept::Standard)], "a list of texts, or ")?,
                });
            }
            "keys" => {
                let Some(all) = item.as_array() else {
                    return Err(("keys must be a list of texts, one for each ACCEPT on the screen".into(), item.span()));
                };
                let one = |v| cobaltite_runtime::screen::keys_of(&text_in(key, v)?).map_err(|e| (format!("keys: {e}"), item.span()));
                self.keys = Some(all.iter().map(one).collect::<Read<_>>()?);
            }
            "arguments" => {
                let Some(all) = item.as_array() else {
                    return Err(("arguments must be a list of texts".into(), item.span()));
                };
                self.arguments = Some(all.iter().map(|v| text_in(key, v)).collect::<Read<_>>()?);
            }
            "environment" => {
                for (name, value) in table(key, item)?.iter() {
                    let value = match value.as_bool() {
                        Some(false) => None,
                        _ => Some(text(&format!("environment.{name}"), value)?),
                    };
                    self.environment.insert(name.to_string(), value);
                }
            }
            "now" => {
                self.now = Some(match item.as_datetime() {
                    Some(t) => Clock::Stopped(time(t).ok_or_else(|| {
                        let example = "now = 2024-12-31T08:30:00+01:00";
                        (format!("now must have a date, a time, and the difference to Greenwich: {example}"), item.span())
                    })?),
                    None => choice(key, item, &[("computer", Clock::Computer)], "a date and time, or ")?,
                });
            }
            "tick" => {
                let n = u32::try_from(integer(key, item)?).ok().filter(|n| (1..=86400).contains(n));
                self.tick = n.ok_or_else(|| ("tick must be a number of seconds from 1 to 86400".to_string(), item.span()))?;
            }
            "communication" => self.communication = Some(messages(table(key, item)?, item.span(), folder)?),
            "cics" => self.cics = Some(cics::cics(table(key, item)?, source, folder, cics::Enc::NotYet)?),
            "ims" => self.ims = Some(Rc::new(dli::ims(table(key, item)?, item, source, cics::Enc::NotYet)?)),
            "switches" => {
                let switches = switches(&text(key, item)?).map_err(|e| (format!("switches: {e}"), item.span()))?;
                self.switches = Some(switches);
            }
            "debugging" => self.debugging = Some(yes_or_no(key, item)?),
            "files" => {
                for (name, path) in table(key, item)?.iter() {
                    self.files.insert(name.to_string(), folder.join(text(&format!("files.{name}"), path)?));
                }
            }
            "other-files" => self.has_other_files = choice(key, item, &[("environment", true)], "")?,
            "parm" => {
                let parm = text(key, item)?;
                // Its length has to fit into a halfword, in the bytes of the encoding of the source, which is not known
                // here (see `given::given`): a character has one byte at least in every encoding of a source.
                if parm.chars().count() > i16::MAX as usize {
                    return Err(("parm is too long".into(), item.span()));
                }
                self.parm = Some(parm);
            }
            "parameters" => self.parameters = tables(key, item)?.into_iter().map(|t| parameter(t, source)).collect::<Read<_>>()?,
            "calls" => self.calls = tables(key, item)?.into_iter().map(|t| call(t, source)).collect::<Read<_>>()?,
            "sql" => self.sql = tables(key, item)?.into_iter().map(|t| answer(t, source)).collect::<Read<_>>()?,
            "bfiles" => self.bfiles = tables(key, item)?.into_iter().map(|t| bfile(t, source)).collect::<Read<_>>()?,
            "error-maps" => {
                for (name, records) in table(key, item)?.iter() {
                    let wrong = || (format!("the error map {name} must be a list of records, such as [\"1, 21000, , -811, 21000\"]"), records.span());
                    let all = records.as_array().ok_or_else(wrong)?;
                    let read = all.iter().map(|r| r.as_str().ok_or_else(wrong).and_then(|t| MapRecord::of(t).map_err(|why| (format!("in the error map {name}: {why}"), records.span()))));
                    self.error_maps.insert(name.to_string(), read.collect::<Read<_>>()?);
                }
            }
            "other-sql" => {
                let (mut ending, mut has_code) = (Ending::default(), false);
                for (key, item) in table(key, item)?.iter() {
                    has_code |= key == "sqlcode";
                    if !ending.set(key, item)? {
                        return Err(unknown(key, "other-sql", item));
                    }
                }
                if !has_code {
                    return Err(("other-sql needs sqlcode".into(), item.span()));
                }
                self.other_sql = Some(ending);
            }
            "database" => {
                let (mut kind, mut connect, mut plsql, mut session) = (None, None, None, None);
                for (key, item) in table(key, item)?.iter() {
                    match key {
                        "kind" => kind = Some((text(key, item)?, item.span())),
                        "connect" => connect = Some(text(key, item)?),
                        "session" => session = Some((session_values(item)?, item.span())),
                        "default" => return Err(("database has no default: where CONNECT connects is connect".into(), item.span())),
                        "plsql" => {
                            plsql = Some(match text(key, item)?.as_str() {
                                "database" => (Plsql::Database, item.span()),
                                "interpreter" => (Plsql::Interpreter, item.span()),
                                "mock" => (Plsql::Mock, item.span()),
                                other => return Err((format!("plsql {other} is not known: it can be \"database\", \"interpreter\" or \"mock\""), item.span())),
                            })
                        }
                        _ => return Err(unknown(key, "database", item)),
                    }
                }
                let Some((kind, kind_span)) = kind else {
                    return Err(("database needs kind, which can be \"oracle\" or \"oracle:\" and the major version, such as \"oracle:23\"".into(), item.span()));
                };
                // The kinds of OpenESQL through ODBC (input.md, "A database through ODBC"): the
                // database answers every statement, and connect is the default data source.
                let server = match kind.split_once(':').map_or(kind.as_str(), |(k, _)| k) {
                    "sqlserver" => Some(Server::SqlServer),
                    "postgresql" => Some(Server::PostgreSql),
                    "mysql" => Some(Server::MySql),
                    "db2" => Some(Server::Db2),
                    _ => None,
                };
                if let Some(server) = server {
                    let version = match kind.split_once(':') {
                        None => None,
                        Some(("sqlserver", text)) => match text.parse::<u16>() {
                            Ok(v) if v > 0 && v.to_string() == text => Some(v),
                            _ => return Err((format!("the kind of database {kind} is not known: the version after \"sqlserver:\" is that of SQL Server, such as 2022"), kind_span)),
                        },
                        Some(_) => return Err((format!("the kind of database {kind} is not known: only \"sqlserver\" has a version"), kind_span)),
                    };
                    if let Some((_, span)) = plsql {
                        return Err(("plsql is for the blocks of PL/SQL of Pro*COBOL; what executes the stored procedures of OpenESQL is not chosen yet".into(), span));
                    }
                    if let Some((_, span)) = session {
                        return Err(("session is for the interpreter of PL/SQL of Pro*COBOL".into(), span));
                    }
                    self.database = Some(Database { server, version, connect, plsql: Plsql::Database, session: None });
                    return Ok(());
                }
                let version = match kind.split_once(':') {
                    None if kind == "oracle" => None,
                    Some(("oracle", text)) => match text.parse::<u16>() {
                        // Only the digits of the number, as 23 and not 23.26 nor 023.
                        Ok(v) if v > 0 && v.to_string() == text => Some(v),
                        _ => return Err((format!("the kind of database {kind} is not known: the version after \"oracle:\" is the major version, such as 23"), kind_span)),
                    },
                    _ => return Err((format!("the kind of database {kind} is not known: it can be \"oracle\" or \"oracle:\" and the major version, such as \"oracle:23\""), kind_span)),
                };
                let plsql = match plsql {
                    Some((Plsql::Database, span)) if connect.is_none() => {
                        return Err(("plsql \"database\" needs connect: without it there is no database for the blocks of PL/SQL".into(), span));
                    }
                    Some((Plsql::Interpreter, span)) => match version {
                        Some(v) if INTERPRETED.contains(&v) => Plsql::Interpreter,
                        Some(v) => {
                            let supported = INTERPRETED.iter().map(|v| format!("\"oracle:{v}\"")).collect::<Vec<_>>().join(", ");
                            return Err((format!("not supported: the interpreter of PL/SQL for Oracle Database {v}; it is for {supported} only"), span));
                        }
                        None => {
                            let supported = INTERPRETED.iter().map(|v| format!("\"oracle:{v}\"")).collect::<Vec<_>>().join(", ");
                            return Err((format!("plsql \"interpreter\" needs the version of Oracle in kind, which can be {supported}"), span));
                        }
                    },
                    Some((p, _)) => p,
                    None if connect.is_some() => Plsql::Database,
                    None => Plsql::Mock,
                };
                // [database.session]: the values of the session functions of the interpreter
                // without a database. With connect the database answers them; without plsql =
                // "interpreter" the interpreter does not run the blocks of PL/SQL.
                if let Some((_, span)) = &session {
                    if connect.is_some() {
                        return Err(("database with connect cannot be there with session: the database answers the session functions then".into(), span.clone()));
                    }
                    if plsql != Plsql::Interpreter {
                        return Err(("session needs plsql = \"interpreter\": without it the description of the input answers the blocks of PL/SQL, not the interpreter".into(), span.clone()));
                    }
                }
                self.database = Some(Database { server: Server::Oracle, version, connect, plsql, session: session.map(|(s, _)| s) });
            }
            "mq" => self.mq = Some(mq::Mq::read(table(key, item)?)?),
            "opentp1" => self.opentp1 = Some(opentp1::OpenTp1::read(table(key, item)?, folder)?),
            "not-found" => {
                let code = integer(key, item)?;
                self.not_found = Some(code);
                if code <= 0 {
                    return Err(("not-found must be more than zero".into(), item.span()));
                }
            }
            _ => return Err((format!("{key} is not something which a description of the input has"), item.span())),
        }
        Ok(())
    }
}

/// The messages which a program gets by the communication module.
#[derive(Clone, Debug)]
pub struct Messages {
    /// The file which tells what queues and so on there are.
    configuration: PathBuf,
    started: Option<Started>,
    messages: Vec<Message>,
}

/// One which is there before the program starts.
#[derive(Clone, Debug)]
struct Message {
    to: From,
    source: String,
    segments: Vec<Vec<u8>>,
    ends_group: bool,
    times: usize,
}

fn messages(table: &dyn TableLike, span: Option<Range<usize>>, folder: &Path) -> Read<Messages> {
    let (mut configuration, mut started, mut messages) = (None, None, Vec::new());
    for (key, item) in table.iter() {
        match key {
            "configuration" => configuration = Some(folder.join(text(key, item)?)),
            "started-by-queue" => started = Some(Started::Queue(names(key, item)?)),
            "started-by-terminal" => started = Some(Started::Terminal(text(key, item)?)),
            "messages" => messages = tables(key, item)?.into_iter().map(message).collect::<Read<_>>()?,
            _ => return Err(unknown(key, "communication", item)),
        }
    }
    match configuration {
        Some(configuration) => Ok(Messages { configuration, started, messages }),
        None => Err(("communication needs a configuration".into(), span)),
    }
}

fn message((table, span): Entry) -> Read<Message> {
    let (mut to, mut source, mut segments, mut ends_group, mut times) = (Vec::new(), String::new(), None, false, 1);
    for (key, item) in table.iter() {
        match key {
            "queue" => to.push(From::Queue(names(key, item)?)),
            "terminal" => to.push(From::Terminal(text(key, item)?)),
            "source" => source = text(key, item)?,
            "text" => segments = Some(vec![text(key, item)?.into_bytes()]),
            "segments" => {
                let wrong = || ("segments must be a list of texts".to_string(), item.span());
                let all = item.as_array().filter(|a| !a.is_empty()).ok_or_else(wrong)?;
                segments = Some(all.iter().map(|v| text_in(key, v).map(String::into_bytes)).collect::<Read<_>>()?);
            }
            "ends-group" => ends_group = yes_or_no(key, item)?,
            "times" => {
                let n = usize::try_from(integer(key, item)?).ok().filter(|n| *n > 0);
                times = n.ok_or_else(|| ("times must be more than zero".to_string(), item.span()))?;
            }
            _ => return Err(unknown(key, "a message", item)),
        }
    }
    if table.contains_key("text") && table.contains_key("segments") {
        return Err(("a message cannot have both text and segments".into(), span));
    }
    match (<[From; 1]>::try_from(to), segments) {
        (Ok([to]), Some(segments)) => Ok(Message { to, source, segments, ends_group, times }),
        (Err(_), _) => Err(("a message must have either a queue or a terminal".into(), span)),
        (_, None) => Err(("a message must have a text or segments".into(), span)),
    }
}

/// A table in a list, and where it is.
type Entry<'a> = (&'a dyn TableLike, Option<Range<usize>>);

fn parameter((table, span): Entry, source: &str) -> Read<Parameter> {
    let (mut name, mut value, mut values, mut rest) = (None, None, Vec::new(), None);
    for (key, item) in table.iter() {
        match key {
            "name" => name = Some(text("the name of a parameter", item)?.to_uppercase()),
            "value" => value = Some(value_of(key, item, source)?),
            "values" => values = items(key, item, source)?,
            "rest" => {
                let all = [("spaces", Rest::Spaces), ("low-values", Rest::LowValues), ("initialized", Rest::Initialized), ("unknown", Rest::Unknown)];
                rest = Some(choice(key, item, &all, "")?);
            }
            _ => return Err(unknown(key, "a parameter", item)),
        }
    }
    let Some(name) = name else { return Err(("a parameter must have a name".into(), span)) };
    if value.is_some() && (!values.is_empty() || rest.is_some()) {
        return Err((format!("{name} has a value for all of it, so it cannot have values or rest"), span));
    }
    Ok(Parameter { name, value, values, rest })
}

/// A file which a BFILE of Pro*COBOL names, by the alias of its DIRECTORY and its FILENAME, as
/// `LOB FILE SET` and `BFILENAME` give them (Pro*COBOL Programmer's Guide 10.2, 13-6, 13-12).
#[derive(Clone, Debug)]
pub struct Bfile {
    pub directory: String,
    pub filename: String,
    /// The bytes of the file: those of a text, or `{ hex = "..." }`.
    pub content: Vec<u8>,
}

fn bfile((table, span): Entry, source: &str) -> Read<Bfile> {
    let (mut directory, mut filename, mut content) = (None, None, None);
    for (key, item) in table.iter() {
        match key {
            "directory" => directory = Some(text(key, item)?),
            "filename" => filename = Some(text(key, item)?),
            "content" => {
                content = Some(match value_of(key, item, source)? {
                    Value::Text(t) => t.into_bytes(),
                    Value::Bytes(b) => b,
                    Value::Number(_) | Value::Long(_) | Value::Chars(_) => return Err(("content must be a text, or bytes as { hex = \"00FF\" }".into(), item.span())),
                })
            }
            _ => return Err(unknown(key, "a BFILE", item)),
        }
    }
    match (directory, filename, content) {
        (Some(directory), Some(filename), Some(content)) => Ok(Bfile { directory, filename, content }),
        _ => Err(("a BFILE must have a directory, a filename and a content".into(), span)),
    }
}

fn call((table, span): Entry, source: &str) -> Read<Call> {
    let (mut program, mut sets, mut return_code, mut repeats, mut is_missing) = (None, Vec::new(), None, false, false);
    let mut returns = None;
    for (key, item) in table.iter() {
        match key {
            "program" => program = Some(text(key, item)?),
            "sets" => sets = items(key, item, source)?,
            "return-code" => return_code = Some(Decimal::new(integer(key, item)? as i128, 0)),
            "returning" => returns = Some(value_of(key, item, source)?),
            "repeat" => repeats = yes_or_no(key, item)?,
            "missing" => is_missing = yes_or_no(key, item)?,
            _ => return Err(unknown(key, "a call", item)),
        }
    }
    let Some(program) = program else { return Err(("a call must have a program".into(), span)) };
    if is_missing && (!sets.is_empty() || return_code.is_some() || returns.is_some()) {
        return Err((format!("{program} is missing, so it cannot set anything"), span));
    }
    let does = match is_missing {
        true => Does::IsMissing,
        false => Does::Returns { sets, return_code, returns },
    };
    Ok(Call { program, line: span.map_or(0, |s| line_at(source, &s)), repeats, does })
}

impl Ending {
    /// Gives whether it has such a key.
    fn set(&mut self, key: &str, item: &Item) -> Read<bool> {
        match key {
            "sqlcode" => self.code = integer(key, item)?,
            "sqlstate" => {
                let state = text(key, item)?;
                if state.len() != 5 {
                    return Err(("sqlstate must have 5 characters".into(), item.span()));
                }
                self.state = Some(state);
            }
            "message" => self.message = Some(text(key, item)?),
            "row-count" => self.rows = Some(integer(key, item)?),
            "rowid" => self.rowid = Some(text(key, item)?),
            // SQLERRD(5) of Pro*COBOL, the offset of a parse error in the statement (Programmer's Guide 19, 8.3.3.4, p. 8-7).
            "parse-offset" => match u32::try_from(integer(key, item)?) {
                Ok(n) => self.offset = Some(n),
                Err(_) => return Err(("parse-offset must be 0 or more, the position of a character in the statement".into(), item.span())),
            },
            // SQLWARN1 is set when a text is cut, which the rows tell; 6 and 7 are no longer in use, and 5 is
            // for a stored subprogram which does not compile (Pro*COBOL Programmer's Guide 10.2, 8-8, 8-9).
            "sqlwarn" => {
                let wrong = || ("sqlwarn must be a list of the numbers 2 to 5 of SQLWARN2 to SQLWARN5: [2]".to_string(), item.span());
                let all = item.as_array().ok_or_else(wrong)?;
                for n in all.iter() {
                    match n.as_integer() {
                        Some(n @ 2..=5) if !self.warnings.contains(&(n as u8)) => self.warnings.push(n as u8),
                        _ => return Err(wrong()),
                    }
                }
                self.warnings.sort();
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn answer((table, span): Entry, source: &str) -> Read<Answer> {
    let (mut statement, mut rows, mut sets, mut repeats, mut has_code) = (None, None, Vec::new(), false, false);
    let (mut with, mut columns, mut opens, mut result_sets) = (Vec::new(), None, Vec::new(), Vec::new());
    let mut ending = Ending::default();
    for (key, item) in table.iter() {
        has_code |= key == "sqlcode";
        match key {
            "statement" => statement = Some(words(&text(key, item)?)),
            "with" => with = with_of(item, source)?,
            "rows" => rows = Some(rows_of(item, source)?),
            "columns" => columns = Some(tables(key, item)?.into_iter().map(column).collect::<Read<Vec<_>>>()?),
            "opens" => opens = opened(key, item, source)?,
            "result-sets" => {
                let wrong = || ("result-sets must be a list of the rows of each result set after that of rows: [[[\"A\"]], []]".to_string(), item.span());
                let all = item.as_array().ok_or_else(wrong)?;
                result_sets = all.iter().map(|set| rows_of(&Item::Value(set.clone()), source).map_err(|e| if e.0 == TOO_MANY_DIGITS || e.0 == TOO_MANY_FOR_ORACLE { e } else { wrong() })).collect::<Read<_>>()?;
            }
            "sets" => sets = items_or_null(key, item, source)?,
            "repeat" => repeats = yes_or_no(key, item)?,
            _ if ending.set(key, item)? => {}
            _ => return Err(unknown(key, "an answer of SQL", item)),
        }
    }
    let Some(statement) = statement.filter(|s| !s.is_empty()) else {
        return Err(("an answer of SQL must have a statement".into(), span));
    };
    if rows.is_none() && columns.is_none() && !has_code {
        return Err(("an answer of SQL must have rows or sqlcode".into(), span));
    }
    if columns.is_some() && (rows.is_some() || !sets.is_empty() || ending.code < 0) {
        return Err(("columns are only for DESCRIBE, which does not have rows or sets, nor an error".into(), span));
    }
    // Rows before the error are of host tables of Pro*COBOL (`Executing::answered`).
    if rows.as_ref().is_some_and(|r| r.is_empty()) && ending.code < 0 {
        return Err(("there are no rows after an error, but sqlcode is negative".into(), span));
    }
    if !result_sets.is_empty() && rows.is_none() {
        return Err(("result-sets are those after the first one, which rows has".into(), span));
    }
    Ok(Answer { statement, line: span.map_or(0, |s| line_at(source, &s)), repeats, with, rows, columns, tells_code: has_code, sets, back: Vec::new(), undefined: Vec::new(), opens, result_sets, ending })
}

/// `{ NAME = "A", N = 1, I = { null = true } }`
fn with_of(item: &Item, source: &str) -> Read<Vec<(String, Cell)>> {
    let one = |(name, value): (&str, &Item)| {
        // `{ hex = "..." }` is for RAW, whose bytes the answers compare (`sql::raw_text`).
        let cell = value.as_value().and_then(|v| cell_of(v, source));
        let cell = cell.ok_or_else(|| (not_a_value(value.as_value(), format!("{name} must be a text, a number, true, false, a date, a time, a timestamp, bytes as {{ hex = \"00FF\" }} or {{ null = true }}")), value.span()))?;
        Ok((name.trim_start_matches(':').replace(' ', "").to_uppercase(), cell))
    };
    table("with", item)?.iter().map(one).collect()
}

/// `{ name = "PRICE", type = 484, length = [7, 2] }`, or what Pro*COBOL tells for a column:
/// `{ name = "PRICE", oracle-type = 2, oracle-length = 22, precision = 7, scale = 2 }`
fn column((table, span): Entry) -> Read<Column> {
    let (mut name, mut kind, mut length, mut ccsid) = (None, None, None, None);
    let (mut o_kind, mut o_length, mut precision, mut scale, mut nullable) = (None, None, None, None, None);
    let (mut octet_length, mut internal_length, mut character_set, mut national) = (None, None, None, None);
    let number = |key: &str, item: &Item| item.as_integer().ok_or_else(|| (format!("{key} must be an integer"), item.span()));
    for (key, item) in table.iter() {
        match key {
            "name" => name = Some(text(key, item)?),
            "type" => kind = Some(integer(key, item)?),
            // The precision is in the first byte of SQLLEN, and the scale in the second one.
            "length" => length = Some(match item.as_array() {
                Some(a) => match a.iter().map(|n| n.as_integer().and_then(|n| u8::try_from(n).ok())).collect::<Vec<_>>()[..] {
                    [Some(precision), Some(scale)] => precision as i32 * 256 + scale as i32,
                    _ => return Err(("length must be an integer, or a precision and a scale: [7, 2]".into(), item.span())),
                },
                None => integer(key, item)?,
            }),
            "ccsid" => ccsid = Some(item.as_integer().and_then(|n| u16::try_from(n).ok()).ok_or_else(|| ("ccsid must be an integer from 0 to 65535".to_string(), item.span()))?),
            "oracle-type" => o_kind = Some(integer(key, item)?),
            "oracle-length" => o_length = Some(number(key, item)?),
            "precision" => precision = Some(number(key, item)?),
            "scale" => scale = Some(number(key, item)?),
            "nullable" => nullable = Some(number(key, item)?),
            "octet-length" => octet_length = Some(number(key, item)?),
            "internal-length" => internal_length = Some(number(key, item)?),
            "character-set" => character_set = Some(text(key, item)?),
            "national-character" => national = Some(number(key, item)?),
            _ => return Err(unknown(key, "a column", item)),
        }
    }
    let has_oracle = o_kind.is_some() || o_length.is_some() || precision.is_some() || scale.is_some() || nullable.is_some() || octet_length.is_some() || internal_length.is_some() || national.is_some() || character_set.is_some();
    if !has_oracle {
        let (Some(name), Some(kind), Some(length)) = (name, kind, length) else {
            return Err(("a column must have name, type and length, as Db2 has them in SQLNAME, SQLTYPE and SQLLEN".into(), span));
        };
        if (404..=413).contains(&kind) {
            return Err(("not supported: the type of a column is that of a LOB, which needs two variables in an SQLDA".into(), span));
        }
        // See "SQLDATA field of the SQLDA" in the SQL Reference of Db2 for z/OS.
        match (is_string(kind), ccsid) {
            (true, None) => return Err((format!("a column of the type {kind} needs ccsid, which DESCRIBE puts into SQLDATA; it is 65535 for FOR BIT DATA"), span)),
            (false, Some(_)) => return Err((format!("ccsid is only for columns of character and graphic strings, not of the type {kind}"), span)),
            _ => {}
        }
        return Ok(Column { name, name_chars: None, kind, length, precision_scale: None, ccsid, oracle: None });
    }
    let Some(name) = name else {
        return Err(("a column must have name, oracle-type and oracle-length".into(), span));
    };
    let (Some(o_kind), Some(o_length)) = (o_kind, o_length) else {
        return Err(("a column with oracle-type must have oracle-length as well".into(), span));
    };
    if kind.is_some() || length.is_some() || ccsid.is_some() {
        return Err(("a column has type, length and ccsid of Db2, or oracle-type and oracle-length of Pro*COBOL, not both".into(), span));
    }
    Ok(Column { name, name_chars: None, kind: 0, length: 0, precision_scale: None, ccsid: None, oracle: Some(OracleColumn { kind: o_kind, length: o_length, precision, scale, nullable, octet_length, internal_length, character_set, national }) })
}

/// SQLTYPE of a column of characters or graphic characters: VARCHAR, CHAR, LONG VARCHAR,
/// VARGRAPHIC, GRAPHIC and LONG VARGRAPHIC.
pub fn is_string(kind: i32) -> bool {
    matches!(kind & !1, 448 | 452 | 454 | 456 | 464 | 468 | 472)
}

/// `{ null = true }`, `true`, `false` or a value.
fn cell_of(v: &Toml, source: &str) -> Option<Cell> {
    if let Some(b) = v.as_bool() {
        return Some(Cell::Boolean(b));
    }
    match v.as_inline_table().filter(|t| t.len() == 1 && t.contains_key("null")) {
        Some(t) => (t.get("null").and_then(Toml::as_bool) == Some(true)).then_some(Cell::Null),
        None => match datetime_cell(v) {
            Some(cell) => cell.ok(),
            None => value_in(v, source).map(Cell::Value),
        },
    }
}

/// `[["A", 1], ["B", { null = true }]]`
fn rows_of(item: &Item, source: &str) -> Read<Rc<[Vec<Cell>]>> {
    let wrong = |span| ("rows must be a list of rows, which are lists of values: [[\"A\", 1], [\"B\", { null = true }]]".to_string(), span);
    let cell = |v: &Toml| {
        if let Some(t) = v.as_inline_table().filter(|t| t.len() == 1 && t.contains_key("null")) {
            return if t.get("null").and_then(Toml::as_bool) == Some(true) { Ok(Cell::Null) } else { Err(wrong(v.span())) };
        }
        if let Some(cell) = datetime_cell(v) {
            return cell.map_err(|why| (why, v.span()));
        }
        if let Some(b) = v.as_bool() {
            return Ok(Cell::Boolean(b));
        }
        let problem = || (not_given(v, "a value must be a text, a number, true, false, { hex = \"00FF\" }, { date = \"2026-12-17\" }, { time = \"13:05:09\" }, { timestamp = \"2026-12-17 13:05:09.123456\" } or { null = true }".to_string()), v.span());
        given_by_oracle(v, source).map(Cell::Value).ok_or_else(problem)
    };
    let row = |v: &Toml| v.as_array().ok_or_else(|| wrong(v.span()))?.iter().map(cell).collect::<Read<Vec<_>>>();
    item.as_array().ok_or_else(|| wrong(item.span()))?.iter().map(row).collect()
}

/// A table with the names of cursor variables, and the rows of their queries.
fn opened(key: &str, item: &Item, source: &str) -> Read<Vec<(ItemName, Rc<[Vec<Cell>]>)>> {
    let one = |(name, value): (&str, &Item)| {
        let wrong = || (format!("{name} is not the name of an item, such as A or \"A OF B\""), value.span());
        Ok((item_name(name).ok_or_else(wrong)?, rows_of(value, source)?))
    };
    table(key, item)?.iter().map(one).collect()
}

/// A table with the names of items, and what they get.
fn items(key: &str, item: &Item, source: &str) -> Read<Vec<(ItemName, Value)>> {
    let one = |(name, value): (&str, &Item)| {
        let wrong = || (format!("{name} is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\""), value.span());
        Ok((item_name(name).ok_or_else(wrong)?, value_of(name, value, source)?))
    };
    table(key, item)?.iter().map(one).collect()
}

/// As [`items`], where an item can also get `{ null = true }`, which is `None`.
fn items_or_null(key: &str, item: &Item, source: &str) -> Read<Vec<(ItemName, Option<Value>)>> {
    let one = |(name, value): (&str, &Item)| {
        let wrong = || (format!("{name} is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\""), value.span());
        let name_of = item_name(name).ok_or_else(wrong)?;
        let is_null = value.as_value().and_then(Toml::as_inline_table).filter(|t| t.len() == 1).and_then(|t| t.get("null")).map(|n| n.as_bool() == Some(true));
        match is_null {
            Some(true) => Ok((name_of, None)),
            Some(false) => Err((format!("{name} can be {{ null = true }}, but not {{ null = false }}"), value.span())),
            None => match value.as_value() {
                Some(v) if matches!(v, Toml::Float(_)) => Ok((name_of, Some(given_by_oracle(v, source).ok_or_else(|| (not_given(v, String::new()), value.span()))?))),
                _ => Ok((name_of, Some(value_of(name, value, source)?))),
            },
        }
    };
    table(key, item)?.iter().map(one).collect()
}

fn item_name(text: &str) -> Option<ItemName> {
    let upper = text.to_uppercase();
    let (names, subscripts) = match upper.split_once('(') {
        Some((names, rest)) => (names, rest.trim_end().strip_suffix(')')?),
        None => (upper.as_str(), ""),
    };
    let subscripts = subscripts.split([',', ' ']).filter(|s| !s.is_empty()).map(|s| s.parse().ok()).collect::<Option<_>>()?;
    let mut words = names.split_whitespace();
    let name = words.next()?.to_string();
    let mut groups = Vec::new();
    while let Some(of) = words.next() {
        if !matches!(of, "OF" | "IN") {
            return None;
        }
        groups.push(words.next()?.to_string());
    }
    Some(ItemName { text: text.to_string(), name, groups, subscripts })
}

fn unknown(key: &str, what: &str, item: &Item) -> Problem {
    (format!("{key} is not something which {what} has"), item.span())
}

fn text(key: &str, item: &Item) -> Read<String> {
    item.as_str().map(str::to_string).ok_or_else(|| (format!("{key} must be a text"), item.span()))
}

fn text_in(key: &str, value: &Toml) -> Read<String> {
    value.as_str().map(str::to_string).ok_or_else(|| (format!("{key} can only have texts in it"), value.span()))
}

fn yes_or_no(key: &str, item: &Item) -> Read<bool> {
    item.as_bool().ok_or_else(|| (format!("{key} must be true or false"), item.span()))
}

fn integer(key: &str, item: &Item) -> Read<i32> {
    let n = item.as_integer().and_then(|n| i32::try_from(n).ok());
    n.ok_or_else(|| (format!("{key} must be an integer, and not too large"), item.span()))
}

/// One of some words. `or` is what it can be instead.
fn choice<T: Clone>(key: &str, item: &Item, all: &[(&str, T)], or: &str) -> Read<T> {
    let found = item.as_str().and_then(|s| all.iter().find(|(name, _)| *name == s));
    found.map(|(_, x)| x.clone()).ok_or_else(|| {
        let names: Vec<String> = all.iter().map(|(name, _)| format!("{name:?}")).collect();
        (format!("{key} must be {or}{}", names.join(" or ")), item.span())
    })
}

/// `[database.session]`: USER, UID, and SYS_CONTEXT('USERENV', parameter) for each parameter of
/// `userenv`; `false` for NULL, as in `[environment]`. A parameter of `userenv` is one of the
/// parameters of USERENV of SYS_CONTEXT (SQL Language Reference 23, Table 18; measured: any other
/// name is ORA-02003), in upper or lower case.
fn session_values(item: &Item) -> Read<SessionValues> {
    let mut out = SessionValues::default();
    for (key, item) in table("session", item)?.iter() {
        match key {
            "user" => out.user = Some(text("user", item)?),
            "uid" => out.uid = Some(integer("uid", item)?),
            "userenv" => {
                for (name, value) in table("userenv", item)?.iter() {
                    let upper = name.to_ascii_uppercase();
                    if !cobaltite_plsql::USERENV.contains(&upper.as_str()) {
                        return Err((format!("'{name}' is not a parameter of USERENV: SYS_CONTEXT('USERENV', '{name}') raises ORA-02003"), value.span()));
                    }
                    if out.userenv.contains_key(&upper) {
                        return Err((format!("userenv has {upper} more than once"), value.span()));
                    }
                    let value = match value.as_bool() {
                        Some(false) => None,
                        _ => Some(text(&format!("userenv.{name}"), value)?),
                    };
                    out.userenv.insert(upper, value);
                }
            }
            _ => return Err(unknown(key, "session", item)),
        }
    }
    Ok(out)
}

fn table<'a>(key: &str, item: &'a Item) -> Read<&'a dyn TableLike> {
    item.as_table_like().ok_or_else(|| (format!("{key} must be a table"), item.span()))
}

/// `[[key]]`, or a list of tables in braces.
fn tables<'a>(key: &str, item: &'a Item) -> Read<Vec<Entry<'a>>> {
    let wrong = |span| (format!("{key} must be a list of tables: [[{key}]]"), span);
    match item {
        Item::ArrayOfTables(all) => Ok(all.iter().map(|t| (t as &dyn TableLike, t.span())).collect()),
        Item::Value(Toml::Array(all)) => {
            let one = |v: &'a Toml| match v.as_inline_table() {
                Some(t) => Ok((t as &dyn TableLike, v.span())),
                None => Err(wrong(v.span())),
            };
            all.iter().map(one).collect()
        }
        _ => Err(wrong(item.span())),
    }
}

/// `source` is the text of the description, for the digits of its numbers (see [`value_in`]).
fn value_of(key: &str, item: &Item, source: &str) -> Read<Value> {
    let wrong = || (not_a_value(item.as_value(), format!("{key} must be a text, a number, or bytes as {{ hex = \"00FF\" }}")), item.span());
    item.as_value().and_then(|v| value_in(v, source)).ok_or_else(wrong)
}

/// Why a number is refused which a [`Decimal`] does not keep ([`exact`]).
pub(crate) const TOO_MANY_DIGITS: &str = "a number can have 38 digits, those after the point included, and this one needs more";

/// Why a number of `rows` and `sets` is refused which is no NUMBER of Oracle either ([`given_by_oracle`]).
const TOO_MANY_FOR_ORACLE: &str = "a number can have 38 digits, those after the point included, or be a NUMBER of Oracle, which has 20 pairs of digits on both sides of \
                                   the point, 39 or 40 digits, from 1e-130 to below 1e126 (SQL Language Reference 10.2, 2-10), and this one is neither";

/// Why something is no value: `otherwise`, but for a number with more digits than a [`Decimal`] keeps ([`exact`]).
fn not_a_value(value: Option<&Toml>, otherwise: String) -> String {
    match value {
        Some(Toml::Float(f)) if f.value().is_finite() => TOO_MANY_DIGITS.to_string(),
        _ => otherwise,
    }
}

/// Why a value of `rows` and `sets` is none, as [`not_a_value`].
fn not_given(value: &Toml, otherwise: String) -> String {
    match value {
        Toml::Float(f) if f.value().is_finite() => TOO_MANY_FOR_ORACLE.to_string(),
        _ => otherwise,
    }
}

/// Why a text is no TOML. The integers of TOML have 64 bits; a number with a point keeps all its digits here ([`exact`]), and
/// one which is too large for an f64, such as 1e400, needs more than 38 of them.
fn not_toml(text: &str, e: &toml_edit::TomlError) -> Problem {
    let message = e.message().trim();
    let written = e.span().and_then(|s| text.get(s)).filter(|_| message.contains("integer number overflowed"));
    let message = match written {
        Some(n) => format!("{n} is too large for an integer of TOML, which has 64 bits with its sign: write it in decimal with .0 at its end, which keeps all its digits"),
        None if message.contains("floating-point number overflowed") => TOO_MANY_DIGITS.to_string(),
        None => message.to_string(),
    };
    (message, e.span())
}

/// A number with a point or an exponent as it is written in a description, with all its digits, which an f64 does not keep
/// (9223372036854775808.0 would be 9223372036854776000), without zeros at its end but for one after the point. `None` if a
/// [`Decimal`] does not have room for it, and for `inf` and `nan`.
fn exact(written: &str) -> Option<Decimal> {
    let written = written.replace('_', "");
    let (is_negative, rest) = match written.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, written.strip_prefix('+').unwrap_or(&written)),
    };
    let (number, exponent) = rest.split_once(['e', 'E']).unwrap_or((rest, "0"));
    let (before, after) = number.split_once('.').unwrap_or((number, ""));
    let all = format!("{before}{after}");
    if all.is_empty() || !all.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digits = all.trim_start_matches('0').trim_end_matches('0');
    if digits.is_empty() {
        return Some(Decimal::new(0, 1));
    }
    let zeros = (all.len() - all.trim_end_matches('0').len()) as i64;
    let scale = after.len() as i64 - i64::from(exponent.parse::<i32>().ok()?) - zeros;
    // One digit after the point at least.
    let more = (1 - scale).max(0);
    let scale = scale + more;
    if (digits.len() as i64 + more).max(scale + 1) > 38 {
        return None;
    }
    let n: i128 = format!("{digits}{}", "0".repeat(more as usize)).parse().ok()?;
    Some(Decimal::new(if is_negative { -n } else { n }, scale as i32))
}

/// A value which a database gives, in `rows` and `sets`: as [`value_in`], and each other NUMBER of Oracle ([`Value::Long`]), which another
/// database than Oracle does not have ([`sql::execute`] refuses it there).
fn given_by_oracle(value: &Toml, source: &str) -> Option<Value> {
    value_in(value, source).or_else(|| match value {
        Toml::Float(_) => sql::database::long_number(&source.get(value.span()?)?.replace('_', "")).map(Value::Long),
        _ => None,
    })
}

/// A value of `source`, the text of the description.
fn value_in(value: &Toml, source: &str) -> Option<Value> {
    Some(match value {
        Toml::String(s) => Value::Text(s.value().clone()),
        Toml::Integer(n) => Value::Number(Decimal::new(*n.value() as i128, 0)),
        // As it is written, as it would lose digits otherwise: the parsed value is an f64.
        Toml::Float(_) => Value::Number(exact(source.get(value.span()?)?)?),
        Toml::InlineTable(t) if t.len() == 1 => {
            let digits = t.get("hex")?.as_str()?.chars().map(|c| c.to_digit(16).map(|d| d as u8));
            let digits: Vec<u8> = digits.collect::<Option<_>>()?;
            if digits.is_empty() || digits.len() % 2 != 0 {
                return None;
            }
            Value::Bytes(digits.chunks(2).map(|x| x[0] << 4 | x[1]).collect())
        }
        _ => return None,
    })
}

fn time(t: &toml_edit::Datetime) -> Option<Now> {
    let (date, time) = (t.date?, t.time?);
    let offset_minutes = match t.offset? {
        toml_edit::Offset::Z => 0,
        toml_edit::Offset::Custom { minutes } => minutes as i32,
    };
    Some(Now {
        year: date.year as i32,
        month: date.month as u32,
        day: date.day as u32,
        hour: time.hour as u32,
        minute: time.minute as u32,
        // TOML also has leap seconds.
        second: time.second.unwrap_or(0).min(59) as u32,
        hundredths: time.nanosecond.unwrap_or(0) / 10_000_000,
        offset_minutes,
    })
}
