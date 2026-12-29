//! [MF] Boolean expressions of bit data items and boolean literals: COMPUTE (format 2, HRLHLHPDF809), conditions, EVALUATE
//! (HRLHLHPDF903) and the functions BOOLEAN-OF-INTEGER (HRLHLHPDF910) and INTEGER-OF-BOOLEAN (HRLHLHPDF911).
//!
//! The operators are those of `bitwise.rs` (HRLHLPDF603S002), in the same order (HRLHLPDF603U007), here position by position. A
//! boolean value is its characters 0 and 1, as [`Operand`]: an item, a literal, or a [`TextCall`] which gives them, so that what
//! executes a function of characters executes it too.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::calls::{BOOLEAN_OF_ZERO, MOST_POSITIONS};
use cobaltite_runtime::{charset, Form};

use crate::functions::function_in;
use crate::lower::Lowerer;
use crate::national::DbcsLiteral;
use crate::operands::Value;
use crate::rules::most_digits;
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Part as Word, Result};
use crate::*;

/// How many boolean positions a value has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Positions {
    Fixed(usize),
    /// BOOLEAN-OF-INTEGER whose argument-2 is an item: known when it is executed.
    Varying,
    /// ZERO, or ALL with a boolean literal: those of what it is with.
    Any,
}

impl Positions {
    pub(crate) fn told(self) -> String {
        match self {
            Positions::Fixed(n) => n.to_string(),
            Positions::Varying | Positions::Any => "a varying number of".into(),
        }
    }
}

/// A boolean value, as a part of an expression.
struct Boolean {
    operand: Operand,
    /// Whether anything in it is boolean, and not only ZERO, which can be a number too.
    is_sure: bool,
}

/// The function which gives boolean characters.
fn call(function: TextFunction, arguments: Vec<Operand>, numbers: Vec<Expression>) -> Operand {
    let arguments = arguments.into_iter().map(Given::One).collect();
    Operand::Function(Box::new(TextCall { function, arguments, numbers, part: None, is_national: false }))
}

/// Whether it is what a boolean expression or BOOLEAN-OF-INTEGER gives.
pub(crate) fn is_boolean_call(operand: &Operand) -> bool {
    matches!(operand, Operand::Function(f) if matches!(f.function, TextFunction::Boolean(_) | TextFunction::BooleanOfInteger { .. }))
}

/// The positions of a boolean value; `None` for anything else. `is_literal`: a text is a boolean literal.
pub(crate) fn positions(operand: &Operand, is_literal: bool) -> Option<Positions> {
    match operand {
        Operand::Item(p) => match &*p.kind {
            Kind::Bits(b) => Some(Positions::Fixed(usize::from(b.length))),
            _ => None,
        },
        Operand::Text(t) if is_literal => Some(Positions::Fixed(t.len())),
        Operand::Figurative(Figurative::All(_)) if is_literal => Some(Positions::Any),
        Operand::Figurative(Figurative::Zero) => Some(Positions::Any),
        Operand::Function(f) => match (f.function, &f.numbers[..]) {
            // "The number of boolean positions in the largest boolean item referenced in the expression" (HRLHLHPDF809).
            (TextFunction::Boolean(_), _) => f.arguments.iter().try_fold(Positions::Fixed(0), |most, a| {
                let Given::One(a) = a else { return None };
                Some(match (most, positions(a, true)?) {
                    (Positions::Fixed(a), Positions::Fixed(b)) => Positions::Fixed(a.max(b)),
                    _ => Positions::Varying,
                })
            }),
            (TextFunction::BooleanOfInteger { .. }, [_, length]) => Some(match constant(length) {
                Some(n) => Positions::Fixed(n as usize),
                None => Positions::Varying,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// The value of an integer literal.
fn constant(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) => n.to_integer(),
        Expression::Negate(e) => constant(e).map(|n| -n),
        _ => None,
    }
}

/// Whether there is a B-NOT in an expression. One in the arguments of a function is of another expression.
fn has_not(node: &Tree) -> bool {
    let is_function = |c: &Tree| matches!(c.name(), Some("function" | "functionWithoutKeyword"));
    node.children().iter().any(|c| c.is_node() && !is_function(c) && (c.is_node_named("bNOT") || has_not(c)))
}

/// The characters 0 or 1 of ALL, for so many positions.
fn repeated(characters: &[u8], positions: usize) -> Operand {
    Operand::Text(characters.iter().copied().cycle().take(positions).collect())
}

impl Lowerer<'_> {
    // -- expressions -------------------------------------------------------------

    /// A bit data item, a boolean literal, or what a boolean expression gives, and whether it is a literal; `None` if it is
    /// something else.
    pub(crate) fn boolean_operand(&self, node: &Rc<Tree>) -> Result<Option<(Operand, DbcsLiteral)>> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(None);
        }
        if let Some(value) = self.bit_value(node)? {
            return Ok(Some(value));
        }
        if !matches!(node.name(), Some("arithmeticExpression" | "nested")) {
            return Ok(None);
        }
        let Some(value) = self.boolean_in(node, has_not(node))?.filter(|b| b.is_sure) else { return Ok(None) };
        let is_literal = matches!(&value.operand, Operand::Text(_) | Operand::Figurative(_));
        Ok(Some((value.operand, if is_literal { DbcsLiteral::Boolean } else { DbcsLiteral::No })))
    }

    /// The boolean value of an expression, or a part of one; `None` if nothing in it is boolean. `literal`: argument-2 of
    /// BOOLEAN-OF-INTEGER has to be a literal in it (HRLHLHPDF910).
    fn boolean_in(&self, node: &Rc<Tree>, literal: bool) -> Result<Option<Boolean>> {
        let operator = match node.name().unwrap_or_default() {
            "arithmeticExpression" | "nested" => return self.boolean_in(&only(node)?, literal),
            "bitwiseInclusiveDisjunction" => BitOperator::Or,
            "bitwiseExclusiveDisjunction" => BitOperator::ExclusiveOr,
            "bitwiseConjunction" => BitOperator::And,
            "base" => {
                let all = nodes(node);
                let [sign, atom] = all.as_slice() else { return Ok(None) };
                if !sign.is_node_named("bNOT") {
                    return Ok(None);
                }
                let value = self.boolean_in(atom, literal)?;
                if value.is_some() && atom.is_node_named("base") {
                    return self.two_unary(node);
                }
                return Ok(value.map(|b| Boolean { operand: self.boolean_not(b.operand), is_sure: b.is_sure }));
            }
            "zeroAtom" => return Ok(Some(Boolean { operand: Operand::Figurative(Figurative::Zero), is_sure: false })),
            // Other operators, which have two operands.
            "expression" | "term" | "factor" | "shifted" => return Ok(None),
            _ => {
                if let Some(operand) = self.boolean_function(node, literal)? {
                    return Ok(Some(Boolean { operand, is_sure: true }));
                }
                return Ok(self.bit_value(node)?.map(|(operand, _)| Boolean { operand, is_sure: true }));
            }
        };
        let mut all = Vec::new();
        for n in nodes(node) {
            all.push((self.boolean_in(&n, literal)?, n));
        }
        if !all.iter().any(|(b, _)| b.as_ref().is_some_and(|b| b.is_sure)) {
            return Ok(None);
        }
        let mut out: Option<Boolean> = None;
        for (b, n) in all {
            let Some(b) = b else {
                return error(
                    &n,
                    format!(
                        "{} cannot be with a boolean operand: the operands of B-AND, B-OR, B-XOR and B-NOT are COMP-5 and COMP-X items and numeric \
                         literals (HRLHLPDF603S002), or all boolean (HRLHLHPDF809)",
                        upper(&n)
                    ),
                );
            };
            out = Some(match out {
                None => b,
                Some(before) => Boolean { operand: self.boolean_of_two(operator, before.operand, b.operand, node)?, is_sure: true },
            });
        }
        Ok(out)
    }

    /// B-NOT of a boolean value: an exclusive OR with ones.
    fn boolean_not(&self, operand: Operand) -> Operand {
        let one = charset::local(b'1');
        match operand {
            Operand::Figurative(Figurative::Zero) => Operand::Figurative(Figurative::All(vec![one])),
            Operand::Figurative(Figurative::All(t)) => {
                Operand::Figurative(Figurative::All(t.iter().map(|&c| if c == one { charset::local(b'0') } else { one }).collect()))
            }
            operand => match positions(&operand, true) {
                Some(Positions::Fixed(n)) => call(TextFunction::Boolean(BitOperator::ExclusiveOr), vec![operand, repeated(&[one], n)], Vec::new()),
                _ => unreachable!("argument-2 of BOOLEAN-OF-INTEGER is a literal with B-NOT"),
            },
        }
    }

    fn boolean_of_two(&self, operator: BitOperator, left: Operand, right: Operand, node: &Rc<Tree>) -> Result<Operand> {
        let of = |o: &Operand| positions(o, true).expect("a boolean value");
        let all = |o: Operand, n: usize| match o {
            Operand::Figurative(Figurative::All(t)) => repeated(&t, n),
            Operand::Figurative(_) => repeated(&[charset::local(b'0')], n),
            other => other,
        };
        let (a, b) = (of(&left), of(&right));
        let (left, right) = match (a, b) {
            (Positions::Fixed(n), Positions::Any) | (Positions::Any, Positions::Fixed(n)) => (all(left, n), all(right, n)),
            (Positions::Any, _) | (_, Positions::Any) => {
                return error(
                    node,
                    format!(
                        "not supported: {}, as ALL and ZERO have the length of the operand which they are with, and none here has one which is known \
                         before the program runs (HRLHLHPDF809)",
                        upper(node)
                    ),
                )
            }
            _ => {
                if a != b || a == Positions::Varying {
                    let place = format!("not supported: {}, a boolean expression with operands of {} and {} positions", upper(node), a.told(), b.told());
                    if let Err(text) = self.decide("UDT070", &place) {
                        return error(node, text);
                    }
                }
                (left, right)
            }
        };
        Ok(call(TextFunction::Boolean(operator), vec![left, right], Vec::new()))
    }

    // -- COMPUTE -----------------------------------------------------------------

    /// COMPUTE of a boolean expression: "the value of boolean-expression-1 is moved to the storage area of each identifier-2 in
    /// turn, by the rules of MOVE" (HRLHLHPDF809, general rules of format 2). `false` if it is the arithmetic one.
    pub(crate) fn compute_boolean(&mut self, s: &Rc<Tree>) -> Result<bool> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(false);
        }
        let Some(expression) = s.child_named("arithmeticExpression") else { return Ok(false) };
        let (mut receivers, mut is_rounded) = (Vec::new(), false);
        for p in parts(s) {
            match p {
                Word::Node(n) if matches!(n.name(), Some("identifier" | "qualifiedDataName")) => {
                    let place = self.bits_place(&n)?;
                    receivers.push((n, place));
                }
                Word::Node(_) => break,
                Word::Word(w) => is_rounded |= w == "ROUNDED",
            }
        }
        let value = self.boolean_in(&expression, has_not(&expression))?;
        let is_boolean = value.as_ref().is_some_and(|b| b.is_sure);
        let Some(first) = receivers.iter().find_map(|(_, p)| p.as_ref().map(|p| p.name.clone())) else {
            if !is_boolean {
                return Ok(false);
            }
            let Some((node, _)) = receivers.first() else { return unsupported(s) };
            return error(node, format!("{} is no boolean data item, which a COMPUTE of a boolean expression has to have there (HRLHLHPDF809)", upper(node)));
        };
        let Some(value) = value else {
            return error(&expression, format!("{} is no boolean expression, which COMPUTE has to have for {first}, a bit data item (HRLHLHPDF809)", upper(&expression)));
        };
        if is_rounded || ["onSizeError", "notOnSizeError"].iter().any(|n| s.has_child(n)) {
            return error(s, "ROUNDED and SIZE ERROR are of the arithmetic COMPUTE, not of that of a boolean expression (HRLHLHPDF809)");
        }
        if matches!(value.operand, Operand::Figurative(Figurative::All(_))) && is_boolean {
            return error(&expression, "the boolean expression of a COMPUTE cannot be solely an ALL literal (HRLHLHPDF809)");
        }
        let mut to = Vec::new();
        for (node, place) in receivers {
            match place {
                Some(place) => to.push(place),
                None => return error(&node, format!("{} is no boolean data item, which a COMPUTE of a boolean expression has to have there (HRLHLHPDF809)", upper(&node))),
            }
        }
        self.add(Operation::Move { from: value.operand, to }, s);
        Ok(true)
    }

    // -- conditions --------------------------------------------------------------

    /// A boolean value of one position as a condition: "if BIT-ITEM" is true for B"1" (HHPTCHPTIP05); in EVALUATE too, with
    /// TRUE or FALSE (HRLHLHPDF903). `None` if it is not boolean, or has another length.
    pub(crate) fn boolean_condition(&self, (operand, literal): &(Operand, DbcsLiteral)) -> Option<Condition> {
        let is_one = positions(operand, *literal == DbcsLiteral::Boolean) == Some(Positions::Fixed(1));
        is_one.then(|| Condition::Texts(operand.clone(), Relation::Equal, Operand::Text(vec![charset::local(b'1')])))
    }

    /// The same where a condition is written: the name of a bit data item, or a boolean expression.
    pub(crate) fn written_boolean_condition(&self, node: &Rc<Tree>, value: &(Operand, DbcsLiteral)) -> Result<Condition> {
        match self.boolean_condition(value) {
            Some(c) => Ok(c),
            None => error(
                node,
                format!("{} is no condition: of boolean data items and expressions only one of one position is (HHPTCHPTIP05, HRLHLHPDF903)", upper(node)),
            ),
        }
    }

    /// The two operands of a comparison of different lengths, each with zeros after it, where neither is an item, which is
    /// compared so already.
    pub(crate) fn same_positions(&self, a: Operand, b: Operand) -> (Operand, Operand) {
        if [&a, &b].iter().any(|o| matches!(o, Operand::Item(_))) {
            return (a, b);
        }
        let zeros = repeated(&[charset::local(b'0')], MOST_POSITIONS as usize);
        let wide = |o: Operand| call(TextFunction::Boolean(BitOperator::Or), vec![o, zeros.clone()], Vec::new());
        (wide(a), wide(b))
    }

    // -- functions ---------------------------------------------------------------

    /// What FUNCTION BOOLEAN-OF-INTEGER gives, if `node` is that; `literal`: see [`boolean_in`](Self::boolean_in).
    pub(crate) fn boolean_function(&self, node: &Rc<Tree>, literal: bool) -> Result<Option<Operand>> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(None);
        }
        let mut named = node.clone();
        while matches!(named.name(), Some("operand" | "sending" | "identifierAtom" | "arithmeticExpression")) {
            let Ok(inner) = only(&named) else { return Ok(None) };
            named = inner;
        }
        let name = function_in(&named).and_then(|f| f.child_named("function")).and_then(|f| f.child_named("functionName"));
        if !name.is_some_and(|n| upper(&n) == "BOOLEAN-OF-INTEGER") {
            return Ok(None);
        }
        self.takes_boolean.set(Some(literal));
        let value = self.value(&named);
        self.takes_boolean.set(None);
        match value? {
            Value::Operand(operand) if is_boolean_call(&operand) => Ok(Some(operand)),
            _ => unsupported(node),
        }
    }

    /// FUNCTION BOOLEAN-OF-INTEGER (argument-1 argument-2) (HRLHLHPDF910).
    pub(crate) fn boolean_of_integer(&self, node: &Rc<Tree>, arguments: &[Rc<Tree>]) -> Result<Value> {
        let Some(literal) = self.takes_boolean.take() else {
            return error(
                node,
                format!(
                    "not supported: {} here, as it gives a boolean item of USAGE BIT (HRLHLHPDF910), and Cobaltite executes bit data items only in {}",
                    text_of(node),
                    crate::bits::EXECUTED
                ),
            );
        };
        const NAME: &str = "BOOLEAN-OF-INTEGER";
        let [first, second] = arguments else { return error(node, format!("{NAME} needs 2 arguments")) };
        if node.has_child("referenceModifier") {
            return error(node, format!("{NAME} gives a bit data item, which cannot have reference modification (GUID-653C3E8B)"));
        }
        let value = self.integer(first, NAME)?;
        let zero = match constant(&value) {
            Some(n) if n < 0 => return error(first, format!("argument-1 of {NAME} has to be a positive integer (HRLHLHPDF910)")),
            Some(0) => match self.decide("UDT071", BOOLEAN_OF_ZERO) {
                Ok(_) => true,
                Err(text) => return error(first, text),
            },
            Some(_) => false,
            // Refused when it is 0; where the policy accepts that, the warning is given now.
            None => self.decide("UDT071", BOOLEAN_OF_ZERO).is_ok(),
        };
        let length = self.integer(second, NAME)?;
        match constant(&length) {
            Some(n) if n < 1 => return error(second, format!("argument-2 of {NAME} has to be a positive nonzero integer (HRLHLHPDF910)")),
            Some(n) if n > MOST_POSITIONS => return error(second, format!("argument-2 of {NAME} is {n}, and a boolean item has {MOST_POSITIONS} positions at most (HRLHLHPDF40G)")),
            None if literal => {
                return error(
                    second,
                    format!("argument-2 of {NAME} has to be a numeric literal in an expression with B-NOT, and in the argument of INTEGER-OF-BOOLEAN (HRLHLHPDF910)"),
                )
            }
            _ => {}
        }
        Ok(Value::Operand(call(TextFunction::BooleanOfInteger { zero }, Vec::new(), vec![value, length])))
    }

    /// FUNCTION INTEGER-OF-BOOLEAN (argument-1): the number whose bits are the positions (HRLHLHPDF911).
    pub(crate) fn integer_of_boolean(&self, node: &Rc<Tree>, arguments: &[Rc<Tree>]) -> Result<Value> {
        let [argument] = arguments else { return error(node, "INTEGER-OF-BOOLEAN needs 1 arguments") };
        let value = self.boolean_in(argument, true)?.filter(|b| b.is_sure).map(|b| b.operand);
        let Some((operand, Positions::Fixed(n))) = value.and_then(|o| positions(&o, true).map(|p| (o, p))) else {
            return error(argument, format!("{} is no boolean data item, which argument-1 of INTEGER-OF-BOOLEAN has to be (HRLHLHPDF911)", upper(argument)));
        };
        if n as i128 > MOST_POSITIONS {
            return error(argument, format!("{} has {n} positions, and a boolean item has {MOST_POSITIONS} at most (HRLHLHPDF40G)", upper(argument)));
        }
        let digits = ((1u128 << n) - 1).to_string().len() as u32;
        let form = Form { integer: digits.min(most_digits(&self.rules)), decimals: 0 };
        Ok(Value::Expression(Expression::Function(Box::new(NumberCall { function: NumberFunction::OfBoolean, text: Some(operand), numbers: Vec::new(), texts: Vec::new(), form, copies: Vec::new() }))))
    }
}
