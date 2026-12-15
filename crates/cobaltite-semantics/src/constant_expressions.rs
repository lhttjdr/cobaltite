//! The value of a level 78 constant which is an expression, such as
//! `78 K VALUE 2 * 3 + 1`.
//!
//! The numbers are integers; all operators are taken alike, from left to right,
//! and what is in parentheses first (Micro Focus, HRLHLHPDF40R; GnuCOBOL does
//! the same). What the logical operators do is a rule: [`ConstantLogic`].

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::ConstantLogic;

use crate::syntax::*;

/// A piece of the expression.
#[derive(Debug)]
enum Piece {
    /// A literal, or a name.
    Operand { text: String, figurative: bool, is_name: bool },
    /// An operator, a parenthesis or a keyword, in upper case.
    Word(String),
}

/// The value of the expression in the clause, if it has operators and all of
/// it can be worked out. `constant` gives the value of an earlier constant.
pub(crate) fn value(clause: &Rc<Tree>, logic: Option<ConstantLogic>, constant: &dyn Fn(&str) -> Option<String>) -> Option<i64> {
    let mut pieces = Vec::new();
    for c in clause.children() {
        flatten(&c, &mut pieces);
    }
    // The keywords of the clause.
    while matches!(pieces.first(), Some(Piece::Word(w)) if matches!(w.as_str(), "VALUE" | "VALUES" | "IS" | "ARE")) {
        pieces.remove(0);
    }
    let has_operator = pieces.iter().any(|p| matches!(p, Piece::Word(w) if is_operator(w)));
    if !has_operator {
        return None;
    }
    let mut e = Evaluation { pieces: &pieces, at: 0, logic: logic?, constant };
    let v = e.expression()?;
    (e.at == pieces.len()).then_some(v)
}

fn flatten(node: &Rc<Tree>, out: &mut Vec<Piece>) {
    let operand = ["literal", "numericLiteral", "integer", "alphanumericLiteral", "identifier", "constant"];
    if let Some(name) = node.name().filter(|n| operand.contains(n)) {
        let is_name = matches!(name, "identifier" | "constant") || first_below(node, "integerConstant").is_some();
        out.push(Piece::Operand { text: text_of(node), figurative: first_below(node, "figurativeConstant").is_some(), is_name });
    } else if node.is_token() {
        let text = text_of(node);
        if !text.is_empty() {
            out.push(Piece::Word(text.to_uppercase()));
        }
    } else {
        for c in node.children() {
            flatten(&c, out);
        }
    }
}

fn is_operator(word: &str) -> bool {
    matches!(word, "+" | "-" | "*" | "/" | "AND" | "OR" | "EXCLUSIVE")
}

struct Evaluation<'a> {
    pieces: &'a [Piece],
    at: usize,
    logic: ConstantLogic,
    constant: &'a dyn Fn(&str) -> Option<String>,
}

impl Evaluation<'_> {
    fn word(&self) -> Option<&str> {
        match self.pieces.get(self.at) {
            Some(Piece::Word(w)) => Some(w),
            _ => None,
        }
    }

    fn take(&mut self, word: &str) -> bool {
        let found = self.word() == Some(word);
        self.at += usize::from(found);
        found
    }

    /// Operands and operators, from left to right.
    fn expression(&mut self) -> Option<i64> {
        let mut value = self.operand()?;
        while let Some(op) = self.word().filter(|w| is_operator(w)).map(str::to_string) {
            self.at += 1;
            if op == "EXCLUSIVE" && !self.take("OR") {
                return None;
            }
            let not = self.take("NOT");
            let mut right = self.operand()?;
            if not {
                right = match self.logic {
                    ConstantLogic::Bits => !right,
                    ConstantLogic::Truth => return None,
                };
            }
            value = self.apply(&op, value, right)?;
        }
        Some(value)
    }

    fn apply(&self, op: &str, a: i64, b: i64) -> Option<i64> {
        let v = match (op, self.logic) {
            ("+", _) => a.checked_add(b)?,
            ("-", _) => a.checked_sub(b)?,
            ("*", _) => a.checked_mul(b)?,
            ("/", _) => a.checked_div(b)?,
            ("AND", ConstantLogic::Bits) => a & b,
            ("OR", ConstantLogic::Bits) => a | b,
            ("EXCLUSIVE", ConstantLogic::Bits) => a ^ b,
            ("AND", ConstantLogic::Truth) => i64::from(a != 0 && b != 0),
            ("OR", ConstantLogic::Truth) => i64::from(a != 0 || b != 0),
            _ => return None,
        };
        // Micro Focus: a result below zero is not defined.
        (self.logic == ConstantLogic::Truth || v >= 0).then_some(v)
    }

    fn operand(&mut self) -> Option<i64> {
        if self.take("(") {
            let v = self.expression()?;
            return self.take(")").then_some(v);
        }
        if self.take("LENGTH") || self.take("SIZE") {
            self.take("OF");
            let Some(Piece::Operand { text, figurative, is_name: false }) = self.pieces.get(self.at) else { return None };
            self.at += 1;
            return if *figurative { Some(1) } else { length(text) };
        }
        let Some(Piece::Operand { text, is_name, .. }) = self.pieces.get(self.at) else { return None };
        self.at += 1;
        let text = if *is_name { (self.constant)(&text.to_uppercase())? } else { text.clone() };
        integer(&text)
    }
}

fn integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('+').unwrap_or(text);
    let unsigned = digits.strip_prefix('-').unwrap_or(digits);
    (!unsigned.is_empty() && unsigned.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// LENGTH OF a literal: the bytes of characters, or the digits of a number
/// without its sign and point.
fn length(text: &str) -> Option<i64> {
    let quote = text.chars().next()?;
    if matches!(quote, '"' | '\'') {
        let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
        return inner.is_ascii().then(|| (inner.len() - inner.matches(quote).count() / 2) as i64);
    }
    if let Some(hex) = text.strip_prefix(['X', 'x']) {
        let quote = hex.chars().next().filter(|q| matches!(q, '"' | '\''))?;
        let digits = hex.strip_prefix(quote)?.strip_suffix(quote)?;
        return (digits.len() % 2 == 0 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| digits.len() as i64 / 2);
    }
    let number = text.trim_start_matches(['+', '-']);
    let digits = number.bytes().filter(u8::is_ascii_digit).count();
    // Not one of floating point.
    (digits > 0 && number.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))).then_some(digits as i64)
}
