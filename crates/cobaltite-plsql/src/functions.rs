//! The functions of SQL in expressions of PL/SQL ("SQL Functions in PL/SQL Expressions", LR 23, ch. 2;
//! the functions of chapter 7 of the SQL Language Reference 23): the character functions, the
//! numeric functions and the NULL-related ones, as Oracle Database Free 23.26 gives them, which the
//! cases of tests/cases/functions.toml tell. Their arguments and results are those of the package
//! STANDARD of PL/SQL: a CHAR argument gives a VARCHAR2, but for COALESCE and NULLIF, which give the
//! argument as it is (measured: UPPER(C) = 'AB' is FALSE for C CHAR(5) := 'ab', COALESCE(C, 'x') = 'ab'
//! TRUE).
//!
//! A child of `run`, whose evaluator, compiler and errors it uses.

use regex::{Regex, RegexBuilder};

use crate::math;

use super::*;
use crate::datetime::{days_from_civil, days_in_month, DateTime};

/// The functions of this module, with the least and the most number of their arguments (`None`: any
/// number from the least). SQLCODE and SQLERRM are of the exceptions, MOD and TO_CHAR, TO_NUMBER,
/// TO_DATE and TO_TIMESTAMP of `run`.
const FUNCTIONS: &[(&str, usize, Option<usize>)] = &[
    ("UPPER", 1, Some(1)),
    ("LOWER", 1, Some(1)),
    ("INITCAP", 1, Some(1)),
    ("LENGTH", 1, Some(1)),
    ("SUBSTR", 2, Some(3)),
    ("INSTR", 2, Some(4)),
    ("LTRIM", 1, Some(2)),
    ("RTRIM", 1, Some(2)),
    ("TRIM", 1, Some(1)),
    ("LPAD", 2, Some(3)),
    ("RPAD", 2, Some(3)),
    ("REPLACE", 2, Some(3)),
    ("CONCAT", 2, Some(2)),
    ("TRANSLATE", 3, Some(3)),
    ("CHR", 1, Some(1)),
    ("ASCII", 1, Some(1)),
    ("NCHR", 1, Some(1)),
    ("SOUNDEX", 1, Some(1)),
    ("COMPOSE", 1, Some(1)),
    ("DECOMPOSE", 1, Some(2)),
    ("NVL", 2, Some(2)),
    ("NVL2", 3, Some(3)),
    ("COALESCE", 2, None),
    ("NULLIF", 2, Some(2)),
    ("GREATEST", 1, None),
    ("LEAST", 1, None),
    ("ABS", 1, Some(1)),
    ("SIGN", 1, Some(1)),
    ("CEIL", 1, Some(1)),
    ("FLOOR", 1, Some(1)),
    ("ROUND", 1, Some(2)),
    ("TRUNC", 1, Some(2)),
    ("POWER", 2, Some(2)),
    ("REMAINDER", 2, Some(2)),
    ("SQRT", 1, Some(1)),
    ("EXP", 1, Some(1)),
    ("LN", 1, Some(1)),
    ("LOG", 2, Some(2)),
    ("SIN", 1, Some(1)),
    ("COS", 1, Some(1)),
    ("TAN", 1, Some(1)),
    ("ASIN", 1, Some(1)),
    ("ACOS", 1, Some(1)),
    ("ATAN", 1, Some(1)),
    ("ATAN2", 2, Some(2)),
    ("SINH", 1, Some(1)),
    ("COSH", 1, Some(1)),
    ("TANH", 1, Some(1)),
    ("BITAND", 2, Some(2)),
    ("REVERSE", 1, Some(1)),
    ("HEXTORAW", 1, Some(1)),
    ("RAWTOHEX", 1, Some(1)),
    ("ASCIISTR", 1, Some(1)),
    ("UNISTR", 1, Some(1)),
    ("LENGTHB", 1, Some(1)),
    ("LENGTHC", 1, Some(1)),
    ("LENGTH2", 1, Some(1)),
    ("LENGTH4", 1, Some(1)),
    ("SUBSTRB", 2, Some(3)),
    ("SUBSTRC", 2, Some(3)),
    ("SUBSTR2", 2, Some(3)),
    ("SUBSTR4", 2, Some(3)),
    ("INSTRB", 2, Some(4)),
    ("INSTRC", 2, Some(4)),
    ("INSTR2", 2, Some(4)),
    ("INSTR4", 2, Some(4)),
    ("REGEXP_LIKE", 2, Some(3)),
    ("REGEXP_COUNT", 2, Some(4)),
    ("REGEXP_INSTR", 2, Some(7)),
    ("REGEXP_SUBSTR", 2, Some(6)),
    ("REGEXP_REPLACE", 3, Some(6)),
    ("ADD_MONTHS", 2, Some(2)),
    ("LAST_DAY", 1, Some(1)),
    ("MONTHS_BETWEEN", 2, Some(2)),
    ("NEXT_DAY", 2, Some(2)),
];


/// The functions of SQL which a block may name only in a statement of SQL (LR 23, ch. 2, "SQL
/// Functions in PL/SQL Expressions"): PLS-00204 (measured: DECODE, DUMP). The others of the list
/// there are not known to the PL/SQL compiler of Oracle Database Free 23.26.4 at all, which says
/// PLS-00201 "identifier 'X' must be declared" (measured: BIN_TO_NUM, LNNVL, SYS_CONNECT_BY_PATH,
/// WIDTH_BUCKET, COLLATION, NLS_COLLATION_ID, NLS_COLLATION_NAME).
pub(super) fn sql_only(name: &[Name]) -> Option<&'static str> {
    match name {
        [one] => ["DECODE", "DUMP"].iter().copied().find(|f| *f == one.text),
        _ => None,
    }
}

/// The most bytes of a VARCHAR2 of PL/SQL (LR 23, ch. 4, "VARCHAR2 Data Type"; measured: LPAD('a',
/// 40000) is "character string buffer too small").
const LONGEST: usize = 32767;

/// The function of a call, if it is one of this module: not where a declared name of the same
/// spelling hides it, as names of the block come before those of the package STANDARD (LR 23,
/// ch. 2, "Scope and Visibility of Identifiers").
fn function(m: &Machine, name: &[Name]) -> Option<&'static (&'static str, usize, Option<usize>)> {
    match name {
        [one] if m.find(name).is_none() => FUNCTIONS.iter().find(|f| f.0 == one.text),
        _ => None,
    }
}

/// Whether a call is of a function of this module.
pub(super) fn is_function(m: &Machine, name: &[Name]) -> bool {
    function(m, name).is_some()
}

/// The family of the result of a call, as far as the compiler knows it.
pub(super) fn family(m: &Machine, name: &[Name], arguments: &[Expr]) -> Option<Family> {
    let (f, ..) = function(m, name)?;
    match *f {
        "LENGTH" | "INSTR" | "ASCII" | "ABS" | "SIGN" | "CEIL" | "FLOOR" | "POWER" | "SQRT" | "EXP" | "LN" | "LOG" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "ATAN2" | "SINH" | "COSH" | "TANH" | "MONTHS_BETWEEN" | "REMAINDER" | "BITAND" | "LENGTHB" | "LENGTHC" | "LENGTH2" | "LENGTH4" | "INSTRB" | "INSTRC" | "INSTR2" | "INSTR4" | "REGEXP_COUNT" | "REGEXP_INSTR" => Some(Family::Number),
        "REGEXP_LIKE" => Some(Family::Boolean),
        "ADD_MONTHS" | "LAST_DAY" | "NEXT_DAY" => Some(Family::Datetime),
        // ROUND and TRUNC of a date are a DATE, of a number a number.
        "ROUND" | "TRUNC" => family_of(m, arguments.first()?).filter(|f| matches!(f, Family::Number | Family::Datetime)),
        "NVL" | "COALESCE" | "NULLIF" => arguments.iter().find_map(|a| family_of(m, a)),
        "GREATEST" | "LEAST" => family_of(m, arguments.first()?),
        "NVL2" => arguments.get(1).and_then(|a| family_of(m, a)).or_else(|| arguments.get(2).and_then(|a| family_of(m, a))),
        _ => Some(Family::Text),
    }
}

/// The compilation of a call: PLS-00306 for a wrong number of arguments, or a BOOLEAN where none is
/// taken (measured: UPPER(), UPPER('a', 'b'), UPPER(TRUE), SUBSTR('a', TRUE), TRUNC(1.5, TRUE),
/// COALESCE(1)), at the name of the function.
pub(super) fn wrong(m: &Machine, name: &[Name], arguments: &[Expr]) -> Option<String> {
    let (f, least, most) = function(m, name)?;
    if let [one] = name {
        if utl_raw::check_single(&one.text, arguments).is_some() {
            return Some(format!("wrong number or types of arguments in call to '{f}'"));
        }
    }
    let count = arguments.len() < *least || most.is_some_and(|most| arguments.len() > most);
    let typed = arguments.iter().enumerate().any(|(i, a)| family_of(m, a).is_some_and(|family| !takes(f, i, family)));
    (count || typed).then(|| format!("wrong number or types of arguments in call to '{f}'"))
}

/// Whether an argument of a function takes a value of a family. A date is a DATE, a TIMESTAMP or a
/// text, and a number a number or a text (measured: ADD_MONTHS(1, 1), ADD_MONTHS(SYSDATE, SYSDATE),
/// ADD_MONTHS(SYSDATE, INTERVAL '1' DAY), LAST_DAY(1), MONTHS_BETWEEN(SYSDATE, 1) and NEXT_DAY(1,
/// 'MON') are PLS-00306). A numeric function takes a number or a text, not a DATE
/// (measured: SQRT(DATE '2020-01-01') is PLS-00306); the others take any but BOOLEAN, which they
/// convert to text where they run (measured: NEXT_DAY(SYSDATE, SYSDATE) is ORA-01846,
/// ROUND(SYSDATE, SYSDATE) ORA-01821).
fn takes(f: &str, i: usize, family: Family) -> bool {
    match (f, i) {
        ("HEXTORAW", _) => matches!(family, Family::Text | Family::Number | Family::Datetime),
        ("RAWTOHEX", _) => matches!(family, Family::Text),
        ("ADD_MONTHS" | "LAST_DAY" | "NEXT_DAY", 0) | ("MONTHS_BETWEEN", _) => matches!(family, Family::Datetime | Family::Text),
        ("ADD_MONTHS", _) => matches!(family, Family::Number | Family::Text),
        ("ABS" | "SIGN" | "CEIL" | "FLOOR" | "POWER" | "REMAINDER" | "SQRT" | "EXP" | "LN" | "LOG" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "ATAN2" | "SINH" | "COSH" | "TANH", _) => {
            matches!(family, Family::Number | Family::Text)
        }
        _ => family != Family::Boolean,
    }
}

impl Machine<'_> {
    /// The value of a call of a function of this module, or `None` if it is not one.
    pub(super) fn function(&mut self, name: &[Name], args: &[Expr], at: Pos) -> Option<Done<Value>> {
        let (f, ..) = function(self, name)?;
        Some(self.call(f, args, at))
    }

    fn call(&mut self, f: &str, args: &[Expr], at: Pos) -> Done<Value> {
        if f == "HEXTORAW" {
            return self.hextoraw(args, at);
        }
        if f == "RAWTOHEX" {
            return self.rawtohex(args, at);
        }
        // The functions whose arguments are evaluated only as far as they are needed (measured:
        // NVL(1, 'x') and COALESCE(1, 'a') give 1, with no conversion of the other).
        match f {
            "NVL" => {
                let first = self.value(&args[0])?;
                if first.is_null_like() {
                    let second = self.value(&args[1])?;
                    return self.like_first(&args[0], second, at);
                }
                return Ok(varchar2(first));
            }
            "NVL2" => {
                let first = self.value(&args[0])?;
                let chosen = if first.is_null_like() { &args[2] } else { &args[1] };
                return Ok(varchar2(self.value(chosen)?));
            }
            "COALESCE" => {
                for a in args {
                    let v = self.value(a)?;
                    if !v.is_null_like() {
                        return Ok(v);
                    }
                }
                return Ok(Value::Null);
            }
            _ => {}
        }
        let values = args.iter().map(|a| self.value(a)).collect::<Done<Vec<Value>>>()?;
        let v = &values;
        if f.starts_with("REGEXP_") {
            return self.regexp_call(f, v, at);
        }
        match f {
            "NULLIF" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                Ok(if compare(Binary::Equal, &v[0], &v[1], at)? == Value::Boolean(true) { Value::Null } else { v[0].clone() })
            }
            "GREATEST" | "LEAST" => self.extreme(f == "GREATEST", v, at),
            // Of a date, a NULL format is an error (measured: ORA-01899).
            "ROUND" | "TRUNC" if matches!(v[0], Value::Date(_) | Value::Timestamp(_)) => date_rounded(f == "ROUND", &v[0], v.get(1), at),
            _ if v.iter().any(Value::is_null_like) && !matches!(f, "REPLACE" | "CONCAT" | "DECOMPOSE") => Ok(Value::Null),
            "SOUNDEX" => {
                let s = text(&v[0], at)?;
                Ok(match soundex(&s) {
                    Some(code) => if v[0].national() { Value::ntext(code) } else { Value::text(code) },
                    None => Value::Null,
                })
            }
            "COMPOSE" => {
                let s = text(&v[0], at)?;
                let out = compose(&s);
                if v[0].national() {
                    national_text_result(out, at)
                } else {
                    text_result(out, at)
                }
            }
            "DECOMPOSE" => {
                let compatibility = match v.get(1) {
                    None => false,
                    Some(x) if x.is_null_like() => return Err(value_error(None, at)),
                    Some(x) => {
                        let mode = text(x, at)?;
                        if mode.eq_ignore_ascii_case("CANONICAL") {
                            false
                        } else if mode.eq_ignore_ascii_case("COMPATIBILITY") {
                            true
                        } else {
                            return Err(value_error(None, at));
                        }
                    }
                };
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let s = text(&v[0], at)?;
                let national = v[0].national();
                let out = decompose(&s, compatibility, national);
                if national {
                    Ok(Value::ntext(out))
                } else {
                    Ok(Value::text(out))
                }
            }
            "NCHR" => {
                let n = number(&v[0], at)?;
                // Measured: NCHR(-1) and NCHR(-0.5) are ORA-06502 in PL/SQL; the number is cut
                // toward zero, and its low 16 bits are the UTF-16 unit of the national set
                // (NCHR(131137) is 'A', NCHR(2147483647) is U+FFFF).
                if n.is_negative() {
                    // Measured: the ORA-06512 line at SYS.STANDARD line 563 comes before that of
                    // the statement.
                    return Err(super::packages::raised_in("SYS.STANDARD", 6502, "ORA-06502: PL/SQL: value or conversion error".into(), &[563]));
                }
                let t = truncated(&n, 0, at)?;
                let code = t.as_integer().ok_or_else(|| not_yet("NCHR of a number beyond the integers of this interpreter"))?;
                let unit = (code as u64 & 0xFFFF) as u32;
                if (0xD800..=0xDFFF).contains(&unit) {
                    return Err(not_yet("NCHR of a surrogate code unit, which a text of Rust cannot hold"));
                }
                let c = char::from_u32(unit).ok_or_else(|| value_error(None, at))?;
                Ok(Value::NText(c.to_string()))
            }
            "ADD_MONTHS" => add_months(date(&v[0], at)?, &number(&v[1], at)?, at),
            "LAST_DAY" => {
                let d = date(&v[0], at)?;
                let (y, m, _) = d.ymd();
                in_range(DateTime::new(y, m, days_in_month(y, m), d.nanos))
            }
            "MONTHS_BETWEEN" => months_between(date(&v[0], at)?, date(&v[1], at)?),
            "NEXT_DAY" => next_day(date(&v[0], at)?, &text(&v[1], at)?, at),
            "UPPER" => text_result(ascii(&text(&v[0], at)?)?.to_ascii_uppercase(), at),
            "LOWER" => text_result(ascii(&text(&v[0], at)?)?.to_ascii_lowercase(), at),
            "INITCAP" => text_result(initcap(&ascii(&text(&v[0], at)?)?), at),
            "LENGTH" => Ok(count(text(&v[0], at)?.chars().count())),
            "SUBSTR" => {
                let s: Vec<char> = text(&v[0], at)?.chars().collect();
                let length = v.get(2).map(|x| integer(x, at)).transpose()?;
                text_result(substr(&s, integer(&v[1], at)?, length).into_iter().collect(), at)
            }
            "INSTR" => {
                let s: Vec<char> = text(&v[0], at)?.chars().collect();
                let sub: Vec<char> = text(&v[1], at)?.chars().collect();
                let from = v.get(2).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                let nth = v.get(3).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                // An occurrence below 1 is ORA-06502 (measured: INSTR('banana', 'a', 1, 0)).
                if nth < 1 {
                    return Err(value_error(None, at));
                }
                Ok(count(instr(&s, &sub, from, nth as usize)))
            }
            "LTRIM" | "RTRIM" | "TRIM" => {
                let s = text(&v[0], at)?;
                let set: Vec<char> = match v.get(1) {
                    Some(x) => text(x, at)?.chars().collect(),
                    None => vec![' '],
                };
                let trimmed = match f {
                    "LTRIM" => s.trim_start_matches(|c| set.contains(&c)),
                    "RTRIM" => s.trim_end_matches(|c| set.contains(&c)),
                    _ => s.trim_matches(' '),
                };
                text_result(trimmed.to_string(), at)
            }
            "LPAD" | "RPAD" => {
                let s: Vec<char> = text(&v[0], at)?.chars().collect();
                let n = integer(&v[1], at)?;
                let pad: Vec<char> = match v.get(2) {
                    Some(x) => text(x, at)?.chars().collect(),
                    None => vec![' '],
                };
                if n < 1 {
                    return Ok(Value::Null);
                }
                let n = n as usize;
                if n > LONGEST {
                    return Err(value_error(Some("character string buffer too small"), at));
                }
                let padded: String = if s.len() >= n {
                    s[..n].iter().collect()
                } else {
                    let fill: String = pad.iter().cycle().take(n - s.len()).collect();
                    let s: String = s.iter().collect();
                    if f == "LPAD" { fill + &s } else { s + &fill }
                };
                text_result(padded, at)
            }
            "REPLACE" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let s = text(&v[0], at)?;
                if v[1].is_null_like() {
                    return text_result(s, at);
                }
                let with = match v.get(2) {
                    Some(x) if !x.is_null_like() => text(x, at)?,
                    _ => String::new(),
                };
                text_result(s.replace(&text(&v[1], at)?, &with), at)
            }
            "CONCAT" => {
                let a = if v[0].is_null_like() { String::new() } else { text(&v[0], at)? };
                let b = if v[1].is_null_like() { String::new() } else { text(&v[1], at)? };
                text_result(a + &b, at)
            }
            "TRANSLATE" => {
                let (s, from, to) = (text(&v[0], at)?, text(&v[1], at)?, text(&v[2], at)?);
                let (from, to): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
                let translated = s
                    .chars()
                    .filter_map(|c| match from.iter().position(|x| *x == c) {
                        Some(i) => to.get(i).copied(),
                        None => Some(c),
                    })
                    .collect();
                text_result(translated, at)
            }
            "CHR" => {
                let n = integer(&v[0], at)?;
                match n {
                    // Measured: CHR(-1) is ORA-06502.
                    _ if n < 0 => Err(value_error(None, at)),
                    0..=127 => text_result(char::from(n as u8).to_string(), at),
                    _ => Err(not_yet("CHR of a code above 127, which is a character of the character set of the database")),
                }
            }
            "ASCII" => {
                let s = text(&v[0], at)?;
                Ok(count(ascii(&s)?.bytes().next().map_or(0, usize::from)))
            }
            "ABS" | "SIGN" | "CEIL" | "FLOOR" => {
                let n = number(&v[0], at)?;
                let zero = Number::ZERO;
                Ok(Value::Number(match f {
                    "ABS" if n.is_negative() => n.negated(),
                    "ABS" => n,
                    "SIGN" => Number::from_i32(match n.cmp(&zero) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    }),
                    "CEIL" => ceil_or_floor(&n, true, at)?,
                    _ => ceil_or_floor(&n, false, at)?,
                }))
            }
            "ROUND" | "TRUNC" => {
                let n = number(&v[0], at)?;
                let scale = v.get(1).map(|x| integer(x, at)).transpose()?.unwrap_or(0) as i32;
                Ok(Value::Number(if f == "ROUND" { n.round_scale(scale) } else { truncated(&n, scale, at)? }))
            }
            "REMAINDER" => {
                let (n, m) = (number(&v[0], at)?, number(&v[1], at)?);
                // In a PL/SQL expression a divisor of zero is ORA-06502, not ORA-01476
                // (measured: REMAINDER(11, 0)).
                if m.cmp(&Number::ZERO).is_eq() {
                    return Err(value_error(None, at));
                }
                // REMAINDER is n - m*N, N the nearest integer to n/m, an x.5 to the even one
                // (SQL Language Reference 23, REMAINDER; measured: REMAINDER(5, 2) is 1,
                // REMAINDER(7, 2) is -1, REMAINDER(-5, 2) is -1).
                let rest = n.modulo(&m).map_err(|_| value_error(None, at))?;
                let exact = n.sub(&rest).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let q0 = exact.div(&m).map_err(|_| value_error(None, at))?;
                let abs = |x: &Number| if x.is_negative() { x.negated() } else { x.clone() };
                let two = Number::from_i32(2);
                let twice = abs(&rest).mul(&two).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let odd = q0.modulo(&two).map_err(|_| value_error(None, at)).is_ok_and(|r| !r.is_zero());
                let bump = match twice.cmp(&abs(&m)) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Equal => odd,
                    std::cmp::Ordering::Less => false,
                };
                let q = if bump {
                    let step = if n.is_negative() != m.is_negative() { Number::from_i32(-1) } else { Number::from_i32(1) };
                    q0.add(&step).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?
                } else {
                    q0
                };
                let prod = m.mul(&q).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                n.sub(&prod).map(Value::Number).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
            }
            "SQRT" => {
                let n = number(&v[0], at)?;
                // Measured: SQRT(-1) in PL/SQL is ORA-06502; in SQL it is ORA-01428.
                if n.is_negative() {
                    return Err(value_error(None, at));
                }
                math_value(math::sqrt(&n), at)
            }
            "EXP" => {
                let n = number(&v[0], at)?;
                math_value(math::exp(&n), at)
            }
            "LN" => {
                let n = number(&v[0], at)?;
                if n.is_negative() || n.is_zero() {
                    return Err(value_error(None, at));
                }
                math_value(math::ln(&n), at)
            }
            "LOG" => {
                let (base, n) = (number(&v[0], at)?, number(&v[1], at)?);
                if base.is_negative() || base.is_zero() || base.cmp(&Number::from_i32(1)).is_eq() || n.is_negative() || n.is_zero() {
                    return Err(value_error(None, at));
                }
                math_value(math::log(&base, &n), at)
            }
            "SIN" | "COS" | "TAN" | "ATAN" | "SINH" | "COSH" | "TANH" => {
                let n = number(&v[0], at)?;
                let r = match f {
                    "SIN" => math::sin(&n),
                    "COS" => math::cos(&n),
                    "TAN" => math::tan(&n),
                    "ATAN" => math::atan(&n),
                    "SINH" => math::sinh(&n),
                    "COSH" => math::cosh(&n),
                    _ => math::tanh(&n),
                };
                math_value(r, at)
            }
            "ASIN" | "ACOS" => {
                let n = number(&v[0], at)?;
                let one = Number::from_i32(1);
                // Measured: the PL/SQL package STANDARD raises ORA-06502 of line 309 (ASIN) and
                // 303 (ACOS) for a value out of -1 to 1; SQL gives ORA-01428.
                if n.cmp(&one) == std::cmp::Ordering::Greater || n.cmp(&one.negated()) == std::cmp::Ordering::Less {
                    return Err(standard_error(if f == "ASIN" { 309 } else { 303 }));
                }
                math_value(if f == "ASIN" { math::asin(&n) } else { math::acos(&n) }, at)
            }
            "ATAN2" => {
                let (y, x) = (number(&v[0], at)?, number(&v[1], at)?);
                if y.is_zero() && x.is_zero() {
                    // Measured: atan2(0, 0) is ORA-06502 of line 315 of the package STANDARD.
                    return Err(standard_error(315));
                }
                math_value(math::atan2(&y, &x), at)
            }
            "BITAND" => {
                // Measured: the arguments are cut toward zero; negative ones as two's complement.
                let a = truncated(&number(&v[0], at)?, 0, at)?.as_integer().ok_or_else(|| not_yet("BITAND of a number beyond the 64 bits of PL/SQL integers here"))?;
                let b = truncated(&number(&v[1], at)?, 0, at)?.as_integer().ok_or_else(|| not_yet("BITAND of a number beyond the 64 bits of PL/SQL integers here"))?;
                let r = (a & b).to_string();
                Ok(Value::Number(Number::parse(&r).ok_or_else(|| value_error(None, at))?))
            }
            "REVERSE" => text_result(text(&v[0], at)?.chars().rev().collect(), at),
            "ASCIISTR" => Ok(Value::text(asciistr(&text(&v[0], at)?))),
            "UNISTR" => text_result(unistr(&text(&v[0], at)?)?, at),
            "LENGTHB" => {
                let s = text(&v[0], at)?;
                Ok(count(if v[0].national() { s.encode_utf16().count() * 2 } else { s.len() }))
            }
            "LENGTHC" | "LENGTH4" => Ok(count(text(&v[0], at)?.chars().count())),
            "LENGTH2" => Ok(count(text(&v[0], at)?.encode_utf16().count())),
            "SUBSTRB" | "SUBSTRC" | "SUBSTR2" | "SUBSTR4" => {
                let s = text(&v[0], at)?;
                let position = integer(&v[1], at)?;
                let length = v.get(2).map(|x| integer(x, at)).transpose()?;
                let out = match f {
                    "SUBSTRB" => {
                        let units: Vec<u8> = s.bytes().collect();
                        let out = substr_units(&units, position, length);
                        String::from_utf8(out).map_err(|_| not_yet("SUBSTRB which cuts a character, whose bytes are no valid text of AL32UTF8"))?
                    }
                    "SUBSTR2" => {
                        let units: Vec<u16> = s.encode_utf16().collect();
                        let out = substr_units(&units, position, length);
                        String::from_utf16(&out).map_err(|_| not_yet("SUBSTR2 which cuts a character of two UTF-16 units"))?
                    }
                    "SUBSTR4" => {
                        let units: Vec<u32> = s.chars().map(u32::from).collect();
                        let out = substr_units(&units, position, length);
                        out.into_iter().map(|x| char::from_u32(x).ok_or_else(|| not_yet("SUBSTR4 of a value which is no character"))).collect::<Done<String>>()?
                    }
                    _ => {
                        let units: Vec<char> = s.chars().collect();
                        substr_units(&units, position, length).into_iter().collect()
                    }
                };
                text_result(out, at)
            }
            "INSTRB" | "INSTRC" | "INSTR2" | "INSTR4" => {
                let s = text(&v[0], at)?;
                let sub = text(&v[1], at)?;
                let from = v.get(2).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                let nth = v.get(3).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                if nth < 1 {
                    return Err(value_error(None, at));
                }
                let at_pos = match f {
                    "INSTRB" => instr_units(s.as_bytes(), sub.as_bytes(), from, nth as usize),
                    "INSTRC" => {
                        let (a, b): (Vec<char>, Vec<char>) = (s.chars().collect(), sub.chars().collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                    "INSTR2" => {
                        let (a, b): (Vec<u16>, Vec<u16>) = (s.encode_utf16().collect(), sub.encode_utf16().collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                    _ => {
                        let (a, b): (Vec<u32>, Vec<u32>) = (s.chars().map(u32::from).collect(), sub.chars().map(u32::from).collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                };
                Ok(count(at_pos))
            }
            "POWER" => {
                let (a, b) = (number(&v[0], at)?, number(&v[1], at)?);
                match a.pow(&b) {
                    Ok(n) => Ok(Value::Number(n)),
                    // Measured: POWER(0, -1) and POWER(10, 127) are ORA-06502 in PL/SQL (SQL
                    // gives ORA-01426 for POWER(10, 127)).
                    Err(_) => Err(value_error(None, at)),
                }
            }
            _ => Err(not_yet(&format!("the function {f}"))),
        }
    }

    /// NVL of a NULL: the second argument as the type of the first, where the compiler knows it.
    fn like_first(&self, first: &Expr, second: Value, at: Pos) -> Done<Value> {
        if second.is_null_like() {
            return Ok(Value::Null);
        }
        Ok(match family_of(self, first) {
            Some(Family::Number) => Value::Number(number(&second, at)?),
            Some(Family::Text) => Value::text(text(&second, at)?),
            _ => varchar2(second),
        })
    }

    /// GREATEST and LEAST: the others as the type of the first; NULL if one is NULL (SQL Language
    /// Reference 23, GREATEST, ch. 7; measured: GREATEST('10', 9) is 9, LEAST(2, '10') is 2).
    fn extreme(&self, greatest: bool, v: &[Value], at: Pos) -> Done<Value> {
        if v.iter().any(Value::is_null_like) {
            return Ok(Value::Null);
        }
        let as_first = |x: &Value| -> Done<Value> {
            Ok(match &v[0] {
                Value::Number(_) | Value::Integer(..) => Value::Number(number(x, at)?),
                Value::Text(_) | Value::Char(_) => Value::Text(text(x, at)?),
                Value::NText(_) | Value::NChar(_) => Value::ntext(text(x, at)?),
                _ => x.clone(),
            })
        };
        let mut best = as_first(&v[0])?;
        for x in &v[1..] {
            let x = as_first(x)?;
            let o = order(&x, &best, at)?;
            if (greatest && o == std::cmp::Ordering::Greater) || (!greatest && o == std::cmp::Ordering::Less) {
                best = x;
            }
        }
        Ok(best)
    }
}

/// The result of a function of `math` as a value: a result of 1.0 x 10^126 or more is
/// ORA-01426, numeric overflow (SQL Language Reference 23, "NUMBER Data Type", 2-12; Oracle
/// Database Free 23.26.4 gives a corrupted value in PL/SQL, docs/evidence.md, "A result of
/// 1.0 x 10^126 or more"), and what else is ORA-06502.
fn math_value(r: Result<Number, Arithmetic>, at: Pos) -> Done<Value> {
    match r {
        Ok(n) => Ok(Value::Number(n)),
        Err(Arithmetic::Overflow) => Err(raised(1426, "ORA-01426: numeric overflow", at)),
        Err(_) => Err(value_error(None, at)),
    }
}

/// ORA-06502 raised by a function of the PL/SQL package STANDARD, which has the line of the
/// package body in its error stack (measured: ASIN line 309, ACOS line 303, ATAN2 line 315).
fn standard_error(line: u32) -> Stop {
    let mut r = Raised::new(6502, "ORA-06502: PL/SQL: value or conversion error".into());
    r.lines.push(Trace::Package("SYS.STANDARD", line));
    Stop::Raised(r)
}

impl Machine<'_> {
    /// REGEXP_LIKE, REGEXP_COUNT, REGEXP_INSTR, REGEXP_SUBSTR and REGEXP_REPLACE (SQL Language
    /// Reference 23, ch. 7, "Regular Expression Functions"; measured on Oracle Database Free
    /// 23.26.4): the positions count characters, NULL arguments give NULL (but a NULL pattern to
    /// REGEXP_REPLACE gives the source, and a NULL replacement removes the match), and positions
    /// and occurrences below 1 are ORA-01428 with the value.
    fn regexp_call(&self, f: &str, v: &[Value], at: Pos) -> Done<Value> {
        let source = &v[0];
        if source.is_null_like() {
            return Ok(Value::Null);
        }
        let s = text(source, at)?;
        let pattern = &v[1];
        if pattern.is_null_like() {
            return if f == "REGEXP_REPLACE" { Ok(Value::text(s)) } else { Ok(Value::Null) };
        }
        let pattern = text(pattern, at)?;
        let too_small = |n: i64| -> Done<()> {
            if n < 1 { Err(raised(1428, &format!("ORA-01428: Argument {n} is out of range."), at)) } else { Ok(()) }
        };
        let optional_number = |i: usize, default: i64| -> Done<Option<i64>> {
            match v.get(i) {
                None => Ok(Some(default)),
                Some(x) if x.is_null_like() => Ok(None),
                Some(x) => Ok(Some(integer(x, at)?)),
            }
        };
        let param = |i: usize| -> Done<Option<String>> {
            match v.get(i) {
                None => Ok(None),
                Some(x) if x.is_null_like() => Ok(None),
                Some(x) => Ok(Some(text(x, at)?)),
            }
        };
        let position = |index: usize| -> Done<Option<i64>> {
            match optional_number(index, 1)? {
                Some(p) => {
                    too_small(p)?;
                    Ok(Some(p))
                }
                None => Ok(None),
            }
        };
        match f {
            "REGEXP_LIKE" => {
                let param = param(2)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                Ok(Value::Boolean(re.is_match(&s)))
            }
            "REGEXP_COUNT" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let param = param(3)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return Ok(count(0)); };
                Ok(count(re.find_iter(&s[byte_start..]).count()))
            }
            "REGEXP_INSTR" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(3, 1)? {
                    Some(n) => {
                        too_small(n)?;
                        n as usize
                    }
                    None => return Ok(Value::Null),
                };
                let return_option = match optional_number(4, 0)? {
                    Some(n) if n == 0 || n == 1 => n,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let param = param(5)?;
                let subexpr = match optional_number(6, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, base_chars)) = char_start(&s, position as usize) else { return Ok(count(0)); };
                let hay = &s[byte_start..];
                let mut found = None;
                if subexpr == 0 {
                    for (k, m) in re.find_iter(hay).enumerate() {
                        if k + 1 == occurrence {
                            found = Some((m.start(), m.end()));
                            break;
                        }
                    }
                } else {
                    for (k, c) in re.captures_iter(hay).enumerate() {
                        if k + 1 == occurrence {
                            found = c.get(subexpr).map(|m| (m.start(), m.end()));
                            break;
                        }
                    }
                }
                Ok(match found {
                    Some((a, b)) => count(base_chars + if return_option == 0 { s[byte_start..byte_start + a].chars().count() + 1 } else { s[byte_start..byte_start + b].chars().count() + 1 }),
                    None => count(0),
                })
            }
            "REGEXP_SUBSTR" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(3, 1)? {
                    Some(n) => {
                        too_small(n)?;
                        n as usize
                    }
                    None => return Ok(Value::Null),
                };
                let param = param(4)?;
                let subexpr = match optional_number(5, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return Ok(Value::Null); };
                let hay = &s[byte_start..];
                let mut found: Option<String> = None;
                if subexpr == 0 {
                    if let Some(m) = re.find_iter(hay).nth(occurrence - 1) {
                        found = Some(m.as_str().to_string());
                    }
                } else if let Some(c) = re.captures_iter(hay).nth(occurrence - 1) {
                    found = c.get(subexpr).map(|m| m.as_str().to_string());
                }
                match found {
                    Some(t) => text_result(t, at),
                    None => Ok(Value::Null),
                }
            }
            "REGEXP_REPLACE" => {
                let replacement = match v.get(2) {
                    Some(x) if !x.is_null_like() => text(x, at)?,
                    _ => String::new(),
                };
                let Some(position) = position(3)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(4, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let param = param(5)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return text_result(s, at); };
                let mut out = s[..byte_start].to_string();
                let mut last = byte_start;
                let mut count_matches = 0usize;
                for caps in re.captures_iter(&s[byte_start..]) {
                    let Some(m) = caps.get(0) else { continue };
                    count_matches += 1;
                    if occurrence != 0 && count_matches != occurrence {
                        continue;
                    }
                    out.push_str(&s[last..byte_start + m.start()]);
                    if replacement.contains('\\') {
                        let mut chars = replacement.chars();
                        while let Some(c) = chars.next() {
                            if c == '\\' {
                                match chars.next() {
                                    Some(d) if d.is_ascii_digit() => {
                                        let n = d.to_digit(10).unwrap_or(0) as usize;
                                        if let Some(g) = caps.get(n) {
                                            out.push_str(g.as_str());
                                        }
                                    }
                                    Some('\\') => out.push('\\'),
                                    Some(other) => {
                                        out.push('\\');
                                        out.push(other);
                                    }
                                    None => out.push('\\'),
                                }
                            } else {
                                out.push(c);
                            }
                        }
                    } else {
                        out.push_str(&replacement);
                    }
                    last = byte_start + m.end();
                    if occurrence != 0 && count_matches == occurrence {
                        break;
                    }
                }
                out.push_str(&s[last..]);
                text_result(out, at)
            }
            _ => Err(not_yet(&format!("the function {f}"))),
        }
    }
}

/// A regular expression from a pattern and the match parameter of Oracle (SQL Language Reference 23,
/// REGEXP_LIKE): i, c, n, m, x.
fn regex_of(pattern: &str, param: Option<&str>, _at: Pos) -> Done<Regex> {
    let mut b = RegexBuilder::new(pattern);
    let (mut insensitive, mut sensitive) = (false, false);
    if let Some(p) = param {
        for c in p.chars() {
            match c {
                'i' => {
                    insensitive = true;
                    b.case_insensitive(true);
                }
                'c' => {
                    sensitive = true;
                    b.case_insensitive(false);
                }
                'n' => {
                    b.dot_matches_new_line(true);
                }
                'm' => {
                    b.multi_line(true);
                }
                'x' => {
                    b.ignore_whitespace(true);
                }
                other => return Err(not_yet(&format!("the match parameter {other:?} of a regular expression"))),
            }
        }
    }
    if insensitive && sensitive {
        return Err(not_yet("a regular expression with both i and c as its match parameter"));
    }
    b.build().map_err(|_| not_yet("this regular expression, which the engine of regular expressions here does not take"))
}

/// The byte at which character position (from 1) begins, if it is not after the end, and the
/// number of characters before it.
fn char_start(s: &str, position: usize) -> Option<(usize, usize)> {
    let n = s.chars().count();
    if position > n {
        return None;
    }
    let mut byte = 0;
    for (k, (_i, c)) in s.char_indices().enumerate() {
        if k + 1 == position {
            return Some((byte, k));
        }
        byte += c.len_utf8();
    }
    None
}

/// ASCIISTR: each character outside ASCII as a backslash and XXXX in upper case, as UTF-16 units
/// (SQL Language Reference 23, ASCIISTR; measured: ASCIISTR('aé日') is a\00E9\65E5).
fn asciistr(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                out.push_str(&format!("\\{u:04X}"));
            }
        }
    }
    out
}

/// UNISTR: a backslash and four hexadecimal digits are a UTF-16 unit, a surrogate pair is one
/// character, and two backslashes are one (SQL Language Reference 23, UNISTR; measured:
/// UNISTR('a\00E9\65E5') is 'aé日').
fn unistr(s: &str) -> Done<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut units: Vec<u16> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' {
            if chars.get(i + 1) == Some(&'\\') {
                units.push(u16::from(b'\\'));
                i += 2;
                continue;
            }
            let hex: String = chars.get(i + 1..i + 5).ok_or_else(|| not_yet("a backslash escape of UNISTR with fewer than four digits"))?.iter().collect();
            let unit = u16::from_str_radix(&hex, 16).map_err(|_| not_yet("a backslash escape of UNISTR which is no hexadecimal"))?;
            units.push(unit);
            i += 5;
        } else {
            let c = chars[i];
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            i += 1;
        }
    }
    String::from_utf16(&units).map_err(|_| not_yet("an unpaired surrogate in UNISTR"))
}

/// SUBSTR over units of any kind: characters, bytes, UTF-16 units or code points.
fn substr_units<T: Clone>(s: &[T], position: i64, length: Option<i64>) -> Vec<T> {
    let n = s.len() as i64;
    let start = match position {
        0 => 0,
        p if p > 0 => p - 1,
        p => n + p,
    };
    if start < 0 || start >= n || length.is_some_and(|l| l < 1) {
        return Vec::new();
    }
    let end = match length {
        Some(l) => (start + l).min(n),
        None => n,
    };
    s[start as usize..end as usize].to_vec()
}

/// INSTR over units of any kind: the position of the nth occurrence, forward or backward.
fn instr_units<T: PartialEq>(s: &[T], sub: &[T], from: i64, nth: usize) -> usize {
    let n = s.len() as i64;
    let m = sub.len() as i64;
    let at = |i: i64| i >= 0 && i + m <= n && s[i as usize..(i + m) as usize] == *sub;
    let mut found = 0;
    if from > 0 {
        let mut i = from - 1;
        while i + m <= n {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i += 1;
        }
    } else if from < 0 {
        let mut i = n + from;
        while i >= 0 {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i -= 1;
        }
    }
    0
}

/// A CHAR as a VARCHAR2, and an NCHAR as an NVARCHAR2, as the functions of the package STANDARD
/// give them.
fn varchar2(v: Value) -> Value {
    match v {
        Value::Char(s) => Value::Text(s),
        Value::NChar(s) => Value::NText(s),
        v => v,
    }
}

/// A text in the national character set as the result, or ORA-06502 if it is longer than an
/// NVARCHAR2 of PL/SQL (32767 bytes of AL16UTF16).
fn national_text_result(s: String, at: Pos) -> Done<Value> {
    if s.encode_utf16().count() * 2 > LONGEST {
        return Err(value_error(Some("character string buffer too small"), at));
    }
    Ok(Value::ntext(s))
}

/// SOUNDEX (SQL Language Reference 23, ch. 7, SOUNDEX, p. 367; measured on Oracle Database Free
/// 23.26.4): the first letter of the first ASCII letter, in upper case; then up to three digits
/// for the letters after it, where b,f,p,v are 1, c,g,j,k,q,s,x,z 2, d,t 3, l 4, m,n 5 and r 6.
/// An adjacent letter with the same digit is left out, and a vowel, h, w, y or anything which is
/// not an ASCII letter resets what was before (measured: 'Ashcraft' is A226, 'Pfister' P236,
/// 'bib' B100, 'b b' B100); the result is padded with zeros to four characters. No ASCII letter
/// gives NULL (measured: '', '123', 'é').
fn soundex(s: &str) -> Option<String> {
    let code = |c: char| -> u8 {
        match c.to_ascii_lowercase() {
            'b' | 'f' | 'p' | 'v' => 1,
            'c' | 'g' | 'j' | 'k' | 'q' | 's' | 'x' | 'z' => 2,
            'd' | 't' => 3,
            'l' => 4,
            'm' | 'n' => 5,
            'r' => 6,
            _ => 0,
        }
    };
    let mut chars = s.chars();
    let first = loop {
        let c = chars.next()?;
        if c.is_ascii_alphabetic() {
            break c.to_ascii_uppercase();
        }
    };
    let mut prev = code(first);
    let mut digits = String::new();
    for c in chars {
        if !c.is_ascii_alphabetic() {
            prev = 0;
            continue;
        }
        let k = code(c);
        if k == 0 {
            prev = 0;
        } else if k != prev {
            if digits.len() < 3 {
                digits.push((b'0' + k) as char);
            }
            prev = k;
        }
    }
    let mut out = String::with_capacity(4);
    out.push(first);
    out.push_str(&digits);
    while out.len() < 4 {
        out.push('0');
    }
    Some(out)
}

/// COMPOSE (SQL Language Reference 23, ch. 7, COMPOSE, p. 89; measured on Oracle Database Free
/// 23.26.4): Unicode canonical composition (D117), without decomposing the input first and
/// without reordering its combining marks (measured: COMPOSE(e + U+0301 + U+0323) is é + U+0323,
/// COMPOSE(U+212B) stays U+212B, and Hangul jamo compose).
fn compose(s: &str) -> String {
    use unicode_normalization::char::{canonical_combining_class as ccc, compose as pair};
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    let mut starter: Option<usize> = None;
    let mut last_cc = 0u8;
    for c in s.chars() {
        if let Some(i) = starter {
            let cc = ccc(c);
            if (last_cc == 0 || last_cc < cc) && pair(out[i], c).is_some() {
                out[i] = pair(out[i], c).unwrap_or(c);
                continue;
            }
        }
        if starter.is_none() || ccc(c) == 0 {
            starter = Some(out.len());
            last_cc = 0;
        } else {
            last_cc = ccc(c);
        }
        out.push(c);
    }
    out.into_iter().collect()
}

/// DECOMPOSE (SQL Language Reference 23, ch. 7, DECOMPOSE, p. 119; measured on Oracle Database
/// Free 23.26.4): NFD, or NFKD with COMPATIBILITY, of each character, with the combining marks
/// of a starter ordered by their combining class. The result is truncated to the maximum length
/// of a VARCHAR2 (32767 bytes) or NVARCHAR2 (32767 bytes of AL16UTF16), as the manual says.
fn decompose(s: &str, compatibility: bool, national: bool) -> String {
    use unicode_normalization::char::{canonical_combining_class as ccc, decompose_canonical, decompose_compatible};
    fn one(c: char, compatibility: bool, out: &mut Vec<char>) {
        let mut pieces = Vec::new();
        if compatibility {
            decompose_compatible(c, |d| pieces.push(d));
        } else {
            decompose_canonical(c, |d| pieces.push(d));
        }
        if pieces.is_empty() || (pieces.len() == 1 && pieces[0] == c) {
            out.push(c);
            return;
        }
        for d in pieces {
            one(d, compatibility, out);
        }
    }
    let mut chars = Vec::with_capacity(s.len());
    for c in s.chars() {
        one(c, compatibility, &mut chars);
    }
    // Canonical order: stable sort of each run of non-starters by combining class.
    let mut i = 0;
    while i < chars.len() {
        if ccc(chars[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && ccc(chars[i]) != 0 {
            i += 1;
        }
        chars[start..i].sort_by_key(|c| ccc(*c));
    }
    let mut out = String::with_capacity(s.len());
    for c in chars {
        let more = if national { c.len_utf16() * 2 } else { c.len_utf8() };
        if out.len() + more > LONGEST {
            break;
        }
        out.push(c);
    }
    out
}

/// A value as text, as an argument of VARCHAR2 takes it.
fn text(v: &Value, at: Pos) -> Done<String> {
    as_text(v, at)
}

/// A text which is ASCII, or what is refused: the case of other characters is that of the character
/// set and the NLS settings of the database.
fn ascii(s: &str) -> Done<&str> {
    if s.is_ascii() {
        Ok(s)
    } else {
        Err(not_yet("characters other than ASCII"))
    }
}

/// A text as the result, which is NULL if it is empty, or ORA-06502 if it is too long.
fn text_result(s: String, at: Pos) -> Done<Value> {
    if s.len() > LONGEST {
        return Err(value_error(Some("character string buffer too small"), at));
    }
    Ok(Value::text(s))
}

fn count(n: usize) -> Value {
    Value::Number(Number::from_i32(n as i32))
}

/// A value as NUMBER: a text is converted (measured: SUBSTR('hello', 'x') is ORA-06502, "character to
/// number conversion error").
fn number(v: &Value, at: Pos) -> Done<Number> {
    if let Some(n) = numeric(v) {
        return Ok(n);
    }
    match v.text_of() {
        Some(t) => convert::parse_number(t, &Nls::default()).map_err(|l| lost(l, at)),
        None => Err(not_yet("a value which is not a number or a text where a number is wanted")),
    }
}

/// A value as PLS_INTEGER, rounded (measured: SUBSTR('hello', 1.7, 2.9) is 'ell', LPAD('ab', 2.9) ' ab',
/// ROUND(2.567, 1.9) 2.57).
fn integer(v: &Value, at: Pos) -> Done<i64> {
    to_pls_integer(&number(v, at)?, false, at).map(i64::from)
}

/// INITCAP: the first letter of each word in upper case, the others in lower case; words are
/// delimited by characters which are not letters or digits (SQL Language Reference 23, INITCAP;
/// measured: 'hello wORLD-x y_z 1a' is 'Hello World-X Y_Z 1a').
fn initcap(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_word = false;
    for c in s.chars() {
        out.push(if in_word { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() });
        in_word = c.is_ascii_alphanumeric();
    }
    out
}

/// SUBSTR: from `position`, of `length` characters or to the end. Position 0 is 1, a negative one
/// counts from the end; NULL past the end or for a length below 1 (SQL Language Reference 23, SUBSTR;
/// measured: SUBSTR('hello', -6) and SUBSTR('hello', 6) are NULL).
fn substr(s: &[char], position: i64, length: Option<i64>) -> Vec<char> {
    let n = s.len() as i64;
    let start = match position {
        0 => 0,
        p if p > 0 => p - 1,
        p => n + p,
    };
    if start < 0 || start >= n || length.is_some_and(|l| l < 1) {
        return Vec::new();
    }
    let end = match length {
        Some(l) => (start + l).min(n),
        None => n,
    };
    s[start as usize..end as usize].to_vec()
}

/// INSTR: the position of the `nth` occurrence, from `from` forward, or backward from the end for a
/// negative one; 0 if there is none, and for position 0 (measured: INSTR('banana', 'an', -1, 2) is 2,
/// INSTR('banana', 'a', 0) is 0).
fn instr(s: &[char], sub: &[char], from: i64, nth: usize) -> usize {
    let n = s.len() as i64;
    let m = sub.len() as i64;
    let at = |i: i64| i >= 0 && i + m <= n && s[i as usize..(i + m) as usize] == *sub;
    let mut found = 0;
    if from > 0 {
        let mut i = from - 1;
        while i + m <= n {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i += 1;
        }
    } else if from < 0 {
        let mut i = n + from;
        while i >= 0 {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i -= 1;
        }
    }
    0
}

/// TRUNC of a number to `scale` digits after the point: n - MOD(n, 10^-scale), whose sign is that of n
/// (measured: TRUNC(-2.7) is -2, TRUNC(15.79, -1) is 10).
fn truncated(n: &Number, scale: i32, at: Pos) -> Done<Number> {
    let unit = Number::parse(&format!("1e{}", -scale)).ok_or_else(|| not_yet("TRUNC to so many digits"))?;
    let rest = n.modulo(&unit).map_err(|_| value_error(None, at))?;
    n.sub(&rest).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
}

/// CEIL and FLOOR: the integer above or below, which is the number itself if it is one (measured:
/// CEIL(-2.1) is -2, FLOOR(-2.1) -3, CEIL(-0.5) 0).
fn ceil_or_floor(n: &Number, up: bool, at: Pos) -> Done<Number> {
    let t = truncated(n, 0, at)?;
    let one = Number::from_i32(if up { 1 } else { -1 });
    let beyond = if up { t < *n } else { t > *n };
    if beyond {
        t.add(&one).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
    } else {
        Ok(t)
    }
}

// The functions of dates (SQL Language Reference 23, ch. 7), measured on Oracle Database Free
// 23.26 where the pages are silent (docs/evidence.md, "PL/SQL: functions of dates").

const SECONDS_PER_DAY: i64 = 86_400;

/// A value as a DATE: a TIMESTAMP without the fraction of its second, a text by the default format
/// (measured: ADD_MONTHS of a TIMESTAMP is a DATE, and ROUND(TIMESTAMP '... 11:59:59.6') is that
/// day, the fraction not counted).
fn date(v: &Value, at: Pos) -> Done<DateTime> {
    match fitted(v.clone(), &Type::Date, false, at)? {
        Value::Date(d) => Ok(d),
        _ => Err(not_yet("this value as a date")),
    }
}

/// A date which a function gives, from the year 1 to 9999. Oracle gives others without an error,
/// which fail only where they are shown (measured: ADD_MONTHS(DATE '9999-12-01', 1) and
/// ROUND(DATE '9999-12-31', 'YYYY') are ORA-01801 in TO_CHAR); refused.
fn out_of_range() -> Stop {
    not_yet("a date after 9999 or before the year 1, which Oracle gives without an error")
}

fn in_range(d: DateTime) -> Done<Value> {
    let (y, ..) = d.ymd();
    if !(1..=9999).contains(&y) {
        return Err(out_of_range());
    }
    Ok(Value::Date(d))
}

/// A date from 1583, after the change of calendar, which ROUND, TRUNC and NEXT_DAY are checked for
/// (measured: before it, TRUNC(DATE '0001-01-01', 'IW') is 0001-12-27).
fn gregorian(d: DateTime, f: &str) -> Done<DateTime> {
    if d.ymd().0 < 1583 {
        return Err(not_yet(&format!("{f} of a date before 1583, which is in the Julian calendar")));
    }
    Ok(d)
}

fn number_of(i: i64) -> Number {
    Number::parse(&i.to_string()).unwrap_or(Number::ZERO)
}

/// ADD_MONTHS: the integer of n months later, with the time; the last day of a month, or a day
/// which the month has not, gives the last day of that month (SQL Language Reference 23,
/// ADD_MONTHS; measured: ADD_MONTHS(DATE '2020-02-29', 1) is 2020-03-31, n 1.9 is 1, -1.9 -1).
fn add_months(d: DateTime, n: &Number, at: Pos) -> Done<Value> {
    let n = truncated(n, 0, at)?.as_integer().ok_or_else(|| not_yet("ADD_MONTHS of so many months"))?;
    let (y, m, day) = d.ymd();
    let total = (y * 12 + i64::from(m) - 1).checked_add(n).ok_or_else(|| not_yet("ADD_MONTHS of so many months"))?;
    let (ny, nm) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
    if !(1..=9999).contains(&ny) {
        return Err(out_of_range());
    }
    let last = days_in_month(ny, nm);
    let nd = if day == days_in_month(y, m) || day > last { last } else { day };
    // 1582-10-05 to 1582-10-14 are no days (measured: DATE '1582-10-10' is 1582-10-15).
    if (ny, nm) == (1582, 10) && (5..=14).contains(&nd) {
        return Err(not_yet("ADD_MONTHS to a day of 1582-10-05 to 1582-10-14, which the change of calendar left out"));
    }
    in_range(DateTime::new(ny, nm, nd, d.nanos))
}

/// MONTHS_BETWEEN: whole months if the days of the month are the same or both are the last ones;
/// else the rest in months of 31 days, with the time (SQL Language Reference 23, MONTHS_BETWEEN;
/// measured: 2020-03-15 and 2020-02-01 are 1.4516129032258064516129032258064516129).
fn months_between(a: DateTime, b: DateTime) -> Done<Value> {
    let ((y1, m1, d1), (y2, m2, d2)) = (a.ymd(), b.ymd());
    let months = (y1 - y2) * 12 + i64::from(m1) - i64::from(m2);
    if d1 == d2 || (d1 == days_in_month(y1, m1) && d2 == days_in_month(y2, m2)) {
        return Ok(Value::Number(number_of(months)));
    }
    let seconds = |d: &DateTime| d.nanos / 1_000_000_000;
    let total = (months * 31 + i64::from(d1) - i64::from(d2)) * SECONDS_PER_DAY + seconds(&a) - seconds(&b);
    let n = number_of(total).div(&number_of(31 * SECONDS_PER_DAY)).map_err(|_| not_yet("MONTHS_BETWEEN of these dates"))?;
    Ok(Value::Number(n))
}

/// NEXT_DAY: the first day after the date which is the day of the week, with its time. The day is
/// a name of NLS_DATE_LANGUAGE AMERICAN, the default; its first three letters are enough, in any
/// case, and what follows them is not read (SQL Language Reference 23, NEXT_DAY; measured: 'fri',
/// 'FRIX', 'THURSDAYS' are taken, 'FR' and ' FRI' ORA-01846).
fn next_day(d: DateTime, day: &str, at: Pos) -> Done<Value> {
    let d = gregorian(d, "NEXT_DAY")?;
    const DAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
    let day = ascii(day)?.to_ascii_uppercase();
    let target = DAYS.iter().position(|a| day.starts_with(a)).ok_or_else(|| raised(1846, "ORA-01846: not a valid day of the week", at))?;
    let ahead = (target as i64 - i64::from(d.weekday()) + 6).rem_euclid(7) + 1;
    in_range(DateTime { days: d.days + ahead, nanos: d.nanos })
}

/// What ROUND and TRUNC of a date go to, by the format (SQL Language Reference 23, "ROUND and TRUNC
/// Date Functions", Table 7-19).
#[derive(Clone, Copy)]
enum Unit {
    Century,
    Year,
    IsoYear,
    Quarter,
    Month,
    /// WW: weeks from the first day of the year.
    YearWeek,
    /// IW: weeks from Monday.
    IsoWeek,
    /// W: weeks from the first day of the month.
    MonthWeek,
    Day,
    /// DAY, DY and D: weeks from the first day of the week of NLS_TERRITORY AMERICA, the default,
    /// Sunday (measured).
    Week,
    Hour,
    Minute,
}

fn unit(format: &str) -> Option<Unit> {
    Some(match format {
        "CC" | "SCC" => Unit::Century,
        "SYYYY" | "YYYY" | "YEAR" | "SYEAR" | "YYY" | "YY" | "Y" => Unit::Year,
        "IYYY" | "IYY" | "IY" | "I" => Unit::IsoYear,
        "Q" => Unit::Quarter,
        "MONTH" | "MON" | "MM" | "RM" => Unit::Month,
        "WW" => Unit::YearWeek,
        "IW" => Unit::IsoWeek,
        "W" => Unit::MonthWeek,
        "DDD" | "DD" | "J" => Unit::Day,
        "DAY" | "DY" | "D" => Unit::Week,
        "HH" | "HH12" | "HH24" => Unit::Hour,
        "MI" => Unit::Minute,
        _ => return None,
    })
}

/// The first day of a month, which may be the 13th of a year.
fn first_of(y: i64, m: u32) -> i64 {
    if m > 12 {
        days_from_civil(y + 1, m - 12, 1)
    } else {
        days_from_civil(y, m, 1)
    }
}

/// The first day of an ISO year: the Monday of the week of 4 January.
fn iso_start(y: i64) -> i64 {
    let jan4 = days_from_civil(y, 1, 4);
    jan4 - i64::from((DateTime { days: jan4, nanos: 0 }.weekday() + 6) % 7)
}

/// ROUND and TRUNC of a date. The format is read in any case; with spaces after it, it is
/// ORA-01898, and NULL is ORA-01899 (measured: 'mm' is MM, 'MM ' and a CHAR(4) 'MM' ORA-01898,
/// NULL and '' ORA-01899). What else Oracle does with other texts, as ' MM' (ORA-01899), 'XX'
/// (ORA-01821) and 'MMDD' (ORA-01898), the pages do not tell, and is refused.
///
/// Measured where the table is silent: ROUND goes up at noon, half an hour and half a minute; on the
/// 16th of a month and of the second month of a quarter; on 1 July for a year, and for an ISO year
/// to the ISO year of the next year, else to that of the date (2021-01-01 is 2019-12-30); in the
/// 51st year of a century, which begins with its year 1; and after three and a half days of a week,
/// with the time.
fn date_rounded(round: bool, v: &Value, format: Option<&Value>, at: Pos) -> Done<Value> {
    let f = if round { "ROUND" } else { "TRUNC" };
    let d = gregorian(date(v, at)?, f)?;
    let format = match format {
        None => "DD".to_string(),
        Some(x) if x.is_null_like() => return Err(raised(1899, "ORA-01899: bad precision specifier", at)),
        Some(x) => ascii(&text(x, at)?)?.to_ascii_uppercase(),
    };
    let u = match unit(&format) {
        Some(u) => u,
        None if format.ends_with(' ') && unit(format.trim_end_matches(' ')).is_some() => {
            return Err(raised(1898, "ORA-01898: too many precision specifiers in date format model", at));
        }
        None => return Err(not_yet(&format!("{f} of a date to the format '{format}'"))),
    };
    let (y, m, day) = d.ymd();
    let seconds = d.nanos / 1_000_000_000;
    let midnight = |days: i64| in_range(DateTime { days, nanos: 0 });
    // Whole units of time from midnight, up from the half of the unit.
    let of_time = |unit: i64| {
        let mut t = d.days * SECONDS_PER_DAY + seconds / unit * unit;
        if round && seconds % unit >= unit / 2 {
            t += unit;
        }
        in_range(DateTime { days: t.div_euclid(SECONDS_PER_DAY), nanos: t.rem_euclid(SECONDS_PER_DAY) * 1_000_000_000 })
    };
    // A week from its first day, to the next one after three and a half days.
    let of_week = |start: i64| {
        let up = round && (d.days - start) * SECONDS_PER_DAY + seconds >= 7 * SECONDS_PER_DAY / 2;
        midnight(if up { start + 7 } else { start })
    };
    match u {
        Unit::Minute => of_time(60),
        Unit::Hour => of_time(3600),
        Unit::Day => midnight(if round && seconds >= SECONDS_PER_DAY / 2 { d.days + 1 } else { d.days }),
        Unit::Week => of_week(d.days - i64::from(d.weekday())),
        Unit::IsoWeek => of_week(d.days - i64::from((d.weekday() + 6) % 7)),
        Unit::YearWeek => {
            let jan1 = days_from_civil(y, 1, 1);
            let start = jan1 + (d.days - jan1) / 7 * 7;
            cut_short(round, start, days_from_civil(y + 1, 1, 1), "of a year to WW")?;
            of_week(start)
        }
        Unit::MonthWeek => {
            let first = days_from_civil(y, m, 1);
            let start = first + (d.days - first) / 7 * 7;
            cut_short(round, start, first_of(y, m + 1), "of a month to W")?;
            of_week(start)
        }
        Unit::Month => midnight(if round && day >= 16 { first_of(y, m + 1) } else { first_of(y, m) }),
        Unit::Quarter => {
            let start = (m - 1) / 3 * 3 + 1;
            let up = round && (m == start + 2 || (m == start + 1 && day >= 16));
            midnight(first_of(y, if up { start + 3 } else { start }))
        }
        Unit::Year => midnight(days_from_civil(if round && m >= 7 { y + 1 } else { y }, 1, 1)),
        Unit::IsoYear => {
            let iso = if d.days < iso_start(y) {
                y - 1
            } else if d.days >= iso_start(y + 1) {
                y + 1
            } else {
                y
            };
            midnight(iso_start(if round && m >= 7 { y + 1 } else { iso }))
        }
        Unit::Century => {
            let start = (y - 1).div_euclid(100) * 100 + 1;
            let up = round && (y - 1).rem_euclid(100) >= 50;
            midnight(days_from_civil(if up { start + 100 } else { start }, 1, 1))
        }
    }
}

/// ROUND in a week which the end of the year (WW) or of the month (W) cuts short, which Oracle
/// Database Free 23.26 gives otherwise from call to call (measured: in one block, ROUND(d, 'W') of
/// 2021-01-31 23:00:00 was 2021-01-29, then 2021-02-01; ROUND(DATE '2020-12-31', 'WW') 2020-12-30,
/// then 2021-01-01 after other calls); refused. TRUNC, and ROUND in a whole week, are always the
/// same.
fn cut_short(round: bool, start: i64, end: i64, what: &str) -> Done<()> {
    if round && start + 7 > end {
        return Err(not_yet(&format!("ROUND of a date in the last week {what}, which Oracle Database Free 23.26 gives otherwise from call to call")));
    }
    Ok(())
}
