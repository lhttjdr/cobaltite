//! Arithmetic without a limit to the number of digits, as GnuCOBOL has it.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::decimal::{big_power, limited, Decimal, Form};
use crate::elementary::{self, Elementary};
use crate::{functions, Fault, Float};

/// What the two ways to compute have in common: [`Decimal`] keeps to the
/// digits of a [`Form`], and [`Exact`] does not.
pub trait Arithmetic: Clone + From<Decimal> {
    fn sum(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    fn product(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    fn quotient(&self, other: &Self, form: Form) -> Result<Self, Fault>;
    /// To the power of another one. A negative number has none if that is not
    /// an integer. Zero to the power of zero is for who calls this.
    fn raised(&self, exponent: &Self, form: Form) -> Result<Self, Fault>;
    fn opposite(&self) -> Self;
    fn order(&self, other: &Self) -> Ordering;
    /// See [`Decimal::rescaled`].
    fn digits(&self, scale: i32, rounded: bool) -> BigInt;
    /// `None` if it has too many digits.
    fn decimal(&self) -> Option<Decimal>;
    /// Cut off, or rounded down.
    fn integer_part(&self, down: bool) -> Result<Self, Fault>;
    /// What is left of a division with an integer quotient, which is rounded
    /// down or cut off.
    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault>;
    /// `None` if the function has no result for it.
    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault>;
    fn pi() -> Self;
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

    /// Of integers. With decimals IBM computes it as a [`Float`].
    fn raised(&self, exponent: &Self, form: Form) -> Result<Self, Fault> {
        if exponent.is_zero() {
            return Ok(Decimal::new(1, 0));
        }
        let Some(n) = exponent.to_integer() else { unreachable!("is computed in floating point") };
        // More digits than nine are cut off there.
        if n.abs() > 999_999_999 {
            return Err(Fault::LargePower);
        }
        let large = self.scale < 0 || BigInt::from(self.value).abs() >= big_power(self.scale as u32) * 2;
        let power = match self.value {
            0 if n < 0 => return Err(Fault::DivisionByZero),
            0 => return Ok(Decimal::ZERO),
            // There are no more than 30 digits before the point, or after it.
            _ if n.abs() >= 100 && large => return Err(Fault::TooLarge),
            _ => {
                let all = self.exact().raised(&Exact::new(n.abs().into(), 0), form)?;
                limited(all.value, all.scale, form)?
            }
        };
        if n < 0 { Decimal::new(1, 0).divided_by(power, form) } else { Ok(power) }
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

    fn integer_part(&self, down: bool) -> Result<Self, Fault> {
        functions::integer_part(*self, down)
    }

    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault> {
        functions::remainder(*self, *other, down)
    }

    /// By way of a [`Float`], as IBM does it.
    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault> {
        Ok(Float::from(*self).apply(function)?.and_then(|f| f.decimal()))
    }

    fn pi() -> Self {
        Float::pi().decimal().expect("has few digits")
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

/// How long a power can be.
const MOST_BITS: u64 = 4_000_000;

impl Exact {
    pub fn new(value: BigInt, scale: i32) -> Exact {
        Exact { value, scale }
    }

    /// What it is made of: `value / 10^scale`
    pub(crate) fn parts(&self) -> (&BigInt, i32) {
        (&self.value, self.scale)
    }

    /// The same number with the smallest scale which is not negative.
    pub(crate) fn without_zeros(&self) -> Exact {
        let (mut value, mut scale) = (self.value.clone(), self.scale);
        if scale < 0 {
            return Exact { value: self.at(0), scale: 0 };
        }
        while scale > 0 && (&value % 10u8).is_zero() {
            value /= 10u8;
            scale -= 1;
        }
        Exact { value, scale }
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
        let (above, below) = (&self.value * big_power(shift as u32), &other.value);
        Ok(Exact { value: above / below, scale })
    }

    /// For an integer exponent with all digits, and then perhaps a quotient of
    /// it. Others have as many digits as a function.
    fn raised(&self, exponent: &Self, form: Form) -> Result<Self, Fault> {
        let (base, exponent) = (self.without_zeros(), exponent.without_zeros());
        // This is also what GnuCOBOL has for negative exponents.
        if base.value.is_zero() {
            return Ok(base);
        }
        if exponent.scale > 0 {
            if base.value.is_negative() {
                return Err(Fault::NoPower);
            }
            let power = elementary::raise(base.parts(), exponent.parts());
            return power.map(|(value, scale)| Exact { value, scale }).ok_or(Fault::LargePower);
        }
        let times = exponent.value.magnitude();
        let power = if base.scale == 0 && base.value.magnitude() == &1u8.into() {
            let is_even = (times % 2u8).is_zero();
            Exact { value: if is_even { base.value.abs() } else { base.value }, scale: 0 }
        } else {
            // Others would take much time and memory.
            let most = MOST_BITS / (base.value.bits() + base.scale as u64);
            let n = times.to_u32().filter(|n| *n as u64 <= most).ok_or(Fault::LargePower)?;
            Exact { value: base.value.pow(n), scale: base.scale * n as i32 }
        };
        if exponent.value.is_negative() { Exact::new(1.into(), 0).quotient(&power, form) } else { Ok(power) }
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

    fn integer_part(&self, down: bool) -> Result<Self, Fault> {
        let cut = Exact { value: self.digits(0, false), scale: 0 };
        let is_above = down && self.order(&cut).is_lt();
        Ok(Exact { value: cut.value - is_above as u8, scale: 0 })
    }

    fn remainder(&self, other: &Self, down: bool) -> Result<Self, Fault> {
        if other.value.is_zero() {
            return Err(Fault::DivisionByZero);
        }
        let scale = self.scale.max(other.scale);
        let (a, b) = (self.at(scale), other.at(scale));
        let rest = &a % &b;
        let wrong_sign = down && !rest.is_zero() && rest.is_negative() != b.is_negative();
        Ok(Exact { value: if wrong_sign { rest + b } else { rest }, scale })
    }

    fn apply(&self, function: Elementary) -> Result<Option<Self>, Fault> {
        Ok(elementary::apply(function, &self.value, self.scale).map(|(value, scale)| Exact { value, scale }))
    }

    fn pi() -> Self {
        let (value, scale) = elementary::pi_digits();
        Exact { value, scale }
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

    /// As cobc 3.2 displays them.
    #[test]
    fn elementary_functions() {
        use Elementary::*;
        let check = |function, x: &str, expected: &str| {
            let y = e(x).apply(function).unwrap().unwrap();
            let decimals = expected.split_once('.').map_or(0, |(_, d)| d.len() as i32);
            assert_eq!(y.digits(decimals, false).to_string(), expected.replace('.', "").replace("-0", "-").trim_start_matches('0'), "{function:?} {x}");
            if decimals == 0 || x == "0.0001" {
                assert!(y.order(&Exact::new(y.digits(decimals, false), decimals)).is_eq(), "{function:?} {x}");
            }
        };
        check(SquareRoot, "2", "1.4142135623730950488016887242096980785696718753769480731766797379907324784621070388503875343276");
        check(SquareRoot, "16", "4");
        check(SquareRoot, "0.0001", "0.01");
        check(Sine, "1", "0.84147098480789650665250232163029899962256306079837106567275170999191040439123966894863");
        check(Sine, "-1000.5", "-0.995273957");
        check(Cosine, "1", "0.54030230586813971740093660744297660373231042061792222767009725538110039477447176451795");
        check(Tangent, "1", "1.5574077246549022305069748074583601730872507723815200383839466056988613971517272895550999");
        check(Tangent, "100", "-0.587213915");
        check(ArcSine, "0.5", "0.52359877559829887307710723054658381403286156656251763682915743205130273438103483310467");
        check(ArcCosine, "-1", "3.14159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534");
        check(ArcTangent, "1", "0.78539816339744830961566084581987572104929234984377645524373614807695410157155224965700");
        check(Exponential, "1", "2.71828182845904523536028747135266249775724709369995957496696762772407663035354759457138217852");
        check(Exponential, "50", "5184705528587072464087.45332293348538482746910058384640190405693380685688479379539848009038");
        check(Exponential, "0", "1");
        check(PowerOfTen, "3", "1000");
        check(PowerOfTen, "0.5", "3.1622776601683793319988935444327185337195551393252168268575048527925944386392382213442481083");
        check(Logarithm, "2", "0.69314718055994530941723212145817656807550013436025525412068000949339362196969471560586332699");
        check(Logarithm, "0.5", "-0.693147180");
        check(DecimalLogarithm, "1000", "3");
        check(DecimalLogarithm, "0.001", "-3");
        for (function, x) in [(SquareRoot, "-1"), (Logarithm, "0"), (ArcSine, "1.01"), (Exponential, "999999999999")] {
            assert!(e(x).apply(function).unwrap().is_none());
        }
        assert!(e("-999999999999").apply(Exponential).unwrap().unwrap().digits(38, false).is_zero());
        assert!(e("1").apply(Exponential).unwrap().unwrap().apply(Logarithm).unwrap().unwrap().digits(90, true) == big_power(90));
    }

    #[test]
    fn parts() {
        let part = |x: &str, down| e(x).integer_part(down).unwrap().digits(0, false).to_string();
        assert_eq!((part("-1.5", true), part("-1.5", false), part("-2.0", true)), ("-2".into(), "-1".into(), "-2".into()));
        assert_eq!(e("-11").remainder(&e("5"), true).unwrap().digits(0, false), 4.into());
        assert_eq!(e("-7.5").remainder(&e("2"), false).unwrap().digits(1, false), (-15).into());
    }

    #[test]
    fn negative_scales() {
        let a: Exact = Decimal::new(-12, -2).into();
        assert_eq!(a.sum(&e("0.5"), ANY).unwrap().digits(1, false).to_string(), "-11995");
        assert_eq!(a.quotient(&e("7"), ANY).unwrap().digits(2, true).to_string(), "-17143");
    }
}
