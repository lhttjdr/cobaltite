//! What COBOL programs need when they run: decimal numbers and how they are
//! stored, MOVE with its conversions and editing, comparison, strings and files.
//!
//! It works on bytes and descriptions of them ([`Kind`]), and knows nothing
//! of syntax trees, so that an interpreter and compiled code can share it.
//!
//! The rules are those of IBM Enterprise COBOL with TRUNC(STD), except where
//! something is for GnuCOBOL, see `cobaltite_ir::Rules`. But the
//! characters are ASCII (or UTF-8), not EBCDIC. So is the sign in the last
//! digit of a zoned number: as with other compilers on such machines a
//! negative one has `p` to `y` there. COMP is big-endian as on the mainframe,
//! COMP-5 little-endian.

pub mod calls;
pub mod charset;
pub mod components;
pub mod cics;
pub mod configuration;
pub mod dli;
pub mod connection;
pub mod sorting;
mod collation;
mod decimal;
mod edit;
mod elementary;
mod exact;
mod forty;
mod floating;
pub mod files;
mod float;
mod formatted;
pub mod functions;
mod headed;
pub mod json;
pub mod keyed;
pub mod markup;
pub mod objects;
mod moves;
mod national;
mod number;
pub mod pointer;
pub mod output;
pub mod outside;
pub mod pattern;
pub mod performs;
pub mod programs;
pub mod screen;
pub mod sql;
pub mod statements;
pub mod strings;
pub mod text;
pub mod undefined;
pub mod unit_test;
pub mod unknown;
pub mod xml;

/// The highest number of a switch.
pub const LAST_SWITCH: u8 = 36;

pub use collation::Collation;
pub use decimal::{Decimal, Form, MAX_DIGITS};
pub use edit::{expanded as expanded_picture, Editing};
pub use elementary::Elementary;
pub use exact::{Arithmetic, Exact};
pub use forty::Forty;
pub use float::Float;
pub use formatted::{DateForm, DateTimeFormat, Moment, TimeForm, Zone};
pub use floating::{compare_floating, nearest_to_zero, Floating};
pub use moves::{class_test, compare, binary_digits, display_as, display_computed, figurative_bytes, forward_overlap, move_overlapping, moved_over, move_to, Class, Figurative, Source, Style};
pub use national::{change_case, characters_of_national, national, national_figurative, reverse};
pub use number::{is_little, set_invalid_zoned, InvalidZoned, Number, Repr, SignPlace, Signs};
pub use pointer::Pointer;

use std::fmt;

/// How a MOVE fills an item of DBCS characters.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum DbcsForm {
    /// From the left.
    Left,
    /// JUSTIFIED RIGHT (HRLHLHDBCS0S).
    Right,
    /// DBCS-edited: for each character, whether it is a `B`, where a DBCS space is put in, or
    /// else a `G` or `N` (HRLHLHDBCS0T).
    Edited(Vec<bool>),
}

/// How the bytes of an item are to be understood.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// Characters, also those of a group.
    Text,
    /// JUSTIFIED RIGHT.
    RightText,
    Number(Number),
    /// COMP-1 and COMP-2.
    Floating(Floating),
    /// Numeric-edited or alphanumeric-edited.
    Edited(Editing),
    /// Characters in UTF-16, also those of a national group.
    National,
    /// JUSTIFIED RIGHT.
    RightNational,
    /// National-edited, or numeric-edited with USAGE NATIONAL.
    NationalEdited(Editing),
    /// Characters of two bytes, with the space of two bytes of their code page if it is known
    /// (Micro Focus, HRLHLHDBCS01S008), otherwise `None` (IBM), and how a MOVE fills it.
    Dbcs(Option<[u8; 2]>, DbcsForm),
    /// USAGE POINTER and the like.
    Pointer(Pointer),
    /// USAGE OBJECT REFERENCE: which object it refers to, as a number, or 0 for none.
    Object,
}

impl Kind {
    /// Whether STRING, UNSTRING and INSPECT take its characters two bytes at a time: national ones,
    /// and those of class DBCS, whose counts and pointers are in DBCS characters (HRLHLHDBCS15,
    /// HRLHLHDBCS19, HRLHLHDBCS1A).
    pub fn is_wide(&self) -> bool {
        self.is_national() || matches!(self, Kind::Dbcs(..))
    }

    /// Whether it has characters in UTF-16, also those of a number.
    pub fn is_national(&self) -> bool {
        match self {
            Kind::National | Kind::RightNational | Kind::NationalEdited(_) => true,
            Kind::Number(n) => matches!(n.repr, Repr::National(_)),
            _ => false,
        }
    }

    /// Numeric-edited, with any usage.
    pub fn numeric_editing(&self) -> Option<&Editing> {
        match self {
            Kind::Edited(e) | Kind::NationalEdited(e) if e.is_numeric => Some(e),
            _ => None,
        }
    }
}

/// What makes a program fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A number with something else than digits in it, or without a valid
    /// sign. On the mainframe this is an S0C7.
    NotNumeric,
    DivisionByZero,
    /// An intermediate result has too many digits.
    TooLarge,
    /// A number is too large for floating point.
    OutOfRange,
    /// A negative number to the power of one which is not an integer, or zero
    /// to the power of zero.
    NoPower,
    /// A power which has so many digits that it is not computed.
    LargePower,
    /// What should be converted from or to national characters is neither valid
    /// UTF-8 nor UTF-16.
    NotCharacters,
    /// An item with DBCS characters would need spaces, which are different in
    /// each code page.
    DbcsSpace,
    /// An item with DBCS characters would be padded with half a DBCS space.
    DbcsHalfSpace,
    /// There is no address for a pointer, or one which is too long for it.
    NotPointer,
    /// Only another object reference can be set into one, and it is not shown.
    NotObject,
    /// A division by zero without ON SIZE ERROR whose result is undefined, so it is refused when it happens
    /// (CHECKDIV of Micro Focus, Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0).
    UndefinedDivision,
}

/// What [`Fault::UndefinedDivision`] says; the Java translation throws the same text.
pub const UNDEFINED_DIVISION: &str = "not supported: division by zero without ON SIZE ERROR, whose result is undefined with this \
CHECKDIV or NOCHECKDIV of Micro Focus (Z6vC1BSsRIsd7rmAXRBZ4A, HRCDRHCDIR1U)";

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fault::NotNumeric => write!(f, "this is not a valid number"),
            Fault::DivisionByZero => write!(f, "division by zero"),
            Fault::OutOfRange => write!(f, "a number is too large for COMP-1 or COMP-2"),
            Fault::NoPower => write!(f, "this power has no value"),
            Fault::NotCharacters => write!(f, "this cannot be converted from or to national characters, as it is not valid UTF-8 or UTF-16"),
            Fault::DbcsSpace => write!(f, "not supported: spaces in an item with USAGE DISPLAY-1, as its code page is not known"),
            Fault::DbcsHalfSpace => write!(f, "not supported: padding DBCS characters with an odd number of bytes, half a DBCS space"),
            Fault::NotPointer => write!(f, "this is not an address for the pointer"),
            Fault::NotObject => write!(f, "an object reference can only be set to another one, and has nothing to be shown or moved"),
            Fault::LargePower => write!(f, "not supported: a power with so many digits, or such a large exponent"),
            Fault::TooLarge => write!(f, "an intermediate result has too many digits"),
            Fault::UndefinedDivision => write!(f, "{UNDEFINED_DIVISION}"),
        }
    }
}
