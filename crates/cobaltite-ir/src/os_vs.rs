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
//!   example of p. 420 ("ADD ir5 TO ir1 yielding Y"). So neither Figure 105 nor its 30 digits count for it.
//! - Except that a statement with "only a single pair of operands" generates an intermediate result "when the
//!   TRUNC option is specified for COMPUTATIONAL items" (p. 419). TRUNC cuts what is stored into a
//!   COMPUTATIONAL (binary) receiving field to its picture (p. 67), as TRUNC"ANSI" of Micro Focus does for
//!   COMP items (`Repr::Binary`); with NOTRUNC they can hold more than their pictures and are refused below.
//!   So a single pair into a binary item cut to its picture gives an intermediate result by these rules.
//!   Whether a binary operand alone, into another receiver, does so too is not told: there both readings
//!   have to give the same, or it is refused.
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

use cobaltite_runtime::{Decimal, Form, Kind, Repr};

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
    /// A single pair of operands into a COMPUTATIONAL receiver cut to its picture: an intermediate result
    /// as "the TRUNC option is specified for COMPUTATIONAL items" (p. 419).
    Truncated,
    /// Stored into the one receiver as `Direct`, but only where that gives what an intermediate result would,
    /// which p. 419 may require (see [`Either`]).
    /// `remainder`: the places of the quotient's receiver, from which a remainder is computed (DIVIDE with
    /// REMAINDER).
    Either { decimals: u32, why: Either, remainder: Option<Form> },
}

/// Why a single pair may have to give an intermediate result, which is not what Cobaltite computes for it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Either {
    /// A COMPUTATIONAL operand cut to its picture, into a receiver which is not: p. 419 does not tell
    /// whether TRUNC makes this an intermediate result.
    Operand,
    /// DIVIDE with REMAINDER into a COMPUTATIONAL quotient cut to its picture: an intermediate result
    /// (p. 419), but the quotient is computed for the receiver, with the remainder.
    Remainder,
}

impl Either {
    fn told(self) -> &'static str {
        match self {
            Either::Operand => "a single pair of operands with a COMPUTATIONAL operand under TRUNC, which may give an intermediate \
                                result: Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3, p. 419) says so \"when the TRUNC option is \
                                specified for COMPUTATIONAL items\", and does not tell whether that counts for an operand, as TRUNC \
                                cuts what is stored into a COMPUTATIONAL receiving field (p. 67)",
            Either::Remainder => "DIVIDE with REMAINDER into a COMPUTATIONAL quotient under TRUNC, whose quotient is an intermediate \
                                  result (GC26-3857-3, p. 419): Cobaltite computes it for the receiver, with the remainder, not as \
                                  an intermediate result",
        }
    }
}

/// What is known of the one receiver into which the last operation stores, for [`Top`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Receiver {
    /// The statement has "only a single pair of operands" (p. 419): COMPUTE or GIVING with one operation,
    /// ADD A TO B.
    pub pair: bool,
    /// The receiver is a COMPUTATIONAL item which TRUNC cuts to its picture.
    pub binary: bool,
    /// So is an operand which the expression has only as a [`Expression::Value`].
    pub binary_operand: bool,
    /// The places of the receiver, if the operation is executed for it whatever its form says, and a
    /// remainder computed from the quotient (DIVIDE with REMAINDER).
    pub stored: Option<Form>,
}

/// Whether it is a COMPUTATIONAL item cut to its picture, as with TRUNC (TRUNC"ANSI" of Micro Focus).
pub(crate) fn is_cut_binary(place: &crate::Place) -> bool {
    matches!(&*place.kind, Kind::Number(n) if matches!(n.repr, Repr::Binary))
}

/// How many operations it has.
pub(crate) fn operations(e: &Expression) -> usize {
    match e {
        Expression::Negate(e) => operations(e),
        Expression::Binary { left, right, .. } => 1 + operations(left) + operations(right),
        _ => 0,
    }
}

fn has_cut_binary(e: &Expression) -> bool {
    match e {
        Expression::Item(p) => is_cut_binary(p),
        Expression::Negate(e) => has_cut_binary(e),
        Expression::Binary { left, right, .. } => has_cut_binary(left) || has_cut_binary(right),
        _ => false,
    }
}

impl Top {
    /// For an expression whose last operation stores into one receiver, which needs these decimals.
    pub(crate) fn of(e: &Expression, decimals: u32, r: Receiver) -> Top {
        if !r.pair {
            Top::Direct { decimals }
        } else if r.binary && r.stored.is_none() {
            Top::Truncated
        } else if r.binary {
            Top::Either { decimals, why: Either::Remainder, remainder: r.stored }
        } else if r.binary_operand || has_cut_binary(e) {
            Top::Either { decimals, why: Either::Operand, remainder: r.stored }
        } else {
            Top::Direct { decimals }
        }
    }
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
    if let Top::Either { decimals, why, remainder } = s.top {
        // As an intermediate result the last operation stores the same as `Direct` if it keeps all its
        // decimals (exact for all but a quotient), or at least those which the receiver needs, one more with
        // ROUNDED: what is cut or rounded then depends only on those.
        let mut other = e.clone();
        let (form, exact) = top_of(&mut other, &Statement { top: Top::Intermediate, ..*s }).map_err(|e| format!("{}; and {e}", why.told()))?;
        if form.decimals < decimals && exact.is_none_or(|exact| form.decimals < exact) {
            return Err(format!("{}, and as such it keeps {} decimals, where the receiver needs {decimals}", why.told(), form.decimals));
        }
        // The remainder is the dividend less the product of the quotient and the divisor, with the quotient
        // truncated to its receiver, also with ROUNDED (GC26-3857-3, p. 170). Which quotient an intermediate
        // result would give it is not told, so only one with exactly the places of the receiver is the same.
        if let Some(places) = remainder {
            if form.decimals != places.decimals || form.integer > places.integer {
                return Err(format!(
                    "{}, and as such it has {} places before the point and {} after it, where the quotient's receiver has {} and {}: \
                     the remainder is computed from the quotient (p. 170), and it is not told whether from the intermediate result \
                     or from the quotient as its receiver has it",
                    why.told(),
                    form.integer,
                    form.decimals,
                    places.integer,
                    places.decimals
                ));
            }
        }
        return shape(e, &Statement { top: Top::Direct { decimals }, ..*s });
    }
    top_of(e, s).map(|(form, _)| form)
}

/// The form of the last operation, and how many decimals its exact value has, if it has a finite number.
fn top_of(e: &mut Expression, s: &Statement) -> Result<(Form, Option<u32>), String> {
    let mut other = e.clone();
    let mut forms = Vec::new();
    let top = walk(e, s, s.dmax, true, &mut forms).map_err(|e| truncated(s, e))?;
    let top = (top.form, top.exact);
    if s.dmax_rounded != s.dmax {
        let mut others = Vec::new();
        walk(&mut other, s, s.dmax_rounded, true, &mut others).map_err(|e| truncated(s, e))?;
        if forms != others {
            let why = "a statement with ROUNDED whose intermediate results depend on whether ROUNDED counts in dmax, \
                       which Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3, p. 419) does not tell";
            return Err(truncated(s, why.into()));
        }
    }
    Ok(top)
}

/// Why it is refused, with the reason for an intermediate result where there would be none without TRUNC.
fn truncated(s: &Statement, why: String) -> String {
    match s.top {
        Top::Truncated => format!(
            "{why}; it is an intermediate result as a single pair of operands into a COMPUTATIONAL item under TRUNC \
             (GC26-3857-3, p. 419)"
        ),
        _ => why,
    }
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
    /// The decimals of its exact value, for all but a quotient.
    exact: Option<u32>,
}

impl Known {
    fn of_range(form: Form, summed: Ratio, low: Ratio, high: Ratio, least: Ratio) -> Known {
        Known { form, summed, low, high, least, exact: Some(form.decimals) }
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
            Kind::Floating(_) => Err(format!(
                "computing with the floating-point item {} with ARITHMETIC\"OSVS\", where Micro Focus stops cutting intermediate \
                 results (HRLHLPDF603S005)",
                p.name
            )),
            _ => Err(format!(
                "computing with {}, which is not a numeric item, with ARITHMETIC\"OSVS\", as Appendix D of IBM VS COBOL for OS/VS \
                 (GC26-3857-3, p. 420) counts an operand with the value of its numeric PICTURE",
                p.name
            )),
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
            let exact = (operator != Operator::Divide).then_some(decimals);
            let k = Known { form: Form { integer: 0, decimals }, summed, low, high, least: Ratio::zero(), exact };
            finished(k, form, s, dmax, is_top, forms)
        }
    }
}

/// `left ** right`: with an integral literal of 1 or more, d1 * op2 decimals and the largest value to that
/// power (p. 420). With others the decimals are dmax, but the appendix does not tell how the value is
/// computed: for an exponent with decimals, below 1 or a data-name it is no product of the base with itself.
fn power(a: Known, right: &Expression, form: &mut Form, s: &Statement, dmax: u32, is_top: bool, forms: &mut Vec<Form>) -> Result<Known, String> {
    let times = match right {
        Expression::Number(n) => n.to_integer().filter(|n| (1..=i128::from(MOST)).contains(n)),
        _ => None,
    };
    let Some(times) = times else {
        return Err("** with an exponent which is not an integral literal from 1 to 30, with ARITHMETIC\"OSVS\": Appendix D of \
                    IBM VS COBOL for OS/VS (GC26-3857-3, p. 420) gives such a power dmax decimals but does not tell how its \
                    value is computed, which for an exponent with decimals, below 1, or known only when the statement runs (a data-name) \
                    is no product of the base with itself"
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
    let decimals = a.form.decimals * times;
    let k = Known { form: Form { integer: 0, decimals }, summed, low, high, least: Ratio::zero(), exact: Some(decimals) };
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
    // No intermediate result: neither Figure 105 nor its 30 digits count, but it is not told how Micro Focus
    // computes more places than those which it keeps of intermediate results.
    if let Some(needed) = direct {
        if most > MICRO_FOCUS || d > MICRO_FOCUS {
            return Err(format!(
                "an operation which stores into the receiver and can have {most} digits before the point and {d} after it, \
                 with ARITHMETIC\"OSVS\": it gives no intermediate result (GC26-3857-3, pp. 419-420), and HRLHLPDF603S005 \
                 tells only that Micro Focus keeps 18 places before and after the point of intermediate results, not how it \
                 computes more"
            ));
        }
        // The receiver gets the result itself: a quotient with the decimals it needs.
        k.form = Form { integer: most, decimals: d.max(needed) };
        *form = k.form;
        k.least = Ratio::scaled(BigInt::from(1), k.form.decimals as i32);
        return Ok(k);
    }
    if most > MICRO_FOCUS || d > MICRO_FOCUS {
        return Err(format!(
            "an intermediate result which can have {most} digits before the point and {d} after it with ARITHMETIC\"OSVS\", \
             where Micro Focus stops cutting them at 18 (HRLHLPDF603S005)"
        ));
    }
    if most + d > MOST {
        if d <= dmax || most + dmax > MOST {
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
        k.form = Form { integer: most, decimals: d };
    }
    *form = k.form;
    forms.push(k.form);
    // "The minimum nonzero value of the digits in this PICTURE" as a divisor.
    k.least = Ratio::scaled(BigInt::from(1), k.form.decimals as i32);
    Ok(k)
}
