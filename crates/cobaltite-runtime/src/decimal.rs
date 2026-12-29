//! Decimal numbers, and arithmetic with a limited number of digits.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::Fault;

/// The digits of intermediate results, with ARITH(COMPAT).
pub const MAX_DIGITS: u32 = 30;

/// `value / 10^scale`. The scale can be negative.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Decimal {
    pub value: i128,
    pub scale: i32,
}

/// The digits which an intermediate result has, before and after the decimal
/// point. The compiler decides on it from the descriptions of the operands:
/// see "Intermediate results and arithmetic precision" in the Enterprise
/// COBOL Programming Guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Form {
    pub integer: u32,
    pub decimals: u32,
}

impl Form {
    /// With at most as many digits as `most`, which is [`MAX_DIGITS`] or that of
    /// ARITH(EXTEND). `wanted` is how many decimals the statement needs at least; others
    /// give way to digits before the point.
    fn limited(integer: u32, decimals: u32, wanted: u32, most: u32) -> Form {
        if integer + decimals <= most {
            Form { integer, decimals }
        } else if decimals <= wanted || integer + wanted > most {
            let decimals = decimals.min(wanted).min(most);
            Form { integer: most - decimals, decimals }
        } else {
            Form { integer, decimals: most - integer }
        }
    }

    pub fn of_sum(a: Form, b: Form, wanted: u32, most: u32) -> Form {
        Form::limited(a.integer.max(b.integer) + 1, a.decimals.max(b.decimals), wanted, most)
    }

    pub fn of_product(a: Form, b: Form, wanted: u32, most: u32) -> Form {
        Form::limited(a.integer + b.integer, a.decimals + b.decimals, wanted, most)
    }

    pub fn of_quotient(a: Form, b: Form, wanted: u32, most: u32) -> Form {
        Form::limited(a.integer + b.decimals, a.decimals.saturating_sub(b.decimals).max(wanted), wanted, most)
    }
}

pub(crate) fn power(n: u32) -> i128 {
    10i128.pow(n)
}

pub(crate) fn big_power(n: u32) -> BigInt {
    BigInt::from(10).pow(n)
}

/// `value * 10^by`, without the digits which are then after the point.
fn shifted(value: BigInt, by: i32) -> BigInt {
    if by >= 0 { value * big_power(by as u32) } else { value / big_power(by.unsigned_abs()) }
}

impl Decimal {
    pub const ZERO: Decimal = Decimal { value: 0, scale: 0 };

    pub fn new(value: i128, scale: i32) -> Decimal {
        Decimal { value, scale }
    }

    /// `-12.50`, with digits and at most one point.
    pub fn parse(text: &str) -> Option<Decimal> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (before, after) = digits.split_once('.').unwrap_or((digits, ""));
        let all = format!("{before}{after}");
        if all.is_empty() || all.len() > 38 || !all.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let value: i128 = all.parse().ok()?;
        Some(Decimal { value: if negative { -value } else { value }, scale: after.len() as i32 })
    }

    pub fn is_negative(self) -> bool {
        self.value < 0
    }

    pub fn is_zero(self) -> bool {
        self.value == 0
    }

    /// The integer it is, if it is one.
    pub fn to_integer(self) -> Option<i128> {
        let exact = shifted(self.value.into(), -self.scale);
        let back = Decimal { value: exact.to_i128()?, scale: 0 };
        (back.compare(self) == Ordering::Equal).then_some(back.value)
    }

    pub fn negated(self) -> Decimal {
        Decimal { value: -self.value, scale: self.scale }
    }

    pub fn compare(self, other: Decimal) -> Ordering {
        if self.scale == other.scale {
            return self.value.cmp(&other.value);
        }
        let scale = self.scale.max(other.scale);
        self.at(scale).cmp(&other.at(scale))
    }

    /// The value with this scale, which must not be less than its own for it
    /// to be exact.
    fn at(self, scale: i32) -> BigInt {
        shifted(self.value.into(), scale - self.scale)
    }

    pub fn plus(self, other: Decimal, form: Form) -> Result<Decimal, Fault> {
        let scale = self.scale.max(other.scale);
        let factor = |d: Decimal| u32::try_from(scale - d.scale).ok().and_then(|n| 10i128.checked_pow(n));
        let quick = || {
            let a = self.value.checked_mul(factor(self)?)?;
            a.checked_add(other.value.checked_mul(factor(other)?)?)
        };
        match quick() {
            Some(value) => fitted(value, scale, form),
            None => carried(self.at(scale) + other.at(scale), scale, form),
        }
    }

    pub fn times(self, other: Decimal, form: Form) -> Result<Decimal, Fault> {
        let scale = self.scale + other.scale;
        match self.value.checked_mul(other.value) {
            Some(value) => fitted(value, scale, form),
            None => carried(BigInt::from(self.value) * other.value, scale, form),
        }
    }

    pub fn divided_by(self, other: Decimal, form: Form) -> Result<Decimal, Fault> {
        if other.value == 0 {
            return Err(Fault::DivisionByZero);
        }
        let shift = form.decimals as i32 + other.scale - self.scale;
        let (mut a, mut b) = (BigInt::from(self.value), BigInt::from(other.value));
        if shift >= 0 {
            a *= big_power(shift as u32);
        } else {
            b *= big_power(shift.unsigned_abs());
        }
        carried(a / b, form.decimals as i32, form)
    }

    /// With this scale, without further digits or rounded: half away from
    /// zero. `None` if it has more digits than can ever be stored.
    pub fn rescaled(self, scale: i32, rounded: bool) -> BigInt {
        rescaled(&self.value.into(), self.scale, scale, rounded)
    }
}

pub(crate) fn rescaled(value: &BigInt, from: i32, to: i32, rounded: bool) -> BigInt {
    if to >= from {
        return value * big_power((to - from) as u32);
    }
    let unit = big_power((from - to) as u32);
    if rounded {
        let half = &unit / 2u8 * value.signum();
        (value + half) / unit
    } else {
        value / unit
    }
}

fn fitted(value: i128, scale: i32, form: Form) -> Result<Decimal, Fault> {
    let drop = scale - form.decimals as i32;
    if drop <= 0 && value.unsigned_abs() < power(MAX_DIGITS) as u128 {
        let digits = (form.integer as i32 + scale).clamp(0, 38) as u32;
        if digits == 38 || value.unsigned_abs() < power(digits) as u128 {
            return Ok(Decimal { value, scale });
        }
    }
    carried(value.into(), scale, form)
}

/// The digits of a result which an intermediate result with this form carries. Where the compiler left it fewer digits
/// than the operands can give, as there are no more than 30, or 31 with ARITH(EXTEND), the first ones are cut off, which
/// is told, "and the program continues running" (Enterprise COBOL 6.5 Programming Guide, Appendix A, pp. 837-840: "30-d
/// integer and d decimal places are carried"). It is no size error, which "applies only to final results, not to any
/// intermediate results" (Language Reference, SIZE ERROR phrases). A form with room for more has all digits which the
/// PICTUREs allow: only a binary item whose bytes hold more can exceed it.
fn carried(value: BigInt, scale: i32, form: Form) -> Result<Decimal, Fault> {
    let most = form.integer + form.decimals;
    if most < MAX_DIGITS || !CUTS.get() {
        return limited(value, scale, form);
    }
    let (value, scale) = match scale - form.decimals as i32 {
        drop if drop > 0 => (shifted(value, -drop), form.decimals as i32),
        _ => (value, scale),
    };
    let unit = big_power((form.integer as i32 + scale).max(0) as u32);
    let value = if value.abs() < unit {
        value
    } else {
        warn_cut(most);
        value % unit
    };
    value.to_i128().map(|value| Decimal { value, scale }).ok_or(Fault::TooLarge)
}

thread_local! {
    static CUTS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static WARNED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// At the start of a run: whether an intermediate result with too many digits loses the first ones, see `Rules::cuts_digits`,
/// or is a size error. The warning is told again.
pub fn set_cuts_digits(cuts: bool) {
    CUTS.set(cuts);
    WARNED.set(false);
}

/// Tells once in a run that an intermediate result lost its first digits.
fn warn_cut(most: u32) {
    if !WARNED.replace(true) {
        eprintln!("warning: an intermediate result has more than {most} digits: its first digits are cut off (\"Intermediate results and arithmetic precision\" in the Enterprise COBOL Programming Guide)");
    }
}

pub(crate) fn limited(value: BigInt, scale: i32, form: Form) -> Result<Decimal, Fault> {
    let (value, scale) = match scale - form.decimals as i32 {
        drop if drop > 0 => (shifted(value, -drop), form.decimals as i32),
        _ => (value, scale),
    };
    let digits = form.integer as i32 + scale;
    if value.is_zero() {
        return Ok(Decimal { value: 0, scale });
    }
    if digits <= 0 || value.abs() >= big_power(digits as u32) {
        return Err(Fault::TooLarge);
    }
    value.to_i128().map(|value| Decimal { value, scale }).ok_or(Fault::TooLarge)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Decimal {
        Decimal::parse(text).unwrap()
    }

    fn same(a: Decimal, b: &str) {
        assert_eq!(a.compare(d(b)), Ordering::Equal, "{a:?} is not {b}");
    }

    const WIDE: Form = Form { integer: 15, decimals: 15 };

    #[test]
    fn arithmetic() {
        same(d("1.5").plus(d("-0.25"), WIDE).unwrap(), "1.25");
        same(d("1.5").times(d("-0.25"), WIDE).unwrap(), "-0.375");
        same(d("-10").divided_by(d("4"), Form { integer: 2, decimals: 0 }).unwrap(), "-2");
        same(d("1").divided_by(d("0.003"), Form { integer: 5, decimals: 2 }).unwrap(), "333.33");
        same(Decimal::new(12, -2).plus(d("0.5"), WIDE).unwrap(), "1200.5");
        assert_eq!(d("1").divided_by(d("0.00"), WIDE).unwrap_err(), Fault::DivisionByZero);
    }

    #[test]
    fn more_digits_than_fit() {
        let nines = d("999999999999999999999999999999");
        let form = Form { integer: 30, decimals: 0 };
        // The last 30 digits are carried (Enterprise COBOL 6.5 Programming Guide, pp. 837-840).
        same(nines.plus(d("2"), form).unwrap(), "1");
        same(nines.times(nines, form).unwrap(), "1");
        same(nines.negated().plus(d("-2"), form).unwrap(), "-1");
        same(nines.times(d("1.5"), Form { integer: 29, decimals: 1 }).unwrap(), "99999999999999999999999999998.5");
        // One with room for fewer has all digits of the PICTUREs, which only filled binary items exceed.
        assert_eq!(d("99").times(d("99"), Form { integer: 3, decimals: 0 }).unwrap_err(), Fault::TooLarge);
        // The product has 60 digits, of which those after the point go.
        let small = d("0.000000000000000000000000000001");
        same(nines.times(small, form).unwrap(), "0");
        same(nines.times(small, Form { integer: 1, decimals: 29 }).unwrap(), "0.99999999999999999999999999999");
    }

    #[test]
    fn rounding() {
        for (text, cut, rounded) in [("1.25", 12, 13), ("-1.25", -12, -13), ("1.24", 12, 12), ("-0.05", 0, -1)] {
            assert_eq!(d(text).rescaled(1, false), cut.into(), "{text}");
            assert_eq!(d(text).rescaled(1, true), rounded.into(), "{text}");
        }
        assert_eq!(d("1250").rescaled(-2, true), 13.into());
    }

    #[test]
    fn forms() {
        let f = |integer, decimals| Form { integer, decimals };
        assert_eq!(Form::of_sum(f(3, 2), f(5, 0), 0, 30), f(6, 2));
        assert_eq!(Form::of_product(f(18, 0), f(18, 0), 0, 30), f(30, 0));
        assert_eq!(Form::of_product(f(10, 9), f(10, 9), 2, 30), f(20, 10));
        assert_eq!(Form::of_product(f(10, 9), f(10, 9), 2, 31), f(20, 11));
        assert_eq!(Form::of_product(f(15, 9), f(15, 9), 2, 30), f(28, 2));
        assert_eq!(Form::of_quotient(f(2, 0), f(1, 0), 0, 30), f(2, 0));
        assert_eq!(Form::of_quotient(f(2, 4), f(1, 1), 2, 30), f(3, 3));
    }
}
