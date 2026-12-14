//! The floating-point numbers of the mainframe, and the arithmetic for
//! expressions which IBM computes with them.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::decimal::{big_power, rescaled, Decimal, Form};
use crate::floating::of_power;
use crate::{elementary, Arithmetic, Elementary, Exact, Fault};

/// A long floating-point number: `fraction / 16^14 * 16^exponent`.
///
/// Results are the nearest number there is. The Language Reference says that
/// they are always rounded, but not how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Float {
    /// With 14 hexadecimal digits, of which the first one is not zero.
    fraction: i64,
    /// From -64 to 63; -64 for zero.
    exponent: i32,
}

/// The hexadecimal digits of a long one, and of a short one.
pub(crate) const LONG: u32 = 14;
pub(crate) const SHORT: u32 = 6;

/// What a fixed-point number gets of one: see "Conversions and precision" in
/// the Enterprise COBOL Programming Guide.
const DIGITS: usize = 18;

impl Float {
    const ZERO: Float = Float { fraction: 0, exponent: -64 };

    /// The nearest one with this many hexadecimal digits. What is too small
    /// is zero.
    pub(crate) fn nearest(number: &Exact, digits: u32) -> Result<Float, Fault> {
        let (value, scale) = number.parts();
        let ten = big_power(scale.unsigned_abs());
        if scale < 0 { Float::ratio(&(value * ten), &1.into(), digits) } else { Float::ratio(value, &ten, digits) }
    }

    /// The same for `above / below`, which is positive below.
    fn ratio(above: &BigInt, below: &BigInt, digits: u32) -> Result<Float, Fault> {
        if above.is_zero() {
            return Ok(Float::ZERO);
        }
        // `above / below * 16^n`, as a fraction again.
        let moved = |n: i64| match n {
            0.. => (above.abs() << (4 * n), below.clone()),
            _ => (above.abs(), below << (-4 * n)),
        };
        // It is less than 2 to this, and a quarter of that at least.
        let bits = above.bits() as i64 - below.bits() as i64 + 1;
        let mut exponent = (bits - 2).div_euclid(4) + 1;
        let (a, b) = moved(-exponent);
        exponent += (a >= b) as i64;
        let (a, b) = moved(digits as i64 - exponent);
        let mut fraction = ((a * 2u8 + &b) / (b * 2u8)).to_i64().expect("has 14 digits");
        if fraction >> (4 * digits) != 0 {
            fraction >>= 4;
            exponent += 1;
        }
        fraction <<= 4 * (LONG - digits);
        match exponent {
            ..-64 => Ok(Float::ZERO),
            64.. => Err(Fault::OutOfRange),
            _ => Ok(Float { fraction: if above.is_negative() { -fraction } else { fraction }, exponent: exponent as i32 }),
        }
    }

    /// The sign, the exponent and the fraction, where the first byte has
    /// the first two.
    pub(crate) fn to_bytes(self) -> [u8; 8] {
        let mut bytes = self.fraction.unsigned_abs().to_be_bytes();
        bytes[0] = (self.exponent + 64) as u8 | if self.fraction < 0 { 0x80 } else { 0 };
        bytes
    }

    /// The first digits of those in memory can be zero.
    pub(crate) fn exact_of_bytes(bytes: &[u8]) -> Exact {
        let fraction = bytes[1..].iter().fold(0, |n, b| n << 8 | *b as i64);
        let digits = 2 * (bytes.len() as i32 - 1);
        let power = 4 * ((bytes[0] & 0x7F) as i32 - 64 - digits);
        of_power(if bytes[0] & 0x80 != 0 { -fraction } else { fraction }, power)
    }

    fn to_decimal(self) -> Decimal {
        significant(&self.exact(), DIGITS)
    }
}

/// With this many digits at most, rounded, and no zeros at the end.
pub(crate) fn significant(number: &Exact, digits: usize) -> Decimal {
    let (value, scale) = number.parts();
    let more = value.magnitude().to_string().len().saturating_sub(digits) as i32;
    let mut scale = scale - more;
    let mut value = rescaled(value, more, 0, true).to_i128().expect("has few digits");
    while value != 0 && value % 10 == 0 {
        value /= 10;
        scale -= 1;
    }
    Decimal::new(value, if value == 0 { 0 } else { scale })
}

impl From<Decimal> for Float {
    /// Items and literals are never larger than one of these can be.
    fn from(d: Decimal) -> Float {
        Float::nearest(&d.into(), LONG).expect("is not too large")
    }
}

impl Arithmetic for Float {
    fn sum(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        Float::nearest(&self.exact().sum(&other.exact(), form)?, LONG)
    }

    fn product(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        Float::nearest(&self.exact().product(&other.exact(), form)?, LONG)
    }

    fn quotient(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        if other.fraction == 0 {
            return Err(Fault::DivisionByZero);
        }
        let sign = other.fraction.signum();
        let ratio = Float::ratio(&(self.fraction * sign).into(), &(other.fraction * sign).into(), LONG)?;
        match ratio.exponent + self.exponent - other.exponent {
            _ if ratio.fraction == 0 => Ok(ratio),
            ..-64 => Ok(Float::ZERO),
            64.. => Err(Fault::OutOfRange),
            exponent => Ok(Float { exponent, ..ratio }),
        }
    }

    /// As the functions: the nearest one to the exact result.
    fn raised(&self, exponent: &Self, _: Form) -> Result<Self, Fault> {
        let (base, power) = (self.exact(), exponent.exact().without_zeros());
        if self.fraction == 0 {
            return if exponent.fraction < 0 { Err(Fault::DivisionByZero) } else { Ok(Float::ZERO) };
        }
        let (is_negative, is_integer) = (self.fraction < 0, power.parts().1 == 0);
        if is_negative && !is_integer {
            return Err(Fault::NoPower);
        }
        let result = elementary::raise((&base.parts().0.abs(), base.parts().1), power.parts()).ok_or(Fault::OutOfRange)?;
        let result = Float::nearest(&Exact::new(result.0, result.1), LONG)?;
        let is_odd = !(power.parts().0 % 2u8).is_zero();
        Ok(if is_negative && is_odd { result.opposite() } else { result })
    }

    fn opposite(&self) -> Self {
        Float { fraction: -self.fraction, ..*self }
    }

    fn order(&self, other: &Self) -> Ordering {
        self.exact().order(&other.exact())
    }

    /// Always rounded, also without ROUNDED.
    fn digits(&self, scale: i32, _: bool) -> BigInt {
        self.to_decimal().rescaled(scale, true)
    }

    fn decimal(&self) -> Option<Decimal> {
        Some(self.to_decimal())
    }

    fn exact(&self) -> Exact {
        of_power(self.fraction, 4 * (self.exponent - LONG as i32))
    }

    fn of_exact(number: Exact) -> Option<Self> {
        Float::nearest(&number, LONG).ok()
    }

    fn integer_part(&self, down: bool) -> Result<Self, Fault> {
        Float::nearest(&self.exact().integer_part(down)?, LONG)
    }

    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault> {
        Float::nearest(&self.exact().remainder(&other.exact(), down)?, LONG)
    }

    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault> {
        let exact = self.exact();
        let (value, scale) = exact.parts();
        match elementary::apply(function, value, scale) {
            Some((value, scale)) => Float::nearest(&Exact::new(value, scale), LONG).map(Some),
            // These have a result for all numbers.
            None if matches!(function, Elementary::Exponential | Elementary::PowerOfTen) => Err(Fault::OutOfRange),
            None => Ok(None),
        }
    }

    fn pi() -> Self {
        let (value, scale) = elementary::pi_digits();
        Float::nearest(&Exact::new(value, scale), LONG).expect("is a small number")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Form = Form { integer: 0, decimals: 0 };

    fn f(text: &str) -> Float {
        Decimal::parse(text).unwrap().into()
    }

    fn hex(f: Float) -> String {
        f.to_bytes().iter().map(|b| format!("{b:02X}")).collect()
    }

    #[test]
    fn bytes() {
        let all = [
            ("1", "4110000000000000"),
            ("-1", "C110000000000000"),
            ("0", "0000000000000000"),
            ("0.5", "4080000000000000"),
            ("16", "4210000000000000"),
            ("15.99999999999999999999", "4210000000000000"),
            ("0.1", "401999999999999A"),
            ("-118.625", "C276A00000000000"),
            ("0.0625", "4010000000000000"),
            ("0.0624", "3FFF972474538EF3"),
        ];
        for (text, expected) in all {
            assert_eq!(hex(f(text)), expected, "{text}");
            assert!(Float::exact_of_bytes(&f(text).to_bytes()).order(&f(text).exact()).is_eq(), "{text}");
        }
        assert_eq!(hex(Float::pi()), "413243F6A8885A31");
        // With zeros at the start.
        let one = Float::exact_of_bytes(&[0x43, 0, 0x10, 0]);
        assert!(one.order(&f("1").exact()).is_eq());
    }

    #[test]
    fn limits() {
        let power = |n: i32| Float::nearest(&Exact::new(1.into(), -n), LONG);
        assert_eq!(power(76).unwrap_err(), Fault::OutOfRange);
        assert!(power(75).is_ok());
        assert_eq!(power(-80).unwrap(), Float::ZERO);
        assert_ne!(power(-78).unwrap(), Float::ZERO);
        let (large, small) = (power(75).unwrap(), power(-70).unwrap());
        assert_eq!(large.product(&large, ANY).unwrap_err(), Fault::OutOfRange);
        assert_eq!(large.quotient(&small, ANY).unwrap_err(), Fault::OutOfRange);
        assert_eq!(small.quotient(&large, ANY).unwrap(), Float::ZERO);
    }

    #[test]
    fn conversions() {
        let third = f("1").quotient(&f("3"), ANY).unwrap();
        assert_eq!(hex(third), "4055555555555555");
        assert_eq!(hex(f("-2").quotient(&f("-3"), ANY).unwrap()), "40AAAAAAAAAAAAAB");
        assert_eq!(third.decimal().unwrap().value, 333333333333333329);
        assert_eq!((third.digits(2, false), f("2.5").digits(0, false)), (33.into(), 3.into()));
        assert_eq!(f("-1200").decimal().map(|d| (d.value, d.scale)), Some((-12, -2)));
        assert_eq!(f("0").digits(2, false), 0.into());
        // It is the same after 18 digits.
        for x in [f("0.1"), third, Float::pi(), f("-0.00000000000000000000000000007")] {
            assert_eq!(Float::from(x.to_decimal()), x);
        }
    }

    #[test]
    fn functions() {
        assert_eq!(hex(f("2").apply(Elementary::SquareRoot).unwrap().unwrap()), "4116A09E667F3BCD");
        assert_eq!(f("-3").apply(Elementary::PowerOfTen).unwrap(), Some(f("0.001")));
        assert_eq!(f("-7").remainder(&f("5"), true).unwrap(), f("3"));
        assert_eq!(f("-7").remainder(&f("5"), false).unwrap(), f("-2"));
        assert_eq!(f("-7.5").integer_part(true).unwrap(), f("-8"));
    }

    #[test]
    fn results_which_are_none() {
        assert!(f("-1").apply(Elementary::SquareRoot).unwrap().is_none());
        assert!(f("0").apply(Elementary::Logarithm).unwrap().is_none());
        assert_eq!(f("1000").apply(Elementary::Exponential).unwrap_err(), Fault::OutOfRange);
        assert_eq!(f("1").quotient(&f("0"), ANY).unwrap_err(), Fault::DivisionByZero);
    }
}
