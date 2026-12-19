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
    fn decimal(&self) -> (Vec<u8>, i64) {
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
