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

pub mod bits;
pub mod byte_files;
pub mod calls;
mod characters_moved;
pub mod charset;
pub mod components;
pub mod cics;
pub mod configuration;
pub mod coverage_records;
pub mod handler;
pub mod dli;
pub mod connection;
pub mod sorting;
pub mod current_folder;
mod collation;
mod decimal;
mod edit;
mod elementary;
pub mod end_of_run;
mod exact;
pub mod external_float;
mod file_keys;
mod forty;
mod floating;
pub mod files;
mod float;
mod formatted;
pub mod functions;
mod headed;
mod in_place;
pub mod json;
pub mod keyed;
pub mod library;
pub mod memory;
pub mod markup;
pub mod objects;
mod moves;
mod national;
mod number;
pub mod pointer;
pub mod one_path;
pub mod output;
pub mod outside;
pub mod pattern;
pub mod performs;
pub mod pipes;
pub mod letters;
pub mod programs;
pub mod record_locks;
pub mod run_lock;
pub mod run_records;
mod rm_cobol;
pub mod rm_statuses;
mod running;
pub mod shared;
pub mod screen;
pub mod sql;
pub mod statements;
pub mod strings;
pub mod text;
pub mod undefined;
pub mod unit_test;
pub mod unknown;
pub mod whole_files;
pub mod xml;

/// The highest number of a switch.
pub const LAST_SWITCH: u8 = 36;

pub use bits::Bits;
pub use collation::Collation;
pub use decimal::{set_cuts_digits, Decimal, Form, MAX_DIGITS};
pub use edit::{expanded as expanded_picture, Editing};
pub use elementary::Elementary;
pub use exact::{Arithmetic, Exact};
pub use external_float::{ExternalFloat, PointChar, SignChar};
pub use forty::Forty;
pub use float::Float;
pub use formatted::{DateForm, DateTimeFormat, Moment, TimeForm, Zone};
pub use floating::{as_oracle, compare_floating, nearest_to_zero, Floating};
pub use moves::{class_test, comp_overflow_text, comp_overflows, comp_overflows_by_move, compare, compare_for, compare_mixed, may_be_between, binary_digits, display_as, display_computed, figurative_bytes, forward_overlap, move_overlapping, moved_over, move_to, mixed_equal, zoned_move_refused, zoned_moves_by_characters, zoned_overlap_refused, zoned_source_after_move, nchar_converted, relation_holds, Class, Figurative, Half, Mixed, Source, Style};
pub use national::{change_case, characters_of_national, national, national_figurative, reverse};
pub use running::{running_again, set_commas, set_first_value_untold, set_running, set_signs_of_zero, set_unspecified, RunningAgain};
pub use number::{beyond_picture_text, is_little, negative_zero_text, sign_of_zero_text, SIGN_OF_ZERO, set_micro_focus_numbers, set_nearest_floats, set_unused_half, set_invalid_zoned, set_spaces_zero, set_zoned_moves, unpacked_text, unused_half_text, with_nearest_floats, InvalidZoned, UnusedHalf, ZonedMoves, Number, Repr, SignPlace, Signs};
pub use pointer::Pointer;

use std::fmt;

/// How a MOVE fills an item of DBCS characters.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum DbcsForm {
    /// From the left.
    Left,
    /// JUSTIFIED RIGHT (HRLHLHDBCS0S).
    Right,
    /// DBCS-edited: for each character, the two bytes put in there, or `None` for a `G` or `N`.
    /// A `B` of the directive DBCS puts in a DBCS space (HRLHLHDBCS0T); a `B`, `/` or `0` of
    /// NCHAR-EDITED its double-byte character (HRLHLHEDBC0N).
    Edited(Vec<Option<[u8; 2]>>),
}

/// [MF] The code set of the characters of class NCHAR, Shift JIS or EUC (HRLHLHEDBC0N): which bytes
/// make a DBCS character. By it a MOVE from an alphanumeric or alphabetic item tells the DBCS
/// characters, "moved unchanged", from those of one byte, which are converted (HRLHLHEDBC0Y G1, G4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NcharCode {
    ShiftJis,
    Euc,
}

impl NcharCode {
    /// Whether a DBCS character starts with this byte. In EUC, X"8E" and X"8F" start the
    /// half-width katakana and the characters of three bytes, which are no DBCS characters.
    pub fn is_lead(self, b: u8) -> bool {
        match self {
            NcharCode::ShiftJis => matches!(b, 0x81..=0x9F | 0xE0..=0xFC),
            NcharCode::Euc => matches!(b, 0xA1..=0xFE),
        }
    }

    /// Whether a DBCS character can end with this byte.
    pub fn is_trail(self, b: u8) -> bool {
        match self {
            NcharCode::ShiftJis => matches!(b, 0x40..=0x7E | 0x80..=0xFC),
            NcharCode::Euc => matches!(b, 0xA1..=0xFE),
        }
    }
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
    /// [MF] An external floating-point item (HRLHLHPDF40G).
    ExternalFloat(ExternalFloat),
    /// Numeric-edited or alphanumeric-edited.
    Edited(Editing),
    /// Characters in UTF-16, also those of a national group.
    National,
    /// JUSTIFIED RIGHT.
    RightNational,
    /// National-edited, or numeric-edited with USAGE NATIONAL.
    NationalEdited(Editing),
    /// Characters of two bytes, with the space of two bytes of their code page if it is known
    /// (Micro Focus, HRLHLHDBCS01S008), otherwise `None` (IBM), how a MOVE fills it, and for class
    /// NCHAR of Micro Focus (HRLHLHEDBC01) the code set by which a MOVE from an alphanumeric item
    /// converts (HRLHLHEDBC0Y G1, G4); `None` for class DBCS, to which it moves the bytes (HRLHLHDBCS16).
    Dbcs(Option<[u8; 2]>, DbcsForm, Option<NcharCode>),
    /// [MF] A bit data item, or a bit group, which is one unless a page says otherwise (HRLHLHPDF40V): its bytes can have
    /// bits of other items too.
    Bits(Bits),
    /// USAGE POINTER and the like.
    Pointer(Pointer),
    /// USAGE OBJECT REFERENCE: which object it refers to, as a number, or 0 for none.
    Object,
}

/// What an item makes of the minus sign of a number below zero which is cut to zero, by the rule `run.sign-of-zero`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZeroSign {
    /// It has none: no sign in the picture, a binary number, floating point, or characters.
    None,
    /// Its bytes can have it: a number of USAGE DISPLAY, COMP-3 and the like with a sign.
    Stored,
    /// It is numeric-edited and shows a sign.
    Shown,
}

impl Kind {
    /// The one place which tells it for each kind of receiver.
    pub fn zero_sign(&self) -> ZeroSign {
        match self {
            Kind::Number(n) if n.has_sign_of_zero() => ZeroSign::Stored,
            Kind::Edited(e) | Kind::NationalEdited(e) if e.is_numeric && e.has_sign() => ZeroSign::Shown,
            _ => ZeroSign::None,
        }
    }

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
#[derive(Clone, Debug, PartialEq, Eq)]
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
    /// [GC] ADD or SUBTRACT to a packed number with P at the end of its PICTURE, whose unused half byte has or gets a digit.
    UnusedHalfWithP,
    /// [GC] A comparison of two packed numbers of which one has a digit in its unused half byte.
    UnusedHalfCompared,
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
    /// [MF] A MOVE to an item of class NCHAR would convert this byte of an alphanumeric item, a
    /// character of one byte other than a space, into "the equivalent double-byte character"
    /// (HRLHLHEDBC0Y G1, G4), whose table no manual has.
    NcharSingleByte(u8),
    /// [MF] An alphanumeric item moved to an item of class NCHAR has the first byte of a DBCS
    /// character without a byte which can end it, of which no page tells.
    NcharHalfCharacter,
    /// [MF] In EUC, x"8E" and the byte after it: a katakana of half width, of two bytes, which a
    /// MOVE to an item of class NCHAR would convert into "the equivalent double-byte character"
    /// (HRLHLHEDBC0Y), whose table no manual has.
    NcharEucKatakana(u8),
    /// [MF] In EUC, x"8F" and the two bytes after it: a character of three bytes, which is not a
    /// DBCS character, moved to an item of class NCHAR (HRLHLHEDBC0Y).
    NcharEucThreeBytes([u8; 2]),
    /// There is no address for a pointer, or one which is too long for it.
    NotPointer,
    /// Only another object reference can be set into one, and it is not shown.
    NotObject,
    /// [MF] What is moved to a bit data item has another character than 0 and 1 (HRLHLHPDFA02).
    NotBoolean,
    /// [MF] A size error without ON SIZE ERROR, after which the value of the target is undefined:
    /// see [`statements::Unchecked`].
    Undefined(statements::Undefined),
    /// A division by zero without ON SIZE ERROR whose result is undefined, so it is refused when it happens
    /// (CHECKDIV of Micro Focus, Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0).
    UndefinedDivision,
    /// [MF] SPZERO: a numeric item of USAGE DISPLAY with a space in it is used in a way of which no page tells
    /// whether the space is a zero (HRCDRHCDIR64; old KB 3871 names IF statements, MOVEs and calculations).
    SpacesWithSpzero(&'static str),
    /// [MF] DBSPACE"MIXED": a comparison which its rules make equal and the general rule unequal, of a kind which
    /// its page does not name (HRCDRHCDIR2J), see [`compare_mixed`]; the text is [`MIXED_SPACES`].
    MixedSpaces,
    /// [GC] `run.zoned-moves = "by-characters"`: a numeric item of USAGE DISPLAY whose characters are not all digits
    /// is moved to an item of this kind, whose bytes cobc 3.2 makes by rules which are not followed; see
    /// [`zoned_move_text`].
    ZonedMove(&'static str),
    /// [GC] Characters are moved to a number for which no rule of cobc 3.2 is followed, see `characters_moved`.
    NotMoved,
    /// [MF] A COMP item with COMP"UNPACKED" is read which has this byte, a digit byte above 09h or a sign byte other than
    /// 0Ch and 0Dh, of which the pages tell nothing (UDI016): see [`number::unpacked_text`].
    Unpacked(u8),
    /// [MF] The characters are asked for of a binary item whose value has more digits than its picture, of which the pages
    /// tell nothing (UAR013): see [`number::beyond_picture_text`].
    BeyondPicture { value: u128, digits: u32 },
    /// [MF] A relation needs the order of two bytes in that of NATIVE"EBCDIC", where the pages give `byte` no single place (UDI084): see
    /// [`collation::no_place_in_relation_text`].
    NoPlace { byte: u8, against: u8 },
    /// A packed item is read whose first half byte, this one, is used by none of its digits and is not zero, of which the
    /// pages tell nothing (UAR020 for Micro Focus, UAR027 for IBM, RM/COBOL and ISO 1985): see [`number::unused_half_text`].
    UnusedHalf { half: u8, is_comp_6: bool },
    /// [MF] Zero with the sign of a negative number is moved to or from a numeric-edited item, of which the pages do not tell
    /// whether it counts as negative (UAR022): see [`number::negative_zero_text`].
    NegativeZero,
    /// [HI] An arithmetic statement stores a number below zero which is cut to zero, where the program looks at the bytes of the item
    /// and no page tells whether its sign stays (URR071): see [`number::sign_of_zero_text`].
    SignOfZero,
    /// A binary item of 16 bytes without a sign has a number of 2 ** 127 or more, for which [`Decimal`] has no room; the
    /// text is [`HIGHEST_BIT`].
    HighestBit,
    /// [MF] A MOVE of or to an external floating-point item which no page tells, or a use of it which is not yet done;
    /// the text starts with `not yet:` and is the same in run, compiled programs and Java.
    ExternalFloat(String),
}

/// What [`Fault::HighestBit`] says; the Java translation throws the same text.
pub const HIGHEST_BIT: &str = "not supported: the number in a binary item of 16 bytes without a sign whose highest bit is set. \
It is 2 ** 127 or more, with 39 digits, while a PICTURE has at most 38 for Micro Focus (HRLHLHPDF40Q) and 30 for RM/COBOL";

/// [GC] run.zoned-moves: a MOVE by the characters (`zoned_moves_by_characters`) to an item which shares bytes with the
/// source (`zoned_overlap_refused`), where cobc 3.2 gives zeros or bytes of the source, also with digits. The Java translation throws the same text.
pub const ZONED_OVERLAP: &str = "not supported: a MOVE of a numeric item of USAGE DISPLAY by its characters to an item which \
shares bytes with it: cobc 3.2 gives zeros or bytes of the source then (run.zoned-moves, docs/dialects/compatibility/README.md)";

/// [GC] run.zoned-moves: no program gets this. A source with a subscript goes to several targets from a copy (`is_sent_from_copy` of
/// cobaltite-ir), and nothing can follow a table with OCCURS DEPENDING ON, so the place where a sign is made valid is always known.
pub const ZONED_MOVED_SOURCE: &str = "internal error: a sign to be made valid in the source of a MOVE whose place an earlier target can change";

/// What [`Fault::ZonedMove`] says for a target of the kind `what`; the Java translation throws the same text.
pub fn zoned_move_text(what: &str) -> String {
    format!(
        "not supported: a MOVE of a numeric item of USAGE DISPLAY whose characters are not all digits to {what}: cobc 3.2 \
         moves the characters then, by rules which are not followed (run.zoned-moves, docs/dialects/compatibility/README.md)"
    )
}

/// What [`Fault::MixedSpaces`] says; the Java translation throws the same text.
pub const MIXED_SPACES: &str = "not supported: a comparison which DBSPACE\"MIXED\" of Micro Focus makes equal by its DBCS spaces or \
spaces of one byte, while by the general rule it is not, and which is not one that its page defines: equal or not equal, in IF, \
EVALUATE or PERFORM UNTIL, of a data item with SPACE or with another data item, each alphanumeric or PIC G or N (HRCDRHCDIR2J)";

/// What [`Fault::UndefinedDivision`] says; the Java translation throws the same text.
pub const UNDEFINED_DIVISION: &str = "not supported: division by zero without ON SIZE ERROR, whose result is undefined with this \
CHECKDIV or NOCHECKDIV of Micro Focus (Z6vC1BSsRIsd7rmAXRBZ4A, HRCDRHCDIR1U)";

/// What [`Fault::UnusedHalfWithP`] says; the Java translation throws the same text.
pub const UNUSED_HALF_WITH_P: &str = "not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE, whose \
unused half byte has or gets a digit: cobc 3.2 counts it for some amounts and not for others";

/// What [`Fault::UnusedHalfCompared`] says; the Java translation throws the same text.
pub const UNUSED_HALF_COMPARED: &str = "not supported: a comparison of two packed numbers (COMP-3 or COMP-6), of which one has a \
digit in its unused half byte: whether cobc 3.2 counts it depends on the descriptions of both";

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fault::NotNumeric => write!(f, "this is not a valid number"),
            Fault::DivisionByZero => write!(f, "division by zero"),
            Fault::OutOfRange => write!(f, "a number is too large for COMP-1 or COMP-2"),
            Fault::NoPower => write!(f, "this power has no value"),
            Fault::UnusedHalfWithP => write!(f, "{UNUSED_HALF_WITH_P}"),
            Fault::UnusedHalfCompared => write!(f, "{UNUSED_HALF_COMPARED}"),
            Fault::NotCharacters => write!(f, "this cannot be converted from or to national characters, as it is not valid UTF-8 or UTF-16"),
            Fault::DbcsSpace => write!(f, "not supported: spaces in an item with USAGE DISPLAY-1, as its code page is not known"),
            Fault::DbcsHalfSpace => write!(f, "not supported: padding DBCS characters with an odd number of bytes, half a DBCS space"),
            Fault::NcharSingleByte(b) => write!(
                f,
                "not supported: moving the character x\"{b:02X}\" of one byte to an item of class NCHAR, as NCHAR turns it into \
                 \"the equivalent double-byte character\" (HRLHLHEDBC0Y), and no manual of any edition has that table: only a \
                 space has a rule, which makes it a DBCS space (HRCDRHCDIR4J)"
            ),
            Fault::NcharHalfCharacter => write!(
                f,
                "not supported: moving to an item of class NCHAR the first byte of a DBCS character without a byte which can end \
                 it, of which no page tells (HRLHLHEDBC0Y)"
            ),
            Fault::NcharEucKatakana(b) => write!(
                f,
                "not supported: moving the EUC character x\"8E{b:02X}\", a katakana of half width in two bytes, to an item of \
                 class NCHAR, as NCHAR turns it into \"the equivalent double-byte character\" (HRLHLHEDBC0Y), and no manual of \
                 any edition has that table"
            ),
            Fault::NcharEucThreeBytes([a, b]) => write!(
                f,
                "not supported: moving the EUC character x\"8F{a:02X}{b:02X}\" of three bytes to an item of class NCHAR, which \
                 holds characters of two bytes, of which no page tells (HRLHLHEDBC0Y)"
            ),
            Fault::NotPointer => write!(f, "this is not an address for the pointer"),
            Fault::NotObject => write!(f, "an object reference can only be set to another one, and has nothing to be shown or moved"),
            Fault::NotBoolean => write!(f, "only the characters 0 and 1 can be moved to a bit data item (HRLHLHPDFA02)"),
            Fault::LargePower => write!(f, "not supported: a power with so many digits, or such a large exponent"),
            Fault::TooLarge => write!(f, "an intermediate result has too many digits"),
            Fault::Undefined(why) => write!(f, "not supported: a size error without ON SIZE ERROR, {}", why.text()),
            Fault::UndefinedDivision => write!(f, "{UNDEFINED_DIVISION}"),
            Fault::MixedSpaces => write!(f, "{MIXED_SPACES}"),
            Fault::ZonedMove(what) => write!(f, "{}", zoned_move_text(what)),
            Fault::NotMoved => write!(f, "{}", characters_moved::NOT_MOVED),
            Fault::Unpacked(byte) => write!(f, "{}", number::unpacked_text(*byte)),
            Fault::BeyondPicture { value, digits } => write!(f, "{}", number::beyond_picture_text(*value, *digits)),
            Fault::NoPlace { byte, against } => write!(f, "{}", collation::no_place_in_relation_text(*byte, *against)),
            Fault::UnusedHalf { half, is_comp_6 } => write!(f, "{}", number::unused_half_text(*half, *is_comp_6)),
            Fault::NegativeZero => write!(f, "{}", number::negative_zero_text()),
            Fault::SignOfZero => write!(f, "{}", number::sign_of_zero_text()),
            Fault::HighestBit => write!(f, "{HIGHEST_BIT}"),
            Fault::SpacesWithSpzero(how) => write!(
                f,
                "not supported: a numeric item of USAGE DISPLAY with spaces in it, {how}, with SPZERO of Micro Focus, as no \
                 manual says what SPZERO does then (HRCDRHCDIR64; old KB 3871 names IF statements, MOVEs and calculations)"
            ),
            Fault::ExternalFloat(text) => write!(f, "{text}"),
        }
    }
}
