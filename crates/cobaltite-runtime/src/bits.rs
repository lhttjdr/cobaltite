//! [MF] Bit data items: USAGE BIT (HRLHLHPDF40Q) and bit groups (HRLHLHPDF40V), whose places are bits.
//!
//! The first position is the high-order bit: BOOLEAN-OF-INTEGER gives the bits of a binary number, whose low-order digit is
//! the rightmost position (HRLHLHPDF910), and B"1000" sets "bit 1" (HHPTCHPTIP05). "Each bit or character has a value of 0
//! or 1" (HRLHLHPDF40G), so elsewhere such an item is the characters 0 and 1.

use crate::{charset, Fault};

/// Where a bit data item is in the bytes which have bits of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bits {
    /// Its first bit in the first of these bytes, 0 for the high-order one.
    pub first: u8,
    /// How many it has, 64 at most (HRLHLHPDF40G, HRLHLHPDF40V).
    pub length: u8,
}

impl Bits {
    /// Whether it is of whole bytes, so that no byte has bits of another item.
    pub fn is_whole(self) -> bool {
        self.first == 0 && self.length % 8 == 0
    }

    /// For each position its byte, and the bit in it.
    fn places(self) -> impl Iterator<Item = (usize, u8)> {
        (0..usize::from(self.length)).map(move |i| i + usize::from(self.first)).map(|at| (at / 8, 0x80 >> (at % 8)))
    }

    /// The characters 0 and 1 of the run unit, one for each position.
    pub fn characters(self, bytes: &[u8]) -> Vec<u8> {
        self.places().map(|(byte, bit)| charset::local(if bytes[byte] & bit == 0 { b'0' } else { b'1' })).collect()
    }

    /// Stores characters 0 and 1 from the first position on: "padding on the right with 0's" (HHPTCHPTIP05), and what is too
    /// much is cut there. The other bits of the bytes stay as they are. Any other character is an error (HRLHLHPDFA02).
    pub fn put(self, target: &mut [u8], characters: &[u8]) -> Result<(), Fault> {
        let one = charset::local(b'1');
        if !characters.iter().all(|&c| c == one || c == charset::local(b'0')) {
            return Err(Fault::NotBoolean);
        }
        for (i, (byte, bit)) in self.places().enumerate() {
            if characters.get(i) == Some(&one) {
                target[byte] |= bit;
            } else {
                target[byte] &= !bit;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compare, display_as, move_to, Figurative, Kind, Source, Style};
    use std::cmp::Ordering;

    const FOUR: Kind = Kind::Bits(Bits { first: 2, length: 4 });
    const WIDE: Kind = Kind::Bits(Bits { first: 6, length: 4 });

    fn moved(kind: &Kind, before: &[u8], source: Source) -> Result<Vec<u8>, Fault> {
        let mut out = before.to_vec();
        move_to(kind, &mut out, source).map(|()| out)
    }

    /// HHPTCHPTIP05: B"1000" sets the first bit, and a shorter value is padded with zeros on the right. The bits of other items
    /// in the same bytes stay.
    #[test]
    fn moves_to_bits_hhptchptip05_hrlhlhpdfa02() {
        assert_eq!(moved(&FOUR, &[0x00], Source::Text(b"1000")).unwrap(), [0b0010_0000]);
        assert_eq!(moved(&FOUR, &[0xFF], Source::Text(b"0110")).unwrap(), [0b1101_1011]);
        assert_eq!(moved(&FOUR, &[0xFF], Source::Text(b"1")).unwrap(), [0b1110_0011]);
        assert_eq!(moved(&FOUR, &[0x00], Source::Text(b"01011")).unwrap(), [0b0001_0100]);
        // Over the end of a byte.
        assert_eq!(moved(&WIDE, &[0x00, 0xFF], Source::Text(b"1001")).unwrap(), [0b0000_0010, 0b0111_1111]);
        assert_eq!(moved(&FOUR, &[0xFF], Source::Figurative(&Figurative::Zero)).unwrap(), [0b1100_0011]);
        assert_eq!(moved(&FOUR, &[0x00], Source::Figurative(&Figurative::All(b"01".to_vec()))).unwrap(), [0b0001_0100]);
        assert_eq!(moved(&FOUR, &[0x00], Source::Item(&WIDE, &[0b0000_0011, 0b0100_0000])).unwrap(), [0b0011_0100]);
        // HRLHLHPDFA02: another character than 0 and 1 is an error, also where it would be cut.
        assert_eq!(moved(&FOUR, &[0x00], Source::Text(b"10 1")), Err(Fault::NotBoolean));
        assert_eq!(moved(&FOUR, &[0x00], Source::Text(b"1010X")), Err(Fault::NotBoolean));
        assert_eq!(moved(&FOUR, &[0x00], Source::Figurative(&Figurative::Space)), Err(Fault::NotBoolean));
    }

    /// HRLHLHPDFA02: to an alphanumeric item with conversion, HRLHLHPDF80D: DISPLAY converts to USAGE DISPLAY.
    #[test]
    fn bits_as_characters_hrlhlhpdf80d_hrlhlhpdfa02() {
        let bytes = [0b0010_1000];
        assert_eq!(moved(&Kind::Text, b"??????", Source::Item(&FOUR, &bytes)).unwrap(), b"1010  ");
        assert_eq!(moved(&Kind::Text, b"??", Source::Item(&FOUR, &bytes)).unwrap(), b"10");
        assert_eq!(moved(&Kind::RightText, b"??????", Source::Item(&FOUR, &bytes)).unwrap(), b"  1010");
        for style in [Style::MicroFocus, Style::Readable] {
            assert_eq!(display_as(style, &FOUR, &bytes).unwrap(), b"1010");
        }
    }

    /// HRLHLHPDF60C: position by position. With another length zeros are taken on the right (UDT055).
    #[test]
    fn bits_compared_hrlhlhpdf60c() {
        let item = |bytes: &'static [u8]| Source::Item(&FOUR, bytes);
        let order = |a, b| compare(a, b, None).unwrap();
        // The other bits of the byte do not count.
        assert_eq!(order(item(&[0b1110_1011]), Source::Text(b"1010")), Ordering::Equal);
        assert_eq!(order(item(&[0b0010_1000]), Source::Text(b"1011")), Ordering::Less);
        assert_eq!(order(item(&[0b1100_0011]), Source::Figurative(&Figurative::Zero)), Ordering::Equal);
        let repeated = Figurative::All(b"10".to_vec());
        assert_eq!(order(Source::Figurative(&repeated), item(&[0b0010_1000])), Ordering::Equal);
        assert_eq!(order(item(&[0b0010_1000]), Source::Text(b"101")), Ordering::Equal);
        assert_eq!(order(Source::Text(b"10101"), item(&[0b0010_1000])), Ordering::Greater);
    }
}
