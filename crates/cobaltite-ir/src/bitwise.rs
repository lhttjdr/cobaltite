//! [MF] The bitwise operators of arithmetic expressions: B-AND, B-OR, B-XOR, B-EXOR and B-NOT (HRLHLPDF603S002).
//!
//! They "can only be used in any arithmetic expressions with COMP-5, COMP-X or numeric literal operands". The smaller operand
//! is moved to an item of the size and type of the larger one, so its value counts and not the order of its bytes: each of them
//! is computed from the values, as a [`NumberCall`]. The size matters for B-NOT, which is an exclusive OR with all bits of "a
//! temporary data item the size of the largest item used", and for a literal or a computed value which is larger than that.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Form, Kind};
use cobaltite_semantics::Usage;

use crate::lower::Lowerer;
use crate::operands::{computes, decimals, shape};
use crate::rules::most_digits;
use crate::syntax::{error, nodes, refused_point, unsupported, upper, Result};
use crate::*;

const PAGE: &str = "HRLHLPDF603S002";

/// B-NOT with its operand.
pub(crate) fn is_not(node: &Rc<Tree>) -> bool {
    node.is_node_named("base") && nodes(node).first().is_some_and(|n| n.is_node_named("bNOT"))
}

/// Which numbers an operand of a bitwise operator can be: not above this.
fn largest(e: &Expression) -> u128 {
    match e {
        Expression::Number(n) => n.to_integer().map_or(u128::MAX, i128::unsigned_abs),
        Expression::Item(p) => all_bits(p),
        Expression::Function(f) => match (f.function, &f.numbers[..]) {
            (NumberFunction::Bits(operator), [Given::One(a), Given::One(b), size @ ..]) => {
                let most = operator.largest(largest(a), largest(b));
                size.iter().fold(most, |most, s| if let Given::One(s) = s { most.min(largest(s)) } else { most })
            }
            _ => below(f.form),
        },
        Expression::Negate(e) => largest(e),
        Expression::Binary { form, .. } | Expression::Value(form) => below(*form),
        Expression::Float(_) => u128::MAX,
    }
}

/// The largest number with these digits.
fn below(form: Form) -> u128 {
    10u128.checked_pow(form.integer).map_or(u128::MAX, |n| n - 1)
}

/// The number whose bits are all those of an item of up to 8 bytes.
fn all_bits(p: &Place) -> u128 {
    all_of(p.size as u64)
}

fn all_of(bytes: u64) -> u128 {
    u128::MAX >> (128 - 8 * bytes.clamp(1, 8))
}

/// The bytes of the temporary item which has the value of an operand: those of an item, and of the largest item which a bitwise
/// operator used. `None` where no page tells them: for literals, also one which is larger than the item with it, and for what
/// other operators compute.
fn bytes_of(e: &Expression) -> Option<u64> {
    match e {
        Expression::Item(p) => Some(p.size as u64),
        Expression::Function(f) => match (f.function, &f.numbers[..]) {
            (NumberFunction::Bits(_), [Given::One(a), Given::One(b), ..]) => match (bytes_of(a), bytes_of(b)) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (Some(bytes), None) if fits(b, bytes) => Some(bytes),
                (None, Some(bytes)) if fits(a, bytes) => Some(bytes),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// The bytes of the largest item which an expression uses anywhere: a computed operand has no item of its own, so its value counts
/// if this has room for it. `None` if there are only literals.
fn bytes_used(e: &Expression) -> Option<u64> {
    match e {
        Expression::Item(p) => Some(p.size as u64),
        Expression::Function(f) => f.numbers.iter().filter_map(|n| if let Given::One(e) = n { bytes_used(e) } else { None }).max(),
        Expression::Negate(e) => bytes_used(e),
        Expression::Binary { left, right, .. } => bytes_used(left).max(bytes_used(right)),
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => None,
    }
}

/// Whether it is of literals alone and within an item of so many bytes.
fn fits(e: &Expression, bytes: u64) -> bool {
    is_of_literals(e) && largest(e) <= all_of(bytes)
}

fn is_of_literals(e: &Expression) -> bool {
    match e {
        Expression::Number(_) => true,
        Expression::Function(f) => matches!(f.function, NumberFunction::Bits(_)) && f.numbers.iter().all(|n| matches!(n, Given::One(e) if is_of_literals(e))),
        _ => false,
    }
}

impl Lowerer<'_> {
    /// Operands with an operator of one level between them, computed from left to right (HRLHLPDF603U007).
    pub(crate) fn bitwise(&self, node: &Rc<Tree>, operator: BitOperator) -> Result<Expression> {
        self.has_bitwise(node)?;
        let mut all = nodes(node).into_iter();
        let Some(first) = all.next() else { return unsupported(node) };
        let mut out = self.bits_of_operand(&first)?;
        for n in all {
            let right = self.bits_of_operand(&n)?;
            // The higher bits of AND are 0 in any size. A computed value is looked at when the program has it: see `bits`.
            let bytes = bytes_used(&out).max(bytes_used(&right));
            let is_beyond = |e: &Expression| operator != BitOperator::And && is_of_literals(e) && bytes.is_some_and(|bytes| !fits(e, bytes));
            if is_beyond(&out) || is_beyond(&right) {
                return self.size_unknown(node, &format!("{}, with a literal which is larger than the items", upper(node)));
            }
            out = self.bits(operator, out, right);
        }
        Ok(out)
    }

    /// B-NOT, of `atom`: an item, or the result of bitwise operators, which has the size of "the largest item used".
    pub(crate) fn bitwise_not(&self, node: &Rc<Tree>, atom: &Rc<Tree>) -> Result<Expression> {
        self.has_bitwise(node)?;
        if atom.is_node_named("base") {
            return self.two_unary(node);
        }
        let operand = self.bits_of_operand(atom)?;
        let Some(bytes) = bytes_of(&operand) else {
            return self.size_unknown(node, &format!("B-NOT of {}", upper(atom)));
        };
        let all = Expression::Number(Decimal::new(all_of(bytes) as i128, 0));
        Ok(self.bits(BitOperator::ExclusiveOr, operand, all))
    }

    fn size_unknown<T>(&self, node: &Rc<Tree>, what: &str) -> Result<T> {
        let place = format!("not supported: {what}, as its result has the size of the largest item used, and no page tells the size of a literal or of a computed value ({PAGE})");
        error(node, refused_point(cobaltite_rules::unspecified::registry().decide("UAR017", &self.program.settings.rules.unspecified), &place))
    }

    /// B-NOT before or after another unary operator. The table of what may follow what has only an operand and "(" after a
    /// unary operator; the managed syntax, which is not executed, has more.
    pub(crate) fn two_unary<T>(&self, node: &Rc<Tree>) -> Result<T> {
        self.has_bitwise(node)?;
        error(node, format!("{}: a unary operator cannot follow another one (HRLHLPDF603S003)", upper(node)))
    }

    fn has_bitwise(&self, node: &Rc<Tree>) -> Result<()> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return unsupported(node);
        }
        if self.rules.precision == cobaltite_rules::Precision::OsVs {
            return error(
                node,
                "not supported: a bitwise operator with ARITHMETIC\"OSVS\", as OS/VS COBOL has none, and Appendix D of IBM VS COBOL for OS/VS \
                 (GC26-3857-3) does not tell the places of its result",
            );
        }
        Ok(())
    }

    fn bits(&self, operator: BitOperator, left: Expression, right: Expression) -> Expression {
        // With an operand which can be larger than the largest item used, the third number is the largest value of that item.
        let room = bytes_used(&left).max(bytes_used(&right)).map(all_of).filter(|&room| largest(&left).max(largest(&right)) > room);
        let most = operator.largest(largest(&left), largest(&right)).min(room.unwrap_or(u128::MAX));
        let form = Form { integer: (most.to_string().len() as u32).min(most_digits(&self.rules)), decimals: 0 };
        let room = room.map(|room| Expression::Number(Decimal::new(room as i128, 0)));
        let numbers = [Some(left), Some(right), room].into_iter().flatten().map(Given::One).collect();
        Expression::Function(Box::new(NumberCall { function: NumberFunction::Bits(operator), text: None, numbers, texts: Vec::new(), form, copies: Vec::new() }))
    }

    /// An operand, if its bits are told: an integer without a sign. One which is computed can still be below zero, which is found
    /// when it is (UAR016).
    fn bits_of_operand(&self, node: &Rc<Tree>) -> Result<Expression> {
        let mut e = self.raw(node)?;
        self.operands_have_bits(&e, node)?;
        match &e {
            Expression::Number(n) if n.is_negative() => return self.signed_bits(node),
            Expression::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.signed) => return self.signed_bits(node),
            Expression::Negate(_) => return self.signed_bits(node),
            _ => {}
        }
        if self.may_have_decimals(&e) {
            let place = format!("not supported: {} as an operand of a bitwise operator, as it may have decimals or has P in its picture, and no page tells its bits ({PAGE})", upper(node));
            return error(node, refused_point(cobaltite_rules::unspecified::registry().decide("UAR018", &self.program.settings.rules.unspecified), &place));
        }
        shape(&mut e, 0, most_digits(&self.rules));
        self.host_arithmetic(&e, node)?;
        Ok(e)
    }

    fn signed_bits<T>(&self, node: &Rc<Tree>) -> Result<T> {
        let place = format!(
            "not supported: {} as an operand of a bitwise operator, as it has a sign, and no page tells whether the item which it is moved to has one ({PAGE})",
            upper(node)
        );
        error(node, refused_point(cobaltite_rules::unspecified::registry().decide("UAR016", &self.program.settings.rules.unspecified), &place))
    }

    /// An item with P has none, but its bytes do not have the bits of its value.
    fn may_have_decimals(&self, e: &Expression) -> bool {
        fn is_scaled(e: &Expression) -> bool {
            match e {
                Expression::Item(p) => matches!(&*p.kind, Kind::Number(n) if n.scale != 0),
                Expression::Float(_) => true,
                Expression::Negate(e) => is_scaled(e),
                // A power below zero is a quotient.
                Expression::Binary { operator: Operator::Power, right, .. } if !is_natural(right) => true,
                Expression::Binary { left, right, .. } => is_scaled(left) || is_scaled(right),
                Expression::Number(_) | Expression::Value(_) | Expression::Function(_) => false,
            }
        }
        /// Whether it is never below zero.
        fn is_natural(e: &Expression) -> bool {
            match e {
                Expression::Number(n) => !n.is_negative(),
                Expression::Item(p) => matches!(&*p.kind, Kind::Number(n) if !n.signed),
                Expression::Function(f) => matches!(f.function, NumberFunction::Bits(_)),
                Expression::Binary { operator: Operator::Add | Operator::Multiply | Operator::Power, left, right, .. } => is_natural(left) && is_natural(right),
                _ => false,
            }
        }
        decimals(e) > 0 || computes(e, &[Operator::Divide]) || is_scaled(e)
    }

    /// Only COMP-5 and COMP-X items and numeric literals, also where the operand is computed from them.
    fn operands_have_bits(&self, e: &Expression, node: &Rc<Tree>) -> Result<()> {
        let no = |what: String| error(node, format!("{what} is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals ({PAGE})"));
        match e {
            Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => Ok(()),
            Expression::Function(f) if matches!(f.function, NumberFunction::Bits(_)) => Ok(()),
            Expression::Function(_) => no(format!("{}, a function,", upper(node))),
            Expression::Negate(e) => self.operands_have_bits(e, node),
            Expression::Binary { left, right, .. } => {
                self.operands_have_bits(left, node)?;
                self.operands_have_bits(right, node)
            }
            Expression::Item(p) => {
                let usage = p.item.map(|i| &self.owner(p).program.items[i].usage);
                let name = match usage {
                    // BINARY-LONG and the like are "equivalent to specifying USAGE IS COMP-5" (HRLHLHPDF40Q).
                    Some(Usage::NativeBinary | Usage::CompX) => None,
                    Some(u @ Usage::Other(text)) if u.as_native(p.size as u64).is_some() || text.starts_with("COMP-5") || text.starts_with("COMPUTATIONAL-5") => None,
                    Some(Usage::Other(text)) => Some(text.clone()),
                    Some(Usage::Display) => Some("DISPLAY".into()),
                    Some(Usage::Binary) => Some("COMP".into()),
                    Some(Usage::Packed) => Some("COMP-3".into()),
                    Some(Usage::Float) => Some("COMP-1".into()),
                    Some(Usage::Double | Usage::Decimal) => Some("COMP-2".into()),
                    Some(Usage::Unpacked) => Some("COMP".into()),
                    Some(other) => Some(format!("{other:?}").to_uppercase()),
                    None => return no(p.name.clone()),
                };
                if let Some(usage) = name {
                    return no(format!("{}, of USAGE {usage},", p.name));
                }
                if p.size > 8 {
                    return error(node, format!("not supported: {}, an item of {} bytes, as an operand of a bitwise operator, which Cobaltite computes with up to 8 bytes", p.name, p.size));
                }
                Ok(())
            }
        }
    }
}
