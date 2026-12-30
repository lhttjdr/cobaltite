//! The packages which Oracle supplies, as far as blocks use them: DBMS_OUTPUT and DBMS_RANDOM,
//! by the PL/SQL Packages and Types Reference 23 ("PTR"), and by what Oracle Database Free 23.26
//! does where the manual is silent or says otherwise (docs/evidence/plsql.md, "PL/SQL: DBMS_OUTPUT on
//! Oracle Database Free 23.26", "PL/SQL: DBMS_RANDOM on Oracle Database Free 23.26").
//!
//! Their state is of the session, not of the block: what one block puts, a later one gets, and
//! DISABLE in one block holds for the next ones; a seed holds for the next calls. [`Session`]
//! keeps them from block to block.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

use super::*;
use crate::elementary;

/// What a session keeps from one block to the next: the buffer of DBMS_OUTPUT and the generator
/// of DBMS_RANDOM.
#[derive(Debug, Default)]
pub struct Session {
    output: Output,
    /// The subprograms which CREATE stored, and later its packages.
    pub(super) stored: stored::Stored,
    random: RefCell<Random>,
    /// A call since the last block took the length of an argument for a parameter OUT CHAR (`Options::out_char`); the caller sets it back.
    pub out_char_taken: bool,
    /// A variable of INTO became undefined in a block of the session (`Value::Undefined`), so that reading looks for it.
    pub(super) undefined_left: bool,
    /// A block since the last look at this read such a variable (`Options::undefined_into` is `None`); the caller sets it back.
    pub undefined_taken: bool,
    /// The bind variables of the last block, from 0, which are undefined at its end; the caller takes them.
    pub undefined_binds: Vec<usize>,
    /// For each bind variable of the last block, in the order of `binds`, whether the block only reads it (`BindUse`), by its text: also of a
    /// block which ended with an error. Empty where the block did not compile; the caller takes it.
    pub read_binds: Vec<bool>,
    /// The formats of the session and its time zones, once a block has read them; none after ALTER SESSION ([`Session::altered`]).
    formats: Option<crate::convert::SessionFormats>,
    zones: Option<crate::zones::Zones>,
    /// A database tells the formats: the session has one.
    pub(super) with_database: bool,
    /// A CALL since the last look at this ended with NO_DATA_FOUND, taken as no error (`Options::call_not_found` is `None`); the caller
    /// sets it back.
    pub call_not_found_taken: bool,
    /// A block since the last look at this had a host variable in USING IN OUT (`Options::using_in_out` is `Old` or `New`); the caller sets it back.
    pub using_in_out_taken: bool,
}

impl Session {
    /// ALTER SESSION was executed: the next block reads the formats and the time zones of the session again.
    pub fn altered(&mut self) {
        // The block which runs may need them again.
        self.stored.needs_zones |= self.zones.is_some();
        self.formats = None;
        self.zones = None;
    }

    /// The program changed settings of its session by `text`, a statement which an answer of the description took, so that nothing tells
    /// what they are now: what goes by them is refused from here on.
    pub fn unsettled(&mut self, text: &str) {
        let Some(named) = session_settings(text) else { return };
        let why = without_database(&named);
        if named.contains("TIME_ZONE") {
            self.zones = Some(crate::zones::Zones::unknown_session(why.clone()));
        }
        if named != "TIME_ZONE" {
            self.formats = Some(crate::convert::SessionFormats::unknown(&why));
        }
    }

    /// Gives the conversions, which have no access to the database, the formats of the session and, for a text which has a word of time
    /// zones or a session with a stored unit which has one, the time zones; each is read from the database once.
    pub(super) fn known(&mut self, text: &str, sql: &mut dyn Sql, options: &Options) -> Answered<()> {
        let formats = match &self.formats {
            Some(f) => f.clone(),
            None => {
                let told = sql.formats()?;
                self.with_database = told.is_some();
                told.unwrap_or_else(|| options.formats.clone())
            }
        };
        if formats.characters_counted && tokens(text).unwrap_or_default().iter().any(|t| matches!(&t.kind, Kind::Word(w) if matches!(w.as_str(), "CHAR" | "VARCHAR2" | "VARCHAR" | "CHARACTER" | "STRING"))) {
            return Err(Failed::Refused("not supported yet in PL/SQL: a text with CHAR or VARCHAR2 in a session with NLS_LENGTH_SEMANTICS = CHAR, as the interpreter counts a length without BYTE or CHAR in bytes".into()));
        }
        crate::convert::set_session(formats.clone());
        self.formats = Some(formats);
        if self.zones.is_none() && (self.stored.needs_zones || crate::zones::needs_zones(text)) {
            self.zones = Some(crate::zones::Zones::of_texts(&sql.session_timezone()?, &sql.database_timezone()?));
        }
        crate::zones::set(self.zones.clone().unwrap_or_else(crate::zones::Zones::unread));
        Ok(())
    }

    /// Whether a CREATE of this unit, or of the package `X` of `X.Y`, did not compile, for a CALL of it.
    pub fn is_invalid(&self, name: &str) -> bool {
        let name = name.split('.').next().unwrap_or(name).trim().to_uppercase();
        self.stored.invalid.iter().any(|u| !u.body && u.name == name)
    }
}

/// The buffer of DBMS_OUTPUT.
#[derive(Debug, Default)]
struct Output {
    /// A new session has it disabled (measured: PUT_LINE, then GET_LINE, gives status 1 where
    /// nothing has called ENABLE).
    enabled: bool,
    /// The limit of the bytes of the lines, `None` for none.
    limit: Option<usize>,
    /// The lines which NEW_LINE ended, and which GET_LINE has not taken yet.
    lines: VecDeque<String>,
    /// What PUT has put since the last end of a line, which GET_LINE does not take.
    partial: String,
    /// A GET_LINE was called since the last PUT, PUT_LINE or NEW_LINE.
    got: bool,
}

/// The procedures of DBMS_OUTPUT which this unit has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Procedure {
    Enable,
    Disable,
    Put,
    PutLine,
    NewLine,
    GetLine,
    GetLines,
}

/// The ids of the two collection types of DBMS_OUTPUT, well above those which TYPE definitions of a
/// block get (each is counted from 1).
pub(super) const CHARARR: u32 = 0x7fff_ff01;
pub(super) const LINESARRAY: u32 = 0x7fff_ff02;

/// The collection types of DBMS_OUTPUT and SYS, for a declaration of them (PTR 23, DBMS_OUTPUT Data
/// Structures): DBMS_OUTPUT.CHARARR is a table of VARCHAR2(32767) INDEX BY BINARY_INTEGER, and
/// DBMSOUTPUT_LINESARRAY, defined outside the package, a VARRAY(2147483647) OF VARCHAR2(32767).
pub(super) fn builtin_type(name: &[Name]) -> Option<Type> {
    let texts: Vec<&str> = name.iter().map(|n| n.text.as_str()).collect();
    let element = || Type::Varchar2 { size: 32767, chars: false };
    match texts.as_slice() {
        ["DBMS_OUTPUT", "CHARARR"] | ["SYS", "DBMS_OUTPUT", "CHARARR"] => Some(Type::Collection(Rc::new(CollectionType {
            id: CHARARR,
            name: "DBMS_OUTPUT.CHARARR".into(),
            kind: CollectionKind::Associative { by_text: None },
            element: element(),
            not_null: false,
            defined: Pos::default(),
        }))),
        ["DBMSOUTPUT_LINESARRAY"] | ["SYS", "DBMSOUTPUT_LINESARRAY"] => Some(Type::Collection(Rc::new(CollectionType {
            id: LINESARRAY,
            name: "DBMSOUTPUT_LINESARRAY".into(),
            kind: CollectionKind::Varray { limit: 2147483647 },
            element: element(),
            not_null: false,
            defined: Pos::default(),
        }))),
        _ => None,
    }
}

/// What a name in a call statement is, for DBMS_OUTPUT.
pub(super) enum Named<'n> {
    /// A procedure of it.
    Procedure(Procedure),
    /// The package itself: PLS-00221 (measured: `DBMS_OUTPUT;`).
    Package,
    /// A name which it does not have: PLS-00302 at that name (measured: DBMS_OUTPUT.FOO).
    Unknown(&'n Name),
    /// One of it which this unit does not have yet.
    NotYet(&'static str),
}

/// The part of a name after DBMS_OUTPUT or SYS.DBMS_OUTPUT (measured: both, in any case, and
/// "DBMS_OUTPUT" quoted, call the same package), unless a declaration hides it.
fn of_package<'n>(m: &Machine, name: &'n [Name]) -> Option<&'n [Name]> {
    if m.find(&name[..1]).is_some() {
        return None;
    }
    match name {
        [p, rest @ ..] if p.text == "DBMS_OUTPUT" => Some(rest),
        [s, p, rest @ ..] if s.text == "SYS" && p.text == "DBMS_OUTPUT" => Some(rest),
        _ => None,
    }
}

/// What a name is in DBMS_OUTPUT, or `None` if it is not of DBMS_OUTPUT.
pub(super) fn named<'n>(m: &Machine, name: &'n [Name]) -> Option<Named<'n>> {
    Some(match of_package(m, name)? {
        [] => Named::Package,
        [one] => match one.text.as_str() {
            "ENABLE" => Named::Procedure(Procedure::Enable),
            "DISABLE" => Named::Procedure(Procedure::Disable),
            "PUT" => Named::Procedure(Procedure::Put),
            "PUT_LINE" => Named::Procedure(Procedure::PutLine),
            "NEW_LINE" => Named::Procedure(Procedure::NewLine),
            "GET_LINE" => Named::Procedure(Procedure::GetLine),
            "GET_LINES" => Named::Procedure(Procedure::GetLines),
            _ => Named::Unknown(one),
        },
        _ => Named::NotYet("a name of three parts after DBMS_OUTPUT"),
    })
}

/// A procedure of DBMS_OUTPUT where a function is called: PLS-00222 with its last name
/// (measured: `:r := DBMS_OUTPUT.PUT_LINE('x')`).
pub(super) fn is_procedure(m: &Machine, name: &[Name]) -> bool {
    matches!(named(m, name), Some(Named::Procedure(_))) || matches!(random_named(m, name), Some(RandomNamed::Procedure(_)))
}

impl Procedure {
    pub(super) fn name(self) -> &'static str {
        match self {
            Procedure::Enable => "ENABLE",
            Procedure::Disable => "DISABLE",
            Procedure::Put => "PUT",
            Procedure::PutLine => "PUT_LINE",
            Procedure::NewLine => "NEW_LINE",
            Procedure::GetLine => "GET_LINE",
            Procedure::GetLines => "GET_LINES",
        }
    }

    /// The least and the most arguments (PTR 23, the syntax of each).
    fn arity(self) -> (usize, usize) {
        match self {
            Procedure::Enable => (0, 1),
            Procedure::Disable | Procedure::NewLine => (0, 0),
            Procedure::Put | Procedure::PutLine => (1, 1),
            Procedure::GetLine | Procedure::GetLines => (2, 2),
        }
    }

    /// The families which each argument takes; an OUT parameter, that which it gives back.
    fn parameter(self, i: usize) -> Family {
        match (self, i) {
            (Procedure::Enable, _) => Family::Number,
            (Procedure::GetLine, 1) => Family::Number,
            _ => Family::Text,
        }
    }

    /// Its arguments are OUT parameters, to which it assigns: those of GET_LINE.
    pub(super) fn is_out(self) -> bool {
        self == Procedure::GetLine || self == Procedure::GetLines
    }
}

/// PLS-00306 at the name of the call, for a wrong number of arguments, or one of a family the
/// parameter does not take (measured: PUT_LINE, PUT_LINE('a', 'b'), PUT_LINE(TRUE), ENABLE(1, 2),
/// GET_LINE(l), GET_LINE(l, s) with s BOOLEAN). An OUT parameter takes a variable which its
/// value may be assigned to.
pub(super) fn wrong(m: &Machine, p: Procedure, args: &[Expr]) -> Option<String> {
    let (least, most) = p.arity();
    if args.len() < least || args.len() > most || !args.iter().enumerate().all(|(i, a)| fits(m, p, i, a)) {
        return Some(format!("wrong number or types of arguments in call to '{}'", p.name()));
    }
    None
}

/// Whether a parameter of a procedure of DBMS_OUTPUT takes an argument.
fn fits(m: &Machine, p: Procedure, i: usize, a: &Expr) -> bool {
    match (family_of(m, a), p, i) {
        (family, Procedure::GetLines, 0) => matches!(family, Some(Family::Composite(id)) if id == CHARARR || id == LINESARRAY),
        (family, Procedure::GetLines, _) => matches!(family, None | Some(Family::Number | Family::Text)),
        (None, ..) => true,
        (Some(f), ..) if p.is_out() => assignable(p.parameter(i), f),
        (Some(f), ..) => f != Family::Boolean && (p.parameter(i) == Family::Text || matches!(f, Family::Number | Family::Text | Family::Raw)),
    }
}

/// The text of an argument which is no variable, where an OUT parameter wants one: PLS-00363 for
/// a literal, with its text (measured: GET_LINE('a', 1) shows 'a' and '1'). `None` for a variable
/// which is not a constant, and for what else Oracle may show otherwise, which the run refuses.
pub(super) fn not_a_target(m: &Machine, e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Text(t) => Some(t.clone()),
        ExprKind::Number(n) => Some(n.clone()),
        ExprKind::Name(n) if m.find(n).is_some_and(|p| m.variable(p).constant) => Some(n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".")),
        _ => None,
    }
}

/// An error raised inside a package of SYS: its ORA-06512 lines at the lines of the package where
/// Oracle Database Free 23.26 raises it (measured), before that of the statement which called it.
pub(super) fn raised_in(package: &'static str, raise: i32, message: String, lines: &[u32]) -> Stop {
    let mut r = Raised::new(raise, message);
    r.lines = lines.iter().map(|l| Trace::Package(package, *l)).collect();
    Stop::Raised(r)
}

/// The line of the package which puts what it got first (measured: PUT line 139 for a line too
/// long, PUT line 145 for the buffer full, and PUT_LINE calls PUT at line 167).
const LINE_LONG: u32 = 139;
const BUFFER_FULL: u32 = 145;
const PUT_LINE_PUT: u32 = 167;
const RAISE_HELPER: u32 = 32;

/// The bytes of a text which PUT took, in the database character set, which `put` counted.
fn put_bytes(s: &str) -> usize {
    crate::charset::bytes(s).expect("a text whose bytes `put` counted in the database character set")
}

/// The most bytes of a line (PTR 23, DBMS_OUTPUT Rules and Limits: "The maximum line size is
/// 32767 bytes"; measured: 32767 fit, one more is ORU-10028).
const LINE: usize = 32767;

impl Output {
    /// After a GET_LINE, PUT, PUT_LINE and NEW_LINE first discard what is not got (PTR 23,
    /// GET_LINE Usage Notes: "any lines not retrieved before the next call to PUT, PUT_LINE, or
    /// NEW_LINE are discarded"; measured: also the line which PUT began, and also after a
    /// GET_LINE which got nothing).
    fn before_put(&mut self) {
        if self.got {
            self.lines.clear();
            self.partial.clear();
            self.got = false;
        }
    }

    /// The bytes of what is in the buffer, in the database character set (T0455).
    fn bytes(&self) -> usize {
        self.lines.iter().map(|l| put_bytes(l)).sum::<usize>() + put_bytes(&self.partial)
    }

    /// PUT: the bytes of the text, and no more, count for the limit (measured with ENABLE(2000):
    /// 2000 PUTs of one character fit, 222 PUT_LINEs of 9, and the next one is ORU-10027).
    /// PUT, and the PUT of PUT_LINE: `put_line` adds the line of PUT_LINE after those of PUT.
    fn put(&mut self, text: &str, put_line: bool) -> Done<()> {
        self.before_put();
        let frames = |inner: u32| -> Vec<u32> { if put_line { vec![RAISE_HELPER, inner, PUT_LINE_PUT] } else { vec![RAISE_HELPER, inner] } };
        let n = text_bytes(text)?;
        if put_bytes(&self.partial) + n > LINE {
            return Err(raised_in("SYS.DBMS_OUTPUT", 20000, "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line".into(), &frames(LINE_LONG)));
        }
        if let Some(limit) = self.limit.filter(|limit| self.bytes() + n > *limit) {
            return Err(raised_in("SYS.DBMS_OUTPUT", 20000, format!("ORA-20000: ORU-10027: buffer overflow, limit of {limit} bytes"), &frames(BUFFER_FULL)));
        }
        self.partial.push_str(text);
        Ok(())
    }

    fn new_line(&mut self) {
        self.before_put();
        let line = std::mem::take(&mut self.partial);
        self.lines.push_back(line);
    }

    /// GET_LINE: the next line which NEW_LINE ended, without it, and 0; or NULL and 1 (PTR 23,
    /// GET_LINE Parameters; measured: an empty line is NULL with 0).
    fn get_line(&mut self) -> (Option<String>, i32) {
        self.got = true;
        match self.lines.pop_front() {
            Some(line) => (Some(line), 0),
            None => (None, 1),
        }
    }

    /// GET_LINES: up to `want` lines. When fewer are there, an extra NULL follows them, which
    /// measured Oracle Database Free 23.26 gives (the collection has `got` + 1 elements, or the
    /// lines themselves when as many were got as wanted); none for 0, a negative or NULL.
    fn get_lines(&mut self, want: usize) -> (Vec<Option<String>>, usize) {
        // Measured: with numlines 0, a negative or NULL, which get nothing, the lines which PUT
        // or PUT_LINE puts next do not discard the older ones, as they do after a retrieval.
        if want > 0 {
            self.got = true;
        }
        let mut lines = Vec::new();
        while lines.len() < want {
            match self.lines.pop_front() {
                Some(line) => lines.push(Some(line)),
                None => break,
            }
        }
        let got = lines.len();
        if want > 0 && got < want {
            lines.push(None);
        }
        (lines, got)
    }
}

impl Machine<'_> {
    /// A call of a procedure of DBMS_OUTPUT. If it is disabled, it does nothing (PTR 23,
    /// DBMS_OUTPUT Overview: "If the package is disabled, all calls to subprograms are ignored"),
    /// but GET_LINE gives NULL and 1 (measured).
    pub(super) fn dbms_output(&mut self, p: Procedure, args: &[Expr], at: Pos) -> Done<()> {
        let mut values = Vec::new();
        for (i, a) in args.iter().enumerate() {
            // The lines of GET_LINES are an OUT argument, not read; its numlines is IN OUT.
            if !p.is_out() || (p == Procedure::GetLines && i == 1) {
                values.push(self.value(a)?);
            }
        }
        let enabled = self.session.output.enabled;
        match p {
            Procedure::Enable => {
                let limit = match values.first() {
                    None => Some(Number::from_i32(20000)),
                    Some(v) if v.is_null_like() => None,
                    // buffer_size IN INTEGER (measured: ENABLE('3000') is taken).
                    Some(v) => match fitted(v.clone(), &Type::NUMBER, false, at)? {
                        Value::Number(n) => Some(n.round_scale(0)),
                        _ => return Err(not_yet("this size of DBMS_OUTPUT.ENABLE")),
                    },
                };
                // PTR 23, ENABLE Usage Notes: "The maximum size is 1,000,000, and the minimum is
                // 2,000"; measured: ENABLE(10) is 2000 and ENABLE(2000000) is 1000000, where
                // "DBMS_OUTPUT Rules and Limits" says that the maximum is unlimited.
                let limit = limit.map(|n| {
                    let (low, high) = (Number::from_i32(2000), Number::from_i32(1_000_000));
                    let n = if n.cmp(&low).is_lt() { low } else if n.cmp(&high).is_gt() { high } else { n };
                    n.as_integer().unwrap_or(1_000_000) as usize
                });
                // "If there are multiple calls to ENABLE, then buffer_size is the last of the
                // values specified" (PTR 23, ENABLE Usage Notes); the lines stay (measured).
                let output = &mut self.session.output;
                output.enabled = true;
                output.limit = limit;
            }
            // "purges the buffer of any remaining information" (PTR 23, DISABLE Procedure).
            Procedure::Disable => self.session.output = Output::default(),
            _ if !enabled && p != Procedure::GetLine && p != Procedure::GetLines => {}
            Procedure::Put | Procedure::PutLine => {
                let text = as_text(&for_varchar2(values[0].clone(), at)?, at)?;
                self.session.output.put(&text, p == Procedure::PutLine)?;
                if p == Procedure::PutLine {
                    self.session.output.new_line();
                }
            }
            Procedure::NewLine => self.session.output.new_line(),
            Procedure::GetLine => {
                let (line, status) = if enabled { self.session.output.get_line() } else { (None, 1) };
                self.give_back(&args[0], line.map_or(Value::Null, Value::text), at, true)?;
                self.give_back(&args[1], Value::Number(Number::from_i32(status)), at, false)?;
            }
            Procedure::GetLines => {
                let place = self.place(&args[0])?;
                let lines_type = self.variable(place).data_type.clone();
                let kind = match &lines_type {
                    Type::Collection(c) => c.kind.clone(),
                    _ => return Err(Stop::Refused("GET_LINES with a lines argument which is no collection".into())),
                };
                let want = match &values[0] {
                    v if v.is_null_like() => 0,
                    v => match fitted(v.clone(), &Type::NUMBER, false, at)? {
                        Value::Number(n) => n.round_scale(0).as_integer().unwrap_or(0).clamp(0, i32::MAX as i64) as usize,
                        Value::Integer(i, _) => i.max(0) as usize,
                        _ => return Err(not_yet("this numlines of DBMS_OUTPUT.GET_LINES")),
                    },
                };
                let (elements, n) = if enabled { self.session.output.get_lines(want) } else { (Vec::new(), 0) };
                let value = |x: &Option<String>| -> Value { x.as_ref().map_or(Value::Null, |l| Value::text(l.clone())) };
                let collection = match kind {
                    CollectionKind::Associative { .. } => Value::Collection(Collection::ByInteger(elements.iter().enumerate().map(|(i, l)| (i as i32 + 1, value(l))).collect::<BTreeMap<_, _>>())),
                    CollectionKind::Varray { .. } => Value::Collection(Collection::Array(elements.iter().map(|l| Some(value(l))).collect())),
                    CollectionKind::NestedTable => return Err(Stop::Refused("GET_LINES with a nested table".into())),
                };
                self.variable_mut(place).value = collection;
                self.give_back(&args[1], Value::Number(Number::from_i32(n as i32)), at, false)?;
            }
        }
        Ok(())
    }

    /// The value of an OUT parameter into its variable. A line too long for a variable of
    /// characters is ORA-06502 inside the package (measured: at "SYS.DBMS_OUTPUT", line 222);
    /// a conversion to another type is of the block (measured: a NUMBER variable and 'x',
    /// ORA-06502 at the line of the call).
    fn give_back(&mut self, target: &Expr, v: Value, at: Pos, line: bool) -> Done<()> {
        let p = self.place(target)?;
        let var = self.variable(p);
        let characters = matches!(var.data_type, Type::Varchar2 { .. } | Type::Char { .. } | Type::Nvarchar2 { .. } | Type::Nchar { .. });
        let v = match fitted(v, &var.data_type, var.not_null, at) {
            Err(Stop::Raised(r)) if line && characters && r.code == 6502 => {
                return Err(raised_in("SYS.DBMS_OUTPUT", 6502, "ORA-06502: PL/SQL: value or conversion error: character string buffer too small".into(), &[222]));
            }
            other => other?,
        };
        self.variable_mut(p).value = v;
        Ok(())
    }
}

/// The functions of DBMS_RANDOM which blocks call in expressions (PTR 23, DBMS_RANDOM).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RandomFunction {
    Value,
    Normal,
    Random,
    String,
}

/// The procedures of DBMS_RANDOM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RandomProcedure {
    Seed,
    Initialize,
    Terminate,
}

/// What a name in a call of DBMS_RANDOM is.
pub(super) enum RandomNamed<'n> {
    Procedure(RandomProcedure),
    Function(RandomFunction, &'static str),
    Package,
    Unknown(&'n Name),
    NotYet(&'static str),
}

/// The part of a name after DBMS_RANDOM or SYS.DBMS_RANDOM, unless a declaration hides it.
fn random_of_package<'n>(m: &Machine, name: &'n [Name]) -> Option<&'n [Name]> {
    if m.find(&name[..1]).is_some() {
        return None;
    }
    match name {
        [p, rest @ ..] if p.text == "DBMS_RANDOM" => Some(rest),
        [s, p, rest @ ..] if s.text == "SYS" && p.text == "DBMS_RANDOM" => Some(rest),
        _ => None,
    }
}

pub(super) fn random_named<'n>(m: &Machine, name: &'n [Name]) -> Option<RandomNamed<'n>> {
    Some(match random_of_package(m, name)? {
        [] => RandomNamed::Package,
        [one] => match one.text.as_str() {
            "SEED" => RandomNamed::Procedure(RandomProcedure::Seed),
            "INITIALIZE" => RandomNamed::Procedure(RandomProcedure::Initialize),
            "TERMINATE" => RandomNamed::Procedure(RandomProcedure::Terminate),
            "VALUE" => RandomNamed::Function(RandomFunction::Value, "VALUE"),
            "NORMAL" => RandomNamed::Function(RandomFunction::Normal, "NORMAL"),
            "RANDOM" => RandomNamed::Function(RandomFunction::Random, "RANDOM"),
            "STRING" => RandomNamed::Function(RandomFunction::String, "STRING"),
            _ => RandomNamed::Unknown(one),
        },
        _ => RandomNamed::NotYet("a name of three parts after DBMS_RANDOM"),
    })
}

/// The function of DBMS_RANDOM which this name is, if one.
pub(super) fn random_function(m: &Machine, name: &[Name]) -> Option<RandomFunction> {
    match random_named(m, name)? {
        RandomNamed::Function(f, _) => Some(f),
        _ => None,
    }
}

/// The family of the value of a function of DBMS_RANDOM, as the compiler knows it.
pub(super) fn random_family(m: &Machine, name: &[Name]) -> Option<Family> {
    Some(match random_function(m, name)? {
        RandomFunction::String => Family::Text,
        _ => Family::Number,
    })
}

/// The value of a function of DBMS_RANDOM in an expression without arguments or parentheses,
/// `DBMS_RANDOM.VALUE`: `None` for what is not one, or for STRING, which needs arguments.
pub(super) fn random_name_value(m: &mut Machine, name: &[Name], at: Pos) -> Option<Done<Value>> {
    match random_shown(m, name)? {
        (f @ (RandomFunction::Value | RandomFunction::Normal | RandomFunction::Random), _) => Some(m.dbms_random_function(f, &[], at)),
        _ => None,
    }
}

fn random_shown(m: &Machine, name: &[Name]) -> Option<(RandomFunction, &'static str)> {
    match random_named(m, name)? {
        RandomNamed::Function(f, shown) => Some((f, shown)),
        _ => None,
    }
}

/// The value of a call of a function of DBMS_RANDOM in an expression.
pub(super) fn random_call(m: &mut Machine, name: &[Name], arguments: &[Expr], at: Pos) -> Option<Done<Value>> {
    let (f, _) = random_shown(m, name)?;
    Some(m.dbms_random_function(f, arguments, at))
}

/// PLS-00306 for the arguments of a function of DBMS_RANDOM in an expression (measured: VALUE(1),
/// VALUE(TRUE, 2), NORMAL(1), RANDOM(1), STRING(TRUE, 2), STRING('u')).
pub(super) fn random_wrong(m: &Machine, f: RandomFunction, args: &[Expr]) -> Option<String> {
    let name = match f {
        RandomFunction::Value => "VALUE",
        RandomFunction::Normal => "NORMAL",
        RandomFunction::Random => "RANDOM",
        RandomFunction::String => "STRING",
    };
    let number_or_text = |a: &Expr| matches!(family_of(m, a), None | Some(Family::Number | Family::Text));
    // opt is a CHAR, into which a CLOB is converted (PL/SQL User's Guide 10.2, Table 3-1).
    let opt = |a: &Expr| number_or_text(a) || matches!(family_of(m, a), Some(Family::Lob(LobType::Clob | LobType::Nclob)));
    let fits = match f {
        RandomFunction::Value => args.is_empty() || (args.len() == 2 && args.iter().all(number_or_text)),
        RandomFunction::Normal | RandomFunction::Random => args.is_empty(),
        RandomFunction::String => args.len() == 2 && opt(&args[0]) && number_or_text(&args[1]),
    };
    (!fits).then(|| format!("wrong number or types of arguments in call to '{name}'"))
}

impl RandomProcedure {
    pub(super) fn name(self) -> &'static str {
        match self {
            RandomProcedure::Seed => "SEED",
            RandomProcedure::Initialize => "INITIALIZE",
            RandomProcedure::Terminate => "TERMINATE",
        }
    }
}

/// The compile error of the arguments of a procedure of DBMS_RANDOM, with its PLS number:
/// PLS-00306 for a wrong number or type, and PLS-00307 for SEED(NULL), which both overloads
/// take (measured).
pub(super) fn random_procedure_wrong(m: &Machine, p: RandomProcedure, args: &[Expr]) -> Option<(u32, String)> {
    let name = p.name();
    let wrong = || (306, format!("wrong number or types of arguments in call to '{name}'"));
    match p {
        RandomProcedure::Seed => {
            if args.len() != 1 {
                return Some(wrong());
            }
            match family_of(m, &args[0]) {
                None => Some((307, format!("too many declarations of '{name}' match this call"))),
                // A CLOB goes into the VARCHAR2 of one overload, and not into the BINARY_INTEGER of the other (PL/SQL User's Guide 10.2, Table 3-1).
                Some(Family::Number | Family::Text | Family::Lob(LobType::Clob | LobType::Nclob)) => None,
                Some(_) => Some(wrong()),
            }
        }
        RandomProcedure::Initialize => {
            let fits = args.len() == 1 && matches!(family_of(m, &args[0]), None | Some(Family::Number | Family::Text));
            (!fits).then(wrong)
        }
        RandomProcedure::Terminate => (args.len() != 0).then(wrong),
    }
}

/// The generator of DBMS_RANDOM: SplitMix64, of the session. A seed gives the same sequence
/// (PTR 23, SEED Procedure, Usage Notes; measured: the same seed again gives the same values).
#[derive(Debug, Default)]
struct Random {
    state: u64,
    seeded: bool,
}

impl Random {
    fn ensure(&mut self) {
        if !self.seeded {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9e37_79b9_7f4a_7c15);
            self.seed_u64(now ^ (std::process::id() as u64).rotate_left(32));
        }
    }

    fn seed_u64(&mut self, seed: u64) {
        self.state = seed;
        self.seeded = true;
    }

    fn seed_number(&mut self, n: &Number) {
        let rounded = n.round_scale(0);
        let seed = match rounded.as_integer() {
            Some(i) => i as u64,
            None => rounded.plain().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)),
        };
        self.seed_u64(seed);
    }

    fn seed_text(&mut self, s: &str) {
        let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3));
        self.seed_u64(h);
    }

    fn reset(&mut self) {
        *self = Random::default();
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in [0, 1) of 38 digits after the point, as VALUE gives (PTR 23, VALUE Function).
    fn unit(&mut self) -> Number {
        self.ensure();
        const TEN19: u64 = 10_000_000_000_000_000_000;
        let a = self.next_u64() % TEN19;
        let b = self.next_u64() % TEN19;
        let text = format!("0.{a:019}{b:019}");
        Number::parse(&text).unwrap_or(Number::ZERO)
    }

    /// A uniform value in [0, 1) for Box-Muller.
    fn uniform(&mut self) -> f64 {
        self.ensure();
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    /// A value of the standard normal distribution (PTR 23, NORMAL Function).
    fn normal(&mut self) -> Number {
        let mut u1 = self.uniform();
        if u1 <= 0.0 {
            u1 = 1.0 / ((1u64 << 53) as f64);
        }
        let u2 = self.uniform();
        let z = (-2.0 * elementary::ln(u1)).sqrt() * elementary::cos(2.0 * std::f64::consts::PI * u2);
        Number::parse(&format!("{z:.15}")).unwrap_or(Number::ZERO)
    }

    /// A binary_integer in [-2^31, 2^31) (PTR 23, RANDOM Function).
    fn binary_integer(&mut self) -> i32 {
        self.ensure();
        self.next_u64() as u32 as i32
    }

    /// A character of the set of STRING's option (PTR 23, STRING Function; measured: u U is
    /// A-Z, l L a-z, a A A-Z a-z, x X 0-9 A-Z, p P can be printed, 32 to 126, and anything else
    /// A-Z).
    fn character(&mut self, opt: Option<&str>) -> char {
        self.ensure();
        let c = opt.and_then(|s| s.chars().next()).map(|c| c.to_ascii_uppercase()).unwrap_or('U');
        let (n, pick): (u64, fn(u64) -> char) = match c {
            'L' => (26, |i| (b'a' + i as u8) as char),
            'A' => (52, |i| if i < 26 { (b'A' + i as u8) as char } else { (b'a' + (i - 26) as u8) as char }),
            'X' => (36, |i| if i < 10 { (b'0' + i as u8) as char } else { (b'A' + (i - 10) as u8) as char }),
            'P' => (95, |i| (32 + i as u8) as char),
            _ => (26, |i| (b'A' + i as u8) as char),
        };
        pick(self.next_u64() % n)
    }
}

/// A value as NUMBER for an argument of DBMS_RANDOM (a text is converted, as Oracle does:
/// VALUE('1', '2') and STRING('u', '10') are taken; measured).
fn random_number(v: &Value, at: Pos) -> Done<Number> {
    match fitted(v.clone(), &Type::NUMBER, false, at)? {
        Value::Number(n) => Ok(n),
        _ => Err(not_yet("a value which is not a number where DBMS_RANDOM takes one")),
    }
}

/// The line of SYS.DBMS_RANDOM where a seed text longer than 2000 bytes raises ORA-06502, and
/// where STRING with NULL length raises it (measured).
const RANDOM_SEED_TEXT: u32 = 26;
const RANDOM_STRING_LENGTH: u32 = 211;

impl Machine<'_> {
    fn dbms_random_function(&mut self, f: RandomFunction, args: &[Expr], at: Pos) -> Done<Value> {
        match f {
            RandomFunction::Value => {
                if args.is_empty() {
                    return Ok(Value::Number(self.session.random.borrow_mut().unit()));
                }
                let (lo, hi) = (self.value(&args[0])?, self.value(&args[1])?);
                if lo.is_null_like() || hi.is_null_like() {
                    return Ok(Value::Null);
                }
                let (mut lo, mut hi) = (random_number(&lo, at)?, random_number(&hi, at)?);
                if lo.cmp(&hi).is_gt() {
                    std::mem::swap(&mut lo, &mut hi);
                }
                let unit = self.session.random.borrow_mut().unit();
                let range = hi.sub(&lo).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let step = range.mul(&unit).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let n = lo.add(&step).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                Ok(Value::Number(n))
            }
            RandomFunction::Normal => Ok(Value::Number(self.session.random.borrow_mut().normal())),
            RandomFunction::Random => Ok(Value::Integer(self.session.random.borrow_mut().binary_integer(), false)),
            RandomFunction::String => {
                let opt_value = for_varchar2(self.value(&args[0])?, at)?;
                let len_value = self.value(&args[1])?;
                let opt = if opt_value.is_null_like() { None } else { Some(as_text(&opt_value, at)?) };
                if len_value.is_null_like() {
                    return Err(raised_in("SYS.DBMS_RANDOM", 6502, "ORA-06502: PL/SQL: value or conversion error".into(), &[RANDOM_STRING_LENGTH]));
                }
                let n = random_number(&len_value, at)?.round_scale(0);
                let count = match n.as_integer() {
                    Some(i) if i <= 0 => return Ok(Value::Null),
                    Some(i) => i.min(4000) as usize,
                    None => return Err(not_yet("this length of DBMS_RANDOM.STRING")),
                };
                let mut random = self.session.random.borrow_mut();
                let mut out = String::with_capacity(count);
                for _ in 0..count {
                    out.push(random.character(opt.as_deref()));
                }
                Ok(Value::text(out))
            }
        }
    }

    /// A call of a procedure of DBMS_RANDOM.
    pub(super) fn dbms_random_procedure(&mut self, p: RandomProcedure, args: &[Expr], at: Pos) -> Done<()> {
        let mut values = Vec::new();
        for a in args {
            values.push(self.value(a)?);
        }
        match p {
            RandomProcedure::Seed => {
                let v = &for_varchar2(values[0].clone(), at)?;
                if v.is_null_like() {
                    self.session.random.borrow_mut().seed_u64(0);
                    return Ok(());
                }
                // The overload is chosen by the type of the argument: a text seeds by its
                // characters, a number by its value, rounded (measured: SEED(1.5) is SEED(2)).
                if matches!(family_of(self, &args[0]), Some(Family::Text | Family::Lob(_))) {
                    let text = as_text(v, at)?;
                    if text.len() > 2000 {
                        return Err(raised_in(
                            "SYS.DBMS_RANDOM",
                            6502,
                            "ORA-06502: PL/SQL: value or conversion error: character string buffer too small".into(),
                            &[RANDOM_SEED_TEXT],
                        ));
                    }
                    self.session.random.borrow_mut().seed_text(&text);
                } else {
                    let n = random_number(v, at)?;
                    self.session.random.borrow_mut().seed_number(&n);
                }
            }
            RandomProcedure::Initialize => {
                // INITIALIZE(val) is SEED for numbers, with which it gives the same sequence
                // (measured: INITIALIZE(42) after SEED(42) gives the same value).
                let v = &values[0];
                if v.is_null_like() {
                    self.session.random.borrow_mut().seed_u64(0);
                } else {
                    let n = random_number(v, at)?;
                    self.session.random.borrow_mut().seed_number(&n);
                }
            }
            RandomProcedure::Terminate => self.session.random.borrow_mut().reset(),
        }
        Ok(())
    }
}
