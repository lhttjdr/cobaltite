//! The packages which Oracle supplies, as far as blocks use them: DBMS_OUTPUT, by the PL/SQL
//! Packages and Types Reference 23 ("PTR"), chapter DBMS_OUTPUT, and by what Oracle Database
//! Free 23.26 does where the chapter is silent or says otherwise (docs/evidence.md, "PL/SQL:
//! DBMS_OUTPUT on Oracle Database Free 23.26").
//!
//! Its buffer is of the session, not of the block: what one block puts, a later one gets, and
//! DISABLE in one block holds for the next ones. [`Session`] keeps it from block to block.

use std::collections::{BTreeMap, VecDeque};

use super::*;

/// What a session keeps from one block to the next: the buffer of DBMS_OUTPUT.
#[derive(Debug, Default)]
pub struct Session {
    output: Output,
    /// The subprograms which CREATE stored, and later its packages.
    pub(super) stored: stored::Stored,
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
        }))),
        ["DBMSOUTPUT_LINESARRAY"] | ["SYS", "DBMSOUTPUT_LINESARRAY"] => Some(Type::Collection(Rc::new(CollectionType {
            id: LINESARRAY,
            name: "DBMSOUTPUT_LINESARRAY".into(),
            kind: CollectionKind::Varray { limit: 2147483647 },
            element: element(),
            not_null: false,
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
    matches!(named(m, name), Some(Named::Procedure(_)))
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
    if p == Procedure::GetLines {
        let lines = args.first().and_then(|a| family_of(m, a));
        let collection = matches!(lines, Some(Family::Composite(id)) if id == CHARARR || id == LINESARRAY);
        let number = args.get(1).is_none_or(|a| matches!(family_of(m, a), None | Some(Family::Number | Family::Text)));
        return (!(args.len() == 2 && collection && number)).then(|| "wrong number or types of arguments in call to 'GET_LINES'".into());
    }
    let (least, most) = p.arity();
    let fits = |(i, a): (usize, &Expr)| match family_of(m, a) {
        None => true,
        Some(f) if p.is_out() => assignable(p.parameter(i), f),
        Some(f) => f != Family::Boolean && (p.parameter(i) == Family::Text || matches!(f, Family::Number | Family::Text)),
    };
    if args.len() < least || args.len() > most || !args.iter().enumerate().all(fits) {
        return Some(format!("wrong number or types of arguments in call to '{}'", p.name()));
    }
    None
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

/// An error raised inside SYS.DBMS_OUTPUT: its ORA-06512 lines at the lines of the package where
/// Oracle Database Free 23.26 raises it (measured), before that of the statement which called it.
fn raised_in(raise: i32, message: String, lines: &[u32]) -> Stop {
    let mut r = Raised::new(raise, message);
    r.lines = lines.iter().map(|l| Trace::Package("SYS.DBMS_OUTPUT", *l)).collect();
    Stop::Raised(r)
}

/// The line of the package which puts what it got first (measured: PUT line 139 for a line too
/// long, PUT line 145 for the buffer full, and PUT_LINE calls PUT at line 167).
const LINE_LONG: u32 = 139;
const BUFFER_FULL: u32 = 145;
const PUT_LINE_PUT: u32 = 167;
const RAISE_HELPER: u32 = 32;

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

    fn bytes(&self) -> usize {
        self.lines.iter().map(String::len).sum::<usize>() + self.partial.len()
    }

    /// PUT: the bytes of the text, and no more, count for the limit (measured with ENABLE(2000):
    /// 2000 PUTs of one character fit, 222 PUT_LINEs of 9, and the next one is ORU-10027).
    /// PUT, and the PUT of PUT_LINE: `put_line` adds the line of PUT_LINE after those of PUT.
    fn put(&mut self, text: &str, put_line: bool) -> Done<()> {
        self.before_put();
        let frames = |inner: u32| -> Vec<u32> { if put_line { vec![RAISE_HELPER, inner, PUT_LINE_PUT] } else { vec![RAISE_HELPER, inner] } };
        if self.partial.len() + text.len() > LINE {
            return Err(raised_in(20000, "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line".into(), &frames(LINE_LONG)));
        }
        if let Some(limit) = self.limit.filter(|limit| self.bytes() + text.len() > *limit) {
            return Err(raised_in(20000, format!("ORA-20000: ORU-10027: buffer overflow, limit of {limit} bytes"), &frames(BUFFER_FULL)));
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
                    Some(v) => match fitted(v.clone(), &Type::Number { precision: None, scale: None }, false, at)? {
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
                let text = as_text(&values[0], at)?;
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
                    v => match fitted(v.clone(), &Type::Number { precision: None, scale: None }, false, at)? {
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
        let characters = matches!(var.data_type, Type::Varchar2 { .. } | Type::Char { .. });
        let v = match fitted(v, &var.data_type, var.not_null, at) {
            Err(Stop::Raised(r)) if line && characters && r.code == 6502 => {
                return Err(raised_in(6502, "ORA-06502: PL/SQL: value or conversion error: character string buffer too small".into(), &[222]));
            }
            other => other?,
        };
        self.variable_mut(p).value = v;
        Ok(())
    }
}
