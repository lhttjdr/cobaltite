//! Arithmetic without a limit to the number of digits, as GnuCOBOL has it.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};

use crate::decimal::{big_power, Decimal, Form};
use crate::Fault;

/// What the two ways to compute have in common: [`Decimal`] keeps to the
/// digits of a [`Form`], and [`Exact`] does not.
pub trait Arithmetic: Clone + From<Decimal> {
    fn sum(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    fn product(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    fn quotient(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    fn opposite(&self) -> Self;
    fn order(&self, other: &Self) -> Ordering;
    /// See [`Decimal::rescaled`].
    fn digits(&self, scale: i32, rounded: bool) -> BigInt;
    /// `None` if it has too many digits.
    fn decimal(&self) -> Option<Decimal>;
    fn exact(&self) -> Exact;
    /// `None` if it has too many digits.
    fn of_exact(number: Exact) -> Option<Self>;
}

impl Arithmetic for Decimal {
    fn sum(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        self.plus(*other, form)
    }

    fn product(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        self.times(*other, form)
    }

    fn quotient(&self, other: &Self, form: Form) -> Result<Self, Fault> {
        self.divided_by(*other, form)
    }

    fn opposite(&self) -> Self {
        self.negated()
    }

    fn order(&self, other: &Self) -> Ordering {
        self.compare(*other)
    }

    fn digits(&self, scale: i32, rounded: bool) -> BigInt {
        self.rescaled(scale, rounded)
    }

    fn decimal(&self) -> Option<Decimal> {
        Some(*self)
    }

    fn exact(&self) -> Exact {
        (*self).into()
    }

    fn of_exact(number: Exact) -> Option<Self> {
        number.decimal()
    }
}

/// `value / 10^scale`, with any number of digits.
#[derive(Clone, Debug)]
pub struct Exact {
    value: BigInt,
    scale: i32,
}

/// The decimals of a quotient of numbers with as many decimals each. It has
/// more if the dividend has more than the divisor.
const QUOTIENT_DECIMALS: i32 = 38;

impl Exact {
    pub fn new(value: BigInt, scale: i32) -> Exact {
        Exact { value, scale }
    }

    /// What it is made of: `value / 10^scale`
    pub(crate) fn parts(&self) -> (&BigInt, i32) {
        (&self.value, self.scale)
    }

    /// With this scale, which must not be less than its own.
    fn at(&self, scale: i32) -> BigInt {
        &self.value * big_power((scale - self.scale) as u32)
    }
}

impl From<Decimal> for Exact {
    fn from(d: Decimal) -> Exact {
        Exact { value: d.value.into(), scale: d.scale }
    }
}

impl Arithmetic for Exact {
    fn sum(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        let scale = self.scale.max(other.scale);
        Ok(Exact { value: self.at(scale) + other.at(scale), scale })
    }

    fn product(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        Ok(Exact { value: &self.value * &other.value, scale: self.scale + other.scale })
    }

    fn quotient(&self, other: &Self, _: Form) -> Result<Self, Fault> {
        if other.value.is_zero() {
            return Err(Fault::DivisionByZero);
        }
        let scale = QUOTIENT_DECIMALS + (self.scale - other.scale).max(0);
        // Not negative.
        let shift = scale + other.scale - self.scale;
        Ok(Exact { value: &self.value * big_power(shift as u32) / &other.value, scale })
    }

    fn opposite(&self) -> Self {
        Exact { value: -&self.value, scale: self.scale }
    }

    fn order(&self, other: &Self) -> Ordering {
        let scale = self.scale.max(other.scale);
        self.at(scale).cmp(&other.at(scale))
    }

    fn digits(&self, scale: i32, rounded: bool) -> BigInt {
        crate::decimal::rescaled(&self.value, self.scale, scale, rounded)
    }

    fn decimal(&self) -> Option<Decimal> {
        let (mut value, mut scale) = (self.value.clone(), self.scale);
        // Zeros at the end do not matter.
        while scale > 0 && value.to_i128().is_none() && (&value % 10u8).is_zero() {
            value /= 10u8;
            scale -= 1;
        }
        Some(Decimal::new(value.to_i128()?, scale))
    }

    fn exact(&self) -> Exact {
        self.clone()
    }

    fn of_exact(number: Exact) -> Option<Self> {
        Some(number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Form = Form { integer: 0, decimals: 0 };

    fn e(text: &str) -> Exact {
        Decimal::parse(text).unwrap().into()
    }

    #[test]
    fn quotients() {
        let thirds = e("1").quotient(&e("3"), ANY).unwrap();
        assert_eq!(thirds.digits(38, false).to_string(), "3".repeat(38));
        assert!(thirds.digits(39, false).to_string().ends_with("30"));
        let more = e("1.5000").quotient(&e("0.7"), ANY).unwrap();
        assert_eq!(more.scale, 41);
        assert_eq!(e("1").quotient(&e("0.007"), ANY).unwrap().scale, 38);
        assert_eq!(e("1").quotient(&e("0.0"), ANY).unwrap_err(), Fault::DivisionByZero);
    }

    #[test]
    fn many_digits() {
        let nines = e("99999999999999999999999999999999999999");
        let square = nines.product(&nines, ANY).unwrap();
        assert!(square.decimal().is_none());
        let back = square.quotient(&nines, ANY).unwrap();
        assert!(back.order(&nines).is_eq());
        assert_eq!(back.decimal().unwrap().to_integer(), Some(10i128.pow(38) - 1));
    }

    #[test]
    fn negative_scales() {
        let a: Exact = Decimal::new(-12, -2).into();
        assert_eq!(a.sum(&e("0.5"), ANY).unwrap().digits(1, false).to_string(), "-11995");
        assert_eq!(a.quotient(&e("7"), ANY).unwrap().digits(2, true).to_string(), "-17143");
    }
}
