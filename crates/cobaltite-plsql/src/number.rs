//! NUMBER, as Oracle keeps it: a sign, digits in base 100 and an exponent of 100. Its precision
//! is "up to 38 significant digits" (LR 23, ch. 4, "NUMBER Data Types"; SQL Language Reference 23,
//! "NUMBER Data Type", 2-12), and its absolute value from 1.0 x 10^-130 to below 1.0 x 10^126; but
//! a result can have 40 digits, as 1/3 has in Oracle Database Free 23
//! (.3333333333333333333333333333333333333333): 20 digits of base 100.
//!
//! This unit reads and writes numbers; their arithmetic is that of the next unit.

use std::cmp::Ordering;
use std::fmt;

/// The most digits of base 100.
const MOST: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Number {
    negative: bool,
    /// From the first digit which is not 0 to the last which is not 0; empty for 0.
    digits: Vec<u8>,
    /// The value is 0.d1 d2 d3 ... x 100^exponent.
    exponent: i32,
}

impl Number {
    pub const ZERO: Number = Number { negative: false, digits: Vec::new(), exponent: 0 };

    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Whether a literal of this value is too large: 1.0 x 10^126 or more is PLS-00569, "numeric
    /// overflow or underflow", at compile time (SQL Language Reference 23, "Numeric Literals",
    /// 2-64; measured: 1e126, -1e126; but 1e-131 compiles, and is zero).
    /// A literal below 1.0 x 10^-130 is zero (measured: 1e-131, 1e-132 and 4e-131 are 0).
    pub fn literal_underflow(&self) -> bool {
        !self.is_zero() && self.exponent < -64
    }

    pub fn literal_out_of_range(&self) -> bool {
        !self.is_zero() && self.exponent > 63
    }

    /// From decimal digits, with a point after `point` of them (which may be below 0 or beyond
    /// them), and a sign. `None` if the number has more digits than Oracle keeps.
    fn from_decimal(negative: bool, decimal: &[u8], point: i64) -> Option<Number> {
        let first = decimal.iter().position(|&d| d != 0);
        let Some(first) = first else { return Some(Number::ZERO) };
        let last = decimal.iter().rposition(|&d| d != 0).unwrap();
        let decimal = &decimal[first..=last];
        let point = point - first as i64;
        // Pairs of digits from a point at an even place: one 0 in front when it is odd.
        let pad = point.rem_euclid(2) as usize;
        let mut padded = vec![0u8; pad];
        padded.extend_from_slice(decimal);
        if padded.len() % 2 == 1 {
            padded.push(0);
        }
        let digits: Vec<u8> = padded.chunks(2).map(|p| p[0] * 10 + p[1]).collect();
        let digits: Vec<u8> = {
            let end = digits.iter().rposition(|&d| d != 0).unwrap() + 1;
            digits[..end].to_vec()
        };
        if digits.len() > MOST {
            return None;
        }
        let exponent = i32::try_from((point + pad as i64) / 2).ok()?;
        Some(Number { negative, digits, exponent })
    }

    /// A numeric literal of NUMBER, without its sign (SQL Language Reference 23, "Numeric
    /// Literals", 2-64): digits with at most one point, and an exponent after E. `None` if it is
    /// none, or has more digits than are kept.
    pub fn parse(text: &str) -> Option<Number> {
        let (negative, t) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (mantissa, exponent) = match t.find(['E', 'e']) {
            Some(i) => {
                let e = &t[i + 1..];
                let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                (&t[..i], e.parse::<i64>().ok()?)
            }
            None => (t, 0),
        };
        let (before, after) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if before.is_empty() && after.is_empty() || !before.bytes().chain(after.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let decimal: Vec<u8> = before.bytes().chain(after.bytes()).map(|b| b - b'0').collect();
        let mut n = Number::from_decimal(false, &decimal, before.len() as i64 + exponent)?;
        n.negative = negative && !n.is_zero();
        Some(n)
    }

    /// The decimal digits, and where the point is after them.
    pub(crate) fn decimal(&self) -> (Vec<u8>, i64) {
        let mut d = Vec::with_capacity(self.digits.len() * 2);
        for &p in &self.digits {
            d.push(p / 10);
            d.push(p % 10);
        }
        let mut point = self.exponent as i64 * 2;
        while d.first() == Some(&0) {
            d.remove(0);
            point -= 1;
        }
        while d.last() == Some(&0) {
            d.pop();
        }
        (d, point)
    }

    /// Written with all its digits and no exponent, without a 0 before the point, as Oracle
    /// writes a NUMBER for DBMS_OUTPUT.PUT_LINE: `.5`, `-.5`, `100`.
    pub fn plain(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let (d, point) = self.decimal();
        let mut out = String::new();
        if self.negative {
            out.push('-');
        }
        let digit = |x: &u8| char::from(b'0' + x);
        if point <= 0 {
            out.push('.');
            out.extend(std::iter::repeat('0').take((-point) as usize));
            out.extend(d.iter().map(digit));
        } else if point as usize >= d.len() {
            out.extend(d.iter().map(digit));
            out.extend(std::iter::repeat('0').take(point as usize - d.len()));
        } else {
            out.extend(d[..point as usize].iter().map(digit));
            out.push('.');
            out.extend(d[point as usize..].iter().map(digit));
        }
        out
    }
}

impl Number {
    /// As the client of the database writes a NUMBER which a block gives back in a bind variable:
    /// with a 0 before the point (`0.5`, `-0.25`), as ODPI-C gives it to the `oracle` crate
    /// (measured with Oracle Database Free 23.26, cases of tests/cases/blocks.toml). This is no
    /// rule of PL/SQL; [`Number::plain`] is how PL/SQL writes a NUMBER.
    pub fn client_text(&self) -> String {
        let plain = self.plain();
        match plain.strip_prefix('-') {
            Some(rest) if rest.starts_with('.') => format!("-0{rest}"),
            _ if plain.starts_with('.') => format!("0{plain}"),
            _ => plain,
        }
    }
}

/// Why an arithmetic operation has no NUMBER result, or one which this does not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arithmetic {
    /// A result of 1.0 x 10^126 or more: ORA-01426, "numeric overflow".
    Overflow,
    /// A divisor of zero: ORA-01476, "divisor is equal to zero".
    DivideByZero,
    /// What PL/SQL raises ORA-06502 for: 0 ** a negative exponent, a negative number ** a
    /// fraction (measured on Oracle AI Database 26ai Free, cases 0**-1 and (-1)**0.5).
    Invalid,
}

/// The digits of an integer in base 100, the most significant first; empty for 0.
fn trimmed(mut v: Vec<u8>) -> Vec<u8> {
    let i = v.iter().position(|&d| d != 0).unwrap_or(v.len());
    v.drain(..i);
    v
}

fn cmp_mag(a: &[u8], b: &[u8]) -> Ordering {
    let a = trimmed(a.to_vec());
    let b = trimmed(b.to_vec());
    a.len().cmp(&b.len()).then_with(|| a.cmp(&b))
}

fn add_mag(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len().max(b.len());
    let mut out = vec![0u8; n + 1];
    let mut carry = 0u32;
    for i in 0..n {
        let x = a.len().checked_sub(1 + i).map_or(0, |k| a[k] as u32);
        let y = b.len().checked_sub(1 + i).map_or(0, |k| b[k] as u32);
        let s = x + y + carry;
        out[n - i] = (s % 100) as u8;
        carry = s / 100;
    }
    out[0] = carry as u8;
    out
}

/// a - b, for a >= b, the length of a.
fn sub_mag(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let mut out = vec![0u8; n];
    let mut borrow = 0i32;
    for i in 0..n {
        let x = a[n - 1 - i] as i32;
        let y = b.len().checked_sub(1 + i).map_or(0, |k| b[k] as i32);
        let mut d = x - y - borrow;
        if d < 0 {
            d += 100;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out[n - 1 - i] = d as u8;
    }
    out
}

fn mul_mag(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut acc = vec![0u32; a.len() + b.len() + 1];
    for (i, &x) in a.iter().rev().enumerate() {
        for (j, &y) in b.iter().rev().enumerate() {
            acc[i + j] += x as u32 * y as u32;
        }
    }
    let mut carry = 0u32;
    for v in acc.iter_mut() {
        let s = *v + carry;
        *v = s % 100;
        carry = s / 100;
    }
    trimmed(acc.into_iter().rev().map(|v| v as u8).collect())
}

fn mul_digit(a: &[u8], d: u32) -> Vec<u8> {
    let mut out = vec![0u8; a.len() + 1];
    let mut carry = 0u32;
    for i in (0..a.len()).rev() {
        let v = a[i] as u32 * d + carry;
        out[i + 1] = (v % 100) as u8;
        carry = v / 100;
    }
    out[0] = carry as u8;
    trimmed(out)
}

/// (a * 100^extra) / b in base 100: the quotient, trimmed, and the remainder, trimmed.
fn div_mag(a: &[u8], b: &[u8], extra: usize) -> (Vec<u8>, Vec<u8>) {
    let mut r: Vec<u8> = Vec::new();
    let mut q = Vec::with_capacity(a.len() + extra);
    for d in a.iter().copied().chain(std::iter::repeat(0).take(extra)) {
        r.push(d);
        r = trimmed(r);
        let (mut lo, mut hi) = (0u32, 99u32);
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            if cmp_mag(&mul_digit(b, mid), &r) != Ordering::Greater {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        if lo > 0 {
            r = trimmed(sub_mag(&r, &mul_digit(b, lo)));
        }
        q.push(lo as u8);
    }
    (trimmed(q), r)
}

/// A number from digits in base 100, the first at `exponent`, with the digits after the 20th
/// rounded away, half away from zero (measured: 2/3 ends in 67, and 1 + 5e-39 is 1.000...01,
/// while 1 + 4.9e-39 is 1).
fn rounded(negative: bool, mut digits: Vec<u8>, mut exponent: i32) -> Result<Number, Arithmetic> {
    let Some(lead) = digits.iter().position(|&d| d != 0) else { return Ok(Number::ZERO) };
    if lead > 0 {
        digits.drain(..lead);
        exponent -= lead as i32;
    }
    if digits.len() > MOST {
        let guard = digits[MOST];
        digits.truncate(MOST);
        if guard >= 50 {
            let mut i = digits.len();
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    digits.truncate(MOST);
                    exponent += 1;
                    break;
                }
                i -= 1;
                digits[i] += 1;
                if digits[i] < 100 {
                    break;
                }
                digits[i] = 0;
            }
        }
    }
    while digits.last() == Some(&0) {
        digits.pop();
    }
    if digits.is_empty() {
        return Ok(Number::ZERO);
    }
    // 1.0 x 10^126 or more is ORA-01426 (SQL Language Reference 23, "NUMBER Data Type", 2-12);
    // exactly 1.0 x 10^126 is 0.01 x 100^64, which a result may be (measured: 1e125 * 10).
    if exponent > 63 && !(exponent == 64 && digits == [1]) {
        return Err(Arithmetic::Overflow);
    }
    if exponent < -64 {
        return Ok(Number::ZERO);
    }
    Ok(Number { negative, digits, exponent })
}

impl Number {
    pub fn negated(&self) -> Number {
        let mut n = self.clone();
        n.negative = !n.negative && !n.is_zero();
        n
    }

    /// A NUMBER from its base-100 digits and exponent, as Oracle stores it in binary: digits
    /// which are at most 99, at most 20 of them, most significant first; the value is
    /// 0.d1 d2 ... x 100^exponent.
    pub(crate) fn from_digits(negative: bool, mut digits: Vec<u8>, exponent: i32) -> Option<Number> {
        while digits.last() == Some(&0) {
            digits.pop();
        }
        if digits.is_empty() {
            return Some(Number::ZERO);
        }
        if digits.len() > MOST || digits.iter().any(|d| *d > 99) {
            return None;
        }
        Some(Number { negative, digits, exponent })
    }

    pub fn from_i32(v: i32) -> Number {
        Number::parse(&v.to_string()).expect("an i32 is a NUMBER")
    }

    /// The number rounded to an integer (half away from zero), as SIMPLE_INTEGER converts it:
    /// modulo 2^32, the way two's complement keeps it (measured: SIMPLE_INTEGER := 0.5 is 1,
    /// -0.5 is -1, and 65536 * 65536 is 0).
    pub fn wrapping_i32(&self) -> i32 {
        let r = self.round_scale(0);
        if r.is_zero() {
            return 0;
        }
        let (d, point) = r.decimal();
        let mut m: u64 = 0;
        for &x in &d {
            m = (m * 10 + x as u64) & 0xFFFF_FFFF;
        }
        for _ in 0..(point - d.len() as i64) {
            m = (m * 10) & 0xFFFF_FFFF;
        }
        let m = m as u32;
        if r.negative { (0u32.wrapping_sub(m)) as i32 } else { m as i32 }
    }

    /// From decimal digits, with a point after `point` of them and a sign, rounded half away from
    /// zero to 20 pairs of base 100 (40 digits), as a NUMBER from a text is: Oracle rounds what
    /// does not fit, and overflows above 1.0 x 10^126.
    pub(crate) fn from_decimal_rounded(negative: bool, decimal: &[u8], point: i64) -> Result<Number, Arithmetic> {
        let first = decimal.iter().position(|&d| d != 0);
        let Some(first) = first else { return Ok(Number::ZERO) };
        let last = decimal.iter().rposition(|&d| d != 0).unwrap_or(first);
        let decimal = &decimal[first..=last];
        let point = point - first as i64;
        let pad = point.rem_euclid(2) as usize;
        let mut padded = vec![0u8; pad];
        padded.extend_from_slice(decimal);
        if padded.len() % 2 == 1 {
            padded.push(0);
        }
        let mut digits: Vec<u8> = padded.chunks(2).map(|p| p[0] * 10 + p[1]).collect();
        let mut exponent = i32::try_from((point + pad as i64) / 2).map_err(|_| Arithmetic::Overflow)?;
        if digits.len() > MOST {
            let guard = digits[MOST];
            digits.truncate(MOST);
            if guard >= 50 {
                let mut i = digits.len();
                loop {
                    if i == 0 {
                        digits.insert(0, 1);
                        digits.truncate(MOST);
                        exponent += 1;
                        break;
                    }
                    i -= 1;
                    digits[i] += 1;
                    if digits[i] < 100 {
                        break;
                    }
                    digits[i] = 0;
                }
            }
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        if digits.is_empty() {
            return Ok(Number::ZERO);
        }
        if exponent > 63 && !(exponent == 64 && digits == [1]) {
            return Err(Arithmetic::Overflow);
        }
        if exponent < -64 {
            return Ok(Number::ZERO);
        }
        Ok(Number { negative: negative && !digits.is_empty(), digits, exponent })
    }

    /// The integer value, if it has no digits after the point and fits i64.
    pub fn as_integer(&self) -> Option<i64> {
        if self.is_zero() {
            return Some(0);
        }
        let (d, point) = self.decimal();
        if point < d.len() as i64 {
            return None;
        }
        if self.exponent > 19 || point - d.len() as i64 > 18 {
            return None;
        }
        let mut v: i64 = 0;
        for &x in &d {
            v = v.checked_mul(10)?.checked_add(x as i64)?;
        }
        for _ in 0..(point - d.len() as i64) {
            v = v.checked_mul(10)?;
        }
        Some(if self.negative { -v } else { v })
    }

    pub fn add(&self, other: &Number) -> Result<Number, Arithmetic> {
        if self.is_zero() {
            return Ok(other.clone());
        }
        if other.is_zero() {
            return Ok(self.clone());
        }
        let ua = self.exponent - self.digits.len() as i32;
        let ub = other.exponent - other.digits.len() as i32;
        let common = ua.min(ub);
        let mut a = self.digits.clone();
        a.extend(std::iter::repeat(0).take((ua - common) as usize));
        let mut b = other.digits.clone();
        b.extend(std::iter::repeat(0).take((ub - common) as usize));
        if self.negative == other.negative {
            let sum = add_mag(&a, &b);
            let e = common + sum.len() as i32;
            rounded(self.negative, sum, e)
        } else {
            let e = common + a.len() as i32;
            match cmp_mag(&a, &b) {
                Ordering::Equal => Ok(Number::ZERO),
                Ordering::Greater => rounded(self.negative, sub_mag(&a, &b), e),
                Ordering::Less => rounded(other.negative, sub_mag(&b, &a), e),
            }
        }
    }

    pub fn sub(&self, other: &Number) -> Result<Number, Arithmetic> {
        self.add(&other.negated())
    }

    pub fn mul(&self, other: &Number) -> Result<Number, Arithmetic> {
        if self.is_zero() || other.is_zero() {
            return Ok(Number::ZERO);
        }
        let p = mul_mag(&self.digits, &other.digits);
        let e = (self.exponent - self.digits.len() as i32) + (other.exponent - other.digits.len() as i32) + p.len() as i32;
        rounded(self.negative != other.negative, p, e)
    }

    pub fn div(&self, other: &Number) -> Result<Number, Arithmetic> {
        if other.is_zero() {
            return Err(Arithmetic::DivideByZero);
        }
        if self.is_zero() {
            return Ok(Number::ZERO);
        }
        let ua = self.exponent - self.digits.len() as i32;
        let ub = other.exponent - other.digits.len() as i32;
        // 20 digits of the quotient and 5 more, so that its 21st digit is right.
        let s = MOST + 5 + other.digits.len();
        let (q, _) = div_mag(&self.digits, &other.digits, s);
        let e = ua - ub - s as i32 + q.len() as i32;
        rounded(self.negative != other.negative, q, e)
    }

    /// n MOD m: n - m * TRUNC(n / m), its sign that of n; n when m is 0 (measured: 10 MOD 0 is
    /// 10, -10 MOD 3 is -1, 10 MOD -3 is 1, 1 MOD 0.3 is 0.1).
    pub fn modulo(&self, other: &Number) -> Result<Number, Arithmetic> {
        if other.is_zero() {
            return Ok(self.clone());
        }
        if self.is_zero() {
            return Ok(Number::ZERO);
        }
        let ua = self.exponent - self.digits.len() as i32;
        let ub = other.exponent - other.digits.len() as i32;
        let common = ua.min(ub);
        let mut a = self.digits.clone();
        a.extend(std::iter::repeat(0).take((ua - common) as usize));
        let mut b = other.digits.clone();
        b.extend(std::iter::repeat(0).take((ub - common) as usize));
        let (_, r) = div_mag(&a, &b, 0);
        let e = common + r.len() as i32;
        rounded(self.negative, r, e)
    }

    /// `**` with an integer exponent: by squaring, each product rounded as Oracle rounds it.
    /// 0 ** 0 is 1; 0 ** a negative number and a negative number ** a fraction are ORA-06502.
    /// A fractional exponent is exp(exponent * ln(self)), in `math` (SQL Language Reference 23,
    /// ch. 7, POWER: a negative base needs an integer exponent).
    pub fn pow(&self, exponent: &Number) -> Result<Number, Arithmetic> {
        let Some(e) = exponent.as_integer() else {
            // A negative base to a fraction is ORA-06502 (measured: (-1)**0.5).
            if self.negative {
                return Err(Arithmetic::Invalid);
            }
            if self.is_zero() {
                // Measured: POWER(0, 0.5) is 0, POWER(0, -0.5) is ORA-06502.
                return if exponent.is_negative() { Err(Arithmetic::Invalid) } else { Ok(Number::ZERO) };
            }
            return crate::math::power_fractional(self, exponent);
        };
        if e == 0 {
            return Ok(Number::parse("1").expect("1"));
        }
        if self.is_zero() {
            return if e > 0 { Ok(Number::ZERO) } else { Err(Arithmetic::Invalid) };
        }
        if self.negative && !exponent.negated().is_zero() {
            // A negative base is fine for an integer exponent.
        }
        let one = Number::parse("1").expect("1");
        if e == 1 {
            return Ok(self.clone());
        }
        if e == -1 {
            return one.div(self);
        }
        let mut n = self.clone();
        if e.unsigned_abs() > 1_000_000 {
            return Err(Arithmetic::Overflow);
        }
        let mut k = e.unsigned_abs();
        let mut result: Option<Number> = None;
        while k > 0 {
            if k & 1 == 1 {
                result = Some(match result {
                    None => n.clone(),
                    Some(r) => r.mul(&n)?,
                });
            }
            k >>= 1;
            if k > 0 {
                n = n.mul(&n)?;
            }
        }
        let result = result.unwrap_or_else(|| one.clone());
        if e < 0 {
            one.div(&result)
        } else {
            Ok(result)
        }
    }

    /// The number rounded to `scale` digits after the point, half away from zero, as a variable
    /// of NUMBER(p, scale) keeps it (SQL Language Reference 23, "NUMBER Data Type", 2-12:
    /// "If a value exceeds the scale, then Oracle rounds it"; measured: 1.005 in NUMBER(5,2)
    /// is 1.01, -12.5 in NUMBER(5) is -13, -0.00005 in NUMBER(5,4) is -0.0001).
    pub fn round_scale(&self, scale: i32) -> Number {
        if self.is_zero() {
            return Number::ZERO;
        }
        let (d, point) = self.decimal();
        let n = d.len() as i64;
        let last = point - 1 + scale as i64; // the index of the last digit kept
        if last >= n - 1 {
            return self.clone();
        }
        let mut kept: Vec<u8> = if last >= 0 { d[..=(last as usize)].to_vec() } else { Vec::new() };
        let round_at = last + 1;
        let up = round_at >= 0 && (round_at as usize) < d.len() && d[round_at as usize] >= 5;
        if up {
            let mut i = kept.len();
            loop {
                if i == 0 {
                    kept.insert(0, 1);
                    break;
                }
                i -= 1;
                kept[i] += 1;
                if kept[i] < 10 {
                    break;
                }
                kept[i] = 0;
            }
        }
        // `last + 1` digits would be kept; a carry may add one in front, which moves the point.
        let new_point = point + kept.len() as i64 - (last + 1);
        Number::from_decimal(self.negative, &kept, new_point).unwrap_or(Number::ZERO)
    }

    /// Whether the number, rounded to `scale`, fits NUMBER(precision, scale): its absolute
    /// value is below 10^(precision - scale).
    pub fn fits(&self, precision: u32, scale: i32) -> bool {
        let r = self.round_scale(scale);
        if r.is_zero() {
            return true;
        }
        let (_, point) = r.decimal();
        point <= precision as i64 - scale as i64
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Number) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Number) -> Ordering {
        let magnitude = |a: &Number, b: &Number| -> Ordering {
            match (a.is_zero(), b.is_zero()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                _ => a.exponent.cmp(&b.exponent).then_with(|| a.digits.cmp(&b.digits)),
            }
        };
        match (self.negative, other.negative) {
            (false, false) => magnitude(self, other),
            (true, true) => magnitude(other, self),
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.plain())
    }
}

impl std::ops::Neg for Number {
    type Output = Number;
    fn neg(mut self) -> Number {
        self.negative = !self.negative && !self.is_zero();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(t: &str) -> Number {
        Number::parse(t).unwrap_or_else(|| panic!("{t}"))
    }

    /// The digits are pairs of base 100, from the point (as Oracle keeps them, 20 at most).
    #[test]
    fn digits_of_base_100() {
        assert_eq!(n("1"), Number { negative: false, digits: vec![1], exponent: 1 });
        assert_eq!(n("100"), Number { negative: false, digits: vec![1], exponent: 2 });
        assert_eq!(n("123.45"), Number { negative: false, digits: vec![1, 23, 45], exponent: 2 });
        assert_eq!(n(".05"), Number { negative: false, digits: vec![5], exponent: 0 });
        assert_eq!(n(".5"), Number { negative: false, digits: vec![50], exponent: 0 });
        assert_eq!(n("0.000"), Number::ZERO);
        assert_eq!(n("1.5E3"), n("1500"));
        assert_eq!(n("15e-1"), n("1.5"));
        assert_eq!(n("-0"), Number::ZERO);
        // 40 digits are kept, 41 are not.
        assert!(Number::parse(".3333333333333333333333333333333333333333").is_some());
        assert!(Number::parse("1.3333333333333333333333333333333333333333").is_none());
        assert!(Number::parse("1.2.3").is_none());
        assert!(Number::parse("E5").is_none());
        assert!(Number::parse("1E").is_none());
    }

    /// As DBMS_OUTPUT.PUT_LINE of Oracle Database Free 23 writes them: .5, -.5, and 1E40 with all
    /// its digits.
    #[test]
    fn written_plain() {
        assert_eq!(n("0.5").plain(), ".5");
        assert_eq!(n("-0.5").plain(), "-.5");
        assert_eq!(n("1e40").plain(), "10000000000000000000000000000000000000000");
        assert_eq!(n("12.50").plain(), "12.5");
        assert_eq!(n("0.001").plain(), ".001");
        assert_eq!(n("0").plain(), "0");
    }

    #[test]
    fn order() {
        assert!(n("2") > n("1.99"));
        assert!(n("-2") < n("-1.99"));
        assert!(n("0") > n("-1"));
        assert!(n(".01") < n(".1"));
        assert_eq!(n("1.0").cmp(&n("1")), Ordering::Equal);
    }
}
