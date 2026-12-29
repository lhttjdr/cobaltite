//! [GC] A MOVE of characters to a number, as cobc 3.2 makes a number of them, measured with it (docs/evidence/README.md):
//! alphanumeric items and parts of them, results of functions, what UNSTRING finds, and the record of READ INTO and RETURN INTO.
//!
//! The characters are a number if they are digits, with one `+` or `-` before all of them, one decimal point and, anywhere,
//! spaces, tabs, line ends and the other one of `.` and `,`: `"12  "` is 12, `" -1.5"` is -1.5 and `"1,234"` is 1234. Others give
//! zero in packed and binary items, in items with decimals and in edited items. In an integer of USAGE DISPLAY cobc leaves
//! the first digits, zero or the last ones, by the place and the number of the others: that is refused.

use crate::{charset, Decimal, Fault, Kind, Repr, Source};

/// What [`Fault::NotMoved`] says; the Java translation throws the same text.
pub(crate) const NOT_MOVED: &str = "not supported: a MOVE of characters which are no number to an integer of USAGE DISPLAY: cobc 3.2 leaves some \
     of their digits or zero there, by rules which are not followed (docs/dialects/compatibility/execution.md)";

/// The most digits which a number can have.
const DIGITS: usize = 38;

/// The number which the source is for `target`; `None` where this rule does not count: for another source than characters, for
/// a floating-point item, whose rule is another one, and for a target which is no number.
pub(crate) fn number_for(target: &Kind, source: Source) -> Option<Result<Decimal, Fault>> {
    if !crate::number::moves_by_characters() {
        return None;
    }
    let text = match source {
        Source::Text(text) | Source::Item(Kind::Text | Kind::RightText, text) => text,
        Source::Item(Kind::Edited(e), text) if !e.is_numeric => text,
        _ => return None,
    };
    let (scale, is_zoned_integer) = match target {
        Kind::Number(n) => (n.scale, matches!(n.repr, Repr::Zoned(_) | Repr::National(_)) && n.scale <= 0),
        Kind::Edited(e) | Kind::NationalEdited(e) if e.is_numeric => (e.scale(), false),
        _ => return None,
    };
    Some(match number(text, scale.max(0) as usize, crate::running::comma_is_point()) {
        Some(n) => Ok(n),
        None if is_zoned_integer => Err(Fault::NotMoved),
        None => Ok(Decimal::ZERO),
    })
}

/// The number with at most `scale` decimals and [`DIGITS`] digits, the last ones before the point; `None` if it is none. `,` is the point
/// where the program with the statement has DECIMAL-POINT IS COMMA.
fn number(text: &[u8], scale: usize, comma_is_point: bool) -> Option<Decimal> {
    let point = if comma_is_point { b',' } else { b'.' };
    let (mut whole, mut decimals) = (Vec::new(), Vec::new());
    let (mut sign, mut has_point) = (None, false);
    for &b in text {
        let c = if charset::ebcdic() { charset::to_ascii(b) } else { b };
        match c {
            b'0'..=b'9' if has_point => decimals.push(c - b'0'),
            b'0'..=b'9' => whole.push(c - b'0'),
            _ if c == point && !has_point => has_point = true,
            _ if c == point => return None,
            b'+' | b'-' if sign.is_none() && whole.is_empty() && !has_point => sign = Some(c),
            b' ' | b'\t'..=b'\r' | b'.' | b',' => {}
            _ => return None,
        }
    }
    let scale = scale.min(DIGITS);
    decimals.truncate(scale);
    let first = whole.len().saturating_sub(DIGITS - scale);
    let value = whole[first..].iter().chain(&decimals).fold(0i128, |n, d| n * 10 + i128::from(*d));
    Some(Decimal::new(if sign == Some(b'-') { -value } else { value }, decimals.len() as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Measured with cobc 3.2, -std=default, ibm and mf.
    #[test]
    fn characters_as_numbers_cobc_3_2() {
        let at = |text: &str, scale, comma| number(text.as_bytes(), scale, comma).map(|n| (n.value, n.scale));
        let point = |text| at(text, 2, false);
        for (text, value) in [
            ("12  ", (12, 0)), (" 1 2", (12, 0)), ("+12 ", (12, 0)), ("- 12", (-12, 0)), (" -1.5", (-15, 1)), ("1,234", (1234, 0)), (",12", (12, 0)),
            ("12. ", (12, 0)), ("1 . 5", (15, 1)), (".125", (12, 2)), ("\t12\n", (12, 0)), ("    ", (0, 0)), ("-   ", (0, 0)), (".", (0, 0)),
        ] {
            assert_eq!(point(text), Some(value), "{text:?}");
        }
        for text in ["12-", "+-12", "1-2", "1.2.", "..1", "12a", "a12", "12\0", "$12", "12CR", "001r", "-+1", ".-5"] {
            assert_eq!(point(text), None, "{text:?}");
        }
        assert_eq!(at("1.234,5", 2, true), Some((12345, 1)));
        assert_eq!(at("1,2,3", 2, true), None);
        // More digits than a number has: the last ones before the point.
        assert_eq!(at(&("1".to_string() + &"2".repeat(38)), 0, false), Some((22222222222222222222222222222222222222, 0)));
        let last: i128 = ("9".repeat(37) + "5").parse().unwrap();
        assert_eq!(at(&("9".repeat(40) + ".5"), 1, false), Some((last, 1)));
    }
}
