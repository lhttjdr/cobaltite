//! National characters: UTF-16 with the first byte first, as on the mainframe.
//! Each position has two bytes, so that a character beyond U+FFFF takes two
//! positions.
//!
//! Other characters are UTF-8 when they become national ones, and what
//! national ones become. Where the mainframe would put substitution characters
//! this is a [`Fault`], as which ones there are depends on its code page.

use crate::{Fault, Figurative};

/// Characters as national ones.
pub fn national(text: &[u8]) -> Result<Vec<u8>, Fault> {
    let text = std::str::from_utf8(text).map_err(|_| Fault::NotCharacters)?;
    Ok(text.encode_utf16().flat_map(u16::to_be_bytes).collect())
}

/// National characters as others. A half of a pair alone has none.
pub fn characters_of_national(bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    String::from_utf16(&positions(bytes)).map(String::into_bytes).map_err(|_| Fault::NotCharacters)
}

pub(crate) fn positions(bytes: &[u8]) -> Vec<u16> {
    bytes.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect()
}

/// Those of ASCII with one byte, and 0xFF for all others.
pub(crate) fn narrow(bytes: &[u8]) -> Vec<u8> {
    positions(bytes).into_iter().map(|c| u8::try_from(c).ok().filter(u8::is_ascii).unwrap_or(0xFF)).collect()
}

/// The other way round, for what is ASCII.
pub(crate) fn widen(text: &[u8]) -> Vec<u8> {
    text.iter().flat_map(|&b| [0, b]).collect()
}

/// A constant where national characters are needed, repeated to this number of
/// bytes.
pub fn national_figurative(f: &Figurative, length: usize) -> Result<Vec<u8>, Fault> {
    let one = match f {
        Figurative::Zero => vec![0, b'0'],
        Figurative::Space => vec![0, b' '],
        Figurative::HighValue => vec![0xFF; 2],
        Figurative::LowValue => vec![0; 2],
        Figurative::Quote => vec![0, b'"'],
        Figurative::Character(c) => national(&[*c])?,
        Figurative::All(text) => national(text)?,
        Figurative::AllNational(text) => text.clone(),
    };
    Ok(one.into_iter().cycle().take(length).collect())
}

/// Without regard to anything but the letters themselves: what has another
/// length, such as the capitals of `ß`, stays as it is, as it does in
/// UnicodeData.txt.
pub fn change_case(bytes: &[u8], upper: bool) -> Vec<u8> {
    let one = |c: char| {
        let mut all: (std::char::ToUppercase, std::char::ToLowercase) = (c.to_uppercase(), c.to_lowercase());
        let (first, more) = if upper { (all.0.next(), all.0.next()) } else { (all.1.next(), all.1.next()) };
        match (first, more) {
            (Some(new), None) if new.len_utf16() == c.len_utf16() => new,
            // Its one lowercase letter there is a plain i.
            _ if c == '\u{130}' && !upper => 'i',
            _ => c,
        }
    };
    let mut out = Vec::with_capacity(bytes.len());
    for c in char::decode_utf16(positions(bytes)) {
        match c {
            Ok(c) => out.extend(one(c).encode_utf16(&mut [0; 2]).iter().flat_map(|u| u.to_be_bytes())),
            Err(half) => out.extend(half.unpaired_surrogate().to_be_bytes()),
        }
    }
    out
}

/// In reverse order, where a pair stays as it is.
pub fn reverse(bytes: &[u8]) -> Result<Vec<u8>, Fault> {
    let text = String::from_utf16(&positions(bytes)).map_err(|_| Fault::NotCharacters)?;
    Ok(text.chars().rev().collect::<String>().encode_utf16().flat_map(u16::to_be_bytes).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{class_test, compare, move_to, Class, Editing, Kind, Number, Repr, SignPlace, Source};
    use std::cmp::Ordering;

    fn n(text: &str) -> Vec<u8> {
        national(text.as_bytes()).unwrap()
    }

    fn moved(kind: &Kind, size: usize, source: Source) -> Vec<u8> {
        let mut bytes = vec![0x55; size];
        move_to(kind, &mut bytes, source).unwrap();
        bytes
    }

    #[test]
    fn characters() {
        assert_eq!(n("aé€😀"), [0, b'a', 0, 0xE9, 0x20, 0xAC, 0xD8, 0x3D, 0xDE, 0]);
        assert_eq!(characters_of_national(&n("aé€😀")).unwrap(), "aé€😀".as_bytes());
        assert_eq!(national(&[0xFF]), Err(Fault::NotCharacters));
        assert_eq!(characters_of_national(&[0xD8, 0x3D]), Err(Fault::NotCharacters));
        assert_eq!(reverse(&n("a😀b")).unwrap(), n("b😀a"));
        assert_eq!(change_case(&n("aßéǆz"), true), n("AßÉǄZ"));
        assert_eq!(change_case(&n("AİÉΣ"), false), n("aiéσ"));
    }

    #[test]
    fn moves() {
        assert_eq!(moved(&Kind::National, 6, Source::Text(b"ab")), n("ab "));
        assert_eq!(moved(&Kind::National, 2, Source::National(&n("ab"))), n("a"));
        assert_eq!(moved(&Kind::RightNational, 6, Source::Text(b"ab")), n(" ab"));
        assert_eq!(moved(&Kind::RightNational, 2, Source::Text(b"ab")), n("b"));
        assert_eq!(moved(&Kind::National, 6, Source::Figurative(&Figurative::All(b"ab".to_vec()))), n("aba"));
        assert_eq!(moved(&Kind::National, 4, Source::Figurative(&Figurative::HighValue)), [0xFF; 4]);
        let edited = Kind::NationalEdited(Editing::text("NNBN/N").unwrap());
        assert_eq!(moved(&edited, 12, Source::Text(b"abcd")), n("ab c/d"));
        let sum = Kind::NationalEdited(Editing::numeric("ZZ9.99", 5, 2, false, false).unwrap());
        assert_eq!(moved(&sum, 12, Source::Literal(crate::Decimal::new(-125, 1), 3)), n(" 12.50"));
        let number = Kind::Number(Number { repr: Repr::Packed, digits: 5, scale: 2, signed: false, signs: crate::Signs::Ascii });
        assert_eq!(moved(&number, 3, Source::Item(&sum, &n(" 12.50"))), [0x01, 0x25, 0x0F]);
    }

    #[test]
    fn numbers() {
        let kind = Kind::Number(Number { repr: Repr::National(SignPlace::Trailing), digits: 3, scale: 0, signed: true, signs: crate::Signs::Ascii });
        assert_eq!(moved(&kind, 8, Source::Literal(crate::Decimal::new(-12, 0), 2)), n("012-"));
        assert_eq!(moved(&Kind::Text, 4, Source::Item(&kind, &n("012-"))), b"012 ");
        assert_eq!(moved(&Kind::National, 8, Source::Item(&kind, &n("012-"))), n("012 "));
        assert!(class_test(&kind, &n("012-"), Class::Numeric));
        assert!(!class_test(&kind, &n("012 "), Class::Numeric));
        let digits = Kind::Number(Number { repr: Repr::Packed, digits: 3, scale: 0, signed: false, signs: crate::Signs::Ascii });
        assert_eq!(moved(&digits, 2, Source::National(&n("042"))), [0x04, 0x2F]);
        assert_eq!(move_to(&digits, &mut [0; 2], Source::National(&n("４２"))), Err(Fault::NotNumeric));
    }

    #[test]
    fn comparison() {
        let order = |a: Source, b: Source| compare(a, b, None).unwrap();
        assert_eq!(order(Source::National(&n("ab")), Source::Text(b"ab  ")), Ordering::Equal);
        assert_eq!(order(Source::National(&n("ab")), Source::Figurative(&Figurative::All(b"ab".to_vec()))), Ordering::Equal);
        // By the units of UTF-16, not by the characters.
        assert_eq!(order(Source::National(&n("\u{FF5E}")), Source::National(&n("😀"))), Ordering::Greater);
        assert!(class_test(&Kind::National, &n("a B"), Class::Alphabetic));
        assert!(!class_test(&Kind::National, &n("é"), Class::Alphabetic));
    }
}
