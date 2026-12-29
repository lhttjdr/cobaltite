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

/// A packed item of a comparison.
struct Source<'e> {
    place: &'e Place,
    /// It stands for all items of a table, by the subscript ALL.
    is_every: bool,
}

/// The packed items which cobc compares with their bytes, and whether a function copied them.
fn sources(e: &Expression) -> (Vec<Source<'_>>, bool) {
    use NumberFunction::{Absolute, Maximum, Mean, Median, Minimum};
    let source = |place, is_every| packed(place).map(|_| Source { place, is_every }).into_iter().collect::<Vec<_>>();
    match kept(e) {
        Expression::Item(p) => (source(p, false), false),
        Expression::Function(f) if matches!(f.function, Absolute | Maximum | Minimum | Mean | Median) => {
            let of_argument = |g| match g {
                Given::One(e) => sources(e).0,
                Given::Every(e) => source(&e.place, true),
            };
            (f.numbers.iter().flat_map(of_argument).collect(), true)
        }
        _ => (Vec::new(), false),
    }
}

/// The items of a comparison of two numbers whose unused half byte cobc may count.
fn counted<'e>(a: &'e Expression, b: &'e Expression) -> Vec<Source<'e>> {
    let ((x, is_copy), (y, is_other_copy)) = (sources(a), sources(b));
    if x.is_empty() || y.is_empty() {
        return Vec::new();
    }
    if !is_copy && !is_other_copy && !packed(x[0].place).zip(packed(y[0].place)).is_some_and(|(n, m)| n.can_be_refused_compared(m)) {
        return Vec::new();
    }
    x.into_iter().chain(y).filter(|s| packed(s.place).is_some_and(Number::has_unused_half)).collect()
}

/// Why a comparison is refused before the run: one of its [`counted`] items stands for all of a table (cobc 3.2 does not compile the subscript
/// ALL, so nothing tells what it does with their half bytes).
pub(crate) fn refused(a: &Expression, b: &Expression) -> Option<String> {
    let first = counted(a, b).into_iter().find(|s| s.is_every)?;
    Some(format!(
        "not supported: comparing a packed number with ABS, MAX, MIN, MEAN or MEDIAN of {} with the subscript ALL, a packed item with an unused half byte: \
         cobc 3.2 does not compile it, so nothing tells whether that half byte counts",
        first.place.name
    ))
}

/// The items of a comparison of two numbers whose unused half byte has to be zero. None has the subscript ALL: see [`refused`].
pub fn compared<'e>(a: &'e Expression, b: &'e Expression) -> Vec<&'e Place> {
    counted(a, b).into_iter().map(|s| s.place).collect()
}
