//! What statements do with numbers and items, shared by the interpreter (`cobaltite-interp`)
//! and compiled programs (`cobaltite-native`), so that both do exactly the same. Each takes
//! the bytes of the items, which the caller found, and their descriptions.

use std::ops::Range;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

use crate::end_of_run::error;
use crate::{charset, display_as, functions, move_to, Arithmetic, Decimal, Exact, Fault, Form, Kind, Source, Style};

/// The text for an item which should have a number, but has something else.
pub fn not_a_number(name: &str, bytes: &[u8]) -> String {
    let hex: String = bytes.iter().take(40).map(|b| format!("{b:02X}")).collect();
    let number = if crate::number::stops_with_163() { " (error 163, COBRT163: the characters of a numeric item do not agree with its picture)" } else { "" };
    // 3021-3-602-50, p. 358: an item without a VALUE has X'00', and the page does not tell its content.
    let untold = if crate::running::first_value_untold() && bytes.iter().all(|&b| b == 0) {
        " (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)"
    } else {
        ""
    };
    error(format!("{name} does not have a valid number in it, but X\"{hex}\"{number}{untold}"))
}

/// Why the number in an item is not read: [`not_a_number`] for bytes which are none, and what the fault itself says for
/// the others, such as [`Fault::Unpacked`] (UDI016), which is a refusal.
pub fn why_not_read(fault: Fault, name: &str, bytes: &[u8]) -> String {
    match fault {
        Fault::NotNumeric => not_a_number(name, bytes),
        other => crate::end_of_run::fault_text(&other),
    }
}

/// Puts a number into an item which is numeric, numeric-edited or in floating point. Gives
/// whether it fits. If not, and with `checked`, the item is as it was. A number which is
/// too large for floating point is an error without `checked`.
pub fn put_number(kind: &Kind, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> Result<bool, Fault> {
    Ok(match kind {
        Kind::Number(n) => n.put_result(bytes, number, rounded, checked),
        // Only arithmetic of Micro Focus rounds one (`Floating::put_nearest`).
        Kind::Floating(f) => match if rounded { f.put_nearest(bytes, &number.exact()) } else { f.put(bytes, &number.exact()) } {
            Err(fault) if !checked => return Err(fault),
            result => result.is_ok(),
        },
        Kind::ExternalFloat(_) => {
            return Err(Fault::ExternalFloat(
                "not yet: arithmetic with an external floating-point item: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float"
                    .to_string(),
            ))
        }
        Kind::Edited(e) => e.put(bytes, number, rounded, checked),
        Kind::NationalEdited(e) => e.put_national(bytes, number, rounded, checked),
        _ => unreachable!("the target is a number"),
    })
}

/// The same for a target of ADD, SUBTRACT, MULTIPLY, DIVIDE or COMPUTE: without `checked` (ON SIZE
/// ERROR) a size error after which `unchecked` leaves the value of this target undefined ends the
/// program with [`Fault::Undefined`], and nothing is stored. Otherwise as [`store_result`].
pub fn put_result(kind: &Kind, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool, unchecked: Unchecked) -> Result<bool, Fault> {
    check_result(kind, bytes.len(), &number, rounded, checked, unchecked)?;
    check_sign_of_zero(kind, bytes.len(), &number, rounded, checked, unchecked)?;
    store_result(kind, bytes, number, rounded, checked, unchecked)
}

/// Stores the result of an arithmetic statement, after [`check_result`], and gives whether it fits, as
/// [`put_number`]. Without `checked`: [RM] a binary item keeps what its bytes hold with
/// [`Unchecked::BINARY_BYTES`] (LRM pp. 19-20); with [`Unchecked::REPORTS`], for NOT ON SIZE ERROR alone,
/// whether there was a size error is still given, as ON SIZE ERROR would find it, though the target
/// gets what it gets without the phrase.
pub fn store_result(kind: &Kind, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool, unchecked: Unchecked) -> Result<bool, Fault> {
    let added = match kind {
        Kind::Number(n) => n.add_in_bits(bytes, &number, rounded, checked, unchecked)?,
        Kind::Floating(f) => crate::number::add_in_bits_floating(*f, bytes, &number, rounded, checked, unchecked)?,
        _ => None,
    };
    if let Some(fits) = added {
        return Ok(fits);
    }
    if let (Kind::Number(n), true) = (kind, unchecked.adds_single()) {
        if let Some(fits) = n.add_with_half(bytes, &number, rounded, checked || unchecked.reports(), unchecked.adds_small())? {
            return Ok(fits);
        }
    }
    if keeps_value(kind, checked, unchecked) {
        return put_number(&checked_kind(kind, unchecked), bytes, number, rounded, true);
    }
    let fits = if unchecked.reports() { put_number(&checked_kind(kind, unchecked), &mut bytes.to_vec(), number.clone(), rounded, true)? } else { true };
    let stored = stored_kind(kind, unchecked);
    Ok(put_number(&stored, bytes, number, rounded, false)? && fits)
}

/// Whether [`store_result`] and [`put_result`] leave the item as it was when they give false: with ON SIZE ERROR. Without it a
/// number which is cut off is stored.
pub fn keeps_value(kind: &Kind, checked: bool, unchecked: Unchecked) -> bool {
    checked || unchecked.stores_as_checked(kind)
}

/// The kind by which a size error is found: [MF] a NOTRUNC binary item as one which holds the digits of its picture, whose
/// bytes are the same, with [`Unchecked::BY_PICTURE`].
fn checked_kind(kind: &Kind, unchecked: Unchecked) -> std::borrow::Cow<'_, Kind> {
    match kind {
        Kind::Number(n) if n.repr == crate::Repr::WholeBinary && unchecked.is_by_picture() => {
            std::borrow::Cow::Owned(Kind::Number(crate::Number { repr: crate::Repr::Binary, ..*n }))
        }
        _ => std::borrow::Cow::Borrowed(kind),
    }
}

/// The kind as which a target without ON SIZE ERROR is stored: [RM] a binary item as one which keeps what its bytes
/// hold, with [`Unchecked::BINARY_BYTES`] (LRM pp. 19-20).
fn stored_kind(kind: &Kind, unchecked: Unchecked) -> std::borrow::Cow<'_, Kind> {
    match kind {
        Kind::Number(n) if n.repr == crate::Repr::Binary && unchecked.0 & Unchecked::BINARY_BYTES != 0 => {
            std::borrow::Cow::Owned(Kind::Number(crate::Number { repr: crate::Repr::WholeBinary, ..n.clone() }))
        }
        _ => std::borrow::Cow::Borrowed(kind),
    }
}

/// [`Fault::Undefined`] if [`put_result`] would end the program for this number and a target of
/// `size` bytes; otherwise nothing.
pub fn check_result(kind: &Kind, size: usize, number: &impl Arithmetic, rounded: bool, checked: bool, unchecked: Unchecked) -> Result<(), Fault> {
    match unchecked.undefined_for(kind) {
        Some(why) if !checked && !unchecked.stores_as_checked(kind) && loses(&stored_kind(kind, unchecked), size, number, rounded) => Err(Fault::Undefined(why)),
        _ => Ok(()),
    }
}

/// [HI] With [`Unchecked::SIGN_OF_ZERO`]: a number below zero which is stored as zero in an item that can have its sign is decided at
/// URR071 with the policy of the running program: [`Fault::SignOfZero`] where it is refused, and nothing is stored. A number which
/// ON SIZE ERROR leaves out is not stored, so there is nothing to ask.
pub fn check_sign_of_zero(kind: &Kind, size: usize, number: &impl Arithmetic, rounded: bool, checked: bool, unchecked: Unchecked) -> Result<(), Fault> {
    use cobaltite_rules::unspecified::Policy;
    let Kind::Number(n) = kind else { return Ok(()) };
    if !unchecked.asks_sign_of_zero() || kind.zero_sign() != crate::ZeroSign::Stored || !crate::number::is_below_zero(number) {
        return Ok(());
    }
    if keeps_value(kind, checked, unchecked) && n.cuts(size, number.clone(), rounded) {
        return Ok(());
    }
    let mut stored = vec![0; size];
    n.put(&mut stored, number.clone(), rounded, false);
    if !n.get(&stored)?.is_zero() {
        return Ok(());
    }
    crate::running::decide("URR071", &Policy::default()).noted().map(|_kept| ()).map_err(|_| Fault::SignOfZero)
}

/// Whether [`put_number`] without checking keeps less than the whole number: see [`Number::cuts`]
/// and, for edited items, the size error of their picture.
///
/// [`Number::cuts`]: crate::Number::cuts
fn loses(kind: &Kind, size: usize, number: &impl Arithmetic, rounded: bool) -> bool {
    match kind {
        Kind::Number(n) => n.cuts(size, number.clone(), rounded),
        Kind::Edited(e) => !e.put(&mut vec![0; size], number.clone(), rounded, true),
        Kind::NationalEdited(e) => !e.put_national(&mut vec![0; size], number.clone(), rounded, true),
        _ => false,
    }
}

/// Which targets of an arithmetic statement without ON SIZE ERROR have an undefined value after
/// a size error, as bits, by the rules run.size-error-decimal, -binary and -bytes; none where these are
/// "cut", as for GnuCOBOL and IBM, whose targets keep the digits which fit, as
/// [`put_number`] stores them. The general rule of Micro Focus is "When a size error condition occurs,
/// the value of those resultant-identifier(s) affected is undefined" (yaGIFm~isanvDJYFRzN45g of Visual
/// COBOL 11.0, HRLHLHPDF60TU902; the same back to Net Express 3.0). The pages which give a value are
/// taken where they apply, and a target is then not in these bits:
/// - HOSTARITHMETIC (HRCDRHCDIR8C) cuts the high-order digits of a DISPLAY, COMP-3 or COMP-6 target
///   when no source is in floating point, there is no `**` and no intrinsic function, and nothing has
///   more than 31 digits;
/// - plain TRUNC cuts COMP, BINARY and COMP-4 to the picture in decimal (HRCDRHCDIR73,
///   e_tGrNvvqQi1SuyfwFUsHw: PIC 99 COMP, 13 + 150 gives 63);
/// - NOTRUNC binary items, COMP-5 and COMP-X keep the whole result while it fits their bytes
///   (e_tGrNvvqQi1SuyfwFUsHw: 163; gor1gbCfj_mv7KpGDb7mTQ, HRLHLHCLANU943), see [`Number::cuts`].
///
/// [`Number::cuts`]: crate::Number::cuts
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unchecked(u16);

impl Unchecked {
    /// Every target keeps the digits which fit.
    pub const CUT: Unchecked = Unchecked(0);
    /// DISPLAY, COMP-3 and COMP-6 targets.
    pub const DECIMAL: u16 = 1;
    /// Numeric-edited and national targets, and those with a digit in each byte (COMP2"DECIMAL"), which
    /// HRCDRHCDIR8C does not name.
    pub const OTHER: u16 = 2;
    /// Binary targets which hold the digits of the picture: COMP, BINARY and COMP-4 with TRUNC"ANSI".
    pub const BINARY: u16 = 4;
    /// Targets which hold their bytes, where the result does not fit these.
    pub const BYTES: u16 = 8;
    /// HOSTARITHMETIC is set, but the statement has what its page leaves out: for the message.
    pub const HOST: u16 = 16;
    /// [RM] Binary targets keep what their bytes hold, and are undefined beyond them, with [`Unchecked::BINARY`]
    /// (RM/COBOL LRM pp. 19-20, 202).
    pub const BINARY_BYTES: u16 = 32;
    /// NOT ON SIZE ERROR without ON SIZE ERROR, where that is as without a phrase: whether there was a size error
    /// is still found, for the phrase (see [`store_result`]).
    pub const REPORTS: u16 = 64;
    /// [MF] Net Express 3.0 to 4.0: NOTRUNC binary items keep the bytes which fit despite [`Unchecked::BYTES`],
    /// which COMP-5 and COMP-X still have (e_tGrNvvqQi1SuyfwFUsHw of those versions).
    pub const WHOLE_CUT: u16 = 128;
    /// [MF] A NOTRUNC binary item has a size error by the digits of its picture, though it holds its bytes: "Regardless
    /// of the setting of any directive, an arithmetic statement gives the size error condition if the result has more
    /// decimal digits than specified in the PICTURE" (HRLHLHCLANU939; lrclan of Net Express 3.0 to 4.0). This counts with
    /// ON SIZE ERROR and NOT ON SIZE ERROR, see [`store_result`]; without them the item gets what its bytes hold.
    pub const BY_PICTURE: u16 = 256;
    /// [GC] ADD, SUBTRACT or the step of PERFORM VARYING with one fixed-point number, not a sum with an item in it: what
    /// cobc 3.2 does with the unused half byte of a packed target depends on it (measured), see [`Number::add_with_half`].
    ///
    /// [`Number::add_with_half`]: crate::Number::add_with_half
    pub const ADDS_SINGLE: u16 = 512;
    /// [GC] And that number is an integer literal up to 2147483647, or an item without decimals which has nine digits or four
    /// bytes at most.
    pub const ADDS_SMALL: u16 = 1024;
    /// [HI] The program looks at the bytes of the target, so whether zero has a minus sign is asked: see [`check_sign_of_zero`]. It is
    /// a bit of one target, and not of the statement.
    pub const SIGN_OF_ZERO: u16 = 2048;
    /// [GC] The step of PERFORM VARYING: rule 1a, the sum is made in the bits of the receiver also for a binary item which is cut.
    pub const STEPS: u16 = 4096;
    /// [GC] A small number which counts as small only for a packed receiver: an operand with P in the targets of ADD or
    /// SUBTRACT if they have both packed and other receivers (design/move-arithmetic.md).
    pub const ADDS_SMALL_PACKED: u16 = 8192;

    pub const fn new(bits: u16) -> Unchecked {
        Unchecked(bits)
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Whether every target keeps the digits which fit.
    pub const fn is_cut(self) -> bool {
        self.0 & (Unchecked::DECIMAL | Unchecked::OTHER | Unchecked::BINARY | Unchecked::BYTES) == 0
    }

    /// See [`Unchecked::ADDS_SINGLE`].
    pub const fn adds_single(self) -> bool {
        self.0 & Unchecked::ADDS_SINGLE != 0
    }

    /// See [`Unchecked::STEPS`].
    pub const fn steps(self) -> bool {
        self.0 & Unchecked::STEPS != 0
    }

    /// See [`Unchecked::SIGN_OF_ZERO`].
    pub const fn asks_sign_of_zero(self) -> bool {
        self.0 & Unchecked::SIGN_OF_ZERO != 0
    }

    /// See [`Unchecked::ADDS_SMALL`].
    pub const fn adds_small(self) -> bool {
        self.0 & (Unchecked::ADDS_SMALL | Unchecked::ADDS_SMALL_PACKED) != 0
    }

    /// Whether a size error is still found for NOT ON SIZE ERROR: see [`Unchecked::REPORTS`].
    pub const fn reports(self) -> bool {
        self.0 & Unchecked::REPORTS != 0
    }

    /// Whether the picture of a NOTRUNC binary item decides on a size error: see [`Unchecked::BY_PICTURE`].
    pub const fn is_by_picture(self) -> bool {
        self.0 & Unchecked::BY_PICTURE != 0
    }

    /// [MF] Whether a target with NOT ON SIZE ERROR alone ([`Unchecked::REPORTS`]) is stored as with ON SIZE ERROR:
    /// COMP-5 and COMP-X, of which "When either clause is present [ON SIZE ERROR or NOT ON SIZE ERROR], only
    /// arithmetic results falling within this range [of the 9s], that is, not causing a size error, are stored"
    /// (gor1gbCfj_mv7KpGDb7mTQ of Visual COBOL 11.0; lhclan s043 of Server Express 4.0 SP2). So the target keeps its
    /// value at a size error, which the 9s decide.
    pub fn stores_as_checked(self, kind: &Kind) -> bool {
        self.reports() && matches!(kind, Kind::Number(n) if matches!(n.repr, crate::Repr::Wrapped { .. }))
    }

    /// Why a size error leaves a target of this kind undefined, if it does. Floating-point targets
    /// are not here: a number too large for them ends the program in any case (see [`put_number`]).
    pub fn undefined_for(self, kind: &Kind) -> Option<Undefined> {
        use crate::Repr;
        let (bit, why) = match kind {
            Kind::Number(n) => match n.repr {
                Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked if self.0 & Unchecked::HOST != 0 => (Unchecked::DECIMAL, Undefined::HostArithmetic),
                Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked => (Unchecked::DECIMAL, Undefined::Decimal),
                Repr::National(_) | Repr::Decimal => (Unchecked::OTHER, Undefined::Other),
                Repr::Binary if self.0 & Unchecked::BINARY_BYTES != 0 => (Unchecked::BINARY, Undefined::BinaryBytes),
                Repr::Binary => (Unchecked::BINARY, Undefined::Binary),
                Repr::WholeBinary if self.0 & Unchecked::WHOLE_CUT != 0 => return None,
                Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => (Unchecked::BYTES, Undefined::Bytes),
            },
            Kind::Edited(_) | Kind::NationalEdited(_) => (Unchecked::OTHER, Undefined::Other),
            _ => return None,
        };
        (self.0 & bit != 0).then_some(why)
    }
}

/// Why the value of a target is undefined after a size error without ON SIZE ERROR, see [`Unchecked`].
/// The messages name the pages of Micro Focus, whose rules are the first to have it, and of RM/COBOL and
/// the standard of 1985 where they say the same: "If the ON SIZE ERROR phrase is not specified and a size
/// error condition exists ... the values of the affected resultant identifiers are undefined" (ANSI
/// X3.23-1985, VI-68; RM/COBOL Language Reference Manual, second edition, p. 202).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undefined {
    Decimal,
    HostArithmetic,
    Other,
    Binary,
    Bytes,
    /// [RM] A binary item, which keeps what its bytes hold (LRM pp. 19-20), beyond those.
    BinaryBytes,
}

impl Undefined {
    /// What follows "a size error without ON SIZE ERROR, " in the message.
    pub fn text(self) -> &'static str {
        match self {
            Undefined::Decimal => {
                "after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined (Micro Focus without HOSTARITHMETIC: \
                 yaGIFm~isanvDJYFRzN45g, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)"
            }
            Undefined::HostArithmetic => {
                "after which the value of the target is undefined, as HOSTARITHMETIC cuts its high-order digits only without floating \
                 point, ** and intrinsic functions, and with no more than 31 digits (Micro Focus: HRCDRHCDIR8C, yaGIFm~isanvDJYFRzN45g)"
            }
            Undefined::Other => {
                "after which the value of a numeric-edited or national target is undefined (Micro Focus: yaGIFm~isanvDJYFRzN45g; \
                 HOSTARITHMETIC does not name such targets, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)"
            }
            Undefined::Binary => {
                "after which the value of a binary target which holds the digits of its picture is undefined (Micro Focus with \
                 TRUNC\"ANSI\": HRCDRHCDIR73, e_tGrNvvqQi1SuyfwFUsHw; COBOL 85: VI-68)"
            }
            Undefined::Bytes => {
                "where the result does not fit the bytes of the target, whose value is then undefined (Micro Focus: \
                 e_tGrNvvqQi1SuyfwFUsHw, gor1gbCfj_mv7KpGDb7mTQ, yaGIFm~isanvDJYFRzN45g; COBOL 85: VI-68)"
            }
            Undefined::BinaryBytes => {
                "where the result does not fit the bytes of the binary target, which keeps what they hold, whose value is then \
                 undefined (RM/COBOL: LRM pp. 19-20, 202)"
            }
        }
    }
}

/// `base ** exponent`, and whether it was zero to the power of zero where that is 1 but a size
/// error for ON SIZE ERROR, as for GnuCOBOL (`is_exact`). `has_none`: zero to the power of zero,
/// and a negative number to the power of one which is not an integer, have no result. Without
/// it, these are 1 and the power of the positive number, as for IBM without ON SIZE ERROR: see
/// "SIZE ERROR phrases" in its Language Reference.
pub fn power<N: Arithmetic>(base: &N, exponent: &N, form: Form, is_exact: bool, has_none: bool) -> Result<(N, bool), Fault> {
    let zero = N::from(Decimal::ZERO);
    if base.order(&zero).is_eq() && exponent.order(&zero).is_eq() {
        return if has_none { Err(Fault::NoPower) } else { Ok((Decimal::new(1, 0).into(), is_exact)) };
    }
    match base.raised(exponent, form) {
        Err(Fault::NoPower) if !is_exact && !has_none => Ok((base.opposite().raised(exponent, form)?, false)),
        result => Ok((result?, false)),
    }
}

/// Whether a fault of arithmetic is a size error, which leaves the targets as they are, instead
/// of the end of the program.
pub fn is_size_error(fault: &Fault, checked: bool, ignores_division_by_zero: bool) -> bool {
    matches!(fault, Fault::DivisionByZero | Fault::TooLarge | Fault::OutOfRange | Fault::NoPower) && (checked || ignores_division_by_zero)
}

/// The fault of a computation without ON SIZE ERROR (`checked` false): a division by zero whose result is
/// undefined (`refuses_division_by_zero`, CHECKDIV of Micro Focus, Z6vC1BSsRIsd7rmAXRBZ4A) is refused when it
/// happens instead of being a size error. Other faults stay as they are.
pub fn undefined_division(fault: Fault, checked: bool, refuses_division_by_zero: bool) -> Fault {
    if fault == Fault::DivisionByZero && !checked && refuses_division_by_zero {
        Fault::UndefinedDivision
    } else {
        fault
    }
}

/// The words of an index of each call which is used before this call gave it a value (T1350). `table`: the table of a subscript
/// inside or outside it, and of SEARCH; `None` for other uses. The same text in the interpreter, compiled programs and Java.
pub fn index_not_set(index: &str, table: Option<&str>) -> String {
    match table {
        Some(table) => format!(
            "the index {index} is used for {table}, but was not SET since this call began: each call has its own for a table of \
             LOCAL-STORAGE or LINKAGE. SET {index} before {table} is used, such as SET {index} TO 1 at the start"
        ),
        None => format!(
            "the index {index} is used, but was not SET since this call began: each call has its own for a table of \
             LOCAL-STORAGE or LINKAGE. SET {index} before it is used, such as SET {index} TO 1 at the start"
        ),
    }
}

/// The occurrence which a subscript with the value `n` stands for, from 0.
pub fn occurrence(n: Option<i128>, max: u64, name: &str) -> Result<usize, String> {
    occurrence_of(n, max, name, true)
}

/// The same where the program can have no check of its subscripts. `is_asked`: see `Subscript::is_asked` of cobaltite-ir; without it
/// a number outside of the table is no run-time error, but one which is no integer is.
pub fn occurrence_of(n: Option<i128>, max: u64, name: &str, is_asked: bool) -> Result<usize, String> {
    let text = |n: &str| format!("a subscript of {name} is {n}, and has to be from 1 to {max}");
    match n {
        Some(n) if n >= 1 && n <= max as i128 => Ok(n as usize - 1),
        Some(n) if !is_asked => Err(crate::end_of_run::limit(text(&n.to_string()))),
        Some(n) => Err(error(text(&n.to_string()))),
        None => Err(error(text("not an integer"))),
    }
}

/// How far the subscripts of Micro Focus reach which are not from 1 to the number of occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// BOUND: "only the composite subscript is checked", so to where the outermost table ends (HRCDRHCDIR1H).
    Table,
    /// NOBOUND with BOUNDOPT: the same, as the program is taken to stay in the table (HRCDRHCDIR1I).
    Assumed,
    /// NOBOUND and NOBOUNDOPT: to where the record ends. What is behind that is not told.
    Record,
}

impl Reach {
    /// For the code of compiled programs.
    pub fn code(self) -> u32 {
        self as u32
    }

    pub fn of_code(code: u32) -> Reach {
        [Reach::Table, Reach::Assumed, Reach::Record][code as usize]
    }
}

/// Where in its area a place can be whose subscripts are not all from 1 to the number of occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Within {
    pub from: usize,
    pub to: usize,
    pub reach: Reach,
}

/// The number, less one, of a subscript which is not from 1 to the number of occurrences. It is cut to 31 bits, with which
/// no place is in its area, so that the address of any table can be computed.
pub fn outside(n: i128) -> i64 {
    (n - 1).clamp(-(1 << 31), 1 << 31) as i64
}

/// Checks a place at `at` in its area with the subscript `n`, the first one which is not from 1 to `max`.
pub fn reached(at: i128, size: usize, within: Within, n: i128, max: u64, name: &str) -> Result<(), String> {
    if at >= within.from as i128 && at + size as i128 <= within.to as i128 {
        return Ok(());
    }
    let text = occurrence(Some(n), max, name).expect_err("is not from 1 to the number of occurrences");
    Err(match within.reach {
        Reach::Table => text,
        // Not run-time errors: NOBOUND checks nothing, so that what is there is not read is a limit of ours.
        Reach::Assumed => format!("{text}: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too (HRCDRHCDIR1I)"),
        Reach::Record => format!("{text}: with NOBOUND it reaches what is in the same record, and what is outside of that is not known (HRCDRHCDIR1I)"),
    })
}

/// The bytes which reference modification takes of `size` bytes, with characters of `width`
/// bytes. `start` and `length` are those of the characters; without a length it is the rest.
/// The length can be 0 if `may_be_empty`, as with SSRANGE(ZLEN) of IBM; the start has to be
/// within the item anyway ("SSRANGE" in the Programming Guide of 6.4).
///
/// If it `can_leave_item`, it can end behind those bytes, as one of an item of LINKAGE of Micro Focus (HRLHLHEXAM04): whoever
/// asks then has to find out whether it ends within the storage which the item is in. Such an end is no more than 2^61, so that
/// nothing which is added to it overflows.
#[allow(clippy::too_many_arguments)]
pub fn reference_part(start: i128, length: Option<i128>, size: usize, width: usize, may_be_empty: bool, can_leave_item: bool, name: &str) -> Result<Range<usize>, String> {
    let all = (size / width) as i128;
    if let (true, Some(length)) = (can_leave_item, length.filter(|&length| start >= 1 && length >= 1)) {
        let end = (start - 1).saturating_add(length).saturating_mul(width as i128);
        if end <= 1 << 61 {
            return Ok((start as usize - 1) * width..end as usize);
        }
    }
    let length = length.unwrap_or(all - start + 1);
    let least = if may_be_empty { 0 } else { 1 };
    if start < 1 || length < least || start > all || length > all - start + 1 {
        return Err(error(format!("{name}({start}:{length}) is not within its {all} characters")));
    }
    Ok((start as usize - 1) * width..(start - 1 + length) as usize * width)
}

/// What DISPLAY shows of an item. With DECIMAL-POINT IS COMMA the point of a number is a comma.
pub fn displayed_item(style: Style, kind: &Kind, bytes: &[u8], comma_is_point: bool) -> Result<Vec<u8>, Fault> {
    let mut shown = display_as(style, kind, bytes)?;
    // The point is the only one there.
    if style == Style::Readable && matches!(kind, Kind::Number(_)) && comma_is_point {
        let (point, comma) = (charset::local(b'.'), charset::local(b','));
        shown.iter_mut().filter(|b| **b == point).for_each(|b| *b = comma);
    }
    Ok(shown)
}

/// The scale of the quotient of a DIVIDE with REMAINDER, by its target: below zero with P in its PICTURE.
pub fn quotient_scale(kind: &Kind) -> i32 {
    match kind {
        Kind::Number(n) => n.scale,
        Kind::Edited(e) | Kind::NationalEdited(e) => e.scale(),
        _ => unreachable!("the target is a number"),
    }
}

/// How the item of the quotient of a DIVIDE with REMAINDER has it: how many digits, and whether
/// with a sign. With `run.remainder = "stored-quotient"` the remainder is computed with that.
pub fn stored_quotient(kind: &Kind) -> (u32, bool) {
    match kind {
        Kind::Number(n) => (n.digits, n.signed),
        Kind::Edited(e) | Kind::NationalEdited(e) => (e.size().0 as u32, e.has_sign()),
        _ => unreachable!("the target is a number"),
    }
}

/// The digits of a quotient, as an item with `stored` has them, see [`stored_quotient`]; with
/// `None`, all of them.
fn as_stored(digits: BigInt, stored: Option<(u32, bool)>) -> BigInt {
    match stored {
        None => digits,
        Some((n, signed)) => (if signed { digits } else { digits.abs() }) % BigInt::from(10).pow(n),
    }
}

/// DIVIDE with REMAINDER where intermediate results have at most `most` digits: the quotient,
/// rounded if it is to be, and the remainder, with the quotient which is not rounded, as
/// [`remainder_after`] has it. `scale` is that of the item of the quotient, below zero with P in its PICTURE: ARITHMETIC of Micro
/// Focus tells only of the results of expressions (HRLHLPDF603S005), and for IBM the quotient is identifier-3 (Language Reference of
/// Enterprise COBOL 6.4, p. 338). Where a page does not tell it, UAR025 and UAR026 were asked before.
pub fn limited_division(a: Decimal, b: Decimal, scale: i32, rounded: bool, most: u32, stored: Option<(u32, bool)>) -> Result<(Decimal, Decimal), Fault> {
    let decimals = scale.max(0) as u32;
    let form = |decimals: u32| Form { integer: most - decimals, decimals };
    let rounding = a.divided_by(b, form(decimals + rounded as u32))?;
    // That for the remainder is not rounded.
    let exact = a.divided_by(b, form(decimals))?;
    let digits = as_stored(exact.digits(scale, false), stored) * BigInt::from(10).pow(scale.min(0).unsigned_abs());
    let exact = Decimal::new(digits.to_i128().expect("it has at most `most` digits"), decimals as i32);
    let wide = |x: i32, y: i32| form(x.max(y).clamp(0, most as i32) as u32);
    let product = exact.times(b, wide(exact.scale + b.scale, 0))?;
    Ok((rounding, a.plus(product.negated(), wide(a.scale, product.scale))?))
}

/// The whole quotient of a DIVIDE with REMAINDER where all digits count.
pub fn whole_quotient<N: Arithmetic>(a: &N, b: &N) -> Result<N, Fault> {
    a.quotient(b, Form { integer: 0, decimals: 0 })
}

/// The remainder after the quotient is stored with `scale`, which is not rounded for it. With
/// `stored`, the quotient as its item has it, see [`stored_quotient`]; otherwise all its digits.
pub fn remainder_after<N: Arithmetic>(a: &N, b: &N, quotient: &N, scale: i32, stored: Option<(u32, bool)>) -> Result<Exact, Fault> {
    let any = Form { integer: 0, decimals: 0 };
    let stored = Exact::new(as_stored(quotient.digits(scale, false), stored), scale);
    a.exact().sum(&stored.product(&b.exact(), any)?.opposite(), any)
}

/// Why a line which ACCEPT got cannot be put into an item.
pub enum NotAccepted {
    Fault(Fault),
    Text(String),
}

/// Puts a line which ACCEPT got from the input into an item, without its end. `converts`: a
/// number is read from it for an item which is not alphanumeric, see `run.accept` in
/// `cobaltite-rules`.
pub fn accept_line(kind: &Kind, target: &mut [u8], line: &[u8], converts: bool, name: &str) -> Result<(), NotAccepted> {
    let end = line.iter().rposition(|b| !matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
    let n = end.min(target.len());
    if converts && !matches!(kind, Kind::Text) {
        return put_converted(kind, target, line_for(kind, &line[..end], target.len()), name);
    }
    let line = charset::from_ascii_bytes(&line[..n]);
    target.fill(charset::local(b' '));
    target[..n].copy_from_slice(&line);
    Ok(())
}

/// What DISPLAY or STOP with a literal writes of what was shown, without the end of the line:
/// with EBCDIC it is converted to ASCII (prnals 8.11 of Server Express 2.0).
pub fn written(shown: &[u8]) -> Vec<u8> {
    charset::to_ascii_bytes(shown)
}

/// A zoned number gets only as many characters as it has.
fn line_for<'a>(kind: &Kind, line: &'a [u8], length: usize) -> &'a [u8] {
    let is_zoned = matches!(kind, Kind::Number(n) if matches!(n.repr, crate::Repr::Zoned(_)));
    if is_zoned { &line[..line.len().min(length)] } else { line }
}

/// Characters which are no number are put into a number, by UNSTRING or ACCEPT: a run-time error (163).
pub fn cannot_get(name: &str, text: &[u8]) -> String {
    error(format!("{name} cannot get {:?}, which is not a number", String::from_utf8_lossy(text)))
}

/// Puts what was typed into an item: a number if it is numeric, without cutting it off first.
pub fn put_converted(kind: &Kind, target: &mut [u8], line: &[u8], name: &str) -> Result<(), NotAccepted> {
    let is_number = matches!(kind, Kind::Number(_)) || matches!(kind, Kind::Edited(e) if e.is_numeric);
    if is_number {
        let Some(number) = functions::typed_number(line) else {
            return Err(NotAccepted::Text(cannot_get(name, line)));
        };
        move_to(kind, target, Source::Literal(number, 1)).map_err(NotAccepted::Fault)
    } else {
        let line = charset::from_ascii_bytes(line);
        move_to(kind, target, Source::Text(&line)).map_err(NotAccepted::Fault)
    }
}

/// [MF] Whether [`put_converted`] would put a number which does not fit `target`, a binary item,
/// which is refused with the directive COMP without a value (HRCDRHCDIR1Z).
pub fn converted_overflows(kind: &Kind, target: &[u8], line: &[u8]) -> bool {
    matches!(kind, Kind::Number(_)) && functions::typed_number(line).is_some_and(|n| crate::moves::comp_overflows(kind, target, n, false))
}

/// Why a program which was called cannot use one of its parameters.
pub fn missing_parameter(name: &str) -> String {
    error(format!("{name} is used, but the program was called without it"))
}

/// Why an item of a parameter cannot be used: the program was called with less. `last` is
/// where it ends in the area, which has `all` bytes.
pub fn beyond_parameter(name: &str, last: usize, all: usize) -> String {
    error(format!("{name} goes up to byte {last}, but the program was called with something of {all} bytes"))
}

/// Why a program cannot be called: it has not come back yet.
pub fn called_again(name: &str) -> String {
    error(format!("{name} is called again before it came back, but it is not RECURSIVE"))
}

/// Why a RECURSIVE program cannot be called again before it came back.
pub fn called_again_with_pointers(name: &str) -> String {
    format!("not supported: {name} is called again before it came back, and it uses pointers")
}

/// Why a CALL with a literal cannot be executed.
pub fn no_program(name: &str) -> String {
    error(format!("there is no program {}", cobaltite_rules::libraries::shown(name)))
}

/// Why a CHAIN with a literal cannot find its program.
pub fn chain_no_program(name: &str) -> String {
    error(format!("CHAIN: there is no program {name}"))
}

/// [MF] Why a CHAIN by the name of the file of a program is refused, not yet.
pub fn chain_file(name: &str, program: &str) -> String {
    format!("not supported: CHAIN of {name}, the file name of the program {program}, is not yet executed, though the name can be that of its file (HRLHLHPDF806); write the name of its PROGRAM-ID paragraph")
}

/// Why a CHAIN passes control to itself.
pub fn chain_self(name: &str) -> String {
    format!("CHAIN of {name}: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)")
}

/// Why a CHAIN passes control to a program in another one.
pub fn chain_contained(name: &str) -> String {
    format!("CHAIN of {name}: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806)")
}

/// Why a CHAIN names an entry point of a program.
pub fn chain_entry(name: &str, program: &str) -> String {
    format!("CHAIN of {name}: {name} is an entry point of {program}, and the name of a chained program is that of its PROGRAM-ID paragraph (HRLHLHPDF806)")
}

/// Why a CHAIN cannot give a value to a parameter of the target.
pub fn chain_unknown_parameter(name: &str, program: &str) -> String {
    format!("not supported: CHAIN cannot give a value to parameter {name} of {program}, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F)")
}

/// Why a CHAIN cannot pass control to a program which gives back a value with RETURNING in its header.
pub fn chain_returning(name: &str, given: &str) -> String {
    format!("{name} gives back {given} with RETURNING, so it has to be called by another program")
}

/// Why a CHAIN has a different number of operands than the header of the target has parameters.
pub fn chain_count(name: &str, operands: usize, parameters: usize) -> String {
    format!("not supported: CHAIN to {name} has {operands} operands after USING, but its header has {parameters} parameters: a different number is not yet executed")
}

/// Why a CHAIN USING form is not executed in this slice.
pub fn chain_using(form: &str) -> String {
    format!("not supported: CHAIN USING {form} is not yet executed: CHAIN USING takes identifiers BY REFERENCE here")
}

/// Why a pointer item in CHAIN USING is not executed.
pub fn chain_using_pointer(name: &str) -> String {
    format!("not supported: CHAIN USING {name}, a pointer item, is not yet executed: HRLHLHPDF806 forbids a pointer operand which represents an address derived from a COBOL item")
}

/// Why a name in an item with USING is not executed in this slice.
pub fn chain_item_using() -> String {
    "not supported: CHAIN of a name in an item with USING is not yet executed".to_string()
}

/// Why a CHAIN in a run with a program for CICS is not executed in this slice.
pub fn chain_cics() -> String {
    "not supported: CHAIN in a program for CICS is not yet executed: no page tells what CHAIN does under CICS".to_string()
}

/// Why a CHAIN in a run with EXTERNAL data or files is not executed in this slice.
pub fn chain_external() -> String {
    "not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open".to_string()
}

/// Why a CHAIN in a run with EXEC SQL is not executed in this slice.
pub fn chain_sql() -> String {
    "not supported: CHAIN in a run with EXEC SQL is not yet executed: no page tells what CHAIN does with an open connection or transaction".to_string()
}

/// Why a CHAIN in a run with `[opentp1]` in the description of the input is not executed.
pub fn chain_opentp1() -> String {
    "not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process".to_string()
}

/// Why a CHAIN in a test run of `cobaltite test` is not executed in this slice.
pub fn chain_unit_test() -> String {
    "not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN".to_string()
}

/// Why a CHAIN in a program inside another is not executed in this slice.
pub fn chain_nested() -> String {
    "not supported: CHAIN in a program inside another is not yet executed: no page tells what a contained program does by CHAIN".to_string()
}

/// Adds records of `record` characters to the first one, which ACCEPT got, until there are so
/// many characters, or there are no more.
pub fn more_records(input: &mut dyn std::io::BufRead, text: &mut Vec<u8>, wanted: usize, record: usize) -> std::io::Result<()> {
    let mut start = 0;
    loop {
        let line = &text[start..];
        let end = start + line.iter().rposition(|b| !matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
        text.truncate(end);
        text.resize(start + (end - start).max(record), b' ');
        start = text.len();
        if start >= wanted || input.read_until(b'\n', text)? == 0 {
            return Ok(());
        }
    }
}

/// [MF] ACCEPT with INDD (HRCDRHCDIR3O): fills `target` with the first characters of the next records of a file, each of `size`
/// characters: "additional data is requested" until all of it is filled, and what is left of the last record is dropped (HRLHLHPDF801).
/// `read` reads one into the area which it gets, and tells whether there was one. Gives how many characters `target` got: fewer than
/// it has if the file ended before, and the rest of it is as it was.
pub fn accept_from_file<E>(target: &mut [u8], size: usize, mut read: impl FnMut(&mut [u8]) -> Result<bool, E>) -> Result<usize, E> {
    let mut given = 0;
    for part in target.chunks_mut(size) {
        let mut record = vec![charset::local(b' '); size];
        if !read(&mut record)? {
            break;
        }
        part.copy_from_slice(&record[..part.len()]);
        given += part.len();
    }
    Ok(given)
}

/// [MF] After ACCEPT for the item `name` found the end of the file `file` of INDD: UDI078, or why the run is refused there. `CobolFile.accept` has
/// the same text.
pub fn accept_at_end(name: &str, file: &str, policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    match cobaltite_rules::unspecified::registry().decide("UDI078", policy).noted() {
        Ok(_) => Ok(()),
        Err(r) => Err(r.with(&format!("not supported: ACCEPT {name} at the end of the file {file}, which it reads by INDD (HRCDRHCDIR3O)"))),
    }
}

/// [MF] What DISPLAY WITH NO ADVANCING showed with OUTDD (HRCDRHCDIR4Z) and is not in a record yet: the text goes on behind it.
#[derive(Clone, Debug, Default)]
pub struct Displayed {
    text: Vec<u8>,
    /// The program which showed it last, whose policy counts at the end of the run.
    program: usize,
    width: usize,
    size: usize,
    cuts: bool,
}

impl Displayed {
    /// The records which a DISPLAY of `shown` writes, each of `size` characters with up to `width` of the text: what is longer "goes on in the
    /// following lines" (HRLHLHPDF80D), or is dropped if the file `cuts` it. None before a DISPLAY ends the line.
    pub fn records(&mut self, program: usize, shown: &[u8], ends_line: bool, width: usize, size: usize, cuts: bool) -> Vec<Vec<u8>> {
        self.text.extend(shown);
        (self.program, self.width, self.size, self.cuts) = (program, width, size, cuts);
        if ends_line { self.rest() } else { Vec::new() }
    }

    fn rest(&mut self) -> Vec<Vec<u8>> {
        let text = std::mem::take(&mut self.text);
        // One without characters is a line, too.
        let count = if self.cuts { 1 } else { text.len().div_ceil(self.width).max(1) };
        let record = |i: usize| {
            let mut record = text[i * self.width..text.len().min((i + 1) * self.width)].to_vec();
            record.resize(self.size, charset::local(b' '));
            record
        };
        (0..count).map(record).collect()
    }

    /// At the end of the run, with text which no DISPLAY ended: the point UDI079 for the file `name`, by the policy of the program. The records if
    /// it is accepted, or a refusal which tells the text. `CobolFile.endDisplayed` has the same.
    pub fn at_end<'p>(&mut self, name: &str, policy: impl FnOnce(usize) -> &'p cobaltite_rules::unspecified::Policy) -> Result<Vec<Vec<u8>>, String> {
        if self.text.is_empty() {
            return Ok(Vec::new());
        }
        let text = String::from_utf8_lossy(&written(&self.text)).into_owned();
        let records = self.rest();
        match cobaltite_rules::unspecified::registry().decide("UDI079", policy(self.program)).noted() {
            Ok(_) => Ok(records),
            Err(r) => Err(r.with(&format!("not supported: the end of the run after a DISPLAY WITH NO ADVANCING to the file {name} of OUTDD (HRCDRHCDIR4Z), whose text \"{text}\" is not written"))),
        }
    }
}

/// What a statement can fail with: a text, or a fault of arithmetic.
#[derive(Debug)]
pub enum Wrong {
    Text(String),
    Fault(Fault),
}

impl From<Fault> for Wrong {
    fn from(f: Fault) -> Wrong {
        Wrong::Fault(f)
    }
}

impl From<String> for Wrong {
    fn from(text: String) -> Wrong {
        Wrong::Text(text)
    }
}

/// The whole part of the number in an item, which counts something.
pub fn integer_of(kind: &Kind, bytes: &[u8], name: &str) -> Result<i128, String> {
    match kind {
        Kind::Number(n) => Ok(n.get(bytes).map_err(|f| why_not_read(f, name, bytes))?.to_integer().unwrap_or_default()),
        _ => unreachable!("counts are numbers"),
    }
}

/// Puts what the program counts with, which has to be large enough.
pub fn put_integer(kind: &Kind, bytes: &mut [u8], value: i128, name: &str) -> Result<(), String> {
    match kind {
        Kind::Number(n) if n.put(bytes, Decimal::new(value, 0), false, true) => Ok(()),
        _ => Err(format!("{name} is too small for {value}")),
    }
}

/// A class condition for a CLASS of the program: whether all bytes are of it.
pub fn in_class(bytes: &[u8], class: &[u8]) -> bool {
    bytes.iter().all(|b| class.contains(b))
}

/// How many occurrences a table has which OCCURS DEPENDING ON: `n` is the value of the count, which can be from `least` to `max`.
/// `is_point`: whether one from 0 to below `least` is the point URR060.
pub fn occurrences(n: Option<i128>, least: u64, max: u64, is_point: bool, name: &str) -> Result<usize, String> {
    let n = n.unwrap_or(-1);
    within(n, 0, least, max, is_point, || format!("the number of occurrences in {name} is {n}, and has to be from {least} to {max}"))
}

/// The same for a table which JSON and XML use, whatever is behind it: `name` is that of the table.
pub fn occurrences_of_table(n: Option<i128>, least: u64, max: u64, is_point: bool, name: &str) -> Result<usize, String> {
    let place = |n: &str| format!("the number of occurrences of {name} is {n}, and has to be from {least} to {max}");
    match n {
        Some(n) => within(n, 0, least, max, is_point, || place(&n.to_string())),
        None => Err(place("not an integer")),
    }
}

/// The number of occurrences `n`, which can be from `least` to `max`, or from `lowest` where the point URR060 is accepted;
/// else the text of `place`.
fn within(n: i128, lowest: i128, least: u64, max: u64, is_point: bool, place: impl Fn() -> String) -> Result<usize, String> {
    if !(least as i128..=max as i128).contains(&n) {
        if !is_point || n < lowest || n > max as i128 {
            return Err(place());
        }
        crate::number::below_first_count(place)?;
    }
    Ok(n as usize)
}

/// Puts the bytes which INITIALIZE gives at `offset` of an item. There is less of an item which
/// has a table with fewer occurrences.
pub fn fill(target: &mut [u8], offset: usize, bytes: &[u8]) {
    let end = target.len().min(offset + bytes.len());
    if offset < end {
        target[offset..end].copy_from_slice(&bytes[..end - offset]);
    }
}

/// How DISPLAY shows numbers.
pub fn style(rules: &cobaltite_rules::RunRules) -> Style {
    use cobaltite_rules::Shown;
    match rules.shown {
        Shown::Readable => Style::Readable,
        Shown::DigitsAndSign => Style::DigitsAndSign,
        Shown::MicroFocus => Style::MicroFocus,
        Shown::MicroFocusCompat => Style::MicroFocusCompat,
        Shown::MicroFocusSep => Style::MicroFocusSep,
        Shown::MicroFocusComp3Compat => Style::MicroFocusComp3Compat,
        Shown::MicroFocusAsStored => Style::MicroFocusAsStored,
        Shown::AsStored => Style::AsStored,
        Shown::SignInFront => Style::SignInFront,
    }
}

/// How many occurrences the subscript ALL goes through in a table, where `n` is the value of
/// its count, which can be from `least` to `max`. `is_point`: whether one from 1 to below `least` is the point URR060.
pub fn all_occurrences(n: Option<i128>, least: u64, max: u64, is_point: bool, name: &str) -> Result<usize, String> {
    let n = n.unwrap_or(0);
    within(n, 1, least, max, is_point, || format!("{name} has {n} occurrences for ALL, and has to have {least} to {max}"))
}

/// The offsets of all that the subscript ALL stands for, with one more table of `n`
/// occurrences, `stride` bytes apart. The last table is the fastest to go on.
pub fn every_offset(offsets: &[usize], n: usize, stride: usize) -> Vec<usize> {
    offsets.iter().flat_map(|o| (0..n).map(move |i| o + i * stride)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HRCDRHCDIR1H and HRCDRHCDIR1I: where a place can be whose subscript is not from 1 to the number of occurrences.
    #[test]
    fn places_outside_a_table_hrcdrhcdir1h() {
        let within = |reach| Within { from: 4, to: 10, reach };
        for reach in [Reach::Table, Reach::Assumed, Reach::Record] {
            assert_eq!(Reach::of_code(reach.code()), reach);
            assert_eq!((reached(4, 1, within(reach), 0, 3, "E"), reached(9, 1, within(reach), 6, 3, "E")), (Ok(()), Ok(())));
            for at in [3, 10] {
                assert!(reached(at, 1, within(reach), 7, 3, "E").unwrap_err().starts_with("a subscript of E is 7, and has to be from 1 to 3"));
            }
            assert!(reached(9, 2, within(reach), 7, 3, "E").is_err());
        }
        assert!(reached(10, 1, within(Reach::Assumed), 7, 3, "E").unwrap_err().ends_with("only with NOBOUNDOPT too (HRCDRHCDIR1I)"));
        assert!(reached(10, 1, within(Reach::Record), 7, 3, "E").unwrap_err().ends_with("what is outside of that is not known (HRCDRHCDIR1I)"));
        assert_eq!((outside(0), outside(7), outside(i128::MAX), outside(i128::MIN + 1)), (-1, 6, 1 << 31, -(1 << 31)));
    }

    /// HRLHLHEXAM04: a part which can leave its item ends where start and length say, in bytes; HRCDRHCDIR6Q: they are positive.
    #[test]
    fn parts_which_leave_their_item_hrlhlhexam04_hrcdrhcdir6q() {
        let part = |start, length, width, leaves| reference_part(start, length, 4, width, false, leaves, "L");
        assert_eq!(part(1, Some(10), 1, true), Ok(0..10));
        assert_eq!(part(6, Some(2), 1, true), Ok(5..7));
        // Characters of two bytes.
        assert_eq!((part(2, Some(3), 2, true), part(2, Some(1), 2, true)), (Ok(2..8), Ok(2..4)));
        // Without a length it ends with the item, so it cannot start behind it.
        assert_eq!(part(3, None, 1, true), Ok(2..4));
        assert!(part(5, None, 1, true).is_err());
        for (start, length) in [(0, 2), (-1, 2), (1, 0), (2, -1), (1, i128::MAX), (i128::MAX, 1)] {
            assert!(part(start, Some(length), 1, true).is_err(), "{start}:{length}");
        }
        assert!(part(1, Some(5), 1, false).is_err() && part(1, Some(3), 2, false).is_err());
    }
}
