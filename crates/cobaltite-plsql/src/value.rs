//! Values and the types of PL/SQL which these units have: NUMBER, VARCHAR2, BOOLEAN (LR 23, ch.
//! 4, "PL/SQL Data Types"), and the integer types PLS_INTEGER, BINARY_INTEGER, SIMPLE_INTEGER and
//! the subtypes NATURAL, NATURALN, POSITIVE, POSITIVEN and SIGNTYPE ("PLS_INTEGER and
//! BINARY_INTEGER Data Types"). The others, and the conversions between families, are of later
//! units.

use crate::number::Number;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Number(Number),
    /// PLS_INTEGER and its subtypes; `true` for SIMPLE_INTEGER, whose arithmetic wraps around
    /// instead of raising an error (measured: 2147483647 + 1 is -2147483648).
    Integer(i32, bool),
    /// A VARCHAR2 value (also the value of a text literal). The empty text "" is the literal '',
    /// which is NULL everywhere but in a CHAR, where it is padded with blanks (measured: CHAR(5) := ''
    /// is five spaces, while CHAR(5) := NULL is NULL).
    Text(String),
    /// A CHAR value, blank-padded to its length ("How Blank-Padding Works", LR 23, 4-24).
    Char(String),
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
    /// PLS_INTEGER, BINARY_INTEGER, SIMPLE_INTEGER and their subtypes with a range: `wrap` for
    /// SIMPLE_INTEGER; `not_null` for SIMPLE_INTEGER and NATURALN and POSITIVEN.
    Integer { wrap: bool, min: i32, max: i32, not_null: bool },
    /// VARCHAR2 of at most this many bytes or characters.
    Varchar2 { size: u32, chars: bool },
    /// CHAR of this many bytes or characters; a variable holds it blank-padded.
    Char { size: u32, chars: bool },
    Boolean,
}

impl Type {
    pub fn family(&self) -> Family {
        match self {
            Type::Number { .. } | Type::Integer { .. } => Family::Number,
            Type::Varchar2 { .. } | Type::Char { .. } => Family::Text,
            Type::Boolean => Family::Boolean,
        }
    }

    /// NOT NULL by its type, as SIMPLE_INTEGER, NATURALN and POSITIVEN are.
    pub fn not_null(&self) -> bool {
        matches!(self, Type::Integer { not_null: true, .. })
    }
}

impl Value {
    pub fn family(&self) -> Option<Family> {
        match self {
            Value::Null => None,
            Value::Number(_) | Value::Integer(..) => Some(Family::Number),
            Value::Text(_) | Value::Char(_) => Some(Family::Text),
            Value::Boolean(_) => Some(Family::Boolean),
        }
    }

    /// NULL, or the empty literal '', which is NULL in every context but a CHAR.
    pub fn is_null_like(&self) -> bool {
        matches!(self, Value::Null) || matches!(self, Value::Text(s) | Value::Char(s) if s.is_empty())
    }

    /// The text of a value which is of the TEXT family.
    pub fn text_of(&self) -> Option<&str> {
        match self {
            Value::Text(s) | Value::Char(s) => Some(s),
            _ => None,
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
