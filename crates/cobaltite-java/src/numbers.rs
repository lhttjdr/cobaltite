//! Arithmetic. Integers are `int` or `long` if they certainly fit, anything
//! else is a `BigDecimal`. Digits are cut off only where the value can have
//! too many of them.

use std::cell::Cell;

use cobaltite_ir::{Expression, Given, NumberCall, NumberFunction, Operator, Place, Precision};
use cobaltite_rules::SignOfZero;
use cobaltite_runtime::{Decimal, Floating, Number, Repr, UnusedHalf, MAX_DIGITS};

use crate::areas::assigned;
use crate::data::description_of;
use crate::functions::{is_approximated, is_random};
use crate::places::{floating_of, literal, number_of, whole_of_last_digits};
use crate::rules::has_hexadecimal_floats;
use crate::statements::is_not_zero;
use crate::stored::Format;
use crate::syntax::Result;
use crate::texts::quoted;
use crate::Translator;

/// [GC] What the rules of one integer give for a store: the final code of its bits (rule 1), or the number to store as usual (rule 2).
enum RuleValue {
    Bits(String),
    Num(Num),
}

/// [GC] An operand of 4 bytes without a sign as a signed number of 32 bits.
fn cast_i32_num(n: Num) -> Num {
    let (code, precedence) = match n.kind {
        Type::Big => (format!("{}.intValue()", n.primary()), PRIMARY),
        Type::Int => (n.code, n.precedence),
        Type::Long => (format!("(int) {}", n.at(UNARY)), UNARY),
    };
    Num::new(code, precedence, Type::Int, i32::MAX as u128, 0, true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Type {
    Int,
    Long,
    Big,
}

impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Type::Int => "int",
            Type::Long => "long",
            Type::Big => "BigDecimal",
        }
    }

    pub(crate) fn holding(max: u128) -> Type {
        if max <= i32::MAX as u128 {
            Type::Int
        } else if max <= i64::MAX as u128 {
            Type::Long
        } else {
            Type::Big
        }
    }
}

// How tightly operators bind in Java.
pub(crate) const ADDITIVE: u8 = 0;
pub(crate) const MULTIPLICATIVE: u8 = 1;
pub(crate) const UNARY: u8 = 2;
pub(crate) const PRIMARY: u8 = 3;

/// A number in Java.
#[derive(Clone, Debug)]
pub(crate) struct Num {
    pub code: String,
    pub precedence: u8,
    pub kind: Type,
    /// No value is larger than this, without its sign and decimal point.
    pub max: u128,
    pub scale: u32,
    /// No value is larger than this with its decimals. It can be known if
    /// there are too many digits for `max`, as in a quotient.
    pub whole: u128,
    pub can_be_negative: bool,
    /// [MF] It can be zero with the sign of a negative number, a `Cobol.NegativeZero` (HRLHLHDPF60RS005).
    pub can_be_negative_zero: bool,
    pub literal: Option<Decimal>,
}

impl Num {
    pub fn new(code: String, precedence: u8, kind: Type, max: u128, scale: u32, can_be_negative: bool) -> Num {
        let whole = if max == u128::MAX { max } else { (max / power(scale)).saturating_add((scale > 0) as u128) };
        Num { code, precedence, kind, max, scale, whole, can_be_negative, can_be_negative_zero: false, literal: None }
    }

    pub fn literal(n: Decimal) -> Num {
        let whole = |n: Decimal| n.value.checked_mul(10i128.checked_pow(n.scale.unsigned_abs())?);
        let n = match n.scale {
            0.. => n,
            _ => match whole(n) {
                Some(n) => Decimal::new(n, 0),
                // One in floating point.
                None => {
                    let code = format!("new BigDecimal(\"{}E{}\")", n.value, -n.scale);
                    return Num::new(code, PRIMARY, Type::Big, u128::MAX, 0, n.value < 0);
                }
            },
        };
        let max = n.value.unsigned_abs();
        let kind = if n.scale > 0 { Type::Big } else { Type::holding(max) };
        let precedence = if n.value < 0 && kind != Type::Big { UNARY } else { PRIMARY };
        let mut out = Num::new(constant(n, kind), precedence, kind, max, n.scale as u32, n.value < 0);
        out.literal = Some(n);
        out
    }

    /// With a type which also holds the value with the other sign: the lowest number of 4 or 8 bytes has
    /// none in `int` or `long`, where `-n` and `Math.abs(n)` leave it as it is.
    pub fn widened(self) -> Num {
        let kind = Type::holding(self.max).max(self.kind);
        let (code, precedence) = match kind {
            _ if kind == self.kind || self.literal.is_some() => return self,
            Type::Big => (self.big(), PRIMARY),
            _ => (format!("(long) {}", self.at(UNARY)), UNARY),
        };
        Num { code, precedence, kind, ..self }
    }

    /// The code, in parentheses if an operator which binds like this needs it.
    pub fn at(&self, precedence: u8) -> String {
        if self.precedence >= precedence { self.code.clone() } else { format!("({})", self.code) }
    }

    pub fn primary(&self) -> String {
        self.at(PRIMARY)
    }

    /// As a `BigDecimal`.
    pub fn big(&self) -> String {
        match (self.kind, self.literal) {
            (_, Some(n)) => big_literal(n),
            (Type::Big, _) => self.primary(),
            _ => format!("BigDecimal.valueOf({})", self.code),
        }
    }

    /// As an argument, with no parentheses.
    pub fn argument(&self) -> String {
        if self.kind == Type::Big && self.literal.is_none() { self.code.clone() } else { self.big() }
    }

    /// With no more decimals than this.
    pub fn with_scale(self, scale: u32, rounded: bool) -> Num {
        if self.scale <= scale {
            return self;
        }
        let code = format!("{}{}", self.big(), set_scale(scale, rounded));
        let max = self.max_with(scale).saturating_add(rounded as u128);
        let cut = Num::new(code, PRIMARY, Type::Big, max, scale, self.can_be_negative).within(self.whole.saturating_add(rounded as u128));
        Num { can_be_negative_zero: self.can_be_negative_zero, ..cut }
    }

    /// The same for what `to` gets: [MF] with `keeps_sign` a negative number keeps its sign when it is cut to zero
    /// (HRLHLHDPF60RS005).
    pub fn cut(self, scale: u32, rounded: bool, keeps_sign: bool) -> Num {
        if !keeps_sign || self.scale <= scale || !self.can_be_negative {
            return self.with_scale(scale, rounded);
        }
        let code = format!("Cobol.{}({}, {scale})", if rounded { "rounded" } else { "cut" }, self.argument());
        Num { code, can_be_negative_zero: true, ..self.with_scale(scale, rounded) }
    }

    /// [MF] Without the sign which zero can have: what is computed has none.
    pub fn without_sign_of_zero(self) -> Num {
        if !self.can_be_negative_zero {
            return self;
        }
        let code = format!("Cobol.computed({})", self.argument());
        Num { code, precedence: PRIMARY, can_be_negative_zero: false, ..self }
    }

    /// No value is larger than this with its decimals.
    pub fn within(mut self, whole: u128) -> Num {
        self.whole = self.whole.min(whole);
        self
    }

    /// Whether its digits without the point are always below `least` * 10 ^ `places`.
    pub fn is_below(&self, least: u128, places: i32) -> bool {
        let unit = power(places.unsigned_abs());
        if places < 0 { self.max.saturating_mul(unit) < least } else { self.max < least.saturating_mul(unit) }
    }

    /// The largest value, with at least this scale.
    pub fn max_at(&self, scale: u32) -> u128 {
        self.max_with(scale.max(self.scale))
    }

    /// The largest value with this scale.
    fn max_with(&self, scale: u32) -> u128 {
        let max = match scale.checked_sub(self.scale) {
            Some(more) => self.max.saturating_mul(power(more)),
            None => without(self.max, self.scale - scale),
        };
        max.min(self.whole.saturating_mul(power(scale)))
    }
}

fn set_scale(scale: u32, rounded: bool) -> String {
    format!(".setScale({scale}, RoundingMode.{})", if rounded { "HALF_UP" } else { "DOWN" })
}

pub(crate) fn power(n: u32) -> u128 {
    10u128.checked_pow(n).unwrap_or(u128::MAX)
}

fn big_literal(n: Decimal) -> String {
    match (n.value, n.scale) {
        (0, _) => "BigDecimal.ZERO".into(),
        (1, 0) => "BigDecimal.ONE".into(),
        (10, 0) => "BigDecimal.TEN".into(),
        (n, 0) if i32::try_from(n).is_ok() => format!("BigDecimal.valueOf({n})"),
        _ => format!("new BigDecimal(\"{}\")", plain(n)),
    }
}

pub(crate) fn plain(n: Decimal) -> String {
    let scale = n.scale.max(0) as usize;
    let digits = format!("{:0width$}", n.value.unsigned_abs(), width = scale + 1);
    let (before, after) = digits.split_at(digits.len() - scale);
    format!("{}{before}{}{after}", if n.value < 0 { "-" } else { "" }, if after.is_empty() { "" } else { "." })
}

/// A literal of this type.
pub(crate) fn constant(n: Decimal, kind: Type) -> String {
    if kind == Type::Big {
        return big_literal(n);
    }
    let n = n.to_integer().expect("an integer for an integer field");
    // An `int` takes its lowest number as it is.
    format!("{n}{}", if kind == Type::Long && n.unsigned_abs() > i32::MAX as u128 { "L" } else { "" })
}

/// A number which can have any value its bytes have room for.
pub(crate) fn is_native(n: &Number) -> bool {
    matches!(n.repr, Repr::Native { .. } | Repr::Integer { .. })
}

/// The `double` or `float` for a number, if it is not too large; `rounded`: at the nearest one, as
/// `Floating::put_nearest` has it, otherwise as `Floating::put`.
pub(crate) fn floating_constant(n: Decimal, kind: Floating, rounded: bool) -> Option<String> {
    let mut bytes = vec![0; if kind == Floating::Short { 4 } else { 8 }];
    if rounded { kind.put_nearest(&mut bytes, &n.into()).ok()? } else { kind.put(&mut bytes, &n.into()).ok()? };
    Format::Floating(kind).constant(&bytes)
}

const POWER: &str = "an exponent which is not an integer literal from 1 to 100";

/// The largest value without so many digits at its end. The largest of all
/// stands for any number.
pub(crate) fn without(max: u128, digits: u32) -> u128 {
    if max == u128::MAX { max } else { max / power(digits) }
}

/// Whether its PICTURE has `P`: it has fewer digits than its value, as with `99P`
/// or `PP99`.
pub(crate) fn is_scaled(n: &Number) -> bool {
    n.scale < 0 || n.scale > n.digits as i32
}

/// What is stored of a number: for one with `P` only its digits, as an integer.
/// Its value is that times `10^-scale`. Its field has these digits, and only reading
/// and storing a value know of the scale.
pub(crate) fn storage(n: Number) -> Number {
    if is_scaled(&n) { Number { scale: 0, ..n } } else { n }
}

/// What its field or method tells of a number with `P` in its PICTURE.
pub(crate) fn scale_note(n: &Number) -> Option<String> {
    let factor = power(n.scale.unsigned_abs());
    match is_scaled(n) {
        true if n.scale < 0 => Some(format!("Its value is this times {factor}, as its PICTURE has P.")),
        true => Some(format!("Its value is this divided by {factor}, as its PICTURE has P.")),
        false => None,
    }
}

/// The same value times `10^by`.
pub(crate) fn shifted(v: Num, by: i32) -> Num {
    if by == 0 {
        return v;
    }
    let negative = v.can_be_negative;
    let can_be_negative_zero = v.can_be_negative_zero;
    if by < 0 || v.kind == Type::Big || v.scale > 0 {
        // A BigDecimal with the same digits; the decimals change.
        let code = match v.kind {
            Type::Int | Type::Long if v.scale == 0 && by < 0 => format!("BigDecimal.valueOf({}, {})", v.code, -by),
            _ if by < 0 => format!("{}.movePointLeft({})", v.big(), -by),
            _ => format!("{}.movePointRight({by})", v.big()),
        };
        let scale = v.scale as i32 - by;
        let (max, scale) = match scale < 0 {
            true => (v.max.saturating_mul(power(scale.unsigned_abs())), 0),
            false => (v.max, scale as u32),
        };
        return Num { can_be_negative_zero, ..Num::new(code, PRIMARY, Type::Big, max, scale, negative) };
    }
    let factor = power(by as u32);
    let max = v.max.saturating_mul(factor);
    let kind = Type::holding(max);
    let code = match kind {
        Type::Int => format!("{} * {factor}", v.at(MULTIPLICATIVE)),
        Type::Long => format!("{} * {factor}L", v.at(MULTIPLICATIVE)),
        Type::Big => format!("{}.movePointRight({by})", v.big()),
    };
    let precedence = if kind == Type::Big { PRIMARY } else { MULTIPLICATIVE };
    Num::new(code, precedence, kind, max, 0, negative)
}

thread_local! {
    /// Whether a binary item which COBOL cuts to its PICTURE can hold more in the programs of this translation, see
    /// [`fill_binaries`].
    static FILLS_BINARIES: Cell<bool> = const { Cell::new(false) };
}

/// Tells for one translation whether something else than COBOL fills the bytes of binary items beyond their PICTURE:
/// Pro*COBOL does at the level `unguaranteed` of the point USQ097, for each item of a program and those it is given by
/// CALL. In other programs their PICTURE bounds them, but for those of [`crate::nest::Program::filled`].
pub(crate) fn fill_binaries(does: bool) {
    FILLS_BINARIES.set(does);
}

/// Whether a number has a field for all the numbers its bytes hold, not only those of its PICTURE.
fn is_by_bytes(n: &Number, size: usize, is_filled: bool) -> bool {
    match n.repr {
        Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => true,
        // Up to 16 bytes, as those of BINARY (n) of Micro Focus and COMP of 19 to 30 digits of RM/COBOL.
        Repr::Binary => is_filled || size <= 8 && FILLS_BINARIES.get(),
        _ => false,
    }
}

/// The largest value which a store of COBOL leaves in a field whose largest value is `max`: a binary item is
/// cut to its PICTURE, whatever its bytes hold.
pub(crate) fn largest_stored(n: &Number, max: u128) -> u128 {
    if n.repr == Repr::Binary { max.min(power(n.digits) - 1) } else { max }
}

/// The range in which a number has to be to be put into an item which the program counts with, as
/// `statements::put_integer` of cobaltite-runtime has it: how low, without its sign, and how high. `max` is that of its
/// field.
pub(crate) fn counting_range(n: &Number, max: u128) -> (u128, u128) {
    match n.repr {
        // COMP is cut to its PICTURE, and COMP-5 of Micro Focus has a size error by it (HRLHLHCLANU943).
        Repr::Binary | Repr::Wrapped { .. } => (power(n.digits) - 1, power(n.digits) - 1),
        Repr::Native { .. } | Repr::Integer { .. } if n.signed => (max, max - 1),
        _ => (max, max),
    }
}

/// The type of a field, and the largest value it can have, without its
/// decimal point. `None` if there is nothing for it in Java yet. `is_filled`: the item is one of
/// [`crate::nest::Program::filled`].
pub(crate) fn field_type(n: &Number, size: usize, is_filled: bool) -> Option<(Type, u128)> {
    if n.scale < 0 || n.scale > n.digits as i32 {
        return None;
    }
    let by_bytes = is_by_bytes(n, size, is_filled);
    // There is one more negative number than positive ones. Without a sign 8 bytes hold more than a `long`.
    let max = match by_bytes {
        // What is read of 16 bytes without a sign is not above that of one with a sign: see `Fault::HighestBit`.
        true => (1u128 << (8 * size as u32 - n.signed as u32).min(127)) - !n.signed as u128,
        false => power(n.digits) - 1,
    };
    let kind = match size {
        _ if n.scale > 0 => Type::Big,
        // [MF] Zero can have the sign of a negative number, see `Translator::find_signed_zeros`.
        _ if is_filled && n.has_sign_of_zero() => Type::Big,
        4 if by_bytes && n.signed => Type::Int,
        8 if by_bytes && n.signed => Type::Long,
        _ => Type::holding(max),
    };
    Some((kind, max))
}

/// The digits which DISPLAY shows of a number: those of its field, or those
/// which fit in its bytes for COMP-5.
fn shown_digits(n: &Number, size: usize) -> u32 {
    match (n.repr, size) {
        (Repr::Native { .. }, 1) => 3,
        (Repr::Native { .. }, 2) => 5,
        (Repr::Native { .. }, 4) => 10,
        (Repr::Native { .. }, 8) => 19 + !n.signed as u32,
        // As `Number::all_digits`: COMP-5 and COMP-X which wrap keep all their bytes.
        (Repr::Wrapped { .. }, size) => Number::digits_of_bytes(size),
        _ => n.digits,
    }
}

fn nines(n: u32) -> String {
    if n > 3 { format!("9({n})") } else { "9".repeat(n as usize) }
}

/// The picture to show a number with.
pub(crate) fn shown(n: &Number, size: usize) -> String {
    let digits = shown_digits(n, size);
    let scale = n.scale as u32;
    let sign = if n.signed { "S" } else { "" };
    let point = if scale > 0 { "V" } else { "" };
    format!("{sign}{}{point}{}", nines(digits - scale), nines(scale))
}

/// The picture to show a number with `P` in its PICTURE with: the digits which
/// its field holds, and the zeros which `P` stands for, or the point before
/// them (`-990` for `S99P`, `.0012` for `PP99`).
pub(crate) fn shown_scaled(n: &Number, size: usize) -> String {
    let digits = shown_digits(n, size);
    let sign = if n.signed { "S" } else { "" };
    match n.scale {
        ..0 => format!("{sign}{}", nines(digits + n.scale.unsigned_abs())),
        _ => format!("{sign}{}V{}", nines(digits.saturating_sub(n.scale as u32)), nines(n.scale as u32)),
    }
}

/// The decimals which are enough for all digits of a quotient, if that is
/// known: after a division by 100, for example.
fn decimals_of_quotient(a: &Num, b: &Num) -> Option<u32> {
    let divisor = b.literal.filter(|n| !n.is_zero())?;
    let mut rest = divisor.value.unsigned_abs();
    let mut count = |factor: u128| {
        let mut n = 0;
        while rest % factor == 0 {
            rest /= factor;
            n += 1;
        }
        n
    };
    let decimals = count(2).max(count(5));
    let decimals = (a.scale + decimals).saturating_sub(divisor.scale as u32);
    // COBOL does not have more of them.
    (rest == 1 && decimals <= 38).then_some(decimals)
}

/// The decimals of a quotient of numbers with as many decimals each, with exact
/// arithmetic. It has more if the dividend has more than the divisor.
const QUOTIENT_DECIMALS: i32 = 38;

fn decimals_of_exact_quotient(a: i32, b: i32) -> i32 {
    QUOTIENT_DECIMALS + (a - b).max(0)
}

/// For what is computed from floating point: it can have any number of digits,
/// and more decimals than any item in fixed point.
const FLOATING_DECIMALS: u32 = 1100;

pub(crate) fn of_floating(code: String) -> Num {
    Num::new(code, PRIMARY, Type::Big, u128::MAX, FLOATING_DECIMALS, true)
}

/// The decimals of what RANDOM gives.
pub(crate) const RANDOM_DECIMALS: u32 = 15;

/// Up to this all integers are a `double`.
const MAX_INTEGER: u128 = 1 << 53;

/// The decimals which a value is computed with by exact arithmetic, also those
/// which are always zero. `None` if that depends on the values.
pub(crate) fn decimals_of(e: &Expression, value: Option<i32>) -> Option<i32> {
    let of = |e: &Expression| decimals_of(e, value);
    Some(match e {
        Expression::Number(n) => n.scale,
        Expression::Item(p) => number_of(p)?.scale,
        Expression::Value(_) => value?,
        Expression::Negate(e) => of(e)?,
        Expression::Binary { operator, left, right, .. } => {
            let (a, b) = (of(left)?, of(right)?);
            match operator {
                Operator::Add | Operator::Subtract => a.max(b),
                Operator::Multiply => a + b,
                Operator::Divide => decimals_of_exact_quotient(a, b),
                Operator::Power => return None,
            }
        }
        Expression::Function(f) => {
            let one = |n: &Given<Expression>| match n {
                Given::One(e) => of(e),
                Given::Every(every) => Some(number_of(&every.place)?.scale),
            };
            let all = || f.numbers.iter().map(one).collect::<Option<Vec<_>>>();
            match f.function {
                NumberFunction::Absolute
                | NumberFunction::Modulo
                | NumberFunction::Remainder
                | NumberFunction::Sum
                | NumberFunction::Range => all()?.into_iter().max()?,
                // One of them, with its own decimals.
                NumberFunction::Maximum | NumberFunction::Minimum => {
                    let all = all()?;
                    all.iter().all(|n| *n == all[0]).then_some(all[0])?
                }
                NumberFunction::Random => RANDOM_DECIMALS as i32,
                NumberFunction::Numval { .. } => return None,
                other if is_approximated(other) => return None,
                // Others which are translated give integers.
                _ => 0,
            }
        }
        Expression::Float(_) => return None,
    })
}

/// The result of a function in floating point can be of any size. Where COBOL
/// has no more than so many digits before the point, others are an error.
pub(crate) fn limited(n: Num, integer: u32) -> Num {
    if n.kind < Type::Big {
        return n;
    }
    let code = format!("HexFloat.limited({}, {integer})", n.code);
    Num::new(code, PRIMARY, Type::Big, power(integer + n.scale) - 1, n.scale, n.can_be_negative)
}

/// What an intermediate result carries which has as many digits as there can be: see `decimal::carried` of
/// cobaltite-runtime.
pub(crate) fn carried(n: Num, integer: u32, most: u32) -> Num {
    let max = power(integer + n.scale) - 1;
    if n.max <= max {
        return n;
    }
    let code = format!("HexFloat.carried({}, {integer}, {most})", n.argument());
    Num::new(code, PRIMARY, Type::Big, max, n.scale, n.can_be_negative)
}

/// From this a number can have more than 40 digits, which Micro Focus cuts off.
const FORTY_DIGITS_FROM: u128 = 10u128.pow(38);

impl Translator<'_> {
    /// Micro Focus with ARITHMETIC"MF": as exact as GnuCOBOL, but with at most 40 digits from
    /// the first one which is not zero, also in a quotient (`cobaltite_runtime::Forty`).
    pub(crate) fn is_forty(&self) -> bool {
        self.ir.rules.precision == Precision::Forty
    }

    /// Whether all digits of sums and products are kept: by the rules of GnuCOBOL, and of
    /// Micro Focus up to 40 of them.
    pub(crate) fn keeps_digits(&self) -> bool {
        self.ir.rules.is_exact() || self.is_forty()
    }

    /// The first 40 digits of what can have more of them.
    fn within_forty(&self, n: Num) -> Num {
        if !self.is_forty() || n.max < FORTY_DIGITS_FROM || n.literal.is_some() {
            return n;
        }
        Num::new(format!("Cobol.forty({})", n.big()), PRIMARY, Type::Big, n.max, n.scale, n.can_be_negative)
    }

    /// Whether a place is a binary item whose bytes can hold more than its PICTURE.
    pub(crate) fn is_filled(&self, p: &Place) -> bool {
        p.item.is_some_and(|i| self.program.is_filled(i))
    }

    /// The [`field_type`] of a place, for the number `n` which it has.
    pub(crate) fn field_type_of(&self, n: &Number, p: &Place) -> Option<(Type, u128)> {
        field_type(n, p.size, self.is_filled(p))
    }

    pub fn type_of(&self, p: &Place) -> Result<(Number, Type, u128)> {
        match number_of(p).and_then(|n| Some((n, self.field_type_of(&n, p)?))) {
            Some((n, (kind, max))) => Ok((n, kind, max)),
            None => self.no(format!("the PICTURE of {}", p.name)),
        }
    }

    /// Whether what is moved or computed keeps the sign of a negative number there, also if it is cut to zero ([MF] HRLHLHDPF60RS005;
    /// [HI] 3021-3-602-50, p. 837): in an item which `find_signed_zeros` found, or [MF] an edited one which shows signs. For Hitachi
    /// zero is "positive or zero" in that.
    pub(crate) fn keeps_sign(&self, to: &Place) -> bool {
        self.ir.rules.sign_of_zero != SignOfZero::Dropped
            && match number_of(to) {
                Some(n) => n.has_sign_of_zero() && self.is_filled(to),
                None => self.ir.rules.sign_of_zero == SignOfZero::Kept && to.kind.zero_sign() == cobaltite_runtime::ZeroSign::Shown,
            }
    }

    /// [HI] What a target of an arithmetic statement gets, `code`, where whether zero has a minus sign is asked (`Store::asks_sign_of_zero`,
    /// the point URR071; `statements::check_sign_of_zero` of cobaltite-runtime).
    pub(crate) fn with_sign_asked(&self, code: String, to: &Place, asks: bool) -> String {
        if asks && self.keeps_sign(to) { format!("Cobol.signOfZero({code}, {})", self.decided_point("URR071")) } else { code }
    }

    /// [MF] Whether an item can have zero with the sign of a negative number.
    fn can_be_negative_zero(&self, p: &Place) -> bool {
        number_of(p).is_some_and(|n| n.has_sign_of_zero()) && self.is_filled(p)
    }

    pub fn number(&mut self, e: &Expression) -> Result<Num> {
        let quotient = self.quotient.take();
        let keeps_sign = std::mem::take(&mut self.quotient_keeps_sign);
        if let (Expression::Function(f), false) = (e, self.held_values.is_empty()) {
            if let Some(held) = self.held_values.get(&crate::held::function_key(f)) {
                return Ok(held.clone());
            }
        }
        let is_function = matches!(e, Expression::Function(f) if f.computes_float());
        if has_hexadecimal_floats(&self.ir.rules) && (e.is_float() || is_function) {
            return self.hexadecimal_number(e);
        }
        let (operator, left, right, form) = match e {
            Expression::Number(n) => return Ok(Num::literal(*n)),
            Expression::Float(_) => return self.no("a floating-point literal"),
            // [MF] A subscript by NOBOUND with BOUNDOPT.
            Expression::Item(p) if whole_of_last_digits(self.program, p).is_some() => {
                let digits = number_of(p).expect("a number").digits;
                let whole = whole_of_last_digits(self.program, p).expect("one with more digits");
                let n = self.number(&Expression::Item(whole))?;
                if n.kind == Type::Big {
                    return self.no(format!("the last digits of {}, by BOUNDOPT", p.name));
                }
                let suffix = if power(digits) > i32::MAX as u128 { "L" } else { "" };
                let code = format!("{} % {}{suffix}", n.at(MULTIPLICATIVE), power(digits));
                return Ok(Num::new(code, MULTIPLICATIVE, n.kind, power(digits) - 1, 0, n.can_be_negative));
            }
            Expression::Item(p) if floating_of(p).is_some() => return Ok(of_floating(format!("Cobol.exact({})", self.path(p)?))),
            Expression::Item(p) if number_of(p).is_some_and(|n| is_scaled(&n)) => {
                let n = number_of(p).expect("a number");
                let (kind, max) = self.field_type_of(&storage(n), p).map_or_else(|| self.no(format!("the PICTURE of {}", p.name)), Ok)?;
                let digits = Num::new(self.path(p)?, PRIMARY, kind, max, 0, n.signed);
                let digits = Num { can_be_negative_zero: self.can_be_negative_zero(p), ..digits };
                return Ok(shifted(digits, -n.scale));
            }
            Expression::Item(p) => {
                if let Some(n) = self.numbers_sent.get(&p.address).filter(|_| cobaltite_ir::held::is_held_item(p)) {
                    return Ok(n.clone());
                }
                let (n, kind, mut max) = self.type_of(p)?;
                let path = self.path(p)?;
                let path = match self.unset_index_set(p) {
                    Some((set, name)) if self.quiet_index == 0 => format!("Cobol.index({path}, {set}, {})", crate::encoded::quoted_text(&name)),
                    _ => path,
                };
                if let Some((_, limit)) = self.limit.as_ref().filter(|l| l.0 == path) {
                    max = max.min(*limit);
                }
                let can_be_negative_zero = self.can_be_negative_zero(p);
                return Ok(Num { can_be_negative_zero, ..Num::new(path, PRIMARY, kind, max, n.scale as u32, n.signed) });
            }
            Expression::Value(_) => return Ok(self.value.clone().expect("a value in a target only")),
            Expression::Function(f) => {
                // Some give one of their arguments.
                let gives_one = f.numbers.iter().any(|n| match n {
                    Given::One(e) => matches!(e, Expression::Item(p) if self.can_be_negative_zero(p)),
                    Given::Every(every) => self.can_be_negative_zero(&every.place),
                });
                let n = self.number_function(f)?;
                return Ok(Num { can_be_negative_zero: gives_one && n.kind == Type::Big, ..n });
            }
            Expression::Negate(e) => {
                let n = self.number(e)?;
                if let Some(literal) = n.literal {
                    return Ok(Num::literal(literal.negated()));
                }
                let n = n.widened();
                return Ok(match n.kind {
                    Type::Big => Num::new(format!("{}.negate()", n.big()), PRIMARY, n.kind, n.max, n.scale, true),
                    _ => Num::new(format!("-{}", n.primary()), UNARY, n.kind, n.max, n.scale, true),
                });
            }
            Expression::Binary { operator, left, right, form } => (*operator, left, right, form),
        };
        if operator == Operator::Power {
            return Ok(of_floating(self.power(left, right)?));
        }
        if operator == Operator::Divide && self.is_forty() {
            return Ok(of_floating(self.exact(e)?));
        }
        let is_too_large = !self.tests_sizes && self.can_be_too_large(e, self.value_bound());
        let (a, mut b) = (self.number(left)?, self.number(right)?);
        let decimals = match operator {
            _ if !self.keeps_digits() => form.decimals,
            Operator::Divide => {
                let of = |e: &Expression| decimals_of(e, self.value_decimals);
                let all = of(left).zip(of(right)).map(|(a, b)| decimals_of_exact_quotient(a, b) as u32);
                // Any quotient has at least these.
                let wanted = quotient.filter(|n| *n <= all.unwrap_or(QUOTIENT_DECIMALS as u32));
                match wanted.or_else(|| decimals_of_quotient(&a, &b)).or(all) {
                    Some(n) => n,
                    None => return Ok(of_floating(self.exact(e)?)),
                }
            }
            _ => u32::MAX,
        };
        let has_any_size = self.has_hexadecimal_parts(left) || self.has_hexadecimal_parts(right);
        if operator == Operator::Divide && self.catches_zero && !is_not_zero(right) {
            let code = format!("Functions.divisor({})", b.argument());
            b = Num { code, precedence: PRIMARY, kind: Type::Big, literal: None, ..b };
        }
        // javac refuses a division by the literal zero (`-Xlint:divzero`), also where a test keeps control from it.
        if operator == Operator::Divide && b.literal.is_some_and(|n| n.is_zero()) {
            b = Num { code: "BigDecimal.ZERO".into(), precedence: PRIMARY, kind: Type::Big, literal: None, ..b };
        }
        let signed_quotient = (operator == Operator::Divide && keeps_sign && (a.can_be_negative || b.can_be_negative))
            .then(|| format!("Cobol.cutQuotient({}, {}, {decimals})", a.argument(), b.argument()));
        let mut result = self.computed(operator, a, b, decimals);
        if let Some(code) = signed_quotient {
            result = Num { code, precedence: PRIMARY, kind: Type::Big, can_be_negative_zero: true, ..result };
        }
        let can_be_negative_zero = result.can_be_negative_zero;
        let result = Num { can_be_negative_zero, ..self.within_forty(result) };
        if self.cuts_digits(form) {
            let fits = !has_any_size && self.result_bound(e, self.value_bound()).is_some_and(|b| b <= power(form.integer));
            return Ok(if fits { result } else { carried(result, form.integer, form.integer + form.decimals) });
        }
        if is_too_large {
            // The interpreter ends the run there: an intermediate result has too many digits.
            let code = format!("HexFloat.limited({}, {})", result.argument(), form.integer);
            let max = result.max.min(power(form.integer + result.scale) - 1);
            return Ok(Num::new(code, PRIMARY, Type::Big, max, result.scale, result.can_be_negative));
        }
        Ok(if has_any_size { limited(result, form.integer) } else { result })
    }

    /// More than the integer part of what an [`Expression::Value`] stands for.
    pub(crate) fn value_bound(&self) -> Option<u128> {
        self.value.as_ref().map(|n| n.whole.saturating_add(1))
    }

    /// Whether the result of the operation `e` can have more digits before the point than the intermediate result of the
    /// interpreter has room for: these come from the PICTURE of COMP, also where its bytes hold more
    /// ([`crate::nest::Program::filled`]). That is a size error by the rules which limit intermediate results. `value`: the
    /// bound of an [`Expression::Value`], if it is known.
    pub(crate) fn can_be_too_large(&self, e: &Expression, value: Option<u128>) -> bool {
        let Expression::Binary { form, .. } = e else { return false };
        !self.keeps_digits() && !self.cuts_digits(form) && self.has_filled(e) && self.result_bound(e, value).is_none_or(|b| b > power(form.integer))
    }

    /// Whether an intermediate result with this form has as many digits as there can be, and loses the first ones where the
    /// operands give more.
    pub(crate) fn cuts_digits(&self, form: &cobaltite_runtime::Form) -> bool {
        self.ir.rules.cuts_digits() && form.integer + form.decimals >= MAX_DIGITS
    }

    /// Whether it is computed with a binary item whose bytes can hold more than its PICTURE.
    pub(crate) fn has_filled(&self, e: &Expression) -> bool {
        match e {
            Expression::Item(p) => self.is_filled(p) && !self.can_be_negative_zero(p),
            Expression::Negate(e) => self.has_filled(e),
            Expression::Binary { left, right, .. } => self.has_filled(left) || self.has_filled(right),
            // ADD, SUBTRACT and MULTIPLY without GIVING compute the target with what `set_value` set.
            Expression::Value(_) => self.value_is_filled,
            Expression::Function(f) => f.numbers.iter().any(|n| match n {
                Given::One(e) => self.has_filled(e),
                Given::Every(every) => self.is_filled(&every.place) && !self.can_be_negative_zero(&every.place),
            }),
            Expression::Number(_) | Expression::Float(_) => false,
        }
    }

    /// The same as [`Translator::bound`] for a function. Those which give one of their arguments, or what is computed
    /// from them, can have more digits than their form, which comes from the PICTUREs.
    pub(crate) fn function_bound(&self, f: &NumberCall, value: Option<u128>) -> Option<u128> {
        use NumberFunction::*;
        let of = |n: &Given<Expression>| match n {
            Given::One(e) => self.bound(e, value),
            Given::Every(every) => self.item_bound(&every.place),
        };
        let count = |n: &Given<Expression>| match n {
            Given::One(_) => 1,
            Given::Every(every) => every.tables.iter().fold(1u128, |all, t| all.saturating_mul(t.max as u128)),
        };
        let largest = || f.numbers.iter().try_fold(0, |all: u128, n| Some(all.max(of(n)?)));
        Some(match f.function {
            Absolute | IntegerPart | Maximum | Minimum => largest()?,
            // Below zero it is the next one away from zero.
            Integer | Position(_) => largest()?.saturating_add(1),
            Sum => f.numbers.iter().try_fold(0, |all: u128, n| Some(all.saturating_add(of(n)?.saturating_mul(count(n)))))?,
            Range => largest()?.saturating_mul(2),
            // Less than the divisor.
            Modulo | Remainder => of(f.numbers.get(1)?)?,
            Bits(operator) => operator.largest(of(f.numbers.first()?)?, of(f.numbers.get(1)?)?).saturating_add(1),
            // What these give is not larger for a larger argument than their form has room for.
            Length | NationalLength | Ord | Numval { .. } | NumvalError { .. } | NumvalFloat { .. } | NumvalFloatError { .. } | StoredLength | OfBoolean | IntegerOfFormatted(_)
            | SecondsOfFormatted(_) | FormattedError(_) | PlaceOfMaximum | PlaceOfMinimum | Factorial | IntegerOfDate | DateOfInteger
            | IntegerOfDay | DayOfInteger | DateError | DayError | FullYear { .. } | Sign | FractionPart | Seconds | CombinedDateTime => {
                power(f.form.integer)
            }
            // In floating point by the rules which limit intermediate results: any number.
            Elementary(_) | Pi | Mean | Median | Midrange | Variance | StandardDeviation | Annuity | PresentValue | Random => return None,
        })
    }

    fn item_bound(&self, p: &Place) -> Option<u128> {
        let n = number_of(p).filter(|n| !is_scaled(n))?;
        Some(self.field_type_of(&n, p)?.1 / power(n.scale as u32) + 1)
    }

    /// A number which is larger than the integer part of any value of `e`. `None` if none is known.
    fn bound(&self, e: &Expression, value: Option<u128>) -> Option<u128> {
        Some(match e {
            Expression::Number(n) => n.value.unsigned_abs() / power(u32::try_from(n.scale).ok()?) + 1,
            Expression::Item(p) => self.item_bound(p)?,
            Expression::Value(_) => value?,
            Expression::Function(f) => self.function_bound(f, value)?,
            Expression::Float(_) => return None,
            Expression::Negate(e) => self.bound(e, value)?,
            // What is larger was a size error.
            Expression::Binary { form, .. } => self.result_bound(e, value)?.min(power(form.integer)),
        })
    }

    /// The same for the result of the operation `e`, before it is found too large.
    fn result_bound(&self, e: &Expression, value: Option<u128>) -> Option<u128> {
        let Expression::Binary { operator, left, right, .. } = e else { return None };
        let (a, b) = (self.bound(left, value)?, self.bound(right, value)?);
        Some(match (operator, &**right) {
            (Operator::Add | Operator::Subtract, _) => a.saturating_add(b),
            (Operator::Multiply, _) => a.saturating_mul(b),
            (Operator::Divide, Expression::Number(n)) if !n.is_zero() => {
                a.saturating_mul(power(u32::try_from(n.scale).ok()?)) / n.value.unsigned_abs() + 1
            }
            // The divisor has at least a 1 in its last place.
            (Operator::Divide, _) => a.saturating_mul(power(u32::try_from(decimals_of(right, self.value_decimals)?).ok()?)),
            (Operator::Power, _) => return None,
        })
    }

    /// The tests which find such results in `e`, in the order in which they are computed: for ON SIZE ERROR, before `e` is
    /// computed. What divides by zero is found before them.
    pub(crate) fn size_tests(&mut self, e: &Expression, value: Option<u128>, out: &mut Vec<String>) -> Result<()> {
        let mut all = Vec::new();
        self.find_too_large(e, value, &mut all);
        for (e, digits) in all {
            let n = self.testing_sizes(|t| t.number(e))?;
            out.push(format!("!Cobol.fits({}, {digits})", n.code));
        }
        Ok(())
    }

    /// The operations in `e` whose result can be too large, in the order in which they are computed, with the digits
    /// which there is room for.
    pub(crate) fn find_too_large<'e>(&self, e: &'e Expression, value: Option<u128>, out: &mut Vec<(&'e Expression, u32)>) {
        match e {
            Expression::Negate(e) => self.find_too_large(e, value, out),
            Expression::Binary { left, right, form, .. } => {
                self.find_too_large(left, value, out);
                self.find_too_large(right, value, out);
                if self.can_be_too_large(e, value) {
                    out.push((e, form.integer));
                }
            }
            Expression::Function(f) => {
                for n in &f.numbers {
                    // The occurrences for ALL are items.
                    if let Given::One(e) = n {
                        self.find_too_large(e, value, out);
                    }
                }
            }
            Expression::Item(p) => p.subscripts.iter().for_each(|s| self.find_too_large(&s.value, value, out)),
            Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
        }
    }

    /// Writes what computes values which [`Translator::size_tests`] tested, or tests.
    pub(crate) fn testing_sizes<T>(&mut self, write: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.tests_sizes, true);
        let result = write(self);
        self.tests_sizes = before;
        result
    }

    /// Whether something in it is in floating point, or a function without an
    /// exact result, so that it can have any number of decimals.
    fn has_floating(&self, e: &Expression) -> bool {
        match e {
            Expression::Item(p) => floating_of(p).is_some(),
            Expression::Value(_) => self.value_is_exact,
            Expression::Negate(e) => self.has_floating(e),
            Expression::Binary { operator: Operator::Power, .. } => true,
            Expression::Binary { left, right, .. } => self.has_floating(left) || self.has_floating(right),
            Expression::Function(f) => {
                is_approximated(f.function) || f.numbers.iter().any(|n| matches!(n, Given::One(e) if self.has_floating(e)))
            }
            Expression::Number(_) | Expression::Float(_) => false,
        }
    }

    /// A power whose exponent is not an integer literal, which the semantic model makes a product of. Only
    /// GnuCOBOL computes it exactly.
    fn power(&mut self, base: &Expression, exponent: &Expression) -> Result<String> {
        if self.is_forty() {
            return Ok(format!("Functions.fortyPower({}, {})", self.exact(base)?, self.exact(exponent)?));
        }
        if !self.ir.rules.is_exact() {
            return self.no(POWER);
        }
        Ok(format!("Functions.power({}, {})", self.exact(base)?, self.exact(exponent)?))
    }

    /// A `BigDecimal` which has just the decimals that COBOL computes it with,
    /// also those which are zero: how many a quotient has depends on them.
    pub fn exact(&mut self, e: &Expression) -> Result<String> {
        // A quotient of Micro Focus has its digits whatever the decimals are.
        let decimals = decimals_of(e, self.value_decimals).filter(|_| !(self.is_forty() && has_division(e)));
        if let Some(decimals) = decimals {
            let n = self.number(e)?;
            let has_them = match n.literal {
                Some(n) => n.scale == decimals && (decimals == 0 || !n.is_zero()),
                None => (n.kind < Type::Big && decimals == 0) || (is_random(e) && matches!(e, Expression::Function(_))),
            };
            return Ok(if has_them { n.big() } else { format!("{}.setScale({decimals})", n.big()) });
        }
        Ok(match e {
            Expression::Item(_) => self.number(e)?.code,
            Expression::Value(_) if self.value_is_exact => self.number(e)?.code,
            Expression::Negate(e) => format!("{}.negate()", self.exact(e)?),
            Expression::Binary { operator, left, right, .. } => {
                let (a, b) = (self.exact(left)?, self.exact(right)?);
                let b = if *operator == Operator::Divide && self.catches_zero && !is_not_zero(right) { format!("Functions.divisor({b})") } else { b };
                let forty = self.is_forty();
                match operator {
                    _ if forty && *operator != Operator::Divide && *operator != Operator::Power => {
                        let method = [(Operator::Add, "add"), (Operator::Subtract, "subtract"), (Operator::Multiply, "multiply")];
                        let method = method.iter().find(|m| m.0 == *operator).expect("one of them").1;
                        format!("Cobol.forty({a}.{method}({b}))")
                    }
                    Operator::Add => format!("{a}.add({b})"),
                    Operator::Subtract => format!("{a}.subtract({b})"),
                    Operator::Multiply => format!("{a}.multiply({b})"),
                    Operator::Divide if forty => format!("Cobol.fortyQuotient({a}, {b})"),
                    Operator::Divide => format!("Cobol.quotient({a}, {b})"),
                    Operator::Power => self.power(left, right)?,
                }
            }
            // These have just their digits, whatever they are in.
            Expression::Function(f) if is_approximated(f.function) || f.text.is_some() => self.number(e)?.code,
            Expression::Function(f) => {
                let mut all = Vec::new();
                for n in &f.numbers {
                    match n {
                        Given::One(e) => all.push(self.exact(e)?),
                        // What it gives has the decimals of the one which it is.
                        Given::Every(_) => return Ok(self.number(e)?.code),
                    }
                }
                let of = |method: &str| all.iter().cloned().reduce(|a, b| format!("{a}.{method}({b})")).unwrap_or_default();
                match f.function {
                    NumberFunction::Absolute => format!("{}.abs()", all[0]),
                    NumberFunction::Sum if self.is_forty() => all.iter().cloned().reduce(|a, b| format!("Cobol.forty({a}.add({b}))")).unwrap_or_default(),
                    NumberFunction::Sum => of("add"),
                    // If some are the same it is the first of them, as in COBOL.
                    NumberFunction::Maximum => of("max"),
                    NumberFunction::Minimum => of("min"),
                    NumberFunction::Range if self.is_forty() => format!("Cobol.forty({}.subtract({}))", of("max"), of("min")),
                    NumberFunction::Range => format!("{}.subtract({})", of("max"), of("min")),
                    NumberFunction::Remainder => format!("Functions.remainder({}, {})", all[0], all[1]),
                    _ => self.number(e)?.code,
                }
            }
            _ => self.number(e)?.code,
        })
    }

    /// The value which targets with other numbers in them are computed from.
    /// `divides`: by that value, or the value itself.
    pub fn exact_value(&mut self, e: &Expression, divides: bool) -> Result<Option<Num>> {
        self.value_is_exact = false;
        if !self.keeps_digits() || self.value_decimals.is_some() || !(divides || self.has_floating(e)) {
            return Ok(None);
        }
        let n = of_floating(self.exact(e)?);
        self.value_is_exact = true;
        Ok(Some(n))
    }

    /// What a COMP-1 or COMP-2 item gets; `rounded`: at the nearest number, as a receiver of arithmetic or of a MOVE
    /// of Micro Focus (`Floating::put_nearest`).
    pub fn floating(&mut self, e: &Expression, to: &Place, rounded: bool) -> Result<String> {
        let kind = floating_of(to).expect("is in floating point");
        if let Expression::Item(p) = e {
            if let Some(from) = floating_of(p) {
                let path = self.path(p)?;
                let method = if (from, kind) == (Floating::Long, Floating::Short) { "toFloat" } else { "valid" };
                return Ok(format!("Cobol.{method}({path})"));
            }
        }
        let n = self.number(e)?;
        self.floating_num(n, to, rounded)
    }

    /// The floating-point value which `to` gets of the number `n`.
    fn floating_num(&self, n: Num, to: &Place, rounded: bool) -> Result<String> {
        let kind = floating_of(to).expect("is in floating point");
        if let Some(n) = n.literal {
            return match floating_constant(n, kind, rounded) {
                Some(code) => Ok(code),
                None => self.no(format!("a number which is too large for {}", to.name)),
            };
        }
        if n.kind < Type::Big && n.max <= MAX_INTEGER {
            return Ok(n.code);
        }
        let n = if n.kind == Type::Big { n.code } else { n.big() };
        let method = match (kind, rounded) {
            (Floating::Short, false) => "toFloat",
            (_, false) => "toDouble",
            (Floating::Short, true) => "nearestFloat",
            (_, true) => "nearestDouble",
        };
        Ok(format!("Cobol.{method}({n})"))
    }

    /// A number to store with so many decimals.
    pub fn number_for(&mut self, e: &Expression, decimals: u32) -> Result<Num> {
        // A sum, for example, needs all the decimals of a quotient in it.
        self.quotient = Some(decimals).filter(|_| matches!(e, Expression::Binary { operator: Operator::Divide, .. }));
        self.quotient_keeps_sign &= self.quotient.is_some();
        self.number(e)
    }

    /// The same for a statement which computes what `to` gets: [MF] a quotient below zero which is cut to zero keeps its
    /// sign (HRLHLHDPF60RS005), and zero itself has none, whatever item it comes from.
    pub(crate) fn computed_for(&mut self, e: &Expression, decimals: u32, keeps_sign: bool) -> Result<Num> {
        self.quotient_keeps_sign = keeps_sign;
        let n = self.number_for(e, decimals)?;
        // What an `Expression::Value` stands for was computed before.
        Ok(if matches!(e, Expression::Item(_) | Expression::Function(_)) { n.without_sign_of_zero() } else { n })
    }

    /// The result has no more decimals than these.
    pub fn computed(&self, operator: Operator, a: Num, b: Num, decimals: u32) -> Num {
        let negative = a.can_be_negative || b.can_be_negative || operator == Operator::Subtract;
        let (scale, max, whole) = match operator {
            Operator::Power => unreachable!("is refused"),
            Operator::Add | Operator::Subtract => {
                let scale = a.scale.max(b.scale);
                (scale, a.max_at(scale).saturating_add(b.max_at(scale)), a.whole.saturating_add(b.whole))
            }
            Operator::Multiply => (a.scale + b.scale, a.max.saturating_mul(b.max), a.whole.saturating_mul(b.whole)),
            // The divisor has at least a 1 in its last place.
            Operator::Divide => {
                let max = without(a.max.saturating_mul(power(b.scale + decimals)), a.scale);
                (decimals, max, a.whole.saturating_mul(power(b.scale)))
            }
        };
        let are_integers = a.kind.max(b.kind) < Type::Big && scale == 0;
        let is_small = a.kind == Type::Int && b.kind == Type::Int;
        let (kind, max) = if self.wraps && is_small && operator != Operator::Divide {
            (Type::Int, max.min(i32::MAX as u128))
        } else {
            (Type::holding(max).max(a.kind).max(b.kind), max)
        };
        if are_integers && kind < Type::Big {
            let (sign, precedence) = match operator {
                Operator::Add => ('+', ADDITIVE),
                Operator::Subtract => ('-', ADDITIVE),
                Operator::Multiply => ('*', MULTIPLICATIVE),
                Operator::Divide => ('/', MULTIPLICATIVE),
                Operator::Power => unreachable!("is refused"),
            };
            // Otherwise Java would compute it as an int.
            let left = if kind == Type::Long && is_small { format!("(long) {}", a.at(UNARY)) } else { a.at(precedence) };
            let code = format!("{left} {sign} {}", b.at(precedence + 1));
            return Num::new(code, precedence, kind, max, 0, negative);
        }
        let (a, b) = (a.big(), if b.kind == Type::Big && b.literal.is_none() { b.code } else { b.big() });
        let code = match operator {
            Operator::Add => format!("{a}.add({b})"),
            Operator::Subtract => format!("{a}.subtract({b})"),
            Operator::Multiply => format!("{a}.multiply({b})"),
            Operator::Power => unreachable!("is refused"),
            Operator::Divide => format!("{a}.divide({b}, {scale}, RoundingMode.DOWN)"),
        };
        // There are more decimals than in COBOL only with very long numbers.
        Num::new(code, PRIMARY, Type::Big, max, scale, negative).within(whole).with_scale(decimals, false)
    }

    /// [RM] A binary item which keeps what its bytes hold after a size error without ON SIZE ERROR (RM/COBOL LRM pp. 19-20,
    /// `Unchecked::BINARY_BYTES`): the fields here keep the digits of the picture.
    fn keeps_bytes<T>(&self, p: &Place) -> Result<T> {
        self.no(format!("a size error without ON SIZE ERROR in {}, a binary item which keeps what its bytes hold then (RM/COBOL LRM pp. 19-20)", p.name))
    }

    /// A constant which an arithmetic statement without ON SIZE ERROR stores into `p`, if that is
    /// a size error which leaves the value of `p` undefined: the code which ends the run then, as
    /// `statements::check_result` of cobaltite-runtime does (Micro Focus: yaGIFm~isanvDJYFRzN45g).
    fn undefined_constant(&self, literal: Decimal, p: &Place, rounded: bool, kind: Type) -> Option<String> {
        let fault = cobaltite_runtime::statements::check_result(&p.kind, p.size, &literal, rounded, false, self.unchecked).err()?;
        let name = match kind {
            Type::Int => "Int",
            Type::Long => "Long",
            Type::Big => "Big",
        };
        Some(format!("Cobol.undefined{name}({})", quoted(fault.to_string().as_bytes())))
    }

    /// What a number is when it is stored in an item.
    pub fn stored(&mut self, value: Num, p: &Place, rounded: bool) -> Result<String> {
        if let Some(n) = number_of(p).filter(is_scaled) {
            return self.stored_scaled(value, p, n, rounded);
        }
        let (n, kind, max) = self.type_of(p)?;
        self.stored_as(value, p, n, kind, max, rounded)
    }

    /// The same for a number with `P` in its PICTURE: its digits, those of the value times
    /// `10^scale`.
    fn stored_scaled(&mut self, value: Num, p: &Place, n: Number, rounded: bool) -> Result<String> {
        let digits = storage(n);
        let Some((kind, max)) = self.field_type_of(&digits, p) else { return self.no(format!("the PICTURE of {}", p.name)) };
        if let Some(literal) = value.literal {
            if let Some(code) = self.undefined_constant(literal, p, rounded, kind) {
                return Ok(code);
            }
            let mut bytes = vec![0; p.size];
            n.put(&mut bytes, literal, rounded, false);
            // Below for 16 bytes without a sign whose highest bit is set, which are not read.
            if let (Ok(stored), Ok(own)) = (n.get(&bytes), digits.get(&bytes)) {
                if !stored.compare(literal).is_eq() {
                    self.note(format!("{} becomes {} in {}", plain(literal), plain(stored), p.name));
                }
                return Ok(self.constant_with_sign(own, literal, p, kind));
            }
        }
        // An integer loses its last digits by a division, which cuts off as COBOL does.
        if n.scale < 0 && !rounded && value.kind != Type::Big && value.scale == 0 && !(value.can_be_negative && self.keeps_sign(p)) {
            let factor = power(n.scale.unsigned_abs());
            let suffix = if value.kind == Type::Long { "L" } else { "" };
            let code = format!("{} / {factor}{suffix}", value.at(MULTIPLICATIVE));
            let quotient = Num::new(code, MULTIPLICATIVE, value.kind, value.max / factor, 0, value.can_be_negative);
            return self.stored_as(quotient, p, digits, kind, max, rounded);
        }
        self.stored_as(shifted(value, n.scale), p, digits, kind, max, rounded)
    }

    pub(crate) fn stored_as(&mut self, value: Num, p: &Place, n: Number, kind: Type, max: u128, rounded: bool) -> Result<String> {
        if let Some(literal) = value.literal {
            if let Some(code) = self.undefined_constant(literal, p, rounded, kind) {
                return Ok(code);
            }
            let mut bytes = vec![0; p.size];
            n.put(&mut bytes, literal, rounded, false);
            let Ok(stored) = n.get(&bytes) else {
                // Of 16 bytes without a sign the highest bit is set: they are stored, but not read (`Fault::HighestBit`).
                self.note(format!("{} becomes a number of 39 digits in {}, which ends the run where it is used", plain(literal), p.name));
                return Ok(format!("Cobol.lowestBytesUnsigned({}, {}, {})", value.big(), n.scale, p.size));
            };
            if stored.compare(literal).is_eq() {
                return Ok(constant(literal, kind));
            }
            if self.unchecked.undefined_for(&p.kind) == Some(cobaltite_runtime::statements::Undefined::BinaryBytes) {
                return self.keeps_bytes(p);
            }
            self.note(format!("{} becomes {} in {}", plain(literal), plain(stored), p.name));
            return Ok(self.constant_with_sign(stored, literal, p, kind));
        }
        let scale = n.scale as u32;
        let keeps_sign = self.keeps_sign(p) && kind == Type::Big;
        let value = if keeps_sign || !n.signed { value } else { value.without_sign_of_zero() };
        let mut v = if rounded { value.cut(scale, true, keeps_sign) } else { value };
        // COMP-5 of Micro Focus keeps the last bytes of a number with its sign,
        // which one without a sign reads as a large number.
        let is_wrapped = matches!(n.repr, Repr::Wrapped { .. });
        if v.can_be_negative && !n.signed && !is_wrapped {
            self.note(format!("{} has no sign, so a negative number loses it here", p.name));
            v = v.widened();
            v.code = if v.kind == Type::Big { format!("{}.abs()", v.primary()) } else { format!("Math.abs({})", v.code) };
            v.precedence = PRIMARY;
        }
        let largest = v.max_with(scale);
        let overflows = largest > largest_stored(&n, max) || is_wrapped && v.can_be_negative && !n.signed;
        if overflows {
            self.note(format!("{} can lose the first digits of a large number here", p.name));
        }
        if let Some(why) = self.unchecked.undefined_for(&p.kind).filter(|_| overflows) {
            if why == cobaltite_runtime::statements::Undefined::BinaryBytes {
                return self.keeps_bytes(p);
            }
            v = undefined_value(v, why, p, &n);
        }
        if overflows && (is_native(&n) || is_wrapped) {
            return match (v.kind, p.size) {
                _ if n.signed && kind == Type::Big => Ok(format!("Cobol.lowestBytes({}, {scale}, {})", v.big(), p.size)),
                (Type::Int, 4) | (Type::Long, 8) if n.signed => Ok(v.code),
                (Type::Long, 4) if n.signed => Ok(format!("(int) {}", v.at(UNARY))),
                (Type::Int | Type::Long, 1) if n.signed => Ok(format!("(byte) {}", v.at(UNARY))),
                (Type::Int | Type::Long, 2) if n.signed => Ok(format!("(short) {}", v.at(UNARY))),
                // These take the last bits as well, and drop decimals.
                (Type::Big, 4) if n.signed => Ok(format!("{}.intValue()", v.primary())),
                (Type::Big, 8) if n.signed => Ok(format!("{}.longValue()", v.primary())),
                (Type::Big, 1) if n.signed => Ok(format!("(byte) {}.intValue()", v.primary())),
                (Type::Big, 2) if n.signed => Ok(format!("(short) {}.intValue()", v.primary())),
                _ if n.signed => self.no(format!("storing a large number in {}, which is COMP-5", p.name)),
                _ => {
                    let code = format!("Cobol.lowestBytesUnsigned({}, {scale}, {})", v.big(), p.size);
                    Ok(match kind {
                        Type::Int => format!("{code}.intValue()"),
                        Type::Long => format!("{code}.longValue()"),
                        Type::Big => code,
                    })
                }
            };
        }
        if keeps_sign && overflows && v.can_be_negative && v.kind != Type::Big {
            (v.code, v.precedence, v.kind) = (v.big(), PRIMARY, Type::Big);
        }
        if v.kind == Type::Big {
            if overflows {
                // This drops decimals as well.
                v.code = format!("Cobol.truncate({}, {}, {scale})", v.code, n.digits - scale);
            } else if kind == Type::Big {
                v = v.cut(scale, false, keeps_sign);
            }
            return Ok(match kind {
                Type::Int => format!("{}.intValue()", v.primary()),
                Type::Long => format!("{}.longValue()", v.primary()),
                Type::Big => v.code,
            });
        }
        if overflows {
            // It is an integer, whatever the item is.
            let limit = power(n.digits - scale);
            let suffix = if limit > i32::MAX as u128 { "L" } else { "" };
            v.code = format!("{} % {limit}{suffix}", v.at(MULTIPLICATIVE));
            v.precedence = MULTIPLICATIVE;
        }
        Ok(match (v.kind, kind) {
            (_, Type::Big) => v.big(),
            (Type::Long, Type::Int) => format!("(int) {}", v.at(UNARY)),
            _ => v.code,
        })
    }

    /// What `p` gets of a literal: [MF] zero has the sign of a negative one (HRLHLHDPF60RS005).
    fn constant_with_sign(&self, stored: Decimal, literal: Decimal, p: &Place, kind: Type) -> String {
        match literal.value < 0 && stored.is_zero() && kind == Type::Big && self.keeps_sign(p) {
            true => format!("new Cobol.NegativeZero({})", stored.scale.max(0)),
            false => constant(stored, kind),
        }
    }

    /// [GC] The store of one integer (design/move-arithmetic.md): rule 1 in the bits of the receiver, which this gives as the
    /// code of its value; rule 2 as the sum with a signed 32-bit amount, as a number which the usual store takes.
    fn rule_value(&mut self, to: &Place, e: &Expression) -> Result<Option<RuleValue>> {
        let Expression::Binary { operator: op @ (Operator::Add | Operator::Subtract), left, right, .. } = e else { return Ok(None) };
        let Some(n) = number_of(to).filter(|n| !is_scaled(n)) else { return Ok(None) };
        let is_packed = matches!(n.repr, Repr::Packed | Repr::UnsignedPacked);
        let is_binary = matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. });
        let holds_bytes = matches!(n.repr, Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. });
        let steps = self.unchecked.steps();
        let rule1 = n.scale == 0 && (holds_bytes || steps && is_binary);
        if steps && !rule1 {
            return Ok(None);
        }
        if !rule1 && (n.scale < 0 || matches!(n.repr, Repr::Binary | Repr::Wrapped { .. }) || is_packed && n.digits as i32 - n.scale.max(0) >= 10) {
            return Ok(None);
        }
        let Expression::Item(l) = &**left else { return Ok(None) };
        if l.item_entry() != to.item_entry() || l.address != to.address || l.part.is_some() {
            return Ok(None);
        }
        let present = self.number(left)?;
        let mut operand = match &**right {
            Expression::Value(_) => self.value.clone().expect("a value in a target"),
            other => self.number(other)?,
        };
        let cast = match &**right {
            Expression::Value(_) => self.value_unsigned4,
            other => self.has_unsigned_4byte(other),
        };
        if cast {
            operand = cast_i32_num(operand);
        }
        let result = self.computed(*op, present, operand, u32::MAX);
        if !rule1 {
            return Ok(Some(RuleValue::Num(result)));
        }
        let field = self.field_type_of(&n, to).map_or(Type::Big, |t| t.0);
        let code = if n.signed {
            match to.size {
                1 => format!("(byte) {}", result.at(UNARY)),
                2 => format!("(short) {}", result.at(UNARY)),
                4 => match result.kind {
                    Type::Big => format!("{}.intValue()", result.primary()),
                    Type::Int => result.code,
                    Type::Long => format!("(int) {}", result.at(UNARY)),
                },
                _ => match result.kind {
                    Type::Big => format!("{}.longValue()", result.primary()),
                    Type::Long => result.code,
                    Type::Int => format!("(long) {}", result.at(UNARY)),
                },
            }
        } else {
            let unsigned = format!("Cobol.lowestBytesUnsigned({}, 0, {})", result.big(), to.size);
            match field {
                Type::Int => format!("{unsigned}.intValue()"),
                Type::Long => format!("{unsigned}.longValue()"),
                Type::Big => unsigned,
            }
        };
        Ok(Some(RuleValue::Bits(code)))
    }

    /// [GC] Whether the rules of one integer apply to a store into `to`: GnuCOBOL, one integer, without ROUNDED or a phrase
    /// for size errors, and not a checked store.
    fn one_integer_rules(&self, rounded: bool) -> bool {
        self.ir.unused_half == UnusedHalf::LeftOut && self.unchecked.adds_small() && !rounded && !self.unchecked.reports() && !self.is_checked
    }

    /// [GC] Whether an expression has an item of 4 bytes without a sign: as an operand of one integer it counts as a signed
    /// number of 32 bits.
    pub(crate) fn has_unsigned_4byte(&self, e: &Expression) -> bool {
        match e {
            Expression::Item(p) => number_of(p).is_some_and(|n| {
                !n.signed
                    && n.scale == 0
                    && p.size == 4
                    && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. })
            }),
            Expression::Negate(e) => self.has_unsigned_4byte(e),
            Expression::Binary { left, right, .. } => self.has_unsigned_4byte(left) || self.has_unsigned_4byte(right),
            _ => false,
        }
    }

    /// `to = value`, or a shorter way to write that.
    pub fn assignment(&mut self, to: &Place, e: &Expression, rounded: bool) -> Result<String> {
        let asks = std::mem::take(&mut self.asks_sign_of_zero);
        if has_hexadecimal_floats(&self.ir.rules) && (e.is_float() || to.is_float()) {
            return self.store_hexadecimal(e, to);
        }
        let target = self.path(to)?;
        if floating_of(to).is_some() {
            if self.one_integer_rules(rounded) {
                if let Expression::Binary { operator: op @ (Operator::Add | Operator::Subtract), left, right, .. } = e {
                    if matches!(&**right, Expression::Value(_)) {
                        if self.value_unsigned4 {
                            let before = self.value.take();
                            if let Some(v) = before.clone() {
                                self.value = Some(cast_i32_num(v));
                            }
                            let out = self.floating(e, to, rounded);
                            self.value = before;
                            return out.map(|code| assigned(&target, &code));
                        }
                    } else if self.has_unsigned_4byte(right) {
                        let a = self.number(left)?;
                        let b = cast_i32_num(self.number(right)?);
                        let result = self.computed(*op, a, b, u32::MAX);
                        return Ok(assigned(&target, &self.floating_num(result, to, rounded)?));
                    }
                }
            }
            return Ok(assigned(&target, &self.floating(e, to, rounded)?));
        }
        if number_of(to).is_none() {
            let decimals = self.program.items[description_of(self.program, to.item.expect("an edited item"))].picture.as_ref().map_or(0, |p| p.scale);
            if rounded && decimals < 0 {
                return self.no(format!("ROUNDED for {}, which has P in its picture", to.name));
            }
            let keeps_sign = self.keeps_sign(to);
            let value = self.computed_for(e, decimals.max(0) as u32 + rounded as u32, keeps_sign)?;
            let value = if rounded { value.cut(decimals.max(0) as u32, true, keeps_sign) } else { value };
            return Ok(assigned(&target, &self.edited(value, to)));
        }
        let sum = match e {
            Expression::Binary { operator: Operator::Add, left, right, .. } => Some(('+', left, right)),
            Expression::Binary { operator: Operator::Subtract, left, right, .. } => Some(('-', left, right)),
            _ => None,
        };
        // As the result of a sum is the same in this case.
        let is_simple = |e: &Expression| !matches!(e, Expression::Binary { .. } | Expression::Negate(_));
        let (n, kind) = match number_of(to).filter(is_scaled) {
            Some(n) => (n, self.field_type_of(&storage(n), to).map_or(Type::Big, |t| t.0)),
            None => self.type_of(to).map(|(n, kind, _)| (n, kind))?,
        };
        let decimals = n.scale.max(0) as u32 + rounded as u32;
        self.wraps = is_native(&n)
            && n.signed
            && n.scale == 0
            && to.size == 4
            // Not where a sum beyond the bytes ends the run, which needs the whole sum.
            && self.unchecked.undefined_for(&to.kind).is_none()
            && sum.is_some_and(|(_, left, right)| is_simple(left) && is_simple(right));
        let keeps_sign = self.keeps_sign(to);
        let rules = self.one_integer_rules(rounded);
        let rule = if rules { self.rule_value(to, e)? } else { None };
        let value = match rule {
            Some(RuleValue::Bits(code)) => {
                self.wraps = false;
                return Ok(assigned(&target, &code));
            }
            Some(RuleValue::Num(value)) => {
                self.wraps = false;
                value
            }
            None => {
                let value = self.computed_for(e, decimals, keeps_sign);
                self.wraps = false;
                value?
            }
        };
        if let Some(code) = self.added_with_half(&value, to, rounded)? {
            return Ok(code);
        }
        let value = self.added_with_p(value, to)?;
        let whole = value.code.clone();
        let code = self.stored(value, to, rounded)?;
        let code = self.with_sign_asked(code, to, asks);
        let is_field = !to.item.is_some_and(|i| self.is_accessor(i));
        if let Some((sign, left, right)) = sum.filter(|_| !self.unchecked.adds_small() && is_field && kind != Type::Big && code == whole) {
            if let Expression::Item(p) = &**left {
                // A read of an index of each call which is not SET tells: `x++` would leave that out.
                let tells = self.quiet_index == 0 && self.unset_index_set(p).is_some();
                if p.part.is_none() && !tells && self.path(p)? == target {
                    let more = self.number(right)?;
                    let is_one = literal(right) == Some(1) || more.literal.and_then(Decimal::to_integer) == Some(1);
                    let update = if is_one { format!("{sign}{sign}") } else { format!(" {sign}= {}", more.code) };
                    return Ok(target + &update);
                }
            }
        }
        Ok(assigned(&target, &code))
    }
}

/// The value `v` for the item `p` of the number `n`, which ends the run if it has a size error, whose
/// value is then undefined for `why` (Micro Focus: yaGIFm~isanvDJYFRzN45g): as `Number::cuts` of
/// cobaltite-runtime, more digits before the point than the picture has, or for items which keep
/// what fits their bytes (NOTRUNC, COMP-5, COMP-X) a value beyond those.
fn undefined_value(mut v: Num, why: cobaltite_runtime::statements::Undefined, p: &Place, n: &Number) -> Num {
    let text = quoted(cobaltite_runtime::Fault::Undefined(why).to_string().as_bytes());
    let scale = n.scale.max(0);
    v.code = match why {
        cobaltite_runtime::statements::Undefined::Bytes => {
            let is_wrapped = matches!(n.repr, Repr::Wrapped { .. });
            format!("Cobol.undefinedBytes({}, {scale}, {}, {}, {is_wrapped}, {}, {text})", v.code, p.size, n.signed, n.digits)
        }
        _ => format!("Cobol.undefined({}, {}, {text})", v.code, n.digits as i32 - scale),
    };
    v.precedence = PRIMARY;
    v
}

/// Whether there is a division in it, also by a literal.
fn has_division(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => has_division(e),
        Expression::Binary { operator: Operator::Divide, .. } => true,
        Expression::Binary { left, right, .. } => has_division(left) || has_division(right),
        Expression::Function(f) => f.numbers.iter().any(|n| matches!(n, Given::One(e) if has_division(e))),
        _ => false,
    }
}
