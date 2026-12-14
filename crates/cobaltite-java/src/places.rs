//! Where data are in Java.

use cobaltite_ir::{Expression, Operator, Place};
use cobaltite_runtime::{Floating, Kind, Number};

use crate::functions::is_random;
use crate::numbers::{Num, Type, ADDITIVE, UNARY};
use crate::syntax::Result;
use crate::{Error, Translator};

impl Translator<'_> {
    /// An error in the statement which we are at.
    pub fn no<T>(&self, text: impl std::fmt::Display) -> Result<T> {
        Err(Error { position: self.position.clone(), text: format!("not supported in Java: {text}") })
    }

    /// The field, without reference modification.
    pub fn path(&mut self, p: &Place) -> Result<String> {
        if p.cut.is_some() {
            return self.no(format!("{}, whose length depends on an item", p.name));
        }
        let Some(item) = p.item else {
            if p.name == "RETURN-CODE" {
                self.uses_return_code = true;
                return Ok("returnCode".into());
            }
            let owner = self.world.owner(self.id, p.area);
            return match self.fields.indexes.get(&(owner, p.name.clone())) {
                Some(n) => Ok(n.clone()),
                None => self.no(&p.name),
            };
        };
        if self.relative {
            let end = if self.is_accessor(item) { "()" } else { "" };
            return Ok(format!("{}{end}", self.fields.names[&item]));
        }
        let mut subscripts = p.subscripts.iter();
        let mut out = String::new();
        for i in self.fields.chain(self.program, item) {
            if !out.is_empty() {
                out.push('.');
            }
            out.push_str(&self.fields.names[&i]);
            let mut index = None;
            if self.program.items[i].occurs.is_some() {
                if let Some(s) = subscripts.next() {
                    index = Some(self.index(&s.value)?);
                }
            }
            if self.is_accessor(i) {
                out.push_str(&format!("({})", index.unwrap_or_default()));
            } else if let Some(index) = index {
                out.push_str(&format!("[{index}]"));
            }
        }
        Ok(out)
    }

    /// From 1 in COBOL, and from 0 in Java.
    pub fn index(&mut self, e: &Expression) -> Result<String> {
        let (base, offset) = match e {
            Expression::Binary { operator: Operator::Add, left, right, .. } => (&**left, literal(right)),
            Expression::Binary { operator: Operator::Subtract, left, right, .. } => (&**left, literal(right).map(|n| -n)),
            _ => (e, None),
        };
        let (base, offset) = offset.map_or((e, -1), |n| (base, n - 1));
        if let Some(n) = literal(base) {
            return Ok((n + offset).to_string());
        }
        let n = self.integer(base)?;
        Ok(match offset {
            0 => n.code,
            1.. => format!("{} + {offset}", n.at(ADDITIVE)),
            _ => format!("{} - {}", n.at(ADDITIVE), -offset),
        })
    }

    /// For a subscript or a position, which is an `int`.
    pub fn integer(&mut self, e: &Expression) -> Result<Num> {
        if is_random(e) {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        let mut n = self.number(e)?;
        if n.kind != Type::Int {
            n.code = match n.kind {
                Type::Long => format!("(int) {}", n.at(UNARY)),
                // Others than integers end the program.
                _ if n.scale > 0 => format!("{}.intValueExact()", n.primary()),
                _ => format!("{}.intValue()", n.primary()),
            };
            n.precedence = UNARY;
            n.kind = Type::Int;
        }
        Ok(n)
    }
}

pub(crate) fn literal(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) => n.to_integer(),
        _ => None,
    }
}

pub(crate) fn floating_of(p: &Place) -> Option<Floating> {
    match &*p.kind {
        Kind::Floating(f) => Some(*f),
        _ => None,
    }
}

/// In fixed point.
pub(crate) fn number_of(p: &Place) -> Option<Number> {
    match &*p.kind {
        Kind::Number(n) => Some(*n),
        _ => None,
    }
}
