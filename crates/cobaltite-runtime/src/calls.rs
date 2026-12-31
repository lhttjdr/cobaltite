//! Intrinsic functions, once their arguments were found: shared by the interpreter
//! (`cobaltite-interp`) and compiled programs (`cobaltite-native`). The caller finds the
//! arguments in the order which `cobaltite_ir::NumberCall::steps` and the like tell, and gives
//! what a function needs besides them with [`Surroundings`].

use std::cell::Cell;
use std::cmp::Ordering;

use cobaltite_rules::{Precision, RunRules};
use serde::{Deserialize, Serialize};

use crate::charset;
use crate::functions::{self, Now};
use crate::statements::Wrong;
use crate::{
    change_case, characters_of_national, compare, display_as, display_computed, national, reverse, Arithmetic, Collation,
    DateTimeFormat, Decimal, Elementary, Exact, Fault, Floating, Form, Forty, Kind, Source, Style, MAX_DIGITS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextFunction {
    CurrentDate,
    WhenCompiled,
    /// The special register WHEN-COMPILED of RM/COBOL, as its default OSVS has it: "hh.mm.ssMmm dd,
    /// yyyy", such as "15.21.39Apr 23, 2008" (p. 334 of the User's Guide of RM/COBOL 12).
    CompiledAt,
    /// The special register CURRENT-DATE of Micro Focus, MM/DD/YY (HRLHLHCLANU020), or DD/MM/YY (HRCDRHCDIR2C).
    DateRegister { day_first: bool },
    /// Converts characters to national ones.
    NationalOf,
    /// The other way round.
    DisplayOf,
    /// The last exception, and the last file with its status if that was the reason.
    ExceptionStatus,
    ExceptionFile,
    /// The names of this program and of the one which called it.
    ModuleId,
    ModuleCaller,
    /// When this program was compiled, as numbers and for reading.
    ModuleDate,
    ModuleTime,
    ModuleFormatted,
    /// The one with this number in the collating sequence, from 1 on.
    Character,
    /// All arguments after each other.
    Concatenate,
    /// Has a text, and then pairs of what to replace and by what.
    Substitute { any_case: bool },
    UpperCase,
    LowerCase,
    Reverse,
    /// The bytes as digits, HEX-OF and BIT-OF, and the other way round.
    Hexadecimal,
    Bits,
    OfHexadecimal,
    OfBits,
    /// [MF] A bitwise operator of two boolean values, as characters 0 and 1. The shorter one has zeros after it: whether one can
    /// be shorter was decided before (UDT070).
    Boolean(BitOperator),
    /// [MF] BOOLEAN-OF-INTEGER: the low-order bits of the first number, as many as the second one tells (HRLHLHPDF910).
    /// `zero`: whether the first can be 0 (UDT071).
    BooleanOfInteger { zero: bool },
    /// A date, a time or both.
    Formatted(DateTimeFormat),
    /// Takes away spaces on these sides. It can leave nothing.
    Trim { start: bool, end: bool },
    /// Of ACUCOBOL-GT, with a second argument: takes away the first character of it at the start and
    /// at the end (the TRIM Function, Appendix F of extend 11.0). It can leave nothing.
    TrimCharacter,
    /// [GC] The bytes of a COMP-5 number without a sign as its digits: `digits` of them, cut when `truncate`.
    NativeDigits { digits: u32, truncate: bool, is_little: bool },
    /// The first one of the largest, or of the smallest.
    Maximum,
    Minimum,
    /// For GnuCOBOL, how DISPLAY shows what a function of numbers gives. Here
    /// the number itself.
    ShownNumber,
    /// The argument with the number, where they count from 1, or the median of
    /// them. And the argument without a minus. These are shown as that argument
    /// is.
    ShownArgument,
    ShownAbsolute,
    /// For NOZWB of IBM: a signed zoned integer as DISPLAY shows it, with its sign
    /// in a digit.
    AsStored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NumberFunction {
    /// In bytes.
    Length,
    /// In characters of 2 bytes.
    NationalLength,
    Ord,
    /// `comma`: with DECIMAL-POINT IS COMMA, as in the three below.
    Numval { comma: bool },
    NumvalError { comma: bool },
    /// With an exponent.
    NumvalFloat { comma: bool },
    NumvalFloatError { comma: bool },
    /// Without spaces at the end.
    StoredLength,
    /// [MF] INTEGER-OF-BOOLEAN, of the characters 0 and 1 (HRLHLHPDF911).
    OfBoolean,
    /// Of a date, or a time, in this format.
    IntegerOfFormatted(DateTimeFormat),
    SecondsOfFormatted(DateTimeFormat),
    FormattedError(DateTimeFormat),
    Absolute,
    Integer,
    IntegerPart,
    Modulo,
    Remainder,
    /// [MF] No function of COBOL: B-AND and the like in an arithmetic expression, of two integers without a sign. A third
    /// number is the largest value of the largest item used, where an operand can be above it.
    Bits(BitOperator),
    /// No function of COBOL: a start or length of reference modification which may be no integer.
    Position(PositionRule),
    Maximum,
    Minimum,
    PlaceOfMaximum,
    PlaceOfMinimum,
    Sum,
    Range,
    Factorial,
    IntegerOfDate,
    DateOfInteger,
    IntegerOfDay,
    DayOfInteger,
    DateError,
    DayError,
    /// Of a number which begins with a year of two digits. `rest` is 10000 if
    /// MMDD follows, and 1 for nothing.
    FullYear { rest: u32 },
    Sign,
    FractionPart,
    Elementary(Elementary),
    Pi,
    Mean,
    Median,
    Midrange,
    Variance,
    StandardDeviation,
    Annuity,
    PresentValue,
    /// With the seed, or without.
    Random,
    /// Since midnight.
    Seconds,
    /// A date, and seconds as the decimals.
    CombinedDateTime,
}

impl NumberFunction {
    /// Others tell the result exactly.
    pub fn is_approximate(self) -> bool {
        use NumberFunction::*;
        matches!(
            self,
            Elementary(_) | Pi | Mean | Median | Midrange | Variance | StandardDeviation | Annuity | PresentValue | Random
                | NumvalFloat { .. }
        )
    }

    /// The thirteen functions which give a decimal result of 39 digits with ARITHMETIC"MF"
    /// (HRLHLHCLANU038, pzm1742953020927): the five elementary functions which are not trigonometric, MEAN,
    /// MEDIAN, MIDRANGE, VARIANCE, STANDARD-DEVIATION, ANNUITY, PRESENT-VALUE and RANDOM.
    pub fn is_approximate_decimal(self) -> bool {
        use NumberFunction::*;
        matches!(
            self,
            Elementary(
                crate::Elementary::SquareRoot
                    | crate::Elementary::Exponential
                    | crate::Elementary::PowerOfTen
                    | crate::Elementary::Logarithm
                    | crate::Elementary::DecimalLogarithm
            ) | Mean
                | Median
                | Midrange
                | Variance
                | StandardDeviation
                | Annuity
                | PresentValue
                | Random
        )
    }

    /// Those of them whose accuracy or numbers no page tells: the point UAR012 (the other three are MEAN,
    /// MEDIAN and MIDRANGE, which their pages define).
    pub fn is_untold_approximation(self) -> bool {
        self.is_approximate_decimal()
            && !matches!(self, NumberFunction::Mean | NumberFunction::Median | NumberFunction::Midrange)
    }

    /// The six whose result for Micro Focus is COMP-2 (HRLHLHCLANU038, pzm1742953020927).
    pub fn is_trigonometric(self) -> bool {
        use NumberFunction::*;
        matches!(
            self,
            Elementary(
                crate::Elementary::Sine
                    | crate::Elementary::Cosine
                    | crate::Elementary::Tangent
                    | crate::Elementary::ArcSine
                    | crate::Elementary::ArcCosine
                    | crate::Elementary::ArcTangent
            )
        )
    }

    /// One of those which IBM always has in floating point. NUMVAL and NUMVAL-C are
    /// among them, though their text tells the number exactly: they "return long (64-bit)
    /// floating-point values" ("Converting to numbers (NUMVAL, NUMVAL-C, NUMVAL-F)", page
    /// 115 of the Programming Guide of Enterprise COBOL 6.4; "a floating-point
    /// approximation", page 605 of its Language Reference).
    pub fn is_float(self) -> bool {
        self.is_approximate() || matches!(self, NumberFunction::Numval { .. })
    }

    /// One whose result is in floating point if an argument is.
    pub fn is_mixed(self) -> bool {
        use NumberFunction::*;
        matches!(self, Absolute | FractionPart | Remainder | Maximum | Minimum | Sum | Range)
    }
}

/// [MF] The bitwise operators of two operands (HRLHLPDF603S002). B-NOT is an exclusive OR with all bits of its item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BitOperator {
    And,
    Or,
    ExclusiveOr,
}

/// What becomes of a start or length of reference modification which is no integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionRule {
    /// The run stops there.
    Whole,
    /// The same, as the point UAR024.
    WholeOrNotTold,
    /// It is rounded; one which ends in exactly .5 is the point UAR023.
    Nearest,
}

/// Why a start or length which is no integer ends the run, or for `Nearest` one which ends in exactly .5. `VALUE` stands where its value
/// goes; the Java translation throws the same text.
pub fn position_text(rule: PositionRule, policy: &cobaltite_rules::unspecified::Policy) -> String {
    use cobaltite_rules::unspecified::{registry, Decision};
    let (decision, place) = match rule {
        PositionRule::Whole => return "a start or length of reference modification is VALUE, and has to be an integer (ANSI X3.23-1985, IV-23, general rule 4)".into(),
        PositionRule::WholeOrNotTold => (registry().decide("UAR024", policy), "not supported: a start or length of reference modification which is VALUE, as it has to be an integer and no page tells what becomes of another (RM/COBOL Language Reference 12, PDF p. 199)"),
        PositionRule::Nearest => (registry().decide("UAR023", policy), "not supported: a start or length of reference modification which is VALUE in floating point, as no page tells whether it is rounded up or down (Enterprise COBOL Programming Guide 6.4, p. 110)"),
    };
    match decision {
        Decision::Refuse(r) => r.with(place),
        // Neither has a value.
        Decision::Accept { value, .. } => format!("internal error: this point accepts {value}, which is not done here; {place}"),
    }
}

/// A number which is no integer as a message shows it: rounded to 15 digits, as many as a COMP-2 item has for certain, or cut to them
/// where it would look like an integer (4.99999999999999). `Cobol.position` of the Java runtime does the same.
fn position_shown(n: &Exact) -> String {
    let rounded = shown_with_15_digits(n, true);
    if rounded.contains('.') { rounded } else { shown_with_15_digits(n, false) }
}

fn shown_with_15_digits(n: &Exact, rounds: bool) -> String {
    let (value, scale) = n.parts();
    let all = value.to_string();
    let digits = all.trim_start_matches('-');
    let mut scale = scale as i64;
    let mut digits: Vec<u8> = digits.bytes().map(|b| b - b'0').collect();
    if digits.len() > 15 {
        scale -= digits.len() as i64 - 15;
        let is_up = rounds && digits[15] >= 5;
        digits.truncate(15);
        if is_up {
            let mut i = digits.len();
            while i > 0 && digits[i - 1] == 9 {
                digits[i - 1] = 0;
                i -= 1;
            }
            if i == 0 { digits.insert(0, 1) } else { digits[i - 1] += 1 }
        }
    }
    while scale > 0 && digits.last() == Some(&0) {
        digits.pop();
        scale -= 1;
    }
    let mut text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    if scale < 0 {
        text += &"0".repeat(-scale as usize);
    } else if scale > 0 {
        let width = scale as usize + 1;
        text = format!("{text:0>width$}");
        text.insert(text.len() - scale as usize, '.');
    }
    if all.starts_with('-') { format!("-{text}") } else { text }
}

impl BitOperator {
    fn apply(self, a: i128, b: i128) -> i128 {
        match self {
            BitOperator::And => a & b,
            BitOperator::Or => a | b,
            BitOperator::ExclusiveOr => a ^ b,
        }
    }

    /// No result is larger, of operands which are not larger than these.
    pub fn largest(self, a: u128, b: u128) -> u128 {
        match (self, a.max(b)) {
            (BitOperator::And, _) => a.min(b),
            (_, 0) => 0,
            (_, most) => u128::MAX >> most.leading_zeros(),
        }
    }
}

/// [MF] Why an operand of a bitwise operator which was computed and is below zero is refused (UAR016); the Java translation
/// throws the same text.
pub fn negative_bits_text(policy: &cobaltite_rules::unspecified::Policy) -> String {
    use cobaltite_rules::unspecified::{registry, Decision};
    let place = "not supported: a negative number as an operand of a bitwise operator, as no page tells whether the item which it is moved to has a sign (HRLHLPDF603S002)";
    match registry().decide("UAR016", policy) {
        Decision::Refuse(r) => r.with(place),
        // UAR016 has no value, so no level accepts it: a value recorded for it later needs its reading here first.
        Decision::Accept { value, .. } => format!("internal error: UAR016 accepts {value}, which is not done here; {place}"),
    }
}

/// [MF] The most positions which a boolean item has (HRLHLHPDF40G).
pub const MOST_POSITIONS: i128 = 64;

/// [MF] Why BOOLEAN-OF-INTEGER of 0 is refused where the policy does not accept it (UDT071); the Java translation throws the same
/// text.
pub fn boolean_of_zero_text(policy: &cobaltite_rules::unspecified::Policy) -> String {
    use cobaltite_rules::unspecified::{registry, Decision};
    let place = BOOLEAN_OF_ZERO;
    match registry().decide("UDT071", policy) {
        Decision::Refuse(r) => r.with(place),
        // Where it is accepted, the function is lowered with `zero`.
        Decision::Accept { value, .. } => format!("internal error: UDT071 accepts {value}, which the program was not translated with; {place}"),
    }
}

/// The place of UDT071.
pub const BOOLEAN_OF_ZERO: &str = "not supported: BOOLEAN-OF-INTEGER of 0";

/// [MF] BOOLEAN-OF-INTEGER, "with zero filling or truncation on the left" (HRLHLHPDF910).
fn boolean_of_integer(value: i128, positions: i128, zero: bool) -> Result<Vec<u8>, Wrong> {
    if value < 0 {
        return Err(Wrong::Text(format!("argument-1 of BOOLEAN-OF-INTEGER is {value}, and has to be a positive integer (HRLHLHPDF910)")));
    }
    if value == 0 && !zero {
        return Err(Wrong::Text(crate::running::with_policy(&cobaltite_rules::unspecified::Policy::default(), boolean_of_zero_text)));
    }
    if positions < 1 {
        return Err(Wrong::Text(format!("argument-2 of BOOLEAN-OF-INTEGER is {positions}, and has to be a positive nonzero integer (HRLHLHPDF910)")));
    }
    if positions > MOST_POSITIONS {
        return Err(Wrong::Text(format!("argument-2 of BOOLEAN-OF-INTEGER is {positions}, and a boolean item has {MOST_POSITIONS} positions at most (HRLHLHPDF40G)")));
    }
    Ok((0..positions).rev().map(|at| if value >> at & 1 == 1 { b'1' } else { b'0' }).collect())
}

/// [MF] A bitwise operator of the characters 0 and 1. The shorter operand has zeros after it.
fn boolean(operator: BitOperator, a: &[u8], b: &[u8]) -> Vec<u8> {
    let is_one = |text: &[u8], i: usize| i128::from(text.get(i) == Some(&b'1'));
    (0..a.len().max(b.len())).map(|i| b'0' + operator.apply(is_one(a, i), is_one(b, i)) as u8).collect()
}

/// [MF] Why a computed value which the largest item used has no room for is refused (UAR017); the Java translation throws the same
/// text.
pub fn bits_beyond_text(policy: &cobaltite_rules::unspecified::Policy) -> String {
    use cobaltite_rules::unspecified::{registry, Decision};
    let place = "not supported: a computed value in a bitwise operation which is larger than the largest item used, as the result has the size of that item, and no page tells whether the higher bits are lost (HRLHLPDF603S002)";
    match registry().decide("UAR017", policy) {
        Decision::Refuse(r) => r.with(place),
        // UAR017 has no value either.
        Decision::Accept { value, .. } => format!("internal error: UAR017 accepts {value}, which is not done here; {place}"),
    }
}

/// [MF] An operand of a bitwise operator with more than 127 bits; `Cobol.bits` has the same text.
const TOO_MANY_BITS: &str = "not supported: a number of more than 127 bits as an operand of a bitwise operator";

/// What functions get from where they are called.
pub trait Surroundings {
    fn rules(&self) -> &RunRules;
    /// PROGRAM COLLATING SEQUENCE.
    fn collation(&self) -> Option<&Collation>;
    /// The date and time now.
    fn time(&self) -> Result<Now, Wrong>;
    /// When the run started, which is when the programs were compiled.
    fn started(&self) -> Result<Now, Wrong>;
    /// The state of RANDOM.
    fn random(&self) -> &Cell<u64>;
    /// MODULE-ID, or MODULE-CALLER-ID with `caller`.
    fn module(&self, caller: bool) -> Vec<u8>;
    /// EXCEPTION-STATUS, or EXCEPTION-FILE with `file`.
    fn exception(&self, file: bool) -> Result<Vec<u8>, Wrong>;
}

/// `-0.5`
pub fn written(n: Decimal) -> String {
    let scale = n.scale.max(0) as usize;
    let digits = format!("{:0>width$}", n.rescaled(scale as i32, false).magnitude(), width = scale + 1);
    let (before, after) = digits.split_at(digits.len() - scale);
    let (sign, point) = (if n.is_negative() { "-" } else { "" }, if scale > 0 { "." } else { "" });
    format!("{sign}{before}{point}{after}")
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Which one is the first of the largest, or of the smallest.
pub fn place_of_text(texts: &[Vec<u8>], is_national: bool, order: Ordering, collation: Option<&Collation>) -> Result<usize, Wrong> {
    let source = |i: usize| if is_national { Source::National(&texts[i]) } else { Source::Text(&texts[i]) };
    let mut best = 0;
    for i in 1..texts.len() {
        if compare(source(i), source(best), collation)? == order {
            best = i;
        }
    }
    // [MF] With NATIVE"EBCDIC" the result is certain if it is by every place which the pages leave open: else UDI084.
    if let Some(order) = collation.filter(|c| c.is_native()) {
        for i in (0..texts.len()).filter(|i| *i != best) {
            if let Some(pair) = crate::moves::compare_and_tell(source(i), source(best), collation)?.1 {
                order.ask(pair).map_err(|told| Wrong::Text(crate::collation::no_place_text(told)))?;
            }
        }
    }
    Ok(best)
}

/// That of NUMVAL-C and TEST-NUMVAL-C, the last of the texts. Nothing stands for none at all.
/// With EBCDIC it is given as ASCII, as [`number_function`] reads the text so.
pub fn currency_sign(rules: &RunRules, sign: Option<Vec<u8>>) -> Result<Option<Vec<u8>>, Wrong> {
    let Some(sign) = sign else { return Ok(None) };
    let sign = charset::to_ascii_bytes(&sign);
    // GnuCOBOL does not care for spaces around it.
    let start = if !rules.is_limited() { sign.iter().position(|b| *b != b' ').unwrap_or(sign.len()) } else { 0 };
    let end = if !rules.is_limited() { sign.iter().rposition(|b| *b != b' ').map_or(start, |i| i + 1) } else { sign.len() };
    let sign = &sign[start..end];
    let is_wrong = |b: &u8| b.is_ascii_digit() || b"+-.,".contains(b);
    if sign.first() == Some(&b' ') || sign.last() == Some(&b' ') || sign.iter().any(is_wrong) {
        return Err(Wrong::Text(format!("{:?} cannot be a currency sign", String::from_utf8_lossy(sign))));
    }
    Ok(Some(sign.to_vec()))
}

/// How many digits NUMVAL-F can take.
fn digits_of_numval(rules: &RunRules) -> usize {
    if !rules.is_limited() { 38 } else { rules.max_digits as usize }
}

/// How DISPLAY shows `value`, which the function `inner` gave, for GnuCOBOL.
pub fn shown_number(style: Style, value: &Exact, inner: Option<NumberFunction>) -> Result<Vec<u8>, Wrong> {
    if inner == Some(NumberFunction::Random) {
        let mut bytes = [0; 8];
        Floating::Long.put(&mut bytes, value)?;
        return Ok(display_as(style, &Kind::Floating(Floating::Long), &bytes)?);
    }
    let digits = match inner {
        Some(NumberFunction::DateOfInteger) => Some(8),
        Some(NumberFunction::DayOfInteger) => Some(7),
        _ => None,
    };
    Ok(display_computed(style, value, digits))
}

/// The arguments of a function which gives characters, as the caller found them.
#[derive(Debug, Default)]
pub struct TextArguments {
    /// The characters of each argument, and of each one which the subscript ALL stands for.
    pub texts: Vec<Vec<u8>>,
    /// The number of CHAR; the date and the offset of FORMATTED-DATETIME and the like.
    pub integers: Vec<i128>,
    /// Their seconds, if there are numbers.
    pub seconds: Option<Option<Decimal>>,
}

/// A function which gives characters, but not one of `ShownNumber`, `ShownArgument`,
/// `ShownAbsolute` and `AsStored`; and without reference modification.
///
/// With EBCDIC (8.11 of prnals) it works on the same ASCII characters, and gives EBCDIC ones,
/// but for the bytes themselves: MAX and MIN compare them, CHAR gives one, HEX-OF and BIT-OF show
/// them, and HEX-TO-CHAR and BIT-TO-CHAR give them.
pub fn text_function(s: &dyn Surroundings, function: TextFunction, is_national: bool, a: TextArguments) -> Result<Vec<u8>, Wrong> {
    use TextFunction::*;
    if !charset::ebcdic() || is_national {
        return text_function_of(s, function, is_national, a);
    }
    let (views, converts) = match function {
        Maximum | Minimum | Character => (false, false),
        Hexadecimal | Bits => (false, true),
        OfHexadecimal | OfBits => (true, false),
        _ => (true, true),
    };
    let texts = if views { a.texts.iter().map(|t| charset::ascii_view(t)).collect() } else { a.texts };
    let a = TextArguments { texts, ..a };
    let text = if views || converts { charset::as_ascii(|| text_function_of(s, function, is_national, a))? } else { text_function_of(s, function, is_national, a)? };
    Ok(if converts { charset::from_ascii_view(&text) } else { text })
}

fn text_function_of(s: &dyn Surroundings, function: TextFunction, is_national: bool, a: TextArguments) -> Result<Vec<u8>, Wrong> {
    use TextFunction::{ShownAbsolute, ShownArgument, ShownNumber};
    let mut all = a.texts;
    if matches!(function, TextFunction::Maximum | TextFunction::Minimum) {
        let order = if function == TextFunction::Maximum { Ordering::Greater } else { Ordering::Less };
        let best = place_of_text(&all, is_national, order, s.collation())?;
        all = vec![all.swap_remove(best)];
    }
    let mut texts = all.into_iter();
    let mut text = texts.next().unwrap_or_default();
    match function {
        TextFunction::CurrentDate => text = s.time()?.text().into_bytes(),
        // It was just before it started.
        TextFunction::WhenCompiled => text = s.started()?.text().into_bytes(),
        TextFunction::CompiledAt => {
            let at = s.started()?;
            let month = MONTHS[at.month as usize - 1];
            text = format!("{:02}.{:02}.{:02}{month} {:02}, {:04}", at.hour, at.minute, at.second, at.day, at.year).into_bytes();
        }
        TextFunction::DateRegister { day_first } => {
            let now = s.time()?;
            let (first, second) = if day_first { (now.day, now.month) } else { (now.month, now.day) };
            text = format!("{first:02}/{second:02}/{:02}", now.year.rem_euclid(100)).into_bytes();
        }
        TextFunction::ExceptionStatus => text = s.exception(false)?,
        TextFunction::ExceptionFile => text = s.exception(true)?,
        TextFunction::ModuleId => text = s.module(false),
        // The first program has none.
        TextFunction::ModuleCaller => text = s.module(true),
        TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted => {
            let now = s.started()?;
            let day = || format!("{} {:02} {:04}", MONTHS[now.month as usize - 1], now.day, now.year);
            text = match function {
                TextFunction::ModuleDate => format!("{:08}", now.date()),
                TextFunction::ModuleTime => format!("{:02}{:02}{:02}", now.hour, now.minute, now.second),
                _ => format!("{} {:02}:{:02}:{:02}", day(), now.hour, now.minute, now.second),
            }
            .into_bytes();
        }
        TextFunction::Character => {
            let n = a.integers[0];
            let place = u8::try_from(n - 1).ok();
            let byte = match s.collation().filter(|_| s.rules().numbers_by_collation) {
                Some(order) => place.and_then(|p| order.character(p as usize)),
                None => place,
            };
            match byte {
                Some(byte) => {
                    // [MF] NATIVE"EBCDIC": no page tells which byte has this place.
                    if s.collation().is_some_and(|order| s.rules().numbers_by_collation && !order.has_place(byte)) {
                        crate::collation::accepted().map_err(|_| Wrong::Text(crate::collation::no_char_text(n)))?;
                    }
                    text.push(byte);
                }
                None => return Err(Wrong::Text(format!("{n} is not a valid argument of the function"))),
            }
        }
        TextFunction::NationalOf => text = national(&text)?,
        TextFunction::DisplayOf => text = characters_of_national(&text)?,
        TextFunction::UpperCase | TextFunction::LowerCase if is_national => {
            text = change_case(&text, function == TextFunction::UpperCase);
        }
        TextFunction::Reverse if is_national => text = reverse(&text)?,
        TextFunction::Trim { start, end } if is_national => {
            let is_text = |c: &[u8]| c != [0, b' '];
            let all = text.len() / 2;
            let first = if start { text.chunks(2).position(is_text).unwrap_or(all) } else { 0 };
            let last = if end { text.chunks(2).rposition(is_text).map_or(0, |i| i + 1) } else { all };
            text = text.get(2 * first..2 * last).unwrap_or_default().to_vec();
        }
        TextFunction::Concatenate => texts.for_each(|t| text.extend(t)),
        TextFunction::Substitute { any_case } => {
            let mut pairs = Vec::new();
            while let (Some(old), Some(new)) = (texts.next(), texts.next()) {
                pairs.push((old, new));
            }
            text = functions::substitute(&text, &pairs, any_case);
        }
        // It is the only one which is left.
        TextFunction::Maximum | TextFunction::Minimum => {}
        ShownNumber | ShownArgument | ShownAbsolute | TextFunction::AsStored => unreachable!("is done by the caller"),
        TextFunction::NativeDigits { digits, truncate, is_little } => {
            let mut value = num_bigint::BigInt::from(0u8);
            if is_little {
                for (i, &b) in text.iter().enumerate() { value += num_bigint::BigInt::from(b) << (8 * i); }
            } else {
                for &b in &text { value = (value << 8) + num_bigint::BigInt::from(b); }
            }
            if truncate {
                value %= num_bigint::BigInt::from(10u8).pow(digits);
            }
            text = format!("{value:0>width$}", width = digits as usize).into_bytes();
        }
        TextFunction::UpperCase => text.make_ascii_uppercase(),
        TextFunction::LowerCase => text.make_ascii_lowercase(),
        TextFunction::Reverse => text.reverse(),
        TextFunction::Boolean(operator) => text = boolean(operator, &text, &texts.next().unwrap_or_default()),
        TextFunction::BooleanOfInteger { zero } => text = boolean_of_integer(a.integers[0], a.integers[1], zero)?,
        TextFunction::Hexadecimal => text = functions::hexadecimal(&text),
        TextFunction::Bits => text = functions::bits(&text),
        TextFunction::OfHexadecimal | TextFunction::OfBits => {
            let digits = if function == TextFunction::OfBits { 8 } else { 2 };
            text = functions::bytes_of_digits(&text, digits)
                .ok_or_else(|| Wrong::Text(format!("there are no bytes in {:?}", String::from_utf8_lossy(&text))))?;
        }
        TextFunction::Formatted(format) => {
            let (day, seconds, offset) = match a.seconds {
                Some(seconds) => (a.integers[0], seconds, a.integers[1]),
                None => {
                    let now = s.time()?;
                    let day = functions::integer_of_date(now.date()).unwrap_or_default();
                    (day, Some(now.seconds()), now.offset_minutes as i128)
                }
            };
            let written = seconds.and_then(|s| format.write(day, s, offset));
            text = written.ok_or_else(|| Wrong::Text("there is no such date or time".into()))?.into_bytes();
        }
        TextFunction::Trim { start, end } => {
            let is_text = |b: &u8| *b != b' ';
            let first = if start { text.iter().position(is_text).unwrap_or(text.len()) } else { 0 };
            let last = if end { text.iter().rposition(is_text).map_or(0, |i| i + 1) } else { text.len() };
            text = text.get(first..last).unwrap_or_default().to_vec();
        }
        TextFunction::TrimCharacter => {
            // "Only the first character of argument-2 is used".
            let trimmed = texts.next().and_then(|t| t.first().copied());
            let trimmed = trimmed.ok_or_else(|| Wrong::Text("the second argument of TRIM has no character".into()))?;
            let first = text.iter().position(|b| *b != trimmed).unwrap_or(text.len());
            let last = text.iter().rposition(|b| *b != trimmed).map_or(first, |i| i + 1);
            text = text[first..last].to_vec();
        }
    }
    Ok(text)
}

/// The arguments of a function which gives a number, as the caller found them.
#[derive(Debug)]
pub struct NumberArguments<N> {
    /// Each one, and each one which the subscript ALL stands for.
    pub numbers: Vec<N>,
    /// The characters of the argument of those up to `FormattedError`.
    pub text: Option<Vec<u8>>,
    /// Of `PlaceOfMaximum` and `PlaceOfMinimum` if they are not numbers.
    pub texts: Vec<Vec<u8>>,
    /// Whether those are national.
    pub texts_are_national: bool,
    /// The currency sign of `Numval` and `NumvalError`, as [`currency_sign`] gave it.
    pub currency: Option<Vec<u8>>,
}

impl<N> Default for NumberArguments<N> {
    fn default() -> Self {
        NumberArguments { numbers: Vec::new(), text: None, texts: Vec::new(), texts_are_national: false, currency: None }
    }
}

/// A function which gives a number, computed with `N`. `form` is the digits it can have.
///
/// With EBCDIC (8.11 of prnals) a text is read as the same ASCII characters, but for ORD and the
/// places of the largest and smallest texts, which take the bytes themselves.
pub fn number_function<N: Arithmetic>(s: &dyn Surroundings, function: NumberFunction, form: Form, a: NumberArguments<N>) -> Result<N, Wrong> {
    let views = !matches!(function, NumberFunction::Ord | NumberFunction::PlaceOfMaximum | NumberFunction::PlaceOfMinimum);
    if !charset::ebcdic() || !views || a.texts_are_national {
        return number_function_of(s, function, form, a);
    }
    let text = a.text.as_deref().map(charset::ascii_view);
    charset::as_ascii(|| number_function_of(s, function, form, NumberArguments { text, ..a }))
}

fn number_function_of<N: Arithmetic>(s: &dyn Surroundings, function: NumberFunction, form: Form, a: NumberArguments<N>) -> Result<N, Wrong> {
    // [MF] ARITHMETIC"MF": a numeric function result has 39 digits, computed in the register of 40 digits
    // (HRLHLHCLANU038, pzm1742953020927; HRLHLPDF603S005, zqh1742953045959): each intermediate result is cut
    // to 40 digits, and the result to 39.
    if s.rules().precision == Precision::Forty && function.is_approximate_decimal() {
        let numbers = a.numbers.iter().map(|n| Forty::of_exact(n.exact()).expect("Forty takes any number")).collect();
        let result = computed_function::<Forty>(s, function, form, NumberArguments { numbers, ..NumberArguments::default() })?;
        return N::of_exact(result.result().exact()).ok_or(Wrong::Fault(Fault::TooLarge));
    }
    computed_function(s, function, form, a)
}

fn computed_function<N: Arithmetic>(s: &dyn Surroundings, function: NumberFunction, form: Form, a: NumberArguments<N>) -> Result<N, Wrong> {
    let of = |n: i128| N::from(Decimal::new(n, 0));
    let is_place = matches!(function, NumberFunction::PlaceOfMaximum | NumberFunction::PlaceOfMinimum);
    if is_place && !a.texts.is_empty() {
        let order = if function == NumberFunction::PlaceOfMaximum { Ordering::Greater } else { Ordering::Less };
        return Ok(of(place_of_text(&a.texts, a.texts_are_national, order, s.collation())? as i128 + 1));
    }
    let rules = s.rules();
    let numbers = a.numbers;
    let first = || &numbers[0];
    let wrong = |n: &N| {
        Wrong::Text(match n.decimal() {
            Some(n) => format!("{} is not a valid argument of the function", written(n)),
            None => "an argument of the function is not valid".into(),
        })
    };
    let integer = |i: usize| numbers[i].decimal().and_then(Decimal::to_integer).ok_or_else(|| wrong(&numbers[i]));
    // With the decimals which the arguments can have.
    let most = rules.most_digits().unwrap_or(MAX_DIGITS);
    let is_exact = rules.is_exact();
    let decimals = form.decimals.min(most);
    let wide = Form { integer: most - decimals, decimals };
    // The first one of those which are the same.
    let place = |order: Ordering| (1..numbers.len()).fold(0, |best, i| if numbers[i].order(&numbers[best]) == order { i } else { best });
    let (maximum, minimum) = (|| place(Ordering::Greater), || place(Ordering::Less));
    let valid = |n: Option<i128>| n.map(of).ok_or_else(|| wrong(first()));
    // It is not a size error for GnuCOBOL.
    let remainder = |down: bool| match numbers[0].remainder(&numbers[1], down) {
        Err(f) if !rules.is_limited() => Err(Wrong::Text(crate::end_of_run::fault_text(&f))),
        other => other.map_err(Wrong::from),
    };
    let text = || a.text.clone().expect("has a text");
    let read = |text: &[u8], comma: bool| if comma { functions::with_points(text) } else { text.to_vec() };
    // For the value, not for the tests: `run.numval-comma`.
    let read_value = |text: &[u8], comma: bool| match read(text, comma) {
        text if comma && rules.numval_comma == cobaltite_rules::NumvalComma::ExchangedAndPassedOver => functions::with_one_point(&text),
        text => text,
    };
    Ok(match function {
        NumberFunction::Length => of(text().len() as i128),
        NumberFunction::NationalLength => of(text().len() as i128 / 2),
        NumberFunction::Ord => {
            let text = text();
            // [GC] ORD of a longer text is its first byte (design/gc-comp5-characters.md, GCX-071).
            let one = match text.as_slice() {
                [one] => *one,
                [one, ..] if crate::number::unused_half_rule() == crate::UnusedHalf::LeftOut => *one,
                _ => return Err(Wrong::Text(format!("ORD needs one character, not {}", text.len()))),
            };
            let order = s.collation().filter(|_| rules.numbers_by_collation);
            // [MF] NATIVE"EBCDIC": no page gives it one place.
            if order.is_some_and(|o| !o.has_place(one)) {
                crate::collation::accepted().map_err(|_| Wrong::Text(crate::collation::no_ord_text(one)))?;
            }
            of(order.map_or(one, |o| o.position(one)) as i128 + 1)
        }
        NumberFunction::Numval { comma } => {
            let text = text();
            let number = functions::numval(&read_value(&text, comma), a.currency.as_deref()).ok_or_else(|| {
                Wrong::Text(format!("NUMVAL cannot get a number from {:?}", String::from_utf8_lossy(&text)))
            })?;
            number.into()
        }
        NumberFunction::NumvalError { comma } => of(functions::numval_error(&read(&text(), comma), a.currency.as_deref(), is_exact) as i128),
        NumberFunction::NumvalFloat { comma } => {
            let text = text();
            let cannot = || Wrong::Text(format!("NUMVAL-F cannot get a number from {:?}", String::from_utf8_lossy(&text)));
            let number = functions::numval_float(&read_value(&text, comma), digits_of_numval(rules), rules.numval_f_sign).ok_or_else(cannot)?;
            let size = number.value.to_string().trim_start_matches('-').len() as i32 - number.scale;
            // Where floating point on the mainframe ends.
            if rules.is_limited() && !number.is_zero() && !(-77..=75).contains(&size) {
                return Err(cannot());
            }
            number.into()
        }
        NumberFunction::NumvalFloatError { comma } => of(functions::numval_float_error(&read(&text(), comma), digits_of_numval(rules), is_exact, rules.numval_f_sign) as i128),
        NumberFunction::OfBoolean => of(text().iter().fold(0, |all, c| all << 1 | i128::from(*c == b'1'))),
        NumberFunction::StoredLength => of(text().iter().rposition(|b| *b != b' ').map_or(0, |i| i as i128 + 1)),
        NumberFunction::FormattedError(format) => of(format.read(&text()).err().unwrap_or(0) as i128),
        NumberFunction::IntegerOfFormatted(format) | NumberFunction::SecondsOfFormatted(format) => {
            let text = text();
            let moment = format.read(&text).map_err(|at| {
                let text = String::from_utf8_lossy(&text);
                Wrong::Text(format!("{text:?} does not have the format of the function: character {at} is wrong"))
            })?;
            match function {
                NumberFunction::IntegerOfFormatted(_) => of(moment.day.expect("has a date")),
                _ => moment.seconds.expect("has a time").into(),
            }
        }
        NumberFunction::Seconds => {
            let now = s.time()?.seconds();
            if !rules.is_limited() { of(now.value / 100) } else { now.into() }
        }
        NumberFunction::CombinedDateTime => {
            let seconds = numbers[1].decimal().filter(|s| {
                let to_midnight = s.compare(Decimal::new(86400, 0));
                !s.is_negative() && (to_midnight.is_lt() || to_midnight.is_eq() && !rules.is_limited())
            });
            let seconds = seconds.ok_or_else(|| wrong(&numbers[1]))?;
            let day = integer(0)?;
            functions::date_of_integer(day).ok_or_else(|| wrong(first()))?;
            first().sum(&N::from(Decimal::new(seconds.value, seconds.scale + 5)), wide)?
        }
        NumberFunction::Absolute if first().order(&of(0)).is_lt() => first().opposite(),
        NumberFunction::Absolute => first().clone(),
        NumberFunction::Sign => of(first().order(&of(0)) as i128),
        NumberFunction::Integer => first().integer_part(true)?,
        NumberFunction::IntegerPart => first().integer_part(false)?,
        NumberFunction::FractionPart => first().sum(&first().integer_part(false)?.opposite(), wide)?,
        NumberFunction::Modulo => remainder(true)?,
        NumberFunction::Remainder => remainder(false)?,
        NumberFunction::Bits(operator) => {
            // What is lowered to it has no decimals.
            let bits = |i: usize| match numbers[i].decimal().and_then(Decimal::to_integer) {
                _ if numbers[i].order(&of(0)).is_lt() => Err(Wrong::Text(crate::running::with_policy(&cobaltite_rules::unspecified::Policy::default(), negative_bits_text))),
                n => n.ok_or_else(|| Wrong::Text(TOO_MANY_BITS.into())),
            };
            let (a, b) = (bits(0)?, bits(1)?);
            let result = operator.apply(a, b);
            // The higher bits of AND are lost in any size, if one of the two has none.
            let most = if operator == BitOperator::And { result } else { a.max(b) };
            if numbers.get(2).is_some_and(|room| of(most).order(room).is_gt()) {
                return Err(Wrong::Text(crate::running::with_policy(&cobaltite_rules::unspecified::Policy::default(), bits_beyond_text)));
            }
            of(result)
        }
        NumberFunction::Position(rule) => {
            let n = first().exact();
            let whole = n.integer_part(true)?;
            let rest = n.sum(&whole.opposite(), wide)?;
            let half = Exact::from(Decimal::new(5, 1));
            let up = match (rule, rest.order(&half)) {
                _ if rest.order(&Exact::from(Decimal::ZERO)).is_eq() => 0,
                (PositionRule::Nearest, Ordering::Less) => 0,
                (PositionRule::Nearest, Ordering::Greater) => 1,
                _ => {
                    let text = crate::running::with_policy(&cobaltite_rules::unspecified::Policy::default(), |policy| position_text(rule, policy));
                    return Err(Wrong::Text(text.replace("VALUE", &position_shown(&n))));
                }
            };
            N::of_exact(whole.sum(&Exact::from(Decimal::new(up, 0)), wide)?).ok_or(Wrong::Fault(Fault::TooLarge))?
        }
        NumberFunction::Maximum => numbers[maximum()].clone(),
        NumberFunction::Minimum => numbers[minimum()].clone(),
        NumberFunction::PlaceOfMaximum => of(maximum() as i128 + 1),
        NumberFunction::PlaceOfMinimum => of(minimum() as i128 + 1),
        NumberFunction::Sum => numbers[1..].iter().try_fold(first().clone(), |a, b| a.sum(b, wide))?,
        NumberFunction::Range => numbers[maximum()].sum(&numbers[minimum()].opposite(), wide)?,
        NumberFunction::Factorial => valid(functions::factorial(integer(0)?, most))?,
        NumberFunction::IntegerOfDate => valid(functions::integer_of_date(integer(0)?))?,
        NumberFunction::DateOfInteger => valid(functions::date_of_integer(integer(0)?))?,
        NumberFunction::IntegerOfDay => valid(functions::integer_of_day(integer(0)?))?,
        NumberFunction::DayOfInteger => valid(functions::day_of_integer(integer(0)?))?,
        NumberFunction::DateError => of(functions::date_error(integer(0)?)),
        NumberFunction::DayError => of(functions::day_error(integer(0)?)),
        NumberFunction::FullYear { rest } => {
            let (number, rest) = (integer(0)?, rest as i128);
            let later = if numbers.len() > 1 { integer(1)? } else { 50 };
            let now = if numbers.len() > 2 { integer(2)? } else { s.time()?.year as i128 };
            let two = number.div_euclid(rest);
            let year = functions::full_year(two, later, now).ok_or_else(|| wrong(&numbers[functions::wrong_of_full_year(two, now, numbers.len())]))?;
            of(year * rest + number.rem_euclid(rest))
        }
        NumberFunction::Elementary(e) => first().apply(e)?.ok_or_else(|| wrong(first()))?,
        NumberFunction::Pi => N::pi(),
        NumberFunction::Mean => functions::mean(&numbers)?,
        NumberFunction::Median => functions::median(&numbers)?,
        NumberFunction::Midrange => functions::midrange(&numbers)?,
        NumberFunction::Variance => functions::variance(&numbers)?,
        NumberFunction::StandardDeviation => functions::standard_deviation(&numbers)?,
        NumberFunction::Annuity => {
            let culprit = if first().order(&of(0)).is_lt() { 0 } else { 1 };
            functions::annuity(first(), integer(1)?)?.ok_or_else(|| wrong(&numbers[culprit]))?
        }
        NumberFunction::PresentValue => functions::present_value(first(), &numbers[1..])?.ok_or_else(|| wrong(first()))?,
        NumberFunction::Random => {
            let mut state = s.random().get();
            if !numbers.is_empty() {
                state = integer(0)?.try_into().map_err(|_| wrong(first()))?;
            }
            let number = functions::random(&mut state);
            s.random().set(state);
            number.into()
        }
    })
}
