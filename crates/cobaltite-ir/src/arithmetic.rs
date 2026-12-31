//! How numbers are computed and compared, which only depends on the rules and the
//! expressions. The interpreter and compiled programs decide it with these, so that both
//! compute in the same way.

use cobaltite_runtime::Kind;

use crate::{Expression, Precision, Rules, Store};

/// Which kind of [`Arithmetic`](cobaltite_runtime::Arithmetic) numbers are kept in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numbers {
    /// [`Forty`](cobaltite_runtime::Forty), for Micro Focus.
    Forty,
    /// [`Exact`](cobaltite_runtime::Exact), for GnuCOBOL.
    Exact,
    /// [`Float`](cobaltite_runtime::Float), for IBM if something is in floating point.
    Float,
    /// [`Decimal`](cobaltite_runtime::Decimal), with the digits of the forms.
    Decimal,
}

/// For COMPUTE and the other arithmetic statements, but DIVIDE with REMAINDER.
pub fn computed_with(rules: &Rules, value: &Expression, stores: &[Store]) -> Numbers {
    if rules.precision == Precision::Forty {
        Numbers::Forty
    } else if rules.is_exact() {
        Numbers::Exact
    } else if value.is_float() || stores.iter().any(|s| s.to.is_float()) {
        Numbers::Float
    } else {
        Numbers::Decimal
    }
}

/// For DIVIDE with REMAINDER: `None` where intermediate results are limited, and it is
/// computed with [`Decimal`](cobaltite_runtime::Decimal) in a way of its own.
pub fn divided_with(rules: &Rules) -> Option<Numbers> {
    if rules.precision == Precision::Forty {
        Some(Numbers::Forty)
    } else if rules.is_exact() {
        Some(Numbers::Exact)
    } else {
        None
    }
}

/// How the value of an expression is found where it cannot need more digits than a
/// [`Decimal`](cobaltite_runtime::Decimal) has, such as a subscript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evaluated {
    /// It is the literal.
    Literal,
    /// The number in an item which is not in floating point.
    Item,
    /// Computed with these, and then made a decimal again.
    With(Numbers),
}

/// What the value of an item in floating point is computed with, as [`evaluated_with`] has it.
pub fn floating_with(rules: &Rules) -> Numbers {
    if rules.precision == Precision::Forty {
        Numbers::Forty
    } else if rules.is_exact() {
        Numbers::Exact
    } else {
        Numbers::Float
    }
}

pub fn evaluated_with(rules: &Rules, e: &Expression) -> Evaluated {
    match e {
        Expression::Number(_) | Expression::Float(_) => Evaluated::Literal,
        Expression::Item(p) if !matches!(&*p.kind, Kind::Floating(_) | Kind::ExternalFloat(_)) => Evaluated::Item,
        Expression::Item(_) => Evaluated::With(floating_with(rules)),
        _ if rules.precision == Precision::Forty => Evaluated::With(Numbers::Forty),
        _ if rules.is_exact() => Evaluated::With(Numbers::Exact),
        _ if e.is_float() => Evaluated::With(Numbers::Float),
        _ => Evaluated::With(Numbers::Decimal),
    }
}

/// How two numbers are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordered {
    /// One of them is in floating point and the other one is in floating point too or has
    /// decimals, for GnuCOBOL: as `compare_floating` does. The literal is always the second one.
    Floating,
    /// Both are computed with these.
    With(Numbers),
    /// Both are [evaluated](evaluated_with).
    Evaluated,
}

pub fn ordered_with(rules: &Rules, a: &Expression, b: &Expression) -> Ordered {
    if is_floating_order(rules, a, b) {
        return Ordered::Floating;
    }
    let is_simple = |e: &Expression| match e {
        Expression::Item(p) => !matches!(&*p.kind, Kind::Floating(_) | Kind::ExternalFloat(_)),
        _ => matches!(e, Expression::Number(_)),
    };
    let both_simple = is_simple(a) && is_simple(b);
    if rules.precision == Precision::Forty && !both_simple {
        Ordered::With(Numbers::Forty)
    } else if rules.is_exact() && !both_simple {
        Ordered::With(Numbers::Exact)
    } else if rules.is_limited() && (a.is_float() || b.is_float()) {
        Ordered::With(Numbers::Float)
    } else {
        Ordered::Evaluated
    }
}

/// How two items or literals compare if one of them is in floating point.
/// It does not have to be the same as another one, nor as a number with
/// decimals. Those with none are compared as usual, and so is all which
/// is computed. Those of IBM are compared as they are.
fn is_floating_order(rules: &Rules, a: &Expression, b: &Expression) -> bool {
    if !rules.is_exact() {
        return false;
    }
    let is_floating = |e: &Expression| matches!(e, Expression::Item(p) if p.is_float());
    let has_decimals = |e: &Expression| match e {
        Expression::Number(n) => n.scale > 0,
        Expression::Item(p) => matches!(&*p.kind, Kind::Number(n) if n.scale > 0),
        _ => false,
    };
    let is_meant = |e| is_floating(e) || has_decimals(e);
    (is_floating(a) || is_floating(b)) && is_meant(a) && is_meant(b)
}
