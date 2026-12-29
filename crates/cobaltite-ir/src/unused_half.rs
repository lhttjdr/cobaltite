//! [GC] Comparisons in which cobc 3.2 may count the half byte of a packed number which none of its digits uses (measured). `run`,
//! compiled programs and Java end the run there if such a half byte is not zero (`Fault::UnusedHalfCompared`):
//!
//! - Two packed items for which `Number::can_be_refused_compared` holds. cobc drops what does not change an item, as `* 1`, `/ 1` and in
//!   some programs `+ 0`, so [`kept`] looks through it.
//! - A packed item, and ABS, MAX, MIN, MEAN or MEDIAN with a packed argument, whatever their digits: the result is a copy of the argument.
//!
//! A comparison with any other number leaves the half byte out.

use cobaltite_runtime::{Kind, Number, Repr};

use crate::{Expression, Given, NumberFunction, Operator, Place};

/// The packed number in a place.
fn packed(p: &Place) -> Option<&Number> {
    match &*p.kind {
        Kind::Number(n) if matches!(n.repr, Repr::Packed | Repr::UnsignedPacked) => Some(n),
        _ => None,
    }
}

/// Without the operations with a literal which leave the number as it is.
fn kept(e: &Expression) -> &Expression {
    let is = |e: &Expression, value: i32| matches!(e, Expression::Number(n) if n.compare(cobaltite_runtime::Decimal::new(value.into(), 0)).is_eq());
    match e {
        Expression::Binary { operator: Operator::Add, left, right, .. } if is(left, 0) => kept(right),
        Expression::Binary { operator: Operator::Add | Operator::Subtract, left, right, .. } if is(right, 0) => kept(left),
        Expression::Binary { operator: Operator::Multiply, left, right, .. } if is(left, 1) => kept(right),
        Expression::Binary { operator: Operator::Multiply | Operator::Divide, left, right, .. } if is(right, 1) => kept(left),
        _ => e,
    }
}

/// The packed items which cobc compares with their bytes, and whether a function copied them.
fn sources(e: &Expression) -> (Vec<&Place>, bool) {
    use NumberFunction::{Absolute, Maximum, Mean, Median, Minimum};
    match kept(e) {
        Expression::Item(p) => (packed(p).map(|_| p).into_iter().collect(), false),
        Expression::Function(f) if matches!(f.function, Absolute | Maximum | Minimum | Mean | Median) => {
            let of_argument = |g| match g {
                Given::One(e) => sources(e).0,
                // With the subscript ALL: none of them has such a half byte (`every`), but the other side of the comparison can.
                Given::Every(e) => packed(&e.place).map(|_| &e.place).into_iter().collect(),
            };
            (f.numbers.iter().flat_map(of_argument).collect(), true)
        }
        _ => (Vec::new(), false),
    }
}

/// An item with the subscript ALL which has such a half byte, in one of those functions.
fn every(e: &Expression) -> Option<&Place> {
    let Expression::Function(f) = kept(e) else { return None };
    f.numbers.iter().find_map(|g| match g {
        Given::One(e) => every(e),
        Given::Every(e) => packed(&e.place).filter(|n| n.has_unused_half()).map(|_| &e.place),
    })
}

/// Why a comparison is refused before the run: one of its [`compared`] items stands for all of a table (cobc 3.2 does not compile the subscript
/// ALL, so nothing tells what it does with their half bytes).
pub(crate) fn refused(a: &Expression, b: &Expression) -> Option<String> {
    let places = compared(a, b);
    let p = [a, b].into_iter().filter_map(every).find(|p| places.iter().any(|q| std::ptr::eq(*p, *q)))?;
    Some(format!(
        "not supported: comparing a packed number with ABS, MAX, MIN, MEAN or MEDIAN of {} with the subscript ALL, a packed item with an unused half byte: \
         cobc 3.2 does not compile it, so nothing tells whether that half byte counts",
        p.name
    ))
}

/// The items of a comparison of two numbers whose unused half byte has to be zero.
pub fn compared<'e>(a: &'e Expression, b: &'e Expression) -> Vec<&'e Place> {
    let ((x, is_copy), (y, is_other_copy)) = (sources(a), sources(b));
    if x.is_empty() || y.is_empty() {
        return Vec::new();
    }
    if !is_copy && !is_other_copy && !packed(x[0]).zip(packed(y[0])).is_some_and(|(n, m)| n.can_be_refused_compared(m)) {
        return Vec::new();
    }
    x.into_iter().chain(y).filter(|p| packed(p).is_some_and(Number::has_unused_half)).collect()
}
