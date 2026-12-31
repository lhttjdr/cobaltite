//! How numbers are stored.

use std::borrow::Cow;

use cobaltite_rules::SignOfZero;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

use crate::charset;
use crate::decimal::power;
use crate::national::{narrow, widen};
use crate::{Arithmetic, Decimal, Exact, Fault, Form};
pub use cobaltite_rules::of_dialect::UnusedHalf;
pub use cobaltite_rules::{InvalidZoned, ZonedMoves};

thread_local! {
    static INVALID_ZONED: std::cell::Cell<InvalidZoned> = const { std::cell::Cell::new(InvalidZoned::Error) };
    static SPACES_ZERO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ZONED_MOVES: std::cell::Cell<ZonedMoves> = const { std::cell::Cell::new(ZonedMoves::ByValue) };
    static MICRO_FOCUS_NUMBERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static NEAREST_FLOATS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static UNUSED_HALF: std::cell::Cell<UnusedHalf> = const { std::cell::Cell::new(UnusedHalf::LeftOut) };
}

/// [MF] What [`Fault::Unpacked`] says: a COMP item with COMP"UNPACKED" has a digit byte other than 00h to 09h, or a sign
/// byte other than 0Ch and 0Dh, `byte`, of which the pages tell nothing (UDI016, decided with the policy of the running program).
pub fn unpacked_text(byte: u8) -> String {
    use cobaltite_rules::unspecified::{Decision, Policy};
    let place = format!(
        "not supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"{byte:02X}\", neither a \
         digit, 00h to 09h, nor its sign, 0Ch or 0Dh, as no manual tells what such an item holds (zms1742952256573, \
         ldo1742952238637; RM/COBOL User's Guide 12, pp. 461-462)"
    );
    match crate::running::decide("UDI016", &Policy::default()) {
        Decision::Refuse(r) => r.with(&place),
        // UDI016 has no value, so no level accepts it: a value recorded for it later needs its reading here first.
        Decision::Accept { value, .. } => format!("internal error: UDI016 accepts {value}, which is not done here; {place}"),
    }
}

/// How many occurrences a table has is a number below the first of OCCURS, where the manual does not say that the run then
/// ends (URR060): decided with the policy of the running program. `Err` is `place` with the refusal.
pub(crate) fn below_first_count(place: impl FnOnce() -> String) -> Result<(), String> {
    use cobaltite_rules::unspecified::Policy;
    match crate::running::decide("URR060", &Policy::default()).noted() {
        Ok(_as_it_is) => Ok(()),
        Err(refusal) => Err(refusal.with(&place())),
    }
}

/// [MF] A binary item has the value `value`, with more digits than the `digits` of its picture, where its characters are
/// asked for (UAR013): decided with the policy of the running program, `Err` with the refusal.
fn beyond_picture(value: u128, digits: u32) -> Result<(), Fault> {
    use cobaltite_rules::unspecified::Policy;
    match crate::running::decide("UAR013", &Policy::default()).noted() {
        Ok(_last_digits) => Ok(()),
        Err(_) => Err(Fault::BeyondPicture { value, digits }),
    }
}

/// What [`Fault::BeyondPicture`] says; the Java translation throws the same text.
pub fn beyond_picture_text(value: u128, digits: u32) -> String {
    use cobaltite_rules::unspecified::{Decision, Policy};
    let place = format!(
        "not supported: moving a binary item with the value {value} to characters, or comparing it with them, as its picture or \
         its type has {digits} digits and no page tells what becomes of the others (HRLHLHPDFA02, HRLHLHPDF60C)"
    );
    match crate::running::decide("UAR013", &Policy::default()) {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { .. } => unreachable!("UAR013 is accepted, so nothing is refused"),
    }
}

/// [MF] SPZERO: whether the statement being executed was compiled with it, so that a space in a numeric item of USAGE
/// DISPLAY is the digit 0 where its value is used; its bytes stay as they are (HRCDRHCDIR64). The interpreter sets it
/// before each operation, from the block of the statement (`Block::spaces_zero` of cobaltite-ir).
pub fn set_spaces_zero(on: bool) {
    SPACES_ZERO.with(|s| s.set(on));
}

/// Runs `f`, which moves a constant before the run unit starts, with or without the rule `run.moved-floats` = nearest: a number
/// goes into a COMP-1 or COMP-2 item as the nearest binary number, the one "that comes closest to the required value"
/// (prwrit 1.4.4 of Object COBOL 4.1; docs/evidence/micro-focus.md#mf-move-floating), and else as the next one which is not further from zero.
pub fn with_nearest_floats<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = NEAREST_FLOATS.with(|b| b.replace(on));
    let out = f();
    NEAREST_FLOATS.with(|b| b.set(was));
    out
}

/// The rule `run.moved-floats` of the run unit, before it starts; see [`with_nearest_floats`].
pub fn set_nearest_floats(on: bool) {
    NEAREST_FLOATS.with(|b| b.set(on));
}

pub(crate) fn has_nearest_floats() -> bool {
    NEAREST_FLOATS.with(|b| b.get())
}

fn spaces_are_zero() -> bool {
    SPACES_ZERO.with(|s| s.get())
}

/// Runs `f` without SPZERO: for what is read as a number but is no numeric item of USAGE DISPLAY.
pub(crate) fn without_spaces_zero<T>(f: impl FnOnce() -> T) -> T {
    let was = SPACES_ZERO.with(|s| s.replace(false));
    let out = f();
    SPACES_ZERO.with(|s| s.set(was));
    out
}

/// [MF] Whether numbers have these rules of Micro Focus, before the run unit starts:
/// - a binary item with more digits than its picture is the point UAR013 where its characters are asked for; for the other
///   dialects the last digits of the picture are taken;
/// - a text which is moved to a number counts with 38 digits, the most a number has (HRLHLHPDF40G); 31 for the others;
/// - the sign of a negative number stays when its digits are cut to zero: "the sign is moved into the receiving item
///   independently of any truncation of the absolute numeric data. It is possible, therefore, for the numeric value to be
///   zero but for the sign to be negative" (HRLHLHDPF60RS005).
pub fn set_micro_focus_numbers(on: bool) {
    MICRO_FOCUS_NUMBERS.with(|b| b.set(on));
}

/// The most digits which a text has as a number.
pub(crate) fn most_digits_of_text() -> usize {
    if MICRO_FOCUS_NUMBERS.with(|b| b.get()) { 38 } else { 31 }
}

/// Whether zero can have the sign of a negative number in the running program: [MF] HRLHLHDPF60RS005; [HI] 3021-3-602-50, pp. 837
/// and 838.
pub(crate) fn zero_keeps_its_sign() -> bool {
    crate::running::sign_of_zero() != SignOfZero::Dropped
}

/// [MF] Whether an edited item can show such a zero as negative, which no page tells (UAR022). For Hitachi it is "positive or zero"
/// there (3021-3-602-50, p. 837; ISO/IEC FCD 1989:2001, pp. 330 and 331).
pub(crate) fn zero_is_edited_with_sign() -> bool {
    crate::running::sign_of_zero() == SignOfZero::Kept
}

/// Whether a number is below zero, for the sign of what is left of it.
pub(crate) fn is_below_zero<A: Arithmetic>(number: &A) -> bool {
    number.order(&A::from(Decimal::ZERO)).is_lt()
}

/// What the run unit does with the half byte which no digit of a packed item uses, before it starts (`unused-half-byte` of
/// dialects/*.toml).
pub fn set_unused_half(rule: UnusedHalf) {
    UNUSED_HALF.with(|r| r.set(rule));
}

pub(crate) fn unused_half_rule() -> UnusedHalf {
    UNUSED_HALF.with(|r| r.get())
}

/// What is decided on the unused half byte of a packed item with the policy of the running program, and at which point, if it is one.
fn decided_on_unused_half() -> Option<(&'static str, cobaltite_rules::unspecified::Decision<'static>)> {
    use crate::running::decide;
    let policy = cobaltite_rules::unspecified::Policy::default();
    match unused_half_rule() {
        UnusedHalf::LeftOut => None,
        UnusedHalf::MicroFocus => Some(("UAR020", decide("UAR020", &policy))),
        UnusedHalf::NotTold | UnusedHalf::Numeric => Some(("UAR027", decide("UAR027", &policy))),
    }
}

/// A packed item has an unused half byte, `half`, which is a digit but not zero: decided with the policy of the running program where
/// it is a point, `Err` with the refusal. Where it is accepted, and for GnuCOBOL, the half byte is no digit of the number.
fn unused_half(half: u8, is_comp_6: bool) -> Result<(), Fault> {
    let Some((_, decision)) = decided_on_unused_half() else { return Ok(()) };
    match decision.noted() {
        Ok(_left_out) => Ok(()),
        Err(_) => Err(Fault::UnusedHalf { half, is_comp_6 }),
    }
}

/// What [`Fault::UnusedHalf`] says; the Java translation throws the same text.
pub fn unused_half_text(half: u8, is_comp_6: bool) -> String {
    use cobaltite_rules::unspecified::Decision;
    let (code, decision) = decided_on_unused_half().expect("a point");
    let (usage, pages) = match (code, is_comp_6) {
        ("UAR020", false) => ("COMP-3", "HRLHLHCLANU942, HRLHLHDPF60RU033"),
        ("UAR020", true) => ("COMP-6", "HRCDRHCDIR21, HRLHLHCLANU942, HRLHLHDPF60RU033"),
        (_, false) => ("COMP-3", UNUSED_HALF_PAGES),
        (_, true) => ("COMP-6", UNUSED_HALF_PAGES),
    };
    let place = format!("not supported: reading a {usage} item whose first half byte, which none of its digits uses, is {half:X} and not zero ({pages})");
    match decision {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { .. } => unreachable!("internal error: {code} is accepted here"),
    }
}

/// The pages of UAR027.
const UNUSED_HALF_PAGES: &str = "Enterprise COBOL 6.5 Programming Guide, PDF pp. 451 and 464; RM/COBOL 12 Language Reference, COMPUTATIONAL-3 Usage \
                                 and COMPUTATIONAL-6 Usage; ANSI X3.23-1985, VI-47";

/// [MF] Zero with the sign of a negative number is moved to or from a numeric-edited item which shows signs: decided with
/// the policy of the running program (UAR022), `Err` with the refusal. Where it is accepted, it is zero without a sign. [HI] It is one
/// without a question.
pub(crate) fn negative_zero_edited() -> Result<(), Fault> {
    use cobaltite_rules::unspecified::Policy;
    if !zero_is_edited_with_sign() {
        return Ok(());
    }
    match crate::running::decide("UAR022", &Policy::default()).noted() {
        Ok(_not_negative) => Ok(()),
        Err(_) => Err(Fault::NegativeZero),
    }
}

/// What [`Fault::NegativeZero`] says; the Java translation throws the same text.
pub fn negative_zero_text() -> String {
    use cobaltite_rules::unspecified::{Decision, Policy};
    let place = "not supported: moving zero with the sign of a negative number to or from a numeric-edited item \
                 (HRLHLHPDF40G, HRLHLHDPF60RS005)";
    match crate::running::decide("UAR022", &Policy::default()) {
        Decision::Refuse(r) => r.with(place),
        Decision::Accept { .. } => unreachable!("internal error: UAR022 is accepted here"),
    }
}

/// [HI] What [`Fault::SignOfZero`] says; the Java translation throws the same text.
pub fn sign_of_zero_text() -> String {
    use cobaltite_rules::unspecified::{Decision, Policy};
    match crate::running::decide("URR071", &Policy::default()) {
        Decision::Refuse(r) => r.with(SIGN_OF_ZERO),
        Decision::Accept { .. } => unreachable!("internal error: URR071 is accepted here"),
    }
}

/// The statement which is refused at URR071.
pub const SIGN_OF_ZERO: &str = "not supported: storing a negative result which is cut to zero, as the program looks at the bytes of the item \
                                (3021-3-602-50, pp. 837 and 838)";

/// How the run unit reads DISPLAY numbers whose bytes are not digits, before it starts: by
/// the last four bits of each, or else as an error (`run.invalid-zoned`).
pub fn set_invalid_zoned(rule: InvalidZoned) {
    INVALID_ZONED.with(|r| r.set(rule));
}

/// How the run unit moves numeric items of USAGE DISPLAY to others, before it starts (`run.zoned-moves`).
pub fn set_zoned_moves(rule: ZonedMoves) {
    ZONED_MOVES.with(|r| r.set(rule));
}

pub(crate) fn moves_by_characters() -> bool {
    ZONED_MOVES.with(|r| r.get()) == ZonedMoves::ByCharacters
}

fn reads_low_bits() -> bool {
    INVALID_ZONED.with(|r| r.get()) == InvalidZoned::LowFourBits
}

/// Whether the error for an item without a valid number is run-time error 163 of Micro Focus.
pub(crate) fn stops_with_163() -> bool {
    INVALID_ZONED.with(|r| r.get()) == InvalidZoned::Error163
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignPlace {
    /// Part of the first or the last digit.
    First,
    Last,
    /// A character of its own.
    Leading,
    Trailing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Repr {
    /// USAGE DISPLAY. The place of the sign matters if it has one.
    Zoned(SignPlace),
    /// USAGE NATIONAL: the same in UTF-16.
    National(SignPlace),
    Packed,
    /// Packed, without a half byte for a sign: COMP-6 of RM/COBOL (p. 144 of its Language
    /// Reference Manual), which has no sign. With an odd number of digits the first half byte
    /// holds none of them, and is 0.
    UnsignedPacked,
    /// A digit in each byte, 0 to 9, and after them a byte for the sign if it has one: COMP-2
    /// with COMP2"DECIMAL" of Micro Focus, as ACUCOBOL-GT has it.
    Decimal,
    /// Big-endian, and only holds what the picture says.
    Binary,
    /// Big-endian, and holds whatever fits its bytes, as GnuCOBOL has it without
    /// `binary-truncate`.
    WholeBinary,
    /// COMP-5: in the order of the bytes of the machine, and holds whatever fits its bytes.
    Native { is_little: bool },
    /// What GnuCOBOL has for indexes, lengths and RETURN-CODE: as `Native`,
    /// but displayed with the digits of the description, or more if needed.
    Integer { is_little: bool },
    /// COMP-5 and COMP-X of Micro Focus, in the order of COMP-5 or big-endian. They hold
    /// whatever fits their bytes, and negative numbers as the complement of two, even if
    /// the picture has no sign. But whether there is a size error is by the picture.
    Wrapped { is_little: bool },
}

/// The number which goes into a field. Only one for 16 bytes in binary can have more than an `i128` has: then the number
/// with the same last 128 bits.
fn lowest_bits(value: BigInt) -> i128 {
    value.to_i128().unwrap_or_else(|| (value & BigInt::from(u128::MAX)).to_u128().expect("128 bits") as i128)
}

/// The description of a numeric item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Number {
    pub repr: Repr,
    pub digits: u32,
    pub scale: i32,
    pub signed: bool,
    /// How the sign is in the first or last digit of a zoned item, and in the last half byte of
    /// a packed one.
    #[serde(default)]
    pub signs: Signs,
}

/// Whether the first byte of a binary number is the last one, or `None` for others.
pub fn is_little(n: &Number) -> Option<bool> {
    match n.repr {
        Repr::Binary | Repr::WholeBinary => Some(false),
        Repr::Native { is_little } | Repr::Integer { is_little } => Some(is_little),
        Repr::Wrapped { is_little } => Some(is_little),
        Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked | Repr::Decimal | Repr::National(_) => None,
    }
}

/// The conventions of signs of `SIGN` of Micro Focus (HRCDRHCDIR61). The page gives the
/// characters of ASCII and EBCDIC (HRLHLHCLANU933); for the others, whose page has the same words
/// as the options `-Dca` to `-Dcv` of ACUCOBOL-GT, they are those of the Reference Manual of
/// ACUCOBOL-GT 8.1.3, 5-69 and 5-70. Packed numbers have the half bytes C and D for a sign, F for
/// none, unless told otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Signs {
    /// Positive: the digit; negative: the digit with the bit [`MINUS`], `p` to `y`.
    #[default]
    Ascii,
    /// Positive: `{` and `A` to `I`; negative: `}` and `J` to `R`.
    Ebcdic,
    /// Positive: the digit; negative: as with EBCDIC. Packed positive numbers have F.
    Acu,
    /// Positive: the digit; negative: `@` and `A` to `I`, the digit in 0x40.
    Mbp,
    /// Positive: the digit; negative: space and `!` to `)`, the digit in 0x20.
    Realia,
    /// As EBCDIC, but packed positive numbers have B.
    Ncr,
    /// As EBCDIC, but packed numbers without a sign have C.
    Vax,
    /// [MF] Of a decimal number only: COMP with COMP"UNPACKED", whose sign bytes are 0Dh and 0Ch (zms1742952256573,
    /// ldo1742952238637; RM/COBOL User's Guide 12, pp. 461-462). A digit byte above 09h or another sign byte is not
    /// read but refused, [`Fault::Unpacked`] (UDI016).
    Unpacked,
}

impl Signs {
    /// Whether positive numbers have a sign in their digit as well, as with EBCDIC.
    pub fn in_positive_digits(self) -> bool {
        matches!(self, Signs::Ebcdic | Signs::Ncr | Signs::Vax)
    }

    /// Whether packed numbers have other half bytes for their signs than C, D and F.
    pub fn changes_packed(self) -> bool {
        matches!(self, Signs::Acu | Signs::Ncr | Signs::Vax)
    }

    /// The last half byte of a packed number.
    fn packed(self, signed: bool, negative: bool) -> u8 {
        match (signed, negative, self) {
            (false, _, Signs::Vax) => 0xC,
            (false, ..) => 0xF,
            (true, true, _) => 0xD,
            (true, false, Signs::Ncr) => 0xB,
            (true, false, Signs::Acu) => 0xF,
            (true, false, _) => 0xC,
        }
    }

    /// Whether that half byte is a negative sign. B is one but with NCR (HRCDRHCDIR61: "SIGN"ASCII"
    /// はデータ項目を負として扱います").
    fn packed_negative(self, half: u8) -> bool {
        half == 0xD || half == 0xB && self != Signs::Ncr
    }

    /// The byte after the digits of a decimal number with a sign: D if negative, and if positive
    /// B with `-Dca` and C with `-Dcb`, `-Dci`, `-Dcm`, `-Dcn` and `-Dcr` (the Reference Manual of
    /// ACUCOBOL-GT 8.1.3, 5-70). `None` with VAX, which that table leaves out.
    pub fn decimal(self, negative: bool) -> Option<u8> {
        match (negative, self) {
            (_, Signs::Vax) => None,
            (true, _) => Some(0x0D),
            (false, Signs::Acu) => Some(0x0B),
            (false, _) => Some(0x0C),
        }
    }

    /// Whether that half byte is a valid sign.
    fn packed_valid(self, signed: bool, half: u8) -> bool {
        if signed {
            matches!(half, 0xC | 0xD | 0xF) || half == 0xB && self == Signs::Ncr
        } else {
            half == 0xF || half == self.packed(false, false)
        }
    }

    /// Whether a character is the digit with a sign where the sign is in a digit.
    fn is_signed_digit(self, b: u8) -> bool {
        let in_zone = |zone: u8| b & 0xF0 == zone && b & 0x0F <= 9;
        match self {
            // Unpacked is of decimal numbers only, which have no signs in their digits.
            Signs::Ascii | Signs::Unpacked => b.is_ascii_digit() || in_zone(0x70),
            Signs::Ebcdic | Signs::Ncr | Signs::Vax => matches!(b, b'{' | b'}' | b'A'..=b'R'),
            Signs::Acu => b.is_ascii_digit() || matches!(b, b'}' | b'J'..=b'R'),
            Signs::Mbp => b.is_ascii_digit() || in_zone(0x40),
            Signs::Realia => b.is_ascii_digit() || in_zone(0x20),
        }
    }
}

pub(crate) const MINUS: u8 = 0x40; // 'p' is '0' with this bit.

impl Number {
    /// A signed integer for the program's own use: an index or a counter.
    pub const fn counter(digits: u32) -> Number {
        Number { repr: Repr::Native { is_little: true }, digits, scale: 0, signed: true, signs: Signs::Ascii }
    }

    /// Whether it can have all numbers which fit its bytes, whatever the picture.
    pub fn holds_bytes(&self) -> bool {
        matches!(self.repr, Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. })
    }

    /// For one with USAGE NATIONAL: the same with USAGE DISPLAY.
    fn narrow(&self) -> Option<Number> {
        if let Repr::National(place) = self.repr { Some(Number { repr: Repr::Zoned(place), ..*self }) } else { None }
    }

    fn is_big_endian(&self) -> bool {
        matches!(self.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { is_little: false } | Repr::Integer { is_little: false } | Repr::Wrapped { is_little: false })
    }

    /// [MF] The digits of COMP-5 or COMP-X with a picture of an alphanumeric item of 1 to 16 bytes:
    /// "this is equivalent to specifying an integer item with 2, 4, 7, 9, 12, 14, 16 or 18
    /// decimal digit positions respectively" (the USAGE clause, lrpdf4 of Net Express 3.0 to
    /// 4.0, lhpdf40q of 5.0, HRLHLHPDF40Q of Enterprise Developer 2.1 to 3.0). From 4.0 on the page goes on
    /// with "... 18, 19, 21, 24, 26, 28, 31, 33, 36 or 38", 17 numbers for 16 sizes: 18 and 19 both have 8 bytes
    /// (HRLHLHCLANU935), of which the 18 of the older pages is taken, and 21 have 9.
    pub fn digits_of_alphanumeric(size: usize) -> Option<u32> {
        [2, 4, 7, 9, 12, 14, 16, 18, 21, 24, 26, 28, 31, 33, 36, 38].get(size.checked_sub(1)?).copied()
    }

    /// [MF] The digits of COMP-5 or COMP-X with a picture of an alphanumeric item, for what is stored in it: those of
    /// all that its bytes hold, but no more than 38, the most a number has (HRLHLHPDF40Q, HRLHLHCLANU943).
    pub fn digits_held(size: usize) -> u32 {
        Number::digits_of_bytes(size).min(38)
    }

    /// The digits of the picture as `DISPLAY`, and a MOVE to or a comparison with characters, count them, for a number of so many bytes. Such an
    /// item of an alphanumeric picture holds all that its bytes hold: a PIC X COMP-X item gets the
    /// statuses 254 and 255 (pracon of Server Express 2.0), so it has the digits of its bytes; but it
    /// is shown as the integer item which the USAGE clause makes it equal to, see
    /// [`Number::digits_of_alphanumeric`]. A numeric picture never has the digits of all its bytes,
    /// as these are the fewest which hold its digits.
    pub fn digits_shown(&self, size: usize) -> u32 {
        match self.repr {
            Repr::Wrapped { .. } if self.is_of_alphanumeric(size) => Number::digits_of_alphanumeric(size).unwrap_or(self.digits),
            _ => self.digits,
        }
    }

    /// Whether COMP-5 or COMP-X of so many bytes has a picture of X.
    fn is_of_alphanumeric(&self, size: usize) -> bool {
        self.scale == 0 && self.digits == Number::digits_held(size)
    }

    /// The digits which the largest number in so many bytes has.
    pub fn digits_of_bytes(size: usize) -> u32 {
        (0..size).fold(BigInt::from(1), |n, _| n * 256u32).to_string().len() as u32
    }

    pub fn form(&self) -> Form {
        // Only how many are shown is another matter for these.
        let repr = match self.repr {
            // More than 18 digits have 9 to 16 bytes, which `all_digits` counts so.
            Repr::WholeBinary | Repr::Native { .. } if self.digits > 18 => Repr::Wrapped { is_little: false },
            Repr::WholeBinary => Repr::Native { is_little: false },
            repr => repr,
        };
        let size = match self.digits {
            0..=4 => 2,
            5..=9 => 4,
            10..=18 => 8,
            // 9(19) of Micro Focus, and X(8), whose digits are those of its bytes.
            19 | 20 if !self.signed => 8,
            _ => 16,
        };
        let digits = Number { repr, ..*self }.all_digits(size).min(38);
        Form { integer: (digits as i32 - self.scale).max(0) as u32, decimals: self.scale.max(0) as u32 }
    }

    /// The digits it can have with this many bytes.
    pub(crate) fn all_digits(&self, size: usize) -> u32 {
        match (self.repr, size) {
            (Repr::Native { .. }, n) => Number::digits_of_bytes(n) - u32::from(self.signed && n >= 8),
            (Repr::Wrapped { .. }, n) => Number::digits_of_bytes(n),
            _ => self.digits,
        }
    }

    /// Whether its bytes are characters of an EBCDIC run unit, which are read and written as the
    /// same ASCII ones with the signs of IBM (`CHARSET"EBCDIC"` sets `SIGN"EBCDIC"`,
    /// HRCDRHCDIR1T).
    fn is_ebcdic(&self) -> bool {
        matches!(self.repr, Repr::Zoned(_)) && charset::ebcdic()
    }

    pub fn get(&self, bytes: &[u8]) -> Result<Decimal, Fault> {
        if let Some(n) = self.narrow() {
            return without_spaces_zero(|| charset::as_ascii(|| n.get(&narrow(bytes))));
        }
        if self.is_ebcdic() {
            // Only characters of the ASCII half can be digits or signs.
            let ascii = charset::ascii_view(bytes);
            if ascii.iter().any(|b| *b >= 0x80) {
                return Err(Fault::NotNumeric);
            }
            return charset::as_ascii(|| self.get(&ascii));
        }
        let value = match self.repr {
            Repr::Zoned(_) if reads_low_bits() => self.by_low_bits(bytes),
            Repr::Zoned(place) => {
                let separate = match place {
                    SignPlace::Leading => bytes.first(),
                    SignPlace::Trailing => bytes.last(),
                    SignPlace::First | SignPlace::Last => None,
                };
                if self.signed && separate.is_some_and(|s| !matches!(s, b'+' | b'-')) {
                    // [MF] SPZERO: no page tells what a space is where the sign is a character of its own.
                    if separate == Some(&b' ') && spaces_are_zero() {
                        return Err(Fault::SpacesWithSpzero("with a space where its sign is, a character of its own"));
                    }
                    return Err(Fault::NotNumeric);
                }
                let (digits, negative) = self.zoned(bytes);
                let mut value = 0i128;
                for &d in digits.iter() {
                    // [MF] SPZERO: each space is the digit 0 (HRCDRHCDIR64 of Visual COBOL 8.0 and 11.0).
                    let d = if d == b' ' && spaces_are_zero() { b'0' } else { d };
                    if !d.is_ascii_digit() {
                        return Err(Fault::NotNumeric);
                    }
                    value = value * 10 + (d - b'0') as i128;
                }
                if negative { -value } else { value }
            }
            Repr::Packed => {
                let mut value = Some(0i128);
                let (last, rest) = bytes.split_last().ok_or(Fault::NotNumeric)?;
                let unused = self.unused_half_of(bytes);
                for n in rest.iter().flat_map(|b| [b >> 4, b & 15]).chain([last >> 4]).skip(unused.is_some() as usize) {
                    if n > 9 {
                        return Err(Fault::NotNumeric);
                    }
                    value = value.and_then(|v| v.checked_mul(10)?.checked_add(n as i128));
                }
                let value = value.filter(|v| *v < power(38)).ok_or(Fault::NotNumeric)?;
                if let Some(half @ 1..) = unused {
                    // With 38 digits another half byte makes 39 of them, more than a number has.
                    if unused_half_rule() != UnusedHalf::LeftOut && (half > 9 || last & 15 <= 9 || self.digits == 38) {
                        return Err(Fault::NotNumeric);
                    }
                    unused_half(half, false)?;
                }
                match last & 15 {
                    0..=9 => return Err(Fault::NotNumeric),
                    half if self.signed && self.signs.packed_negative(half) => -value,
                    _ => value,
                }
            }
            Repr::UnsignedPacked => {
                // Each half byte is a digit, also the one at the left which an odd number of digits does not use; for GnuCOBOL that one
                // need not be.
                let halves: Vec<u8> = bytes.iter().flat_map(|b| [b >> 4, b & 15]).collect();
                let unused = halves.len().saturating_sub(self.digits as usize);
                let checked = if unused_half_rule() == UnusedHalf::LeftOut { unused } else { 0 };
                if halves[checked..].iter().any(|n| *n > 9) {
                    return Err(Fault::NotNumeric);
                }
                if let Some(half @ 1..) = self.unused_half_of(bytes) {
                    unused_half(half, true)?;
                }
                halves[unused..].iter().fold(0i128, |value, n| value * 10 + *n as i128)
            }
            Repr::Decimal => {
                let (digits, sign) = match bytes.split_last() {
                    Some((last, digits)) if self.signed => (digits, Some(*last)),
                    _ => (bytes, None),
                };
                let mut value = 0i128;
                for &d in digits {
                    if d > 9 {
                        // [MF] COMP"UNPACKED": what such a byte gives is not told (UDI016).
                        return Err(if self.signs == Signs::Unpacked { Fault::Unpacked(d) } else { Fault::NotNumeric });
                    }
                    value = value * 10 + d as i128;
                }
                match sign {
                    Some(s) if self.signs == Signs::Unpacked && !matches!(s, 0x0C | 0x0D) => return Err(Fault::Unpacked(s)),
                    Some(_) if sign == self.signs.decimal(true) => -value,
                    _ => value,
                }
            }
            Repr::National(_) => unreachable!("is narrow"),
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => {
                let mut all = [0; 16];
                all[..bytes.len()].copy_from_slice(bytes);
                if self.is_big_endian() {
                    all[..bytes.len()].reverse();
                }
                let top = 8 * (16 - bytes.len()) as u32;
                if self.signed {
                    i128::from_le_bytes(all) << top >> top
                } else {
                    // Of 16 bytes the highest bit is no sign (RM/COBOL User's Guide 12, p. 466), and there is no room for it.
                    let value = i128::from_le_bytes(all);
                    if value < 0 {
                        return Err(Fault::HighestBit);
                    }
                    value
                }
            }
        };
        Ok(Decimal::new(value, self.scale))
    }

    /// As JSON GENERATE and XML GENERATE write it: without zeros at the front, but at
    /// least one digit before the point, and all decimals. A binary number which is cut
    /// to its picture has only those digits.
    pub fn generated(&self, bytes: &[u8], point: char) -> Result<String, Fault> {
        self.refuses_spaces(bytes, "in XML GENERATE or JSON GENERATE")?;
        let mut value = self.get(bytes)?.value;
        if matches!(self.repr, Repr::Binary | Repr::Native { .. } | Repr::Integer { .. }) {
            value %= power(self.digits);
        }
        let decimals = self.scale.max(0) as usize;
        let mut digits = format!("{:0>width$}", value.unsigned_abs(), width = decimals + 1);
        if value != 0 {
            digits.extend(std::iter::repeat_n('0', (-self.scale).max(0) as usize));
        }
        if decimals > 0 {
            digits.insert(digits.len() - decimals, point);
        }
        Ok(if value < 0 { format!("-{digits}") } else { digits })
    }

    /// [MF] SPZERO: a numeric item of USAGE DISPLAY with a space in it, used `how`, where no page tells whether the
    /// space is a zero: HRCDRHCDIR64 names no operations, and old KB 3871 only IF statements, MOVEs and calculations,
    /// with the bytes kept for STRING and DISPLAY. Only while a statement compiled with SPZERO is executed.
    pub fn refuses_spaces(&self, bytes: &[u8], how: &'static str) -> Result<(), Fault> {
        if spaces_are_zero() && matches!(self.repr, Repr::Zoned(_)) && bytes.contains(&charset::local(b' ')) {
            return Err(Fault::SpacesWithSpzero(how));
        }
        Ok(())
    }

    /// A zoned number as GnuCOBOL reads it, also where its bytes are not digits: each digit is
    /// the last four bits of its byte, also 10 to 15. With ASCII signs the byte with the sign
    /// is negative with the zone of the negative ones (`p` to `y` and others, as `}`); a sign
    /// of its own is negative if it is `-`.
    fn by_low_bits(&self, bytes: &[u8]) -> i128 {
        let Repr::Zoned(place) = self.repr else { unreachable!("only for zoned numbers") };
        let n = bytes.len();
        let (digits, negative): (Cow<[u8]>, bool) = match place {
            _ if !self.signed || n == 0 => (bytes.into(), false),
            SignPlace::Leading => (bytes[1..].into(), bytes[0] == b'-'),
            SignPlace::Trailing => (bytes[..n - 1].into(), bytes[n - 1] == b'-'),
            SignPlace::First | SignPlace::Last => {
                let at = if place == SignPlace::First { 0 } else { n - 1 };
                let b = bytes[at];
                let (digit, negative) = if self.signs == Signs::Ascii { (b, b & 0xF0 == 0x70) } else { self.without_sign(b) };
                let mut digits = Cow::from(bytes);
                digits.to_mut()[at] = digit;
                (digits, negative)
            }
        };
        let value = digits.iter().fold(0i128, |value, d| value * 10 + (d & 0x0F) as i128);
        if negative { -value } else { value }
    }

    /// The digits of a zoned number, the one with the sign in it without the sign, and whether
    /// it is negative.
    fn zoned<'a>(&self, bytes: &'a [u8]) -> (Cow<'a, [u8]>, bool) {
        let Repr::Zoned(place) = self.repr else { unreachable!("only for zoned numbers") };
        let n = bytes.len();
        if !self.signed || n == 0 {
            return (bytes.into(), false);
        }
        let at = match place {
            SignPlace::First => 0,
            SignPlace::Last => n - 1,
            SignPlace::Leading => return (bytes[1..].into(), bytes[0] == b'-'),
            SignPlace::Trailing => return (bytes[..n - 1].into(), bytes[n - 1] == b'-'),
        };
        let (digit, negative) = self.without_sign(bytes[at]);
        let mut digits = Cow::from(bytes);
        if digit != bytes[at] {
            digits.to_mut()[at] = digit;
        }
        (digits, negative)
    }

    /// A character with a sign in it as the digit without the sign, and whether the sign is
    /// negative, of ASCII bytes (with EBCDIC those of [`charset::ascii_view`]). Other characters
    /// are as they are. With other signs those of Micro Focus are read as well, which its runtime
    /// does (HRCDRHCDIR61), but not with MBP, whose signs only a program with them reads, as the
    /// page says, and not with EBCDIC, whose page does not tell it.
    pub(crate) fn without_sign(&self, b: u8) -> (u8, bool) {
        let ibm = self.signs.in_positive_digits();
        let ibm_negative = ibm || self.signs == Signs::Acu;
        let low = b & 0x0F;
        match b {
            b'{' if ibm => (b'0', false),
            b'A'..=b'I' if ibm => (b - b'A' + b'1', false),
            b'}' if ibm_negative => (b'0', true),
            b'J'..=b'R' if ibm_negative => (b - b'J' + b'1', true),
            _ if self.signs == Signs::Mbp => if b & 0xF0 == 0x40 && low <= 9 { (b'0' + low, true) } else { (b, false) },
            _ if self.signs == Signs::Realia && b & 0xF0 == 0x20 && low <= 9 => (b'0' + low, true),
            _ if b & 0xF0 == 0x70 && low <= 9 && (self.signs == Signs::Ascii || !charset::viewed()) => (b & !MINUS, true),
            _ => (b, false),
        }
    }

    /// A digit with the sign in it.
    fn with_sign(&self, digit: u8, negative: bool) -> u8 {
        let d = digit - b'0';
        match (self.signs, negative) {
            (s, false) if s.in_positive_digits() => b"{ABCDEFGHI"[d as usize],
            (_, false) => digit,
            (Signs::Ascii, true) => digit | MINUS,
            (Signs::Mbp, true) => 0x40 | d,
            (Signs::Realia, true) => 0x20 | d,
            (_, true) => b"}JKLMNOPQR"[d as usize],
        }
    }

    /// Its digits as characters, without the sign. Those of a zoned number
    /// are as they are, even if they are no digits.
    /// With EBCDIC they are EBCDIC.
    pub(crate) fn characters(&self, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
        if let Some(n) = self.narrow() {
            return n.characters(&narrow(bytes));
        }
        if charset::ebcdic() {
            let bytes = if self.is_ebcdic() { charset::ascii_view(bytes) } else { bytes.to_vec() };
            return charset::as_ascii(|| self.characters(&bytes)).map(|c| charset::from_ascii_view(&c));
        }
        if let Repr::Zoned(_) = self.repr {
            return Ok(self.zoned(bytes).0.into_owned());
        }
        // [MF] PIC X(2) COMP-X is "equivalent to specifying an integer item" with 4 digits (HRLHLHPDF40Q). A larger number, which
        // the bytes hold, loses its first digits: "the type of the data item described by Pic X(05) Comp-X is 12 digits, and that
        // is what is relevant in a move from numeric to alphanumeric", so 1099511627775 is "099511627775 " (the vendor's
        // forum, docs/evidence/micro-focus.md#mf-binary-beyond-picture).
        let digits = self.digits_shown(bytes.len());
        let value = self.get(bytes)?.value.unsigned_abs();
        if value >= power(digits) as u128 && self.is_beyond_a_point(bytes.len()) && MICRO_FOCUS_NUMBERS.with(|b| b.get()) {
            beyond_picture(value, digits)?;
        }
        self.last_digits(bytes)
    }

    /// [MF] Whether no page tells which digits characters get of a number of so many bytes which has more than its picture:
    /// a binary item with a numeric picture (UAR013). Those of a picture of X are told, see [`Number::digits_shown`], but
    /// for 38 digits, where a picture of 9 is the same here.
    pub fn is_beyond_a_point(&self, size: usize) -> bool {
        match self.repr {
            Repr::Wrapped { .. } => !self.is_of_alphanumeric(size) || self.digits == 38,
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } => true,
            _ => false,
        }
    }

    /// The last digits, as many as `DISPLAY` counts, whatever is before them.
    pub(crate) fn last_digits(&self, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
        let digits = self.digits_shown(bytes.len());
        let value = self.get(bytes)?.value.unsigned_abs() % power(digits) as u128;
        Ok(format!("{value:0width$}", width = digits as usize).into_bytes())
    }

    /// Puts digits back which [`characters`](Number::characters) gave, some of
    /// them with others in their place. The sign stays as it is.
    pub fn put_characters(&self, bytes: &mut [u8], new: &[u8]) -> Result<(), Fault> {
        if let Some(n) = self.narrow() {
            let mut all = narrow(bytes);
            n.put_characters(&mut all, new)?;
            bytes.copy_from_slice(&widen(&all));
            return Ok(());
        }
        if charset::ebcdic() {
            let new = charset::ascii_view(new);
            if !self.is_ebcdic() {
                return charset::as_ascii(|| self.put_characters(bytes, &new));
            }
            let mut ascii = charset::ascii_view(bytes);
            charset::as_ascii(|| self.put_characters(&mut ascii, &new))?;
            bytes.copy_from_slice(&charset::from_ascii_view(&ascii));
            return Ok(());
        }
        let old = self.characters(bytes)?;
        let changed = || (0..old.len().min(new.len())).filter(|&i| old[i] != new[i]);
        if changed().any(|i| !new[i].is_ascii_digit()) {
            return Err(Fault::NotNumeric);
        }
        let first = (self.signed && self.repr == Repr::Zoned(SignPlace::Leading)) as usize;
        let with_sign = match self.repr {
            Repr::Zoned(SignPlace::First) if self.signed => Some(0),
            Repr::Zoned(SignPlace::Last) if self.signed => old.len().checked_sub(1),
            _ => None,
        };
        for i in changed() {
            let b = &mut bytes[first + i];
            *b = if with_sign == Some(i) { self.with_sign(new[i], self.without_sign(*b).1) } else { new[i] };
        }
        Ok(())
    }

    /// Whether the bytes are a number of this kind.
    pub(crate) fn is_valid(&self, bytes: &[u8]) -> bool {
        if let Some(n) = self.narrow() {
            return charset::as_ascii(|| n.is_valid(&narrow(bytes)));
        }
        if self.is_ebcdic() {
            let ascii = charset::ascii_view(bytes);
            return charset::as_ascii(|| self.is_valid(&ascii));
        }
        match self.repr {
            Repr::Zoned(place) => {
                let n = bytes.len();
                let sign = |b: u8| matches!(b, b'+' | b'-');
                // With the signs of IBM a digit without one is not valid where the sign is: the
                // NUMERIC test needs a valid sign (HRLHLHPDF60H), and HRLHLHCLANU933 has none.
                let digit = |(i, b): (usize, &u8)| {
                    let with_sign = self.signed
                        && match place {
                            SignPlace::First => i == 0,
                            SignPlace::Last => i == n - 1,
                            _ => false,
                        };
                    if with_sign { self.signs.is_signed_digit(*b) } else { b.is_ascii_digit() }
                };
                let sign_ok = !self.signed
                    || match place {
                        SignPlace::Leading => bytes.first().is_some_and(|b| sign(*b)),
                        SignPlace::Trailing => bytes.last().is_some_and(|b| sign(*b)),
                        _ => true,
                    };
                let digits = match place {
                    SignPlace::Leading if self.signed && n > 0 => &bytes[1..],
                    SignPlace::Trailing if self.signed && n > 0 => &bytes[..n - 1],
                    _ => bytes,
                };
                sign_ok && digits.iter().enumerate().all(digit)
            }
            Repr::Packed => {
                // Each half byte but the sign is a digit, also the one which no digit of the picture uses.
                let Some((last, rest)) = bytes.split_last() else { return false };
                let all_digits = last >> 4 <= 9 && rest.iter().all(|b| b >> 4 <= 9 && b & 15 <= 9);
                let is_too_long = self.digits == 38 && unused_half_rule() != UnusedHalf::LeftOut && self.unused_half_of(bytes).is_some_and(|half| half != 0);
                all_digits && !is_too_long && self.signs.packed_valid(self.signed, last & 15)
            }
            // Each byte has two digits (p. 219 of the Language Reference Manual of RM/COBOL).
            Repr::UnsignedPacked => bytes.iter().all(|b| b >> 4 <= 9 && b & 15 <= 9),
            Repr::Decimal => {
                let sign = bytes.last().copied();
                let sign_ok = !self.signed || sign.is_some() && (sign == self.signs.decimal(true) || sign == self.signs.decimal(false));
                self.get(bytes).is_ok() && sign_ok
            }
            Repr::National(_) => unreachable!("is narrow"),
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => true,
        }
    }

    /// [GC] Whether a MOVE from or to it goes by its characters with `run.zoned-moves = "by-characters"`: USAGE
    /// DISPLAY with the signs of ASCII, without P in its picture. Others were not measured.
    pub(crate) fn moves_characters(&self) -> bool {
        matches!(self.repr, Repr::Zoned(_)) && self.signs == Signs::Ascii && !charset::ebcdic() && (0..=self.digits as i32).contains(&self.scale)
    }

    /// [GC] A MOVE from this zoned number to another, `to`, as cobc 3.2 does it with all values of `-std` (measured
    /// 2026-12-23, docs/dialects/compatibility/execution.md "MOVE of DISPLAY numbers which are not digits"), also where the characters
    /// are not digits. Both are [`moves_characters`](Number::moves_characters).
    /// - Of the same description: the bytes, as they are.
    /// - Otherwise the characters of the digits, aligned by the point, with `0` where there are none, and a space or
    ///   x"00" among them is `0`. The character of a digit with the sign in it is that digit, `p` to `y` the digit
    ///   and negative, any other `0`; a sign of its own is negative only if it is `-`.
    /// - A sign of its own gets `+` or `-`; a negative sign in a digit sets the bit x"40" of its character, whatever
    ///   that is, and a positive one leaves it as it is.
    pub(crate) fn moved_by_characters(&self, bytes: &[u8], to: &Number, target: &mut [u8]) {
        if self == to && bytes.len() == target.len() {
            target.copy_from_slice(bytes);
            return;
        }
        let Repr::Zoned(to_place) = to.repr else { unreachable!("only for zoned numbers") };
        let (digits, negative) = self.digits_by_characters(bytes);
        let separate = to.signed && matches!(to_place, SignPlace::Leading | SignPlace::Trailing);
        let first = (separate && to_place == SignPlace::Leading) as usize;
        let count = target.len() - separate as usize;
        // The place of the first digit of `to` in those of `self`: the digits before their points are counted.
        let shift = (self.digits as i64 - self.scale as i64) - (to.digits as i64 - to.scale as i64);
        for k in 0..count {
            let c = usize::try_from(shift + k as i64).ok().and_then(|i| digits.get(i)).copied().unwrap_or(b'0');
            target[first + k] = if c == b' ' || c == 0 { b'0' } else { c };
        }
        if !to.signed {
            return;
        }
        match to_place {
            SignPlace::Leading => target[0] = if negative { b'-' } else { b'+' },
            SignPlace::Trailing => target[count] = if negative { b'-' } else { b'+' },
            SignPlace::First if negative => target[0] |= MINUS,
            SignPlace::Last if negative => target[count - 1] |= MINUS,
            SignPlace::First | SignPlace::Last => {}
        }
    }

    /// [GC] The characters of the digits of a zoned number, as cobc 3.2 moves them (measured 2026-12-23), and whether it
    /// is negative. The character of a digit with the sign in it is the digit, `p` to `y` the digit and negative, a
    /// space a space, and any other `0`; a sign of its own is negative only if it is `-`.
    pub(crate) fn digits_by_characters<'a>(&self, bytes: &'a [u8]) -> (Cow<'a, [u8]>, bool) {
        let Repr::Zoned(place) = self.repr else { unreachable!("only for zoned numbers") };
        let n = bytes.len();
        match place {
            _ if !self.signed || n == 0 => (bytes.into(), false),
            SignPlace::Leading => (bytes[1..].into(), bytes[0] == b'-'),
            SignPlace::Trailing => (bytes[..n - 1].into(), bytes[n - 1] == b'-'),
            SignPlace::First | SignPlace::Last => {
                let at = if place == SignPlace::First { 0 } else { n - 1 };
                let (digit, negative) = match bytes[at] {
                    b @ (b'0'..=b'9' | b' ') => (b, false),
                    b @ 0x70..=0x79 => (b & !MINUS, true),
                    _ => (b'0', false),
                };
                let mut digits = Cow::from(bytes);
                digits.to_mut()[at] = digit;
                (digits, negative)
            }
        }
    }

    /// [GC] Where cobc 3.2 changes the source of such a MOVE, and what it puts there (measured 2026-12-23): a sign which
    /// is not valid becomes `+` where it is a character of its own, and `0` in a digit, unless it is a space there.
    pub(crate) fn rewritten_sign(&self, bytes: &[u8]) -> Option<(usize, u8)> {
        let Repr::Zoned(place) = self.repr else { return None };
        let n = bytes.len();
        if !self.signed || n == 0 {
            return None;
        }
        let (at, new) = match place {
            SignPlace::Leading => (0, b'+'),
            SignPlace::Trailing => (n - 1, b'+'),
            SignPlace::First => (0, b'0'),
            SignPlace::Last => (n - 1, b'0'),
        };
        let valid = match place {
            SignPlace::Leading | SignPlace::Trailing => matches!(bytes[at], b'+' | b'-'),
            SignPlace::First | SignPlace::Last => matches!(bytes[at], b'0'..=b'9' | 0x70..=0x79 | b' '),
        };
        (!valid).then_some((at, new))
    }

    /// The class test NUMERIC of a packed item with an unused half byte which is not zero is the point UAR020 or UAR027 too, but
    /// where the manual tells what is NUMERIC (RM/COBOL 12 Language Reference, Class Condition).
    pub fn refuses_unused_half(&self, bytes: &[u8]) -> Result<(), Fault> {
        match self.repr {
            Repr::Packed | Repr::UnsignedPacked if unused_half_rule() != UnusedHalf::Numeric => {
                self.get(bytes).err().filter(|f| matches!(f, Fault::UnusedHalf { .. })).map_or(Ok(()), Err)
            }
            _ => Ok(()),
        }
    }

    /// The first half byte of a packed item, where none of its digits uses it.
    pub fn unused_half_of(&self, bytes: &[u8]) -> Option<u8> {
        let has_one = match self.repr {
            Repr::Packed => self.digits % 2 == 0,
            Repr::UnsignedPacked => self.digits % 2 == 1,
            _ => false,
        };
        (has_one && bytes.len() == self.digits as usize / 2 + 1).then(|| bytes[0] >> 4)
    }

    /// Whether the number is packed and has a half byte which none of its digits uses.
    pub fn has_unused_half(&self) -> bool {
        match self.repr {
            Repr::Packed => self.digits % 2 == 0,
            Repr::UnsignedPacked => self.digits % 2 == 1,
            _ => false,
        }
    }

    /// Of two packed numbers, whether a comparison of them can end the run with [`Self::refuses_compared`]: one has an unused half byte,
    /// and they are not two for which cobc 3.2 always leaves it out. It does for integers of up to 18 digits, but not for COMP-6 with
    /// COMP-6 of the same number of digits (measured for all pairs).
    pub fn can_be_refused_compared(&self, other: &Number) -> bool {
        let is_small_integer = |n: &Number| n.scale == 0 && n.digits <= 18;
        let is_same_comp_6 = self.repr == Repr::UnsignedPacked && other.repr == Repr::UnsignedPacked && self.digits == other.digits;
        let is_left_out = is_small_integer(self) && is_small_integer(other) && !is_same_comp_6;
        (self.has_unused_half() || other.has_unused_half()) && !is_left_out
    }

    /// [GC] An item of a comparison in which cobc 3.2 may count the unused half byte, by the descriptions of both (measured;
    /// `unused_half::compared` of cobaltite-ir): one which is not zero ends the run.
    pub fn refuses_compared(&self, bytes: &[u8]) -> Result<(), Fault> {
        if unused_half_rule() == UnusedHalf::LeftOut && self.unused_half_of(bytes).is_some_and(|half| half != 0) {
            return Err(Fault::UnusedHalfCompared);
        }
        Ok(())
    }

    /// The order of two numbers of this description as keys of SORT and MERGE, each with its bytes. [GC] An unused half byte which is not
    /// zero counts there as one more digit, 10 to 15 for A to F, as in cobc 3.2 (measured).
    pub(crate) fn order_of_keys(&self, (a, x): (&[u8], Decimal), (b, y): (&[u8], Decimal)) -> std::cmp::Ordering {
        let half = |bytes: &[u8]| self.unused_half_of(bytes).filter(|_| unused_half_rule() == UnusedHalf::LeftOut).unwrap_or(0) as i128;
        let (p, q) = (half(a), half(b));
        if p == 0 && q == 0 {
            return x.compare(y);
        }
        let whole = |bytes: &[u8], half: i128, number: Decimal| {
            let is_negative = self.repr == Repr::Packed && self.signed && bytes.last().is_some_and(|b| self.signs.packed_negative(b & 15));
            if is_negative { (-half, -number.value.abs()) } else { (half, number.value.abs()) }
        };
        whole(a, p, x).cmp(&whole(b, q, y))
    }

    /// [GC] MOVE of a packed item whose unused half byte is not zero to a packed item, as cobc 3.2 does it (measured): the bytes as they
    /// are to one of the same description; else its half bytes, that one too, aligned by the point and cut to the digits of the
    /// receiver, so that the half byte is a digit of one with more digits before the point. `false` if it is no such MOVE.
    pub(crate) fn moved_with_half(&self, bytes: &[u8], to: &Number, target: &mut [u8]) -> Result<bool, Fault> {
        let is_packed = |n: &Number| matches!(n.repr, Repr::Packed | Repr::UnsignedPacked);
        if unused_half_rule() != UnusedHalf::LeftOut || !is_packed(self) || !is_packed(to) || self.unused_half_of(bytes).is_none_or(|half| half == 0) {
            return Ok(false);
        }
        let is_negative = self.get(bytes)?.value < 0 || self.repr == Repr::Packed && self.signed && bytes.last().is_some_and(|b| self.signs.packed_negative(b & 15));
        if self == to {
            target.copy_from_slice(bytes);
            return Ok(true);
        }
        let halves = |bytes: &[u8]| bytes.iter().flat_map(|b| [b >> 4, b & 15]).collect::<Vec<u8>>();
        let mut from = halves(bytes);
        let mut out = vec![0; 2 * target.len()];
        let signs = |n: &Number| (n.repr == Repr::Packed) as usize;
        from.truncate(from.len() - signs(self));
        // The place of a digit is counted from the point: 0 is that of the units.
        let (from_end, to_end) = (from.len() as i64 - 1, (out.len() - signs(to)) as i64 - 1);
        for place in -(to.scale as i64)..(to.digits as i64 - to.scale as i64) {
            let at = from_end - (place + self.scale as i64);
            if let Some(half) = usize::try_from(at).ok().and_then(|at| from.get(at)) {
                out[(to_end - (place + to.scale as i64)) as usize] = *half;
            }
        }
        if to.repr == Repr::Packed {
            *out.last_mut().expect("a sign") = to.signs.packed(to.signed, is_negative);
        }
        for (b, two) in target.iter_mut().zip(out.chunks_exact(2)) {
            *b = two[0] << 4 | two[1];
        }
        Ok(true)
    }

    /// [GC] What ADD, SUBTRACT and the step of PERFORM VARYING with a single number do with the unused half byte of a packed
    /// item, as cobc 3.2 does it (measured). `number` is the sum, computed with the digits of the picture.
    ///
    /// - With a phrase for size errors, a half byte which is not zero is a digit too many: a size error, and the item stays.
    /// - Without one, a `small` number and COMP-3 without decimals of up to 18 digits, not ROUNDED: where the amount grows, the
    ///   half byte is one more digit of the sum, whose own carry is lost; where it shrinks, it becomes zero. Zero changes nothing,
    ///   in any packed item.
    /// - Otherwise `None`: the item is stored as by the other statements, with a half byte of zero.
    ///
    /// With P at the end of the PICTURE it depends on the amount whether the half byte counts, and with a phrase a carry goes into it: a
    /// fault.
    ///
    /// A half byte which is no digit gives numbers without a meaning but in the second case: it is not a valid number.
    pub fn add_with_half(&self, bytes: &mut [u8], number: &impl Arithmetic, rounded: bool, has_phrase: bool, small: bool) -> Result<Option<bool>, Fault> {
        if unused_half_rule() != UnusedHalf::LeftOut {
            return Ok(None);
        }
        let Some(half) = self.unused_half_of(bytes) else { return Ok(None) };
        if self.scale < 0 {
            let is_carried = || has_phrase && !self.put(&mut bytes.to_vec(), number.clone(), rounded, true);
            return if half != 0 || is_carried() { Err(Fault::UnusedHalfWithP) } else { Ok(None) };
        }
        let is_small = small && !rounded && !has_phrase;
        if !is_small {
            return match half {
                0 => Ok(None),
                1..=9 => Ok(has_phrase.then_some(false)),
                _ => Err(Fault::NotNumeric),
            };
        }
        let present = self.get(bytes)?;
        let added = Exact::from(present).opposite().sum(&number.exact(), Form { integer: 38, decimals: 0 })?;
        if added.order(&Decimal::new(0, 0).into()).is_eq() {
            return Ok(Some(true));
        }
        if self.repr != Repr::Packed || self.scale != 0 || self.digits > 18 {
            return if half > 9 { Err(Fault::NotNumeric) } else { Ok(None) };
        }
        let mut added = added.decimal().and_then(|d| d.to_integer()).ok_or(Fault::NotNumeric)?;
        // Only BINARY-LONG UNSIGNED is as large. cobc takes it as a signed number: SUBTRACT always, ADD to fewer than ten digits.
        if added.abs() > i32::MAX as i128 && (added < 0 || self.digits < 10) {
            if half == 0 {
                // As any other receiver, with the number which the item has.
                return Ok(None);
            }
            added -= added.signum() << 32;
        }
        let is_negative = self.signed && self.signs.packed_negative(bytes[bytes.len() - 1] & 15);
        let (digits, amount, all) = (present.value.abs(), added.abs(), power(self.digits));
        if (added < 0) != is_negative {
            // It is stored with the sign of the difference, and without the half byte.
            let left = present.value + added;
            return Ok(Some(self.put(bytes, Decimal::new(left, 0), false, false)));
        }
        let sum = digits + amount;
        let below = power(self.digits - 1);
        let is_reached = amount >= below || digits % below + amount % below >= below;
        let half = if half <= 9 || is_reached { (half as i128 + sum / all).rem_euclid(10) as u8 } else { half };
        let sign = bytes[bytes.len() - 1] & 15;
        let mut rest = sum % all;
        for (i, b) in bytes.iter_mut().enumerate().rev() {
            let mut next = || {
                let digit = (rest % 10) as u8;
                rest /= 10;
                digit
            };
            let low = if i == self.digits as usize / 2 { sign } else { next() };
            *b = next() << 4 | low;
        }
        bytes[0] |= half << 4;
        Ok(Some(true))
    }

    /// [GC] The amount which one integer adds to an item, as a signed number of 32 bits: the sum, `number`, less what the item
    /// has. 4000000000 added in four bytes without a sign is -294967296. See [`Number::add_in_bits`].
    fn add_in_bits_amount(number: &impl Arithmetic, present: &Exact) -> Result<i128, Fault> {
        let difference = number.exact().sum(&present.clone().opposite(), Form { integer: 0, decimals: 0 })?;
        let modulus = BigInt::from(1u8) << 32u32;
        let mut low = difference.digits(0, false) % &modulus;
        if low.is_negative() { low += &modulus; }
        let low = low.to_i128().expect("32 bits");
        Ok(if low >= 1 << 31 { low - (1 << 32) } else { low })
    }

    /// [GC] One integer added to or subtracted from this item, in the bits of the receiver, or as a signed number of 32 bits
    /// (design/move-arithmetic.md, "a single integer added to a binary item"). Answers:
    /// - `None` when it does not apply: not GnuCOBOL, not one integer (`ADDS_SMALL`), with ROUNDED or a phrase, a packed item
    ///   with P or one of 10 or more digits before the point or with an unused half byte which is not zero (which `add_with_half`
    ///   has), and a binary item which is cut except in the step of PERFORM VARYING (`STEPS`);
    /// - rule 1 (an integer in binary which is not cut to its picture, and with `STEPS` any binary item without decimals): the old
    ///   bits and the amount, modulo the bytes;
    /// - rule 2 (every other receiver): the sum with that amount, stored as before; a packed item with an unused half byte is
    ///   stored through `add_with_half`, where a zero half byte can count as one digit more.
    pub fn add_in_bits(
        &self,
        bytes: &mut [u8],
        number: &impl Arithmetic,
        rounded: bool,
        checked: bool,
        unchecked: crate::statements::Unchecked,
    ) -> Result<Option<bool>, Fault> {
        if unused_half_rule() != UnusedHalf::LeftOut || !unchecked.adds_small() || rounded || checked || unchecked.reports() {
            return Ok(None);
        }
        if self.scale < 0 || matches!(self.repr, Repr::Wrapped { .. }) { return Ok(None); }
        let is_packed = matches!(self.repr, Repr::Packed | Repr::UnsignedPacked);
        if is_packed && self.unused_half_of(bytes).is_some_and(|half| half != 0) {
            return Ok(None);
        }
        let is_binary = matches!(self.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. });
        let holds_bytes = matches!(self.repr, Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. });
        let bits_receiver = self.scale == 0 && (holds_bytes || unchecked.steps() && is_binary);
        if unchecked.steps() && !bits_receiver {
            return Ok(None);
        }
        if bits_receiver {
            let present = self.get(bytes)?;
            let amount = Self::add_in_bits_amount(number, &present.exact())?;
            let n = bytes.len();
            let big = self.is_big_endian();
            let mut old = 0u128;
            if big {
                for &b in bytes.iter() { old = old << 8 | u128::from(b); }
            } else {
                for (i, &b) in bytes.iter().enumerate() { old |= u128::from(b) << (8 * i); }
            }
            let mask = if n >= 16 { u128::MAX } else { (1u128 << (8 * n)) - 1 };
            let new = old.wrapping_add(amount as u128) & mask;
            if big {
                for (i, b) in bytes.iter_mut().enumerate() { *b = (new >> (8 * (n - 1 - i))) as u8; }
            } else {
                for (i, b) in bytes.iter_mut().enumerate() { *b = (new >> (8 * i)) as u8; }
            }
            return Ok(Some(true));
        }
        if self.repr == Repr::Binary { return Ok(None); }
        if is_packed && self.digits as i32 - self.scale.max(0) >= 10 { return Ok(None); }
        let present = self.get(bytes)?;
        let amount = Self::add_in_bits_amount(number, &present.exact())?;
        let new = present.exact().sum(&Exact::new(BigInt::from(amount), 0), Form { integer: 38, decimals: 0 })?;
        if self.repr == Repr::Packed && self.has_unused_half() {
            if let Some(fits) = self.add_with_half(bytes, &new, false, false, true)? { return Ok(Some(fits)); }
        }
        let fits = self.put_result(bytes, new, false, false);
        Ok(Some(fits))
    }

    /// [MF] Whether an item like this has the sign of a negative number whose digits are cut to zero (HRLHLHDPF60RS005):
    /// one with digits and a sign, and not a binary one.
    pub fn has_sign_of_zero(&self) -> bool {
        self.signed && matches!(self.repr, Repr::Zoned(_) | Repr::National(_) | Repr::Packed | Repr::Decimal)
    }

    /// [MF] Whether it is zero with the sign of a negative number (HRLHLHDPF60RS005), where the running program keeps that sign. Not
    /// where the bytes are no number.
    pub fn is_negative_zero(&self, bytes: &[u8]) -> bool {
        self.signed && zero_keeps_its_sign() && self.is_zero_with_minus(bytes)
    }

    /// Whether these are the bytes of a zero with a minus sign, whatever the rules are: for the translation to Java, in which no
    /// program runs. Not where the bytes are no number.
    pub fn is_zero_with_minus(&self, bytes: &[u8]) -> bool {
        if !self.signed {
            return false;
        }
        if let Some(n) = self.narrow() {
            return charset::as_ascii(|| n.is_zero_with_minus(&narrow(bytes)));
        }
        if self.is_ebcdic() {
            let ascii = charset::ascii_view(bytes);
            return charset::as_ascii(|| self.is_zero_with_minus(&ascii));
        }
        let has_minus = match self.repr {
            Repr::Zoned(_) => self.zoned(bytes).1,
            Repr::Packed => bytes.last().is_some_and(|b| self.signs.packed_negative(b & 15)),
            Repr::Decimal => bytes.last().copied().is_some_and(|b| Some(b) == self.signs.decimal(true)),
            _ => false,
        };
        has_minus && self.get(bytes).is_ok_and(Decimal::is_zero)
    }

    /// Stores a number, aligned by the decimal point. If digits are lost at
    /// the front that is a size error: it tells so and does not store
    /// anything if `checked`, and otherwise stores the others.
    pub fn put(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> bool {
        self.put_signed(bytes, number, rounded, checked, false)
    }

    /// The same for a MOVE or an arithmetic statement: [MF] the sign is moved independently of the digits which are cut
    /// (HRLHLHDPF60RS005).
    pub fn put_result(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> bool {
        let is_below_zero = zero_keeps_its_sign() && is_below_zero(&number);
        self.put_signed(bytes, number, rounded, checked, is_below_zero)
    }

    /// The same; `minus`: it has the sign of a negative number, also if it is stored as zero.
    pub(crate) fn put_signed(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool, minus: bool) -> bool {
        let value = number.digits(self.scale, rounded);
        let bits = 8 * bytes.len() as u32;
        if let Repr::Wrapped { .. } = self.repr {
            if checked && value.abs() >= BigInt::from(power(self.digits)) {
                return false;
            }
            let value = value % (BigInt::from(1) << bits);
            self.write(bytes, lowest_bits(value), false);
            return true;
        }
        let value = if self.signed { value } else { value.abs() };
        let value = if self.holds_bytes() {
            let range = BigInt::from(1) << bits;
            let (low, high) = if self.signed {
                let half = &range / 2u8;
                (-half.clone(), half)
            } else {
                (BigInt::ZERO, range.clone())
            };
            if value >= low && value < high {
                value
            } else if checked {
                return false;
            } else {
                value % range
            }
        } else {
            let range = BigInt::from(power(self.digits));
            if value.abs() < range {
                value
            } else if checked {
                return false;
            } else {
                value % range
            }
        };
        self.write(bytes, lowest_bits(value), minus && self.signed);
        true
    }

    /// Whether [`Number::put`] without checking would keep less than the whole value in `size`
    /// bytes, as after a size error: it cuts the high-order digits, or the bytes of one which
    /// holds its bytes. [MF] COMP-5 and COMP-X (`Repr::Wrapped`) have a size error by the digits
    /// of the picture, but then keep the whole value if it fits their bytes (gor1gbCfj_mv7KpGDb7mTQ
    /// of Visual COBOL 11.0, HRLHLHCLANU943): with a sign from -2 ** (bits - 1) to below
    /// 2 ** (bits - 1), without one from 0 to below 2 ** bits; the complement of two which `put`
    /// stores otherwise is not the whole value.
    pub fn cuts(&self, size: usize, number: impl Arithmetic, rounded: bool) -> bool {
        let value = number.digits(self.scale, rounded);
        let bits = 8 * size as u32;
        let range = BigInt::from(1) << bits;
        let within = |value: &BigInt, signed: bool| {
            let (low, high) = if signed {
                let half = &range / 2u8;
                (-half.clone(), half)
            } else {
                (BigInt::ZERO, range.clone())
            };
            *value >= low && *value < high
        };
        if let Repr::Wrapped { .. } = self.repr {
            return value.abs() >= BigInt::from(power(self.digits)) && !within(&value, self.signed);
        }
        let value = if self.signed { value } else { value.abs() };
        if self.holds_bytes() {
            !within(&value, self.signed)
        } else {
            value.abs() >= BigInt::from(power(self.digits))
        }
    }

    /// `minus`: with the sign of a negative number, also if it is zero.
    fn write(&self, bytes: &mut [u8], value: i128, minus: bool) {
        let minus = minus || value < 0;
        if let Some(n) = self.narrow() {
            let mut all = vec![0; bytes.len() / 2];
            charset::as_ascii(|| n.write(&mut all, value, minus));
            bytes.copy_from_slice(&widen(&all));
            return;
        }
        if self.is_ebcdic() {
            let mut ascii = vec![0; bytes.len()];
            charset::as_ascii(|| self.write(&mut ascii, value, minus));
            bytes.copy_from_slice(&charset::from_ascii_view(&ascii));
            return;
        }
        let n = bytes.len();
        match self.repr {
            Repr::National(_) => unreachable!("is narrow"),
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => {
                bytes.copy_from_slice(&value.to_le_bytes()[..n]);
                if self.is_big_endian() {
                    bytes.reverse();
                }
            }
            Repr::Packed => {
                let sign = self.signs.packed(self.signed, minus);
                let mut rest = value.unsigned_abs();
                let mut next = || {
                    let d = (rest % 10) as u8;
                    rest /= 10;
                    d
                };
                for (i, b) in bytes.iter_mut().rev().enumerate() {
                    let low = if i == 0 { sign } else { next() };
                    *b = next() << 4 | low;
                }
            }
            Repr::UnsignedPacked => {
                let mut rest = value.unsigned_abs();
                for b in bytes.iter_mut().rev() {
                    let low = (rest % 10) as u8;
                    let high = (rest / 10 % 10) as u8;
                    rest /= 100;
                    *b = high << 4 | low;
                }
            }
            Repr::Decimal => {
                let digits = match bytes.split_last_mut() {
                    Some((last, digits)) if self.signed => {
                        *last = self.signs.decimal(minus).expect("signs which decimal numbers have");
                        digits
                    }
                    _ => bytes,
                };
                let mut rest = value.unsigned_abs();
                for b in digits.iter_mut().rev() {
                    *b = (rest % 10) as u8;
                    rest /= 10;
                }
            }
            Repr::Zoned(place) => {
                let separate = self.signed && matches!(place, SignPlace::Leading | SignPlace::Trailing);
                let sign = if minus { b'-' } else { b'+' };
                let digits = match place {
                    SignPlace::Leading if separate => {
                        bytes[0] = sign;
                        &mut bytes[1..]
                    }
                    SignPlace::Trailing if separate => {
                        bytes[n - 1] = sign;
                        &mut bytes[..n - 1]
                    }
                    _ => bytes,
                };
                let mut rest = value.unsigned_abs();
                for b in digits.iter_mut().rev() {
                    *b = b'0' + (rest % 10) as u8;
                    rest /= 10;
                }
                // Positive numbers have a sign in the digit too with the signs of IBM.
                if (minus || self.signed && self.signs.in_positive_digits()) && !separate && !digits.is_empty() {
                    let at = if place == SignPlace::First { 0 } else { digits.len() - 1 };
                    digits[at] = self.with_sign(digits[at], minus);
                }
            }
        }
    }
}

/// [GC] Rule 2 of [a single integer](Number::add_in_bits) for a COMP-1 or COMP-2 item: the sum with the amount, a signed
/// number of 32 bits, stored as before. `None` where the rule does not apply.
pub(crate) fn add_in_bits_floating(
    f: crate::Floating,
    bytes: &mut [u8],
    number: &impl Arithmetic,
    rounded: bool,
    checked: bool,
    unchecked: crate::statements::Unchecked,
) -> Result<Option<bool>, Fault> {
    if unused_half_rule() != UnusedHalf::LeftOut || !unchecked.adds_small() || rounded || checked || unchecked.reports() {
        return Ok(None);
    }
    let present = f.get(bytes)?;
    let difference = number.exact().sum(&present.clone().opposite(), Form { integer: 0, decimals: 0 })?;
    let modulus = BigInt::from(1u8) << 32u32;
    let mut low = difference.digits(0, false) % &modulus;
    if low.is_negative() { low += &modulus; }
    let low = low.to_i128().expect("32 bits");
    let amount = if low >= 1 << 31 { low - (1 << 32) } else { low };
    let new = present.sum(&Exact::new(BigInt::from(amount), 0), Form { integer: 38, decimals: 0 })?;
    let mut stored = bytes.to_vec();
    let fits = crate::statements::put_number(&crate::Kind::Floating(f), &mut stored, new, false, false)?;
    bytes.copy_from_slice(&stored);
    Ok(Some(fits))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(n: Number, size: usize, text: &str) -> Vec<u8> {
        let mut bytes = vec![0; size];
        n.put(&mut bytes, Decimal::parse(text).unwrap(), false, false);
        bytes
    }

    const ALL: [Repr; 6] = [
        Repr::Zoned(SignPlace::First),
        Repr::Zoned(SignPlace::Last),
        Repr::Zoned(SignPlace::Leading),
        Repr::Zoned(SignPlace::Trailing),
        Repr::Packed,
        Repr::Binary,
    ];

    /// COMP-6 of RM/COBOL: two digits in each byte, and with an odd number of them a half byte at
    /// the left which holds none, and does not count for the size error (p. 144 of its Language
    /// Reference Manual). The item is NUMERIC if each half byte is a digit (p. 219).
    #[test]
    fn unsigned_packed() {
        let n = |digits, scale| Number { repr: Repr::UnsignedPacked, digits, scale, signed: false, signs: Signs::Ebcdic };
        assert_eq!(stored(n(4, 0), 2, "1234"), [0x12, 0x34]);
        assert_eq!(stored(n(3, 1), 2, "12.34"), [0x01, 0x23]);
        // A negative number is stored without its sign.
        assert_eq!(stored(n(3, 0), 2, "-7"), [0x00, 0x07]);
        // 1234 does not fit 3 digits: a size error, though the half byte at the left is free.
        let mut bytes = [0x09, 0x99];
        assert!(!n(3, 0).put(&mut bytes, Decimal::parse("1234").unwrap(), false, true));
        assert_eq!(bytes, [0x09, 0x99]);
        assert_eq!(stored(n(3, 0), 2, "1234"), [0x02, 0x34]);
        assert_eq!(n(3, 0).get(&[0x01, 0x23]).unwrap().value, 123);
        // The half byte at the left is no digit of the value, but has to be a digit.
        assert_eq!(n(3, 0).get(&[0x51, 0x23]).unwrap().value, 123);
        assert!(n(3, 0).is_valid(&[0x51, 0x23]));
        assert!(!n(3, 0).is_valid(&[0xF1, 0x23]));
        assert!(!n(4, 0).is_valid(&[0x12, 0x3C]));
        assert!(n(4, 0).get(&[0x12, 0x3C]).is_err());
    }

    #[test]
    fn bytes() {
        let n = |repr| Number { repr, digits: 3, scale: 1, signed: true, signs: Signs::Ascii };
        let expected: [&[u8]; 6] = [b"q23", b"12s", b"-123", b"123-", &[0x12, 0x3D], &[0xFF, 0x85]];
        for (repr, bytes) in ALL.into_iter().zip(expected) {
            assert_eq!(stored(n(repr), bytes.len(), "-12.34"), bytes, "{repr:?}");
            assert_eq!(n(repr).get(bytes).unwrap().value, -123, "{repr:?}");
            assert!(n(repr).is_valid(bytes));
        }
        assert_eq!(stored(n(Repr::Native { is_little: true }), 2, "-12.34"), [0x85, 0xFF]);
        assert_eq!(stored(n(Repr::Native { is_little: false }), 2, "-12.34"), [0xFF, 0x85]);
        // Indexes and RETURN-CODE as GnuCOBOL has them follow the order of the machine too.
        for (is_little, bytes) in [(true, [0x85, 0xFF]), (false, [0xFF, 0x85])] {
            let repr = Repr::Integer { is_little };
            assert_eq!(stored(n(repr), 2, "-12.34"), bytes, "{repr:?}");
            assert_eq!(n(repr).get(&bytes).unwrap().value, -123, "{repr:?}");
        }
    }

    /// BINARY (16) and COMP-5 (16) (HRLHLHPDF40Q): COMP-5 holds "the largest binary number for which the allocated storage
    /// has space" (HRLHLHCLANU943), and a binary item without a sign is "always interpreted as a positive number" (RM/COBOL
    /// User's Guide 12, p. 466). One with the highest bit set is stored, but not read as a negative number.
    #[test]
    fn sixteen_bytes_without_a_sign_hrlhlhpdf40q() {
        let n = |repr, signed| Number { repr, digits: 4, scale: 0, signed, signs: Signs::Ascii };
        let mut largest = [0xFF; 16];
        largest[0] = 0x7F;
        let mut top = [0; 16];
        top[0] = 0x80;
        for repr in [Repr::Binary, Repr::WholeBinary, Repr::Native { is_little: false }, Repr::Wrapped { is_little: false }] {
            assert_eq!(n(repr, false).get(&largest).unwrap().value, i128::MAX, "{repr:?}");
            for bytes in [top, [0xFF; 16]] {
                assert_eq!(n(repr, false).get(&bytes).unwrap_err(), Fault::HighestBit, "{repr:?}");
            }
            assert_eq!(n(repr, true).get(&[0xFF; 16]).unwrap().value, -1, "{repr:?}");
            assert_eq!(n(repr, true).get(&top).unwrap().value, i128::MIN, "{repr:?}");
            assert_eq!(n(repr, false).get(&[0xFF; 15]).unwrap().value, (1 << 120) - 1, "{repr:?}");
        }
        let two = |power: u32, more: i32| crate::Exact::new((BigInt::from(1) << power) + more, 0);
        let put = |repr, signed, number: crate::Exact| {
            let mut bytes = [0; 16];
            n(repr, signed).put(&mut bytes, number, false, false);
            bytes
        };
        let mut two_more = top;
        two_more[15] = 2;
        for repr in [Repr::WholeBinary, Repr::Wrapped { is_little: false }] {
            assert_eq!(put(repr, false, two(127, 2)), two_more, "{repr:?}");
            assert_eq!(put(repr, false, two(128, 2))[..15], [0; 15], "{repr:?}");
            // Beyond the bytes of one with a sign: the last bits.
            assert_eq!(put(repr, true, two(127, 2)), two_more, "{repr:?}");
        }
        assert_eq!(put(Repr::Wrapped { is_little: false }, false, Decimal::new(-1, 0).into()), [0xFF; 16]);
        two_more.reverse();
        assert_eq!(put(Repr::Wrapped { is_little: true }, false, two(127, 2)), two_more);
        assert_eq!(n(Repr::Wrapped { is_little: true }, false).get(&two_more).unwrap_err(), Fault::HighestBit);
    }

    /// The digits of X(1) to X(16) of COMP-5 and COMP-X: those which DISPLAY counts (HRLHLHPDF40Q of 2.1 and of 4.0 on), and
    /// those which are stored, at most 38. What such a number and one of 19 to 38 digits can have in an intermediate result.
    #[test]
    fn digits_of_characters_hrlhlhpdf40q() {
        let x = |size: usize| Number { repr: Repr::Wrapped { is_little: false }, digits: Number::digits_held(size), scale: 0, signed: false, signs: Signs::Ascii };
        let shown: Vec<u32> = (1..=16).map(|n| x(n).digits_shown(n)).collect();
        assert_eq!(shown, [2, 4, 7, 9, 12, 14, 16, 18, 21, 24, 26, 28, 31, 33, 36, 38]);
        assert_eq!((Number::digits_of_alphanumeric(0), Number::digits_of_alphanumeric(17)), (None, None));
        assert_eq!([1, 8, 9, 15, 16].map(|n| x(n).digits), [3, 20, 22, 37, 38]);
        assert_eq!([8, 9, 16].map(|n| x(n).form().integer), [20, 38, 38]);
        // The digits of a PICTURE stay those of the PICTURE.
        for (digits, size) in [(19, 8), (21, 9), (38, 16)] {
            let n = Number { digits, ..x(1) };
            assert_eq!(n.digits_shown(size), digits);
        }
        for repr in [Repr::WholeBinary, Repr::Native { is_little: true }, Repr::Wrapped { is_little: true }] {
            assert_eq!(Number { repr, digits: 21, signed: true, ..x(1) }.form().integer, 38, "{repr:?}");
        }
        assert_eq!(Number { repr: Repr::Binary, digits: 21, ..x(1) }.form().integer, 21);
        // No value of 38 digits or fewer is a size error, one of 39 is.
        let mut bytes = [0; 16];
        let most = Decimal::parse(&"9".repeat(38)).unwrap();
        assert!(x(16).put(&mut bytes, most, false, true) && x(16).get(&bytes).unwrap().compare(most).is_eq());
        assert!(!x(16).put(&mut bytes, Decimal::new(10i128.pow(38), 0), false, true));
    }

    #[test]
    fn digits_lost() {
        let mut n = Number { repr: Repr::Binary, digits: 3, scale: 0, signed: false, signs: Signs::Ascii };
        assert_eq!(stored(n, 2, "-1234"), [0, 234]);
        assert!(!n.put(&mut [0; 2], Decimal::new(1000, 0), false, true));
        n.repr = Repr::Native { is_little: true };
        assert_eq!(stored(n, 2, "65537"), [1, 0]);
        n.repr = Repr::WholeBinary;
        assert_eq!(stored(n, 2, "65537"), [0, 1]);
        n.repr = Repr::Native { is_little: true };
        n.signed = true;
        assert_eq!(stored(n, 2, "32768"), [0, 0x80]);
        assert!(n.put(&mut [0; 2], Decimal::new(-32768, 0), false, true));
        assert!(!n.put(&mut [0; 2], Decimal::new(32768, 0), false, true));
    }

    #[test]
    fn not_numeric() {
        let z = Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: false, signs: Signs::Ascii };
        // Only digits are read.
        for bytes in [b"  5", b"1:5", b"1A5", b"\0\x005"] {
            assert_eq!(z.get(bytes).unwrap_err(), Fault::NotNumeric);
            assert!(!z.is_valid(bytes));
        }
        let s = Number { signed: true, ..z };
        assert_eq!(s.get(b"12:").unwrap_err(), Fault::NotNumeric);
        assert_eq!(s.get(b"12p").unwrap().value, -120);
        let t = Number { repr: Repr::Zoned(SignPlace::Leading), ..s };
        assert_eq!(t.get(b"*12").unwrap_err(), Fault::NotNumeric);
        assert_eq!(Number { repr: Repr::Zoned(SignPlace::Trailing), ..s }.get(b"12 ").unwrap_err(), Fault::NotNumeric);
        // As GnuCOBOL does, measured with cobc 3.2.
        set_invalid_zoned(InvalidZoned::LowFourBits);
        let read = |n: Number, bytes: &[u8]| n.get(bytes).unwrap().value;
        assert_eq!([b"AB1", b" 1 ", b"1?2", b"1:2", b"12\0", b"-12"].map(|b| read(z, b)), [121, 10, 252, 202, 120, 1312]);
        assert_eq!([b"12 ", b"12:", b"12A", b"12p", b"12}", b":12", b"12y"].map(|b| read(s, b)), [120, 130, 121, -120, -133, 1012, -129]);
        assert_eq!([&b"+1:2"[..], b" 12 ", b"*012", b"-1A2"].map(|b| read(Number { digits: 3, ..t }, b)), [202, 120, 12, -112]);
        set_invalid_zoned(InvalidZoned::Error);
        let p = Number { repr: Repr::Packed, ..z };
        assert_eq!(p.get(&[0, 0]).unwrap_err(), Fault::NotNumeric);
        assert_eq!(p.get(b"  ").unwrap_err(), Fault::NotNumeric);
    }

    #[test]
    fn signs_of_ibm() {
        let last = Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs: Signs::Ebcdic };
        let first = Number { repr: Repr::Zoned(SignPlace::First), ..last };
        // The table of HRLHLHCLANU933.
        for (text, bytes) in [("120", b"12{"), ("-120", b"12}"), ("5", b"00E"), ("-9", b"00R"), ("-1", b"00J")] {
            assert_eq!(stored(last, 3, text), bytes, "{text}");
            assert_eq!(last.get(bytes).unwrap().value.to_string(), text);
            assert!(last.is_valid(bytes));
        }
        assert_eq!(stored(first, 3, "-120"), b"J20");
        assert_eq!(stored(first, 3, "220"), b"B20");
        assert_eq!(first.get(b"J20").unwrap().value, -120);
        // Those of Micro Focus are read as well, but a digit without a sign is not valid.
        assert_eq!(last.get(b"12p").unwrap().value, -120);
        assert_eq!(last.get(b"125").unwrap().value, 125);
        assert!(!last.is_valid(b"125") && !last.is_valid(b"12p"));
        assert_eq!(last.characters(b"12}").unwrap(), b"120");
        let mut bytes = *b"12}";
        last.put_characters(&mut bytes, b"347").unwrap();
        assert_eq!(&bytes, b"34P");
        let separate = Number { repr: Repr::Zoned(SignPlace::Trailing), ..last };
        assert_eq!(stored(separate, 4, "-12"), b"012-");
        let unsigned = Number { signed: false, ..last };
        assert_eq!(stored(unsigned, 3, "-12"), b"012");
    }

    /// The other conventions of SIGN of Micro Focus, by the table of the Reference Manual of
    /// ACUCOBOL-GT 8.1.3 (5-69, 5-70) for the zoned ones and HRCDRHCDIR61 for the packed ones.
    #[test]
    fn other_signs() {
        let zoned = |signs| Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs };
        let packed = |signs, signed| Number { repr: Repr::Packed, digits: 3, scale: 0, signed, signs };
        for (signs, positive, negative) in [
            (Signs::Acu, b"125", b"12N"),
            (Signs::Mbp, b"125", b"12E"),
            (Signs::Realia, b"125", b"12%"),
            (Signs::Ncr, b"12E", b"12N"),
            (Signs::Vax, b"12E", b"12N"),
        ] {
            let n = zoned(signs);
            assert_eq!(stored(n, 3, "125"), positive, "{signs:?}");
            assert_eq!(stored(n, 3, "-125"), negative, "{signs:?}");
            assert_eq!(n.get(negative).unwrap().value, -125, "{signs:?}");
            assert_eq!(n.get(positive).unwrap().value, 125, "{signs:?}");
            assert!(n.is_valid(positive) && n.is_valid(negative), "{signs:?}");
        }
        assert_eq!(stored(zoned(Signs::Realia), 3, "-120"), b"12 ");
        assert_eq!(stored(zoned(Signs::Mbp), 3, "-120"), b"12@");
        assert_eq!(stored(zoned(Signs::Acu), 3, "-120"), b"12}");
        // Those of Micro Focus are read as well, but not with MBP.
        assert_eq!(zoned(Signs::Acu).get(b"12u").unwrap().value, -125);
        assert_eq!(zoned(Signs::Realia).get(b"12u").unwrap().value, -125);
        assert_eq!(zoned(Signs::Mbp).get(b"12u").unwrap_err(), Fault::NotNumeric);
        // With MBP, `E` is negative; with EBCDIC it is positive.
        assert_eq!(zoned(Signs::Ebcdic).get(b"12E").unwrap().value, 125);
        for (signs, plus, minus, none) in
            [(Signs::Ascii, 0x0C, 0x0D, 0x0F), (Signs::Acu, 0x0F, 0x0D, 0x0F), (Signs::Ncr, 0x0B, 0x0D, 0x0F), (Signs::Vax, 0x0C, 0x0D, 0x0C)]
        {
            assert_eq!(stored(packed(signs, true), 2, "12"), [0x01, 0x20 | plus], "{signs:?}");
            assert_eq!(stored(packed(signs, true), 2, "-12"), [0x01, 0x20 | minus], "{signs:?}");
            assert_eq!(stored(packed(signs, false), 2, "12"), [0x01, 0x20 | none], "{signs:?}");
            assert!(packed(signs, false).is_valid(&[0x01, 0x20 | none]), "{signs:?}");
        }
        // B is positive with NCR, negative otherwise.
        assert_eq!(packed(Signs::Ncr, true).get(&[0x01, 0x2B]).unwrap().value, 12);
        assert_eq!(packed(Signs::Ascii, true).get(&[0x01, 0x2B]).unwrap().value, -12);
        assert!(packed(Signs::Ncr, true).is_valid(&[0x01, 0x2B]) && !packed(Signs::Ascii, true).is_valid(&[0x01, 0x2B]));
    }

    /// The examples of 5-71 of the Reference Manual of ACUCOBOL-GT 8.1.3, and the signs of 5-70.
    #[test]
    fn decimal_numbers() {
        let decimal = |signs, signed, digits, scale| Number { repr: Repr::Decimal, digits, scale, signed, signs };
        assert_eq!(stored(decimal(Signs::Acu, false, 3, 0), 3, "123"), [1, 2, 3]);
        assert_eq!(stored(decimal(Signs::Acu, true, 3, 0), 4, "-123"), [1, 2, 3, 0x0D]);
        assert_eq!(stored(decimal(Signs::Acu, false, 6, 1), 6, "12345.6"), [1, 2, 3, 4, 5, 6]);
        assert_eq!(stored(decimal(Signs::Acu, true, 6, 1), 7, "-12345.6"), [1, 2, 3, 4, 5, 6, 0x0D]);
        for (signs, plus) in [(Signs::Acu, 0x0B), (Signs::Ascii, 0x0C), (Signs::Ebcdic, 0x0C), (Signs::Mbp, 0x0C), (Signs::Ncr, 0x0C), (Signs::Realia, 0x0C)] {
            let n = decimal(signs, true, 2, 0);
            assert_eq!(stored(n, 3, "12"), [1, 2, plus], "{signs:?}");
            assert_eq!(n.get(&[1, 2, plus]).unwrap().value, 12, "{signs:?}");
            assert_eq!(n.get(&[1, 2, 0x0D]).unwrap().value, -12, "{signs:?}");
            assert!(n.is_valid(&[1, 2, plus]) && n.is_valid(&[1, 2, 0x0D]) && !n.is_valid(&[1, 2, 0x0E]), "{signs:?}");
        }
        assert!(decimal(Signs::Acu, false, 2, 0).get(b"12").is_err());
        assert!(!decimal(Signs::Acu, false, 2, 0).is_valid(b"12"));
    }

    /// [MF] COMP"UNPACKED": the bytes of COMP of RM/COBOL 12, whose -731.24 in S9(3)V99 is 07 03 01 02 04 0D (User's
    /// Guide 12, pp. 461-462; zms1742952256573, ldo1742952238637). Other bytes are not read (UDI016).
    #[test]
    fn unpacked_numbers_zms1742952256573() {
        let n = |signed, digits, scale| Number { repr: Repr::Decimal, digits, scale, signed, signs: Signs::Unpacked };
        assert_eq!(stored(n(true, 5, 2), 6, "-731.24"), [7, 3, 1, 2, 4, 0x0D]);
        assert_eq!(stored(n(true, 7, 4), 8, "123.4567"), [1, 2, 3, 4, 5, 6, 7, 0x0C]);
        assert_eq!(stored(n(false, 3, 0), 3, "12"), [0, 1, 2]);
        assert_eq!(n(true, 2, 0).get(&[1, 2, 0x0D]).unwrap().value, -12);
        assert_eq!(n(true, 2, 0).get(&[1, 2, 0x0C]).unwrap().value, 12);
        assert_eq!(n(false, 2, 0).get(&[1, 2]).unwrap().value, 12);
        for (number, bytes, byte) in [(n(true, 2, 0), &[1, 2, 0x0E][..], 0x0E), (n(true, 2, 0), &[1, 2, 0x0B], 0x0B), (n(false, 2, 0), &[1, 0x0A], 0x0A)] {
            assert_eq!(number.get(bytes).unwrap_err(), Fault::Unpacked(byte), "{bytes:?}");
            assert!(!number.is_valid(bytes), "{bytes:?}");
        }
        // Those of COMP-2 with COMP2"DECIMAL" stay as they were.
        assert_eq!(Number { signs: Signs::Ascii, ..n(true, 2, 0) }.get(&[1, 2, 0x0E]).unwrap().value, 12);
    }

    /// What `cuts` tells for the size errors of e_tGrNvvqQi1SuyfwFUsHw (Visual COBOL 11.0, the truncation table:
    /// PIC 99 COMP, 13 + 150 and 13 + 250) and of COMP-5 and COMP-X (gor1gbCfj_mv7KpGDb7mTQ): the digits of the
    /// picture for those which hold them, the bytes for the others, and for COMP-X and COMP-5 of Micro Focus a size
    /// error by the picture whose value fits the bytes is kept whole.
    #[test]
    fn what_puts_cut_e_tgrnvvqqi1suyfwfushw() {
        let n = |repr, signed| Number { repr, digits: 2, scale: 0, signed, signs: Signs::Ascii };
        let cuts = |n: Number, size: usize, text: &str| n.cuts(size, Decimal::parse(text).unwrap(), false);
        for repr in [Repr::Zoned(SignPlace::Last), Repr::Packed, Repr::Binary] {
            assert!(!cuts(n(repr, false), 2, "99") && cuts(n(repr, false), 2, "163") && cuts(n(repr, false), 2, "263"), "{repr:?}");
            // The sign is not stored in an item without one: that is no size error.
            assert!(!cuts(n(repr, false), 2, "-5"), "{repr:?}");
        }
        for repr in [Repr::WholeBinary, Repr::Wrapped { is_little: false }] {
            assert!(!cuts(n(repr, false), 1, "163") && cuts(n(repr, false), 1, "263"), "{repr:?}");
            assert!(!cuts(n(repr, true), 1, "-99") && cuts(n(repr, true), 1, "163"), "{repr:?}");
        }
        // A negative number in COMP-X without a sign is kept as the complement of two when it fits the picture,
        // but is no longer the value beyond it.
        let x = n(Repr::Wrapped { is_little: false }, false);
        assert!(!cuts(x, 1, "-5") && cuts(x, 1, "-150"));
        assert_eq!(stored(x, 1, "163"), [163]);
    }

    /// [MF] 39 half bytes of a COMP-3 item of 38 digits, of which one is of no digit, are no number where they are more than
    /// an `i128` has: they are not cut without a word (HRLHLHPDF40G).
    #[test]
    fn packed_38_digits_hrlhlhpdf40g() {
        let n = Number { repr: Repr::Packed, digits: 38, scale: 0, signed: false, signs: Signs::Ascii };
        set_unused_half(UnusedHalf::MicroFocus);
        let mut bytes = [0x99; 20];
        bytes[19] = 0x9F;
        assert!(matches!(n.get(&bytes), Err(Fault::NotNumeric)));
        // 10 ** 38, for which an `i128` has room, and a number of 38 digits has not.
        let mut least = [0; 20];
        (least[0], least[19]) = (0x10, 0x0F);
        assert!(matches!(n.get(&least), Err(Fault::NotNumeric)));
        // [GC] The last 38 digits (cobc 3.2, measured).
        set_unused_half(UnusedHalf::LeftOut);
        assert_eq!((n.get(&least).unwrap().value, n.get(&bytes).unwrap().value), (0, 10i128.pow(38) - 1));
        bytes[0] = 0x09;
        assert_eq!(n.get(&bytes).unwrap().value, 10i128.pow(38) - 1);
    }
    /// [MF] MOVE and arithmetic keep the sign of a number which is cut to zero, whatever is cut (HRLHLHDPF60RS005): in items
    /// with digits, not in binary ones or without a sign, not for other dialects, and not for what else stores a number.
    #[test]
    fn the_sign_of_zero_hrlhlhdpf60rs005() {
        let of = |repr, signed| Number { repr, digits: 1, scale: 0, signed, signs: Signs::Ascii };
        let kept = |n: Number, size: usize, text: &str, rounded: bool| {
            let mut bytes = vec![0; size];
            assert!(n.put_result(&mut bytes, Decimal::parse(text).unwrap(), rounded, false));
            assert_eq!(n.get(&bytes).unwrap().value, 0, "{n:?}");
            (n.is_negative_zero(&bytes), bytes)
        };
        crate::set_signs_of_zero(vec![SignOfZero::Kept]);
        for (repr, size) in [(Repr::Zoned(SignPlace::Last), 1), (Repr::Zoned(SignPlace::First), 1), (Repr::Packed, 1), (Repr::Zoned(SignPlace::Leading), 2)] {
            for (text, rounded) in [("-0.04", false), ("-0.04", true), ("-10", false)] {
                assert!(kept(of(repr, true), size, text, rounded).0, "{repr:?} {text}");
                assert!(!kept(of(repr, false), size, text, rounded).0, "{repr:?} {text}");
            }
            assert!(!kept(of(repr, true), size, "0.04", false).0 && !kept(of(repr, true), size, "0", false).0, "{repr:?}");
            let mut bytes = vec![0; size];
            of(repr, true).put(&mut bytes, Decimal::parse("-0.04").unwrap(), false, false);
            assert!(!of(repr, true).is_negative_zero(&bytes), "{repr:?}");
        }
        assert_eq!(kept(of(Repr::Packed, true), 1, "-0.04", false).1, [0x0D]);
        assert_eq!(kept(of(Repr::Zoned(SignPlace::Last), true), 1, "-0.04", false).1, [0x70]);
        assert!(!kept(of(Repr::Binary, true), 2, "-0.04", false).0);
        // [HI] The same of a MOVE (3021-3-602-50, pp. 837 and 838).
        crate::set_signs_of_zero(vec![SignOfZero::KeptByMove]);
        assert_eq!(kept(of(Repr::Packed, true), 1, "-0.04", false), (true, vec![0x0D]));
        crate::set_signs_of_zero(Vec::new());
        assert_eq!(kept(of(Repr::Packed, true), 1, "-0.04", false), (false, vec![0x0C]));
        // What a translation asks, in which no program runs: the bytes alone.
        let cases: [(Repr, bool, &[u8], bool); 8] = [
            (Repr::Packed, true, b"\x0D", true),
            (Repr::Packed, true, b"\x0C", false),
            (Repr::Packed, true, b"\x1D", false),
            (Repr::Packed, false, b"\x0D", false),
            (Repr::Zoned(SignPlace::Last), true, b"p", true),
            (Repr::Zoned(SignPlace::Last), true, b"q", false),
            (Repr::Zoned(SignPlace::Last), true, b"*", false),
            (Repr::Zoned(SignPlace::Leading), true, b"-0", true),
        ];
        for (repr, signed, bytes, has_minus) in cases {
            let n = of(repr, signed);
            assert!(n.is_zero_with_minus(bytes) == has_minus && !n.is_negative_zero(bytes), "{n:?} {bytes:?}");
        }
    }

    /// The unused half byte of COMP-3 where it is not zero: the point UAR020 for Micro Focus (HRLHLHCLANU942, HRLHLHDPF60RU033) and
    /// UAR027 for IBM, RM/COBOL and ISO 1985, refused by default; GnuCOBOL leaves it out (cobc 3.2, measured). An odd number of
    /// digits has none. COMP-6 has one with an odd number.
    #[test]
    fn the_unused_half_byte_hrlhlhclanu942_hrlhlhdpf60ru033() {
        let n = |repr, digits| Number { repr, digits, scale: 0, signed: false, signs: Signs::Ascii };
        let (four, three) = (n(Repr::Packed, 4), n(Repr::UnsignedPacked, 3));
        for rule in [UnusedHalf::MicroFocus, UnusedHalf::NotTold, UnusedHalf::Numeric] {
            set_unused_half(rule);
            assert!(matches!(four.get(&[0x12, 0x34, 0x5F]), Err(Fault::UnusedHalf { half: 1, is_comp_6: false })), "{rule:?}");
            assert!(matches!(three.get(&[0x12, 0x34]), Err(Fault::UnusedHalf { half: 1, is_comp_6: true })), "{rule:?}");
            let is_told = rule == UnusedHalf::Numeric;
            assert_eq!((four.refuses_unused_half(&[0x12, 0x34, 0x5F]).is_ok(), three.refuses_unused_half(&[0x12, 0x34]).is_ok()), (is_told, is_told), "{rule:?}");
            assert!(four.refuses_unused_half(&[0x02, 0x34, 0x5F]).is_ok(), "{rule:?}");
            // A to F is no digit there either, and no point.
            assert!(matches!(four.get(&[0xA2, 0x34, 0x5F]), Err(Fault::NotNumeric)) && matches!(three.get(&[0xA2, 0x34]), Err(Fault::NotNumeric)), "{rule:?}");
            assert!(four.is_valid(&[0x12, 0x34, 0x5F]) && !four.is_valid(&[0xA2, 0x34, 0x5F]), "{rule:?}");
        }
        set_unused_half(UnusedHalf::LeftOut);
        for (number, bytes) in [(four, vec![0x02, 0x34, 0x5F]), (four, vec![0x12, 0x34, 0x5F]), (four, vec![0xA2, 0x34, 0x5F])] {
            assert_eq!(number.get(&bytes).unwrap().value, 2345, "{bytes:?}");
        }
        assert_eq!((three.get(&[0x12, 0x34]).unwrap().value, three.get(&[0xA2, 0x34]).unwrap().value), (234, 234));
        assert_eq!(n(Repr::Packed, 5).get(&[0x12, 0x34, 0x5F]).unwrap().value, 12345);
        assert!(four.is_valid(&[0x12, 0x34, 0x5F]) && !four.is_valid(&[0xA2, 0x34, 0x5F]) && !three.is_valid(&[0xA2, 0x34]));
    }

    /// ADD and SUBTRACT of a single number to a packed item, as cobc 3.2 does it (measured, NUM-601, 602, 606, 617 to 624, 626).
    #[test]
    fn adds_with_the_unused_half_byte_of_gnucobol() {
        set_unused_half(UnusedHalf::LeftOut);
        let item = |digits, signed| Number { repr: Repr::Packed, digits, scale: 0, signed, signs: Signs::Ascii };
        // (what is stored or None, the bytes) after the amount is added to them.
        let added = |signed, bytes: [u8; 3], amount: i128, phrase, small| {
            let (n, mut bytes) = (item(4, signed), bytes);
            let sum = Decimal::new(n.get(&bytes).unwrap().value + amount, 0);
            let fits = n.add_with_half(&mut bytes, &sum, false, phrase, small);
            (fits, bytes)
        };
        for (signed, bytes, amount, after) in [
            (false, [0x12, 0x34, 0x5F], 1, [0x12, 0x34, 0x6F]),
            (false, [0x12, 0x34, 0x5F], 0, [0x12, 0x34, 0x5F]),
            (false, [0x12, 0x34, 0x5F], 9000, [0x21, 0x34, 0x5F]),
            (true, [0x12, 0x34, 0x5D], -1, [0x12, 0x34, 0x6D]),
            (true, [0x12, 0x34, 0x5D], 9000, [0x06, 0x65, 0x5C]),
            (true, [0x10, 0x00, 0x0D], 1, [0x00, 0x00, 0x1C]),
            (false, [0x12, 0x34, 0x5F], -9000, [0x06, 0x65, 0x5F]),
            (false, [0x09, 0x99, 0x9F], 1, [0x10, 0x00, 0x0F]),
            (false, [0x02, 0x34, 0x5F], 123_456, [0x25, 0x80, 0x1F]),
            (false, [0x99, 0x99, 0x9F], 1, [0x00, 0x00, 0x0F]),
            (false, [0x95, 0x00, 0x0F], 9000, [0x04, 0x00, 0x0F]),
            (false, [0xA2, 0x34, 0x5F], 1, [0xA2, 0x34, 0x6F]),
            (false, [0xA9, 0x99, 0x9F], 1, [0x10, 0x00, 0x0F]),
            // BINARY-LONG UNSIGNED of 4294967295.
            (false, [0x12, 0x34, 0x5F], 4_294_967_295, [0x02, 0x34, 0x4F]),
            (false, [0x12, 0x34, 0x5F], -4_294_967_295, [0x12, 0x34, 0x6F]),
        ] {
            assert_eq!(added(signed, bytes, amount, false, true), (Ok(Some(true)), after), "{bytes:02X?} {amount}");
        }
        // With a phrase for size errors, and an addend which is not small.
        assert_eq!(added(false, [0x12, 0x34, 0x5F], 1, true, true), (Ok(Some(false)), [0x12, 0x34, 0x5F]));
        assert_eq!(added(false, [0x02, 0x34, 0x5F], 1, true, true).0, Ok(None));
        assert_eq!(added(false, [0x12, 0x34, 0x5F], 1, false, false).0, Ok(None));
        assert!(matches!(added(false, [0xA2, 0x34, 0x5F], 1, true, true).0, Err(Fault::NotNumeric)));
    }

    /// MOVE between packed items with an unused half byte which is not zero, as cobc 3.2 does it (measured).
    #[test]
    fn moves_with_the_unused_half_byte_of_gnucobol() {
        let n = |repr, digits, scale, signed| Number { repr, digits, scale, signed, signs: Signs::Ascii };
        let packed = |digits, scale, signed| n(Repr::Packed, digits, scale, signed);
        let moved = |from: Number, bytes: &[u8], to: Number| {
            let mut target = vec![0xEE; if to.repr == Repr::Packed { to.digits / 2 + 1 } else { to.digits.div_ceil(2) } as usize];
            assert!(from.moved_with_half(bytes, &to, &mut target).unwrap());
            target
        };
        set_unused_half(UnusedHalf::LeftOut);
        let (four, bytes) = (packed(4, 0, false), [0x12, 0x34, 0x5F]);
        assert_eq!(moved(four, &bytes, four), bytes);
        assert_eq!(moved(four, &bytes, packed(5, 0, false)), bytes);
        assert_eq!(moved(four, &bytes, packed(6, 0, true)), [0x00, 0x12, 0x34, 0x5C]);
        assert_eq!(moved(four, &bytes, packed(4, 0, true)), [0x02, 0x34, 0x5C]);
        assert_eq!(moved(four, &bytes, packed(3, 0, false)), [0x34, 0x5F]);
        assert_eq!(moved(four, &bytes, packed(8, 4, false)), [0x02, 0x34, 0x50, 0x00, 0x0F]);
        assert_eq!(moved(four, &bytes, n(Repr::UnsignedPacked, 5, 0, false)), [0x01, 0x23, 0x45]);
        assert_eq!(moved(four, &bytes, n(Repr::UnsignedPacked, 4, 0, false)), [0x23, 0x45]);
        assert_eq!(moved(four, &[0xA2, 0x34, 0x5F], packed(6, 0, false)), [0x00, 0xA2, 0x34, 0x5F]);
        let three = n(Repr::UnsignedPacked, 3, 0, false);
        assert_eq!(moved(three, &[0x12, 0x34], packed(5, 0, false)), [0x01, 0x23, 0x4F]);
        assert_eq!(moved(three, &[0x12, 0x34], n(Repr::UnsignedPacked, 5, 2, false)), [0x02, 0x34, 0x00]);
        assert!(!four.moved_with_half(&[0x02, 0x34, 0x5F], &four, &mut [0; 3]).unwrap());
    }
}
