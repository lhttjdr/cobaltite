//! Where `DECIMAL-POINT IS COMMA` is in force, found by a reading of the whole source before
//! anything gets parsed (see [`Parse::with_decimal_comma`](crate::parse::Parse::with_decimal_comma)):
//! the comma is then the decimal point of numeric literals, and the period is not. The grammar asks
//! for it with [`Parse::decimal_point_is_comma`](crate::parse::Parse::decimal_point_is_comma).

use std::rc::Rc;

use crate::data::TokenRef;
use crate::util::FastSet;

/// What a program uses as its decimal point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecimalPoint {
    Period,
    Comma,
    /// Not known: the clause may be in text which the source does not hold, such as a copybook
    /// which was not expanded.
    Unknown,
}

/// The decimal point of each token, by its programs. A token outside of all of them has a period.
#[derive(Default)]
pub struct DecimalComma {
    comma: FastSet<usize>,
    unknown: FastSet<usize>,
    /// The decimal point of each program, in the order in which they start: two parses with the same
    /// list read the same tokens the same way (see `Kept`).
    programs: Vec<DecimalPoint>,
}

impl DecimalComma {
    /// Adds a program, in the order in which they start.
    pub fn add_program(&mut self, point: DecimalPoint) {
        self.programs.push(point);
    }

    /// Gives a token the decimal point of its program.
    pub fn add_token(&mut self, token: &TokenRef, point: DecimalPoint) {
        let key = Rc::as_ptr(token) as usize;
        match point {
            DecimalPoint::Period => {}
            DecimalPoint::Comma => {
                self.comma.insert(key);
            }
            DecimalPoint::Unknown => {
                self.unknown.insert(key);
            }
        }
    }

    /// The decimal point of a token of the source.
    pub fn of(&self, token: &TokenRef) -> DecimalPoint {
        let key = Rc::as_ptr(token) as usize;
        if self.comma.contains(&key) {
            DecimalPoint::Comma
        } else if self.unknown.contains(&key) {
            DecimalPoint::Unknown
        } else {
            DecimalPoint::Period
        }
    }

    pub fn programs(&self) -> &[DecimalPoint] {
        &self.programs
    }

    /// Whether the clause is nowhere in force, nor may be.
    pub fn is_plain(&self) -> bool {
        self.comma.is_empty() && self.unknown.is_empty()
    }
}
