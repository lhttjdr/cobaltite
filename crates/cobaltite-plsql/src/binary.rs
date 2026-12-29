//! BINARY_FLOAT and BINARY_DOUBLE (LR 23, ch. 3, "BINARY_FLOAT and BINARY_DOUBLE Data Types";
//! SQL Language Reference 23, ch. 2, "Floating-Point Numbers" and "Numeric Precedence"; ch. 7,
//! TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL): IEEE 754 single and double precision, with NaN and
//! the infinities. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4
//! (2026-12-21); the cases are in tests/cases/binary_float.toml.
//!
//! A child of `run`, whose values and errors it uses.

use super::*;
use crate::elementary;

/// The constants of the package STANDARD of the two types (LR 23, ch. 3, Table 3-1 "Predefined
/// PL/SQL BINARY_FLOAT and BINARY_DOUBLE Constants").
const CONSTANTS: &[&str] = &[
    "BINARY_FLOAT_NAN",
    "BINARY_FLOAT_INFINITY",
    "BINARY_FLOAT_MAX_NORMAL",
    "BINARY_FLOAT_MIN_NORMAL",
    "BINARY_FLOAT_MAX_SUBNORMAL",
    "BINARY_FLOAT_MIN_SUBNORMAL",
    "BINARY_DOUBLE_NAN",
    "BINARY_DOUBLE_INFINITY",
    "BINARY_DOUBLE_MAX_NORMAL",
    "BINARY_DOUBLE_MIN_NORMAL",
    "BINARY_DOUBLE_MAX_SUBNORMAL",
    "BINARY_DOUBLE_MIN_SUBNORMAL",
];

/// The name of a constant, as the static name which `sql_function` gives.
pub(super) fn constant_name(name: &str) -> Option<&'static str> {
    CONSTANTS.iter().copied().find(|c| *c == name)
}

/// The value of a constant (measured: BINARY_FLOAT_MAX_SUBNORMAL is 1.17549421E-038,
/// BINARY_DOUBLE_MIN_SUBNORMAL 4.9406564584124654E-324).
pub(super) fn constant(name: &str) -> Option<Value> {
    Some(match name {
        "BINARY_FLOAT_NAN" => Value::Float(f32::NAN),
        "BINARY_FLOAT_INFINITY" => Value::Float(f32::INFINITY),
        "BINARY_FLOAT_MAX_NORMAL" => Value::Float(f32::MAX),
        "BINARY_FLOAT_MIN_NORMAL" => Value::Float(f32::MIN_POSITIVE),
        "BINARY_FLOAT_MAX_SUBNORMAL" => Value::Float(f32::from_bits(0x007F_FFFF)),
        "BINARY_FLOAT_MIN_SUBNORMAL" => Value::Float(f32::from_bits(1)),
        "BINARY_DOUBLE_NAN" => Value::Double(f64::NAN),
        "BINARY_DOUBLE_INFINITY" => Value::Double(f64::INFINITY),
        "BINARY_DOUBLE_MAX_NORMAL" => Value::Double(f64::MAX),
        "BINARY_DOUBLE_MIN_NORMAL" => Value::Double(f64::MIN_POSITIVE),
        "BINARY_DOUBLE_MAX_SUBNORMAL" => Value::Double(f64::from_bits(0x000F_FFFF_FFFF_FFFF)),
        "BINARY_DOUBLE_MIN_SUBNORMAL" => Value::Double(f64::from_bits(1)),
        _ => return None,
    })
}

/// Whether a value is one of the two types.
pub(super) fn is_binary(v: &Value) -> bool {
    matches!(v, Value::Float(_) | Value::Double(_))
}

/// The text of a value, as PL/SQL converts it to VARCHAR2 and TO_CHAR without a format gives it:
/// the significant digits, 9 of a BINARY_FLOAT and 17 of a BINARY_DOUBLE, without the zeros at
/// the end but one after the point, and an exponent of a sign and three digits; 0 for zero of
/// either sign, and Nan, Inf and -Inf (measured: 0.1d is 1.0000000000000001E-001, 0.1f
/// 1.00000001E-001, 2d 2.0E+000, -0.0d 0, 0d/0 Nan).
/// The decimal character is that of the session (measured: 1.5d is 1,5E+000 with NLS_NUMERIC_CHARACTERS ',.').
pub(super) fn text_form(v: &Value, at: Pos) -> Option<Done<String>> {
    let (x, digits) = match v {
        Value::Float(f) => (f64::from(*f), 9),
        Value::Double(d) => (*d, 17),
        _ => return None,
    };
    Some(convert::with_decimal(text_of(x, digits), &Nls::session()).map_err(|l| lost(l, at)))
}

fn text_of(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "Nan".into();
    }
    if x.is_infinite() {
        return if x < 0.0 { "-Inf".into() } else { "Inf".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    // Rust's exponent form with digits - 1 after the point is %.{digits}g of C.
    let s = format!("{:.*e}", digits - 1, x);
    let (mantissa, exp) = s.split_once('e').expect("an exponent form");
    let exp: i32 = exp.parse().expect("an exponent");
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", mantissa),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let frac = frac.trim_end_matches('0');
    let frac = if frac.is_empty() { "0" } else { frac };
    format!("{sign}{int}.{frac}E{}{:03}", if exp < 0 { '-' } else { '+' }, exp.unsigned_abs())
}

/// A value as a NUMBER: the decimal of its 17 (BINARY_DOUBLE) or 9 (BINARY_FLOAT) significant
/// digits (measured: 0.1d is .10000000000000001, 0.1f .100000001, 1.5e-130d
/// 1.4999999999999999E-130), and zero below the range of NUMBER (measured: 1e-131d, 1e-300d).
/// NaN is ORA-06502 (measured). An infinity and a value of 1.0 x 10^126 or more, which no NUMBER
/// holds (SQL Language Reference 23, NUMBER Data Type), are refused: Oracle Database Free 23.26.4
/// makes them a NUMBER which it shows as `~` (measured: NUMBER := BINARY_DOUBLE_INFINITY, := 1e300d,
/// TO_NUMBER(BINARY_DOUBLE_INFINITY)), without an error.
pub(super) fn to_number(v: &Value, at: Pos) -> Done<Number> {
    let (x, digits) = match v {
        Value::Float(f) => (f64::from(*f), 9),
        Value::Double(d) => (*d, 17),
        _ => return Err(Stop::Refused("a value which is no BINARY_FLOAT or BINARY_DOUBLE as one".into())),
    };
    if x.is_nan() {
        return Err(value_error(None, at));
    }
    let beyond = || Stop::Refused("a BINARY_FLOAT or BINARY_DOUBLE infinity, or one of 1.0E+126 or more, as a NUMBER, which Oracle Database Free 23.26.4 makes a NUMBER it shows as ~ (docs/evidence/plsql.md)".into());
    if x.is_infinite() {
        return Err(beyond());
    }
    if x == 0.0 {
        return Ok(Number::ZERO);
    }
    let s = format!("{:.*e}", digits - 1, x);
    match Number::parse(&s) {
        Some(n) if n.literal_underflow() => Ok(Number::ZERO),
        Some(n) if !n.literal_out_of_range() => Ok(n),
        _ => Err(beyond()),
    }
}

/// A NUMBER as a BINARY_DOUBLE: the nearest one to its decimal.
pub(super) fn number_to_double(n: &Number) -> f64 {
    if n.is_zero() {
        return 0.0;
    }
    let (d, point) = n.decimal();
    let digits: String = d.iter().map(|x| char::from(b'0' + x)).collect();
    let text = format!("{}0.{digits}e{point}", if n.is_negative() { "-" } else { "" });
    text.parse().unwrap_or(0.0)
}

/// A text as a BINARY_DOUBLE, as TO_BINARY_DOUBLE and the implicit conversion read it: blanks
/// around it, a number in decimal or with an exponent, and NaN, INF and INFINITY in any case,
/// with a sign before the infinities (measured: ' 1.5 ', '1e400' is Inf, '1e-400' 0, '-INF',
/// 'nan'); anything else is ORA-06502 without a detail (measured: '1,5', '  ', 'x').
pub(super) fn text_to_double(t: &str, at: Pos) -> Done<f64> {
    let s = t.trim_matches(' ');
    let nls = Nls::session();
    if s.contains(['.', ',']) {
        nls.known().map_err(|l| lost(l, at))?;
    }
    // A point is no decimal character where the session has another one (measured: '1.5' is ORA-06502 with ',.', and '1,5' is 1.5).
    let upper: String = s.chars().map(|c| if c == nls.decimal { '.' } else if c == '.' { ' ' } else { c.to_ascii_uppercase() }).collect();
    let (sign, body) = match upper.strip_prefix('-') {
        Some(b) => (-1.0, b),
        None => (1.0, upper.strip_prefix('+').unwrap_or(&upper)),
    };
    match body {
        "NAN" if sign > 0.0 && !upper.starts_with('+') => return Ok(f64::NAN),
        "INF" | "INFINITY" => return Ok(sign * f64::INFINITY),
        _ => {}
    }
    let numeric = !body.is_empty()
        && body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'E' | '+' | '-'))
        && body.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '.');
    if !numeric {
        return Err(value_error(None, at));
    }
    match body.parse::<f64>() {
        // Without a sign if it is 0 (measured: 1 / TO_BINARY_DOUBLE of '-0' and of '-1e-400' is Inf).
        Ok(x) => Ok(sign * x + 0.0),
        Err(_) => Err(value_error(None, at)),
    }
}

/// A value as a BINARY_DOUBLE: a number, a text, or either of the two types.
pub(super) fn as_double(v: &Value, at: Pos) -> Done<f64> {
    Ok(match v {
        Value::Double(d) => *d,
        Value::Float(f) => f64::from(*f),
        Value::Number(n) => number_to_double(n),
        Value::Integer(i, _) => f64::from(*i),
        Value::Boolean(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        v => match v.text_of() {
            Some(t) => text_to_double(t, at)?,
            None => return Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
        },
    })
}

/// A value as a BINARY_FLOAT: a NUMBER or a text by its BINARY_DOUBLE first (measured:
/// 1.0000000596046447753906251 is 1, as the BINARY_DOUBLE between is a tie which goes to even).
pub(super) fn as_float(v: &Value, at: Pos) -> Done<f32> {
    Ok(match v {
        Value::Float(f) => *f,
        // A number too small is a zero with its sign, a text one without (measured: 1 / TO_BINARY_FLOAT(-1e-60) is -Inf, of '-1e-60' Inf).
        v @ (Value::Double(_) | Value::Number(_) | Value::Integer(..) | Value::Boolean(_)) => as_double(v, at)? as f32,
        v => as_double(v, at)? as f32 + 0.0,
    })
}

/// The kind of the result of an operation with a value of either type: BINARY_DOUBLE if one is
/// a BINARY_DOUBLE, else BINARY_FLOAT (SQL Language Reference 23, "Numeric Precedence").
fn top(x: &Value, y: &Value) -> Option<bool> {
    match (x, y) {
        (Value::Double(_), _) | (_, Value::Double(_)) => Some(true),
        (Value::Float(_), _) | (_, Value::Float(_)) => Some(false),
        _ => None,
    }
}

/// Arithmetic with a value of either type: IEEE arithmetic, without an error for a divisor of
/// zero or an overflow (measured: 1d/0 is Inf, 0d/0 Nan, 1e308d*10 Inf); MOD is the remainder
/// with the sign of the dividend, and MOD(x, 0) is x (measured: -7.5d MOD 2 is -1.5, MOD(7d, 0)
/// 7); `**` is a BINARY_DOUBLE (measured: 2f**0.5 has 17 digits). A zero of `+`, `-` and `*` has the sign of IEEE 754, one of `/`
/// and MOD has none (measured: 1 / (-5d * x) of a 0 is -Inf, 1 / (x / -5d) and 1 / MOD(-4d, 2) Inf). `None` if neither is one.
pub(super) fn arithmetic(op: Binary, x: &Value, y: &Value, at: Pos) -> Option<Done<Value>> {
    let double = top(x, y)?;
    Some((|| {
        let double = double || op == Binary::Power;
        let (a, b) = (as_double(x, at)?, as_double(y, at)?);
        let (a, b) = if double { (a, b) } else { (f64::from(a as f32), f64::from(b as f32)) };
        let r = match op {
            Binary::Plus => a + b,
            Binary::Minus => a - b,
            Binary::Times => a * b,
            Binary::Divide => a / b + 0.0,
            Binary::Modulo => {
                let rest = if b == 0.0 { a } else { a % b };
                rest + 0.0
            }
            Binary::Power => elementary::power(a, b),
            _ => return Err(Stop::Refused("an operator which is no arithmetic".into())),
        };
        Ok(if double {
            Value::Double(r)
        } else {
            // Each operation of BINARY_FLOAT is rounded to single precision.
            let (fa, fb) = (a as f32, b as f32);
            Value::Float(match op {
                Binary::Plus => fa + fb,
                Binary::Minus => fa - fb,
                Binary::Times => fa * fb,
                Binary::Divide => fa / fb + 0.0,
                _ => r as f32,
            })
        })
    })())
}

/// REMAINDER of two values of either type, by SQL Language Reference 19, ch. 7, REMAINDER: NaN
/// where the divisor is 0 or the dividend an infinity, and n2 - (n1 * N) with N the integer
/// nearest n2/n1, a half to the even one. A remainder of 0 is +0, although the page gives it the sign
/// of n2 (measured: 1 / REMAINDER(-4d, 2) and 1 / REMAINDER(-0d, 2) are Inf). It is computed
/// in double precision and rounded once to the single precision of a BINARY_FLOAT (measured on
/// Oracle Database Free 23.26.4: REMAINDER(5.5d, 2.1d) is -8.0000000000000027E-001,
/// REMAINDER(7f, 2) is -1.0E+000, REMAINDER(5d, 0) and REMAINDER(Inf, 2) NaN).
pub(super) fn remainder(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() || x.is_infinite() || y == 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if y.is_infinite() {
        return x;
    }
    // The truncating remainder, exact; then the nearer of r and r - sign(r)*|y|, for x.5 the even
    // integer of the quotient. Both operands are within a factor of 2 here, so the subtraction is exact.
    let r = x % y;
    if r == 0.0 {
        return 0.0;
    }
    let half = y.abs() * 0.5;
    let keep = if r.abs() < half {
        true
    } else if r.abs() > half {
        false
    } else {
        (x / y).trunc() % 2.0 == 0.0
    };
    if keep {
        r
    } else {
        r - y.abs().copysign(r)
    }
}

/// A function of one value of either type, whose result has its type, but SIGN (SQL Language Reference 19, ch. 7, ABS, CEIL, FLOOR,
/// ROUND, SIGN, SQRT, TRUNC). A half goes to the even integer (measured: ROUND(2.5d) is 2.0E+000; the page has FLOOR(n + 0.5)). SIGN is
/// -1 "if n<0" and +1 "if n>=0 or n=NaN"; SQRT of a value below 0 is NaN and of -0 it is 0 (measured), as is TRUNC of a value between -1 and 0.
pub(super) fn math(f: &str, v: &Value) -> Done<Value> {
    let (x, single) = match v {
        Value::Float(x) => (f64::from(*x), true),
        Value::Double(x) => (*x, false),
        // No program gets here: the caller gives only a value of the two types.
        _ => return Err(Stop::Refused("internal error: a value which is no BINARY_FLOAT or BINARY_DOUBLE as one".into())),
    };
    if f == "SIGN" {
        // Measured: 1 for -0 too, although the page has "the sign bit".
        return Ok(Value::Number(Number::from_i32(if x < 0.0 { -1 } else { 1 })));
    }
    // Measured: CEIL, FLOOR, ROUND and TRUNC of NaN and of the infinities are these.
    let r = match f {
        "ABS" => x.abs(),
        "CEIL" => x.ceil(),
        "FLOOR" => x.floor(),
        // ROUND(-0.2d) is a -0, and ROUND of a -0 is 0 (measured).
        "ROUND" if x == 0.0 => 0.0,
        "ROUND" => x.round_ties_even(),
        // The sum makes 0 of a -0; TRUNC of -0 is -0 (measured).
        "TRUNC" if x != 0.0 => x.trunc() + 0.0,
        "TRUNC" => x,
        "SQRT" if x < 0.0 => f64::NAN,
        "SQRT" => x.sqrt() + 0.0,
        // No program gets here: the caller gives only the seven functions.
        _ => return Err(Stop::Refused(format!("internal error: {f} as a function of one BINARY_FLOAT or BINARY_DOUBLE"))),
    };
    // Each is exact in single precision or, SQRT, rounds to it as the root of a BINARY_FLOAT does.
    Ok(if single { Value::Float(r as f32) } else { Value::Double(r) })
}

/// `-x`, which of a 0 of either sign is 0 without one (measured: 1 / -x is Inf).
pub(super) fn negated(v: Value) -> Value {
    match v {
        Value::Float(f) => Value::Float(0.0 - f),
        Value::Double(d) => Value::Double(0.0 - d),
        v => v,
    }
}

/// A value whose zero has no sign.
pub(super) fn unsigned(v: Value) -> Value {
    match v {
        Value::Float(f) => Value::Float(f + 0.0),
        Value::Double(d) => Value::Double(d + 0.0),
        v => v,
    }
}

/// Two zeros as GREATEST and LEAST take them: with a sign only if both have it (measured).
pub(super) fn equal_zeros(x: &Value, y: &Value) -> Option<Value> {
    match (x, y) {
        (Value::Double(a), Value::Double(b)) if *a == 0.0 && *b == 0.0 => Some(Value::Double(a + b)),
        (Value::Float(a), Value::Float(b)) if *a == 0.0 && *b == 0.0 => Some(Value::Float(a + b)),
        _ => None,
    }
}

/// The order of two values one of which is of either type, as the higher of their types:
/// NaN is above every other value and equal to itself, and -0 is 0 (measured: NaN >
/// BINARY_DOUBLE_INFINITY, NaN = NaN, 0.1f = 0.1 but 0.1f <> 0.1d). `None` if neither is one.
pub(super) fn order(x: &Value, y: &Value, at: Pos) -> Option<Done<std::cmp::Ordering>> {
    let double = top(x, y)?;
    Some((|| {
        let (a, b) = if double { (as_double(x, at)?, as_double(y, at)?) } else { (f64::from(as_float(x, at)?), f64::from(as_float(y, at)?)) };
        Ok(total(a, b))
    })())
}

fn total(a: f64, b: f64) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Equal,
        (true, false) => Greater,
        (false, true) => Less,
        _ => a.partial_cmp(&b).unwrap_or(Equal),
    }
}

/// A BINARY_DOUBLE as a PLS_INTEGER: beyond the range of PLS_INTEGER before it is rounded is
/// ORA-01426, NaN ORA-06502, and a half goes to the even integer (measured: 2147483647.4d is
/// ORA-01426, 2.5d is 2, 3.5d 4, -2.5d -2).
pub(super) fn to_pls_integer(v: &Value, at: Pos) -> Done<i32> {
    let x = as_double(v, at)?;
    if x.is_nan() {
        return Err(value_error(None, at));
    }
    if x > f64::from(i32::MAX) || x < f64::from(i32::MIN) {
        return Err(raised(1426, "ORA-01426: numeric overflow", at));
    }
    Ok(x.round_ties_even() as i32)
}

/// A literal with the suffix f or d (LR 23, ch. 2, "Numeric Literals"): one which is too large
/// for the type, or too small to be other than zero, is PLS-00569 (measured: 1e39f, 1e-46f,
/// 1e309d and 1e-324d are PLS-00569; 1e-45f and 5e-324d are the smallest subnormal numbers).
pub(super) fn literal(text: &str) -> Option<Value> {
    let (body, double) = match text.chars().last()? {
        'f' | 'F' => (&text[..text.len() - 1], false),
        'd' | 'D' => (&text[..text.len() - 1], true),
        _ => return None,
    };
    let x: f64 = body.parse().ok()?;
    let mantissa = body.split(['e', 'E']).next().unwrap_or("");
    let nonzero = mantissa.bytes().any(|b| (b'1'..=b'9').contains(&b));
    if double {
        if x.is_infinite() || (x == 0.0 && nonzero) {
            return None;
        }
        Some(Value::Double(x))
    } else {
        let f = x as f32;
        if f.is_infinite() || (f == 0.0 && nonzero) {
            return None;
        }
        Some(Value::Float(f))
    }
}

/// Whether a numeric literal has the suffix of either type.
pub(super) fn is_literal(text: &str) -> bool {
    text.ends_with(['f', 'F', 'd', 'D'])
}

/// A cell of a column of BINARY_FLOAT (type code 100) or BINARY_DOUBLE (101) of a query: the
/// database gives it as its text form (the columns are defined as VARCHAR2), whose 9 or 17 digits
/// are the value exactly. Into a NUMBER or a PLS_INTEGER target, NaN is ORA-03087 and an infinity
/// ORA-01426, as the database converts it (measured on Oracle Database Free 23.26.4: SELECT of a
/// BINARY_FLOAT NaN INTO a NUMBER and of a BINARY_DOUBLE -Inf). A cell of another column is
/// as it is.
pub(super) fn from_column(v: Value, code: Option<&i32>, to: Option<&Type>, at: Pos) -> Done<Value> {
    let v = match (code, &v) {
        (Some(100), Value::Text(t)) => Value::Float(text_to_double(t, at)? as f32),
        (Some(101), Value::Text(t)) => Value::Double(text_to_double(t, at)?),
        _ => return Ok(v),
    };
    if matches!(to, Some(Type::Number { .. } | Type::Integer { .. })) {
        let x = as_double(&v, at)?;
        if x.is_nan() {
            return Err(raised(3087, "ORA-03087: unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER", at));
        }
        if x.is_infinite() {
            return Err(raised(1426, "ORA-01426: numeric overflow", at));
        }
    }
    Ok(v)
}

impl Machine<'_> {
    /// Whether the compiler of Oracle computes the initial value of a declaration: it is made of numeric literals, of constants
    /// whose value it computes too, and of operators and some functions (measured: of the others which can give a -0, NANVL, GREATEST,
    /// LEAST, COALESCE, NULLIF, CAST and CASE are left to the run, as is a text).
    pub(super) fn is_folded(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Number(_) | ExprKind::Null => true,
            ExprKind::Name(n) => match self.find(n) {
                Some(Place::Variable { frame, at }) => self.frames[frame].folded.contains(&at),
                Some(_) => false,
                None => matches!(n.as_slice(), [one] if constant_name(&one.text).is_some()),
            },
            ExprKind::Unary(Unary::Plus | Unary::Minus, x) => self.is_folded(x),
            ExprKind::Binary { op: Binary::Plus | Binary::Minus | Binary::Times | Binary::Divide, left, right, .. } => self.is_folded(left) && self.is_folded(right),
            ExprKind::Call { name, arguments } => {
                matches!(name.as_slice(), [one] if ["CEIL", "FLOOR", "ROUND", "TRUNC", "TO_BINARY_DOUBLE", "TO_BINARY_FLOAT", "NVL"].contains(&one.text.as_str())) && arguments.iter().all(|a| self.is_folded(a))
            }
            _ => false,
        }
    }
}
