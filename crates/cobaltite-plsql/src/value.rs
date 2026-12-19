//! Values and the types of PL/SQL which this unit has: NUMBER, VARCHAR2 and BOOLEAN (LR 23, ch.
//! 4, "PL/SQL Data Types"). The others, and the conversions between them, are of later units.

use crate::number::Number;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Number(Number),
    /// A text; '' is NULL ("A character literal with zero characters has the value NULL", LR 23,
    /// 3-11), so a Text is never empty.
    Text(String),
    Boolean(bool),
}

/// The family of a type, for whether a value fits it without a conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Number,
    Text,
    Boolean,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// NUMBER with its precision and scale, if it has them.
    Number { precision: Option<u32>, scale: Option<i32> },
    /// VARCHAR2 of at most this many bytes or characters.
    Varchar2 { size: u32, chars: bool },
    Boolean,
}

impl Type {
    pub fn family(&self) -> Family {
        match self {
            Type::Number { .. } => Family::Number,
            Type::Varchar2 { .. } => Family::Text,
            Type::Boolean => Family::Boolean,
        }
    }
}

impl Value {
    pub fn family(&self) -> Option<Family> {
        match self {
            Value::Null => None,
            Value::Number(_) => Some(Family::Number),
            Value::Text(_) => Some(Family::Text),
            Value::Boolean(_) => Some(Family::Boolean),
        }
    }

    pub fn text(s: String) -> Value {
        if s.is_empty() {
            Value::Null
        } else {
            Value::Text(s)
        }
    }
}
