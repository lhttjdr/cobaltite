//! [MF] The refusals of the external floating-point items which slice 1a does not do: every statement and
//! expression which meets one says so before the statement is built (design/mf-external-floating.md).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::Kind;

use crate::operands::Value;
use crate::syntax::{error, Result};
use crate::{Expression, Operand, Place};

pub(crate) fn is_external_float(kind: &Kind) -> bool {
    matches!(kind, Kind::ExternalFloat(_))
}

pub(crate) fn place_external_float(p: &Place) -> bool {
    is_external_float(&p.kind)
}

pub(crate) fn operand_external_float(operand: &Operand) -> Option<&Place> {
    match operand {
        Operand::Item(p) if place_external_float(p) => Some(p),
        _ => None,
    }
}

pub(crate) fn value_external_float(value: &Value) -> Option<&Place> {
    match value {
        Value::Operand(o) => operand_external_float(o),
        Value::Expression(e) => expression_external_float(e),
        _ => None,
    }
}

pub(crate) fn expression_external_float(e: &Expression) -> Option<&Place> {
    match e {
        Expression::Item(p) if place_external_float(p) => Some(p),
        Expression::Negate(e) => expression_external_float(e),
        Expression::Binary { left, right, .. } => expression_external_float(left).or_else(|| expression_external_float(right)),
        _ => None,
    }
}

pub(crate) fn first_external_float<'a>(places: impl IntoIterator<Item = &'a Place>) -> Option<&'a Place> {
    places.into_iter().find(|p| place_external_float(p))
}

/// Refuses `statement` when any of `places` is an external floating-point item:
/// `not yet: <statement> with the external floating-point item <name>: <why>`.
pub(crate) fn refuse_external_float<'a>(node: &Tree, statement: &str, places: impl IntoIterator<Item = &'a Place>, why: &str) -> Result<()> {
    match first_external_float(places) {
        Some(p) => error(node, format!("not yet: {statement} with the external floating-point item {}: {why}", p.name)),
        None => Ok(()),
    }
}

/// Why arithmetic with an external floating-point item is refused (the page allows it, no precision is told).
pub(crate) const ARITHMETIC: &str =
    "the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float (slice 2)";

/// Why a comparison with an external floating-point item is refused.
pub(crate) const COMPARISON: &str = "no page tells its precision (slice 2)";

/// The refusal which an external floating-point item had before slice 1a at a statement which takes a number,
/// with the picture of its declaration as the message had it.
pub(crate) fn has_picture_refusal(l: &crate::lower::Lowerer, p: &Place) -> String {
    let picture = p.item.and_then(|id| {
        let program = l.owner(p).program;
        program.items.get(id).and_then(|item| item.picture.as_ref()).map(|picture| picture.text.clone())
    });
    let picture = picture.unwrap_or_else(|| match &*p.kind {
        Kind::ExternalFloat(ef) => ef.picture(),
        _ => String::new(),
    });
    format!("not supported: {} has the picture {picture}", p.name)
}

/// Whether an external floating-point picture has an actual decimal point in a program with DECIMAL-POINT IS COMMA:
/// no page tells whether its point byte is a comma (docs/evidence/README.md#mf-external-floating-point).
pub(crate) fn comma_point(picture: &cobaltite_semantics::Picture, comma_is_point: bool) -> bool {
    comma_is_point && picture.category == cobaltite_semantics::Category::ExternalFloat && (picture.text.contains('.') || picture.text.contains(','))
}

/// The refusal of that picture at the item `name`.
pub(crate) fn comma_point_refusal(name: &str) -> String {
    format!("not yet: {name} is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)")
}

impl crate::lower::Lowerer<'_> {
    /// The name of an external floating-point item which an identifier in `node` stands for, if any.
    pub(crate) fn external_float_mentioned(&self, node: &Rc<Tree>) -> Option<String> {
        let mut stack = vec![node.clone()];
        while let Some(n) = stack.pop() {
            if matches!(n.name(), Some("identifier" | "qualifiedDataName")) {
                match self.value(&n) {
                    Ok(Value::Operand(o)) => {
                        if let Some(p) = operand_external_float(&o) {
                            return Some(p.name.clone());
                        }
                    }
                    Ok(Value::Expression(e)) => {
                        if let Some(p) = expression_external_float(&e) {
                            return Some(p.name.clone());
                        }
                    }
                    _ => {}
                }
            }
            stack.extend(n.children().iter().cloned());
        }
        None
    }
}
