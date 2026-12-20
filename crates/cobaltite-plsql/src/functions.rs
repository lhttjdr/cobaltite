//! The functions of SQL in expressions of PL/SQL ("SQL Functions in PL/SQL Expressions", LR 23, ch. 2;
//! the functions of chapter 7 of the SQL Language Reference 23): the character functions, the
//! numeric functions and the NULL-related ones, as Oracle Database Free 23.26 gives them, which the
//! cases of tests/cases/functions.toml tell. Their arguments and results are those of the package
//! STANDARD of PL/SQL: a CHAR argument gives a VARCHAR2, but for COALESCE and NULLIF, which give the
//! argument as it is (measured: UPPER(C) = 'AB' is FALSE for C CHAR(5) := 'ab', COALESCE(C, 'x') = 'ab'
//! TRUE).
//!
//! A child of `run`, whose evaluator, compiler and errors it uses.

use super::*;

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
];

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
        "LENGTH" | "INSTR" | "ASCII" | "ABS" | "SIGN" | "CEIL" | "FLOOR" | "POWER" => Some(Family::Number),
        // ROUND and TRUNC of a datetime are not of this module yet; of a number they are a number.
        "ROUND" | "TRUNC" => family_of(m, arguments.first()?).filter(|f| *f == Family::Number),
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
    let count = arguments.len() < *least || most.is_some_and(|most| arguments.len() > most);
    let boolean = arguments.iter().any(|a| family_of(m, a) == Some(Family::Boolean));
    (count || boolean).then(|| format!("wrong number or types of arguments in call to '{f}'"))
}

impl Machine<'_> {
    /// The value of a call of a function of this module, or `None` if it is not one.
    pub(super) fn function(&self, name: &[Name], args: &[Expr], at: Pos) -> Option<Done<Value>> {
        let (f, ..) = function(self, name)?;
        Some(self.call(f, args, at))
    }

    fn call(&self, f: &str, args: &[Expr], at: Pos) -> Done<Value> {
        // The functions whose arguments are evaluated only as far as they are needed (measured:
        // NVL(1, 'x') and COALESCE(1, 'a') give 1, with no conversion of the other).
        match f {
            "NVL" => {
                let first = self.value(&args[0])?;
                return if first.is_null_like() { self.like_first(&args[0], self.value(&args[1])?, at) } else { Ok(varchar2(first)) };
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
        match f {
            "NULLIF" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                Ok(if compare(Binary::Equal, &v[0], &v[1], at)? == Value::Boolean(true) { Value::Null } else { v[0].clone() })
            }
            "GREATEST" | "LEAST" => self.extreme(f == "GREATEST", v, at),
            _ if v.iter().any(Value::is_null_like) && !matches!(f, "REPLACE" | "CONCAT") => Ok(Value::Null),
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
                if matches!(v[0], Value::Date(_) | Value::Timestamp(_)) {
                    return Err(not_yet(&format!("{f} of a date")));
                }
                let n = number(&v[0], at)?;
                let scale = v.get(1).map(|x| integer(x, at)).transpose()?.unwrap_or(0) as i32;
                Ok(Value::Number(if f == "ROUND" { n.round_scale(scale) } else { truncated(&n, scale, at)? }))
            }
            "POWER" => {
                let (a, b) = (number(&v[0], at)?, number(&v[1], at)?);
                match a.pow(&b) {
                    Ok(n) => Ok(Value::Number(n)),
                    // Measured: POWER(0, -1) is ORA-06502.
                    Err(Arithmetic::FractionalExponent) => Err(not_yet("POWER with an exponent which is no integer (Oracle computes it by exp and ln; docs/evidence.md)")),
                    Err(Arithmetic::Overflow) => Err(raised(1426, "ORA-01426: numeric overflow", at)),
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

/// A CHAR as a VARCHAR2, as the functions of the package STANDARD give it.
fn varchar2(v: Value) -> Value {
    match v {
        Value::Char(s) => Value::Text(s),
        v => v,
    }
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
