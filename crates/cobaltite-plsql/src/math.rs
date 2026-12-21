//! The numeric functions of SQL which are not exact arithmetic: SQRT, EXP, LN, LOG, the
//! trigonometric and hyperbolic functions and POWER with an exponent which is no integer. They
//! are computed in decimal with more digits than NUMBER keeps, then rounded to NUMBER; the
//! manual gives the accuracy of Oracle's own (SQL Language Reference 23, ch. 7, "Numeric
//! Functions": 38 decimal digits for most, 36 for the transcendental functions and 30 for
//! ACOS, ASIN, ATAN and ATAN2); the cases of tests/cases/arithmetic_functions.toml round to 30
//! decimal places where the last digits of Oracle Database Free 23.26.4 are its own noise.

use std::cmp::Ordering;
use std::sync::OnceLock;

use num_bigint::{BigInt, Sign};

use crate::number::{Arithmetic, Number};

/// Significant decimal digits kept while computing: enough for the 40 digits of NUMBER, the
/// reduction of an angle of 1e126 modulo 2*pi, and guard digits.
const PREC: i64 = 220;

/// A decimal value `n * 10^-scale`, with at most PREC significant digits of `n`.
#[derive(Clone, Debug)]
struct Dec {
    n: BigInt,
    scale: i64,
}

fn abs_big(n: &BigInt) -> BigInt {
    if n.sign() == Sign::Minus {
        -n
    } else {
        n.clone()
    }
}

fn pow10(k: i64) -> BigInt {
    let mut result = BigInt::from(1u32);
    let mut base = BigInt::from(10u32);
    let mut e = k.max(0) as u64;
    while e > 0 {
        if e & 1 == 1 {
            result = result * &base;
        }
        e >>= 1;
        if e > 0 {
            base = &base * &base;
        }
    }
    result
}

fn digits_of(n: &BigInt) -> i64 {
    abs_big(n).to_str_radix(10).len() as i64
}

impl Dec {
    fn zero() -> Dec {
        Dec { n: BigInt::from(0u32), scale: 0 }
    }

    fn from_i64(v: i64) -> Dec {
        Dec { n: BigInt::from(v), scale: 0 }
    }

    fn is_zero(&self) -> bool {
        self.n.sign() == Sign::NoSign
    }

    fn is_negative(&self) -> bool {
        self.n.sign() == Sign::Minus
    }

    fn abs(&self) -> Dec {
        Dec { n: abs_big(&self.n), scale: self.scale }
    }

    fn negated(&self) -> Dec {
        Dec { n: -&self.n, scale: self.scale }
    }

    /// Ten to the power `e`.
    fn ten_pow(e: i64) -> Dec {
        Dec { n: BigInt::from(1u32), scale: -e }
    }

    /// A NUMBER as a decimal; exact.
    fn from_number(v: &Number) -> Dec {
        if v.is_zero() {
            return Dec::zero();
        }
        let (d, point) = v.decimal();
        let text: String = d.iter().map(|&x| char::from(b'0' + x)).collect();
        let mut n = BigInt::parse_bytes(text.as_bytes(), 10).expect("digits");
        if v.is_negative() {
            n = -n;
        }
        Dec { n, scale: d.len() as i64 - point }.normalized()
    }

    fn normalized(mut self) -> Dec {
        if self.is_zero() {
            return Dec::zero();
        }
        let len = digits_of(&self.n);
        if len > PREC {
            let k = len - PREC;
            let d = pow10(k);
            self.n = &self.n / &d;
            self.scale -= k;
        }
        self
    }

    fn add(&self, other: &Dec) -> Dec {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        let s = self.scale.max(other.scale);
        let a = &self.n * pow10(s - self.scale);
        let b = &other.n * pow10(s - other.scale);
        Dec { n: a + b, scale: s }.normalized()
    }

    fn sub(&self, other: &Dec) -> Dec {
        self.add(&other.negated())
    }

    fn mul(&self, other: &Dec) -> Dec {
        if self.is_zero() || other.is_zero() {
            return Dec::zero();
        }
        Dec { n: &self.n * &other.n, scale: self.scale + other.scale }.normalized()
    }

    fn div(&self, other: &Dec) -> Result<Dec, Arithmetic> {
        if other.is_zero() {
            return Err(Arithmetic::DivideByZero);
        }
        if self.is_zero() {
            return Ok(Dec::zero());
        }
        let d1 = digits_of(&self.n);
        let d2 = digits_of(&other.n);
        // Enough digits of the quotient, with two more than are kept.
        let k = PREC + 2 + d2 - d1;
        let (num, den) = if k >= 0 {
            (&self.n * pow10(k), other.n.clone())
        } else {
            (self.n.clone(), &other.n * pow10(-k))
        };
        let q = num / den;
        Ok(Dec { n: q, scale: self.scale - other.scale + k }.normalized())
    }

    fn cmp_dec(&self, other: &Dec) -> Ordering {
        if self.is_zero() {
            return match other.n.sign() {
                Sign::NoSign => Ordering::Equal,
                _ => Ordering::Less,
            };
        }
        let s = self.scale.max(other.scale);
        let a = &self.n * pow10(s - self.scale);
        let b = &other.n * pow10(s - other.scale);
        a.cmp(&b)
    }

    fn abs_lt(&self, other: &Dec) -> bool {
        self.abs().cmp_dec(&other.abs()) == Ordering::Less
    }

    /// The integer part, toward zero.
    fn trunc_bigint(&self) -> BigInt {
        if self.is_zero() {
            return BigInt::from(0u32);
        }
        let mag = abs_big(&self.n);
        let q = if self.scale >= 0 { mag / pow10(self.scale) } else { mag * pow10(-self.scale) };
        if self.is_negative() {
            -q
        } else {
            q
        }
    }

    /// The value as an i64, rounded to the nearest.
    fn round_i64(&self) -> i64 {
        if self.is_zero() {
            return 0;
        }
        let mag = abs_big(&self.n);
        let q = if self.scale >= 0 {
            let d = pow10(self.scale);
            let mut q = &mag / &d;
            let r = &mag % &d;
            if &r * 2u32 >= d {
                q += 1u32;
            }
            q
        } else {
            &mag * pow10(-self.scale)
        };
        let v: i64 = q.to_str_radix(10).parse().unwrap_or(0);
        if self.is_negative() {
            -v
        } else {
            v
        }
    }

    /// The value rounded half away from zero to the NUMBER which keeps at most 40 digits.
    fn to_number(&self) -> Result<Number, Arithmetic> {
        if self.is_zero() {
            return Ok(Number::ZERO);
        }
        let digits: Vec<u8> = abs_big(&self.n).to_str_radix(10).bytes().map(|b| b - b'0').collect();
        let point = digits.len() as i64 - self.scale;
        Number::from_decimal_rounded(self.is_negative(), &digits, point)
    }
}

/// A tolerance relative to `first`, the first term of a series.
fn eps_for(first: &Dec) -> Dec {
    first.abs().mul(&Dec::ten_pow(-(PREC + 10)))
}

/// atanh(u) = u + u^3/3 + u^5/5 + ..., for |u| < 0.5.
fn atanh_series(u: &Dec) -> Dec {
    if u.is_zero() {
        return Dec::zero();
    }
    let u2 = u.mul(u);
    let eps = eps_for(u);
    let mut term = u.clone();
    let mut sum = u.clone();
    for k in 1..=5000u32 {
        term = term.mul(&u2);
        let t = match term.div(&Dec::from_i64(i64::from(2 * k + 1))) {
            Ok(t) => t,
            Err(_) => break,
        };
        if t.abs_lt(&eps) {
            break;
        }
        sum = sum.add(&t);
    }
    sum
}

/// atan(x) = x - x^3/3 + x^5/5 - ..., for |x| <= 0.2.
fn atan_series(x: &Dec) -> Dec {
    if x.is_zero() {
        return Dec::zero();
    }
    let x2 = x.mul(x);
    let eps = eps_for(x);
    let mut power = x.clone();
    let mut sum = x.clone();
    let mut negative = false;
    for k in 1..=5000u32 {
        power = power.mul(&x2);
        let t = match power.div(&Dec::from_i64(i64::from(2 * k + 1))) {
            Ok(t) => t,
            Err(_) => break,
        };
        if t.abs_lt(&eps) {
            break;
        }
        negative = !negative;
        let t = if negative { t.negated() } else { t };
        sum = sum.add(&t);
    }
    sum
}

/// ln(y) for y in [0.75, 1.5]: 2 atanh((y-1)/(y+1)).
fn ln_unit(y: &Dec) -> Dec {
    let one = Dec::from_i64(1);
    let u = match y.sub(&one).div(&y.add(&one)) {
        Ok(u) => u,
        Err(_) => return Dec::zero(),
    };
    atanh_series(&u).mul(&Dec::from_i64(2))
}

fn ln2() -> &'static Dec {
    static C: OnceLock<Dec> = OnceLock::new();
    C.get_or_init(|| {
        // ln(2) = 2 atanh(1/3).
        let u = Dec::from_i64(1).div(&Dec::from_i64(3)).expect("1/3");
        atanh_series(&u).mul(&Dec::from_i64(2))
    })
}

fn ln10() -> &'static Dec {
    static C: OnceLock<Dec> = OnceLock::new();
    C.get_or_init(|| {
        // ln(10) = ln(1.25) + 3 ln(2).
        let five_fourths = Dec::from_i64(5).div(&Dec::from_i64(4)).expect("5/4");
        ln_unit(&five_fourths).add(&ln2().mul(&Dec::from_i64(3)))
    })
}

fn pi() -> &'static Dec {
    static C: OnceLock<Dec> = OnceLock::new();
    C.get_or_init(|| {
        // Machin: pi = 16 atan(1/5) - 4 atan(1/239).
        let a = Dec::from_i64(1).div(&Dec::from_i64(5)).expect("1/5");
        let b = Dec::from_i64(1).div(&Dec::from_i64(239)).expect("1/239");
        atan_series(&a).mul(&Dec::from_i64(16)).sub(&atan_series(&b).mul(&Dec::from_i64(4)))
    })
}

fn ln_dec(x: &Dec) -> Dec {
    let one = Dec::from_i64(1);
    if x.cmp_dec(&one) == Ordering::Equal {
        return Dec::zero();
    }
    // x = m * 10^e, with m in [1, 10).
    let len = digits_of(&x.n);
    let point = len - x.scale;
    let e = point - 1;
    let m = Dec { n: abs_big(&x.n), scale: x.scale + e }.normalized();
    // m = y * 2^j, with y in [0.75, 1.5).
    let mut y = m;
    let two = Dec::from_i64(2);
    let half = Dec::from_i64(1).div(&two).expect("1/2");
    let upper = Dec::from_i64(3).mul(&half);
    let lower = upper.mul(&half);
    let mut j: i64 = 0;
    while y.cmp_dec(&upper) != Ordering::Less {
        y = y.mul(&half);
        j += 1;
    }
    while y.cmp_dec(&lower) == Ordering::Less {
        y = y.mul(&two);
        j -= 1;
    }
    let mut result = ln_unit(&y);
    if j != 0 {
        result = result.add(&ln2().mul(&Dec::from_i64(j)));
    }
    if e != 0 {
        result = result.add(&ln10().mul(&Dec::from_i64(e)));
    }
    if x.is_negative() {
        result.negated()
    } else {
        result
    }
}

fn exp_dec(x: &Dec) -> Result<Dec, Arithmetic> {
    if x.is_zero() {
        return Ok(Dec::from_i64(1));
    }
    // e^x = 10^k * e^r, with |r| <= ln(10)/2.
    let divided = x.div(ln10())?;
    let k = divided.round_i64();
    let r = x.sub(&ln10().mul(&Dec::from_i64(k)));
    let one = Dec::from_i64(1);
    let eps = eps_for(&one);
    let mut sum = one.clone();
    let mut term = one;
    for n in 1..=5000u32 {
        term = term.mul(&r).div(&Dec::from_i64(i64::from(n)))?;
        if term.abs_lt(&eps) {
            break;
        }
        sum = sum.add(&term);
    }
    Ok(Dec { n: sum.n, scale: sum.scale - k }.normalized())
}

fn sqrt_dec(x: &Dec) -> Dec {
    if x.is_zero() {
        return Dec::zero();
    }
    let len = digits_of(&x.n);
    let point = len - x.scale;
    let half_exp = point.div_euclid(2);
    let mut y = Dec { n: BigInt::from(1u32), scale: -half_exp }.normalized();
    let two = Dec::from_i64(2);
    let half = Dec::from_i64(1).div(&two).expect("1/2");
    for _ in 0..12 {
        let next = y.add(&x.div(&y).expect("y nonzero")).mul(&half);
        if next.cmp_dec(&y) == Ordering::Equal {
            break;
        }
        y = next;
    }
    y
}

fn sin_series(r: &Dec) -> Dec {
    if r.is_zero() {
        return Dec::zero();
    }
    let r2 = r.mul(r);
    let eps = eps_for(r);
    let mut term = r.clone();
    let mut sum = r.clone();
    for n in 1..=5000i64 {
        term = term.mul(&r2);
        term = match term.div(&Dec::from_i64(2 * n * (2 * n + 1))) {
            Ok(t) => t.negated(),
            Err(_) => break,
        };
        if term.abs_lt(&eps) {
            break;
        }
        sum = sum.add(&term);
    }
    sum
}

fn cos_series(r: &Dec) -> Dec {
    if r.is_zero() {
        return Dec::from_i64(1);
    }
    let r2 = r.mul(r);
    let one = Dec::from_i64(1);
    let eps = eps_for(&one);
    let mut term = one.clone();
    let mut sum = one;
    for n in 1..=5000i64 {
        term = term.mul(&r2);
        term = match term.div(&Dec::from_i64((2 * n - 1) * 2 * n)) {
            Ok(t) => t.negated(),
            Err(_) => break,
        };
        if term.abs_lt(&eps) {
            break;
        }
        sum = sum.add(&term);
    }
    sum
}

/// Reduce an angle modulo 2*pi to [-pi, pi].
fn reduced_angle(x: &Dec) -> Dec {
    let two_pi = pi().mul(&Dec::from_i64(2));
    let q = match x.div(&two_pi) {
        Ok(q) => q,
        Err(_) => return x.clone(),
    };
    let k = q.trunc_bigint();
    if k.sign() == Sign::NoSign {
        return x.clone();
    }
    let product = two_pi.mul(&Dec { n: k, scale: 0 }.normalized());
    x.sub(&product)
}

fn atan_dec(x: &Dec) -> Dec {
    if x.is_zero() {
        return Dec::zero();
    }
    let negative = x.is_negative();
    let a = x.abs();
    let one = Dec::from_i64(1);
    let half_pi = pi().mul(&Dec::from_i64(1).div(&Dec::from_i64(2)).expect("1/2"));
    let mut result;
    if a.cmp_dec(&one) == Ordering::Greater {
        let inv = one.div(&a).expect("a nonzero");
        result = half_pi.sub(&atan_dec(&inv));
    } else {
        let mut y = a;
        let mut k = 0u32;
        let threshold = Dec::from_i64(1).div(&Dec::from_i64(10)).expect("0.1");
        while y.cmp_dec(&threshold) == Ordering::Greater {
            // atan(y) = 2 atan(y / (1 + sqrt(1 + y^2)))
            let s = sqrt_dec(&one.add(&y.mul(&y)));
            y = y.div(&one.add(&s)).expect("1 + s");
            k += 1;
        }
        result = atan_series(&y);
        for _ in 0..k {
            result = result.add(&result);
        }
    }
    if negative {
        result = result.negated();
    }
    result
}

// -- The functions on NUMBER ----------------------------------------------------------------

pub(crate) fn sqrt(n: &Number) -> Result<Number, Arithmetic> {
    sqrt_dec(&Dec::from_number(n)).to_number()
}

pub(crate) fn exp(n: &Number) -> Result<Number, Arithmetic> {
    let limit = Number::from_i32(300);
    let low = Number::from_i32(-300);
    if n.cmp(&limit) == Ordering::Greater {
        return Err(Arithmetic::Overflow);
    }
    if n.cmp(&low) == Ordering::Less {
        return Ok(Number::ZERO);
    }
    exp_dec(&Dec::from_number(n))?.to_number()
}

pub(crate) fn ln(n: &Number) -> Result<Number, Arithmetic> {
    ln_dec(&Dec::from_number(n)).to_number()
}

pub(crate) fn log(base: &Number, n: &Number) -> Result<Number, Arithmetic> {
    let b = Dec::from_number(base);
    let x = Dec::from_number(n);
    let lb = ln_dec(&b);
    let lx = ln_dec(&x);
    lx.div(&lb)?.to_number()
}

fn sin_dec(n: &Number) -> Dec {
    sin_series(&reduced_angle(&Dec::from_number(n)))
}

fn cos_dec(n: &Number) -> Dec {
    cos_series(&reduced_angle(&Dec::from_number(n)))
}

pub(crate) fn sin(n: &Number) -> Result<Number, Arithmetic> {
    sin_dec(n).to_number()
}

pub(crate) fn cos(n: &Number) -> Result<Number, Arithmetic> {
    cos_dec(n).to_number()
}

pub(crate) fn tan(n: &Number) -> Result<Number, Arithmetic> {
    let s = sin_dec(n);
    let c = cos_dec(n);
    s.div(&c)?.to_number()
}

fn asin_dec(x: &Dec) -> Dec {
    let one = Dec::from_i64(1);
    let ax = x.abs();
    if ax.cmp_dec(&one) == Ordering::Equal {
        let half_pi = pi().mul(&Dec::from_i64(1).div(&Dec::from_i64(2)).expect("1/2"));
        return if x.is_negative() { half_pi.negated() } else { half_pi };
    }
    let root = sqrt_dec(&one.sub(&x.mul(x)));
    let q = match x.div(&root) {
        Ok(q) => q,
        Err(_) => return Dec::zero(),
    };
    atan_dec(&q)
}

pub(crate) fn asin(n: &Number) -> Result<Number, Arithmetic> {
    asin_dec(&Dec::from_number(n)).to_number()
}

pub(crate) fn acos(n: &Number) -> Result<Number, Arithmetic> {
    let x = Dec::from_number(n);
    let one = Dec::from_i64(1);
    let pi_val = pi().clone();
    if x.cmp_dec(&one) == Ordering::Equal {
        return Ok(Number::ZERO);
    }
    if x.cmp_dec(&one.negated()) == Ordering::Equal {
        return pi_val.to_number();
    }
    let half_pi = pi_val.mul(&Dec::from_i64(1).div(&Dec::from_i64(2)).expect("1/2"));
    half_pi.sub(&asin_dec(&x)).to_number()
}

pub(crate) fn atan(n: &Number) -> Result<Number, Arithmetic> {
    atan_dec(&Dec::from_number(n)).to_number()
}

pub(crate) fn atan2(y: &Number, x: &Number) -> Result<Number, Arithmetic> {
    let zero = Number::ZERO;
    let pi_val = pi();
    let half_pi = pi_val.mul(&Dec::from_i64(1).div(&Dec::from_i64(2)).expect("1/2"));
    if x.cmp(&zero) == Ordering::Equal {
        if y.cmp(&zero) == Ordering::Equal {
            return Err(Arithmetic::DivideByZero);
        }
        let r = if y.is_negative() { half_pi.negated() } else { half_pi };
        return r.to_number();
    }
    let dy = Dec::from_number(y);
    let dx = Dec::from_number(x);
    let ratio = dy.div(&dx)?;
    let a = atan_dec(&ratio);
    let r = if x.is_negative() {
        if y.is_negative() {
            a.sub(pi_val)
        } else {
            a.add(pi_val)
        }
    } else {
        a
    };
    r.to_number()
}

pub(crate) fn sinh(n: &Number) -> Result<Number, Arithmetic> {
    let limit = Number::from_i32(300);
    if n.cmp(&limit) == Ordering::Greater || n.cmp(&limit.negated()) == Ordering::Less {
        return Err(Arithmetic::Overflow);
    }
    let x = Dec::from_number(n);
    let e = exp_dec(&x.abs())?;
    let inv = Dec::from_i64(1).div(&e)?;
    let half = Dec::from_i64(1).div(&Dec::from_i64(2))?;
    let r = e.sub(&inv).mul(&half);
    if x.is_negative() {
        r.negated().to_number()
    } else {
        r.to_number()
    }
}

pub(crate) fn cosh(n: &Number) -> Result<Number, Arithmetic> {
    let limit = Number::from_i32(300);
    if n.cmp(&limit) == Ordering::Greater || n.cmp(&limit.negated()) == Ordering::Less {
        return Err(Arithmetic::Overflow);
    }
    let x = Dec::from_number(n);
    let e = exp_dec(&x.abs())?;
    let inv = Dec::from_i64(1).div(&e)?;
    let half = Dec::from_i64(1).div(&Dec::from_i64(2))?;
    e.add(&inv).mul(&half).to_number()
}

pub(crate) fn tanh(n: &Number) -> Result<Number, Arithmetic> {
    let big = Number::from_i32(100);
    if n.cmp(&big) == Ordering::Greater {
        return Ok(Number::parse("1").expect("1"));
    }
    if n.cmp(&big.negated()) == Ordering::Less {
        return Ok(Number::parse("-1").expect("-1"));
    }
    let x = Dec::from_number(n);
    let two_x = x.mul(&Dec::from_i64(2));
    let e = exp_dec(&two_x.abs())?;
    let one = Dec::from_i64(1);
    let r = e.sub(&one).div(&e.add(&one))?;
    let r = if two_x.is_negative() { r.negated() } else { r };
    r.to_number()
}

/// POWER with an exponent which is no integer: exp(n1 * ln(n2)). The base is positive; zero
/// and a negative base with a fraction are told by the caller (measured: POWER(0, 0.5) is 0,
/// POWER(0, -0.5) and POWER(-8, 0.5) are ORA-06502).
pub(crate) fn power_fractional(base: &Number, exponent: &Number) -> Result<Number, Arithmetic> {
    let b = Dec::from_number(base);
    let e = Dec::from_number(exponent);
    let product = e.mul(&ln_dec(&b));
    let limit = Number::from_i32(300);
    if product.cmp_dec(&Dec::from_number(&limit)) == Ordering::Greater {
        return Err(Arithmetic::Overflow);
    }
    if product.cmp_dec(&Dec::from_number(&limit.negated())) == Ordering::Less {
        return Ok(Number::ZERO);
    }
    exp_dec(&product)?.to_number()
}

