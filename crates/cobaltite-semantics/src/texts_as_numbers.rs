//! [MF] What a nonnumeric literal is for a number or a numeric-edited item to which it is moved: the one place which decides it,
//! for `check` (`crate::types`) and for the lowering of `cobaltite-ir`, with the texts of both.
//!
//! - A nonnumeric item is moved "as if the sending item were described as an unsigned numeric integer", and of a literal
//!   "whose contents do not represent an integer, an error is reported, and zero moved to the target" (HRLHLHPDFA02).
//!   Whether digits with a sign or with spaces around them represent one, the page does not tell: the point UAR014.
//! - ALL is repeated "until the size of the resultant string is greater than or equal to the number of character positions in
//!   the associated data item" (HRLHLHCLANU014F004). Which positions a number has that is not of USAGE DISPLAY or NATIONAL, the
//!   page does not tell: the point UAR015, where the result depends on it.
//!
//! Whether the rule holds in a program is `Settings::texts_are_integers`.

use cobaltite_rules::unspecified::{registry, Decision, Policy};
use cobaltite_rules::options::Settings;

/// Why a numeric-edited item cannot have a VALUE with a sign, nor a level 88 of one.
pub const SIGNED_EDITED_VALUE: &str = "a numeric-edited item cannot have a numeric VALUE with a sign, only a signed numeric item can (HRLHLHPDF40R)";

/// The item to which it is moved.
#[derive(Clone, Copy, Debug)]
pub struct Receiver {
    /// Its character positions; `None` for a number which is not of USAGE DISPLAY or NATIONAL.
    pub positions: Option<usize>,
    /// How many digits before the decimal point it keeps of any number, if a MOVE always cuts it to its picture.
    pub kept: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAsNumber {
    /// Its value, and how many digits it has.
    Integer(i128, u32),
    /// Zero is moved, and an error reported: [`not_an_integer`].
    NoInteger,
    /// UAR014
    SignedOrSpaced,
    /// UAR015
    UnknownPositions,
}

/// The most digits which a number has (HRLHLHPDF40G).
const MOST: usize = 38;

/// What `text`, or ALL with it, is for `to`. `ebcdic`: whether its characters are in EBCDIC.
pub fn text_as_number(text: &[u8], is_all: bool, ebcdic: bool, to: Receiver) -> TextAsNumber {
    let text = as_ascii(text, ebcdic);
    let repeated = |n: usize| number_in(&text.iter().copied().cycle().take(n.max(1)).collect::<Vec<u8>>());
    match (is_all, to.positions) {
        (false, _) => number_in(&text),
        (true, Some(n)) => repeated(n),
        (true, None) => {
            // Where each number of positions gives the same, it does not matter which one it is.
            let kept = |found: TextAsNumber| match found {
                TextAsNumber::Integer(value, _) => {
                    let value = to.kept.and_then(|k| 10i128.checked_pow(k)).map_or(value, |unit| value % unit);
                    TextAsNumber::Integer(value, value.to_string().len() as u32)
                }
                other => other,
            };
            let first = kept(repeated(1));
            let is_same = (2..=text.len().max(MOST)).all(|n| kept(repeated(n)) == first);
            if is_same { first } else { TextAsNumber::UnknownPositions }
        }
    }
}

fn number_in(text: &[u8]) -> TextAsNumber {
    let are_digits = |t: &[u8]| !t.is_empty() && t.iter().all(u8::is_ascii_digit);
    if are_digits(text) {
        let last = &text[text.len().saturating_sub(MOST)..];
        return TextAsNumber::Integer(last.iter().fold(0, |v, d| v * 10 + i128::from(d - b'0')), last.len() as u32);
    }
    // Spaces only: a tab is no space, and so no part of a number.
    let bare = without_spaces(text);
    let is_sign = |c: &u8| matches!(c, b'+' | b'-');
    let without_sign = match bare {
        [first, rest @ ..] if is_sign(first) => rest,
        [rest @ .., last] if is_sign(last) => rest,
        _ => bare,
    };
    if are_digits(without_spaces(without_sign)) { TextAsNumber::SignedOrSpaced } else { TextAsNumber::NoInteger }
}

fn without_spaces(mut text: &[u8]) -> &[u8] {
    while let [b' ', rest @ ..] | [rest @ .., b' '] = text {
        text = rest;
    }
    text
}

/// The characters which matter here in ASCII; of EBCDIC every other one is a letter.
fn as_ascii(text: &[u8], ebcdic: bool) -> Vec<u8> {
    let of = |b: &u8| match *b {
        b if !ebcdic => b,
        b @ 0xF0..=0xF9 => b - 0xF0 + b'0',
        0x40 => b' ',
        0x4E => b'+',
        0x60 => b'-',
        _ => b'x',
    };
    text.iter().map(of).collect()
}

/// The error of the page for `written`, a literal which is no integer, moved to the item `name`.
pub fn not_an_integer(written: &str, name: &str) -> String {
    format!("{written} does not represent an integer, so zero is moved to {name} (HRLHLHPDFA02)")
}

/// The refusal of a point, which every level has, as there is no value to take.
pub fn refusal(found: TextAsNumber, written: &str, name: &str, policy: &Policy) -> Option<String> {
    let (decided, place) = match found {
        TextAsNumber::SignedOrSpaced => (
            registry().decide("UAR014", policy),
            format!("not supported: moving {written} to {name}, as no page tells whether digits with a sign or with spaces represent an integer (HRLHLHPDFA02)"),
        ),
        TextAsNumber::UnknownPositions => (
            registry().decide("UAR015", policy),
            format!("not supported: MOVE ALL to {name}, as no page tells how many character positions a number has which is not of USAGE DISPLAY or NATIONAL (HRLHLHCLANU014F004)"),
        ),
        TextAsNumber::Integer(..) | TextAsNumber::NoInteger => return None,
    };
    match decided {
        Decision::Refuse(r) => Some(r.with(&place)),
        Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    }
}

/// The characters of a nonnumeric literal as the source has it, with whether it is ALL with one: quoted, a control literal,
/// hexadecimal or null-terminated. One without a character is a space. They are in ASCII, or UTF-8, whose other characters are no digits either. `None` for all others.
pub(crate) fn characters_of(source: &str, settings: &Settings) -> Option<(Vec<u8>, bool)> {
    let source = source.trim();
    if source.get(..4).is_some_and(|w| w.eq_ignore_ascii_case("ALL ")) {
        return characters_of(&source[4..], settings).filter(|(_, is_all)| !is_all).map(|(text, _)| (text, true));
    }
    let text = match source.chars().next()? {
        '"' | '\'' => unquoted(source).map(|t| if t.is_empty() { crate::EMPTY_LITERAL.to_string() } else { t })?.into_bytes(),
        'C' | 'c' => crate::control_literal(&source[1..]).ok()?.into_bytes(),
        'Z' | 'z' => {
            let mut text = unquoted(&source[1..])?.into_bytes();
            text.push(0);
            text
        }
        // With ACU H"..." is one too, and else a number.
        c if matches!(c, 'X' | 'x') || settings.acu && matches!(c, 'H' | 'h') => {
            let digits: Vec<u8> = unquoted(&source[1..])?.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
            let bytes: Vec<u8> = digits.chunks_exact(2).map(|d| d[0] << 4 | d[1]).collect();
            as_ascii(&bytes, settings.rules.storage.ebcdic == Some(true))
        }
        _ => return None,
    };
    (!text.is_empty()).then_some((text, false))
}

fn unquoted(text: &str) -> Option<String> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let pieces: Vec<&str> = text[1..].strip_suffix(quote)?.split(&format!("{quote}{quote}")).collect();
    (!pieces.iter().any(|p| p.contains(quote))).then(|| pieces.join(&quote.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DISPLAY_3: Receiver = Receiver { positions: Some(3), kept: None };
    const PACKED_3: Receiver = Receiver { positions: None, kept: Some(3) };
    const PACKED_1: Receiver = Receiver { positions: None, kept: Some(1) };
    const BINARY: Receiver = Receiver { positions: None, kept: None };

    /// Digits are an unsigned integer, others none; digits with a sign or spaces are the point UAR014, and a tab is no space.
    #[test]
    fn literals_hrlhlhpdfa02() {
        use TextAsNumber::*;
        let of = |text: &str| text_as_number(text.as_bytes(), false, false, DISPLAY_3);
        assert_eq!(of("0012"), Integer(12, 4));
        assert_eq!(of(&"9".repeat(40)), Integer(10i128.pow(38) - 1, 38));
        for text in ["1.5", "AB", " ", "-", "", "+-1", "1 2", "\t12", "é", "12\0"] {
            assert_eq!(of(text), NoInteger, "{text:?}");
        }
        for text in ["-5", "+5", "5-", "5+", " 12", "12 ", "- 5", " 5 - "] {
            assert_eq!(of(text), SignedOrSpaced, "{text:?}");
        }
    }

    /// ALL counts the positions of a DISPLAY item. Of another number they are not known, which only matters where the
    /// result depends on them.
    #[test]
    fn all_hrlhlhclanu014f004() {
        use TextAsNumber::*;
        let of = |text: &str, to| text_as_number(text.as_bytes(), true, false, to);
        assert_eq!(of("12", DISPLAY_3), Integer(121, 3));
        assert_eq!(of("123X", DISPLAY_3), Integer(123, 3));
        assert_eq!(of("1.", DISPLAY_3), NoInteger);
        for to in [PACKED_3, BINARY] {
            assert_eq!(of("0", to), Integer(0, 1));
            assert_eq!(of("AB", to), NoInteger);
            for text in ["1", "12", "1X", "01", "5 "] {
                assert_eq!(of(text, to), UnknownPositions, "{text}");
            }
        }
        // One digit is kept of 1, 11, 111, but not the same one of 1, 12, 121.
        assert_eq!(of("1", PACKED_1), Integer(1, 1));
        assert_eq!(of("12", PACKED_1), UnknownPositions);
    }

    /// The digits, the space and the signs of EBCDIC.
    #[test]
    fn ebcdic_hrlhlhpdfa02() {
        let of = |text: &[u8]| text_as_number(text, false, true, DISPLAY_3);
        assert_eq!(of(&[0xF1, 0xF2]), TextAsNumber::Integer(12, 2));
        assert_eq!(of(&[0x40, 0xF2]), TextAsNumber::SignedOrSpaced);
        assert_eq!(of(&[0x60, 0xF2]), TextAsNumber::SignedOrSpaced);
        assert_eq!(of(b"12"), TextAsNumber::NoInteger);
    }
}
