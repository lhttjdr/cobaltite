//! MOVE, comparison and DISPLAY.

use std::borrow::Cow;
use std::cmp::Ordering;

use num_traits::{Signed, ToPrimitive};

use crate::charset;
use crate::national::{narrow, national, national_figurative, widen};
use crate::{Collation, DbcsForm, Decimal, Exact, Fault, Kind, Number, Signs, Repr, SignPlace};

/// As many of them as are needed.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Figurative {
    Zero,
    Space,
    HighValue,
    LowValue,
    Quote,
    /// What HIGH-VALUE or LOW-VALUE stands for if the program has an order of
    /// characters of its own.
    Character(u8),
    /// `ALL "AB"`
    All(Vec<u8>),
    /// `ALL N"AB"`
    AllNational(Vec<u8>),
}

/// Where a value comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    Item(&'a Kind, &'a [u8]),
    Text(&'a [u8]),
    /// National characters.
    National(&'a [u8]),
    /// A numeric literal, with the digits it is written with.
    Literal(Decimal, u32),
    Figurative(&'a Figurative),
}

/// The constant, repeated to this length.
pub fn figurative_bytes(f: &Figurative, length: usize) -> Vec<u8> {
    let one: &[u8] = match f {
        Figurative::Zero => &[charset::local(b'0')],
        Figurative::Space => &[charset::local(b' ')],
        Figurative::HighValue => &[0xFF],
        Figurative::LowValue => &[0],
        Figurative::Quote => &[charset::local(b'"')],
        Figurative::Character(c) => std::slice::from_ref(c),
        Figurative::All(text) | Figurative::AllNational(text) => text,
    };
    one.iter().copied().cycle().take(length).collect()
}

impl<'a> Source<'a> {
    fn number(self) -> Result<Decimal, Fault> {
        match self {
            Source::Item(Kind::Number(n), bytes) => n.get(bytes),
            Source::Item(Kind::Edited(e), bytes) if e.is_numeric => e.number(bytes),
            Source::Item(Kind::NationalEdited(e), bytes) if e.is_numeric => e.number(&narrow(bytes)),
            Source::Literal(n, _) => Ok(n),
            Source::Figurative(Figurative::Zero) => Ok(Decimal::ZERO),
            Source::Item(kind, text) if kind.is_national() => Source::National(text).number(),
            Source::National(text) => match narrow(text) {
                digits if digits.iter().all(u8::is_ascii_digit) => Source::Text(&digits).number(),
                _ => Err(Fault::NotNumeric),
            },
            // As an unsigned integer. There cannot be more digits.
            Source::Item(_, text) | Source::Text(text) => {
                let digits = &text[text.len().saturating_sub(31)..];
                let repr = Repr::Zoned(SignPlace::Last);
                Number { repr, digits: digits.len() as u32, scale: 0, signed: false, signs: Signs::Ascii }.get(digits)
            }
            Source::Figurative(_) => Err(Fault::NotNumeric),
        }
    }

    fn is_national(&self) -> bool {
        match self {
            Source::Item(kind, _) => kind.is_national(),
            Source::National(_) | Source::Figurative(Figurative::AllNational(_)) => true,
            _ => false,
        }
    }

    /// As national characters. `length` is for figurative constants, in bytes.
    fn national(self, length: usize) -> Result<Cow<'a, [u8]>, Fault> {
        match self {
            Source::National(text) => Ok(text.into()),
            Source::Item(Kind::National | Kind::RightNational | Kind::NationalEdited(_), text) => Ok(text.into()),
            Source::Figurative(f) => national_figurative(f, length).map(Cow::from),
            other => national(&other.characters(0)?).map(Cow::from),
        }
    }

    /// As characters. Those of a number are its digits, without the sign;
    /// it has to be an integer. `length` is for figurative constants.
    pub fn characters(self, length: usize) -> Result<Cow<'a, [u8]>, Fault> {
        Ok(match self {
            Source::Item(Kind::Number(n), bytes) => {
                let mut digits = n.characters(bytes)?;
                digits.extend(std::iter::repeat_n(charset::local(b'0'), (-n.scale).max(0) as usize));
                digits.into()
            }
            Source::Literal(n, digits) => {
                let text = format!("{:0width$}", n.value.unsigned_abs(), width = digits as usize);
                text.bytes().map(charset::local).collect::<Vec<u8>>().into()
            }
            Source::Item(_, text) | Source::Text(text) | Source::National(text) => text.into(),
            Source::Figurative(f) => figurative_bytes(f, length).into(),
        })
    }
}

/// `MOVE source TO target`
pub fn move_to(kind: &Kind, target: &mut [u8], source: Source) -> Result<(), Fault> {
    if let Source::Item(Kind::Floating(f), bytes) = source {
        let (value, rounded) = f.fixed(bytes)?;
        match kind {
            Kind::Number(n) => _ = n.put(target, value, rounded, false),
            Kind::Floating(to) => to.put(target, &f.get(bytes)?)?,
            Kind::Edited(e) if e.is_numeric => _ = e.put(target, value, rounded, false),
            Kind::NationalEdited(e) if e.is_numeric => _ = e.put_national(target, value, rounded, false),
            _ => unreachable!("is only moved to numbers"),
        }
        return Ok(());
    }
    match kind {
        Kind::Text => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            target[..n].copy_from_slice(&text[..n]);
            target[n..].fill(charset::local(b' '));
        }
        Kind::RightText => {
            let text = source.characters(target.len())?;
            let n = text.len().min(target.len());
            let spaces = target.len() - n;
            target[..spaces].fill(charset::local(b' '));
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
        Kind::National => {
            let text = source.national(target.len())?;
            let n = text.len().min(target.len());
            target[..n].copy_from_slice(&text[..n]);
            fill_national(&mut target[n..]);
        }
        Kind::RightNational => {
            let text = source.national(target.len())?;
            let n = text.len().min(target.len());
            let spaces = target.len() - n;
            fill_national(&mut target[..spaces]);
            target[spaces..].copy_from_slice(&text[text.len() - n..]);
        }
        Kind::NationalEdited(e) if e.is_numeric => target.copy_from_slice(&widen(&e.edit_number(source.number()?))),
        Kind::NationalEdited(e) => {
            let text = e.edit_national(&source.national(target.len())?);
            target.copy_from_slice(&text);
        }
        // The bytes are moved as they are, and padded with DBCS spaces (HRLHLHDBCS16). SPACE is the
        // only figurative constant which is a DBCS literal (HRLHLHDBCS01U777).
        Kind::Dbcs(space, form) => {
            // The positions of characters: all of them, or the G and N of an edited item.
            let length = match form {
                DbcsForm::Edited(b) => 2 * b.iter().filter(|&&b| !b).count(),
                _ => target.len(),
            };
            let mut data = vec![0; length];
            match (source, space) {
                (Source::Figurative(Figurative::Space), Some(space)) => fill_dbcs(&mut data, *space)?,
                // ALL with a DBCS literal (HRLHLHDBCS01S012), repeated in whole characters.
                (Source::Figurative(f @ Figurative::All(t)), Some(_)) if !t.is_empty() && t.len() % 2 == 0 => {
                    if length % 2 != 0 {
                        return Err(Fault::DbcsHalfSpace);
                    }
                    data.copy_from_slice(&figurative_bytes(f, length));
                }
                (Source::Figurative(_), _) => return Err(Fault::DbcsSpace),
                _ => {
                    let text = source.characters(length)?;
                    let n = text.len().min(length);
                    let spaces = length - n;
                    // JUSTIFIED: on the right, cut on the left (HRLHLHDBCS0S).
                    let (pad, at, from) = if *form == DbcsForm::Right { (0..spaces, spaces, text.len() - n) } else { (n..length, 0, 0) };
                    match space {
                        Some(space) => fill_dbcs(&mut data[pad], *space)?,
                        None if spaces > 0 => return Err(Fault::DbcsSpace),
                        None => {}
                    }
                    data[at..at + n].copy_from_slice(&text[from..from + n]);
                }
            }
            match (form, space) {
                // A B is a DBCS space (HRLHLHDBCS0T).
                (DbcsForm::Edited(b), Some(space)) => {
                    let mut characters = data.chunks_exact(2);
                    for (c, &is_b) in target.chunks_exact_mut(2).zip(b) {
                        c.copy_from_slice(if is_b { space } else { characters.next().expect("a character for each G") });
                    }
                }
                (DbcsForm::Edited(_), None) => return Err(Fault::DbcsSpace),
                _ => target.copy_from_slice(&data),
            }
        }
        Kind::Pointer(p) => match source {
            Source::Item(Kind::Pointer(q), bytes) if p.put(target, q.get(bytes)) => {}
            _ => return Err(Fault::NotPointer),
        },
        Kind::Object => match source {
            Source::Item(Kind::Object, bytes) if bytes.len() == target.len() => target.copy_from_slice(bytes),
            _ => return Err(Fault::NotObject),
        },
    }
    Ok(())
}

/// DBCS spaces in all of it.
fn fill_dbcs(target: &mut [u8], space: [u8; 2]) -> Result<(), Fault> {
    if target.len() % 2 != 0 {
        return Err(Fault::DbcsHalfSpace);
    }
    target.chunks_exact_mut(2).for_each(|c| c.copy_from_slice(&space));
    Ok(())
}

/// Compares with an item of DBCS characters whose space is known, by the bytes, the shorter
/// padded with DBCS spaces; SPACE is all DBCS spaces (HRLHLHDBCS0ZU902, HRLHLHDBCS01U777).
fn compare_dbcs(a: Source, b: Source, space: [u8; 2]) -> Result<Ordering, Fault> {
    let bytes = |s: Source, other: usize| -> Result<Vec<u8>, Fault> {
        match s {
            Source::Figurative(Figurative::Space) => {
                let mut t = vec![0; other];
                fill_dbcs(&mut t, space)?;
                Ok(t)
            }
            // ALL with a DBCS literal (HRLHLHDBCS01S012): as long as the other, in whole characters.
            Source::Figurative(f @ Figurative::All(t)) if !t.is_empty() && t.len() % 2 == 0 => {
                if other % 2 != 0 {
                    return Err(Fault::DbcsHalfSpace);
                }
                Ok(figurative_bytes(f, other))
            }
            Source::Figurative(_) => Err(Fault::DbcsSpace),
            s => Ok(s.characters(other)?.into_owned()),
        }
    };
    let length = |s: &Source| match s {
        Source::Item(_, t) | Source::Text(t) => t.len(),
        _ => 0,
    };
    let (mut a, mut b) = (bytes(a, length(&b))?, bytes(b, length(&a))?);
    let n = a.len().max(b.len());
    for t in [&mut a, &mut b] {
        let start = t.len();
        t.resize(n, 0);
        fill_dbcs(&mut t[start..], space)?;
    }
    Ok(a.cmp(&b))
}

fn fill_national(target: &mut [u8]) {
    target.chunks_exact_mut(2).for_each(|c| c.copy_from_slice(&[0, b' ']));
}

/// National characters by their bytes, whatever the order of others is.
fn compare_national(a: Source, b: Source) -> Result<Ordering, Fault> {
    let (a, b) = match a {
        Source::Figurative(_) => {
            let b = b.national(2)?;
            (a.national(b.len())?, b)
        }
        _ => {
            let a = a.national(2)?;
            let b = b.national(a.len())?;
            (a, b)
        }
    };
    let n = a.len().max(b.len());
    let padded = |t: &[u8], i: usize| t.get(i).copied().unwrap_or(if i % 2 == 0 { 0 } else { b' ' });
    Ok((0..n).map(|i| padded(&a, i).cmp(&padded(&b, i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal))
}

/// Compares characters, by the order of their bytes or another one. The shorter
/// text is taken to have spaces after it.
pub fn compare(a: Source, b: Source, collation: Option<&Collation>) -> Result<Ordering, Fault> {
    if a.is_national() || b.is_national() {
        return compare_national(a, b);
    }
    if let Some(space) = [a, b].iter().find_map(|s| if let Source::Item(Kind::Dbcs(Some(space), _), _) = s { Some(*space) } else { None }) {
        return compare_dbcs(a, b, space);
    }
    if let (Source::Item(Kind::Dbcs(None, _), a), Source::Item(Kind::Dbcs(None, _), b)) = (a, b) {
        return if a.len() == b.len() { Ok(a.cmp(b)) } else { Err(Fault::DbcsSpace) };
    }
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
    let space = charset::local(b' ');
    let n = a.len().max(b.len());
    let padded = |t: &[u8], i: usize| {
        let c = t.get(i).copied().unwrap_or(space);
        collation.map_or(c, |order| order.position(c))
    };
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
    // With EBCDIC the classes are those of the same ASCII characters.
    if charset::ebcdic() {
        let ascii = viewed(kind, bytes);
        return charset::as_ascii(|| class_test(kind, &ascii, class));
    }
    if kind.is_national() && !matches!(kind, Kind::Number(_)) {
        return class_test(&Kind::Text, &narrow(bytes), class);
    }
    let all = |f: fn(&u8) -> bool| bytes.iter().all(|b| *b == b' ' || f(b));
    match (class, kind) {
        (Class::Numeric, Kind::Number(n)) => n.is_valid(bytes),
        (Class::Numeric, _) => bytes.iter().all(u8::is_ascii_digit),
        (Class::Alphabetic, _) => all(u8::is_ascii_alphabetic),
        (Class::AlphabeticLower, _) => all(u8::is_ascii_lowercase),
        (Class::AlphabeticUpper, _) => all(u8::is_ascii_uppercase),
    }
}

/// How DISPLAY shows numbers: see `run.display-numbers` in `cobaltite-rules`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Readable,
    DigitsAndSign,
    AsStored,
    SignInFront,
    MicroFocus,
}

/// How many digits GnuCOBOL shows for a binary number with this many bytes.
pub fn binary_digits(size: usize) -> usize {
    [0, 3, 5, 8, 10, 13, 15, 17, 20][size.min(8)]
}

/// The bytes of an item as ASCII ones, with [`charset::ascii_view`] if they are characters: not
/// those of binary and packed numbers, floating point numbers or pointers.
fn viewed(kind: &Kind, bytes: &[u8]) -> Vec<u8> {
    let is_characters = match kind {
        Kind::Number(n) => matches!(n.repr, Repr::Zoned(_)),
        Kind::Floating(_) | Kind::Pointer(_) | Kind::Object => false,
        _ => true,
    };
    if is_characters { charset::ascii_view(bytes) } else { bytes.to_vec() }
}

/// What DISPLAY shows of an item, in the characters of the run unit.
pub fn display_as(style: Style, kind: &Kind, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    if charset::ebcdic() {
        let ascii = viewed(kind, bytes);
        return charset::as_ascii(|| display_as(style, kind, &ascii)).map(|shown| charset::from_ascii_view(&shown));
    }
    let n = match kind {
        Kind::Number(n) => n,
        Kind::Pointer(p) if p.is_little => return Ok(format!("0x{:016x}", p.get(bytes)).into_bytes()),
        Kind::Pointer(p) => return Ok(format!("{:010}", p.get(bytes)).into_bytes()),
        Kind::Floating(f) if style == Style::MicroFocus => return f.display_with_exponent(bytes).map(String::into_bytes),
        _ => return display(kind, bytes),
    };
    // As it is stored, as all national characters.
    if matches!(n.repr, Repr::National(_)) {
        return Ok(bytes.to_vec());
    }
    if style == Style::Readable || matches!(n.repr, Repr::Integer { .. }) && style != Style::MicroFocus {
        return display(kind, bytes);
    }
    let zoned = matches!(n.repr, Repr::Zoned(_));
    let mut digits = if zoned {
        let digits = n.characters(bytes)?;
        if !digits.iter().all(u8::is_ascii_digit) {
            return Ok(bytes.to_vec());
        }
        digits
    } else {
        let is_binary = matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. });
        let value = n.get(bytes)?.value.unsigned_abs();
        match style {
            // Those which are not cut to their picture have one digit more, whatever fits.
            Style::MicroFocus if is_binary => {
                let is_cut = matches!(n.repr, Repr::Binary | Repr::Integer { .. });
                let width = n.digits_shown(bytes.len()) as usize + !is_cut as usize;
                let digits = format!("{value:0width$}");
                digits[digits.len() - width..].into()
            }
            Style::DigitsAndSign if is_binary => format!("{value:0width$}", width = binary_digits(bytes.len())).into_bytes(),
            _ => format!("{value:0width$}", width = n.all_digits(bytes.len()) as usize).into_bytes(),
        }
    };
    if !n.signed {
        return Ok(digits);
    }
    if zoned && style == Style::AsStored {
        // With its own sign it is all characters already.
        let at = match n.repr {
            Repr::Zoned(SignPlace::First) => 0,
            Repr::Zoned(SignPlace::Last) => digits.len() - 1,
            _ => return Ok(bytes.to_vec()),
        };
        let digit = (digits[at] - b'0') as usize;
        digits[at] = if n.without_sign(bytes[at]).1 { b"}JKLMNOPQR"[digit] } else { b"{ABCDEFGHI"[digit] };
        return Ok(digits);
    }
    let negative = n.get(bytes)?.is_negative();
    let sign = if negative { b'-' } else { b'+' };
    match n.repr {
        _ if style == Style::AsStored => {
            let last = digits.len() - 1;
            if negative {
                digits[last] = b"}JKLMNOPQR"[(digits[last] - b'0') as usize];
            }
        }
        Repr::Zoned(SignPlace::Trailing) => digits.push(sign),
        Repr::Zoned(SignPlace::Last) if style != Style::SignInFront => digits.push(sign),
        _ => digits.insert(0, sign),
    }
    Ok(digits)
}

/// What GnuCOBOL shows of a number which was computed: in 4 bytes, in 8 or in
/// as many digits as it needs, and without zeros at the end.
///
/// `digits`: for a function with a result of as many digits.
/// In the characters of the run unit.
pub fn display_computed(style: Style, number: &Exact, digits: Option<usize>) -> Vec<u8> {
    computed_in_ascii(style, number, digits).into_iter().map(charset::local).collect()
}

fn computed_in_ascii(style: Style, number: &Exact, digits: Option<usize>) -> Vec<u8> {
    if let Some(digits) = digits {
        return format!("{:0>digits$}", number.parts().0.to_string()).into_bytes();
    }
    let number = number.without_zeros();
    let (value, scale) = number.parts();
    let (is_negative, scale) = (value.is_negative(), scale.max(0) as usize);
    // Of the numbers in 4 bytes only 9 digits are shown. More are lost there
    // in cobc 3.2, which is taken for a mistake.
    let short = if style == Style::Readable { 9 } else { 10 };
    let (width, is_binary) = match (value.to_i32(), value.to_i64()) {
        (Some(_), _) if scale < 10 => (short, true),
        (_, Some(_)) if scale < 19 => (20, true),
        // It is not known without computing them, so there can be a zero before.
        _ => (scale.max((value.bits() as f64 * std::f64::consts::LOG10_2) as usize + 1), false),
    };
    let mut text = format!("{:0>width$}", value.magnitude().to_string()).into_bytes();
    if style == Style::Readable && scale > 0 {
        text.insert(text.len() - scale, b'.');
    }
    match is_negative {
        true if style == Style::Readable || is_binary => text.insert(0, b'-'),
        true => text.push(b'-'),
        false => {}
    }
    text
}

/// The same with a decimal point, and a sign if it can have one.
fn display(kind: &Kind, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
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
            // Only those of the picture are shown, even if it has more.
            if n.repr == Repr::WholeBinary {
                (n.characters(bytes)?, value < 0)
            } else {
                let width = n.all_digits(bytes.len()) as usize;
                (format!("{:0width$}", value.unsigned_abs()).into_bytes(), value < 0)
            }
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

    const N: Kind = Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs: Signs::Ascii });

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
        let c = |a, b| compare(a, b, None).unwrap();
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB  ")), Ordering::Equal);
        assert_eq!(c(Source::Text(b"AB"), Source::Text(b"AB\0")), Ordering::Greater);
        assert_eq!(c(Source::Item(&N, b"01r"), Source::Text(b"012")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::Space), Source::Item(&N, b"   ")), Ordering::Equal);
        assert_eq!(c(Source::Figurative(&Figurative::HighValue), Source::Text(b"zz")), Ordering::Greater);
    }

    #[test]
    fn displayed_without_a_point() {
        let show = |style, repr, signed, bytes: &[u8]| {
            let n = Number { repr, digits: 3, scale: 1, signed, signs: Signs::Ascii };
            String::from_utf8(display_as(style, &Kind::Number(n), bytes).unwrap()).unwrap()
        };
        use {Repr::*, SignPlace::*, Style::*};
        let all = |repr, signed, bytes: &[u8]| [show(AsStored, repr, signed, bytes), show(DigitsAndSign, repr, signed, bytes)];
        assert_eq!(all(Zoned(Last), false, b"123"), ["123", "123"]);
        assert_eq!(all(Zoned(Last), true, b"123"), ["12C", "123+"]);
        assert_eq!(all(Zoned(Last), true, b"12s"), ["12L", "123-"]);
        assert_eq!(all(Zoned(First), true, b"023"), ["{23", "+023"]);
        assert_eq!(all(Zoned(First), true, b"q23"), ["J23", "-123"]);
        assert_eq!(all(Zoned(Leading), true, b"-123"), ["-123", "-123"]);
        assert_eq!(all(Zoned(Trailing), true, b"123-"), ["123-", "123-"]);
        assert_eq!(all(Zoned(Last), true, b"AB0"), ["AB0", "AB0"]);
        assert_eq!(all(Packed, true, &[0x12, 0x3C]), ["123", "+123"]);
        assert_eq!(all(Packed, true, &[0x12, 0x0D]), ["12}", "-120"]);
        assert_eq!(all(Binary, true, &[0xFF, 0xFE]), ["00K", "-00002"]);
        assert_eq!(all(Binary, false, &[0, 2]), ["002", "00002"]);
        // From the table for DISPSIGN(SEP).
        let sep = |repr, signed, bytes: &[u8]| show(SignInFront, repr, signed, bytes);
        assert_eq!([sep(Binary, false, &[0, 111]), sep(Binary, true, &[0, 111]), sep(Binary, true, &[0xFF, 0x91])], ["111", "+111", "-111"]);
        assert_eq!([sep(Packed, true, &[0x22, 0x2C]), sep(Packed, true, &[0x22, 0x2D])], ["+222", "-222"]);
        assert_eq!([sep(Zoned(Last), false, b"333"), sep(Zoned(Last), true, b"333"), sep(Zoned(Last), true, b"33s")], ["333", "+333", "-333"]);
        assert_eq!([sep(Zoned(First), true, b"333"), sep(Zoned(First), true, b"s33"), sep(Zoned(Trailing), true, b"123-")], ["+333", "-333", "123-"]);
    }

    #[test]
    fn displayed() {
        let show = |digits, scale, signed, bytes: &[u8]| {
            let n = Number { repr: Repr::Zoned(SignPlace::Last), digits, scale, signed, signs: Signs::Ascii };
            String::from_utf8(display(&Kind::Number(n), bytes).unwrap()).unwrap()
        };
        assert_eq!(show(5, 2, true, b"0015p"), "-001.50");
        assert_eq!(show(3, -2, false, b"123"), "12300");
        assert_eq!(show(2, 4, false, b"12"), ".0012");
        assert_eq!(show(2, 2, false, b"12"), ".12");
    }
}

/// Of a MOVE of characters to an item which starts within the source, after its start: how far after
/// it, for `Program::byte_moves` of cobaltite-ir. `None` if it does not, or if they are not both
/// alphanumeric items or groups.
pub fn forward_overlap(source_kind: &Kind, source: std::ops::Range<usize>, target_kind: &Kind, target: usize) -> Option<usize> {
    let is_characters = |k: &Kind| matches!(k, Kind::Text | Kind::RightText);
    (is_characters(source_kind) && is_characters(target_kind) && source.start < target && target < source.end).then(|| target - source.start)
}

/// Such a MOVE with BYTE-MODE-MOVE of Micro Focus, which moves one byte after the other
/// (HRCDRHCDIR8G): what was moved is moved again, so each byte is that of the source `distance`
/// bytes before. `Err` with the reason to end the program where it is not known what it does:
/// without BYTE-MODE-MOVE, and to a justified item.
pub fn move_overlapping(by_bytes: bool, source: &[u8], distance: usize, target_kind: &Kind, target: &mut [u8], name: &str) -> Result<(), String> {
    if !by_bytes {
        return Err(format!(
            "not supported: a MOVE from {name} to an item which starts within it, without BYTE-MODE-MOVE, with which several bytes are moved at once, how many depends on the system"
        ));
    }
    if !matches!(target_kind, Kind::Text) {
        return Err(format!("not supported: a MOVE from {name} to a justified item which starts within it, as it is not known in which order BYTE-MODE-MOVE moves its bytes"));
    }
    let n = source.len().min(target.len());
    for (i, byte) in target[..n].iter_mut().enumerate() {
        *byte = source[i % distance];
    }
    target[n..].fill(charset::local(b' '));
    Ok(())
}

/// Why a MOVE ends the program which has more targets after one which started within the source,
/// see [`move_overlapping`].
pub fn moved_over(name: &str) -> String {
    format!("not supported: a MOVE from {name} to more items after one which starts within it, as it is not known whether they get what it was or what it is then")
}
