//! UTL_RAW, by the PL/SQL Packages and Types Reference 23 ("PTR"), chapter UTL_RAW, and as Oracle
//! Database Free 23.26.4 does where the manual is silent or says otherwise (measured; see
//! docs/evidence/plsql.md, "PL/SQL: UTL_RAW on Oracle Database Free 23.26").
//!
//! A RAW is its hexadecimal characters in upper case in [`Value::Text`], of an even length: the
//! representation which `Type::Raw` and the binds of the database already use.

use super::*;

/// The functions of UTL_RAW which this unit has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Function {
    BitAnd,
    BitOr,
    BitXor,
    BitComplement,
    CastToRaw,
    CastToVarchar2,
    CastToNvarchar2,
    CastToBinaryInteger,
    CastFromBinaryInteger,
    CastToNumber,
    CastFromNumber,
    CastToBinaryFloat,
    CastToBinaryDouble,
    CastFromBinaryFloat,
    CastFromBinaryDouble,
    Compare,
    Concat,
    Convert,
    Copies,
    Length,
    Overlay,
    Reverse,
    Substr,
    Translate,
    Transliterate,
    Xrange,
}

/// What a name in UTL_RAW is.
pub(super) enum Named<'n> {
    Function(Function),
    /// One of its constants: BIG_ENDIAN, LITTLE_ENDIAN, MACHINE_ENDIAN.
    Constant(i32),
    Package,
    Unknown(&'n Name),
    NotYet(&'static str),
}

/// The part of a name after UTL_RAW or SYS.UTL_RAW, unless a declaration hides it.
fn of_package<'n>(m: &Machine, name: &'n [Name]) -> Option<&'n [Name]> {
    if m.find(&name[..1]).is_some() {
        return None;
    }
    match name {
        [p, rest @ ..] if p.text == "UTL_RAW" => Some(rest),
        [s, p, rest @ ..] if s.text == "SYS" && p.text == "UTL_RAW" => Some(rest),
        _ => None,
    }
}

pub(super) fn named<'n>(m: &Machine, name: &'n [Name]) -> Option<Named<'n>> {
    Some(match of_package(m, name)? {
        [] => Named::Package,
        [one] => match one.text.as_str() {
            "BIT_AND" => Named::Function(Function::BitAnd),
            "BIT_OR" => Named::Function(Function::BitOr),
            "BIT_XOR" => Named::Function(Function::BitXor),
            "BIT_COMPLEMENT" => Named::Function(Function::BitComplement),
            "CAST_TO_RAW" => Named::Function(Function::CastToRaw),
            "CAST_TO_VARCHAR2" => Named::Function(Function::CastToVarchar2),
            "CAST_TO_NVARCHAR2" => Named::Function(Function::CastToNvarchar2),
            "CAST_TO_BINARY_INTEGER" => Named::Function(Function::CastToBinaryInteger),
            "CAST_FROM_BINARY_INTEGER" => Named::Function(Function::CastFromBinaryInteger),
            "CAST_TO_NUMBER" => Named::Function(Function::CastToNumber),
            "CAST_FROM_NUMBER" => Named::Function(Function::CastFromNumber),
            "CAST_TO_BINARY_FLOAT" => Named::Function(Function::CastToBinaryFloat),
            "CAST_TO_BINARY_DOUBLE" => Named::Function(Function::CastToBinaryDouble),
            "CAST_FROM_BINARY_FLOAT" => Named::Function(Function::CastFromBinaryFloat),
            "CAST_FROM_BINARY_DOUBLE" => Named::Function(Function::CastFromBinaryDouble),
            "COMPARE" => Named::Function(Function::Compare),
            "CONCAT" => Named::Function(Function::Concat),
            "CONVERT" => Named::Function(Function::Convert),
            "COPIES" => Named::Function(Function::Copies),
            "LENGTH" => Named::Function(Function::Length),
            "OVERLAY" => Named::Function(Function::Overlay),
            "REVERSE" => Named::Function(Function::Reverse),
            "SUBSTR" => Named::Function(Function::Substr),
            "TRANSLATE" => Named::Function(Function::Translate),
            "TRANSLITERATE" => Named::Function(Function::Transliterate),
            "XRANGE" => Named::Function(Function::Xrange),
            "BIG_ENDIAN" => Named::Constant(1),
            "LITTLE_ENDIAN" => Named::Constant(2),
            "MACHINE_ENDIAN" => Named::Constant(3),
            _ => Named::Unknown(one),
        },
        _ => Named::NotYet("a name of three parts after UTL_RAW"),
    })
}

/// Whether a name is of UTL_RAW (including its constants), for what the compiler tells undeclared.
pub(super) fn is_package_name(m: &Machine, name: &[Name]) -> bool {
    of_package(m, name).is_some()
}

/// The value of a constant of UTL_RAW in an expression, or of a function without parentheses.
pub(super) fn name_value(m: &mut Machine, name: &[Name], at: Pos) -> Option<Done<Value>> {
    match named(m, name)? {
        Named::Constant(v) => Some(Ok(Value::Integer(v, false))),
        Named::Function(Function::Xrange) => Some(call_value(m, Function::Xrange, &[], at)),
        Named::Function(Function::Concat) => Some(call_value(m, Function::Concat, &[], at)),
        _ => None,
    }
}

/// The family of a constant of UTL_RAW.
pub(super) fn name_family(m: &Machine, name: &[Name]) -> Option<Family> {
    match named(m, name)? {
        Named::Constant(_) => Some(Family::Number),
        _ => None,
    }
}

/// The function of a name, if it is one.
pub(super) fn function_of(m: &Machine, name: &[Name]) -> Option<Function> {
    match named(m, name)? {
        Named::Function(f) => Some(f),
        _ => None,
    }
}

/// The family of the value of a function of UTL_RAW.
pub(super) fn family(f: Function) -> Family {
    match f {
        Function::Length
        | Function::Compare
        | Function::CastToBinaryInteger
        | Function::CastToNumber
        | Function::CastToBinaryFloat
        | Function::CastToBinaryDouble => Family::Number,
        _ => Family::Text,
    }
}

/// Whether a function of UTL_RAW gives a RAW (PL/SQL Packages and Types Reference 23, UTL_RAW, the syntax of each), which its family,
/// that of the texts, does not tell.
pub(super) fn gives_raw(f: Function) -> bool {
    family(f) == Family::Text && !matches!(f, Function::CastToVarchar2 | Function::CastToNvarchar2)
}

/// The type of the value of a function which gives a BINARY_FLOAT or a BINARY_DOUBLE.
pub(super) fn binary_number(f: Function) -> Option<Type> {
    match f {
        Function::CastToBinaryFloat => Some(Type::BinaryFloat { not_null: false }),
        Function::CastToBinaryDouble => Some(Type::BinaryDouble { not_null: false }),
        _ => None,
    }
}

/// The name of a function, as Oracle writes it in a message.
pub(super) fn name_of(f: Function) -> &'static str {
    match f {
        Function::BitAnd => "BIT_AND",
        Function::BitOr => "BIT_OR",
        Function::BitXor => "BIT_XOR",
        Function::BitComplement => "BIT_COMPLEMENT",
        Function::CastToRaw => "CAST_TO_RAW",
        Function::CastToVarchar2 => "CAST_TO_VARCHAR2",
        Function::CastToNvarchar2 => "CAST_TO_NVARCHAR2",
        Function::CastToBinaryInteger => "CAST_TO_BINARY_INTEGER",
        Function::CastFromBinaryInteger => "CAST_FROM_BINARY_INTEGER",
        Function::CastToNumber => "CAST_TO_NUMBER",
        Function::CastFromNumber => "CAST_FROM_NUMBER",
        Function::CastToBinaryFloat => "CAST_TO_BINARY_FLOAT",
        Function::CastToBinaryDouble => "CAST_TO_BINARY_DOUBLE",
        Function::CastFromBinaryFloat => "CAST_FROM_BINARY_FLOAT",
        Function::CastFromBinaryDouble => "CAST_FROM_BINARY_DOUBLE",
        Function::Compare => "COMPARE",
        Function::Concat => "CONCAT",
        Function::Convert => "CONVERT",
        Function::Copies => "COPIES",
        Function::Length => "LENGTH",
        Function::Overlay => "OVERLAY",
        Function::Reverse => "REVERSE",
        Function::Substr => "SUBSTR",
        Function::Translate => "TRANSLATE",
        Function::Transliterate => "TRANSLITERATE",
        Function::Xrange => "XRANGE",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// RAW: a text of hexadecimal characters or a RAW value.
    Raw,
    /// VARCHAR2: text, number or datetime, as Oracle converts to VARCHAR2.
    Text,
    /// BINARY_INTEGER, PLS_INTEGER or NUMBER.
    Int,
    /// BINARY_FLOAT or BINARY_DOUBLE.
    Float,
}

#[derive(Clone, Copy)]
struct Param {
    name: &'static str,
    kind: Kind,
    required: bool,
}

const fn p(name: &'static str, kind: Kind) -> Param {
    Param { name, kind, required: true }
}

const fn opt(name: &'static str, kind: Kind) -> Param {
    Param { name, kind, required: false }
}

const RAW: Kind = Kind::Raw;
const TEXT: Kind = Kind::Text;
const INT: Kind = Kind::Int;

static BIT2: [Param; 2] = [p("r1", RAW), p("r2", RAW)];
static BIT1: [Param; 1] = [p("r", RAW)];
static CAST_TO_RAW: [Param; 1] = [p("c", TEXT)];
static CAST_TO_RAW_RAW: [Param; 1] = [p("r", RAW)];
static CAST_TO_INT: [Param; 2] = [p("r", RAW), opt("endianess", INT)];
static CAST_FROM_INT: [Param; 2] = [p("n", INT), opt("endianess", INT)];
static CAST_TO_NUMBER: [Param; 1] = [p("r", RAW)];
static CAST_FROM_NUMBER: [Param; 1] = [p("n", INT)];
static CAST_TO_FLOAT: [Param; 2] = [p("r", RAW), opt("endianess", INT)];
static CAST_FROM_FLOAT: [Param; 2] = [p("n", Kind::Float), opt("endianess", INT)];
static COMPARE: [Param; 3] = [p("r1", RAW), p("r2", RAW), opt("pad", RAW)];
static CONCAT: [Param; 12] = [
    opt("r1", RAW),
    opt("r2", RAW),
    opt("r3", RAW),
    opt("r4", RAW),
    opt("r5", RAW),
    opt("r6", RAW),
    opt("r7", RAW),
    opt("r8", RAW),
    opt("r9", RAW),
    opt("r10", RAW),
    opt("r11", RAW),
    opt("r12", RAW),
];
static CONVERT: [Param; 3] = [p("r", RAW), p("to_charset", TEXT), p("from_charset", TEXT)];
static COPIES: [Param; 2] = [p("r", RAW), p("n", INT)];
static OVERLAY: [Param; 5] = [p("overlay_str", RAW), p("target", RAW), opt("pos", INT), opt("len", INT), opt("pad", RAW)];
static SUBSTR: [Param; 3] = [p("r", RAW), p("pos", INT), opt("len", INT)];
static TRANSLATE: [Param; 3] = [p("r", RAW), p("from_set", RAW), p("to_set", RAW)];
static TRANSLITERATE: [Param; 4] = [p("r", RAW), opt("to_set", RAW), opt("from_set", RAW), opt("pad", RAW)];
static XRANGE: [Param; 2] = [opt("start_byte", RAW), opt("end_byte", RAW)];

fn params(f: Function) -> &'static [Param] {
    match f {
        Function::BitAnd | Function::BitOr | Function::BitXor => &BIT2,
        Function::BitComplement | Function::Length | Function::Reverse => &BIT1,
        Function::CastToRaw => &CAST_TO_RAW,
        Function::CastToVarchar2 | Function::CastToNvarchar2 => &CAST_TO_RAW_RAW,
        Function::CastToBinaryInteger => &CAST_TO_INT,
        Function::CastFromBinaryInteger => &CAST_FROM_INT,
        Function::CastToNumber => &CAST_TO_NUMBER,
        Function::CastFromNumber => &CAST_FROM_NUMBER,
        Function::CastToBinaryFloat | Function::CastToBinaryDouble => &CAST_TO_FLOAT,
        Function::CastFromBinaryFloat | Function::CastFromBinaryDouble => &CAST_FROM_FLOAT,
        Function::Compare => &COMPARE,
        Function::Concat => &CONCAT,
        Function::Convert => &CONVERT,
        Function::Copies => &COPIES,
        Function::Overlay => &OVERLAY,
        Function::Substr => &SUBSTR,
        Function::Translate => &TRANSLATE,
        Function::Transliterate => &TRANSLITERATE,
        Function::Xrange => &XRANGE,
    }
}

/// Whether a parameter takes a value of a family: as it is, or by an implicit conversion, which a CLOB has to a VARCHAR2 and a BLOB to a RAW
/// (PL/SQL User's Guide 10.2, Table 3-1).
fn accepts(kind: Kind, family: Family) -> bool {
    match kind {
        Kind::Raw => matches!(family, Family::Text | Family::Raw | Family::Lob(LobType::Blob)),
        Kind::Text => matches!(family, Family::Text | Family::Raw | Family::Number | Family::Datetime | Family::Lob(LobType::Clob | LobType::Nclob)),
        Kind::Int | Kind::Float => matches!(family, Family::Number | Family::Text),
    }
}

/// The arguments of a call to the parameters of `f`, by position or by name.
fn arrange(f: Function, args: &[Expr]) -> Result<Vec<Option<usize>>, ArgProblem> {
    let specs = params(f);
    let mut assigned: Vec<Option<usize>> = vec![None; specs.len()];
    let mut named_seen = false;
    let mut positional = 0usize;
    for (i, arg) in args.iter().enumerate() {
        let choice = match &arg.kind {
            ExprKind::Association { choice: Some(choice), .. } => Some(choice),
            ExprKind::Association { choice: None, .. } => return Err(ArgProblem::Wrong),
            _ => None,
        };
        if let Some(choice) = choice {
            let ExprKind::Name(n) = &choice.kind else { return Err(ArgProblem::Wrong) };
            named_seen = true;
            let key = &n[n.len() - 1].text;
            let Some(pi) = specs.iter().position(|p| p.name.eq_ignore_ascii_case(key)) else { return Err(ArgProblem::Wrong) };
            if assigned[pi].is_some() {
                return Err(ArgProblem::Multiple);
            }
            assigned[pi] = Some(i);
        } else {
            if named_seen {
                return Err(ArgProblem::PositionalAfterNamed(i));
            }
            if positional >= specs.len() {
                return Err(ArgProblem::Wrong);
            }
            assigned[positional] = Some(i);
            positional += 1;
        }
    }
    for (pi, spec) in specs.iter().enumerate() {
        if assigned[pi].is_none() && spec.required {
            return Err(ArgProblem::Wrong);
        }
    }
    Ok(assigned)
}

/// What is wrong with the arguments of a function of UTL_RAW at the compilation: PLS-00306 at the
/// call for each argument of a family which its parameter does not take (measured: BIT_AND(1, 2)
/// gives two), or one for a wrong number or name; PLS-00703 for a name twice; PLS-00312 at an
/// argument after a named one.
pub(super) enum Wrong {
    /// `n` PLS-00306 errors at the call.
    Types(usize),
    /// PLS-00703 at the call.
    Multiple,
    /// PLS-00312 at the argument.
    PositionalAfterNamed(usize),
}

pub(super) fn check(m: &Machine, f: Function, args: &[Expr]) -> Option<Wrong> {
    let specs = params(f);
    let assigned = match arrange(f, args) {
        Ok(a) => a,
        Err(ArgProblem::Wrong) => return Some(Wrong::Types(1)),
        Err(ArgProblem::Multiple) => return Some(Wrong::Multiple),
        Err(ArgProblem::PositionalAfterNamed(i)) => return Some(Wrong::PositionalAfterNamed(i)),
    };
    let all_positional = args.iter().all(|a| !matches!(a.kind, ExprKind::Association { .. }));
    let mut bad = 0usize;
    for (pi, spec) in specs.iter().enumerate() {
        let Some(ai) = assigned[pi] else { continue };
        let e = argument_value(&args[ai]);
        if let Some(fam) = family_of(m, e) {
            if !accepts(spec.kind, fam) {
                bad += 1;
            }
        }
    }
    (bad > 0).then_some(Wrong::Types(if all_positional { bad } else { 1 }))
}

/// A call of a function of UTL_RAW in an expression.
pub(super) fn call(m: &mut Machine, name: &[Name], args: &[Expr], at: Pos) -> Option<Done<Value>> {
    let f = function_of(m, name)?;
    Some(call_value(m, f, args, at))
}

fn call_value(m: &mut Machine, f: Function, args: &[Expr], at: Pos) -> Done<Value> {
    let specs = params(f);
    let assigned = match arrange(f, args) {
        Ok(a) => a,
        Err(_) => return Err(Stop::Refused("arguments which do not fit a function of UTL_RAW".into())),
    };
    let mut values: Vec<Option<Value>> = vec![None; specs.len()];
    for (ai, arg) in args.iter().enumerate() {
        let Some(pi) = assigned.iter().position(|&a| a == Some(ai)) else { continue };
        let v = m.value(argument_value(arg))?;
        values[pi] = Some(match specs[pi].kind {
            Kind::Text => for_varchar2(v, at)?,
            Kind::Raw => for_raw(v, at)?,
            Kind::Int | Kind::Float => v,
        });
    }
    match f {
        Function::BitAnd | Function::BitOr | Function::BitXor => {
            let a = raw_arg(&values[0], at)?;
            let b = raw_arg(&values[1], at)?;
            let (Some(a), Some(b)) = (a, b) else { return Ok(Value::Null) };
            let n = a.len().max(b.len());
            let mut out = Vec::with_capacity(n);
            for i in 0..n {
                let x = a.get(i).copied();
                let y = b.get(i).copied();
                out.push(match (f, x, y) {
                    (Function::BitAnd, Some(x), Some(y)) => x & y,
                    (Function::BitOr, Some(x), Some(y)) => x | y,
                    (Function::BitXor, Some(x), Some(y)) => x ^ y,
                    (_, Some(x), None) | (_, None, Some(x)) => x,
                    _ => 0,
                });
            }
            Ok(raw_value(out))
        }
        Function::BitComplement => {
            let Some(a) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            Ok(raw_value(a.into_iter().map(|b| !b).collect()))
        }
        Function::Length => {
            let Some(a) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            Ok(Value::Number(Number::from_i32(a.len() as i32)))
        }
        Function::Reverse => {
            let Some(mut a) = raw_arg(&values[0], at)? else { return Err(error(307, None)) };
            if a.is_empty() {
                return Err(error(307, None));
            }
            a.reverse();
            Ok(raw_value(a))
        }
        Function::Substr => {
            let Some(a) = raw_arg(&values[0], at)? else { return Err(error(380, None)) };
            if a.is_empty() {
                return Err(error(380, None));
            }
            let pos = match &values[1] {
                Some(v) if v.is_null_like() => 1,
                Some(v) => int_arg(v, at, Some(380))?,
                None => 1,
            };
            let len = match &values[2] {
                Some(v) if v.is_null_like() => None,
                Some(v) => Some(int_arg(v, at, Some(380))?),
                None => None,
            };
            let n = a.len() as i32;
            let start = if pos > 0 {
                pos - 1
            } else if pos == 0 {
                0
            } else {
                n + pos
            };
            if start < 0 || start >= n {
                return Err(error(380, None));
            }
            let start = start as usize;
            let len = match len {
                None => a.len() - start,
                Some(l) if l < 1 || l as usize > a.len() - start => return Err(error(380, None)),
                Some(l) => l as usize,
            };
            Ok(raw_value(a[start..start + len].to_vec()))
        }
        Function::Concat => {
            let mut out = Vec::new();
            for v in &values {
                if let Some(a) = raw_arg(v, at)? {
                    out.extend(a);
                }
            }
            if out.len() > 32767 {
                return Err(error(216, Some("raw variable length too long")));
            }
            Ok(raw_value(out))
        }
        Function::Compare => {
            let a = raw_arg(&values[0], at)?.unwrap_or_default();
            let b = raw_arg(&values[1], at)?.unwrap_or_default();
            let pad = raw_arg(&values[2], at)?.and_then(|p| p.first().copied()).unwrap_or(0);
            let n = a.len().max(b.len());
            for i in 0..n {
                let x = a.get(i).copied().unwrap_or(pad);
                let y = b.get(i).copied().unwrap_or(pad);
                if x != y {
                    return Ok(Value::Number(Number::from_i32(i as i32 + 1)));
                }
            }
            Ok(Value::Number(Number::ZERO))
        }
        Function::Translate => {
            let Some(r) = raw_arg(&values[0], at)? else { return Err(error(258, None)) };
            let Some(from) = raw_arg(&values[1], at)? else { return Err(error(258, None)) };
            let Some(to) = raw_arg(&values[2], at)? else { return Err(error(258, None)) };
            if r.is_empty() || from.is_empty() || to.is_empty() {
                return Err(error(258, None));
            }
            let mut out = Vec::with_capacity(r.len());
            for b in r {
                match from.iter().position(|x| *x == b) {
                    Some(i) => {
                        if let Some(t) = to.get(i) {
                            out.push(*t);
                        }
                    }
                    None => out.push(b),
                }
            }
            Ok(raw_value(out))
        }
        Function::Transliterate => {
            let Some(r) = raw_arg(&values[0], at)? else { return Err(error(269, None)) };
            if r.is_empty() {
                return Err(error(269, None));
            }
            let to = raw_arg(&values[1], at)?.unwrap_or_default();
            let from: Vec<u8> = match raw_arg(&values[2], at)? {
                Some(f) => f,
                None => (0u8..=255).collect(),
            };
            let pad = raw_arg(&values[3], at)?.and_then(|p| p.first().copied()).unwrap_or(0);
            let mut out = Vec::with_capacity(r.len());
            for b in r {
                match from.iter().position(|x| *x == b) {
                    Some(i) => out.push(to.get(i).copied().unwrap_or(pad)),
                    None => out.push(b),
                }
            }
            Ok(raw_value(out))
        }
        Function::Copies => {
            let Some(r) = raw_arg(&values[0], at)? else { return Err(error(290, None)) };
            if r.is_empty() {
                return Err(error(290, None));
            }
            let Some(v) = &values[1] else { return Err(error(290, None)) };
            if v.is_null_like() {
                return Err(error(290, None));
            }
            let n = int_arg(v, at, Some(290))?;
            if n < 1 {
                return Err(error(290, None));
            }
            let total = r.len().checked_mul(n as usize);
            let out = match total {
                Some(total) if total <= 32767 => {
                    let mut out = Vec::with_capacity(total);
                    for _ in 0..n {
                        out.extend_from_slice(&r);
                    }
                    out
                }
                _ => return Err(error(290, None)),
            };
            Ok(raw_value(out))
        }
        Function::Overlay => {
            let Some(overlay) = raw_arg(&values[0], at)? else { return Err(error(281, None)) };
            if overlay.is_empty() {
                return Err(error(281, None));
            }
            let Some(target) = raw_arg(&values[1], at)? else { return Err(error(281, None)) };
            let pos = match &values[2] {
                Some(v) if v.is_null_like() => 1,
                Some(v) => int_arg(v, at, Some(281))?,
                None => 1,
            };
            if pos < 1 {
                return Err(error(281, None));
            }
            let len = match &values[3] {
                Some(v) if v.is_null_like() => overlay.len() as i32,
                Some(v) => int_arg(v, at, Some(281))?,
                None => overlay.len() as i32,
            };
            if len < 0 {
                return Err(error(281, None));
            }
            let pad = raw_arg(&values[4], at)?.and_then(|p| p.first().copied()).unwrap_or(0);
            let pos = pos as usize - 1;
            let len = len as usize;
            let mut out = target;
            if out.len() < pos {
                out.resize(pos, pad);
            }
            let end = pos + len;
            if out.len() < end {
                out.resize(end, pad);
            }
            for i in 0..len {
                out[pos + i] = overlay.get(i).copied().unwrap_or(pad);
            }
            if out.len() > 32767 {
                return Err(error(281, None));
            }
            Ok(raw_value(out))
        }
        Function::Xrange => {
            let start = raw_arg(&values[0], at)?.and_then(|b| b.first().copied()).unwrap_or(0);
            let end = raw_arg(&values[1], at)?.and_then(|b| b.first().copied()).unwrap_or(0xFF);
            let mut out = Vec::new();
            let mut b = start;
            loop {
                out.push(b);
                if b == end {
                    break;
                }
                b = b.wrapping_add(1);
            }
            Ok(raw_value(out))
        }
        Function::CastToRaw => {
            let Some(v) = &values[0] else { return Ok(Value::Null) };
            if v.is_null_like() {
                return Ok(Value::Null);
            }
            let text = as_text(v, at)?;
            // The bytes of the text in the database character set (T0455).
            let bytes = text_encoded(&text)?;
            if bytes.len() > 32767 {
                return Err(value_error(Some("character string buffer too small"), at));
            }
            Ok(raw_value(bytes))
        }
        Function::CastToVarchar2 => {
            let Some(bytes) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            if !bytes.is_ascii() {
                // Bytes of characters other than ASCII in another database character set (T0455).
                only_in_al32utf8("UTL_RAW.CAST_TO_VARCHAR2 of bytes other than ASCII")?;
            }
            match String::from_utf8(bytes) {
                Ok(s) => Ok(Value::Text(s)),
                Err(_) => Err(not_yet("UTL_RAW.CAST_TO_VARCHAR2 of bytes which are not valid UTF-8 (Oracle keeps the bytes; a text of this interpreter is UTF-8)")),
            }
        }
        Function::CastToNvarchar2 => {
            let Some(bytes) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            if bytes.len() % 2 != 0 {
                return Err(not_yet("UTL_RAW.CAST_TO_NVARCHAR2 of an odd number of bytes, which is no AL16UTF16"));
            }
            let units: Vec<u16> = bytes.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            match String::from_utf16(&units) {
                Ok(s) => Ok(Value::Text(s)),
                Err(_) => Err(not_yet("UTL_RAW.CAST_TO_NVARCHAR2 of bytes which are not AL16UTF16")),
            }
        }
        Function::CastFromBinaryInteger => {
            if let Some(v) = &values[1] {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
            }
            let Some(v) = &values[0] else { return Ok(Value::Null) };
            if v.is_null_like() {
                return Ok(Value::Null);
            }
            let n = int_arg(v, at, None)?;
            let endian = endian_arg(&values[1], at, 416)?;
            let bytes = match endian {
                1 => n.to_be_bytes(),
                _ => n.to_le_bytes(),
            };
            Ok(raw_value(bytes.to_vec()))
        }
        Function::CastToBinaryInteger => {
            if let Some(v) = &values[1] {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
            }
            let Some(bytes) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            if bytes.len() > 4 {
                return Err(error(406, None));
            }
            let endian = endian_arg(&values[1], at, 406)?;
            let mut b = bytes.clone();
            if endian != 1 {
                b.reverse();
            }
            let mut full = [0u8; 4];
            full[4 - b.len()..].copy_from_slice(&b);
            Ok(Value::Integer(i32::from_be_bytes(full), false))
        }
        Function::CastFromNumber => {
            let Some(v) = &values[0] else { return Ok(Value::Null) };
            if v.is_null_like() {
                return Ok(Value::Null);
            }
            let n = number_arg(v, at)?;
            Ok(raw_value(number_bytes(&n)))
        }
        Function::CastToNumber => {
            let Some(bytes) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            if bytes.is_empty() {
                return Ok(Value::Null);
            }
            let n = number_from_bytes(&bytes).ok_or_else(|| error(388, None))?;
            Ok(Value::Number(n))
        }
        Function::CastFromBinaryFloat | Function::CastFromBinaryDouble => {
            if let Some(v) = &values[1] {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
            }
            let Some(v) = &values[0] else { return Ok(Value::Null) };
            if v.is_null_like() {
                return Ok(Value::Null);
            }
            let line = if f == Function::CastFromBinaryFloat { 436 } else { 456 };
            let endian = endian_arg(&values[1], at, line)?;
            let text = as_text(v, at)?;
            let bytes = if f == Function::CastFromBinaryFloat {
                let x: f32 = text.parse().map_err(|_| value_error(None, at))?;
                match endian {
                    1 => x.to_be_bytes().to_vec(),
                    _ => x.to_le_bytes().to_vec(),
                }
            } else {
                let x: f64 = text.parse().map_err(|_| value_error(None, at))?;
                match endian {
                    1 => x.to_be_bytes().to_vec(),
                    _ => x.to_le_bytes().to_vec(),
                }
            };
            Ok(raw_value(bytes))
        }
        Function::CastToBinaryFloat | Function::CastToBinaryDouble => {
            if let Some(v) = &values[1] {
                if v.is_null_like() {
                    return Ok(Value::Null);
                }
            }
            let Some(bytes) = raw_arg(&values[0], at)? else { return Ok(Value::Null) };
            let line = if f == Function::CastToBinaryFloat { 426 } else { 446 };
            let endian = endian_arg(&values[1], at, line)?;
            if f == Function::CastToBinaryFloat {
                if bytes.len() < 4 {
                    return Err(error(426, None));
                }
                let mut b = [bytes[0], bytes[1], bytes[2], bytes[3]];
                if endian != 1 {
                    b.reverse();
                }
                let x = f32::from_be_bytes(b);
                float32_value(x, at)
            } else {
                if bytes.len() < 8 {
                    return Err(error(446, None));
                }
                let mut b = [0u8; 8];
                for i in 0..8 {
                    b[i] = bytes[i];
                }
                if endian != 1 {
                    b.reverse();
                }
                let x = f64::from_be_bytes(b);
                float64_value(x, at)
            }
        }
        Function::Convert => {
            let Some(bytes) = raw_arg(&values[0], at)? else { return Err(error(327, None)) };
            let to = match &values[1] {
                Some(v) if !v.is_null_like() => as_text(v, at)?,
                _ => return Err(error(327, None)),
            };
            let from = match &values[2] {
                Some(v) if !v.is_null_like() => as_text(v, at)?,
                _ => return Err(error(327, None)),
            };
            let text = convert_decode(&bytes, &from).ok_or_else(|| error(327, None))?;
            let mut out = convert_encode(&text, &to).ok_or_else(|| error(327, None))?;
            out.truncate(32767);
            Ok(raw_value(out))
        }
    }
}

/// PLS-00306 for the named arguments of HEXTORAW or RAWTOHEX, and the mapping of the argument to
/// the parameter of the name which Oracle gives it (`c` and `r`).
fn single_func_name(f: &str) -> Option<&'static str> {
    match f {
        "HEXTORAW" => Some("C"),
        "RAWTOHEX" => Some("R"),
        _ => None,
    }
}

pub(super) fn check_single(name: &str, args: &[Expr]) -> Option<Wrong> {
    let param = single_func_name(name)?;
    match args {
        [a] => match &a.kind {
            ExprKind::Association { choice: Some(c), .. } => {
                let ExprKind::Name(n) = &c.kind else { return Some(Wrong::Types(1)) };
                let key = &n[n.len() - 1].text;
                if key == param {
                    None
                } else {
                    Some(Wrong::Types(1))
                }
            }
            ExprKind::Association { choice: None, .. } => Some(Wrong::Types(1)),
            _ => None,
        },
        _ => Some(Wrong::Types(1)),
    }
}

fn single_arg(args: &[Expr]) -> &Expr {
    match args.first() {
        Some(Expr { kind: ExprKind::Association { value, .. }, .. }) => value,
        Some(a) => a,
        None => unreachable!("checked at compilation"),
    }
}

impl Machine<'_> {
    /// HEXTORAW: hexadecimal characters to a RAW (SQL Language Reference 23, HEXTORAW). "CLOBs can be passed in as arguments through implicit
    /// data conversion" (SQL Language Reference 19, HEXTORAW).
    pub(super) fn hextoraw(&mut self, args: &[Expr], at: Pos) -> Done<Value> {
        let a = single_arg(args);
        let v = for_varchar2(self.value(a)?, at)?;
        if v.is_null_like() {
            return Ok(Value::Null);
        }
        let s = as_text(&v, at)?;
        let bytes = hex_bytes(&s, at)?;
        Ok(raw_value(bytes))
    }

    /// RAWTOHEX: a RAW, a text of hexadecimal characters or a BLOB to text in upper case. It takes "BLOB values of up to 16380 bytes" (LR 19,
    /// ch. 2, "SQL Functions in PL/SQL Expressions").
    pub(super) fn rawtohex(&mut self, args: &[Expr], at: Pos) -> Done<Value> {
        let a = single_arg(args);
        let v = self.value(a)?;
        if matches!(&v, Value::Lob(l) if l.kind == LobType::Blob && l.units.len() > 16380) {
            return Err(not_yet("RAWTOHEX of a BLOB of more than 16380 bytes, which the PL/SQL Language Reference 19 does not allow"));
        }
        let v = for_raw(v, at)?;
        if v.is_null_like() {
            return Ok(Value::Null);
        }
        let s = match &v {
            Value::Text(s) | Value::Char(s) => s.clone(),
            _ => return Err(not_yet("RAWTOHEX of this value")),
        };
        let bytes = hex_bytes(&s, at)?;
        if bytes.len() * 2 > 32767 {
            return Err(value_error(Some("character string buffer too small"), at));
        }
        Ok(Value::Text(hex_text(&bytes)))
    }
}

fn error(line: u32, detail: Option<&str>) -> Stop {
    let message = match detail {
        Some(d) => format!("ORA-06502: PL/SQL: value or conversion error: {d}"),
        None => "ORA-06502: PL/SQL: value or conversion error".into(),
    };
    let mut r = Raised::new(6502, message);
    r.lines.push(Trace::Package("SYS.UTL_RAW", line));
    Stop::Raised(r)
}

fn hex_text(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02X}"));
    }
    out
}

pub(super) fn raw_value(bytes: Vec<u8>) -> Value {
    if bytes.is_empty() {
        Value::Null
    } else {
        Value::Text(hex_text(&bytes))
    }
}

/// Hexadecimal characters as bytes: upper case, with a 0 in front of an odd number, or
/// `hex to raw conversion error`.
fn hex_bytes(s: &str, at: Pos) -> Done<Vec<u8>> {
    let t = s.to_ascii_uppercase();
    if !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(value_error(Some("hex to raw conversion error"), at));
    }
    let hex = if t.len() % 2 == 1 { format!("0{t}") } else { t };
    let mut out = Vec::with_capacity(hex.len() / 2);
    let b = hex.as_bytes();
    for i in (0..b.len()).step_by(2) {
        let d = |c: u8| -> u8 {
            match c {
                b'0'..=b'9' => c - b'0',
                _ => c - b'A' + 10,
            }
        };
        out.push(d(b[i]) * 16 + d(b[i + 1]));
    }
    Ok(out)
}

fn raw_arg(v: &Option<Value>, at: Pos) -> Done<Option<Vec<u8>>> {
    let Some(v) = v else { return Ok(None) };
    if v.is_null_like() {
        return Ok(None);
    }
    let s = match v {
        Value::Text(s) | Value::Char(s) => s.as_str(),
        _ => return Err(not_yet("a value of this type as RAW")),
    };
    Ok(Some(hex_bytes(s, at)?))
}

fn overflow(line: Option<u32>) -> Stop {
    let mut r = Raised::new(1426, "ORA-01426: numeric overflow".into());
    if let Some(line) = line {
        r.lines.push(Trace::Package("SYS.UTL_RAW", line));
    }
    Stop::Raised(r)
}

fn number_arg(v: &Value, at: Pos) -> Done<Number> {
    match v {
        Value::Number(n) => Ok(n.clone()),
        Value::Integer(i, _) => Ok(Number::from_i32(*i)),
        Value::Text(s) | Value::Char(s) => convert::parse_number(s, &Nls::session()).map_err(|_| value_error(None, at)),
        _ => Err(not_yet("this value as a NUMBER")),
    }
}

fn int_arg(v: &Value, at: Pos, line: Option<u32>) -> Done<i32> {
    let n = number_arg(v, at)?;
    let r = n.round_scale(0);
    match r.as_integer() {
        Some(i) if i >= i32::MIN as i64 && i <= i32::MAX as i64 => Ok(i as i32),
        _ => Err(overflow(line)),
    }
}

fn endian_arg(v: &Option<Value>, at: Pos, line: u32) -> Done<u8> {
    let endian = match v {
        None => 1,
        Some(v) if v.is_null_like() => return Err(Stop::Refused("a NULL endianess which returns NULL".into())),
        Some(v) => int_arg(v, at, Some(line))?,
    };
    if !(1..=3).contains(&endian) {
        return Err(error(line, None));
    }
    // MACHINE_ENDIAN is the little endian of Oracle on x86_64.
    Ok(if endian == 1 { 1 } else { 2 })
}

/// The binary form of a NUMBER of Oracle, by the measurements of Oracle Database Free 23.26.4:
/// zero is x'80'; positive begins with exponent + 192 and digits + 1; negative is the complement
/// with a final x'66'.
fn number_bytes(n: &Number) -> Vec<u8> {
    if n.is_zero() {
        return vec![0x80];
    }
    let (dec, point) = n.decimal();
    let point = point;
    let pad = point.rem_euclid(2) as usize;
    let mut padded = vec![0u8; pad];
    padded.extend_from_slice(&dec);
    if padded.len() % 2 == 1 {
        padded.push(0);
    }
    let digits: Vec<u8> = padded.chunks(2).map(|p| p[0] * 10 + p[1]).collect();
    let end = digits.iter().rposition(|&d| d != 0).map_or(0, |i| i + 1);
    let digits = &digits[..end];
    let exponent = ((point + pad as i64) / 2) as i32;
    let mut out = Vec::with_capacity(digits.len() + 2);
    if n.is_negative() {
        out.push((255 - (exponent + 192)) as u8);
        for &d in digits {
            out.push(101u8.wrapping_sub(d));
        }
        out.push(0x66);
    } else {
        out.push((exponent + 192) as u8);
        for &d in digits {
            out.push(d + 1);
        }
    }
    out
}

fn number_from_bytes(bytes: &[u8]) -> Option<Number> {
    if bytes.len() == 1 && bytes[0] == 0x80 {
        return Some(Number::ZERO);
    }
    if bytes.len() < 2 {
        return None;
    }
    let first = bytes[0];
    let (negative, exponent) = if first >= 0x80 {
        (false, first as i32 - 192)
    } else if first < 0x80 {
        (true, 63 - first as i32)
    } else {
        return None;
    };
    let mut digits = Vec::new();
    if negative {
        if bytes.len() < 2 || *bytes.last()? != 0x66 {
            return None;
        }
        for &b in &bytes[1..bytes.len() - 1] {
            if b >= 101 {
                return None;
            }
            digits.push(101 - b);
        }
    } else {
        for &b in &bytes[1..] {
            if b == 0 || b > 100 {
                return None;
            }
            digits.push(b - 1);
        }
    }
    if digits.len() > 20 || digits.iter().any(|d| *d > 99) {
        return None;
    }
    Some(Number::from_digits(negative, digits, exponent)?)
}

fn float32_value(x: f32, at: Pos) -> Done<Value> {
    if !x.is_finite() {
        return Err(not_yet("a BINARY_FLOAT which is infinite or NaN"));
    }
    let s = format!("{x:.8e}");
    let n = Number::parse(&s).ok_or_else(|| not_yet("this BINARY_FLOAT"))?;
    let _ = at;
    Ok(Value::Number(n))
}

fn float64_value(x: f64, at: Pos) -> Done<Value> {
    if !x.is_finite() {
        return Err(not_yet("a BINARY_DOUBLE which is infinite or NaN"));
    }
    let s = format!("{x:.16e}");
    let n = Number::parse(&s).ok_or_else(|| not_yet("this BINARY_DOUBLE"))?;
    let _ = at;
    Ok(Value::Number(n))
}

fn charset_name(s: &str) -> String {
    let t = s.trim().to_ascii_uppercase();
    match t.rsplit_once('.') {
        Some((_, c)) => c.to_string(),
        None => t,
    }
}

fn convert_decode(bytes: &[u8], charset: &str) -> Option<String> {
    match charset_name(charset).as_str() {
        "AL32UTF8" | "UTF8" => String::from_utf8(bytes.to_vec()).ok(),
        "WE8ISO8859P1" | "US7ASCII" => {
            if charset_name(charset) == "US7ASCII" && bytes.iter().any(|b| *b >= 0x80) {
                return None;
            }
            Some(bytes.iter().map(|b| char::from(*b)).collect())
        }
        _ => None,
    }
}

fn convert_encode(text: &str, charset: &str) -> Option<Vec<u8>> {
    match charset_name(charset).as_str() {
        "AL32UTF8" | "UTF8" => Some(text.as_bytes().to_vec()),
        "WE8ISO8859P1" | "US7ASCII" => {
            let ascii = charset_name(charset) == "US7ASCII";
            let mut out = Vec::new();
            for c in text.chars() {
                let u = c as u32;
                if ascii && u > 0x7F || u > 0xFF {
                    return None;
                }
                out.push(u as u8);
            }
            Some(out)
        }
        _ => None,
    }
}
