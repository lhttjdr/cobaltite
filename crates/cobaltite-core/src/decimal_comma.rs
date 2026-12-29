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

/// What a comma right between two digits is where the period is the decimal point, as in `1,2`: a
/// comma is a separator only with a space after it (HRLHLHCLANU904), but compilers differ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommaBetweenDigits {
    /// Refused.
    #[default]
    Refused,
    /// A separator in subscripts only, refused elsewhere.
    SeparatesSubscripts,
    /// A separator.
    Separates,
}

/// Where a PICTURE character-string ends if its last symbol is a comma or a period with a space behind it. A comma with a space behind
/// it is a separator and no symbol of the picture (HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, p. 50).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PictureEnd {
    /// The comma or the period is a separator.
    #[default]
    Separator,
    /// The same, but where only spaces and the period of the entry follow it stays: whether it belongs to the picture
    /// depends on the picture (p. 794 there).
    BeforePeriod,
    /// Up to two commas are separators (cobc 3.2, measured).
    TwoCommas,
}

/// The decimal point of each token, by its programs. A token outside of all of them has a period.
#[derive(Default)]
pub struct DecimalComma {
    comma: FastSet<usize>,
    unknown: FastSet<usize>,
    /// See [`CommaBetweenDigits`]; it is up to the dialect.
    pub comma_between_digits: CommaBetweenDigits,
    /// Whether a sign with digits right after it starts a numeric literal even right after a name,
    /// so that `E(C+1)` has the two subscripts `C` and `+1`, not a relative subscript. Not of the
    /// clause, but up to the dialect and read with it, as [`Self::comma_between_digits`] is.
    pub sign_starts_literal: bool,
}

impl DecimalComma {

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

    /// Whether the clause is nowhere in force, nor may be.
    pub fn is_plain(&self) -> bool {
        self.comma.is_empty() && self.unknown.is_empty()
    }
}
