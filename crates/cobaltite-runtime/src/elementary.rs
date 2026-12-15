//! SQRT, SIN, LOG and the like, with as many digits as GnuCOBOL has.

use std::sync::OnceLock;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::decimal::big_power;

/// A function of one number which can only be approximated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Elementary {
    SquareRoot,
    /// Powers of e and of 10.
    Exponential,
    PowerOfTen,
    Logarithm,
    DecimalLogarithm,
    Sine,
    Cosine,
    Tangent,
    ArcSine,
    ArcCosine,
    ArcTangent,
}

/// The decimals with which it is computed, and those which are then right.
/// This is enough to take an angle of 38 digits apart.
const WORKING: u32 = 200;
const RIGHT: u32 = 190;
/// The digits of a result, which is rounded.
const SIGNIFICANT: usize = 96;
/// Results with more digits than this before the point are refused.
const MOST: i64 = 1000;

/// More than `WORKING` decimals.
const BITS: u32 = 680;

/// Numbers here are integers, which stand for that many `1 / 2^BITS`: to shift
/// is much faster than to divide.
fn unit() -> &'static BigInt {
    static UNIT: OnceLock<BigInt> = OnceLock::new();
    UNIT.get_or_init(|| BigInt::from(1) << BITS)
}

/// Towards zero, so that small terms of a series come to an end.
fn times(a: &BigInt, b: &BigInt) -> BigInt {
    let product = a * b;
    if product.is_negative() { -(-product >> BITS) } else { product >> BITS }
}

/// From `value / 10^scale`.
fn fixed(value: &BigInt, scale: i32) -> BigInt {
    if scale < 0 { (value * big_power(scale.unsigned_abs())) << BITS } else { (value << BITS) / big_power(scale as u32) }
}

/// With `WORKING` decimals.
fn decimal(x: &BigInt) -> BigInt {
    times(x, &big_power(WORKING))
}

fn over(a: &BigInt, b: &BigInt) -> BigInt {
    (a << BITS) / b
}

fn root(a: &BigInt) -> BigInt {
    (a << BITS).sqrt()
}

/// Adds up terms until they are zero. Each is made from the one before and
/// its number, from 1 on.
fn series(first: BigInt, next: impl Fn(&BigInt, u32) -> BigInt, part: impl Fn(&BigInt, u32) -> BigInt) -> BigInt {
    let (mut sum, mut term, mut n) = (part(&first, 0), first, 0);
    while !term.is_zero() {
        n += 1;
        term = next(&term, n);
        sum += part(&term, n);
    }
    sum
}

fn exponential(x: &BigInt) -> BigInt {
    series(unit().clone(), |t, n| times(t, x) / n, |t, _| t.clone())
}

/// For numbers from 1 to 10.
fn logarithm(x: &BigInt) -> BigInt {
    // Closer to 1 the series is shorter.
    let x = root(&root(x));
    let z = over(&(&x - unit()), &(&x + unit()));
    let square = times(&z, &z);
    series(z, |t, _| times(t, &square), |t, n| t / (2 * n + 1)) * 8
}

fn ln10() -> &'static BigInt {
    static LN10: OnceLock<BigInt> = OnceLock::new();
    LN10.get_or_init(|| logarithm(&(unit() * 10)))
}

fn sine(x: &BigInt) -> BigInt {
    let square = times(x, x);
    series(x.clone(), |t, n| -times(t, &square) / (2 * n * (2 * n + 1)), |t, _| t.clone())
}

fn cosine(x: &BigInt) -> BigInt {
    let square = times(x, x);
    series(unit().clone(), |t, n| -times(t, &square) / (2 * n * (2 * n - 1)), |t, _| t.clone())
}

fn arc_tangent(x: &BigInt) -> BigInt {
    if x.abs() > *unit() {
        let quarter = pi() / 2 * x.signum();
        return quarter - arc_tangent(&over(unit(), x));
    }
    // Each time about half the angle.
    let mut x = x.clone();
    for _ in 0..3 {
        x = over(&x, &(unit() + root(&(unit() + times(&x, &x)))));
    }
    let square = times(&x, &x);
    series(x, |t, _| -times(t, &square), |t, n| t / (2 * n + 1)) * 8
}

fn pi() -> &'static BigInt {
    static PI: OnceLock<BigInt> = OnceLock::new();
    PI.get_or_init(|| arc_tangent(unit()) * 4)
}

fn arc_sine(x: &BigInt) -> BigInt {
    let rest = unit() - times(x, x);
    if rest.is_zero() { pi() / 2 * x.signum() } else { arc_tangent(&over(x, &root(&rest))) }
}

fn digits(x: &BigInt) -> usize {
    x.magnitude().to_string().len()
}

/// The value and its scale, without what is not right, and not more digits
/// than wanted.
fn finished(x: BigInt, scale: i64) -> Option<(BigInt, i32)> {
    let drop = WORKING - RIGHT;
    let mut value = crate::decimal::rescaled(&x, drop as i32, 0, true);
    let mut scale = scale - drop as i64;
    let more = digits(&value).saturating_sub(SIGNIFICANT);
    value = crate::decimal::rescaled(&value, more as i32, 0, true);
    scale -= more as i64;
    while !value.is_zero() && (&value % 10u8).is_zero() {
        value /= 10u8;
        scale -= 1;
    }
    if scale < 0 {
        value *= big_power(u32::try_from(-scale).ok().filter(|n| *n as i64 <= MOST)?);
        scale = 0;
    }
    Some((value, if x.is_zero() { 0 } else { i32::try_from(scale).ok()? }))
}

pub(crate) fn pi_digits() -> (BigInt, i32) {
    finished(decimal(pi()), WORKING as i64).expect("is a small number")
}

/// 10^n times e to the power of what is left.
fn scaled(n: BigInt, rest: BigInt) -> Option<(BigInt, i32)> {
    // Too small to tell from zero.
    if n < BigInt::from(-MOST) {
        return Some((BigInt::ZERO, 0));
    }
    let n = n.to_i64().filter(|n| *n <= MOST)?;
    finished(decimal(&exponential(&rest)), WORKING as i64 - n)
}

fn power_of_e(x: &BigInt) -> Option<(BigInt, i32)> {
    let n: BigInt = (over(x, ln10()) + unit() / 2 * x.signum()) / unit();
    let rest = x - &n * ln10();
    scaled(n, rest)
}

/// Of a positive number: that of its digits, and the power of 10.
fn natural(value: &BigInt, scale: i32) -> BigInt {
    let exponent = digits(value) as i64 - 1 - scale as i64;
    let near = fixed(value, digits(value) as i32 - 1);
    logarithm(&near) + ln10() * exponent
}

/// A positive number to the power of another one, both as a value and its
/// scale. `None` if it is much too large.
pub(crate) fn raise(base: (&BigInt, i32), exponent: (&BigInt, i32)) -> Option<(BigInt, i32)> {
    let product = natural(base.0, base.1) * exponent.0;
    let ten = big_power(exponent.1.unsigned_abs());
    power_of_e(&if exponent.1 < 0 { product * ten } else { product / ten })
}

/// `value / 10^scale`, and so is the result. `None` if there is none, or if it
/// is much too large.
pub(crate) fn apply(function: Elementary, value: &BigInt, scale: i32) -> Option<(BigInt, i32)> {
    let x = fixed(value, scale);
    let result = match function {
        Elementary::SquareRoot if value.is_negative() => return None,
        Elementary::SquareRoot => {
            // As it has only half the decimals, small numbers need more.
            let even = scale.max(0) as u32 % 2 + scale.max(0) as u32;
            let exact = crate::decimal::rescaled(value, scale, even as i32, false);
            return finished((exact * big_power(2 * WORKING)).sqrt(), (WORKING + even / 2) as i64);
        }
        Elementary::Exponential => return power_of_e(&x),
        Elementary::PowerOfTen => {
            let n: BigInt = (&x + unit() / 2 * x.signum()) / unit();
            let rest = times(&(&x - &n * unit()), ln10());
            return scaled(n, rest);
        }
        Elementary::Logarithm | Elementary::DecimalLogarithm if !value.is_positive() => return None,
        Elementary::Logarithm => natural(value, scale),
        Elementary::DecimalLogarithm => over(&natural(value, scale), ln10()),
        Elementary::Sine | Elementary::Cosine | Elementary::Tangent => {
            let angle = &x % (pi() * 2);
            match function {
                Elementary::Sine => sine(&angle),
                Elementary::Cosine => cosine(&angle),
                _ => over(&sine(&angle), &cosine(&angle)),
            }
        }
        Elementary::ArcSine | Elementary::ArcCosine if x.abs() > *unit() => return None,
        Elementary::ArcSine => arc_sine(&x),
        Elementary::ArcCosine => pi() / 2 - arc_sine(&x),
        Elementary::ArcTangent => arc_tangent(&x),
    };
    finished(decimal(&result), WORKING as i64)
}
