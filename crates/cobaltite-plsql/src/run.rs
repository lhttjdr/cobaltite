//! Executing a block: first it is compiled, as Oracle does, and any error of the compilation is
//! ORA-06550 with each PLS error, and nothing is executed; then it is executed, and an exception
//! which no handler takes ends it with its ORA error and ORA-06512 with the line where it was
//! raised. The texts of the messages are those of Oracle Database Free 23, which the cases of
//! tests/cases tell; where its error messages changed with the release, the release has its own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::cell::RefCell;
use std::rc::Rc;

use crate::ast::*;
use crate::convert::{self, Nls};
use crate::lexer::{tokens, Kind};
use crate::datetime::{days_as_seconds, nanos_as_days, DateTime};
use crate::number::{Arithmetic, Number};
use crate::parser::{parse, parse_create, parse_expression, Unparsed};
use crate::reserved::plsql_reserved;
use crate::value::{Collection, CollectionKind, CollectionType, Family, Lob, RecordType, Stamp, Type, Value, Whole};
use crate::zones::{self, Zone};
use crate::{Answered, Bind, BindKind, Checked, Column, Failed, LobType, ReturnKind, SessionAsk, SessionValue, Sql, Statement as SqlCall};

// The functions of SQL in expressions (a child, which uses the evaluator and the compiler).
#[path = "functions.rs"]
mod functions;
#[path = "collections.rs"]
mod collections;
#[path = "binary.rs"]
mod binary;
#[path = "composite.rs"]
mod composite;

// The packages which Oracle supplies: DBMS_OUTPUT, whose buffer is of the session.
#[path = "packages.rs"]
mod packages;
// DBMS_LOB, for the internal LOBs of a block.
#[path = "dbms_lob.rs"]
mod dbms_lob;
// The subprograms and packages which CREATE stores in the session.
#[path = "stored.rs"]
mod stored;
// UTL_RAW, by PTR 23 and measured on Oracle Database Free 23.26.4.
#[path = "utl_raw.rs"]
mod utl_raw;
// The functions of SQL which need the session: USER, UID, SYS_CONTEXT and SYS_GUID.
#[path = "session.rs"]
mod session;
pub use session::USERENV;

pub use packages::Session;

/// What a block is executed by.
#[derive(Clone, Debug)]
pub struct Options {
    /// The release of Oracle, as `--sql oracle:V` has it: for its reserved words.
    pub version: String,
    /// The database character set, which counts the bytes of CHAR and VARCHAR2 (PL/SQL Language
    /// Reference 23, 3-1 and 4-23); `None` for AL32UTF8, the bytes of the texts here.
    pub charset: Option<crate::DatabaseCharset>,
    /// The bytes which PL/SQL gives a text bind variable (`BindKind::Text`), a VARCHAR2 of that
    /// size: 32764 by default, that of a database and NLS_LANG both in AL32UTF8. The caller, which
    /// knows both character sets, sets it (cobaltite-description, `Interpreted::text_bind`; T0455).
    pub text_bind: u32,
    /// The bytes which PL/SQL gives the bind variable i (from 0) of the block, where the caller binds it larger or smaller than
    /// that: a text, whose size is that of its value or of its host variable, or an element of a host table of VARCHAR2 or CHAR
    /// (8000 or 2000 without it), and whether it counts characters. 0, or none, where it has no size of its own (cobaltite-description, `Interpreted::bind_sizes`; T0570).
    pub bind_sizes: Vec<(u32, bool)>,
    /// The length of a parameter OUT or IN OUT of CHAR or NCHAR whose argument is a text of another type, which no manual tells
    /// (docs/evidence/plsql.md, plsql-char-parameters): `Some` with why such a call is refused, `None` to take that of the argument, as
    /// Oracle Database Free 23.26.4 does. The caller decides it (cobaltite-description, UPL001).
    pub out_char: Option<String>,
    /// What a read of a variable of INTO does whose value the pages call undefined ([`UNDEFINED_INTO`]): `Some` with why it is refused,
    /// `None` to take what the statement left, as Oracle Database Free 23.26.4 does. The caller decides it (cobaltite-description, UPL002).
    pub undefined_into: Option<String>,
    /// The formats, characters and date language of the session where no database tells them (`Sql::formats`): those of NLS_LANG.
    pub formats: crate::convert::SessionFormats,
    /// The block is that of a CALL statement of SQL.
    pub call: bool,
    /// What such a CALL gives whose subprogram ends with a NO_DATA_FOUND which no handler took ([`CALL_NOT_FOUND`]): `Some` with why it is
    /// refused, `None` for no error, with what it changed kept and no value for its bind variables, as Oracle Database Free 23.26.4 has it.
    /// The caller decides it (cobaltite-description, UPL003).
    pub call_not_found: Option<String>,
    /// What the program gets of a host variable which the block has in USING IN OUT of EXECUTE IMMEDIATE. The caller decides it
    /// (cobaltite-description, UPL005).
    pub using_in_out: UsingInOut,
}

/// What a host variable in USING IN OUT of EXECUTE IMMEDIATE gives the program at the end of the block ([`Options::using_in_out`]), and a bind
/// variable of a block of EXECUTE IMMEDIATE there the variable of the block around it, of which Oracle does the same. In
/// the block it has its new value in each case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsingInOut {
    /// Refused before the block runs, with why ([`USING_IN_OUT`]).
    Refused(String),
    /// The old value, until a statement of the block gives the variable one in another place, from then on the one it has at the end: Oracle
    /// Database Free 23.26.4.
    Old,
    /// The new value: PL/SQL Language Reference 23, ch. 14, EXECUTE IMMEDIATE Statement.
    New,
}

/// Why a block with such a host variable is refused.
pub const USING_IN_OUT: &str = "a host variable, or a bind variable of a block of EXECUTE IMMEDIATE, in USING IN OUT, as the manual returns its new value (PL/SQL Language Reference 23, \
                                EXECUTE IMMEDIATE Statement) and Oracle Database Free 23.26.4 leaves the old one in it after the block; give a variable of the block to USING, \
                                and the bind variable its value after it";

/// Why such a CALL is refused.
pub const CALL_NOT_FOUND: &str = "a CALL whose subprogram ends with a NO_DATA_FOUND which no handler took, as no manual tells whether the \
                                  statement ends with ORA-01403 (SQL Language Reference 19 and 26, CALL; PL/SQL Language Reference 19, 11.8, \
                                  leaves it to the \"host environment\")";

/// Why a variable of INTO is not read.
pub const UNDEFINED_INTO: &str = "a variable of INTO has no defined value after a SELECT or FETCH which raised an exception, nor after an INSERT, UPDATE, DELETE or MERGE of no row (PL/SQL Language Reference 23, 7-2)";

/// Why a call with such a parameter is refused.
pub const OUT_CHAR: &str = "an OUT or IN OUT parameter of CHAR or NCHAR whose argument is of another type, as no manual tells its length";

impl Default for Options {
    fn default() -> Options {
        Options { version: "26".into(), charset: None, text_bind: 32764, bind_sizes: Vec::new(), out_char: Some(OUT_CHAR.into()), undefined_into: Some(UNDEFINED_INTO.into()), formats: Default::default(), call: false, call_not_found: Some(CALL_NOT_FOUND.into()), using_in_out: UsingInOut::Refused(USING_IN_OUT.into()) }
    }
}

/// The value of an OUT or IN OUT parameter on its way, by `convert`. An undefined one stays so: handing it over is no look at it.
fn passed_on(mut v: Value, convert: impl FnOnce(Value) -> Done<Value>) -> Done<Value> {
    let undefined = v.has_undefined();
    v.define();
    let mut v = convert(v)?;
    if undefined {
        v.undefine();
    }
    Ok(v)
}

/// An error of the compilation: where, PLS-n with its message, and what Oracle says after it.
struct Compiled {
    at: Pos,
    pls: u32,
    message: String,
    then: Then,
}

/// A name in an expression for which there is no declaration, or which cannot be used there, and what Oracle tells of it: see [`unknown_name`].
struct Unknown {
    at: Pos,
    pls: u32,
    message: String,
}

impl Unknown {
    fn compiled(self, then: Then) -> Compiled {
        Compiled { at: self.at, pls: self.pls, message: self.message, then }
    }
}

#[derive(Clone)]
enum Then {
    Nothing,
    /// "PL/SQL: Statement ignored" where the statement begins.
    StatementIgnored(Pos),
    /// "PL/SQL: Compilation unit analysis terminated" at line 0, column 0, and no more errors.
    Terminated,
    /// "PL/SQL: SQL Statement ignored" where the statement of SQL begins (measured).
    SqlIgnored(Pos),
    /// "PL/SQL: Item ignored" at a declaration (measured: PLS-00305 of a second subprogram).
    ItemIgnored(Pos),
}

/// An exception which is raised, and the error stack of Oracle which it ends a block with.
///
/// - `code` is its ORA code, and `sqlcode` what SQLCODE gives (LR 23, ch. 14, "SQLCODE
///   Function"): 100 for ORA-01403, 1 for a user-defined exception with no EXCEPTION_INIT, whose
///   code is 6510; `user` is the declaration of a user-defined exception.
/// - `lines` are those of its ORA-06512 lines: the line of the statement which raised it, and one
///   before it for each `RAISE;` which raised it again (measured).
/// - `cause` is the exception which a handler handled when this one was raised in it, whose stack
///   follows (measured; LR 23, "RAISE_APPLICATION_ERROR Procedure": "If you specify TRUE, PL/SQL
///   puts error_code on top of the error stack. Otherwise, PL/SQL replaces the error stack").
///   `chained` tells that it has its cause already, or has none, as RAISE_APPLICATION_ERROR without
///   TRUE and `RAISE;`.
/// A line of the ORA-06512 error stack: a line of a statement, or a line of a package which
/// Oracle supplies, as DBMS_OUTPUT (measured: "ORA-06512: at \"SYS.DBMS_OUTPUT\", line 145").
#[derive(Clone, Debug)]
pub(super) enum Trace {
    Line(u32),
    Package(&'static str, u32),
}

#[derive(Clone, Debug)]
struct Raised {
    code: i32,
    sqlcode: i32,
    message: String,
    /// The line of the details of the error which Oracle Database 23 adds after the message, as
    /// "ORA-03302: (ORA-01722 details) invalid string value: X": it is in the stack of the error
    /// (FORMAT_ERROR_STACK) and not in what SQLERRM gives (measured: ORA-01722 of SYS_CONTEXT).
    details: Option<String>,
    user: Option<Pos>,
    lines: Vec<Trace>,
    cause: Option<Box<Raised>>,
    chained: bool,
    /// ORA-01422 of a SELECT INTO which found more than one row.
    exact: bool,
    /// An error which no exception handler catches (measured: ORA-06504 of a cursor variable FOR
    /// loop escapes every handler, unlike FETCH).
    uncatchable: bool,
}

impl Raised {
    fn new(code: i32, message: String) -> Raised {
        let sqlcode = if code == 1403 { 100 } else { -code };
        Raised { code, sqlcode, message, details: None, user: None, lines: Vec::new(), cause: None, chained: false, exact: false, uncatchable: false }
    }

    /// The error stack: the message, its ORA-06512 lines and those of its cause.
    fn stack(&self) -> String {
        let mut out = self.message.clone();
        if let Some(d) = &self.details {
            out.push('\n');
            out.push_str(d);
        }
        for l in &self.lines {
            match l {
                Trace::Line(n) => out.push_str(&format!("\nORA-06512: at line {n}")),
                Trace::Package(package, n) => out.push_str(&format!("\nORA-06512: at \"{package}\", line {n}")),
            }
        }
        if let Some(c) = &self.cause {
            out.push('\n');
            out.push_str(&c.stack());
        }
        out
    }

    /// What SQLERRM gives in its handler: the message, at most 512 bytes (LR 23, ch. 12,
    /// "Retrieving Error Code and Error Message"; measured: 512 of a message of 600 bytes), and
    /// "User-Defined Exception" for a user-defined exception with no code (measured).
    fn sqlerrm(&self, version: &str) -> String {
        if self.sqlcode == 1 {
            return "User-Defined Exception".into();
        }
        cut(&old_messages(version, &self.message), 512)
    }
}

/// The first bytes of a text, at most `n`, not cutting a character.
fn cut(t: &str, n: usize) -> String {
    let mut end = t.len().min(n);
    while !t.is_char_boundary(end) {
        end -= 1;
    }
    t[..end].to_string()
}

/// The predefined exceptions and their SQLCODE (LR 23, ch. 12, Table 12-3).
const PREDEFINED: &[(&str, i32)] = &[
    ("ACCESS_INTO_NULL", -6530),
    ("CASE_NOT_FOUND", -6592),
    ("COLLECTION_IS_NULL", -6531),
    ("CURSOR_ALREADY_OPEN", -6511),
    ("DUP_VAL_ON_INDEX", -1),
    ("INVALID_CURSOR", -1001),
    ("INVALID_NUMBER", -1722),
    ("LOGIN_DENIED", -1017),
    ("NO_DATA_FOUND", 100),
    ("NO_DATA_NEEDED", -6548),
    ("NOT_LOGGED_ON", -1012),
    ("PROGRAM_ERROR", -6501),
    ("ROWTYPE_MISMATCH", -6504),
    ("SELF_IS_NULL", -30625),
    ("STORAGE_ERROR", -6500),
    ("SUBSCRIPT_BEYOND_COUNT", -6533),
    ("SUBSCRIPT_OUTSIDE_LIMIT", -6532),
    ("SYS_INVALID_ROWID", -1410),
    ("TIMEOUT_ON_RESOURCE", -51),
    ("TOO_MANY_ROWS", -1422),
    ("VALUE_ERROR", -6502),
    ("ZERO_DIVIDE", -1476),
];

/// The messages of the errors which the interpreter knows, as SQLERRM(-code) gives them on Oracle
/// AI Database 26ai Free 23.26.4 (measured 2026-12-20; those of 1, 1722, 1422 and 21000 have empty
/// inserts). The Error Help pages of 26ai (reference/oracle/database-error-help) are those of 23ai
/// as well, which has no pages of its own.
const MESSAGES: &[(i32, &str)] = &[
    (1, "ORA-00001: unique constraint (.) violated on table . columns ()"),
    (51, "ORA-00051: timeout occurred while waiting for a resource"),
    (1001, "ORA-01001: cursor number is invalid or does not exist"),
    (1012, "ORA-01012: not logged on"),
    (1017, "ORA-01017: invalid credential or not authorized; logon denied"),
    (1403, "ORA-01403: no data found"),
    (1410, "ORA-01410: The ROWID is invalid."),
    (1422, "ORA-01422: exact fetch returned more than the requested number of rows "),
    (1426, "ORA-01426: numeric overflow"),
    (1476, "ORA-01476: divisor is equal to zero"),
    (1722, "ORA-01722: unable to convert string value containing  to a number: "),
    (1841, "ORA-01841: (full) year must be between -4713 and +9999, and not be 0"),
    (6500, "ORA-06500: PL/SQL: storage error"),
    (6501, "ORA-06501: PL/SQL: program error"),
    (6502, "ORA-06502: PL/SQL: value or conversion error"),
    (6503, "ORA-06503: PL/SQL: function returned without value"),
    (6504, "ORA-06504: PL/SQL: Return types of Result Set variables or query do not match"),
    (6510, "ORA-06510: PL/SQL: unhandled user-defined exception"),
    (6511, "ORA-06511: PL/SQL: cursor already open"),
    (6530, "ORA-06530: Reference to uninitialized composite"),
    (6531, "ORA-06531: Reference to uninitialized collection"),
    (6513, "ORA-06513: PL/SQL: index for PL/SQL table out-of-range for host language array"),
    (6532, "ORA-06532: subscript outside of limit"),
    (6533, "ORA-06533: Subscript beyond count"),
    (6548, "ORA-06548: no more rows needed"),
    (6592, "ORA-06592: CASE not found while executing CASE statement"),
    (21000, "ORA-21000: error number argument to raise_application_error of  is out of range"),
    (30625, "ORA-30625: method dispatch on NULL SELF argument is disallowed"),
];

/// The message of an ORA code, if the interpreter knows it: the codes of RAISE_APPLICATION_ERROR
/// have none of their own (measured: `ORA-20005: ` for an exception of EXCEPTION_INIT -20005).
fn message_of(code: i32) -> Option<String> {
    if (20000..=20999).contains(&code) {
        return Some(format!("ORA-{code}: "));
    }
    MESSAGES.iter().find(|(c, _)| *c == code).map(|(_, m)| m.to_string())
}

/// The ORA code of a SQLCODE: 100 is ORA-01403.
fn ora_of(sqlcode: i32) -> i32 {
    if sqlcode == 100 {
        1403
    } else {
        -sqlcode
    }
}

/// The reason why a block stops: an exception, or what is refused.
enum Stop {
    Raised(Raised),
    Refused(String),
    /// An error of the compilation, found before the others: PLS-00215 of a type.
    Compiled(Compiled),
    /// EXIT, or CONTINUE with `continues`, to the innermost loop or to that of the label.
    Exit { continues: bool, label: Option<String> },
    /// GOTO a label, to the sequence which has it.
    Goto(String),
    /// RETURN, with the value of a function.
    Return(Option<Value>),
}

type Done<T> = Result<T, Stop>;

/// VALUE_ERROR, ORA-06502, with the detail which Oracle Database Free 23 adds after a colon. Where
/// it is raised is not needed: its ORA-06512 line is that of its statement (measured: an error
/// in the second line of an assignment is at the line where the assignment begins).
fn value_error(detail: Option<&str>, _at: Pos) -> Stop {
    let message = match detail {
        Some(d) => format!("ORA-06502: PL/SQL: value or conversion error: {d}"),
        None => "ORA-06502: PL/SQL: value or conversion error".to_string(),
    };
    Stop::Raised(Raised::new(6502, message))
}

/// A UROWID (208), CLOB or NCLOB (112) column, of DBMS_SQL, which SELECT INTO puts into a text
/// too short for it: ORA-06502 without "character string buffer too small", unlike a text or a
/// ROWID column (measured on Oracle Free 23.26.4: UROWID into VARCHAR2(5), CHAR(5),
/// NVARCHAR2(5) and a record field; CLOB into VARCHAR2(3) and a record field; NCLOB into
/// NVARCHAR2(2)).
fn of_column(code: Option<&i32>, e: Stop) -> Stop {
    match e {
        Stop::Raised(r) if matches!(code, Some(208 | 112)) && r.code == 6502 => value_error(None, Pos::default()),
        e => e,
    }
}

/// An exception with its ORA code and message.
fn raised(code: i32, message: &str, _at: Pos) -> Stop {
    Stop::Raised(Raised::new(code, message.into()))
}

/// The rows which RETURNING INTO scalars or a record may give back without TOO_MANY_ROWS: one
/// for a statement of its own and for the first iteration of a FORALL, none for the later
/// iterations, `ordinal` being the iteration counted from 1 (measured on Oracle AI Database 26ai
/// Free 23.26.4: a second iteration which returns a row raises ORA-01422 also when the first
/// returned none, and one which returns no row does not).
fn returning_kept(ordinal: Option<i32>) -> u64 {
    match ordinal {
        Some(n) if n > 1 => 0,
        _ => 1,
    }
}

/// More elements for a varray than its LIMIT holds: ORA-22165 (measured on Oracle Free 23.26.4
/// with BULK COLLECT into VARRAY(1) of three rows).
fn varray_overflow(limit: u64, at: Pos) -> Stop {
    raised(22165, &format!("ORA-22165: given index [{}] must be in the range of [1] to [{}]", limit + 1, limit), at)
}

/// ROWTYPE_MISMATCH of a cursor variable FOR loop: measured on Oracle Database Free 23.26.4, no
/// exception handler catches it (unlike the same error of FETCH).
fn cursor_var_for_mismatch() -> Stop {
    let mut r = Raised::new(6504, "ORA-06504: PL/SQL: Return types of Result Set variables or query do not match".into());
    r.uncatchable = true;
    Stop::Raised(r)
}

fn not_yet(what: &str) -> Stop {
    Stop::Refused(format!("not supported yet in PL/SQL: {what}"))
}

/// A character which the database character set does not have as itself, met where its bytes
/// count: refused, as Oracle would have another character for it there (PL/SQL Language
/// Reference 23, 3-1).
fn not_in_charset(c: char) -> Stop {
    let set = crate::charset::other().unwrap_or_else(|| "AL32UTF8".into());
    not_yet(&format!(
        "the character {c} (U+{:04X}), which the database character set {set} does not have as itself, so that Oracle has another \
         character for it (PL/SQL Language Reference 23, 3-1), which the interpreter does not give",
        u32::from(c)
    ))
}

/// The number of bytes of a text of the database character set (PL/SQL Language Reference 23,
/// 3-1, 4-23).
fn text_bytes(t: &str) -> Done<usize> {
    crate::charset::bytes(t).map_err(not_in_charset)
}

/// The bytes of a text in the database character set.
fn text_encoded(t: &str) -> Done<Vec<u8>> {
    crate::charset::encoded(t).map_err(not_in_charset)
}

/// Refused where the database character set is not AL32UTF8: `what` is done here only as it is in
/// AL32UTF8, where it was measured, as it depends on the bytes of the characters in that set,
/// which no manual gives for the other sets (T0455).
fn only_in_al32utf8(what: &str) -> Done<()> {
    match crate::charset::other() {
        None => Ok(()),
        Some(_) => Err(not_in_al32utf8(what)),
    }
}

/// The refusal of [`only_in_al32utf8`].
fn not_in_al32utf8(what: &str) -> Stop {
    let set = crate::charset::other().unwrap_or_else(|| "AL32UTF8".into());
    not_yet(&format!(
        "{what} in a database of the character set {set}: the interpreter does it only as in AL32UTF8, where it was measured on \
         Oracle Database Free, as it depends on the bytes of the characters in the set"
    ))
}

#[derive(Clone, Debug)]
struct Variable {
    name: String,
    data_type: Type,
    value: Value,
    constant: bool,
    not_null: bool,
    /// Where it is declared, where Oracle tells PLS-00485 of it as a handler's exception.
    at: Pos,
}

/// A user-defined exception: its name, its declaration, which is what it is, and the SQLCODE of
/// its last EXCEPTION_INIT (LR 23, "EXCEPTION_INIT Pragma": the later overrides the earlier).
#[derive(Clone, Debug)]
struct UserException {
    name: String,
    at: Pos,
    code: Option<i32>,
}

/// The variables and exceptions of a block, with its labels.
#[derive(Clone, Default, Debug)]
struct Frame {
    labels: Vec<String>,
    /// The PROCEDURE or FUNCTION whose body it is, while it is compiled.
    subprogram: Option<String>,
    variables: Vec<Variable>,
    /// Which of them are constants whose value the compiler of Oracle computes, see `Machine::is_folded`.
    folded: Vec<usize>,
    exceptions: Vec<UserException>,
    /// The types of its TYPE definitions.
    types: Vec<(String, Type)>,
    /// The explicit cursors which it declares.
    cursors: Vec<CursorDecl>,
    /// The PROCEDUREs and FUNCTIONs of its declarative part.
    subprograms: Vec<Subprogram>,
    /// IN parameters which are those of the caller: the name, and where its value is.
    aliases: Vec<(String, Place)>,
}

/// What an explicit cursor or a cursor variable has: its open state, and what its attributes
/// `%FOUND`, `%NOTFOUND` and `%ROWCOUNT` give (LR 23, ch. 14, "Named Cursor Attribute").
#[derive(Clone, Debug, Default)]
struct CursorState {
    /// The handle in `Sql` while it is open.
    handle: Option<u64>,
    open: bool,
    /// None after OPEN and before the first FETCH.
    found: Option<bool>,
    rowcount: u64,
    /// The ROWID of the row which the last FETCH got, for WHERE CURRENT OF: with a database it
    /// comes from the hidden ROWID column of a FOR UPDATE query, with answers it is a
    /// placeholder; `None` after FETCH which found no row and after ROLLBACK (ORA-01410).
    rowid: Option<String>,
    /// Opened FOR a string of dynamic SQL, whose FETCH tells other errors of its columns than one
    /// FOR a static query (measured on Oracle Database Free 23.26.4: fewer columns than the
    /// targets are ORA-01007 there and ROWTYPE_MISMATCH here).
    dynamic: bool,
}

/// An explicit cursor of a block: its declaration, its parameters, and its state when the block
/// runs.
#[derive(Clone, Debug)]
struct CursorDecl {
    name: String,
    /// Where it is declared, where its query is in `Machine::resolved`.
    at: Pos,
    params: Vec<CursorParam>,
    /// The types of its formal parameters, in order.
    param_types: Vec<Type>,
    /// Its query has FOR UPDATE: it can appear in WHERE CURRENT OF, and its database cursor
    /// selects ROWID as an extra last column.
    with_rowid: bool,
    state: CursorState,
}

/// Where a cursor name is: an explicit cursor of a frame, a cursor variable (a variable of a REF
/// CURSOR type), or a variable which is not a cursor.
#[derive(Clone, Copy, Debug)]
enum CursorPlace {
    Explicit { frame: usize, at: usize },
    Variable(Place),
    NotCursor,
}

impl Frame {
    fn new(labels: &[Name]) -> Frame {
        Frame { labels: labels.iter().map(|l| l.text.clone()).collect(), ..Frame::default() }
    }
}

/// What the name of an exception is: a variable, or an exception, user-defined (its declaration)
/// or predefined, with its SQLCODE if it has one.
#[derive(Clone, Copy, Debug)]
enum Named {
    Variable(Place),
    Exception { user: Option<Pos>, code: Option<i32> },
}

/// Where a name is: a variable of a frame, a bind variable, or a variable of a stored package.
#[derive(Clone, Copy, Debug)]
enum Place {
    Variable { frame: usize, at: usize },
    Bind(usize),
    Package { package: usize, at: usize },
}

struct Machine<'s> {
    frames: Vec<Frame>,
    /// The bind variables, in the order of their first place in the text.
    binds: Vec<Variable>,
    /// The bind variables which a statement has given a value, by their place in `binds`, but not in USING IN OUT (UPL005).
    given_binds: HashSet<usize>,
    bind_names: HashMap<String, usize>,
    sql: RefCell<&'s mut dyn Sql>,
    /// The exceptions whose handlers run, the innermost last, for SQLCODE, SQLERRM and `RAISE;`.
    handling: Vec<Raised>,
    /// The statements of SQL as the compilation resolved them, by the scope of their CREATE (0
    /// for the block) and where they begin.
    resolved: HashMap<(u32, Pos), Resolved>,
    /// The scope of the stored subprogram whose body runs, 0 for the block.
    sql_scope: u32,
    /// SQL%ROWCOUNT: `None` before the first statement of SQL (measured: NULL).
    rowcount: Option<u64>,
    /// The SELECT INTO or EXECUTE IMMEDIATE ... INTO being executed found no row, see [`Machine::after_into`].
    no_row: bool,
    /// SQL%BULK_ROWCOUNT of the last FORALL: the rows of each index (measured: `None` before
    /// any FORALL, ORA-06531 when it is read, and a new FORALL replaces it).
    bulk_rowcount: Option<BTreeMap<i32, u64>>,
    /// SQL%BULK_EXCEPTIONS of the last FORALL: the iteration (counted from 1) and the positive
    /// error code of each exception which SAVE EXCEPTIONS saved; `None` before any FORALL.
    bulk_exceptions: Option<Vec<(i32, i32)>>,
    /// How many TYPE definitions were elaborated, for the identity of each type.
    next_type: u32,
    /// What the session keeps from block to block.
    session: &'s mut Session,
    /// The reserved words of the release, for what a statement of SQL has of PL/SQL.
    reserved: &'s [&'s str],
    /// What the block is executed by, for a dynamic SQL block of its own.
    options: &'s Options,
    /// The cursor variables which are open, by the identity in `Value::Cursor`.
    cursor_states: HashMap<u64, CursorState>,
    next_cursor_state: u64,
    /// The handles of the cursors which `Sql` opened and which are still open, which are closed
    /// when the block ends.
    open_handles: Vec<u64>,
    /// The return types of the subprograms whose bodies run, the innermost last: `None` for a
    /// procedure; with whether it is CHAR or NCHAR without a length (`of_any_length`).
    return_types: Vec<Option<(Type, bool)>>,
    /// The columns of the queries of cursor FOR loops, by the position of the statement or cursor
    /// declaration, described at compile time.
    described: HashMap<(u32, Pos), Vec<Column>>,
    /// The rows which RETURNING BULK COLLECT INTO gives during a FORALL, which are put into
    /// their collections together when it ends (measured: a collection gets the rows of all
    /// the iterations).
    forall_bulk_rows: Option<Vec<Vec<Bind>>>,
    /// During a FORALL, its iteration, counted from 1: RETURNING INTO scalars or a record (no
    /// BULK COLLECT) may give back one row in the first iteration and none in the others
    /// (measured on Oracle AI Database 26ai Free 23.26.4, see `sql`).
    forall_ordinal: Option<i32>,
    /// Where the variables of the innermost subprogram which runs begin, its parameters left out: the frame, and the first of its variables.
    locals: (usize, usize),
    /// The CASTs of a text to INTEGER and the like whose value Oracle does not round where it goes, or not always ([`Machine::straight_target`]).
    straight: Vec<(Pos, Unrounded)>,
}

/// The value of a column of the database, from what a statement of SQL gave back: NULL, a
/// NUMBER, a BOOLEAN, a DATE or TIMESTAMP, or a text.
fn cell_value(b: &Bind) -> Done<Value> {
    match (&b.value, b.kind) {
        (None, _) => Ok(Value::Null),
        (Some(x), BindKind::Number) => Ok(Value::Number(Number::parse(x.trim()).ok_or_else(|| not_yet("this number of the database"))?)),
        (Some(x), BindKind::Boolean) => match x.as_str() {
            "TRUE" => Ok(Value::Boolean(true)),
            "FALSE" => Ok(Value::Boolean(false)),
            _ => Err(not_yet("this value of a BOOLEAN of the database")),
        },
        // As `YYYY-MM-DD HH:MI:SS`; a TIMESTAMP with a point and as many digits behind it as its column has.
        (Some(x), BindKind::Date) => {
            let (whole, digits) = x.split_once('.').map_or((x.as_str(), None), |(w, f)| (w, Some(f.len() as u32)));
            let read = |t: &str| crate::datetime::timestamp_literal(t).ok_or_else(|| Stop::Refused(format!("internal error: the DATE or TIMESTAMP {x} of a row")));
            Ok(match digits {
                None => Value::Date(read(whole)?),
                Some(0) => Value::Timestamp(Stamp { digits: 0, ..Stamp::plain(read(whole)?) }),
                Some(digits) => Value::Timestamp(Stamp { digits, ..Stamp::plain(read(x)?) }),
            })
        }
        (Some(x), _) => Ok(Value::text(x.clone())),
    }
}

/// The kind of a bind variable of a statement of SQL for a variable of this type.
fn bind_kind_for(t: &Type) -> BindKind {
    match t {
        Type::Number { .. } | Type::Integer { .. } => BindKind::Number,
        Type::Date => BindKind::Date,
        Type::Boolean => BindKind::Boolean,
        Type::Raw { .. } => BindKind::Raw,
        // A national text goes as one, an NVARCHAR2, so that a character which the set of NLS_LANG
        // lacks keeps (Pro*COBOL Developer's Guide 26, 14.8.5; 12.2, 4.9 on 4-32).
        Type::Nvarchar2 { .. } | Type::Nchar { .. } => BindKind::National,
        _ => BindKind::Text,
    }
}

/// A value which a statement of SQL gave back, into a variable of a type: the DATE and
/// TIMESTAMP columns of a database come as such, those with a time zone, and all in the answers of
/// a description, as texts in the default formats of the session, which fit a DATE or a TIMESTAMP
/// variable (measured on Oracle Free 23.26.4).
fn fitted_from_db(v: Value, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    let nls = Nls::session();
    if let Value::Text(t) = &v {
        // The text form of a BINARY_FLOAT or BINARY_DOUBLE NaN or infinity into a number is
        // ORA-03087 or ORA-01426 when it is of such a column, and ORA-06502 when it is a text of
        // the database; which it is, only SELECT INTO tells here (`binary::from_column`).
        if matches!(to, Type::Number { .. } | Type::Integer { .. }) && matches!(t.as_str(), "Nan" | "Inf" | "-Inf") {
            return Err(not_yet("the text Nan, Inf or -Inf of the database into a number other than by SELECT INTO, whose error depends on the type of its column"));
        }
        match to {
            Type::Date => {
                if let Ok(d) = convert::parse_datetime(t, &convert::date_format(), &nls) {
                    return fitted(Value::Date(d.whole_seconds()), to, not_null, at);
                }
                if let Ok(d) = convert::parse_datetime(t, &convert::timestamp_format(), &nls) {
                    return fitted(Value::Timestamp(Stamp::plain(d)), to, not_null, at);
                }
            }
            Type::Timestamp { .. } => {
                // A DATE column comes as a text of DD-MON-RR, which a TIMESTAMP field takes at
                // midnight (measured: SELECT D into a TIMESTAMP field is 2020-01-02 00:00:00).
                if let Ok(d) = convert::parse_datetime(t, &convert::timestamp_format(), &nls) {
                    return fitted(Value::Timestamp(Stamp::plain(d)), to, not_null, at);
                }
                if let Ok(d) = convert::parse_datetime(t, &convert::date_format(), &nls) {
                    return fitted(Value::Timestamp(Stamp::plain(d)), to, not_null, at);
                }
            }
            Type::TimestampTz { .. } => {
                if let Ok((d, offset)) = parse_tz_text(t, at) {
                    return fitted(Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: 9 }), to, not_null, at);
                }
            }
            Type::TimestampLtz { .. } => {
                if let Ok(utc) = parse_ltz_text(t, at) {
                    return fitted(Value::Timestamp(Stamp { at: utc, zone: Zone::Local, digits: 9 }), to, not_null, at);
                }
            }
            Type::YearMonth { .. } => {
                use crate::datetime::{interval_text, Field, Interval};
                if let Some(Interval::YearMonth(m)) = interval_text(t, Field::Year, Some(Field::Month)) {
                    return fitted(Value::YearMonth(m), to, not_null, at);
                }
            }
            Type::DaySecond { .. } => {
                use crate::datetime::{interval_text, Field, Interval};
                if let Some(Interval::DaySecond(n)) = interval_text(t, Field::Day, Some(Field::Second)) {
                    return fitted(Value::DaySecond(n), to, not_null, at);
                }
            }
            _ => {}
        }
    }
    fitted(v, to, not_null, at)
}

/// A value of a row into a field of a record: an INTERVAL column comes as its text, which an
/// INTERVAL field takes as [`fitted_from_db`] does; any other as an assignment converts it.
fn fitted_field(v: Value, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    if matches!(to, Type::YearMonth { .. } | Type::DaySecond { .. }) {
        fitted_from_db(v, to, not_null, at)
    } else {
        fitted(v, to, not_null, at)
    }
}

/// A LIMIT value as Oracle shows it in PLS-00438: NULL with a space before it, a text literal as
/// its text, a number as written.
fn limit_text(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Null => " NULL".into(),
        ExprKind::Text(t) => t.clone(),
        ExprKind::Number(n) => n.clone(),
        _ => target_text(e),
    }
}

/// The text of a target of INTO, for a message of the compilation.
fn target_text(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Bind(b) => format!(":{b}"),
        ExprKind::Name(n) => n.iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join("."),
        ExprKind::Element { base, arguments } => format!("{}({})", target_text(base), arguments.iter().map(target_text).collect::<Vec<_>>().join(", ")),
        ExprKind::Component { base, name } => format!("{}.{}", target_text(base), name.text),
        ExprKind::Number(n) => n.clone(),
        ExprKind::Text(t) => format!("'{t}'"),
        ExprKind::Null => " NULL".into(),
        _ => "?".into(),
    }
}

/// A value of PL/SQL as a bind variable of a statement of SQL.
fn bind_for_value(value: &Value, family: Option<Family>, table: bool) -> Done<Bind> {
    let kind = match family {
        Some(Family::Number) => BindKind::Number,
        Some(Family::Composite(_) | Family::Record { .. }) => {
            return Err(not_yet(if table { "a host table itself in a statement of SQL, which takes an element :T(i) of it" } else { "a value of this type in a statement of SQL" }));
        }
        // A national text (an NVARCHAR2 or NCHAR, a PIC N host variable) as an NVARCHAR2
        // (`bind_kind_for`).
        _ if matches!(value, Value::NText(_) | Value::NChar(_)) => BindKind::National,
        _ => BindKind::Text,
    };
    let value = match value {
        Value::Null => None,
        Value::Number(n) => Some(n.client_text()),
        Value::Integer(i, _) => Some(i.to_string()),
        Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => Some(t.clone()),
        _ => return Err(not_yet("a value of this type in a statement of SQL")),
    };
    Ok(Bind { value, kind })
}

/// The value of a column or a returned value of a statement of SQL, with a BOOLEAN as the
/// database gives it (measured: a BOOLEAN of a cursor fetched into a BOOLEAN field or variable).
fn bind_value(b: &Bind) -> Done<Value> {
    cell_value(b)
}

/// A dynamic statement of SQL with each placeholder `:name` changed to its place `:1`, `:2` and
/// so on, in order: the OCI statement binds by those places, while the text of a dynamic
/// statement may repeat a name (LR 23, ch. 8, "Repeated Placeholder Names in Dynamic SQL
/// Statements": each place is a bind variable of its own). Text in quotes and comments is kept.
fn rewrite_dynamic_placeholders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut quote: Option<char> = None;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut count = 0usize;
    while let Some(c) = chars.next() {
        if line_comment {
            out.push(c);
            if c == '\n' {
                line_comment = false;
            }
            continue;
        }
        if block_comment {
            out.push(c);
            if c == '*' && chars.peek() == Some(&'/') {
                out.push(chars.next().unwrap_or('/'));
                block_comment = false;
            }
            continue;
        }
        if let Some(q) = quote {
            out.push(c);
            if c == q {
                if chars.peek() == Some(&q) {
                    out.push(chars.next().unwrap_or(q));
                } else {
                    quote = None;
                }
            }
            continue;
        }
        if c == '-' && chars.peek() == Some(&'-') {
            line_comment = true;
            out.push(c);
            out.push(chars.next().unwrap_or('-'));
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            block_comment = true;
            out.push(c);
            out.push(chars.next().unwrap_or('*'));
            continue;
        }
        if c == '\'' || c == '"' {
            quote = Some(c);
            out.push(c);
            continue;
        }
        if c == ':' && chars.peek().is_some_and(|d| d.is_alphanumeric() || matches!(d, '_' | '#' | '$')) {
            while chars.peek().is_some_and(|d| d.is_alphanumeric() || matches!(d, '_' | '#' | '$')) {
                chars.next();
            }
            count += 1;
            out.push_str(&format!(":{count}"));
            continue;
        }
        out.push(c);
    }
    out
}

/// The placeholders of a dynamic SQL statement, in the order of their places (LR 23, ch. 8,
/// "Repeated Placeholder Names in Dynamic SQL Statements": each place is a bind variable of its
/// own).
fn placeholder_names(text: &str) -> Vec<String> {
    crate::lexer::tokens(text)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| match t.kind {
            Kind::Bind(b) => Some(b),
            _ => None,
        })
        .collect()
}

/// The unique placeholders of a dynamic PL/SQL block, in the order of their first places: all
/// the same name is one bind variable (LR 23, ch. 8, "Repeated Placeholder Names in Dynamic SQL
/// Statements").
fn unique_placeholder_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in placeholder_names(text) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Checks that the placeholders of a dynamic statement are given exactly this many bind
/// arguments (measured on Oracle Database Free 23.26.4: ORA-01008 for a placeholder with no
/// argument, ORA-01006 for an argument which no placeholder takes).
fn check_dynamic_binds(placeholders: usize, given: usize, at: Pos) -> Done<()> {
    if given < placeholders {
        let n = given + 1;
        return Err(raised(1008, &format!("ORA-01008: value for bind variable placeholder {n} was not provided"), at));
    }
    if given > placeholders {
        return Err(raised(1006, "ORA-01006: Bind variable does not exist.", at));
    }
    Ok(())
}

/// The unique bind variables of a dynamic PL/SQL block, in the order of their first places,
/// and whether each is read or written there: a bind followed by `:=` or after INTO is written,
/// any other is read. Oracle checks the modes of USING against these positions before the block
/// runs, even in a branch which is not taken (measured on Oracle Database Free 23.26.4: ORA-06536
/// for an IN bind bound to an OUT position, ORA-06537 for an OUT bind bound to an IN position).
fn block_bind_uses(text: &str) -> (Vec<String>, Vec<bool>, Vec<bool>) {
    let toks = tokens(text).unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    let mut reads: Vec<bool> = Vec::new();
    let mut writes: Vec<bool> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let Kind::Bind(name) = &t.kind else { continue };
        let j = match names.iter().position(|n| n == name) {
            Some(j) => j,
            None => {
                names.push(name.clone());
                reads.push(false);
                writes.push(false);
                names.len() - 1
            }
        };
        let word = |back: usize, w: &str| i >= back && matches!(&toks[i - back].kind, Kind::Word(x) if x == w);
        // OUT and IN OUT of USING (measured on Oracle Database Free 23.26.4: ORA-06536 for an IN argument, and for IN OUT ORA-06537 for an OUT one).
        let out = word(1, "OUT");
        let write = out || word(1, "INTO") || matches!(toks.get(i + 1).map(|t| &t.kind), Some(Kind::Symbol(":=")));
        writes[j] |= write;
        reads[j] |= !write || out && word(2, "IN");
    }
    (names, reads, writes)
}

/// What a block does with one of its bind variables, in all its places ([`bind_use`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BindUse {
    reads: bool,
    gives: bool,
    /// It has a place in USING IN OUT of EXECUTE IMMEDIATE.
    using_in_out: bool,
}

/// Whether the block of the tokens `toks` reads its bind variable `name` or one of its elements, `:T(i)`,
/// and whether it gives one a value: by `:=`, INTO, OUT of USING, or an argument of an OUT parameter
/// (`assigned`, of the compilation). IN OUT and a method, `:T.DELETE`, do both. A place counts also in a
/// branch which is not taken, as Oracle takes a host table for OUT or IN OUT by the text of the block
/// (measured on Oracle Database Free 23.26.4, T0656).
fn bind_use(toks: &[crate::lexer::Token], name: &str, assigned: &[(Pos, bool)]) -> BindUse {
    let symbol = |i: usize, s: &str| matches!(toks.get(i).map(|t| &t.kind), Some(Kind::Symbol(x)) if *x == s);
    let word = |i: usize, w: &str| matches!(toks.get(i).map(|t| &t.kind), Some(Kind::Word(x)) if x == w);
    let after_parentheses = |i: usize| closing(toks, i).map_or(toks.len(), |close| close + 1);
    // Where each target of INTO begins. That of INSERT INTO is a table, and no bind variable.
    let mut into: Vec<usize> = Vec::new();
    for start in (0..toks.len()).filter(|&i| word(i, "INTO")) {
        let mut i = start + 1;
        loop {
            into.push(i);
            i += 1;
            loop {
                if symbol(i, "(") {
                    i = after_parentheses(i);
                } else if symbol(i, ".") {
                    i += 2;
                } else {
                    break;
                }
            }
            if !symbol(i, ",") {
                break;
            }
            i += 1;
        }
    }
    let mut found = BindUse::default();
    for (i, t) in toks.iter().enumerate().filter(|(_, t)| matches!(&t.kind, Kind::Bind(b) if b == name)) {
        let out = i > 0 && word(i - 1, "OUT");
        let argument = assigned.iter().find(|(at, _)| *at == t.at);
        let after = if symbol(i + 1, "(") { after_parentheses(i + 1) } else { i + 1 };
        let method = symbol(i + 1, ".");
        let gives = symbol(after, ":=") || into.contains(&i) || out || argument.is_some() || method;
        let in_out = out && i > 1 && word(i - 2, "IN") || argument.is_some_and(|a| a.1) || method;
        found.gives |= gives;
        found.using_in_out |= out && i > 1 && word(i - 2, "IN");
        found.reads |= !gives || in_out;
    }
    found
}

/// How many places of a dynamic SQL statement are in its RETURNING INTO clause: they are the
/// last places of the statement. Oracle binds them as OUT positions (measured: ORA-06536 for an
/// IN bind there, ORA-06537 for an OUT bind elsewhere).
fn returning_placeholders(text: &str) -> usize {
    let toks = tokens(text).unwrap_or_default();
    let mut returning = false;
    let mut count = 0usize;
    for t in &toks {
        match &t.kind {
            Kind::Word(w) if w == "RETURNING" => returning = true,
            Kind::Bind(_) if returning => count += 1,
            _ => {}
        }
    }
    count
}

/// Whether a dynamic SQL string is a block of PL/SQL of its own.
fn is_dynamic_block(text: &str) -> bool {
    match crate::lexer::tokens(text).ok().and_then(|t| t.into_iter().next()) {
        Some(t) => match t.kind {
            Kind::Word(w) => w == "BEGIN" || w == "DECLARE",
            Kind::Symbol("<<") => true,
            _ => false,
        },
        None => false,
    }
}

/// The family of a column of a query, from the code which DBMS_SQL gives it, for the type check
/// of a strong REF CURSOR: VARCHAR2 and CHAR are text, NUMBER is a number, DATE a datetime, and
/// INTERVAL YEAR TO MONTH (182) and DAY TO SECOND (183) intervals.
fn strong_column_family(code: i32) -> Result<Family, Stop> {
    match code {
        1 | 96 => Ok(Family::Text),
        2 | 100 | 101 => Ok(Family::Number),
        12 => Ok(Family::Datetime),
        182 => Ok(Family::YearMonth),
        183 => Ok(Family::DaySecond),
        _ => Err(not_yet("a column of a strong REF CURSOR whose type is neither a text, a number, a date nor an interval")),
    }
}

/// A column of a query by the type code of DBMS_SQL.DESCRIBE_COLUMNS, for a refusal (measured on
/// Oracle Free 23.26.4: CLOB and NCLOB 112, BLOB 113, UROWID 208).
fn column_kind(code: i32) -> String {
    match code {
        112 => "a CLOB or NCLOB column (type 112 of DBMS_SQL)".into(),
        113 => "a BLOB column (type 113 of DBMS_SQL), which the interpreter does not convert to RAW yet (measured on Oracle Free 23.26.4: RAW(50) gets 0A0B)".into(),
        208 => "a UROWID column (type 208 of DBMS_SQL)".into(),
        _ => format!("a column of the type {code} of DBMS_SQL"),
    }
}

/// The record type of the implicit record of a cursor FOR loop (LR 23, ch. 14, "Cursor FOR LOOP
/// Statement"), from the columns of its query. It has the shape of a %ROWTYPE of the same
/// columns (measured: it is assigned to a record of a type definition of the same field types).
fn record_type_of(columns: &[Column], name: &str, _next_type: &mut u32) -> Result<Type, Stop> {
    composite::record_of_columns(name, columns)
}

/// The control of a cursor FOR loop (LR 23, ch. 14, "Cursor FOR LOOP Statement"): a query in
/// parentheses, a single expression which is an explicit cursor, with or without arguments, or a
/// cursor variable.
enum CursorControl<'e> {
    Query(&'e SqlStatement, &'e IterationControl),
    Explicit { name: &'e [Name], arguments: &'e [Expr], control: &'e IterationControl },
    Variable { name: &'e [Name], control: &'e IterationControl },
}

impl CursorControl<'_> {
    fn control(&self) -> &IterationControl {
        match self {
            CursorControl::Query(_, c) | CursorControl::Explicit { control: c, .. } | CursorControl::Variable { control: c, .. } => c,
        }
    }
}

/// What a FOR loop uses which Oracle Database 19 does not have, if anything. The extended
/// iterators of FOR came with Oracle Database 21c (PL/SQL Language Reference 21, 1.1.1 and
/// 5.2.2): stepped ranges, single expression controls, collection controls, predicates, MUTABLE
/// and IMMUTABLE, explicit iterand types and several controls. Oracle Database 19 has only
/// `FOR index IN [REVERSE] lower_bound .. upper_bound LOOP` and the cursor FOR loop, of an
/// explicit cursor or a query, without REVERSE (PL/SQL Language Reference 19, FOR LOOP Statement
/// and Cursor FOR LOOP Statement). A cursor variable in a cursor FOR loop came with 21c too
/// (PL/SQL Language Reference 19, "Restrictions on Cursor Variables": "You cannot use a cursor
/// variable in a cursor FOR LOOP statement"; 21, 5.2.2.7).
fn for_after_19(iterands: &[Iterand], controls: &[IterationControl], m: &Machine) -> Option<String> {
    let extended = "the extended iterators of FOR, which came with Oracle Database 21c (PL/SQL Language Reference 21, 1.1.1 and 5.2.2; 19 has only FOR index IN [REVERSE] lower_bound .. upper_bound and a cursor FOR loop)";
    if iterands.len() != 1 || iterands.iter().any(|it| it.mutable.is_some() || it.data_type.is_some()) || controls.len() != 1 {
        return Some(format!("{extended} in Oracle Database 19"));
    }
    let control = &controls[0];
    if control.stopping.is_some() || control.skipping.is_some() {
        return Some(format!("{extended} in Oracle Database 19"));
    }
    match &control.kind {
        IterationKind::Stepped { step: None, .. } => None,
        IterationKind::Query(_) if !control.reverse => None,
        IterationKind::Single { repeat: false, .. } => match m.cursor_control(controls) {
            Some(CursorControl::Explicit { .. } | CursorControl::Query(..)) if !control.reverse => None,
            Some(CursorControl::Variable { .. }) => {
                Some("a cursor variable in a cursor FOR loop in Oracle Database 19: it came with Oracle Database 21c (PL/SQL Language Reference 21, 5.2.2.7; 19, Restrictions on Cursor Variables)".into())
            }
            _ => Some(format!("{extended} in Oracle Database 19")),
        },
        _ => Some(format!("{extended} in Oracle Database 19")),
    }
}

/// Whether a statement is ALTER SESSION, which may change the formats and the time zone of the session.
pub fn is_alter_session(text: &str) -> bool {
    let words = leading_words(text);
    words.first().is_some_and(|w| w == "ALTER") && words.get(1).is_some_and(|w| w == "SESSION")
}

/// The words of a statement of SQL without its comments and literals, in upper case. A text of which PL/SQL has no lexical units
/// further on gives those before.
fn leading_words(text: &str) -> Vec<String> {
    let mut end = text.len();
    loop {
        match tokens(&text[..end]) {
            Ok(t) => {
                return t
                    .into_iter()
                    .filter_map(|t| match t.kind {
                        Kind::Word(w) => Some(w),
                        _ => None,
                    })
                    .collect()
            }
            Err(_) => match text[..end].rfind(char::is_whitespace) {
                Some(at) => end = at,
                None => return Vec::new(),
            },
        }
    }
}

/// Whether a dynamic statement which the database executes may change the settings of the session: ALTER SESSION, and a CALL, whose
/// subprogram may do so (DBMS_SESSION.SET_NLS).
fn changes_session(text: &str) -> bool {
    is_alter_session(text) || leading_words(text).first().is_some_and(|w| w == "CALL")
}

/// The settings by which conversions go that a statement names: the NLS parameters and TIME_ZONE of an ALTER SESSION, or DBMS_SESSION in a
/// CALL; `None` for any other statement.
fn session_settings(text: &str) -> Option<String> {
    let words = leading_words(text);
    let named: Vec<&str> = match is_alter_session(text) {
        true => words.iter().map(String::as_str).filter(|w| w.starts_with("NLS_") || *w == "TIME_ZONE").collect(),
        false if words.first().is_some_and(|w| w == "CALL") => words.iter().map(String::as_str).filter(|w| *w == "DBMS_SESSION").collect(),
        false => Vec::new(),
    };
    (!named.is_empty()).then(|| named.join(", "))
}

/// Why what goes by a setting of the session is refused after a statement changed it which no database executed.
fn without_database(named: &str) -> String {
    format!("a session whose settings the program changes ({named}) where no database tells what they are then: connect of [database] has it")
}

/// Which columns of a query are SYSTIMESTAMP or CURRENT_TIMESTAMP alone, whose century is that of now, by their places. None of a query
/// with a set operator, whose other rows may be of any time.
pub fn clock_columns(query: &str) -> Vec<bool> {
    let mut out = Vec::new();
    let Ok(toks) = tokens(query) else { return out };
    let mut toks = toks.into_iter().map(|t| t.kind);
    if toks.next() != Some(Kind::Word("SELECT".into())) {
        return out;
    }
    let (mut depth, mut item, mut listed) = (0usize, Vec::new(), true);
    for k in toks {
        match &k {
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => depth = depth.saturating_sub(1),
            _ => {}
        }
        if !listed {
            if depth == 0 && matches!(&k, Kind::Word(w) if matches!(w.as_str(), "UNION" | "INTERSECT" | "MINUS" | "EXCEPT")) {
                return Vec::new();
            }
            continue;
        }
        let from = matches!(&k, Kind::Word(w) if w == "FROM");
        if depth == 0 && (from || matches!(k, Kind::Symbol(","))) {
            out.push(matches!(&item[..], [Kind::Word(w)] if w == "SYSTIMESTAMP" || w == "CURRENT_TIMESTAMP"));
            item.clear();
            listed = !from;
            continue;
        }
        item.push(k);
    }
    out
}

/// The value of a column for a target of the type `to`. One with a time zone comes from the database as the text of its default format,
/// which a DATE or TIMESTAMP cannot be made of again where the format leaves out a part of it, such as the century: refused.
fn column_value(b: &Bind, to: Option<&Type>) -> Done<Value> {
    if let (Some(_), BindKind::Zoned(of), true) = (&b.value, b.kind, to.is_none_or(|t| t.family() == Family::Datetime)) {
        if let Some(format) = convert::zoned_loses(of) {
            return Err(not_yet(&format!(
                "a column with a time zone into a DATE or TIMESTAMP variable, as its text in the session ({format}) does not tell the year with \
                 its century and era (SYYYY), the month, the day, the time of day with its fraction and the time zone; TO_CHAR with a format which has them, an \
                 ALTER SESSION before the block, or plsql = \"database\" of [database] gives it whole"
            )));
        }
        // The text has the format of the column, whatever the type of the variable.
        if let (Some(t), Some(_)) = (&b.value, to) {
            let at = Pos::default();
            return Ok(Value::Timestamp(match of {
                cobaltite_plsql_base::Zoned::Local => Stamp { at: parse_ltz_text(t, at)?, zone: Zone::Local, digits: 9 },
                _ => {
                    let (d, offset) = parse_tz_text(t, at)?;
                    Stamp { at: d, zone: Zone::Offset(offset), digits: 9 }
                }
            }));
        }
    }
    cell_value(b)
}

/// The first word of a statement of SQL, in upper case; empty if none.
fn first_word(text: &str) -> String {
    match crate::lexer::tokens(text).ok().and_then(|t| t.into_iter().next()) {
        Some(t) => match t.kind {
            Kind::Word(w) => w,
            _ => String::new(),
        },
        None => String::new(),
    }
}

/// What a compile error of a statement of SQL is, from what DBMS_SQL tells of it: the error
/// which Oracle Database Free 23.26.4 tells when the block is compiled, or that it is not told
/// at the compilation but at the execution (measured).
enum SqlCompile {
    Compile { at: Pos, message: String },
    Defer,
    Refuse,
}

/// The first line of a message of Oracle, which is what ORA-06550 quotes.
fn first_line(message: &str) -> &str {
    message.lines().next().unwrap_or_default()
}

/// Whether a token is a comparison of an expression, where Oracle tells ORA-00932 (measured:
/// `=`, `<`, `IN` and `BETWEEN`, while a comparison in the WHERE clause points at it and one
/// of the SET clause of an UPDATE at the expression).
fn is_comparison(kind: &Kind) -> bool {
    matches!(kind, Kind::Symbol("=" | "<>" | "!=" | "~=" | "^=" | "<" | ">" | "<=" | ">="))
        || matches!(kind, Kind::Word(w) if w == "IN" || w == "BETWEEN" || w == "LIKE")
}

/// Whether the token `j` is in the expression of a SET clause of an UPDATE and not in its WHERE
/// clause, where Oracle tells ORA-00932 at the expression itself (measured).
fn in_update_set(q: &SqlStatement, j: usize) -> bool {
    if q.kind != SqlKind::Update {
        return false;
    }
    let mut depth = 0i32;
    let mut in_set = false;
    for (i, t) in q.tokens.iter().enumerate() {
        if i == j {
            return in_set;
        }
        match &t.kind {
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => depth -= 1,
            Kind::Word(w) if depth == 0 && w == "SET" => in_set = true,
            Kind::Word(w) if depth == 0 && w == "WHERE" => in_set = false,
            _ => {}
        }
    }
    false
}

/// The comparison of an expression: the nearest before the token which DBMS_SQL points at,
/// which is the right operand of the comparison, or inside a subquery which is one (measured:
/// `D = 1`, `1 = D`, `D = N + 1`, `1 = (SELECT D ...)`, `D IN (1)`, `D BETWEEN 1 AND 2`).
fn comparison_before(q: &SqlStatement, j: usize) -> Option<Pos> {
    (0..j).rev().find(|&i| is_comparison(&q.tokens[i].kind)).map(|i| q.tokens[i].at)
}

/// The token INTO of the INTO clause of a SELECT, whose range starts at BULK COLLECT or INTO.
fn into_token(q: &SqlStatement) -> Option<Pos> {
    let r = q.into.as_ref()?;
    (r.start..r.end)
        .find(|&i| matches!(&q.tokens[i].kind, Kind::Word(w) if w == "INTO"))
        .or(Some(r.start))
        .and_then(|i| q.tokens.get(i))
        .map(|t| t.at)
}

/// Whether a SELECT has a FROM at its top level after the INTO clause: without one Oracle
/// tells ORA-00923 at the token after the targets (measured: `SELECT N INTO v PLSQL_E` and
/// `SELECT N INTO v NOFROM PLSQL_E`), while with no token after them it tells ORA-00904 at
/// the name (measured: `SELECT N INTO v`).
fn from_after_into(q: &SqlStatement, from: usize) -> bool {
    let mut depth = 0i32;
    for t in &q.tokens[from..] {
        match &t.kind {
            Kind::Word(w) if depth == 0 && w == "FROM" => return true,
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => depth -= 1,
            _ => {}
        }
    }
    false
}

/// The byte which the line and column of `p` are in `source`, if any.
fn source_byte(source: &str, p: Pos) -> Option<usize> {
    let (mut line, mut column) = (1u32, 1u32);
    for (i, c) in source.char_indices() {
        if line == p.line && column == p.column {
            return Some(i);
        }
        if c == '\n' {
            line += 1;
            column = 1;
        } else {
            column += crate::lexer::columns_of(c);
        }
    }
    if line == p.line && column == p.column {
        Some(source.len())
    } else {
        None
    }
}

/// The text which Oracle quotes before the token where a statement has a syntax error: the
/// statement as it is written, with its first word in upper case, and the last 30 characters
/// after "..." when it is longer (measured on Oracle Free 23.26.4: `SELECT 1 from dual whr `,
/// and `...n into v from PLSQL_E where n ` for the same statement with INTO).
fn source_context(source: &str, from: Pos, to: Pos) -> Option<String> {
    let a = source_byte(source, from)?;
    let b = source_byte(source, to)?;
    if b < a {
        return None;
    }
    let raw = &source[a..b];
    let mut out = String::new();
    let mut first = true;
    for c in raw.chars() {
        let word = c.is_alphanumeric() || matches!(c, '_' | '$' | '#');
        if first && word {
            out.extend(c.to_uppercase());
        } else {
            first = false;
            out.push(c);
        }
    }
    let chars: Vec<char> = out.chars().collect();
    if chars.len() > 30 {
        // Oracle keeps the last 30 characters, but starts at the beginning of a token when the
        // cut would be inside one (measured: "...n into v from PLSQL_E whr " has 26 characters
        // because "select" would make 33, while "...n into v from PLSQL_E where n " has 30).
        let mut start = chars.len() - 30;
        while start > 0 && !chars[start - 1].is_whitespace() {
            start += 1;
        }
        while start < chars.len() && chars[start].is_whitespace() {
            start += 1;
        }
        Some(format!("...{}", chars[start..].iter().collect::<String>()))
    } else {
        Some(out)
    }
}

/// ORA-00932 of DBMS_SQL has the expression in parentheses, as `expression (1)` or
/// `expression ("PLSQL_E"."N"+1)`; Oracle drops it (measured on Oracle Free 23.26.4).
fn without_expression_name(message: &str) -> String {
    if let Some(a) = message.find("expression (") {
        if let Some(b) = message[a..].find(") is of ") {
            let mut out = String::from(&message[..a]);
            out.push_str("expression");
            out.push_str(&message[a + b + 1..]);
            return out;
        }
    }
    message.to_string()
}

/// What the PL/SQL compiler tells of an error of a statement of SQL when the block is compiled.
/// Oracle Database Free 23.26.4 tells these at the place and with the message of the manual
/// messages of ORA, while DBMS_SQL tells some at another place and with another text (measured);
/// the others, which no page explains, are refused.
fn map_sql_compile_error(
    q: &SqlStatement,
    text_len: usize,
    offsets: &[Option<usize>],
    code: i32,
    message: &str,
    offset: usize,
    source: Option<&str>,
) -> SqlCompile {
    // GROUP BY and not a single group: Oracle tells them at the execution with ORA-06512, not
    // at the compilation with ORA-06550 (measured on Oracle Free 23.26.4).
    if code == 979 || code == 937 {
        return SqlCompile::Defer;
    }
    let known = matches!(
        code,
        903 | 904 | 907 | 909 | 911 | 913 | 918 | 923 | 925 | 928 | 932 | 934 | 936 | 942 | 947 | 984 | 1789 | 1790 | 2000 | 22848 | 3047 | 3049
    );
    if !known {
        return SqlCompile::Refuse;
    }
    // A SELECT INTO without FROM: Oracle tells ORA-00923 at the token after the targets when
    // there is one (measured: SELECT N INTO v PLSQL_E and SELECT N INTO v NOFROM PLSQL_E),
    // while DBMS_SQL sees ORA-00904 or ORA-00923 at another token.
    if code == 904 || code == 923 {
        if let Some(r) = q.into.as_ref() {
            if q.kind == SqlKind::Select
                && q.tokens.get(r.end).is_some()
                && !from_after_into(q, r.end)
            {
                return SqlCompile::Compile {
                    at: q.tokens[r.end].at,
                    message: "ORA-00923: FROM keyword not found where expected".into(),
                };
            }
        }
    }
    let j = if offset >= text_len {
        None
    } else {
        offsets
            .iter()
            .enumerate()
            .filter(|(_, o)| o.is_some_and(|o| o <= offset))
            .map(|(i, _)| i)
            .last()
    };
    let mut at = j.and_then(|i| q.tokens.get(i)).map_or(q.end, |t| t.at);
    let base = first_line(message);
    let mut msg = base.to_string();
    match code {
        942 => msg = "ORA-00942: table or view does not exist".into(),
        932 => {
            msg = without_expression_name(base);
            if let Some(i) = j {
                if !in_update_set(q, i) {
                    if let Some(p) = comparison_before(q, i) {
                        at = p;
                    }
                }
            }
        }
        // A missing expression or right parenthesis which DBMS_SQL sees at the FROM which the
        // text without INTO now has there: Oracle tells it at INTO (measured: SELECT N, INTO v
        // FROM ... and SELECT COUNT(* INTO v FROM ...).
        936 | 907 => {
            if let (Some(r), Some(i)) = (q.into.as_ref(), j) {
                if i == r.end {
                    if let Some(p) = into_token(q) {
                        at = p;
                    }
                }
            }
        }
        3047 | 3049 => {
            let Some(src) = source else {
                return SqlCompile::Refuse;
            };
            let Some(i) = j else {
                return SqlCompile::Refuse;
            };
            let Some(first) = q.tokens.first() else {
                return SqlCompile::Refuse;
            };
            let Some(to) = q.tokens.get(i) else {
                return SqlCompile::Refuse;
            };
            let Some(ctx) = source_context(src, first.at, to.at) else {
                return SqlCompile::Refuse;
            };
            let Some((head, _)) = base.split_once(" following '") else {
                return SqlCompile::Refuse;
            };
            msg = format!("{head} following '{ctx}'");
        }
        _ => {}
    }
    SqlCompile::Compile { at, message: msg }
}

/// Whether the query of a cursor has FOR UPDATE at its top level (LR 23, ch. 14, "Explicit
/// Cursor Declaration and Definition"): only such a cursor can appear in WHERE CURRENT OF.
fn query_is_for_update(q: &SqlStatement) -> bool {
    let mut depth = 0usize;
    let mut i = 0;
    while i < q.tokens.len() {
        match &q.tokens[i].kind {
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => depth = depth.saturating_sub(1),
            Kind::Word(w) if depth == 0 && w == "FOR" => {
                if matches!(q.tokens.get(i + 1).map(|t| &t.kind), Some(Kind::Word(o)) if o == "UPDATE") {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// The text of a query with `, ROWID` before its top-level FROM, for a cursor with FOR UPDATE
/// which a WHERE CURRENT OF can use: the database gives the ROWID of the row which FETCH got.
fn add_rowid_to_query(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut seen_select = false;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == q {
                if i + 1 < b.len() && b[i + 1] == q {
                    i += 2;
                    continue;
                }
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'\'' | b'"' => {
                quote = Some(c);
                i += 1;
            }
            b'-' if i + 1 < b.len() && b[i + 1] == b'-' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'*' => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 2;
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                i += 1;
            }
            _ if (c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c == b'#') && depth == 0 => {
                let start = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'$' | b'#' | b'@')) {
                    i += 1;
                }
                let w = &text[start..i];
                if w.eq_ignore_ascii_case("SELECT") {
                    seen_select = true;
                } else if seen_select && w.eq_ignore_ascii_case("FROM") {
                    return Some(format!("{} , ROWID {}", &text[..start], &text[start..]));
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// A name of PL/SQL in a statement of SQL, which is a bind variable if it is no column: its
/// tokens from `start` to `end`, and the name.
#[derive(Clone, Debug)]
struct Candidate {
    start: usize,
    end: usize,
    name: Vec<Name>,
    /// A field `r.f` of a record variable or an element `c(i)` of a collection variable, which
    /// is a value in the statement (LR 23, ch. 7, "Description of Static SQL"; measured on
    /// Oracle Free 23.26.4: WHERE N = c(1) AND N = r.N), with `name` that of the variable.
    path: Option<Expr>,
    /// For a BINARY_FLOAT or a BINARY_DOUBLE variable, the function which makes its text form,
    /// which the statement gets, a value of its type again (TO_BINARY_FLOAT, TO_BINARY_DOUBLE).
    binary: Option<&'static str>,
}

/// What a bind variable of a statement of SQL is: a bind variable of the block, a variable, or an
/// element of a host table, `:T(i)`, whose index is of PL/SQL (Pro*COBOL Programmer's Guide 10.2,
/// 6-10 to 6-13).
#[derive(Clone, Debug)]
enum Slot {
    Bind(String),
    Variable(Vec<Name>),
    /// A field of a record variable or an element of a collection variable.
    Path(Expr),
    Element { name: String, index: Expr },
    /// An element `coll(i)` of a collection indexed by the index of the FORALL statement which
    /// this DML statement belongs to (LR 23, ch. 13, "FORALL Statement").
    ForallElement { collection: Vec<Name>, index: String, fields: Vec<Name> },
    /// The ROWID of the row which the last FETCH of the cursor of WHERE CURRENT OF got.
    CursorRowid { cursor: Vec<Name> },
}

/// `coll(i)` in the DML statement of a FORALL: its tokens, from the name of the collection
/// through the closing parenthesis or the last field, the name of the collection, and the fields
/// after the parenthesis of an element which is a record, `coll(i).f`.
#[derive(Clone, Debug)]
struct ForallElement {
    start: usize,
    end: usize,
    collection: Vec<Name>,
    index: String,
    fields: Vec<Name>,
}

/// A statement of SQL as the compilation resolved it: the text for the database, the text as it
/// is written, what each bind variable of the first is, and the type code of each column of a
/// query (empty for a statement which is no query, and without a database).
#[derive(Clone, Debug)]
struct Resolved {
    text: String,
    written: String,
    slots: Vec<Slot>,
    columns: Vec<i32>,
    /// RETURNING INTO: the type of each value which it gives back, one for each placeholder of
    /// INTO in `text`.
    kinds: Vec<ReturnKind>,
}

/// The text of a token of a statement of SQL.
fn token_text(k: &Kind) -> String {
    match k {
        Kind::Word(w) => w.clone(),
        Kind::Quoted(w) => format!("\"{w}\""),
        Kind::Number(n) => n.clone(),
        Kind::Text { value, national, .. } => format!("{}'{}'", if *national { "N" } else { "" }, value.replace('\'', "''")),
        Kind::Bind(b) => format!(":{b}"),
        Kind::Symbol(s) => s.to_string(),
        Kind::End => String::new(),
    }
}

/// The index of the parenthesis which closes the one at `open`, if there is one.
fn closing(tokens: &[crate::lexer::Token], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, t) in tokens.iter().enumerate().skip(open) {
        match &t.kind {
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

/// The text of a statement of SQL: for the database (`database`), without INTO, its bind
/// variables and the names `as_binds` being `:1`, `:2` and so on; else as it is written. With it,
/// where each token is in it, in bytes, and what each bind variable is. An element `:T(i)` of a
/// host table in it is one bind variable for the database, with its index of PL/SQL.
fn sql_text(q: &SqlStatement, as_binds: &[Candidate], database: bool, reserved: &[&str], elements: &[ForallElement]) -> (String, Vec<Option<usize>>, Vec<Slot>) {
    let mut out = String::new();
    let mut offsets = vec![None; q.tokens.len()];
    let mut slots = Vec::new();
    // No space around a dot, as of a column of a table.
    let mut glued = true;
    let mut i = 0;
    while i < q.tokens.len() {
        if let Some(into) = q.into.as_ref().filter(|r| database && r.start == i) {
            i = into.end;
            continue;
        }
        if let Some(into) = q.returning.as_ref().filter(|r| database && r.into.start == i) {
            i = into.into.end;
            continue;
        }
        if let Some(c) = q.current_of.as_ref().filter(|c| database && c.range.start == i) {
            if !glued {
                out.push(' ');
            }
            glued = false;
            slots.push(Slot::CursorRowid { cursor: c.cursor.clone() });
            out.push_str(&format!("ROWID = :{}", slots.len()));
            i = c.range.end;
            continue;
        }
        let t = &q.tokens[i];
        let dot = matches!(t.kind, Kind::Symbol("." | "@"));
        if !glued && !dot {
            out.push(' ');
        }
        glued = dot;
        offsets[i] = Some(out.len());
        if let Some(c) = as_binds.iter().find(|c| c.start == i) {
            slots.push(match &c.path {
                Some(e) => Slot::Path(e.clone()),
                None => Slot::Variable(c.name.clone()),
            });
            match c.binary {
                Some(f) => out.push_str(&format!("{f}(:{})", slots.len())),
                None => out.push_str(&format!(":{}", slots.len())),
            }
            i = c.end;
            continue;
        }
        if database {
            if let Some(e) = elements.iter().find(|e| e.start == i) {
                slots.push(Slot::ForallElement { collection: e.collection.clone(), index: e.index.clone(), fields: e.fields.clone() });
                out.push_str(&format!(":{}", slots.len()));
                i = e.end;
                continue;
            }
        }
        match &t.kind {
            Kind::Bind(b) if database => {
                let element = match q.tokens.get(i + 1).map(|t| &t.kind) {
                    Some(Kind::Symbol("(")) => closing(&q.tokens, i + 1).and_then(|close| {
                        let index = parse_expression(&q.tokens[i + 2..close], reserved)?;
                        Some((close, index))
                    }),
                    _ => None,
                };
                match element {
                    Some((close, index)) => {
                        slots.push(Slot::Element { name: b.clone(), index });
                        out.push_str(&format!(":{}", slots.len()));
                        i = close;
                    }
                    None => {
                        slots.push(Slot::Bind(b.clone()));
                        out.push_str(&format!(":{}", slots.len()));
                    }
                }
            }
            k => out.push_str(&token_text(k)),
        }
        i += 1;
    }
    // The database text of RETURNING ... INTO has the placeholders of INTO after the values of
    // the statement; the PL/SQL targets themselves are not of the database.
    if database {
        if let Some(r) = q.returning.as_ref() {
            // One placeholder for each expression of RETURNING: a record target has one for
            // each of its fields (r.exprs), and separate targets are one for each.
            out.push_str(" INTO ");
            for j in 0..r.exprs {
                if j > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!(":{}", slots.len() + j + 1));
            }
        }
    }
    (out, offsets, slots)
}

/// The attributes of the implicit cursor SQL which this has, and their families (LR 23, 7.2.1;
/// SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS are of FORALL).
fn sql_attribute(name: &str) -> Option<Family> {
    match name {
        "ROWCOUNT" => Some(Family::Number),
        "FOUND" | "NOTFOUND" | "ISOPEN" => Some(Family::Boolean),
        _ => None,
    }
}

impl Machine<'_> {
    /// What the name of an exception is, from the innermost block, or of a label and a name, or a
    /// predefined exception, also as STANDARD.name (measured: WHEN STANDARD.ZERO_DIVIDE). A
    /// user-defined exception hides a predefined one of its name (LR 23, "Redeclared Predefined
    /// Exceptions").
    fn named(&self, name: &[Name]) -> Option<Named> {
        let in_frame = |frame: &Frame, one: &str| -> Option<Named> {
            if let Some(e) = frame.exceptions.iter().rev().find(|e| e.name == one) {
                return Some(Named::Exception { user: Some(e.at), code: e.code });
            }
            None
        };
        let predefined = |one: &str| PREDEFINED.iter().find(|(n, _)| *n == one).map(|(_, c)| Named::Exception { user: None, code: Some(*c) });
        match name {
            [one] => {
                for (f, frame) in self.frames.iter().enumerate().rev() {
                    if let Some(n) = in_frame(frame, &one.text) {
                        return Some(n);
                    }
                    if let Some(at) = frame.variables.iter().rposition(|v| v.name == one.text) {
                        return Some(Named::Variable(Place::Variable { frame: f, at }));
                    }
                }
                predefined(&one.text)
            }
            [label, one] => match self.frames.iter().rposition(|frame| frame.labels.contains(&label.text)) {
                Some(f) => in_frame(&self.frames[f], &one.text).or_else(|| self.find(name).map(Named::Variable)),
                None if label.text == "STANDARD" => predefined(&one.text),
                None => None,
            },
            _ => None,
        }
    }

    /// The variable of a name, from the innermost block, or of a label and a name.
    fn find(&self, name: &[Name]) -> Option<Place> {
        let in_frame = |f: usize, frame: &Frame, one: &str| -> Option<Place> {
            if let Some((_, place)) = frame.aliases.iter().rev().find(|(n, _)| n == one) {
                return Some(*place);
            }
            frame.variables.iter().rposition(|v| v.name == one).map(|at| Place::Variable { frame: f, at })
        };
        match name {
            [one] => self.frames.iter().enumerate().rev().find_map(|(f, frame)| in_frame(f, frame, &one.text)),
            [label, one] => {
                if let Some(p) = self.frames.iter().enumerate().rev().find(|(_, frame)| frame.labels.contains(&label.text)).and_then(|(f, frame)| in_frame(f, frame, &one.text)) {
                    return Some(p);
                }
                // A variable of that name of a block hides the package of the name (a record of
                // it has its field elsewhere).
                if self.frames.iter().any(|f| f.variables.iter().any(|v| v.name == label.text) || f.aliases.iter().any(|(n, _)| *n == label.text)) {
                    return None;
                }
                let pi = self.session.stored.package_index(&label.text)?;
                let state = self.session.stored.packages[pi].state.as_ref()?;
                let at = state.variables.iter().rposition(|v| v.name == one.text)?;
                Some(Place::Package { package: pi, at })
            }
            _ => None,
        }
    }

    /// The subprograms of a stored package of a name `package.member` which its specification
    /// declares: those which the body keeps to itself cannot be called from outside (measured:
    /// PLS-00302 at the member).
    fn package_members(&self, name: &[Name]) -> Vec<Subprogram> {
        let [package, member] = name else { return Vec::new() };
        let Some(pi) = self.session.stored.package_index(&package.text) else { return Vec::new() };
        let pkg = &self.session.stored.packages[pi];
        let Some(state) = pkg.state.as_ref() else { return Vec::new() };
        state
            .subprograms
            .iter()
            .filter(|s| s.name.text == member.text && spec_declares(&pkg.spec, s))
            .cloned()
            .collect()
    }

    /// The PROCEDUREs and FUNCTIONs of a name which a block calls: those of the innermost block
    /// which declares any of the name, or the stored ones of the session.
    fn subprograms(&self, name: &[Name]) -> Vec<Subprogram> {
        let [one] = name else { return Vec::new() };
        for frame in self.frames.iter().rev() {
            if frame.aliases.iter().any(|(n, _)| *n == one.text) || frame.variables.iter().any(|v| v.name == one.text) {
                return Vec::new();
            }
            let found: Vec<Subprogram> = frame.subprograms.iter().filter(|s| s.name.text == one.text).cloned().collect();
            if !found.is_empty() {
                return found;
            }
        }
        self.session.stored.subprograms(&one.text).into_iter().cloned().collect()
    }

    /// The PROCEDUREs and FUNCTIONs which a call of `name` finds: a local or stored subprogram of
    /// one name, or the subprograms of a stored package `package.member`.
    fn callables(&self, name: &[Name]) -> Vec<Subprogram> {
        match name {
            [_] => self.subprograms(name),
            [_, _] => self.package_members(name),
            _ => Vec::new(),
        }
    }

    /// The frame of a stored package in whose body its subprograms run: the package's variables
    /// as those of the session, and its exceptions, types and subprograms.
    fn package_scope(&mut self, package: &str) -> Done<Frame> {
        let Some(pi) = self.session.stored.package_index(package) else {
            return Err(not_yet("a subprogram of a package which is not there"));
        };
        let Some(state) = self.session.stored.packages[pi].state.as_ref() else {
            return Err(not_yet("a call of a package without a body"));
        };
        let mut scope = Frame::default();
        scope.exceptions = state.exceptions.clone();
        scope.types = state.types.clone();
        scope.subprograms = state.subprograms.clone();
        scope.aliases = state.variables.iter().enumerate().map(|(i, v)| (v.name.clone(), Place::Package { package: pi, at: i })).collect();
        Ok(scope)
    }

    fn variable(&self, p: Place) -> &Variable {
        match p {
            Place::Variable { frame, at } => &self.frames[frame].variables[at],
            Place::Bind(i) => &self.binds[i],
            Place::Package { package, at } => &self.session.stored.packages[package].state.as_ref().expect("a package state").variables[at],
        }
    }

    /// The variable, to give it a value.
    fn variable_mut(&mut self, p: Place) -> &mut Variable {
        if let Place::Bind(i) = p {
            self.given_binds.insert(i);
        }
        self.at_place(p)
    }

    /// The variable, to mark its value, which gives it none.
    fn at_place(&mut self, p: Place) -> &mut Variable {
        match p {
            Place::Variable { frame, at } => &mut self.frames[frame].variables[at],
            Place::Bind(i) => &mut self.binds[i],
            Place::Package { package, at } => &mut self.session.stored.packages[package].state.as_mut().expect("a package state").variables[at],
        }
    }

    fn bind(&self, name: &str) -> Place {
        Place::Bind(self.bind_names[name])
    }

    /// The cursor which a name is: an explicit cursor, a cursor variable, or a variable which is
    /// no cursor, from the innermost block, or from the block of a label.
    fn find_cursor(&self, name: &[Name]) -> Option<CursorPlace> {
        let lookup = |f: usize, frame: &Frame, one: &Name| -> Option<CursorPlace> {
            if let Some(at) = frame.cursors.iter().rposition(|c| c.name == one.text) {
                return Some(CursorPlace::Explicit { frame: f, at });
            }
            if let Some(at) = frame.variables.iter().rposition(|v| v.name == one.text) {
                let p = Place::Variable { frame: f, at };
                return Some(if matches!(frame.variables[at].data_type, Type::RefCursor { .. }) { CursorPlace::Variable(p) } else { CursorPlace::NotCursor });
            }
            None
        };
        match name {
            [one] => self.frames.iter().enumerate().rev().find_map(|(f, frame)| lookup(f, frame, one)),
            [label, one] => self.frames.iter().enumerate().rev().find(|(_, frame)| frame.labels.contains(&label.text)).and_then(|(f, frame)| lookup(f, frame, one)),
            _ => None,
        }
    }

    /// The control of a cursor FOR loop, if these are its controls.
    fn cursor_control<'e>(&self, controls: &'e [IterationControl]) -> Option<CursorControl<'e>> {
        if controls.len() != 1 {
            return None;
        }
        let c = &controls[0];
        match &c.kind {
            IterationKind::Query(q) => Some(CursorControl::Query(q, c)),
            IterationKind::Single { repeat: false, expr } => {
                let no_args: &[Expr] = &[];
                let (name, arguments) = match &expr.kind {
                    ExprKind::Name(n) => (n.as_slice(), no_args),
                    ExprKind::Call { name, arguments } => (name.as_slice(), arguments.as_slice()),
                    _ => return None,
                };
                match self.find_cursor(name) {
                    Some(CursorPlace::Explicit { .. }) => Some(CursorControl::Explicit { name, arguments, control: c }),
                    Some(CursorPlace::Variable(_)) if arguments.is_empty() => Some(CursorControl::Variable { name, control: c }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The identity of the cursor of a cursor variable, if it has one open or closed.
    fn cursor_id(&self, place: CursorPlace) -> Option<u64> {
        match place {
            CursorPlace::Variable(p) => match &self.variable(p).value {
                Value::Cursor(id) => Some(*id),
                _ => None,
            },
            _ => None,
        }
    }

    fn cursor_state(&self, place: CursorPlace) -> Option<&CursorState> {
        match place {
            CursorPlace::Explicit { frame, at } => Some(&self.frames[frame].cursors[at].state),
            CursorPlace::Variable(_) => self.cursor_id(place).and_then(|id| self.cursor_states.get(&id)),
            CursorPlace::NotCursor => None,
        }
    }

    fn cursor_state_mut(&mut self, place: CursorPlace) -> Option<&mut CursorState> {
        match place {
            CursorPlace::Explicit { frame, at } => Some(&mut self.frames[frame].cursors[at].state),
            CursorPlace::Variable(_) => {
                let id = self.cursor_id(place)?;
                self.cursor_states.get_mut(&id)
            }
            CursorPlace::NotCursor => None,
        }
    }

    /// Closes a cursor handle of `Sql`, and forgets it; errors of the database are not reported.
    fn close_handle(&mut self, handle: u64) {
        self.open_handles.retain(|h| *h != handle);
        let _ = self.sql.borrow_mut().close(handle);
    }

    /// Closes the cursors of `Sql` which this block opened and did not close.
    fn close_all_handles(&mut self) {
        for handle in std::mem::take(&mut self.open_handles) {
            let _ = self.sql.borrow_mut().close(handle);
        }
    }
}

/// The type of a declaration, if it is one which this unit has.
/// A datatype of a cursor parameter (LR 23, ch. 14, "Explicit Cursor Declaration and Definition")):
/// it cannot have constraints, so VARCHAR2 alone is allowed, and has the maximum size of a
/// PL/SQL VARCHAR2.
fn cursor_parameter_type(t: &DataType) -> Result<Type, Stop> {
    if let [name] = t.name.as_slice() {
        if matches!(name.text.as_str(), "VARCHAR2" | "VARCHAR" | "STRING") && t.sizes.is_empty() && t.semantics.is_none() && t.attribute.is_none() {
            return Ok(Type::Varchar2 { size: 32767, chars: false });
        }
    }
    data_type(t)
}

fn data_type(t: &DataType) -> Result<Type, Stop> {
    let [name] = t.name.as_slice() else { return Err(not_yet("types of packages and schemas")) };
    let size = |i: usize| -> Option<&str> { t.sizes.get(i).map(|s| s.text.as_str()) };
    match name.text.as_str() {
        "NUMBER" | "INTEGER" | "INT" | "SMALLINT" | "DECIMAL" | "DEC" | "NUMERIC" => {
            // INTEGER, INT and SMALLINT are NUMBER(38,0) in PL/SQL; DECIMAL, DEC and NUMERIC
            // are NUMBER with their precision and scale (LR 23, ch. 4, NUMBER Data Types). "The NUMERIC and DECIMAL data types can specify
            // only fixed-point numbers. For those data types, the scale (s) defaults to 0" (SQL Language Reference 19, ch. 2, "ANSI, DB2,
            // and SQL/DS Data Types"; measured: CAST('12.5' AS DECIMAL) is 13).
            let whole = matches!(name.text.as_str(), "INTEGER" | "INT" | "SMALLINT");
            let fixed = whole || t.sizes.is_empty() && name.text != "NUMBER";
            let named = match name.text.as_str() {
                _ if !fixed => None,
                "INTEGER" | "INT" => Some(Whole::Integer),
                "SMALLINT" => Some(Whole::Smallint),
                _ => Some(Whole::Decimal),
            };
            if whole && !t.sizes.is_empty() {
                return Err(not_yet("INTEGER with a size"));
            }
            if t.semantics.is_some() || t.sizes.len() > 2 {
                return Err(not_yet("this NUMBER"));
            }
            let precision = match size(0) {
                None if fixed => Some(38),
                None | Some("*") => None,
                Some(p) => Some(p.parse::<u32>().map_err(|_| not_yet("this precision of NUMBER"))?),
            };
            let scale = match size(1) {
                None if fixed || precision.is_some() && !matches!(name.text.as_str(), "NUMBER") => Some(0),
                None => None,
                Some(s) => Some(s.parse::<i32>().map_err(|_| not_yet("this scale of NUMBER"))?),
            };
            Ok(Type::Number { precision, scale, whole: named })
        }
        "PLS_INTEGER" | "BINARY_INTEGER" | "SIMPLE_INTEGER" | "NATURAL" | "NATURALN" | "POSITIVE" | "POSITIVEN" | "SIGNTYPE" => {
            if !t.sizes.is_empty() || t.semantics.is_some() {
                return Err(not_yet("this integer type with a size"));
            }
            // PLS_INTEGER and BINARY_INTEGER; SIMPLE_INTEGER wraps; the subtypes have a range,
            // and the N ones are NOT NULL (LR 23, ch. 4, "PLS_INTEGER and BINARY_INTEGER Data
            // Types", "Predefined Subtypes of PLS_INTEGER Data Type", Table 4-3).
            let (wrap, min, max, not_null) = match name.text.as_str() {
                "SIMPLE_INTEGER" => (true, i32::MIN, i32::MAX, true),
                "NATURAL" => (false, 0, i32::MAX, false),
                "NATURALN" => (false, 0, i32::MAX, true),
                "POSITIVE" => (false, 1, i32::MAX, false),
                "POSITIVEN" => (false, 1, i32::MAX, true),
                "SIGNTYPE" => (false, -1, 1, false),
                _ => (false, i32::MIN, i32::MAX, false),
            };
            Ok(Type::Integer { wrap, min, max, not_null, binary: name.text == "BINARY_INTEGER" })
        }
        "VARCHAR2" | "VARCHAR" | "STRING" | "CHAR" | "CHARACTER" => {
            // VARCHAR and STRING are subtypes of VARCHAR2, CHARACTER of CHAR (LR 23, 4-23); the
            // length is from 1 to 32767, or PLS-00215 (measured: VARCHAR2(32768), VARCHAR2(0)).
            // Without a length, Oracle Database Free 23.26.4 takes VARCHAR2 (32767 bytes, measured:
            // DECLARE X VARCHAR2;) and CHAR (1); a length given with no size is refused.
            let size = match (size(0), t.sizes.len()) {
                (None, 0) if matches!(name.text.as_str(), "CHAR" | "CHARACTER") => 1,
                (None, 0) => 32767,
                (Some(s), 1) => match s.parse::<u32>() {
                    Ok(n) if (1..=32767).contains(&n) => n,
                    _ => {
                        return Err(Stop::Compiled(Compiled {
                            at: t.sizes[0].at,
                            pls: 215,
                            message: "String length constraints must be in range (1 .. 32767)".into(),
                            then: Then::Nothing,
                        }))
                    }
                },
                _ => return Err(not_yet("this text type without a size")),
            };
            let chars = t.semantics.as_deref() == Some("CHAR");
            Ok(match name.text.as_str() {
                "CHAR" | "CHARACTER" => Type::Char { size, chars },
                _ => Type::Varchar2 { size, chars },
            })
        }
        "BLOB" | "CLOB" | "NCLOB" | "BFILE" if t.sizes.is_empty() && t.semantics.is_none() => {
            let k = match name.text.as_str() {
                "BLOB" => LobType::Blob,
                "CLOB" => LobType::Clob,
                "NCLOB" => LobType::Nclob,
                _ => LobType::Bfile,
            };
            Ok(Type::Lob(k))
        }
        // NCHAR and NVARCHAR2 are in the national character set, AL16UTF16 on Oracle Database
        // Free 23.26.4; a size is in characters (measured: NVARCHAR2(5) takes 'ééé' and refuses
        // 'abcdef'; NCHAR(5) := 'ééé' is 5 characters and 10 bytes).
        "NCHAR" | "NVARCHAR2" => {
            if t.semantics.is_some() {
                return Err(not_yet("this national text type with CHAR or BYTE"));
            }
            let default = if name.text == "NCHAR" { 1 } else { 32767 };
            let size = match (size(0), t.sizes.len()) {
                (None, 0) => default,
                (Some(s), 1) => match s.parse::<u32>() {
                    Ok(n) if (1..=32767).contains(&n) => n,
                    _ => {
                        return Err(Stop::Compiled(Compiled {
                            at: t.sizes[0].at,
                            pls: 215,
                            message: "String length constraints must be in range (1 .. 32767)".into(),
                            then: Then::Nothing,
                        }))
                    }
                },
                _ => return Err(not_yet("this national text type without a size")),
            };
            Ok(if name.text == "NCHAR" { Type::Nchar { size } } else { Type::Nvarchar2 { size } })
        }
        "BOOLEAN" if t.sizes.is_empty() => Ok(Type::Boolean),
        "DATE" if t.sizes.is_empty() => Ok(Type::Date),
        // BINARY_FLOAT and BINARY_DOUBLE, and SIMPLE_FLOAT and SIMPLE_DOUBLE, which are NOT NULL
        // (LR 23, ch. 3; measured: BINARY_DOUBLE(10) is PLS-00566).
        "BINARY_FLOAT" | "BINARY_DOUBLE" | "SIMPLE_FLOAT" | "SIMPLE_DOUBLE" if !t.sizes.is_empty() => Err(Stop::Compiled(Compiled {
            at: t.at,
            pls: 566,
            message: format!("type name \"{}\" cannot be constrained", name.text),
            then: Then::Terminated,
        })),
        "BINARY_FLOAT" => Ok(Type::BinaryFloat { not_null: false }),
        "BINARY_DOUBLE" => Ok(Type::BinaryDouble { not_null: false }),
        "SIMPLE_FLOAT" => Ok(Type::BinaryFloat { not_null: true }),
        "SIMPLE_DOUBLE" => Ok(Type::BinaryDouble { not_null: true }),
        "SYS_REFCURSOR" if t.sizes.is_empty() && t.semantics.is_none() => Ok(Type::RefCursor { id: 0, row: None }),
        // PL/SQL ROWID holds a rowid as characters (measured: its length is 18); it is a type of
        // its own, which RAW does not fit (measured: PLS-00382).
        "ROWID" if t.sizes.is_empty() => Ok(Type::Rowid),
        // A UROWID takes only a valid rowid: 'abc' is ORA-01410 (measured on Oracle Free
        // 23.26.4), which the interpreter does not check yet; a UROWID column into a VARCHAR2
        // is done.
        "UROWID" => Err(not_yet("a UROWID variable, which takes only a valid rowid (ORA-01410 otherwise, measured), not checked yet")),
        // RAW(n) holds n bytes as hexadecimal characters (measured: RAW(3) := 'ABC' gives
        // 0ABC of length 4; a longer value is ORA-06502 "raw variable length too long").
        "RAW" => match (size(0), t.sizes.len()) {
            (Some(s), 1) => match s.parse::<u32>() {
                Ok(n) if (1..=32767).contains(&n) => Ok(Type::Raw { size: n }),
                _ => Err(not_yet("this size of RAW")),
            },
            (None, 0) => Ok(Type::Raw { size: 1 }),
            _ => Err(not_yet("this RAW")),
        },
        // The precisions are from 0 to 9 (SQL Language Reference 23, 2-19 to 2-21).
        "TIMESTAMP" | "TIMESTAMP WITH TIME ZONE" | "TIMESTAMP WITH LOCAL TIME ZONE" | "INTERVAL YEAR TO MONTH" | "INTERVAL DAY TO SECOND" => {
            let digits = |i: usize, default: u32| -> Result<u32, Stop> {
                match size(i) {
                    None | Some("*") => Ok(default),
                    Some(p) => match p.parse::<u32>() {
                        Ok(p) if p <= 9 => Ok(p),
                        // Measured: TIMESTAMP(10) WITH TIME ZONE is PLS-00260 at the precision.
                        _ => Err(Stop::Compiled(Compiled {
                            at: match t.sizes.first() {
                                Some(s) => s.at,
                                None => t.at,
                            },
                            pls: 260,
                            message: "Datetime/Interval constraints must be in range (0 .. 9)".into(),
                            then: Then::Nothing,
                        })),
                    },
                }
            };
            Ok(match name.text.as_str() {
                "TIMESTAMP" => Type::Timestamp { precision: digits(0, 6)? },
                "TIMESTAMP WITH TIME ZONE" => Type::TimestampTz { precision: digits(0, 6)? },
                "TIMESTAMP WITH LOCAL TIME ZONE" => Type::TimestampLtz { precision: digits(0, 6)? },
                "INTERVAL YEAR TO MONTH" => Type::YearMonth { precision: digits(0, 2)? },
                _ => Type::DaySecond { day: digits(0, 2)?, fraction: digits(1, 6)? },
            })
        }
        other => Err(not_yet(&format!("the data type {other}"))),
    }
}

/// The family of the result of an arithmetic operator, by Table 2-5 of the SQL Language Reference
/// 23 (Matrix of Datetime Arithmetic, 2-23): `Err` where the table has a dash, which is PLS-00306
/// (measured: DATE + DATE, DATE * 2); `Ok(None)` where it is not known before it runs, as DATE -
/// DATE is a NUMBER but TIMESTAMP - TIMESTAMP an INTERVAL, or an operand is a text, which is
/// converted.
fn arith_family(op: Binary, l: Option<Family>, r: Option<Family>) -> Result<Option<Family>, ()> {
    use Family::*;
    let (Some(l), Some(r)) = (l, r) else {
        return if l == Some(Boolean) || r == Some(Boolean) { Err(()) } else { Ok(None) };
    };
    if l == Text || r == Text {
        return if l == Boolean || r == Boolean { Err(()) } else { Ok(None) };
    }
    let f = match (op, l, r) {
        (_, Number, Number) => Some(Number),
        (Binary::Plus, Datetime, Number | YearMonth | DaySecond) | (Binary::Plus, Number | YearMonth | DaySecond, Datetime) => Some(Datetime),
        (Binary::Minus, Datetime, Number | YearMonth | DaySecond) => Some(Datetime),
        (Binary::Minus, Datetime, Datetime) => None,
        (Binary::Plus | Binary::Minus, YearMonth, YearMonth) => Some(YearMonth),
        (Binary::Plus | Binary::Minus, DaySecond, DaySecond) => Some(DaySecond),
        (Binary::Times, YearMonth, Number) | (Binary::Times, Number, YearMonth) | (Binary::Divide, YearMonth, Number) => Some(YearMonth),
        (Binary::Times, DaySecond, Number) | (Binary::Times, Number, DaySecond) | (Binary::Divide, DaySecond, Number) => Some(DaySecond),
        _ => return Err(()),
    };
    Ok(f)
}

/// Whether two values of these families can be compared: of one family, or one a text, which is
/// converted (Table 3-5 of LR 23; measured: TRUE = 1 is PLS-00306).
fn comparable(l: Family, r: Family) -> bool {
    if l == Family::Cursor || r == Family::Cursor || matches!(l, Family::Lob(_)) || matches!(r, Family::Lob(_)) {
        return false;
    }
    l == r || (l == Family::Text || r == Family::Text) && l != Family::Boolean && r != Family::Boolean
}

fn return_family(m: &Machine, sub: &Subprogram) -> Option<Family> {
    sub.return_type.as_ref().and_then(|t| m.declared_type(t).ok()).map(|(ty, _)| ty.family())
}

/// The family of the value of an expression, as far as the compiler knows it: `None` for NULL,
/// which fits any, and where it is not known before it runs.
fn family_of(m: &Machine, e: &Expr) -> Option<Family> {
    // A part of a record or a collection, a collection method, a constructor.
    if let Some(f) = composite::family(m, e) {
        return f;
    }
    match &e.kind {
        ExprKind::Number(_) => Some(Family::Number),
        ExprKind::Text(t) if t.is_empty() => None,
        ExprKind::Text(_) => Some(Family::Text),
        ExprKind::Boolean(_) => Some(Family::Boolean),
        ExprKind::Null => None,
        ExprKind::Name(n) => match m.find(n) {
            Some(p) => Some(m.variable(p).data_type.family()),
            None => sql_function(m, n)
                .map(|(_, f)| f)
                .or_else(|| packages::random_family(m, n))
                .or_else(|| utl_raw::name_family(m, n))
                .or_else(|| session::function_of(m, n).map(session::family))
                .or_else(|| {
                    let candidates = m.callables(n);
                    resolve_overload(m, &candidates, &[], true).ok().and_then(|(i, _)| return_family(m, &candidates[i]))
                }),
        },
        ExprKind::Call { name, arguments } if !m.callables(name).is_empty() => {
            let candidates = m.callables(name);
            resolve_overload(m, &candidates, arguments, true).ok().and_then(|(i, _)| return_family(m, &candidates[i]))
        }
        ExprKind::Call { name, .. } if sql_function(m, name).is_some() => sql_function(m, name).map(|(_, f)| f),
        ExprKind::Call { name, .. } if packages::random_family(m, name).is_some() => packages::random_family(m, name),
        ExprKind::Call { name, .. } if utl_raw::function_of(m, name).is_some() => utl_raw::function_of(m, name).map(utl_raw::family),
        ExprKind::Call { name, .. } if session::function_of(m, name).is_some() => session::function_of(m, name).map(session::family),
        ExprKind::Call { name, .. } if dbms_lob::family(m, name).is_some() => dbms_lob::family(m, name),
        ExprKind::Bind(b) => Some(m.variable(m.bind(b)).data_type.family()),
        ExprKind::Call { name, arguments } if functions::is_function(m, name) => functions::family(m, name, arguments),
        ExprKind::Cast { data_type: ty, .. } => data_type(ty).ok().map(|t| t.family()),
        ExprKind::Call { name, .. } if matches!(name.as_slice(), [one] if ["TO_NUMBER", "MOD"].contains(&one.text.as_str())) => Some(Family::Number),
        ExprKind::Call { .. } | ExprKind::Case { .. } => None,
        ExprKind::Association { value, .. } => family_of(m, value),
        ExprKind::Component { .. } | ExprKind::Element { .. } => None,
        ExprKind::Datetime { .. } => Some(Family::Datetime),
        ExprKind::SqlAttribute(a) => sql_attribute(&a.text),
        ExprKind::CursorAttribute { attribute, .. } => match attribute.text.as_str() {
            "ISOPEN" | "FOUND" | "NOTFOUND" => Some(Family::Boolean),
            "ROWCOUNT" => Some(Family::Number),
            _ => None,
        },
        ExprKind::SqlBulkRowcount(_) | ExprKind::SqlBulkExceptionCount(_) | ExprKind::SqlBulkException { .. } => Some(Family::Number),
        ExprKind::Interval(crate::datetime::Interval::YearMonth(_), _) => Some(Family::YearMonth),
        ExprKind::Interval(crate::datetime::Interval::DaySecond(_), _) => Some(Family::DaySecond),
        ExprKind::AtTimeZone { .. } => Some(Family::Datetime),
        ExprKind::Extract { .. } => Some(Family::Number),
        // Of another type it is an error by itself (measured: :X := NOT SYSDATE has only PLS-00306).
        ExprKind::Unary(Unary::Not, v) => family_of(m, v).is_none_or(|f| f == Family::Boolean).then_some(Family::Boolean),
        ExprKind::IsNull { .. }
        | ExprKind::IsNan { .. }
        | ExprKind::IsInfinite { .. }
        | ExprKind::Between { .. }
        | ExprKind::Like { .. }
        | ExprKind::In { .. } => Some(Family::Boolean),
        ExprKind::Unary(_, _) => Some(Family::Number),
        ExprKind::Binary { op, left, right, .. } => match op {
            Binary::Power | Binary::Times | Binary::Divide | Binary::Plus | Binary::Minus | Binary::Modulo => {
                arith_family(*op, family_of(m, left), family_of(m, right)).ok().flatten()
            }
            Binary::Concat => Some(concatenated_lob(m, left, right).map_or(Family::Text, Family::Lob)),
            _ => Some(Family::Boolean),
        },
    }
}

/// The LOB which `||` gives of these operands, or `None` for a text: "If either argument is a CLOB, the result is a temporary CLOB" (SQL Language
/// Reference 19, ch. 4, Concatenation Operator), and an NCLOB where one is an NCLOB or a national text (ch. 7, CONCAT, "equivalent to the
/// concatenation operator": CONCAT(CLOB, NCLOB), CONCAT(NCLOB, NCHAR), CONCAT(NCLOB, CHAR) and CONCAT(NCHAR, CLOB) return NCLOB). Of a national
/// text which is no variable only the run knows that it is one.
fn concatenated_lob(m: &Machine, left: &Expr, right: &Expr) -> Option<LobType> {
    let types = [left, right].map(|x| match_type_of_expr(m, x));
    let national = || [left, right].iter().any(|x| matches!(declared_type_of_part(m, x), Some(Type::Nvarchar2 { .. } | Type::Nchar { .. })));
    if types.contains(&MatchType::Lob(LobType::Nclob)) {
        Some(LobType::Nclob)
    } else if types.contains(&MatchType::Lob(LobType::Clob)) {
        Some(if national() { LobType::Nclob } else { LobType::Clob })
    } else {
        None
    }
}

/// RAISE_APPLICATION_ERROR, or DBMS_STANDARD.RAISE_APPLICATION_ERROR.
fn is_raise_application_error(name: &[Name]) -> bool {
    match name {
        [one] => one.text == "RAISE_APPLICATION_ERROR",
        [package, one] => package.text == "DBMS_STANDARD" && one.text == "RAISE_APPLICATION_ERROR",
        _ => false,
    }
}

/// SQLCODE and SQLERRM, unless a variable has the name (LR 23, ch. 14, "SQLCODE Function" and
/// "SQLERRM Function"): which of them, and its family, a NUMBER and a text.
fn sql_function(m: &Machine, name: &[Name]) -> Option<(&'static str, Family)> {
    if let Some(f) = time_function(m, name) {
        return Some((f, Family::Datetime));
    }
    let [one] = name else { return None };
    if m.find(name).is_some() {
        return None;
    }
    match one.text.as_str() {
        "SQLCODE" => Some(("SQLCODE", Family::Number)),
        "SQLERRM" => Some(("SQLERRM", Family::Text)),
        // With or without parentheses (SQL Language Reference 23, ch. 7; measured on Oracle Database Free 23.26.4).
        "SESSIONTIMEZONE" => Some(("SESSIONTIMEZONE", Family::Text)),
        "DBTIMEZONE" => Some(("DBTIMEZONE", Family::Text)),
        c => binary::constant_name(c).map(|c| (c, Family::Number)),
    }
}

/// The niladic function of time which a name is (SQL Language Reference 23, ch. 7: SYSDATE, CURRENT_DATE, CURRENT_TIMESTAMP, LOCALTIMESTAMP
/// and SYSTIMESTAMP), with or without parentheses, and with the prefixes STANDARD and SYS.STANDARD, unless a variable or a subprogram has
/// its name (measured on Oracle Database Free 23.26.4).
fn time_function(m: &Machine, name: &[Name]) -> Option<&'static str> {
    let one = match name {
        [one] => one,
        [s, one] if s.text == "STANDARD" => one,
        [s, p, one] if s.text == "SYS" && p.text == "STANDARD" => one,
        _ => return None,
    };
    let f = ["SYSDATE", "CURRENT_DATE", "CURRENT_TIMESTAMP", "LOCALTIMESTAMP", "SYSTIMESTAMP"].into_iter().find(|f| one.text == *f)?;
    (m.find(&name[..1]).is_none() && m.callables(name).is_empty()).then_some(f)
}

/// What Oracle tells of a name which is not declared (measured on Oracle Database Free 23.26.4, tests/measured/unknown-names.txt): PLS-00201 with its first two names;
/// PLS-00302 at the name which a package does not have; and PLS-00225 at the last name where those before it, or the first of them, are a function or a procedure, as
/// in SYSDATE.X.
fn unknown_name(m: &Machine, name: &[Name]) -> Unknown {
    if let Some(u) = after_a_subprogram(m, name) {
        return u;
    }
    let component = |n: &Name| Unknown { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text) };
    if let Some(packages::Named::Unknown(n)) = packages::named(m, name) {
        return component(n);
    }
    if let Some(dbms_lob::Named::Unknown(n)) = dbms_lob::named(m, name).filter(|_| dbms_lob::constant(m, name).is_none()) {
        return component(n);
    }
    match name {
        [standard, n, ..] if standard.text == "STANDARD" => return component(n),
        // As a call of what a stored package does not have.
        [package, n] if m.session.stored.has_state(&package.text) => return component(n),
        _ => {}
    }
    let shown = name.iter().take(2).map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
    Unknown { at: name[0].at, pls: 201, message: format!("identifier '{shown}' must be declared") }
}

/// PLS-00225 for a name after that of a function or a procedure. Not where the block is within that subprogram, whose own names it can qualify.
fn after_a_subprogram(m: &Machine, name: &[Name]) -> Option<Unknown> {
    if m.frames.iter().any(|f| f.labels.contains(&name[0].text) || f.subprogram.as_ref() == Some(&name[0].text)) {
        return None;
    }
    let subprogram = |n: &[Name]| {
        m.find(n).is_none()
            && (!m.callables(n).is_empty()
                || sql_function(m, n).is_some_and(|(f, _)| binary::constant_name(f).is_none())
                || session::function_of(m, n).is_some()
                || functions::is_function(m, n)
                || matches!(n, [one] if ["TO_CHAR", "TO_NUMBER", "TO_DATE", "TO_TIMESTAMP"].contains(&one.text.as_str())))
    };
    let n = (1..name.len()).find(|&n| subprogram(&name[..n]))?;
    Some(Unknown { at: name[name.len() - 1].at, pls: 225, message: format!("subprogram or cursor '{}' reference is out of scope", name[n - 1].text) })
}

/// Whether an expression is a CAST to BOOLEAN.
fn casts_to_boolean(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Cast { data_type: ty, .. } if matches!(data_type(ty), Ok(Type::Boolean)))
}

/// Whether an expression gives the value of a CAST to BOOLEAN, which Oracle converts to a text or a number where it goes straight into one, as it does not convert
/// a BOOLEAN variable (measured on Oracle Database Free 23.26.4, tests/measured/casts-boolean.txt): the CAST, but not that of NULL; NOT of it; and a CASE with only such
/// results.
fn gives_boolean_cast(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Cast { value, .. } => casts_to_boolean(e) && !matches!(value.kind, ExprKind::Null),
        ExprKind::Unary(Unary::Not, v) => gives_boolean_cast(v),
        ExprKind::Case { whens, otherwise, .. } => whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).all(gives_boolean_cast),
        _ => false,
    }
}

/// Whether the value of a CAST to BOOLEAN goes into a variable of this type (measured as [`gives_boolean_cast`]): a text is TRUE or FALSE, a number 1 or 0. Not into a
/// PLS_INTEGER, to which there is no CAST of a BOOLEAN either; there is one to BINARY_INTEGER.
fn takes_boolean_cast(to: &Type) -> bool {
    match to {
        Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } | Type::Number { .. } | Type::BinaryFloat { .. } | Type::BinaryDouble { .. } => true,
        Type::Integer { wrap, min, binary, .. } => *wrap || *binary || *min != i32::MIN,
        _ => false,
    }
}

/// Whether a value of one family can be assigned to a variable of another: a text converts into
/// any but BOOLEAN, and NUMBER into a text, but a NUMBER, a datetime and an interval not into each
/// other (LR 23, ch. 4, "Implicit Data Conversion"; PLS-00382 of Oracle Database Free 23, measured
/// for BOOLEAN into NUMBER and an INTERVAL into NUMBER).
fn assignable(from: Family, to: Family) -> bool {
    // A record or a collection only into a variable of its type (LR 23, ch. 6, "Data Type
    // Compatibility"; measured: PLS-00382). A record of a %ROWTYPE, of a cursor FOR loop or from
    // a table column (a structural record) also takes a record of the same shape, of any type
    // definition.
    if let (Family::Record { id: a, shape: sa }, Family::Record { id: b, shape: sb }) = (from, to) {
        return a == b || ((a | b) & 0x8000_0000 != 0 && sa == sb);
    }
    if matches!(from, Family::Composite(_) | Family::Record { .. }) || matches!(to, Family::Composite(_) | Family::Record { .. }) || from == Family::Cursor || to == Family::Cursor {
        return from == to;
    }
    // A RAW which is no variable yet (SYS_GUID): into a text, a CHAR or a RAW, which are of the
    // family of texts; not into a NUMBER, a DATE, a BOOLEAN or a CLOB (measured: SYS_GUID into
    // VARCHAR2, CHAR and RAW(16) compiles; into NUMBER, DATE and CLOB it is PLS-00382).
    if from == Family::Raw || to == Family::Raw {
        return from == Family::Raw && to == Family::Text;
    }
    if let (Family::Lob(a), Family::Lob(b)) = (from, to) {
        return a == b || matches!((a, b), (LobType::Clob, LobType::Nclob) | (LobType::Nclob, LobType::Clob));
    }
    if let Family::Lob(k) = to {
        return matches!(k, LobType::Clob | LobType::Nclob) && from == Family::Text;
    }
    if matches!(from, Family::Lob(_)) {
        return false;
    }
    from == to || (from == Family::Text || to == Family::Text) && from != Family::Boolean && to != Family::Boolean
}

/// Whether a value of one type can be assigned to a variable of another, where one of them is a LOB (PL/SQL User's Guide and Reference 10.2,
/// Table 3-1, "Implicit Conversions"; each pair measured at Oracle Database Free 23.26.4): CLOB and NCLOB to and from the texts, but not RAW
/// and ROWID, whose family is that of the texts, and BLOB to and from RAW. `None` where neither is a LOB, or a type is not known.
fn lob_assignable(from: MatchType, to: MatchType) -> Option<bool> {
    let known = |t| !matches!(t, MatchType::Null | MatchType::Other);
    let lob = |t| matches!(t, MatchType::Lob(_));
    (known(from) && known(to) && (lob(from) || lob(to))).then(|| fit(from, to).is_some())
}

/// Whether a value cannot be assigned to a variable of a type, as far as the compiler knows it.
fn wrong_value(m: &Machine, value: &Expr, to: &Type) -> bool {
    if *to != Type::Boolean {
        if gives_boolean_cast(value) {
            return !takes_boolean_cast(to);
        }
        // The family of a CASE is not known. Measured of one with CAST(NULL AS BOOLEAN).
        if let ExprKind::Case { whens, otherwise, .. } = &value.kind {
            if whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).all(|r| casts_to_boolean(r) || gives_boolean_cast(r)) {
                return true;
            }
        }
    }
    unassignable(m, value, to)
}

/// [`wrong_value`] for a value which is no CAST to BOOLEAN.
fn unassignable(m: &Machine, value: &Expr, to: &Type) -> bool {
    match lob_assignable(match_type_of_expr(m, value), match_type_of_type(to)) {
        Some(fits) => !fits,
        None => family_of(m, value).is_some_and(|f| !assignable(f, to.family())),
    }
}

/// Whether a cursor variable of one type can be assigned to one of another: a weak cursor
/// variable (REF CURSOR without RETURN, or SYS_REFCURSOR) fits any; two strong cursor variables
/// only of the same type (measured on Oracle Database Free 23.26.4: distinct strong types with
/// the same RETURN record are PLS-00382, while weak and strong fit each other).
fn cursor_compatible(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (Type::RefCursor { id: a, row: ra }, Type::RefCursor { id: b, row: rb }) => ra.is_none() || rb.is_none() || a == b,
        _ => false,
    }
}

/// [`assignable`] for two known types, which tells cursor variables apart by their types.
fn assignable_types(from: &Type, to: &Type) -> bool {
    if raw_rowid_mismatch(from, to) {
        return false;
    }
    match (from, to) {
        (Type::RefCursor { .. }, Type::RefCursor { .. }) => cursor_compatible(from, to),
        _ => assignable(from.family(), to.family()),
    }
}

/// Whether the two types are RAW and ROWID: PLS-00382 into one another (measured on Oracle
/// Database Free 23.26.4), while ROWID and VARCHAR2 fit each other.
fn raw_rowid_mismatch(a: &Type, b: &Type) -> bool {
    matches!((a, b), (Type::Raw { .. }, Type::Rowid) | (Type::Rowid, Type::Raw { .. }))
}

/// The type code of DBMS_SQL DESCRIBE_COLUMNS and a target type which Oracle Database Free
/// 23.26.4 tells as ORA-00932 when SELECT INTO gives a column to it (measured: a ROWID column
/// into a RAW field, a RAW or NUMBER column into a ROWID field or variable, a DATE or TIMESTAMP
/// column into a NUMBER, RAW or ROWID field, a BOOLEAN column into a DATE or RAW field).
fn sql_described_mismatch(code: i32, ty: &Type) -> bool {
    match code {
        11 => matches!(ty, Type::Raw { .. } | Type::Number { .. } | Type::Integer { .. } | Type::Date | Type::Timestamp { .. } | Type::Boolean),
        23 => matches!(ty, Type::Rowid | Type::Number { .. } | Type::Integer { .. } | Type::Date | Type::Timestamp { .. } | Type::Boolean),
        2 => matches!(ty, Type::Rowid | Type::Date | Type::Timestamp { .. } | Type::Raw { .. }),
        12 | 180 => matches!(ty, Type::Number { .. } | Type::Integer { .. } | Type::Raw { .. } | Type::Rowid | Type::Boolean),
        252 => matches!(ty, Type::Date | Type::Timestamp { .. } | Type::Raw { .. } | Type::Rowid),
        _ => false,
    }
}

/// The name of a type of a column of DBMS_SQL in ORA-00932: RAW is BINARY (measured on Oracle
/// Database Free 23.26.4: `expression is of data type ROWID, which is incompatible with
/// expected data type BINARY`).
fn ora_code_type_name(code: i32) -> Option<&'static str> {
    match code {
        1 => Some("VARCHAR2"),
        96 => Some("CHAR"),
        2 => Some("NUMBER"),
        12 => Some("DATE"),
        180 => Some("TIMESTAMP"),
        23 => Some("BINARY"),
        11 => Some("ROWID"),
        252 => Some("BOOLEAN"),
        _ => None,
    }
}

fn ora_expected_type_name(ty: &Type) -> Option<&'static str> {
    match ty {
        Type::Number { .. } | Type::Integer { .. } => Some("NUMBER"),
        Type::Varchar2 { .. } => Some("VARCHAR2"),
        Type::Char { .. } => Some("CHAR"),
        Type::Nvarchar2 { .. } => Some("NVARCHAR2"),
        Type::Nchar { .. } => Some("NCHAR"),
        Type::Raw { .. } => Some("BINARY"),
        Type::Rowid => Some("ROWID"),
        Type::Boolean => Some("BOOLEAN"),
        Type::Date => Some("DATE"),
        Type::Timestamp { .. } => Some("TIMESTAMP"),
        _ => None,
    }
}

/// The token where a column of the SELECT list begins, by its place from 0: Oracle Database Free
/// 23.26.4 tells ORA-00932 of SELECT INTO a column of another type there (measured: at ROWID in
/// `SELECT ROWID INTO v`, at 1 in `SELECT 1 INTO r`).
fn select_item_at(q: &SqlStatement, item: usize) -> Option<Pos> {
    let end = q.into.as_ref().map_or(q.tokens.len(), |r| r.start);
    let mut depth = 0i32;
    let mut seen_select = false;
    let mut current = 0usize;
    let mut start: Option<usize> = None;
    for i in 0..end {
        let kind = &q.tokens[i].kind;
        if !seen_select {
            if depth == 0 && matches!(kind, Kind::Word(w) if w == "SELECT") {
                seen_select = true;
            }
            match kind {
                Kind::Symbol("(") => depth += 1,
                Kind::Symbol(")") => depth -= 1,
                _ => {}
            }
            continue;
        }
        if depth == 0 {
            if matches!(kind, Kind::Word(w) if w == "FROM") {
                break;
            }
            if matches!(kind, Kind::Symbol(",")) {
                if current == item {
                    break;
                }
                current += 1;
                start = None;
                continue;
            }
            if start.is_none() {
                start = Some(i);
            }
        }
        match kind {
            Kind::Symbol("(") => depth += 1,
            Kind::Symbol(")") => depth -= 1,
            _ => {}
        }
    }
    if current == item {
        start.and_then(|s| q.tokens.get(s)).map(|t| t.at)
    } else {
        None
    }
}

/// The record type of the elements of a collection type, for BULK COLLECT INTO a collection of
/// records (LR 23, ch. 13, "BULK COLLECT Clause").
fn record_elements(ty: &Type) -> Option<Rc<RecordType>> {
    match ty {
        Type::Collection(c) => match &c.element {
            Type::Record(r) => Some(r.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a value of this type is one which BULK COLLECT puts into an element or a field here:
/// a number, a text, a date or a BOOLEAN.
fn bulk_scalar(ty: &Type) -> bool {
    matches!(ty.family(), Family::Number | Family::Text | Family::Datetime | Family::Boolean)
}

/// Whether a value of this type is one which BULK COLLECT of static SQL puts into an element or a
/// field: those of [`bulk_scalar`] and the INTERVALs.
fn bulk_scalar_or_interval(ty: &Type) -> bool {
    bulk_scalar(ty) || matches!(ty.family(), Family::YearMonth | Family::DaySecond)
}

/// How many columns BULK COLLECT INTO these targets takes: the fields of a collection of records
/// alone, or one for each target.
fn bulk_width(targets: &[Option<Type>]) -> usize {
    match targets {
        [Some(ty)] => record_elements(ty).map_or(1, |r| r.fields.len()),
        _ => targets.len(),
    }
}

/// Whether FETCH ... BULK COLLECT of an explicit cursor takes a column of a type code of
/// DBMS_SQL into an element or a field of this type, as the PL/SQL compiler of Oracle Database
/// Free 23.26.4 tells it (measured; PLS-00386 "type mismatch found at ... between FETCH cursor
/// and INTO variables" for `Some(false)`): a text goes into a number, a date or a RAW and is
/// converted when it runs; a number, a date, a RAW and a ROWID go into a text; NUMBER, DATE, RAW,
/// ROWID and BOOLEAN do not go into one another. `None` for a pair which was not measured.
fn fetch_bulk_fits(code: i32, ty: &Type) -> Option<bool> {
    let field = match ty {
        Type::Number { .. } | Type::Integer { .. } => 'N',
        Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } => 'T',
        Type::Raw { .. } => 'R',
        Type::Rowid => 'I',
        Type::Date | Type::Timestamp { .. } => 'D',
        Type::Boolean => 'B',
        _ => return None,
    };
    let column = match code {
        1 | 96 => 'T',
        2 => 'N',
        12 | 180 => 'D',
        23 => 'R',
        11 => 'I',
        252 => 'B',
        _ => return None,
    };
    match (column, field) {
        ('T', 'T' | 'N' | 'D' | 'R') | ('N', 'N' | 'T') | ('D', 'D' | 'T') | ('R', 'R' | 'T') | ('I', 'T' | 'I') | ('B', 'B') => Some(true),
        ('T', 'B') | ('N', 'D' | 'R' | 'B') | ('D', 'N' | 'R' | 'B') | ('R', 'N' | 'D' | 'B' | 'I') | ('I', 'N' | 'D' | 'R' | 'B') | ('B', 'N' | 'T' | 'D') => Some(false),
        _ => None,
    }
}

/// A value of a row of BULK COLLECT into an element or a field: as it fits a variable, but a
/// text or a RAW too long and a NUMBER beyond its precision are the errors of the bulk bind
/// (measured on Oracle Database Free 23.26.4: "Bulk Bind: Truncated Bind" for a VARCHAR2, a
/// RAW, a DATE into a short VARCHAR2; "Bulk bind: Error in define" for NUMBER(3) of 12345, in
/// collections of scalars and of records alike). A value which does not convert is refused:
/// Oracle raises the error of SQL there (ORA-01722 with ORA-03302 details, ORA-01858,
/// ORA-01465, ORA-61800), which no page explains.
fn bulk_fitted(v: Value, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    let null = v.is_null_like();
    match fitted_from_db(v, to, not_null, at) {
        Err(Stop::Raised(r)) if r.code == 6502 => {
            if r.message.ends_with("character string buffer too small") || r.message.ends_with("raw variable length too long") || !null && r.message == "ORA-06502: PL/SQL: value or conversion error" && matches!(to, Type::Varchar2 { .. } | Type::Char { .. }) {
                Err(value_error(Some("Bulk Bind: Truncated Bind"), at))
            } else if r.message.ends_with("number precision too large") {
                Err(value_error(Some("Bulk bind: Error in define"), at))
            } else {
                Err(not_yet("BULK COLLECT of a value which does not convert to its element or field, for which Oracle Database Free 23.26.4 raises the error of SQL (ORA-01722, ORA-01858, ORA-01465, ORA-61800; measured), which no page explains"))
            }
        }
        Err(Stop::Raised(_)) => Err(not_yet("BULK COLLECT of a value which does not convert to its element or field, for which Oracle Database Free 23.26.4 raises the error of SQL (measured), which no page explains")),
        done => done,
    }
}

/// The RETURN record type of a strong cursor variable type.
fn strong_cursor_row(ty: &Type) -> Option<Rc<RecordType>> {
    match ty {
        Type::RefCursor { row: Some(row), .. } => Some(row.clone()),
        _ => None,
    }
}

/// The integer types as CAST tells them apart, though they are one type or its subtypes elsewhere (measured on Oracle Database Free 23.26.4,
/// tests/measured/casts.txt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IntegerKind {
    /// PLS_INTEGER, and what arithmetic gives.
    Pls,
    /// BINARY_INTEGER, and a literal without a sign.
    Binary,
    /// SIMPLE_INTEGER: as BINARY_INTEGER, but arithmetic keeps it.
    Simple,
    Natural,
    Positive,
    Sign,
}

/// What CAST tells apart in the numbers which are no binary ones, as each was measured (tests/measured/casts.txt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NumberKind {
    Integer(IntegerKind),
    Whole(Whole),
    /// Of a precision or a scale.
    Sized,
    Plain,
}

fn number_kind_of_type(t: &Type) -> Option<NumberKind> {
    Some(match t {
        Type::Integer { wrap: true, .. } => NumberKind::Integer(IntegerKind::Simple),
        Type::Integer { binary: true, .. } => NumberKind::Integer(IntegerKind::Binary),
        Type::Integer { min: 0, .. } => NumberKind::Integer(IntegerKind::Natural),
        Type::Integer { min: 1, .. } => NumberKind::Integer(IntegerKind::Positive),
        Type::Integer { min: -1, .. } => NumberKind::Integer(IntegerKind::Sign),
        Type::Integer { .. } => NumberKind::Integer(IntegerKind::Pls),
        Type::Number { whole: Some(whole), .. } => NumberKind::Whole(*whole),
        Type::Number { precision: None, scale: None, .. } => NumberKind::Plain,
        Type::Number { .. } => NumberKind::Sized,
        _ => return None,
    })
}

/// The kind of an expression which is a number and no binary one, `None` where it was not measured.
fn number_kind(m: &Machine, e: &Expr) -> Option<NumberKind> {
    use IntegerKind::{Binary, Natural, Pls, Sign, Simple};
    use NumberKind::{Integer, Plain, Whole as Of};
    let ty = match_type_of_expr(m, e);
    let simple = |x: &Expr| number_kind(m, x) == Some(Integer(Simple));
    // Of what has one of the results as its value: PLS_INTEGER where all are, BINARY_INTEGER for the other integers and where they differ.
    let of_all = |results: &[&Expr]| match ty {
        MatchType::Number => results.iter().all(|r| matches!(match_type_of_expr(m, r), MatchType::Null | MatchType::PlsInteger | MatchType::Number)).then_some(Plain),
        MatchType::PlsInteger => {
            let kinds: Vec<_> = results.iter().filter(|r| !matches!(r.kind, ExprKind::Null)).map(|r| number_kind(m, r)).collect::<Option<_>>()?;
            Some(Integer(if kinds.iter().all(|k| *k == Integer(Pls)) { Pls } else { Binary }))
        }
        _ => None,
    };
    match &e.kind {
        ExprKind::Number(_) => return Some(if ty == MatchType::PlsInteger { Integer(Binary) } else { Plain }),
        ExprKind::Unary(Unary::Plus | Unary::Minus, x) => {
            return Some(match ty {
                MatchType::PlsInteger if simple(x) => Integer(Simple),
                MatchType::PlsInteger => Integer(Pls),
                _ => Plain,
            });
        }
        ExprKind::Binary { left, right, .. } => {
            let both = [left, right].iter().all(|x| simple(x) || matches!(x.kind, ExprKind::Number(_))) && (simple(left) || simple(right));
            return match ty {
                MatchType::PlsInteger => Some(Integer(if both { Simple } else { Pls })),
                MatchType::Number => Some(Plain),
                _ => None,
            };
        }
        ExprKind::Cast { data_type: ty, .. } => return data_type(ty).ok().and_then(|t| number_kind_of_type(&t)),
        ExprKind::Case { whens, otherwise, .. } => return of_all(&whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).collect::<Vec<_>>()),
        ExprKind::SqlBulkRowcount(_) => return Some(Of(Whole::Integer)),
        ExprKind::Association { value, .. } => return number_kind(m, value),
        _ => {}
    }
    if let Some(t) = declared_type_of_part(m, e) {
        return number_kind_of_type(&t);
    }
    if method_of(m, e).is_some() {
        return (ty == MatchType::PlsInteger).then_some(Integer(Binary));
    }
    if let ExprKind::Call { name, arguments } = &e.kind {
        // The functions of DBMS_LOB, and those of STANDARD for a CLOB, give an INTEGER.
        if dbms_lob::family(m, name).is_some() {
            return Some(Of(Whole::Integer));
        }
        if let Some(f) = utl_raw::function_of(m, name) {
            return (utl_raw::family(f) == Family::Number).then_some(if f == utl_raw::Function::CastToBinaryInteger { Integer(Binary) } else { Plain });
        }
        let of_lob = arguments.first().is_some_and(|a| matches!(match_type_of_expr(m, argument_value(a)), MatchType::Lob(_)));
        match name.last().map(|n| n.text.as_str()) {
            Some("ASCII") => return Some(Of(Whole::Integer)),
            Some("LENGTH" | "LENGTHB" | "INSTR" | "INSTRB" | "REGEXP_COUNT" | "REGEXP_INSTR") if of_lob => return Some(Of(Whole::Integer)),
            Some("LENGTH" | "LENGTHC" | "LENGTH2" | "LENGTH4") => return Some(Integer(Natural)),
            Some("SIGN") => return Some(Integer(Sign)),
            Some("NULLIF") => return number_kind(m, arguments.first()?),
            Some("COALESCE") => return of_all(&arguments.iter().collect::<Vec<_>>()),
            Some("ABS") if simple(arguments.first()?) => return Some(Integer(Simple)),
            // The others of a SIMPLE_INTEGER were not measured.
            _ if arguments.iter().any(simple) => return None,
            _ => {}
        }
    }
    match ty {
        MatchType::PlsInteger => Some(Integer(Pls)),
        MatchType::Number => Some(Plain),
        _ => None,
    }
}

/// The type of a CAST, as far as it is measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CastTo {
    Integer(IntegerKind),
    Whole(Whole),
    Number,
    Binary,
    Clob,
    Blob,
    Rowid,
    /// As [`cast_allowed`] says.
    Other(MatchType),
}

/// The type of the target of a CAST: `None` where this interpreter has no CAST to it, or it was not measured.
fn cast_to(ty: &DataType) -> Option<CastTo> {
    let ([name], None) = (ty.name.as_slice(), &ty.attribute) else { return None };
    Some(match name.text.as_str() {
        "PLS_INTEGER" => CastTo::Integer(IntegerKind::Pls),
        "BINARY_INTEGER" => CastTo::Integer(IntegerKind::Binary),
        "SIMPLE_INTEGER" => CastTo::Integer(IntegerKind::Simple),
        "NATURAL" => CastTo::Integer(IntegerKind::Natural),
        "POSITIVE" => CastTo::Integer(IntegerKind::Positive),
        "SIGNTYPE" => CastTo::Integer(IntegerKind::Sign),
        "INTEGER" | "INT" => CastTo::Whole(Whole::Integer),
        "SMALLINT" => CastTo::Whole(Whole::Smallint),
        "DECIMAL" | "DEC" | "NUMERIC" if ty.sizes.is_empty() => CastTo::Whole(Whole::Decimal),
        "NUMBER" => CastTo::Number,
        "BINARY_FLOAT" | "BINARY_DOUBLE" => CastTo::Binary,
        "CLOB" => CastTo::Clob,
        "BLOB" => CastTo::Blob,
        "ROWID" => CastTo::Rowid,
        _ => CastTo::Other(match data_type(ty).ok()? {
            Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } => MatchType::Text,
            Type::Raw { .. } => MatchType::Raw,
            Type::Boolean => MatchType::Boolean,
            Type::Date => MatchType::Date,
            Type::Timestamp { .. } => MatchType::Timestamp,
            Type::TimestampTz { .. } => MatchType::TimestampTz,
            Type::TimestampLtz { .. } => MatchType::TimestampLtz,
            Type::YearMonth { .. } => MatchType::Interval(0),
            Type::DaySecond { .. } => MatchType::Interval(1),
            _ => return None,
        }),
    })
}

/// What tells whether a CAST of a text to a text type goes.
enum TextOf {
    /// A literal, or a variable, a field or an element of any text type: to none.
    Held,
    /// What gives a VARCHAR2: to VARCHAR2 and NVARCHAR2.
    Varying,
    /// What gives a CHAR: to CHAR.
    Fixed,
}

/// Which text an expression gives, as far as it was measured on Oracle Database Free 23.26.4 (tests/measured/casts-texts.txt).
fn text_of(m: &Machine, e: &Expr) -> Option<TextOf> {
    let literal = |x: &Expr| matches!(x.kind, ExprKind::Text(_));
    let variable = |x: &Expr| matches!(composite::type_of(m, x), Some(Type::Varchar2 { .. }));
    let by_type = |t: &Type| match t {
        Type::Varchar2 { .. } => Some(TextOf::Varying),
        Type::Char { .. } => Some(TextOf::Fixed),
        _ => None,
    };
    let by_results = |results: &[&Expr]| {
        if results.iter().all(|r| literal(r)) {
            Some(TextOf::Fixed)
        } else {
            results.iter().all(|r| variable(r)).then_some(TextOf::Varying)
        }
    };
    if literal(e) || composite::type_of(m, e).is_some() {
        return Some(TextOf::Held);
    }
    let (name, arguments): (&[Name], &[Expr]) = match &e.kind {
        ExprKind::Binary { op: Binary::Concat, .. } => return Some(TextOf::Varying),
        ExprKind::Cast { data_type: ty, .. } => return matches!(data_type(ty), Ok(Type::Varchar2 { .. })).then_some(TextOf::Varying),
        ExprKind::Case { whens, otherwise, .. } => return by_results(&whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).collect::<Vec<_>>()),
        ExprKind::Name(n) => (n.as_slice(), &[]),
        ExprKind::Call { name, arguments } => (name.as_slice(), arguments.as_slice()),
        _ => return None,
    };
    if let Some(t) = declared_type_of_part(m, e) {
        return by_type(&t);
    }
    if !m.callables(name).is_empty() || m.find(name).is_some() {
        return None;
    }
    if sql_function(m, name).is_some_and(|(_, f)| f == Family::Text) || session::function_of(m, name).is_some_and(|f| session::family(f) == Family::Text) {
        return Some(TextOf::Varying);
    }
    let [one] = name else { return None };
    match one.text.as_str() {
        "TO_CHAR" | "UPPER" | "LOWER" | "INITCAP" | "SUBSTR" | "REPLACE" | "LPAD" | "TRIM" | "RTRIM" | "CHR" | "TRANSLATE" | "CONCAT" | "SOUNDEX" | "REGEXP_REPLACE" | "NLS_UPPER"
        | "RAWTOHEX" | "TZ_OFFSET" => Some(TextOf::Varying),
        "NVL" | "GREATEST" if arguments.iter().all(|a| literal(a) || variable(a)) => Some(TextOf::Varying),
        "COALESCE" if arguments.iter().all(literal) => Some(TextOf::Fixed),
        "NVL2" if arguments.iter().skip(1).all(literal) => Some(TextOf::Fixed),
        "NULLIF" if arguments.iter().all(literal) => Some(TextOf::Held),
        _ => None,
    }
}

/// Whether PL/SQL takes a CAST of this expression to this type, or PLS-00382; `None` where that was not measured. All on Oracle Database
/// Free 23.26.4 (tests/measured/casts.txt): the types which convert to one another by a function of STANDARD go, and a type which needs none
/// is refused, as is what is ambiguous between them.
fn cast_taken(m: &Machine, value: &Expr, ty: &DataType, to: CastTo) -> Option<bool> {
    use MatchType as T;
    let from = match_type_of_expr(m, value);
    let datetime = |t| matches!(t, T::Date | T::Timestamp | T::TimestampTz | T::TimestampLtz);
    match (from, to) {
        // Measured: CAST(NULL AS BOOLEAN) compiles and is NULL, as CAST(NULL AS any scalar type).
        (T::Null, _) => Some(true),
        (T::Text | T::Other, CastTo::Other(T::Text)) => match (text_of(m, value)?, ty.name[0].text.as_str()) {
            (TextOf::Held, _) => Some(false),
            (TextOf::Varying, "VARCHAR2" | "NVARCHAR2") | (TextOf::Fixed, "CHAR") => Some(true),
            (TextOf::Varying, "CHAR") | (TextOf::Fixed, "VARCHAR2" | "NVARCHAR2") => Some(false),
            _ => None,
        },
        (T::Other, _) => None,
        (T::Composite(_) | T::Cursor, _) => Some(false),
        // A CLOB goes to a text and to a CLOB, and to no other type (measured of a variable and of `||`, also where it is NULL).
        (T::Lob(LobType::Clob), CastTo::Other(T::Text)) => matches!(ty.name[0].text.as_str(), "VARCHAR2" | "NVARCHAR2" | "CHAR").then_some(true),
        // Measured of `||` with an NCLOB; of a variable to VARCHAR2 it was not.
        (T::Lob(LobType::Nclob), CastTo::Other(T::Text)) if declared_type_of_part(m, value).is_none() => matches!(ty.name[0].text.as_str(), "VARCHAR2" | "NVARCHAR2").then_some(true),
        (T::Lob(LobType::Nclob), CastTo::Other(T::Text)) => (ty.name[0].text == "NVARCHAR2").then_some(true),
        (T::Lob(LobType::Clob), CastTo::Other(_)) => Some(false),
        (T::Lob(LobType::Blob), CastTo::Other(T::Raw)) => Some(true),
        (T::Lob(LobType::Clob | LobType::Nclob), CastTo::Clob) | (T::Lob(LobType::Blob) | T::Raw, CastTo::Blob) => Some(true),
        (T::Lob(LobType::Clob), CastTo::Integer(_) | CastTo::Whole(_) | CastTo::Number | CastTo::Binary | CastTo::Blob | CastTo::Rowid) => Some(false),
        (T::Lob(_), _) => None,
        (T::BinaryFloat | T::BinaryDouble, CastTo::Other(T::Text | T::Boolean)) => None,
        (from, CastTo::Other(to)) => Some(cast_allowed(from, to)),
        // The others of the types which are no number were not measured.
        (from, _) if datetime(from) && from != T::Date || matches!(from, T::Interval(_) | T::Raw | T::Rowid) => (to == CastTo::Number).then_some(false),
        (T::Date, _) => Some(false),
        (from, CastTo::Clob) => Some(from == T::Text),
        (_, CastTo::Blob | CastTo::Rowid) => Some(false),
        (T::Text | T::BinaryFloat | T::BinaryDouble, _) | (_, CastTo::Binary) => Some(true),
        (T::Boolean, to) => Some(to != CastTo::Integer(IntegerKind::Pls)),
        // An integer goes to its own type, and the other numbers to each; a NUMBER with a size to no NUMBER, and one of whole numbers only to
        // its own.
        (T::PlsInteger | T::Number | T::AnyNumber, to) => Some(match (number_kind(m, value)?, to) {
            (NumberKind::Integer(of), CastTo::Integer(to)) => {
                let same = |k| if k == IntegerKind::Simple { IntegerKind::Binary } else { k };
                same(of) == same(to)
            }
            (_, CastTo::Integer(_)) => true,
            (of, CastTo::Whole(to)) => matches!(of, NumberKind::Integer(_)) || of == NumberKind::Whole(to),
            (of, CastTo::Number) => matches!(of, NumberKind::Integer(_) | NumberKind::Plain),
            _ => return None,
        }),
        _ => None,
    }
}

/// Why a CAST ends the block whose value Oracle gives with its digits after the point, or more than 38 before it.
const UNROUNDED: &str = "a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC with digits after the point, or more than 38 before it, which goes straight into a NUMBER \
    that is a parameter, a variable of an outer subprogram or what OTHERS gives, or beside an operator whose other operand is no literal or in NVL, NVL2 or TO_NUMBER also into a \
    host variable, the value of a function or of a constructor: Oracle does not always round it there. Put it into a variable of the block first";

/// Why a CAST ends the block which is not the only one of its text (`ExprKind::Cast::alone`).
const COMPUTED_ONCE: &str = "a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC with digits after the point, or more than 38 before it, which goes straight into a NUMBER, in a loop or \
    a block with GOTO, or beside another such CAST which can be of the same text: Oracle computes it once, and gives its first use the digits and the others the rounded number. Put it into a \
    variable of the block first";

/// Why a CAST in the second argument of NVL ends the block although the first is not NULL.
const UNNEEDED: &str = "a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC in the second argument of NVL whose first is not NULL, in the value of a function, a parameter or a \
    variable of an outer subprogram, or with the NVL in NVL2 or TO_NUMBER, or of a constructor beside an operator or in NVL, where the text is no number of 38 digits, or calls a function of the program: with some settings Oracle converts it although it is not \
    needed. Put it into a variable of the block first";

/// Where a value goes which Oracle does not round as a CAST does ([`Machine::straight_target`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unrounded {
    /// A host variable: as `Always`, and never `Unneeded`, also where the NVL is beside an operator or in another NVL.
    Host,
    /// The CAST alone keeps its digits.
    Always,
    /// The value of a function: as `Always`, but with `Unneeded` in NVL.
    Returned,
    /// Measured in both ways.
    Sometimes,
    /// As `Sometimes`, in the second argument of NVL. Where the first is not NULL, Oracle converts the text all the same at the PLSQL_OPTIMIZE_LEVEL 2, the default, and does
    /// not at 3: `RETURN NVL(0, CAST('1e40' AS INTEGER))` is ORA-06502 or 0. In a host variable and in a constructor it is 0 at both,
    /// in the first also with the NVL beside an operator or in another NVL. That was not measured in a constructor, nor the NVL in NVL2 or TO_NUMBER, and is refused.
    Unneeded,
}

/// Which effect a literal beside an operator has on the CAST that is the other operand (measured at the PLSQL_OPTIMIZE_LEVEL 2, tests/measured/casts-operators.txt): one
/// which changes nothing, as in `+ 0`, `- 0`, `* 1` and `/ 1`, leaves its digits, `Some(true)`; with any other it is rounded first, `Some(false)`, also in `0 - x` and
/// `1 / x`. `None` if this is no literal.
fn is_without_effect(op: Binary, literal: &Expr, is_right: bool) -> Option<bool> {
    let ExprKind::Number(n) = &literal.kind else { return None };
    let n = Number::parse(n)?;
    Some(match op {
        Binary::Plus => n.is_zero(),
        Binary::Minus => is_right && n.is_zero(),
        Binary::Times => n == Number::from_i32(1),
        _ => is_right && n == Number::from_i32(1),
    })
}

/// Whether an expression is a CAST, or one with literals beside the four operators, for which [`is_without_effect`] was measured.
fn is_cast_with_literals(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Cast { .. } => true,
        ExprKind::Binary { op: op @ (Binary::Plus | Binary::Minus | Binary::Times | Binary::Divide), left, right, .. } => {
            is_without_effect(*op, right, true).is_some() && is_cast_with_literals(left) || is_without_effect(*op, left, false).is_some() && is_cast_with_literals(right)
        }
        _ => false,
    }
}

/// The CASTs whose value an expression gives as it is, as Oracle has it at the PLSQL_OPTIMIZE_LEVEL 2, the default (measured, tests/measured/casts-targets.txt and
/// casts-operators.txt): beside the four operators and in NVL, NVL2 and TO_NUMBER, not in CASE, after a minus or in the other functions. Beside a literal it is known when;
/// beside a variable and in these functions Oracle does it in some cases only.
fn straight_casts<'e>(e: &'e Expr, how: Unrounded, casts: &mut Vec<(&'e Expr, Unrounded)>) {
    casts_in(e, how, how == Unrounded::Host, casts);
}

/// See [`straight_casts`]. `host`: in a host variable, not in NVL2 or TO_NUMBER.
fn casts_in<'e>(e: &'e Expr, how: Unrounded, host: bool, casts: &mut Vec<(&'e Expr, Unrounded)>) {
    let sometimes = if how == Unrounded::Unneeded { how } else { Unrounded::Sometimes };
    match &e.kind {
        ExprKind::Cast { .. } => casts.push((e, how)),
        ExprKind::Unary(Unary::Plus, x) => casts_in(x, how, host, casts),
        ExprKind::Binary { op: op @ (Binary::Plus | Binary::Minus | Binary::Times | Binary::Divide), left, right, .. } => {
            let (other, effect) = match (is_without_effect(*op, right, true), is_without_effect(*op, left, false)) {
                (Some(without), _) => (&**left, Some(without)),
                (None, Some(without)) => (&**right, Some(without)),
                (None, None) => (&**left, None),
            };
            match effect {
                Some(true) => casts_in(other, how, host, casts),
                // Rounded.
                Some(false) if is_cast_with_literals(other) && how != Unrounded::Unneeded => {}
                Some(false) => casts_in(other, sometimes, host, casts),
                None => {
                    casts_in(left, sometimes, host, casts);
                    casts_in(right, sometimes, host, casts);
                }
            }
        }
        ExprKind::Call { name, arguments } if matches!(name.last().map(|n| n.text.as_str()), Some("NVL" | "NVL2" | "TO_NUMBER")) => {
            let nvl = name.last().is_some_and(|n| n.text == "NVL");
            for (i, a) in arguments.iter().enumerate() {
                let unneeded = nvl && i == 1 && how != Unrounded::Always && !host;
                casts_in(a, if unneeded { Unrounded::Unneeded } else { sometimes }, host && nvl, casts);
            }
        }
        _ => {}
    }
}

/// What a CAST can make of the types which are no number (SQL Language Reference 23, ch. 7, CAST, Table 7-1 on p. 61; in PL/SQL
/// measured on Oracle Database Free 23.26.4, where a CAST to the same text family, to RAW, to
/// TIMESTAMP or to INTERVAL is PLS-00382 at the operand).
fn cast_allowed(from: MatchType, to: MatchType) -> bool {
    use MatchType::*;
    match from {
        PlsInteger | Number | AnyNumber | BinaryFloat | BinaryDouble => matches!(to, Text | Boolean),
        Text => matches!(to, Raw | Date | Timestamp | TimestampTz | TimestampLtz | Interval(_) | Boolean),
        Raw => matches!(to, Text),
        Date => matches!(to, Text | Date | Timestamp | TimestampTz | TimestampLtz),
        Timestamp => matches!(to, Text | Date | TimestampTz | TimestampLtz),
        TimestampTz => matches!(to, Text | Date | Timestamp | TimestampLtz),
        TimestampLtz => matches!(to, Text | Date | Timestamp | TimestampTz),
        Interval(_) => matches!(to, Text),
        Boolean => matches!(to, Text | Boolean),
        _ => false,
    }
}

/// A value as the text which a CAST to a character type gives: a BOOLEAN is TRUE or FALSE, an
/// interval in its default format, and a RAW its hexadecimal characters (measured on Oracle
/// Database Free 23.26.4).
fn cast_text(v: &Value, at: Pos) -> Done<String> {
    Ok(match v {
        Value::Boolean(b) => if *b { "TRUE".into() } else { "FALSE".into() },
        Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) => s.clone(),
        _ => as_text(v, at)?,
    })
}

/// A time zone text as an offset (measured on Oracle Database Free 23.26.4 with TZ_OFFSET,
/// FROM_TZ and AT TIME ZONE: [`zones::offset_of`]); a region is refused, as its offsets and
/// daylight saving times need the time zone file of the database, and so is a form which was not
/// measured.
fn zone_text_offset(z: &str) -> Result<i32, Stop> {
    use zones::BadOffset;
    zones::offset_of(z).map_err(|b| match b {
        BadOffset::Hour => raised(1874, "ORA-01874: time zone hour must be between -15 and 15", Pos::default()),
        BadOffset::Minute => raised(1875, "ORA-01875: time zone minute must be between -59 and 59", Pos::default()),
        BadOffset::Field => raised(1878, "ORA-01878: specified field not found in datetime or interval", Pos::default()),
        BadOffset::Literal => raised(1861, "ORA-01861: literal does not match format string", Pos::default()),
        BadOffset::NotFound => raised(1882, "ORA-01882: time zone region not found", Pos::default()),
        BadOffset::Region => not_yet(&format!("the time zone region {z}, whose offsets and daylight saving times need the time zone file of the database (measured on Oracle Database Free 23.26.4: timezlrg_46.dat)")),
        BadOffset::Unmeasured => not_yet(&format!("the time zone text '{z}', of a form which was not measured")),
    })
}

/// The zone of AT TIME ZONE, FROM_TZ or TZ_OFFSET as an offset: a text by its offset (a region is
/// refused), a number as Oracle converts it, ORA-01861 (measured: AT TIME ZONE 1 and TZ_OFFSET(1)).
fn at_zone_offset(v: &Value) -> Result<i32, Stop> {
    match v {
        Value::Number(_) | Value::Integer(..) => Err(raised(1861, "ORA-01861: literal does not match format string", Pos::default())),
        _ => match v.text_of() {
            Some(t) => zone_text_offset(t),
            None => Err(Stop::Refused("a value which is no time zone, which the compilation refuses".into())),
        },
    }
}

/// A text as a TIMESTAMP WITH TIME ZONE by the default format DD-MON-RR HH.MI.SSXFF AM TZR: its
/// zone is the offset which the text has, or the session's when it has none (measured on Oracle
/// Database Free 23.26.4).
fn parse_tz_text(t: &str, at: Pos) -> Result<(DateTime, i32), Stop> {
    let nls = Nls::session();
    let (d, zone) = convert::parse_datetime_zone(t, &convert::timestamp_tz_format(), &nls).map_err(|l| lost(l, at))?;
    let offset = match zone {
        None => session_zone()?,
        Some(z) => zone_text_offset(&z)?,
    };
    Ok((d, offset))
}

/// A text as a TIMESTAMP WITH LOCAL TIME ZONE, the instant in UTC: by the default format of a
/// TIMESTAMP, DD-MON-RR HH.MI.SSXFF AM, in the session's time zone (measured on Oracle Database
/// Free 23.26.4: l := '10-MAR-24 01.30.00.000000 AM' is 01:30 of the session's zone, and a text
/// with a zone, '... AM +05:00', is ORA-01830, also in a CAST).
fn parse_ltz_text(t: &str, at: Pos) -> Result<DateTime, Stop> {
    let d = convert::parse_datetime(t, &convert::timestamp_format(), &Nls::session()).map_err(|l| lost(l, at))?;
    Ok(zones::to_utc(d, session_zone()?))
}

/// The value of a CAST to a TIMESTAMP WITH TIME ZONE, from a datetime, a text or another
/// TIMESTAMP: measured on Oracle Database Free 23.26.4 (CAST(t AS TIMESTAMP WITH TIME ZONE) is the
/// wall clock of the session's zone, of a local time zone its session's wall clock, of a
/// TIMESTAMP WITH TIME ZONE its own).
fn cast_tz(v: &Value, precision: u32, at: Pos) -> Done<Value> {
    let (wall, offset) = match v {
        Value::Date(d) => (*d, session_zone()?),
        Value::Timestamp(st) => match st.zone {
            Zone::None => (st.at, session_zone()?),
            Zone::Offset(o) => (st.at, o),
            Zone::Local => {
                let s = session_zone()?;
                (zones::from_utc(st.at, s), s)
            }
        },
        Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => parse_tz_text(t, at)?,
        _ => return Err(Stop::Refused("a CAST to TIMESTAMP WITH TIME ZONE of this value, which the compilation refuses".into())),
    };
    let d = wall.rounded(precision).checked().map_err(|e| outside(e, at))?;
    Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: 9 }))
}

/// The value of a CAST to a TIMESTAMP WITH LOCAL TIME ZONE: the instant in UTC.
fn cast_ltz(v: &Value, precision: u32, at: Pos) -> Done<Value> {
    let utc = match v {
        Value::Date(d) => zones::to_utc(*d, session_zone()?),
        Value::Timestamp(st) => stamp_utc(st)?,
        Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => parse_ltz_text(t, at)?,
        _ => return Err(Stop::Refused("a CAST to TIMESTAMP WITH LOCAL TIME ZONE of this value, which the compilation refuses".into())),
    };
    let d = utc.rounded(precision).checked().map_err(|e| outside(e, at))?;
    Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Local, digits: 9 }))
}

/// The wall clock of a TIMESTAMP as a CAST to TIMESTAMP or DATE gives it: its own, or the
/// session's for WITH LOCAL TIME ZONE (measured).
fn cast_wall(st: &Stamp) -> Result<DateTime, Stop> {
    Ok(stamp_wall(st)?.0)
}

/// The value of a CAST to `to`, by what Oracle Database Free 23.26.4 does in PL/SQL. The
/// type without a size: CAST(x AS VARCHAR2), CHAR and NCHAR give the text unpadded in the
/// database character set (measured: LENGTHB(CAST(123 AS NCHAR)) is 3, not 6),
/// CAST(x AS NVARCHAR2) the national character set (LENGTHB is 6).
fn cast_value(v: Value, to: &Type, at: Pos) -> Done<Value> {
    if v.is_null_like() {
        return Ok(Value::Null);
    }
    if binary::is_binary(&v) && !matches!(to, Type::Number { .. } | Type::Integer { .. } | Type::BinaryFloat { .. } | Type::BinaryDouble { .. }) {
        return Err(not_yet("CAST of a BINARY_FLOAT or BINARY_DOUBLE"));
    }
    let nls = Nls::session();
    let v = match v {
        // CAST has no length, and data_type gives RAW the length 1 then.
        Value::Lob(l) if matches!(to, Type::Raw { .. }) => return lob_value(&l, &Type::Raw { size: 32767 }, at),
        Value::Lob(l) if !matches!(to, Type::Lob(_)) => lob_value(&l, to, at)?,
        v => v,
    };
    match to {
        Type::Lob(_) => fitted(v, to, false, at),
        // Rounded, and not held to the range of a subtype (measured: CAST('12.5' AS SIGNTYPE) is 13).
        Type::Integer { wrap, .. } => {
            let i = match &v {
                Value::Integer(i, _) => *i,
                Value::Number(n) => to_pls_integer(n, false, at)?,
                Value::Float(_) | Value::Double(_) => binary::to_pls_integer(&v, at)?,
                Value::Boolean(b) => i32::from(*b),
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => to_pls_integer(&convert::parse_number(t, &nls).map_err(|l| lost(l, at))?, false, at)?,
                _ => return Err(Stop::Refused("a CAST to an integer type of this value, which the compilation refuses".into())),
            };
            Ok(Value::Integer(i, *wrap))
        }
        Type::BinaryFloat { .. } => Ok(Value::Float(binary::as_float(&v, at)?)),
        Type::BinaryDouble { .. } => Ok(Value::Double(binary::as_double(&v, at)?)),
        Type::Varchar2 { .. } | Type::Char { .. } | Type::Nchar { .. } => Ok(Value::text(cast_text(&v, at)?)),
        Type::Nvarchar2 { .. } => Ok(Value::ntext(cast_text(&v, at)?)),
        Type::Raw { .. } => {
            let t = v.text_of().ok_or_else(|| Stop::Refused("a CAST to RAW of a value which is no text, which the compilation refuses".into()))?;
            let upper = t.to_ascii_uppercase();
            if !upper.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(value_error(Some("hex to raw conversion error"), at));
            }
            let hex = if upper.len() % 2 == 1 { format!("0{upper}") } else { upper };
            if hex.len() > 32767 {
                return Err(value_error(Some("raw variable length too long"), at));
            }
            Ok(Value::Text(hex))
        }
        Type::Number { scale, .. } => {
            let n = match &v {
                Value::Number(n) => n.clone(),
                Value::Integer(i, _) => Number::from_i32(*i),
                Value::Float(_) | Value::Double(_) => binary::to_number(&v, at)?,
                Value::Boolean(b) => Number::from_i32(i32::from(*b)),
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => match convert::parse_number(t, &nls) {
                    // Oracle gives an infinite NUMBER, and 0 for INTEGER (measured: CAST('-1e126' AS NUMBER)), which this interpreter has not.
                    Err(convert::Lost::Ora(1426, _)) => return Err(not_yet("a CAST of a text with a number beyond the range of NUMBER")),
                    Ok(n) if !n.fits(126, 0) => return Err(not_yet("a CAST of a text with a number beyond the range of NUMBER")),
                    n => n.map_err(|l| lost(l, at))?,
                },
                _ => return Err(Stop::Refused("a CAST to NUMBER of this value, which the compilation refuses".into())),
            };
            // INTEGER, SMALLINT, DECIMAL and NUMERIC have no digits after the point (measured: CAST('12.5' AS INTEGER) is 13).
            let n = match scale {
                None => n,
                Some(_) => {
                    let whole = n.round_scale(0);
                    if !whole.fits(38, 0) {
                        return Err(value_error(Some("number precision too large"), at));
                    }
                    whole
                }
            };
            Ok(Value::Number(n))
        }
        Type::Boolean => match &v {
            Value::Boolean(b) => Ok(Value::Boolean(*b)),
            Value::Number(n) => Ok(Value::Boolean(!n.is_zero())),
            Value::Integer(i, _) => Ok(Value::Boolean(*i != 0)),
            // Measured: spaces are trimmed, the words are in any case, true is TRUE, YES, ON, T,
            // Y and 1, false FALSE, NO, OFF, F, N and 0; anything else is ORA-06502 without a
            // detail (also ' ' and 'maybe').
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                let s = t.trim_matches(' ').to_ascii_lowercase();
                match s.as_str() {
                    "true" | "yes" | "on" | "t" | "y" | "1" => Ok(Value::Boolean(true)),
                    "false" | "no" | "off" | "f" | "n" | "0" => Ok(Value::Boolean(false)),
                    _ => Err(value_error(None, at)),
                }
            }
            _ => Err(Stop::Refused("a CAST to BOOLEAN of this value, which the compilation refuses".into())),
        },
        Type::Date => match &v {
            Value::Date(d) => Ok(Value::Date(*d)),
            Value::Timestamp(st) => Ok(Value::Date(cast_wall(st)?.whole_seconds())),
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                convert::parse_datetime(t, &convert::date_format(), &nls).map(|d| Value::Date(d.whole_seconds())).map_err(|l| lost(l, at))
            }
            _ => Err(Stop::Refused("a CAST to DATE of this value, which the compilation refuses".into())),
        },
        Type::Timestamp { precision } => match &v {
            Value::Date(d) => {
                let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
                Ok(Value::Timestamp(Stamp::plain(d)))
            }
            Value::Timestamp(st) => {
                let d = cast_wall(st)?.rounded(*precision).checked().map_err(|e| outside(e, at))?;
                Ok(Value::Timestamp(Stamp::plain(d)))
            }
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                let d = convert::parse_datetime(t, &convert::timestamp_format(), &nls).map_err(|l| lost(l, at))?;
                let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
                Ok(Value::Timestamp(Stamp::plain(d)))
            }
            _ => Err(Stop::Refused("a CAST to TIMESTAMP of this value, which the compilation refuses".into())),
        },
        Type::TimestampTz { precision } => cast_tz(&v, *precision, at),
        Type::TimestampLtz { precision } => cast_ltz(&v, *precision, at),
        Type::YearMonth { .. } => match &v {
            Value::YearMonth(m) => Ok(Value::YearMonth(*m)),
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                match crate::datetime::interval_text(t, crate::datetime::Field::Year, Some(crate::datetime::Field::Month)) {
                    Some(crate::datetime::Interval::YearMonth(m)) => Ok(Value::YearMonth(m)),
                    _ => Err(raised(1867, "ORA-01867: the interval is invalid", at)),
                }
            }
            _ => Err(Stop::Refused("a CAST to INTERVAL YEAR TO MONTH of this value, which the compilation refuses".into())),
        },
        Type::DaySecond { .. } => match &v {
            Value::DaySecond(n) => Ok(Value::DaySecond(*n)),
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                match crate::datetime::interval_text(t, crate::datetime::Field::Day, Some(crate::datetime::Field::Second)) {
                    Some(crate::datetime::Interval::DaySecond(n)) => Ok(Value::DaySecond(n)),
                    _ => Err(raised(1867, "ORA-01867: the interval is invalid", at)),
                }
            }
            _ => Err(Stop::Refused("a CAST to INTERVAL DAY TO SECOND of this value, which the compilation refuses".into())),
        },
        _ => Err(Stop::Refused("a CAST to this type, which the compilation refuses".into())),
    }
}


/// Whether two data types are the same as Oracle compares them (their names, sizes and
/// semantics; not where they are written).
fn same_type(a: &DataType, b: &DataType) -> bool {
    let names = |t: &DataType| t.name.iter().map(|n| n.text.clone()).collect::<Vec<_>>();
    names(a) == names(b)
        && a.sizes.len() == b.sizes.len()
        && a.sizes.iter().zip(&b.sizes).all(|(x, y)| x.text == y.text)
        && a.semantics == b.semantics
        && a.attribute.as_ref().map(|x| &x.text) == b.attribute.as_ref().map(|x| &x.text)
}

/// Whether a forward declaration and a body are of the same subprogram.
fn same_signature(a: &Subprogram, b: &Subprogram) -> bool {
    a.kind == b.kind
        && a.parameters.len() == b.parameters.len()
        && a.parameters.iter().zip(&b.parameters).all(|(x, y)| x.mode == y.mode && same_type(&x.data_type, &y.data_type))
        && match (&a.return_type, &b.return_type) {
            (None, None) => true,
            (Some(x), Some(y)) => same_type(x, y),
            _ => false,
        }
}

/// What an argument of a call of a user subprogram is: its expression, without the `name =>` of
/// a named argument.
fn argument_value(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Association { value, .. } => value,
        _ => e,
    }
}

/// Why the arguments of a call do not fit its parameters, as Oracle tells it.
enum ArgProblem {
    /// PLS-00306 at the call: a missing or unknown argument, or too many.
    Wrong,
    /// PLS-00703 at the call: a parameter is given twice.
    Multiple,
    /// PLS-00312 at the argument: a positional argument after a named one.
    PositionalAfterNamed(usize),
}

/// Each argument of a call to its parameter: the arguments by name or by position (LR 23, ch. 8,
/// "Subprogram Parameters"), with the errors which Oracle Database Free 23.26.4 gives (measured):
/// p(1, a => 2) is PLS-00703, p(b => 1, 2) PLS-00312 at 2, p(1, z => 2) PLS-00306.
fn match_arguments(sub: &Subprogram, arguments: &[Expr]) -> Result<Vec<Option<usize>>, ArgProblem> {
    let mut assigned: Vec<Option<usize>> = vec![None; sub.parameters.len()];
    let mut named_seen = false;
    let mut positional = 0usize;
    for (i, arg) in arguments.iter().enumerate() {
        let choice = match &arg.kind {
            ExprKind::Association { choice: Some(choice), .. } => Some(choice),
            ExprKind::Association { choice: None, .. } => return Err(ArgProblem::Wrong),
            _ => None,
        };
        if let Some(choice) = choice {
            let ExprKind::Name(n) = &choice.kind else { return Err(ArgProblem::Wrong) };
            named_seen = true;
            let name = &n[n.len() - 1].text;
            let Some(pi) = sub.parameters.iter().position(|p| p.name.text == *name) else { return Err(ArgProblem::Wrong) };
            if assigned[pi].is_some() {
                return Err(ArgProblem::Multiple);
            }
            assigned[pi] = Some(i);
        } else {
            if named_seen {
                return Err(ArgProblem::PositionalAfterNamed(i));
            }
            if positional >= sub.parameters.len() {
                return Err(ArgProblem::Wrong);
            }
            assigned[positional] = Some(i);
            positional += 1;
        }
    }
    for (pi, a) in assigned.iter().enumerate() {
        if a.is_none() && sub.parameters[pi].value.is_none() {
            return Err(ArgProblem::Wrong);
        }
    }
    Ok(assigned)
}

/// A collection method in an expression, with the expression of its collection and its arguments:
/// `T.COUNT`, `T.NEXT(1)`, `F().COUNT`.
fn method_of(m: &Machine, e: &Expr) -> Option<(Expr, Name, Vec<Expr>)> {
    // A method of what a function returns, which `designate` does not have.
    let of_function = matches!(&e.kind, ExprKind::Component { base, name } if ["COUNT", "FIRST", "LAST", "LIMIT"].contains(&name.text.as_str())
        && matches!(&base.kind, ExprKind::Call { name, .. } if m.callables(name).iter().any(|s| s.return_type.as_ref().is_some_and(|t| matches!(m.declared_type(t), Ok((Type::Collection(_), _)))))));
    if !of_function && !matches!(m.designate(e), Some(composite::Designated::Method { .. })) {
        return None;
    }
    let named = |n: &[Name], arguments: &[Expr]| {
        let (method, of) = n.split_last()?;
        Some((Expr { kind: ExprKind::Name(of.to_vec()), at: e.at, parentheses: Vec::new() }, method.clone(), arguments.to_vec()))
    };
    match &e.kind {
        ExprKind::Name(n) => named(n, &[]),
        ExprKind::Call { name, arguments } => named(name, arguments),
        ExprKind::Component { base, name } => Some(((**base).clone(), name.clone(), Vec::new())),
        ExprKind::Element { base, arguments } => match &base.kind {
            ExprKind::Component { base, name } => Some(((**base).clone(), name.clone(), arguments.clone())),
            _ => None,
        },
        _ => None,
    }
}

/// The text of an argument which Oracle puts in PLS-00363 (each form measured at Oracle Database
/// Free 23.26.4: '1', 'C', '+(1, 2)', 'F(1)', 'CASE expression', '<expression>' for AND and IN).
/// `None` for a form which was not measured.
fn argument_show(m: &Machine, e: &Expr) -> Option<String> {
    let list = |all: &[Expr]| Some(all.iter().map(|a| argument_show(m, a)).collect::<Option<Vec<_>>>()?.join(", "));
    let joined = |n: &[Name]| n.iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join(".");
    // The parentheses around a method are not shown (measured: (T.COUNT) is 'COUNT(T)').
    if let Some((of, method, arguments)) = method_of(m, e) {
        let of = argument_show(m, &of)?;
        return Some(if arguments.is_empty() { format!("{}({of})", method.text) } else { format!("{}({of}, {})", method.text, list(&arguments)?) });
    }
    let shown = match &e.kind {
        // Measured: 1e3 is '1E3'.
        ExprKind::Number(n) => n.replace('e', "E"),
        ExprKind::Text(t) if t.is_empty() => "<null>".into(),
        ExprKind::Text(t) => t.clone(),
        ExprKind::Null => " NULL".into(),
        ExprKind::Boolean(b) => if *b { "TRUE" } else { "FALSE" }.into(),
        ExprKind::Bind(b) => format!(":{b}"),
        // A name which is no variable is a function without arguments.
        ExprKind::Name(n) if m.find(n).is_some() || matches!(m.designate(e), Some(composite::Designated::Path(_))) => joined(n),
        ExprKind::Name(n) => format!("{}()", joined(n)),
        // They are no functions (LR 23, ch. 3, "CASE Expressions": a short form of CASE).
        ExprKind::Call { name, .. } if matches!(name.as_slice(), [one] if ["COALESCE", "NULLIF"].contains(&one.text.as_str())) && m.callables(name).is_empty() => "<expression>".into(),
        ExprKind::Call { name, arguments } => format!("{}({})", joined(name), list(arguments)?),
        ExprKind::Element { base, arguments } => format!("{}({})", argument_show(m, base)?, list(arguments)?),
        ExprKind::Component { base, name } => format!("{}.{}", argument_show(m, base)?, name.text),
        ExprKind::Association { choice: Some(choice), value } if matches!(choice.kind, ExprKind::Name(_)) => argument_show(m, value)?,
        ExprKind::Association { .. } => return None,
        ExprKind::Unary(op, v) => {
            let name = match op {
                Unary::Plus => "+",
                Unary::Minus => "-",
                Unary::Not => "NOT",
            };
            format!("{name}({})", argument_show(m, v)?)
        }
        ExprKind::Binary { op, left, right, .. } => {
            let name = match op {
                Binary::Power => "**",
                Binary::Modulo => "MOD",
                Binary::Times => "*",
                Binary::Divide => "/",
                Binary::Plus => "+",
                Binary::Minus => "-",
                Binary::Concat => "||",
                Binary::Equal => "=",
                Binary::NotEqual => "!=",
                Binary::Less => "<",
                Binary::Greater => ">",
                Binary::LessEqual => "<=",
                Binary::GreaterEqual => ">=",
                Binary::And | Binary::Or => "",
            };
            if name.is_empty() {
                "<expression>".into()
            } else {
                format!("{name}({}, {})", argument_show(m, left)?, argument_show(m, right)?)
            }
        }
        ExprKind::Between { .. } | ExprKind::In { .. } => "<expression>".into(),
        ExprKind::Like { value, pattern, escape, not } => {
            let mut all = vec![argument_show(m, value)?, argument_show(m, pattern)?];
            if let Some(escape) = escape {
                all.push(argument_show(m, escape)?);
            }
            format!("{}({})", if *not { "NOT_LIKE" } else { "LIKE" }, all.join(", "))
        }
        ExprKind::IsNull { value, not } => format!("IS {}NULL({})", if *not { "NOT " } else { "" }, argument_show(m, value)?),
        ExprKind::IsNan { value, not } => format!("IS {}NAN({})", if *not { "NOT " } else { "" }, argument_show(m, value)?),
        ExprKind::IsInfinite { value, not } => format!("IS {}INFINITE({})", if *not { "NOT " } else { "" }, argument_show(m, value)?),
        ExprKind::Case { .. } => "CASE expression".into(),
        ExprKind::Cast { data_type, .. } if data_type.attribute.is_none() => joined(&data_type.name),
        ExprKind::Cast { .. } => return None,
        ExprKind::Datetime { timestamp, zone, text, .. } => {
            let name = match (timestamp, zone) {
                (false, _) => "SYS_LITERALTODATE",
                (true, None) => "SYS_LITERALTOTIMESTAMP",
                (true, Some(_)) => "SYS_LITERALTOTZTIMESTAMP",
            };
            format!("{name}({text})")
        }
        ExprKind::Interval(crate::datetime::Interval::YearMonth(_), text) => format!("SYS_LITERALTOYMINTERVAL({text})"),
        ExprKind::Interval(crate::datetime::Interval::DaySecond(_), text) => format!("SYS_LITERALTODSINTERVAL({text})"),
        ExprKind::AtTimeZone { value, zone } => {
            let zone = match zone {
                Some(z) => argument_show(m, z)?,
                None => "SYS_LOCAL".into(),
            };
            format!("SYS_AT_TIME_ZONE({}, {zone})", argument_show(m, value)?)
        }
        ExprKind::Extract { field, value } => format!(" SYS$EXTRACT_FROM({}, {})", argument_show(m, value)?, field.text),
        ExprKind::SqlAttribute(attribute) => format!("%{}", attribute.text),
        ExprKind::CursorAttribute { cursor, attribute } => format!("{}%{}", joined(cursor), attribute.text),
        ExprKind::SqlBulkRowcount(_) => "%BULK_ROWCOUNT".into(),
        ExprKind::SqlBulkExceptionCount(_) => "COUNT(%BULK_EXCEPTIONS)".into(),
        ExprKind::SqlBulkException { field, .. } => format!("%BULK_EXCEPTIONS.{}", field.text),
    };
    let n = e.parentheses.len();
    Some(format!("{}{shown}{}", "(".repeat(n), ")".repeat(n)))
}

/// Where the text of an expression begins, its parentheses included.
fn begins(e: &Expr) -> Pos {
    if let Some(at) = e.parentheses.last() {
        return *at;
    }
    match &e.kind {
        ExprKind::Binary { left, .. } => begins(left),
        ExprKind::Like { value, .. } | ExprKind::Between { value, .. } | ExprKind::In { value, .. } | ExprKind::IsNull { value, .. } | ExprKind::IsNan { value, .. } | ExprKind::IsInfinite { value, .. } | ExprKind::AtTimeZone { value, .. } => begins(value),
        _ => e.at,
    }
}

/// Where PLS-00363 is for an argument (measured): the operator of a comparison, the last name of a
/// function or a method without parentheses, and of SQL%BULK_EXCEPTIONS; else where
/// it begins.
fn shown_at(m: &Machine, e: &Expr) -> Pos {
    if !matches!(e.kind, ExprKind::Call { .. } | ExprKind::Element { .. }) {
        if let Some((_, method, _)) = method_of(m, e) {
            return method.at;
        }
    }
    if !e.parentheses.is_empty() {
        return begins(e);
    }
    match &e.kind {
        ExprKind::Binary { op: Binary::Equal | Binary::NotEqual | Binary::Less | Binary::Greater | Binary::LessEqual | Binary::GreaterEqual, op_at, .. } => *op_at,
        ExprKind::Name(n) if m.find(n).is_none() && m.designate(e).is_none() => n[n.len() - 1].at,
        ExprKind::SqlBulkExceptionCount(at) => *at,
        ExprKind::SqlBulkException { field, .. } => field.at,
        _ => begins(e),
    }
}

/// The type of an argument or a parameter as overload resolution sees it (LR 23, ch. 8,
/// "Overloading Subprogram Names" and "Overload Errors"; ch. 9, "Static Subprogram References"):
/// the numeric types which convert to one another, the text types, which Oracle does not tell
/// apart (measured: CHAR and VARCHAR2 overloads make every call PLS-00307), and the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatchType {
    Null,
    PlsInteger,
    Number,
    /// PLS_INTEGER or NUMBER: a function or an attribute for which it was not measured which. It is as NUMBER, but does not choose between
    /// the two.
    AnyNumber,
    BinaryFloat,
    BinaryDouble,
    Text,
    Boolean,
    Date,
    Timestamp,
    /// TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE.
    TimestampTz,
    TimestampLtz,
    /// 0 for INTERVAL YEAR TO MONTH, 1 for INTERVAL DAY TO SECOND.
    Interval(u8),
    Composite(Family),
    Raw,
    Rowid,
    /// A cursor variable: whether its type fits is checked with the chosen overload.
    Cursor,
    Lob(LobType),
    /// Not known.
    Other,
}

fn match_type_of_type(t: &Type) -> MatchType {
    match t {
        Type::Integer { .. } => MatchType::PlsInteger,
        Type::Number { .. } => MatchType::Number,
        Type::BinaryFloat { .. } => MatchType::BinaryFloat,
        Type::BinaryDouble { .. } => MatchType::BinaryDouble,
        Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } => MatchType::Text,
        Type::Raw { .. } => MatchType::Raw,
        Type::Rowid => MatchType::Rowid,
        Type::Boolean => MatchType::Boolean,
        Type::Date => MatchType::Date,
        Type::Timestamp { .. } => MatchType::Timestamp,
        Type::TimestampTz { .. } => MatchType::TimestampTz,
        Type::TimestampLtz { .. } => MatchType::TimestampLtz,
        Type::YearMonth { .. } => MatchType::Interval(0),
        Type::DaySecond { .. } => MatchType::Interval(1),
        Type::Record(r) => MatchType::Composite(Family::Record { id: r.id, shape: r.shape() }),
        Type::Collection(c) => MatchType::Composite(Family::Composite(c.id)),
        Type::RefCursor { .. } => MatchType::Cursor,
        Type::Lob(k) => MatchType::Lob(*k),
    }
}

fn match_type_of_param(m: &Machine, p: &Parameter) -> Option<MatchType> {
    let name = p.data_type.name.last()?.text.as_str();
    Some(match name {
        "PLS_INTEGER" | "BINARY_INTEGER" | "SIMPLE_INTEGER" | "NATURAL" | "NATURALN" | "POSITIVE" | "POSITIVEN" | "SIGNTYPE" => MatchType::PlsInteger,
        "INTEGER" | "INT" | "SMALLINT" => MatchType::Number,
        "NUMBER" | "DECIMAL" | "DEC" | "NUMERIC" => MatchType::Number,
        "VARCHAR2" | "VARCHAR" | "STRING" | "CHAR" | "CHARACTER" | "NVARCHAR2" | "NCHAR" => MatchType::Text,
        "BOOLEAN" => MatchType::Boolean,
        "DATE" => MatchType::Date,
        "TIMESTAMP" => MatchType::Timestamp,
        "INTERVAL YEAR TO MONTH" => MatchType::Interval(0),
        "INTERVAL DAY TO SECOND" => MatchType::Interval(1),
        "BLOB" | "CLOB" | "NCLOB" | "BFILE" => match m.declared_type(&p.data_type) {
            Ok((t, _)) => match_type_of_type(&t),
            Err(_) => return None,
        },
        _ => match m.declared_type(&p.data_type) {
            Ok((t, _)) => match_type_of_type(&t),
            Err(_) => return None,
        },
    })
}

fn match_type_of_family(f: Family) -> MatchType {
    match f {
        Family::Number => MatchType::Number,
        Family::Text => MatchType::Text,
        Family::Raw => MatchType::Raw,
        Family::Boolean => MatchType::Boolean,
        Family::Datetime => MatchType::Date,
        Family::YearMonth => MatchType::Interval(0),
        Family::DaySecond => MatchType::Interval(1),
        Family::Composite(id) => MatchType::Composite(Family::Composite(id)),
        Family::Record { id, shape } => MatchType::Composite(Family::Record { id, shape }),
        Family::Cursor => MatchType::Cursor,
        Family::Lob(k) => MatchType::Lob(k),
    }
}

/// The kind of a datetime or interval of an expression, for the fields of EXTRACT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TemporalKind {
    Date,
    Timestamp,
    /// TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE.
    TimestampTz,
    TimestampLtz,
    YearMonth,
    DaySecond,
}

fn temporal_kind_of(m: &Machine, e: &Expr) -> Option<TemporalKind> {
    match &e.kind {
        ExprKind::Datetime { timestamp, zone, .. } => Some(if !*timestamp {
            TemporalKind::Date
        } else if zone.is_some() {
            TemporalKind::TimestampTz
        } else {
            TemporalKind::Timestamp
        }),
        ExprKind::AtTimeZone { .. } => Some(TemporalKind::TimestampTz),
        // The functions of time: CURRENT_TIMESTAMP and SYSTIMESTAMP are of TIMESTAMP WITH TIME
        // ZONE, LOCALTIMESTAMP of TIMESTAMP (measured: EXTRACT(TIMEZONE_HOUR FROM LOCALTIMESTAMP)
        // is PLS-00656), FROM_TZ of TIMESTAMP WITH TIME ZONE and SYS_EXTRACT_UTC of TIMESTAMP
        // (SQL Language Reference 23, ch. 7).
        ExprKind::Name(n) | ExprKind::Call { name: n, .. } if sql_function(m, n).is_some() => match sql_function(m, n)?.0 {
            "CURRENT_TIMESTAMP" | "SYSTIMESTAMP" => Some(TemporalKind::TimestampTz),
            "LOCALTIMESTAMP" => Some(TemporalKind::Timestamp),
            "SYSDATE" | "CURRENT_DATE" => Some(TemporalKind::Date),
            _ => None,
        },
        ExprKind::Call { name, .. } if m.find(name).is_none() && matches!(name.as_slice(), [one] if one.text == "FROM_TZ") => Some(TemporalKind::TimestampTz),
        ExprKind::Call { name, .. } if m.find(name).is_none() && matches!(name.as_slice(), [one] if one.text == "SYS_EXTRACT_UTC") => Some(TemporalKind::Timestamp),
        // Each gives a DATE, whatever its argument (SQL Language Reference 19, ch. 7, ADD_MONTHS, LAST_DAY, NEXT_DAY, ROUND (date), TRUNC (date),
        // TO_DATE).
        ExprKind::Call { name, .. }
            if m.find(name).is_none()
                && m.callables(name).is_empty()
                && matches!(name.as_slice(), [one] if one.text == "TO_DATE" || ["ADD_MONTHS", "LAST_DAY", "NEXT_DAY", "ROUND", "TRUNC"].contains(&one.text.as_str()) && family_of(m, e) == Some(Family::Datetime)) =>
        {
            Some(TemporalKind::Date)
        }
        ExprKind::Interval(crate::datetime::Interval::YearMonth(_), _) => Some(TemporalKind::YearMonth),
        ExprKind::Interval(crate::datetime::Interval::DaySecond(_), _) => Some(TemporalKind::DaySecond),
        ExprKind::Binary { op, left, right, .. } => {
            use Binary::{Divide, Minus, Plus, Times};
            use TemporalKind::*;
            let (l, r) = (temporal_kind_of(m, left), temporal_kind_of(m, right));
            let dt = |k: TemporalKind| matches!(k, Date | Timestamp | TimestampTz | TimestampLtz);
            match (op, l, r) {
                (Plus, Some(a), None) | (Plus, None, Some(a)) if dt(a) => Some(Date),
                (Minus, Some(a), None) if dt(a) => Some(Date),
                (Plus, Some(a), Some(b)) => match (a, b) {
                    (Date, YearMonth | DaySecond) | (YearMonth | DaySecond, Date) => Some(Date),
                    (Timestamp, YearMonth | DaySecond) | (YearMonth | DaySecond, Timestamp) => Some(Timestamp),
                    (TimestampTz, YearMonth | DaySecond) | (YearMonth | DaySecond, TimestampTz) => Some(TimestampTz),
                    (TimestampLtz, YearMonth | DaySecond) | (YearMonth | DaySecond, TimestampLtz) => Some(TimestampLtz),
                    (YearMonth, YearMonth) => Some(YearMonth),
                    (DaySecond, DaySecond) => Some(DaySecond),
                    _ => None,
                },
                (Minus, Some(a), Some(b)) => match (a, b) {
                    (Date, Date) => None,
                    (x, y) if dt(x) && dt(y) => Some(DaySecond),
                    (Date, YearMonth | DaySecond) => Some(Date),
                    (Timestamp, YearMonth | DaySecond) => Some(Timestamp),
                    (TimestampTz, YearMonth | DaySecond) => Some(TimestampTz),
                    (TimestampLtz, YearMonth | DaySecond) => Some(TimestampLtz),
                    (YearMonth, YearMonth) => Some(YearMonth),
                    (DaySecond, DaySecond) => Some(DaySecond),
                    _ => None,
                },
                (Times, Some(a), None) | (Times, None, Some(a)) | (Divide, Some(a), None) if matches!(a, YearMonth | DaySecond) => Some(a),
                _ => None,
            }
        }
        _ => {
            let ty = composite::type_of(m, e)?;
            match ty {
                Type::Date => Some(TemporalKind::Date),
                Type::Timestamp { .. } => Some(TemporalKind::Timestamp),
                Type::TimestampTz { .. } => Some(TemporalKind::TimestampTz),
                Type::TimestampLtz { .. } => Some(TemporalKind::TimestampLtz),
                Type::YearMonth { .. } => Some(TemporalKind::YearMonth),
                Type::DaySecond { .. } => Some(TemporalKind::DaySecond),
                _ => None,
            }
        }
    }
}

fn extract_field_available(kind: TemporalKind, field: &str) -> bool {
    match kind {
        TemporalKind::Date => matches!(field, "YEAR" | "MONTH" | "DAY"),
        TemporalKind::Timestamp => matches!(field, "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND"),
        TemporalKind::TimestampTz | TemporalKind::TimestampLtz => {
            matches!(field, "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "TIMEZONE_HOUR" | "TIMEZONE_MINUTE" | "TIMEZONE_REGION" | "TIMEZONE_ABBR")
        }
        TemporalKind::YearMonth => matches!(field, "YEAR" | "MONTH"),
        TemporalKind::DaySecond => matches!(field, "DAY" | "HOUR" | "MINUTE" | "SECOND"),
    }
}

fn match_type_of_expr(m: &Machine, e: &Expr) -> MatchType {
    match &e.kind {
        ExprKind::Null => MatchType::Null,
        ExprKind::Number(n) if binary::is_literal(n) => {
            if n.ends_with(['f', 'F']) {
                MatchType::BinaryFloat
            } else {
                MatchType::BinaryDouble
            }
        }
        ExprKind::Number(n) => {
            let small = n.bytes().all(|b| b.is_ascii_digit())
                && Number::parse(n).and_then(|v| v.as_integer()).is_some_and(|i| i <= i32::MAX as i64);
            if small {
                MatchType::PlsInteger
            } else {
                MatchType::Number
            }
        }
        ExprKind::Text(_) => MatchType::Text,
        ExprKind::Boolean(_) => MatchType::Boolean,
        ExprKind::Datetime { timestamp, zone, .. } => {
            if !*timestamp {
                MatchType::Date
            } else if zone.is_some() {
                MatchType::TimestampTz
            } else {
                MatchType::Timestamp
            }
        }
        ExprKind::Interval(crate::datetime::Interval::YearMonth(_), _) => MatchType::Interval(0),
        ExprKind::Interval(crate::datetime::Interval::DaySecond(_), _) => MatchType::Interval(1),
        ExprKind::AtTimeZone { .. } => MatchType::TimestampTz,
        ExprKind::Cast { data_type: ty, .. } => data_type(ty).ok().map(|t| match_type_of_type(&t)).unwrap_or(MatchType::Other),
        ExprKind::Bind(b) => match_type_of_type(&m.variable(m.bind(b)).data_type),
        ExprKind::Case { whens, otherwise, .. } => {
            let results: Vec<MatchType> = whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).map(|r| match_type_of_expr(m, r)).collect();
            of_results(&results)
        }
        ExprKind::Name(n) => match m.find(n) {
            Some(p) => match_type_of_type(&m.variable(p).data_type),
            None => match_type_of_part(m, e),
        },
        ExprKind::Unary(Unary::Plus | Unary::Minus, v) => {
            if let ExprKind::Number(n) = &v.kind {
                let integral = n.bytes().all(|b| b.is_ascii_digit());
                // Measured: -2147483648 is a NUMBER.
                if integral && Number::parse(n).and_then(|x| x.as_integer()).is_some_and(|i| i <= i64::from(i32::MAX)) {
                    return MatchType::PlsInteger;
                }
            }
            match match_type_of_expr(m, v) {
                // It is converted.
                MatchType::Text => MatchType::Number,
                t => t,
            }
        }
        // Of numbers and texts. A text is converted to NUMBER.
        ExprKind::Binary { op: op @ (Binary::Plus | Binary::Minus | Binary::Times | Binary::Divide | Binary::Modulo | Binary::Power), left, right, .. }
            if family_of(m, e) == Some(Family::Number) || [left, right].iter().all(|x| matches!(match_type_of_expr(m, x), t if t == MatchType::Text || t.level().is_some())) =>
        {
            let number = |x: &Expr| match match_type_of_expr(m, x) {
                MatchType::Text => MatchType::Number,
                t => t,
            };
            let (l, r) = (number(left), number(right));
            match (l.max_number(r), op) {
                // `**` of a binary number is a BINARY_DOUBLE (measured: 2f**0.5 has 17 digits).
                (Some(MatchType::BinaryFloat), Binary::Power) => MatchType::BinaryDouble,
                // PLS_INTEGER with PLS_INTEGER is PLS_INTEGER, whose overflow is ORA-01426 (LR 19, ch. 3, "Preventing PLS_INTEGER Overflow");
                // `/` and `**` give a NUMBER.
                (Some(MatchType::PlsInteger | MatchType::AnyNumber), Binary::Divide | Binary::Power | Binary::Modulo) => MatchType::Number,
                (Some(t), _) => t,
                (None, _) if l == MatchType::Other || r == MatchType::Other => MatchType::Other,
                (None, _) => MatchType::Number,
            }
        }
        ExprKind::Binary { op: Binary::Concat, left, right, .. } => concatenated_lob(m, left, right).map_or(MatchType::Text, MatchType::Lob),
        _ => match_type_of_part(m, e),
    }
}

/// The type of a CASE by the types of its results, without those which are NULL: of numbers, the one "with the highest numeric precedence" (SQL
/// Language Reference 19, ch. 4, "CASE Expressions"). As arguments of overloads were measured: a number and a text, in either order, choose
/// NUMBER, and a text and a DATE choose DATE. Not known for the others.
fn of_results(results: &[MatchType]) -> MatchType {
    use MatchType::*;
    let mut all = Null;
    for &result in results {
        all = match (all, result) {
            (Null, t) | (t, Null) => t,
            (a, b) if a == b => a,
            (PlsInteger | Number | AnyNumber, Text) | (Text, PlsInteger | Number | AnyNumber) => Number,
            (Date, Text) | (Text, Date) => Date,
            (a, b) => match a.max_number(b) {
                Some(t) => t,
                None => return Other,
            },
        };
    }
    all
}

impl MatchType {
    /// The place of a numeric type in the order of the manual: "PL/SQL looks for matching numeric parameters in this order: PLS_INTEGER
    /// (or BINARY_INTEGER, an identical data type), NUMBER, BINARY_FLOAT, BINARY_DOUBLE" (LR 19, ch. 8, "Formal Parameters that Differ
    /// Only in Numeric Data Type").
    fn level(self) -> Option<u64> {
        match self {
            MatchType::PlsInteger => Some(0),
            MatchType::Number | MatchType::AnyNumber => Some(1),
            MatchType::BinaryFloat => Some(2),
            MatchType::BinaryDouble => Some(3),
            _ => None,
        }
    }

    /// The type of the result of two numbers: the later one in that order ("Numeric Precedence", SQL Language Reference 19, ch. 2).
    fn max_number(self, other: MatchType) -> Option<MatchType> {
        let (a, b) = (self.level()?, other.level()?);
        Some(if a > b || a == b && self == MatchType::Number { self } else { other })
    }
}

/// The declared type of a variable, an element of a collection, a field of a record or the value of a subprogram.
fn declared_type_of_part(m: &Machine, e: &Expr) -> Option<Type> {
    if let Some(t) = composite::type_of(m, e) {
        return Some(t);
    }
    let (name, arguments): (&[Name], &[Expr]) = match &e.kind {
        ExprKind::Name(n) if sql_function(m, n).is_none() => (n.as_slice(), &[]),
        ExprKind::Call { name, arguments } => (name.as_slice(), arguments.as_slice()),
        _ => return None,
    };
    if m.designate(e).is_some() {
        return None;
    }
    let candidates = m.callables(name);
    if candidates.is_empty() {
        return None;
    }
    let (i, _) = resolve_overload(m, &candidates, arguments, true).ok()?;
    m.declared_type(candidates[i].return_type.as_ref()?).ok().map(|(t, _)| t)
}

/// The type of an element of a collection, a field of a record or the value of a function, by its declaration, as that of a
/// variable: the family does not tell a RAW or a ROWID from a text, a PLS_INTEGER from a NUMBER, nor a TIMESTAMP from a DATE.
fn match_type_of_part(m: &Machine, e: &Expr) -> MatchType {
    if let Some(t) = declared_type_of_part(m, e) {
        return match_type_of_type(&t);
    }
    let name: &[Name] = match &e.kind {
        ExprKind::Name(n) if sql_function(m, n).is_none() => n,
        ExprKind::Call { name, .. } => name,
        _ => &[],
    };
    if !name.is_empty() && m.designate(e).is_none() {
        let candidates = m.callables(name);
        if !candidates.is_empty() {
            // [`declared_type_of_part`] did not know it.
        } else if let Some(t) = utl_raw::function_of(m, name).and_then(utl_raw::binary_number) {
            return match_type_of_type(&t);
        } else if utl_raw::function_of(m, name).is_some_and(utl_raw::gives_raw) || functions::is_function(m, name) && name.last().is_some_and(|n| n.text == "HEXTORAW") {
            return MatchType::Raw;
        } else if let ([one], None) = (name, m.find(name)) {
            // By their pages (SQL Language Reference 19, ch. 7).
            match one.text.as_str() {
                "TO_CHAR" => return MatchType::Text,
                "TO_DATE" => return MatchType::Date,
                "TO_TIMESTAMP" => return MatchType::Timestamp,
                // Of numbers, or of numbers and texts, the last in the order of the numbers, a text as a NUMBER (measured: NVL and GREATEST
                // are as their first argument where that is a text, COALESCE is not).
                "COALESCE" if functions::is_function(m, name) => {
                    let ExprKind::Call { arguments, .. } = &e.kind else { return MatchType::Other };
                    let types: Vec<MatchType> = arguments.iter().map(|a| match_type_of_expr(m, a)).filter(|t| *t != MatchType::Null).collect();
                    if types.iter().any(|t| t.level().is_some()) && types.iter().all(|t| *t == MatchType::Text || t.level().is_some()) {
                        let number = |t: &MatchType| if *t == MatchType::Text { MatchType::Number } else { *t };
                        return types.iter().map(number).reduce(|a, b| a.max_number(b).unwrap_or(MatchType::Other)).unwrap_or(MatchType::Other);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(kind) = temporal_kind_of(m, e) {
        return match kind {
            TemporalKind::Date => MatchType::Date,
            TemporalKind::Timestamp => MatchType::Timestamp,
            TemporalKind::TimestampTz => MatchType::TimestampTz,
            TemporalKind::TimestampLtz => MatchType::TimestampLtz,
            TemporalKind::YearMonth => MatchType::Interval(0),
            TemporalKind::DaySecond => MatchType::Interval(1),
        };
    }
    match family_of(m, e) {
        Some(Family::Number) => number_type_of_part(m, e),
        Some(f) => match_type_of_family(f),
        // The days between two DATEs ("Datetime/Interval Arithmetic", SQL Language Reference 19, ch. 2).
        None => match &e.kind {
            ExprKind::Binary { op: Binary::Minus, left, right, .. } if [left, right].iter().all(|x| temporal_kind_of(m, x) == Some(TemporalKind::Date)) => MatchType::Number,
            _ => MatchType::Other,
        },
    }
}

/// The numeric type of a constant, an attribute or a function which is no subprogram of the user, as it chooses between overloads: each is
/// measured on Oracle Database Free 23.26.4 (tests/measured/overloads-functions.txt).
fn number_type_of_part(m: &Machine, e: &Expr) -> MatchType {
    use MatchType::{AnyNumber, BinaryDouble, BinaryFloat, Number, PlsInteger};
    let (name, arguments): (&[Name], &[Expr]) = match &e.kind {
        ExprKind::Name(n) => (n.as_slice(), &[]),
        ExprKind::Call { name, arguments } => (name.as_slice(), arguments.as_slice()),
        ExprKind::Extract { .. } | ExprKind::SqlAttribute(_) | ExprKind::CursorAttribute { .. } | ExprKind::SqlBulkRowcount(_) => return Number,
        _ if method_of(m, e).is_some() => return PlsInteger,
        _ => return AnyNumber,
    };
    if method_of(m, e).is_some() {
        return PlsInteger;
    }
    if let Some((f, _)) = sql_function(m, name) {
        return match f {
            c if c.starts_with("BINARY_FLOAT") => BinaryFloat,
            c if c.starts_with("BINARY_DOUBLE") => BinaryDouble,
            "SQLCODE" => PlsInteger,
            _ => AnyNumber,
        };
    }
    if session::function_of(m, name) == Some(session::Function::Uid) {
        return PlsInteger;
    }
    if dbms_lob::family(m, name).is_some() {
        return Number;
    }
    match utl_raw::function_of(m, name) {
        Some(utl_raw::Function::CastToBinaryInteger) => return PlsInteger,
        Some(_) => return Number,
        None => {}
    }
    if !functions::is_function(m, name) && !matches!(name, [one] if ["TO_NUMBER", "MOD"].contains(&one.text.as_str())) {
        return AnyNumber;
    }
    let types: Vec<MatchType> = arguments.iter().map(|a| match_type_of_expr(m, argument_value(a))).map(|t| if t == MatchType::Text { Number } else { t }).collect();
    let first = types.first().copied().unwrap_or(AnyNumber);
    let of_lob = matches!(first, MatchType::Lob(_));
    let binary = |t: &MatchType| matches!(t, BinaryFloat | BinaryDouble);
    // Of the types of the arguments, the last in the order; not known with a NULL.
    let widest = || types.iter().try_fold(PlsInteger, |a, b| a.max_number(*b)).unwrap_or(if types.contains(&MatchType::Null) { AnyNumber } else { MatchType::Other });
    let at_least_number = |t: MatchType| if t == PlsInteger || t == AnyNumber { Number } else { t };
    let f = name.last().map_or("", |n| n.text.as_str());
    match f {
        "TO_BINARY_FLOAT" => BinaryFloat,
        "TO_BINARY_DOUBLE" => BinaryDouble,
        "TO_NUMBER" | "LENGTHB" | "ASCII" | "MONTHS_BETWEEN" => Number,
        "SIGN" | "LENGTHC" | "INSTRC" | "NLS_CHARSET_ID" | "NLS_CHARSET_DECL_LEN" => PlsInteger,
        "LENGTH" | "LENGTH2" | "LENGTH4" | "INSTR" | "INSTRB" | "INSTR2" | "INSTR4" | "REGEXP_COUNT" | "REGEXP_INSTR" => if of_lob { Number } else { PlsInteger },
        "ROUND" | "TRUNC" if types.len() > 1 => if first == PlsInteger { PlsInteger } else { Number },
        "ABS" | "ROUND" | "TRUNC" | "NULLIF" => if first == MatchType::Null { AnyNumber } else { first },
        "CEIL" | "FLOOR" | "SQRT" => at_least_number(widest()),
        "EXP" | "LN" | "LOG" | "POWER" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "ATAN2" | "SINH" | "COSH" | "TANH" => if types.iter().any(binary) { BinaryDouble } else { at_least_number(widest()) },
        "MOD" | "REMAINDER" | "NANVL" => at_least_number(widest()),
        "BITAND" => if types.iter().all(|t| *t == PlsInteger) { PlsInteger } else { Number },
        "NVL" | "GREATEST" | "LEAST" => widest(),
        _ => AnyNumber,
    }
}

/// How an argument goes into a parameter of an overload: whether it is converted to another family of types, whether to a numeric type
/// before its own in the order of [`MatchType::level`], and how well it fits within the numbers, less is better.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fit {
    converts: bool,
    narrows: bool,
    rank: u64,
}

/// How a number fits a numeric parameter: its own type best, then those after it in the order, the nearest first, then those before it, the
/// nearest first. A text is as a NUMBER.
fn fit_number(from: u64, to: u64, converts: bool) -> Option<Fit> {
    let rank = if from == to {
        0
    } else if to > from {
        to
    } else {
        9 - to
    };
    Some(Fit { converts, narrows: to < from, rank })
}

/// How an argument of a type fits a parameter of another, or `None` where it does not. By the manual overloads differ by the "data
/// type family" of the parameters (PL/SQL Language Reference 19, "Overloaded Subprograms"). Which are one, and what converts, is measured on Oracle
/// Database Free 23.26.4 for each pair of nineteen types (tests/measured/overloads-one.txt): the four numeric types are one family; so are the
/// texts, RAW and ROWID; each datetime is one, and each interval; CLOB and NCLOB are one. NULL goes into each.
fn fit(actual: MatchType, param: MatchType) -> Option<Fit> {
    use MatchType::*;
    let same = Some(Fit { converts: false, narrows: false, rank: 0 });
    let other = Some(Fit { converts: true, narrows: false, rank: 0 });
    if let (Some(from), Some(to)) = (actual.level(), param.level()) {
        return fit_number(from, to, false);
    }
    let datetime = |t| matches!(t, Date | Timestamp | TimestampTz | TimestampLtz);
    match (actual, param) {
        (Null, _) => same,
        (Other, _) | (_, Other) => None,
        (a, b) if a == b => same,
        (Raw | Rowid, Text) | (Text, Raw | Rowid) => same,
        (Lob(LobType::Clob | LobType::Nclob), Lob(LobType::Clob | LobType::Nclob)) => same,
        (Text, to) if to.level().is_some() => fit_number(1, to.level()?, true),
        (from, Text) if from.level().is_some() => other,
        (Text, Interval(_) | Lob(LobType::Clob | LobType::Nclob)) | (Interval(_) | Lob(LobType::Clob | LobType::Nclob), Text) => other,
        (Raw, Lob(LobType::Blob)) | (Lob(LobType::Blob), Raw) => other,
        (a, b) if datetime(a) && (datetime(b) || b == Text) || a == Text && datetime(b) => other,
        _ => None,
    }
}

/// Whether one of the two is RAW or ROWID and does not convert to the other: they convert to and from a text (PL/SQL User's Guide and
/// Reference 10.2, Table 3-1, "Implicit Conversions"), and a RAW to and from a BLOB, not into one another (measured, as in `fit`).
/// NULL goes into any type, and as an argument of an OUT parameter it is no variable, PLS-00363.
fn binary_mismatch(from: MatchType, to: MatchType) -> bool {
    let binary = |t: MatchType| matches!(t, MatchType::Raw | MatchType::Rowid);
    (binary(from) || binary(to)) && ![from, to].iter().any(|t| matches!(t, MatchType::Other | MatchType::Null)) && fit(from, to).is_none()
}

/// Why a call of an overloaded name has no one subprogram.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResolveError {
    /// PLS-00306: no overload has these arguments.
    NoMatch,
    /// PLS-00307: more than one does.
    Ambiguous,
    /// The type of an argument is not known, so that it is not known which one matches.
    Unknown,
    /// PLS-00703: a parameter given twice.
    Multiple,
    /// PLS-00312: a positional argument after a named one.
    PositionalAfterNamed(usize),
}

/// Chooses the overload of `candidates` of the kind (a FUNCTION when `want_function`) whose
/// parameters fit the arguments best, by the argument mapping of named and positional arguments, with defaults. "If there is more
/// than one match, then compile-time error PLS-00307 occurs" (LR 19, "Subprogram Overload Errors", Example 8-34). What that means is
/// measured on Oracle Database Free 23.26.4 for two overloads, and three, with one parameter and with two (tests/measured):
/// - Those which convert no argument to another family go before the others.
/// - Where those which are left differ in a parameter beyond the numeric types, the call is PLS-00307.
/// - Else the numbers choose ("Formal Parameters that Differ Only in Numeric Data Type"): those with the fewest arguments which go into a
///   type before their own in the order of the manual, and of these the one which fits each argument at least as well as all others.
/// - NULL fits each parameter as well as any other, so that the other arguments choose; where they leave more than one, it is PLS-00307.
///
/// Parameter modes do not take part (measured: overloads differing only in IN, OUT and IN OUT give PLS-00307 for every call).
fn resolve_overload(m: &Machine, candidates: &[Subprogram], arguments: &[Expr], want_function: bool) -> Result<(usize, Vec<Option<usize>>), ResolveError> {
    struct Matching {
        candidate: usize,
        assigned: Vec<Option<usize>>,
        converts: bool,
        /// How many arguments go into a numeric type before their own.
        narrows: usize,
        /// By argument, how well it fits, and to which place in the order of the numeric types one of [`MatchType::AnyNumber`] goes.
        ranks: Vec<(usize, u64, Option<u64>)>,
        /// The type of the parameter of each argument which is not NULL, each numeric type as NUMBER.
        types: Vec<(usize, MatchType)>,
    }
    let mut matching: Vec<Matching> = Vec::new();
    let mut syntax: Option<ResolveError> = None;
    for (ci, sub) in candidates.iter().enumerate() {
        if (sub.kind == SubprogramKind::Function) != want_function {
            continue;
        }
        let assigned = match match_arguments(sub, arguments) {
            Ok(a) => a,
            Err(ArgProblem::Wrong) => continue,
            Err(ArgProblem::Multiple) => {
                if syntax.is_none() {
                    syntax = Some(ResolveError::Multiple);
                }
                continue;
            }
            Err(ArgProblem::PositionalAfterNamed(i)) => {
                if syntax.is_none() {
                    syntax = Some(ResolveError::PositionalAfterNamed(i));
                }
                continue;
            }
        };
        let mut found = Matching { candidate: ci, assigned: Vec::new(), converts: false, narrows: 0, ranks: Vec::new(), types: Vec::new() };
        let mut fits = true;
        let mut unknown = false;
        for (pi, p) in sub.parameters.iter().enumerate() {
            let Some(ai) = assigned[pi] else { continue };
            let Some(param) = match_type_of_param(m, p) else {
                fits = false;
                break;
            };
            let actual = match_type_of_expr(m, argument_value(&arguments[ai]));
            if actual == MatchType::Other {
                unknown = true;
                continue;
            }
            match fit(actual, param) {
                Some(f) => {
                    found.converts |= f.converts;
                    found.narrows += usize::from(f.narrows);
                    found.ranks.push((ai, f.rank, if actual == MatchType::AnyNumber { param.level() } else { None }));
                    // NULL tells no family apart, so that the other arguments choose (measured, tests/measured/overloads-null.txt).
                    if actual != MatchType::Null {
                        found.types.push((ai, if param.level().is_some() { MatchType::Number } else { param }));
                    }
                }
                None => {
                    fits = false;
                    break;
                }
            }
        }
        if !fits {
            continue;
        }
        if unknown {
            return Err(ResolveError::Unknown);
        }
        found.types.sort_by_key(|(ai, _)| *ai);
        found.ranks.sort_by_key(|(ai, ..)| *ai);
        found.assigned = assigned;
        matching.push(found);
    }
    if matching.iter().any(|c| !c.converts) {
        matching.retain(|c| !c.converts);
    }
    let Some(narrows) = matching.iter().map(|c| c.narrows).min() else { return Err(syntax.unwrap_or(ResolveError::NoMatch)) };
    if matching.iter().any(|c| c.types != matching[0].types) {
        return Err(ResolveError::Ambiguous);
    }
    if matching.iter().any(|c| c.ranks.iter().zip(&matching[0].ranks).any(|((.., a), (.., b))| a != b)) {
        return Err(ResolveError::Unknown);
    }
    matching.retain(|c| c.narrows == narrows);
    let fits_best = |c: &Matching| matching.iter().all(|o| c.ranks.iter().zip(&o.ranks).all(|((_, a, _), (_, b, _))| a <= b));
    let best: Vec<bool> = matching.iter().map(fits_best).collect();
    let mut best = matching.into_iter().zip(best).filter_map(|(c, is_best)| is_best.then_some(c));
    match (best.next(), best.next()) {
        (Some(only), None) => Ok((only.candidate, only.assigned)),
        _ => Err(ResolveError::Ambiguous),
    }
}

/// The subprogram which a call that the compilation took runs. One which is the only one of its kind is not overloaded, so that only the
/// number and the names of the arguments choose it: the compilation has checked their types, or could not tell them.
fn called(m: &Machine, candidates: &[Subprogram], arguments: &[Expr], want_function: bool) -> Option<Subprogram> {
    let mut kinds = candidates.iter().filter(|s| (s.kind == SubprogramKind::Function) == want_function);
    match (kinds.next(), kinds.next()) {
        (Some(only), None) => match_arguments(only, arguments).ok().map(|_| only.clone()),
        _ => resolve_overload(m, candidates, arguments, want_function).ok().map(|(i, _)| candidates[i].clone()),
    }
}

/// Whether a package specification declares this subprogram of a body (by its signature).
fn spec_declares(spec: &Option<Vec<Declaration>>, sub: &Subprogram) -> bool {
    spec.as_ref().is_some_and(|declarations| {
        declarations.iter().any(|d| match d {
            Declaration::Subprogram(s) => s.name.text == sub.name.text && same_signature(s, sub),
            _ => false,
        })
    })
}

/// A duplicate of the same signature in a package specification: PLS-00305, and the compilation
/// of the specification ends (measured: Oracle Database Free 23.26.4 gives "PLS-00305: previous
/// use of 'P' (at line 2) conflicts with this use" and "PL/SQL: Compilation unit analysis
/// terminated").
fn package_spec_duplicate(declarations: &[Declaration]) -> Option<Compiled> {
    let subs: Vec<&Subprogram> = declarations
        .iter()
        .filter_map(|d| match d {
            Declaration::Subprogram(s) => Some(s),
            _ => None,
        })
        .collect();
    for (i, b) in subs.iter().enumerate() {
        for a in &subs[..i] {
            if a.name.text == b.name.text && same_signature(a, b) {
                return Some(Compiled {
                    at: b.at,
                    pls: 305,
                    message: format!("previous use of '{}' (at line {}) conflicts with this use", b.name.text, a.at.line),
                    then: Then::Terminated,
                });
            }
        }
    }
    None
}

/// The compilation: the names which are not declared, and what may not be assigned. It declares
/// the variables as it goes, with no values, and takes them away after.
struct Checker<'m, 's, 'a> {
    m: &'m mut Machine<'s>,
    errors: Vec<Compiled>,
    terminated: bool,
    /// The labels of the loops which enclose the statement, the innermost last.
    loops: Vec<Vec<String>>,
    /// The statements of the sequences which enclose it, the innermost last, for GOTO.
    sequences: Vec<Seq<'a>>,
    /// The handlers of the blocks whose bodies enclose it, for a GOTO into one of them.
    handlers: Vec<&'a [Handler]>,
    /// How many exception handlers enclose it, for `RAISE;`.
    in_handler: usize,
    /// The index variable of the FORALL statement whose DML statement this is, if it is one.
    forall_index: Option<Name>,
    /// What the compilation cannot tell yet, which is refused.
    refused: Option<String>,
    /// The subprograms whose bodies enclose the statement, the innermost last: what a RETURN
    /// returns from.
    returns: Vec<Returns>,
    /// The subprogram names declared after the subprogram whose body is compiled, in each
    /// declare section whose subprogram encloses it: a call of one of them is PLS-00313
    /// (measured).
    later: Vec<Vec<String>>,
    /// A package body: a subprogram of its specification without a body is PLS-00323, not
    /// PLS-00328 as a forward declaration of a block (measured).
    package_body: bool,
    /// The text of the block or subprogram, for the errors whose message quotes the statement
    /// as Oracle does (ORA-03047 and ORA-03049, measured).
    source: Option<String>,
    /// Where each argument of an OUT or IN OUT parameter is, and whether the parameter is IN OUT, for
    /// [`bind_use`].
    assigned_arguments: Vec<(Pos, bool)>,
}

/// What a RETURN statement is inside: the anonymous block, a procedure, or a function with the
/// family of its return type.
#[derive(Clone)]
enum Returns {
    Procedure,
    Function(Option<Type>),
}

/// A sequence of statements which encloses a statement: one which a GOTO may go to, or the body
/// of a block whose handler the statement is in, to which it may not (measured: PLS-00375).
#[derive(Clone, Copy)]
enum Seq<'a> {
    Open(&'a [Statement]),
    BodyOfHandler(&'a [Statement]),
}

impl<'a> Checker<'_, '_, 'a> {
    fn refuse(&mut self, what: String) {
        if self.refused.is_none() {
            // The reason of a `Stop::Refused` says so itself.
            self.refused = Some(if what.starts_with("not supported") { what } else { format!("not supported yet in PL/SQL: {what}") });
        }
    }

    /// A call of a procedure of a package: DBMS_OUTPUT, or what is refused. Measured, each with
    /// "Statement ignored" at the call: `DBMS_OUTPUT;` is PLS-00221 at the name,
    /// DBMS_OUTPUT.FOO PLS-00302 at FOO, a wrong argument PLS-00306 at the name, and a literal
    /// for an OUT parameter PLS-00363 at it.
    fn package_call(&mut self, name: &[Name], arguments: &[Expr], at: Pos) {
        if let Some(named) = utl_raw::named(self.m, name) {
            return self.utl_raw_call(named, name, arguments, at);
        }
        if let Some(named) = packages::random_named(self.m, name) {
            return self.random_package_call(named, name, arguments, at);
        }
        if let Some(named) = dbms_lob::named(self.m, name) {
            return self.lob_package_call(named, name, arguments, at);
        }
        let ignored = Then::StatementIgnored(at);
        let named = packages::named(self.m, name);
        match named {
            Some(packages::Named::NotYet(what)) => return self.refuse(what.into()),
            None => return self.refuse("calls of procedures".into()),
            _ => {}
        }
        if let Some(n) = arguments.iter().find_map(|a| self.undeclared(a)) {
            self.errors.push(n.compiled(ignored));
            return;
        }
        for a in arguments {
            self.constants(a, ignored.clone());
            self.op_types(a, ignored.clone());
        }
        match named {
            Some(packages::Named::Package) => {
                let shown = name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                self.errors.push(Compiled { at: name[0].at, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
            }
            Some(packages::Named::Unknown(n)) => {
                self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: ignored });
            }
            Some(packages::Named::Procedure(p)) => {
                if let Some(message) = packages::wrong(self.m, p, arguments) {
                    self.errors.push(Compiled { at: name[0].at, pls: 306, message, then: ignored });
                } else if p.is_out() {
                    // The number of lines of GET_LINES is IN OUT (PL/SQL Packages and Types Reference 23, DBMS_OUTPUT).
                    let in_out = p == packages::Procedure::GetLines;
                    self.assigned_arguments.extend(arguments.iter().map(|a| (argument_value(a).at, in_out)));
                    // One "Statement ignored" after all of them (measured: GET_LINE('a', 1)).
                    let wrong: Vec<_> = arguments.iter().filter_map(|a| packages::not_a_target(self.m, a).map(|shown| (a.at, shown))).collect();
                    for (i, (at, shown)) in wrong.iter().enumerate() {
                        let then = if i + 1 == wrong.len() { ignored.clone() } else { Then::Nothing };
                        self.errors.push(Compiled { at: *at, pls: 363, message: format!("expression '{shown}' cannot be used as an assignment target"), then });
                    }
                }
            }
            Some(packages::Named::NotYet(_)) | None => {}
        }
    }

    /// A call of UTL_RAW as a statement: its functions are no procedures (measured: PLS-00221 at
    /// the package name with the function's name; PLS-00306 for wrong arguments comes first, and
    /// PLS-00302 for a name which the package does not have).
    fn utl_raw_call(&mut self, named: utl_raw::Named, name: &[Name], arguments: &[Expr], at: Pos) {
        let ignored = Then::StatementIgnored(at);
        if let utl_raw::Named::NotYet(what) = named {
            return self.refuse(what.into());
        }
        if let Some(n) = arguments.iter().find_map(|a| self.undeclared(a)) {
            self.errors.push(n.compiled(ignored));
            return;
        }
        for a in arguments {
            self.constants(a, ignored.clone());
            self.op_types(a, ignored.clone());
        }
        let at_name = name[0].at;
        match named {
            utl_raw::Named::Package | utl_raw::Named::Constant(_) => {
                let shown = &name[name.len() - 1].text;
                self.errors.push(Compiled { at: at_name, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
            }
            utl_raw::Named::Unknown(n) => {
                self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: ignored });
            }
            utl_raw::Named::Function(f) => {
                let wrong = utl_raw::check(self.m, f, arguments);
                match wrong {
                    Some(utl_raw::Wrong::Types(n)) => {
                        let message = format!("wrong number or types of arguments in call to '{}'", utl_raw::name_of(f));
                        // One "Statement ignored" after all of them (measured: BIT_AND(1, 2)).
                        for i in 0..n {
                            let then = if i + 1 == n { ignored.clone() } else { Then::Nothing };
                            self.errors.push(Compiled { at: at_name, pls: 306, message: message.clone(), then });
                        }
                    }
                    Some(utl_raw::Wrong::Multiple) => {
                        self.errors.push(Compiled { at: at_name, pls: 703, message: "multiple instances of named argument in list".into(), then: ignored });
                    }
                    Some(utl_raw::Wrong::PositionalAfterNamed(i)) => {
                        let message = "a positional parameter association may not follow a named association".into();
                        self.errors.push(Compiled { at: arguments[i].at, pls: 312, message, then: ignored });
                    }
                    None => {
                        let shown = utl_raw::name_of(f);
                        self.errors.push(Compiled { at: at_name, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
                    }
                }
            }
            utl_raw::Named::NotYet(_) => {}
        }
    }

    /// A call of DBMS_RANDOM as a statement: its procedures SEED, INITIALIZE and TERMINATE,
    /// and what Oracle Database Free 23.26 says of the others (measured: VALUE is PLS-00306,
    /// NORMAL, RANDOM and STRING are PLS-00221 with the last name).
    fn random_package_call(&mut self, named: packages::RandomNamed, name: &[Name], arguments: &[Expr], at: Pos) {
        let ignored = Then::StatementIgnored(at);
        if let packages::RandomNamed::NotYet(what) = named {
            return self.refuse(what.into());
        }
        if let Some(n) = arguments.iter().find_map(|a| self.undeclared(a)) {
            self.errors.push(n.compiled(ignored));
            return;
        }
        for a in arguments {
            self.constants(a, ignored.clone());
            self.op_types(a, ignored.clone());
        }
        match named {
            packages::RandomNamed::Package => {
                let shown = name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                self.errors.push(Compiled { at: name[0].at, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
            }
            packages::RandomNamed::Unknown(n) => {
                self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: ignored });
            }
            packages::RandomNamed::Procedure(p) => {
                if let Some((pls, message)) = packages::random_procedure_wrong(self.m, p, arguments) {
                    self.errors.push(Compiled { at: name[0].at, pls, message, then: ignored });
                }
            }
            packages::RandomNamed::Function(f, shown) => {
                let (pls, message) = match f {
                    packages::RandomFunction::Value => (306, "wrong number or types of arguments in call to 'VALUE'".to_string()),
                    _ => (221, format!("'{shown}' is not a procedure or is undefined")),
                };
                self.errors.push(Compiled { at: name[0].at, pls, message, then: ignored });
            }
            packages::RandomNamed::NotYet(_) => {}
        }
    }

    /// A call of DBMS_LOB as a statement: its procedures, and what Oracle Database Free 23.26
    /// says of the others (measured: a function called as a statement is PLS-00221 at the name).
    fn lob_package_call(&mut self, named: dbms_lob::Named, name: &[Name], arguments: &[Expr], at: Pos) {
        let ignored = Then::StatementIgnored(at);
        if let dbms_lob::Named::NotYet(what) = named {
            return self.refuse(what.into());
        }
        if let Some(n) = arguments.iter().find_map(|a| self.undeclared(a)) {
            self.errors.push(n.compiled(ignored));
            return;
        }
        for a in arguments {
            self.constants(a, ignored.clone());
            self.op_types(a, ignored.clone());
        }
        match named {
            dbms_lob::Named::Package => {
                let shown = name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                self.errors.push(Compiled { at: name[0].at, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
            }
            dbms_lob::Named::Unknown(n) => {
                self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: ignored });
            }
            dbms_lob::Named::Function(f) => {
                let shown = f.name();
                self.errors.push(Compiled { at: name[0].at, pls: 221, message: format!("'{shown}' is not a procedure or is undefined"), then: ignored });
            }
            dbms_lob::Named::Procedure(p) => {
                if let Some((pls, message)) = dbms_lob::wrong_procedure(self.m, p, arguments) {
                    self.errors.push(Compiled { at: name[0].at, pls, message, then: ignored });
                } else if let Some(what) = dbms_lob::changes_no_lob(self.m, p, arguments) {
                    self.refuse(what);
                } else if p == dbms_lob::Procedure::Read && dbms_lob::read_into_another_type(self.m, arguments) {
                    self.refuse(format!("DBMS_LOB.READ into a variable which is no VARCHAR2, CHAR or RAW (line {}, column {}). Read into one of these first", at.line, at.column));
                } else {
                    // The buffer of READ is OUT, the others are IN OUT (PL/SQL Packages and Types Reference 23, DBMS_LOB).
                    let targets = p.targets().iter().filter_map(|&i| arguments.get(i).map(|a| (argument_value(a).at, !(p == dbms_lob::Procedure::Read && i == 3))));
                    self.assigned_arguments.extend(targets);
                    let wrong: Vec<_> = p.targets().iter().filter_map(|&i| arguments.get(i).and_then(|a| packages::not_a_target(self.m, a).map(|shown| (a.at, shown)))).collect();
                    for (i, (at, shown)) in wrong.iter().enumerate() {
                        let then = if i + 1 == wrong.len() { ignored.clone() } else { Then::Nothing };
                        self.errors.push(Compiled { at: *at, pls: 363, message: format!("expression '{shown}' cannot be used as an assignment target"), then });
                    }
                }
            }
            dbms_lob::Named::NotYet(_) => {}
        }
    }

    /// A call of a local PROCEDURE or FUNCTION: the arguments as LR 23, ch. 8, "Subprogram
    /// Parameters" has them, with the errors of Oracle Database Free 23.26.4 (measured): PLS-00306
    /// at the call for a wrong number or type, a name it does not know or a missing argument;
    /// PLS-00703 at the call for a parameter given twice; PLS-00312 at a positional argument after
    /// a named one; PLS-00363 at an argument of an OUT or IN OUT parameter which is no target;
    /// PLS-00221 for a function called as a statement, PLS-00222 for a procedure as a value.
    fn user_call(&mut self, candidates: &[Subprogram], name: &[Name], arguments: &[Expr], call_at: Pos, then: Then, operands: bool, want_function: bool) {
        let shown = name[name.len() - 1].text.clone();
        let at_arg = |e: &Expr| e.at;
        if operands {
            if let Some(n) = arguments.iter().find_map(|a| self.undeclared(argument_value(a))) {
                self.errors.push(n.compiled(then));
                return;
            }
            for a in arguments {
                let v = argument_value(a);
                if !self.no_exception_in(v) {
                    return;
                }
                self.constants(v, then.clone());
                self.op_types(v, then.clone());
            }
        }
        let kinds: Vec<&Subprogram> = candidates.iter().filter(|s| (s.kind == SubprogramKind::Function) == want_function).collect();
        if kinds.is_empty() {
            if want_function {
                self.errors.push(Compiled { at: call_at, pls: 222, message: format!("no function with name '{shown}' exists in this scope"), then });
            } else {
                self.errors.push(Compiled { at: call_at, pls: 221, message: format!("'{}' is not a procedure or is undefined", shown), then });
            }
            return;
        }
        let (chosen, assigned) = if kinds.len() == 1 {
            let sub = kinds[0];
            let assigned = match match_arguments(sub, arguments) {
                Ok(a) => a,
                Err(ArgProblem::Wrong) => {
                    self.errors.push(Compiled { at: call_at, pls: 306, message: format!("wrong number or types of arguments in call to '{shown}'"), then });
                    return;
                }
                Err(ArgProblem::Multiple) => {
                    self.errors.push(Compiled { at: call_at, pls: 703, message: "multiple instances of named argument in list".into(), then });
                    return;
                }
                Err(ArgProblem::PositionalAfterNamed(i)) => {
                    self.errors.push(Compiled { at: at_arg(&arguments[i]), pls: 312, message: "a positional parameter association may not follow a named association".into(), then });
                    return;
                }
            };
            (sub, assigned)
        } else {
            match resolve_overload(self.m, candidates, arguments, want_function) {
                Ok((idx, assigned)) => (&candidates[idx], assigned),
                // Where an error was found before, it may be why the type is not known, and the block has its errors: none of the call (measured
                // for a CASE whose results do not fit one another).
                Err(ResolveError::Unknown) if !self.errors.is_empty() => return,
                Err(ResolveError::Unknown) => {
                    self.refuse(format!("a call of the overloaded {shown} with an argument whose type is not known before it runs, such as a CASE with results of different types, or a function whose numeric type was not measured"));
                    return;
                }
                Err(ResolveError::NoMatch) if arguments.iter().any(|a| gives_boolean_cast(argument_value(a))) => {
                    self.refuse(format!("a call of the overloaded {shown} with a CAST to BOOLEAN for a parameter of another type, which was not measured"));
                    return;
                }
                Err(ResolveError::NoMatch) => {
                    self.errors.push(Compiled { at: call_at, pls: 306, message: format!("wrong number or types of arguments in call to '{shown}'"), then });
                    return;
                }
                Err(ResolveError::Ambiguous) => {
                    self.errors.push(Compiled { at: call_at, pls: 307, message: format!("too many declarations of '{shown}' match this call"), then });
                    return;
                }
                Err(ResolveError::Multiple) => {
                    self.errors.push(Compiled { at: call_at, pls: 703, message: "multiple instances of named argument in list".into(), then });
                    return;
                }
                Err(ResolveError::PositionalAfterNamed(i)) => {
                    self.errors.push(Compiled { at: at_arg(&arguments[i]), pls: 312, message: "a positional parameter association may not follow a named association".into(), then });
                    return;
                }
            }
        };
        let mut wrong_type = false;
        let mut targets: Vec<(Pos, String)> = Vec::new();
        for (pi, p) in chosen.parameters.iter().enumerate() {
            let Some(ai) = assigned[pi] else { continue };
            let value = argument_value(&arguments[ai]);
            let want = self.m.declared_type(&p.data_type).ok().map(|(ty, _)| ty);
            let have = composite::type_of(self.m, value);
            let mismatch = match (&want, &have) {
                (Some(w), Some(h)) if matches!(w, Type::RefCursor { .. }) || matches!(h, Type::RefCursor { .. }) => {
                    !assignable_types(h, w) || (p.mode != ParameterMode::In && !assignable_types(w, h))
                }
                (Some(w), _) if p.mode == ParameterMode::In && gives_boolean_cast(value) && takes_boolean_cast(w) => false,
                _ => {
                    let want_family = want.as_ref().map(|t| t.family());
                    let have_family = family_of(self.m, value);
                    let have_type = match_type_of_expr(self.m, value);
                    let lob = want.as_ref().and_then(|w| lob_assignable(have_type, match_type_of_type(w)).map(|there| (there, lob_assignable(match_type_of_type(w), have_type))));
                    match lob {
                        Some((there, back)) => !there || (p.mode != ParameterMode::In && back == Some(false)),
                        None => matches!((want_family, have_family), (Some(w), Some(h)) if !assignable(h, w) || (p.mode != ParameterMode::In && !assignable(w, h))),
                    }
                }
            };
            // The family of a RAW and of a ROWID is that of a text, so that their types tell.
            let binary = want.as_ref().is_some_and(|w| {
                let (have, want) = (match_type_of_expr(self.m, value), match_type_of_type(w));
                binary_mismatch(have, want) || (p.mode != ParameterMode::In && binary_mismatch(want, have))
            });
            if mismatch || binary {
                wrong_type = true;
            } else if p.mode != ParameterMode::In && of_any_length(&p.data_type) {
                if let (Some(w), Some(h)) = (&want, &have) {
                    if of_argument(h, w).is_none() {
                        self.refuse("an OUT or IN OUT parameter of CHAR or NCHAR whose argument is no text, as neither a manual nor a measurement tells its length".into());
                    } else if let (false, Some(why)) = (same_char(h, w), self.m.options.out_char.clone()) {
                        self.refuse(why);
                    }
                }
            }
            if p.mode != ParameterMode::In {
                self.assigned_arguments.push((value.at, p.mode == ParameterMode::InOut));
                let not_target = match &value.kind {
                    ExprKind::Name(n) if self.m.find(n).is_some() => self.m.find(n).is_some_and(|pl| self.m.variable(pl).constant),
                    ExprKind::Bind(_) => false,
                    _ if matches!(self.m.designate(value), Some(composite::Designated::Path(_))) => {
                        self.refuse("an OUT or IN OUT argument which is a part of a record or a collection".into());
                        false
                    }
                    _ => true,
                };
                // A variable in parentheses is none (measured: '(N)').
                if not_target || !value.parentheses.is_empty() {
                    match argument_show(self.m, value) {
                        Some(shown) => targets.push((shown_at(self.m, value), shown)),
                        None => self.refuse("an argument of an OUT or IN OUT parameter which is no variable, and whose text in PLS-00363 was not measured".into()),
                    }
                }
            }
        }
        if wrong_type {
            self.errors.push(Compiled { at: call_at, pls: 306, message: format!("wrong number or types of arguments in call to '{shown}'"), then: then.clone() });
        }
        for (i, (at, shown)) in targets.iter().enumerate() {
            let last = if i + 1 == targets.len() { then.clone() } else { Then::Nothing };
            self.errors.push(Compiled { at: *at, pls: 363, message: format!("expression '{shown}' cannot be used as an assignment target"), then: last });
        }
    }

    /// The first name of an exception in an expression, which is no value (LR 23, ch. 14,
    /// "Exception Declaration": "You can use exception only in an EXCEPTION_INIT pragma, RAISE
    /// statement, RAISE_APPLICATION_ERROR invocation, or exception handler").
    fn exception_in<'e>(&self, e: &'e Expr) -> Option<&'e Name> {
        match &e.kind {
            ExprKind::Name(n) if self.m.find(n).is_none() && matches!(self.m.named(n), Some(Named::Exception { .. })) => Some(&n[0]),
            ExprKind::Unary(_, v) | ExprKind::IsNull { value: v, .. } | ExprKind::IsNan { value: v, .. } | ExprKind::IsInfinite { value: v, .. } => self.exception_in(v),
            ExprKind::Between { value, low, high, .. } => self.exception_in(value).or_else(|| self.exception_in(low)).or_else(|| self.exception_in(high)),
            ExprKind::Like { value, pattern, escape, .. } => self.exception_in(value).or_else(|| self.exception_in(pattern)).or_else(|| escape.as_deref().and_then(|x| self.exception_in(x))),
            ExprKind::In { value, list, .. } => self.exception_in(value).or_else(|| list.iter().find_map(|x| self.exception_in(x))),
            ExprKind::Binary { left: a, right: b, .. } => self.exception_in(a).or_else(|| self.exception_in(b)),
            ExprKind::Case { selector, whens, otherwise } => selector.as_deref().and_then(|x| self.exception_in(x)).or_else(|| whens.iter().find_map(|(w, r)| self.exception_in(w).or_else(|| self.exception_in(r)))).or_else(|| otherwise.as_deref().and_then(|x| self.exception_in(x))),
            ExprKind::Call { arguments, .. } => arguments.iter().find_map(|a| self.exception_in(a)),
            ExprKind::Cast { value, .. } => self.exception_in(value),
            ExprKind::Association { value, .. } => self.exception_in(value),
            _ => None,
        }
    }

    /// An expression with the name of an exception in it is refused: Oracle tells PLS-00382 of
    /// one which is the value of an assignment, and PLS-00306 of one which is an operand of `+`
    /// (measured), and the other places were not measured.
    fn no_exception_in(&mut self, e: &Expr) -> bool {
        match self.exception_in(e) {
            Some(n) => {
                let what = format!("the exception {} in an expression (line {}, column {}), whose error was not measured there", n.text, n.at.line, n.at.column);
                self.refuse(what);
                false
            }
            None => true,
        }
    }

    /// What Oracle tells of the first name in an expression which is not declared: no variable, no exception, and not
    /// SQLCODE or SQLERRM; or which comes after the name of a function or a procedure.
    fn undeclared(&self, e: &Expr) -> Option<Unknown> {
        if let Some(n) = self.undeclared_in_composite(e) {
            return n;
        }
        match &e.kind {
            ExprKind::Name(n)
                if self.m.find(n).is_none()
                    && self.m.named(n).is_none()
                    && sql_function(self.m, n).is_none()
                    && packages::random_named(self.m, n).is_none()
                    && session::function_of(self.m, n).is_none()
                    && !utl_raw::is_package_name(self.m, n)
                    && dbms_lob::constant(self.m, n).is_none()
                    && !functions::bare_empty_lob(self.m, n)
                    && matches!(dbms_lob::named(self.m, n), None | Some(dbms_lob::Named::Unknown(_)))
                    && self.m.callables(n).is_empty() =>
            {
                Some(unknown_name(self.m, n))
            }
            ExprKind::Call { name, .. } if self.m.find(name).is_none() && self.m.callables(name).is_empty() && after_a_subprogram(self.m, name).is_some() => after_a_subprogram(self.m, name),
            ExprKind::Unary(_, v) | ExprKind::IsNull { value: v, .. } | ExprKind::IsNan { value: v, .. } | ExprKind::IsInfinite { value: v, .. } => self.undeclared(v),
            ExprKind::Between { value, low, high, .. } => self.undeclared(value).or_else(|| self.undeclared(low)).or_else(|| self.undeclared(high)),
            ExprKind::Like { value, pattern, escape, .. } => self.undeclared(value).or_else(|| self.undeclared(pattern)).or_else(|| escape.as_deref().and_then(|x| self.undeclared(x))),
            ExprKind::In { value, list, .. } => self.undeclared(value).or_else(|| list.iter().find_map(|x| self.undeclared(x))),
            ExprKind::Binary { left: a, right: b, .. } => self.undeclared(a).or_else(|| self.undeclared(b)),
            ExprKind::Case { selector, whens, otherwise } => selector.as_deref().and_then(|x| self.undeclared(x)).or_else(|| whens.iter().find_map(|(w, r)| self.undeclared(w).or_else(|| self.undeclared(r)))).or_else(|| otherwise.as_deref().and_then(|x| self.undeclared(x))),
            ExprKind::Call { arguments, .. } => arguments.iter().find_map(|a| self.undeclared(a)),
            ExprKind::Cast { value, .. } => self.undeclared(value),
            ExprKind::Association { value, .. } => self.undeclared(value),
            ExprKind::SqlBulkRowcount(i) => self.undeclared(i),
            ExprKind::SqlBulkException { index, .. } => self.undeclared(index),
            ExprKind::SqlBulkExceptionCount(_) => None,
            _ => None,
        }
    }

    fn block(&mut self, b: &'a Block, statement: Option<Pos>) {
        self.m.frames.push(Frame::new(&b.labels));
        self.declarations_and_body(&b.declarations, &b.body, &b.handlers, statement);
        self.m.frames.pop();
    }

    /// The declarations (items first, then subprograms, as the parser has it), the body and the
    /// handlers of a block or of a subprogram, whose frame is on top.
    fn declarations_and_body(&mut self, declarations: &'a [Declaration], body: &'a [Statement], handlers: &'a [Handler], statement: Option<Pos>) {
        for (i, d) in declarations.iter().enumerate() {
            if self.terminated {
                break;
            }
            let (name, t, constant, not_null, value) = match d {
                Declaration::Variable { name, data_type, constant, not_null, value } => (name, data_type, constant, not_null, value),
                Declaration::Exception(name) => {
                    self.m.frames.last_mut().unwrap().exceptions.push(UserException { name: name.text.clone(), at: name.at, code: None });
                    continue;
                }
                Declaration::ExceptionInit { name, code } => {
                    self.exception_init(name, code);
                    continue;
                }
                Declaration::Type { name, definition } => {
                    self.type_definition(name, definition);
                    continue;
                }
                Declaration::Cursor { name, params, query, at } => {
                    self.check_cursor(name, params, query, *at);
                    continue;
                }
                Declaration::Subprogram(sub) => {
                    let later: Vec<String> = declarations[i + 1..]
                        .iter()
                        .filter_map(|d| match d {
                            Declaration::Subprogram(s) => Some(s.name.text.clone()),
                            _ => None,
                        })
                        .collect();
                    self.subprogram_declaration(sub, later);
                    continue;
                }
            };
            if let Some(v) = value {
                if !self.no_exception_in(v) {
                    break;
                }
            }
            if *constant && value.is_none() {
                self.errors.push(Compiled {
                    at: name.at,
                    pls: 322,
                    message: format!("declaration of a constant '{}' must contain an initialization assignment", name.text),
                    then: Then::Terminated,
                });
                self.terminated = true;
                break;
            }
            // A predefined type was checked before the compilation; an unknown one is refused
            // then. A type of a TYPE definition, and %TYPE, NOT NULL by what it refers to.
            let Some((data_type, inherited)) = self.variable_type(t) else {
                if self.terminated || self.refused.is_some() {
                    break;
                }
                continue;
            };
            // NOT NULL by the declaration, or by the type, as SIMPLE_INTEGER and NATURALN.
            let not_null = *not_null || inherited || data_type.not_null();
            if not_null && value.is_none() {
                self.errors.push(Compiled { at: t.at, pls: 218, message: "a variable declared NOT NULL must have an initialization assignment".into(), then: Then::Nothing });
            }
            if let Some(v) = value {
                // In a declaration it ends the compilation, as Oracle Database Free 23 does.
                if let Some(n) = self.undeclared(v) {
                    self.errors.push(n.compiled(Then::Terminated));
                    self.terminated = true;
                    break;
                }
                self.constants(v, Then::Terminated);
                self.op_types(v, Then::Terminated);
                // NULL, which fits no type, into a NOT NULL variable (measured: SIMPLE_INTEGER := NULL).
                if not_null && family_of(self.m, v).is_none() {
                    self.errors.push(Compiled { at: v.at, pls: 382, message: "expression is of wrong type".into(), then: Then::Terminated });
                    self.terminated = true;
                    break;
                }
                if self.errors.last().is_some_and(|e| e.pls == 569) {
                    self.terminated = true;
                }
                // A CAST to BOOLEAN, as in an assignment (measured: V VARCHAR2(9) := CAST(NULL AS BOOLEAN)).
                if casts_to_boolean(v) && wrong_value(self.m, v, &data_type) {
                    self.errors.push(Compiled { at: v.at, pls: 382, message: "expression is of wrong type".into(), then: Then::Terminated });
                    self.terminated = true;
                    break;
                }
                // A value of another type for a record or a collection (measured: x r := 5 is
                // PLS-00382 at 5, and the compilation ends).
                if family_of(self.m, v).is_some_and(|f| !assignable(f, data_type.family())) && matches!(data_type, Type::Record(_) | Type::Collection(_)) {
                    self.errors.push(Compiled { at: v.at, pls: 382, message: "expression is of wrong type".into(), then: Then::Terminated });
                    self.terminated = true;
                    break;
                }
            }
            self.m.frames.last_mut().unwrap().variables.push(Variable { name: name.text.clone(), data_type, value: Value::Null, constant: *constant, not_null, at: name.at });
        }
        // A forward declaration whose body is not in this declare section (measured: PLS-00328
        // at its name for a block, and no Statement ignored; PLS-00323 at the declaration of the
        // package specification for a package body).
        if !self.terminated {
            let missing: Vec<(Pos, String)> = self.m.frames.last().map(|f| f.subprograms.iter().filter(|s| s.forward).map(|s| (s.name.at, s.name.text.clone())).collect()).unwrap_or_default();
            for (at, name) in missing {
                let (pls, message) = if self.package_body {
                    (323, format!("subprogram or cursor '{name}' is declared in a package specification and must be defined in the package body"))
                } else {
                    (328, format!("A subprogram body must be defined for the forward declaration of {name}."))
                };
                self.errors.push(Compiled { at, pls, message, then: Then::Nothing });
            }
        }
        self.handlers.push(handlers);
        self.sequence(body);
        self.handlers.pop();
        self.exception_handlers(body, handlers, statement);
    }

    /// A PROCEDURE or FUNCTION of the declarative part (measured: a second declaration of the
    /// same signature in the same block or package body is PLS-00305 at it, with "PL/SQL: Item
    /// ignored"; other parameter types, modes, kind or return type are another overload, which
    /// a forward declaration is paired with its body by its signature).
    fn subprogram_declaration(&mut self, sub: &'a Subprogram, later: Vec<String>) {
        let (clash, same) = {
            let frame = self.m.frames.last().unwrap();
            let clash = frame
                .variables
                .iter()
                .find(|v| v.name == sub.name.text)
                .map(|v| v.at.line)
                .or_else(|| frame.exceptions.iter().find(|e| e.name == sub.name.text).map(|e| e.at.line));
            let same: Vec<(usize, bool, u32)> = frame
                .subprograms
                .iter()
                .enumerate()
                .filter(|(_, s)| s.name.text == sub.name.text)
                .map(|(i, s)| (i, s.forward, s.at.line))
                .collect();
            (clash, same)
        };
        if let Some(line) = clash {
            let message = format!("previous use of '{}' (at line {}) conflicts with this use", sub.name.text, line);
            self.errors.push(Compiled { at: sub.at, pls: 305, message, then: Then::ItemIgnored(sub.at) });
            return;
        }
        let frame = self.m.frames.last().unwrap();
        let forward = same.iter().find(|&&(i, is_forward, _)| is_forward && same_signature(&frame.subprograms[i], sub)).map(|&(i, _, _)| i);
        let duplicate = same.iter().find(|&&(i, _, _)| same_signature(&frame.subprograms[i], sub)).map(|&(i, _, line)| (i, line));
        if let Some(i) = forward {
            if !sub.forward {
                self.m.frames.last_mut().unwrap().subprograms[i] = sub.clone();
            } else {
                let line = same.iter().find(|&&(j, _, _)| j == i).map(|&(_, _, l)| l).unwrap_or(sub.at.line);
                let message = format!("previous use of '{}' (at line {}) conflicts with this use", sub.name.text, line);
                self.errors.push(Compiled { at: sub.at, pls: 305, message, then: Then::ItemIgnored(sub.at) });
                return;
            }
        } else if let Some((_, line)) = duplicate {
            let message = format!("previous use of '{}' (at line {}) conflicts with this use", sub.name.text, line);
            self.errors.push(Compiled { at: sub.at, pls: 305, message, then: Then::ItemIgnored(sub.at) });
            return;
        } else {
            self.m.frames.last_mut().unwrap().subprograms.push(sub.clone());
        }
        if !sub.forward {
            self.later.push(later);
            self.subprogram_body(sub);
            self.later.pop();
        }
    }

    /// The body of a PROCEDURE or FUNCTION: its parameters become variables of its frame, those
    /// of IN constant (PLS-00363 of an assignment to one); its return type is that of RETURN.
    fn subprogram_body(&mut self, sub: &'a Subprogram) {
        self.m.frames.push(Frame { subprogram: Some(sub.name.text.clone()), ..Frame::default() });
        let return_type = sub.return_type.as_ref().and_then(|t| self.variable_type(t).map(|(ty, _)| ty));
        self.returns.push(match sub.kind {
            SubprogramKind::Procedure => Returns::Procedure,
            SubprogramKind::Function => Returns::Function(return_type.clone()),
        });
        for p in &sub.parameters {
            if p.mode != ParameterMode::In && p.value.is_some() {
                self.errors.push(Compiled { at: p.at, pls: 230, message: "OUT and IN OUT formal parameters may not have default expressions".into(), then: Then::Nothing });
            }
            let Some((data_type, inherited)) = self.variable_type(&p.data_type) else {
                if self.terminated || self.refused.is_some() {
                    break;
                }
                continue;
            };
            let not_null = inherited || data_type.not_null();
            self.m.frames.last_mut().unwrap().variables.push(Variable {
                name: p.name.text.clone(),
                data_type: data_type.clone(),
                value: Value::Null,
                constant: p.mode == ParameterMode::In,
                not_null,
                at: p.name.at,
            });
            if let Some(v) = &p.value {
                if let Some(n) = self.undeclared(v) {
                    self.errors.push(n.compiled(Then::Nothing));
                } else {
                    self.constants(v, Then::Nothing);
                    self.op_types(v, Then::Nothing);
                    if wrong_value(self.m, v, &data_type) {
                        self.errors.push(Compiled { at: v.at, pls: 382, message: "expression is of wrong type".into(), then: Then::Nothing });
                    }
                }
            }
        }
        self.declarations_and_body(&sub.declarations, &sub.body, &sub.handlers, None);
        self.returns.pop();
        self.m.frames.pop();
    }

    /// An explicit cursor declaration (LR 23, ch. 14, "Explicit Cursor Declaration and
    /// Definition"): its parameters are in scope in its query, which is resolved here as a query
    /// of static SQL.
    fn check_cursor(&mut self, name: &Name, params: &'a [CursorParam], query: &'a SqlStatement, at: Pos) {
        let mut param_types = Vec::new();
        for p in params {
            let t = match cursor_parameter_type(&p.data_type) {
                Ok(t) => t,
                Err(Stop::Refused(why)) => {
                    self.refuse(why);
                    return;
                }
                Err(Stop::Compiled(c)) => {
                    self.errors.push(c);
                    return;
                }
                Err(_) => {
                    self.refuse(format!("the type of the parameter {} of the cursor {} (line {}, column {})", p.name.text, name.text, p.name.at.line, p.name.at.column));
                    return;
                }
            };
            param_types.push(t);
        }
        for (p, t) in params.iter().zip(&param_types) {
            if let Some(d) = &p.default {
                if !self.operand(d, at) {
                    continue;
                }
                if unassignable(self.m, d, t) {
                    self.errors.push(Compiled { at: d.at, pls: 382, message: "expression is of wrong type".into(), then: Then::StatementIgnored(at) });
                }
            }
        }
        let variables: Vec<Variable> = params
            .iter()
            .zip(&param_types)
            .map(|(p, t)| Variable { name: p.name.text.clone(), data_type: t.clone(), value: Value::Null, constant: true, not_null: false, at: p.name.at })
            .collect();
        self.m.frames.push(Frame { variables, ..Frame::default() });
        let start = query.tokens.first().map_or(at, |t| t.at);
        let _ = self.check_query(query, at, start);
        self.m.frames.pop();
        self.m.frames.last_mut().unwrap().cursors.push(CursorDecl {
            name: name.text.clone(),
            at,
            params: params.to_vec(),
            param_types,
            with_rowid: query_is_for_update(query),
            state: CursorState::default(),
        });
    }

    /// The type of a target of INTO: a variable, a bind variable, or a part of one.
    fn into_type(&self, t: &Expr) -> Option<Type> {
        match &t.kind {
            ExprKind::Bind(b) => Some(self.m.variable(self.m.bind(b)).data_type.clone()),
            ExprKind::Name(n) if !self.m.is_part(t) => self.m.find(n).map(|p| self.m.variable(p).data_type.clone()),
            _ => match self.m.designate(t) {
                Some(composite::Designated::Path(p)) => Some(p.data_type().clone()),
                _ => None,
            },
        }
    }

    /// Checks the targets of INTO or RETURNING INTO which are not those of a SELECT INTO: each
    /// must be a variable or a part of one which can be assigned, of a number, a text, a date, or
    /// (with `records`) a record.
    fn check_targets(&mut self, targets: &[Expr], statement: Pos, ignored: &Then, records: bool) -> bool {
        let mut ok = true;
        for t in targets {
            match &t.kind {
                ExprKind::Bind(_) => {}
                ExprKind::Name(n) if !self.m.is_part(t) => {
                    let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                    let (pls, message) = match self.m.find(n) {
                        None => (201, format!("identifier '{}' must be declared", n[0].text)),
                        Some(p) if self.m.variable(p).constant => (403, format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement")),
                        Some(p) => {
                            let ty = &self.m.variable(p).data_type;
                            if records && matches!(ty, Type::Record(_)) {
                                continue;
                            }
                            if !matches!(ty.family(), Family::Number | Family::Text | Family::Datetime | Family::YearMonth | Family::DaySecond) {
                                self.refuse(format!("INTO a variable of this type (line {}, column {})", t.at.line, t.at.column));
                            }
                            continue;
                        }
                    };
                    self.errors.push(Compiled { at: t.at, pls, message, then: Then::Nothing });
                    self.errors.push(Compiled { at: t.at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
                    ok = false;
                }
                _ => match self.m.designate(t) {
                    Some(composite::Designated::Path(p)) => {
                        if p.is_constant() {
                            let shown = target_text(t);
                            self.errors.push(Compiled { at: t.at, pls: 403, message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"), then: Then::Nothing });
                            self.errors.push(Compiled { at: t.at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
                            ok = false;
                        } else if records && matches!(p.data_type(), Type::Record(_)) {
                        } else if !matches!(p.data_type().family(), Family::Number | Family::Text | Family::Datetime | Family::YearMonth | Family::DaySecond) {
                            self.refuse(format!("INTO a variable of this type (line {}, column {})", t.at.line, t.at.column));
                        }
                    }
                    _ => self.refuse(format!("this target of INTO (line {}, column {})", t.at.line, t.at.column)),
                },
            }
        }
        let _ = statement;
        ok
    }

    /// The types of the columns of an explicit cursor against the elements or fields of FETCH ...
    /// BULK COLLECT INTO (measured on Oracle Database Free 23.26.4): a pair which does not go is
    /// PLS-00386 at the first target which has one, with SQL Statement ignored at FETCH
    /// ([`fetch_bulk_fits`]); a pair which was not measured is refused.
    fn check_fetch_bulk_types(&mut self, targets: &[Expr], types: &[Option<Type>], columns: &[i32], ignored: &Then) {
        let mut column = 0usize;
        for (t, ty) in targets.iter().zip(types) {
            let Some(Type::Collection(c)) = ty else { return };
            let wanted: Vec<Type> = match &c.element {
                Type::Record(r) => r.fields.iter().map(|f| f.data_type.clone()).collect(),
                e => vec![e.clone()],
            };
            for w in &wanted {
                let Some(&code) = columns.get(column) else { return };
                column += 1;
                match fetch_bulk_fits(code, w) {
                    Some(true) => {}
                    Some(false) => {
                        let message = format!("type mismatch found at '{}' between FETCH cursor and INTO variables", target_text(t));
                        self.errors.push(Compiled { at: t.at, pls: 386, message, then: ignored.clone() });
                        return;
                    }
                    None => {
                        self.refuse(format!("FETCH BULK COLLECT of a column of the type {code} of DBMS_SQL into this type, which was not measured (line {}, column {})", t.at.line, t.at.column));
                        return;
                    }
                }
            }
        }
    }

    /// Checks a target of FETCH ... BULK COLLECT INTO (LR 23, ch. 13, "BULK COLLECT Clause"): a
    /// collection of numbers or texts, not an associative array by VARCHAR2 (measured on Oracle
    /// Database Free 23.26.4: PLS-00497 for a scalar target, PLS-00657 for VARCHAR2 keys).
    fn check_fetch_bulk_target(&mut self, t: &Expr) {
        if let (ExprKind::Name(n), false) = (&t.kind, self.m.is_part(t)) {
            let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
            match self.m.find(n) {
                None => {
                    self.errors.push(Compiled { at: t.at, pls: 201, message: format!("identifier '{}' must be declared", n[0].text), then: Then::Nothing });
                    return;
                }
                Some(p) if self.m.variable(p).constant => {
                    self.errors.push(Compiled { at: t.at, pls: 403, message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"), then: Then::Nothing });
                    return;
                }
                _ => {}
            }
        }
        let Some(ty) = composite::type_of(self.m, t) else {
            self.refuse(format!("this target of FETCH BULK COLLECT (line {}, column {})", t.at.line, t.at.column));
            return;
        };
        match ty {
            Type::Collection(c) => {
                if matches!(c.kind, CollectionKind::Associative { by_text: Some(_) }) {
                    self.errors.push(Compiled {
                        at: t.at,
                        pls: 657,
                        message: "Implementation restriction: bulk SQL with associative arrays with VARCHAR2 key is not supported.".into(),
                        then: Then::Nothing,
                    });
                } else {
                    let fits = match &c.element {
                        Type::Record(r) => r.fields.iter().all(|f| bulk_scalar(&f.data_type)),
                        e => bulk_scalar(e),
                    };
                    if !fits {
                        self.refuse(format!("BULK COLLECT into a collection of elements other than numbers, texts, dates and BOOLEAN, or records of them (line {}, column {})", t.at.line, t.at.column));
                    }
                }
            }
            _ => {
                self.errors.push(Compiled {
                    at: t.at,
                    pls: 497,
                    message: "cannot mix between single row and multi-row (BULK) in INTO list".into(),
                    then: Then::Nothing,
                });
            }
        }
    }

    /// Checks the actual parameters of OPEN of an explicit cursor (LR 23, "OPEN Statement"): the
    /// count, the names of named parameters, the defaults, and the types.
    fn check_cursor_args(&mut self, cursor_name: &Name, params: &[CursorParam], param_types: &[Type], arguments: &[Expr], s: &Statement) -> bool {
        let ignored = Then::SqlIgnored(s.at);
        let message = format!("wrong number or types of arguments in call to '{}'", cursor_name.text.to_uppercase());
        let mut bound = vec![false; params.len()];
        for (i, arg) in arguments.iter().enumerate() {
            let (expr, k) = match &arg.kind {
                ExprKind::Association { choice: Some(choice), value } => {
                    let ExprKind::Name(n) = &choice.kind else {
                        self.refuse(format!("a named argument of OPEN (line {}, column {})", arg.at.line, arg.at.column));
                        return false;
                    };
                    let Some(k) = params.iter().position(|p| p.name.text == n[0].text) else {
                        self.errors.push(Compiled { at: cursor_name.at, pls: 306, message, then: ignored });
                        return false;
                    };
                    (value.as_ref(), k)
                }
                _ => {
                    if i >= params.len() {
                        self.errors.push(Compiled { at: cursor_name.at, pls: 306, message, then: ignored });
                        return false;
                    }
                    (arg, i)
                }
            };
            if !self.operand(expr, s.at) {
                return false;
            }
            if unassignable(self.m, expr, &param_types[k]) {
                self.errors.push(Compiled { at: cursor_name.at, pls: 306, message, then: ignored });
                return false;
            }
            bound[k] = true;
        }
        for (k, p) in params.iter().enumerate() {
            if !bound[k] && p.default.is_none() {
                self.errors.push(Compiled { at: s.at, pls: 306, message, then: ignored });
                return false;
            }
        }
        true
    }

    /// Checks a bind argument of USING: its expression, and for OUT and IN OUT that it is a
    /// variable or a part of one which can be assigned.
    fn check_using(&mut self, using: &[UsingArg], statement: Pos) {
        for a in using {
            self.operand(&a.expr, statement);
            let variable = match &a.expr.kind {
                ExprKind::Name(_) | ExprKind::Bind(_) | ExprKind::Component { .. } | ExprKind::Element { .. } => true,
                // An element of a collection, `V(1)`, which reads as a call.
                ExprKind::Call { name, arguments } => self.m.designate_call(name, arguments).is_some(),
                _ => false,
            };
            if a.mode != ParamMode::In && !variable {
                self.refuse(format!("a bind argument of USING which is not a variable (line {}, column {})", a.expr.at.line, a.expr.at.column));
            }
            // The manual returns the value (PL/SQL Language Reference 23, EXECUTE IMMEDIATE Statement); Oracle Database Free 23.26.4 has it in
            // the block, and gives the program the old one until the block has given the variable a value elsewhere (docs/evidence/plsql.md, UPL005).
            if a.mode == ParamMode::InOut && matches!(a.expr.kind, ExprKind::Bind(_)) {
                match &self.m.options.using_in_out {
                    UsingInOut::Refused(why) => {
                        let why = format!("line {}, column {}: {why}", a.expr.at.line, a.expr.at.column);
                        self.refuse(why);
                    }
                    UsingInOut::Old | UsingInOut::New => self.m.session.using_in_out_taken = true,
                }
            }
        }
    }

    /// EXCEPTION_INIT (LR 23, ch. 14, "EXCEPTION_INIT Pragma"): of an exception of the same
    /// declarative part, declared before it; its code 100 or a negative integer greater than
    /// -1000000, but not -1403. What Oracle tells otherwise was measured:
    /// - an exception not declared before it in this block: PLS-00109 at its name;
    /// - a variable: PLS-00704 where the variable is declared, and the compilation ends;
    /// - another code: PLS-00701 where the exception is declared (-1403, 0, 5).
    ///
    /// A code of -1000000 or less, which Oracle takes (measured), and which the manual excludes,
    /// is refused, and so is an exception of an enclosing block, which was not measured.
    fn exception_init(&mut self, name: &Name, code: &Size) {
        let frame = self.m.frames.last().unwrap();
        let Some(e) = frame.exceptions.iter().rev().find(|e| e.name == name.text).cloned() else {
            if let Some(v) = frame.variables.iter().rev().find(|v| v.name == name.text) {
                let at = v.at;
                self.errors.push(Compiled { at, pls: 704, message: format!("'{}' must be declared as an exception", name.text), then: Then::Terminated });
                self.terminated = true;
                return;
            }
            if self.m.named(std::slice::from_ref(name)).is_some_and(|n| matches!(n, Named::Exception { user: Some(_), .. })) {
                self.refuse(format!("EXCEPTION_INIT of the exception {} of an enclosing block (line {}, column {}), which was not measured", name.text, name.at.line, name.at.column));
                return;
            }
            self.errors.push(Compiled { at: name.at, pls: 109, message: format!("unknown exception name '{}' in PRAGMA EXCEPTION_INIT", name.text), then: Then::Nothing });
            return;
        };
        let Ok(n) = code.text.parse::<i64>() else {
            self.refuse(format!("the error code {} of EXCEPTION_INIT, which is no integer", code.text));
            return;
        };
        if n <= -1_000_000 {
            self.refuse(format!("the error code {n} of EXCEPTION_INIT, which the PL/SQL Language Reference 23 (14-76) does not allow and Oracle Database Free 23.26.4 takes"));
            return;
        }
        if n != 100 && (n >= 0 || n == -1403) {
            self.errors.push(Compiled { at: e.at, pls: 701, message: format!("illegal ORACLE error number {n} for PRAGMA EXCEPTION_INIT"), then: Then::Nothing });
            return;
        }
        let frame = self.m.frames.last_mut().unwrap();
        if let Some(x) = frame.exceptions.iter_mut().rev().find(|x| x.name == name.text) {
            x.code = Some(n as i32);
        }
    }

    /// The handlers of a block (LR 23, ch. 14, "Exception Handler"), with the errors which Oracle
    /// tells at the WHEN of a handler (measured): OTHERS with other exceptions (PLS-00369), OTHERS
    /// not last (PLS-00370), an exception which an earlier handler has (PLS-00483). An exception
    /// which is not declared is PLS-00201 at its name, and a variable PLS-00485 where it is
    /// declared (measured). The first of these errors ends the compilation in the outermost block;
    /// in a block which is a statement it is "Statement ignored" where the block begins, and the
    /// compilation goes on (measured). Their statements may not go by GOTO to the body of the
    /// block (measured: PLS-00375).
    fn exception_handlers(&mut self, body: &'a [Statement], handlers: &'a [Handler], statement: Option<Pos>) {
        let mut seen: Vec<String> = Vec::new();
        for (i, h) in handlers.iter().enumerate() {
            if self.terminated {
                return;
            }
            let end = |c: &mut Self, at: Pos, pls: u32, message: String| {
                c.errors.push(Compiled { at, pls, message, then: statement.map_or(Then::Terminated, Then::StatementIgnored) });
                c.terminated = statement.is_none();
            };
            if h.others && !h.choices.is_empty() {
                return end(self, h.at, 369, "no choices may appear with choice OTHERS in an exception handler".into());
            }
            if h.others && i + 1 != handlers.len() {
                return end(self, h.at, 370, "OTHERS handler must be last among the exception handlers of a block".into());
            }
            let mut mine: Vec<String> = Vec::new();
            for choice in &h.choices {
                let shown = choice.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                match self.m.named(choice) {
                    None => return end(self, choice[0].at, 201, format!("identifier '{}' must be declared", choice[0].text)),
                    Some(Named::Variable(p)) => {
                        let at = self.m.variable(p).at;
                        return end(self, at, 485, format!("in exception handler, '{shown}' must be an exception name"));
                    }
                    Some(Named::Exception { .. }) => {
                        if seen.contains(&shown) {
                            return end(self, h.at, 483, format!("exception '{shown}' may appear in at most one exception handler in this block"));
                        }
                        mine.push(shown);
                    }
                }
            }
            seen.extend(mine);
            self.in_handler += 1;
            self.sequences.push(Seq::BodyOfHandler(body));
            self.sequence(&h.body.statements);
            self.sequences.pop();
            self.in_handler -= 1;
        }
    }

    /// Numeric literals of 1.0 x 10^126 or more: PLS-00569, "numeric overflow or underflow",
    /// at compile time (measured: `X := 1e126`, `-1e126`, and in a declaration). Constant
    /// arithmetic is not worked out at compile time (measured: `1e125 * 1e125` compiles, and
    /// its overflow is ORA-06502 of `**` or ORA-01426 by the manual when it runs).
    fn constants(&mut self, e: &Expr, then: Then) {
        match &e.kind {
            // Of BINARY_FLOAT and BINARY_DOUBLE: too large for the type, or too small to be
            // other than zero (measured: 1e39f, 1e-46f, 1e309d, 1e-324d).
            ExprKind::Number(n) if binary::is_literal(n) => {
                if binary::literal(n).is_none() {
                    self.errors.push(Compiled { at: e.at, pls: 569, message: "numeric overflow or underflow".into(), then: then.clone() });
                }
            }
            ExprKind::Number(n) => {
                if Number::parse(n).is_some_and(|v| v.literal_out_of_range()) {
                    self.errors.push(Compiled { at: e.at, pls: 569, message: "numeric overflow or underflow".into(), then: then.clone() });
                }
            }
            ExprKind::Unary(_, v) => self.constants(v, then),
            ExprKind::Cast { value, .. } => self.constants(value, then),
            ExprKind::Binary { left: a, right: b, .. } => {
                self.constants(a, then.clone());
                self.constants(b, then);
            }
            ExprKind::Case { selector, whens, otherwise } => {
                if let Some(x) = selector {
                    self.constants(x, then.clone());
                }
                for (w, r) in whens {
                    self.constants(w, then.clone());
                    self.constants(r, then.clone());
                }
                if let Some(x) = otherwise {
                    self.constants(x, then);
                }
            }
            ExprKind::Call { arguments, .. } => {
                for a in arguments {
                    self.constants(a, then.clone());
                }
            }
            ExprKind::Association { value, .. } => self.constants(value, then),
            ExprKind::IsNull { value, .. } | ExprKind::IsNan { value, .. } | ExprKind::IsInfinite { value, .. } => self.constants(value, then),
            ExprKind::Between { value, low, high, .. } => {
                self.constants(value, then.clone());
                self.constants(low, then.clone());
                self.constants(high, then);
            }
            ExprKind::Like { value, pattern, escape, .. } => {
                self.constants(value, then.clone());
                self.constants(pattern, then.clone());
                if let Some(x) = escape {
                    self.constants(x, then);
                }
            }
            ExprKind::In { value, list, .. } => {
                self.constants(value, then.clone());
                for x in list {
                    self.constants(x, then.clone());
                }
            }
            _ => {}
        }
    }

    /// The types in IN, BETWEEN or a CASE of a value and others, where one is a CLOB or a BOOLEAN. A CLOB fits only a text, a CLOB and
    /// an NCLOB, not a RAW or a ROWID, which `=` takes, and a BOOLEAN only a BOOLEAN; another type is `error` where the value begins,
    /// whose text the message names (measured of each type on either side). Oracle converts a NUMBER or a text beside a BOOLEAN as the
    /// value (measured: TRUE IN (1) is TRUE), which is refused, but not a variable of PLS_INTEGER or BINARY_DOUBLE (measured).
    fn mismatch_beside(&mut self, value: &Expr, others: &[&Expr], then: &Then, error: impl Fn(&str) -> (u32, String)) {
        let clob = |f: Family| matches!(f, Family::Lob(LobType::Clob | LobType::Nclob));
        let hex = |x: &Expr| matches!(match_type_of_expr(self.m, x), MatchType::Raw | MatchType::Rowid);
        let binary = |x: &Expr| matches!(&x.kind, ExprKind::Name(n) if self.m.find(n).is_some()) && matches!(match_type_of_expr(self.m, x), MatchType::PlsInteger | MatchType::BinaryDouble);
        let Some(f) = family_of(self.m, value) else { return };
        let (mut wrong, mut converted, mut composite) = (false, false, false);
        for x in others {
            let Some(g) = family_of(self.m, x) else { continue };
            if [f, g].iter().any(|h| matches!(h, Family::Composite(_) | Family::Record { .. })) {
                composite |= [f, g].iter().any(|h| clob(*h) || *h == Family::Boolean);
                continue;
            }
            if f == Family::Boolean && matches!(g, Family::Number | Family::Text) && !hex(x) && !binary(x) {
                converted = true;
            } else if f == Family::Boolean || g == Family::Boolean {
                wrong |= f != g;
            } else if clob(f) || clob(g) {
                wrong |= [(f, value), (g, *x)].iter().any(|(h, e)| !clob(*h) && (*h != Family::Text || hex(e)));
            }
        }
        if wrong {
            match argument_show(self.m, value) {
                Some(shown) => {
                    let (pls, message) = error(&shown);
                    self.errors.push(Compiled { at: begins(value), pls, message, then: then.clone() });
                }
                None => self.refuse(format!("the error of IN, BETWEEN or CASE of this value with one of another type (line {}, column {}), whose text was not measured", value.at.line, value.at.column)),
            }
        } else if composite {
            self.refuse(format!("a record or a collection beside a CLOB or a BOOLEAN in IN, BETWEEN and CASE was not measured (line {}, column {})", value.at.line, value.at.column));
        } else if converted {
            self.refuse(format!(
                "a BOOLEAN with a number or a text in IN, BETWEEN and CASE, which Oracle converts (line {}, column {}). Compare it with TRUE or FALSE",
                value.at.line, value.at.column
            ));
        }
    }

    /// The types of the operands of operators, where the compiler knows them: PLS-00306 for
    /// BOOLEAN where a number or text is wanted or the reverse (measured: TRUE = 1, 1 + TRUE).
    /// The NULL literal fits any of them (measured: NULL AND FALSE is FALSE).
    fn op_types(&mut self, e: &Expr, then: Then) {
        // Records and collections, their parts and methods, and their comparisons.
        if self.composite_comparison(e, &then) || self.composite_types(e, &then) {
            return;
        }
        match &e.kind {
            ExprKind::Binary { op, left, right, op_at } => {
                let (lf, rf) = (family_of(self.m, left), family_of(self.m, right));
                let name = match op {
                    Binary::Plus => "+",
                    Binary::Minus => "-",
                    Binary::Times => "*",
                    Binary::Divide => "/",
                    Binary::Power => "**",
                    Binary::Modulo => "MOD",
                    Binary::Concat => "||",
                    Binary::Equal => "=",
                    Binary::NotEqual => "<>",
                    Binary::Less => "<",
                    Binary::Greater => ">",
                    Binary::LessEqual => "<=",
                    Binary::GreaterEqual => ">=",
                    Binary::And => "AND",
                    Binary::Or => "OR",
                };
                self.op_types(left, then.clone());
                self.op_types(right, then.clone());
                // Where Oracle tells it: at the operator of a comparison (measured: TRUE = 1), at
                // the left operand of arithmetic (measured: DATE + DATE, DATE * 2).
                let comparison = matches!(op, Binary::Equal | Binary::NotEqual | Binary::Less | Binary::Greater | Binary::LessEqual | Binary::GreaterEqual);
                // PL/SQL compares a CLOB as a text ("Using CLOB values with comparison operators
                // can create temporary LOB values", LR 19, ch. 3): with a text, a CLOB or an NCLOB;
                // with a RAW, which is its hexadecimal characters, and a ROWID too (measured). With a
                // number, a date, an interval, a BOOLEAN, a BLOB or a cursor it is PLS-00306 (measured).
                let clob_left = matches!(lf, Some(Family::Lob(LobType::Clob | LobType::Nclob)));
                let clob_right = matches!(rf, Some(Family::Lob(LobType::Clob | LobType::Nclob)));
                if comparison && (clob_left || clob_right) {
                    let other = if clob_left { rf } else { lf };
                    if !matches!(other, None | Some(Family::Text | Family::Raw | Family::Lob(LobType::Clob | LobType::Nclob))) {
                        self.errors.push(Compiled { at: *op_at, pls: 306, message: format!("wrong number or types of arguments in call to '{name}'"), then });
                    }
                } else {
                    let (wrong, at) = match op {
                        Binary::And | Binary::Or => (lf.is_some_and(|f| f != Family::Boolean) || rf.is_some_and(|f| f != Family::Boolean), *op_at),
                        Binary::Equal | Binary::NotEqual | Binary::Less | Binary::Greater | Binary::LessEqual | Binary::GreaterEqual => {
                            (matches!((lf, rf), (Some(l), Some(r)) if !comparable(l, r)), *op_at)
                        }
                        // Measured of a CAST to BOOLEAN, and of a BLOB, also one which is NULL: at the left operand.
                        Binary::Concat => (
                            [left, right].iter().any(|x| gives_boolean_cast(x) || casts_to_boolean(x)) || [lf, rf].iter().any(|f| matches!(f, Some(Family::Lob(LobType::Blob | LobType::Bfile)))),
                            e.at,
                        ),
                        _ => (arith_family(*op, lf, rf).is_err(), begins(left)),
                    };
                    // Measured: such a CAST is converted there, + 1 gives a BINARY_DOUBLE, and = compares it with a text.
                    if wrong && !matches!(op, Binary::Concat) && (gives_boolean_cast(left) || gives_boolean_cast(right)) {
                        self.refuse(format!("a CAST to BOOLEAN beside {name}, which Oracle converts to a number or a text (line {}, column {}). Put it into a variable of the number or text first", e.at.line, e.at.column));
                    } else if wrong {
                        self.errors.push(Compiled { at, pls: 306, message: format!("wrong number or types of arguments in call to '{name}'"), then });
                    }
                }
            }
            ExprKind::Unary(op @ (Unary::Not | Unary::Plus | Unary::Minus), v) => {
                let f = family_of(self.m, v);
                let name = match op {
                    Unary::Not => "NOT",
                    Unary::Plus => "+",
                    Unary::Minus => "-",
                };
                let wrong = match op {
                    Unary::Not => f.is_some_and(|f| f != Family::Boolean),
                    // Only a number has a sign (measured: -INTERVAL '1' DAY and - of a CLOB, an NCLOB or a BLOB are PLS-00306).
                    _ => matches!(f, Some(Family::Boolean | Family::Datetime | Family::YearMonth | Family::DaySecond | Family::Lob(_))),
                };
                if wrong {
                    self.errors.push(Compiled { at: e.at, pls: 306, message: format!("wrong number or types of arguments in call to '{name}'"), then: then.clone() });
                }
                self.op_types(v, then);
            }
            ExprKind::IsNull { value, .. } => self.op_types(value, then),
            ExprKind::IsNan { value, .. } | ExprKind::IsInfinite { value, .. } => {
                // Measured: IS NAN and IS INFINITE take a NUMBER, a binary float or a text (the
                // text is converted to a NUMBER: 'NaN' IS NAN is ORA-06502); a DATE or a BOOLEAN
                // is PLS-00306 "wrong number or types of arguments in call to 'IS NAN'".
                let name = if matches!(e.kind, ExprKind::IsNan { .. }) { "IS NAN" } else { "IS INFINITE" };
                if let Some(f) = family_of(self.m, value) {
                    if !matches!(f, Family::Number | Family::Text) {
                        self.errors.push(Compiled { at: e.at, pls: 306, message: format!("wrong number or types of arguments in call to '{name}'"), then: then.clone() });
                    }
                }
                self.op_types(value, then);
            }
            ExprKind::Between { value, low, high, .. } => {
                self.mismatch_beside(value, &[low.as_ref(), high.as_ref()], &then, |_| (392, "Type mismatch in arguments to BETWEEN".into()));
                self.op_types(value, then.clone());
                self.op_types(low, then.clone());
                self.op_types(high, then);
            }
            ExprKind::In { value, list, .. } => {
                let others: Vec<&Expr> = list.iter().collect();
                self.mismatch_beside(value, &others, &then, |v| (383, format!("type mismatch found at '{v}' inside an IN or NOT IN clause")));
                self.op_types(value, then.clone());
                for x in list {
                    self.op_types(x, then.clone());
                }
            }
            ExprKind::Like { value, pattern, escape, .. } => {
                // Measured: LIKE takes every other type as its text.
                let no_text = |x: &Expr| matches!(family_of(self.m, x), Some(Family::Boolean | Family::Cursor | Family::Lob(LobType::Blob | LobType::Bfile)));
                let composite = |x: &Expr| matches!(family_of(self.m, x), Some(Family::Composite(_) | Family::Record { .. }));
                if composite(value) || composite(pattern) {
                    self.refuse(format!("LIKE of a record or a collection was not measured (line {}, column {})", value.at.line, value.at.column));
                } else if no_text(value) || no_text(pattern) {
                    self.errors.push(Compiled { at: begins(value), pls: 306, message: "wrong number or types of arguments in call to 'LIKE'".into(), then: then.clone() });
                }
                self.op_types(value, then.clone());
                self.op_types(pattern, then.clone());
                if let Some(x) = escape {
                    self.op_types(x, then);
                }
            }
            ExprKind::Cast { value, data_type: ty, .. } => {
                // Measured: a CAST which Oracle does not take is PLS-00382 "expression is of
                // wrong type" at the operand (not at CAST), with Statement ignored at the
                // statement: CAST(DATE '2024-01-01' AS NUMBER), CAST('a' AS VARCHAR2).
                let written = ty.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                match cast_to(ty).map(|to| cast_taken(self.m, value, ty, to)) {
                    Some(Some(true)) => {}
                    Some(Some(false)) => {
                        // Measured: at the last name of R.A, and at CAST for CAST(NULL AS BLOB).
                        let at = match &value.kind {
                            ExprKind::Null => e.at,
                            ExprKind::Name(n) if value.parentheses.is_empty() => n[n.len() - 1].at,
                            _ => begins(value),
                        };
                        self.errors.push(Compiled { at, pls: 382, message: "expression is of wrong type".into(), then: then.clone() });
                    }
                    Some(None) => self.refuse(format!("a CAST of this expression to {written}, which was not measured")),
                    None => self.refuse(format!("CAST to {written}")),
                }
                self.op_types(value, then);
            }
            ExprKind::Call { name, arguments } => {
                // SQLCODE has no argument, and SQLERRM one number (measured: SQLCODE(1),
                // SQLERRM(1, 2) and SQLERRM(TRUE) are PLS-00306 at the name).
                let candidates = self.m.callables(name);
                if !candidates.is_empty() {
                    let at = name[0].at;
                    let ignored_at = match &then {
                        Then::StatementIgnored(p) => *p,
                        _ => at,
                    };
                    self.user_call(&candidates, name, arguments, at, Then::StatementIgnored(ignored_at), false, true);
                } else if let Some((f, _)) = sql_function(self.m, name) {
                    let wrong = match f {
                        "SQLCODE" => true,
                        "SQLERRM" => arguments.len() != 1 || family_of(self.m, &arguments[0]) == Some(Family::Boolean),
                        // The niladic functions of time take no argument (measured on Oracle Database
                        // Free 23.26.4: CURRENT_TIMESTAMP(3) is PLS-00306 at its name in PL/SQL).
                        _ => !arguments.is_empty(),
                    };
                    if wrong {
                        self.errors.push(Compiled { at: name[0].at, pls: 306, message: format!("wrong number or types of arguments in call to '{f}'"), then: then.clone() });
                    }
                // A declared variable hides the function of its name, and is not one itself
                // (measured: LENGTH NUMBER, then LENGTH('abc'), PLS-00222 at the name).
                // So is a procedure, which the message names by its last name (measured:
                // DBMS_OUTPUT.PUT_LINE('x') as a value).
                } else if self.m.find(name).is_some() || packages::is_procedure(self.m, name) || dbms_lob::is_procedure(self.m, name) {
                    let shown = &name[name.len() - 1].text;
                    self.errors.push(Compiled { at: e.at, pls: 222, message: format!("no function with name '{shown}' exists in this scope"), then: then.clone() });
                } else if let Some(r) = dbms_lob::named(self.m, name) {
                    match r {
                        dbms_lob::Named::Function(f) => {
                            if let Some((pls, message)) = dbms_lob::wrong_function(self.m, f, arguments) {
                                self.errors.push(Compiled { at: e.at, pls, message, then: then.clone() });
                            }
                        }
                        dbms_lob::Named::Unknown(n) => {
                            self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: then.clone() });
                        }
                        dbms_lob::Named::NotYet(what) => self.refuse(what.into()),
                        _ => {}
                    }
                } else if let Some(f) = functions::sql_only(name) {
                    self.errors.push(Compiled { at: name[0].at, pls: 204, message: format!("function or pseudo-column '{f}' may be used inside a SQL statement only"), then: then.clone() });
                // REVERSE is a SQL function, but the PL/SQL compiler of Oracle Database Free
                // 23.26.4 does not know it (measured: PLS-00201 at REVERSE).
                } else if name.len() == 1 && name[0].text == "REVERSE" {
                    self.errors.push(Compiled { at: name[0].at, pls: 201, message: "identifier 'REVERSE' must be declared".into(), then: then.clone() });
                } else if let Some(r) = packages::random_named(self.m, name) {
                    match r {
                        packages::RandomNamed::Function(f, _) => {
                            if let Some(message) = packages::random_wrong(self.m, f, arguments) {
                                self.errors.push(Compiled { at: e.at, pls: 306, message, then: then.clone() });
                            }
                        }
                        packages::RandomNamed::Unknown(n) => {
                            self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: then.clone() });
                        }
                        _ => {}
                    }
                } else if let Some(named) = utl_raw::named(self.m, name) {
                    match named {
                        utl_raw::Named::Function(f) => match utl_raw::check(self.m, f, arguments) {
                            Some(utl_raw::Wrong::Types(n)) => {
                                let message = format!("wrong number or types of arguments in call to '{}'", utl_raw::name_of(f));
                                // One "Statement ignored" after all of them (measured: BIT_AND(1, 2)).
                                for i in 0..n {
                                    let t = if i + 1 == n { then.clone() } else { Then::Nothing };
                                    self.errors.push(Compiled { at: e.at, pls: 306, message: message.clone(), then: t });
                                }
                            }
                            Some(utl_raw::Wrong::Multiple) => {
                                self.errors.push(Compiled { at: e.at, pls: 703, message: "multiple instances of named argument in list".into(), then: then.clone() });
                            }
                            Some(utl_raw::Wrong::PositionalAfterNamed(i)) => {
                                let message = "a positional parameter association may not follow a named association".into();
                                self.errors.push(Compiled { at: arguments[i].at, pls: 312, message, then: then.clone() });
                            }
                            None => {}
                        },
                        utl_raw::Named::Unknown(n) => {
                            self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then: then.clone() });
                        }
                        utl_raw::Named::Package | utl_raw::Named::Constant(_) => {
                            self.errors.push(Compiled { at: name[0].at, pls: 226, message: "package 'UTL_RAW' used as variable reference".into(), then: then.clone() });
                        }
                        utl_raw::Named::NotYet(what) => self.refuse(what.into()),
                    }
                // USER, UID and SYS_GUID take no argument; SYS_CONTEXT two or three, none BOOLEAN
                // (measured: USER(1), UID('x'), SYS_GUID(1), SYS_CONTEXT('USERENV'),
                // SYS_CONTEXT('USERENV','SID',10,1), SYS_CONTEXT(TRUE,'SID') and
                // SYS_CONTEXT('USERENV','SID',TRUE) are PLS-00306 at the name).
                } else if let Some(f) = session::function_of(self.m, name) {
                    let wrong = match f {
                        session::Function::SysContext => match session::context_args(arguments) {
                            Some((ns, attr, len)) => [Some(ns), Some(attr), len].into_iter().flatten().any(|i| {
                                let value = match &arguments[i].kind {
                                    ExprKind::Association { value, .. } => value.as_ref(),
                                    _ => &arguments[i],
                                };
                                family_of(self.m, value) == Some(Family::Boolean)
                            }),
                            None => true,
                        },
                        _ => !arguments.is_empty(),
                    };
                    if wrong {
                        self.errors.push(Compiled { at: name[0].at, pls: 306, message: format!("wrong number or types of arguments in call to '{}'", f.name()), then: then.clone() });
                    }
                } else if functions::wrong(self.m, name, arguments).is_some() && arguments.iter().any(|a| gives_boolean_cast(a) || name[0].text == "NVL" && casts_to_boolean(a)) {
                    // Measured: UPPER(CAST('yes' AS BOOLEAN)) is TRUE, and NVL takes any of them.
                    self.refuse(format!("a CAST to BOOLEAN as an argument of {}, which Oracle takes (line {}, column {}). Put it into a variable first", name[name.len() - 1].text, e.at.line, e.at.column));
                } else if let Some(message) = functions::wrong(self.m, name, arguments) {
                    self.errors.push(Compiled { at: e.at, pls: 306, message, then: then.clone() });
                } else if functions::is_function(self.m, name) && name.last().is_some_and(|n| n.text == "BITAND") && {
                    let types: Vec<MatchType> = arguments.iter().map(|a| match_type_of_expr(self.m, a)).collect();
                    types.contains(&MatchType::PlsInteger) && types.iter().any(|t| matches!(t, MatchType::BinaryFloat | MatchType::BinaryDouble))
                } {
                    // Measured, for each of the four pairs in either order.
                    self.errors.push(Compiled { at: e.at, pls: 307, message: "too many declarations of 'BITAND' match this call".into(), then: then.clone() });
                } else if name.len() == 2 && self.m.session.stored.has_state(&name[0].text) {
                    self.errors.push(Compiled { at: name[1].at, pls: 302, message: format!("component '{}' must be declared", name[1].text), then: then.clone() });
                } else if name.len() == 1
                    && self.m.find(name).is_none()
                    && !functions::is_function(self.m, name)
                    && !["MOD", "TO_CHAR", "TO_NUMBER", "TO_DATE", "TO_TIMESTAMP"].contains(&name[0].text.as_str())
                    && !is_raise_application_error(name)
                {
                    // A function which is no function of this unit nor of the language
                    // (measured: x := foo(1) is PLS-00201 at foo, and a function declared later
                    // PLS-00313).
                    let later = self.later.iter().rev().any(|l| l.iter().any(|n| *n == name[0].text));
                    if !later && functions::not_done(name) {
                        self.refuse(format!("the function {} (line {}, column {})", name[0].text, e.at.line, e.at.column));
                    } else {
                        let (pls, message) = if later {
                            (313, format!("'{}' not declared in this scope", name[0].text))
                        } else {
                            (201, format!("identifier '{}' must be declared", name[0].text))
                        };
                        self.errors.push(Compiled { at: e.at, pls, message, then: then.clone() });
                    }
                }
                for a in arguments {
                    self.op_types(a, then.clone());
                }
            }
            // Measured: the package alone, as a value, is PLS-00226 at its name.
            ExprKind::Name(n) if self.m.find(n).is_none() && matches!(dbms_lob::named(self.m, n), Some(dbms_lob::Named::Package)) => {
                self.errors.push(Compiled { at: n[0].at, pls: 226, message: "package 'DBMS_LOB' used as variable reference".into(), then });
            }
            ExprKind::Name(n) if functions::bare_empty_lob(self.m, n) => {
                self.refuse(format!("{0} without parentheses (line {1}, column {2}). Write {0}()", n[0].text, e.at.line, e.at.column));
            }
            // A function whose parameters are all default (or none) is its value without
            // parentheses (measured: x := f); with a parameter it needs them, PLS-00306; a
            // procedure is no value, PLS-00222.
            // A session function without parentheses: USER, UID and SYS_GUID are their value;
            // SYS_CONTEXT is PLS-00306 at its name (measured).
            ExprKind::Name(n) if session::function_of(self.m, n).is_some() => {
                if let Some(f) = session::function_of(self.m, n).filter(|f| *f == session::Function::SysContext) {
                    self.errors.push(Compiled { at: n[n.len() - 1].at, pls: 306, message: format!("wrong number or types of arguments in call to '{}'", f.name()), then });
                }
            }
            ExprKind::Name(n) if self.m.find(n).is_none() && self.m.named(n).is_none() && sql_function(self.m, n).is_none() && packages::random_named(self.m, n).is_none() && utl_raw::named(self.m, n).is_none() && !dbms_lob::known(self.m, n) => {
                let candidates = self.m.callables(n);
                if !candidates.is_empty() {
                    self.user_call(&candidates, n, &[], e.at, then.clone(), false, true);
                }
            }
            ExprKind::Case { selector, whens, otherwise } => {
                // A number and a DATE as the two results (measured: PLS-00616 at the first of them, in either order).
                let results: Vec<&Expr> = whens.iter().map(|(_, r)| r).chain(otherwise.as_deref()).collect();
                if let [first, second] = results.as_slice() {
                    let types = (match_type_of_expr(self.m, first), match_type_of_expr(self.m, second));
                    if matches!(types, (n, MatchType::Date) | (MatchType::Date, n) if n.level().is_some()) {
                        match argument_show(self.m, first) {
                            Some(shown) => {
                                let message = format!("type mismatch found at '{shown}' among result expressions in a CASE expression");
                                self.errors.push(Compiled { at: shown_at(self.m, first), pls: 616, message, then: then.clone() });
                            }
                            // No program gets here: `argument_show` has no text only for a CAST to the type of a variable, which the parser does not
                            // take, and for an argument with => after what is no name, which no function takes.
                            None => self.refuse("internal error: a CASE of a number and a DATE whose first result has no text for PLS-00616".into()),
                        }
                        return;
                    }
                }
                if let Some(x) = selector {
                    let others: Vec<&Expr> = whens.iter().map(|(w, _)| w).collect();
                    self.mismatch_beside(x, &others, &then, |v| (615, format!("type mismatch found at '{v}' between CASE operand and WHEN operands")));
                    self.op_types(x, then.clone());
                }
                for (w, r) in whens {
                    if selector.is_none() {
                        let f = family_of(self.m, w);
                        if f.is_some_and(|f| f != Family::Boolean) {
                            self.errors.push(Compiled { at: w.at, pls: 382, message: "expression is of wrong type".into(), then: then.clone() });
                        }
                    }
                    self.op_types(w, then.clone());
                    self.op_types(r, then.clone());
                }
                if let Some(x) = otherwise {
                    self.op_types(x, then);
                }
            }
            ExprKind::SqlBulkException { index, .. } => self.op_types(index, then),
            // Measured: SQL%BOGUS is PLS-00207 at the attribute.
            ExprKind::SqlAttribute(a) if sql_attribute(&a.text).is_none() => {
                let message = format!("identifier '{}', applied to implicit cursor SQL, is not a legal cursor attribute", a.text);
                self.errors.push(Compiled { at: a.at, pls: 207, message, then });
            }
            // Measured: c%BOGUS is PLS-00208 at the attribute; v%ISOPEN of a variable which is
            // not a cursor is PLS-00324 at the variable.
            ExprKind::CursorAttribute { cursor, attribute } => match self.m.find_cursor(cursor) {
                None => {
                    let message = format!("identifier '{}' must be declared", cursor[0].text);
                    self.errors.push(Compiled { at: cursor[0].at, pls: 201, message, then });
                }
                Some(CursorPlace::NotCursor) => {
                    let message = format!("cursor attribute may not be applied to non-cursor '{}'", cursor[0].text);
                    self.errors.push(Compiled { at: cursor[0].at, pls: 324, message, then });
                }
                Some(_) if !["ISOPEN", "FOUND", "NOTFOUND", "ROWCOUNT"].contains(&attribute.text.as_str()) => {
                    let message = format!("identifier '{}' is not a legal cursor attribute", attribute.text);
                    self.errors.push(Compiled { at: attribute.at, pls: 208, message, then });
                }
                Some(_) => {}
            },
            // A name of DBMS_RANDOM without parentheses: VALUE, NORMAL and RANDOM take no
            // arguments; STRING does (measured: PLS-00306 at STRING); SEED and INITIALIZE are
            // procedures (measured: SEED is PLS-00306 at SEED); an unknown one is PLS-00302.
            ExprKind::Name(name) => {
                if let Some(named) = utl_raw::named(self.m, name) {
                    match named {
                        utl_raw::Named::Constant(_) => {}
                        utl_raw::Named::Package => {
                            self.errors.push(Compiled { at: name[0].at, pls: 226, message: "package 'UTL_RAW' used as variable reference".into(), then });
                        }
                        utl_raw::Named::Unknown(n) => {
                            self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then });
                        }
                        utl_raw::Named::Function(_) => {
                            let what = format!("wrong number or types of arguments in call to '{}'", name[name.len() - 1].text);
                            self.errors.push(Compiled { at: name[0].at, pls: 306, message: what, then });
                        }
                        utl_raw::Named::NotYet(what) => self.refuse(what.into()),
                    }
                } else {
                    match packages::random_named(self.m, name) {
                        Some(packages::RandomNamed::Function(packages::RandomFunction::String, _)) => {
                            let message = "wrong number or types of arguments in call to 'STRING'".to_string();
                            self.errors.push(Compiled { at: name[name.len() - 1].at, pls: 306, message, then });
                        }
                        Some(packages::RandomNamed::Procedure(p)) => {
                            let message = format!("wrong number or types of arguments in call to '{}'", p.name());
                            self.errors.push(Compiled { at: name[name.len() - 1].at, pls: 306, message, then });
                        }
                        Some(packages::RandomNamed::Unknown(n)) => {
                            self.errors.push(Compiled { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text), then });
                        }
                        _ => {}
                    }
                }
            },
            // value AT TIME ZONE zone (SQL Language Reference 23, "Datetime Expressions"): of a
            // datetime and a zone which is no BOOLEAN; measured on Oracle Database Free 23.26.4:
            // 1 AT TIME ZONE '+01:00' and ... AT TIME ZONE TRUE are PLS-00306 "wrong number or
            // types of arguments in call to 'SYS_AT_TIME_ZONE'", a text is PLS-00307 "too many
            // declarations of 'SYS_AT_TIME_ZONE' match this call", at the expression; NULL AT TIME
            // ZONE '+01:00' compiles and is NULL.
            ExprKind::AtTimeZone { value, zone } => {
                let (pls, message) = match family_of(self.m, value) {
                    Some(Family::Datetime) | None => (0, String::new()),
                    Some(Family::Text) => (307, "too many declarations of 'SYS_AT_TIME_ZONE' match this call".to_string()),
                    Some(_) => (306, "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'".to_string()),
                };
                let zone_bad = zone.as_deref().is_some_and(|z| family_of(self.m, z) == Some(Family::Boolean));
                let (pls, message) = if pls != 0 {
                    (pls, message)
                } else if zone_bad {
                    (306, "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'".to_string())
                } else {
                    (0, String::new())
                };
                if pls != 0 {
                    self.errors.push(Compiled { at: value.at, pls, message, then: then.clone() });
                }
                self.op_types(value, then.clone());
                if let Some(z) = zone {
                    self.op_types(z, then);
                }
            }
            ExprKind::Extract { field, value } => {
                self.op_types(value, then.clone());
                let name = field.text.to_ascii_uppercase();
                match temporal_kind_of(self.m, value) {
                    Some(kind) if extract_field_available(kind, &name) => {}
                    Some(_) => {
                        self.errors.push(Compiled {
                            at: field.at,
                            pls: 656,
                            message: format!("field '{name}' not available in input argument"),
                            then: Then::Nothing,
                        });
                    }
                    None => {
                        if matches!(value.kind, ExprKind::Null) || family_of(self.m, value).is_none() {
                            self.errors.push(Compiled {
                                at: field.at,
                                pls: 656,
                                message: format!("field '{name}' not available in input argument"),
                                then: Then::Nothing,
                            });
                        } else {
                            self.errors.push(Compiled {
                                at: e.at,
                                pls: 306,
                                message: "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'".into(),
                                then,
                            });
                        }
                    }
                }
            }
            ExprKind::Association { value, .. } => self.op_types(value, then),
            _ => {}
        }
    }

    /// The names of PL/SQL in a statement of SQL which may be bind variables: a variable, or a
    /// label and a variable of its block; not one after a dot, nor before one or a parenthesis.
    /// The type of a candidate of a statement of SQL: that of its field or element, or of the
    /// variable.
    fn candidate_type(&self, c: &Candidate) -> Type {
        if let Some(e) = &c.path {
            if let Some(composite::Designated::Path(p)) = self.m.designate(e) {
                return p.data_type().clone();
            }
        }
        let p = self.m.find(&c.name).expect("it is a candidate");
        self.m.variable(p).data_type.clone()
    }

    fn candidates(&self, q: &SqlStatement) -> Vec<Candidate> {
        let name = |j: usize| -> Option<Name> {
            match &q.tokens.get(j)?.kind {
                Kind::Word(w) | Kind::Quoted(w) => Some(Name { text: w.clone(), at: q.tokens[j].at }),
                _ => None,
            }
        };
        let kind = |j: usize| q.tokens.get(j).map(|t| &t.kind);
        let mut out = Vec::new();
        let mut i = 0;
        while i < q.tokens.len() {
            let in_into = q.into.as_ref().is_some_and(|r| r.contains(&i)) || q.returning.as_ref().is_some_and(|r| r.into.contains(&i)) || q.current_of.as_ref().is_some_and(|c| c.range.contains(&i));
            let after_dot = i > 0 && matches!(kind(i - 1), Some(Kind::Symbol(".")));
            if let (false, false, Some(first)) = (in_into, after_dot, name(i)) {
                match kind(i + 1) {
                    Some(Kind::Symbol(".")) => {
                        if let Some(second) = name(i + 2) {
                            let more = matches!(kind(i + 3), Some(Kind::Symbol("." | "(")));
                            let labeled = self.m.frames.iter().any(|f| f.labels.contains(&first.text));
                            let n = vec![first.clone(), second.clone()];
                            if !more && labeled && self.m.find(&n).is_some() {
                                let binary = self.binary_wrapper(&n);
                                out.push(Candidate { start: i, end: i + 3, name: n, path: None, binary });
                                i += 3;
                                continue;
                            }
                            // A field of a record variable (measured on Oracle Free 23.26.4:
                            // WHERE N = r.N takes the field's value).
                            if !more {
                                if let Some(p) = self.m.find(std::slice::from_ref(&first)) {
                                    if let Type::Record(r) = &self.m.variable(p).data_type {
                                        if r.fields.iter().any(|f| f.name == second.text) {
                                            let base = Expr { kind: ExprKind::Name(vec![first]), at: q.tokens[i].at, parentheses: Vec::new() };
                                            let path = Expr { kind: ExprKind::Component { base: Box::new(base), name: second }, at: q.tokens[i].at, parentheses: Vec::new() };
                                            out.push(Candidate { start: i, end: i + 3, name: n, path: Some(path), binary: None });
                                            i += 3;
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some(Kind::Symbol("(")) => {
                        // An element of a collection variable with an index of PL/SQL.
                        if let Some(close) = closing(&q.tokens, i + 1) {
                            if let Some(p) = self.m.find(std::slice::from_ref(&first)) {
                                if matches!(self.m.variable(p).data_type, Type::Collection(_)) {
                                    if let Some(index) = parse_expression(&q.tokens[i + 2..close], self.m.reserved) {
                                        let base = Expr { kind: ExprKind::Name(vec![first.clone()]), at: q.tokens[i].at, parentheses: Vec::new() };
                                        let path = Expr { kind: ExprKind::Element { base: Box::new(base), arguments: vec![index] }, at: q.tokens[i].at, parentheses: Vec::new() };
                                        out.push(Candidate { start: i, end: close + 1, name: vec![first], path: Some(path), binary: None });
                                        i = close + 1;
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    _ => {
                        if self.m.find(std::slice::from_ref(&first)).is_some() {
                            let n = vec![first];
                            let binary = self.binary_wrapper(&n);
                            out.push(Candidate { start: i, end: i + 1, name: n, path: None, binary });
                        }
                    }
                }
            }
            i += 1;
        }
        out
    }

    /// The function which gives a variable of BINARY_FLOAT or BINARY_DOUBLE its type in a
    /// statement of SQL, to which it goes as its text form: the 9 or 17 digits of the text give
    /// the value back exactly, and NaN and the infinities are read too (measured on Oracle
    /// Database Free 23.26.4: SELECT bd + 1 INTO v FROM DUAL with bd := 0.1d is
    /// 1.1000000000000001E+000, the sum of BINARY_DOUBLE, not of NUMBER).
    fn binary_wrapper(&self, n: &[Name]) -> Option<&'static str> {
        let p = self.m.find(n)?;
        match self.m.variable(p).data_type {
            Type::BinaryFloat { .. } => Some("TO_BINARY_FLOAT"),
            Type::BinaryDouble { .. } => Some("TO_BINARY_DOUBLE"),
            _ => None,
        }
    }

    /// A target of BULK COLLECT INTO: a collection (LR 23, ch. 13, "BULK COLLECT Clause") of
    /// numbers or texts. `Some(true)` for one; `Some(false)` when the message of the compilation
    /// was pushed (an associative array indexed by VARCHAR2 is PLS-00657, measured on Oracle Free
    /// 23.26.4); `None` when refused, with the reason set.
    fn bulk_target(&mut self, q: &SqlStatement, ty: &Type, t: &Expr, ignored: &Then) -> Option<bool> {
        if !matches!(ty, Type::Collection(_)) {
            // Measured on Oracle Database Free 23.26.4: PLS-00497 once at the statement, whichever target is a scalar, or at the one target
            // which is a record, and ORA-03056 at the first target, for a bind variable at the statement.
            let Then::SqlIgnored(statement) = *ignored else { unreachable!("a statement of SQL is ignored as one") };
            let at = match ty {
                Type::Record(_) if q.targets.len() == 1 => Some(t.at),
                ty if matches!(ty.family(), Family::Number | Family::Text | Family::Datetime | Family::Boolean | Family::YearMonth | Family::DaySecond) => Some(statement),
                _ => None,
            };
            if let Some(at) = at {
                if !self.errors.iter().any(|e| e.pls == 497 && e.at == at) {
                    self.errors.push(Compiled { at, pls: 497, message: "cannot mix between single row and multi-row (BULK) in INTO list".into(), then: Then::Nothing });
                    let first = &q.targets[0];
                    let place = if matches!(first.kind, ExprKind::Bind(_)) { statement } else { first.at };
                    self.errors.push(Compiled { at: place, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
                }
                return Some(false);
            }
        }
        let Type::Collection(c) = ty else {
            self.refuse(format!("BULK COLLECT INTO a target which is no collection (line {}, column {})", t.at.line, t.at.column));
            return None;
        };
        if matches!(c.kind, CollectionKind::Associative { by_text: Some(_) }) {
            self.errors.push(Compiled {
                at: t.at,
                pls: 657,
                message: "Implementation restriction: bulk SQL with associative arrays with VARCHAR2 key is not supported.".into(),
                then: Then::Nothing,
            });
            self.errors.push(Compiled { at: t.at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
            return Some(false);
        }
        let fits = match &c.element {
            Type::Record(r) => r.fields.iter().all(|f| bulk_scalar_or_interval(&f.data_type)),
            e => bulk_scalar_or_interval(e),
        };
        if !fits {
            self.refuse(format!("BULK COLLECT into a collection of elements other than numbers, texts, dates, BOOLEAN and INTERVALs, or records of them (line {}, column {})", t.at.line, t.at.column));
            return None;
        }
        Some(true)
    }

    /// A statement of SQL (LR 23, 7.1, "Description of Static SQL"; Appendix B, "PL/SQL Name
    /// Resolution"). The targets of INTO are variables (measured: a constant is PLS-00403, a name
    /// which is not declared PLS-00201, each with ORA-03056 at it). The database parses the rest,
    /// with the names of PL/SQL in it as they are: one which it tells is no column (ORA-00904) is
    /// a bind variable, and the parse is done again; any other error is the error of the
    /// compilation, "PL/SQL: ORA-n" where it is and "PL/SQL: SQL Statement ignored" where the
    /// statement begins, and the compilation goes on (measured). Without a database, which the
    /// answers of the description of the input stand for, a name of PL/SQL in it is a bind
    /// variable of the answers, by its name in their `with`.
    fn sql(&mut self, q: &'a SqlStatement, statement: Pos) {
        let ignored = Then::SqlIgnored(statement);
        // FORALL (LR 23, ch. 13, "FORALL Statement"): the iteration variable may appear in the DML
        // statement only as the index of a collection, `coll(i)`, which is a bind array;
        // elsewhere it is PLS-00430 at it, and a DML statement with none is PLS-00435 at the
        // statement (measured on Oracle Free 23.26.4).
        let mut elements: Vec<ForallElement> = Vec::new();
        if let Some(index) = self.forall_index.clone() {
            let word_at = |j: usize| -> Option<Name> {
                match q.tokens.get(j).map(|t| &t.kind)? {
                    Kind::Word(w) | Kind::Quoted(w) => Some(Name { text: w.clone(), at: q.tokens[j].at }),
                    _ => None,
                }
            };
            let is_sym = |j: usize, s: &str| matches!(q.tokens.get(j).map(|t| &t.kind), Some(Kind::Symbol(x)) if *x == s);
            let mut bad: Option<Pos> = None;
            let mut i = 0;
            while i < q.tokens.len() {
                if let Some(base) = word_at(i) {
                    let after_dot = i > 0 && is_sym(i - 1, ".");
                    if !after_dot && base.text != index.text && is_sym(i + 1, "(") {
                        if let Some(idx) = word_at(i + 2) {
                            if idx.text == index.text && is_sym(i + 3, ")") {
                                let element = self.m.find(std::slice::from_ref(&base)).and_then(|p| match &self.m.variable(p).data_type {
                                    Type::Collection(c) => Some(c.element.clone()),
                                    _ => None,
                                });
                                if let Some(element) = element {
                                    // A field of an element which is a record, `coll(i).f` (measured
                                    // on Oracle Free 23.26.4: INSERT ... VALUES (a(i).n, ...)).
                                    let mut end = i + 4;
                                    let mut fields = Vec::new();
                                    if matches!(element, Type::Record(_)) {
                                        while is_sym(end, ".") {
                                            let Some(f) = word_at(end + 1) else { break };
                                            fields.push(f);
                                            end += 2;
                                        }
                                    }
                                    elements.push(ForallElement { start: i, end, collection: vec![base], index: index.text.clone(), fields });
                                    i = end;
                                    continue;
                                }
                            }
                        }
                    }
                    if !after_dot && base.text == index.text {
                        bad = Some(base.at);
                    }
                }
                i += 1;
            }
            if bad.is_some() || elements.is_empty() {
                if let Some(at) = bad {
                    self.errors.push(Compiled {
                        at,
                        pls: 430,
                        message: format!("FORALL iteration variable {} is not allowed in this context", index.text),
                        then: Then::Nothing,
                    });
                }
                self.errors.push(Compiled {
                    at: q.tokens[0].at,
                    pls: 435,
                    message: "DML statement without BULK In-BIND cannot be used inside FORALL".into(),
                    then: Then::Nothing,
                });
                return;
            }
        }
        let mut targets = true;
        let mut record_target: Option<(Rc<crate::value::RecordType>, Pos)> = None;
        let mut record_count = 0usize;
        for t in &q.targets {
            match &t.kind {
                ExprKind::Bind(b) if q.bulk => {
                    let ty = self.m.variable(self.m.bind(b)).data_type.clone();
                    match self.bulk_target(q, &ty, t, &ignored) {
                        Some(true) => {}
                        Some(false) => targets = false,
                        None => return,
                    }
                }
                ExprKind::Bind(_) => {}
                ExprKind::Name(n) if !self.m.is_part(t) => {
                    let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                    let (pls, message) = match self.m.find(n) {
                        None => (201, format!("identifier '{}' must be declared", n[0].text)),
                        Some(p) if self.m.variable(p).constant => (403, format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement")),
                        Some(p) => {
                            let ty = self.m.variable(p).data_type.clone();
                            if q.bulk {
                                match self.bulk_target(q, &ty, t, &ignored) {
                                    Some(true) => {}
                                    Some(false) => targets = false,
                                    None => return,
                                }
                            } else if let Type::Record(rec) = &ty {
                                record_count += 1;
                                if record_target.is_none() {
                                    record_target = Some((rec.clone(), t.at));
                                }
                            } else if !matches!(ty.family(), Family::Number | Family::Text | Family::Datetime | Family::Boolean | Family::YearMonth | Family::DaySecond) {
                                self.refuse(format!("SELECT INTO a variable of this type (line {}, column {})", t.at.line, t.at.column));
                            }
                            continue;
                        }
                    };
                    self.errors.push(Compiled { at: t.at, pls, message, then: Then::Nothing });
                    self.errors.push(Compiled { at: t.at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
                    targets = false;
                }
                // An element of a collection, as `a(i)` or `:T(i)` of a host table.
                _ => match self.m.designate(t) {
                    Some(composite::Designated::Path(p)) => {
                        if p.is_constant() {
                            let shown = target_text(t);
                            self.errors.push(Compiled { at: t.at, pls: 403, message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"), then: Then::Nothing });
                            self.errors.push(Compiled { at: t.at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
                            targets = false;
                        } else if q.bulk {
                            let ty = p.data_type().clone();
                            match self.bulk_target(q, &ty, t, &ignored) {
                                Some(true) => {}
                                Some(false) => targets = false,
                                None => return,
                            }
                        } else if let Type::Record(rec) = p.data_type() {
                            record_count += 1;
                            if record_target.is_none() {
                                record_target = Some((rec.clone(), t.at));
                            }
                        } else if !matches!(p.data_type().family(), Family::Number | Family::Text | Family::Datetime | Family::Boolean | Family::YearMonth | Family::DaySecond) {
                            self.refuse(format!("SELECT INTO a variable of this type (line {}, column {})", t.at.line, t.at.column));
                        }
                    }
                    _ => self.refuse(format!("SELECT INTO this target (line {}, column {})", t.at.line, t.at.column)),
                },
            }
        }
        if !targets {
            return;
        }
        // BULK COLLECT INTO a collection of records is SELECT INTO a record for each row (LR 23,
        // ch. 13, "BULK COLLECT Clause"): measured on Oracle Database Free 23.26.4, its columns
        // and fields have the ORA-00913 and ORA-00947 of a record at the token after the INTO
        // list, and with another target it is PLS-00494 with ORA-03056 at the collection.
        if q.bulk {
            for t in &q.targets {
                if let Some(rec) = self.m.target_type(t).as_ref().and_then(record_elements) {
                    record_count += 1;
                    if record_target.is_none() {
                        record_target = Some((rec, t.at));
                    }
                }
            }
        }
        if record_count > 0 && q.targets.len() > 1 {
            let at = record_target.as_ref().map(|(_, at)| *at).unwrap_or(statement);
            self.errors.push(Compiled { at: statement, pls: 494, message: "coercion into multiple record targets not supported".into(), then: Then::Nothing });
            self.errors.push(Compiled { at, pls: 0, message: "PL/SQL: ORA-03056: invalid expression in SELECT INTO clause".into(), then: ignored.clone() });
            return;
        }
        let single_record = if record_count == 1 { record_target.as_ref().map(|(r, _)| r.clone()) } else { None };
        // RETURNING ... INTO (LR 23, ch. 14, "RETURNING INTO Clause"): the targets are PL/SQL
        // variables or a record, and the type of each value which the database gives back is
        // theirs (measured: a constant PLS-00403, an undeclared target PLS-00201, each with
        // ORA-03057 at it; the number of targets with ORA-00947 or ORA-00913 at the semicolon).
        let kinds = if q.returning.is_some() {
            match self.returning_check(q, &ignored) {
                Some(k) => k,
                None => return,
            }
        } else {
            Vec::new()
        };
        if !self.check_current_of(q, &ignored) {
            return;
        }
        let candidates: Vec<Candidate> = self
            .candidates(q)
            .into_iter()
            .filter(|c| !elements.iter().any(|e| c.start >= e.start && c.start < e.end))
            .collect();
        let mut as_binds: Vec<Candidate> = Vec::new();
        let mut columns_found: Vec<i32> = Vec::new();
        // COMMIT, ROLLBACK and SAVEPOINT have nothing to parse. LOCK TABLE and SET TRANSACTION
        // are parsed, which DBMS_SQL does without error (measured on Oracle Free 23.26.4).
        let parsed = matches!(
            q.kind,
            SqlKind::Select | SqlKind::Insert | SqlKind::Update | SqlKind::Delete | SqlKind::Merge | SqlKind::LockTable | SqlKind::SetTransaction
        );
        // Each round but the last makes one more of the candidates a bind variable, so there are at most as many rounds and one.
        loop {
            if !parsed {
                break;
            }
            let (text, offsets, _) = sql_text(q, &as_binds, true, self.m.reserved, &elements);
            let answer = self.m.sql.borrow_mut().parse(&text);
            match answer {
                Err(Failed::Refused(why)) => {
                    // Without a database (NoSql or the answers of the description of the input),
                    // the names of PL/SQL in the statement are the bind variables of the answers.
                    if why.starts_with("not supported without a database") {
                        for c in &candidates {
                            if !as_binds.iter().any(|b| b.start == c.start) {
                                as_binds.push(c.clone());
                            }
                        }
                        break;
                    }
                    if let Some(c) = candidates.first() {
                        let shown = c.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                        self.refuse(format!(
                            "the name {shown} of PL/SQL in a statement of SQL (line {}, column {}) without a database, as only the database tells whether it is a column (LR 23, Appendix B)",
                            c.name[0].at.line, c.name[0].at.column
                        ));
                        return;
                    }
                    break;
                }
                Err(Failed::Database { message, .. }) => {
                    self.refuse(format!("a statement of SQL which the database could not parse: {message}"));
                    return;
                }
                Ok(Checked::Statement { columns }) => {
                    columns_found = columns.clone();
                    if q.kind == SqlKind::Select {
                        let expected = single_record.as_ref().map_or(q.targets.len(), |r| r.fields.len());
                        if columns.len() != expected {
                            // Measured on Oracle Free 23.26.4: ORA-00947 (not enough values) when
                            // there are more columns than targets, ORA-00913 (too many values)
                            // when fewer, at the token after the targets (FROM, WHERE or the
                            // semicolon), with SQL Statement ignored at the statement.
                            let what = if columns.len() > expected {
                                "PL/SQL: ORA-00947: not enough values"
                            } else {
                                "PL/SQL: ORA-00913: too many values"
                            };
                            let at = q.into.as_ref().and_then(|r| q.tokens.get(r.end)).map_or(q.end, |t| t.at);
                            self.errors.push(Compiled { at, pls: 0, message: what.into(), then: ignored.clone() });
                            return;
                        }
                        // The type codes are those of DBMS_SQL.DESCRIBE_COLUMNS: 1 VARCHAR2, 2 NUMBER,
                        // 96 CHAR, 12 DATE, 180 TIMESTAMP, 23 RAW, 11 ROWID and 252 BOOLEAN
                        // (measured on Oracle Free 23.26.4: BOOLEAN 252, DATE 12, TIMESTAMP 180).
                        if let Some(rec) = &single_record {
                            for (i, c) in columns.iter().enumerate() {
                                let ty = &rec.fields[i].data_type;
                                // A number or a text into a BOOLEAN field Oracle converts (measured:
                                // 0 is FALSE, others TRUE; 'yes', 'on', 'Y' and '1' are TRUE), which
                                // is not done here.
                                let ok = match c {
                                    1 | 96 => !matches!(ty, Type::Boolean),
                                    // A NUMBER into a ROWID is ORA-00932 (measured).
                                    2 => !matches!(ty, Type::Boolean | Type::Rowid),
                                    // DATE and TIMESTAMP into a text, a DATE or a TIMESTAMP; RAW into
                                    // a text or a RAW and ROWID into a text or a ROWID, not into the
                                    // other (measured: ORA-00932 for a ROWID column into a RAW field
                                    // and a RAW column into a ROWID field).
                                    12 | 180 => matches!(ty, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } | Type::Date | Type::Timestamp { .. }),
                                    // TIMESTAMP WITH TIME ZONE and WITH LOCAL TIME ZONE, whose text in the row tells the value or is refused there (`column_value`).
                                    181 | 231 => {
                                        matches!(ty, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. })
                                            || matches!(ty.family(), Family::Datetime)
                                    }
                                    182 => matches!(ty.family(), Family::Text | Family::YearMonth),
                                    183 => matches!(ty.family(), Family::Text | Family::DaySecond),
                                    252 => matches!(ty, Type::Boolean),
                                    23 => matches!(ty, Type::Raw { .. } | Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }),
                                    11 => matches!(ty, Type::Rowid | Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }),
                                    208 => matches!(ty.family(), Family::Text),
                                    // A CLOB or NCLOB into a text (measured: a CLOB into a VARCHAR2
                                    // or a CHAR, an NCLOB into an NVARCHAR2; a CLOB into a RAW is
                                    // ORA-00932).
                                    112 => matches!(ty.family(), Family::Text) && !matches!(ty, Type::Raw { .. }),
                                    113 => false,
                                    // BINARY_FLOAT and BINARY_DOUBLE come as their text forms
                                    // (`binary::from_column`).
                                    100 | 101 => matches!(ty.family(), Family::Number | Family::Text),
                                    _ => false,
                                };
                                if !ok {
                                    if sql_described_mismatch(*c, ty) {
                                        if let (Some(at), Some(from), Some(to)) = (select_item_at(q, i), ora_code_type_name(*c), ora_expected_type_name(ty)) {
                                            self.errors.push(Compiled { at, pls: 0, message: format!("PL/SQL: ORA-00932: expression is of data type {from}, which is incompatible with expected data type {to}"), then: ignored.clone() });
                                            return;
                                        }
                                    }
                                    self.refuse(format!("SELECT INTO a record of {} (line {}, column {})", column_kind(*c), statement.line, statement.column));
                                    return;
                                }
                            }
                        } else {
                            for (i, (c, t)) in columns.iter().zip(&q.targets).enumerate() {
                                let ty = match self.m.target_type(t) {
                                    Some(Type::Collection(coll)) if q.bulk => coll.element.clone(),
                                    Some(ty) => ty,
                                    None => Type::Boolean,
                                };
                                let ok = match c {
                                    1 | 96 => true,
                                    // A NUMBER into a ROWID is ORA-00932 (measured: `SELECT 1 INTO R`).
                                    2 => !matches!(ty, Type::Rowid),
                                    12 | 180 => matches!(ty, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. } | Type::Date | Type::Timestamp { .. }),
                                    // TIMESTAMP WITH TIME ZONE and WITH LOCAL TIME ZONE, whose text in the row tells the value or is refused there (`column_value`).
                                    181 | 231 => {
                                        matches!(ty, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. })
                                            || matches!(ty.family(), Family::Datetime)
                                    }
                                    182 => matches!(ty.family(), Family::Text | Family::YearMonth),
                                    183 => matches!(ty.family(), Family::Text | Family::DaySecond),
                                    252 => matches!(ty, Type::Boolean),
                                    23 => matches!(ty, Type::Raw { .. } | Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }),
                                    11 => matches!(ty, Type::Rowid | Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }),
                                    208 => matches!(ty.family(), Family::Text),
                                    // A CLOB or NCLOB into a text (measured: a CLOB into a VARCHAR2
                                    // or a CHAR, an NCLOB into an NVARCHAR2; a CLOB into a RAW is
                                    // ORA-00932).
                                    112 => matches!(ty.family(), Family::Text) && !matches!(ty, Type::Raw { .. }),
                                    113 => false,
                                    100 | 101 => !q.bulk && matches!(ty.family(), Family::Number | Family::Text),
                                    _ => false,
                                };
                                if !ok {
                                    if sql_described_mismatch(*c, &ty) {
                                        if let (Some(at), Some(from), Some(to)) = (select_item_at(q, i), ora_code_type_name(*c), ora_expected_type_name(&ty)) {
                                            self.errors.push(Compiled { at, pls: 0, message: format!("PL/SQL: ORA-00932: expression is of data type {from}, which is incompatible with expected data type {to}"), then: ignored.clone() });
                                            return;
                                        }
                                    }
                                    self.refuse(format!("SELECT INTO of {} into this target (line {}, column {})", column_kind(*c), t.at.line, t.at.column));
                                    return;
                                }
                            }
                        }
                    }
                    break;
                }
                Ok(Checked::Error { code, message, offset }) => {
                    let at = offsets.iter().enumerate().filter(|(_, o)| o.is_some_and(|o| o <= offset)).map(|(i, _)| i).last().unwrap_or(0);
                    // A name of PL/SQL which is no column: ORA-00904, or ORA-00984 where no column
                    // may be, as in VALUES (measured).
                    if (code == 904 || code == 984) && !as_binds.iter().any(|b| b.start == at) {
                        if let Some(c) = candidates.iter().find(|c| c.start == at) {
                            as_binds.push(c.clone());
                            continue;
                        }
                    }
                    match map_sql_compile_error(q, text.len(), &offsets, code, &message, offset, self.source.as_deref()) {
                        SqlCompile::Compile { at, message } => {
                            self.errors.push(Compiled { at, pls: 0, message: format!("PL/SQL: {message}"), then: ignored });
                            return;
                        }
                        SqlCompile::Defer => break,
                        SqlCompile::Refuse => {
                            self.refuse(format!(
                                "ORA-{code:05} of a statement of SQL when the block is compiled (line {}, column {}), which Oracle Database Free 23.26.4 tells at another place and with another message than DBMS_SQL (measured), and which no page explains",
                                statement.line, statement.column
                            ));
                            return;
                        }
                    }
                }
            }
        }
        // A whole record or an associative array in the statement is PLS-00382, a nested table
        // or a varray of the block PLS-00642, at its name, with no "SQL Statement ignored", and
        // the compilation goes on (measured on Oracle Free 23.26.4; a field and an element are
        // values, LR 23, ch. 7, "Description of Static SQL").
        let mut sorted: Vec<&Candidate> = as_binds.iter().collect();
        sorted.sort_by_key(|c| c.start);
        let mut wrong = false;
        for c in sorted {
            let ty = self.candidate_type(c);
            let at = c.name[0].at;
            match &ty {
                Type::Record(_) | Type::Collection(_) => {
                    let local = matches!(&ty, Type::Collection(coll) if !matches!(coll.kind, CollectionKind::Associative { .. }));
                    let (pls, message) = if local { (642, "local collection types not allowed in SQL statements") } else { (382, "expression is of wrong type") };
                    self.errors.push(Compiled { at, pls, message: message.into(), then: Then::Nothing });
                    wrong = true;
                }
                _ if matches!(ty.family(), Family::Number | Family::Text | Family::Datetime | Family::Boolean | Family::YearMonth | Family::DaySecond) => {}
                _ => {
                    self.refuse(format!("a variable of this type in a statement of SQL (line {}, column {})", at.line, at.column));
                    return;
                }
            }
        }
        if wrong {
            return;
        }
        let (text, _, slots) = sql_text(q, &as_binds, true, self.m.reserved, &elements);
        let (written, _, _) = sql_text(q, &[], false, self.m.reserved, &[]);
        self.m.resolved.insert((self.m.sql_scope, statement), Resolved { text, written, slots, columns: columns_found, kinds });
    }

    /// Checks a cursor FOR loop (LR 23, ch. 14, "Cursor FOR LOOP Statement"): the query is
    /// resolved and described, and its implicit record is the iterand of the loop. Returns
    /// whether it was one.
    fn check_cursor_for(&mut self, iterands: &'a [Iterand], control: &CursorControl<'a>, body: &'a Sequence, s: &'a Statement) -> bool {
        let ignored = Then::StatementIgnored(s.at);
        if iterands.len() != 1 {
            self.refuse("a cursor FOR loop with more than one iterand".into());
            return true;
        }
        let iter_type = match control {
            CursorControl::Query(q, _) => {
                let start = q.tokens.first().map_or(s.at, |t| t.at);
                let Some(r) = self.check_query(q, s.at, start) else { return true };
                let described = self.m.sql.borrow_mut().describe(&r.text);
                let columns = match described {
                    Ok(c) => c,
                    Err(Failed::Refused(why)) => {
                        self.refuse(why);
                        return true;
                    }
                    Err(Failed::Database { code: _, message }) => {
                        self.errors.push(Compiled { at: s.at, pls: 0, message: format!("PL/SQL: {message}"), then: ignored });
                        return true;
                    }
                };
                self.m.described.insert((self.m.sql_scope, s.at), columns.clone());
                let mut next_type = self.m.next_type;
                let rec = record_type_of(&columns, "query", &mut next_type);
                let rec = match rec {
                    Ok(t) => t,
                    Err(Stop::Refused(why)) => {
                        self.refuse(why);
                        return true;
                    }
                    Err(Stop::Compiled(c)) => {
                        self.errors.push(c);
                        return true;
                    }
                    Err(_) => {
                        self.refuse("this cursor FOR loop".into());
                        return true;
                    }
                };
                self.m.next_type = next_type;
                rec
            }
            CursorControl::Explicit { name, arguments, .. } => {
                let Some(CursorPlace::Explicit { frame, at }) = self.m.find_cursor(name) else { return true };
                let (params, param_types, decl_at) = {
                    let c = &self.m.frames[frame].cursors[at];
                    (c.params.clone(), c.param_types.clone(), c.at)
                };
                if !self.check_cursor_args(&name[0], &params, &param_types, arguments, s) {
                    return true;
                }
                let Some(r) = self.m.resolved.get(&(self.m.sql_scope, decl_at)).cloned() else {
                    self.refuse("a cursor FOR loop whose query was not resolved".into());
                    return true;
                };
                let described = self.m.sql.borrow_mut().describe(&r.text);
                let columns = match described {
                    Ok(c) => c,
                    Err(Failed::Refused(why)) => {
                        self.refuse(why);
                        return true;
                    }
                    Err(Failed::Database { code: _, message }) => {
                        self.errors.push(Compiled { at: s.at, pls: 0, message: format!("PL/SQL: {message}"), then: ignored });
                        return true;
                    }
                };
                self.m.described.insert((self.m.sql_scope, decl_at), columns.clone());
                let mut next_type = self.m.next_type;
                let rec = record_type_of(&columns, &name[0].text, &mut next_type);
                let rec = match rec {
                    Ok(t) => t,
                    Err(Stop::Refused(why)) => {
                        self.refuse(why);
                        return true;
                    }
                    Err(Stop::Compiled(c)) => {
                        self.errors.push(c);
                        return true;
                    }
                    Err(_) => {
                        self.refuse("this cursor FOR loop".into());
                        return true;
                    }
                };
                self.m.next_type = next_type;
                rec
            }
            CursorControl::Variable { name, .. } => {
                let Some(CursorPlace::Variable(p)) = self.m.find_cursor(name) else { return true };
                let var_ty = self.m.variable(p).data_type.clone();
                match &iterands[0].data_type {
                    Some(dt) => match self.variable_type(dt) {
                        Some((ty, _)) => ty,
                        None => return true,
                    },
                    None => match strong_cursor_row(&var_ty) {
                        Some(rec) => Type::Record(rec),
                        None => {
                            let message = "No iterand type was specified for a weak Cursor Variable iteration control.".into();
                            self.errors.push(Compiled { at: name[0].at, pls: 859, message, then: ignored });
                            return true;
                        }
                    },
                }
            }
        };
        if let Some(c) = &control.control().stopping {
            self.condition(c, s.at);
        }
        if let Some(c) = &control.control().skipping {
            self.condition(c, s.at);
        }
        let labels = s.labels.iter().map(|l| l.text.clone()).collect();
        let variables = vec![Variable { name: iterands[0].name.text.clone(), data_type: iter_type, value: Value::Null, constant: false, not_null: false, at: iterands[0].name.at }];
        self.m.frames.push(Frame { labels, variables, ..Frame::default() });
        self.loop_body(&s.labels, body);
        self.m.frames.pop();
        true
    }

    /// Resolves the query of a cursor, of a cursor FOR loop or of an OPEN FOR, with the same
    /// name resolution as a statement of static SQL, and stores it at `key`; `statement` is where
    /// its errors which are of the compilation begin. Unlike a statement of static SQL, it has no
    /// targets of INTO and no check of how many columns it returns.
    fn check_query(&mut self, q: &'a SqlStatement, key: Pos, statement: Pos) -> Option<Resolved> {
        let ignored = Then::SqlIgnored(statement);
        let candidates = self.candidates(q);
        let mut as_binds: Vec<Candidate> = Vec::new();
        let mut columns: Vec<i32> = Vec::new();
        loop {
            let (text, offsets, _) = sql_text(q, &as_binds, true, self.m.reserved, &[]);
            let parsed = self.m.sql.borrow_mut().parse(&text);
            match parsed {
                Err(Failed::Refused(_)) => {
                    if let Some(c) = candidates.first() {
                        let shown = c.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                        self.refuse(format!(
                            "the name {shown} of PL/SQL in a statement of SQL (line {}, column {}) without a database, as only the database tells whether it is a column (LR 23, Appendix B)",
                            c.name[0].at.line, c.name[0].at.column
                        ));
                        return None;
                    }
                    break;
                }
                Err(Failed::Database { message, .. }) => {
                    self.refuse(format!("a statement of SQL which the database could not parse: {message}"));
                    return None;
                }
                Ok(Checked::Statement { columns: c }) => {
                    columns = c;
                    break;
                }
                Ok(Checked::Error { code, message, offset }) => {
                    let at = offsets.iter().enumerate().filter(|(_, o)| o.is_some_and(|o| o <= offset)).map(|(i, _)| i).last().unwrap_or(0);
                    if (code == 904 || code == 984) && !as_binds.iter().any(|b| b.start == at) {
                        if let Some(c) = candidates.iter().find(|c| c.start == at) {
                            as_binds.push(c.clone());
                            continue;
                        }
                    }
                    match map_sql_compile_error(q, text.len(), &offsets, code, &message, offset, self.source.as_deref()) {
                        SqlCompile::Compile { at, message } => {
                            self.errors.push(Compiled { at, pls: 0, message: format!("PL/SQL: {message}"), then: ignored });
                            return None;
                        }
                        SqlCompile::Defer => break,
                        SqlCompile::Refuse => {
                            self.refuse(format!(
                                "ORA-{code:05} of a statement of SQL when the block is compiled (line {}, column {}), which Oracle Database Free 23.26.4 tells at another place and with another message than DBMS_SQL (measured), and which no page explains",
                                statement.line, statement.column
                            ));
                            return None;
                        }
                    }
                }
            }
        }
        for c in &as_binds {
            if !matches!(self.candidate_type(c).family(), Family::Number | Family::Text) {
                self.refuse(format!("a variable of this type in a statement of SQL (line {}, column {})", c.name[0].at.line, c.name[0].at.column));
                return None;
            }
        }
        let (text, _, slots) = sql_text(q, &as_binds, true, self.m.reserved, &[]);
        let (written, _, _) = sql_text(q, &[], false, self.m.reserved, &[]);
        let resolved = Resolved { text, written, slots, columns, kinds: Vec::new() };
        self.m.resolved.insert((self.m.sql_scope, key), resolved.clone());
        Some(resolved)
    }

    /// WHERE CURRENT OF cursorName (LR 23, ch. 14, UPDATE Statement Extensions and DELETE
    /// Statement Extension; 7-53): the cursor must be an explicit cursor with FOR UPDATE. Measured
    /// on Oracle Free 23.26.4: a cursor without it is PLS-00404, one which is not declared
    /// PLS-00201, a cursor variable PLS-00413, each at the name with ORA-03058, and SQL Statement
    /// ignored at the statement.
    fn check_current_of(&mut self, q: &SqlStatement, ignored: &Then) -> bool {
        let Some(co) = &q.current_of else { return true };
        let at = co.cursor[0].at;
        let shown = co.cursor.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
        let (pls, message) = match self.m.find_cursor(&co.cursor) {
            None => (201, format!("identifier '{}' must be declared", co.cursor[0].text)),
            Some(CursorPlace::Explicit { frame, at: c_at }) => {
                if self.m.frames[frame].cursors[c_at].with_rowid {
                    return true;
                }
                (404, format!("cursor '{shown}' must be declared with FOR UPDATE to use with CURRENT OF"))
            }
            Some(_) => (413, "identifier in CURRENT OF clause is not a cursor name".to_string()),
        };
        self.errors.push(Compiled { at, pls, message, then: Then::Nothing });
        self.errors.push(Compiled {
            at,
            pls: 0,
            message: format!("PL/SQL: ORA-03058: \"{shown}\": invalid cursor name in WHERE CURRENT OF clause"),
            then: ignored.clone(),
        });
        false
    }

    /// The collection of FORALL ... INDICES OF or VALUES OF (`values`), whose keyword is at
    /// `keyword` (LR 23, ch. 14, "FORALL Statement", 14-106 and 14-107). Measured on Oracle Free
    /// 23.26.4, each error is followed by "Statement ignored" at INDICES or VALUES: a name which
    /// is not declared is PLS-00201 at it; a variable which is no collection, or an associative
    /// array indexed by VARCHAR2, is PLS-00668 at it; for VALUES OF, a varray of any element is
    /// PLS-00707 and a collection whose element is no PLS_INTEGER, BINARY_INTEGER or one of their
    /// subtypes (NUMBER, INTEGER, a record) is PLS-00667, both at TABLE or VARRAY of its type.
    /// The statement is then ignored and its DML statement not checked (measured: no PLS-00435
    /// of one without an element indexed by the index). False after an error.
    fn forall_collection(&mut self, collection: &[Name], values: bool, keyword: Pos) -> bool {
        let then = Then::StatementIgnored(keyword);
        let Some(p) = self.m.find(collection) else {
            let message = format!("identifier '{}' must be declared", collection[0].text);
            self.errors.push(Compiled { at: collection[0].at, pls: 201, message, then });
            return false;
        };
        let c = match &self.m.variable(p).data_type {
            Type::Collection(c) if !matches!(c.kind, CollectionKind::Associative { by_text: Some(_) }) => c.clone(),
            _ => {
                let message = "Type of expression should be a collection type".into();
                self.errors.push(Compiled { at: collection[0].at, pls: 668, message, then });
                return false;
            }
        };
        if !values {
            return true;
        }
        let bad = match (&c.kind, &c.element) {
            (CollectionKind::Varray { .. }, _) => Some((707, "unsupported construct or internal error [2645]")),
            (_, Type::Integer { .. }) => None,
            _ => Some((667, "Element type of associative array should be pls_integer or binary_integer")),
        };
        if let Some((pls, message)) = bad {
            if c.defined == Pos::default() {
                self.refuse(format!("FORALL VALUES OF a collection of the type {}, which Oracle defines", c.name));
                return false;
            }
            self.errors.push(Compiled { at: c.defined, pls, message: message.into(), then });
            return false;
        }
        true
    }

    /// The targets of RETURNING ... INTO: their types, and the kind of each value the database
    /// gives back; `None` when the compilation has errors (pushed) or is refused.
    fn returning_check(&mut self, q: &SqlStatement, ignored: &Then) -> Option<Vec<ReturnKind>> {
        let r = q.returning.as_ref()?;
        if r.bulk {
            return self.returning_bulk_check(q, r, ignored);
        }
        let mut resolved: Vec<Type> = Vec::new();
        let mut ok = true;
        for t in &r.targets {
            let ty = match &t.kind {
                ExprKind::Bind(b) => self.m.variable(self.m.bind(b)).data_type.clone(),
                ExprKind::Name(n) if !self.m.is_part(t) => {
                    let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                    let bad = match self.m.find(n) {
                        None => Some((201, format!("identifier '{}' must be declared", n[0].text))),
                        Some(p) if self.m.variable(p).constant => {
                            Some((403, format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement")))
                        }
                        Some(_) => None,
                    };
                    if let Some((pls, message)) = bad {
                        self.errors.push(Compiled { at: t.at, pls, message, then: Then::Nothing });
                        self.errors.push(Compiled {
                            at: t.at,
                            pls: 0,
                            message: "PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause".into(),
                            then: ignored.clone(),
                        });
                        ok = false;
                        continue;
                    }
                    let p = self.m.find(n).expect("it is declared");
                    self.m.variable(p).data_type.clone()
                }
                _ => match self.m.designate(t) {
                    Some(composite::Designated::Path(p)) => {
                        if p.is_constant() {
                            let shown = target_text(t);
                            self.errors.push(Compiled {
                                at: t.at,
                                pls: 403,
                                message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"),
                                then: Then::Nothing,
                            });
                            self.errors.push(Compiled {
                                at: t.at,
                                pls: 0,
                                message: "PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause".into(),
                                then: ignored.clone(),
                            });
                            ok = false;
                            continue;
                        }
                        p.data_type().clone()
                    }
                    _ => {
                        self.refuse(format!("RETURNING INTO this target (line {}, column {})", t.at.line, t.at.column));
                        return None;
                    }
                },
            };
            if matches!(ty, Type::Record(_)) && r.targets.len() > 1 {
                self.multiple_record_targets(q, r, ok);
                return None;
            }
            resolved.push(ty);
        }
        if !ok {
            return None;
        }
        let mut kinds = Vec::new();
        if let Some(Type::Record(rec)) = resolved.first() {
            if rec.fields.len() != r.exprs {
                let what = if rec.fields.len() < r.exprs { "PL/SQL: ORA-00947: not enough values" } else { "PL/SQL: ORA-00913: too many values" };
                self.errors.push(Compiled { at: q.end, pls: 0, message: what.into(), then: ignored.clone() });
                return None;
            }
            for f in &rec.fields {
                match f.data_type.family() {
                    Family::Number => kinds.push(ReturnKind::Number),
                    // A DATE goes back as one, a TIMESTAMP or RAW as text, by the NLS formats of the
                    // database (measured on Oracle Free 23.26.4).
                    Family::Text | Family::Datetime => kinds.push(ReturnKind::of(&f.data_type)),
                    _ => {
                        self.refuse(format!("RETURNING INTO a record with a field of a type other than numbers, texts and dates (line {}, column {})", r.targets[0].at.line, r.targets[0].at.column));
                        return None;
                    }
                }
            }
        } else {
            if resolved.len() != r.exprs {
                let what = if resolved.len() < r.exprs { "PL/SQL: ORA-00947: not enough values" } else { "PL/SQL: ORA-00913: too many values" };
                self.errors.push(Compiled { at: q.end, pls: 0, message: what.into(), then: ignored.clone() });
                return None;
            }
            for ty in &resolved {
                match ty.family() {
                    Family::Number => kinds.push(ReturnKind::Number),
                    Family::Text | Family::Datetime => kinds.push(ReturnKind::of(ty)),
                    _ => {
                        let t = &r.targets[kinds.len()];
                        self.refuse(format!("RETURNING INTO a variable of a type other than numbers, texts and dates (line {}, column {})", t.at.line, t.at.column));
                        return None;
                    }
                }
            }
        }
        Some(kinds)
    }

    /// A record, or in BULK COLLECT INTO a collection of records, among more than one target of
    /// RETURNING INTO, which `ok` tells no target before it was wrong: PLS-00494 at the
    /// DML statement, PL/SQL: ORA-03057 at the first target and PL/SQL: SQL Statement ignored at
    /// the DML statement (in a FORALL too, not at FORALL), whether the record comes first or
    /// not, before the count of the values is told and whatever the targets after it are; after
    /// a wrong target the errors of that alone
    /// (measured on Oracle AI Database 26ai Free 23.26.4: `INTO r, x`, `INTO x, r`, `INTO r, s`,
    /// `INTO r, c` with a constant c, `INTO r, zz` with zz not declared, `RETURNING n INTO r, x`;
    /// `INTO zz, r` is PLS-00201 alone).
    fn multiple_record_targets(&mut self, q: &SqlStatement, r: &Returning, ok: bool) {
        if !ok {
            return;
        }
        self.errors.push(Compiled { at: q.tokens[0].at, pls: 494, message: "coercion into multiple record targets not supported".into(), then: Then::Nothing });
        self.errors.push(Compiled {
            at: r.targets[0].at,
            pls: 0,
            message: "PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause".into(),
            then: Then::SqlIgnored(q.tokens[0].at),
        });
    }

    /// The targets of RETURNING ... BULK COLLECT INTO (LR 23, ch. 13, "BULK COLLECT Clause";
    /// ch. 14, "RETURNING INTO Clause"): collections, of which the values of each row become
    /// elements; the kind of each value the database gives back. Measured on Oracle AI Database
    /// 26ai Free 23.26.4: a scalar target is PLS-00497, a record target too at the target; an
    /// associative array indexed by VARCHAR2 is PLS-00657; too few or too many targets are
    /// ORA-00947 or ORA-00913 at the semicolon.
    fn returning_bulk_check(&mut self, q: &SqlStatement, r: &Returning, ignored: &Then) -> Option<Vec<ReturnKind>> {
        let mut resolved: Vec<Type> = Vec::new();
        let mut kinds: Vec<ReturnKind> = Vec::new();
        let mut ok = true;
        let invalid = |errors: &mut Vec<Compiled>, at: Pos, ignored: &Then| {
            errors.push(Compiled {
                at,
                pls: 0,
                message: "PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause".into(),
                then: ignored.clone(),
            });
        };
        for t in &r.targets {
            let ty = match &t.kind {
                ExprKind::Bind(b) => self.m.variable(self.m.bind(b)).data_type.clone(),
                ExprKind::Name(n) if !self.m.is_part(t) => {
                    let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                    let bad = match self.m.find(n) {
                        None => Some((201, format!("identifier '{}' must be declared", n[0].text))),
                        Some(p) if self.m.variable(p).constant => {
                            self.errors.push(Compiled { at: t.at, pls: 308, message: "this construct is not allowed as the origin of an assignment".into(), then: Then::Nothing });
                            Some((403, format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement")))
                        }
                        Some(_) => None,
                    };
                    if let Some((pls, message)) = bad {
                        self.errors.push(Compiled { at: t.at, pls, message, then: Then::Nothing });
                        invalid(&mut self.errors, t.at, ignored);
                        ok = false;
                        continue;
                    }
                    let p = self.m.find(n).expect("it is declared");
                    self.m.variable(p).data_type.clone()
                }
                _ => match self.m.designate(t) {
                    Some(composite::Designated::Path(p)) => {
                        if p.is_constant() {
                            let shown = target_text(t);
                            self.errors.push(Compiled { at: t.at, pls: 308, message: "this construct is not allowed as the origin of an assignment".into(), then: Then::Nothing });
                            self.errors.push(Compiled {
                                at: t.at,
                                pls: 403,
                                message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"),
                                then: Then::Nothing,
                            });
                            invalid(&mut self.errors, t.at, ignored);
                            ok = false;
                            continue;
                        }
                        p.data_type().clone()
                    }
                    // A literal or another expression is no item to give a value to (measured:
                    // PLS-00308 and PLS-00403, each with ORA-03057 at it).
                    _ => {
                        let shown = target_text(t);
                        self.errors.push(Compiled { at: t.at, pls: 308, message: "this construct is not allowed as the origin of an assignment".into(), then: Then::Nothing });
                        self.errors.push(Compiled {
                            at: t.at,
                            pls: 403,
                            message: format!("expression '{shown}' cannot be used as an INTO-target of a SELECT/FETCH statement"),
                            then: Then::Nothing,
                        });
                        invalid(&mut self.errors, t.at, ignored);
                        ok = false;
                        continue;
                    }
                },
            };
            let record = match &ty {
                Type::Record(_) => true,
                Type::Collection(c) => matches!(c.element, Type::Record(_)),
                _ => false,
            };
            if record && r.targets.len() > 1 {
                // Measured on Oracle AI Database 26ai Free 23.26.4: PLS-00494 as without BULK
                // COLLECT for `INTO r, xs` with a record r, `INTO rc, zz`, `INTO xs, rc` and
                // `INTO rc, rc2` with collections of records; but `INTO x, rc` with a scalar x
                // is PLS-00497 and PLS-00494 at the statement with one ORA-03057, which is not
                // followed here.
                if !ok {
                    self.refuse(format!(
                        "RETURNING BULK COLLECT INTO a record or a collection of records after a wrong target (line {}, column {}), whose errors Oracle Database Free 23.26.4 gives otherwise than those of each (measured)",
                        t.at.line, t.at.column
                    ));
                    return None;
                }
                self.multiple_record_targets(q, r, ok);
                return None;
            }
            match &ty {
                Type::Collection(c) => {
                    if matches!(c.kind, CollectionKind::Associative { by_text: Some(_) }) {
                        self.errors.push(Compiled {
                            at: t.at,
                            pls: 657,
                            message: "Implementation restriction: bulk SQL with associative arrays with VARCHAR2 key is not supported.".into(),
                            then: Then::Nothing,
                        });
                        invalid(&mut self.errors, t.at, ignored);
                        ok = false;
                        continue;
                    }
                    match c.element.family() {
                        Family::Number => kinds.push(ReturnKind::Number),
                        // A DATE goes back as one, a TIMESTAMP or RAW as text, by the NLS formats of the
                        // database (measured on Oracle Free 23.26.4).
                        Family::Text | Family::Datetime => kinds.push(ReturnKind::of(&c.element)),
                        Family::Boolean => kinds.push(ReturnKind::Boolean),
                        _ => {
                            self.refuse(format!("RETURNING BULK COLLECT into a collection of elements other than numbers, texts, dates and booleans (line {}, column {})", t.at.line, t.at.column));
                            return None;
                        }
                    }
                    resolved.push(ty);
                }
                // Measured: PLS-00497 at the record target, and at the statement for a scalar.
                Type::Record(_) => {
                    self.errors.push(Compiled {
                        at: t.at,
                        pls: 497,
                        message: "cannot mix between single row and multi-row (BULK) in INTO list".into(),
                        then: Then::Nothing,
                    });
                    invalid(&mut self.errors, t.at, ignored);
                    ok = false;
                }
                _ => {
                    let at = q.tokens.first().map_or(t.at, |token| token.at);
                    self.errors.push(Compiled {
                        at,
                        pls: 497,
                        message: "cannot mix between single row and multi-row (BULK) in INTO list".into(),
                        then: Then::Nothing,
                    });
                    invalid(&mut self.errors, t.at, ignored);
                    ok = false;
                }
            }
        }
        if !ok {
            return None;
        }
        if resolved.len() != r.exprs {
            let what = if resolved.len() < r.exprs { "PL/SQL: ORA-00947: not enough values" } else { "PL/SQL: ORA-00913: too many values" };
            self.errors.push(Compiled { at: q.end, pls: 0, message: what.into(), then: ignored.clone() });
            return None;
        }
        Some(kinds)
    }

    fn sequence(&mut self, statements: &'a [Statement]) {
        self.sequences.push(Seq::Open(statements));
        for s in statements {
            if self.terminated {
                break;
            }
            self.statement(s);
        }
        self.sequences.pop();
    }

    /// A condition of IF, ELSIF, WHILE, EXIT and CONTINUE, or a WHEN of a searched CASE: a
    /// BOOLEAN, or PLS-00382 at it (measured: IF 1, WHILE 1, EXIT WHEN 1, CASE WHEN 1).
    fn condition(&mut self, e: &Expr, statement: Pos) {
        let ignored = Then::StatementIgnored(statement);
        if !self.operand(e, statement) {
            return;
        }
        if family_of(self.m, e).is_some_and(|f| f != Family::Boolean) {
            self.errors.push(Compiled { at: e.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
        }
    }

    /// An expression of a statement which is no assignment: `false` if a name in it is not declared.
    fn operand(&mut self, e: &Expr, statement: Pos) -> bool {
        let ignored = Then::StatementIgnored(statement);
        if let Some(n) = self.undeclared(e) {
            self.errors.push(n.compiled(ignored));
            return false;
        }
        if !self.no_exception_in(e) {
            return false;
        }
        self.constants(e, ignored.clone());
        self.op_types(e, ignored);
        true
    }

    /// The statements of a loop, with the labels of the loop.
    fn loop_body(&mut self, labels: &[Name], body: &'a Sequence) {
        self.loops.push(labels.iter().map(|l| l.text.clone()).collect());
        self.sequence(&body.statements);
        self.loops.pop();
    }

    /// GOTO (LR 23, "GOTO Statement"): to a label of a statement of a sequence which encloses it.
    /// One in a branch of IF or CASE is PLS-00375, with "Statement ignored" at the word which
    /// begins the branch; one in a loop or a block is not seen, PLS-00201; one which two statements
    /// have is PLS-00371 (all measured). From a handler it may go to a label of an enclosing block,
    /// but not to one of the body of its block, and from the body not into a handler: PLS-00375,
    /// with "Statement ignored" at the GOTO, and at the THEN of the handler (measured).
    fn goto(&mut self, label: &Name, statement: Pos) {
        let ignored = Then::StatementIgnored(statement);
        let message = format!("illegal GOTO statement; this GOTO cannot branch to label '{}'", label.text);
        let has = |s: &Statement| s.labels.iter().any(|l| l.text == label.text);
        for seq in self.sequences.iter().rev() {
            let seq = match seq {
                Seq::Open(seq) => seq,
                Seq::BodyOfHandler(body) => {
                    if body.iter().any(has) {
                        self.errors.push(Compiled { at: statement, pls: 375, message, then: ignored });
                        return;
                    }
                    continue;
                }
            };
            match seq.iter().filter(|s| has(s)).count() {
                0 => {}
                1 => return,
                _ => {
                    self.errors.push(Compiled { at: label.at, pls: 371, message: format!("at most one declaration for '{}' is permitted", label.text), then: ignored });
                    return;
                }
            }
        }
        fn in_branch(statements: &[Statement], label: &str) -> Option<Pos> {
            for s in statements {
                let branches: Vec<&Sequence> = match &s.kind {
                    StatementKind::If { branches, otherwise } => branches.iter().map(|(_, q)| q).chain(otherwise).collect(),
                    StatementKind::Case { whens, otherwise, .. } => whens.iter().map(|(_, q)| q).chain(otherwise).collect(),
                    _ => continue,
                };
                for q in branches {
                    if let Some(at) = in_branch(&q.statements, label) {
                        return Some(at);
                    }
                    if q.statements.iter().any(|s| s.labels.iter().any(|l| l.text == label)) {
                        return Some(q.at);
                    }
                }
            }
            None
        }
        let open = self.sequences.iter().rev().filter_map(|seq| match seq {
            Seq::Open(seq) => Some(*seq),
            Seq::BodyOfHandler(_) => None,
        });
        let into_handler = || {
            self.handlers.iter().rev().flat_map(|hs| hs.iter()).find_map(|h| {
                in_branch(&h.body.statements, &label.text).or_else(|| h.body.statements.iter().any(has).then_some(h.body.at))
            })
        };
        if let Some(at) = open.clone().find_map(|seq| in_branch(seq, &label.text)).or_else(into_handler) {
            self.errors.push(Compiled { at: statement, pls: 375, message, then: Then::StatementIgnored(at) });
            return;
        }
        self.errors.push(Compiled { at: label.at, pls: 201, message: format!("identifier '{}' must be declared", label.text), then: ignored });
    }

    fn statement(&mut self, s: &'a Statement) {
        match &s.kind {
            StatementKind::Null => {}
            StatementKind::Sql(q) => self.sql(q, s.at),
            StatementKind::Open { cursor, arguments } => {
                let ignored = Then::SqlIgnored(s.at);
                match self.m.find_cursor(cursor) {
                    None => {
                        let message = format!("identifier '{}' must be declared", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 201, message, then: ignored });
                    }
                    Some(CursorPlace::NotCursor) => {
                        let message = format!("item '{}' is not a cursor", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 456, message, then: ignored });
                    }
                    Some(CursorPlace::Variable(_)) => {
                        self.errors.push(Compiled { at: s.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                    }
                    Some(CursorPlace::Explicit { frame, at }) => {
                        let (params, param_types) = {
                            let c = &self.m.frames[frame].cursors[at];
                            (c.params.clone(), c.param_types.clone())
                        };
                        self.check_cursor_args(&cursor[0], &params, &param_types, arguments, s);
                    }
                }
            }
            StatementKind::OpenFor { cursor, query, using } => {
                let ignored = Then::SqlIgnored(s.at);
                match self.m.find_cursor(cursor) {
                    None => {
                        let message = format!("identifier '{}' must be declared", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 201, message, then: ignored });
                    }
                    Some(CursorPlace::NotCursor) => {
                        let message = format!("item '{}' is not a cursor", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 456, message, then: ignored });
                    }
                    Some(CursorPlace::Explicit { .. }) => {
                        self.errors.push(Compiled { at: cursor[0].at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                    }
                    Some(CursorPlace::Variable(p)) => {
                        let ty = self.m.variable(p).data_type.clone();
                        let strong = strong_cursor_row(&ty);
                        match query {
                            OpenForQuery::Static(q) => {
                                if q.bulk || q.into.is_some() {
                                    let what = if q.bulk { "BULK COLLECT" } else { "INTO" };
                                    self.refuse(format!(
                                        "OPEN FOR a static query with {what}, which Oracle Database Free 23.26.4 rejects as SQL syntax ORA-03049 (measured) (line {}, column {})",
                                        cursor[0].at.line, cursor[0].at.column
                                    ));
                                } else {
                                    let start = q.tokens.first().map_or(s.at, |t| t.at);
                                    let r = self.check_query(q, s.at, start);
                                    if let (Some(row), Some(r)) = (&strong, &r) {
                                        if r.columns.is_empty() {
                                            self.refuse(format!(
                                                "a strong REF CURSOR opened for a query without a database, which alone tells the types of its columns (line {}, column {})",
                                                cursor[0].at.line, cursor[0].at.column
                                            ));
                                        } else {
                                            let mut ok = r.columns.len() == row.fields.len();
                                            if ok {
                                                for (code, field) in r.columns.iter().zip(&row.fields) {
                                                    match strong_column_family(*code) {
                                                        Ok(family) => {
                                                            if !assignable(family, field.data_type.family()) {
                                                                ok = false;
                                                                break;
                                                            }
                                                        }
                                                        Err(Stop::Refused(why)) => {
                                                            self.refuse(why);
                                                            ok = true;
                                                            break;
                                                        }
                                                        Err(_) => {
                                                            ok = false;
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                            if !ok {
                                                self.errors.push(Compiled { at: q.tokens[0].at, pls: 382, message: "expression is of wrong type".into(), then: ignored.clone() });
                                            }
                                        }
                                    }
                                }
                            }
                            OpenForQuery::Dynamic(e) => {
                                if strong.is_some() {
                                    let message = format!("cursor '{}' cannot be used in dynamic SQL OPEN statement", cursor[0].text);
                                    self.errors.push(Compiled { at: cursor[0].at, pls: 455, message, then: Then::StatementIgnored(s.at) });
                                }
                                self.operand(e, s.at);
                            }
                        }
                        if matches!(query, OpenForQuery::Dynamic(_)) {
                            for a in using {
                                if a.mode != ParamMode::In {
                                    self.errors.push(Compiled { at: a.mode_at, pls: 254, message: "OUT and IN/OUT modes cannot be used in this context".into(), then: Then::StatementIgnored(s.at) });
                                }
                            }
                        }
                        self.check_using(using, s.at);
                    }
                }
            }
            StatementKind::Fetch { cursor, targets, bulk, limit } => {
                let ignored = Then::SqlIgnored(s.at);
                if limit.is_some() && !*bulk {
                    self.errors.push(Compiled { at: s.at, pls: 439, message: "A LIMIT clause must be used within a BULK FETCH".into(), then: ignored.clone() });
                } else if let Some(e) = limit {
                    if self.operand(e, s.at) && family_of(self.m, e) != Some(Family::Number) {
                        let message = format!("value in LIMIT clause: '{}' use is invalid", limit_text(e));
                        self.errors.push(Compiled { at: s.at, pls: 438, message, then: ignored.clone() });
                    }
                }
                // A record among more than one target is PLS-00597 at the record (measured), and
                // so is a collection of records with BULK COLLECT (measured on Oracle Database Free
                // 23.26.4: at the first of them, also with two collections of records).
                let record = if *bulk {
                    targets.iter().find(|t| self.into_type(t).as_ref().and_then(record_elements).is_some())
                } else {
                    targets.iter().find(|t| matches!(self.into_type(t), Some(Type::Record(_))))
                };
                let bulk_types: Vec<Option<Type>> = targets.iter().map(|t| self.into_type(t)).collect();
                let width = bulk_width(&bulk_types);
                if let (Some(t), true) = (record, targets.len() > 1) {
                    self.errors.push(Compiled { at: t.at, pls: 597, message: format!("expression '{}' in the INTO list is of wrong type", target_text(t)), then: ignored });
                } else {
                    match self.m.find_cursor(cursor) {
                        None => {
                            let message = format!("identifier '{}' must be declared", cursor[0].text);
                            self.errors.push(Compiled { at: cursor[0].at, pls: 201, message, then: ignored });
                        }
                        Some(CursorPlace::NotCursor) => {
                            let message = format!("item '{}' is not a cursor", cursor[0].text);
                            self.errors.push(Compiled { at: cursor[0].at, pls: 456, message, then: ignored });
                        }
                        Some(CursorPlace::Explicit { frame, at }) => {
                            let decl_at = self.m.frames[frame].cursors[at].at;
                            if *bulk {
                                let columns = self.m.resolved.get(&(self.m.sql_scope, decl_at)).map(|r| r.columns.clone()).unwrap_or_default();
                                if !columns.is_empty() && columns.len() != width {
                                    self.errors.push(Compiled { at: s.at, pls: 394, message: "wrong number of values in the INTO list of a FETCH statement".into(), then: ignored });
                                } else {
                                    for t in targets {
                                        self.check_fetch_bulk_target(t);
                                    }
                                    if !columns.is_empty() {
                                        self.check_fetch_bulk_types(targets, &bulk_types, &columns, &ignored);
                                    }
                                }
                            } else {
                                self.check_targets(targets, s.at, &ignored, true);
                                let expected = match targets.first().and_then(|t| self.into_type(t)) {
                                    Some(Type::Record(rec)) if targets.len() == 1 => rec.fields.len(),
                                    _ => targets.len(),
                                };
                                if let Some(r) = self.m.resolved.get(&(self.m.sql_scope, decl_at)) {
                                    if !r.columns.is_empty() && r.columns.len() != expected {
                                        self.errors.push(Compiled { at: s.at, pls: 394, message: "wrong number of values in the INTO list of a FETCH statement".into(), then: ignored });
                                    }
                                }
                            }
                        }
                        Some(CursorPlace::Variable(p)) => {
                            let ty = self.m.variable(p).data_type.clone();
                            if *bulk {
                                let mismatch = strong_cursor_row(&ty).is_some_and(|row| row.fields.len() != width);
                                if mismatch {
                                    self.errors.push(Compiled { at: s.at, pls: 394, message: "wrong number of values in the INTO list of a FETCH statement".into(), then: ignored });
                                } else {
                                    for t in targets {
                                        self.check_fetch_bulk_target(t);
                                    }
                                }
                            } else {
                                let expected = if targets.len() == 1 {
                                    match composite::type_of(self.m, &targets[0]) {
                                        Some(Type::Record(rec)) => rec.fields.len(),
                                        _ => 1,
                                    }
                                } else {
                                    targets.len()
                                };
                                let mismatch = strong_cursor_row(&ty).is_some_and(|row| row.fields.len() != expected);
                                if mismatch {
                                    self.errors.push(Compiled { at: s.at, pls: 394, message: "wrong number of values in the INTO list of a FETCH statement".into(), then: ignored });
                                } else {
                                    self.check_targets(targets, s.at, &ignored, true);
                                }
                            }
                        }
                    }
                }
            }
            StatementKind::Close { cursor } => {
                let ignored = Then::SqlIgnored(s.at);
                match self.m.find_cursor(cursor) {
                    None => {
                        let message = format!("identifier '{}' must be declared", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 201, message, then: ignored });
                    }
                    Some(CursorPlace::NotCursor) => {
                        let message = format!("item '{}' is not a cursor", cursor[0].text);
                        self.errors.push(Compiled { at: cursor[0].at, pls: 456, message, then: ignored });
                    }
                    _ => {}
                }
            }
            StatementKind::ExecuteImmediate { sql, into, using, returning, bulk, returning_bulk } => {
                let ignored = Then::SqlIgnored(s.at);
                self.operand(sql, s.at);
                // A collection of records among more targets is PLS-00597 at it, with Statement
                // ignored at EXECUTE (measured on Oracle Database Free 23.26.4).
                let records = if *bulk && into.len() > 1 { into.iter().find(|t| self.into_type(t).as_ref().and_then(record_elements).is_some()) } else { None };
                if let Some(t) = records {
                    self.errors.push(Compiled { at: t.at, pls: 597, message: format!("expression '{}' in the INTO list is of wrong type", target_text(t)), then: Then::StatementIgnored(s.at) });
                } else if *bulk {
                    for t in into {
                        self.check_fetch_bulk_target(t);
                    }
                } else {
                    self.check_targets(into, s.at, &ignored, true);
                }
                if *returning_bulk {
                    for t in returning {
                        self.check_fetch_bulk_target(t);
                    }
                } else {
                    self.check_targets(returning, s.at, &ignored, false);
                }
                if !into.is_empty() {
                    for a in using {
                        if a.mode != ParamMode::In {
                            self.errors.push(Compiled { at: a.mode_at, pls: 254, message: "OUT and IN/OUT modes cannot be used in this context".into(), then: Then::StatementIgnored(s.at) });
                        }
                    }
                }
                self.check_using(using, s.at);
            }
            StatementKind::Method(target) => match self.m.designate(target) {
                Some(d) => {
                    self.method_statement(d, s.at);
                }
                None => self.refuse("a call of what is no procedure".into()),
            },
            StatementKind::Block(b) => self.block(b, Some(s.at)),
            StatementKind::If { branches, otherwise } => {
                for (condition, body) in branches {
                    self.condition(condition, s.at);
                    self.sequence(&body.statements);
                }
                if let Some(body) = otherwise {
                    self.sequence(&body.statements);
                }
            }
            StatementKind::Case { selector, whens, otherwise } => {
                if let Some(x) = selector {
                    if self.operand(x, s.at) {
                        let others: Vec<&Expr> = whens.iter().map(|(w, _)| w).collect();
                        self.mismatch_beside(x, &others, &Then::StatementIgnored(s.at), |v| (615, format!("type mismatch found at '{v}' between CASE operand and WHEN operands")));
                    }
                }
                for (when, body) in whens {
                    match selector {
                        Some(_) => {
                            self.operand(when, s.at);
                        }
                        None => self.condition(when, s.at),
                    }
                    self.sequence(&body.statements);
                }
                if let Some(body) = otherwise {
                    self.sequence(&body.statements);
                }
            }
            StatementKind::Loop(body) => self.loop_body(&s.labels, body),
            StatementKind::While { condition, body } => {
                self.condition(condition, s.at);
                self.loop_body(&s.labels, body);
            }
            StatementKind::For { iterands, controls, body } => {
                let ignored = Then::StatementIgnored(s.at);
                if self.m.options.version == "19" {
                    if let Some(what) = for_after_19(iterands, controls, self.m) {
                        self.refuse(what);
                        return;
                    }
                }
                if let Some(control) = self.m.cursor_control(controls) {
                    if self.check_cursor_for(iterands, &control, body, s) {
                        return;
                    }
                }
                // The number of iterands and the mutability of the index of a collection, which
                // LR 23, ch. 14 ("Iterator") restricts; measured: PLS-00855, PLS-00856, PLS-00854
                // and PLS-00861.
                for c in controls {
                    let pairs = matches!(&c.kind, IterationKind::PairsOf(_));
                    if pairs && iterands.len() != 2 {
                        let message = "Only one iterand specified for a PAIRS OF iteration control.".into();
                        self.errors.push(Compiled { at: c.at, pls: 855, message, then: ignored.clone() });
                        break;
                    }
                    if !pairs && iterands.len() != 1 {
                        let message = "Two iterands specified for a non PAIRS OF iteration control.".into();
                        self.errors.push(Compiled { at: c.at, pls: 856, message, then: ignored.clone() });
                        break;
                    }
                }
                for c in controls {
                    if matches!(&c.kind, IterationKind::IndicesOf(_)) && iterands[0].mutable == Some(true) {
                        let message = "MUTABLE is not allowed for the iterand when INDICES OF iteration control is used.".into();
                        self.errors.push(Compiled { at: Pos::default(), pls: 861, message, then: ignored.clone() });
                        break;
                    }
                    if matches!(&c.kind, IterationKind::PairsOf(_)) && iterands[0].mutable == Some(true) {
                        let message = "MUTABLE is not allowed for the PAIRS OF index iterand.".into();
                        self.errors.push(Compiled { at: iterands[0].name.at, pls: 854, message, then: ignored.clone() });
                        break;
                    }
                }
                // The types of the iterands: explicit, or implicit from the first control (LR 23,
                // Table 14-1): PLS_INTEGER for a stepped or single expression control, the element
                // type for VALUES OF, the index type for INDICES OF, and the index and element
                // types for PAIRS OF.
                let mut explicit: Vec<Option<(Type, bool)>> = Vec::new();
                for it in iterands {
                    match &it.data_type {
                        Some(t) => explicit.push(self.variable_type(t)),
                        None => explicit.push(None),
                    }
                }
                let mut implicit: Vec<Type> = Vec::new();
                let mut first_collection: Option<Rc<CollectionType>> = None;
                let mut first_told = false;
                let first_kind = &controls[0].kind;
                match first_kind {
                    IterationKind::Stepped { .. } | IterationKind::Single { .. } => implicit.push(pls_integer()),
                    IterationKind::Query(_) => return,
                    IterationKind::ValuesOf(e) | IterationKind::IndicesOf(e) | IterationKind::PairsOf(e) => {
                        let head = head_name(e);
                        let shadow = head.and_then(|h| iterands.iter().position(|x| x.name.text == h.text));
                        let coll = match shadow {
                            // The loop index variable of an implicit type used in the expression
                            // of a collection control: PLS-00364 (measured).
                            Some(k) if explicit[k].is_none() => {
                                let at = head.map_or(iterands[k].name.at, |h| h.at);
                                let message = format!("loop index variable '{}' use is invalid", iterands[k].name.text);
                                self.errors.push(Compiled { at, pls: 364, message, then: ignored.clone() });
                                return;
                            }
                            // An iterand of an explicit type in the expression is what the name is.
                            Some(k) if matches!(e.kind, ExprKind::Name(_)) => {
                                let (ty, _) = explicit[k].clone().expect("an explicit type");
                                match ty {
                                    Type::Collection(c) => Some(c),
                                    _ => {
                                        let message = COLLECTION_NEEDED.into();
                                        self.errors.push(Compiled { at: Pos::default(), pls: 860, message, then: ignored.clone() });
                                        first_told = true;
                                        None
                                    }
                                }
                            }
                            _ => match collection_of(self.m, e) {
                                Some(Some(c)) => Some(c),
                                Some(None) => {
                                    let message = COLLECTION_NEEDED.into();
                                    self.errors.push(Compiled { at: Pos::default(), pls: 860, message, then: ignored.clone() });
                                    first_told = true;
                                    None
                                }
                                None => {
                                    if self.undeclared(e).is_none() {
                                        self.refuse(format!("a collection iteration control whose expression is not a collection known before it runs (line {}, column {})", e.at.line, e.at.column));
                                    }
                                    None
                                }
                            },
                        };
                        if let Some(c) = coll {
                            first_collection = Some(c.clone());
                            match first_kind {
                                IterationKind::ValuesOf(_) => implicit.push(c.element.clone()),
                                IterationKind::IndicesOf(_) => implicit.push(index_type_of(&c)),
                                _ => {
                                    implicit.push(index_type_of(&c));
                                    implicit.push(c.element.clone());
                                }
                            }
                        }
                    }
                }
                let mut types: Vec<(Type, bool)> = Vec::new();
                for (i, _) in iterands.iter().enumerate() {
                    match &explicit[i] {
                        Some((ty, inherited)) => types.push((ty.clone(), *inherited)),
                        None => types.push((implicit.get(i).cloned().unwrap_or_else(pls_integer), false)),
                    }
                }
                // The iterands are variables of the loop, which may not be assigned unless
                // MUTABLE (measured: PLS-00363), and are not seen after it (PLS-00201).
                let variables: Vec<Variable> =
                    iterands.iter().enumerate().map(|(i, it)| for_iterand(it, types[i].0.clone(), types[i].1, it.mutable == Some(true))).collect();
                let labels = s.labels.iter().map(|l| l.text.clone()).collect();
                self.m.frames.push(Frame { labels, variables, ..Frame::default() });
                for (ci, c) in controls.iter().enumerate() {
                    match &c.kind {
                        IterationKind::Stepped { low, high, step } => {
                            let mut ok = self.operand(low, s.at);
                            ok &= self.operand(high, s.at);
                            if let Some(e) = step {
                                ok &= self.operand(e, s.at);
                            }
                            if ok {
                                if types[0].0.family() != Family::Number {
                                    // Measured: FOR i VARCHAR2(2) IN 98..102 is PLS-00863 at i.
                                    let message = "The iterand must have a numeric type.".into();
                                    self.errors.push(Compiled { at: iterands[0].name.at, pls: 863, message, then: ignored.clone() });
                                } else {
                                    // Measured: FOR i IN 1..TRUE and 1..5 BY TRUE are PLS-00862
                                    // where the range begins; 1..DATE '2020-01-01' too.
                                    let exprs = [Some(low), Some(high), step.as_ref()];
                                    let wrong = exprs.iter().flatten().any(|e| family_of(self.m, e).is_some_and(|f| !assignable(f, Family::Number)));
                                    if wrong {
                                        let message = "The type of the iterand is not compatible with an iteration control.".into();
                                        self.errors.push(Compiled { at: c.at, pls: 862, message, then: ignored.clone() });
                                    }
                                }
                            }
                        }
                        IterationKind::Single { expr, .. } => {
                            if c.reverse {
                                // Measured: at the controlling expression, which is where the
                                // control begins, after REVERSE.
                                let message = "REVERSE not allowed in a single expression iteration control.".into();
                                self.errors.push(Compiled { at: c.at, pls: 857, message, then: ignored.clone() });
                            } else if self.operand(expr, s.at) {
                                if unassignable(self.m, expr, &types[0].0) {
                                    let message = "The type of the iterand is not compatible with an iteration control.".into();
                                    self.errors.push(Compiled { at: c.at, pls: 862, message, then: ignored.clone() });
                                }
                            }
                        }
                        IterationKind::ValuesOf(e) | IterationKind::IndicesOf(e) | IterationKind::PairsOf(e) => {
                            if self.operand(e, s.at) {
                                let coll = if ci == 0 {
                                    if first_told {
                                        None
                                    } else {
                                        first_collection.clone()
                                    }
                                } else {
                                    match collection_of(self.m, e) {
                                        Some(Some(c)) => Some(c),
                                        Some(None) => {
                                            let message = COLLECTION_NEEDED.into();
                                            self.errors.push(Compiled { at: Pos::default(), pls: 860, message, then: ignored.clone() });
                                            None
                                        }
                                        None => {
                                            self.refuse(format!("a collection iteration control whose expression is not a collection known before it runs (line {}, column {})", e.at.line, e.at.column));
                                            None
                                        }
                                    }
                                };
                                if let Some(coll) = coll {
                                    let sources: Vec<Type> = match &c.kind {
                                        IterationKind::ValuesOf(_) => vec![coll.element.clone()],
                                        IterationKind::IndicesOf(_) => vec![index_type_of(&coll)],
                                        _ => vec![index_type_of(&coll), coll.element.clone()],
                                    };
                                    // Measured: FOR x DATE IN VALUES OF v and FOR x BOOLEAN IN
                                    // VALUES OF v are PLS-00862 at the control keyword.
                                    let wrong = sources.iter().zip(types.iter()).any(|(from, (to, _))| !assignable(from.family(), to.family()));
                                    if wrong {
                                        let message = "The type of the iterand is not compatible with an iteration control.".into();
                                        self.errors.push(Compiled { at: c.at, pls: 862, message, then: ignored.clone() });
                                    }
                                }
                            }
                        }
                        IterationKind::Query(_) => {}
                    }
                    if let Some(e) = &c.stopping {
                        self.condition(e, s.at);
                    }
                    if let Some(e) = &c.skipping {
                        self.condition(e, s.at);
                    }
                }

                self.loop_body(&s.labels, body);
                self.m.frames.pop();
            }
            // FORALL Statement (LR 23, ch. 14, "FORALL Statement"): the index is an integer variable
            // of the statement alone, which the DML statement sees.
            StatementKind::Forall { index, bounds, save_exceptions, dml } => {
                let ignored = Then::StatementIgnored(s.at);
                let _ = save_exceptions;
                match bounds {
                    ForallBounds::Range { low, high } => {
                        for bound in [low, high] {
                            if self.operand(bound, s.at) && family_of(self.m, bound) == Some(Family::Boolean) {
                                let message = "The type of the iterand is not compatible with an iteration control.".into();
                                self.errors.push(Compiled { at: low.at, pls: 862, message, then: ignored.clone() });
                            }
                        }
                    }
                    ForallBounds::IndicesOf { collection, low, high, at } => {
                        if !self.forall_collection(collection, false, *at) {
                            return;
                        }
                        for bound in [low, high].into_iter().flatten() {
                            if self.operand(bound, s.at) && family_of(self.m, bound) == Some(Family::Boolean) {
                                let message = "The type of the iterand is not compatible with an iteration control.".into();
                                self.errors.push(Compiled { at: bound.at, pls: 862, message, then: ignored.clone() });
                            }
                        }
                    }
                    ForallBounds::ValuesOf { collection, at } => {
                        if !self.forall_collection(collection, true, *at) {
                            return;
                        }
                    }
                }
                let labels = s.labels.iter().map(|l| l.text.clone()).collect();
                self.m.frames.push(Frame { labels, variables: vec![forall_index(index)], ..Frame::default() });
                let old = self.forall_index.replace(index.clone());
                self.sql(dml, s.at);
                self.forall_index = old;
                self.m.frames.pop();
            }
            StatementKind::Exit { label, when, .. } => {
                let ignored = Then::StatementIgnored(s.at);
                if self.loops.is_empty() {
                    self.errors.push(Compiled { at: s.at, pls: 376, message: "illegal EXIT/CONTINUE statement; it must appear inside a loop".into(), then: ignored });
                    return;
                }
                if let Some(l) = label {
                    if !self.loops.iter().any(|ls| ls.contains(&l.text)) {
                        let message = format!("EXIT/CONTINUE label '{}' must label a LOOP statement", l.text);
                        self.errors.push(Compiled { at: s.at, pls: 373, message, then: ignored });
                        return;
                    }
                }
                if let Some(c) = when {
                    self.condition(c, s.at);
                }
            }
            StatementKind::Goto(label) => self.goto(label, s.at),
            // RAISE Statement: `RAISE;` only in a handler (measured: PLS-00367 where it is); an
            // exception which is not declared is PLS-00201, and a variable PLS-00485, at its name.
            StatementKind::Raise(None) => {
                if self.in_handler == 0 {
                    let message = "a RAISE statement with no exception name must be inside an exception handler".into();
                    self.errors.push(Compiled { at: s.at, pls: 367, message, then: Then::StatementIgnored(s.at) });
                }
            }
            StatementKind::Raise(Some(name)) => {
                let shown = name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                let ignored = Then::StatementIgnored(s.at);
                match self.m.named(name) {
                    None => self.errors.push(Compiled { at: name[0].at, pls: 201, message: format!("identifier '{}' must be declared", name[0].text), then: ignored }),
                    Some(Named::Variable(_)) => {
                        self.errors.push(Compiled { at: name[0].at, pls: 485, message: format!("in exception handler, '{shown}' must be an exception name"), then: ignored })
                    }
                    Some(Named::Exception { .. }) => {}
                }
            }
            StatementKind::Call { name, arguments } if self.m.designate_call(name, arguments).is_some() => {
                let d = self.m.designate_call(name, arguments).unwrap();
                self.method_statement(d, s.at);
            }
            StatementKind::Return(value) => {
                let ignored = Then::StatementIgnored(s.at);
                match (self.returns.last().cloned(), value) {
                    // In the anonymous block RETURN; ends the block (measured), and RETURN with a
                    // value is PLS-00372.
                    (None, None) | (Some(Returns::Procedure), None) => {}
                    (None, Some(_)) | (Some(Returns::Procedure), Some(_)) => {
                        self.errors.push(Compiled { at: s.at, pls: 372, message: "In a procedure, RETURN statement cannot contain an expression".into(), then: ignored });
                    }
                    (Some(Returns::Function(_)), None) => {
                        self.errors.push(Compiled { at: s.at, pls: 503, message: "RETURN <value> statement required for this return from function".into(), then: Then::Nothing });
                    }
                    (Some(Returns::Function(want)), Some(v)) => {
                        if self.operand(v, s.at) {
                            let mismatch = match &want {
                                Some(want) => match composite::type_of(self.m, v) {
                                    Some(have) if matches!(want, Type::RefCursor { .. }) || matches!(have, Type::RefCursor { .. }) => !assignable_types(&have, want),
                                    _ => wrong_value(self.m, v, want),
                                },
                                None => false,
                            };
                            if mismatch {
                                self.errors.push(Compiled { at: v.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                            }
                        }
                    }
                }
            }
            StatementKind::Call { name, arguments } => {
                let candidates = self.m.callables(name);
                if !candidates.is_empty() {
                    let ignored = Then::StatementIgnored(s.at);
                    self.user_call(&candidates, name, arguments, name[0].at, ignored, true, false);
                    return;
                }
                // A session function is no procedure (measured: USER, UID, SYS_GUID, USER(),
                // UID(), SYS_GUID() and SYS_CONTEXT('USERENV','SID') as statements are PLS-00221
                // at the name).
                if let Some(f) = session::function_of(self.m, name) {
                    let message = format!("'{}' is not a procedure or is undefined", f.name());
                    self.errors.push(Compiled { at: name[name.len() - 1].at, pls: 221, message, then: Then::StatementIgnored(s.at) });
                    return;
                }
                match time_function(self.m, name) {
                    // Measured, as those of the session.
                    Some(f @ ("SYSDATE" | "CURRENT_DATE" | "SYSTIMESTAMP")) => {
                        let message = format!("'{f}' is not a procedure or is undefined");
                        self.errors.push(Compiled { at: name[name.len() - 1].at, pls: 221, message, then: Then::StatementIgnored(s.at) });
                        return;
                    }
                    Some(f) => return self.refuse(format!("{f} as a statement, whose error was not measured")),
                    None => {}
                }
                // RAISE_APPLICATION_ERROR (LR 23, ch. 12, "RAISE_APPLICATION_ERROR Procedure"),
                // also as DBMS_STANDARD.RAISE_APPLICATION_ERROR (measured): two or three arguments,
                // else PLS-00306 at its name (measured).
                if !is_raise_application_error(name) || self.m.find(name).is_some() {
                    // A procedure which is neither a subprogram of the block nor one of the
                    // packages this unit has (measured: PLS-00201 in the anonymous block and
                    // PLS-00313 in a procedure).
                    if packages::named(self.m, name).is_none() && packages::random_named(self.m, name).is_none() && utl_raw::named(self.m, name).is_none() && dbms_lob::named(self.m, name).is_none() {
                        if name.len() == 2 && self.m.session.stored.has_state(&name[0].text) {
                            self.errors.push(Compiled { at: name[1].at, pls: 302, message: format!("component '{}' must be declared", name[1].text), then: Then::StatementIgnored(s.at) });
                            return;
                        }
                        let first = &name[0];
                        let later = self.later.iter().rev().any(|l| l.iter().any(|n| *n == first.text));
                        let unknown = if later {
                            Unknown { at: first.at, pls: 313, message: format!("'{}' not declared in this scope", first.text) }
                        } else {
                            unknown_name(self.m, name)
                        };
                        self.errors.push(unknown.compiled(Then::StatementIgnored(s.at)));
                        return;
                    }
                    self.package_call(name, arguments, s.at);
                    return;
                }
                if !(2..=3).contains(&arguments.len()) {
                    let message = "wrong number or types of arguments in call to 'RAISE_APPLICATION_ERROR'".into();
                    self.errors.push(Compiled { at: name[0].at, pls: 306, message, then: Then::StatementIgnored(s.at) });
                    return;
                }
                for a in arguments {
                    if !self.operand(a, s.at) {
                        return;
                    }
                }
                let families = arguments.iter().map(|a| family_of(self.m, a)).collect::<Vec<_>>();
                let number_or_text = |f: Option<Family>| matches!(f, None | Some(Family::Number | Family::Text));
                // The message is a VARCHAR2, into which a CLOB goes (PL/SQL User's Guide 10.2, Table 3-1).
                let message = |f: Option<Family>| number_or_text(f) || matches!(f, Some(Family::Lob(LobType::Clob | LobType::Nclob)));
                let clob = |f: Option<&Option<Family>>| matches!(f, Some(Some(Family::Lob(LobType::Clob | LobType::Nclob))));
                if clob(families.first()) || clob(families.get(2)) {
                    // Measured: a CLOB as the number of the error, and as its third argument.
                    self.errors.push(Compiled { at: s.at, pls: 306, message: "wrong number or types of arguments in call to 'RAISE_APPLICATION_ERROR'".into(), then: Then::StatementIgnored(s.at) });
                } else if !number_or_text(families[0]) || !message(families[1]) || families.get(2).is_some_and(|f| f.is_some_and(|f| f != Family::Boolean)) {
                    self.refuse(format!("RAISE_APPLICATION_ERROR with arguments of these types (line {}, column {}), whose error was not measured", s.at.line, s.at.column));
                }
            }
            StatementKind::Assign { target, value } if self.assign_composite(target, value, s.at) => {}
            StatementKind::Assign { target, value } => {
                let ignored = Then::StatementIgnored(s.at);
                // SQLCODE and SQLERRM are functions (measured: SQLCODE := 1 is PLS-00321).
                if let ExprKind::Name(n) = &target.kind {
                    if let Some((f, _)) = sql_function(self.m, n) {
                        let message = format!("expression '{f}' is inappropriate as the left hand side of an assignment statement");
                        self.errors.push(Compiled { at: target.at, pls: 321, message, then: ignored });
                        return;
                    }
                    // Measured: USER := 'x' is PLS-00321 at USER.
                    if let Some(f) = session::function_of(self.m, n) {
                        let message = format!("expression '{}' is inappropriate as the left hand side of an assignment statement", f.name());
                        self.errors.push(Compiled { at: target.at, pls: 321, message, then: ignored });
                        return;
                    }
                }
                if let Some(n) = self.undeclared(target).or_else(|| self.undeclared(value)) {
                    self.errors.push(n.compiled(ignored));
                    return;
                }
                // An exception is no value (measured: N := E is PLS-00382 at E).
                if let ExprKind::Name(n) = &value.kind {
                    if self.m.find(n).is_none() && matches!(self.m.named(n), Some(Named::Exception { .. })) {
                        self.errors.push(Compiled { at: value.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                        return;
                    }
                }
                if !self.no_exception_in(target) || !self.no_exception_in(value) {
                    return;
                }
                self.constants(value, Then::StatementIgnored(s.at));
                self.op_types(value, Then::StatementIgnored(s.at));
                if let ExprKind::Name(n) = &target.kind {
                    let v = self.m.variable(self.m.find(n).unwrap());
                    if v.constant {
                        let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                        self.errors.push(Compiled { at: target.at, pls: 363, message: format!("expression '{shown}' cannot be used as an assignment target"), then: ignored });
                        return;
                    }
                }
                let (to, from) = (family_of(self.m, target), family_of(self.m, value));
                let wrong = match (composite::type_of(self.m, target), composite::type_of(self.m, value)) {
                    (Some(t), Some(v)) if matches!(t, Type::RefCursor { .. }) || matches!(v, Type::RefCursor { .. }) || raw_rowid_mismatch(&t, &v) => !assignable_types(&v, &t),
                    (Some(t), _) => wrong_value(self.m, value, &t),
                    _ => to.is_some_and(|to| from.is_some_and(|from| !assignable(from, to))),
                };
                let not_null = match &target.kind {
                    ExprKind::Name(n) => self.m.find(n).is_some_and(|p| self.m.variable(p).not_null),
                    _ => false,
                };
                if wrong || not_null && from.is_none() {
                    // A dotted name is told at its last name (measured on Oracle Database Free
                    // 23.26.4: `X := R.RID` of a ROWID field into a RAW at RID).
                    let at = match &value.kind {
                        // Measured: CAST(NULL AS BOOLEAN) in parentheses.
                        ExprKind::Cast { .. } if casts_to_boolean(value) => begins(value),
                        ExprKind::Name(n) if n.len() > 1 => n.last().map_or(value.at, |n| n.at),
                        // Measured: the operator of a comparison, as for PLS-00363 ([`shown_at`]).
                        ExprKind::Binary { op: Binary::Equal | Binary::NotEqual | Binary::Less | Binary::Greater | Binary::LessEqual | Binary::GreaterEqual, op_at, .. } if value.parentheses.is_empty() => *op_at,
                        _ => value.at,
                    };
                    self.errors.push(Compiled { at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                }
            }
        }
    }
}

/// A datetime which is no value of Oracle, or no value which this does yet.
fn outside(e: crate::datetime::Outside, at: Pos) -> Stop {
    match e {
        crate::datetime::Outside::Year => raised(1841, "ORA-01841: (full) year must be between -4713 and +9999, and not be 0", at),
        crate::datetime::Outside::BeforeChrist => not_yet("dates before Christ, about which Oracle Database Free 23.26 is not the same with itself, and which no page explains (SQL Language Reference 12.2 to 26, Using Julian Days and Table 2-4, give only the range from 4712 BC and the astronomical years of the Julian days; docs/evidence/plsql.md)"),
    }
}

fn datetime_value(dt: DateTime, timestamp: bool, at: Pos) -> Done<Value> {
    let dt = dt.checked().map_err(|e| outside(e, at))?;
    // A TIMESTAMP which no variable holds keeps nine digits of its fraction (measured: TO_CHAR of
    // a TIMESTAMP literal with FF writes nine).
    Ok(if timestamp { Value::Timestamp(Stamp::plain(dt)) } else { Value::Date(dt) })
}

/// The time zone of the session, in minutes from UTC, or the refusal of a region.
fn session_zone() -> Result<i32, Stop> {
    zones::session().offset.map_err(|why| not_yet(&why))
}

/// The instant in UTC of a TIMESTAMP: for WITH LOCAL TIME ZONE it is its value; for WITH TIME ZONE
/// the wall clock of its offset; for TIMESTAMP the wall clock of the session's time zone (measured
/// on Oracle Database Free 23.26.4: comparing a TIMESTAMP with a TIMESTAMP WITH TIME ZONE takes
/// the session's zone, and SYS_EXTRACT_UTC of a TIMESTAMP too).
fn stamp_utc(st: &Stamp) -> Result<DateTime, Stop> {
    match st.zone {
        Zone::Local => Ok(st.at),
        Zone::Offset(o) => Ok(zones::to_utc(st.at, o)),
        Zone::None => Ok(zones::to_utc(st.at, session_zone()?)),
    }
}

/// The wall clock of a TIMESTAMP as it shows: its own, or in the session's time zone for
/// WITH LOCAL TIME ZONE; and what writes its time zone.
fn stamp_wall(st: &Stamp) -> Result<(DateTime, convert::ZoneFormat), Stop> {
    match st.zone {
        Zone::None => Ok((st.at, convert::ZoneFormat::Plain)),
        Zone::Offset(o) => Ok((st.at, convert::ZoneFormat::Offset(o))),
        Zone::Local => {
            let s = session_zone()?;
            Ok((zones::from_utc(st.at, s), convert::ZoneFormat::Local(s)))
        }
    }
}

/// A TIMESTAMP as the conversion to text writes it: with the default format of its kind, the
/// session's zone for WITH LOCAL TIME ZONE, and with the digits of its fraction.
fn stamp_text(st: &Stamp, at: Pos) -> Done<String> {
    let nls = Nls::session();
    let (wall, zf) = stamp_wall(st)?;
    let fmt = match st.zone {
        Zone::Offset(_) => convert::timestamp_tz_format(),
        _ => convert::timestamp_format(),
    };
    convert::format_datetime_zone(&wall, &fmt, Some(st.digits), &nls, zf).map_err(|l| lost(l, at))
}

/// A TIMESTAMP of an expression whose value is a wall clock (an interval added or months): nine
/// digits of the fraction (measured: a TIMESTAMP(3) plus an interval writes nine).
fn stamp_value(st: Stamp, at: Pos) -> Done<Value> {
    let _ = st.at.checked().map_err(|e| outside(e, at))?;
    Ok(Value::Timestamp(st))
}

fn numeric(v: &Value) -> Option<Number> {
    match v {
        Value::Number(n) => Some(n.clone()),
        Value::Integer(i, _) => Some(Number::from_i32(*i)),
        _ => None,
    }
}

/// An integer of a NUMBER, or what is refused: the fraction of a month or of a nanosecond which
/// INTERVAL * NUMBER and / NUMBER may give, as no page tells how Oracle rounds it.
fn whole(n: Number, what: &str) -> Done<i128> {
    match n.as_integer() {
        Some(i) => Ok(i as i128),
        None => Err(not_yet(&format!("{what} which is not a whole number of its unit, whose rounding no page tells"))),
    }
}

fn seconds_value(sign: i64, sec: u32, nanos: i64) -> Value {
    let mut text = sec.to_string();
    if nanos != 0 {
        let frac = format!("{nanos:09}");
        text.push('.');
        text.push_str(frac.trim_end_matches('0'));
    }
    if sign < 0 {
        text.insert(0, '-');
    }
    Value::Number(Number::parse(&text).expect("seconds are a number"))
}

/// EXTRACT(field FROM value) (SQL Language Reference 23, ch. 7, EXTRACT; measured on Oracle
/// Database Free 23.26.4: a negative interval has every field negative, and SECOND keeps the
/// fraction of a second).
/// EXTRACT(field FROM value). Measured on Oracle Database Free 23.26.4: of a TIMESTAMP WITH TIME
/// ZONE the fields YEAR to SECOND are those of the instant in UTC (a value of 2024-03-01 01:30
/// +05:30 has month 2, day 29 and hour 20), EXTRACT(TIMEZONE_HOUR FROM it) is the hours of its
/// own offset with the sign (-3 and -30 for -03:30), and TIMEZONE_REGION and TIMEZONE_ABBR are
/// UNKNOWN and UNK; of a TIMESTAMP WITH LOCAL TIME ZONE they are those of the session's zone,
/// whose offset TIMEZONE_HOUR and TIMEZONE_MINUTE are.
fn extract_value(field: &str, value: Value, _at: Pos) -> Done<Value> {
    if value.is_null_like() {
        return Ok(Value::Null);
    }
    let field = field.to_ascii_uppercase();
    let number = |text: String| Value::Number(Number::parse(&text).expect("an extracted field is a number"));
    match value {
        Value::Date(d) => {
            let (y, m, day) = d.ymd();
            match field.as_str() {
                "YEAR" => Ok(number(y.to_string())),
                "MONTH" => Ok(number(m.to_string())),
                "DAY" => Ok(number(day.to_string())),
                _ => Err(not_yet("this field of EXTRACT from a DATE")),
            }
        }
        Value::Timestamp(st) => {
            let (wall, offset) = match st.zone {
                Zone::None => (st.at, None),
                Zone::Offset(o) => (zones::to_utc(st.at, o), Some(o)),
                Zone::Local => {
                    let s = session_zone()?;
                    (zones::from_utc(st.at, s), Some(s))
                }
            };
            let (y, m, day) = wall.ymd();
            let (h, mi, s, ns) = wall.hmsn();
            match field.as_str() {
                "YEAR" => Ok(number(y.to_string())),
                "MONTH" => Ok(number(m.to_string())),
                "DAY" => Ok(number(day.to_string())),
                "HOUR" => Ok(number(h.to_string())),
                "MINUTE" => Ok(number(mi.to_string())),
                "SECOND" => Ok(seconds_value(1, s, ns)),
                "TIMEZONE_HOUR" => match offset {
                    Some(o) => Ok(number((if o < 0 { -1 } else { 1 } * (o.abs() / 60) as i64).to_string())),
                    None => Err(not_yet("TIMEZONE_HOUR of a TIMESTAMP without a time zone")),
                },
                "TIMEZONE_MINUTE" => match offset {
                    Some(o) => Ok(number((if o < 0 { -1 } else { 1 } * (o.abs() % 60) as i64).to_string())),
                    None => Err(not_yet("TIMEZONE_MINUTE of a TIMESTAMP without a time zone")),
                },
                "TIMEZONE_REGION" => Ok(Value::text("UNKNOWN".into())),
                "TIMEZONE_ABBR" => Ok(Value::text("UNK".into())),
                _ => Err(not_yet("this field of EXTRACT from a TIMESTAMP")),
            }
        }
        Value::YearMonth(months) => {
            let sign = if months < 0 { -1 } else { 1 };
            let a = months.unsigned_abs();
            match field.as_str() {
                "YEAR" => Ok(number((sign * (a / 12) as i64).to_string())),
                "MONTH" => Ok(number((sign * (a % 12) as i64).to_string())),
                _ => Err(not_yet("this field of EXTRACT from an INTERVAL YEAR TO MONTH")),
            }
        }
        Value::DaySecond(nanos) => {
            use crate::datetime::{NANOS_PER_DAY, NANOS_PER_SECOND};
            let sign = if nanos < 0 { -1 } else { 1 };
            let a = nanos.unsigned_abs();
            let day = NANOS_PER_DAY as u128;
            let hour = 3600 * NANOS_PER_SECOND as u128;
            let minute = 60 * NANOS_PER_SECOND as u128;
            let second = NANOS_PER_SECOND as u128;
            match field.as_str() {
                "DAY" => Ok(number((sign * (a / day) as i64).to_string())),
                "HOUR" => Ok(number((sign * ((a % day) / hour) as i64).to_string())),
                "MINUTE" => Ok(number((sign * ((a % hour) / minute) as i64).to_string())),
                "SECOND" => {
                    let rem = a % minute;
                    let sec = (rem / second) as u32;
                    let ns = (rem % second) as i64;
                    Ok(seconds_value(sign, sec, ns))
                }
                _ => Err(not_yet("this field of EXTRACT from an INTERVAL DAY TO SECOND")),
            }
        }
        _ => Err(not_yet("EXTRACT of this value")),
    }
}

/// Whether a DATE or a TIMESTAMP has no time zone of its own: the session's offset cancels
/// between two of them.
fn is_plain_dt(v: &Value) -> bool {
    matches!(v, Value::Date(_)) || matches!(v, Value::Timestamp(Stamp { zone: Zone::None, .. }))
}

/// The instant in UTC of a DATE or a TIMESTAMP: a DATE in the session's time zone.
fn datetime_utc(v: &Value) -> Result<DateTime, Stop> {
    match v {
        Value::Date(d) => Ok(zones::to_utc(*d, session_zone()?)),
        Value::Timestamp(st) => stamp_utc(st),
        _ => Err(Stop::Refused("a value which is no DATE or TIMESTAMP".into())),
    }
}

/// The arithmetic of datetimes and intervals, by Table 2-5 of the SQL Language Reference 23
/// (2-23): `None` if neither operand is one.
fn datetime_arithmetic(op: Binary, x: &Value, y: &Value, at: Pos) -> Option<Done<Value>> {
    use crate::datetime::NANOS_PER_SECOND;
    use Value::{Date, DaySecond, Timestamp, YearMonth};
    let is_dt = |v: &Value| matches!(v, Date(_) | Timestamp(..) | YearMonth(_) | DaySecond(_));
    if !is_dt(x) && !is_dt(y) {
        return None;
    }
    let minus = op == Binary::Minus;
    let result = (|| -> Done<Value> {
        match (op, x, y) {
            // A number of days, to the nearest second; a TIMESTAMP is a DATE first and loses the
            // fraction of its second, and the result is a DATE ("Oracle internally converts
            // timestamp values to date values", 2-22). Measured: a TIMESTAMP WITH TIME ZONE of
            // 10-MAR-24 01:30 +05:30 plus 1 is 11-MAR-24, its wall date (11-MAR-24).
            // A BINARY_FLOAT or a BINARY_DOUBLE is a NUMBER first (measured: DATE + 1.5d is 12:00
            // of the next day, DATE + 0.1d two hours and 24 minutes, and NaN is ORA-06502, an
            // infinity or too many days ORA-01841).
            (Binary::Plus | Binary::Minus, Date(_) | Timestamp(_), n) | (Binary::Plus, n, Date(_) | Timestamp(_)) if numeric(n).is_some() || binary::is_binary(n) => {
                let days = match n {
                    Value::Float(_) | Value::Double(_) => {
                        let x = binary::as_double(n, at)?;
                        if x.is_nan() {
                            return Err(value_error(None, at));
                        }
                        if x.is_infinite() {
                            return Err(outside(crate::datetime::Outside::Year, at));
                        }
                        binary::to_number(n, at)?
                    }
                    _ => numeric(n).unwrap_or(Number::ZERO),
                };
                let seconds = days_as_seconds(&days).ok_or_else(|| outside(crate::datetime::Outside::Year, at))?;
                let seconds = if minus { -seconds } else { seconds };
                let wall = match (x, y) {
                    (Date(d), _) | (_, Date(d)) => *d,
                    (Timestamp(st), _) | (_, Timestamp(st)) => cast_wall(st)?,
                    _ => unreachable!(),
                };
                datetime_value(DateTime::from_instant(wall.whole_seconds().instant() + seconds * NANOS_PER_SECOND), false, at)
            }
            (Binary::Minus, Date(a), Date(b)) => Ok(Value::Number(nanos_as_days(a.instant() - b.instant()))),
            // A DATE or TIMESTAMP minus a DATE or TIMESTAMP: the wall clocks when neither has an
            // offset (the session's cancels between them), the instants otherwise.
            (Binary::Minus, a, b) if is_plain_dt(a) && is_plain_dt(b) => {
                let at_of = |v: &Value| match v {
                    Date(d) => d.instant(),
                    Timestamp(st) => st.at.instant(),
                    _ => unreachable!(),
                };
                Ok(DaySecond(at_of(a) - at_of(b)))
            }
            (Binary::Minus, a, b) if matches!(a, Date(_) | Timestamp(_)) && matches!(b, Date(_) | Timestamp(_)) => {
                Ok(DaySecond(datetime_utc(a)?.instant() - datetime_utc(b)?.instant()))
            }
            (Binary::Plus | Binary::Minus, Date(_) | Timestamp(_), YearMonth(m)) | (Binary::Plus, YearMonth(m), Date(_) | Timestamp(_)) => {
                let m = if minus { -m } else { *m };
                let move_months = |d: DateTime| {
                    d.plus_months(m).map_err(|e| match e {
                        crate::datetime::Months::NotInMonth => raised(1839, "ORA-01839: date not valid for month specified", at),
                        crate::datetime::Months::Gap => not_yet("months added into the days 1582-10-05 to 1582-10-14, which Oracle keeps as they are with the Julian day of other days (docs/evidence/plsql.md)"),
                    })
                };
                let stamp = match (x, y) {
                    (Timestamp(st), _) | (_, Timestamp(st)) => Some(*st),
                    _ => None,
                };
                match stamp {
                    None => {
                        let d = match (x, y) {
                            (Date(d), _) | (_, Date(d)) => *d,
                            _ => unreachable!(),
                        };
                        datetime_value(move_months(d)?, false, at)
                    }
                    // A TIMESTAMP keeps its zone; WITH LOCAL TIME ZONE adds the months to its
                    // session's wall clock.
                    Some(st) => match st.zone {
                        Zone::None | Zone::Offset(_) => stamp_value(Stamp { at: move_months(st.at)?, zone: st.zone, digits: 9 }, at),
                        Zone::Local => {
                            let s = session_zone()?;
                            let moved = move_months(zones::from_utc(st.at, s))?;
                            stamp_value(Stamp { at: zones::to_utc(moved, s), zone: Zone::Local, digits: 9 }, at)
                        }
                    },
                }
            }
            (Binary::Plus | Binary::Minus, Date(_) | Timestamp(_), DaySecond(n)) | (Binary::Plus, DaySecond(n), Date(_) | Timestamp(_)) => {
                let n = if minus { -n } else { *n };
                let stamp = match (x, y) {
                    (Timestamp(st), _) | (_, Timestamp(st)) => Some(*st),
                    _ => None,
                };
                match stamp {
                    None => {
                        if n % NANOS_PER_SECOND != 0 {
                            return Err(not_yet("a DATE and an interval with a fraction of a second, whose DATE no page tells"));
                        }
                        let d = match (x, y) {
                            (Date(d), _) | (_, Date(d)) => *d,
                            _ => unreachable!(),
                        };
                        datetime_value(DateTime::from_instant(d.instant() + n), false, at)
                    }
                    // A TIMESTAMP keeps its zone, and the result has nine digits of its fraction
                    // (measured: a TIMESTAMP(3) plus INTERVAL '1' SECOND writes nine).
                    Some(st) => stamp_value(Stamp { at: DateTime::from_instant(st.at.instant() + n), zone: st.zone, digits: 9 }, at),
                }
            }
            (Binary::Plus | Binary::Minus, YearMonth(a), YearMonth(b)) => Ok(YearMonth(if minus { a - b } else { a + b })),
            (Binary::Plus | Binary::Minus, DaySecond(a), DaySecond(b)) => Ok(DaySecond(if minus { a - b } else { a + b })),
            (Binary::Times | Binary::Divide, YearMonth(_) | DaySecond(_), n) | (Binary::Times, n, YearMonth(_) | DaySecond(_)) if numeric(n).is_some() || binary::is_binary(n) => {
                let factor = match n {
                    Value::Float(_) | Value::Double(_) => binary::to_number(n, at)?,
                    _ => numeric(n).unwrap_or(Number::ZERO),
                };
                let (units, ym) = match (x, y) {
                    (YearMonth(m), _) | (_, YearMonth(m)) => (*m as i128, true),
                    (DaySecond(n), _) | (_, DaySecond(n)) => (*n, false),
                    _ => unreachable!(),
                };
                let units = Number::parse(&units.to_string()).expect("an integer");
                let r = match op {
                    Binary::Times => units.mul(&factor),
                    _ => units.div(&factor),
                };
                let r = match r {
                    Ok(r) => r,
                    Err(crate::number::Arithmetic::DivideByZero) => return Err(raised(1476, "ORA-01476: divisor is equal to zero", at)),
                    Err(_) => return Err(raised(1426, "ORA-01426: numeric overflow", at)),
                };
                Ok(if ym { YearMonth(whole(r, "an interval of months")? as i64) } else { DaySecond(whole(r, "an interval of nanoseconds")?) })
            }
            _ => Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
        }
    })();
    Some(result)
}

/// Arithmetic on two values which are not NULL: of PLS_INTEGERs with the hardware integers
/// (measured: 2147483647 + 1 is ORA-01426; SIMPLE_INTEGER wraps), of NUMBERs as Oracle keeps
/// them; with a NUMBER it is NUMBER. `/` is always NUMBER, and `**` too (measured: 7 / 2 is
/// 3.5 for PLS_INTEGERs, and 2 ** -1 is 0.5); MOD of two integers is an integer.
fn arithmetic(op: Binary, x: Value, y: Value, at: Pos) -> Done<Value> {
    if let Some(r) = datetime_arithmetic(op, &x, &y, at) {
        return r;
    }
    if let Some(r) = binary::arithmetic(op, &x, &y, at) {
        return r;
    }
    use Value::{Integer as Int, Number as Num};
    match (x, y) {
        (Int(a, wa), Int(b, wb)) if matches!(op, Binary::Plus | Binary::Minus | Binary::Times | Binary::Modulo) => {
            let wrap = wa || wb;
            match op {
                Binary::Modulo => {
                    let r = if b == 0 { a } else { a.checked_rem(b).unwrap_or(0) };
                    Ok(Int(r, wrap))
                }
                _ => {
                    let r: i64 = match op {
                        Binary::Plus => a as i64 + b as i64,
                        Binary::Minus => a as i64 - b as i64,
                        _ => a as i64 * b as i64,
                    };
                    if wrap {
                        Ok(Int(r as i32, true))
                    } else if (i32::MIN as i64..=i32::MAX as i64).contains(&r) {
                        Ok(Int(r as i32, false))
                    } else {
                        Err(raised(1426, "ORA-01426: numeric overflow", at))
                    }
                }
            }
        }
        (x, y) => {
            let to_number = |v: Value| -> Done<Number> {
                match v {
                    Num(n) => Ok(n),
                    Int(i, _) => Ok(Number::from_i32(i)),
                    _ => Err(not_yet("arithmetic on operands which are not both numeric (implicit conversions)")),
                }
            };
            let (a, b) = (to_number(x)?, to_number(y)?);
            let r = match op {
                Binary::Plus => a.add(&b),
                Binary::Minus => a.sub(&b),
                Binary::Times => a.mul(&b),
                Binary::Divide => a.div(&b),
                Binary::Modulo => a.modulo(&b),
                // An overflow of ** is ORA-06502, not ORA-01426 (measured: 10**127).
                Binary::Power => a.pow(&b).map_err(|e| if e == Arithmetic::Overflow { Arithmetic::Invalid } else { e }),
                _ => unreachable!(),
            };
            match r {
                Ok(n) => Ok(Num(n)),
                Err(Arithmetic::Overflow) => Err(raised(1426, "ORA-01426: numeric overflow", at)),
                Err(Arithmetic::DivideByZero) => Err(raised(1476, "ORA-01476: divisor is equal to zero", at)),
                Err(Arithmetic::Invalid) => Err(value_error(None, at)),
            }
        }
    }
}

/// A NUMBER as a PLS_INTEGER: rounded half away from zero; out of the range of PLS_INTEGER is
/// ORA-01426 (measured: NUMBER 2147483648, 1e20, and 2147483647 + 1.5 into PLS_INTEGER).
fn to_pls_integer(n: &Number, wrap: bool, at: Pos) -> Done<i32> {
    if wrap {
        return Ok(n.wrapping_i32());
    }
    match n.round_scale(0).as_integer() {
        Some(v) if (i32::MIN as i64..=i32::MAX as i64).contains(&v) => Ok(v as i32),
        _ => Err(raised(1426, "ORA-01426: numeric overflow", at)),
    }
}

/// A truth value of three-valued logic: `None` is NULL, which a NOT turns into itself.
fn boolean(value: Option<bool>, not: bool) -> Value {
    match value.map(|b| b != not) {
        Some(b) => Value::Boolean(b),
        None => Value::Null,
    }
}

/// value IS NAN or value IS INFINITE: NULL for NULL, the test of the binary float, FALSE for a
/// NUMBER (which has neither), and for a text the conversion to a NUMBER, as Oracle does
/// (measured: 'NaN' IS NAN is ORA-06502 character to number conversion error, '1.5' IS NAN FALSE).
fn is_special(v: Value, nan: bool, not: bool, at: Pos) -> Done<Value> {
    if v.is_null_like() {
        return Ok(Value::Null);
    }
    let yes = match &v {
        Value::Float(f) => if nan { f.is_nan() } else { f.is_infinite() },
        Value::Double(d) => if nan { d.is_nan() } else { d.is_infinite() },
        Value::Integer(..) | Value::Number(_) => false,
        v if v.text_of().is_some() => {
            let t = v.text_of().unwrap_or_default();
            convert::parse_number(t, &Nls::session()).map_err(|l| lost(l, at))?;
            false
        }
        _ => return Err(not_yet("IS NAN or IS INFINITE of this value")),
    };
    Ok(Value::Boolean(yes != not))
}

/// A conversion which failed, as the exception of the block.
fn lost(l: convert::Lost, at: Pos) -> Stop {
    match l {
        convert::Lost::Value(Some(detail)) => value_error(Some(detail), at),
        convert::Lost::Value(None) => value_error(None, at),
        convert::Lost::Ora(code, message) => raised(code, message, at),
        convert::Lost::NotYet(what) => not_yet(&what),
    }
}

/// A text as the other value's kind, when compared with a NUMBER, a DATE or a TIMESTAMP: "When
/// comparing a character value with a numeric value, Oracle converts the character data to a
/// numeric value ... with a DATE value ... to DATE" (SQL Language Reference 23, Implicit Data Type
/// Conversion Rules, 2-59). `None` if they are not such a pair.
fn as_other(text: &Value, other: &Value, at: Pos) -> Option<Done<Value>> {
    let t = text.text_of()?;
    let nls = Nls::session();
    match other {
        Value::Number(_) | Value::Integer(..) => Some(convert::parse_number(t, &nls).map(Value::Number).map_err(|l| lost(l, at))),
        // A text compared with a TIMESTAMP WITH TIME ZONE is read with its default format
        // (measured: TIMESTAMP '2024-01-01 00:00:00 +01:00' = '01-JAN-24 12.00.00.000000 AM +01:00').
        Value::Timestamp(st) if matches!(st.zone, Zone::Offset(_)) => Some(parse_tz_text(t, at).map(|(d, offset)| Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: 9 }))),
        // A text compared with a TIMESTAMP WITH LOCAL TIME ZONE is read as one (measured: l =
        // '10-MAR-24 03.30.00.000000 AM' is TRUE in a session at +02:00 for l of 01:30 UTC).
        Value::Timestamp(Stamp { zone: Zone::Local, .. }) => Some(parse_ltz_text(t, at).map(|utc| Value::Timestamp(Stamp { at: utc, zone: Zone::Local, digits: 9 }))),
        Value::Date(_) | Value::Timestamp(..) => {
            Some(convert::parse_datetime(t, &convert::date_format(), &nls).map(|d| Value::Date(d.whole_seconds())).map_err(|l| lost(l, at)))
        }
        _ => None,
    }
}

/// The order of two texts: blank-padded if both are CHAR or both NCHAR, nonpadded otherwise (LR 23,
/// Value Comparisons, 4-24), in the database character set (T0455). A national text keeps its own.
fn text_order(a: &str, b: &str, padded: bool, any_national: bool) -> Done<std::cmp::Ordering> {
    use std::cmp::Ordering;
    let padded_bytes = |a: &[u8], b: &[u8]| -> Ordering {
        let n = a.len().max(b.len());
        (0..n).map(|i| a.get(i).copied().unwrap_or(b' ').cmp(&b.get(i).copied().unwrap_or(b' '))).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal)
    };
    if crate::charset::other().is_some() && !(a.is_ascii() && b.is_ascii()) && !any_national {
        let (a, b) = (text_encoded(a)?, text_encoded(b)?);
        return Ok(if padded { padded_bytes(&a, &b) } else { a.cmp(&b) });
    }
    if padded {
        Ok(padded_bytes(a.as_bytes(), b.as_bytes()))
    } else {
        Ok(a.as_bytes().cmp(b.as_bytes()))
    }
}

/// A CLOB or an NCLOB as a text for a comparison, ORA-22275 when freed; `None` for a value which is
/// not a text.
fn compared_text(v: &Value, at: Pos) -> Done<Option<(String, bool)>> {
    match v {
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => {
            if !l.valid {
                return Err(dbms_lob::freed_lob(at));
            }
            Ok(Some((dbms_lob::units_text(&l.units), l.kind == LobType::Nclob)))
        }
        Value::Text(s) | Value::Char(s) => Ok(Some((s.clone(), false))),
        Value::NText(s) | Value::NChar(s) => Ok(Some((s.clone(), true))),
        _ => Ok(None),
    }
}

/// The order of two values which are not NULL, with the implicit conversions of a comparison.
fn order(x: &Value, y: &Value, at: Pos) -> Done<std::cmp::Ordering> {
    if functions::is_char_lob(x) || functions::is_char_lob(y) {
        // PL/SQL compares a CLOB as a text (PL/SQL Language Reference 19, ch. 3, Comparison
        // Operators), nonpadded and binary (measured: C = 'banana ' is FALSE, C = Q, C = N).
        let a = compared_text(x, at)?;
        let b = compared_text(y, at)?;
        return match (a, b) {
            (Some((ta, na)), Some((tb, nb))) => text_order(&ta, &tb, false, na || nb),
            _ => Err(not_yet("a comparison of a CLOB or an NCLOB with a value which is not a text was not measured. Put the value into a VARCHAR2 first")),
        };
    }
    if let Some(r) = binary::order(x, y, at) {
        return r;
    }
    if x.text_of().is_some() && !matches!(y, Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) | Value::Null) {
        if let Some(r) = as_other(x, y, at) {
            return order(&r?, y, at);
        }
    }
    if y.text_of().is_some() && !matches!(x, Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) | Value::Null) {
        if let Some(r) = as_other(y, x, at) {
            return order(x, &r?, at);
        }
    }
    Ok(match (x, y) {
        (Value::Number(a), Value::Number(b)) => a.cmp(b),
        (Value::Number(a), Value::Integer(b, _)) => a.cmp(&Number::from_i32(*b)),
        (Value::Integer(a, _), Value::Number(b)) => Number::from_i32(*a).cmp(b),
        (Value::Integer(a, _), Value::Integer(b, _)) => a.cmp(b),
        // TRUE is greater than FALSE (LR 23, BOOLEAN Comparisons, 3-39).
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        // A DATE, a TIMESTAMP, a TIMESTAMP WITH TIME ZONE and a TIMESTAMP WITH LOCAL TIME ZONE
        // by the instant which they are (measured: DATE '2024-01-31' = TIMESTAMP '2024-01-31
        // 00:00:00'; TIMESTAMP '2024-03-09 22:00:00' = TIMESTAMP '2024-03-09 22:00:00 +05:30'
        // with the session at +02:00; the session's offset cancels between two which have none).
        (a, b) if is_plain_dt(a) && is_plain_dt(b) => {
            let at_of = |v: &Value| match v {
                Value::Date(d) => d.instant(),
                Value::Timestamp(st) => st.at.instant(),
                _ => unreachable!(),
            };
            at_of(x).cmp(&at_of(y))
        }
        (Value::Date(_) | Value::Timestamp(_), Value::Date(_) | Value::Timestamp(_)) => {
            datetime_utc(x)?.instant().cmp(&datetime_utc(y)?.instant())
        }
        (Value::YearMonth(a), Value::YearMonth(b)) => a.cmp(b),
        (Value::DaySecond(a), Value::DaySecond(b)) => a.cmp(b),
        (x, y) if x.text_of().is_some() && y.text_of().is_some() => {
            let (a, b) = (x.text_of().unwrap_or_default(), y.text_of().unwrap_or_default());
            // Blank-padded when both are CHAR, which text literals are; nonpadded when one is
            // a VARCHAR2 (LR 23, Value Comparisons, 4-24; SQL Language Reference 23, Text
            // Literals, 2-62). The order is that of the binary values (LR 23, Character
            // Comparisons, 3-39), in the database character set (T0455): those of its bytes there.
            let padded = matches!(x, Value::Char(_) | Value::NChar(_)) && matches!(y, Value::Char(_) | Value::NChar(_));
            return text_order(a, b, padded, x.national() || y.national());
        }
        _ => return Err(not_yet("a comparison between values which are not of one family (implicit conversions)")),
    })
}

/// A comparison of two values: TRUE, FALSE, or NULL when one is NULL ("Any comparison with NULL
/// returns NULL", LR 23, BOOLEAN Comparisons, 3-39).
fn compare(op: Binary, x: &Value, y: &Value, at: Pos) -> Done<Value> {
    if matches!(x, Value::Collection(_)) || matches!(y, Value::Collection(_)) {
        return collections::equal(op, x, y, at);
    }
    if x.is_null_like() || y.is_null_like() {
        return Ok(Value::Null);
    }
    let o = order(x, y, at)?;
    use std::cmp::Ordering::*;
    Ok(Value::Boolean(match op {
        Binary::Equal => o == Equal,
        Binary::NotEqual => o != Equal,
        Binary::Less => o == Less,
        Binary::Greater => o == Greater,
        Binary::LessEqual => o != Greater,
        Binary::GreaterEqual => o != Less,
        _ => return Err(Stop::Refused("a comparison operator which is not one".into())),
    }))
}

/// LIKE: `%` is any characters, `_` one character, and the escape character before either is
/// that character itself (LR 23, LIKE Operator, 3-33). Case-sensitive.
fn like(text: &str, pattern: &str, escape: Option<char>) -> bool {
    enum Token {
        Any,
        One,
        Literal(char),
    }
    let mut tokens = Vec::new();
    let p: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < p.len() {
        let c = p[i];
        if escape == Some(c) && i + 1 < p.len() {
            tokens.push(Token::Literal(p[i + 1]));
            i += 2;
            continue;
        }
        tokens.push(match c {
            '%' if escape != Some(c) => Token::Any,
            '_' => Token::One,
            _ => Token::Literal(c),
        });
        i += 1;
    }
    let t: Vec<char> = text.chars().collect();
    let (n, m) = (t.len(), tokens.len());
    let mut dp = vec![vec![false; m + 1]; n + 1];
    dp[0][0] = true;
    for j in 1..=m {
        dp[0][j] = matches!(tokens[j - 1], Token::Any) && dp[0][j - 1];
    }
    for i in 1..=n {
        for j in 1..=m {
            dp[i][j] = match tokens[j - 1] {
                Token::Any => dp[i][j - 1] || dp[i - 1][j],
                Token::One => dp[i - 1][j - 1],
                Token::Literal(c) => dp[i - 1][j - 1] && t[i - 1] == c,
            };
        }
    }
    dp[n][m]
}

/// The length of a text for a variable of this size in bytes of the database character set, or
/// in characters with `chars` (`CHAR(n CHAR)`, `VARCHAR2(n CHAR)`), in that unit; or ORA-06502
/// "character string buffer too small" (LR 23, 4-22). A CHAR or VARCHAR2 has 32,767 bytes at
/// most "whether you specify the maximum size in characters or bytes" (LR 23, 4-23, "Declaring
/// Variables for Multibyte Characters").
fn check_text(t: &str, size: u32, chars: bool, at: Pos) -> Done<usize> {
    let bytes = text_bytes(t)?;
    let n = if chars { t.chars().count() } else { bytes };
    if n > size as usize || bytes > MAX_TEXT_BYTES {
        return Err(value_error(Some("character string buffer too small"), at));
    }
    Ok(n)
}

/// The bytes of a CHAR or VARCHAR2 at most (LR 23, 4-23).
const MAX_TEXT_BYTES: usize = 32767;

/// `||` where an operand is a LOB: a temporary CLOB or NCLOB of the characters of both (SQL Language Reference 19, ch. 4, Concatenation
/// Operator); "null can result only from the concatenation of two null strings". `kind` is what the compilation knows
/// ([`concatenated_lob`], which tells when it is an NCLOB). Where each LOB is NULL, the result is the text of the other operand, which
/// goes wherever a CLOB of the same characters does.
fn concatenated_clob(kind: Option<LobType>, operands: [&Value; 2], at: Pos) -> Done<Value> {
    if operands.iter().any(|v| matches!(v, Value::Lob(l) if matches!(l.kind, LobType::Blob | LobType::Bfile))) {
        return Err(not_yet("a BLOB beside ||"));
    }
    let Some(kind) = kind else {
        return Err(not_yet("a CLOB beside || which is no variable, no value of a function and no other ||. Put it into a variable of CLOB first"));
    };
    let national = kind == LobType::Nclob || operands.iter().any(|v| v.national() || matches!(v, Value::Lob(l) if l.kind == LobType::Nclob));
    let kind = if national { LobType::Nclob } else { LobType::Clob };
    let mut units = Vec::new();
    for v in operands {
        match v {
            v if v.is_null_like() => {}
            Value::Lob(l) if !l.valid => return Err(dbms_lob::freed_lob(at)),
            Value::Lob(l) => units.extend_from_slice(&l.units),
            v => units.extend(as_text(v, at)?.chars().map(u32::from)),
        }
    }
    // A CLOB which has no characters and is not NULL beside nothing is a CLOB without characters (measured).
    if operands.iter().all(|v| v.is_null_like()) {
        return Ok(Value::Null);
    }
    Ok(Value::Lob(Lob { kind, units, open: None, temp: true, valid: true }))
}

/// The text of dynamic SQL, "string literal, string variable, or string expression" of the type "CHAR, VARCHAR2, or CLOB" (LR 19, ch. 14,
/// "EXECUTE IMMEDIATE Statement" and "OPEN FOR Statement"). A CLOB can be longer than a VARCHAR2.
fn dynamic_text(v: &Value, at: Pos) -> Done<String> {
    match v {
        Value::Lob(l) if !l.valid => Err(dbms_lob::freed_lob(at)),
        // An NCLOB too (measured).
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => Ok(dbms_lob::units_text(&l.units)),
        Value::Lob(_) => Err(not_yet("a BLOB as dynamic SQL, which the PL/SQL Language Reference 19 does not name")),
        v => as_text(v, at),
    }
}

/// What a value becomes in a variable of a type, or the exception for it.
/// A value which is not NULL as text by the default format of its type: as assignment to a
/// VARCHAR2 and concatenation convert it ("When making assignments, Oracle converts the value on
/// the right side ... During concatenation operations, Oracle converts from noncharacter data
/// types to CHAR", SQL Language Reference 23, 2-59).
fn as_text(v: &Value, at: Pos) -> Done<String> {
    let nls = Nls::session();
    Ok(match v {
        Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) => s.clone(),
        Value::Number(n) => convert::format_number_default(n, &nls).map_err(|l| lost(l, at))?,
        Value::Integer(i, _) => i.to_string(),
        Value::Float(_) | Value::Double(_) => binary::text_form(v, at).expect("a BINARY_FLOAT or BINARY_DOUBLE")?,
        Value::Date(d) => convert::format_datetime(d, &convert::date_format(), None, &nls).map_err(|l| lost(l, at))?,
        Value::Timestamp(st) => stamp_text(st, at)?,
        Value::YearMonth(m) => convert::format_interval(crate::datetime::Interval::YearMonth(*m)),
        Value::DaySecond(n) => convert::format_interval(crate::datetime::Interval::DaySecond(*n)),
        Value::Null => String::new(),
        Value::Boolean(_) => return Err(Stop::Refused("a BOOLEAN as text, which the compilation refuses".into())),
        Value::Lob(_) => return Err(not_yet("a LOB as text")),
        Value::Record(_) | Value::Collection(_) | Value::Cursor(_) => return Err(Stop::Refused("a record or a collection as text, which the compilation refuses".into())),
        // An internal error: `Machine::look` comes before each read.
        Value::Undefined(_) => return Err(Stop::Refused("an undefined value as text, which was not looked at".into())),
    })
}

/// [`fitted`] for an assignment whose value has the static type `from`: a value of a CHAR of the
/// same length as the CHAR it goes into keeps the length it has, which one bound from OCI to a
/// PL/SQL table has (measured: :1(2) := :1(1) of a CHARF host table gives back "A", of 1 byte,
/// where :1(1) := 'X' gives 2000 characters, CHAR(2000) of the bind).
fn fitted_from(v: Value, from: Option<&Type>, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    if let (Type::Char { size, .. }, Some(Type::Char { size: was, .. })) = (to, from) {
        if size == was {
            if let Value::Char(t) = &v {
                if !t.is_empty() && t.len() <= *size as usize {
                    return Ok(v);
                }
            }
        }
    }
    fitted(v, to, not_null, at)
}

/// Whether the type of a parameter or of the value of a function is CHAR or NCHAR, which has no length there (LR 19, ch. 13, "Formal Parameter
/// Declaration"), while a variable of it has the length 1.
fn of_any_length(t: &DataType) -> bool {
    t.attribute.is_none() && t.sizes.is_empty() && matches!(t.name.as_slice(), [one] if matches!(one.text.as_str(), "CHAR" | "CHARACTER" | "NCHAR"))
}

/// Whether both types are CHAR, or both NCHAR, of any length.
fn same_char(a: &Type, b: &Type) -> bool {
    matches!((a, b), (Type::Char { .. }, Type::Char { .. }) | (Type::Nchar { .. }, Type::Nchar { .. }))
}

/// Whether the type of a parameter is RAW, which has no length there: an OUT or IN OUT one has that of its argument.
fn raw_of_any_length(t: &DataType) -> bool {
    t.attribute.is_none() && t.sizes.is_empty() && matches!(t.name.as_slice(), [one] if one.text == "RAW")
}

/// Whether the type of a parameter is VARCHAR2 or NVARCHAR2, which has no length there.
fn varchar_of_any_length(t: &DataType) -> bool {
    t.attribute.is_none() && t.sizes.is_empty() && matches!(t.name.as_slice(), [one] if matches!(one.text.as_str(), "VARCHAR2" | "VARCHAR" | "STRING" | "NVARCHAR2"))
}

/// The type of a parameter OUT or IN OUT of `to`, a text of any length, whose argument is of the type `from`: the length of the argument, in its bytes
/// or its characters (measured at Oracle Database Free 23.26.4 in AL32UTF8 and JA16SJIS: VARCHAR2(10) 10 bytes, VARCHAR2(10 CHAR) and
/// NVARCHAR2(7) that many characters). An argument which is such a parameter itself has the length of its own argument, and a longer value is ORA-06502 at
/// the assignment in the subprogram (measured there too). `None` for an argument which is no text.
fn of_argument(from: &Type, to: &Type) -> Option<Type> {
    let (size, chars) = match from {
        Type::Char { size, chars } | Type::Varchar2 { size, chars } => (*size, *chars),
        Type::Nchar { size } | Type::Nvarchar2 { size } => (*size, true),
        _ => return None,
    };
    Some(match to {
        Type::Nchar { .. } => Type::Nchar { size },
        Type::Nvarchar2 { .. } => Type::Nvarchar2 { size },
        Type::Varchar2 { .. } => Type::Varchar2 { size, chars },
        _ => Type::Char { size, chars },
    })
}

/// The value which an IN parameter or RETURN gets, with its type: CHAR of any length has that of the value (by the manual, and measured). "RETURN datatype declares a hidden formal
/// parameter" (LR 19, "Formal Parameters of Constrained Subtypes").
fn passed(v: Value, ty: Type, any_length: bool, not_null: bool, at: Pos) -> Done<(Type, Value)> {
    let v = match v {
        // The CHAR is as long as the text, which has no characters.
        Value::Lob(l) if any_length && l.valid && l.temp && l.units.is_empty() && matches!(ty, Type::Char { .. } | Type::Nchar { .. }) => return Ok((ty, Value::Char(String::new()))),
        Value::Lob(_) if any_length => fitted(v, &Type::Varchar2 { size: MAX_TEXT_BYTES as u32, chars: false }, false, at)?,
        v => v,
    };
    let ty = if any_length && !v.is_null_like() {
        let t = as_text(&v, at)?;
        match ty {
            Type::Nchar { .. } => Type::Nchar { size: t.chars().count() as u32 },
            _ => Type::Char { size: text_bytes(&t)? as u32, chars: false },
        }
    } else {
        ty
    };
    let v = fitted(v, &ty, not_null, at)?;
    Ok((ty, v))
}

/// The value of a CLOB or NCLOB as a text, or of a BLOB as a RAW, for a variable of the type `to` (measured at Oracle Database Free 23.26.4 in
/// AL32UTF8 and JA16SJIS). One which the longest text or RAW of PL/SQL cannot have, 32767 bytes, is ORA-06502 without the detail which
/// a shorter one has that is too long for its variable.
fn lob_value(l: &Lob, to: &Type, at: Pos) -> Done<Value> {
    if !l.valid {
        return Err(dbms_lob::freed_lob(at));
    }
    if l.kind == LobType::Blob {
        if !matches!(to, Type::Raw { .. }) {
            return Err(Stop::Refused("a BLOB as another type than RAW, which the compilation refuses".into()));
        }
        if l.units.len() > MAX_TEXT_BYTES {
            return Err(value_error(None, at));
        }
        return Ok(Value::text(l.units.iter().map(|b| format!("{b:02X}")).collect()));
    }
    if l.kind == LobType::Bfile || !matches!(to, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. }) {
        return Err(Stop::Refused("a LOB as a value of another type, which the compilation refuses".into()));
    }
    // No text of more characters fits, so that its bytes need not be counted.
    if l.units.len() > MAX_TEXT_BYTES {
        return Err(value_error(None, at));
    }
    let Some(t) = l.units.iter().map(|c| char::from_u32(*c)).collect::<Option<String>>() else {
        // No program gets here: the units of a CLOB are the characters of texts, which have no half of one.
        return Err(Stop::Refused("internal error: a CLOB with a unit which is no character".into()));
    };
    if text_bytes(&t)? > MAX_TEXT_BYTES {
        return Err(value_error(None, at));
    }
    // A temporary LOB which is empty is a text of no characters, which a CHAR fills with blanks; EMPTY_CLOB() is NULL (measured).
    if t.is_empty() && l.temp && matches!(to, Type::Char { .. } | Type::Nchar { .. }) {
        return Ok(Value::Char(t));
    }
    Ok(Value::text(t))
}

/// An argument for a parameter IN VARCHAR2 of a package: a CLOB or an NCLOB is converted, as for a subprogram of the block (PL/SQL Language
/// Reference 19, ch. 9, Example 9-16, gives the text and CLOB of `||` to DBMS_OUTPUT.PUT_LINE).
fn for_varchar2(v: Value, at: Pos) -> Done<Value> {
    match &v {
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => lob_value(l, &Type::Varchar2 { size: MAX_TEXT_BYTES as u32, chars: false }, at),
        _ => Ok(v),
    }
}

/// An argument for a parameter IN RAW of a package: a BLOB is converted (PL/SQL User's Guide 10.2, Table 3-1).
fn for_raw(v: Value, at: Pos) -> Done<Value> {
    match &v {
        Value::Lob(l) if l.kind == LobType::Blob => lob_value(l, &Type::Raw { size: MAX_TEXT_BYTES as u32 }, at),
        _ => Ok(v),
    }
}

fn fitted(v: Value, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    let v = match composite::fitted_composite(v, to) {
        Ok(fitted) => return Ok(fitted),
        Err(v) => v,
    };
    if v.is_null_like() {
        if not_null {
            return Err(value_error(None, at));
        }
        // CHAR(5) := '' is five spaces, where CHAR(5) := NULL is NULL (measured).
        if let Type::Char { size, .. } = to {
            let empty = matches!(&v, Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) if s.is_empty());
            if empty {
                return Ok(Value::Char(" ".repeat(*size as usize)));
            }
        }
        if let Type::Nchar { size } = to {
            let empty = matches!(&v, Value::Text(s) | Value::Char(s) | Value::NText(s) | Value::NChar(s) if s.is_empty());
            if empty {
                return Ok(Value::NChar(" ".repeat(*size as usize)));
            }
        }
        return Ok(Value::Null);
    }
    let v = match v {
        Value::Lob(l) if !matches!(to, Type::Lob(_)) => return fitted(lob_value(&l, to, at)?, to, not_null, at),
        v => v,
    };
    let nls = Nls::session();
    match (to, v) {
        // A subtype checks its range after the PLS_INTEGER arithmetic: SIGNTYPE 1 + 1 is 2, then
        // ORA-06502 (measured).
        (Type::Integer { wrap, min, max, .. }, v) => {
            let (i, from_int) = match &v {
                Value::Integer(i, _) => (*i, true),
                Value::Number(n) => (to_pls_integer(n, *wrap, at)?, false),
                v @ (Value::Float(_) | Value::Double(_)) => (binary::to_pls_integer(v, at)?, false),
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => (to_pls_integer(&convert::parse_number(t, &nls).map_err(|l| lost(l, at))?, *wrap, at)?, false),
                _ => return Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
            };
            let _ = from_int;
            if !wrap && (i < *min || i > *max) {
                return Err(value_error(None, at));
            }
            Ok(Value::Integer(i, *wrap))
        }
        (Type::Number { .. }, Value::Integer(i, _)) => fitted(Value::Number(Number::from_i32(i)), to, not_null, at),
        (Type::Number { .. }, v @ (Value::Float(_) | Value::Double(_))) => fitted(Value::Number(binary::to_number(&v, at)?), to, not_null, at),
        // BINARY_FLOAT and BINARY_DOUBLE from a number, a text or either type: the nearest value,
        // an infinity beyond the range and zero below it (measured: BINARY_FLOAT := 1e39 is Inf,
        // := 1e-46 is 0, := 'NaN' Nan, := 'abc' ORA-06502 without a detail).
        (Type::BinaryDouble { .. }, v) => Ok(Value::Double(binary::as_double(&v, at)?)),
        (Type::BinaryFloat { .. }, v) => Ok(Value::Float(binary::as_float(&v, at)?)),
        (Type::Number { .. }, v) if v.text_of().is_some() => {
            let n = convert::parse_number(v.text_of().unwrap_or_default(), &nls).map_err(|l| lost(l, at))?;
            fitted(Value::Number(n), to, not_null, at)
        }
        (Type::Number { precision: None, scale: None, .. }, v @ Value::Number(_)) => Ok(v),
        (Type::Number { precision, scale, .. }, Value::Number(n)) => {
            let scale = scale.unwrap_or(0);
            let r = n.round_scale(scale);
            let precision = precision.unwrap_or(38);
            if !r.fits(precision, scale) {
                return Err(value_error(Some("number precision too large"), at));
            }
            Ok(Value::Number(r))
        }
        // CHAR pads to its length; VARCHAR2 neither pads nor strips (LR 23, 4-24). A NUMBER, a
        // datetime or an interval becomes a text of its default format first (measured:
        // V := 12.5 is '12.5'; V := DATE '2024-01-31' is '31-JAN-24'; C CHAR(10) := 12 is '12').
        // RAW(n): hexadecimal characters, in upper case, an odd number with a 0 in front; more
        // than 2n is ORA-06502 "raw variable length too long" (measured on Oracle Free 23.26.4).
        (Type::Lob(kind), v) => match v {
            Value::Lob(l) => {
                let same = l.kind == *kind
                    || matches!((l.kind, *kind), (LobType::Clob, LobType::Nclob) | (LobType::Nclob, LobType::Clob));
                if !same {
                    return Err(Stop::Refused("a LOB of another kind, which the compilation refuses".into()));
                }
                Ok(Value::Lob(Lob { kind: *kind, ..l }))
            }
            // Measured: a CLOB or NCLOB variable takes a VARCHAR2 or a text literal, as a
            // temporary LOB of its characters; a BLOB does not (PLS-00382).
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) if matches!(kind, LobType::Clob | LobType::Nclob) => {
                Ok(Value::Lob(Lob { kind: *kind, units: t.chars().map(u32::from).collect(), open: None, temp: true, valid: true }))
            }
            // A RAW, whose value is its hexadecimal characters, as the bytes of a BLOB (measured).
            Value::Text(t) if *kind == LobType::Blob && t.len() % 2 == 0 && t.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let units = (0..t.len()).step_by(2).map(|i| u32::from_str_radix(&t[i..i + 2], 16).expect("two hexadecimal characters")).collect();
                Ok(Value::Lob(Lob { kind: *kind, units, open: None, temp: true, valid: true }))
            }
            _ => Err(Stop::Refused("a value of this type in a LOB variable, which the compilation refuses".into())),
        },
        (Type::Raw { size }, v) => {
            let t = match &v {
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => t.trim_end().to_ascii_uppercase(),
                _ => return Err(value_error(Some("raw variable length too long"), at)),
            };
            let hex = if t.len() % 2 == 1 { format!("0{t}") } else { t };
            if !hex.chars().all(|c| c.is_ascii_hexdigit()) || hex.len() > 2 * (*size as usize) {
                return Err(value_error(Some("raw variable length too long"), at));
            }
            Ok(Value::Text(hex))
        }
        // A ROWID holds its characters as a text (measured: a VARCHAR2 into a ROWID and a ROWID
        // into a VARCHAR2; a RAW into a ROWID is PLS-00382).
        (Type::Rowid, v) => match &v {
            Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => Ok(Value::text(t.clone())),
            _ => Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
        },
        // The size is in bytes of the database character set, or in characters with CHAR (LR 23,
        // 4-22, 4-23; T0455).
        (Type::Varchar2 { size, chars }, v) => {
            let is_text = v.text_of().is_some();
            let t = as_text(&v, at)?;
            if !is_text && t.len() > *size as usize {
                // A value which is converted to a text too long for the variable: ORA-06502
                // without the detail which a text too long has (measured: VARCHAR2(20) :=
                // TIMESTAMP '2024-01-31 10:20:30.5'). Such texts are of ASCII, one byte for
                // each character.
                return Err(value_error(None, at));
            }
            check_text(&t, *size, *chars, at)?;
            Ok(Value::Text(t))
        }
        // Blank-padded to its size, in bytes or in characters (LR 23, 4-24, Example 4-18: a
        // CHAR(10 CHAR) has 10 characters).
        (Type::Char { size, chars }, v) => {
            let is_text = v.text_of().is_some();
            let t = as_text(&v, at)?;
            if !is_text && t.len() > *size as usize {
                return Err(value_error(None, at));
            }
            let n = check_text(&t, *size, *chars, at)?;
            let width = *size as usize;
            let mut padded = t;
            padded.push_str(&" ".repeat(width - n));
            if *chars && text_bytes(&padded)? > MAX_TEXT_BYTES {
                // CHAR(n CHAR) whose blanks would take it beyond 32,767 bytes: no manual tells
                // whether Oracle pads it to fewer characters or raises ORA-06502.
                return Err(not_yet("a CHAR(n CHAR) which its blanks would make longer than 32,767 bytes (LR 23, 4-23)"));
            }
            Ok(Value::Char(padded))
        }
        (Type::Nvarchar2 { size }, v) => {
            let is_text = v.text_of().is_some();
            let t = as_text(&v, at)?;
            if !is_text && t.chars().count() > *size as usize {
                return Err(value_error(None, at));
            }
            if t.chars().count() > *size as usize {
                return Err(value_error(Some("character string buffer too small"), at));
            }
            Ok(Value::NText(t))
        }
        (Type::Nchar { size }, v) => {
            let is_text = v.text_of().is_some();
            let t = as_text(&v, at)?;
            if !is_text && t.chars().count() > *size as usize {
                return Err(value_error(None, at));
            }
            let count = t.chars().count();
            if count > *size as usize {
                return Err(value_error(Some("character string buffer too small"), at));
            }
            let mut padded = t;
            padded.push_str(&" ".repeat(*size as usize - count));
            Ok(Value::NChar(padded))
        }
        (Type::Boolean, v @ Value::Boolean(_)) => Ok(v),
        (Type::RefCursor { .. }, v @ Value::Cursor(_)) => Ok(v),
        // A TIMESTAMP into a DATE loses the fraction of its second, and takes the wall clock: of
        // its own offset, or of the session's zone for WITH LOCAL TIME ZONE (measured on Oracle
        // Database Free 23.26.4).
        (Type::Date, Value::Date(d)) => Ok(Value::Date(d.whole_seconds())),
        (Type::Date, Value::Timestamp(st)) => Ok(Value::Date(cast_wall(&st)?.whole_seconds())),
        // A TIMESTAMP takes the wall clock, and keeps the digits of its precision (measured: t
        // TIMESTAMP := a TIMESTAMP WITH TIME ZONE of +05:30 is its wall clock; a TIMESTAMP(3)
        // variable writes three digits).
        (Type::Timestamp { precision }, Value::Date(d)) => {
            let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::None, digits: *precision }))
        }
        (Type::Timestamp { precision }, Value::Timestamp(st)) => {
            let d = cast_wall(&st)?.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::None, digits: *precision }))
        }
        // A TIMESTAMP WITH TIME ZONE takes the session's zone from a DATE or a TIMESTAMP, keeps
        // its own, and from WITH LOCAL TIME ZONE takes the session's (measured).
        (Type::TimestampTz { precision }, Value::Date(d)) => {
            let offset = session_zone()?;
            let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: *precision }))
        }
        (Type::TimestampTz { precision }, Value::Timestamp(st)) => {
            let (wall, offset) = match st.zone {
                Zone::None => (st.at, session_zone()?),
                Zone::Offset(o) => (st.at, o),
                Zone::Local => {
                    let s = session_zone()?;
                    (zones::from_utc(st.at, s), s)
                }
            };
            let d = wall.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: *precision }))
        }
        (Type::TimestampTz { precision }, v) if v.text_of().is_some() => {
            let (d, offset) = parse_tz_text(v.text_of().unwrap_or_default(), at)?;
            let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Offset(offset), digits: *precision }))
        }
        // A TIMESTAMP WITH LOCAL TIME ZONE keeps the instant in UTC, from the session's zone for
        // a DATE or a TIMESTAMP, from its offset for WITH TIME ZONE (measured: w := a of +05:30
        // shows in the session's zone; w := TIMESTAMP '2024-03-10 01:30:00' is 01:30 UTC).
        (Type::TimestampLtz { precision }, Value::Date(d)) => {
            let d = zones::to_utc(d, session_zone()?).rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Local, digits: *precision }))
        }
        (Type::TimestampLtz { precision }, Value::Timestamp(st)) => {
            let d = stamp_utc(&st)?.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Local, digits: *precision }))
        }
        (Type::TimestampLtz { precision }, v) if v.text_of().is_some() => {
            let d = parse_ltz_text(v.text_of().unwrap_or_default(), at)?.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::Local, digits: *precision }))
        }
        // With the default date format DD-MON-RR (the session's NLS_DATE_FORMAT), and for a
        // TIMESTAMP DD-MON-RR HH.MI.SSXFF AM (measured: D := '31-JAN-24').
        (Type::Date, v) if v.text_of().is_some() => {
            let d = convert::parse_datetime(v.text_of().unwrap_or_default(), &convert::date_format(), &nls).map_err(|l| lost(l, at))?;
            Ok(Value::Date(d.whole_seconds()))
        }
        (Type::Timestamp { precision }, v) if v.text_of().is_some() => {
            let d = convert::parse_datetime(v.text_of().unwrap_or_default(), &convert::timestamp_format(), &nls).map_err(|l| lost(l, at))?;
            let d = d.rounded(*precision).checked().map_err(|e| outside(e, at))?;
            Ok(Value::Timestamp(Stamp { at: d, zone: Zone::None, digits: *precision }))
        }
        // Too many years or days for the precision of the variable: ORA-01873 (measured:
        // INTERVAL YEAR TO MONTH := INTERVAL '123' YEAR; SQL Language Reference 23, 2-20).
        (Type::YearMonth { precision }, Value::YearMonth(m)) => {
            if (m / 12).unsigned_abs() >= 10u64.pow(*precision) {
                return Err(raised(1873, "ORA-01873: the leading precision of the interval is too small", at));
            }
            Ok(Value::YearMonth(m))
        }
        (Type::DaySecond { day, fraction }, Value::DaySecond(n)) => {
            let n = crate::datetime::round_nanos(n, *fraction);
            if (n / crate::datetime::NANOS_PER_DAY).unsigned_abs() >= 10u128.pow(*day) {
                return Err(raised(1873, "ORA-01873: the leading precision of the interval is too small", at));
            }
            Ok(Value::DaySecond(n))
        }
        (Type::YearMonth { .. } | Type::DaySecond { .. }, v) if v.text_of().is_some() => {
            Err(not_yet("an interval from a text, whose format is not done yet"))
        }
        _ => Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
    }
}

/// What the database answered, or its error as the exception of the block.
fn asked<T>(answered: Answered<T>) -> Done<T> {
    answered.map_err(|failed| match failed {
        Failed::Refused(why) => Stop::Refused(why),
        Failed::Database { code, message } => Stop::Raised(Raised::new(code, message)),
    })
}

/// The current instant, as the clock of the machine gives it.
fn now_utc() -> DateTime {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as i128).unwrap_or(0);
    DateTime::from_instant(nanos)
}

/// The value of a niladic function of time (measured on Oracle Database Free 23.26.4: of a new
/// session SESSIONTIMEZONE and DBTIMEZONE are +00:00; CURRENT_TIMESTAMP is in the session's
/// time zone, LOCALTIMESTAMP without one, SYSTIMESTAMP in that of the system of the database, all with nine digits
/// of their fraction). CURRENT_DATE and SYSDATE are the same as a DATE, "in the session time zone" and "for the operating system on which the
/// database server resides" (SQL Language Reference 19, ch. 7).
impl Machine<'_> {
    /// The present instant in UTC, and the offset of the system of the database.
    fn now(&mut self) -> Done<(DateTime, i32)> {
        let Some(text) = asked(self.sql.borrow_mut().system_time())? else { return Ok((now_utc(), 0)) };
        let read = crate::datetime::timestamp_zone_literal(&text).and_then(|(wall, zone)| Some((wall, zones::offset_of(zone).ok()?)));
        let (wall, offset) = read.ok_or_else(|| Stop::Refused(format!("SYSTIMESTAMP of the database as {text}, which is no time with an offset")))?;
        Ok((zones::to_utc(wall, offset), offset))
    }

    fn sql_function_value(&mut self, f: &str) -> Done<Value> {
        // A stored subprogram may have the function where the block has no word of time zones.
        if !matches!(f, "SYSDATE" | "SYSTIMESTAMP") && !zones::are_read() {
            let session = asked(self.sql.borrow_mut().session_timezone())?;
            let database = asked(self.sql.borrow_mut().database_timezone())?;
            zones::set(zones::Zones::of_texts(&session, &database));
        }
        match f {
            "SYSDATE" => {
                let (utc, o) = self.now()?;
                Ok(Value::Date(zones::from_utc(utc, o).whole_seconds()))
            }
            "CURRENT_DATE" => {
                let o = session_zone()?;
                let (utc, _) = self.now()?;
                Ok(Value::Date(zones::from_utc(utc, o).whole_seconds()))
            }
            "SESSIONTIMEZONE" => {
                let zone = zones::session();
                match zone.offset {
                    // Not told by anything ([`Session::unsettled`]).
                    Err(why) if zone.text.is_empty() => Err(not_yet(&why)),
                    _ => Ok(Value::text(zone.text)),
                }
            }
            "DBTIMEZONE" => Ok(Value::text(zones::database().text)),
            "CURRENT_TIMESTAMP" => {
                let o = session_zone()?;
                let (utc, _) = self.now()?;
                stamp_value(Stamp { at: zones::from_utc(utc, o), zone: Zone::Offset(o), digits: 9 }, Pos::default())
            }
            "LOCALTIMESTAMP" => {
                let o = session_zone()?;
                let (utc, _) = self.now()?;
                stamp_value(Stamp { at: zones::from_utc(utc, o), zone: Zone::None, digits: 9 }, Pos::default())
            }
            "SYSTIMESTAMP" => {
                let (utc, o) = self.now()?;
                stamp_value(Stamp { at: zones::from_utc(utc, o), zone: Zone::Offset(o), digits: 9 }, Pos::default())
            }
            _ => Err(Stop::Refused("a function of SQL which the compilation refuses".into())),
        }
    }

    fn value(&mut self, e: &Expr) -> Done<Value> {
        // A part of a record or a collection, a collection method, a constructor.
        if let Some(v) = self.composite_value(e) {
            return v;
        }
        Ok(match &e.kind {
            ExprKind::Number(n) => {
                if binary::is_literal(n) {
                    return binary::literal(n).ok_or_else(|| Stop::Refused("a literal of BINARY_FLOAT or BINARY_DOUBLE which the compilation refuses".into()));
                }
                let v = Number::parse(n).ok_or_else(|| not_yet("numeric literals of more than 40 digits"))?;
                // An integer literal which is a PLS_INTEGER is one (measured: PLS_INTEGER
                // 2147483647 + 1 is ORA-01426, and + 0.5 or + 10.0 is a NUMBER).
                if n.bytes().all(|b| b.is_ascii_digit()) && v.as_integer().is_some_and(|i| i <= i32::MAX as i64) {
                    Value::Integer(v.as_integer().unwrap_or_default() as i32, false)
                } else {
                    Value::Number(if v.literal_underflow() { Number::ZERO } else { v })
                }
            }
            // A text literal is a CHAR for comparisons (SQL Language Reference 23, Text Literals,
            // 2-62): blank-padded against another CHAR, and not against a VARCHAR2.
            ExprKind::Text(t) => Value::Char(t.clone()),
            ExprKind::Datetime { value, timestamp, zone, .. } => match zone {
                Some(o) if *timestamp => {
                    let dt = value.checked().map_err(|err| outside(err, e.at))?;
                    Value::Timestamp(Stamp { at: dt, zone: Zone::Offset(*o), digits: 9 })
                }
                _ => datetime_value(*value, *timestamp, e.at)?,
            },
            // value AT TIME ZONE zone, or AT LOCAL: a TIMESTAMP WITH TIME ZONE in that zone whose
            // instant is that of the value, a TIMESTAMP or a DATE being in the session's zone and
            // WITH LOCAL TIME ZONE in UTC (measured on Oracle Database Free 23.26.4).
            ExprKind::AtTimeZone { value, zone } => {
                let target = match zone {
                    None => session_zone()?,
                    Some(z) => {
                        let zv = self.value(z)?;
                        if zv.is_null_like() {
                            return Ok(Value::Null);
                        }
                        at_zone_offset(&zv)?
                    }
                };
                let v = self.value(value)?;
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
                let utc = match &v {
                    Value::Date(_) | Value::Timestamp(_) => datetime_utc(&v)?,
                    _ => return Err(Stop::Refused("a value which is no datetime AT TIME ZONE, which the compilation refuses".into())),
                };
                stamp_value(Stamp { at: zones::from_utc(utc, target), zone: Zone::Offset(target), digits: 9 }, e.at)?
            }
            ExprKind::Interval(crate::datetime::Interval::YearMonth(m), _) => Value::YearMonth(*m),
            ExprKind::Interval(crate::datetime::Interval::DaySecond(n), _) => Value::DaySecond(*n),
            ExprKind::Extract { field, value } => extract_value(&field.text, self.value(value)?, e.at)?,
            ExprKind::Boolean(b) => Value::Boolean(*b),
            ExprKind::Null => Value::Null,
            ExprKind::Component { .. } | ExprKind::Element { .. } | ExprKind::Association { .. } => {
                return Err(Stop::Refused("a component, an element or an association which the compilation lets through".into()))
            }
            ExprKind::Name(n) => match self.find(n) {
                Some(p) => {
                    self.look(p)?;
                    self.variable(p).value.clone()
                }
                None => match sql_function(self, n) {
                    // SQLCODE and SQLERRM: of the exception which the innermost running handler
                    // handles, and outside handlers 0 and "ORA-0000: normal, successful
                    // completion" (measured; LR 23, ch. 14, "SQLCODE Function", "SQLERRM Function").
                    Some(("SQLCODE", _)) => Value::Number(Number::from_i32(self.handling.last().map_or(0, |r| r.sqlcode))),
                    // The constants of BINARY_FLOAT and BINARY_DOUBLE (LR 23, ch. 3, Table 3-1).
                    Some((c, _)) if binary::constant_name(c).is_some() => binary::constant(c).expect("a constant"),
                    Some(("SQLERRM", _)) => Value::text(self.handling.last().map_or_else(|| NORMAL.to_string(), |r| r.sqlerrm(&self.options.version))),
                    Some((f, _)) => self.sql_function_value(f)?,
                    None => {
                        let candidates = self.callables(n);
                        if !candidates.is_empty() {
                            match resolve_overload(self, &candidates, &[], true) {
                                Ok((i, _)) => match self.call_subprogram(&candidates[i], &[], e.at)? {
                                    Some(v) => v,
                                    None => return Err(Stop::Refused("a procedure used as a value, which the compilation refuses".into())),
                                },
                                Err(_) => {
                                    if let Some(v) = packages::random_name_value(self, n, e.at) {
                                        v?
                                    } else {
                                        return Err(Stop::Refused("a call of a function which the compilation refuses".into()));
                                    }
                                }
                            }
                        } else if let Some(f) = session::function_of(self, n) {
                            self.session_value(f, &[], e.at)?
                        } else if let Some(v) = packages::random_name_value(self, n, e.at) {
                            v?
                        } else if let Some(v) = utl_raw::name_value(self, n, e.at) {
                            v?
                        } else if let Some(v) = dbms_lob::constant(self, n) {
                            v
                        } else {
                            return Err(Stop::Refused("a name which is not declared".into()));
                        }
                    }
                },
            },
            ExprKind::Call { name, arguments } if sql_function(self, name).is_some() => match sql_function(self, name) {
                Some(("SQLERRM", _)) => self.sqlerrm_of(&arguments[0])?,
                Some((f, _)) => self.sql_function_value(f)?,
                None => unreachable!(),
            },
            ExprKind::Bind(b) => {
                let p = self.bind(b);
                self.look(p)?;
                self.variable(p).value.clone()
            }
            // Before the first statement of SQL, NULL but ISOPEN, which is FALSE, as the implicit
            // cursor is closed after each statement (LR 23, 7.2.1; measured).
            ExprKind::SqlBulkRowcount(index) => {
                let v = self.value(index)?;
                let i = match fitted(v, &pls_integer(), false, e.at)? {
                    Value::Integer(i, _) => i,
                    _ => return Err(not_yet("an index of SQL%BULK_ROWCOUNT which is no integer")),
                };
                let Some(map) = self.bulk_rowcount.as_ref() else {
                    return Err(raised(6531, "ORA-06531: Reference to uninitialized collection", e.at));
                };
                match map.get(&i) {
                    Some(n) => Value::Number(Number::parse(&n.to_string()).expect("a count is a number")),
                    None => return Err(raised(6532, "ORA-06532: subscript outside of limit", e.at)),
                }
            }
            // SQL%BULK_EXCEPTIONS (LR 23, ch. 13, Handling FORALL Exceptions After FORALL
            // Statement Completes): COUNT, and the iteration (counted from 1) and positive ORA
            // code of each exception; measured: ORA-06531 before any FORALL, ORA-06532 outside
            // 1 to COUNT, ORA-06502 for a NULL index.
            ExprKind::SqlBulkExceptionCount(_) => match &self.bulk_exceptions {
                None => return Err(raised(6531, "ORA-06531: Reference to uninitialized collection", e.at)),
                Some(list) => Value::Number(Number::from_i32(list.len() as i32)),
            },
            ExprKind::SqlBulkException { index, field } => {
                let v = self.value(index)?;
                if v.is_null_like() {
                    return Err(value_error(Some("NULL index table key value"), e.at));
                }
                let i = match fitted(v, &pls_integer(), false, e.at)? {
                    Value::Integer(i, _) => i,
                    _ => return Err(not_yet("an index of SQL%BULK_EXCEPTIONS which is no integer")),
                };
                let Some(list) = self.bulk_exceptions.as_ref() else {
                    return Err(raised(6531, "ORA-06531: Reference to uninitialized collection", e.at));
                };
                if i < 1 || i as usize > list.len() {
                    return Err(raised(6532, "ORA-06532: subscript outside of limit", e.at));
                }
                let (at_index, code) = list[i as usize - 1];
                let n = if field.text == "ERROR_INDEX" { at_index } else { code };
                Value::Number(Number::from_i32(n))
            }
            ExprKind::SqlAttribute(a) => match (a.text.as_str(), self.rowcount) {
                ("ISOPEN", _) => Value::Boolean(false),
                (_, None) => Value::Null,
                ("ROWCOUNT", Some(n)) => Value::Number(Number::parse(&n.to_string()).expect("a count is a number")),
                ("FOUND", Some(n)) => Value::Boolean(n > 0),
                ("NOTFOUND", Some(n)) => Value::Boolean(n == 0),
                _ => return Err(not_yet("this attribute of SQL")),
            },
            ExprKind::CursorAttribute { cursor, attribute } => self.cursor_attribute(cursor, attribute, e.at)?,
            ExprKind::IsNull { value, not } => Value::Boolean(self.value(value)?.is_null_like() != *not),
            ExprKind::IsNan { value, not } => is_special(self.value(value)?, true, *not, e.at)?,
            ExprKind::IsInfinite { value, not } => is_special(self.value(value)?, false, *not, e.at)?,
            ExprKind::Unary(Unary::Plus, v) => match self.value(v)? {
                v @ (Value::Integer(..) | Value::Number(_) | Value::Float(_) | Value::Double(_)) => v,
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                    Value::Number(convert::parse_number(&t, &Nls::session()).map_err(|l| lost(l, e.at))?)
                }
                v if v.is_null_like() => Value::Null,
                _ => return Err(not_yet("unary + of this value")),
            },
            ExprKind::Unary(Unary::Minus, v) => match self.value(v)? {
                Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                    Value::Number(convert::parse_number(&t, &Nls::session()).map_err(|l| lost(l, e.at))?.negated())
                }
                Value::Number(n) => Value::Number(n.negated()),
                v @ (Value::Float(_) | Value::Double(_)) => binary::negated(v),

                // -(-2147483648) is ORA-01426 (measured); SIMPLE_INTEGER wraps around.
                Value::Integer(i, wrap) => {
                    if wrap {
                        Value::Integer(i.wrapping_neg(), true)
                    } else {
                        Value::Integer(i.checked_neg().ok_or_else(|| raised(1426, "ORA-01426: numeric overflow", e.at))?, false)
                    }
                }
                v if v.is_null_like() => Value::Null,
                _ => return Err(not_yet("conversions between NUMBER and VARCHAR2")),
            },
            ExprKind::Unary(Unary::Not, v) => {
                let x = self.value(v)?;
                match self.truth(&x, e.at)? {
                    Some(b) => Value::Boolean(!b),
                    None => Value::Null,
                }
            }
            ExprKind::Binary { op, left: a, right: b, .. } => match op {
                // Table 3-4 of LR 23 (3-32): TRUE AND anything is that anything, FALSE AND
                // anything is FALSE; TRUE OR anything is TRUE, FALSE OR anything is that
                // anything; NULL with anything else is NULL. AND and OR stop when the left
                // side decides (measured: FALSE AND (1/0 = 1) does not divide by zero).
                Binary::And | Binary::Or => {
                    let is_and = *op == Binary::And;
                    let av = self.value(a)?;
                    let left = self.truth(&av, e.at)?;
                    if left == Some(!is_and) {
                        return Ok(Value::Boolean(!is_and));
                    }
                    let bv = self.value(b)?;
                    let right = self.truth(&bv, e.at)?;
                    if right == Some(!is_and) {
                        return Ok(Value::Boolean(!is_and));
                    }
                    if left == Some(is_and) && right == Some(is_and) {
                        return Ok(Value::Boolean(is_and));
                    }
                    Value::Null
                }
                // NULL is the empty text here; a CHAR keeps its blanks, and the result is a
                // VARCHAR2 (measured: 'x' || CHAR(5) 'ab' is 'xab   ', '' || '' is NULL).
                Binary::Concat => {
                    // Each operand in its text form (measured: 12 || 'a' is '12a'); a CHAR keeps its
                    // blanks; the result is a VARCHAR2.
                    let (x, y) = (self.value(a)?, self.value(b)?);
                    if [&x, &y].iter().any(|v| matches!(v, Value::Lob(_))) {
                        return concatenated_clob(concatenated_lob(self, a, b), [&x, &y], e.at);
                    }
                    let left = if x.is_null_like() { String::new() } else { as_text(&x, e.at)? };
                    let right = if y.is_null_like() { String::new() } else { as_text(&y, e.at)? };
                    Value::text(format!("{left}{right}"))
                }
                Binary::Plus | Binary::Minus | Binary::Times | Binary::Divide | Binary::Modulo | Binary::Power => {
                    let (mut x, mut y) = (self.value(a)?, self.value(b)?);
                    if x.is_null_like() || y.is_null_like() {
                        return Ok(Value::Null);
                    }
                    // A text operand of arithmetic is a NUMBER (measured: '12' + 1 is 13, 'abc' + 1
                    // is a character to number error; DATE - '31-DEC-23' is too).
                    let nls = Nls::session();
                    if x.text_of().is_some() {
                        x = Value::Number(convert::parse_number(x.text_of().unwrap_or_default(), &nls).map_err(|l| lost(l, e.at))?);
                    }
                    if y.text_of().is_some() {
                        y = Value::Number(convert::parse_number(y.text_of().unwrap_or_default(), &nls).map_err(|l| lost(l, e.at))?);
                    }
                    arithmetic(*op, x, y, e.at)?
                }
                Binary::Equal | Binary::NotEqual | Binary::Less | Binary::Greater | Binary::LessEqual | Binary::GreaterEqual => {
                    let (x, y) = (self.value(a)?, self.value(b)?);
                    compare(*op, &x, &y, e.at)?
                }
            },
            // a BETWEEN b AND c is a >= b AND a <= c (LR 23, BETWEEN Operator, 3-35);
            // NULL of any of them gives NULL, as the truth table does.
            ExprKind::Between { value, low, high, not } => {
                let v = self.value(value)?;
                let (lo, hi) = (self.value(low)?, self.value(high)?);
                let ge = compare(Binary::GreaterEqual, &v, &lo, e.at)?;
                let le = compare(Binary::LessEqual, &v, &hi, e.at)?;
                let result = match (&ge, &le) {
                    (Value::Boolean(false), _) | (_, Value::Boolean(false)) => Some(false),
                    (Value::Boolean(true), Value::Boolean(true)) => Some(true),
                    _ => None,
                };
                boolean(result, *not)
            }
            ExprKind::Like { value, pattern, escape, not } => {
                let v = self.value(value)?;
                let p = self.value(pattern)?;
                let esc = match escape {
                    Some(x) => match self.value(x)? {
                        x if x.is_null_like() => return Ok(Value::Null),
                        x => match x.text_of().map(|s| s.chars().collect::<Vec<_>>()) {
                            Some(c) if c.len() == 1 => Some(c[0]),
                            _ => return Err(not_yet("ESCAPE which is not one character")),
                        },
                    },
                    None => None,
                };
                if v.is_null_like() || p.is_null_like() {
                    return Ok(Value::Null);
                }
                // A CLOB, and every other type as its text (measured: C LIKE 1, 1 LIKE C, D LIKE C, X LIKE C of an INTERVAL).
                let like_text = |x: &Value| -> Done<String> {
                    Ok(match compared_text(x, e.at)? {
                        Some((t, _)) => t,
                        None => as_text(x, e.at)?,
                    })
                };
                boolean(Some(like(&like_text(&v)?, &like_text(&p)?, esc)), *not)
            }
            // x IN (a, b, c) is x = a OR x = b OR x = c (LR 23, IN Operator, 3-36).
            ExprKind::In { value, list, not } => {
                let v = self.value(value)?;
                let mut result = Some(false);
                for x in list {
                    let y = self.value(x)?;
                    match compare(Binary::Equal, &v, &y, e.at)? {
                        Value::Boolean(true) => {
                            result = Some(true);
                            break;
                        }
                        Value::Null => result = None,
                        _ => {}
                    }
                }
                boolean(result, *not)
            }
            // CASE Expression (LR 23, ch. 14): the WHENs in order; the selector is evaluated once,
            // and a WHEN which is TRUE gives its result; NULL is not TRUE.
            ExprKind::Case { selector, whens, otherwise } => {
                let mut chosen: Option<&Expr> = None;
                match selector {
                    Some(sel) => {
                        let s = self.value(sel)?;
                        for (when, result) in whens {
                            let w = self.value(when)?;
                            if compare(Binary::Equal, &s, &w, when.at)? == Value::Boolean(true) {
                                chosen = Some(result);
                                break;
                            }
                        }
                    }
                    None => {
                        for (when, result) in whens {
                            let cond = self.value(when)?;
                            if self.truth(&cond, when.at)? == Some(true) {
                                chosen = Some(result);
                                break;
                            }
                        }
                    }
                }
                match chosen {
                    Some(r) => self.value(r)?,
                    None => match otherwise {
                        Some(r) => self.value(r)?,
                        None => Value::Null,
                    },
                }
            }
            // CAST (SQL Language Reference 23, ch. 7, CAST; measured on Oracle Database Free
            // 23.26.4 for PL/SQL): the conversions the compilation takes.
            ExprKind::Cast { value, data_type: ty, alone } => {
                let v = self.value(value)?;
                let to = data_type(ty)?;
                let how = self.straight.iter().find(|(at, _)| *at == e.at).map(|(_, how)| *how);
                if let (Type::Number { whole: Some(_), .. }, true, Some(how)) = (&to, v.text_of().is_some(), how) {
                    let Value::Number(n) = cast_value(v.clone(), &Type::NUMBER, e.at)? else { return Ok(Value::Null) };
                    if n.round_scale(0) != n || !n.fits(38, 0) {
                        return match how {
                            Unrounded::Host | Unrounded::Always | Unrounded::Returned if *alone => Ok(Value::Number(n)),
                            Unrounded::Host | Unrounded::Always | Unrounded::Returned => Err(not_yet(COMPUTED_ONCE)),
                            Unrounded::Sometimes | Unrounded::Unneeded => Err(not_yet(UNROUNDED)),
                        };
                    }
                }
                cast_value(v, &to, e.at)?
            }
            ExprKind::Call { name, arguments } if name.len() == 1 && name[0].text == "MOD" && arguments.len() == 2 => {
                let (x, y) = (self.value(&arguments[0])?, self.value(&arguments[1])?);
                if x.is_null_like() || y.is_null_like() {
                    return Ok(Value::Null);
                }
                arithmetic(Binary::Modulo, x, y, e.at)?
            }
            ExprKind::Call { name, arguments } if name.len() == 1 && ["TO_CHAR", "TO_NUMBER", "TO_DATE", "TO_TIMESTAMP"].contains(&name[0].text.as_str()) => {
                self.conversion(&name[0].text, arguments, e.at)?
            }
            ExprKind::Call { name, arguments } if !self.callables(name).is_empty() => {
                let candidates = self.callables(name);
                let Some(chosen) = called(self, &candidates, arguments, true) else {
                    return Err(Stop::Refused("a call of a function which the compilation refuses".into()));
                };
                match self.call_subprogram(&chosen, arguments, e.at)? {
                    Some(v) => v,
                    None => return Err(Stop::Refused("a procedure called as a function, which the compilation refuses".into())),
                }
            }
            ExprKind::Call { name, arguments } if functions::is_function(self, name) => match self.function(name, arguments, e.at) {
                Some(v) => v?,
                None => return Err(not_yet("calls of functions")),
            },
            ExprKind::Call { name, arguments } if packages::random_function(self, name).is_some() => match packages::random_call(self, name, arguments, e.at) {
                Some(v) => v?,
                None => return Err(not_yet("calls of functions")),
            },
            ExprKind::Call { name, arguments } if utl_raw::function_of(self, name).is_some() => match utl_raw::call(self, name, arguments, e.at) {
                Some(v) => v?,
                None => return Err(not_yet("calls of functions")),
            },
            ExprKind::Call { name, arguments } if dbms_lob::function(self, name).is_some() => {
                let f = dbms_lob::function(self, name).expect("a function of DBMS_LOB");
                self.dbms_lob_function(f, arguments, e.at)?
            }
            ExprKind::Call { name, arguments } if session::function_of(self, name).is_some() => {
                let f = session::function_of(self, name).expect("a session function");
                self.session_value(f, arguments, e.at)?
            }
            ExprKind::Call { .. } => return Err(not_yet("calls of functions")),
        })
    }

    /// The value of a session function: USER, UID, SYS_GUID, or SYS_CONTEXT(namespace, attribute
    /// [, length]) (SQL Language Reference 23, chapter 7; measured on Oracle Database Free
    /// 23.26.4; docs/evidence/plsql.md#plsql-session-functions). The values come from
    /// [`Sql::session`]: the database, or `[database.session]` of the description of the input.
    fn session_value(&mut self, f: session::Function, args: &[Expr], at: Pos) -> Done<Value> {
        match f {
            session::Function::User => self.session_ask(SessionAsk::User),
            session::Function::Uid => self.session_ask(SessionAsk::Uid),
            session::Function::SysGuid => self.session_ask(SessionAsk::Guid),
            session::Function::SysContext => {
                let Some((ns_at, attr_at, _)) = session::context_args(args) else {
                    return Err(Stop::Refused("a call of SYS_CONTEXT of these arguments, which the compilation refuses".into()));
                };
                // The arguments as written, named ones by the value of the association.
                let mut given: [Option<Value>; 3] = [None, None, None];
                for (i, arg) in args.iter().enumerate() {
                    let role = if i == ns_at { 0 } else if i == attr_at { 1 } else { 2 };
                    let expr = match &arg.kind {
                        ExprKind::Association { value, .. } => value.as_ref(),
                        _ => arg,
                    };
                    given[role] = Some(self.value(expr)?);
                }
                let (Some(namespace_v), Some(attribute_v)) = (given[0].take(), given[1].take()) else {
                    return Err(Stop::Refused("a call of SYS_CONTEXT of these arguments, which the compilation refuses".into()));
                };
                // The length first (measured): NULL gives NULL; a text which is no integer is
                // ORA-01722 of SYS.STANDARD, line 544, before the attribute is looked at.
                let length = match &given[2] {
                    None => None,
                    Some(v) if v.is_null_like() => return Ok(Value::Null),
                    Some(v) => {
                        let text = as_text(v, at)?;
                        // A BOOLEAN is no length: the compilation refuses it. A LOB is refused by as_text.
                        match session::parse_length(&text) {
                            Ok(n) => Some(n),
                            Err(bad) => {
                                let first = format!("ORA-01722: unable to convert string value containing '{}' to a number: ", bad.character);
                                let mut r = Raised::new(1722, first);
                                // The line of details of ORA-01722 is of Oracle Database 23 and 26
                                // (ERROR_MESSAGE_DETAILS, Database Reference 26); 19 and 21 have none.
                                if has_help_line(&self.options.version) {
                                    r.details = Some(format!("ORA-03302: (ORA-01722 details) invalid string value: {}", bad.text));
                                }
                                r.lines.push(Trace::Package("SYS.STANDARD", 544));
                                return Err(Stop::Raised(r));
                            }
                        }
                    }
                };
                // A NULL namespace or attribute gives NULL (measured).
                if namespace_v.is_null_like() || attribute_v.is_null_like() {
                    return Ok(Value::Null);
                }
                let namespace = as_text(&namespace_v, at)?;
                let attribute = as_text(&attribute_v, at)?;
                // The namespace USERENV is compared without case and without spaces trimmed
                // (measured: 'userenv' works, ' USERENV ' gives NULL); its attribute without
                // case, and one which is no parameter of USERENV is ORA-02003 of
                // SYS.STANDARD, line 476 without a length and line 544 with one (measured: the
                // function of three arguments is another in STANDARD), after the length is
                // converted.
                let upper = attribute.to_ascii_uppercase();
                let userenv = namespace.eq_ignore_ascii_case("USERENV");
                if userenv && !session::USERENV.contains(&upper.as_str()) {
                    let mut r = Raised::new(2003, "ORA-02003: invalid USERENV attribute".into());
                    r.lines.push(Trace::Package("SYS.STANDARD", if given[2].is_some() { 544 } else { 476 }));
                    return Err(Stop::Raised(r));
                }
                // The length: the default 256 bytes (SQL Language Reference 23, SYS_CONTEXT);
                // 1 to 4096 keeps that many bytes; 0, a negative number and more than 4096 give
                // NULL whatever the value is, so the value is not asked (measured: 4096 gives
                // the value, 4097 NULL, 0 and -1 NULL; the manual says the valid range is 1 to
                // 4000 and other values give the default, which 23.26.4 does in SQL and not in
                // PL/SQL).
                let limit = length.unwrap_or(256);
                if !(1..=4096).contains(&limit) {
                    return Ok(Value::Null);
                }
                let value = if userenv {
                    self.session_ask(SessionAsk::Context { namespace: "USERENV", attribute: &upper })?
                } else {
                    self.session_ask(SessionAsk::Context { namespace: &namespace, attribute: &attribute })?
                };
                match value {
                    Value::Null => Ok(Value::Null),
                    Value::Text(t) => {
                        let mut end = t.len().min(limit as usize);
                        while !t.is_char_boundary(end) {
                            end -= 1;
                        }
                        Ok(Value::text(t[..end].to_string()))
                    }
                    _ => Err(not_yet("a value of SYS_CONTEXT which is no text")),
                }
            }
        }
    }

    /// A session function asked of [`Sql::session`].
    fn session_ask(&mut self, ask: SessionAsk<'_>) -> Done<Value> {
        let answered = self.sql.borrow_mut().session(ask);
        Ok(match asked(answered)? {
            SessionValue::Null => Value::Null,
            SessionValue::Text(t) => Value::text(t),
            SessionValue::Integer(n) => Value::Number(Number::parse(&n.to_string()).ok_or_else(|| not_yet("an integer of the session which is no NUMBER"))?),
            SessionValue::Raw(bytes) => utl_raw::raw_value(bytes.to_vec()),
        })
    }

    /// TO_CHAR, TO_NUMBER, TO_DATE and TO_TIMESTAMP (SQL Language Reference 23, chapter 7, p.
    /// 426 to 444), with the default formats of the session.
    fn conversion(&mut self, name: &str, args: &[Expr], at: Pos) -> Done<Value> {
        let l = |l: convert::Lost| lost(l, at);
        if args.is_empty() || args.len() > 3 {
            return Err(not_yet(&format!("{name} with this many arguments")));
        }
        let v = self.value(&args[0])?;
        let fmt: Option<String> = match args.get(1) {
            None => None,
            Some(e) => match self.value(e)? {
                x if x.is_null_like() => None,
                x => Some(x.text_of().ok_or_else(|| not_yet(&format!("a format of {name} which is not a text")))?.to_string()),
            },
        };
        let nls_text: Option<String> = match args.get(2) {
            None => None,
            Some(e) => match self.value(e)? {
                x if x.is_null_like() => None,
                x => Some(x.text_of().ok_or_else(|| not_yet(&format!("an nls parameter of {name} which is not a text")))?.to_string()),
            },
        };
        let explicit_nls = args.len() == 3;
        match name {
            "TO_CHAR" => {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
                if let (Value::Boolean(b), true) = (&v, args.len() == 1 && gives_boolean_cast(&args[0])) {
                    return Ok(Value::text(if *b { "TRUE" } else { "FALSE" }.to_string()));
                }
                match &v {
                    Value::Number(n) => {
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, false).map_err(l)?,
                            None => Nls::session(),
                        };
                        let s = convert::format_number(n, fmt.as_deref().unwrap_or(""), &nls, explicit_nls).map_err(l)?;
                        Ok(Value::text(s))
                    }
                    // Without a format its text form; with one, that of its NUMBER, and NaN and
                    // the infinities are the # of the width of the format (measured: TO_CHAR(0.1d,
                    // '9.99999999999999999999') is '  .10000000000000001000', TO_CHAR(NaN, '99.99')
                    // '######'; SQL Language Reference 23, ch. 7, TO_CHAR (number)).
                    Value::Float(_) | Value::Double(_) if fmt.is_none() && nls_text.is_none() => Ok(Value::text(binary::text_form(&v, at).expect("a binary value")?)),
                    Value::Float(_) | Value::Double(_) => {
                        let x = binary::as_double(&v, at)?;
                        let f = fmt.as_deref().unwrap_or("");
                        if x.is_nan() || x.is_infinite() {
                            // Measured: the # of the width of the format plus one, and 64 of the
                            // text minimum formats TM, TM9 and TME (TO_CHAR(NaN, 'TM9')).
                            let tm = matches!(f.to_ascii_uppercase().as_str(), "TM" | "TM9" | "TME");
                            return Ok(Value::text("#".repeat(if tm { 64 } else { f.chars().count() + 1 })));
                        }
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, false).map_err(l)?,
                            None => Nls::session(),
                        };
                        let n = binary::to_number(&v, at)?;
                        Ok(Value::text(convert::format_number(&n, f, &nls, explicit_nls).map_err(l)?))
                    }
                    Value::Integer(i, _) => {
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, false).map_err(l)?,
                            None => Nls::session(),
                        };
                        let s = convert::format_number(&Number::from_i32(*i), fmt.as_deref().unwrap_or(""), &nls, explicit_nls).map_err(l)?;
                        Ok(Value::text(s))
                    }
                    Value::Date(d) => {
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, true).map_err(l)?,
                            None => Nls::session(),
                        };
                        let f = fmt.clone().unwrap_or_else(convert::date_format);
                        Ok(Value::text(convert::format_datetime(d, &f, None, &nls).map_err(l)?))
                    }
                    // Without a format, the digits are those of the precision of the value
                    // (measured: TO_CHAR of a TIMESTAMP(3) variable writes three, with FF nine:
                    // FF without digits writes nine digits whatever the precision).
                    Value::Timestamp(st) => {
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, true).map_err(l)?,
                            None => Nls::session(),
                        };
                        let (wall, zf) = stamp_wall(st)?;
                        let default = match st.zone {
                            Zone::Offset(_) => convert::timestamp_tz_format(),
                            _ => convert::timestamp_format(),
                        };
                        let explicit = fmt.is_some();
                        let f = fmt.as_deref().unwrap_or(&default);
                        let fraction = if explicit { 9 } else { st.digits };
                        Ok(Value::text(convert::format_datetime_zone(&wall, f, Some(fraction), &nls, zf).map_err(l)?))
                    }
                    Value::YearMonth(m) if fmt.is_none() && nls_text.is_none() => Ok(Value::text(convert::format_interval(crate::datetime::Interval::YearMonth(*m)))),
                    Value::DaySecond(n) if fmt.is_none() && nls_text.is_none() => Ok(Value::text(convert::format_interval(crate::datetime::Interval::DaySecond(*n)))),
                    Value::YearMonth(_) | Value::DaySecond(_) => Err(not_yet("TO_CHAR of an interval with a format")),
                    Value::Boolean(_) => Err(not_yet("TO_CHAR of a BOOLEAN")),
                    Value::Record(_) | Value::Collection(_) | Value::Cursor(_) => Err(Stop::Refused("TO_CHAR of a record or a collection, which the compilation refuses".into())),
                    // As it is, a CHAR with its blanks (measured on Oracle Database Free 23.26.4; SQL Language Reference 23, ch. 7, TO_CHAR (character)).
                    Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) if args.len() == 1 => Ok(Value::text(v.text_of().expect("a text").to_string())),
                    // With a format, also one which is NULL, it is that of its number (measured: TO_CHAR('12', '99') is ' 12', TO_CHAR('a', '99') is
                    // ORA-06502 with "character to number conversion error", and so is TO_CHAR('31-JAN-24', 'YYYY')).
                    Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t) => {
                        let nls = match &nls_text {
                            Some(t) => convert::nls_params(t, false).map_err(l)?,
                            None => Nls::session(),
                        };
                        let n = convert::parse_number(t, &Nls::session()).map_err(l)?;
                        Ok(Value::text(convert::format_number(&n, fmt.as_deref().unwrap_or(""), &nls, explicit_nls).map_err(l)?))
                    }
                    // TO_CHAR (character) converts a CLOB or NCLOB to the database character set
                    // as a VARCHAR2 (SQL Language Reference 19, ch. 7): a freed one is ORA-22275,
                    // one longer than a VARCHAR2 of PL/SQL is ORA-06502 as an assignment is.
                    Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) && args.len() == 1 => {
                        lob_value(l, &Type::Varchar2 { size: MAX_TEXT_BYTES as u32, chars: false }, at)
                    }
                    Value::Lob(_) => Err(not_yet("TO_CHAR of a LOB")),
                    Value::Null => Ok(Value::Null),
                    // An internal error: `Machine::look` comes before each read.
                    Value::Undefined(_) => Err(Stop::Refused("TO_CHAR of an undefined value, which was not looked at".into())),
                }
            }
            "TO_NUMBER" => {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
                let nls = match &nls_text {
                    Some(t) => convert::nls_params(t, false).map_err(l)?,
                    None => Nls::session(),
                };
                let t = match &v {
                    Value::Number(n) => return Ok(Value::Number(n.clone())),
                    Value::Integer(i, _) => return Ok(Value::Number(Number::from_i32(*i))),
                    // Measured: TO_NUMBER(0.1d) is .10000000000000001, of NaN ORA-06502; with a
                    // format, the text form is read against it (TO_NUMBER(1.5d, '9.9EEEE') is 1.5,
                    // TO_NUMBER(1.5d, '99.99') ORA-06502 without a detail).
                    v @ (Value::Float(_) | Value::Double(_)) => {
                        let n = binary::to_number(v, at)?;
                        if fmt.is_none() {
                            return Ok(Value::Number(n));
                        }
                        let t = binary::text_form(v, at).expect("a binary value")?;
                        return match &fmt {
                            Some(f) => convert::parse_number_format(&t, f, &nls).map(Value::Number).map_err(|l| lost(l, at)),
                            None => unreachable!(),
                        };
                    }
                    v => v.text_of().ok_or_else(|| not_yet("TO_NUMBER of a value which is not a number or a text"))?.to_string(),
                };
                let n = match &fmt {
                    Some(f) => convert::parse_number_format(&t, f, &nls).map_err(l)?,
                    None => convert::parse_number(&t, &nls).map_err(l)?,
                };
                Ok(Value::Number(n))
            }
            _ => {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
                let nls = match &nls_text {
                    Some(t) => convert::nls_params(t, true).map_err(l)?,
                    None => Nls::session(),
                };
                let t = v.text_of().ok_or_else(|| not_yet(&format!("{name} of a value which is not a text")))?.to_string();
                let f = match &fmt {
                    Some(f) => f.clone(),
                    None => if name == "TO_DATE" { convert::date_format() } else { convert::timestamp_format() },
                };
                let d = convert::parse_datetime(&t, &f, &nls).map_err(l)?;
                if name == "TO_DATE" {
                    Ok(Value::Date(d.whole_seconds()))
                } else {
                    datetime_value(d, true, at)
                }
            }
        }
    }

    /// TRUE, FALSE, or None for NULL of a value where a condition is wanted.
    fn truth(&self, v: &Value, _at: Pos) -> Done<Option<bool>> {
        match v {
            Value::Boolean(b) => Ok(Some(*b)),
            v if v.is_null_like() => Ok(None),
            _ => Err(not_yet("a value which is not BOOLEAN where a condition is")),
        }
    }

    /// Whether a value goes straight into a variable of NUMBER, a CAST of a text to INTEGER and the like not rounded: a host variable, a
    /// parameter, or a variable of a block or subprogram around the subprogram which runs. Into a variable of its own, or of a package, it is
    /// rounded (measured on Oracle Database Free 23.26.4, tests/measured/casts-targets.txt; the SQL Language Reference 19, ch. 2, has INTEGER as a
    /// NUMBER without digits after the point). All this is at the PLSQL_OPTIMIZE_LEVEL 2, the default, and 3; at 0 and 1 it is rounded everywhere. A host variable gets the
    /// digits; a parameter which got 12.5 was 13 where the same subprogram looked at it, and 12.5 after the call.
    fn straight_target(&self, p: Place, ty: &Type) -> Option<Unrounded> {
        match p {
            _ if *ty != Type::NUMBER => None,
            Place::Variable { frame, at } => (frame < self.locals.0 || frame == self.locals.0 && at < self.locals.1).then_some(Unrounded::Sometimes),
            Place::Bind(_) => Some(Unrounded::Host),
            Place::Package { .. } => None,
        }
    }

    /// The value of an expression which goes into a variable of this type: that of a CAST to BOOLEAN as a text or a number ([`gives_boolean_cast`]).
    fn value_into(&mut self, e: &Expr, to: &Type) -> Done<Value> {
        Ok(match self.value(e)? {
            Value::Boolean(b) if gives_boolean_cast(e) && takes_boolean_cast(to) => match to.family() {
                Family::Text => Value::text(if b { "TRUE" } else { "FALSE" }.to_string()),
                _ => Value::Number(Number::from_i32(i32::from(b))),
            },
            v => v,
        })
    }

    /// [`Machine::value_into`] where the value goes `straight`, so that Oracle does not round a CAST, or not always.
    fn value_for(&mut self, e: &Expr, to: &Type, straight: Option<Unrounded>) -> Done<Value> {
        let Some(how) = straight else { return self.value_into(e, to) };
        let mut casts = Vec::new();
        straight_casts(e, how, &mut casts);
        let casts = casts.into_iter().map(|(e, how)| (e.at, how)).collect();
        let before = std::mem::replace(&mut self.straight, casts);
        let v = self.value_into(e, to);
        self.straight = before;
        v
    }

    /// Refuses the second argument of an NVL whose first is not NULL if Oracle may stop at a CAST in it ([`Unrounded::Unneeded`]).
    fn unneeded_casts(&mut self, e: &Expr) -> Done<()> {
        let mut casts = Vec::new();
        straight_casts(e, Unrounded::Unneeded, &mut casts);
        for (cast, _) in casts {
            let ExprKind::Cast { value, data_type: ty, .. } = &cast.kind else { continue };
            if !self.straight.iter().any(|(at, how)| *at == cast.at && *how == Unrounded::Unneeded) || !matches!(data_type(ty)?, Type::Number { whole: Some(_), .. }) {
                continue;
            }
            if !self.is_without_calls(value) {
                return Err(not_yet(UNNEEDED));
            }
            let Ok(v) = self.value(value) else { return Err(not_yet(UNNEEDED)) };
            if v.is_null_like() || v.text_of().is_none() {
                continue;
            }
            if !matches!(cast_value(v, &Type::NUMBER, cast.at), Ok(Value::Number(n)) if n.fits(38, 0)) {
                return Err(not_yet(UNNEEDED));
            }
        }
        Ok(())
    }

    /// Whether an expression can be evaluated without a trace: literals, variables and functions of Oracle, no subprogram of the program and no sequence.
    fn is_without_calls(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Number(_) | ExprKind::Text(_) | ExprKind::Null | ExprKind::Bind(_) => true,
            ExprKind::Name(n) => self.callables(n).is_empty() && !n.last().is_some_and(|n| n.text == "NEXTVAL"),
            ExprKind::Call { name, arguments } => {
                let known = functions::is_function(self, name) || name.len() == 1 && name[0].text == "TO_CHAR" || self.designate_call(name, arguments).is_some();
                known && self.callables(name).is_empty() && arguments.iter().all(|a| self.is_without_calls(a))
            }
            ExprKind::Unary(_, x) => self.is_without_calls(x),
            ExprKind::Binary { left, right, .. } => self.is_without_calls(left) && self.is_without_calls(right),
            _ => false,
        }
    }

    fn place(&self, target: &Expr) -> Done<Place> {
        match &target.kind {
            ExprKind::Name(n) => self.find(n).ok_or_else(|| Stop::Refused("a name which is not declared".into())),
            ExprKind::Bind(b) => Ok(self.bind(b)),
            _ => Err(not_yet("this target of an assignment")),
        }
    }

    /// A named cursor attribute (LR 23, ch. 14, "Named Cursor Attribute"): %ISOPEN is FALSE for
    /// a cursor which is not open and for a NULL cursor variable; the others raise INVALID_CURSOR
    /// when it is not open. A cursor variable which another variable of the same cursor closed
    /// still has %ISOPEN TRUE, and the others raise INVALID_CURSOR (measured: CLOSE of one of two
    /// variables assigned to one another).
    fn cursor_attribute(&self, cursor: &[Name], attribute: &Name, at: Pos) -> Done<Value> {
        let invalid = || raised(1001, "ORA-01001: cursor number is invalid or does not exist", at);
        let Some(place) = self.find_cursor(cursor) else {
            return Err(Stop::Refused("a cursor attribute of a name which is not a cursor".into()));
        };
        let (state, open): (Option<&CursorState>, bool) = match place {
            CursorPlace::Explicit { frame, at } => {
                let st = &self.frames[frame].cursors[at].state;
                (Some(st), st.open)
            }
            CursorPlace::Variable(p) => match &self.variable(p).value {
                Value::Cursor(id) => (self.cursor_states.get(id), true),
                _ => (None, false),
            },
            CursorPlace::NotCursor => return Err(Stop::Refused("a cursor attribute of a variable which is not a cursor".into())),
        };
        if attribute.text == "ISOPEN" {
            return Ok(Value::Boolean(open));
        }
        let Some(st) = state else { return Err(invalid()) };
        if !st.open {
            return Err(invalid());
        }
        Ok(match attribute.text.as_str() {
            "FOUND" => st.found.map_or(Value::Null, Value::Boolean),
            "NOTFOUND" => st.found.map_or(Value::Null, |f| Value::Boolean(!f)),
            "ROWCOUNT" => Value::Number(Number::parse(&st.rowcount.to_string()).expect("a count is a number")),
            _ => return Err(Stop::Refused("a cursor attribute which is not known".into())),
        })
    }

    /// SQLERRM(n) (LR 23, ch. 14, "SQLERRM Function"): the message of the error whose SQLCODE is
    /// n, a number or a text, rounded (measured: -1476.7 is ORA-01477); NULL is NULL, 0 is
    /// "ORA-0000: normal, successful completion", 1 "User-Defined Exception", and -20000 to
    /// -20999 `ORA-n: ` (measured). Another code is refused, whose message the interpreter does
    /// not have, and so are codes which are no error of Oracle (measured: SQLERRM(-99999) is
    /// " 99999: non-ORACLE exception " and SQLERRM(5) " -5: non-ORACLE exception ", which no
    /// page explains).
    fn sqlerrm_of(&mut self, e: &Expr) -> Done<Value> {
        let v = self.value(e)?;
        if v.is_null_like() {
            return Ok(Value::Null);
        }
        let n = match fitted(v, &Type::NUMBER, false, e.at)? {
            Value::Number(n) => n,
            Value::Integer(i, _) => Number::from_i32(i),
            _ => return Err(not_yet("this argument of SQLERRM")),
        };
        let Some(n) = n.round_scale(0).as_integer() else { return Err(not_yet("SQLERRM of a code which is no error of Oracle")) };
        let text = match n {
            0 => NORMAL.to_string(),
            1 => "User-Defined Exception".to_string(),
            100 => old_messages(&self.options.version, &message_of(1403).unwrap_or_default()),
            n if n < 0 && n > -1_000_000 => match message_of(-n as i32) {
                Some(m) => old_messages(&self.options.version, &m),
                None => return Err(not_yet(&format!("the message of ORA-{:05}, which the interpreter does not have", -n))),
            },
            _ => return Err(not_yet("SQLERRM of a code which is no error of Oracle")),
        };
        Ok(Value::text(text))
    }

    /// The exception of a RAISE statement (LR 23, ch. 14, "RAISE Statement"): a predefined one
    /// with its message; a user-defined one with the code of its EXCEPTION_INIT, or ORA-06510,
    /// "PL/SQL: unhandled user-defined exception", whose SQLCODE is 1 (measured).
    fn raise(&self, name: &[Name]) -> Done<Raised> {
        let Some(Named::Exception { user, code }) = self.named(name) else {
            return Err(Stop::Refused("a RAISE of what is no exception, which the compilation refuses".into()));
        };
        let Some(sqlcode) = code else {
            let mut r = Raised::new(6510, message_of(6510).unwrap_or_default());
            r.sqlcode = 1;
            r.user = user;
            return Ok(r);
        };
        let ora = ora_of(sqlcode);
        let message = message_of(ora).ok_or_else(|| not_yet(&format!("the message of ORA-{ora:05}, which the interpreter does not have")))?;
        let mut r = Raised::new(ora, message);
        r.sqlcode = sqlcode;
        r.user = user;
        Ok(r)
    }

    /// RAISE_APPLICATION_ERROR (LR 23, ch. 12, "RAISE_APPLICATION_ERROR Procedure"): the code an
    /// integer from -20000 to -20999, else ORA-21000; the message at most 2048 bytes; with TRUE
    /// on the error stack, otherwise in place of it. Measured: the code is rounded (-20000.6 is
    /// -20001) and may be a text, NULL is 0, a NULL message is empty, a number is written as
    /// its text. A message of more than 2048 bytes is refused, as the manual does not tell what
    /// becomes of it. A NULL third argument replaces the stack, as the manual tells (Oracle
    /// Database Free 23.26.4 keeps it, measured).
    fn raise_application_error(&mut self, arguments: &[Expr], at: Pos) -> Done<Raised> {
        let v = self.value(&arguments[0])?;
        let n = if v.is_null_like() {
            0
        } else {
            let n = match fitted(v, &Type::NUMBER, false, arguments[0].at)? {
                Value::Number(n) => n,
                Value::Integer(i, _) => Number::from_i32(i),
                _ => return Err(not_yet("this error code of RAISE_APPLICATION_ERROR")),
            };
            n.round_scale(0).as_integer().ok_or_else(|| not_yet("an error code of RAISE_APPLICATION_ERROR beyond 18 digits"))?
        };
        if !(-20999..=-20000).contains(&n) {
            return Ok(Raised::new(21000, format!("ORA-21000: error number argument to raise_application_error of {n} is out of range")));
        }
        let m = for_varchar2(self.value(&arguments[1])?, at)?;
        let message = if m.is_null_like() { String::new() } else { as_text(&m, at)? };
        if message.len() > 2048 {
            return Err(not_yet("a message of RAISE_APPLICATION_ERROR of more than 2048 bytes, which the PL/SQL Language Reference 23 (12-19) does not allow"));
        }
        let keep = match arguments.get(2) {
            None => false,
            Some(k) => match self.value(k)? {
                Value::Boolean(b) => b,
                v if v.is_null_like() => false,
                _ => return Err(not_yet("this third argument of RAISE_APPLICATION_ERROR")),
            },
        };
        let mut r = Raised::new(-n as i32, format!("ORA-{}: {message}", -n));
        r.chained = !keep;
        Ok(r)
    }

    /// The bind values of a resolved statement of SQL, in the order of its slots: the name of
    /// each (for an answer of the description of the input) and the value of its `Bind`.
    fn resolved_binds(&mut self, r: &Resolved) -> Done<Vec<(String, Bind)>> {
        let mut binds = Vec::new();
        for slot in &r.slots {
            let (name, data_type, value) = match slot {
                Slot::Bind(b) => {
                    let p = self.bind(b.as_str());
                    self.look(p)?;
                    let v = self.variable(p);
                    (b.clone(), v.data_type.clone(), v.value.clone())
                }
                Slot::Variable(n) => {
                    let p = self.find(n.as_slice()).ok_or_else(|| not_yet("a name of a statement of SQL which is no variable"))?;
                    self.look(p)?;
                    let v = self.variable(p);
                    (n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join("."), v.data_type.clone(), v.value.clone())
                }
                // A field of a record or an element of a collection (measured on Oracle Free
                // 23.26.4: WHERE N = c(1) AND N = r.N). Its index is of PL/SQL, evaluated here.
                Slot::Path(e) => {
                    let ty = match self.designate(e) {
                        Some(composite::Designated::Path(p)) => p.data_type().clone(),
                        _ => return Err(not_yet("this field or element of a variable in a statement of SQL")),
                    };
                    (target_text(e), ty, self.value(e)?)
                }
                // An element of a host table: a value as any other (measured: SELECT
                // LENGTH(:1(2)) INTO :2 FROM DUAL reads the element).
                Slot::Element { name, index } => {
                    let base = Expr { kind: ExprKind::Bind(name.clone()), at: index.at, parentheses: Vec::new() };
                    let e = Expr { kind: ExprKind::Element { base: Box::new(base), arguments: vec![index.clone()] }, at: index.at, parentheses: Vec::new() };
                    let ty = match self.designate(&e) {
                        Some(composite::Designated::Path(p)) => p.data_type().clone(),
                        _ => return Err(not_yet("an element of a host table in a statement of SQL")),
                    };
                    (format!("{name}({})", target_text(index)), ty, self.value(&e)?)
                }
                // An element which the collection does not have, of any kind, deleted, past its
                // end or of a collection not initialized, is ORA-22160 with its index (measured
                // on Oracle Free 23.26.4; for a varray, index 0 too).
                Slot::ForallElement { collection, index, fields } => {
                    let p = self.find(collection).ok_or_else(|| Stop::Refused("a collection of FORALL which is not declared".into()))?;
                    if !matches!(self.variable(p).data_type, Type::Collection(_)) {
                        return Err(not_yet("FORALL of a variable which is no collection"));
                    }
                    self.look_at(p)?;
                    let idx = Expr { kind: ExprKind::Name(vec![Name { text: index.clone(), at: Pos::default() }]), at: Pos::default(), parentheses: Vec::new() };
                    let Value::Integer(i, _) = self.value(&idx)? else {
                        return Err(Stop::Refused("an index of FORALL which is no integer".into()));
                    };
                    let present = match &self.variable(p).value {
                        Value::Collection(Collection::Array(arr)) => i >= 1 && arr.get(i as usize - 1).is_some_and(|e| e.is_some()),
                        Value::Collection(Collection::ByInteger(map)) => map.contains_key(&i),
                        Value::Null => false,
                        _ => return Err(not_yet("FORALL of an element of a collection of this kind")),
                    };
                    if !present {
                        return Err(raised(22160, &format!("ORA-22160: element at index [{i}] does not exist"), Pos::default()));
                    }
                    let base = Expr { kind: ExprKind::Name(collection.clone()), at: Pos::default(), parentheses: Vec::new() };
                    let mut e = Expr { kind: ExprKind::Element { base: Box::new(base), arguments: vec![idx] }, at: Pos::default(), parentheses: Vec::new() };
                    for f in fields {
                        e = Expr { kind: ExprKind::Component { base: Box::new(e), name: f.clone() }, at: Pos::default(), parentheses: Vec::new() };
                    }
                    let ty = match self.designate(&e) {
                        Some(composite::Designated::Path(p)) => p.data_type().clone(),
                        _ => return Err(not_yet("this element of a collection in the DML statement of FORALL")),
                    };
                    let mut name = format!("{}({})", collection.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join("."), index);
                    for f in fields {
                        name.push('.');
                        name.push_str(&f.text);
                    }
                    (name, ty, self.value(&e)?)
                }
                // WHERE CURRENT OF: the ROWID of the last row which FETCH got (measured: before a
                // FETCH and after one which got no row it is ORA-01410; of a cursor which is not
                // open, ORA-01001).
                Slot::CursorRowid { cursor } => {
                    let Some(place) = self.find_cursor(cursor) else {
                        return Err(Stop::Refused("WHERE CURRENT OF a cursor which is not declared".into()));
                    };
                    let (open, rowid) = {
                        let st = self.cursor_state(place);
                        (st.is_some_and(|s| s.open), st.and_then(|s| s.rowid.clone()))
                    };
                    if !open {
                        return Err(raised(1001, "ORA-01001: cursor number is invalid or does not exist", Pos::default()));
                    }
                    let Some(rid) = rowid else {
                        return Err(raised(1410, "ORA-01410: The ROWID is invalid.", Pos::default()));
                    };
                    ("ROWID".to_string(), Type::Varchar2 { size: 4000, chars: false }, Value::text(rid))
                }
            };
            if matches!(data_type.family(), Family::Composite(_)) {
                return Err(not_yet("a host table itself in a statement of SQL, which takes an element :T(i) of it"));
            }
            let kind = bind_kind_for(&data_type);
            let value = match (&kind, &value) {
                (_, Value::Null) => None,
                (BindKind::Number, Value::Number(n)) => Some(n.client_text()),
                (BindKind::Number, Value::Integer(i, _)) => Some(i.to_string()),
                (BindKind::Date, Value::Date(d)) => Some(
                    convert::format_datetime(d, "YYYY-MM-DD HH24:MI:SS", None, &Nls::default()).map_err(|l| lost(l, Pos::default()))?,
                ),
                (BindKind::Date, Value::Timestamp(st)) => Some(
                    convert::format_datetime(&cast_wall(st)?, "YYYY-MM-DD HH24:MI:SS", None, &Nls::default()).map_err(|l| lost(l, Pos::default()))?,
                ),
                (BindKind::Boolean, Value::Boolean(b)) => Some(if *b { "TRUE".to_string() } else { "FALSE".to_string() }),
                (_, Value::YearMonth(m)) => Some(convert::format_interval(crate::datetime::Interval::YearMonth(*m))),
                (_, Value::DaySecond(n)) => Some(convert::format_interval(crate::datetime::Interval::DaySecond(*n))),
                (_, Value::Text(t) | Value::Char(t) | Value::NText(t) | Value::NChar(t)) => Some(t.clone()),
                // Its text form, which TO_BINARY_FLOAT or TO_BINARY_DOUBLE around the placeholder
                // makes its value again (`binary_wrapper`).
                (BindKind::Text, v @ (Value::Float(_) | Value::Double(_))) if matches!(slot, Slot::Variable(_)) => binary::text_form(v, Pos::default()).transpose()?,
                _ => return Err(not_yet("a value of this type in a statement of SQL")),
            };
            binds.push((name, Bind { value, kind }));
        }
        Ok(binds)
    }

    /// Puts a value of a statement of SQL into a target variable or a part of one.
    fn assign_value(&mut self, target: &Expr, v: Value, at: Pos) -> Done<()> {
        if let Some(done) = self.assign_path_value(target, v.clone(), at) {
            return done;
        }
        let p = self.place(target)?;
        let var = self.variable(p);
        let v = fitted(v, &var.data_type, var.not_null, at)?;
        self.variable_mut(p).value = v;
        Ok(())
    }

    /// The bind variables among the targets of a SELECT INTO which found `rows` rows, with what they have: after TOO_MANY_ROWS they
    /// are as they were, where a variable has the first row (measured: cases/sql.toml; the value is undefined, UPL002). After a
    /// target which cannot take its value, and after TOO_MANY_ROWS of RETURNING INTO, they have the new one.
    fn bind_targets(&mut self, targets: &[Expr], rows: usize) -> Done<Vec<(usize, Value, bool)>> {
        let mut out = Vec::new();
        for t in targets.iter().filter(|_| rows > 1) {
            if let ExprKind::Bind(b) = &t.kind {
                let i = self.bind_names[b];
                out.push((i, self.binds[i].value.clone(), self.given_binds.contains(&i)));
            } else if self.options.undefined_into.is_none() && self.is_of_bind(t) {
                return Err(not_yet("TOO_MANY_ROWS of a SELECT INTO an element of a bind variable, whose value after it was not measured"));
            }
        }
        Ok(out)
    }

    fn put_back(&mut self, binds: Vec<(usize, Value, bool)>) {
        for (i, v, given) in binds {
            self.binds[i].value = v;
            if !given {
                self.given_binds.remove(&i);
            }
        }
    }

    /// A statement of SQL, which the database executes, with the values of its bind variables
    /// (LR 23, 7.1). SELECT INTO without a row raises NO_DATA_FOUND, and with more than one
    /// TOO_MANY_ROWS, after the first row went into the variables (measured); SQL%ROWCOUNT is then 0
    /// and 1 (measured), and that of INSERT, UPDATE, DELETE and MERGE the rows which they
    /// processed, of COMMIT, ROLLBACK and SAVEPOINT 0 (measured). An error of the database raises
    /// its exception, after which SQL%ROWCOUNT is 0 (measured: ORA-00001).
    fn sql(&mut self, q: &SqlStatement, at: Pos) -> Done<()> {
        let r = self.resolved.get(&(self.sql_scope, at)).cloned().ok_or_else(|| not_yet("a statement of SQL which the compilation did not resolve"))?;
        let binds = self.resolved_binds(&r)?;
        let call = SqlCall { text: &r.text, written: &r.written, binds: &binds, query: q.kind == SqlKind::Select, dynamic: false };
        // RETURNING INTO (LR 23, ch. 14, "RETURNING INTO Clause"): with no row the targets keep
        // their values and SQL%ROWCOUNT is 0; with more rows than one (in a FORALL, see
        // `returning_kept`) it is TOO_MANY_ROWS (ORA-01422, with "DML Returning: Too many
        // rows"), the statement undone (measured on Oracle Free 23.26.4).
        if let Some(ret) = &q.returning {
            self.returned_whole(&ret.targets)?;
            let got = if ret.bulk {
                // During a FORALL the collections get the rows after the last iteration, and a
                // varray holds what the iterations before this one left room for.
                let before = self.forall_bulk_rows.as_ref().map_or(0, |all| all.len() as u64);
                let held = self.bulk_held(&ret.targets).map(|h| h.saturating_sub(before));
                self.sql.borrow_mut().execute_returning_bulk(&call, &r.kinds, held)
            } else {
                self.sql.borrow_mut().execute_returning(&call, &r.kinds, returning_kept(self.forall_ordinal))
            };
            let (count, rows) = match got {
                Ok(x) => x,
                Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
                Err(Failed::Database { code, message }) => {
                    self.rowcount = Some(0);
                    return Err(Stop::Raised(Raised::new(code, message)));
                }
            };
            self.rowcount = Some(count.max(rows.len() as u64));
            // RETURNING BULK COLLECT INTO (LR 23, ch. 13, "BULK COLLECT Clause"): each target
            // collection gets the values of all rows, as BULK COLLECT INTO a query does; during a
            // FORALL the rows of all its iterations go into the collections together.
            if ret.bulk {
                match self.forall_bulk_rows.as_mut() {
                    // More rows than a varray holds stop the FORALL with ORA-22165 at this
                    // iteration, whose changes the database undid; the collections get the rows
                    // which fit (measured on Oracle Free 23.26.4: two iterations into
                    // VARRAY(1) leave SQL%ROWCOUNT 1, one element and the first DELETE).
                    Some(all) => {
                        all.extend(rows);
                        let gathered = all.len() as u64;
                        if let Some(limit) = self.bulk_held(&ret.targets).filter(|&h| gathered > h) {
                            return Err(varray_overflow(limit, at));
                        }
                    }
                    None => self.bulk_into_targets(&ret.targets, &rows, at)?,
                }
                return Ok(());
            }
            let kept = returning_kept(self.forall_ordinal);
            let returned = count.max(rows.len() as u64);
            if returned > kept {
                // More rows than may be given back: TOO_MANY_ROWS at the row after the last one
                // which may, whose changes the database undid. The row which it may give back
                // goes into the targets first, and SQL%ROWCOUNT counts the rows up to that
                // after it for UPDATE and DELETE, none for INSERT and MERGE (measured on Oracle
                // AI Database 26ai Free 23.26.4: an UPDATE of three rows leaves SQL%ROWCOUNT 2
                // and the first value in the target, a MERGE of two 0; in a FORALL a second
                // iteration which updates rows adds 1, one which inserts a row 0, and leaves
                // the targets as the first iteration set them).
                if kept > 0 {
                    self.returning_into(q, &rows, at)?;
                }
                self.rowcount = Some(match q.kind {
                    SqlKind::Insert | SqlKind::Merge => 0,
                    _ => returned.min(kept + 1),
                });
                let mut r = Raised::new(
                    1422,
                    "ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows".into(),
                );
                r.exact = true;
                return Err(Stop::Raised(r));
            }
            self.returning_into(q, &rows, at)?;
            // "After a DML statement that affects zero rows, the values of the OUT bind variables are undefined, unless the DML
            // statement is a BULK or multiple-row operation" (LR 23, 7-2).
            if returned == 0 && self.forall_ordinal.is_none() {
                self.undefine(&ret.targets);
            }
            return Ok(());
        }
        let executed = if q.bulk { self.sql.borrow_mut().execute_bulk(&call) } else { self.sql.borrow_mut().execute(&call) };
        let done = match executed {
            Ok(done) => done,
            Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => {
                self.rowcount = Some(0);
                return Err(Stop::Raised(Raised::new(code, message)));
            }
        };
        match q.kind {
            // BULK COLLECT INTO (LR 23, ch. 13): every row, each collection replaced by the
            // values (measured: an associative array and a nested table lose the elements they
            // had, and with no row the collection is empty). SQL%ROWCOUNT is the rows.
            SqlKind::Select if q.bulk => {
                let fetched = self.bulk_fetched(&q.targets, done.rows.len());
                self.rowcount = Some(fetched as u64);
                self.bulk_into(q, &done.rows, at)?;
            }
            SqlKind::Select => {
                let Some(row) = done.rows.first() else {
                    self.rowcount = Some(0);
                    self.no_row = true;
                    return Err(raised(1403, "ORA-01403: no data found", at));
                };
                self.rowcount = Some(1);
                let binds = self.bind_targets(&q.targets, done.rows.len())?;
                if let Some(Type::Record(rec)) = q.targets.first().filter(|_| q.targets.len() == 1).and_then(|t| self.target_type(t)) {
                    if row.len() != rec.fields.len() {
                        return Err(not_yet("a row whose columns are not one for each field of the record of INTO"));
                    }
                    let mut values = Vec::with_capacity(row.len());
                    for (i, (f, b)) in rec.fields.iter().zip(row).enumerate() {
                        let v = binary::from_column(column_value(b, Some(&f.data_type))?, r.columns.get(i), Some(&f.data_type), at)?;
                        values.push(fitted_from_db(v, &f.data_type, f.not_null, at).map_err(|e| of_column(r.columns.get(i), e))?);
                    }
                    self.assign_whole(&q.targets[0], Value::Record(values), at)?;
                } else {
                    if row.len() != q.targets.len() {
                        return Err(not_yet("a row whose columns are not one for each target of INTO"));
                    }
                    for (i, (t, b)) in q.targets.iter().zip(row).enumerate() {
                        let to = self.target_type(t);
                        let v = binary::from_column(column_value(b, to.as_ref())?, r.columns.get(i), to.as_ref(), at)?;
                        self.assign_whole(t, v, at).map_err(|e| of_column(r.columns.get(i), e))?;
                    }
                }
                if done.rows.len() > 1 {
                    self.put_back(binds);
                    let mut r = Raised::new(1422, message_of(1422).expect("it has its message"));
                    r.exact = true;
                    return Err(Stop::Raised(r));
                }
            }
            // LOCK TABLE and SET TRANSACTION change no rows (measured: SQL%ROWCOUNT 0 and
            // SQL%FOUND FALSE after LOCK TABLE, 0 after SET TRANSACTION).
            // After COMMIT and ROLLBACK, UPDATE ... WHERE CURRENT OF still changes the row which
            // FETCH got (measured on Oracle Free 23.26.4: 1 row each).
            SqlKind::Commit | SqlKind::Rollback | SqlKind::Savepoint | SqlKind::LockTable | SqlKind::SetTransaction => self.rowcount = Some(0),
            _ => self.rowcount = Some(done.count),
        }
        Ok(())
    }

    /// Opens a cursor which `Sql` has for a query, and remembers its handle.
    fn open_sql(&mut self, call: &SqlCall) -> Done<u64> {
        let opened = self.sql.borrow_mut().open(call);
        match opened {
            Ok(handle) => {
                self.open_handles.push(handle);
                Ok(handle)
            }
            Err(Failed::Refused(why)) => Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => Err(Stop::Raised(Raised::new(code, message))),
        }
    }

    /// OPEN c [(arguments)] of an explicit cursor (LR 23, ch. 14, "OPEN Statement").
    fn open_cursor(&mut self, cursor: &[Name], arguments: &[Expr], at: Pos) -> Done<()> {
        let Some(CursorPlace::Explicit { frame, at: c_at }) = self.find_cursor(cursor) else {
            return Err(Stop::Refused("OPEN of a cursor which is not an explicit cursor".into()));
        };
        if self.frames[frame].cursors[c_at].state.open {
            // Measured: Oracle gives two ORA-06512 lines of the OPEN statement for this error.
            let mut r = Raised::new(6511, "ORA-06511: PL/SQL: cursor already open".into());
            r.lines.push(Trace::Line(at.line));
            r.lines.push(Trace::Line(at.line));
            return Err(Stop::Raised(r));
        }
        let (params, param_types, decl_at, with_rowid) = {
            let decl = &self.frames[frame].cursors[c_at];
            (decl.params.clone(), decl.param_types.clone(), decl.at, decl.with_rowid)
        };
        let mut values: Vec<Option<Value>> = vec![None; params.len()];
        for (i, arg) in arguments.iter().enumerate() {
            let (expr, k) = match &arg.kind {
                ExprKind::Association { choice: Some(choice), value } => {
                    let ExprKind::Name(n) = &choice.kind else {
                        return Err(Stop::Refused("a named argument of OPEN whose name is not a parameter".into()));
                    };
                    let Some(k) = params.iter().position(|p| p.name.text == n[0].text) else {
                        return Err(Stop::Refused("a named argument of OPEN which is not a parameter".into()));
                    };
                    (value.as_ref(), k)
                }
                _ => {
                    if i >= params.len() {
                        return Err(Stop::Refused("more arguments than the parameters of the cursor".into()));
                    }
                    (arg, i)
                }
            };
            let v = self.value(expr)?;
            values[k] = Some(fitted(v, &param_types[k], false, expr.at)?);
        }
        let mut vars = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let v = match &values[i] {
                Some(v) => v.clone(),
                None => match &p.default {
                    Some(d) => {
                        let v = self.value(d)?;
                        fitted(v, &param_types[i], false, d.at)?
                    }
                    None => return Err(Stop::Refused(format!("the parameter {} of the cursor {} has no value", p.name.text, cursor[0].text))),
                },
            };
            vars.push(Variable { name: p.name.text.clone(), data_type: param_types[i].clone(), value: v, constant: true, not_null: false, at: p.name.at });
        }
        let r = self.resolved.get(&(self.sql_scope, decl_at)).cloned().ok_or_else(|| not_yet("a cursor whose query was not resolved"))?;
        self.frames.push(Frame { variables: vars, ..Frame::default() });
        let binds = self.resolved_binds(&r);
        self.frames.pop();
        let binds = binds?;
        // A cursor with FOR UPDATE selects ROWID as an extra last column for WHERE CURRENT OF;
        // the written text stays that of the block, for the answers.
        let text = if with_rowid {
            add_rowid_to_query(&r.text).ok_or_else(|| not_yet("a cursor with FOR UPDATE whose query has no FROM"))?
        } else {
            r.text.clone()
        };
        let call = SqlCall { text: &text, written: &r.written, binds: &binds, query: true, dynamic: false };
        let handle = self.open_sql(&call)?;
        let decl = &mut self.frames[frame].cursors[c_at];
        decl.state = CursorState { handle: Some(handle), open: true, found: None, rowcount: 0, rowid: None, dynamic: false };
        Ok(())
    }

    /// The bind values of a dynamic statement of SQL, which takes its bind arguments in the order
    /// of their placeholders (LR 23, ch. 8, "Native Dynamic SQL").
    fn dynamic_binds(&mut self, text: &str, using: &[UsingArg]) -> Done<Vec<(String, Bind)>> {
        let names = placeholder_names(text);
        let mut binds = Vec::new();
        for (i, arg) in using.iter().enumerate() {
            let v = match arg.mode {
                ParamMode::Out => Value::Null,
                _ => self.value(&arg.expr)?,
            };
            let mut family = family_of(self, &arg.expr);
            if family.is_none() {
                family = match &v {
                    Value::Number(_) | Value::Integer(..) => Some(Family::Number),
                    Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) => Some(Family::Text),
                    _ => None,
                };
            }
            let bind = bind_for_value(&v, family, false)?;
            let name = names.get(i).cloned().unwrap_or_else(|| format!("{}", i + 1));
            binds.push((name, bind));
        }
        Ok(binds)
    }

    /// OPEN cv FOR a query of SQL or a string of SQL [USING arguments] (LR 23, ch. 14, "OPEN FOR
    /// Statement").
    fn open_reference_for(&mut self, cursor: &[Name], query: &OpenForQuery, using: &[UsingArg], at: Pos) -> Done<()> {
        let Some(CursorPlace::Variable(p)) = self.find_cursor(cursor) else {
            return Err(Stop::Refused("OPEN FOR of a cursor which is not a cursor variable".into()));
        };
        let (text, written, binds, dynamic) = match query {
            OpenForQuery::Static(_) => {
                let r = self.resolved.get(&(self.sql_scope, at)).cloned().ok_or_else(|| not_yet("a query of OPEN FOR which was not resolved"))?;
                let binds = self.resolved_binds(&r)?;
                (r.text, r.written, binds, false)
            }
            OpenForQuery::Dynamic(e) => {
                let v = self.value(e)?;
                let text = dynamic_text(&v, e.at)?;
                check_dynamic_binds(placeholder_names(&text).len(), using.len(), at)?;
                let binds = self.dynamic_binds(&text, using)?;
                let db_text = rewrite_dynamic_placeholders(&text);
                (db_text, text, binds, true)
            }
        };
        let call = SqlCall { text: &text, written: &written, binds: &binds, query: true, dynamic };
        let handle = self.open_sql(&call)?;
        // A cursor variable which is open is opened again: the query before is lost.
        let old = match &self.variable(p).value {
            Value::Cursor(id) => Some(*id),
            _ => None,
        };
        if let Some(id) = old {
            let old_handle = self.cursor_states.get_mut(&id).and_then(|st| {
                st.open = false;
                st.found = None;
                st.rowcount = 0;
                st.rowid = None;
                st.handle.take()
            });
            if let Some(h) = old_handle {
                self.close_handle(h);
            }
        }
        self.next_cursor_state += 1;
        let id = self.next_cursor_state;
        self.cursor_states.insert(id, CursorState { handle: Some(handle), open: true, found: None, rowcount: 0, rowid: None, dynamic });
        self.variable_mut(p).value = Value::Cursor(id);
        Ok(())
    }

    /// The row which FETCH got of a cursor with FOR UPDATE: its database query has ROWID as an
    /// extra last column, which is removed and kept in the cursor for WHERE CURRENT OF. A query
    /// of the answers has no extra column and its ROWID is a placeholder.
    fn take_hidden_rowid(&mut self, place: CursorPlace, mut row: Vec<Bind>, expected: usize, at: Pos) -> Done<Vec<Bind>> {
        let with_rowid = match place {
            CursorPlace::Explicit { frame, at: c } => self.frames[frame].cursors[c].with_rowid,
            _ => false,
        };
        if !with_rowid {
            return Ok(row);
        }
        let rid = if row.len() == expected + 1 {
            let b = row.pop().expect("the last is there");
            match bind_value(&b)? {
                Value::Text(s) | Value::Char(s) => s,
                Value::Null => return Err(raised(1410, "ORA-01410: The ROWID is invalid.", at)),
                _ => return Err(not_yet("a ROWID column of the database which is no text")),
            }
        } else if row.len() == expected {
            "ROWID".to_string()
        } else {
            return Err(not_yet("a row of a cursor whose columns are not those of its query"));
        };
        if let Some(st) = self.cursor_state_mut(place) {
            st.rowid = Some(rid);
        }
        Ok(row)
    }


    /// FETCH cursor [BULK COLLECT] INTO targets [LIMIT n] (LR 23, ch. 14, "FETCH Statement"; ch.
    /// 13, "BULK COLLECT Clause").
    fn fetch_cursor(&mut self, cursor: &[Name], targets: &[Expr], bulk: bool, limit: Option<&Expr>, at: Pos) -> Done<()> {
        let invalid = || raised(1001, "ORA-01001: cursor number is invalid or does not exist", at);
        let Some(place) = self.find_cursor(cursor) else {
            return Err(Stop::Refused("FETCH of a cursor which is not declared".into()));
        };
        let handle = match self.cursor_state(place) {
            Some(st) if st.open => st.handle.ok_or_else(invalid)?,
            _ => return Err(invalid()),
        };
        if bulk {
            let limit = match limit {
                None => None,
                Some(e) => match self.value(e)? {
                    Value::Null => return Err(raised(6500, "ORA-06500: PL/SQL: storage error", at)),
                    Value::Number(n) => match n.as_integer() {
                        Some(i) if i > 0 => Some(i as usize),
                        Some(_) => return Err(raised(6502, "ORA-06502: PL/SQL: value or conversion error", at)),
                        None => return Err(raised(6502, "ORA-06502: PL/SQL: value or conversion error", at)),
                    },
                    Value::Integer(i, _) if i > 0 => Some(i as usize),
                    Value::Integer(_, _) => return Err(raised(6502, "ORA-06502: PL/SQL: value or conversion error", at)),
                    _ => return Err(not_yet("a LIMIT of BULK COLLECT which is not a number")),
                },
            };
            let width = self.bulk_targets_width(targets);
            let records = targets.len() == 1 && self.target_type(&targets[0]).as_ref().and_then(record_elements).is_some();
            let dynamic = self.cursor_state(place).is_some_and(|st| st.dynamic);
            let mut rows: Vec<Vec<Bind>> = Vec::new();
            let mut reached_end = false;
            loop {
                if let Some(n) = limit {
                    if rows.len() >= n {
                        break;
                    }
                }
                let fetched = self.sql.borrow_mut().fetch(handle);
                let row = match fetched {
                    Ok(row) => row,
                    Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
                    Err(Failed::Database { code, message }) => return Err(Stop::Raised(Raised::new(code, message))),
                };
                let Some(row) = row else {
                    reached_end = true;
                    break;
                };
                let row = self.take_hidden_rowid(place, row, width, at)?;
                // A cursor variable whose query has other columns than the targets (measured on
                // Oracle Database Free 23.26.4): opened FOR a static query, it is ROWTYPE_MISMATCH
                // into collections of scalars; opened FOR a string, fewer columns are ORA-01007,
                // and more ORA-00932 with no types into a collection of records. What was not
                // measured is refused.
                if row.len() != width {
                    let fewer = row.len() < width;
                    return Err(match (dynamic, records, fewer) {
                        (false, false, _) => raised(6504, "ORA-06504: PL/SQL: Return types of Result Set variables or query do not match", at),
                        (true, _, true) => raised(1007, "ORA-01007: Reference to a variable not in SELECT clause.", at),
                        (true, true, false) => raised(932, "ORA-00932: expression is of data type -, which is incompatible with expected data type -", at),
                        _ => not_yet("FETCH BULK COLLECT of a cursor variable whose query has other columns than the targets, which was not measured in this case"),
                    });
                }
                rows.push(row);
            }
            let count = rows.len();
            self.bulk_into_targets(targets, &rows, at)?;
            if let Some(st) = self.cursor_state_mut(place) {
                st.found = Some(!reached_end && count > 0);
                st.rowcount += count as u64;
            }
            return Ok(());
        }
        let fetched = self.sql.borrow_mut().fetch(handle);
        let row = match fetched {
            Ok(row) => row,
            Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => return Err(Stop::Raised(Raised::new(code, message))),
        };
        match row {
            Some(row) => {
                let record = targets.first().filter(|_| targets.len() == 1).and_then(|t| self.target_type(t)).and_then(|ty| match ty {
                    Type::Record(r) => Some(r),
                    _ => None,
                });
                let expected = record.as_ref().map_or(targets.len(), |r| r.fields.len());
                let row = self.take_hidden_rowid(place, row, expected, at)?;
                if row.len() != expected {
                    return Err(raised(6504, "ORA-06504: PL/SQL: Return types of Result Set variables or query do not match", at));
                }
                if let Some(rec) = record {
                    let mut values = Vec::with_capacity(row.len());
                    for (f, b) in rec.fields.iter().zip(&row) {
                        let v = column_value(b, Some(&f.data_type))?;
                        values.push(fitted_from_db(v, &f.data_type, f.not_null, at)?);
                    }
                    self.assign_whole(&targets[0], Value::Record(values), at)?;
                } else {
                    for (t, b) in targets.iter().zip(&row) {
                        let v = column_value(b, self.target_type(t).as_ref())?;
                        self.assign_whole(t, v, at)?;
                    }
                }
                if let Some(st) = self.cursor_state_mut(place) {
                    st.found = Some(true);
                    st.rowcount += 1;
                }
            }
            None => {
                if let Some(st) = self.cursor_state_mut(place) {
                    st.found = Some(false);
                    st.rowid = None;
                }
            }
        }
        Ok(())
    }

    /// CLOSE cursor (LR 23, ch. 14, "CLOSE Statement").
    fn close_cursor(&mut self, cursor: &[Name], at: Pos) -> Done<()> {
        let invalid = || raised(1001, "ORA-01001: cursor number is invalid or does not exist", at);
        let Some(place) = self.find_cursor(cursor) else {
            return Err(Stop::Refused("CLOSE of a cursor which is not declared".into()));
        };
        match place {
            CursorPlace::Explicit { frame, at: c_at } => {
                let handle = {
                    let st = &mut self.frames[frame].cursors[c_at].state;
                    if !st.open {
                        return Err(invalid());
                    }
                    st.open = false;
                    st.found = None;
                    st.rowcount = 0;
                    st.rowid = None;
                    st.handle.take()
                };
                if let Some(h) = handle {
                    self.close_handle(h);
                }
            }
            CursorPlace::Variable(p) => {
                let id = match &self.variable(p).value {
                    Value::Cursor(id) => *id,
                    _ => return Err(invalid()),
                };
                if !self.cursor_states.get(&id).is_some_and(|st| st.open) {
                    return Err(invalid());
                }
                let handle = self.cursor_states.get_mut(&id).and_then(|st| {
                    st.open = false;
                    st.found = None;
                    st.rowcount = 0;
                    st.rowid = None;
                    st.handle.take()
                });
                if let Some(h) = handle {
                    self.close_handle(h);
                }
                self.variable_mut(p).value = Value::Null;
            }
            CursorPlace::NotCursor => return Err(Stop::Refused("CLOSE of a variable which is not a cursor".into())),
        }
        Ok(())
    }

    /// EXECUTE IMMEDIATE of a dynamic statement or block (LR 23, ch. 14, "EXECUTE IMMEDIATE
    /// Statement"; ch. 8, "Native Dynamic SQL").
    fn execute_immediate(&mut self, sql: &Expr, into: &[Expr], using: &[UsingArg], returning: &[Expr], bulk: bool, returning_bulk: bool, at: Pos) -> Done<()> {
        let v = self.value(sql)?;
        let text = dynamic_text(&v, sql.at)?;
        if is_dynamic_block(&text) {
            let unique = unique_placeholder_names(&text);
            check_dynamic_binds(unique.len(), using.len(), at)?;
            let (_, reads, writes) = block_bind_uses(&text);
            for (i, arg) in using.iter().enumerate() {
                if reads.get(i).copied().unwrap_or(false) && arg.mode == ParamMode::Out {
                    return Err(raised(6537, "ORA-06537: OUT bind variable bound to an IN position", at));
                }
                if writes.get(i).copied().unwrap_or(false) && arg.mode == ParamMode::In {
                    return Err(raised(6536, "ORA-06536: IN bind variable bound to an OUT position", at));
                }
            }
            let mut block_binds: Vec<BlockBind> = Vec::new();
            for arg in using {
                let v = match arg.mode {
                    ParamMode::Out => Value::Null,
                    _ => self.value(&arg.expr)?,
                };
                let mut family = family_of(self, &arg.expr);
                if family.is_none() {
                    family = match &v {
                        Value::Number(_) | Value::Integer(..) => Some(Family::Number),
                        Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) => Some(Family::Text),
                        _ => None,
                    };
                }
                let mut bind = bind_for_value(&v, family, false)?;
                // Its family is that of a text, whose characters are not the bytes of the RAW.
                if matches!(self.target_type(&arg.expr), Some(Type::Raw { .. })) {
                    bind.kind = BindKind::Raw;
                }
                block_binds.push(BlockBind::One(bind));
            }
            // Its binds are variables of PL/SQL, not those of the client: a text which the block may give a
            // value, and a RAW, has the length of its variable, and a parameter that of its argument (`of_argument`), but a
            // CHAR which is only OUT 2000 bytes, an NCHAR 1000 characters (measured on Oracle Database Free
            // 23.26.4, T0570).
            let bind_sizes = using
                .iter()
                .map(|arg| match (arg.mode, self.target_type(&arg.expr)) {
                    (ParamMode::In, _) => (0, false),
                    (ParamMode::Out, Some(Type::Char { .. })) => (2000, false),
                    (ParamMode::Out, Some(Type::Nchar { .. })) => (1000, true),
                    (_, Some(Type::Raw { size })) => (size, false),
                    (_, Some(ty)) => match of_argument(&ty, &Type::Varchar2 { size: 0, chars: false }) {
                        Some(Type::Varchar2 { size, chars }) => (size, chars),
                        _ => (0, false),
                    },
                    (_, None) => (0, false),
                })
                .collect();
            let options = Options { text_bind: 32767, bind_sizes, call: false, ..self.options.clone() };
            let result = one_statement(&text, &mut block_binds, &mut **self.sql.borrow_mut(), &mut *self.session, &options);
            match result {
                Ok(_) => {}
                Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
                Err(Failed::Database { code, message }) => return Err(Stop::Raised(Raised::new(code, message))),
            }
            for (arg, b) in using.iter().zip(block_binds) {
                if arg.mode != ParamMode::In {
                    if let BlockBind::One(b) = b {
                        let v = bind_value(&b)?;
                        let given = self.given_binds.clone();
                        self.assign_value(&arg.expr, v, arg.expr.at)?;
                        if arg.mode == ParamMode::InOut {
                            self.given_binds = given;
                        }
                    }
                }
            }
            self.rowcount = Some(1);
            return Ok(());
        }
        let first = first_word(&text);
        if first == "CALL" {
            let words = tokens(&text).unwrap_or_default();
            if let Some(Kind::Word(name)) = words.get(1).map(|t| &t.kind) {
                if self.session.stored.kind_of(name).is_some() {
                    return Err(not_yet(&format!("EXECUTE IMMEDIATE of CALL of {name}, which the program created and the interpreter has")));
                }
            }
        }
        if let Some(named) = session_settings(&text).filter(|_| !self.session.with_database) {
            return Err(not_yet(&format!("EXECUTE IMMEDIATE of {first} in {}", without_database(&named))));
        }
        let is_query = first == "SELECT" || first == "WITH";
        if bulk {
            if !is_query {
                return Err(not_yet("BULK COLLECT of EXECUTE IMMEDIATE which is not a query"));
            }
            check_dynamic_binds(placeholder_names(&text).len(), using.len(), at)?;
            let binds = self.dynamic_binds(&text, using)?;
            let db_text = rewrite_dynamic_placeholders(&text);
            let call = SqlCall { text: &db_text, written: &text, binds: &binds, query: true, dynamic: true };
            let done = match self.sql.borrow_mut().execute_bulk(&call) {
                Ok(done) => done,
                Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
                Err(Failed::Database { code, message }) => {
                    self.rowcount = Some(0);
                    return Err(Stop::Raised(Raised::new(code, message)));
                }
            };
            let rows = done.rows;
            // A query with fewer columns than the targets take is ORA-01007, with more ORA-00932
            // with no types, into collections of scalars and of records (measured on Oracle
            // Database Free 23.26.4).
            let width = self.bulk_targets_width(into);
            if rows.iter().any(|r| r.len() < width) {
                return Err(raised(1007, "ORA-01007: Reference to a variable not in SELECT clause.", at));
            }
            if rows.iter().any(|r| r.len() > width) {
                return Err(raised(932, "ORA-00932: expression is of data type -, which is incompatible with expected data type -", at));
            }
            self.bulk_into_targets(into, &rows, at)?;
            self.rowcount = Some(rows.len() as u64);
            return Ok(());
        }
        if !into.is_empty() {
            check_dynamic_binds(placeholder_names(&text).len(), using.len(), at)?;
            let binds = self.dynamic_binds(&text, using)?;
            let db_text = rewrite_dynamic_placeholders(&text);
            let call = SqlCall { text: &db_text, written: &text, binds: &binds, query: true, dynamic: true };
            let result = self.sql.borrow_mut().execute(&call);
            let done = match result {
                Ok(done) => done,
                Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
                Err(Failed::Database { code, message }) => {
                    self.rowcount = Some(0);
                    return Err(Stop::Raised(Raised::new(code, message)));
                }
            };
            let Some(row) = done.rows.first() else {
                self.rowcount = Some(0);
                self.no_row = true;
                return Err(raised(1403, "ORA-01403: no data found", at));
            };
            self.rowcount = Some(1);
            let binds = self.bind_targets(into, done.rows.len())?;
            if let Some(Type::Record(rec)) = into.first().filter(|_| into.len() == 1).and_then(|t| self.target_type(t)) {
                if row.len() != rec.fields.len() {
                    return Err(not_yet("a row whose columns are not one for each field of the record of INTO"));
                }
                let mut values = Vec::with_capacity(row.len());
                for (f, b) in rec.fields.iter().zip(row) {
                    let v = column_value(b, Some(&f.data_type))?;
                    values.push(fitted_from_db(v, &f.data_type, f.not_null, at)?);
                }
                self.assign_whole(&into[0], Value::Record(values), at)?;
            } else {
                if row.len() != into.len() {
                    return Err(not_yet("a row whose columns are not one for each target of INTO"));
                }
                for (t, b) in into.iter().zip(row) {
                    let v = column_value(b, self.target_type(t).as_ref())?;
                    self.assign_value(t, v, at)?;
                }
            }
            if done.rows.len() > 1 {
                self.put_back(binds);
                let mut r = Raised::new(1422, message_of(1422).expect("it has its message"));
                r.exact = true;
                return Err(Stop::Raised(r));
            }
            return Ok(());
        }
        if is_query && returning.is_empty() {
            // LR 23, 14.8: a SELECT with no INTO never runs.
            self.rowcount = Some(0);
            return Ok(());
        }
        if !returning.is_empty() || returning_bulk || using.iter().any(|a| a.mode != ParamMode::In) || returning_placeholders(&text) > 0 {
            return self.execute_dynamic_returning(&text, using, returning, returning_bulk, at);
        }
        check_dynamic_binds(placeholder_names(&text).len(), using.len(), at)?;
        let binds = self.dynamic_binds(&text, using)?;
        let db_text = rewrite_dynamic_placeholders(&text);
        let call = SqlCall { text: &db_text, written: &text, binds: &binds, query: false, dynamic: true };
        let result = self.sql.borrow_mut().execute(&call);
        let result = self.session_again(&text, result);
        let count = match result {
            Ok(done) => done.count,
            Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => {
                self.rowcount = Some(0);
                return Err(Stop::Raised(Raised::new(code, message)));
            }
        };
        self.rowcount = Some(count);
        Ok(())
    }

    /// The conversions which follow a dynamic statement that may have changed the settings of the session, in this block too, go by the
    /// new formats and time zones. An error of the statement is told before one of reading them.
    fn session_again<T>(&mut self, text: &str, result: Answered<T>) -> Answered<T> {
        if !self.session.with_database || matches!(result, Err(Failed::Refused(_))) || !changes_session(text) {
            return result;
        }
        self.session.altered();
        let again = self.session.known(text, &mut **self.sql.borrow_mut(), self.options);
        match (result, again) {
            (_, Err(Failed::Refused(why))) => Err(Failed::Refused(why)),
            (Ok(_), Err(failed)) => Err(failed),
            (result, _) => result,
        }
    }

    /// Refuses a RETURNING INTO whose targets, their fields or their elements are TIMESTAMP variables where the database would give their
    /// values as texts which leave out a part of them ([`convert::returned_loses`]); before anything is executed.
    fn returned_whole(&self, targets: &[Expr]) -> Done<()> {
        fn stamps(t: &Type) -> bool {
            match t {
                Type::Timestamp { .. } | Type::TimestampTz { .. } | Type::TimestampLtz { .. } => true,
                Type::Record(r) => r.fields.iter().any(|f| stamps(&f.data_type)),
                Type::Collection(c) => stamps(&c.element),
                _ => false,
            }
        }
        if !self.session.with_database || !targets.iter().any(|t| self.target_type(t).is_some_and(|t| stamps(&t))) {
            return Ok(());
        }
        match convert::returned_loses() {
            None => Ok(()),
            Some(format) => Err(not_yet(&format!(
                "RETURNING INTO a TIMESTAMP variable, as the text of the value in the session ({format}) may not tell the year with its century and era (SYYYY), the \
                 month, the day, the time of day with its fraction and the time zone; a VARCHAR2 variable with TO_CHAR and a format which has \
                 them, an ALTER SESSION before the block, or plsql = \"database\" of [database] gives it whole"
            ))),
        }
    }

    /// A dynamic DML statement with RETURNING INTO (LR 23, ch. 14, "EXECUTE IMMEDIATE Statement",
    /// "RETURNING INTO Clause"): the IN bind variables of USING come first, and then the OUT
    /// ones, either of USING or of the dynamic RETURNING INTO.
    fn execute_dynamic_returning(&mut self, text: &str, using: &[UsingArg], returning: &[Expr], bulk: bool, at: Pos) -> Done<()> {
        let placeholder_list = placeholder_names(text);
        check_dynamic_binds(placeholder_list.len(), using.len() + returning.len(), at)?;
        let returning_count = returning_placeholders(text);
        let returning_start = placeholder_list.len().saturating_sub(returning_count);
        let mut pos = 0usize;
        while pos < using.len() {
            match (pos < returning_start, using[pos].mode) {
                (true, ParamMode::Out) => return Err(raised(6537, "ORA-06537: OUT bind variable bound to an IN position", at)),
                (false, ParamMode::In) => return Err(raised(6536, "ORA-06536: IN bind variable bound to an OUT position", at)),
                _ => {}
            }
            pos += 1;
        }
        let names = placeholder_list;
        let mut in_binds: Vec<(String, Bind)> = Vec::new();
        let mut out_targets: Vec<(Expr, bool)> = Vec::new();
        let mut out_kinds: Vec<ReturnKind> = Vec::new();
        for (pos, arg) in using.iter().enumerate() {
            let is_out = pos >= returning_start;
            let v = match arg.mode {
                ParamMode::Out => Value::Null,
                _ => self.value(&arg.expr)?,
            };
            let mut family = family_of(self, &arg.expr);
            if family.is_none() {
                family = match &v {
                    Value::Number(_) | Value::Integer(..) => Some(Family::Number),
                    Value::Text(_) | Value::Char(_) | Value::NText(_) | Value::NChar(_) => Some(Family::Text),
                    _ => None,
                };
            }
            let bind = bind_for_value(&v, family, false)?;
            if is_out {
                out_kinds.push(if family == Some(Family::Number) { ReturnKind::Number } else { self.target_type(&arg.expr).map_or(ReturnKind::Text, |t| ReturnKind::of(&t)) });
                out_targets.push((arg.expr.clone(), family == Some(Family::Number)));
            } else {
                let name = names.get(pos).cloned().unwrap_or_else(|| format!("{}", pos + 1));
                in_binds.push((name, bind));
            }
        }
        if bulk {
            // RETURNING BULK COLLECT INTO collections (LR 23, ch. 13, "BULK COLLECT Clause"):
            // the kind of each value is that of the elements of its collection.
            for target in returning {
                let element = match self.target_type(target) {
                    Some(Type::Collection(c)) => c.element.clone(),
                    _ => return Err(not_yet("a target of RETURNING BULK COLLECT INTO which is no collection")),
                };
                out_kinds.push(match element.family() {
                    Family::Number => ReturnKind::Number,
                    Family::Boolean => ReturnKind::Boolean,
                    _ => ReturnKind::of(&element),
                });
            }
        } else {
            for target in returning {
                let family = family_of(self, target);
                let number = family == Some(Family::Number);
                out_kinds.push(if number { ReturnKind::Number } else { self.target_type(target).map_or(ReturnKind::Text, |t| ReturnKind::of(&t)) });
                out_targets.push((target.clone(), number));
            }
        }
        self.returned_whole(returning)?;
        self.returned_whole(&out_targets.iter().map(|t| t.0.clone()).collect::<Vec<_>>())?;
        let db_text = rewrite_dynamic_placeholders(text);
        let call = SqlCall { text: &db_text, written: text, binds: &in_binds, query: false, dynamic: true };
        let returned = if bulk {
            let held = self.bulk_held(returning);
            self.sql.borrow_mut().execute_returning_bulk(&call, &out_kinds, held)
        } else {
            self.sql.borrow_mut().execute_returning(&call, &out_kinds, 1)
        };
        let result = match self.session_again(text, returned) {
            Ok(r) => r,
            Err(Failed::Refused(why)) => return Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => {
                self.rowcount = Some(0);
                return Err(Stop::Raised(Raised::new(code, message)));
            }
        };
        let (count, rows) = result;
        if bulk {
            self.rowcount = Some(count.max(rows.len() as u64));
            self.bulk_into_targets(returning, &rows, at)?;
            return Ok(());
        }
        self.rowcount = Some(count);
        if let Some(row) = rows.first() {
            if row.len() != out_targets.len() {
                return Err(not_yet("a RETURNING INTO whose values are not one for each target"));
            }
            for ((target, _), b) in out_targets.iter().zip(row) {
                let v = bind_value(b)?;
                self.assign_value(target, v, at)?;
            }
        }
        if count == 0 && rows.is_empty() {
            // As of static SQL: undefined (LR 23, 7-2).
            let targets: Vec<Expr> = out_targets.iter().map(|t| t.0.clone()).collect();
            self.undefine(&targets);
        }
        if count > 1 || rows.len() > 1 {
            // As of static SQL (see `sql`): SQL%ROWCOUNT counts two rows of UPDATE and DELETE,
            // none of MERGE (measured on Oracle AI Database 26ai Free 23.26.4: 2 for an UPDATE
            // of three rows, 0 for a MERGE of two, the first value in the target).
            let first = text.trim_start().split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("").to_ascii_uppercase();
            self.rowcount = Some(if first == "INSERT" || first == "MERGE" { 0 } else { count.max(rows.len() as u64).min(2) });
            let mut r = Raised::new(
                1422,
                "ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows".into(),
            );
            r.exact = true;
            return Err(Stop::Raised(r));
        }
        Ok(())
    }

    /// BULK COLLECT INTO (LR 23, ch. 13, "BULK COLLECT Clause"): each target collection gets
    /// the values of its column, converted to its element type by `fitted` (measured: a number
    /// into a collection of VARCHAR2, and a text into one of NUMBER).
    fn bulk_into(&mut self, q: &SqlStatement, rows: &[Vec<Bind>], at: Pos) -> Done<()> {
        self.bulk_into_targets(&q.targets, rows, at)
    }

    /// The type of a target of BULK COLLECT, and whether it is a path in a composite.
    fn bulk_target_type(&mut self, t: &Expr) -> Done<(Type, bool)> {
        Ok(match &t.kind {
            ExprKind::Name(_) | ExprKind::Bind(_) if self.designate(t).is_none() => {
                let p = self.place(t)?;
                (self.variable(p).data_type.clone(), false)
            }
            _ => match self.designate(t) {
                Some(composite::Designated::Path(p)) => (p.data_type().clone(), true),
                _ => return Err(not_yet("this target of BULK COLLECT INTO")),
            },
        })
    }

    /// The rows which BULK COLLECT of a query fetches into its targets: all of them, or as many
    /// as the smallest varray among the targets holds (measured on Oracle Free 23.26.4: three
    /// rows into VARRAY(2) give ORA-22165 with SQL%ROWCOUNT 2, where RETURNING gives 3).
    fn bulk_fetched(&mut self, targets: &[Expr], rows: usize) -> usize {
        self.bulk_held(targets).map_or(rows, |held| rows.min(held as usize))
    }

    /// The rows which the targets of BULK COLLECT hold: the smallest LIMIT of a varray among them,
    /// or `None` with no varray.
    fn bulk_held(&mut self, targets: &[Expr]) -> Option<u64> {
        let mut held: Option<u64> = None;
        for t in targets {
            if let Ok((Type::Collection(c), _)) = self.bulk_target_type(t) {
                if let CollectionKind::Varray { limit } = c.kind {
                    held = Some(held.map_or(limit as u64, |h| h.min(limit as u64)));
                }
            }
        }
        held
    }

    /// How many columns BULK COLLECT INTO these targets takes (see [`bulk_width`]).
    fn bulk_targets_width(&self, targets: &[Expr]) -> usize {
        let types: Vec<Option<Type>> = targets.iter().map(|t| self.target_type(t)).collect();
        bulk_width(&types)
    }

    /// Assigns the rows of BULK COLLECT to their collection targets (LR 23, ch. 13, "BULK COLLECT
    /// Clause"): each target collection replaces what it had. A collection of records alone gets
    /// a record of each row, its fields by position. A varray gets at most its limit, and more
    /// rows are ORA-22165 (measured on Oracle Database Free 23.26.4, of scalars and of records:
    /// "given index [3] must be in the range of [1] to [2]").
    fn bulk_into_targets(&mut self, targets: &[Expr], rows: &[Vec<Bind>], at: Pos) -> Done<()> {
        let width = self.bulk_targets_width(targets);
        for row in rows {
            if row.len() != width {
                return Err(not_yet("a row whose columns are not one for each target of INTO"));
            }
        }
        let records = match targets {
            [t] => self.target_type(t).as_ref().and_then(record_elements),
            _ => None,
        };
        for (i, t) in targets.iter().enumerate() {
            let (ty, path) = self.bulk_target_type(t)?;
            let Type::Collection(c) = ty else { return Err(not_yet("a target of BULK COLLECT INTO which is no collection")) };
            // A varray has room for its LIMIT elements: ORA-22165, measured on Oracle Free
            // 23.26.4 with BULK COLLECT into VARRAY(1) of three rows; the collection keeps the
            // elements which fit.
            let overflow = match c.kind {
                CollectionKind::Varray { limit } if rows.len() as u32 > limit => Some(limit),
                _ => None,
            };
            let take = overflow.map_or(rows.len(), |limit| limit as usize);
            let mut elements = Vec::with_capacity(take);
            for row in &rows[..take] {
                match &records {
                    Some(rec) => {
                        let mut fields = Vec::with_capacity(rec.fields.len());
                        for (f, b) in rec.fields.iter().zip(row) {
                            fields.push(bulk_fitted(column_value(b, Some(&f.data_type))?, &f.data_type, f.not_null, at)?);
                        }
                        elements.push(Value::Record(fields));
                    }
                    None => elements.push(bulk_fitted(column_value(&row[i], Some(&c.element))?, &c.element, c.not_null, at)?),
                }
            }
            let value = Value::Collection(match c.kind {
                CollectionKind::Associative { by_text: None } => {
                    Collection::ByInteger(elements.into_iter().enumerate().map(|(j, v)| (j as i32 + 1, v)).collect())
                }
                CollectionKind::Associative { by_text: Some(_) } => return Err(not_yet("BULK COLLECT into an associative array indexed by VARCHAR2")),
                CollectionKind::Varray { .. } | CollectionKind::NestedTable => Collection::Array(elements.into_iter().map(Some).collect()),
            });
            if path {
                if let Some(done) = self.assign_path_value(t, value, at) {
                    done?;
                }
            } else {
                let p = self.place(t)?;
                let var = self.variable(p);
                let v = fitted(value, &var.data_type, var.not_null, at)?;
                self.variable_mut(p).value = v;
            }
            if let Some(limit) = overflow {
                return Err(varray_overflow(limit as u64, at));
            }
        }
        Ok(())
    }

    /// Whether a target is a part of a record or a collection, as `R.F`, whose name alone is not that of a variable.
    fn is_part(&self, t: &Expr) -> bool {
        matches!(&t.kind, ExprKind::Name(n) if self.find(n).is_none()) && matches!(self.designate(t), Some(composite::Designated::Path(_)))
    }

    /// The type of a variable, a bind variable or a part of one, as a target of INTO.
    fn target_type(&self, t: &Expr) -> Option<Type> {
        match &t.kind {
            ExprKind::Bind(b) => Some(self.variable(self.bind(b)).data_type.clone()),
            ExprKind::Name(n) if !self.is_part(t) => self.find(n).map(|p| self.variable(p).data_type.clone()),
            _ => match self.designate(t) {
                Some(composite::Designated::Path(p)) => Some(p.data_type().clone()),
                _ => None,
            },
        }
    }

    /// Assigns a value to a variable, a part of it or a bind variable.
    fn assign_whole(&mut self, t: &Expr, v: Value, at: Pos) -> Done<()> {
        if let Some(done) = self.assign_path_value(t, v.clone(), at) {
            return done;
        }
        let p = self.place(t)?;
        let var = self.variable(p);
        let v = fitted_from_db(v, &var.data_type, var.not_null, at)?;
        self.variable_mut(p).value = v;
        Ok(())
    }

    /// Puts the values which RETURNING ... INTO gave back into its targets: a record gets the
    /// fields of the row, or each target its value, converted as an assignment converts.
    fn returning_into(&mut self, q: &SqlStatement, rows: &[Vec<Bind>], at: Pos) -> Done<()> {
        let Some(r) = &q.returning else { return Ok(()) };
        let Some(row) = rows.first() else { return Ok(()) };
        if r.targets.len() == 1 {
            if let Some(Type::Record(rec)) = self.target_type(&r.targets[0]) {
                if row.len() != rec.fields.len() {
                    return Err(not_yet("a RETURNING INTO a record whose fields are not one for each value"));
                }
                let mut values = Vec::with_capacity(row.len());
                for (f, b) in rec.fields.iter().zip(row) {
                    let v = cell_value(b)?;
                    values.push(fitted_from_db(v, &f.data_type, f.not_null, at)?);
                }
                return self.assign_whole(&r.targets[0], Value::Record(values), at);
            }
        }
        if row.len() != r.targets.len() {
            return Err(not_yet("a RETURNING INTO whose values are not one for each target"));
        }
        for (t, b) in r.targets.iter().zip(row) {
            let v = cell_value(b)?;
            self.assign_whole(t, v, at)?;
        }
        Ok(())
    }

    /// A block: an exception of its declarations goes to the enclosing block at once (LR 23, ch.
    /// 12, "Propagation of Exceptions Raised in Declarations", Example 12-16), and one of its body
    /// to the first handler which has it, or to the enclosing block.
    fn block(&mut self, b: &Block) -> Done<()> {
        self.frames.push(Frame::new(&b.labels));
        let done = match self.declarations(&b.declarations) {
            Ok(()) => match self.sequence(&b.body) {
                Err(Stop::Raised(r)) => self.handled(&b.handlers, r),
                done => done,
            },
            Err(e) => Err(e),
        };
        self.frames.pop();
        done
    }

    /// The type of a parameter or of the value of a function: RAW, which has no length there,
    /// takes a value of any, as VARCHAR2 does (PL/SQL Language Reference 19, "Formal Parameter Declaration"; "Formal Parameters of Constrained Subtypes").
    fn unconstrained(&self, t: &DataType) -> Done<(Type, bool)> {
        let (ty, not_null) = self.declared_type(t)?;
        Ok((if raw_of_any_length(t) && matches!(ty, Type::Raw { .. }) { Type::Raw { size: 32767 } } else { ty }, not_null))
    }

    /// A call of a local PROCEDURE or FUNCTION: the arguments fit as the compilation found them;
    /// IN parameters which are variables of the caller are those variables (measured: a procedure
    /// which changes an outer variable is seen through its IN parameter), others are copies; OUT
    /// and IN OUT parameters are copies, the OUT one NULL at first (measured), given back after
    /// the subprogram ends normally, and not when it raises (measured). The error stack gets the
    /// line of this call after those of the subprogram (measured).
    fn call_subprogram(&mut self, sub: &Subprogram, arguments: &[Expr], at: Pos) -> Done<Option<Value>> {
        let (locals, straight) = (self.locals, std::mem::take(&mut self.straight));
        let done = self.call_subprogram_at(sub, arguments, at);
        (self.locals, self.straight) = (locals, straight);
        match done {
            Err(Stop::Raised(mut r)) => {
                r.lines.push(Trace::Line(at.line));
                Err(Stop::Raised(r))
            }
            other => other,
        }
    }

    fn call_subprogram_at(&mut self, sub: &Subprogram, arguments: &[Expr], _at: Pos) -> Done<Option<Value>> {
        let assigned = match match_arguments(sub, arguments) {
            Ok(a) => a,
            Err(_) => return Err(Stop::Refused("arguments which do not fit the parameters, which the compilation refuses".into())),
        };
        struct Out {
            place: Place,
            at: Pos,
            index: usize,
        }
        let mut frame = Frame::default();
        let mut outs: Vec<Out> = Vec::new();
        for (pi, p) in sub.parameters.iter().enumerate() {
            let (ty, inherited) = self.unconstrained(&p.data_type)?;
            let not_null = inherited || ty.not_null();
            let actual = assigned[pi].map(|i| argument_value(&arguments[i]));
            match p.mode {
                ParameterMode::In => {
                    // A stored subprogram sees no variable of its caller, so its IN parameters are
                    // copies; so is one whose argument is converted, as a RAW for a VARCHAR2, or a VARCHAR2 for a CHAR, which is
                    // compared blank-padded.
                    let fixed = |t: &Type| matches!(t, Type::Char { .. } | Type::Nchar { .. });
                    let same = |of: &Type| of.family() == ty.family() && match_type_of_type(of) == match_type_of_type(&ty) && fixed(of) == fixed(&ty);
                    let alias = if sub.stored || sub.package.is_some() {
                        None
                    } else {
                        actual.and_then(|a| match &a.kind {
                            ExprKind::Name(n) => self.find(n).filter(|pl| same(&self.variable(*pl).data_type)),
                            ExprKind::Bind(b) => {
                                let pl = self.bind(b);
                                same(&self.variable(pl).data_type).then_some(pl)
                            }
                            _ => None,
                        })
                    };
                    if let Some(pl) = alias {
                        frame.aliases.push((p.name.text.clone(), pl));
                        continue;
                    }
                    let any = of_any_length(&p.data_type);
                    let (ty, v) = match actual {
                        Some(a) => {
                            let x = self.value_into(a, &ty)?;
                            passed(x, ty, any, not_null, a.at)?
                        }
                        None => {
                            let e = p.value.as_ref().ok_or_else(|| Stop::Refused("a parameter without an argument, which the compilation refuses".into()))?;
                            let x = self.value_into(e, &ty)?;
                            passed(x, ty, any, not_null, e.at)?
                        }
                    };
                    frame.variables.push(Variable { name: p.name.text.clone(), data_type: ty, value: v, constant: false, not_null, at: p.name.at });
                }
                ParameterMode::Out | ParameterMode::InOut => {
                    let a = actual.ok_or_else(|| Stop::Refused("a parameter without an argument, which the compilation refuses".into()))?;
                    let place = match &a.kind {
                        ExprKind::Name(n) => self.find(n).ok_or_else(|| Stop::Refused("an argument which is no variable".into()))?,
                        ExprKind::Bind(b) => self.bind(b),
                        _ => return Err(not_yet("an OUT or IN OUT argument which is a part of a record or a collection")),
                    };
                    // CHAR has no length there; the argument has.
                    let ty = if of_any_length(&p.data_type) {
                        let actual = self.variable(place).data_type.clone();
                        let Some(of) = of_argument(&actual, &ty) else {
                            return Err(Stop::Refused("an OUT or IN OUT parameter of CHAR or NCHAR whose argument is no text, which the compilation refuses".into()));
                        };
                        if !same_char(&actual, &ty) {
                            self.session.out_char_taken = true;
                        }
                        of
                    } else if varchar_of_any_length(&p.data_type) {
                        of_argument(&self.variable(place).data_type, &ty).unwrap_or(ty)
                    } else if let (Type::Raw { .. }, true, Type::Raw { size }) = (&ty, raw_of_any_length(&p.data_type), &self.variable(place).data_type) {
                        Type::Raw { size: *size }
                    } else {
                        ty
                    };
                    let v = if p.mode == ParameterMode::InOut {
                        let x = self.variable(place).value.clone();
                        passed_on(x, |x| fitted(x, &ty, not_null, a.at))?
                    } else {
                        // A record with its fields, an associative array without elements, else NULL.
                        self.initial(&ty)?
                    };
                    outs.push(Out { place, at: a.at, index: frame.variables.len() });
                    frame.variables.push(Variable { name: p.name.text.clone(), data_type: ty, value: v, constant: false, not_null, at: p.name.at });
                }
            }
        }
        let ret = match sub.return_type.as_ref() {
            Some(t) => Some((self.unconstrained(t)?.0, of_any_length(t))),
            None => None,
        };
        // A stored subprogram, and one of a package, sees none of the frames of its caller; a
        // package's subprogram sees the package in the frame of its scope.
        let scope = match sub.package.as_ref() {
            Some(package) => Some(self.package_scope(&package.clone())?),
            None => None,
        };
        let isolated = sub.stored || scope.is_some();
        let saved = if isolated { std::mem::take(&mut self.frames) } else { Vec::new() };
        if let Some(scope) = scope {
            self.frames.push(scope);
        }
        self.locals = (self.frames.len(), frame.variables.len());
        self.frames.push(frame);
        self.return_types.push(ret);
        // The statements of SQL of a stored subprogram or package were resolved under the scope
        // of its CREATE; a subprogram of its own body has none and keeps the scope of its caller.
        let old_scope = self.sql_scope;
        if sub.sql_scope != 0 {
            self.sql_scope = sub.sql_scope;
        }
        let done = match self.declarations(&sub.declarations) {
            Ok(()) => match self.sequence(&sub.body) {
                Err(Stop::Raised(r)) => self.handled(&sub.handlers, r),
                done => done,
            },
            Err(e) => Err(e),
        };
        self.sql_scope = old_scope;
        let mut result: Done<Option<Value>> = match done {
            Ok(()) => match sub.kind {
                SubprogramKind::Procedure => Ok(None),
                SubprogramKind::Function => {
                    let mut r = Raised::new(6503, "ORA-06503: PL/SQL: function returned without value".into());
                    r.lines.push(Trace::Line(sub.body.last().map(|s| s.at.line).unwrap_or(sub.at.line)));
                    Err(Stop::Raised(r))
                }
            },
            Err(Stop::Return(v)) => Ok(v),
            Err(e) => Err(e),
        };
        self.return_types.pop();
        let values: Vec<Value> = outs.iter().map(|o| self.frames.last().unwrap().variables[o.index].value.clone()).collect();
        self.frames.pop();
        if sub.package.is_some() {
            self.frames.pop();
        }
        if isolated {
            self.frames = saved;
        }
        if result.is_ok() {
            for (o, v) in outs.iter().zip(values) {
                let ty = self.variable(o.place).data_type.clone();
                let not_null = self.variable(o.place).not_null;
                match passed_on(v, |v| fitted(v, &ty, not_null, o.at)) {
                    Ok(v) => self.variable_mut(o.place).value = v,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
        }
        result
    }

    /// An exception of the body: the statements of the first handler which has it run, with
    /// SQLCODE and SQLERRM of it (LR 23, ch. 12, "Exception Handlers", "Retrieving Error Code and
    /// Error Message"). An exception which they raise goes to the enclosing block, on top of the
    /// one which they handle ("Propagation of Exceptions Raised in Exception Handlers"; the stack
    /// measured). One raised in a handler inside another handler is refused: Oracle Database Free
    /// 23.26.4 gives it without the others and without its line (measured: RAISE TOO_MANY_ROWS in
    /// the handler of NO_DATA_FOUND of a block in the handler of ZERO_DIVIDE is ORA-01422 alone),
    /// which no page explains.
    fn handled(&mut self, handlers: &[Handler], r: Raised) -> Done<()> {
        if r.uncatchable {
            return Err(Stop::Raised(r));
        }
        let Some(h) = handlers.iter().find(|h| self.handles(h, &r)) else { return Err(Stop::Raised(r)) };
        self.handling.push(r);
        let done = self.sequence(&h.body.statements);
        let depth = self.handling.len();
        let handled = self.handling.pop().unwrap();
        match done {
            Err(Stop::Raised(_)) if depth > 1 => Err(not_yet("an exception raised in an exception handler inside another exception handler, which Oracle Database Free 23.26.4 gives without the error stack (measured), and which no page explains")),
            Err(Stop::Raised(mut e)) => {
                if !e.chained {
                    e.cause = Some(Box::new(handled));
                    e.chained = true;
                }
                Err(Stop::Raised(e))
            }
            done => done,
        }
    }

    /// Whether a handler has an exception: OTHERS has all; a predefined exception and one of
    /// EXCEPTION_INIT have the exceptions of their code, and a user-defined exception itself
    /// (LR 23, ch. 12, "Internally Defined Exceptions"; measured: a user-defined exception of
    /// EXCEPTION_INIT 100 is handled by NO_DATA_FOUND, and after a second EXCEPTION_INIT not by
    /// the code of the first).
    fn handles(&self, h: &Handler, r: &Raised) -> bool {
        h.others
            || h.choices.iter().any(|c| match self.named(c) {
                Some(Named::Exception { user, code }) => user.is_some() && r.user == user || code.is_some_and(|c| c == r.sqlcode && r.sqlcode != 1),
                _ => false,
            })
    }

    fn declarations(&mut self, declarations: &[Declaration]) -> Done<()> {
        for d in declarations {
            let (name, t, constant, not_null, value) = match d {
                Declaration::Variable { name, data_type, constant, not_null, value } => (name, data_type, constant, not_null, value),
                Declaration::Subprogram(sub) => {
                    if !sub.forward {
                        self.frames.last_mut().unwrap().subprograms.push(sub.clone());
                    }
                    continue;
                }
                Declaration::Exception(name) => {
                    self.frames.last_mut().unwrap().exceptions.push(UserException { name: name.text.clone(), at: name.at, code: None });
                    continue;
                }
                Declaration::Type { name, definition } => {
                    let t = self.defined(name, definition)?;
                    self.frames.last_mut().unwrap().types.push((name.text.clone(), t));
                    continue;
                }
                Declaration::ExceptionInit { name, code } => {
                    let code = code.text.parse::<i32>().map_err(|_| not_yet("this error code of EXCEPTION_INIT"))?;
                    if let Some(e) = self.frames.last_mut().unwrap().exceptions.iter_mut().rev().find(|e| e.name == name.text) {
                        e.code = Some(code);
                    }
                    continue;
                }
                Declaration::Cursor { name, params, query, at } => {
                    let mut param_types = Vec::new();
                    for p in params {
                        let (t, _) = match cursor_parameter_type(&p.data_type) {
                            Ok(t) => (t, false),
                            Err(_) => self.declared_type(&p.data_type)?,
                        };
                        param_types.push(t);
                    }
                    self.frames.last_mut().unwrap().cursors.push(CursorDecl {
                        name: name.text.clone(),
                        at: *at,
                        params: params.clone(),
                        param_types,
                        with_rowid: query_is_for_update(query),
                        state: CursorState::default(),
                    });
                    continue;
                }
            };
            let (data_type, inherited) = self.declared_type(t)?;
            let not_null = *not_null || inherited || data_type.not_null();
            let v = match value {
                Some(e) => Ok(e),
                None => Err(()),
            };
            let v = match v {
                // A zero which the compiler computed has no sign (measured: 1 / x of a variable x := -5d * 0d is Inf).
                Ok(e) if matches!(data_type, Type::BinaryDouble { .. } | Type::BinaryFloat { .. }) && self.is_folded(e) => {
                    self.value(e).and_then(|v| fitted(binary::unsigned(v), &data_type, not_null, name.at))
                }
                Ok(e) => self.value_into(e, &data_type).and_then(|v| fitted(v, &data_type, not_null, name.at)),
                // The initial values of the fields of a record (LR 23, ch. 6, "Initial Values of
                // Record Variables"), raised at the line of the declaration (measured: a field
                // NUMBER(1) := 12 is ORA-06502 at line 1).
                Err(()) => self.initial(&data_type),
            };
            let v = match Some(v) {
                Some(v) => v.map_err(|err| match err {
                    Stop::Refused(why) => Stop::Refused(format!("{why} (line {}, column {})", name.at.line, name.at.column)),
                    // The line of a declaration (LR 23, Example 12-16: "ORA-06512: at line 2").
                    Stop::Raised(mut r) => {
                        if r.lines.is_empty() || matches!(r.lines.last(), Some(Trace::Package(..))) {
                            r.lines.push(Trace::Line(name.at.line));
                        }
                        Stop::Raised(r)
                    }
                    other => other,
                })?,
                None => Value::Null,
            };
            let folded = *constant && value.as_ref().is_some_and(|e| self.is_folded(e));
            let frame = self.frames.last_mut().unwrap();
            if folded {
                frame.folded.push(frame.variables.len());
            }
            frame.variables.push(Variable { name: name.text.clone(), data_type, value: v, constant: *constant, not_null, at: name.at });
        }
        Ok(())
    }

    /// The statements in order; a GOTO to the label of one of them goes on from it, and one to
    /// another label leaves them (LR 23, "GOTO Statement").
    fn sequence(&mut self, statements: &[Statement]) -> Done<()> {
        let mut i = 0;
        while i < statements.len() {
            match self.statement(&statements[i]) {
                Err(Stop::Goto(label)) => match statements.iter().position(|s| s.labels.iter().any(|l| l.text == label)) {
                    Some(j) => i = j,
                    None => return Err(Stop::Goto(label)),
                },
                done => {
                    done?;
                    i += 1;
                }
            }
        }
        Ok(())
    }

    /// A condition: TRUE, or not; NULL is not TRUE (LR 23, "IF Statement", "EXIT Statement").
    fn holds(&mut self, e: &Expr) -> Done<bool> {
        let v = self.value(e)?;
        Ok(self.truth(&v, e.at)? == Some(true))
    }

    /// One pass of the statements of a loop: `false` when an EXIT of it ends the loop. An EXIT or
    /// CONTINUE without a label is of the innermost loop, one with a label of the innermost loop
    /// which has it (measured: two loops labeled L, EXIT L ends the inner one).
    fn pass(&mut self, labels: &[Name], body: &Sequence) -> Done<bool> {
        match self.sequence(&body.statements) {
            Err(Stop::Exit { continues, label }) if label.as_ref().is_none_or(|l| labels.iter().any(|x| &x.text == l)) => Ok(continues),
            done => done.map(|()| true),
        }
    }

    /// The types and the mutability of the iterands of a FOR loop: explicit, or implicit from the
    /// first control (LR 23, Table 14-1). An iterand is immutable unless MUTABLE, or all the
    /// controls are cursor controls (LR 23, ch. 5, "Iterand Mutability").
    fn for_iterands(&mut self, iterands: &[Iterand], controls: &[IterationControl]) -> Done<(Vec<(Type, bool)>, Vec<bool>)> {
        let mut implicit: Vec<Type> = Vec::new();
        match &controls[0].kind {
            IterationKind::Stepped { .. } | IterationKind::Single { .. } => implicit.push(pls_integer()),
            IterationKind::Query(_) => return Err(not_yet("a cursor FOR loop")),
            IterationKind::ValuesOf(e) | IterationKind::IndicesOf(e) | IterationKind::PairsOf(e) => {
                let c = self.collection_type(e)?;
                match &controls[0].kind {
                    IterationKind::ValuesOf(_) => implicit.push(c.element.clone()),
                    IterationKind::IndicesOf(_) => implicit.push(index_type_of(&c)),
                    _ => {
                        implicit.push(index_type_of(&c));
                        implicit.push(c.element.clone());
                    }
                }
            }
        }
        let mut types = Vec::new();
        let mut mutable = Vec::new();
        for (i, it) in iterands.iter().enumerate() {
            let ty = match &it.data_type {
                Some(t) => self.declared_type(t)?,
                None => (implicit.get(i).cloned().ok_or_else(|| not_yet("this iterand of a FOR loop"))?, false),
            };
            types.push(ty);
            mutable.push(it.mutable.unwrap_or(false));
        }
        Ok((types, mutable))
    }

    /// The type of the collection of a VALUES OF, INDICES OF or PAIRS OF control expression.
    fn collection_type(&mut self, e: &Expr) -> Done<Rc<CollectionType>> {
        match composite::type_of(self, e) {
            Some(Type::Collection(c)) => Ok(c),
            _ => Err(Stop::Refused("not supported yet in PL/SQL: a collection iteration control whose expression is not a collection".into())),
        }
    }

    /// A cursor FOR loop (LR 23, ch. 14, "Cursor FOR LOOP Statement"): opens the cursor or the
    /// query, fetches each row into the implicit record of the iterand, runs the body, and closes
    /// the cursor even when the body leaves or raises. Returns whether the controls are a cursor
    /// FOR loop.
    fn run_cursor_for(&mut self, iterands: &[Iterand], control: &CursorControl, body: &Sequence, labels: &[Name], at: Pos) -> Done<bool> {
        if iterands.len() != 1 {
            return Ok(false);
        }
        let (handle, columns, explicit_name, record_name, variable_place, variable_type) = match control {
            CursorControl::Query(_, _) => {
                let r = self.resolved.get(&(self.sql_scope, at)).cloned().ok_or_else(|| not_yet("a query of a cursor FOR loop which was not resolved"))?;
                let binds = self.resolved_binds(&r)?;
                let call = SqlCall { text: &r.text, written: &r.written, binds: &binds, query: true, dynamic: false };
                let handle = self.open_sql(&call)?;
                let columns = self.described.get(&(self.sql_scope, at)).cloned().ok_or_else(|| not_yet("the columns of a cursor FOR loop which were not described"))?;
                (handle, Some(columns), None, "query".to_string(), None, None)
            }
            CursorControl::Explicit { name, arguments, .. } => {
                let Some(CursorPlace::Explicit { frame, at: c_at }) = self.find_cursor(name) else {
                    return Err(Stop::Refused("a cursor FOR loop of a cursor which is not an explicit cursor".into()));
                };
                let decl_at = self.frames[frame].cursors[c_at].at;
                self.open_cursor(name, arguments, at)?;
                let Some(place) = self.find_cursor(name) else { return Err(Stop::Refused("a cursor FOR loop of a cursor which is not an explicit cursor".into())) };
                let handle = match self.cursor_state(place) {
                    Some(st) => st.handle.ok_or_else(|| not_yet("a cursor FOR loop whose cursor is not open"))?,
                    None => return Err(not_yet("a cursor FOR loop whose cursor is not open")),
                };
                let columns = self.described.get(&(self.sql_scope, decl_at)).cloned().ok_or_else(|| not_yet("the columns of a cursor FOR loop which were not described"))?;
                (handle, Some(columns), Some(name), name[name.len() - 1].text.clone(), None, None)
            }
            CursorControl::Variable { name, .. } => {
                let Some(place) = self.find_cursor(name) else {
                    return Err(Stop::Refused("a cursor FOR loop of a cursor which is not declared".into()));
                };
                let handle = match self.cursor_state(place) {
                    Some(st) if st.open => st.handle.ok_or_else(|| raised(1001, "ORA-01001: cursor number is invalid or does not exist", at))?,
                    _ => return Err(raised(1001, "ORA-01001: cursor number is invalid or does not exist", at)),
                };
                let var_ty = match place {
                    CursorPlace::Variable(p) => self.variable(p).data_type.clone(),
                    _ => return Err(Stop::Refused("a cursor FOR loop of a cursor which is not a cursor variable".into())),
                };
                let ty = match &iterands[0].data_type {
                    Some(dt) => match self.declared_type(dt) {
                        Ok((t, _)) => t,
                        Err(e) => return Err(e),
                    },
                    None => match strong_cursor_row(&var_ty) {
                        Some(rec) => Type::Record(rec),
                        None => return Err(Stop::Refused("a cursor FOR loop of a weak cursor variable without an iterand type".into())),
                    },
                };
                (handle, None, None, String::new(), Some(place), Some(ty))
            }
        };
        let column_count = columns.as_ref().map(Vec::len);
        let iter_type = if let Some(ty) = variable_type {
            ty
        } else {
            let columns = columns.unwrap_or_default();
            match composite::record_of_columns(&record_name, &columns) {
                Ok(t) => t,
                Err(e) => {
                    if let Some(name) = explicit_name {
                        let _ = self.close_cursor(name, at);
                    } else {
                        self.close_handle(handle);
                    }
                    return Err(e);
                }
            }
        };
        let is_variable = variable_place.is_some();
        let variables = vec![Variable { name: iterands[0].name.text.clone(), data_type: iter_type.clone(), value: Value::Null, constant: false, not_null: false, at: iterands[0].name.at }];
        let frame = self.frames.len();
        self.frames.push(Frame { labels: labels.iter().map(|l| l.text.clone()).collect(), variables, ..Frame::default() });
        let place = Place::Variable { frame, at: 0 };
        let cursor_place = match control {
            CursorControl::Explicit { name, .. } => self.find_cursor(name),
            _ => None,
        };
        let mut result: Done<()> = Ok(());
        loop {
            let fetched = self.sql.borrow_mut().fetch(handle);
        let row = match fetched {
                Ok(row) => row,
                Err(Failed::Refused(why)) => {
                    result = Err(Stop::Refused(why));
                    break;
                }
                Err(Failed::Database { code, message }) => {
                    result = Err(Stop::Raised(Raised::new(code, message)));
                    break;
                }
            };
            let Some(row) = row else {
                if let Some(vp) = variable_place {
                    if let Some(st) = self.cursor_state_mut(vp) {
                        st.found = Some(false);
                    }
                }
                break;
            };
            let row = match (cursor_place, column_count) {
                (Some(p), Some(n)) => match self.take_hidden_rowid(p, row, n, at) {
                    Ok(r) => r,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                },
                _ => row,
            };
            if let Some(n) = column_count {
                if row.len() != n {
                    result = Err(not_yet("a row of a cursor FOR loop whose columns are not those of its query"));
                    break;
                }
            }
            if let Some(vp) = variable_place {
                if let Some(st) = self.cursor_state_mut(vp) {
                    st.found = Some(true);
                    st.rowcount += 1;
                }
            }
            let value = match &iter_type {
                Type::Record(rec) => {
                    if row.len() != rec.fields.len() {
                        result = Err(if is_variable {
                            cursor_var_for_mismatch()
                        } else {
                            not_yet("a row of a cursor FOR loop whose columns are not those of its query")
                        });
                        break;
                    }
                    let mut fields = Vec::with_capacity(row.len());
                    for (b, f) in row.iter().zip(&rec.fields) {
                        let v = match column_value(b, Some(&f.data_type)).and_then(|v| fitted_field(v, &f.data_type, f.not_null, at)) {
                            Ok(v) => v,
                            Err(e) => {
                                result = Err(e);
                                break;
                            }
                        };
                        fields.push(v);
                    }
                    if result.is_err() {
                        break;
                    }
                    Value::Record(fields)
                }
                other => {
                    if row.len() != 1 {
                        result = Err(if is_variable {
                            cursor_var_for_mismatch()
                        } else {
                            not_yet("a row of a cursor FOR loop whose columns are not those of its query")
                        });
                        break;
                    }
                    match column_value(&row[0], Some(other)).and_then(|v| fitted_field(v, other, false, at)) {
                        Ok(v) => v,
                        Err(e) => {
                            result = Err(e);
                            break;
                        }
                    }
                }
            };
            self.variable_mut(place).value = value;
            let c = control.control();
            if let Some(w) = &c.stopping {
                match self.holds(w) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
            let skip = match &c.skipping {
                Some(w) => match self.holds(w) {
                    Ok(b) => b,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                },
                None => false,
            };
            if !skip {
                match self.pass(labels, body) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
            }
        }
        self.frames.pop();
        if let Some(name) = explicit_name {
            let _ = self.close_cursor(name, at);
        } else if variable_place.is_none() {
            self.close_handle(handle);
        }
        result?;
        Ok(true)
    }

    /// The controls of a FOR loop, in order, one when the one before it is exhausted (LR 23,
    /// ch. 5, "Multiple Iteration Controls").
    fn run_for_controls(&mut self, labels: &[Name], controls: &[IterationControl], types: &[(Type, bool)], places: &[Place], body: &Sequence) -> Done<()> {
        for c in controls {
            match &c.kind {
                IterationKind::Stepped { low, high, step } => self.stepped_control(c, low, high, step.as_ref(), &types[0].0, places[0], labels, body)?,
                IterationKind::Single { repeat, expr } => self.single_control(c, *repeat, expr, &types[0].0, places[0], labels, body)?,
                IterationKind::ValuesOf(e) | IterationKind::IndicesOf(e) | IterationKind::PairsOf(e) => {
                    let coll = self.collection_type(e)?;
                    self.collection_control(c, e, &coll, types, places, labels, body)?;
                }
                IterationKind::Query(_) => return Err(not_yet("a cursor FOR loop")),
            }
        }
        Ok(())
    }

    /// A controlling expression of a FOR loop, converted to the type of the iterand: NULL is
    /// ORA-06502 (measured: a NULL bound, a NULL step); a text which is no number is ORA-06502
    /// with its detail; a value beyond the type is ORA-06502 or ORA-01426 (measured).
    fn control_value(&mut self, e: &Expr, ty: &Type) -> Done<Value> {
        let v = self.value(e)?;
        if v.is_null_like() {
            return Err(value_error(None, e.at));
        }
        fitted(v, ty, false, e.at)
    }

    /// A bound of FORALL (LR 23, ch. 14, 14-106), as a PLS_INTEGER.
    fn forall_bound(&mut self, e: &Expr) -> Done<i32> {
        match self.control_value(e, &pls_integer())? {
            Value::Integer(i, _) => Ok(i),
            _ => Err(Stop::Refused("a bound of FORALL which is no integer".into())),
        }
    }

    /// A stepped range control: low .. high [BY step] (LR 23, ch. 5, "Stepped Range Iteration
    /// Controls"). The bounds and the step are evaluated and converted to the type of the iterand
    /// once; the step must be greater than zero; with REVERSE the values go down from high; when
    /// a MUTABLE iterand is changed in the body, the change is used for the next value.
    fn stepped_control(&mut self, c: &IterationControl, low: &Expr, high: &Expr, step: Option<&Expr>, ty: &Type, place: Place, labels: &[Name], body: &Sequence) -> Done<()> {
        let low_v = self.control_value(low, ty)?;
        let high_v = self.control_value(high, ty)?;
        let step_v = match step {
            Some(e) => self.control_value(e, ty)?,
            None => fitted(Value::Integer(1, false), ty, false, c.at)?,
        };
        let step_n = numeric(&step_v).ok_or_else(|| Stop::Refused("a step of a FOR loop which is no number".into()))?;
        if step_n <= Number::ZERO {
            // Measured: BY 0 and BY -1 are ORA-06502.
            return Err(value_error(None, c.at));
        }
        let (low_n, high_n) = (numeric(&low_v).expect("a numeric bound"), numeric(&high_v).expect("a numeric bound"));
        let rev = c.reverse;
        let mut cur = if rev { high_v } else { low_v };
        loop {
            let cur_n = numeric(&cur).expect("a numeric iterand");
            let in_range = if rev { cur_n >= low_n } else { cur_n <= high_n };
            if !in_range {
                break;
            }
            self.variable_mut(place).value = cur;
            if let Some(w) = &c.stopping {
                if !self.holds(w)? {
                    break;
                }
            }
            let skip = match &c.skipping {
                Some(w) => !self.holds(w)?,
                None => false,
            };
            if !skip && !self.pass(labels, body)? {
                return Ok(());
            }
            // The value of the iterand, which the body may have changed when MUTABLE, then the
            // step, in the arithmetic of its type; the range is tested before the value is
            // converted to the type (measured: 2147483645..2147483647 BY 2 ends without
            // ORA-01426).
            self.look(place)?;
            let current = self.variable(place).value.clone();
            let base = numeric(&current).ok_or_else(|| Stop::Refused("a value of a FOR iterand which is no number".into()))?;
            let next = if rev { base.sub(&step_n) } else { base.add(&step_n) };
            let next_n = match next {
                Ok(n) => n,
                Err(Arithmetic::Overflow) => return Err(raised(1426, "ORA-01426: numeric overflow", c.at)),
                Err(_) => return Err(value_error(None, c.at)),
            };
            let in_range = if rev { next_n >= low_n } else { next_n <= high_n };
            if !in_range {
                break;
            }
            cur = fitted(Value::Number(next_n), ty, false, c.at)?;
        }
        Ok(())
    }

    /// A single expression control: expr, once or repeatedly with REPEAT (LR 23, ch. 5, "Single
    /// Expression Iteration Controls"). With REPEAT the expression is evaluated again after the
    /// body, which sees a MUTABLE iterand which the body changed (measured).
    fn single_control(&mut self, c: &IterationControl, repeat: bool, expr: &Expr, ty: &Type, place: Place, labels: &[Name], body: &Sequence) -> Done<()> {
        loop {
            let v = self.value(expr)?;
            let v = fitted(v, ty, false, expr.at)?;
            self.variable_mut(place).value = v;
            if let Some(w) = &c.stopping {
                if !self.holds(w)? {
                    break;
                }
            }
            let skip = match &c.skipping {
                Some(w) => !self.holds(w)?,
                None => false,
            };
            if !skip && !self.pass(labels, body)? {
                return Ok(());
            }
            if !repeat {
                break;
            }
        }
        Ok(())
    }

    /// A VALUES OF, INDICES OF or PAIRS OF control (LR 23, ch. 5, "Collection Iteration
    /// Controls"). The collection is read at each step when it is a variable: an element added in
    /// the body is seen, and one deleted is skipped (measured: Oracle Database Free 23.26.4; the
    /// manual leaves what happens unspecified).
    fn collection_control(&mut self, c: &IterationControl, expr: &Expr, coll: &Rc<CollectionType>, types: &[(Type, bool)], places: &[Place], labels: &[Name], body: &Sequence) -> Done<()> {
        let mut current: Option<collections::Key> = None;
        loop {
            let Some(key) = self.next_key(expr, current.as_ref(), c.reverse)? else { break };
            current = Some(key.clone());
            let value = self.element_of(expr, coll, &key, c.at)?;
            match &c.kind {
                IterationKind::ValuesOf(_) => {
                    let v = fitted_from(value, Some(&coll.element), &types[0].0, false, c.at)?;
                    self.variable_mut(places[0]).value = v;
                }
                IterationKind::IndicesOf(_) => {
                    let k = fitted_from(key.value(), Some(&index_type_of(coll)), &types[0].0, false, c.at)?;
                    self.variable_mut(places[0]).value = k;
                }
                _ => {
                    let k = fitted_from(key.value(), Some(&index_type_of(coll)), &types[0].0, false, c.at)?;
                    self.variable_mut(places[0]).value = k;
                    let v = fitted_from(value, Some(&coll.element), &types[1].0, false, c.at)?;
                    self.variable_mut(places[1]).value = v;
                }
            }
            if let Some(w) = &c.stopping {
                if !self.holds(w)? {
                    break;
                }
            }
            let skip = match &c.skipping {
                Some(w) => !self.holds(w)?,
                None => false,
            };
            if !skip && !self.pass(labels, body)? {
                return Ok(());
            }
        }
        Ok(())
    }

    /// The key of the next element of the collection of a collection iteration control: after
    /// `current`, or the first (the last for REVERSE) when there is none.
    fn next_key(&mut self, e: &Expr, current: Option<&collections::Key>, reverse: bool) -> Done<Option<collections::Key>> {
        if let ExprKind::Name(n) = &e.kind {
            if let Some(p) = self.find(n) {
                self.look_at(p)?;
                return match &self.variable(p).value {
                    Value::Collection(c) => Ok(next_in(c, current, reverse)),
                    Value::Null => Ok(None),
                    _ => Err(Stop::Refused("a value which is no collection where one is".into())),
                };
            }
        }
        let value = self.value(e)?;
        match &value {
            Value::Collection(c) => Ok(next_in(c, current, reverse)),
            Value::Null => Ok(None),
            _ => Err(Stop::Refused("a value which is no collection where one is".into())),
        }
    }

    /// The element of the collection of a control at a key.
    fn element_of(&mut self, e: &Expr, coll: &CollectionType, key: &collections::Key, at: Pos) -> Done<Value> {
        if let ExprKind::Name(n) = &e.kind {
            if let Some(p) = self.find(n) {
                self.look_at(p)?;
                let v = collections::element(coll, &self.variable(p).value, key, at).cloned()?;
                let name = self.variable(p).name.clone();
                return self.known(v, &name);
            }
        }
        let value = self.value(e)?;
        collections::element(coll, &value, key, at).cloned()
    }

    fn statement(&mut self, s: &Statement) -> Done<()> {
        // A refusal tells where it was, which the cases of the interpreter show.
        self.statement_at(s).map_err(|e| match e {
            Stop::Refused(why) => Stop::Refused(format!("{why} (line {}, column {})", s.at.line, s.at.column)),
            // The line of ORA-06512 is that of the innermost statement which raised it, where
            // the statement begins (measured: an error in the second line of an assignment, and
            // RAISE and its exception in two lines).
            Stop::Raised(mut r) => {
                if r.lines.is_empty() || matches!(r.lines.last(), Some(Trace::Package(..))) {
                    r.lines.push(Trace::Line(s.at.line));
                }
                Stop::Raised(r)
            }
            other => other,
        })
    }

    /// "After a FETCH or SELECT statement raises an exception, the values of the define variables after that statement are
    /// undefined" (LR 23, 7-2). Not after a SELECT INTO without a row: Example 12-3 (12-8; the same in 11.2 to 26) gives a
    /// variable a value "for error message if next SELECT fails", and the handler of NO_DATA_FOUND displays that value in
    /// the result which the page prints. A bind variable and the INTO of EXECUTE IMMEDIATE, of which the page has no example,
    /// keep their value by measurement: Oracle Database Free 23.26.4 (cases/sql.toml). A NO_DATA_FOUND which a subscript
    /// raises, of a target or in FETCH, is not that of a SELECT without a row (`no_row`), and leaves the point.
    fn after_into(&mut self, done: Done<()>, targets: &[Expr]) -> Done<()> {
        let no_row = std::mem::take(&mut self.no_row);
        if matches!(done, Err(Stop::Raised(_))) && !targets.is_empty() && !no_row {
            self.undefine(targets);
        }
        done
    }

    /// [`Machine::look`] of a collection as a whole, not of its elements.
    fn look_at(&mut self, p: Place) -> Done<()> {
        match &self.variable(p).value {
            Value::Undefined(_) => self.look(p),
            _ => Ok(()),
        }
    }

    fn statement_at(&mut self, s: &Statement) -> Done<()> {
        match &s.kind {
            StatementKind::Null => Ok(()),
            StatementKind::Sql(q) => {
                let done = self.sql(q, s.at);
                self.after_into(done, &q.targets)
            }
            StatementKind::Open { cursor, arguments } => self.open_cursor(cursor, arguments, s.at),
            StatementKind::OpenFor { cursor, query, using } => self.open_reference_for(cursor, query, using, s.at),
            StatementKind::Fetch { cursor, targets, bulk, limit } => {
                let done = self.fetch_cursor(cursor, targets, *bulk, limit.as_ref(), s.at);
                self.after_into(done, targets)
            }
            StatementKind::Close { cursor } => self.close_cursor(cursor, s.at),
            StatementKind::ExecuteImmediate { sql, into, using, returning, bulk, returning_bulk } => {
                let done = self.execute_immediate(sql, into, using, returning, *bulk, *returning_bulk, s.at);
                self.after_into(done, into)
            }
            StatementKind::Block(b) => self.block(b),
            StatementKind::If { branches, otherwise } => {
                for (condition, body) in branches {
                    if self.holds(condition)? {
                        return self.sequence(&body.statements);
                    }
                }
                match otherwise {
                    Some(body) => self.sequence(&body.statements),
                    None => Ok(()),
                }
            }
            // CASE Statement: the first WHEN which is TRUE, or whose value is that of the selector,
            // which is evaluated once; NULL equals nothing (measured: CASE NULL WHEN NULL takes
            // ELSE); with none and no ELSE, CASE_NOT_FOUND (ORA-06592).
            StatementKind::Case { selector, whens, otherwise } => {
                let selected = match selector {
                    Some(x) => Some(self.value(x)?),
                    None => None,
                };
                for (when, body) in whens {
                    let taken = match &selected {
                        Some(v) => {
                            let w = self.value(when)?;
                            compare(Binary::Equal, v, &w, when.at)? == Value::Boolean(true)
                        }
                        None => self.holds(when)?,
                    };
                    if taken {
                        return self.sequence(&body.statements);
                    }
                }
                match otherwise {
                    Some(body) => self.sequence(&body.statements),
                    None => Err(raised(6592, "ORA-06592: CASE not found while executing CASE statement", s.at)),
                }
            }
            StatementKind::Loop(body) => {
                while self.pass(&s.labels, body)? {}
                Ok(())
            }
            StatementKind::While { condition, body } => {
                while self.holds(condition)? && self.pass(&s.labels, body)? {}
                Ok(())
            }
            // The bounds are evaluated once, before the first pass (measured: changing the
            // variable of the upper bound in the loop changes nothing); the iterands are of the
            // loop, and hide variables of their names (LR 23, "FOR LOOP Iterand").
            StatementKind::For { iterands, controls, body } => {
                if let Some(control) = self.cursor_control(controls) {
                    if self.run_cursor_for(iterands, &control, body, &s.labels, s.at)? {
                        return Ok(());
                    }
                }
                let (types, mutable) = self.for_iterands(iterands, controls)?;
                let frame = self.frames.len();
                let labels: Vec<String> = s.labels.iter().map(|l| l.text.clone()).collect();
                let variables: Vec<Variable> =
                    iterands.iter().enumerate().map(|(i, it)| for_iterand(it, types[i].0.clone(), types[i].1, mutable[i])).collect();
                self.frames.push(Frame { labels, variables, ..Frame::default() });
                let places: Vec<Place> = (0..iterands.len()).map(|at| Place::Variable { frame, at }).collect();
                let done = self.run_for_controls(&s.labels, controls, &types, &places, body);

                self.frames.pop();
                done
            }
            // FORALL (LR 23, ch. 13, "FORALL Statement"; 14-105): the DML statement runs once for
            // each index; SQL%ROWCOUNT is the rows of all of them, and with an error of one
            // iteration it is those of the ones before it (measured on Oracle Free 23.26.4: 1
            // after the first of three rows, the second a duplicate).
            StatementKind::Forall { index, bounds, save_exceptions, dml } => {
                // Measured on Oracle Free 23.26.4: low > high in a range or BETWEEN does nothing
                // at all (SQL%ROWCOUNT, SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS stay as they
                // were); an empty collection of VALUES OF or INDICES OF runs no iteration, sets
                // SQL%ROWCOUNT 0 and makes the two collections empty.
                // A NULL value of VALUES OF is `None`: ORA-22160 at its iteration, after the ones
                // before it ran (measured; with SAVE EXCEPTIONS it is saved as any other error).
                let (indexes, touch): (Vec<Option<i32>>, bool) = match bounds {
                    ForallBounds::Range { low, high } => {
                        let (low, high) = (self.forall_bound(low)?, self.forall_bound(high)?);
                        if low > high {
                            (Vec::new(), false)
                        } else {
                            ((low..=high).map(Some).collect(), true)
                        }
                    }
                    ForallBounds::IndicesOf { collection, low, high, .. } => {
                        let p = self.find(collection).ok_or_else(|| Stop::Refused("a name of FORALL which is not declared".into()))?;
                        self.look(p)?;
                        let v = self.variable(p).value.clone();
                        let (lo, hi) = match (low, high) {
                            (Some(l), Some(h)) => (Some(self.forall_bound(l)?), Some(self.forall_bound(h)?)),
                            _ => (None, None),
                        };
                        if matches!((lo, hi), (Some(l), Some(h)) if l > h) {
                            (Vec::new(), false)
                        } else {
                            let keys: Vec<i32> = match v {
                                Value::Collection(Collection::ByInteger(map)) => map.keys().copied().collect(),
                                Value::Collection(Collection::Array(arr)) => arr.iter().enumerate().filter(|(_, e)| e.is_some()).map(|(i, _)| i as i32 + 1).collect(),
                                Value::Null => return Err(raised(6531, "ORA-06531: Reference to uninitialized collection", s.at)),
                                _ => return Err(not_yet("FORALL INDICES OF a collection of this kind")),
                            };
                            (keys.into_iter().filter(|k| lo.map_or(true, |l| *k >= l) && hi.map_or(true, |h| *k <= h)).map(Some).collect(), true)
                        }
                    }
                    ForallBounds::ValuesOf { collection, .. } => {
                        let p = self.find(collection).ok_or_else(|| Stop::Refused("a name of FORALL which is not declared".into()))?;
                        self.look(p)?;
                        let v = self.variable(p).value.clone();
                        let values: Vec<Value> = match v {
                            Value::Collection(Collection::ByInteger(map)) => map.values().cloned().collect(),
                            Value::Collection(Collection::Array(arr)) => arr.into_iter().flatten().collect(),
                            Value::Null => return Err(raised(6531, "ORA-06531: Reference to uninitialized collection", s.at)),
                            _ => return Err(not_yet("FORALL VALUES OF a collection of this kind")),
                        };
                        if values.is_empty() {
                            (Vec::new(), true)
                        } else {
                            let mut out = Vec::with_capacity(values.len());
                            for v in values {
                                match fitted(v, &pls_integer(), false, s.at)? {
                                    Value::Null => out.push(None),
                                    Value::Integer(i, _) => out.push(Some(i)),
                                    _ => return Err(not_yet("a value of FORALL ... VALUES OF which is no integer")),
                                }
                            }
                            (out, true)
                        }
                    }
                };
                if !touch {
                    return Ok(());
                }
                let labels = s.labels.iter().map(|l| l.text.clone()).collect();
                self.frames.push(Frame { labels, variables: vec![forall_index(index)], ..Frame::default() });
                let bulk_returning = dml.returning.as_ref().is_some_and(|r| r.bulk);
                let outer_rows = self.forall_bulk_rows.take();
                if bulk_returning {
                    self.forall_bulk_rows = Some(Vec::new());
                }
                let mut total = 0u64;
                let mut bulk = BTreeMap::new();
                let mut exceptions: Vec<(i32, i32)> = Vec::new();
                let mut ordinal = 0i32;
                let mut done = Ok(());
                let outer_ordinal = self.forall_ordinal;
                for (pos, &i) in indexes.iter().enumerate() {
                    ordinal += 1;
                    self.forall_ordinal = Some(ordinal);
                    let ran = match i {
                        Some(i) => {
                            self.frames.last_mut().unwrap().variables[0].value = Value::Integer(i, false);
                            self.sql(dml, s.at)
                        }
                        None => Err(raised(22160, "ORA-22160: element at index [null] does not exist", s.at)),
                    };
                    match ran {
                        Ok(()) => {
                            let n = self.rowcount.unwrap_or(0);
                            total += n;
                            bulk.extend(i.map(|i| (i, n)));
                        }
                        Err(e) => {
                            // With SAVE EXCEPTIONS an exception is saved and the iterations go on;
                            // after them ORA-24381 is raised if any (measured on Oracle Free
                            // 23.26.4: ERROR_INDEX is the iteration counted from 1, ERROR_CODE its
                            // positive ORA code, and SQL%ROWCOUNT the rows of the iterations
                            // which ended well).
                            if *save_exceptions {
                                if let Stop::Raised(r) = &e {
                                    exceptions.push((ordinal, r.code.abs()));
                                    bulk.extend(i.map(|i| (i, 0)));
                                    continue;
                                }
                            }
                            // An iteration which overflows a varray of RETURNING BULK COLLECT
                            // counts its rows, though the database undid them (measured on
                            // Oracle Free 23.26.4: SQL%ROWCOUNT 2 of two DELETEs into VARRAY(1),
                            // with one row deleted).
                            if bulk_returning && matches!(&e, Stop::Raised(r) if r.code == 22165) {
                                total += self.rowcount.unwrap_or(0);
                            }
                            // So does one whose RETURNING INTO gives back too many rows, with
                            // the rows which `sql` counts (measured on Oracle AI Database 26ai
                            // Free 23.26.4: SQL%ROWCOUNT 2 of two UPDATEs of a row each, 1 of two
                            // INSERTs).
                            if !bulk_returning && dml.returning.is_some() && matches!(&e, Stop::Raised(r) if r.code == 1422 && r.exact) {
                                total += self.rowcount.unwrap_or(0);
                            }
                            // SQL%BULK_ROWCOUNT is 0 for the iteration which failed and those
                            // after it (measured on Oracle AI Database 26ai Free 23.26.4, after
                            // ORA-00001, ORA-01422 and ORA-22165: the second and the third of
                            // three 0, the fourth ORA-06532).
                            for &j in indexes[pos..].iter().flatten() {
                                bulk.entry(j).or_insert(0);
                            }
                            self.rowcount = Some(total);
                            self.bulk_rowcount = Some(bulk.clone());
                            self.bulk_exceptions = Some(exceptions.clone());
                            done = Err(e);
                            break;
                        }
                    }
                }
                self.frames.pop();
                self.forall_ordinal = outer_ordinal;
                let rows = self.forall_bulk_rows.take();
                self.forall_bulk_rows = outer_rows;
                // RETURNING BULK COLLECT INTO: the rows of all the iterations go into the
                // collections together (measured on Oracle Free 23.26.4: two iterations which
                // delete a row each leave two elements), also those of the iterations before one
                // which fails (measured: the rows of the first of three when the second fails).
                let assigned = match (rows, dml.returning.as_ref().filter(|r| r.bulk)) {
                    (Some(rows), Some(r)) => self.bulk_into_targets(&r.targets, &rows, s.at),
                    _ => Ok(()),
                };
                self.rowcount = Some(total);
                self.bulk_rowcount = Some(bulk);
                self.bulk_exceptions = Some(exceptions.clone());
                done?;
                assigned?;
                if !exceptions.is_empty() {
                    return Err(Stop::Raised(Raised::new(24381, "ORA-24381: error(s) in array DML".into())));
                }
                Ok(())
            }
            StatementKind::Exit { continues, label, when } => {
                if let Some(c) = when {
                    if !self.holds(c)? {
                        return Ok(());
                    }
                }
                Err(Stop::Exit { continues: *continues, label: label.as_ref().map(|l| l.text.clone()) })
            }
            StatementKind::Goto(label) => Err(Stop::Goto(label.text.clone())),
            // `RAISE;` raises again the exception which the innermost running handler handles,
            // with the line of the RAISE before its own (measured).
            StatementKind::Raise(None) => {
                let mut r = self.handling.last().cloned().ok_or_else(|| Stop::Refused("RAISE; outside a handler, which the compilation refuses".into()))?;
                r.lines.insert(0, Trace::Line(s.at.line));
                r.chained = true;
                Err(Stop::Raised(r))
            }
            StatementKind::Raise(Some(name)) => Err(Stop::Raised(self.raise(name)?)),
            StatementKind::Return(value) => {
                let v = match value {
                    Some(e) => {
                        let Some(Some((to, _))) = self.return_types.last().cloned() else {
                            return Err(Stop::Refused("a RETURN with a value outside a function, which the compilation refuses".into()));
                        };
                        let x = self.value_for(e, &to, (to == Type::NUMBER).then_some(Unrounded::Returned))?;
                        match self.return_types.last() {
                            Some(Some((ty, any))) => Some(passed(x, ty.clone(), *any, false, s.at)?.1),
                            _ => return Err(Stop::Refused("a RETURN with a value outside a function, which the compilation refuses".into())),
                        }
                    }
                    None => None,
                };
                Err(Stop::Return(v))
            }
            StatementKind::Method(target) => match self.designate(target) {
                Some(d) => self.method_statement(d, s.at),
                None => Err(Stop::Refused("a call of what is no procedure".into())),
            },
            StatementKind::Call { name, arguments } if self.designate_call(name, arguments).is_some() => {
                let d = self.designate_call(name, arguments).unwrap();
                self.method_statement(d, s.at)
            }
            StatementKind::Call { name, arguments } if !self.callables(name).is_empty() => {
                let candidates = self.callables(name);
                let Some(chosen) = called(self, &candidates, arguments, false) else {
                    return Err(Stop::Refused("a call of a procedure which the compilation refuses".into()));
                };
                self.call_subprogram(&chosen, arguments, s.at).map(|_| ())
            }
            StatementKind::Call { name, arguments } if is_raise_application_error(name) && self.find(name).is_none() => {
                Err(Stop::Raised(self.raise_application_error(arguments, s.at)?))
            }
            // The compilation refuses the others.
            StatementKind::Call { name, arguments } => match packages::named(self, name) {
                Some(packages::Named::Procedure(p)) => self.dbms_output(p, arguments, s.at),
                Some(packages::Named::NotYet(what)) => Err(not_yet(what)),
                _ => match packages::random_named(self, name) {
                    Some(packages::RandomNamed::Procedure(p)) => self.dbms_random_procedure(p, arguments, s.at),
                    Some(packages::RandomNamed::NotYet(what)) => Err(not_yet(what)),
                    _ => match dbms_lob::named(self, name) {
                        Some(dbms_lob::Named::Procedure(p)) => self.dbms_lob_procedure(p, arguments, s.at),
                        Some(dbms_lob::Named::NotYet(what)) => Err(not_yet(what)),
                        _ => Err(not_yet("calls of procedures")),
                    },
                },
            },
            StatementKind::Assign { target, value } if self.designate(target).is_some() => self.assign_composite(target, value, s.at).unwrap_or(Ok(())),
            StatementKind::Assign { target, value } => {
                let p = self.place(target)?;
                let to = self.variable(p).data_type.clone();
                let v = self.value_for(value, &to, self.straight_target(p, &to))?;
                let from = composite::type_of(self, value);
                let var = self.variable(p);
                let v = fitted_from(v, from.as_ref(), &var.data_type, var.not_null, s.at)?;
                self.variable_mut(p).value = v;
                Ok(())
            }
        }
    }
}

/// The types of the declarations, which are checked before the compilation, so that a type
/// which this unit does not have is refused whatever else the block has.
fn check_types(b: &Block) -> Done<()> {
    check_types_in(b, &mut Vec::new())
}

/// The same, with the names of the types of the TYPE definitions of the blocks which enclose it.
fn check_types_in(b: &Block, known: &mut Vec<String>) -> Done<()> {
    let outer = known.len();
    check_declarations(&b.declarations, known)?;
    check_statements(&b.body, known)?;
    for h in &b.handlers {
        check_statements(&h.body.statements, known)?;
    }
    known.truncate(outer);
    Ok(())
}

/// The types of the declarations, the parameters and return types of the subprograms and the
/// types of the declarations of their own blocks.
fn check_declarations(declarations: &[Declaration], known: &mut Vec<String>) -> Done<()> {
    for d in declarations {
        match d {
            Declaration::Variable { data_type: t, .. } if !composite::known_type(known, t) => {
                data_type(t)?;
            }
            Declaration::Type { name, definition } => {
                composite::check_definition(known, definition)?;
                known.push(name.text.clone());
            }
            Declaration::Subprogram(sub) => {
                for p in &sub.parameters {
                    if !composite::known_type(known, &p.data_type) {
                        data_type(&p.data_type)?;
                    }
                }
                if let Some(t) = &sub.return_type {
                    if !composite::known_type(known, t) {
                        data_type(t)?;
                    }
                }
                let outer = known.len();
                check_declarations(&sub.declarations, known)?;
                check_statements(&sub.body, known)?;
                for h in &sub.handlers {
                    check_statements(&h.body.statements, known)?;
                }
                known.truncate(outer);
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_statements(statements: &[Statement], known: &mut Vec<String>) -> Done<()> {
    for s in statements {
        match &s.kind {
            StatementKind::Block(inner) => check_types_in(inner, known)?,
            StatementKind::If { branches, otherwise } => {
                for (_, q) in branches {
                    check_statements(&q.statements, known)?;
                }
                if let Some(q) = otherwise {
                    check_statements(&q.statements, known)?;
                }
            }
            StatementKind::Case { whens, otherwise, .. } => {
                for (_, q) in whens {
                    check_statements(&q.statements, known)?;
                }
                if let Some(q) = otherwise {
                    check_statements(&q.statements, known)?;
                }
            }
            StatementKind::Loop(q) | StatementKind::While { body: q, .. } | StatementKind::For { body: q, .. } => check_statements(&q.statements, known)?,
            _ => {}
        }
    }
    Ok(())
}

/// An iterand of a FOR loop: a variable of the loop, which may not be assigned unless it is
/// MUTABLE (LR 23, ch. 5, "Iterand Mutability").
fn forall_index(index: &Name) -> Variable {
    Variable { name: index.text.clone(), data_type: pls_integer(), value: Value::Null, constant: true, not_null: false, at: index.at }
}

fn for_iterand(it: &Iterand, data_type: Type, not_null: bool, mutable: bool) -> Variable {
    Variable { name: it.name.text.clone(), data_type, value: Value::Null, constant: !mutable, not_null, at: it.name.at }
}

/// The type of a PLS_INTEGER: the implicit iterand of a stepped or single expression control, and
/// the index of a collection which is not indexed by text (LR 23, Table 14-1).
fn pls_integer() -> Type {
    Type::Integer { wrap: false, min: i32::MIN, max: i32::MAX, not_null: false, binary: false }
}

/// The index type of a collection (LR 23, Table 14-1): the VARCHAR2 of its size for an
/// associative array indexed by text, and PLS_INTEGER for the others.
fn index_type_of(c: &CollectionType) -> Type {
    match c.kind {
        CollectionKind::Associative { by_text: Some(size) } => Type::Varchar2 { size, chars: false },
        _ => pls_integer(),
    }
}

/// The collection of a VALUES OF, INDICES OF or PAIRS OF control expression: `Some(Some(c))` for
/// a collection of type `c`, `Some(None)` for a value of another type which is known, and `None`
/// where the type is not known before it runs.
fn collection_of(m: &Machine, e: &Expr) -> Option<Option<Rc<CollectionType>>> {
    match composite::type_of(m, e) {
        Some(Type::Collection(c)) => Some(Some(c)),
        Some(_) => Some(None),
        None => match family_of(m, e) {
            None => None,
            Some(_) => Some(None),
        },
    }
}

/// The first name of a designator, such as `v` of `v(1).f`: the loop index variable of a
/// collection control used in its own expression is PLS-00364 (measured).
fn head_name(e: &Expr) -> Option<&Name> {
    match &e.kind {
        ExprKind::Name(n) | ExprKind::Call { name: n, .. } => n.first(),
        ExprKind::Component { base, .. } | ExprKind::Element { base, .. } => head_name(base),
        _ => None,
    }
}

/// PLS-00860 of a value which is no collection (measured).
const COLLECTION_NEEDED: &str = "The expression used in a VALUES OF, PAIRS OF, or INDICES OF iteration control does not have a collection type.";

/// The key of the next element of a collection after `current`, or the previous one for REVERSE;
/// the first, or the last for REVERSE, when `current` is `None`.
fn next_in(c: &Collection, current: Option<&collections::Key>, reverse: bool) -> Option<collections::Key> {
    let mut ks = collections::keys(c);
    if reverse {
        ks.reverse();
    }
    match current {
        None => ks.into_iter().next(),
        Some(k) => ks.into_iter().find(|x| if reverse { collections::before(x, k) } else { collections::before(k, x) }),
    }
}

/// SQLERRM and SQLCODE outside a handler (measured: 0 and this text).
const NORMAL: &str = "ORA-0000: normal, successful completion";

/// The predefined exceptions whose messages have inserts, which Oracle Database Free 23.26.4
/// gives with other inserts and no ORA-06512 line when RAISE raised them and no handler took
/// them (measured: RAISE TOO_MANY_ROWS is "ORA-01422: exact fetch returned more than the
/// requested number of rows (1)" alone), which no page explains. In a handler their SQLERRM is
/// that of SQLERRM(-code) (measured).
const INSERTED: &[i32] = &[1, 1422, 1722];

/// The errors of a compilation: Oracle Database Free 23.26.4 tells the first 20 of them, "Statement ignored" and the like counted as well, and no word of the others
/// (measured: of 11 names which are not declared, each in a statement of its own, it tells ten).
fn ora_06550(errors: &[Compiled]) -> Failed {
    let mut told: Vec<(Pos, String)> = Vec::new();
    for e in errors {
        // An error of SQL is its own line: "PL/SQL: ORA-00904: ..." (measured).
        told.push((e.at, if e.pls == 0 { e.message.clone() } else { format!("PLS-{:05}: {}", e.pls, e.message) }));
        match e.then {
            Then::Nothing => {}
            Then::SqlIgnored(at) => told.push((at, "PL/SQL: SQL Statement ignored".into())),
            Then::StatementIgnored(at) => told.push((at, "PL/SQL: Statement ignored".into())),
            Then::ItemIgnored(at) => told.push((at, "PL/SQL: Item ignored".into())),
            Then::Terminated => told.push((Pos::default(), "PL/SQL: Compilation unit analysis terminated".into())),
        }
    }
    let lines: Vec<String> = told.iter().take(20).map(|(at, text)| format!("ORA-06550: line {}, column {}:\n{text}", at.line, at.column)).collect();
    Failed::Database { code: 6550, message: lines.join("\n") }
}

/// Why the use of `name`, a unit or another object which only the database has, is refused.
pub fn only_the_database_has(name: &str) -> String {
    format!(
        "not supported yet in PL/SQL: {name}, which the database has and the interpreter of PL/SQL does not, as it has only the units which \
         the program itself created; plsql = \"database\" of [database] runs the block in the database"
    )
}

/// The errors of a compilation as [`ora_06550`] gives them, with those of names which are there but which the interpreter cannot use:
/// - a unit of the session whose CREATE did not compile is PLS-00905 with the schema (measured on Oracle Database Free 23.26.4);
/// - a unit or another object which only the database has is refused, as the block would run there.
fn uncompiled(errors: &[Compiled], sql: &mut dyn Sql, session: &Session) -> Failed {
    let mut told = Vec::with_capacity(errors.len());
    for e in errors {
        let mut e = Compiled { at: e.at, pls: e.pls, message: e.message.clone(), then: e.then.clone() };
        let undeclared = e.message.strip_prefix("identifier '").and_then(|m| m.strip_suffix("' must be declared")).filter(|_| e.pls == 201);
        if let Some(name) = undeclared {
            let first = name.split('.').next().unwrap_or(name);
            if session.stored.package_index(first).is_some() || session.stored.invalid.iter().any(|u| u.body && u.name == first) {
                return Failed::Refused(format!(
                    "not supported yet in PL/SQL: {name} of a package whose body is missing or has errors, for which Oracle has ORA-04067 or ORA-04063 with ORA-06508"
                ));
            }
            if session.stored.invalid.iter().any(|u| u.name == first) {
                let user = match sql.session(crate::SessionAsk::User) {
                    Ok(crate::SessionValue::Text(user)) => user,
                    _ => {
                        return Failed::Refused(format!(
                            "not supported without a database: the call of {first}, whose CREATE did not compile, as the message of PLS-00905 has the \
                             schema, which only the database or user in [database.session] of the description of the input gives"
                        ))
                    }
                };
                e.pls = 905;
                e.message = format!("object {user}.{first} is invalid");
            } else {
                match sql.knows(name) {
                    Ok(false) => {}
                    Ok(true) => {
                        return Failed::Refused(only_the_database_has(name))
                    }
                    Err(failed) => return failed,
                }
            }
        }
        told.push(e);
    }
    ora_06550(&told)
}

/// Executes a block of PL/SQL, whose bind variables are `binds` in the order of their first
/// places in the text, and changes them to what it gives back. As a statement, it processes one
/// row (Pro*COBOL Programmer's Guide 10.2, SQLERRD(3) after a block).
///
/// The messages of errors are those of release 26, as Oracle AI Database 26ai Free (23.26.4)
/// gives them: the last line of each is `Help:` with the address of the page of its first error,
/// which no manual tells, and which ERROR_MESSAGE_DETAILS = OFF does not take away (it takes away
/// only the details of the values, Database Reference 26, "ERROR_MESSAGE_DETAILS"); see
/// docs/evidence/plsql.md, "The Help line of the errors of Oracle 26". The errors of
/// RAISE_APPLICATION_ERROR, -20000 to -20999, have no such line (measured). Release 23 has the
/// texts of 26: the Error Help pages of 26ai are those of 23ai, which has none of its own
/// (reference/oracle/database-error-help). Other releases have other texts (ORA-06502 is
/// "numeric or value error" before 23), so an error is refused for them.
pub fn run(text: &str, binds: &mut [Bind], sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<u64> {
    let mut all: Vec<BlockBind> = binds.iter().cloned().map(BlockBind::One).collect();
    run_block(text, &mut all, sql, session, options)?;
    for (b, given) in binds.iter_mut().zip(all) {
        if let BlockBind::One(x) = given {
            *b = x;
        }
    }
    Ok(1)
}

/// Compiles the block `text`, and does not execute it: for each of `binds`, in the order of their first places, whether the block only
/// reads it. The block has no SQL of its own, as that of a CALL, so that no answer to one is taken.
pub fn parameters_read(text: &str, binds: &[Bind], sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<Vec<bool>> {
    let mut all: Vec<BlockBind> = binds.iter().cloned().map(BlockBind::One).collect();
    crate::charset::within(options.charset.as_ref(), || {
        in_database_charset(text, "the block", &all)?;
        executed(text, &mut all, sql, session, options, true)
    })?;
    Ok(std::mem::take(&mut session.read_binds))
}

/// What a bind variable of a block is: a value, or a host table. Pro*COBOL binds a host table to
/// a PL/SQL table of `INDEX BY BINARY_INTEGER`: the elements 1 to n of the host table are those
/// 1 to n of the PL/SQL table, and the block gives back as many elements as the PL/SQL table has
/// after it (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockBind {
    One(Bind),
    /// After the block, the elements up to the last which it gives back: those after them stay.
    Table { kind: TableKind, elements: Vec<Option<String>> },
}

/// The type of the elements of a host table (Pro*COBOL Programmer's Guide 10.2, 6-11, Table
/// 6-1), as the database path binds them (cobaltite-description src/sql/oracle.rs): NUMBER;
/// CHARF, a PIC X with PICX=CHARF, as a CHAR of the bytes of its element ("Oracle reads the number
/// of bytes specified for the input host variable", Pro*COBOL Programmer's Guide 19c, 4.1.2.2
/// GUID-C6E97CC3; "this can only be mapped to PL/SQL tables of type CHAR", 6.6 GUID-F737A34F;
/// T0387, T0391); CHAR(2000) for the other texts which go as CHAR, of EXEC SQL VAR such as STRING
/// or CHARZ; or VARCHAR2 (PICX=VARCHAR2 or EXEC SQL VAR VARCHAR2, VARCHAR2(8000) of the database).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    Number,
    Char,
    /// A CHAR of this many bytes, those of the element.
    Charf(u32),
    Varchar2,
    /// A RAW, with the hexadecimal characters of the bytes of each element, as [`BindKind::Raw`] (T0656).
    Raw,
}

/// [`run`] for a block which host tables are passed to as well (Pro*COBOL Programmer's Guide
/// 10.2, 6-10 to 6-13): each `:T(i)` of such a table is an element of a PL/SQL table of
/// `INDEX BY BINARY_INTEGER`, with elements of its type, 1 to n. Writing an index outside of 1
/// to n is ORA-06513 when the block gives the tables back; reading one is NO_DATA_FOUND (measured
/// on Oracle Database Free 23.26.4).
pub fn run_block(text: &str, binds: &mut [BlockBind], sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<u64> {
    crate::charset::within(options.charset.as_ref(), || {
        in_database_charset(text, "the block", binds)?;
        one_statement(text, binds, sql, session, options)
    })
    .map_err(|f| with_help(f, options))
}

/// The block and the values given to it, in a database character set other than AL32UTF8: a
/// character which that set does not have as itself is refused before the block runs, as Oracle
/// would have it as another character there, the replacement character or one like it (PL/SQL
/// Language Reference 23, 3-1: PL/SQL has the source text and the values of CHAR and VARCHAR2 in
/// the database character set), which the interpreter, whose texts are characters, does not do.
fn in_database_charset(text: &str, statement: &str, binds: &[BlockBind]) -> Answered<()> {
    let Some(set) = crate::charset::other() else { return Ok(()) };
    let check = |s: &str, what: &str| {
        crate::charset::encoded(s).map(|_| ()).map_err(|c| {
            Failed::Refused(format!(
                "not supported yet in PL/SQL: the character {c} (U+{:04X}) in {what}, which the database character set {set} does not have as \
                 itself, so that Oracle has another character for it (PL/SQL Language Reference 23, 3-1), which the interpreter does not \
                 give",
                u32::from(c)
            ))
        })
    };
    check(text, statement)?;
    for b in binds {
        match b {
            BlockBind::One(b) if matches!(b.kind, BindKind::Text | BindKind::Char(_)) => b.value.as_deref().map_or(Ok(()), |v| check(v, "a bind variable"))?,
            BlockBind::One(_) => {}
            BlockBind::Table { elements, .. } => elements.iter().flatten().try_for_each(|e| check(e, "an element of a host table"))?,
        }
    }
    Ok(())
}

/// Whether an error has the `Help:` line of Oracle Database 23 and 26. Releases 19 and 21 do not
/// have it: the messages of Database Error Messages 19 and 21, and of the error help pages of 21c
/// and 19c, have none (docs/evidence/plsql.md#plsql-versions).
fn has_help_line(version: &str) -> bool {
    matches!(version, "23" | "26")
}

/// The releases whose errors have older texts than those of 26ai: 19 and 21, from the 19c and
/// 21c tabs of the error help pages (docs/evidence/plsql.md#plsql-versions).
fn has_old_messages(version: &str) -> bool {
    matches!(version, "19" | "21")
}

/// The versions of Oracle for which the interpreter has the messages and features: 19, 21, 23
/// and 26.
fn is_interpreter_version(version: &str) -> bool {
    matches!(version, "19" | "21" | "23" | "26")
}

/// A message of an error of 26ai in the texts of Oracle Database 19 or 21, where the error help
/// pages of 19c and 21c give another text for the ORA code. The other lines, as those of
/// ORA-06512, stay.
fn old_messages(version: &str, message: &str) -> String {
    if !has_old_messages(version) {
        return message.to_string();
    }
    message.split('\n').map(old_message_line).collect::<Vec<_>>().join("\n")
}

/// The text of one line of a message of 26ai in Oracle Database 19 or 21, if it differs.
fn old_message_line(line: &str) -> String {
    let Some(rest) = line.strip_prefix("ORA-") else { return line.to_string() };
    if rest.len() < 7 || !rest.as_bytes()[..5].iter().all(u8::is_ascii_digit) || &rest[5..7] != ": " {
        return line.to_string();
    }
    let Ok(code) = rest[..5].parse::<i32>() else { return line.to_string() };
    let message = &rest[7..];
    let old: Option<String> = match code {
        1 if message.starts_with("unique constraint (") && message.contains(") violated on table ") => {
            message.split_once(") violated on table ").map(|(a, _)| format!("{a}) violated"))
        }
        1001 if message == "cursor number is invalid or does not exist" => Some("invalid cursor".into()),
        1006 if message == "Bind variable does not exist." => Some("bind variable does not exist".into()),
        1008 if message.starts_with("value for bind variable placeholder ") && message.ends_with(" was not provided") => Some("not all variables bound".into()),
        1017 if message == "invalid credential or not authorized; logon denied" => Some("invalid username/password; logon denied".into()),
        1410 if message == "The ROWID is invalid." => Some("invalid ROWID".into()),
        1422 if message.starts_with("exact fetch returned more than the requested number of rows") => Some("exact fetch returns more than requested number of rows".into()),
        1428 => message.strip_prefix("Argument ").and_then(|m| m.strip_suffix(" is out of range.")).map(|n| format!("argument '{n}' is out of range")),
        1722 if message.starts_with("unable to convert string value containing ") => Some("invalid number".into()),
        1830 if message == "Date format picture ends before converting entire input string." => Some("date format picture ends before converting entire input string".into()),
        1843 if message == "An invalid month was specified." => Some("not a valid month".into()),
        1898 if message == "too many precision specifiers in date format model" => Some("too many precision specifiers".into()),
        4043 => message.strip_prefix("Object ").and_then(|m| m.strip_suffix(" does not exist.")).map(|n| format!("object {n} does not exist")),
        6502 => message.strip_prefix("PL/SQL: value or conversion error").map(|rest| format!("PL/SQL: numeric or value error{rest}")),
        6503 if message == "PL/SQL: function returned without value" => Some("PL/SQL: Function returned without value".into()),
        6513 if message == "PL/SQL: index for PL/SQL table out-of-range for host language array" => Some("PL/SQL: index for PL/SQL table out of range for host language array".into()),
        6532 if message == "subscript outside of limit" => Some("Subscript outside of limit".into()),
        _ => None,
    };
    match old {
        Some(m) => format!("ORA-{code:05}: {m}"),
        None => line.to_string(),
    }
}

/// An error which the caller tells of itself, in the texts of the version of `options` and with its Help line.
pub fn database_error(code: i32, message: &str, options: &Options) -> Failed {
    with_help(Failed::Database { code, message: message.to_string() }, options)
}

/// The message of an error of an operation other than a block: the texts of the version of
/// `kind`, with the `Help:` line of releases 23 and 26, as [`run_block`] gives it.
fn with_help(f: Failed, options: &Options) -> Failed {
    match f {
        Failed::Database { code, message } if is_interpreter_version(&options.version) => {
            if options.version == "19" && (message.contains("ORA-03056:") || message.contains("ORA-03057:")) {
                return Failed::Refused("not supported yet in PL/SQL: the error of Oracle Database 19 for an invalid expression in SELECT INTO or RETURNING INTO, which Oracle Database 21 and 26 give as ORA-03056 and ORA-03057 and which Database Error Messages 19 does not have".into());
            }
            let message = old_messages(&options.version, &message);
            if has_help_line(&options.version) && !(20000..=20999).contains(&code) {
                Failed::Database { code, message: format!("{message}\nHelp: https://docs.oracle.com/error-help/db/ora-{code:05}/") }
            } else {
                Failed::Database { code, message }
            }
        }
        Failed::Database { code, .. } => {
            Failed::Refused(format!("not supported yet in PL/SQL: the message of ORA-{code:05} of release {}, whose texts are not those of 26", options.version))
        }
        other => other,
    }
}

/// CREATE [OR REPLACE] PROCEDURE, FUNCTION or PACKAGE, and PACKAGE BODY (LR 23, ch. 15): it
/// becomes one of the session, compiled now, and the blocks which follow call it. Without OR
/// REPLACE a name which is there already is ORA-00955.
pub fn create(text: &str, sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<()> {
    crate::charset::within(options.charset.as_ref(), || {
        in_database_charset(text, "the statement", &[])?;
        let named = |code: i32, message: &str| Err(with_help(Failed::Database { code, message: message.into() }, options));
        let Some((unit, replace)) = stored::created_unit(text) else {
            return named(4050, "ORA-04050: invalid or missing procedure, function, or package name");
        };
        if unit.name == "IF" {
            return Err(Failed::Refused("not supported yet in PL/SQL: IF NOT EXISTS of CREATE of a procedure, function or package".into()));
        }
        let taken = match unit.body {
            true => session.stored.has_body(&unit.name) && !replace,
            false => session.stored.kind_of(&unit.name).is_some_and(|k| k != unit.kind || !replace),
        };
        if taken {
            return named(955, "ORA-00955: name is already used by an existing object");
        }
        // A name which only the database has: of the schema, as a name of another schema or a public synonym is no hindrance (SQL Language
        // Reference 19, "Database Object Naming Rules").
        if session.stored.kind_of(&unit.name).is_none() {
            if let Some(kind) = sql.owns(&unit.name)? {
                let of_its_kind = kind == unit.kind.object_type();
                match (unit.body, replace) {
                    (true, _) if !of_its_kind => {}
                    (true, _) | (false, true) if of_its_kind => return Err(Failed::Refused(only_the_database_has(&unit.name))),
                    _ => return named(955, "ORA-00955: name is already used by an existing object"),
                }
            }
        }
        session.known(text, sql, options)?;
        let done = created(text, sql, session, options);
        match &done {
            Ok(()) => {
                session.stored.valid(&unit);
                session.stored.needs_zones |= crate::zones::needs_zones(text);
            }
            Err(Failed::Database { code: 6550, .. }) => session.stored.invalidate(unit),
            Err(_) => {}
        }
        done
    })
}

fn created(text: &str, sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<()> {
    let reserved = plsql_reserved(&options.version).0;
    let source = text.to_string();
    let parsed = match parse_create(&source, reserved) {
        Ok(c) => c,
        Err(Unparsed::Syntax { at, pls, message }) => return Err(with_help(ora_06550(&[Compiled { at, pls, message, then: Then::Nothing }]), options)),
        Err(Unparsed::NotYet { what, .. }) => return Err(Failed::Refused(format!("not supported yet in PL/SQL: {what}"))),
    };
    match parsed {
        Create::Subprogram(create) => {
            let mut sub = create.subprogram;
            let scope = session.stored.scope();
            sub.sql_scope = scope;
            let root_subs = vec![sub.clone()];
            let mut m = Machine {
                frames: vec![Frame { subprograms: root_subs, ..Frame::default() }],
                binds: Vec::new(),
                given_binds: HashSet::new(),
                bind_names: HashMap::new(),
                sql: RefCell::new(sql),
                session,
                handling: Vec::new(),
                resolved: HashMap::new(),
                sql_scope: scope,
                rowcount: None,
                no_row: false,
                bulk_rowcount: None,
                bulk_exceptions: None,
                next_type: 0,
                reserved,
                options,
                cursor_states: HashMap::new(),
                next_cursor_state: 0,
                open_handles: Vec::new(),
                return_types: Vec::new(),
                described: HashMap::new(),
                forall_bulk_rows: None,
                forall_ordinal: None,
                locals: (0, 0),
                straight: Vec::new(),
            };
            {
                let mut c = Checker { m: &mut m, errors: Vec::new(), terminated: false, loops: Vec::new(), sequences: Vec::new(), handlers: Vec::new(), in_handler: 0, forall_index: None, refused: None, returns: Vec::new(), later: Vec::new(), package_body: false, source: Some(source.clone()), assigned_arguments: Vec::new() };
                c.subprogram_body(&sub);
                if let Some(why) = c.refused {
                    return Err(Failed::Refused(why));
                }
                let errors = std::mem::take(&mut c.errors);
                if !errors.is_empty() {
                    return Err(with_help(uncompiled(&errors, &mut **m.sql.borrow_mut(), m.session), options));
                }
            }
            let resolved = std::mem::take(&mut m.resolved);
            drop(m);
            session.stored.resolved.extend(resolved);
            session.stored.define(sub);
            Ok(())
        }
        Create::Package(package) => {
            let name = package.name.text.clone();
            let existing = session.stored.package_index(&name);
            if package.body && existing.is_none() {
                return Err(Failed::Refused("not supported yet in PL/SQL: a CREATE PACKAGE BODY without its specification, which Oracle compiles with PLS-00304 and PLS-00201".into()));
            }
            let spec = if package.body { session.stored.packages[existing.unwrap()].spec.clone() } else { Some(package.declarations.clone()) };
            let body = if package.body { Some(package.declarations.clone()) } else { existing.and_then(|i| session.stored.packages[i].body.clone()) };
            if let Some(declarations) = &spec {
                if let Some(err) = package_spec_duplicate(declarations) {
                    return Err(with_help(ora_06550(&[err]), options));
                }
            }
            let (combined, built) = match (&spec, &body) {
                (Some(spec), Some(body)) => {
                    let scope = session.stored.scope();
                    let combined = combine_package(&name, spec, body, scope);
                    match build_package_state(&combined, sql, session, options, scope, false) {
                        Ok(built) => (combined, Some(built)),
                        // The specification compiled; its body, which was there, does not fit it any more.
                        Err(Failed::Database { code: 6550, .. }) if !package.body => {
                            let i = existing.expect("a body is there with its specification");
                            session.stored.packages[i].spec = Some(spec.clone());
                            session.stored.invalidate(stored::Unit { kind: stored::UnitKind::Package, body: true, name });
                            return Ok(());
                        }
                        Err(e) => return Err(e),
                    }
                }
                // The specification is compiled now, and kept only if it is right; its subprograms wait for the body.
                (Some(spec), None) => {
                    let scope = session.stored.scope();
                    build_package_state(&combine_package(&name, spec, &[], scope), sql, session, options, scope, true)?;
                    (Vec::new(), None)
                }
                (None, _) => (Vec::new(), None),
            };
            let state = match built {
                Some((state, resolved)) => {
                    session.stored.resolved.extend(resolved);
                    Some(state)
                }
                None => None,
            };
            match existing {
                Some(i) => {
                    let p = &mut session.stored.packages[i];
                    if package.body {
                        p.body = body;
                    } else {
                        p.spec = spec;
                    }
                    p.combined = combined;
                    p.state = state;
                }
                None => session.stored.packages.push(stored::StoredPackage { name, spec, body, combined, state }),
            }
            Ok(())
        }
    }
}

/// The declarations of a package as one declare section: the items of the spec and the body,
/// then the subprograms of the spec and the body, each with the package of its name.
fn combine_package(name: &str, spec: &[Declaration], body: &[Declaration], scope: u32) -> Vec<Declaration> {
    let mark = |d: &Declaration| -> Declaration {
        match d {
            Declaration::Subprogram(sub) => {
                let mut sub = sub.clone();
                sub.package = Some(name.to_string());
                sub.sql_scope = scope;
                Declaration::Subprogram(sub)
            }
            other => other.clone(),
        }
    };
    let is_sub = |d: &Declaration| matches!(d, Declaration::Subprogram(_));
    let spec_forwards: Vec<&Subprogram> = spec
        .iter()
        .filter_map(|d| match d {
            Declaration::Subprogram(s) => Some(s),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for d in spec.iter().chain(body.iter()) {
        if !is_sub(d) {
            out.push(mark(d));
        }
    }
    for d in spec.iter() {
        if is_sub(d) {
            out.push(mark(d));
        }
    }
    for d in body.iter() {
        if !is_sub(d) {
            continue;
        }
        if let Declaration::Subprogram(sub) = d {
            if sub.forward && spec_forwards.iter().any(|s| same_signature(s, sub)) {
                continue;
            }
        }
        out.push(mark(d));
    }
    out
}

/// Compiles the declarations of a package and makes the frame which holds its variables with
/// their values, exceptions, types and subprograms. A `specification` without its body is compiled only.
fn build_package_state(combined: &[Declaration], sql: &mut dyn Sql, session: &mut Session, options: &Options, scope: u32, specification: bool) -> Answered<(Frame, HashMap<(u32, Pos), Resolved>)> {
    let reserved = plsql_reserved(&options.version).0;
    let block = Block {
        labels: Vec::new(),
        declarations: combined.to_vec(),
        body: vec![Statement { labels: Vec::new(), kind: StatementKind::Null, at: Pos::default() }],
        handlers: Vec::new(),
        at: Pos::default(),
    };
    let mut m = Machine {
        frames: Vec::new(),
        binds: Vec::new(),
        given_binds: HashSet::new(),
        bind_names: HashMap::new(),
        sql: RefCell::new(sql),
        session,
        handling: Vec::new(),
        resolved: HashMap::new(),
        sql_scope: scope,
        rowcount: None,
        no_row: false,
        bulk_rowcount: None,
                bulk_exceptions: None,
        next_type: 0,
        reserved,
        options,
        cursor_states: HashMap::new(),
        next_cursor_state: 0,
        open_handles: Vec::new(),
        return_types: Vec::new(),
        described: HashMap::new(),
        forall_bulk_rows: None,
        forall_ordinal: None,
        locals: (0, 0),
        straight: Vec::new(),
    };
    {
        let mut c = Checker { m: &mut m, errors: Vec::new(), terminated: false, loops: Vec::new(), sequences: Vec::new(), handlers: Vec::new(), in_handler: 0, forall_index: None, refused: None, returns: Vec::new(), later: Vec::new(), package_body: true, source: None, assigned_arguments: Vec::new() };
        c.block(&block, None);
        if let Some(why) = c.refused {
            return Err(Failed::Refused(why));
        }
        let mut errors = std::mem::take(&mut c.errors);
        if specification {
            // Its subprograms have no body yet.
            errors.retain(|e| e.pls != 323);
        }
        if !errors.is_empty() {
            return Err(with_help(uncompiled(&errors, &mut **m.sql.borrow_mut(), m.session), options));
        }
    }
    if specification {
        return Ok((Frame::default(), HashMap::new()));
    }
    let resolved = std::mem::take(&mut m.resolved);
    m.frames.clear();
    m.handling.clear();
    m.rowcount = None;
    m.frames.push(Frame::default());
    m.declarations(combined).map_err(|e| match e {
        Stop::Raised(r) => with_help(Failed::Database { code: r.code, message: r.stack() }, options),
        Stop::Refused(why) => Failed::Refused(why),
        Stop::Compiled(c) => with_help(ora_06550(&[c]), options),
        _ => Failed::Refused("an EXIT, CONTINUE, GOTO or RETURN in a package's declarations".into()),
    })?;
    Ok((m.frames.pop().unwrap(), resolved))
}

/// DROP PROCEDURE, FUNCTION or PACKAGE [BODY]: the one of the session goes. One which is not
/// there is ORA-04043.
pub fn drop_object(text: &str, session: &mut Session, options: &Options) -> Answered<()> {
    let w: Vec<String> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '#'))
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase())
        .collect();
    let mut i = 0;
    if w.get(i).map(String::as_str) != Some("DROP") {
        return Err(Failed::Refused(format!("not supported yet in PL/SQL: this statement of SQL: {}", text.trim())));
    }
    i += 1;
    if w.get(i).map(String::as_str) == Some("PUBLIC") {
        i += 1;
    }
    let kind = w.get(i).map(String::as_str).unwrap_or_default();
    let missing = |name: &str| with_help(Failed::Database { code: 4043, message: format!("ORA-04043: Object {name} does not exist.") }, options);
    match kind {
        "PROCEDURE" | "FUNCTION" => {
            let function = kind == "FUNCTION";
            let Some(name) = w.get(i + 1) else {
                return Err(Failed::Refused("not supported yet in PL/SQL: a DROP without a name".into()));
            };
            if session.stored.remove(name, function) {
                return Ok(());
            }
            Err(missing(name))
        }
        "PACKAGE" => {
            let mut j = i + 1;
            let body = w.get(j).map(String::as_str) == Some("BODY");
            if body {
                j += 1;
            }
            let Some(name) = w.get(j) else {
                return Err(Failed::Refused("not supported yet in PL/SQL: a DROP without a name".into()));
            };
            let unit = |body: bool| stored::Unit { kind: stored::UnitKind::Package, body, name: name.clone() };
            // An invalid one goes as well, and with the specification its body.
            let invalid_body = session.stored.valid(&unit(true));
            if if body { invalid_body } else { session.stored.valid(&unit(false)) } {
                return Ok(());
            }
            let Some(pi) = session.stored.package_index(name) else { return Err(missing(name)) };
            if body {
                if session.stored.packages[pi].body.is_none() {
                    return Err(missing(name));
                }
                session.stored.packages[pi].without_body();
            } else {
                session.stored.packages.remove(pi);
            }
            Ok(())
        }
        _ => Err(Failed::Refused(format!("not supported yet in PL/SQL: DROP {kind}"))),
    }
}

/// The element type of a host table of this kind, as the database binds it: NUMBER, CHAR of the
/// bytes of the element for CHARF, CHAR or VARCHAR2 of `size` (2000 or 8000 without it), or RAW(32767) (cobaltite-description
/// src/sql/oracle.rs, `bind_char_array_bytes` and `OracleType`).
fn table_element(kind: TableKind, size: Option<u32>) -> Type {
    match kind {
        TableKind::Number => Type::NUMBER,
        TableKind::Charf(n) => Type::Char { size: n.max(1), chars: false },
        TableKind::Char => Type::Char { size: size.unwrap_or(2000), chars: false },
        TableKind::Varchar2 => Type::Varchar2 { size: size.unwrap_or(8000), chars: false },
        TableKind::Raw => Type::Raw { size: 32767 },
    }
}

/// A block as one statement for the database: one which fails leaves nothing of what it changed ([`Sql::end_block`]).
fn one_statement(text: &str, binds: &mut [BlockBind], sql: &mut dyn Sql, session: &mut Session, options: &Options) -> Answered<u64> {
    sql.begin_block();
    let done = match executed(text, binds, sql, session, options, false) {
        Err(Failed::Database { code: 1403, .. }) if options.call => match &options.call_not_found {
            None => {
                session.call_not_found_taken = true;
                session.undefined_binds.clear();
                Ok(0)
            }
            Some(why) => Err(Failed::Refused(format!("not supported yet in PL/SQL: {why}"))),
        },
        done => done,
    };
    match (sql.end_block(done.is_err()), done) {
        (Ok(()), done) => done,
        (Err(e), Ok(_)) => Err(e),
        (Err(e), Err(failed)) => Err(Failed::Refused(format!(
            "a block of PL/SQL ended with an error ({}), and what it changed in the database could not be undone: {}",
            told(&failed),
            told(&e)
        ))),
    }
}

/// The message of an error, or why it is refused, on one line.
fn told(f: &Failed) -> String {
    match f {
        Failed::Database { message, .. } => message.replace('\n', " "),
        Failed::Refused(why) => why.clone(),
    }
}

/// Compiles the block, and executes it, but not where it is `only_compiled` ([`parameters_read`]).
fn executed<'s>(text: &str, binds: &mut [BlockBind], sql: &'s mut dyn Sql, session: &'s mut Session, options: &'s Options, only_compiled: bool) -> Answered<u64> {
    session.read_binds.clear();
    session.known(text, sql, options)?;
    let reserved = plsql_reserved(&options.version).0;
    let block = match parse(text, reserved) {
        Ok(b) => b,
        Err(Unparsed::Syntax { at, pls, message }) => return Err(ora_06550(&[Compiled { at, pls, message, then: Then::Nothing }])),
        Err(Unparsed::NotYet { what, .. }) => return Err(Failed::Refused(format!("not supported yet in PL/SQL: {what}"))),
    };
    if let Err(e) = check_types(&block) {
        return Err(match e {
            Stop::Compiled(c) => uncompiled(&[c], sql, session),
            Stop::Refused(why) => Failed::Refused(why),
            Stop::Raised(r) => Failed::Database { code: r.code, message: r.message },
            Stop::Exit { .. } | Stop::Goto(_) | Stop::Return(_) => Failed::Refused("an EXIT, CONTINUE, GOTO or RETURN in the types of the declarations".into()),
        });
    }
    // The bind variables, by their first places.
    let mut names: Vec<String> = Vec::new();
    for t in tokens(text).unwrap_or_default() {
        if let Kind::Bind(b) = t.kind {
            if !names.contains(&b) {
                names.push(b);
            }
        }
    }
    if names.len() != binds.len() {
        return Err(Failed::Refused(format!("the block has {} bind variables, and {} values are given for them", names.len(), binds.len())));
    }
    let mut vars = Vec::new();
    let mut next_type = 0u32;
    for (i, (name, b)) in names.iter().zip(binds.iter()).enumerate() {
        // Its own size (`Options::bind_sizes`).
        let size = options.bind_sizes.get(i).copied().filter(|&(n, _)| n > 0);
        if let BlockBind::Table { kind, elements } = b {
            let element = table_element(*kind, size.map(|(n, _)| n));
            let mut map = BTreeMap::new();
            for (i, e) in elements.iter().enumerate() {
                let value = match (e, kind) {
                    (None, _) => Value::Null,
                    (Some(t), TableKind::Number) => Value::Number(Number::parse(t.trim()).ok_or_else(|| {
                        Failed::Refused(format!("the value {t} of the element {} of the host table :{name} is no NUMBER", i + 1))
                    })?),
                    // A CHAR element has the characters which OCI gives it, with their own length
                    // (measured: LENGTH(:1(3)) of "C" in a CHAR(2000) table is 1); one of CHARF
                    // has the bytes of the host element, with its trailing blanks (ledger
                    // T0384-afc.out: LENGTH(:T(1)) of "AB  " is 4).
                    (Some(t), TableKind::Char | TableKind::Charf(_)) if !t.is_empty() => Value::Char(t.clone()),
                    // A RAW is its hexadecimal characters here, as for `BindKind::Raw` below.
                    (Some(t), TableKind::Varchar2 | TableKind::Raw) if !t.is_empty() => Value::Text(t.clone()),
                    (Some(_), _) => Value::Null,
                };
                map.insert(i as i32 + 1, value);
            }
            next_type += 1;
            let c = Rc::new(CollectionType {
                id: next_type,
                name: format!("TABLE OF {element:?} INDEX BY BINARY_INTEGER"),
                kind: CollectionKind::Associative { by_text: None },
                element,
                not_null: false,
                defined: Pos::default(),
            });
            vars.push(Variable {
                name: format!(":{name}"),
                data_type: Type::Collection(c),
                value: Value::Collection(Collection::ByInteger(map)),
                constant: false,
                not_null: false,
                at: Pos::default(),
            });
            continue;
        }
        let BlockBind::One(b) = b else { unreachable!("a table is handled above") };
        let (data_type, value) = if b.kind == BindKind::Number {
            let value = match &b.value {
                None => Value::Null,
                Some(t) => Value::Number(Number::parse(t.trim()).ok_or_else(|| Failed::Refused(format!("the value {t} of the bind variable :{name} is no NUMBER")))?),
            };
            (Type::NUMBER, value)
        } else if b.kind == BindKind::Date {
            // As `YYYY-MM-DD HH:MI:SS`, which Bind has.
            let value = match &b.value {
                None => Value::Null,
                Some(t) => Value::Date(crate::datetime::timestamp_literal(t).ok_or_else(|| Failed::Refused(format!("the value {t} of the bind variable :{name} is no DATE")))?),
            };
            (Type::Date, value)
        } else if b.kind == BindKind::Boolean {
            let value = match b.value.as_deref() {
                None => Value::Null,
                Some("TRUE") => Value::Boolean(true),
                Some("FALSE") => Value::Boolean(false),
                Some(t) => return Err(Failed::Refused(format!("the value {t} of the bind variable :{name} is no BOOLEAN"))),
            };
            (Type::Boolean, value)
        } else if b.kind == BindKind::Raw {
            // A RAW bind variable: Bind has its bytes as hexadecimal characters (Pro*COBOL
            // Programmer's Guide 10.2, Table 11-2 on 11-12), the representation of a RAW here.
            let value = match b.value.as_deref() {
                None => Value::Null,
                Some(t) => {
                    let hex = t.trim().to_ascii_uppercase();
                    if hex.len() % 2 != 0 || !hex.bytes().all(|x| x.is_ascii_hexdigit()) {
                        return Err(Failed::Refused(format!("the value {t} of the bind variable :{name} is no RAW")));
                    }
                    Value::Text(hex)
                }
            };
            // At least the 32767 bytes of a RAW of PL/SQL, as the database path binds it (cobaltite-description
            // sql/oracle.rs, `bind_one`, T0526), or in a block of EXECUTE IMMEDIATE the length of its variable.
            let size = size.map_or(32767, |(n, _)| n).max(b.value.as_deref().map_or(0, |t| t.trim().len() / 2) as u32);
            (Type::Raw { size }, value)
        } else if let BindKind::Locator(_) = b.kind {
            // A locator of a LOB of the database (`BindKind::Locator`). Pro*COBOL takes a
            // SQL-CLOB locator as a bind variable of a PL/SQL block (measured on Oracle Database
            // Free 23.26.4: DBMS_LOB.SUBSTR(:L, 10, 1) of a SQL-CLOB bind reads its text,
            // SQLCODE 0; Pro*COBOL Programmer's Guide 10.2, 13-5 to 13-8), but the LOB of a
            // locator is that of the description of the input or of the database, not a LOB
            // which the interpreter holds.
            return Err(Failed::Refused(format!(
                "not supported yet in PL/SQL: a locator of a LOB as the bind variable :{name} of a block: the interpreter keeps the LOBs which the block makes (DBMS_LOB.CREATETEMPORARY), not the LOB of a Pro*COBOL locator (Pro*COBOL Programmer's Guide 10.2, 13-5 to 13-8)"
            )));
        } else if let BindKind::Char(n) = b.kind {
            // A CHARF host variable (a PIC X with PICX=CHARF) is a CHAR of its bytes, as the
            // database path binds it (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3;
            // cobaltite-description sql/oracle.rs, `bind_char_bytes`; T0387, T0391). Its value is
            // as it came, with the trailing blanks of the item; a value which the block gives it
            // is padded to the bytes, and a longer one is ORA-06502 "character string buffer too
            // small" (measured on Oracle Database Free 23.26.4, ledger T0384-afc.out and
            // T0387-afcm.out: LENGTH(:C) after :C := 'Q' is 4 for a PIC X(4), :C := 'ABCDEF' that
            // error), which is USQ051 for the program (cobaltite-description to_database.rs).
            let value = b.value.clone().map_or(Value::Null, |t| if t.is_empty() { Value::Null } else { Value::Char(t) });
            (Type::Char { size: n.max(1), chars: false }, value)
        } else if b.kind == BindKind::National {
            // An NVARCHAR2, of a PIC N host variable (Pro*COBOL Developer's Guide 26, 14.8.5), of
            // 8191 characters or those of its value, as the database path binds it (cobaltite-description sql/oracle.rs).
            (Type::Nvarchar2 { size: b.value.as_ref().map_or(0, |t| t.encode_utf16().count() as u32).max(8191) }, b.value.clone().map_or(Value::Null, Value::ntext))
        } else {
            // A text bind variable is a VARCHAR2 of the bytes which the database path gives PL/SQL
            // (`Options::bind_sizes`, `Options::text_bind`): at least 8191 characters of the client,
            // 32764 bytes in AL32UTF8 (cobaltite-description sql/sizes.rs). A value
            // longer than its host variable is dealt with there (Pro*COBOL Programmer's Guide 26,
            // 6.1.3.2).
            let (size, chars) = size.unwrap_or((options.text_bind, false));
            (Type::Varchar2 { size, chars }, b.value.clone().map_or(Value::Null, Value::text))
        };
        vars.push(Variable { name: format!(":{name}"), data_type, value, constant: false, not_null: false, at: Pos::default() });
    }
    let bind_names = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
    let mut m = Machine {
        frames: Vec::new(),
        binds: vars,
        given_binds: HashSet::new(),
        bind_names,
        sql: RefCell::new(sql),
        session,
        handling: Vec::new(),
        resolved: HashMap::new(),
        sql_scope: 0,
        rowcount: None,
        no_row: false,
        bulk_rowcount: None,
                bulk_exceptions: None,
        next_type,
        reserved,
        options,
        cursor_states: HashMap::new(),
        next_cursor_state: 0,
        open_handles: Vec::new(),
        return_types: Vec::new(),
        described: HashMap::new(),
        forall_bulk_rows: None,
        forall_ordinal: None,
        locals: (0, 0),
        straight: Vec::new(),
    };
    let stored_resolved = m.session.stored.resolved.clone();
    m.resolved.extend(stored_resolved);
    let mut c = Checker { m: &mut m, errors: Vec::new(), terminated: false, loops: Vec::new(), sequences: Vec::new(), handlers: Vec::new(), in_handler: 0, forall_index: None, refused: None, returns: Vec::new(), later: Vec::new(), package_body: false, source: Some(text.to_string()), assigned_arguments: Vec::new() };
    c.block(&block, None);
    if let Some(why) = c.refused {
        return Err(Failed::Refused(why));
    }
    if !c.errors.is_empty() {
        let errors = std::mem::take(&mut c.errors);
        return Err(uncompiled(&errors, &mut **m.sql.borrow_mut(), m.session));
    }
    // A host table whose elements the block only gives values is OUT for Oracle: none goes in (T0686).
    let assigned = c.assigned_arguments;
    let toks = tokens(text).unwrap_or_default();
    let uses: Vec<BindUse> = names.iter().map(|n| bind_use(&toks, n, &assigned)).collect();
    let read_binds: Vec<bool> = uses.iter().map(|u| !u.gives).collect();
    if only_compiled {
        m.session.read_binds = read_binds;
        return Ok(0);
    }
    for (v, u) in m.binds.iter_mut().zip(&uses) {
        if let (Value::Collection(Collection::ByInteger(map)), true) = (&mut v.value, u.gives && !u.reads) {
            map.clear();
        }
    }
    let result = m.block(&block);
    m.close_all_handles();
    // After the blocks of EXECUTE IMMEDIATE in it, which have set theirs.
    m.session.read_binds = read_binds;
    match result {
        Ok(()) => {}
        Err(Stop::Refused(why)) => return Err(Failed::Refused(why)),
        Err(Stop::Raised(mut r)) => {
            // The block of a CALL is none of Oracle, which has only the lines of the unit (measured on Oracle Database Free 23.26.4).
            if options.call && r.lines.len() > 1 {
                r.lines.pop();
            }
            // TOO_MANY_ROWS of a SELECT INTO which no handler took: its message with "(1)", the
            // rows which it wanted, and no ORA-06512 line (measured, as of RAISE TOO_MANY_ROWS).
            if r.exact && r.cause.is_none() && r.lines.len() == 1 {
                return Err(Failed::Database { code: 1422, message: "ORA-01422: exact fetch returned more than the requested number of rows (1)".into() });
            }
            let mut e = Some(&r);
            while let Some(x) = e {
                // One of the database has its inserts, which it gives as they are.
                if INSERTED.contains(&x.code) && message_of(x.code).as_ref() == Some(&x.message) {
                    return Err(Failed::Refused(format!(
                        "not supported yet in PL/SQL: ORA-{:05} raised by RAISE and handled by no handler, which Oracle Database Free 23.26.4 gives with other inserts and no ORA-06512 line (measured), and which no page explains",
                        x.code
                    )));
                }
                e = x.cause.as_deref();
            }
            return Err(Failed::Database { code: r.code, message: r.stack() });
        }
        Err(Stop::Return(_)) => {}
        Err(Stop::Compiled(c)) => return Err(uncompiled(&[c], &mut **m.sql.borrow_mut(), m.session)),
        // The compilation lets none of these out of their loops and sequences.
        Err(Stop::Exit { .. } | Stop::Goto(_)) => return Err(Failed::Refused("an EXIT, CONTINUE or GOTO which no loop or label takes".into())),
    }
    // The host variables which are undefined at the end, which the caller marks (UPL002).
    let mut undefined = Vec::new();
    for (i, v) in m.binds.iter_mut().enumerate() {
        if v.value.has_undefined() {
            v.value.define();
            undefined.push(i);
        }
    }
    m.session.undefined_binds = undefined;
    // What a host table is given back: the elements of its PL/SQL table from 1 to the last which it
    // has, NULL for one which it does not have; the elements of the host table after them stay, as OCI
    // gives back only so many. So where the block only gives values, those before the last which gets
    // one are NULL, and with none all stay (measured on Oracle Database Free 23.26.4, T0656). One which
    // the block only reads is IN, and keeps its elements, an empty text too (measured, T0662). An index
    // outside of 1 to n is ORA-06513 (measured), and none is given back then.
    for ((b, v), u) in binds.iter_mut().zip(&m.binds).zip(&uses) {
        let BlockBind::Table { elements, .. } = b else { continue };
        if !u.gives {
            continue;
        }
        let Value::Collection(Collection::ByInteger(map)) = &v.value else {
            return Err(Failed::Refused(format!("not supported yet in PL/SQL: a host table which the block gives back as other than a PL/SQL table, as {}", v.name)));
        };
        let n = elements.len() as i32;
        if map.keys().any(|k| *k < 1 || *k > n) {
            return Err(Failed::Database { code: 6513, message: "ORA-06513: PL/SQL: index for PL/SQL table out-of-range for host language array".into() });
        }
        let last = map.keys().next_back().copied().unwrap_or(0);
        let mut given = Vec::with_capacity(last as usize);
        for i in 1..=last {
            given.push(match map.get(&i).unwrap_or(&Value::Null) {
                Value::Null => None,
                Value::Number(x) => Some(x.client_text()),
                Value::Integer(i, _) => Some(i.to_string()),
                Value::Char(t) | Value::Text(t) | Value::NText(t) | Value::NChar(t) => Some(t.clone()),
                _ => return Err(Failed::Refused(format!("not supported yet in PL/SQL: a value of this type in the host table {}", v.name))),
            });
        }
        *elements = given;
    }
    for (i, ((b, v), u)) in binds.iter_mut().zip(&m.binds).zip(&uses).enumerate() {
        let BlockBind::One(b) = b else { continue };
        // One which the block only reads, or gives only to parameters IN, keeps what was sent, an empty text too, as a host table does: with a
        // database the client leaves it as it was (measured on Oracle Database Free 23.26.4, T0662).
        if !u.gives {
            continue;
        }
        // One of USING IN OUT which no statement gave a value elsewhere stays as it was in the program (UPL005).
        if options.using_in_out == UsingInOut::Old && u.using_in_out && !m.given_binds.contains(&i) {
            continue;
        }
        b.value = match &v.value {
            Value::Null => None,
            Value::Number(n) => Some(n.client_text()),
            Value::Integer(i, _) => Some(i.to_string()),
            Value::Char(c) | Value::NChar(c) => Some(c.clone()),
            Value::Text(t) | Value::NText(t) => Some(t.clone()),
            // A bind of a BOOLEAN or a DATE gives back its own type, as the database gives it.
            Value::Boolean(t) if b.kind == BindKind::Boolean => Some(if *t { "TRUE" } else { "FALSE" }.to_string()),
            Value::Boolean(_) => return Err(Failed::Refused("a BOOLEAN in a bind variable".into())),
            Value::Date(d) if b.kind == BindKind::Date => {
                let (y, mo, day) = d.ymd();
                let (h, mi, s, _) = d.hmsn();
                let sign = if y < 0 { "-" } else { "" };
                Some(format!("{sign}{:04}-{mo:02}-{day:02} {h:02}:{mi:02}:{s:02}", y.abs()))
            }
            Value::Date(d) => Some(convert::format_datetime(d, &convert::date_format(), None, &Nls::session()).map_err(|l| match l {
                convert::Lost::NotYet(w) => Failed::Refused(format!("not supported yet in PL/SQL: {w}")),
                _ => Failed::Refused("a date into a bind variable".into()),
            })?),
            Value::Timestamp(st) => {
                let (wall, zf) = stamp_wall(st).map_err(|s| match s {
                    Stop::Refused(why) => Failed::Refused(why),
                    Stop::Raised(r) => Failed::Database { code: r.code, message: r.message },
                    _ => Failed::Refused("a timestamp with a time zone into a bind variable".into()),
                })?;
                let f = match st.zone {
                    Zone::Offset(_) => convert::timestamp_tz_format(),
                    _ => convert::timestamp_format(),
                };
                Some(convert::format_datetime_zone(&wall, &f, Some(st.digits), &Nls::session(), zf).map_err(|l| match l {
                    convert::Lost::NotYet(w) => Failed::Refused(format!("not supported yet in PL/SQL: {w}")),
                    _ => Failed::Refused("a timestamp into a bind variable".into()),
                })?)
            }
            Value::YearMonth(m) => Some(convert::format_interval(crate::datetime::Interval::YearMonth(*m))),
            Value::DaySecond(n) => Some(convert::format_interval(crate::datetime::Interval::DaySecond(*n))),
            v @ (Value::Float(_) | Value::Double(_)) => binary::text_form(v, Pos::default()).transpose().map_err(|stop| match stop {
                Stop::Refused(why) => Failed::Refused(why),
                _ => Failed::Refused("a BINARY_FLOAT or BINARY_DOUBLE into a bind variable".into()),
            })?,
            Value::Record(_) | Value::Collection(_) | Value::Cursor(_) => return Err(Failed::Refused("a record or a collection in a bind variable, which the compilation refuses".into())),
            Value::Lob(_) => return Err(Failed::Refused("a LOB in a bind variable, which the compilation refuses".into())),
            Value::Undefined(_) => return Err(Failed::Refused("an undefined value in a bind variable, which was taken as it was left before".into())),
        };
    }
    Ok(1)
}
