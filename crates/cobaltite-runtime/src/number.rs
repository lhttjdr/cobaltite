//! How numbers are stored.

use std::borrow::Cow;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

use crate::charset;
use crate::decimal::power;
use crate::national::{narrow, widen};
use crate::{Arithmetic, Decimal, Fault, Form};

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

/// The description of a numeric item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Number {
    pub repr: Repr,
    pub digits: u32,
    pub scale: i32,
    pub signed: bool,
    /// A zoned item with its sign in the first or last digit has it as IBM does: `{` and `A` to
    /// `I` for positive numbers, `}` and `J` to `R` for negative ones (`SIGN"EBCDIC"` of Micro
    /// Focus, HRLHLHCLANU933). Otherwise positive numbers have the digit itself, and negative ones
    /// the digit with the bit [`MINUS`].
    #[serde(default)]
    pub ebcdic_sign: bool,
}

pub(crate) const MINUS: u8 = 0x40; // 'p' is '0' with this bit.

impl Number {
    /// A signed integer for the program's own use: an index or a counter.
    pub const fn counter(digits: u32) -> Number {
        Number { repr: Repr::Native { is_little: true }, digits, scale: 0, signed: true, ebcdic_sign: false }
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

    /// The digits which the largest number in so many bytes has.
    pub fn digits_of_bytes(size: usize) -> u32 {
        (0..size).fold(BigInt::from(1), |n, _| n * 256u32).to_string().len() as u32
    }

    pub fn form(&self) -> Form {
        // Only how many are shown is another matter for these.
        let repr = if self.repr == Repr::WholeBinary { Repr::Native { is_little: false } } else { self.repr };
        let digits = Number { repr, ..*self }.all_digits(if self.digits <= 4 { 2 } else if self.digits <= 9 { 4 } else { 8 });
        Form { integer: (digits as i32 - self.scale).max(0) as u32, decimals: self.scale.max(0) as u32 }
    }

    /// The digits it can have with this many bytes.
    pub(crate) fn all_digits(&self, size: usize) -> u32 {
        match (self.repr, size) {
            (Repr::Native { .. }, 1) => 3,
            (Repr::Native { .. }, 2) => 5,
            (Repr::Native { .. }, 4) => 10,
            (Repr::Native { .. }, 8) => 19 + !self.signed as u32,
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
            return charset::as_ascii(|| n.get(&narrow(bytes)));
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
            Repr::Zoned(_) => {
                let (digits, negative) = self.zoned(bytes);
                let mut value = 0i128;
                for d in digits.iter() {
                    let d = d & 0x0F;
                    if d > 9 {
                        return Err(Fault::NotNumeric);
                    }
                    value = value * 10 + d as i128;
                }
                if negative { -value } else { value }
            }
            Repr::Packed => {
                let mut value = 0i128;
                let (last, rest) = bytes.split_last().ok_or(Fault::NotNumeric)?;
                for n in rest.iter().flat_map(|b| [b >> 4, b & 15]).chain([last >> 4]) {
                    if n > 9 {
                        return Err(Fault::NotNumeric);
                    }
                    value = value * 10 + n as i128;
                }
                match last & 15 {
                    0..=9 => return Err(Fault::NotNumeric),
                    0xB | 0xD if self.signed => -value,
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
                    i128::from_le_bytes(all)
                }
            }
        };
        Ok(Decimal::new(value, self.scale))
    }

    /// As JSON GENERATE and XML GENERATE write it: without zeros at the front, but at
    /// least one digit before the point, and all decimals. A binary number which is cut
    /// to its picture has only those digits.
    pub fn generated(&self, bytes: &[u8], point: char) -> Result<String, Fault> {
        let mut value = self.get(bytes)?.value;
        if self.repr == Repr::Binary {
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
    /// are as they are. With the signs of IBM those of Micro Focus are read as well, which its
    /// runtime does (HRCDRHCDIR61), but not with EBCDIC, whose page does not tell it.
    pub(crate) fn without_sign(&self, b: u8) -> (u8, bool) {
        match b {
            b'{' if self.ebcdic_sign => (b'0', false),
            b'A'..=b'I' if self.ebcdic_sign => (b - b'A' + b'1', false),
            b'}' if self.ebcdic_sign => (b'0', true),
            b'J'..=b'R' if self.ebcdic_sign => (b - b'J' + b'1', true),
            b'p'..=b'y' if self.ebcdic_sign && !charset::viewed() => (b & !MINUS, true),
            _ if self.ebcdic_sign => (b, false),
            _ if b & 0xF0 == 0x70 => (b & !MINUS, true),
            _ => (b, false),
        }
    }

    /// A digit with the sign in it.
    fn with_sign(&self, digit: u8, negative: bool) -> u8 {
        match (self.ebcdic_sign, negative) {
            (true, false) => b"{ABCDEFGHI"[(digit - b'0') as usize],
            (true, true) => b"}JKLMNOPQR"[(digit - b'0') as usize],
            (false, false) => digit,
            (false, true) => digit | MINUS,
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
        let value = self.get(bytes)?.value.unsigned_abs() % power(self.digits) as u128;
        Ok(format!("{value:0width$}", width = self.digits as usize).into_bytes())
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
                    match (with_sign, self.ebcdic_sign) {
                        (false, _) => b.is_ascii_digit(),
                        (true, false) => b.is_ascii_digit() || (b'p'..=b'y').contains(b),
                        (true, true) => matches!(b, b'{' | b'}' | b'A'..=b'R'),
                    }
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
                let sign = bytes.last().map_or(0, |b| b & 15);
                self.get(bytes).is_ok() && if self.signed { matches!(sign, 0xC | 0xD | 0xF) } else { sign == 0xF }
            }
            Repr::National(_) => unreachable!("is narrow"),
            Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => true,
        }
    }

    /// Stores a number, aligned by the decimal point. If digits are lost at
    /// the front that is a size error: it tells so and does not store
    /// anything if `checked`, and otherwise stores the others.
    pub fn put(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> bool {
        let value = number.digits(self.scale, rounded);
        let bits = 8 * bytes.len() as u32;
        if let Repr::Wrapped { .. } = self.repr {
            if checked && value.abs() >= BigInt::from(power(self.digits)) {
                return false;
            }
            let value = value % (BigInt::from(1) << bits);
            self.write(bytes, value.to_i128().expect("a number which fits its field"));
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
        self.write(bytes, value.to_i128().expect("a number which fits its field"));
        true
    }

    fn write(&self, bytes: &mut [u8], value: i128) {
        if let Some(n) = self.narrow() {
            let mut all = vec![0; bytes.len() / 2];
            charset::as_ascii(|| n.write(&mut all, value));
            bytes.copy_from_slice(&widen(&all));
            return;
        }
        if self.is_ebcdic() {
            let mut ascii = vec![0; bytes.len()];
            charset::as_ascii(|| self.write(&mut ascii, value));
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
                let sign = if !self.signed { 0xF } else if value < 0 { 0xD } else { 0xC };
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
            Repr::Zoned(place) => {
                let separate = self.signed && matches!(place, SignPlace::Leading | SignPlace::Trailing);
                let sign = if value < 0 { b'-' } else { b'+' };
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
                if (value < 0 || self.signed && self.ebcdic_sign) && !separate && !digits.is_empty() {
                    let at = if place == SignPlace::First { 0 } else { digits.len() - 1 };
                    digits[at] = self.with_sign(digits[at], value < 0);
                }
            }
        }
    }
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

    #[test]
    fn bytes() {
        let n = |repr| Number { repr, digits: 3, scale: 1, signed: true, ebcdic_sign: false };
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

    #[test]
    fn digits_lost() {
        let mut n = Number { repr: Repr::Binary, digits: 3, scale: 0, signed: false, ebcdic_sign: false };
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
        let z = Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: false, ebcdic_sign: false };
        // The zones do not matter, as on the mainframe.
        assert_eq!(z.get(b"  5").unwrap().value, 5);
        assert!(!z.is_valid(b"  5"));
        assert_eq!(z.get(b"1:5").unwrap_err(), Fault::NotNumeric);
        let p = Number { repr: Repr::Packed, ..z };
        assert_eq!(p.get(&[0, 0]).unwrap_err(), Fault::NotNumeric);
        assert_eq!(p.get(b"  ").unwrap_err(), Fault::NotNumeric);
    }

    #[test]
    fn signs_of_ibm() {
        let last = Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, ebcdic_sign: true };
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
}
