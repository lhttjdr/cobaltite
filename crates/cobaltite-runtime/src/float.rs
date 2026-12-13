//! Floating-point arithmetic, for expressions which IBM computes with it.

use std::cmp::Ordering;

use num_bigint::BigInt;

use crate::decimal::{Decimal, Form};
use crate::{Arithmetic, Elementary, Exact, Fault};

/// A long floating-point number. Those of the mainframe are hexadecimal, and
/// have up to 3 bits more or less, so the last digits can differ.
#[derive(Clone, Copy, Debug)]
pub struct Float(f64);

/// What a fixed-point number gets of one: see "Conversions and precision" in
/// the Enterprise COBOL Programming Guide.
const DIGITS: usize = 18;

impl Float {
    fn checked(value: f64) -> Result<Float, Fault> {
        if value.is_finite() { Ok(Float(value)) } else { Err(Fault::TooLarge) }
    }

    fn to_decimal(self) -> Decimal {
        let text = format!("{:.*e}", DIGITS - 1, self.0);
        let (digits, exponent) = text.split_once('e').expect("has an exponent");
        let value = digits.replace('.', "").parse().expect("has digits only");
        let exponent: i32 = exponent.parse().expect("is a small number");
        let (mut value, mut scale): (i128, i32) = (value, DIGITS as i32 - 1 - exponent);
        while value != 0 && value % 10 == 0 {
            value /= 10;
            scale -= 1;
        }
        Decimal::new(value, if value == 0 { 0 } else { scale })
    }
}

impl From<Decimal> for Float {
    fn from(d: Decimal) -> Float {
        // This way it is the nearest one.
        Float(format!("{}e{}", d.value, -(d.scale as i64)).parse().expect("is a number"))
    }
}

impl Arithmetic for Float {
    fn sum(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        Float::checked(self.0 + other.0)
    }

    fn product(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        Float::checked(self.0 * other.0)
    }

    fn quotient(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        if other.0 == 0.0 { Err(Fault::DivisionByZero) } else { Float::checked(self.0 / other.0) }
    }

    fn opposite(&self) -> Self {
        Float(-self.0)
    }

    fn order(&self, other: &Self) -> Ordering {
        self.0.partial_cmp(&other.0).expect("are numbers")
    }

    /// Always rounded, also without ROUNDED.
    fn digits(&self, scale: i32, _: bool) -> BigInt {
        self.to_decimal().rescaled(scale, true)
    }

    fn decimal(&self) -> Option<Decimal> {
        Some(self.to_decimal())
    }

    fn exact(&self) -> Exact {
        self.to_decimal().into()
    }

    fn of_exact(number: Exact) -> Option<Self> {
        number.decimal().map(Float::from)
    }

    fn integer_part(&self, down: bool) -> Result<Self, Fault> {
        Ok(Float(if down { self.0.floor() } else { self.0.trunc() }))
    }

    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault> {
        if other.0 == 0.0 {
            return Err(Fault::DivisionByZero);
        }
        let rest = self.0 % other.0;
        Ok(Float(if down && rest != 0.0 && (rest < 0.0) != (other.0 < 0.0) { rest + other.0 } else { rest }))
    }

    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault> {
        let x = self.0;
        let y = match function {
            Elementary::Logarithm | Elementary::DecimalLogarithm if x <= 0.0 => return Ok(None),
            Elementary::SquareRoot => x.sqrt(),
            Elementary::Exponential => x.exp(),
            // Exact for integers.
            Elementary::PowerOfTen if x.fract() == 0.0 && x.abs() < 1000.0 => {
                format!("1e{x}").parse().expect("is a number")
            }
            Elementary::PowerOfTen => 10f64.powf(x),
            Elementary::Logarithm => x.ln(),
            Elementary::DecimalLogarithm => x.log10(),
            Elementary::Sine => x.sin(),
            Elementary::Cosine => x.cos(),
            Elementary::Tangent => x.tan(),
            Elementary::ArcSine => x.asin(),
            Elementary::ArcCosine => x.acos(),
            Elementary::ArcTangent => x.atan(),
        };
        if y.is_nan() { Ok(None) } else { Float::checked(y).map(Some) }
    }

    fn pi() -> Self {
        Float(std::f64::consts::PI)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Form = Form { integer: 0, decimals: 0 };

    fn f(text: &str) -> Float {
        Decimal::parse(text).unwrap().into()
    }

    #[test]
    fn conversions() {
        let third = f("1").quotient(&f("3"), ANY).unwrap();
        assert_eq!(third.decimal().unwrap().value, 333333333333333315);
        assert_eq!((third.digits(2, false), f("2.5").digits(0, false)), (33.into(), 3.into()));
        assert_eq!(f("-1200").decimal().map(|d| (d.value, d.scale)), Some((-12, -2)));
        assert_eq!(f("0").digits(2, false), 0.into());
        // It is the same after 18 digits.
        for x in [0.1, 2f64.sqrt(), 1e40 / 3.0, -7e-30] {
            assert_eq!(Float::from(Float(x).to_decimal()).0, x);
        }
    }

    #[test]
    fn results_which_are_none() {
        assert!(f("-1").apply(Elementary::SquareRoot).unwrap().is_none());
        assert!(f("0").apply(Elementary::Logarithm).unwrap().is_none());
        assert_eq!(f("1000").apply(Elementary::Exponential).unwrap_err(), Fault::TooLarge);
        assert_eq!(f("1").quotient(&f("0"), ANY).unwrap_err(), Fault::DivisionByZero);
    }
}
