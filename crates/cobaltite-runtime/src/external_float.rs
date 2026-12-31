//! [MF] External floating-point items (HRLHLHPDF40G, HRLHLHPDFA02): the characters of a number with
//! an exponent, the exact conversion to them and the parse from them, and the refusals of what no
//! page tells.

use std::cell::RefCell;

use num_traits::{Signed, Zero};

use crate::charset;
use crate::{Decimal, Exact, Fault, Floating, Kind};

/// The sign character of the picture: `+` is `+` or `-`; `-` is a space or `-` (HRLHLHPDF40G).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignChar {
    Plus,
    Minus,
}

/// The decimal point of the picture: `.` takes a byte, `V` (assumed) takes none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PointChar {
    Actual,
    Assumed,
}

/// [MF] An external floating-point item: `digits` digit positions (1 to 16), `before` of them before
/// the point, the sign characters of the significand and of the exponent (HRLHLHPDF40G).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExternalFloat {
    pub sign: SignChar,
    pub exponent_sign: SignChar,
    pub digits: u8,
    pub before: u8,
    pub point: PointChar,
}

thread_local! {
    /// The names of the sending and receiving item of the MOVE which the run is doing, for the texts.
    static NAMES: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
}

/// The names of the sending and receiving item of a MOVE, for the refusals of the external floating-point
/// items, in run and compiled programs.
pub fn with_names<R>(from: &str, to: &str, f: impl FnOnce() -> R) -> R {
    let old = NAMES.with(|n| std::mem::replace(&mut *n.borrow_mut(), (from.to_string(), to.to_string())));
    let result = f();
    NAMES.with(|n| *n.borrow_mut() = old);
    result
}

pub(crate) fn source_name() -> String {
    NAMES.with(|n| n.borrow().0.clone())
}

pub(crate) fn target_name() -> String {
    NAMES.with(|n| n.borrow().1.clone())
}

impl ExternalFloat {
    /// The kind of the picture: `digits` digit positions, `before` before the point.
    pub fn new(digits: u8, before: u8, point: PointChar, sign: SignChar, exponent_sign: SignChar) -> ExternalFloat {
        ExternalFloat { sign, exponent_sign, digits, before, point }
    }

    /// The bytes of the item: sign, significand, the point if actual, `E`, exponent sign, two digits.
    pub fn size(&self) -> usize {
        self.digits as usize + 5 + usize::from(self.point == PointChar::Actual)
    }

    /// The picture of the item as the messages tell it.
    pub fn picture(&self) -> String {
        let sign = if self.sign == SignChar::Plus { '+' } else { '-' };
        let exp = if self.exponent_sign == SignChar::Plus { '+' } else { '-' };
        let nines = |n: u8| match n {
            1 => "9".to_string(),
            0 => String::new(),
            n => format!("9({n})"),
        };
        let point = if self.point == PointChar::Actual { '.' } else { 'V' };
        format!("{sign}{}{point}{}E{exp}99", nines(self.before), nines(self.digits - self.before))
    }

    fn sign_byte(&self, negative: bool) -> u8 {
        match (self.sign, negative) {
            (SignChar::Plus, false) => b'+',
            (_, true) => b'-',
            (SignChar::Minus, false) => b' ',
        }
    }

    fn exponent_sign_byte(&self, negative: bool) -> u8 {
        match (self.exponent_sign, negative) {
            (SignChar::Plus, false) => b'+',
            (_, true) => b'-',
            (SignChar::Minus, false) => b' ',
        }
    }

    /// The EXACT decimal expansion of a non-zero value: its digits without leading zeros, and the power of ten
    /// of the leading digit.
    fn expansion(&self, value: &Exact) -> Option<(Vec<u8>, i32)> {
        let (v, scale) = value.parts();
        if v.is_zero() {
            return None;
        }
        let mut digits: Vec<u8> = v.magnitude().to_string().bytes().map(|b| b - b'0').collect();
        let exponent = if scale < 0 {
            digits.extend(std::iter::repeat_n(0, (-scale) as usize));
            digits.len() as i32 - 1
        } else {
            digits.len() as i32 - scale - 1
        };
        Some((digits, exponent))
    }

    /// The first `n` digits of the expansion, and whether a digit which is 5 or more follows (which half-away
    /// rounding would carry, so that cut and round differ).
    fn cut_digits(digits: &[u8], n: u8) -> (Vec<u8>, bool) {
        let n = n as usize;
        let cut = (0..n).map(|i| digits.get(i).copied().unwrap_or(0)).collect();
        let follows = digits.get(n).copied().unwrap_or(0) >= 5;
        (cut, follows)
    }

    /// The first `n` digits of the expansion, rounded half away from zero.
    fn rounded_digits(digits: &[u8], n: u8) -> Vec<u8> {
        let n = n as usize;
        let mut out: Vec<u8> = (0..n).map(|i| digits.get(i).copied().unwrap_or(0)).collect();
        if digits.get(n).copied().unwrap_or(0) >= 5 {
            let mut carry = true;
            for d in out.iter_mut().rev() {
                if !carry {
                    break;
                }
                if *d < 9 {
                    *d += 1;
                    carry = false;
                } else {
                    *d = 0;
                }
            }
            if carry {
                out.insert(0, 1);
            }
        }
        out
    }

    /// Whether the two possible internal floating-point values give the same `digits` digits, and whether each is
    /// finite and not zero. Returns the error text otherwise.
    fn binary_agrees(&self, value: &Exact, cut: &[u8], to: &str) -> Result<(), String> {
        let mut short = [0u8; 4];
        let mut long = [0u8; 8];
        let short_result = Floating::Short.put_nearest(&mut short, value);
        let long_result = Floating::Long.put_nearest(&mut long, value);
        for (floating, bytes, result) in [(Floating::Short, &short[..], short_result), (Floating::Long, &long[..], long_result)] {
            let name = if floating == Floating::Short { "COMP-1" } else { "COMP-2" };
            if result.is_err() {
                return Err(format!("not yet: MOVE of a value to {to}: overflow ({name})"));
            }
            let Ok(stored) = floating.get(bytes) else {
                return Err(format!("not yet: MOVE of a value to {to}: overflow ({name})"));
            };
            if stored.parts().0.is_zero() {
                return Err(format!("not yet: MOVE of a value to {to}: underflow ({name})"));
            }
            let (digits, _) = self.expansion(&stored).expect("is not zero");
            if Self::rounded_digits(&digits, self.digits) != cut {
                return Err(format!(
                    "not yet: MOVE of a value to {to}, whose picture {} has {} digits: COMP-1 and COMP-2 do not give the same digits, \
                     and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)",
                    self.picture(),
                    self.digits
                ));
            }
        }
        Ok(())
    }

    /// The bytes of the item for an exact value: the steps of the design (zero refused before).
    pub fn encode(&self, value: &Exact, label: &str, to: &str) -> Result<Vec<u8>, String> {
        let Some((digits, exponent)) = self.expansion(value) else {
            return Err(zero_message(to));
        };
        let (cut, follows) = Self::cut_digits(&digits, self.digits);
        if follows {
            return Err(format!(
                "not yet: MOVE of {label} to {to}, which has {} digit positions: the last digit would be cut or rounded, and no page tells which",
                self.digits
            ));
        }
        let e = exponent + 1 - i32::from(self.before);
        if !(-99..=99).contains(&e) {
            return Err(format!("not yet: MOVE of a value to {to}: the exponent must be a PIC 99 (HRLHLHPDF40G)"));
        }
        self.binary_agrees(value, &cut, to)?;
        let negative = value.parts().0.is_negative();
        let mut out = Vec::with_capacity(self.size());
        out.push(self.sign_byte(negative));
        for (i, d) in cut.iter().enumerate() {
            if i as u8 == self.before && self.point == PointChar::Actual {
                out.push(b'.');
            }
            out.push(b'0' + d);
        }
        if self.point == PointChar::Actual && self.before == self.digits {
            out.push(b'.');
        }
        out.push(b'E');
        out.push(self.exponent_sign_byte(e < 0));
        let abs = e.unsigned_abs();
        out.push(b'0' + (abs / 10) as u8);
        out.push(b'0' + (abs % 10) as u8);
        debug_assert_eq!(out.len(), self.size());
        if charset::ebcdic() { Ok(charset::from_ascii_view(&out)) } else { Ok(out) }
    }

    /// The value of the stored bytes, or the refusal of bytes which are not its form (or are zero).
    pub fn parse(&self, bytes: &[u8], from: &str) -> Result<Decimal, Fault> {
        match self.check_from(bytes, from) {
            Ok(value) => Ok(value),
            Err(ParseError::Zero) => Err(Fault::ExternalFloat(format!(
                "not yet: MOVE from the external floating-point item {from}, which is zero: no page tells the value or the sign of zero"
            ))),
            Err(ParseError::Invalid(why)) => Err(Fault::ExternalFloat(format!(
                "not yet: MOVE from the external floating-point item {from}, whose bytes {} are not those of its picture {}: {why}",
                shown_bytes(bytes),
                self.picture()
            ))),
        }
    }
}

/// The bytes as the messages show them.
pub fn shown_bytes(bytes: &[u8]) -> String {
    let ascii = if charset::ebcdic() { charset::ascii_view(bytes) } else { bytes.to_vec() };
    ascii.iter().map(|&b| if (0x20..=0x7e).contains(&b) { b as char } else { '?' }).collect()
}

/// Why bytes are not the external form of a picture, or that it is zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Invalid(String),
    Zero,
}

impl ExternalFloat {
    /// The value of the bytes, or why they are not the external form of the picture, naming `from` in the reason.
    pub fn check_from(&self, bytes: &[u8], from: &str) -> Result<Decimal, ParseError> {
        let ascii = if charset::ebcdic() { charset::ascii_view(bytes) } else { bytes.to_vec() };
        if ascii.len() != self.size() {
            return Err(ParseError::Invalid(format!("its length is {}, not {} bytes", ascii.len(), self.size())));
        }
        let byte = |i: usize| ascii.get(i).copied().unwrap_or(0);
        let describe = |b: u8| if (0x20..=0x7e).contains(&b) { format!("'{c}'", c = b as char) } else { format!("x\"{b:02X}\"") };
        let mut at = 0usize;
        let sign = byte(at);
        at += 1;
        let negative = match (self.sign, sign) {
            (SignChar::Plus, b'+') => false,
            (SignChar::Plus, b'-') | (_, b'-') => true,
            (SignChar::Minus, b' ') => false,
            _ => return Err(ParseError::Invalid(format!("{from} has {} in its sign position", describe(sign)))),
        };
        let mut value: i128 = 0;
        let mut any = false;
        for _ in 0..self.before {
            let b = byte(at);
            at += 1;
            if !b.is_ascii_digit() {
                return Err(ParseError::Invalid(format!("{from} has {} in a digit position", describe(b))));
            }
            any |= b != b'0';
            value = value * 10 + i128::from(b - b'0');
        }
        if self.point == PointChar::Actual {
            let b = byte(at);
            at += 1;
            if b != b'.' {
                return Err(ParseError::Invalid(format!("{from} has {} in the position of the decimal point", describe(b))));
            }
        }
        for _ in self.before..self.digits {
            let b = byte(at);
            at += 1;
            if !b.is_ascii_digit() {
                return Err(ParseError::Invalid(format!("{from} has {} in a digit position", describe(b))));
            }
            any |= b != b'0';
            value = value * 10 + i128::from(b - b'0');
        }
        let e = byte(at);
        at += 1;
        if e != b'E' {
            return Err(ParseError::Invalid(format!("{from} has {} where the picture has E", describe(e))));
        }
        let exp_sign = byte(at);
        at += 1;
        let exponent_negative = match (self.exponent_sign, exp_sign) {
            (SignChar::Plus, b'+') => false,
            (SignChar::Plus, b'-') | (_, b'-') => true,
            (SignChar::Minus, b' ') => false,
            _ => return Err(ParseError::Invalid(format!("{from} has {} in the sign position of the exponent", describe(exp_sign)))),
        };
        let mut exponent: i32 = 0;
        for _ in 0..2 {
            let b = byte(at);
            at += 1;
            if !b.is_ascii_digit() {
                return Err(ParseError::Invalid(format!("{from} has {} in an exponent digit position", describe(b))));
            }
            exponent = exponent * 10 + i32::from(b - b'0');
        }
        if exponent_negative {
            exponent = -exponent;
        }
        if !any {
            return Err(ParseError::Zero);
        }
        let signed = if negative { -value } else { value };
        Ok(Decimal::new(signed, i32::from(self.digits - self.before) - exponent))
    }
}

/// The zero refusal of a MOVE to an external floating-point item.
fn zero_message(to: &str) -> String {
    format!("not yet: MOVE of zero to the external floating-point item {to}: no page tells the digits or the sign of zero")
}

/// The value and the label of the sending operand of a MOVE to an external floating-point item.
fn value_of(source: crate::Source, to: &str) -> Result<(Exact, String), Fault> {
    let pair = match source {
        crate::Source::Item(Kind::Number(n), bytes) => {
            let value = n.get(bytes)?;
            (Exact::from(value), format_decimal(value))
        }
        crate::Source::Item(Kind::Edited(e), bytes) if e.is_numeric => {
            let value = e.number(bytes)?;
            (Exact::from(value), format_decimal(value))
        }
        crate::Source::Item(Kind::NationalEdited(e), bytes) if e.is_numeric => {
            let value = e.number(&crate::national::narrow(bytes))?;
            (Exact::from(value), format_decimal(value))
        }
        crate::Source::Item(Kind::Floating(f), bytes) => {
            let value = f.get(bytes)?;
            let label = match f {
                Floating::Short => format!("{}", f32::from_le_bytes(bytes.try_into().expect("4 bytes"))),
                Floating::Long => format!("{}", f64::from_le_bytes(bytes.try_into().expect("8 bytes"))),
                _ => "a value".to_string(),
            };
            (value, label)
        }
        crate::Source::Item(Kind::ExternalFloat(ef), bytes) => {
            let value = ef.parse(bytes, &source_name())?;
            (Exact::from(value), "a value".to_string())
        }
        crate::Source::Literal(n, _) => (Exact::from(n), format_decimal(n)),
        crate::Source::Figurative(crate::Figurative::Zero) => return Err(Fault::ExternalFloat(zero_message(to))),
        _ => {
            return Err(Fault::ExternalFloat(format!(
                "not yet: this MOVE to {to}, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)"
            )))
        }
    };
    Ok(pair)
}

/// A decimal number as the messages show it: `12.5`, `0.00125`, `1200`.
fn format_decimal(d: Decimal) -> String {
    if d.scale <= 0 {
        let mut text = d.value.unsigned_abs().to_string();
        text.extend(std::iter::repeat_n('0', (-d.scale) as usize));
        return if d.value < 0 { format!("-{text}") } else { text };
    }
    let scale = d.scale as usize;
    let digits = d.value.unsigned_abs().to_string();
    let digits = if digits.len() <= scale { format!("{:0>width$}", digits, width = scale + 1) } else { digits };
    let at = digits.len() - scale;
    let text = format!("{}.{}", &digits[..at], digits[at..].trim_end_matches('0'));
    let text = text.trim_end_matches('.').to_string();
    if d.value < 0 { format!("-{text}") } else { text }
}

/// The value of an external floating-point item as an internal floating-point item, when both possible
/// equivalent values give its bytes; else the refusal naming both items.
fn to_floating(ef: &ExternalFloat, value: &Exact, target: &mut [u8], to: &str) -> Result<(), Fault> {
    let short = matches!(target.len(), 4);
    let direct_kind = if short { Floating::Short } else { Floating::Long };
    let other_kind = if short { Floating::Long } else { Floating::Short };
    let mut direct = [0u8; 8];
    let mut other = [0u8; 8];
    let direct_bytes = &mut direct[..target.len()];
    let other_bytes = &mut other[..if short { 8 } else { 4 }];
    direct_kind.put_moved(direct_bytes, value)?;
    other_kind.put_moved(other_bytes, value)?;
    let other_value = other_kind.get(other_bytes)?;
    let mut via = [0u8; 8];
    direct_kind.put_moved(&mut via[..target.len()], &other_value)?;
    if direct_bytes != &via[..target.len()] {
        let from = source_name();
        let _ = ef;
        return Err(Fault::ExternalFloat(format!(
            "not yet: MOVE from {from} to the internal floating-point item {to}: no page tells whether the equivalent internal value is COMP-1 or COMP-2 (HRLHLHPDFA02)"
        )));
    }
    target.copy_from_slice(direct_bytes);
    Ok(())
}

/// `move_to` for an external floating-point item as the sender or the receiver (HRLHLHPDFA02).
pub fn move_external_float(kind: &Kind, target: &mut [u8], source: crate::Source) -> Result<(), Fault> {
    let from = source_name();
    let to = target_name();
    if let Kind::ExternalFloat(ef) = kind {
        let (value, label) = value_of(source, &to)?;
        let bytes = ef.encode(&value, &label, &to).map_err(Fault::ExternalFloat)?;
        target.copy_from_slice(&bytes);
        return Ok(());
    }
    let crate::Source::Item(Kind::ExternalFloat(ef), bytes) = source else {
        return Err(Fault::ExternalFloat(format!(
            "not yet: this MOVE from {from}, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)"
        )));
    };
    let value = ef.parse(bytes, &from)?;
    let exact = Exact::from(value);
    match kind {
        Kind::Number(n) => {
            n.put_result(target, exact, false, false);
        }
        Kind::Floating(_) => to_floating(ef, &exact, target, &to)?,
        Kind::Edited(e) if e.is_numeric => {
            e.put(target, exact, false, false);
        }
        Kind::NationalEdited(e) if e.is_numeric => {
            e.put_national(target, exact, false, false);
        }
        Kind::ExternalFloat(receiver) => {
            let bytes = receiver.encode(&exact, "a value", &to).map_err(Fault::ExternalFloat)?;
            target.copy_from_slice(&bytes);
        }
        _ => {
            return Err(Fault::ExternalFloat(format!(
                "not yet: this MOVE from {from}, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)"
            )))
        }
    }
    Ok(())
}
