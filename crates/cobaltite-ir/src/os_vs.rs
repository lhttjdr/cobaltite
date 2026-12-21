//! ARITHMETIC"OSVS" of Micro Focus: the intermediate results of OS/VS COBOL. HRLHLPDF603S005 says that
//! the rules "are documented in appendices of the IBM VS COBOL for OS/VS manual"; they are in Appendix D
//! "Intermediate Results" of IBM VS COBOL for OS/VS, Release 2.4, GC26-3857-3 (1983), pp. 419-421:
//!
//! - The places before the point of an intermediate result are those of "the maximum value that the ir can
//!   contain": an item counts with the value of its picture (9V99 is 9.99), a literal with its value, an
//!   intermediate result with the value found for it, and a divisor with "the minimum nonzero value" of its
//!   picture (9V99 is 0.01), also an intermediate result "as though it had a PICTURE" (p. 420).
//! - The places after it are the larger of d1 and d2 for + and -, d1 + d2 for *, dmax for / (not the
//!   `(d1 - d2) or dmax` of VS COBOL II), and d1 * op2 for ** by an integral literal (p. 420). dmax is the
//!   larger of the decimals which the receivers need and those of any operand but divisors and exponents
//!   (p. 419).
//! - Figure 105 (p. 421, to be read from the page image, as the text of the scan is garbled) cuts them to
//!   30 digits as `Form::limited` of VS COBOL II does.
//! - The last operation of a statement with one receiver stores into it: no intermediate result, as in the
//!   example of p. 420 ("ADD ir5 TO ir1 yielding Y").
//!
//! Micro Focus cuts them so only up to 18 places before and after the point, and not at all in floating
//! point (HRLHLPDF603S005): such expressions are refused, as with "VSC2". Refused as well is what the
//! appendix leaves open, so that nothing is guessed:
//!
//! - which "maximum value" a subtraction, or an addition of numbers of either sign, has: the sum of the
//!   largest values, or the largest of the values which it can take. Only where Figure 105 cuts the
//!   decimals of a result do the two give other results, and only there is it refused;
//! - whether ROUNDED counts in dmax, wherever it changes a result, and the integer place which ROUNDED "may"
//!   add (p. 419), where Figure 105 cuts the decimals;
//! - what happens to the places before the point which Figure 105 cuts off;
//! - ** with any other exponent than an integral literal from 1 up, and intrinsic functions, which OS/VS
//!   COBOL does not have;
//! - items which can hold more digits than their pictures (COMP-5 and the like).

use std::cmp::Ordering;

use num_bigint::{BigInt, Sign};

use cobaltite_runtime::{Decimal, Form, Kind};

use crate::{Expression, Operator};

/// The 30 digits of an intermediate result of OS/VS COBOL (Figure 105).
const MOST: u32 = 30;

/// The places which Micro Focus cuts at most, before and after the point (HRLHLPDF603S005).
const MICRO_FOCUS: u32 = 18;

/// What the last operation of an expression gives.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Top {
    /// It stores into the one receiver, which needs these decimals, one more with ROUNDED.
    Direct { decimals: u32 },
    /// An intermediate result: with more than one receiver, or none, as in a condition.
    Intermediate,
}

/// What the statement tells of the intermediate results.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Statement {
    /// dmax, with the decimals of the receivers.
    pub dmax: u32,
    /// The same, if ROUNDED counts in it: one more than the decimals of a receiver with ROUNDED.
    pub dmax_rounded: u32,
    /// Whether a receiver has ROUNDED.
    pub rounded: bool,
    pub top: Top,
}

/// Sets the forms of the operations of `e` by Appendix D, or tells why that cannot be done exactly.
pub(crate) fn shape(e: &mut Expression, s: &Statement) -> Result<Form, String> {
    // A single operand: no operation, so none of these rules.
    if !matches!(e, Expression::Binary { .. }) && !matches!(e, Expression::Negate(inner) if matches!(**inner, Expression::Binary { .. })) {
        return Ok(crate::operands::shape(e, s.dmax, MOST));
    }
    let mut other = e.clone();
    let mut forms = Vec::new();
    let top = walk(e, s, s.dmax, true, &mut forms)?.form;
    if s.dmax_rounded != s.dmax {
        let mut others = Vec::new();
        walk(&mut other, s, s.dmax_rounded, true, &mut others)?;
        if forms != others {
            return Err("a statement with ROUNDED whose intermediate results depend on whether ROUNDED counts in dmax, \
                        which Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3, p. 419) does not tell"
                .into());
        }
    }
    Ok(top)
}

/// A rational number, for the largest values.
#[derive(Clone, Debug)]
struct Ratio {
    numerator: BigInt,
    /// Positive.
    denominator: BigInt,
}

impl Ratio {
    fn of(n: Decimal) -> Ratio {
        let ten = |n: i32| BigInt::from(10).pow(n.unsigned_abs());
        if n.scale >= 0 {
            Ratio { numerator: BigInt::from(n.value), denominator: ten(n.scale) }
        } else {
            Ratio { numerator: BigInt::from(n.value) * ten(n.scale), denominator: BigInt::from(1) }
        }
    }

    fn zero() -> Ratio {
        Ratio { numerator: BigInt::from(0), denominator: BigInt::from(1) }
    }

    /// The largest number of a picture with these digits before and after the point, or with `scale`
    /// as that of an item: (10^digits - 1) / 10^scale.
    fn largest(digits: u32, scale: i32) -> Ratio {
        Ratio::scaled(BigInt::from(10).pow(digits) - 1, scale)
    }

    /// `n / 10^scale`.
    fn scaled(n: BigInt, scale: i32) -> Ratio {
        let ten = BigInt::from(10).pow(scale.unsigned_abs());
        if scale >= 0 { Ratio { numerator: n, denominator: ten } } else { Ratio { numerator: n * ten, denominator: BigInt::from(1) } }
    }

    fn is_negative(&self) -> bool {
        self.numerator.sign() == Sign::Minus
    }

    fn is_zero(&self) -> bool {
        self.numerator.sign() == Sign::NoSign
    }

    fn negated(&self) -> Ratio {
        Ratio { numerator: -self.numerator.clone(), denominator: self.denominator.clone() }
    }

    fn abs(&self) -> Ratio {
        if self.is_negative() { self.negated() } else { self.clone() }
    }

    fn plus(&self, other: &Ratio) -> Ratio {
        Ratio {
            numerator: &self.numerator * &other.denominator + &other.numerator * &self.denominator,
            denominator: &self.denominator * &other.denominator,
        }
    }

    fn minus(&self, other: &Ratio) -> Ratio {
        self.plus(&other.negated())
    }

    fn times(&self, other: &Ratio) -> Ratio {
        Ratio { numerator: &self.numerator * &other.numerator, denominator: &self.denominator * &other.denominator }
    }

    /// By a number which is not zero.
    fn over(&self, other: &Ratio) -> Ratio {
        let numerator = &self.numerator * &other.denominator;
        let denominator = &self.denominator * &other.numerator;
        if denominator.sign() == Sign::Minus { Ratio { numerator: -numerator, denominator: -denominator } } else { Ratio { numerator, denominator } }
    }

    fn power(&self, n: u32) -> Ratio {
        Ratio { numerator: self.numerator.pow(n), denominator: self.denominator.pow(n) }
    }

    fn compare(&self, other: &Ratio) -> Ordering {
        (&self.numerator * &other.denominator).cmp(&(&other.numerator * &self.denominator))
    }

    fn max(self, other: Ratio) -> Ratio {
        if self.compare(&other) == Ordering::Less { other } else { self }
    }

    fn min(self, other: Ratio) -> Ratio {
        if self.compare(&other) == Ordering::Greater { other } else { self }
    }

    /// "The number of integers in the maximum value" (p. 420).
    fn integers(&self) -> u32 {
        let whole = self.numerator.magnitude() / self.denominator.magnitude();
        if whole == num_bigint::BigUint::from(0u32) { 0 } else { whole.to_string().len() as u32 }
    }
}

/// What is known of an operand or an intermediate result.
struct Known {
    /// The places it has (an operand) or is given (an intermediate result).
    form: Form,
    /// Its largest value with the sum of the largest values for + and -.
    summed: Ratio,
    /// The least and the largest value which it can take.
    low: Ratio,
    high: Ratio,
    /// "The minimum nonzero value", as a divisor (p. 420).
    least: Ratio,
}

impl Known {
    fn of_range(form: Form, summed: Ratio, low: Ratio, high: Ratio, least: Ratio) -> Known {
        Known { form, summed, low, high, least }
    }

    /// The largest value of the other reading: the largest of the values it can take.
    fn ranged(&self) -> Ratio {
        self.low.abs().max(self.high.abs())
    }
}

fn walk(e: &mut Expression, s: &Statement, dmax: u32, is_top: bool, forms: &mut Vec<Form>) -> Result<Known, String> {
    match e {
        Expression::Number(n) => {
            let n = *n;
            let value = Ratio::of(n);
            let digits = n.value.unsigned_abs().to_string().len() as i32;
            let form = Form { integer: (digits - n.scale).max(0) as u32, decimals: n.scale.max(0) as u32 };
            Ok(Known::of_range(form, value.abs(), value.clone(), value.clone(), value.abs()))
        }
        Expression::Item(p) => match &*p.kind {
            Kind::Number(n) => {
                let pictured = Form { integer: (n.digits as i32 - n.scale).max(0) as u32, decimals: n.scale.max(0) as u32 };
                if n.form() != pictured {
                    return Err(format!(
                        "{} with ARITHMETIC\"OSVS\", as it can hold more digits than its picture, and Appendix D of IBM VS COBOL for OS/VS \
                         (GC26-3857-3, p. 420) takes the value of the picture",
                        p.name
                    ));
                }
                let largest = Ratio::largest(n.digits, n.scale);
                let low = if n.signed { largest.negated() } else { Ratio::zero() };
                Ok(Known::of_range(pictured, largest.clone(), low, largest, Ratio::scaled(BigInt::from(1), n.scale)))
            }
            _ => Err(format!("computing with {} with ARITHMETIC\"OSVS\", which Micro Focus does in floating point (HRLHLPDF603S005)", p.name)),
        },
        // What was computed before, in a Store: as an item with these places.
        Expression::Value(form) => {
            let form = *form;
            let largest = Ratio::largest(form.integer + form.decimals, form.decimals as i32);
            let least = Ratio::scaled(BigInt::from(1), form.decimals as i32);
            Ok(Known::of_range(form, largest.clone(), largest.negated(), largest, least))
        }
        Expression::Float(_) => Err("a floating-point literal with ARITHMETIC\"OSVS\", which Micro Focus computes in floating point (HRLHLPDF603S005)".into()),
        Expression::Function(_) => Err("an intrinsic function in an arithmetic expression with ARITHMETIC\"OSVS\", as OS/VS COBOL has none, \
                                        and Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3) does not tell their places"
            .into()),
        Expression::Negate(inner) => {
            let k = walk(inner, s, dmax, is_top, forms)?;
            Ok(Known { low: k.high.negated(), high: k.low.negated(), ..k })
        }
        Expression::Binary { operator, left, right, form } => {
            let operator = *operator;
            let a = walk(left, s, dmax, false, forms)?;
            if operator == Operator::Power {
                return power(a, right, form, s, dmax, is_top, forms);
            }
            let b = walk(right, s, dmax, false, forms)?;
            let (d1, d2) = (a.form.decimals, b.form.decimals);
            let (decimals, summed, low, high) = match operator {
                Operator::Add => (d1.max(d2), a.summed.plus(&b.summed), a.low.plus(&b.low), a.high.plus(&b.high)),
                Operator::Subtract => (d1.max(d2), a.summed.plus(&b.summed), a.low.minus(&b.high), a.high.minus(&b.low)),
                Operator::Multiply => {
                    let all = [a.low.times(&b.low), a.low.times(&b.high), a.high.times(&b.low), a.high.times(&b.high)];
                    let low = all.iter().cloned().reduce(Ratio::min).expect("four");
                    let high = all.into_iter().reduce(Ratio::max).expect("four");
                    (d1 + d2, a.summed.times(&b.summed), low, high)
                }
                Operator::Divide => {
                    if b.least.is_zero() {
                        return Err("a division by the literal zero with ARITHMETIC\"OSVS\", as the largest value of its quotient, which \
                                    Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3, p. 420) needs, is none"
                            .into());
                    }
                    let largest = a.ranged().over(&b.least);
                    let is_positive = !a.low.is_negative() && !b.low.is_negative();
                    let low = if is_positive { Ratio::zero() } else { largest.negated() };
                    (dmax, a.summed.over(&b.least), low, largest)
                }
                Operator::Power => unreachable!("was taken"),
            };
            let k = Known { form: Form { integer: 0, decimals }, summed, low, high, least: Ratio::zero() };
            finished(k, form, s, dmax, is_top, forms)
        }
    }
}

/// `left ** right`: with an integral literal of 1 or more, d1 * op2 decimals and the largest value to that
/// power (p. 420). With others the decimals are dmax, but the appendix does not tell how it is computed,
/// and Micro Focus may compute it in floating point.
fn power(a: Known, right: &Expression, form: &mut Form, s: &Statement, dmax: u32, is_top: bool, forms: &mut Vec<Form>) -> Result<Known, String> {
    let times = match right {
        Expression::Number(n) => n.to_integer().filter(|n| (1..=i128::from(MOST)).contains(n)),
        _ => None,
    };
    let Some(times) = times else {
        return Err("** with an exponent which is not an integral literal from 1 to 30, with ARITHMETIC\"OSVS\", as Appendix D of \
                    IBM VS COBOL for OS/VS (GC26-3857-3, p. 420) does not tell how it is computed"
            .into());
    };
    let times = times as u32;
    let summed = a.summed.power(times);
    let (low, high) = if times % 2 == 1 {
        (a.low.power(times), a.high.power(times))
    } else {
        let spans_zero = a.low.is_negative() && !a.high.is_negative();
        let least = if spans_zero { Ratio::zero() } else { a.low.abs().min(a.high.abs()).power(times) };
        (least, a.ranged().power(times))
    };
    let k = Known { form: Form { integer: 0, decimals: a.form.decimals * times }, summed, low, high, least: Ratio::zero() };
    finished(k, form, s, dmax, is_top, forms)
}

/// Its places, by Figure 105 if it is an intermediate result.
fn finished(mut k: Known, form: &mut Form, s: &Statement, dmax: u32, is_top: bool, forms: &mut Vec<Form>) -> Result<Known, String> {
    let d = k.form.decimals;
    // The places before the point by either reading of "maximum value"; ROUNDED "may" add one (p. 419).
    let direct = match s.top {
        Top::Direct { decimals } if is_top => Some(decimals),
        _ => None,
    };
    let most = k.summed.integers() + (s.rounded && direct.is_none()) as u32;
    let least = k.ranged().integers();
    if most > MICRO_FOCUS || d > MICRO_FOCUS {
        return Err(format!(
            "an intermediate result which can have {most} digits before the point and {d} after it with ARITHMETIC\"OSVS\", \
             where Micro Focus stops cutting them at 18 (HRLHLPDF603S005)"
        ));
    }
    if most + d > MOST {
        if direct.is_some() || d <= dmax || most + dmax > MOST {
            return Err(format!(
                "an intermediate result which can have {most} digits before the point and {d} after it with ARITHMETIC\"OSVS\": \
                 Figure 105 of IBM VS COBOL for OS/VS (GC26-3857-3, p. 421) leaves it fewer places before the point, \
                 and the appendix does not tell what becomes of the digits cut off"
            ));
        }
        if least != most {
            return Err(format!(
                "an intermediate result with ARITHMETIC\"OSVS\" whose decimals Figure 105 of IBM VS COBOL for OS/VS \
                 (GC26-3857-3, p. 421) cuts to 30 less its places before the point, which can be {least} or {most}: Appendix D \
                 does not tell which for a subtraction, or an addition of signed numbers, nor when ROUNDED adds one"
            ));
        }
        k.form = Form { integer: most, decimals: MOST - most };
    } else {
        let decimals = match direct {
            // The receiver gets the result itself: a quotient with the decimals it needs.
            Some(needed) => d.max(needed),
            None => d,
        };
        k.form = Form { integer: most, decimals };
    }
    *form = k.form;
    if direct.is_none() {
        forms.push(k.form);
    }
    // "The minimum nonzero value of the digits in this PICTURE" as a divisor.
    k.least = Ratio::scaled(BigInt::from(1), k.form.decimals as i32);
    Ok(k)
}
