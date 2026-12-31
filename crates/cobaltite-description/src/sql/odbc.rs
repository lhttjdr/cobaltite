//! OpenESQL of Micro Focus through ODBC: the database of an ODBC data source, which executes the
//! SQL statements of OpenESQL in place of the answers of a description of the input, with a
//! `[database]` whose `kind` names the server (input.md, "A database through ODBC").
//!
//! [`Odbc`] is what is asked of the driver manager, statement by statement; with the cargo
//! feature `odbc` it is unixODBC or the driver manager of Windows (`driver`). What is here
//! besides is what OpenESQL makes of what the driver gives, which needs no driver: the SQLCODE of
//! an SQLSTATE, the connection string of each form of CONNECT, and the text with `?` for each
//! host variable.

use crate::Database;
use cobaltite_runtime::sql::HostWay;

/// A diagnostic record of the driver: SQLSTATE, the native error, and the message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diagnostic {
    pub state: String,
    pub native: i32,
    pub message: String,
    /// SQL_DIAG_ROW_NUMBER of a statement, from 1: SQL_NO_ROW_NUMBER -1 where the record is of no row, SQL_ROW_NUMBER_UNKNOWN
    /// -2 where the driver cannot tell (SQLGetDiagField, ODBC 3 reference); `None` where the driver was not asked or has none.
    pub row: Option<i64>,
    /// SQL_DIAG_COLUMN_NUMBER, the column of the result set or the parameter, in the same way.
    pub column: Option<i64>,
}

impl Diagnostic {
    /// The record of the set or the row `k` (from 0) of host tables, which the driver executes or fetches by itself: OpenESQL
    /// binds them as arrays, in which it is the row `k` + 1. A record without a row stays as it is.
    pub fn of_row(self, k: usize) -> Diagnostic {
        let row = self.row.map(|n| if n >= 1 { k as i64 + 1 } else { n });
        Diagnostic { row, ..self }
    }
}

/// The names which SET OPTION APPLICATION and HOST give, passed at each CONNECT after it (zao1742952516965 of Visual COBOL
/// 12.0), without the spaces at the end of a host variable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Client {
    pub application: Option<String>,
    pub host: Option<String>,
}

/// Why the names of [`Client`] do not go into a connection string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoClient {
    /// It has this keyword already: the point USQ102.
    Twice(&'static str),
    /// The driver of the server has no keyword for it: an error of the environment.
    NotTaken(String),
}

/// The connection string `connection` with the names of SET OPTION APPLICATION and HOST, by the keywords which the driver of the
/// server has for them:
/// - SQL Server: APP and WSID ("DSN and Connection String Keywords and Attributes", ODBC Driver for SQL Server);
/// - Db2: ClientApplName and ClientWrkStnName (the CLI/ODBC configuration keywords of Db2 11.5);
/// - PostgreSQL: application_name of libpq by pqopt of psqlODBC ("psqlODBC Configuration Options"), and nothing for HOST;
/// - MySQL: neither.
///
/// "The SET OPTION statement is not supported by all ODBC drivers" (zao1742952516965): a name which the program set and the
/// driver cannot get is an error of the environment, not left out without a sign.
pub fn with_client(connection: &str, server: crate::Server, client: &Client) -> Result<String, NoClient> {
    use crate::Server::*;
    let mut out = connection.to_string();
    for (option, value) in [("APPLICATION", &client.application), ("HOST", &client.host)] {
        let Some(value) = value else { continue };
        let (keyword, value) = match (server, option) {
            (SqlServer, "APPLICATION") => ("APP", value.clone()),
            (SqlServer, _) => ("WSID", value.clone()),
            (Db2, "APPLICATION") => ("ClientApplName", value.clone()),
            (Db2, _) => ("ClientWrkStnName", value.clone()),
            (PostgreSql, "APPLICATION") => ("pqopt", format!("application_name='{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))),
            _ => {
                return Err(NoClient::NotTaken(format!(
                    "the ODBC driver of the server of [database] has no keyword of the connection string for SET OPTION {option}: \"The SET OPTION statement is not supported by all ODBC drivers\" (zao1742952516965 of Visual COBOL 12.0)"
                )))
            }
        };
        if keywords(&out).iter().any(|k| k.eq_ignore_ascii_case(keyword)) {
            return Err(NoClient::Twice(keyword));
        }
        if !out.is_empty() && !out.ends_with(';') {
            out.push(';');
        }
        out.push_str(&format!("{keyword}={}", attribute(&value)));
    }
    Ok(out)
}

/// The keywords of a connection string, "attribute-keyword=attribute-value" with `;` between them, where a value in braces may
/// have a `;` and `}}` for a `}` (SQLDriverConnect, ODBC 3 reference).
fn keywords(connection: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = connection;
    while let Some((keyword, after)) = rest.split_once('=') {
        out.push(keyword.trim().to_string());
        let mut end = after.len();
        let mut braced = false;
        let mut chars = after.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            match c {
                '{' if i == 0 => braced = true,
                '}' if braced && chars.peek().is_some_and(|(_, c)| *c == '}') => {
                    chars.next();
                }
                '}' if braced => braced = false,
                ';' if !braced => {
                    end = i + 1;
                    break;
                }
                _ => {}
            }
        }
        rest = &after[end..];
    }
    out
}

/// The literal at the end of a statement, as the value of SET OPTION is, without its quotes; `None` when it is not one.
pub fn last_literal(text: &str) -> Option<String> {
    let t = tokens(text);
    let last = t.last().filter(|t| t.starts_with(['\'', '"']))?;
    value(last, &|_| Err(String::new())).ok()
}

/// Why a call failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OdbcError {
    /// The call returned SQL_ERROR, with the diagnostic records of the driver; none when it gave
    /// none.
    Driver(Vec<Diagnostic>),
    /// What is not supported, which is refused.
    Refused(String),
    /// What the driver of this machine cannot do: an error of the environment, not of Cobaltite.
    Environment(String),
}

pub type Odbced<T> = Result<T, OdbcError>;

/// A call which did not fail: SQL_SUCCESS, or SQL_SUCCESS_WITH_INFO with the records of the
/// driver, or SQL_NO_DATA.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Called {
    /// What SQLRowCount gave, for a statement which changes rows.
    pub rows: Option<i64>,
    /// The diagnostic records of SQL_SUCCESS_WITH_INFO.
    pub warnings: Vec<Diagnostic>,
    /// SQL_NO_DATA: a searched UPDATE or DELETE which changed no row, or a FETCH after the last.
    pub no_data: bool,
}

/// A parameter, of one host variable: its text, `None` for NULL; a number as its digits, with
/// a point and a sign where it has them. `fixed`: a text as fixed-length data (SQL_CHAR), as
/// PICXBINDING has a PIC X host variable go (ski1742952487030), else as SQL_VARCHAR. `raw`: it goes
/// as what the host variable holds, not as a text; NULL is still `value` of `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub value: Option<String>,
    pub number: bool,
    pub fixed: bool,
    pub raw: Option<Raw>,
    /// Of a number whose host variable has no decimals.
    pub whole: Option<Whole>,
}

/// The host variable of a number without decimals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Whole {
    pub digits: u32,
    /// Whether it is one which the pages have for an integer type of SQL: SMALLINT for PIC S9(4) and INTEGER for PIC S9(9) with
    /// COMP, COMP-5 or BINARY, and BIGINT for PIC S9(18) COMP-5, also with COMP-X (Small Integer, jaa1742952539433, Integer,
    /// kpz1742952539497, and Big Integer, ocn1742952539566, of Visual COBOL 12.0).
    pub is_integer: bool,
}

/// What a host variable holds, which goes to the driver as it is, by the table of SQL/COBOL Data Type
/// Mappings (uie1742952528511 of Visual COBOL 12.0, HRDBRHESQL13 of 11.0): COMP-1 as SQL_REAL
/// (SQL_C_FLOAT), COMP-2 as SQL_DOUBLE (SQL_C_DOUBLE), and SQL TYPE BINARY(n) as SQL_BINARY(n)
/// (SQL_C_BINARY), with "no data conversion" (固定長バイナリ文字列, GUID-54084BF1 of 11.0); SQL TYPE VARBINARY(n) as
/// SQL_VARBINARY(n) and LONG-VARBINARY(n) as SQL_LONGVARBINARY, the bytes of the data which the length item tells
/// (可変長バイナリ文字列, GUID-F8175EF7 of 11.0).
#[derive(Clone, Debug, PartialEq)]
pub enum Raw {
    Real(f32),
    Double(f64),
    Binary(Vec<u8>),
    VarBinary(Vec<u8>),
    LongVarBinary(Vec<u8>),
}

/// Which way a parameter of a call of a stored procedure goes (CALL, iaq1742951816041 of Visual COBOL 12.0): `[keyword=]:hv
/// [IN | INPUT | INOUT | OUT | OUTPUT]`, INPUT without a word; the result is one which only comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    In,
    InOut,
    Out,
}

/// What a host variable is which gets the value of a parameter: the type which the parameter is bound as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receiving {
    /// Characters, at most so many bytes; `fixed` as in [`Param`].
    Text { size: usize, fixed: bool },
    /// A number of so many digits, and of them after the point.
    Number { digits: u32, scale: u32 },
    /// COMP-1 and COMP-2.
    Real,
    Double,
    /// Bytes, at most so many; `fixed`: SQL TYPE BINARY.
    Binary { size: usize, fixed: bool },
}

/// What a call of a stored procedure gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gave {
    pub called: Called,
    /// The value of each parameter which comes back, in the order of the parameters; `None` for one which does not.
    pub values: Vec<Option<Column>>,
    /// Why one of the values cannot be given, when the driver told a length which its buffer does not have: the procedure
    /// has run all the same.
    pub not_given: Option<String>,
    /// Whether that is because PostgreSQL gave no row, or more than one, for them.
    pub not_one_row: bool,
    /// The rows of each result set which it gave, which was read past: 0, 1, or more, not how many more. Results without
    /// columns, the counts of its other statements, are none.
    pub result_sets: Vec<i64>,
}

impl Gave {
    /// Whether what the call gave is only the row with the values of its parameters, as PostgreSQL gives them ("CALL",
    /// PostgreSQL documentation): one result set of one row.
    pub fn is_one_row(&self) -> bool {
        self.result_sets == [1]
    }
}

/// A call of a stored procedure for the driver, made of CALL or EXECSP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallText {
    /// The name of the procedure as it is written.
    pub name: String,
    /// Whether it has `? =`, whose `?` is the first.
    pub has_result: bool,
    pub arguments: Vec<Argument>,
    /// The way of each `?`, in their order.
    pub ways: Vec<Way>,
}

/// A routine of PostgreSQL as pg_proc has it ("pg_proc", PostgreSQL documentation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routine {
    pub is_procedure: bool,
    pub schema: String,
    /// Whether it is a function which returns `void`, so that its row is no result set.
    pub is_void: bool,
    /// Whether it is a function which returns a set (`RETURNS SETOF`, `RETURNS TABLE`).
    pub is_set: bool,
    /// The column of the result of a function, which has the name of the function; `None` for one of a composite type, whose
    /// columns are its own, and for a type which is not known before the call.
    pub column: Option<String>,
    /// How many of its last parameters have a default.
    pub defaults: usize,
    pub parameters: Vec<Declared>,
}

/// A parameter of a [`Routine`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    /// Its proargmode: i, o, b (INOUT), v (VARIADIC) or t (a column of TABLE).
    pub mode: char,
    /// Its name, empty without one.
    pub name: String,
    /// Its type as SQL has it, that of the elements of VARIADIC; `None` for a pseudo-type, such as anyelement.
    pub of_type: Option<String>,
    /// The types of which a value goes to it by an implicit cast ("pg_cast"), with its own, or that under a domain; `None` where
    /// they are not known.
    pub accepts: Option<Vec<String>>,
    /// Its typcategory and typispreferred ("pg_type", PostgreSQL documentation).
    pub category: char,
    pub is_preferred: bool,
}

impl Declared {
    /// Whether a value of the type `t` goes to it as it is or by an implicit cast.
    fn takes(&self, t: &str) -> bool {
        self.of_type.as_deref() == Some(t) || self.accepts.iter().flatten().any(|a| a == t)
    }
}

/// What is known of the type of a value of a call before PostgreSQL gets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// `numeric`, as which the driver sends a number. `whole`: the integer type for as many digits as its host variable has,
    /// where that has no decimals; `is_integer`: that of [`Whole`].
    Number { whole: Option<&'static str>, is_integer: bool },
    /// A type which is known.
    Of(&'static str),
    /// A text or bytes, which the driver sends as this type or with the type open.
    Sent(&'static str),
    /// NULL and a literal in quotes, whose type is open: `unknown`.
    Unknown,
    /// An expression, whose type only the server knows.
    Expression,
}

impl Own {
    pub fn of_param(p: &Param) -> Own {
        match &p.raw {
            Some(Raw::Real(_)) => Own::Of("real"),
            Some(Raw::Double(_)) => Own::Of("double precision"),
            Some(Raw::Binary(_) | Raw::VarBinary(_) | Raw::LongVarBinary(_)) => Own::Sent("bytea"),
            None if p.number => Own::Number {
                whole: match p.whole.map(|w| w.digits) {
                    Some(..=4) => Some("smallint"),
                    Some(..=9) => Some("integer"),
                    Some(..=18) => Some("bigint"),
                    _ => None,
                },
                is_integer: p.whole.is_some_and(|w| w.is_integer),
            },
            None if p.fixed => Own::Sent("bpchar"),
            None => Own::Sent("character varying"),
        }
    }

    /// Of a parameter as it is written, which is not one `?`: a constant has the type which "Constants" of the PostgreSQL
    /// documentation gives it (4.1.2).
    fn of_written(value: &str) -> Own {
        let t = value.trim();
        if t.eq_ignore_ascii_case("NULL") || t.starts_with('\'') && outside(t).next().is_none() {
            return Own::Unknown;
        }
        let digits = t.strip_prefix(['-', '+']).unwrap_or(t).trim_start();
        let is_number = digits.contains(|c: char| c.is_ascii_digit()) && digits.chars().all(|c| c.is_ascii_digit() || c == '.') && digits.matches('.').count() <= 1;
        match digits.parse::<u64>() {
            _ if !is_number => Own::Expression,
            Ok(n) if n <= i32::MAX as u64 => Own::Of("integer"),
            Ok(n) if n <= i64::MAX as u64 => Own::Of("bigint"),
            _ => Own::Of("numeric"),
        }
    }

    /// The type to which a number is cast before it is cast to that of its parameter.
    pub fn number(self) -> Option<&'static str> {
        match self {
            Own::Number { .. } => Some("numeric"),
            Own::Of(t) => Some(t),
            Own::Sent(_) | Own::Unknown | Own::Expression => None,
        }
    }
}

/// The category of a type of [`Own`] ("pg_type", typcategory).
fn category_of(own: &str) -> char {
    match own {
        "bpchar" | "character varying" => 'S',
        "bytea" => 'U',
        _ => 'N',
    }
}

/// What the types of the parameters tell of which routine is called ([`best_match`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Best {
    One(usize),
    /// None takes the values.
    None,
    /// Several take them, and none is better, or the server may do more than the text tells.
    Several,
}

/// The type to which a value is cast, and before it that of a number ([`CallText::for_postgresql`]).
pub type Cast = Option<(Option<&'static str>, String)>;

/// A routine which fits a call by the number and the names of its parameters, with what [`CallText::aligned`] gives.
pub type Fitting<'r> = (&'r Routine, Vec<usize>);

/// Where what comes back of a call stands in the row which PostgreSQL gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    /// Of the one routine which is called: what [`CallText::columns_of`] gives.
    Columns(Vec<usize>, usize),
    /// Of one of several, where it is not known which one PostgreSQL chooses.
    Among(Vec<Candidate>),
}

/// One of several routines which PostgreSQL may choose for a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The names of what it gives back, the columns of its row, an empty one for a parameter without a name; none where they
    /// are not known.
    pub names: Vec<String>,
    /// The column of each value which comes back, or how it differs from the call ([`CallText::agrees`]).
    pub columns: Result<Vec<usize>, String>,
}

/// A parameter of a call as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub keyword: Option<String>,
    pub value: String,
    /// The way of a parameter which is one `?`; another one is only sent.
    pub way: Way,
}

/// What the text of a call for PostgreSQL has for a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    Value,
    /// NULL, for one which only comes back but has a place in the call.
    Null,
    /// Nothing, as a function is called without its OUT parameters.
    Nothing,
}

impl CallText {
    /// `{[? =] call name(...)}`, the escape sequence of ODBC for a call ("Procedure Call Escape Sequence", ODBC 3 reference),
    /// for the drivers of other servers than PostgreSQL.
    pub fn escape(&self) -> String {
        let sent: Vec<&str> = self.arguments.iter().map(|a| a.value.as_str()).collect();
        format!("{{{}call {}({})}}", if self.has_result { "? = " } else { "" }, self.name, sent.join(", "))
    }

    /// The call for PostgreSQL, whose driver psqlODBC makes a call of a function of the escape sequence, which a procedure is
    /// not (SQLSTATE 42809): `CALL name(...)` of a procedure and `SELECT * FROM name(...)` of a function ("CALL" and "Calling
    /// Functions", PostgreSQL documentation), with what `given` has for each parameter ([`Self::given`]). Both give what comes
    /// back as a row ([`Self::columns`]).
    /// `casts`: for each parameter the type to which it is cast, if any, and before it that of its value, where it is a number.
    pub fn for_postgresql(&self, is_procedure: bool, given: &[Given], casts: &[Option<(Option<&str>, String)>]) -> String {
        let sent: Vec<String> = self
            .arguments
            .iter()
            .enumerate()
            .filter(|(i, _)| given[*i] != Given::Nothing)
            .map(|(i, a)| {
                let sent = if given[i] == Given::Null { "NULL" } else { a.value.as_str() };
                let value = match casts.get(i).and_then(Option::as_ref) {
                    Some((Some(own), declared)) if given[i] != Given::Null => format!("CAST(CAST({sent} AS {own}) AS {declared})"),
                    Some((_, declared)) => format!("CAST({sent} AS {declared})"),
                    None => sent.to_string(),
                };
                match &a.keyword {
                    Some(k) => format!("{k} => {value}"),
                    None => value,
                }
            })
            .collect();
        format!("{} {}({})", if is_procedure { "CALL" } else { "SELECT * FROM" }, self.name, sent.join(", "))
    }

    /// What the text for PostgreSQL has for each parameter: its value where it is sent, NULL for one which only comes back; but
    /// a function has no place for its OUT parameters. `routine`: the one which is called, with what [`Self::aligned`] gives,
    /// as one with OUT in the call can be INOUT there, and the other way round. One which is OUT there gets NULL also with
    /// INOUT in the call: the procedure does not see the value ("CALL", PostgreSQL documentation), which need not be one of
    /// its type, such as the spaces of a PIC X for a NUMERIC.
    pub fn given(&self, is_procedure: bool, routine: Option<(&Routine, &[usize])>) -> Vec<Given> {
        self.arguments
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let is_out = routine.map_or(a.way == Way::Out, |(r, at)| r.parameters[at[i]].mode == 'o');
                if is_out && !is_procedure {
                    Given::Nothing
                } else if is_out || a.way == Way::Out {
                    Given::Null
                } else {
                    Given::Value
                }
            })
            .collect()
    }

    /// The column of each value which comes back, in the order of the `?`, in the row of `routine`, and how many columns that
    /// has: one for each INOUT and OUT parameter, in their order.
    pub fn columns_of(&self, routine: &Routine, at: &[usize]) -> (Vec<usize>, usize) {
        let back = |i: &usize| matches!(routine.parameters[*i].mode, 'o' | 'b' | 't');
        let columns = self.arguments.iter().zip(at).filter(|(a, _)| a.way != Way::In).map(|(_, &i)| (0..i).filter(back).count());
        let result = self.has_result.then_some(0);
        (result.into_iter().chain(columns).collect(), (0..routine.parameters.len()).filter(back).count())
    }

    /// The place of the `?` of each parameter which is one, among all of the call.
    pub fn markers(&self) -> Vec<Option<usize>> {
        let mut next = usize::from(self.has_result);
        self.arguments
            .iter()
            .map(|a| {
                let own = next;
                next += outside(&a.value).filter(|(_, c)| *c == '?').count();
                (a.value == "?").then_some(own)
            })
            .collect()
    }

    fn comes_back(&self) -> bool {
        self.arguments.iter().any(|a| a.way != Way::In)
    }

    /// The parameter of `routine` for each one of the call, by its place or its name, when the call can be one of it: those which
    /// are left out have defaults. A function may be called without its OUT parameters, as PostgreSQL has it ("Calling
    /// Functions"). `None` for another number or other names. VARIADIC takes one or more, by their places only, or none where it
    /// has a default ("Function Type Resolution").
    pub fn aligned(&self, routine: &Routine) -> Option<Vec<usize>> {
        self.aligned_with(routine, routine.is_procedure || self.comes_back())
    }

    /// As [`Self::aligned`]; `with_out`: the call has the OUT parameters too.
    fn aligned_with(&self, routine: &Routine, with_out: bool) -> Option<Vec<usize>> {
        if self.has_result && routine.is_procedure {
            return None;
        }
        let own: Vec<usize> = (0..routine.parameters.len()).filter(|&i| matches!(routine.parameters[i].mode, 'i' | 'b' | 'v') || with_out && routine.parameters[i].mode == 'o').collect();
        // The parameter VARIADIC is the last one which is sent ("CREATE FUNCTION"), and OUT ones may stand behind it.
        let variadic = own.iter().position(|&i| routine.parameters[i].mode == 'v');
        let more = (self.arguments.len() + 1).saturating_sub(own.len());
        let mut at = Vec::new();
        for (i, a) in self.arguments.iter().enumerate() {
            let found = match (&a.keyword, variadic) {
                (None, None) => own.get(i).copied(),
                (None, Some(v)) if i < v || more == 0 => own.get(i).copied(),
                (None, Some(v)) if i < v + more => own.get(v).copied(),
                (None, Some(_)) => own.get(i + 1 - more).copied(),
                (Some(_), Some(_)) => None,
                (Some(k), None) => own.iter().copied().find(|&i| routine.parameters[i].name == k.to_lowercase()),
            };
            at.push(found.filter(|i| routine.parameters[*i].mode == 'v' || !at.contains(i))?);
        }
        let mut left_out = own.iter().filter(|i| !at.contains(i));
        (left_out.clone().count() <= routine.defaults && left_out.all(|&i| routine.parameters[i].mode != 'o')).then_some(at)
    }

    /// What is known of the type of each parameter of the call, whose `?` have the values `params`.
    pub fn own(&self, params: &[Param]) -> Vec<Own> {
        self.arguments
            .iter()
            .zip(self.markers())
            .map(|(a, marker)| match marker {
                // It is sent as NULL.
                Some(_) if a.way == Way::Out => Own::Unknown,
                Some(m) => params.get(m).map_or(Own::Expression, Own::of_param),
                None => Own::of_written(&a.value),
            })
            .collect()
    }

    /// Which of several routines PostgreSQL chooses for a call whose parameters are `own`, by the rules of "Function Type
    /// Resolution" (10.3 of the PostgreSQL documentation), among procedures and functions alike; `None` where these do not
    /// tell it from what is known here, or give an error.
    ///
    /// A number is of the integer type which the pages have for its host variable ([`Whole`]), and `numeric` without one, as
    /// for PIC S9(9) COMP-3 (SQL/COBOL Data Type Mappings, uie1742952528511 of Visual COBOL 12.0). Where that does not tell the
    /// routine, all are `numeric`, as the driver sends them; and where no routine takes that, which PostgreSQL has as an error
    /// (42883), all without decimals are of the integer type for their digits.
    pub fn choice(&self, fitting: &[Fitting], own: &[Own]) -> Option<usize> {
        // A function has no place for its OUT parameters, so that a call with one has fewer values for it than for a procedure.
        let places = |(r, at): &Fitting| at.iter().map(|&i| r.is_procedure || r.parameters[i].mode != 'o').collect::<Vec<bool>>();
        let has_place = places(fitting.first()?);
        let is_open = |f: &Fitting| places(f) != has_place || f.1.iter().any(|&i| f.0.parameters[i].of_type.is_none() || f.0.parameters[i].accepts.is_none());
        if own.contains(&Own::Expression) || fitting.iter().any(is_open) {
            return None;
        }
        let placed: Vec<usize> = (0..self.arguments.len()).filter(|&a| has_place[a]).collect();
        let mut candidates: Vec<(usize, Vec<&Declared>)> = fitting.iter().enumerate().map(|(n, (r, at))| (n, placed.iter().map(|&a| &r.parameters[at[a]]).collect())).collect();
        // Of two with the same types that without VARIADIC is preferred in one schema; the search path and defaults are not
        // looked at.
        let is_variadic = |n: usize| fitting[n].0.parameters.iter().any(|p| p.mode == 'v');
        for n in 0..fitting.len() {
            for m in 0..n {
                let types = |n: usize| placed.iter().map(|&a| fitting[n].0.parameters[fitting[n].1[a]].of_type.as_deref()).collect::<Vec<_>>();
                if types(n) != types(m) {
                    continue;
                }
                if fitting[n].0.schema != fitting[m].0.schema || is_variadic(n) == is_variadic(m) {
                    return None;
                }
                let worse = if is_variadic(n) { n } else { m };
                candidates.retain(|(c, _)| *c != worse);
            }
        }
        #[derive(Clone, Copy, PartialEq)]
        enum Reading {
            Pages,
            Numeric,
            Integers,
        }
        for reading in [Reading::Pages, Reading::Numeric, Reading::Integers] {
            // A text and bytes with the type open, and with the type which the driver may send.
            let [open, typed] = [false, true].map(|is_typed| {
                let types: Vec<Option<&str>> = placed
                    .iter()
                    .map(|&a| match own[a] {
                        Own::Number { whole: Some(t), is_integer } if reading == Reading::Integers || reading == Reading::Pages && is_integer => Some(t),
                        Own::Number { .. } => Some("numeric"),
                        Own::Of(t) => Some(t),
                        Own::Sent(t) => is_typed.then_some(t),
                        Own::Unknown | Own::Expression => None,
                    })
                    .collect();
                best_match(candidates.clone(), &types)
            });
            match (open, typed) {
                (Best::One(a), Best::One(b)) if a == b => return Some(a),
                (Best::None, Best::None) => {}
                _ if reading == Reading::Pages => {}
                _ => return None,
            }
        }
        None
    }

    /// The routine of `fitting` which is called, where that is known here: the only one, or that of [`Self::choice`]. Where the
    /// types do not tell it, it is the only one without VARIADIC, unless a parameter is an expression, whose type may be that of
    /// another. `own`: as for [`Self::choice`], `None` before the values are known.
    pub fn chosen(&self, fitting: &[Fitting], own: Option<&[Own]>) -> Option<usize> {
        if fitting.len() == 1 {
            return Some(0);
        }
        if let Some(n) = own.and_then(|own| self.choice(fitting, own)) {
            return Some(n);
        }
        let plain: Vec<usize> = (0..fitting.len()).filter(|&n| fitting[n].0.parameters.iter().all(|p| p.mode != 'v')).collect();
        match plain[..] {
            [one] if own.is_none_or(|own| !own.contains(&Own::Expression)) => Some(one),
            _ => None,
        }
    }

    /// The routines of `routines`, procedures or functions, which can take the values that are `sent`, with the parameter for each
    /// of these: PostgreSQL looks for a function by them only, without its OUT parameters.
    fn takers<'r>(&self, routines: &'r [Routine], sent: &[bool], is_procedure: bool) -> Vec<Fitting<'r>> {
        let mut values = self.clone();
        values.arguments = self.arguments.iter().zip(sent).filter(|(_, sent)| **sent).map(|(a, _)| a.clone()).collect();
        routines.iter().filter(|r| r.is_procedure == is_procedure).filter_map(|r| values.aligned_with(r, is_procedure).map(|at| (r, at))).collect()
    }

    /// The casts of the values of the call for `chosen`, one of the `routines` of the name, and whether they make sure that
    /// PostgreSQL calls it. The host variable of a number is always cast. Beside other routines the other values are too, so
    /// that the types are those of `chosen` and it is the exact match (step 2 of "Function Type Resolution"); but only where the
    /// parameter takes the value by itself, or its type is open. Else a cast would run what PostgreSQL has as an error (42883),
    /// 4.5 as 5 or bytes as the text of their digits, and the type of an expression is not known here. It is not sure where a
    /// value is not cast, also for a pseudo-type, or where another routine has the same types: of one schema that with VARIADIC
    /// is not preferred, and of two schemas the search path decides.
    pub fn pinned(&self, routines: &[Routine], chosen: &Fitting, given: &[Given], own: Option<&[Own]>) -> (Vec<Cast>, bool) {
        let (routine, at) = chosen;
        let markers = self.markers();
        let is_only = routines.len() == 1;
        let casts: Vec<Cast> = (0..at.len())
            .map(|a| {
                let p = &routine.parameters[at[a]];
                let declared = p.of_type.clone()?;
                let own = own.map(|own| own[a]);
                let number = own.and_then(Own::number).filter(|_| given[a] == Given::Value && markers[a].is_some());
                let is_taken = match own {
                    Some(Own::Of(t) | Own::Sent(t)) => p.takes(t),
                    Some(Own::Unknown | Own::Number { .. }) => true,
                    Some(Own::Expression) => false,
                    // The question for the types of the parameters, before the values are known.
                    None => markers[a].is_some(),
                };
                (number.is_some() || !is_only && is_taken).then_some((number, declared))
            })
            .collect();
        let sent: Vec<bool> = given.iter().map(|g| *g != Given::Nothing).collect();
        let others: Vec<Fitting> = self.takers(routines, &sent, routine.is_procedure).into_iter().filter(|(r, _)| !std::ptr::eq(*r, *routine)).collect();
        let all_cast = casts.iter().zip(&sent).all(|(cast, sent)| cast.is_some() || !sent);
        let types: Vec<Option<&str>> = (0..at.len()).filter(|&a| sent[a]).map(|a| routine.parameters[at[a]].of_type.as_deref()).collect();
        let is_variadic = |r: &Routine| r.parameters.iter().any(|p| p.mode == 'v');
        let is_other = |(r, at): &Fitting| {
            let has_same = at.iter().map(|&i| r.parameters[i].of_type.as_deref()).eq(types.iter().copied());
            !has_same || r.schema == routine.schema && is_variadic(r) && !is_variadic(routine)
        };
        let is_sure = others.is_empty() || all_cast && others.iter().all(is_other);
        (casts, is_sure)
    }

    /// The routines of `routines` which PostgreSQL may choose for the call with what is `given`, where that is not known:
    /// those of `fitting`, and those which only take the values that are sent, whose row is not for the call.
    pub fn candidates(&self, routines: &[Routine], fitting: &[Fitting], given: &[Given], is_procedure: bool, is_cursor: bool) -> Vec<Candidate> {
        let sent: Vec<bool> = given.iter().map(|g| *g != Given::Nothing).collect();
        let fits = fitting.iter().filter(|(r, _)| r.is_procedure == is_procedure).map(|(r, at)| self.candidate(r, at, is_cursor));
        let others = self.takers(routines, &sent, is_procedure).into_iter().filter(|(r, _)| fitting.iter().all(|(f, _)| !std::ptr::eq(*f, *r)));
        let other = |(r, _): Fitting| Candidate {
            names: names_back(r),
            columns: Err(format!("what comes back of {}, as a routine of the name takes the values which are sent, but has other parameters than the call", self.name)),
        };
        fits.chain(others.map(other)).collect()
    }

    /// `routine` as one of several which PostgreSQL may choose.
    pub fn candidate(&self, routine: &Routine, at: &[usize], is_cursor: bool) -> Candidate {
        Candidate {
            names: names_back(routine),
            columns: self.agrees(routine, at, is_cursor).map(|()| self.columns_of(routine, at).0),
        }
    }

    /// The column of each value which comes back, as [`Self::columns`], where PostgreSQL chooses one of `candidates` and the row
    /// has to tell which: those whose names the columns have must all have the values in the same columns.
    pub fn columns_among(&self, candidates: &[Candidate], columns: &[String]) -> Result<Vec<usize>, String> {
        if candidates.is_empty() {
            return Err(format!("what comes back of {}, as none of the routines of the name takes the parameters of the call, but PostgreSQL found one, which is a defect of Cobaltite", self.name));
        }
        let has_names = |c: &&Candidate| c.names.is_empty() || c.names.len() == columns.len() && c.names.iter().zip(columns).all(|(n, column)| n.is_empty() || n == column);
        let found: Vec<Result<Vec<usize>, String>> = candidates.iter().filter(has_names).map(|c| if c.names.is_empty() && c.columns.is_ok() { self.columns(columns) } else { c.columns.clone() }).collect();
        match found.first() {
            Some(first) if found.iter().all(|f| f == first) || found.iter().all(Result::is_err) => first.clone(),
            _ => Err(format!(
                "what comes back of {}, as several routines of the name fit the call and the row with the columns {} does not tell which of them PostgreSQL chooses, whose parameters are not all IN, INOUT and OUT as in the call",
                self.name,
                columns.join(", ")
            )),
        }
    }

    /// Whether what comes back of `routine` is what the call has for it, where `at` is what [`Self::aligned`] gives: else a value
    /// would go into the host variable of another parameter, or none. An error is the difference. OUT for an INOUT parameter, as
    /// in the example of the page of CALL, and INOUT for an OUT one are none, as both come back. A function of which the call
    /// has nothing for what comes back gives it as its result set, and so does a procedure to a cursor (`is_cursor`) with an
    /// INOUT parameter which is only sent. The words are those of EXECSP too, whose OUT is that of CALL: both statements are
    /// told of together, with "which indicate the parameter type: IN, INPUT, INOUT, OUT, OUTPUT" (OpenESQL Stored Procedures,
    /// dbesql.htm of Net Express 5.1; BKDBDBESQL of Enterprise Developer 2.2 Update 2).
    pub fn agrees(&self, routine: &Routine, at: &[usize], is_cursor: bool) -> Result<(), String> {
        let back = routine.parameters.iter().filter(|p| matches!(p.mode, 'o' | 'b' | 't')).count();
        if self.has_result && back > 1 {
            return Err(format!("the host variable of the result of {}, which gives {back} values, so that it is not known which one it gets", self.name));
        }
        if !routine.is_procedure && !self.comes_back() {
            return Ok(());
        }
        for (a, &i) in self.arguments.iter().zip(at) {
            let p = &routine.parameters[i];
            let declared = match p.mode {
                'o' => Way::Out,
                'b' => Way::InOut,
                _ => Way::In,
            };
            let which = if p.name.is_empty() { (i + 1).to_string() } else { p.name.clone() };
            let is_result_set = is_cursor && declared == Way::InOut;
            if (a.way == Way::In) != (declared == Way::In) && !(a.way == Way::In && is_result_set) {
                let word = |w: Way| match w {
                    Way::In => "IN",
                    Way::InOut => "INOUT",
                    Way::Out => "OUT",
                };
                return Err(format!(
                    "the parameter {which} of {}, which is {} in the database and {} in the call, so that what comes back would not be for its host variable (CALL, iaq1742951816041 of Visual COBOL 12.0)",
                    self.name,
                    word(declared),
                    word(a.way)
                ));
            }
        }
        Ok(())
    }

    /// The column of each value which comes back, in the order of the `?`, in the row which PostgreSQL gives for the call, whose
    /// columns have the names `columns`: the INOUT and OUT parameters in the order in which the procedure declares them, which
    /// that of parameters by their names need not be, or the result. An error is why the values cannot be told apart.
    pub fn columns(&self, columns: &[String]) -> Result<Vec<usize>, String> {
        let back = self.arguments.iter().filter(|a| a.way != Way::In);
        let mut at: Vec<Option<usize>> = if self.has_result { vec![Some(0)] } else { Vec::new() };
        at.extend(back.enumerate().map(|(i, a)| match &a.keyword {
            None => Some(i),
            // A name without quotes is one of small letters.
            Some(k) => columns.iter().position(|c| *c == k.to_lowercase()),
        }));
        let found: Vec<usize> = at.iter().flatten().copied().collect();
        let is_each = found.len() == columns.len() && at.len() == columns.len() && (0..columns.len()).all(|i| found.contains(&i));
        if !is_each {
            return Err(format!("the row in which PostgreSQL gives what comes back of {} has the columns {}, which are not those of the {} host variables for it", self.name, columns.join(", "), at.len()));
        }
        Ok(found)
    }
}

/// The names of what `routine` gives back, the columns of its row: its parameters, or its result; none where they are not known.
fn names_back(routine: &Routine) -> Vec<String> {
    let names: Vec<String> = routine.parameters.iter().filter(|p| matches!(p.mode, 'o' | 'b' | 't')).map(|p| p.name.clone()).collect();
    if names.is_empty() {
        routine.column.iter().cloned().collect()
    } else {
        names
    }
}

/// The one of `candidates`, each with its parameters for the values, which is the best match for values of the types `own`, `None`
/// for `unknown` ("Function Type Resolution", 10.3 of the PostgreSQL documentation, steps 2 and 4).
fn best_match(mut candidates: Vec<(usize, Vec<&Declared>)>, own: &[Option<&str>]) -> Best {
    type One<'d> = (usize, Vec<&'d Declared>);
    fn keep_most(candidates: &mut Vec<One>, count: impl Fn(&One) -> usize) {
        let most = candidates.iter().map(&count).max().unwrap_or(0);
        candidates.retain(|c| count(c) == most);
    }
    let left = |candidates: &[One]| match candidates {
        [] => Best::None,
        [(n, _)] => Best::One(*n),
        _ => Best::Several,
    };
    let is_same = |p: &Declared, t: &str| p.of_type.as_deref() == Some(t);
    let takes = Declared::takes;
    // Step 2, the types themselves.
    if let Some((n, _)) = candidates.iter().find(|(_, ps)| ps.iter().zip(own).all(|(p, t)| t.is_some_and(|t| is_same(p, t)))) {
        return Best::One(*n);
    }
    // Step 4.a, those which take the values by implicit casts.
    candidates.retain(|(_, ps)| ps.iter().zip(own).all(|(p, t)| t.is_none_or(|t| takes(p, t))));
    if candidates.len() < 2 {
        return left(&candidates);
    }
    // Step 4.c, the most types which are the same, and 4.d, the most which are that or the preferred one of the category.
    keep_most(&mut candidates, |(_, ps)| ps.iter().zip(own).filter(|(p, t)| t.is_some_and(|t| is_same(p, t))).count());
    keep_most(&mut candidates, |(_, ps)| ps.iter().zip(own).filter(|(p, t)| t.is_some_and(|t| is_same(p, t) || p.is_preferred && p.category == category_of(t))).count());
    if candidates.len() < 2 || own.iter().all(Option::is_some) {
        return left(&candidates);
    }
    // Step 4.e, for `unknown` the category of strings if one takes it, else that which all take, and its preferred type.
    let mut chosen = Vec::new();
    for i in (0..own.len()).filter(|&i| own[i].is_none()) {
        let first = candidates[0].1[i].category;
        let category = match candidates.iter().any(|(_, ps)| ps[i].category == 'S') {
            true => 'S',
            false if candidates.iter().all(|(_, ps)| ps[i].category == first) => first,
            false => return Best::Several,
        };
        let has_preferred = candidates.iter().any(|(_, ps)| ps[i].category == category && ps[i].is_preferred);
        chosen.push((i, category, has_preferred));
    }
    let of_category: Vec<One> = candidates.iter().filter(|(_, ps)| chosen.iter().all(|&(i, category, has_preferred)| ps[i].category == category && (ps[i].is_preferred || !has_preferred))).cloned().collect();
    if !of_category.is_empty() {
        candidates = of_category;
    }
    if candidates.len() < 2 {
        return left(&candidates);
    }
    // Step 4.f, `unknown` as the one type of the others.
    let mut known = own.iter().flatten();
    if let Some(t) = known.next().filter(|t| known.all(|other| other == *t)) {
        candidates.retain(|(_, ps)| ps.iter().zip(own).all(|(p, own)| own.is_some() || takes(p, t)));
        if let [(n, _)] = candidates[..] {
            return Best::One(n);
        }
    }
    Best::Several
}

/// The call of a stored procedure for the driver, of the text of CALL (iaq1742951816041 of Visual COBOL 12.0) or EXECSP
/// (gmc1742952483983), without FOR and with `?` for each host variable: `[? =] CALL name [parameters]`,
/// `EXECSP [? =] name [parameters] [WITH RECOMPILE]`, where the parameters are "a comma separated list, optionally enclosed in
/// parentheses" (dbesql.htm of Net Express 5.1), and one is `[keyword =] ? [IN | INPUT | INOUT | OUT |
/// OUTPUT]` or a literal; WITH RECOMPILE "is ignored and has no effect". A keyword is `name => ?` for PostgreSQL ("Calling
/// Functions", 4.3 of the PostgreSQL documentation). An error is why it is refused.
pub fn call_of(text: &str, server: crate::Server) -> Result<CallText, String> {
    read_call(text, server, false)
}

/// The same for a call in dynamic SQL, what is between its braces ([`dynamic_call`]). That is "ODBC cannonical stored procedure syntax"
/// (cdz1742952471651 of Visual COBOL 12.0), which has the parameters in parentheses.
pub fn call_of_dynamic(text: &str, server: crate::Server) -> Result<CallText, String> {
    read_call(text, server, true)
}

/// What follows the closing parenthesis of the first parenthesis group of `list`, if it closes.
fn after_parenthesis(list: &str) -> Option<&str> {
    let mut depth = 0usize;
    let close = outside(list).find_map(|(i, c)| {
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 { return Some(i); }
            }
            _ => {}
        }
        None
    });
    close.map(|i| list[i + 1..].trim_start())
}

/// Whether `after` continues an expression: a comma, an arithmetic operator of SQL.kg, or `CONCAT`.
fn continues_expression(after: &str) -> bool {
    let is_concat = after.get(..6).is_some_and(|w| w.eq_ignore_ascii_case("CONCAT")) && !after[6..].starts_with(|c: char| c.is_alphanumeric() || c == '_');
    after.starts_with(',') || after.starts_with(['+', '-', '*', '/']) || after.starts_with("||") || is_concat
}

fn read_call(text: &str, server: crate::Server, is_dynamic: bool) -> Result<CallText, String> {
    // The first `=` is that of the result, which only a `?` can be before.
    fn after_result(t: &str) -> Option<&str> {
        t.strip_prefix('?').and_then(|r| r.trim_start().strip_prefix('=')).map(str::trim_start)
    }
    fn after_word<'t>(t: &'t str, word: &str) -> Option<&'t str> {
        let rest = t.get(word.len()..)?;
        (t[..word.len()].eq_ignore_ascii_case(word) && !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')).then(|| rest.trim_start())
    }
    let mut t = text.trim();
    let mut has_result = false;
    if let Some(rest) = after_result(t) {
        (t, has_result) = (rest, true);
    }
    let (name, arguments) = if let Some(rest) = after_word(t, "CALL") {
        let (name, list) = after_name(rest);
        // Parentheses right behind the name are those of the parameters, or one expression of a list (`(?)` and `(1 + 2) * 3`).
        if list.starts_with('(') && enclosed(list).is_none() && !continues_expression(after_parenthesis(list).unwrap_or("")) {
            return Err("CALL with something after its parameters (iaq1742951816041 of Visual COBOL 12.0)".into());
        }
        if is_dynamic && !list.is_empty() && enclosed(list).is_none() {
            return Err("parameters without parentheses, which the syntax of ODBC for a call in braces has (cdz1742952471651 of Visual COBOL 12.0)".into());
        }
        if after_word(list, "WITH").is_some() {
            return Err("CALL with something after its parameters (iaq1742951816041 of Visual COBOL 12.0)".into());
        }
        (name, parameters(list))
    } else if let Some(mut rest) = after_word(t, "EXECSP") {
        if let Some(r) = after_result(rest) {
            (rest, has_result) = (r, true);
        }
        let (name, mut inside) = after_name(rest);
        let upper = inside.to_ascii_uppercase();
        if let Some(before) = upper.strip_suffix("RECOMPILE").map(str::trim_end).and_then(|b| b.strip_suffix("WITH")) {
            if before.is_empty() || before.ends_with(|c: char| c.is_whitespace() || c == ')') {
                inside = inside[..before.len()].trim_end();
            }
        }
        if inside.starts_with('(') && enclosed(inside).is_none() && !continues_expression(after_parenthesis(inside).unwrap_or("")) {
            return Err("EXECSP with something after its parameters (gmc1742952483983 of Visual COBOL 12.0)".into());
        }
        (name, parameters(inside))
    } else {
        return Err("a block of statements, which is no call of a stored procedure".into());
    };
    if name.is_empty() || name.contains('?') {
        return Err("a stored procedure whose name is not written, as its page has only stored_procedure_name (iaq1742951816041 of Visual COBOL 12.0)".into());
    }
    let mut ways = if has_result { vec![Way::Out] } else { Vec::new() };
    let mut sent = Vec::new();
    for a in arguments {
        let a = a.trim();
        // `keyword =`, a name before a `=`.
        let keyword = a.split_once('=').map(|(k, v)| (k.trim(), v.trim())).filter(|(k, _)| k.starts_with(|c: char| c.is_alphabetic() || matches!(c, '_' | '@')) && k.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '@' | '$' | '#')));
        let (keyword, value) = keyword.map_or((None, a), |(k, v)| (Some(k), v));
        let (value, way) = match value.rsplit_once(char::is_whitespace).map(|(v, w)| (v.trim_end(), w.to_ascii_uppercase())) {
            Some((v, w)) if w == "IN" || w == "INPUT" => (v, Some(Way::In)),
            Some((v, w)) if w == "INOUT" => (v, Some(Way::InOut)),
            Some((v, w)) if w == "OUT" || w == "OUTPUT" => (v, Some(Way::Out)),
            _ => (value, None),
        };
        match (value, way) {
            ("", _) => return Err("a parameter which is left out (iaq1742951816041 of Visual COBOL 12.0)".into()),
            ("?", way) => ways.push(way.unwrap_or(Way::In)),
            // Its value can be a password.
            (_, Some(_)) if value.contains(['\'', '"']) => return Err("a literal with a direction, as only a host variable has one (iaq1742951816041 of Visual COBOL 12.0)".into()),
            (_, Some(_)) => return Err(format!("the parameter {value} with a direction, as only a host variable has one (iaq1742951816041 of Visual COBOL 12.0)")),
            _ if value.strip_prefix('?').is_some_and(|w| w.trim().eq_ignore_ascii_case("CURSOR")) => {
                return Err("a parameter with CURSOR, a result set of Oracle as a parameter (cdz1742952471651, iaq1742951816041 of Visual COBOL 12.0)".into());
            }
            _ if after_word(value, "DECLARE").is_some() => return Err("a DECLARE CURSOR as a parameter, which is \"only with Oracle 8 or later\" (iaq1742951816041 of Visual COBOL 12.0)".into()),
            _ => ways.extend(outside(value).filter(|(_, c)| *c == '?').map(|_| Way::In)),
        }
        if let Some(k) = keyword.filter(|_| server != crate::Server::PostgreSql) {
            return Err(format!("the parameter {k} by its name, which is only checked with kind = \"postgresql\" yet (keyword parameters are for where \"the server supports\" them, iaq1742951816041 of Visual COBOL 12.0)"));
        }
        let way = if value == "?" { *ways.last().expect("it was put there") } else { Way::In };
        sent.push(Argument { keyword: keyword.map(str::to_string), value: value.to_string(), way });
    }
    let call = CallText { name: name.to_string(), has_result, arguments: sent, ways };
    // A function of PostgreSQL gives its OUT parameters as its result ("Calling Functions"), and a procedure has no result.
    if server == crate::Server::PostgreSql && has_result && call.comes_back() {
        return Err("the result of a call with a parameter which comes back too, which no function of PostgreSQL has both".into());
    }
    Ok(call)
}

/// A call of a stored procedure in a text of dynamic SQL ([`dynamic_call`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DynamicCall<'t> {
    /// `{[? =] CALL name [(parameter, ...)]}`: what is between the braces, for [`call_of`].
    Enclosed(&'t str),
    /// A CALL without the braces, or with something outside of them.
    NotEnclosed,
}

/// The call of a stored procedure which a text of dynamic SQL is; `None` for another statement: "The whole call statement must be
/// enclosed in braces to conform to ODBC cannonical stored procedure syntax (the Open ESQL precompiler does this for you in
/// static SQL)" (CALL Statements, cdz1742952471651 of Visual COBOL 12.0). EXECSP is not of that syntax.
pub fn dynamic_call(text: &str) -> Option<DynamicCall<'_>> {
    let w = crate::words(text);
    let is_enclosed = w.first().is_some_and(|x| x == "{");
    let inside: Vec<&str> = w[usize::from(is_enclosed)..].iter().map(String::as_str).take(3).collect();
    if !matches!(inside[..], ["CALL", ..] | ["?", "=", "CALL"]) {
        return None;
    }
    Some(text.trim().strip_prefix('{').and_then(|t| t.strip_suffix('}')).map_or(DynamicCall::NotEnclosed, |t| DynamicCall::Enclosed(t.trim())))
}

/// The way of each parameter marker of a call of a stored procedure in dynamic SQL ([`dynamic_call`]): the result before `=`, and OUT,
/// OUTPUT or INOUT behind them (cdz1742952471651 of Visual COBOL 12.0). For the answers of a description, which take each call as it
/// is written; [`call_of`] is for a server. Java: `CobolSql.markerWays`.
pub fn marker_ways(text: &str) -> Vec<HostWay> {
    let w = crate::words(text);
    let way = |i: usize| match w.get(i + 1).map(String::as_str) {
        Some("=") => HostWay::Result,
        Some("OUT" | "OUTPUT") => HostWay::Out,
        Some("INOUT") => HostWay::InOut,
        _ => HostWay::In,
    };
    (0..w.len()).filter(|&i| w[i] == "?").map(way).collect()
}

/// The word behind a parameter marker of a call in dynamic SQL which is none of the ways of a parameter, or a second one: "use of the
/// IN, INPUT, OUT, OUTPUT, INOUT and CURSOR keyword following parameter markers is the same as ... in static SQL" (cdz1742952471651 of
/// Visual COBOL 12.0). Only of a marker which is a parameter: `CAST(? AS INTEGER)` is an expression. Java: `CobolSql.unreadWay`.
pub fn unread_way(text: &str) -> Option<String> {
    let w = crate::words(text);
    let is_word = |i: usize| w.get(i).is_some_and(|x| x.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '"' | '\'')));
    let mut depth = 0;
    for i in 0..w.len() {
        match w[i].as_str() {
            "(" => depth += 1,
            ")" => depth -= 1,
            // Behind `K =` and `K =>` too.
            "?" if depth == 1 && (matches!(w[i - 1].as_str(), "(" | "," | "=") || i > 1 && w[i - 2] == "=" && w[i - 1] == ">") && is_word(i + 1) => {
                let is_way = matches!(w[i + 1].as_str(), "IN" | "INPUT" | "INOUT" | "OUT" | "OUTPUT" | "CURSOR");
                match is_way {
                    false => return Some(w[i + 1].clone()),
                    true if is_word(i + 2) => return Some(w[i + 2].clone()),
                    true => {}
                }
            }
            _ => {}
        }
    }
    None
}

/// The characters of a text which are in no literal and no name in quotes, with their places.
fn outside(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quote = None;
    text.char_indices().filter(move |(_, c)| match quote {
        Some(q) => {
            if *c == q {
                quote = None;
            }
            false
        }
        None if matches!(c, '\'' | '"') => {
            quote = Some(*c);
            false
        }
        None => true,
    })
}

/// The name of a stored procedure at the start of a text, and what follows it, without the spaces between them: the name ends at a
/// parenthesis or a space, but not in quotation marks or brackets, as `[MY PROC]` of SQL Server, nor beside the period of `S . P`.
fn after_name(text: &str) -> (&str, &str) {
    let text = text.trim();
    let mut in_brackets = false;
    let end = outside(text).find(|&(i, c)| {
        in_brackets = c == '[' || in_brackets && c != ']';
        let is_beside_period = || text[..i].trim_end().ends_with('.') || text[i..].trim_start().starts_with('.');
        !in_brackets && (c == '(' || c.is_whitespace() && !is_beside_period())
    });
    let end = end.map_or(text.len(), |(i, _)| i);
    (&text[..end], text[end..].trim_start())
}

/// What is in the parentheses which the whole of a text is in.
fn enclosed(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    let close = outside(text).find(|(_, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        depth == 0
    });
    close.filter(|(i, c)| text.starts_with('(') && *c == ')' && i + 1 == text.len()).map(|(i, _)| &text[1..i])
}

/// The parameters of a list with or without its parentheses.
fn parameters(list: &str) -> Vec<&str> {
    let list = enclosed(list).unwrap_or(list);
    if list.trim().is_empty() { Vec::new() } else { at_commas(list) }
}

/// The parts of a text between its commas, but not those in literals and parentheses.
fn at_commas(text: &str) -> Vec<&str> {
    let (mut out, mut start, mut depth) = (Vec::new(), 0, 0usize);
    for (i, c) in outside(text) {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

/// What a column of a row is, by its SQL type (SQLDescribeCol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    /// SQL_DECIMAL, SQL_NUMERIC and the integers.
    Number,
    /// SQL_FLOAT, SQL_REAL and SQL_DOUBLE: as SQL_C_DOUBLE for COMP-1 and COMP-2, so that they get the
    /// value as it is (uie1742952528511 of Visual COBOL 12.0), and as the text of the driver for the
    /// others ([`Odbc::as_doubles`]).
    Float,
    /// The characters, and every type which is not another one here.
    Text,
    /// SQL_TYPE_DATE, SQL_TYPE_TIME and SQL_TYPE_TIMESTAMP, which OpenESQL puts into a PIC X
    /// host variable as DATE, TIME and TSTAMPSEP have it (GUID-E8BBD698).
    Date,
    Time,
    Timestamp,
    /// SQL_BINARY, SQL_VARBINARY and SQL_LONGVARBINARY.
    Binary,
}

impl ColumnKind {
    /// The kind of an SQL type of ODBC, as SQLDescribeCol gives it.
    pub fn of_sql_type(t: i16) -> ColumnKind {
        match t {
            // SQL_NUMERIC, SQL_DECIMAL, SQL_INTEGER, SQL_SMALLINT, SQL_BIGINT, SQL_TINYINT, SQL_BIT.
            2 | 3 | 4 | 5 | -5 | -6 | -7 => ColumnKind::Number,
            // SQL_FLOAT, SQL_REAL, SQL_DOUBLE.
            6 | 7 | 8 => ColumnKind::Float,
            // SQL_TYPE_DATE, SQL_TYPE_TIME, SQL_TYPE_TIMESTAMP, and SQL_DATE, SQL_TIME,
            // SQL_TIMESTAMP of ODBC 2.
            91 | 9 => ColumnKind::Date,
            92 | 10 => ColumnKind::Time,
            93 | 11 => ColumnKind::Timestamp,
            -2 | -3 | -4 => ColumnKind::Binary,
            _ => ColumnKind::Text,
        }
    }
}

/// A column of a row: its text as SQL_C_CHAR gives it, `None` for NULL; of a binary column the bytes
/// which SQL_C_BINARY gives, as two hexadecimal digits each; of a floating point column which
/// [`Odbc::as_doubles`] asks for, the double which SQL_C_DOUBLE gives, as the shortest digits which give
/// it again, with an exponent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub value: Option<String>,
    pub kind: ColumnKind,
}

/// What the statements of a connection without autocommit changed since its last COMMIT or ROLLBACK
/// ([`Odbc::changes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Changes {
    /// Statements ran which may have changed rows without saying so, a query or an UPDATE or DELETE
    /// of no row, and the server cannot be asked whether they did.
    Maybe,
    /// The server says that the transaction wrote or locked rows, and the statements did not say
    /// that they changed any: PostgreSQL gives a transaction its id when it first writes, and also
    /// when SELECT ... FOR UPDATE locks a row, and cannot be asked which of the two it was.
    WroteOrLocked,
    /// Rows or definitions were changed: the statements said so.
    Surely,
}

/// How long the driver waits, which SET OPTION sets (zao1742952516965 of Visual COBOL 12.0), in seconds, 0 for no limit;
/// `None` where the program set none, and the driver has its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Waits {
    /// LOGINTIME, for CONNECT; without it 10, "The default is 10 seconds".
    pub login: Option<u32>,
    /// QUERYTIME, for the statements.
    pub query: Option<u32>,
}

/// The driver manager, with the connections of the program: each by its name, the one of the
/// last CONNECT the current one, at which the statements are executed.
pub trait Odbc {
    /// How long a CONNECT and a statement after this wait: SQL_ATTR_LOGIN_TIMEOUT and SQL_ATTR_QUERY_TIMEOUT. A driver
    /// which does not take one which the program set is an error of the environment at the statement which needs it.
    fn wait(&mut self, waits: Waits);
    /// SQLDriverConnect without a prompt, to `connection`, a connection string; the connection is
    /// named `name` and is the current one. What the driver gives back as the connection string
    /// (`RETURNING`). `autocommit`: SQL_AUTOCOMMIT_ON, else OFF.
    fn connect(&mut self, name: &str, connection: &str, autocommit: bool) -> Odbced<(String, Called)>;
    /// Whether there is a connection of this name.
    fn has(&self, name: &str) -> bool;
    /// The names of the connections.
    fn names(&self) -> Vec<String>;
    /// The name of the current connection, if there is one.
    fn current(&self) -> Option<String>;
    /// Disconnects the connection of this name, with its cursors. What it has not committed is rolled
    /// back first, as a driver may refuse to disconnect with a transaction open (SQLSTATE 25000 of
    /// SQLDisconnect in the ODBC 3 reference): the caller decides before, by [`Odbc::changes`],
    /// whether that may be done (the point USQ058).
    fn disconnect(&mut self, name: &str) -> Odbced<Called>;
    /// A statement which is not a query, with a `?` for each parameter.
    fn execute(&mut self, text: &str, params: &[Param]) -> Odbced<Called>;
    /// Opens a cursor for a query, at the current connection.
    fn open(&mut self, cursor: &str, text: &str, params: &[Param]) -> Odbced<Called>;
    /// A call of a stored procedure, as [`call_of`] makes it, with the parameter of each `?`: `receiving` has what gets
    /// the value of each one which comes back, and whether it is sent too. Its result sets are read past, as a driver may give
    /// the values of the parameters only after them ("SQLMoreResults", ODBC 3 reference). An error is one of the call: what
    /// cannot be given after the procedure ran is in [`Gave`].
    fn call(&mut self, call: &CallText, params: &[Param], receiving: &[Option<(Receiving, bool)>]) -> Odbced<Gave>;
    /// Opens a cursor for a call of a stored procedure, with what gets the values of the parameters as in [`Odbc::call`];
    /// [`Odbc::close_call`] gives them. The cursor is on its first result with columns.
    fn open_call(&mut self, cursor: &str, call: &CallText, params: &[Param], receiving: &[Option<(Receiving, bool)>]) -> Odbced<Called>;
    /// Reads past the rest of the result sets of a cursor which [`Odbc::open_call`] opened, gives the values of the
    /// parameters which come back, and closes it.
    fn close_call(&mut self, cursor: &str) -> Odbced<Gave>;
    /// SQLMoreResults of an open cursor: its next result set, or [`Called::no_data`] when there is none. A result without
    /// columns, the count of rows of another statement, is no result set and is passed over.
    fn next_results(&mut self, cursor: &str) -> Odbced<Called>;
    /// The next row of an open cursor, `None` after the last.
    fn fetch(&mut self, cursor: &str) -> Odbced<(Option<Vec<Column>>, Called)>;
    /// The floating point columns (by their index from 0) which the fetches of an open cursor after
    /// this give as SQL_C_DOUBLE; the others come as text.
    fn as_doubles(&mut self, cursor: &str, columns: &[usize]);
    /// Whether a cursor is open: not after CONNECT RESET or DISCONNECT of its connection.
    fn is_open(&self, cursor: &str) -> bool;
    /// Closes a cursor; nothing if it is not open.
    fn close(&mut self, cursor: &str);
    /// Whether the connection of this name commits each statement (SQL_AUTOCOMMIT_ON).
    fn autocommits(&self, name: &str) -> bool;
    /// SQLEndTran of the current connection: COMMIT, or ROLLBACK.
    fn end(&mut self, commit: bool) -> Odbced<Called>;
    /// Marks the current connection as one where rows or definitions were changed: an INSERT, UPDATE
    /// or DELETE which changed rows, or a definition. Nothing for a connection in autocommit mode.
    fn changed(&mut self);
    /// Marks the current connection as one where the server committed what was open by itself: a
    /// definition with MySQL, which commits before and after it ("Statements That Cause an
    /// Implicit Commit", 15.3.3 of the MySQL 8.4 Reference Manual).
    fn committed(&mut self);
    /// What the statements of the connection of this name may have changed which no COMMIT or
    /// ROLLBACK ended, `None` for nothing: what the server says when it can be asked (PostgreSQL),
    /// else what the statements said. Each statement which ran without autocommit since the last
    /// COMMIT or ROLLBACK may have changed something, as a query can call a function which writes
    /// and an UPDATE or DELETE of no row can fire a trigger.
    fn changes(&self, name: &str) -> Option<Changes>;
    /// SQLPrepare of `text` at the current connection, kept as `name` until it is prepared again or
    /// its connection is disconnected; a statement prepared as `name` before is freed first, also
    /// when this one fails. What it gives and the number of the columns of its result set
    /// (SQLNumResultCols), 0 for a statement which gives none.
    fn prepare(&mut self, name: &str, text: &str) -> Odbced<(Called, usize)>;
    /// The number of the columns of the result set of the statement prepared as `name`, and the
    /// connection where it was prepared; `None` when there is none: not after CONNECT RESET or DISCONNECT
    /// of its connection.
    fn prepared(&self, name: &str) -> Option<(usize, String)>;
    /// Frees the statement prepared as `name`, if there is one.
    fn unprepare(&mut self, name: &str);
    /// Executes a call without parameter markers, of which nothing is given back, whatever its procedure gives (EXECUTE
    /// IMMEDIATE, ezh1742952515167 of Visual COBOL 12.0). The row in which PostgreSQL gives the parameters of a procedure or the
    /// result of a function is no result set; that of a function which returns a set is one.
    fn call_discarding(&mut self, call: &CallText) -> Odbced<Gave>;
    /// Keeps a call of a stored procedure as the prepared statement `name` of the current connection, without a word to the
    /// driver: the text for the server is made of its parameters and their values when it is executed ([`Odbc::call`]).
    fn prepare_call(&mut self, name: &str) -> Odbced<()>;
    /// SQLExecute of the statement prepared as `name`, with a `?` for each parameter: as
    /// [`Odbc::execute`], and whether a result set gave a row, which is discarded with the rest.
    fn execute_prepared(&mut self, name: &str, params: &[Param]) -> Odbced<(Called, bool)>;
    /// As [`Odbc::open`], for a cursor opened as `how` asks: the attributes are set before the query
    /// runs, and a driver which does not take one, or takes it with another value (01S02), is refused
    /// before the query runs.
    fn open_as(&mut self, cursor: &str, text: &str, params: &[Param], how: &Opening) -> Odbced<Called>;
    /// The row of an open cursor which SQLFetchScroll gives for `orientation`, `None` when there is
    /// none there.
    fn fetch_scroll(&mut self, cursor: &str, orientation: Orientation) -> Odbced<(Option<Vec<Column>>, Called)>;
    /// Makes the connection of this name the current one; `false` when there is none.
    fn set_current(&mut self, name: &str) -> bool;
    /// The columns of the result set of the statement prepared as `name`, as SQLDescribeCol gives
    /// them, for DESCRIBE and PREPARE INTO.
    fn described(&self, name: &str) -> Odbced<Vec<Described>>;
    /// The columns of the result set which an open cursor is on, as SQLDescribeCol gives them, for DESCRIBE CURSOR. The cursor is not
    /// moved, and no text goes to the server.
    fn described_cursor(&self, cursor: &str) -> Odbced<CursorColumns>;
    /// The parameters of the statement prepared as `name`, as SQLNumParams and SQLDescribeParam
    /// give them, without names, for DESCRIBE BIND VARIABLES FOR.
    fn described_params(&self, name: &str) -> Odbced<Vec<Described>>;
    /// The parameters of `text`, a statement with a `?` for each, as [`Odbc::described_params`]: it is prepared at the
    /// connection of the name `at`, the current one without it, for this only, and not executed.
    fn described_params_of(&self, text: &str, at: Option<&str>) -> Odbced<Vec<Described>>;
    /// As [`Odbc::described_params_of`], of a call at the current connection. With PostgreSQL one which only comes back is not
    /// asked for: its SQL type is SQL_UNKNOWN_TYPE.
    fn described_params_of_call(&self, call: &CallText) -> Odbced<Vec<Described>>;
    /// The scroll options other than FORWARD which the driver of the current connection supports
    /// (SQL_SCROLL_OPTIONS of SQLGetInfo), in the order KEYSET, DYNAMIC, STATIC.
    fn scroll_options(&self) -> Odbced<Vec<Scrolling>>;
    /// The optimistic concurrencies which the driver of the current connection supports for a cursor
    /// which scrolls as `scrolling` says, or only goes forward (SQL_..._CURSOR_ATTRIBUTES2 of
    /// SQLGetInfo), in the order OPTCC, OPTCCVAL.
    fn optimistic(&self, scrolling: Option<Scrolling>) -> Odbced<Vec<Concurrent>>;
    /// The connection where the cursor is open, and the cursor name of ODBC which it was given.
    fn cursor_of(&self, cursor: &str) -> Option<(String, Option<String>)>;
}

/// How a cursor is opened: the attributes which the driver is asked for before its query runs
/// (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0; BEHAVIOR, HRDBRHSQLO08), and the cursor
/// name of ODBC, which OpenESQL makes that of the COBOL cursor (UPDATE (Positioned),
/// bmh1742952517431).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opening {
    pub scrolling: Option<Scrolling>,
    pub concurrency: Option<Concurrent>,
    /// SQL_ATTR_CURSOR_SENSITIVITY: SQL_SENSITIVE for `true`, SQL_INSENSITIVE for `false`.
    pub sensitive: Option<bool>,
    pub name: Option<String>,
}

/// A cursor type of ODBC which scrolls: KEYSET, DYNAMIC and STATIC are those of DECLARE CURSOR and
/// of RO_CURSOR and UPD_CURSOR, "standard ODBC types" (vrs1742952484075 of Visual COBOL 12.0,
/// BKDBDBESQL08F004, BKDBDBESQL08F006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scrolling {
    Keyset,
    Dynamic,
    Static,
}

impl Scrolling {
    pub fn name(self) -> &'static str {
        match self {
            Scrolling::Keyset => "KEYSET",
            Scrolling::Dynamic => "DYNAMIC",
            Scrolling::Static => "STATIC",
        }
    }
}

/// A concurrency of ODBC which a cursor is asked for: LOCK is SQL_CONCUR_LOCK, OPTCC
/// SQL_CONCUR_ROWVER and OPTCCVAL SQL_CONCUR_VALUES, "standard ODBC types" (BKDBDBESQL08F005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Concurrent {
    Lock,
    OptCc,
    OptCcVal,
}

impl Concurrent {
    pub fn name(self) -> &'static str {
        match self {
            Concurrent::Lock => "LOCK",
            Concurrent::OptCc => "OPTCC",
            Concurrent::OptCcVal => "OPTCCVAL",
        }
    }
}

/// What an error of the driver manager said, for a message.
pub fn why(e: &OdbcError) -> String {
    match e {
        OdbcError::Refused(why) | OdbcError::Environment(why) => why.clone(),
        OdbcError::Driver(d) => d.first().map_or("without a diagnostic record".to_string(), |d| format!("SQLSTATE {}, {}", d.state, d.message)),
    }
}

/// Where FETCH goes: NEXT, PRIOR, FIRST and LAST of the page of FETCH (wyi1742952484157 of Visual
/// COBOL 12.0), as the orientations of SQLFetchScroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Next,
    Prior,
    First,
    Last,
}

/// The name of the connection which SET CONNECTION names, upper case as CONNECT keeps it: `DEFAULT`
/// for the one which CONNECT made without a name, or the name, written or in a host variable (SET
/// CONNECTION, yfj1742952516683 of Visual COBOL 12.0). An error is why it is refused.
pub fn set_connection(text: &str, host: HostText<'_>) -> Result<String, String> {
    let t = tokens(text);
    match t.get(2) {
        Some(token) if t.len() == 3 => Ok(value(token, host)?.trim().to_uppercase()),
        // The grammar takes only these (yfj1742952516683), so another is a defect.
        _ => Err("SET CONNECTION without one name, DEFAULT or host variable came to run time, which the grammar does not take: a defect of Cobaltite".into()),
    }
}

/// Which connections DISCONNECT ends: "name", ALL, CURRENT or DEFAULT, and the current one without any of them (DISCONNECT,
/// iij1742952484981 of Enterprise Developer 12.0). A literal or a host variable is a name, whatever it holds. An error is why
/// it is refused.
pub fn disconnect_form(text: &str, host: HostText<'_>) -> Result<Reset, String> {
    let t = tokens(text);
    // Behind the name of a host variable there can only be its indicator variable, by which it is NULL.
    if let Some(variable) = t.get(1).and_then(|token| token.strip_prefix(':')) {
        let name = if variable.is_empty() { t.get(2).map_or("", String::as_str) } else { variable };
        return Ok(Reset::Named(host(name.split(':').next().unwrap_or_default())?.trim().to_uppercase()));
    }
    match &t[..] {
        [_] => Ok(Reset::Current),
        [_, token] => match token.to_uppercase().as_str() {
            "CURRENT" => Ok(Reset::Current),
            "ALL" => Ok(Reset::All),
            "DEFAULT" => Ok(Reset::Default),
            _ => Ok(Reset::Named(value(token, host)?.trim().to_uppercase())),
        },
        _ => Err("DISCONNECT with more than one word behind it, as the page has only a name, ALL, CURRENT or DEFAULT (iij1742952484981)".into()),
    }
}

/// A column of the result set of a prepared statement, as SQLDescribeCol gives it: its name, SQL
/// type, size, decimal digits, and whether it can be NULL (`None`: SQL_NULLABLE_UNKNOWN).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Described {
    pub name: String,
    pub sql_type: i16,
    pub size: u64,
    pub digits: i16,
    pub nullable: Option<bool>,
}

/// What [`Odbc::described_cursor`] gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CursorColumns {
    /// The cursor has no result set: a call which gives none, or after the last GET NEXT RESULT SET.
    NoResultSet,
    /// PostgreSQL gives the OUT parameters of its call as the row.
    RowOfCall,
    Columns(Vec<(Described, Precision)>),
}

/// Whether the precision and the scale which SQLDescribeCol gives for a column are declared ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Precision {
    /// They are, or it is no NUMERIC of PostgreSQL.
    Declared,
    /// None is declared: they are the default of the driver, or of the rows read so far.
    None,
    /// The driver does not tell.
    NotKnown,
}

/// Whether a NUMERIC (SQL type 2 or 3) of PostgreSQL has a declared precision. `now`: its size as SQLDescribeCol gives it; `first`:
/// the one which it gave first with `UnknownSizes` 1 (`Driver::first_sizes`), if it did; `unknown_sizes`: that of the connection, if
/// it is known; `parses`: the driver may have described the columns itself before, by its catalog, where one without a precision has
/// its default, 28 (`getNumericColumnSizeX` of psqlODBC).
pub fn numeric_precision(server: crate::Server, sql_type: i16, now: u64, first: Option<u64>, unknown_sizes: Option<i32>, parses: bool) -> Precision {
    const DEFAULT: u64 = 28;
    if server != crate::Server::PostgreSql || !matches!(sql_type, 2 | 3) {
        return Precision::Declared;
    }
    match first {
        Some(0) => Precision::None,
        Some(DEFAULT) if parses => Precision::NotKnown,
        Some(_) => Precision::Declared,
        None if unknown_sizes != Some(0) || now == 0 || now >= DEFAULT => Precision::NotKnown,
        None => Precision::Declared,
    }
}

/// Whether a parameter of this SQL type is a binary one: SQL_BINARY, SQL_VARBINARY and SQL_LONGVARBINARY; `None` for a type
/// which is none of ODBC, or SQL_UNKNOWN_TYPE.
pub fn is_binary_type(t: i16) -> Option<bool> {
    match t {
        -4..=-2 => Some(true),
        // SQL_CHAR to SQL_VARCHAR and the dates of ODBC 2; SQL_LONGVARCHAR; SQL_BIGINT, SQL_TINYINT, SQL_BIT; SQL_WCHAR,
        // SQL_WVARCHAR, SQL_WLONGVARCHAR; SQL_GUID; the dates and the intervals of ODBC 3.
        1..=12 | -1 | -11..=-5 | 91..=93 | 101..=113 => Some(false),
        _ => None,
    }
}

/// Whether a parameter of this SQL type is a date, a time or a timestamp: SQL_TYPE_DATE, SQL_TYPE_TIME and SQL_TYPE_TIMESTAMP of ODBC
/// 3, and SQL_DATE, SQL_TIME and SQL_TIMESTAMP of ODBC 2; `None` as [`is_binary_type`].
pub fn is_datetime_type(t: i16) -> Option<bool> {
    is_binary_type(t).map(|_| matches!(t, 9..=11 | 91..=93))
}

/// What DESCRIBE puts into the SQLVAR of a column: SQLTYPE, SQLLEN, and for a DECIMAL column the
/// precision and the scale, which go into the first and the second byte of SQLLEN (SQLDA データ構造体,
/// HRDBRHESQL18 of Visual COBOL 11.0). `open`: what of them the pages leave open, the point USQ074.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sqlvar {
    pub sqltype: i32,
    pub sqllen: i32,
    pub precision_scale: Option<(u8, u8)>,
    pub open: Vec<String>,
}

/// The SQLVAR which DESCRIBE puts for a column of a database through ODBC, by its SQL type, with
/// the values of SQLTYPE of HRDBRHESQL18, or why it is not done yet. `dt_char`: DESCRIBEDTCHAR (or
/// BEHAVIOR=OPTIMIZED), else DESCRIBEDTREC; `varchar49`: DESCRIBEVARCHAR49, else DESCRIBEVARCHARPICX.
/// What the pages give (HRDBRHESQL18, HRDBRHESQL0C, BKDBDBDATAS022 of Visual COBOL 11.0;
/// GUID-158F8CE2, GUID-D9FDAD96, GUID-AE7E4012, GUID-56744C9F):
/// - an odd SQLTYPE tells that the column can be NULL;
/// - TINYINT, SMALLINT and INTEGER are COMP-5, ESQL-TINYINT 502, ESQL-SMALLINT 500 and ESQL-INTEGER
///   496, with their sizes 1, 2 and 4 in SQLLEN;
/// - NUMERIC and DECIMAL are COMP-3, ESQL-DECIMAL 484, with the precision and the scale in SQLLEN;
/// - CHAR is ESQL-CHAR 452, and VARCHAR the same for a PIC X host variable (DESCRIBEVARCHARPICX) or
///   ESQL-VARCHAR 448 for one with level 49 items (DESCRIBEVARCHAR49), with the length of the column;
/// - a date, a time and a timestamp are ESQL-DATE-REC 386, ESQL-TIME-REC 390 and
///   ESQL-TIMESTAMP-REC 394 with DESCRIBEDTREC, and ESQL-DATE-CHAR 384, ESQL-TIME-CHAR 388 and
///   ESQL-TIMESTAMP-CHAR 392 with DESCRIBEDTCHAR.
///
/// Left open (`open`): the SQLLEN of BIGINT, for which the page gives "1, 2, 4, or 18"; that of a
/// date, a time and a timestamp; floating-point and long columns; columns which the driver gives
/// as Unicode; a column whose nullability the driver does not know.
pub fn sqlvar_of(c: &Described, dt_char: bool, varchar49: bool) -> Result<Sqlvar, String> {
    let yet = |what: &str| Err(format!("not supported with a database through ODBC yet: DESCRIBE of the column {}, {what}", c.name));
    let size = || i32::try_from(c.size).ok().filter(|n| *n <= i32::from(i16::MAX));
    let sized = |sqltype: i32| match size() {
        Some(n) => Ok((sqltype, n)),
        None => Err(format!("not supported with a database through ODBC yet: DESCRIBE of the column {}, of {} characters, more than SQLLEN PIC S9(4) COMP-5 holds", c.name, c.size)),
    };
    let mut open = Vec::new();
    let mut precision_scale = None;
    let (sqltype, sqllen) = match c.sql_type {
        // SQL_TINYINT, SQL_SMALLINT, SQL_INTEGER.
        -6 => (502, 1),
        5 => (500, 2),
        4 => (496, 4),
        // SQL_BIGINT.
        -5 => {
            open.push("SQLLEN of a BIGINT column, as the page gives SQLLEN of an integer column as \"1, 2, 4, or 18\" (BKDBDBDATAS022), and a BIGINT of COMP-5 has 8 bytes".to_string());
            (492, 8)
        }
        // SQL_NUMERIC, SQL_DECIMAL.
        2 | 3 => {
            let (Ok(p), Ok(s)) = (u8::try_from(c.size), u8::try_from(c.digits)) else { return yet(&format!("whose precision {} or scale {} does not go into a byte of SQLLEN", c.size, c.digits)) };
            precision_scale = Some((p, s));
            (484, i32::from(p) * 256 + i32::from(s))
        }
        // SQL_CHAR, SQL_VARCHAR.
        1 => sized(452)?,
        12 => sized(if varchar49 { 448 } else { 452 })?,
        // SQL_LONGVARCHAR.
        -1 => {
            open.push("the SQLTYPE and SQLLEN of a LONGVARCHAR column: the page names ESQL-LONGVARCHAR (408), but not that DESCRIBE puts it, nor SQLLEN".to_string());
            sized(408)?
        }
        // SQL_WCHAR, SQL_WVARCHAR, SQL_WLONGVARCHAR.
        -8 | -9 | -10 => {
            open.push("the SQLTYPE and SQLLEN of a column which the driver gives as Unicode (SQL_WCHAR, SQL_WVARCHAR or SQL_WLONGVARCHAR): the page names ESQL-WCHAR (1080), ESQL-WVARCHAR (1090) and ESQL-WLONGVARCHAR (1100), but not that DESCRIBE puts them, nor SQLLEN".to_string());
            sized(match c.sql_type {
                -8 => 1080,
                -9 => 1090,
                _ => 1100,
            })?
        }
        // SQL_REAL, SQL_FLOAT, SQL_DOUBLE.
        7 | 6 | 8 => {
            open.push("the SQLTYPE and SQLLEN of a floating-point column: the page names ESQL-REAL (482) and ESQL-DOUBLE (480), but not that DESCRIBE puts them, nor SQLLEN".to_string());
            if c.sql_type == 7 { (482, 4) } else { (480, 8) }
        }
        // SQL_TYPE_DATE, SQL_TYPE_TIME, SQL_TYPE_TIMESTAMP and those of ODBC 2.
        91 | 9 | 92 | 10 | 93 | 11 => {
            open.push("SQLLEN of a date, a time or a timestamp, which no page gives".to_string());
            let (char_type, record, record_length) = match c.sql_type {
                91 | 9 => (384, 386, 6),
                92 | 10 => (388, 390, 6),
                _ => (392, 394, 16),
            };
            if dt_char { sized(char_type)? } else { (record, record_length) }
        }
        -2 | -3 | -4 => return yet("a binary column"),
        t => return yet(&format!("of the SQL type {t} of ODBC, which has no SQLTYPE here")),
    };
    let nullable = match c.nullable {
        Some(n) => n,
        None => {
            open.push("whether a column which the driver does not know to be nullable (SQL_NULLABLE_UNKNOWN) gets the odd SQLTYPE".to_string());
            true
        }
    };
    Ok(Sqlvar { sqltype: sqltype + i32::from(nullable), sqllen, precision_scale, open })
}

/// SQLNAMEC of a column: its name, or for a derived column, which has none, "the ASCII numeric
/// literal value of its original position in the select list" (HRDBRHESQL18).
pub fn sqlname_of(c: &Described, position: usize) -> String {
    if c.name.is_empty() { position.to_string() } else { c.name.clone() }
}

/// The driver manager for `[database]` of an ODBC kind.
pub fn open(d: &Database) -> Result<Box<dyn Odbc>, String> {
    driver(d.server)
}

#[cfg(feature = "odbc")]
fn driver(server: crate::Server) -> Result<Box<dyn Odbc>, String> {
    Ok(Box::new(driver::Driver::new(server)?))
}

#[cfg(not(feature = "odbc"))]
fn driver(_: crate::Server) -> Result<Box<dyn Odbc>, String> {
    Err("not supported: the description of the input has a database of OpenESQL through ODBC, but this was built without ODBC (the cargo feature \"odbc\")".into())
}

#[cfg(feature = "odbc")]
mod driver;

/// The SQLCODE of OpenESQL for an SQLSTATE of the driver: "A class value of \"01\" indicates a
/// warning and is accompanied by a SQLCODE of 1. Class values other than \"01\", except for the
/// class \"IM\", indicate an error and are accompanied by a SQLCODE of -10000" (SQLSTATE Values,
/// fne1742952527671 of the messages of Visual COBOL 12.0; HRDBRHESQL16 of 11.0). Class `IM` is
/// `None`: no page gives its SQLCODE.
pub fn sqlcode_of(state: &str) -> Option<i32> {
    match state.get(..2) {
        Some("00") => Some(0),
        Some("01") => Some(1),
        Some("IM") | None => None,
        Some(_) => Some(-10000),
    }
}

/// The SQLCODE of SQL_ERROR from its diagnostic records: -10000 with "The first error message
/// returned by the ODBC call SQLError after the OpenESQL run-time module detected an error"
/// (SQLCODE Values, hqm1742952528237 of the messages of Visual COBOL 12.0), so the first record of
/// an error gives the message and the SQLSTATE, past warnings of class 01 which a driver may put
/// before it. `Ok(None)` when there is no record, which is -10000, "Unable to retrieve ODBC error".
/// Refused: an error of class `IM`, whose SQLCODE no page gives (fne1742952527671), and records
/// with no error at all, which have no such message.
pub fn error_of(records: &[Diagnostic]) -> Result<Option<(i32, &Diagnostic)>, String> {
    if records.is_empty() {
        return Ok(None);
    }
    let Some(d) = records.iter().find(|d| !matches!(sqlcode_of(&d.state), Some(0 | 1))) else {
        let states = records.iter().map(|d| d.state.as_str()).collect::<Vec<_>>().join(", ");
        return Err(format!("not supported: an error of the driver whose diagnostic records, of SQLSTATE {states}, have no error, as SQLCODE -10000 has the first error message (hqm1742952528237) and no page says what OpenESQL gives without one"));
    };
    match sqlcode_of(&d.state) {
        Some(code) => Ok(Some((code, d))),
        None => Err(format!(
            "not supported: SQLSTATE {} of class IM, \"specific to warnings and errors that derive from the implementation of ODBC itself\", for which no page gives the SQLCODE (fne1742952527671): {}",
            d.state, d.message
        )),
    }
}

/// Whether these diagnostic records, of SQLDescribeParam or of what it needs, are an error for the statement itself, which its
/// execution has too, and not one which tells only that the types are not known.
///
/// With every server: a connection which failed (class 08), a table or view which is not there (42S02) and a column which is not
/// there (42S22; appendix A of the ODBC 3 reference). Of the others a driver may give an error for a statement which it executes,
/// as it need not be able to describe each one. PostgreSQL reads the statement as it does at the execution, so there it is each
/// error (42P01 of a table, 25P02 of a transaction which failed) but those of the driver, SQLSTATE of the classes HY, IM and 07,
/// and 42P18, "indeterminate_datatype" (PostgreSQL Error Codes), as for `? IS NULL`: that is the question itself, and the
/// execution, which tells the server a type for the value, may do without the answer.
pub fn is_error_of_statement(records: &[Diagnostic], is_postgresql: bool) -> bool {
    let Ok(Some((_, d))) = error_of(records) else { return false };
    let class = d.state.get(..2).unwrap_or("HY");
    class == "08" || matches!(d.state.as_str(), "42S02" | "42S22") || is_postgresql && !["HY", "IM", "07"].contains(&class) && d.state != "42P18"
}

/// The warning of SQL_SUCCESS_WITH_INFO, which gives SQLCODE +1 with its SQLSTATE: the first record
/// of class 01, past those of class 00 (SQLSTATE, fne1742952527671 of Visual COBOL 12.0). Refused:
/// one of class `IM`, whose SQLCODE no page gives, and one of another class, which is not a warning.
/// The driver of the tests, psqlODBC, gives neither, so this is tested by itself.
pub fn warning_of(records: &[Diagnostic]) -> Result<Option<&Diagnostic>, String> {
    let Some(d) = records.iter().find(|d| d.state.get(..2) != Some("00")) else { return Ok(None) };
    match sqlcode_of(&d.state) {
        Some(1) => Ok(Some(d)),
        None => Err(format!(
            "not supported: SQLSTATE {} of class IM, \"specific to warnings and errors that derive from the implementation of ODBC itself\", for which no page gives the SQLCODE (fne1742952527671): {}",
            d.state, d.message
        )),
        Some(_) => Err(format!("not supported: SQL_SUCCESS_WITH_INFO of the driver with SQLSTATE {}, which is not of a warning (fne1742952527671)", d.state)),
    }
}

/// A value of a keyword of a connection string: in braces, with each `}` doubled, when it has a
/// character which would end it or a space at either end ("attribute-value" of SQLDriverConnect in
/// the ODBC 3 reference: "{[]}(),;?*=!@" are special, and a value in braces may hold them).
pub fn attribute(value: &str) -> String {
    let special = value.chars().any(|c| "[]{}(),;?*=!@".contains(c)) || value.starts_with(' ') || value.ends_with(' ');
    if special { format!("{{{}}}", value.replace('}', "}}")) } else { value.to_string() }
}

/// The text for the driver: that of `bound`, with `?` for each of its bind variables `:1`, `:2`
/// and so on, which are in their order in a statement of SQL.
pub fn with_markers(bound: &str) -> String {
    let chars: Vec<char> = bound.chars().collect();
    let mut out = String::with_capacity(bound.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' | '"' => {
                let mut j = i + 1;
                while j < chars.len() {
                    if chars[j] == c {
                        if chars.get(j + 1) == Some(&c) {
                            j += 2;
                            continue;
                        }
                        break;
                    }
                    j += 1;
                }
                let j = (j + 1).min(chars.len());
                out.extend(&chars[i..j]);
                i = j;
            }
            ':' if chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) && (i == 0 || chars[i - 1] != ':') => {
                out.push('?');
                i += 1;
                while chars.get(i).is_some_and(|c| c.is_ascii_digit()) {
                    i += 1;
                }
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// How many parameter markers, `?` outside of quotes and comments, a text of dynamic SQL has.
pub fn markers(text: &str) -> usize {
    crate::words(text).iter().filter(|w| *w == "?").count()
}

/// The text of a call at PostgreSQL with each `?` cast to the type as which the driver executes its parameter; that of a text
/// stays open, as the driver leaves it.
pub fn typed(text: &str, params: &[Param]) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut last, mut params) = (0, params.iter());
    for (at, _) in outside(text).filter(|(_, c)| *c == '?') {
        let of_type = match params.next().map(Own::of_param) {
            Some(Own::Number { .. }) => "numeric",
            Some(Own::Of(t) | Own::Sent(t @ "bytea")) => t,
            _ => continue,
        };
        out.push_str(&text[last..at]);
        out.push_str(&format!("CAST(? AS {of_type})"));
        last = at + 1;
    }
    out.push_str(&text[last..]);
    out
}

/// What a text of dynamic SQL has which the pages say it cannot have, for the point USQ064:
/// - SELECT INTO: "singleton SELECT statements (SELECT INTO) are not allowed in dynamic SQL
///   statements" (PREPARE, jmt1742952515913 of Visual COBOL 12.0, HRDBRHESQL0M of 11.0);
/// - a host variable: "the SQL statement in :hvar cannot contain host variables or comments" (the
///   same), and EXECUTE IMMEDIATE "cannot contain input parameter markers or host variables"
///   (ezh1742952515167, HRDBRHESQL0H);
/// - a comment, of PREPARE (`comments`), and a parameter marker, of EXECUTE IMMEDIATE (`immediate`).
///
/// A word after a colon is a host variable, but not after two (a cast of PostgreSQL, `A::INT`).
pub fn not_allowed(text: &str, comments: bool, immediate: bool) -> Vec<&'static str> {
    let w = crate::words(text);
    let has = |word: &str| w.iter().any(|x| x == word);
    let mut out = Vec::new();
    let first = w.first().map(String::as_str);
    if has("INTO") && (first == Some("SELECT") || first == Some("WITH") && !has("INSERT") && !has("MERGE")) {
        out.push("SELECT INTO");
    }
    let host = (1..w.len()).any(|i| w[i - 1] == ":" && w[i].starts_with(|c: char| c.is_alphabetic()) && (i < 2 || w[i - 2] != ":"));
    if host {
        out.push("a host variable");
    }
    if comments && has_comment(text) {
        out.push("a comment");
    }
    if immediate && has("?") {
        out.push("a parameter marker");
    }
    out
}

/// Whether a text has `--` or `/*` outside of quotes.
pub fn has_comment(text: &str) -> bool {
    let mut quote = None;
    let chars: Vec<char> = text.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => quote = Some(c),
            None if (c == '-' || c == '/') && chars.get(i + 1) == Some(if c == '-' { &'-' } else { &'*' }) => return true,
            None => {}
        }
    }
    false
}

/// A form of CONNECT, as the driver gets it (CONNECT, bcj1764777205979 of Visual COBOL 12.0,
/// HRDBRHESQL07 of 11.0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connect {
    /// Forms 1, 2, 5 and 6: the connection string, the name of the connection (`DEFAULT` when it
    /// has none), and whether it has RETURNING.
    To { connection: String, name: String, returning: bool },
    /// Form 4, CONNECT RESET: the connection of this name, or CURRENT, DEFAULT or ALL.
    Reset(Reset),
}

/// Which connections CONNECT RESET or DISCONNECT ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reset {
    Current,
    Default,
    All,
    /// That of this name, in upper case as CONNECT keeps it: DISCONNECT only.
    Named(String),
}

/// The value of a host variable of CONNECT, by its name without the colon.
pub type HostText<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// The parts of the text of CONNECT: a literal in quotes as it is written, a host variable with
/// its colon, or another word as it is written.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
            continue;
        }
        let start = i;
        if c == '\'' || c == '"' {
            i += 1;
            while i < chars.len() {
                if chars[i] == c {
                    if chars.get(i + 1) == Some(&c) {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
        } else {
            while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '\'' && chars[i] != '"' {
                i += 1;
            }
        }
        out.push(chars[start..i].iter().collect());
    }
    out
}

/// The value of a part of CONNECT: a literal without its quotes, a host variable's text, or the
/// word.
fn value(token: &str, host: HostText<'_>) -> Result<String, String> {
    if let Some(name) = token.strip_prefix(':') {
        return host(name);
    }
    for q in ['\'', '"'] {
        if token.len() >= 2 && token.starts_with(q) && token.ends_with(q) {
            let doubled: String = [q, q].iter().collect();
            return Ok(token[1..token.len() - 1].replace(&doubled, &q.to_string()));
        }
    }
    Ok(token.to_string())
}

/// The connection string of the data source `ds`: a DSN, or a connection string of ODBC, which
/// has `=` in it; the default data source when it is left out.
fn data_source(ds: Option<String>, default: Option<&str>) -> Result<String, String> {
    match ds.or(default.map(str::to_string)) {
        Some(ds) if ds.contains('=') => Ok(ds),
        Some(ds) => Ok(format!("DSN={ds}")),
        None => Err(no_default()),
    }
}

/// The form of CONNECT, of its text without EXEC SQL; `host` gives the value of a host variable,
/// `default` is `connect` of `[database]`, the default data source. An error is why it is
/// refused.
pub fn connect_form(text: &str, host: HostText<'_>, default: Option<&str>, server: crate::Server) -> Result<Connect, String> {
    let t = tokens(text);
    let upper: Vec<String> = t.iter().map(|w| w.to_uppercase()).collect();
    let at = |word: &str| upper.iter().position(|x| x == word);
    let after = |word: &str| at(word).and_then(|i| t.get(i + 1)).map(String::as_str);
    let has = |word: &str| at(word).is_some();
    // WITH PROMPT: the manuals leave what it does to the platform, a dialog on Windows
    // (bcj1764777205979) and "no effect in a UNIX environment" (Server Express 2.0 to 4.0,
    // dbembe.htm), so the lowering refuses it before the program runs (`connect` of cobaltite-ir
    // sql.rs). Here it is an internal error, not a refusal of its own.
    if has("PROMPT") && !has("NO") {
        return Err("WITH PROMPT, which the lowering refuses before the program runs, came to run time, which is a defect of Cobaltite".into());
    }
    if upper.get(1).map(String::as_str) == Some("RESET") {
        return match upper.get(2).map(String::as_str) {
            None | Some("CURRENT") => Ok(Connect::Reset(Reset::Current)),
            Some("DEFAULT") => Ok(Connect::Reset(Reset::Default)),
            Some("ALL") => Ok(Connect::Reset(Reset::All)),
            Some(_) => Err(format!("CONNECT RESET {}, as the page lists only CURRENT, DEFAULT and ALL for its name (bcj1764777205979)", t[2])),
        };
    }
    // The words which end a part.
    let keywords = ["TO", "AS", "AT", "USER", "IDENTIFIED", "BY", "USING", "WITH", "NO", "PROMPT", "RETURNING", "DSN"];
    let part = |word: &str| -> Result<Option<String>, String> {
        match after(word).filter(|w| !keywords.contains(&w.to_uppercase().as_str())) {
            Some(token) => value(token, host).map(Some),
            None => Ok(None),
        }
    };
    let returning = has("RETURNING");
    // OS authentication, a user / with spaces or no password, or no user at all, is stated "When
    // using Oracle, DB2 or SQL Server" (bcj1764777205979).
    let authenticated = |user: &str| -> Result<(), String> {
        let os = user.trim().is_empty() || user.trim() == "/";
        match server {
            crate::Server::PostgreSql | crate::Server::MySql if os => Err(
                "a CONNECT without a user, or with the user /, which is OS authentication: the page states it \"When using Oracle, DB2 or SQL Server\" (bcj1764777205979)"
                    .into(),
            ),
            _ => Ok(()),
        }
    };
    let login = |mut connection: String, user: &str, password: &str| {
        if !user.trim().is_empty() && user.trim() != "/" {
            connection.push_str(&format!(";UID={};PWD={}", attribute(user.trim()), attribute(password.trim())));
        }
        connection
    };
    let (connection, name) = match upper.get(1).map(String::as_str) {
        // 5: CONNECT DSN input_connection; 6: CONNECT USING input_connection [AS db_name].
        Some("DSN") | Some("USING") => match t.get(2) {
            Some(token) => (value(token, host)?, part("AS")?),
            None => return Err("CONNECT DSN or USING without the connection string".into()),
        },
        // 1: CONNECT TO [data_source] [AS db_name] USER [user[.password]].
        Some("TO") => {
            let ds = part("TO")?;
            let user = part("USER")?.unwrap_or_default();
            authenticated(&user)?;
            let (user, password) = user.split_once('.').map_or((user.clone(), String::new()), |(u, p)| (u.to_string(), p.to_string()));
            (login(data_source(ds, default)?, &user, &password), part("AS")?)
        }
        // 2: CONNECT user {IDENTIFIED BY password | '/'password} [AT db_name] [USING data_source];
        // the example has 'username.password'.
        Some(_) => {
            let user = value(&t[1], host)?;
            let (user, password) = match part("BY")? {
                Some(p) if has("IDENTIFIED") => (user, p),
                _ => match user.split_once(['.', '/']) {
                    Some((u, p)) => (u.to_string(), p.to_string()),
                    None => (user, String::new()),
                },
            };
            authenticated(&user)?;
            (login(data_source(part("USING")?, default)?, &user, &password), part("AT")?)
        }
        None => return Err("CONNECT without a data source".into()),
    };
    // "Do not use Embedded SQL keywords or CURRENT or DEFAULT or ALL for the connection name;
    // they are invalid", and "If db_name is omitted, DEFAULT is assumed" (bcj1764777205979).
    let name = name.map(|n| n.trim().to_uppercase());
    if let Some(n) = name.as_deref().filter(|n| ["CURRENT", "DEFAULT", "ALL"].contains(n)) {
        return Err(format!("the connection name {n}, as the page says that CURRENT, DEFAULT and ALL \"are invalid\" for it, but not what the program gets then (bcj1764777205979)"));
    }
    // "When connecting to SQL Server, db_name is the database to which you are connecting"
    // (bcj1764777205979): not yet, as nothing checks it with SQL Server.
    if name.is_some() && matches!(server, crate::Server::SqlServer) {
        return Err("a connection name with SQL Server, where it is also the database (bcj1764777205979), which is not checked against SQL Server yet".into());
    }
    Ok(Connect::To { connection, name: name.unwrap_or_else(|| "DEFAULT".into()), returning })
}

/// The name which CONNECT gives its connection, as it is written, which SET :h = CURRENT CONNECTION gives back, "as
/// specified in the EXEC SQL CONNECT statement" (dvh1742952516867 of Visual COBOL 12.0); [`connect_form`] has it in
/// upper case. `None` when CONNECT has none.
pub fn name_as_written(text: &str, host: HostText<'_>) -> Option<String> {
    let t = tokens(text);
    let upper: Vec<String> = t.iter().map(|w| w.to_uppercase()).collect();
    let word = match upper.get(1).map(String::as_str) {
        Some("DSN" | "USING" | "TO") => "AS",
        _ => "AT",
    };
    let at = upper.iter().position(|x| x == word)?;
    value(t.get(at + 1)?, host).ok().map(|n| n.trim().to_string())
}

/// What connections have which no COMMIT or ROLLBACK ended ([`Odbc::changes`]), for the messages
/// of the points USQ055 and USQ058: changes, and statements which may have made some.
pub fn uncommitted(pending: &[(String, Changes)]) -> String {
    let of = |changes: Changes| pending.iter().filter(|(_, c)| *c == changes).map(|(n, _)| n.as_str()).collect::<Vec<_>>();
    let on = |names: &[&str]| format!("on the connection{} {}", if names.len() > 1 { "s" } else { "" }, names.join(", "));
    let mut parts = Vec::new();
    let surely = of(Changes::Surely);
    if !surely.is_empty() {
        parts.push(format!("changes which no COMMIT or ROLLBACK ended, {}", on(&surely)));
    }
    let locked = of(Changes::WroteOrLocked);
    if !locked.is_empty() {
        parts.push(format!(
            "statements which no COMMIT or ROLLBACK ended and which wrote or locked rows, {}, as PostgreSQL gives a transaction its id when it first writes or locks a row (SELECT ... FOR UPDATE), and cannot be asked which",
            on(&locked)
        ));
    }
    let maybe = of(Changes::Maybe);
    if !maybe.is_empty() {
        parts.push(format!(
            "statements which no COMMIT or ROLLBACK ended and which may have changed rows, {}, as a query can call a function which writes and an UPDATE or DELETE of no row can fire a trigger, and that server cannot be asked whether they did",
            on(&maybe)
        ));
    }
    parts.join(", and ")
}

/// Why a statement which needs the default data source is refused without one.
pub fn no_default() -> String {
    "a CONNECT which names no data source, as [database] of the description of the input has no connect, the default data source".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SQLLEN of a NUMERIC has "the precision and the scale" of the result (DESCRIBE statement, BKDBDBDATAS022 of Visual COBOL 11.0):
    /// which size of psqlODBC is a declared precision, by each line of the table in design/openesql-describe-cursor.md.
    #[test]
    fn precision_of_a_numeric_through_odbc_bkdbdbdatas022() {
        let pg = |sql_type, now, first, unknown_sizes, parses| numeric_precision(crate::Server::PostgreSql, sql_type, now, first, unknown_sizes, parses);
        for sql_type in [2, 3] {
            for parses in [false, true] {
                assert_eq!(pg(sql_type, 28, Some(0), Some(0), parses), Precision::None);
                for declared in [7, 40] {
                    assert_eq!(pg(sql_type, declared, Some(declared), Some(0), parses), Precision::Declared);
                }
                for (unknown_sizes, now, expected) in [
                    (Some(0), 0, Precision::NotKnown),
                    (Some(0), 7, Precision::Declared),
                    (Some(0), 27, Precision::Declared),
                    (Some(0), 28, Precision::NotKnown),
                    (Some(0), 40, Precision::NotKnown),
                    (Some(1), 7, Precision::NotKnown),
                    (Some(2), 7, Precision::NotKnown),
                    (None, 7, Precision::NotKnown),
                ] {
                    assert_eq!(pg(sql_type, now, None, unknown_sizes, parses), expected, "{unknown_sizes:?} {now}");
                }
            }
            assert_eq!(pg(sql_type, 28, Some(28), Some(0), false), Precision::Declared);
            assert_eq!(pg(sql_type, 28, Some(28), Some(0), true), Precision::NotKnown);
            assert_eq!(numeric_precision(crate::Server::Db2, sql_type, 28, None, None, true), Precision::Declared);
        }
        assert_eq!(pg(4, 0, Some(0), Some(0), true), Precision::Declared);
    }

    /// What the driver answers when it is asked for the types of the parameters of a statement: an error of the server for the
    /// statement is the statement's (SQLCODE -10000 with its SQLSTATE, hqm1742952528237 of Visual COBOL 12.0), one of the driver
    /// tells only that the types are not known, as does 42P18 of PostgreSQL. With SQL Server and Db2, for which there is no server
    /// in the tests, a lost connection, a missing table and a missing column are errors of the statement, and no others.
    #[test]
    fn errors_of_a_statement_which_is_described_hqm1742952528237() {
        // The error of the statement with PostgreSQL, and with another server.
        let of = |states: &[&str]| {
            let records: Vec<Diagnostic> = states.iter().map(|s| Diagnostic { state: s.to_string(), native: 1, message: "m".into(), row: None, column: None }).collect();
            (is_error_of_statement(&records, true), is_error_of_statement(&records, false))
        };
        for states in [&["08S01"][..], &["08003"], &["42S02"], &["42S22"], &["01000", "42S02"]] {
            assert_eq!(of(states), (true, true), "{states:?}");
        }
        for states in [&["42P01"][..], &["25P02"], &["42703"], &["01000", "42601"], &["42000"]] {
            assert_eq!(of(states), (true, false), "{states:?}");
        }
        for states in [&["42P18"][..], &["HYC00"], &["HY000"], &["IM001"], &["07009"], &["01000"], &[]] {
            assert_eq!(of(states), (false, false), "{states:?}");
        }
    }

    /// The name of a connection as CONNECT writes it, for SET :h = CURRENT CONNECTION, "as specified in the EXEC SQL CONNECT
    /// statement" (dvh1742952516867 of Visual COBOL 12.0): after AS, in form 2 after AT, or in a host variable; none without
    /// one (the forms of CONNECT, bcj1764777205979).
    #[test]
    fn names_of_connections_as_written_dvh1742952516867() {
        let host = |_: &str| -> Result<String, String> { Ok("From Host  ".into()) };
        let name = |text: &str| name_as_written(text, &host);
        assert_eq!(name("CONNECT TO 'D' AS Conn1 USER 'A.B'"), Some("Conn1".into()));
        assert_eq!(name("connect using :CS as Conn1"), Some("Conn1".into()));
        assert_eq!(name("CONNECT USING :CS AS :N"), Some("From Host".into()));
        assert_eq!(name("CONNECT 'A.B' AT 'Db1' USING 'D'"), Some("Db1".into()));
        assert_eq!(name("CONNECT TO 'D' USER 'A.B'"), None);
        assert_eq!(name("CONNECT DSN :CS"), None);
    }
    use crate::Server;

    /// The call which a driver gets for CALL (iaq1742951816041 of Visual COBOL 12.0) and EXECSP (gmc1742952483983), the escape
    /// sequence of ODBC, with the way of each parameter: IN without a word, the result only back. WITH RECOMPILE "is ignored
    /// and has no effect". A keyword is for PostgreSQL, where the server is checked to support it. Refused, each with why.
    #[test]
    fn calls_of_stored_procedures_iaq1742951816041_gmc1742952483983() {
        use Way::{In, InOut, Out};
        let call = |text: &str| call_of(text, Server::PostgreSql).map(|c| (c.escape(), c.ways));
        let made = |text: &str, ways: &[Way]| Ok((text.to_string(), ways.to_vec()));
        assert_eq!(call("CALL P"), made("{call P()}", &[]));
        assert_eq!(call("CALL S.P ( )"), made("{call S.P()}", &[]));
        assert_eq!(call("CALL P(?, ? IN, ? INPUT, ? INOUT, ? OUT, ? output)"), made("{call P(?, ?, ?, ?, ?, ?)}", &[In, In, In, InOut, Out, Out]));
        assert_eq!(call("? = CALL P(?)"), made("{? = call P(?)}", &[Out, In]));
        assert_eq!(call("?=call P"), made("{? = call P()}", &[Out]));
        // Literals and expressions as they are written; a comma, a parenthesis and a ? in a literal are of it.
        assert_eq!(call("CALL P('a, b)?', -4, F(1, ?), ? OUT)"), made("{call P('a, b)?', -4, F(1, ?), ?)}", &[In, Out]));
        assert_eq!(call("EXECSP P"), made("{call P()}", &[]));
        assert_eq!(call("EXECSP ? = S.P ?, 'x' , ? WITH RECOMPILE"), made("{? = call S.P(?, 'x', ?)}", &[Out, In, In]));
        assert_eq!(call("EXECSP P 'x' , ? OUTPUT WITH RECOMPILE"), made("{call P('x', ?)}", &[Out]));
        assert_eq!(call("execsp P with recompile"), made("{call P()}", &[]));
        // "A comma separated list, optionally enclosed in parentheses" (dbesql.htm of Net Express 5.1): one text for the driver. Rows
        // OES-095 to OES-098.
        for text in ["EXECSP P (?, ? OUT)", "EXECSP P(?, ? OUT)", "EXECSP P ?, ? OUT", "EXECSP P (?, ? OUT) WITH RECOMPILE", "EXECSP P(?, ? OUT)WITH RECOMPILE", "CALL P ?, ? OUT", "CALL P (?, ? OUT)"] {
            assert_eq!(call(text), made("{call P(?, ?)}", &[In, Out]), "{text}");
        }
        for text in ["EXECSP P ()", "EXECSP P () WITH RECOMPILE", "EXECSP P( )"] {
            assert_eq!(call(text), made("{call P()}", &[]), "{text}");
        }
        assert_eq!(call("EXECSP P (?), ?"), made("{call P((?), ?)}", &[In, In]));
        assert_eq!(call("EXECSP P (1 + 2)"), made("{call P(1 + 2)}", &[]));
        assert_eq!(call("EXECSP P (1 + 2) * 3"), made("{call P((1 + 2) * 3)}", &[]));
        assert_eq!(call("EXECSP P (')', ?)"), made("{call P(')', ?)}", &[In]));
        assert_eq!(call("EXECSP ? = P (?)"), made("{? = call P(?)}", &[Out, In]));
        // Rows OES-097 and OES-107: the same for CALL.
        assert_eq!(call("CALL P (?), ?"), made("{call P((?), ?)}", &[In, In]));
        assert_eq!(call("CALL P (?), ? OUT"), made("{call P((?), ?)}", &[In, Out]));
        assert_eq!(call("CALL P (1 + 2)"), made("{call P(1 + 2)}", &[]));
        assert_eq!(call("CALL P (1 + 2) * 3"), made("{call P((1 + 2) * 3)}", &[]));
        assert_eq!(call("CALL P (1 + 2) * 3, ?, ? OUT"), made("{call P((1 + 2) * 3, ?, ?)}", &[In, Out]));
        assert_eq!(call("CALL P (1 + 2) CONCAT 'x'"), made("{call P((1 + 2) CONCAT 'x')}", &[]));
        assert_eq!(call("CALL P (1 + 2) || 'x'"), made("{call P((1 + 2) || 'x')}", &[]));
        assert_eq!(call("CALL P (')', ?)"), made("{call P(')', ?)}", &[In]));
        assert_eq!(call("? = CALL P (?)"), made("{? = call P(?)}", &[Out, In]));
        // The name ends at a space or a parenthesis, but not in brackets or quotation marks, nor beside a period. Row OES-103.
        assert_eq!(call("CALL [MY PROC](?)"), made("{call [MY PROC](?)}", &[In]));
        assert_eq!(call("EXECSP [MY PROC] ?"), made("{call [MY PROC](?)}", &[In]));
        assert_eq!(call("CALL \"MY PROC\" ?"), made("{call \"MY PROC\"(?)}", &[In]));
        assert_eq!(call("CALL [MY PROC] ?"), made("{call [MY PROC](?)}", &[In]));
        assert_eq!(call("EXECSP S.P (?)"), made("{call S.P(?)}", &[In]));
        assert_eq!(call("CALL S . P (?)"), made("{call S . P(?)}", &[In]));
        assert_eq!(call("EXECSP S . P ?"), made("{call S . P(?)}", &[In]));
        // Row OES-105: both forms give one text.
        for list in ["CURSOR", "?, CURSOR", "'a'", "5", "-5"] {
            for word in ["CALL", "EXECSP"] {
                assert_eq!(call(&format!("{word} P {list}")).map(|c| c.0), Ok(format!("{{call P({list})}}")), "{word} {list}");
                assert_eq!(call(&format!("{word} P {list}")), call(&format!("{word} P ({list})")), "{word} {list}");
            }
        }
        // In dynamic SQL a call has the syntax of ODBC, with parentheses (cdz1742952471651). Row OES-104.
        assert_eq!(call_of_dynamic("call P(?)", Server::PostgreSql).map(|c| c.escape()), Ok("{call P(?)}".to_string()));
        assert_eq!(call_of_dynamic("call P", Server::PostgreSql).map(|c| c.escape()), Ok("{call P()}".to_string()));
        for text in ["call P ?", "call P 5", "? = call P ?, ?", "CALL P (?), ?", "CALL P (1 + 2) * 3, ?", "CALL P (?), ? OUT"] {
            let failed = call_of_dynamic(text, Server::PostgreSql).unwrap_err();
            assert!(failed.starts_with("parameters without parentheses, which the syntax of ODBC for a call in braces has (cdz1742952471651"), "{text}: {failed}");
        }
        assert_eq!(call_of_dynamic("CALL P (?)", Server::PostgreSql).map(|c| c.escape()), Ok("{call P(?)}".to_string()));
        assert_eq!(call_of_dynamic("CALL P", Server::PostgreSql).map(|c| c.escape()), Ok("{call P()}".to_string()));
        for (text, why) in [
            ("CALL P(?, , ?)", "a parameter which is left out"),
            ("CALL P(4 OUT)", "the parameter 4 with a direction, as only a host variable has one"),
            ("CALL P(? CURSOR)", "a parameter with CURSOR, a result set of Oracle as a parameter (cdz1742952471651"),
            ("CALL P(DECLARE C1 CURSOR)", "a DECLARE CURSOR as a parameter, which is \"only with Oracle 8 or later\""),
            ("CALL ?(4)", "a stored procedure whose name is not written"),
            ("CALL P(?) WITH X", "CALL with something after its parameters"),
            ("CALL P WITH FOO", "CALL with something after its parameters"),
            // Row OES-102.
            ("CALL P (1) FOO", "CALL with something after its parameters"),
            ("EXECSP P (:N) FOO", "EXECSP with something after its parameters"),
            ("BEGIN P(?); END;", "a block of statements"),
        ] {
            let failed = call(text).unwrap_err();
            assert!(failed.starts_with(why), "{text}: {failed}");
        }
        for server in [Server::MySql, Server::SqlServer] {
            assert!(call_of("CALL P(A = ?)", server).unwrap_err().starts_with("the parameter A by its name, which is only checked with kind = \"postgresql\" yet"));
            assert_eq!(call_of("CALL P(?)", server).map(|c| c.escape()), Ok("{call P(?)}".to_string()));
        }
    }

    /// "The whole call statement must be enclosed in braces" in dynamic SQL (CALL Statements, cdz1742952471651 of Visual COBOL
    /// 12.0): what is between them, with blanks around it; a brace in a literal is of it. Another statement is no call, nor is a
    /// CALL inside of one. Row ODY-041.
    #[test]
    fn calls_of_dynamic_sql_odbc_cdz1742952471651() {
        for (text, inside) in [
            ("{call P(?, ? out)}", "call P(?, ? out)"),
            ("  { CALL P }  ", "CALL P"),
            ("{?=call P(?)}", "?=call P(?)"),
            ("{ ? = CALL P('}')}", "? = CALL P('}')"),
        ] {
            assert_eq!(dynamic_call(text), Some(DynamicCall::Enclosed(inside)), "{text}");
        }
        for text in ["CALL P(?)", "? = CALL P", "{CALL P()", "{CALL P()} X", "/* A */ {CALL P()}"] {
            assert_eq!(dynamic_call(text), Some(DynamicCall::NotEnclosed), "{text}");
        }
        for text in ["", "{}", "SELECT '{call P()}'", "CREATE PROCEDURE Q() LANGUAGE SQL AS 'CALL P()'", "{EXECSP P}", "EXECSP P", "{? = P()}", "CALLS P"] {
            assert_eq!(dynamic_call(text), None, "{text}");
        }
    }

    /// Which word behind a marker is none of those of the page (CALL Statements, cdz1742952471651 of Visual COBOL 12.0). Row OES-091.
    #[test]
    fn words_behind_markers_cdz1742952471651() {
        for (text, word) in [
            ("{call P(?, ? in, ? input, ? inout, ? out, ? output, ? cursor)}", None),
            ("{? = call P(K = ? out, 'x' foo)}", None),
            ("{call P(CAST(? AS INTEGER), ? + 1, '? foo')}", None),
            ("{call P()}", None),
            ("{call P(? foo)}", Some("FOO")),
            ("{call P(?, K = ? result, ?)}", Some("RESULT")),
            ("{call P(? in out)}", Some("OUT")),
            ("{call P(K => ? foo)}", Some("FOO")),
            ("{call P(K => ? out, L => ?, 1 > ? + 1)}", None),
            ("{call P(CAST(? AS INTEGER), ? foo)}", Some("FOO")),
        ] {
            assert_eq!(unread_way(text).as_deref(), word, "{text}");
        }
    }

    /// Which markers of a call in dynamic SQL get a value back (CALL Statements, cdz1742952471651 of Visual COBOL 12.0). Row ODY-083.
    #[test]
    fn markers_which_give_back_cdz1742952471651() {
        use HostWay::{In, InOut, Out, Result as Before};
        for (text, back) in [
            ("{call P(?, ? in, ? out, ? inout, ? output)}", vec![In, In, Out, InOut, Out]),
            ("{? = call P(?)}", vec![Before, In]),
            ("? = CALL P(A = ?)", vec![Before, In]),
            ("{call P('? out', ?)}", vec![In]),
            ("{call P()}", vec![]),
        ] {
            assert_eq!(marker_ways(text), back, "{text}");
        }
    }

    /// The call for PostgreSQL, CALL of a procedure and SELECT of a function ("CALL" and "Calling Functions", PostgreSQL
    /// documentation), and the column of each value which comes back (CALL, iaq1742951816041 of Visual COBOL 12.0): in the
    /// order of the declaration, which parameters by their names need not have. A row of other columns is not taken.
    #[test]
    fn calls_for_postgresql_iaq1742951816041() {
        let call = |text: &str| call_of(text, Server::PostgreSql).unwrap();
        let made = |text: &str, is_procedure: bool, casts: &[Option<(Option<&str>, String)>]| call(text).for_postgresql(is_procedure, &call(text).given(is_procedure, None), casts);
        let both = |text: &str| (made(text, true, &[]), made(text, false, &[]));
        assert_eq!(both("CALL S.P"), ("CALL S.P()".to_string(), "SELECT * FROM S.P()".to_string()));
        assert_eq!(both("CALL P(?, 'a, b', ? INOUT, ? OUT, F(1, ?))"), ("CALL P(?, 'a, b', ?, NULL, F(1, ?))".to_string(), "SELECT * FROM P(?, 'a, b', ?, F(1, ?))".to_string()));
        assert_eq!(both("CALL P(B = ? OUT, A = 4, C = 'X=Y')"), ("CALL P(B => NULL, A => 4, C => 'X=Y')".to_string(), "SELECT * FROM P(A => 4, C => 'X=Y')".to_string()));
        assert_eq!(both("EXECSP ? = S.P ?, 'x'").1, "SELECT * FROM S.P(?, 'x')");
        let columns = |text: &str, names: &[&str]| call(text).columns(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>());
        assert_eq!(columns("? = CALL P(?)", &["p"]), Ok(vec![0]));
        assert_eq!(columns("CALL P(?, ? INOUT, 4, ? OUT)", &["b", "t"]), Ok(vec![0, 1]));
        assert_eq!(columns("CALL P(T = ? OUT, A = ?, B = ? INOUT)", &["b", "t"]), Ok(vec![1, 0]));
        assert_eq!(columns("CALL P(? OUT, T = ? OUT, C = ? OUT)", &["b", "c", "t"]), Ok(vec![0, 2, 1]));
        for (text, names) in [("CALL P(? OUT)", &["b", "t"][..]), ("CALL P(? OUT, ? OUT)", &["b"]), ("CALL P(X = ? OUT)", &["b"]), ("CALL P(? OUT, B = ? OUT)", &["b", "t"]), ("? = CALL P(?)", &["b", "t"])] {
            let failed = columns(text, names).unwrap_err();
            assert!(failed.starts_with("the row in which PostgreSQL gives what comes back of P has the columns b"), "{text}: {failed}");
        }
        let casts = [Some((Some("numeric"), "integer".to_string())), None, Some((Some("real"), "bigint".to_string()))];
        assert_eq!(made("CALL P(?, ?, C = ? INOUT)", true, &casts), "CALL P(CAST(CAST(? AS numeric) AS integer), ?, C => CAST(CAST(? AS real) AS bigint))");
        assert_eq!(made("CALL P(? OUT, ?, ?)", false, &casts), "SELECT * FROM P(?, CAST(CAST(? AS real) AS bigint))");
        // To the types of the one routine of several which PostgreSQL chooses, a text and NULL too.
        let all = [Some((None, "text".to_string())), Some((Some("numeric"), "numeric".to_string())), Some((None, "date".to_string()))];
        assert_eq!(made("CALL P(?, ? OUT, '2026-12-26')", true, &all), "CALL P(CAST(? AS text), CAST(NULL AS numeric), CAST('2026-12-26' AS date))");
        assert_eq!(call("? = CALL P(?, 'a?', F(?, ?), ?)").markers(), [Some(1), None, None, Some(4)]);
        assert!(call_of("? = CALL P(? OUT)", Server::PostgreSql).unwrap_err().starts_with("the result of a call with a parameter which comes back too"));
        assert_eq!(call_of("? = CALL P(? OUT)", Server::SqlServer).map(|c| c.escape()), Ok("{? = call P(?)}".to_string()));
    }

    /// The parameters of a call and those of a routine of PostgreSQL ("pg_proc", "Calling Functions", PostgreSQL
    /// documentation), by place and by name, with defaults; IN, INOUT and OUT which differ are not taken (CALL,
    /// iaq1742951816041 of Visual COBOL 12.0).
    #[test]
    fn calls_and_routines_of_postgresql_iaq1742951816041() {
        let routine = |is_procedure: bool, modes: &str, defaults: usize| Routine {
            is_procedure,
            schema: "public".into(),
            is_void: false,
            is_set: false,
            column: None,
            defaults,
            parameters: modes.chars().zip('a'..).map(|(mode, name)| Declared { mode, name: name.to_string(), ..Declared::default() }).collect(),
        };
        let call = |text: &str| call_of(text, Server::PostgreSql).unwrap();
        let aligned = |text: &str, r: &Routine| call(text).aligned(r);
        let p = routine(true, "ibo", 0);
        assert_eq!(aligned("CALL P(?, ?, ?)", &p), Some(vec![0, 1, 2]));
        assert_eq!(aligned("CALL P(?, C = ? OUT, B = ? INOUT)", &p), Some(vec![0, 2, 1]));
        for text in ["CALL P(?, ?)", "CALL P(?, ?, ?, ?)", "CALL P(?, ?, X = ?)", "CALL P(?, ?, A = ?)", "? = CALL P(?, ?, ?)"] {
            assert_eq!(aligned(text, &p), None, "{text}");
        }
        assert_eq!(aligned("CALL P(?)", &routine(true, "ii", 1)), Some(vec![0]));
        assert_eq!(aligned("CALL P(?)", &routine(true, "iii", 1)), None);
        // VARIADIC takes one value or more, by their places only, and OUT may stand behind it.
        let v = routine(true, "ivo", 0);
        assert_eq!(aligned("CALL P(?, ? OUT)", &v), None);
        assert_eq!(aligned("CALL P(?, ?, ? OUT)", &v), Some(vec![0, 1, 2]));
        assert_eq!(aligned("CALL P(?, ?, ?, ?, ? OUT)", &v), Some(vec![0, 1, 1, 1, 2]));
        assert_eq!(aligned("CALL P(?, B = ?, C = ? OUT)", &v), None);
        assert_eq!(aligned("CALL P(?)", &routine(true, "iv", 0)), None);
        assert_eq!(aligned("CALL P(?)", &routine(true, "iiv", 1)), None);
        // One with a default may be left out.
        assert_eq!(aligned("CALL P(?, ? OUT)", &routine(true, "biv", 1)), Some(vec![0, 1]));
        assert_eq!(aligned("CALL P(?)", &routine(true, "iiv", 2)), Some(vec![0]));
        assert_eq!(aligned("CALL P(?, ? OUT)", &routine(true, "ivo", 1)), None);
        // A function with its OUT parameters or without them, whose row is then its result set.
        let f = routine(false, "oi", 0);
        assert_eq!((aligned("CALL F(? OUT, ?)", &f), aligned("CALL F(?)", &f), aligned("? = CALL F(?)", &f)), (Some(vec![0, 1]), Some(vec![1]), Some(vec![1])));
        let agrees = |text: &str, r: &Routine| call(text).agrees(r, &aligned(text, r).unwrap(), false);
        assert_eq!(agrees("CALL P(?, ? INOUT, ? OUT)", &p), Ok(()));
        assert_eq!(agrees("? = CALL F(?)", &f), Ok(()));
        assert_eq!(agrees("CALL F(?)", &routine(false, "b", 0)), Ok(()));
        // OUT for INOUT, as the example of the page has it, and INOUT for OUT: NULL for both, and no place in a function for the second.
        assert_eq!(agrees("CALL P(?, ? OUT, ? INOUT)", &p), Ok(()));
        let given = |text: &str, r: &Routine| call(text).given(r.is_procedure, Some((r, &aligned(text, r).unwrap())));
        assert_eq!(given("CALL P(?, ? OUT, ? INOUT)", &p), [Given::Value, Given::Null, Given::Null]);
        assert_eq!(given("CALL F(?, ? OUT, ? INOUT)", &routine(false, "ibo", 0)), [Given::Value, Given::Null, Given::Nothing]);
        // A cursor may send an INOUT parameter only, and the columns are those of the declaration.
        let sent = call("CALL P(?, 4, ? OUT)");
        assert_eq!((sent.agrees(&p, &[0, 1, 2], true), sent.columns_of(&p, &[0, 1, 2])), (Ok(()), (vec![1], 2)));
        // OUT of EXECSP is that of CALL.
        assert_eq!((agrees("EXECSP P ?, ? OUT, ? OUT", &p), given("EXECSP P ?, ? OUT, ? OUT", &p)), (Ok(()), vec![Given::Value, Given::Null, Given::Null]));
        assert!(call("CALL P(?, ? INOUT, 4)").agrees(&p, &[0, 1, 2], true).is_err());
        assert_eq!(call("CALL P(C = ? OUT, A = ?, B = ? OUT)").columns_of(&p, &[2, 0, 1]), (vec![1, 0], 2));
        for (text, r, why) in [
            ("CALL P(?, ?, ? OUT)", &p, "the parameter b of P, which is INOUT in the database and IN in the call"),
            ("CALL P(? OUT, ? INOUT, ? OUT)", &p, "the parameter a of P, which is IN in the database and OUT in the call"),
            ("CALL P(?, ? INOUT, 4)", &p, "the parameter c of P, which is OUT in the database and IN in the call"),
            ("CALL P(?, 4, ? OUT)", &p, "the parameter b of P, which is INOUT in the database and IN in the call"),
            ("EXECSP P ?, ?, ? OUT", &p, "the parameter b of P, which is INOUT in the database and IN in the call"),
            ("? = CALL F(?)", &routine(false, "ioo", 0), "the host variable of the result of F, which gives 2 values"),
        ] {
            let failed = agrees(text, r).unwrap_err();
            assert!(failed.starts_with(why), "{text}: {failed}");
        }
    }

    /// Which of several routines of a name PostgreSQL chooses for a call, by "Function Type Resolution" (10.3 of the PostgreSQL
    /// documentation), with the implicit casts of "pg_cast": the parameters of a type which is known, those of an open one and
    /// numbers of the integer type of their digits (uie1742952528511 of Visual COBOL 12.0). A call for which the rules do not
    /// tell it here gives none, and then the names of the columns of its row have to (CALL, iaq1742951816041).
    #[test]
    fn routines_which_postgresql_chooses_iaq1742951816041_uie1742952528511() {
        // The types, each with those which it accepts besides itself, its category, and whether it is preferred.
        let declared = |(mode, name, of_type): (char, &str, &str)| {
            let (accepts, category, is_preferred): (&[&str], char, bool) = match of_type {
                "smallint" => (&[], 'N', false),
                "integer" => (&["smallint"], 'N', false),
                "bigint" => (&["smallint", "integer"], 'N', false),
                "numeric" => (&["smallint", "integer", "bigint"], 'N', false),
                "double precision" => (&["smallint", "integer", "bigint", "numeric", "real"], 'N', true),
                "text" => (&["bpchar", "character varying"], 'S', true),
                "character varying" => (&["bpchar", "text"], 'S', false),
                "date" => (&[], 'D', false),
                "bytea" => (&[], 'U', false),
                _ => return Declared { mode, name: name.to_string(), ..Declared::default() },
            };
            let accepts = accepts.iter().copied().chain([of_type]).map(str::to_string).collect();
            Declared { mode, name: name.to_string(), of_type: Some(of_type.to_string()), accepts: Some(accepts), category, is_preferred }
        };
        let routine = |is_procedure: bool, parameters: &[(char, &str, &str)]| Routine {
            is_procedure,
            schema: "public".into(),
            is_void: false,
            is_set: false,
            column: None,
            defaults: 0,
            parameters: parameters.iter().copied().map(declared).collect(),
        };
        let number = |digits: Option<u32>| Param { value: Some("1".into()), number: true, fixed: false, raw: None, whole: digits.map(|digits| Whole { digits, is_integer: false }) };
        // COMP-5 and COMP.
        let integer = |digits: u32| Param { whole: Some(Whole { digits, is_integer: true }), ..number(None) };
        let text = Param { value: Some("1".into()), number: false, fixed: true, raw: None, whole: None };
        let choice = |call: &str, routines: &[Routine], params: &[Param]| {
            let call = call_of(call, Server::PostgreSql).unwrap();
            let fitting: Vec<Fitting> = routines.iter().map(|r| (r, call.aligned(r).unwrap())).collect();
            call.choice(&fitting, &call.own(params))
        };
        // The exact type first: the call of T0685, whose OUT is for a parameter which is IN there.
        let ways = [routine(true, &[('i', "a", "text"), ('o', "b", "numeric")]), routine(true, &[('b', "a", "numeric"), ('i', "b", "numeric")])];
        assert_eq!(choice("CALL P(?, ? OUT)", &ways, &[number(None), number(None)]), Some(1));
        assert_eq!(choice("CALL P(?, ? OUT)", &ways, &[text.clone(), number(None)]), Some(0));
        let call = call_of("CALL P(?, ? OUT)", Server::PostgreSql).unwrap();
        assert!(call.agrees(&ways[1], &[0, 1], false).unwrap_err().starts_with("the parameter a of P, which is INOUT in the database and IN in the call"));
        // Where a number is taken as numeric, that is the choice; else as the integer type of its digits, none for decimals.
        let of = |types: &[&str]| types.iter().map(|t| routine(true, &[('i', "a", *t)])).collect::<Vec<_>>();
        for (types, param, chosen) in [
            (&["integer", "numeric"][..], number(Some(9)), Some(1)),
            (&["integer", "text"], number(Some(9)), Some(0)),
            (&["integer", "text"], number(Some(4)), Some(0)),
            (&["text", "bigint"], number(Some(18)), Some(1)),
            (&["integer", "text"], number(Some(18)), None),
            (&["integer", "text"], number(None), None),
            (&["integer", "bigint"], number(Some(9)), Some(0)),
            // SMALLINT goes to both, and neither is better: PostgreSQL has an error.
            (&["integer", "bigint"], number(Some(4)), None),
            (&["integer", "bigint"], integer(4), None),
            // Those which the pages have for an integer type are of that first, and numeric where it does not tell the routine.
            (&["integer", "numeric"], integer(9), Some(0)),
            (&["smallint", "numeric"], integer(4), Some(0)),
            (&["bigint", "numeric"], integer(18), Some(0)),
            (&["integer", "numeric"], integer(4), Some(1)),
            (&["numeric", "text"], integer(9), Some(0)),
            (&["numeric", "double precision"], integer(9), Some(1)),
            (&["numeric", "double precision"], number(Some(9)), Some(0)),
            // Step 4.d, the preferred type, and 4.e, the category of strings and its preferred type.
            (&["double precision", "text"], number(None), Some(0)),
            (&["numeric", "text"], text.clone(), Some(1)),
            (&["text", "character varying"], Param { fixed: false, ..text.clone() }, None),
            (&["date", "numeric"], text.clone(), None),
            // A pseudo-type.
            (&["integer", "anyelement"], number(Some(9)), None),
            (&["bytea", "text"], Param { raw: Some(Raw::VarBinary(vec![0])), ..text.clone() }, None),
            // Bytes, which only the type left open would send to text: what the server says is the answer.
            (&["integer", "text"], Param { raw: Some(Raw::VarBinary(vec![0])), ..text.clone() }, None),
        ] {
            assert_eq!(choice("CALL P(?)", &of(types), &[param.clone()]), chosen, "{types:?} {param:?}");
        }
        // Constants ("Constants", 4.1.2), and expressions, whose type is not known here.
        for (value, types, chosen) in [
            ("4", ["integer", "numeric"], Some(0)),
            ("-4", ["integer", "numeric"], Some(0)),
            ("3000000000", ["integer", "bigint"], Some(1)),
            ("4.5", ["integer", "numeric"], Some(1)),
            ("'4'", ["integer", "text"], Some(1)),
            ("NULL", ["integer", "text"], Some(1)),
            ("4 + 1", ["integer", "text"], None),
            ("'a' || 'b'", ["integer", "text"], None),
        ] {
            assert_eq!(choice(&format!("CALL P({value})"), &of(&types), &[]), chosen, "{value} {types:?}");
        }
        // The open one: step 4.e, the preferred type of its category, and 4.f, the type of the others.
        let two = [routine(true, &[('i', "a", "numeric"), ('i', "b", "numeric")]), routine(true, &[('i', "a", "numeric"), ('i', "b", "double precision")])];
        assert_eq!(choice("CALL P(?, NULL)", &two, &[number(None)]), Some(1));
        let two = [routine(true, &[('i', "a", "numeric"), ('i', "b", "integer")]), routine(true, &[('i', "a", "numeric"), ('i', "b", "numeric")])];
        assert_eq!(choice("CALL P(?, NULL)", &two, &[number(None)]), Some(1));
        // A procedure and a function alike; one with OUT parameters has other places. VARIADIC only where no other is the same.
        let both = [routine(true, &[('i', "a", "text")]), routine(false, &[('i', "a", "numeric")])];
        assert_eq!((choice("CALL P(?)", &both, &[number(None)]), choice("CALL P(?)", &both, &[text.clone()])), (Some(1), Some(0)));
        let both = [routine(true, &[('i', "a", "text"), ('o', "b", "text")]), routine(false, &[('i', "a", "numeric"), ('o', "b", "numeric")])];
        assert_eq!(choice("CALL P(?, ? OUT)", &both, &[number(None), number(None)]), None);
        let mut variadic = [routine(false, &[('v', "a", "numeric")]), routine(false, &[('i', "a", "numeric")])];
        assert_eq!(choice("CALL P(?)", &variadic, &[number(None)]), Some(1));
        variadic[0].schema = "other".into();
        assert_eq!(choice("CALL P(?)", &variadic, &[number(None)]), None);
        // Beside VARIADIC the types tell the routine too, and where they do not, it is the one without VARIADIC.
        let one = call_of("CALL P(?)", Server::PostgreSql).unwrap();
        let of_one = |routines: &[Routine], own: Option<Own>| one.chosen(&routines.iter().map(|r| (r, vec![0])).collect::<Vec<_>>(), own.map(|own| [own]).as_ref().map(|own| &own[..]));
        let chosen = |routines: &[Routine], param: Param| of_one(routines, Some(Own::of_param(&param)));
        let with = |of_type: &str| [routine(false, &[('v', "a", "numeric")]), routine(false, &[('i', "a", of_type)])];
        assert_eq!(chosen(&with("integer"), integer(9)), Some(1));
        assert_eq!(chosen(&with("integer"), number(Some(9))), Some(0));
        assert_eq!(chosen(&with("double precision"), number(None)), Some(0));
        assert_eq!(chosen(&with("text"), number(Some(9))), Some(0));
        assert_eq!(chosen(&with("text")[1..], number(Some(9))), Some(0));
        assert_eq!(chosen(&[routine(false, &[('v', "a", "any")]), routine(false, &[('i', "a", "integer")])], number(None)), Some(1));
        assert_eq!(chosen(&of(&["integer", "text"]), number(Some(9))), Some(0));
        assert_eq!((of_one(&with("text"), None), of_one(&with("text"), Some(Own::Expression))), (Some(1), None));
        assert_eq!(chosen(&[], number(None)), None);
        // P(IN VARCHAR, INOUT VARCHAR) beside P(INOUT TEXT, VARIADIC TEXT[]): text is preferred.
        let strings = [routine(true, &[('i', "a", "character varying"), ('b', "b", "character varying")]), routine(true, &[('b', "a", "text"), ('v', "b", "text")])];
        let two = call_of("CALL P(?, ? INOUT)", Server::PostgreSql).unwrap();
        let fitting: Vec<Fitting> = strings.iter().map(|r| (r, two.aligned(r).unwrap())).collect();
        assert_eq!(two.chosen(&fitting, Some(&two.own(&[text.clone(), text.clone()]))), Some(1));
        // The casts: of the only routine only numbers, beside others all, and whether no other can run then.
        let cast = |own: Option<&'static str>, to: &str| Some((own, to.to_string()));
        let out = call_of("CALL P(?, ? OUT)", Server::PostgreSql).unwrap();
        let pinned = |routines: &[Routine], params: &[Param]| {
            let chosen = (&routines[0], out.aligned(&routines[0]).unwrap());
            out.pinned(routines, &chosen, &out.given(routines[0].is_procedure, Some((&routines[0], &chosen.1))), Some(&out.own(params)))
        };
        let given_back = |of_type: &str| routine(false, &[('i', "a", of_type), ('o', "b", "numeric")]);
        let bytes = Param { raw: Some(Raw::VarBinary(vec![0])), ..text.clone() };
        assert_eq!(pinned(&[given_back("text")], &[text.clone(), number(None)]), (vec![None, None], true));
        assert_eq!(pinned(&[given_back("integer")], &[integer(9), number(None)]), (vec![cast(Some("numeric"), "integer"), None], true));
        // F(IN VARCHAR, OUT NUMERIC) beside F(TEXT), which PostgreSQL would prefer: only the value of the first is sent.
        let beside = |of_type: &str| [given_back(of_type), routine(false, &[('i', "a", "text")])];
        assert_eq!(pinned(&beside("character varying"), &[text.clone(), number(None)]), (vec![cast(None, "character varying"), cast(None, "numeric")], true));
        // A pseudo-type, bytes for a text, and another schema with the same types.
        assert_eq!(pinned(&beside("anyelement"), &[text.clone(), number(None)]), (vec![None, cast(None, "numeric")], false));
        assert_eq!(pinned(&beside("character varying"), &[bytes, number(None)]), (vec![None, cast(None, "numeric")], false));
        let mut same = [given_back("text"), routine(false, &[('v', "a", "text")])];
        assert!(pinned(&same, &[text.clone(), number(None)]).1);
        same[1].schema = "other".into();
        assert!(!pinned(&same, &[text.clone(), number(None)]).1);
        // Then the candidates are those too which only take what is sent.
        let mut several = beside("anyelement");
        let fitting = [(&several[0], vec![0, 1])];
        let found = out.candidates(&several, &fitting, &out.given(false, Some((&several[0], &[0, 1]))), false, false);
        assert_eq!((found.len(), found[0].columns.clone()), (2, Ok(vec![0])));
        assert!(found[1].columns.as_ref().unwrap_err().contains("has other parameters than the call"));
        assert!(out.columns_among(&found, &["b".to_string()]).unwrap_err().contains("does not tell which of them PostgreSQL chooses"));
        // The result of a function has a column of its name, where it is not of a composite type.
        several[1].column = Some("p".into());
        let fitting = [(&several[0], vec![0, 1])];
        let found = out.candidates(&several, &fitting, &out.given(false, Some((&several[0], &[0, 1]))), false, false);
        assert_eq!(out.columns_among(&found, &["b".to_string()]), Ok(vec![0]));
        assert!(out.columns_among(&found, &["p".to_string()]).unwrap_err().contains("has other parameters than the call"));
        // Beside another routine a value is cast only where the parameter takes it, or where its type is open.
        let integers = [routine(false, &[('i', "a", "integer")]), routine(false, &[('i', "a", "integer"), ('i', "b", "integer")])];
        for (value, param, expected) in [
            ("4.5", None, None),
            ("4", None, cast(None, "integer")),
            ("'4'", None, cast(None, "integer")),
            ("NULL", None, cast(None, "integer")),
            ("? + 0.5", Some(integer(4)), None),
            ("?", Some(text.clone()), None),
            ("?", Some(number(None)), cast(Some("numeric"), "integer")),
        ] {
            let call = call_of(&format!("CALL P({value})"), Server::PostgreSql).unwrap();
            let params: Vec<Param> = param.into_iter().collect();
            let pinned = call.pinned(&integers, &(&integers[0], vec![0]), &[Given::Value], Some(&call.own(&params)));
            assert_eq!(pinned, (vec![expected], true), "{value}");
        }
        assert!(out.columns_among(&[], &["b".to_string()]).unwrap_err().ends_with("which is a defect of Cobaltite"));
        // Not known: the names of the row tell the routine, or the call is refused.
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let candidates: Vec<Candidate> = [&ways[0], &ways[1]].map(|r| call.candidate(r, &[0, 1], false)).into();
        assert_eq!(call.columns_among(&candidates, &names(&["b"])), Ok(vec![0]));
        assert!(call.columns_among(&candidates, &names(&["a"])).unwrap_err().starts_with("the parameter a of P, which is INOUT"));
        assert!(call.columns_among(&candidates, &names(&["c"])).unwrap_err().contains("does not tell which of them PostgreSQL chooses"));
        let same = [candidates[0].clone(), Candidate { names: names(&[""]), ..candidates[1].clone() }];
        assert!(call.columns_among(&same, &names(&["b"])).unwrap_err().contains("does not tell which of them PostgreSQL chooses"));
    }

    /// SQLSTATE class 01 is SQLCODE 1, other classes but IM -10000, and IM is not known
    /// (fne1742952527671 of the messages of Visual COBOL 12.0, HRDBRHESQL16 of 11.0).
    #[test]
    fn sqlcode_of_sqlstate_fne1742952527671() {
        assert_eq!(sqlcode_of("00000"), Some(0));
        assert_eq!(sqlcode_of("01004"), Some(1));
        assert_eq!(sqlcode_of("01S03"), Some(1));
        assert_eq!(sqlcode_of("23505"), Some(-10000));
        assert_eq!(sqlcode_of("42000"), Some(-10000));
        assert_eq!(sqlcode_of("42P01"), Some(-10000));
        assert_eq!(sqlcode_of("08001"), Some(-10000));
        assert_eq!(sqlcode_of("IM002"), None);
    }

    /// SQL_ERROR is -10000 with "The first error message returned by the ODBC call SQLError"
    /// (hqm1742952528237 of the messages of Visual COBOL 12.0): the first record of an error, past
    /// warnings before it; none is "Unable to retrieve ODBC error"; IM, and records without an
    /// error, are refused (fne1742952527671).
    #[test]
    fn first_error_message_of_sqlerror_hqm1742952528237() {
        let d = |state: &str, message: &str| Diagnostic { state: state.into(), message: message.into(), ..Diagnostic::default() };
        assert_eq!(error_of(&[]), Ok(None));
        let records = [d("23505", "duplicate"), d("42000", "second")];
        assert_eq!(error_of(&records), Ok(Some((-10000, &records[0]))));
        let records = [d("01004", "cut"), d("01S02", "changed"), d("42P01", "no table")];
        assert_eq!(error_of(&records), Ok(Some((-10000, &records[2]))));
        let e = error_of(&[d("01004", "cut"), d("IM001", "no function")]).unwrap_err();
        assert!(e.starts_with("not supported: SQLSTATE IM001 of class IM") && e.contains("fne1742952527671"), "{e}");
        let e = error_of(&[d("01004", "cut"), d("00000", "")]).unwrap_err();
        assert!(e.contains("diagnostic records, of SQLSTATE 01004, 00000, have no error") && e.contains("hqm1742952528237"), "{e}");
    }

    /// The names of SET OPTION APPLICATION and HOST go into the connection string of CONNECT by the keywords of the driver of
    /// each server, "not supported by all ODBC drivers" otherwise (zao1742952516965 of Visual COBOL 12.0); one which has the
    /// keyword already is the point USQ102. With PostgreSQL the server gets it (`application_of_connect_through_odbc_zao1742952516965`
    /// of cobaltite-interp).
    #[test]
    fn application_and_host_of_set_option_zao1742952516965() {
        let client = |a: Option<&str>, h: Option<&str>| Client { application: a.map(Into::into), host: h.map(Into::into) };
        let both = client(Some("My App"), Some("WS;1"));
        assert_eq!(with_client("DSN=D", Server::SqlServer, &both), Ok("DSN=D;APP=My App;WSID={WS;1}".into()));
        assert_eq!(with_client("DSN=D;", Server::Db2, &both), Ok("DSN=D;ClientApplName=My App;ClientWrkStnName={WS;1}".into()));
        assert_eq!(with_client("DSN=D", Server::PostgreSql, &client(Some("It's"), None)), Ok("DSN=D;pqopt={application_name='It\\'s'}".into()));
        for server in [Server::SqlServer, Server::Db2, Server::PostgreSql, Server::MySql] {
            assert_eq!(with_client("DSN=D;app=X", server, &Client::default()), Ok("DSN=D;app=X".into()));
        }
        for (server, client, option) in [(Server::PostgreSql, client(None, Some("H")), "HOST"), (Server::MySql, client(Some("A"), None), "APPLICATION"), (Server::MySql, client(None, Some("H")), "HOST")] {
            let Err(NoClient::NotTaken(why)) = with_client("DSN=D", server, &client) else { panic!("{server:?} {option}") };
            assert!(why.contains(&format!("no keyword of the connection string for SET OPTION {option}")) && why.contains("zao1742952516965"), "{why}");
        }
        assert_eq!(with_client("DSN=D;app=X", Server::SqlServer, &both), Err(NoClient::Twice("APP")));
        assert_eq!(with_client("DSN=D;Wsid = X", Server::SqlServer, &both), Err(NoClient::Twice("WSID")));
        assert_eq!(with_client("DSN=D;PQOPT={x=1}", Server::PostgreSql, &client(Some("A"), None)), Err(NoClient::Twice("pqopt")));
        // One in a value in braces is not a keyword.
        assert_eq!(keywords("DSN=D;PWD={a;}}APP=b};UID=u"), ["DSN", "PWD", "UID"]);
        assert_eq!(last_literal("SET OPTION APPLICATION='It''s'"), Some("It's".into()));
        assert_eq!(last_literal("SET OPTION APPLICATION A"), None);
    }

    /// The row of a record where the driver executes one set of the elements of host tables after the other (ROW_NUMBER of GET
    /// DIAGNOSTICS, "useful with multi-row operations such as insert statements using parameter arrays", ykl1742952515265 of
    /// Visual COBOL 12.0).
    #[test]
    fn row_of_a_record_of_host_tables_ykl1742952515265() {
        let of = |row| Diagnostic { row, column: Some(2), ..Diagnostic::default() }.of_row(3);
        assert_eq!((of(Some(1)).row, of(Some(1)).column), (Some(4), Some(2)));
        assert_eq!((of(Some(-2)).row, of(Some(-1)).row, of(None).row), (Some(-2), Some(-1), None));
    }

    /// SQL_SUCCESS_WITH_INFO: +1 with the first warning of class 01; class IM and others refused
    /// (fne1742952527671).
    #[test]
    fn warning_of_success_with_info_fne1742952527671() {
        let d = |state: &str, message: &str| Diagnostic { state: state.into(), message: message.into(), ..Diagnostic::default() };
        assert_eq!(warning_of(&[]), Ok(None));
        assert_eq!(warning_of(&[d("00000", "")]), Ok(None));
        let records = [d("00000", ""), d("01004", "cut"), d("IM001", "no function")];
        assert_eq!(warning_of(&records), Ok(Some(&records[1])));
        let e = warning_of(&[d("IM001", "no function")]).unwrap_err();
        assert!(e.starts_with("not supported: SQLSTATE IM001 of class IM") && e.contains("fne1742952527671"), "{e}");
        let e = warning_of(&[d("42000", "odd")]).unwrap_err();
        assert!(e.contains("SQL_SUCCESS_WITH_INFO of the driver with SQLSTATE 42000, which is not of a warning"), "{e}");
    }

    /// The SQLVAR of each SQL type of ODBC (SQLDA データ構造体 HRDBRHESQL18, DESCRIBE HRDBRHESQL0C and
    /// BKDBDBDATAS022 of Visual COBOL 11.0; DESCRIBEDTCHAR GUID-158F8CE2, DESCRIBEDTREC GUID-D9FDAD96,
    /// DESCRIBEVARCHAR49 GUID-AE7E4012, DESCRIBEVARCHARPICX GUID-56744C9F), what is left open (USQ074),
    /// and what is not done yet; the places are tested with PostgreSQL (`describe_through_odbc_hrdbrhesql0c`,
    /// `describe_through_odbc_usq074_usq075` of cobaltite-interp).
    #[test]
    fn sqlvars_of_odbc_types_hrdbrhesql18() {
        let c = |sql_type: i16, size: u64, digits: i16, nullable: Option<bool>| Described { name: "C".into(), sql_type, size, digits, nullable };
        let of = |sql_type, size, digits, nullable, dt_char, varchar49| {
            let v = sqlvar_of(&c(sql_type, size, digits, nullable), dt_char, varchar49).unwrap();
            (v.sqltype, v.sqllen, v.precision_scale, v.open.len())
        };
        assert_eq!(of(-6, 3, 0, Some(false), false, false), (502, 1, None, 0));
        assert_eq!(of(5, 5, 0, Some(true), false, false), (501, 2, None, 0));
        assert_eq!(of(4, 10, 0, Some(false), false, false), (496, 4, None, 0));
        assert_eq!(of(3, 7, 2, Some(true), false, false), (485, 7 * 256 + 2, Some((7, 2)), 0));
        assert_eq!(of(2, 9, 0, Some(false), false, false), (484, 9 * 256, Some((9, 0)), 0));
        assert_eq!(of(1, 5, 0, Some(false), false, false), (452, 5, None, 0));
        assert_eq!(of(12, 20, 0, Some(true), false, false), (453, 20, None, 0));
        assert_eq!(of(12, 20, 0, Some(false), false, true), (448, 20, None, 0));
        assert_eq!(of(-5, 19, 0, Some(false), false, false), (492, 8, None, 1));
        assert_eq!(of(-1, 1000, 0, Some(false), false, false), (408, 1000, None, 1));
        assert_eq!(of(-9, 4, 0, Some(true), false, false), (1091, 4, None, 1));
        assert_eq!(of(7, 7, 0, Some(false), false, false), (482, 4, None, 1));
        assert_eq!(of(8, 15, 0, Some(false), false, false), (480, 8, None, 1));
        assert_eq!(of(91, 10, 0, Some(false), false, false), (386, 6, None, 1));
        assert_eq!(of(91, 10, 0, Some(false), true, false), (384, 10, None, 1));
        assert_eq!(of(92, 8, 0, Some(true), false, false), (391, 6, None, 1));
        assert_eq!(of(93, 26, 6, Some(false), false, false), (394, 16, None, 1));
        assert_eq!(of(93, 26, 6, Some(false), true, false), (392, 26, None, 1));
        assert_eq!(of(4, 10, 0, None, false, false), (497, 4, None, 1));
        assert_eq!(sqlvar_of(&c(-3, 4, 0, Some(true)), false, false).unwrap_err(), "not supported with a database through ODBC yet: DESCRIBE of the column C, a binary column");
        assert_eq!(sqlvar_of(&c(-11, 36, 0, Some(true)), false, false).unwrap_err(), "not supported with a database through ODBC yet: DESCRIBE of the column C, of the SQL type -11 of ODBC, which has no SQLTYPE here");
        assert!(sqlvar_of(&c(1, 40000, 0, Some(true)), false, false).unwrap_err().contains("of 40000 characters, more than SQLLEN PIC S9(4) COMP-5 holds"));
        assert!(sqlvar_of(&c(2, 300, 0, Some(true)), false, false).unwrap_err().contains("whose precision 300 or scale 0 does not go into a byte of SQLLEN"));
        assert_eq!(sqlname_of(&c(4, 10, 0, None), 3), "C");
        assert_eq!(sqlname_of(&Described { name: String::new(), ..c(4, 10, 0, None) }, 3), "3");
    }

    /// The connections of the messages of USQ055 and USQ058, by what they may have changed; the
    /// places are tested with PostgreSQL (`a_run_which_ends_in_a_transaction_through_odbc_usq055`,
    /// `connect_reset_with_changes_through_odbc_usq058` of cobaltite-interp).
    #[test]
    fn uncommitted_of_the_connections_odbc_usq055() {
        let c = |n: &str, c: Changes| (n.to_string(), c);
        assert_eq!(uncommitted(&[c("C2", Changes::Surely)]), "changes which no COMMIT or ROLLBACK ended, on the connection C2");
        assert_eq!(uncommitted(&[c("A", Changes::Surely), c("B", Changes::Surely)]), "changes which no COMMIT or ROLLBACK ended, on the connections A, B");
        let both = uncommitted(&[c("A", Changes::Maybe), c("B", Changes::Surely)]);
        assert!(both.starts_with("changes which no COMMIT or ROLLBACK ended, on the connection B, and statements which no COMMIT or ROLLBACK ended and which may have changed rows, on the connection A, as a query"), "{both}");
        assert_eq!(
            uncommitted(&[c("A", Changes::WroteOrLocked)]),
            "statements which no COMMIT or ROLLBACK ended and which wrote or locked rows, on the connection A, as PostgreSQL gives a transaction its id when it first writes or locks a row (SELECT ... FOR UPDATE), and cannot be asked which"
        );
    }

    /// A `?` in quotes is none, and a text stays open. That the routine described is the one which runs is tested with
    /// PostgreSQL (`routines_not_known_before_the_call_through_odbc_iaq1742951816041` of cobaltite-interp).
    #[test]
    fn types_of_parameters_in_a_call_of_postgresql_iaq1742951816041() {
        let param = |value: &str, number: bool, raw: Option<Raw>| Param { value: Some(value.into()), number, fixed: true, raw, whole: None };
        let params = [param("1", true, None), param("X", false, None), param("", false, Some(Raw::VarBinary(vec![65]))), param("", false, Some(Raw::Real(1.5)))];
        assert_eq!(typed("CALL P(? + 0, '?', UPPER(?), ?, ?)", &params), "CALL P(CAST(? AS numeric) + 0, '?', UPPER(?), CAST(? AS bytea), CAST(? AS real))");
    }

    /// The types of parameters for which DETECTDATE=SERVER translates a date (xcz1742952523748 of Visual COBOL 12.0): those of ODBC 3 and 2
    /// for a date, a time and a timestamp, not those of characters; one which is none of ODBC is not known.
    #[test]
    fn types_of_dates_xcz1742952523748() {
        for t in [9, 10, 11, 91, 92, 93] {
            assert_eq!(is_datetime_type(t), Some(true), "{t}");
        }
        for t in [1, 12, -1, -9, 4, 3, -3, 101] {
            assert_eq!(is_datetime_type(t), Some(false), "{t}");
        }
        assert_eq!((is_datetime_type(0), is_datetime_type(1000)), (None, None));
    }

    /// DISCONNECT with each operand of its page (iij1742952484981 of Enterprise Developer 12.0): a word in either case; a literal
    /// and a host variable are names, also 'ALL' and 'CURRENT'; more than one word, which the grammar takes as ALL SQL, is an error.
    #[test]
    fn forms_of_disconnect_iij1742952484981() {
        let host: HostText<'_> = &|name| match name {
            "H" => Ok("c1   ".into()),
            "ALL-OF" => Ok("ALL".into()),
            _ => Err(format!("the host variable {name} of DISCONNECT is NULL")),
        };
        let form = |t: &str| disconnect_form(t, host);
        let named = |n: &str| Ok(Reset::Named(n.to_string()));
        for t in ["DISCONNECT", "disconnect current", "DISCONNECT CURRENT"] {
            assert_eq!(form(t), Ok(Reset::Current), "{t}");
        }
        for t in ["DISCONNECT ALL", "disconnect all"] {
            assert_eq!(form(t), Ok(Reset::All), "{t}");
        }
        for t in ["DISCONNECT DEFAULT", "disconnect default"] {
            assert_eq!(form(t), Ok(Reset::Default), "{t}");
        }
        for (t, name) in [
            ("DISCONNECT c1", "C1"),
            ("DISCONNECT 'c1'", "C1"),
            ("DISCONNECT \"C1 \"", "C1"),
            ("DISCONNECT :H", "C1"),
            ("DISCONNECT 'ALL'", "ALL"),
            ("DISCONNECT 'CURRENT'", "CURRENT"),
            ("DISCONNECT 'default'", "DEFAULT"),
            ("DISCONNECT :ALL-OF", "ALL"),
            ("DISCONNECT : H", "C1"),
            ("DISCONNECT :H:I", "C1"),
            ("DISCONNECT :H INDICATOR :I", "C1"),
        ] {
            assert_eq!(form(t), named(name), "{t}");
        }
        assert_eq!(form("DISCONNECT :N:I"), Err("the host variable N of DISCONNECT is NULL".into()));
        assert!(form("DISCONNECT ALL SQL").unwrap_err().starts_with("DISCONNECT with more than one word behind it, as the page has only a name, ALL, CURRENT or DEFAULT"));
    }

    /// What a text of dynamic SQL cannot have (PREPARE, jmt1742952515913 of Visual COBOL 12.0;
    /// EXECUTE IMMEDIATE, ezh1742952515167), and its parameter markers (EXECUTE, xhp1742952515067):
    /// not in quotes, and a cast of PostgreSQL is no host variable. The places are tested with
    /// PostgreSQL (`dynamic_sql_through_odbc_usq064` of cobaltite-interp).
    #[test]
    fn texts_of_dynamic_sql_jmt1742952515913_ezh1742952515167() {
        assert_eq!(markers("INSERT INTO T VALUES (?, '?', ?) -- ?"), 2);
        assert!(not_allowed("INSERT INTO T VALUES (?, 'a:b', 1::INT)", true, false).is_empty());
        assert_eq!(not_allowed("SELECT A INTO B FROM T", true, false), ["SELECT INTO"]);
        assert_eq!(not_allowed("WITH X AS (SELECT 1 AS K) SELECT K INTO B FROM X", true, false), ["SELECT INTO"]);
        assert!(not_allowed("WITH X AS (SELECT 1 AS K) INSERT INTO T SELECT K FROM X", true, false).is_empty());
        assert_eq!(not_allowed("DELETE FROM T WHERE K = :K", true, false), ["a host variable"]);
        assert_eq!(not_allowed("DELETE FROM T /* all */", true, false), ["a comment"]);
        assert!(not_allowed("DELETE FROM T -- all", false, true).is_empty());
        assert!(not_allowed("DELETE FROM T WHERE A = '--'", true, false).is_empty());
        assert_eq!(not_allowed("DELETE FROM T WHERE K = ?", false, true), ["a parameter marker"]);
        assert_eq!(not_allowed("SELECT :A INTO :B -- x", true, true), ["SELECT INTO", "a host variable", "a comment"]);
    }

    #[test]
    fn markers_for_the_driver() {
        assert_eq!(with_markers("INSERT INTO T VALUES (:1, ':2', :2)"), "INSERT INTO T VALUES (?, ':2', ?)");
        assert_eq!(with_markers("SELECT A FROM T WHERE B = :1 AND C = \"x:1\""), "SELECT A FROM T WHERE B = ? AND C = \"x:1\"");
        assert_eq!(with_markers("SELECT A::INT FROM T"), "SELECT A::INT FROM T");
    }

    /// A user or password with `;`, `=` or braces goes in braces, `}` doubled (SQLDriverConnect,
    /// ODBC 3 reference), so that it does not end the value or add a keyword.
    #[test]
    fn user_and_password_in_braces_bcj1764777205979() {
        assert_eq!(attribute("Secret"), "Secret");
        assert_eq!(attribute("a;DSN=x"), "{a;DSN=x}");
        assert_eq!(attribute("p}w{"), "{p}}w{}");
        let host: HostText<'_> = &|_: &str| Ok("u.p;w=1".into());
        assert_eq!(connect_form("CONNECT TO 'PG1' USER :U", host, None, Server::PostgreSql), to("DSN=PG1;UID=u;PWD={p;w=1}", "DEFAULT", false));
    }

    /// The name of SET CONNECTION: a name, in quotes or not, DEFAULT, or the text of a host variable,
    /// upper case as CONNECT keeps it (SET CONNECTION, yfj1742952516683 of Visual COBOL 12.0).
    #[test]
    fn names_of_set_connection_yfj1742952516683() {
        let host: HostText<'_> = &|name: &str| if name.eq_ignore_ascii_case("H") { Ok("c2  ".into()) } else { Err(format!("no {name}")) };
        assert_eq!(set_connection("SET CONNECTION server1", host), Ok("SERVER1".into()));
        assert_eq!(set_connection("SET CONNECTION 'Srv'", host), Ok("SRV".into()));
        assert_eq!(set_connection("SET CONNECTION DEFAULT", host), Ok("DEFAULT".into()));
        assert_eq!(set_connection("SET CONNECTION :H", host), Ok("C2".into()));
        assert_eq!(set_connection("SET CONNECTION", host).unwrap_err(), "SET CONNECTION without one name, DEFAULT or host variable came to run time, which the grammar does not take: a defect of Cobaltite");
    }


    fn to(connection: &str, name: &str, returning: bool) -> Result<Connect, String> {
        Ok(Connect::To { connection: connection.into(), name: name.into(), returning })
    }

    /// The forms of CONNECT, as the driver gets them (CONNECT, bcj1764777205979 of Visual COBOL 12.0).
    #[test]
    fn forms_of_connect_bcj1764777205979() {
        let host: HostText<'_> = &|name: &str| match name.to_uppercase().as_str() {
            "SVR" => Ok("PG9".into()),
            "USR" => Ok("app.Secret".into()),
            _ => Err(format!("no {name}")),
        };
        let form = |t: &str| connect_form(t, host, Some("D0"), Server::PostgreSql);
        // 1: TO [ds] [AS name] USER [u[.p]], with literals and host variables, as in its example.
        assert_eq!(form("CONNECT TO 'PG1' AS C1 USER 'APP.SECRET'"), to("DSN=PG1;UID=APP;PWD=SECRET", "C1", false));
        assert_eq!(form("CONNECT TO :svr USER :usr"), to("DSN=PG9;UID=app;PWD=Secret", "DEFAULT", false));
        assert_eq!(form("CONNECT TO USER 'A.B'"), to("DSN=D0;UID=A;PWD=B", "DEFAULT", false));
        // A connection string for ds, and WITH NO PROMPT, which is taken (input.md).
        assert_eq!(
            form("CONNECT TO 'Driver={PostgreSQL Unicode};Server=h' USER 'A.B' WITH NO PROMPT"),
            to("Driver={PostgreSQL Unicode};Server=h;UID=A;PWD=B", "DEFAULT", false)
        );
        // 2: u IDENTIFIED BY p [AT name] [USING ds], and 'username.password' of its example; the
        // default data source without USING.
        assert_eq!(form("CONNECT 'A' IDENTIFIED BY 'B' AT C2 USING 'PG2'"), to("DSN=PG2;UID=A;PWD=B", "C2", false));
        assert_eq!(form("CONNECT 'username.password' USING 'servername'"), to("DSN=servername;UID=username;PWD=password", "DEFAULT", false));
        assert_eq!(form("CONNECT 'A' IDENTIFIED BY 'B'"), to("DSN=D0;UID=A;PWD=B", "DEFAULT", false));
        // 5 and 6: a connection string, as written.
        assert_eq!(form("CONNECT DSN 'DSN=X;UID=A' RETURNING :Q"), to("DSN=X;UID=A", "DEFAULT", true));
        assert_eq!(form("CONNECT USING 'FileDSN=Oracle8;PWD=tiger' AS c3"), to("FileDSN=Oracle8;PWD=tiger", "C3", false));
        // 4: RESET.
        assert_eq!(form("CONNECT RESET"), Ok(Connect::Reset(Reset::Current)));
        assert_eq!(form("CONNECT RESET CURRENT"), Ok(Connect::Reset(Reset::Current)));
        assert_eq!(form("CONNECT RESET DEFAULT"), Ok(Connect::Reset(Reset::Default)));
        assert_eq!(form("CONNECT RESET ALL"), Ok(Connect::Reset(Reset::All)));
        assert!(form("CONNECT RESET C1").unwrap_err().contains("only CURRENT, DEFAULT and ALL"));
        // 3: WITH PROMPT, in every form, which the lowering refuses (an internal error here).
        for t in ["CONNECT WITH PROMPT", "CONNECT TO 'PG1' USER 'A.B' WITH PROMPT", "CONNECT USING 'DSN=X' AS C WITH PROMPT"] {
            assert!(form(t).unwrap_err().ends_with("which is a defect of Cobaltite"), "{t}");
        }
        // CURRENT, DEFAULT and ALL "are invalid" as names.
        assert!(form("CONNECT USING 'DSN=X' AS DEFAULT").unwrap_err().contains("are invalid"));
        // OS authentication with PostgreSQL and MySQL.
        assert!(form("CONNECT TO 'PG1' USER '/'").unwrap_err().contains("OS authentication"));
        assert!(form("CONNECT TO 'PG1' USER").unwrap_err().contains("OS authentication"));
        assert!(connect_form("CONNECT TO 'MY' USER '/'", host, None, Server::MySql).unwrap_err().contains("OS authentication"));
        assert_eq!(connect_form("CONNECT TO 'MS' USER '/'", host, None, Server::SqlServer), to("DSN=MS", "DEFAULT", false));
        assert!(connect_form("CONNECT TO 'MS' AS DB1 USER 'A.B'", host, None, Server::SqlServer).unwrap_err().contains("also the database"));
        // Without connect of [database], a CONNECT which names no data source has none.
        assert_eq!(connect_form("CONNECT 'A' IDENTIFIED BY 'B'", host, None, Server::PostgreSql), Err(no_default()));
        assert_eq!(connect_form("CONNECT TO USER 'A.B'", host, None, Server::PostgreSql), Err(no_default()));
    }
}
