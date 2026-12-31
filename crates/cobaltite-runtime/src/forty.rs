//! Arithmetic in decimal floating point with 40 digits, as Micro Focus has it
//! with `ARITHMETIC"MF"`.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_traits::{Signed, Zero};

use crate::decimal::{big_power, Decimal, Form};
use crate::elementary::Elementary;
use crate::{Arithmetic, Exact, Fault};

const DIGITS: i32 = 40;

/// The digits of a numeric function result with ARITHMETIC"MF": `PIC SV9(39)ES9(4)` (HRLHLHCLANU038, pzm1742953020927).
const RESULT_DIGITS: i32 = 39;

/// What has more than 40 digits, from the first one which is not zero, is cut off.
/// How large or small numbers can be is not limited.
#[derive(Clone, Debug)]
pub struct Forty(Exact);

/// Not less than zero.
fn count(value: &BigInt) -> i32 {
    if value.is_zero() { 0 } else { value.magnitude().to_string().len() as i32 }
}

impl Forty {
    fn new(number: Exact) -> Forty {
        let (value, scale) = number.parts();
        match count(value) - DIGITS {
            extra if extra > 0 => Forty(Exact::new(value / big_power(extra as u32), scale - extra)),
            _ => Forty(number),
        }
    }

    /// A numeric function result with ARITHMETIC"MF": cut to 39 digits toward zero, keeping the scale.
    /// The pages do not tell whether the 39th digit is cut or rounded (our cut, the register truncates).
    pub fn result(self) -> Forty {
        let (value, scale) = self.0.parts();
        match count(value) - RESULT_DIGITS {
            extra if extra > 0 => Forty(Exact::new(value / big_power(extra as u32), scale - extra)),
            _ => self,
        }
    }
}

impl From<Decimal> for Forty {
    fn from(d: Decimal) -> Forty {
        Forty(d.into())
    }
}

impl Arithmetic for Forty {
    fn sum(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        self.0.sum(&other.0, form).map(Forty::new)
    }

    fn product(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        self.0.product(&other.0, form).map(Forty::new)
    }

    fn quotient(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        let ((above, a), (below, b)) = (self.0.parts(), other.0.parts());
        if below.is_zero() {
            return Err(Fault::DivisionByZero);
        }
        // So that it has 40 or 41 digits.
        let shift = (DIGITS + count(below) - count(above)).max(0);
        Ok(Forty::new(Exact::new(above * big_power(shift as u32) / below, a - b + shift)))
    }

    /// Only for integers.
    fn raised(&self, exponent: &Self, form: Form) -> Result<Self, Fault> {
        let (base, exponent) = (self.0.without_zeros(), exponent.0.without_zeros());
        let (times, scale) = exponent.parts();
        debug_assert!(scale == 0, "others are refused before");
        if base.parts().0.is_zero() {
            return if times.is_positive() { Ok(self.clone()) } else { Err(Fault::NoPower) };
        }
        let power = Forty::new(base.raised(&Exact::new(times.abs(), 0), form)?);
        if times.is_negative() { Forty::from(Decimal::new(1, 0)).quotient(&power, form) } else { Ok(power) }
    }

    fn opposite(&self) -> Self {
        Forty(self.0.opposite())
    }

    fn order(&self, other: &Self) -> Ordering {
        self.0.order(&other.0)
    }

    fn digits(&self, scale: i32, rounded: bool) -> BigInt {
        self.0.digits(scale, rounded)
    }

    fn decimal(&self) -> Option<Decimal> {
        self.0.decimal()
    }

    fn integer_part(&self, down: bool) -> Result<Self, Fault> {
        self.0.integer_part(down).map(Forty::new)
    }

    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault> {
        self.0.remainder(&other.0, down).map(Forty::new)
    }

    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault> {
        Ok(self.0.apply(function)?.map(Forty::new))
    }

    fn pi() -> Self {
        Forty::new(Exact::pi())
    }

    fn exact(&self) -> Exact {
        self.0.clone()
    }

    fn of_exact(number: Exact) -> Option<Self> {
        Some(Forty::new(number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Form = Form { integer: 0, decimals: 0 };

    fn f(text: &str) -> Forty {
        Decimal::parse(text).unwrap().into()
    }

    #[test]
    fn forty_digits() {
        let thirds = f("1").quotient(&f("3"), ANY).unwrap();
        assert_eq!(thirds.digits(42, false).to_string(), "3".repeat(40) + "00");
        // The zeros after the point do not count.
        let small = f("2").quotient(&f("3000"), ANY).unwrap();
        assert_eq!(small.digits(45, false).to_string(), "6".repeat(40) + "00");
        assert_eq!(f("-200").quotient(&f("3"), ANY).unwrap().digits(39, false).to_string(), format!("-{}0", "6".repeat(40)));
        // What is too small for the last of them is lost.
        let nines = f(&"9".repeat(38));
        assert!(nines.sum(&f("0.001"), ANY).unwrap().order(&nines).is_eq());
        let more = nines.sum(&f("0.01"), ANY).unwrap();
        assert_eq!(more.digits(2, false).to_string(), "9".repeat(38) + "01");
        let square = nines.product(&nines, ANY).unwrap();
        assert_eq!(square.digits(0, false).to_string(), "9".repeat(37) + "800" + &"0".repeat(36));
        assert!(f("0").quotient(&f("7"), ANY).unwrap().order(&f("0")).is_eq());
        assert_eq!(f("1").quotient(&f("0"), ANY).unwrap_err(), Fault::DivisionByZero);
    }

    #[test]
    fn result_cuts_to_39_digits() {
        let thirds = f("1").quotient(&f("3"), ANY).unwrap();
        assert_eq!(thirds.result().digits(42, false).to_string(), "3".repeat(39) + "000");
        assert_eq!(f("1.5").result().digits(4, false).to_string(), "15000");
        // Negative scales keep the value as Forty::new does.
        let big = Exact::new(BigInt::parse_bytes(b"9999999999999999999999999999999999999999", 10).unwrap(), -2);
        let cut = Forty::new(big).result();
        let exact = cut.exact();
        let (value, scale) = exact.parts();
        assert_eq!((value.to_string(), scale), ("9".repeat(39), -3));
    }

    #[test]
    fn powers() {
        let raised = |x: &str, y: &str| f(x).raised(&f(y), ANY);
        assert_eq!(raised("2", "200").unwrap().digits(0, false).to_string(), format!("1606938044258990275541962092341162602522{}", "0".repeat(21)));
        assert_eq!(raised("-2", "-3.0").unwrap().digits(4, false).to_string(), "-1250");
        assert_eq!((raised("0", "0").unwrap_err(), raised("0", "-1").unwrap_err()), (Fault::NoPower, Fault::NoPower));
        assert!(raised("0", "2").unwrap().order(&f("0")).is_eq() && raised("5", "0").unwrap().order(&f("1")).is_eq());
    }
}
