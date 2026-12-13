//! MOVE, comparison and DISPLAY.

use std::borrow::Cow;
use std::cmp::Ordering;

use crate::{Decimal, Fault, Kind, Number, Repr, SignPlace};

/// As many of them as are needed.
#[derive(Clone, Debug, PartialEq)]
pub enum Figurative {
    Zero,
    Space,
    HighValue,
    LowValue,
    Quote,
    /// `ALL "AB"`
    All(Vec<u8>),
}

/// Where a value comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    Item(&'a Kind, &'a [u8]),
    Text(&'a [u8]),
    /// A numeric literal, with the digits it is written with.
    Literal(Decimal, u32),
    Figurative(&'a Figurative),
}

/// The constant, repeated to this length.
pub fn figurative_bytes(f: &Figurative, length: usize) -> Vec<u8> {
    let one: &[u8] = match f {
        Figurative::Zero => b"0",
        Figurative::Space => b" ",
        Figurative::HighValue => &[0xFF],
        Figurative::LowValue => &[0],
        Figurative::Quote => b"\"",
        Figurative::All(text) => text,
    };
    one.iter().copied().cycle().take(length).collect()
}

impl<'a> Source<'a> {
    fn number(self) -> Result<Decimal, Fault> {
        match self {
            Source::Item(Kind::Number(n), bytes) => n.get(bytes),
            Source::Literal(n, _) => Ok(n),
            Source::Figurative(Figurative::Zero) => Ok(Decimal::ZERO),
            // As an unsigned integer. There cannot be more digits.
            Source::Item(_, text) | Source::Text(text) => {
                let digits = &text[text.len().saturating_sub(31)..];
                let repr = Repr::Zoned(SignPlace::Last);
                Number { repr, digits: digits.len() as u32, scale: 0, signed: false }.get(digits)
            }
            Source::Figurative(_) => Err(Fault::NotNumeric),
        }
    }

    /// As characters. Those of a number are its digits, without the sign;
    /// it has to be an integer. `length` is for figurative constants.
    pub fn characters(self, length: usize) -> Result<Cow<'a, [u8]>, Fault> {
        Ok(match self {
            Source::Item(Kind::Number(n), bytes) => {
                let mut digits = n.characters(bytes)?;
                digits.extend(std::iter::repeat_n(b'0', (-n.scale).max(0) as usize));
                digits.into()
            }
            Source::Literal(n, digits) => {
                format!("{:0width$}", n.value.unsigned_abs(), width = digits as usize).into_bytes().into()
            }
            Source::Item(_, text) | Source::Text(text) => text.into(),
            Source::Figurative(f) => figurative_bytes(f, length).into(),
        })
    }
}

/// `MOVE source TO target`
pub fn move_to(kind: &Kind, target: &mut [u8], source: Source) -> Result<(), Fault> {
    if let Source::Item(Kind::Floating(f), bytes) = source {
        let value = f.get(bytes)?;
        match kind {
            Kind::Number(n) => _ = n.put(target, value, false, false),
            Kind::Floating(f) => f.put(target, &value)?,
            Kind::Edited(e) if e.is_numeric => _ = e.put(target, value, false, false),
            _ => unreachable!("is only moved to numbers"),
        }
        return Ok(());
    }
    match kind {
        Kind::Text => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            target[..n].copy_from_slice(&text[..n]);
            target[n..].fill(b' ');
        }
        Kind::RightText => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            let spaces = target.len() - n;
            target[..spaces].fill(b' ');
            target[spaces..].copy_from_slice(&text[text.len() - n..]);
        }
        Kind::Number(n) => {
            n.put(target, source.number()?, false, false);
        }
        Kind::Floating(f) => f.put(target, &source.number()?.into())?,
        Kind::Edited(e) if e.is_numeric => target.copy_from_slice(&e.edit_number(source.number()?)),
        Kind::Edited(e) => {
            let text = e.edit_text(&source.characters(target.len())?);
            target.copy_from_slice(&text);
        }
    }
    Ok(())
}

/// Compares characters. The shorter text is taken to have spaces after it.
pub fn compare(a: Source, b: Source) -> Result<Ordering, Fault> {
    let (a, b) = match (a, b) {
        (Source::Figurative(_), _) => {
            let b = b.characters(1)?;
            (a.characters(b.len())?, b)
        }
        _ => {
            let a = a.characters(1)?;
            let b = b.characters(a.len())?;
            (a, b)
        }
    };
    let n = a.len().max(b.len());
    let padded = |t: &[u8], i: usize| t.get(i).copied().unwrap_or(b' ');
    Ok((0..n).map(|i| padded(&a, i).cmp(&padded(&b, i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Numeric,
    Alphabetic,
    AlphabeticLower,
    AlphabeticUpper,
}

pub fn class_test(kind: &Kind, bytes: &[u8], class: Class) -> bool {
    let all = |f: fn(&u8) -> bool| bytes.iter().all(|b| *b == b' ' || f(b));
    match (class, kind) {
        (Class::Numeric, Kind::Number(n)) => n.is_valid(bytes),
        (Class::Numeric, _) => bytes.iter().all(u8::is_ascii_digit),
        (Class::Alphabetic, _) => all(u8::is_ascii_alphabetic),
        (Class::AlphabeticLower, _) => all(u8::is_ascii_lowercase),
        (Class::AlphabeticUpper, _) => all(u8::is_ascii_uppercase),
    }
}

/// What DISPLAY shows of an item. Numbers have a sign in front if they can be
/// negative, and a decimal point: the mainframe would show the sign in the
/// last digit, and no point.
pub fn display(kind: &Kind, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    let n = match kind {
        Kind::Number(n) => n,
        Kind::Floating(f) => return f.display(bytes).map(String::into_bytes),
        _ => return Ok(bytes.to_vec()),
    };
    let (digits, negative) = match n.repr {
        Repr::Zoned(_) => {
            let digits = n.characters(bytes)?;
            // What is not a number is shown as it is.
            if !digits.iter().all(u8::is_ascii_digit) {
                return Ok(bytes.to_vec());
            }
            (digits, n.get(bytes)?.is_negative())
        }
        _ => {
            let value = n.get(bytes)?.value;
            let width = n.all_digits(bytes.len()) as usize;
            (format!("{:0width$}", value.unsigned_abs()).into_bytes(), value < 0)
        }
    };
    let mut out = Vec::new();
    let sign = if negative { b'-' } else { b'+' };
    let at_end = n.repr == Repr::Zoned(SignPlace::Trailing);
    if n.signed && !at_end {
        out.push(sign);
    }
    if n.scale > 0 {
        let after = n.scale as usize;
        let zeros = after.saturating_sub(digits.len());
        out.extend(&digits[..digits.len().saturating_sub(after)]);
        out.push(b'.');
        out.extend(std::iter::repeat_n(b'0', zeros));
        out.extend(&digits[digits.len().saturating_sub(after)..]);
    } else {
        out.extend(&digits);
        out.extend(std::iter::repeat_n(b'0', n.scale.unsigned_abs() as usize));
    }
    if n.signed && at_end {
        out.push(sign);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: Kind = Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true });

    fn moved(kind: &Kind, size: usize, source: Source) -> Vec<u8> {
        let mut out = vec![b'?'; size];
        move_to(kind, &mut out, source).unwrap();
        out
    }

    #[test]
    fn moves() {
        assert_eq!(moved(&Kind::Text, 4, Source::Item(&N, b"01r")), b"012 ");
        assert_eq!(moved(&Kind::Text, 2, Source::Literal(Decimal::new(7, 0), 3)), b"00");
        assert_eq!(moved(&Kind::RightText, 5, Source::Text(b"AB")), b"   AB");
        assert_eq!(moved(&Kind::RightText, 5, Source::Text(b"ABCDEFG")), b"CDEFG");
        assert_eq!(moved(&N, 3, Source::Text(b"1234")), b"234");
        assert_eq!(moved(&Kind::Text, 5, Source::Figurative(&Figurative::All(b"AB".to_vec()))), b"ABABA");
    }

    #[test]
    fn comparison() {
        let c = |a, b| compare(a, b).unwrap();
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB  ")), Ordering::Equal);
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB\0")), Ordering::Greater);
        assert_eq!(c(Source::Item(&N, b"01r"), Source::Text(b"012")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::Space), Source::Item(&N, b"   ")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::HighValue), Source::Text(b"zz")), Ordering::Greater);
    }

    #[test]
    fn displayed() {
        let show = |digits, scale, signed, bytes: &[u8]| {
            let n = Number { repr: Repr::Zoned(SignPlace::Last), digits, scale, signed };
            String::from_utf8(display(&Kind::Number(n), bytes).unwrap()).unwrap()
        };
        assert_eq!(show(5, 2, true, b"0015p"), "-001.50");
        assert_eq!(show(3, -2, false, b"123"), "12300");
        assert_eq!(show(2, 4, false, b"12"), ".0012");
        assert_eq!(show(2, 2, false, b"12"), ".12");
    }
}
