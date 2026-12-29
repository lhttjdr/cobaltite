//! The order of characters which a program gives with ALPHABET, or with NATIVE"EBCDIC" of Micro Focus.

use cobaltite_rules::unspecified::{Decision, Policy, Refusal};

/// An order of characters other than that of their bytes. Several can have the
/// same position.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(into = "Saved", try_from = "Saved")]
pub struct Collation {
    /// The position of each byte, from 0.
    positions: [u8; 256],
    /// The first character at each position.
    characters: Vec<u8>,
    highest: u8,
    /// Only of NATIVE"EBCDIC", else empty: for each byte the lowest and the highest place which the pages leave open for it.
    ranges: Vec<(u8, u8)>,
}

/// A [`Collation`] as compiled programs have it.
#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    positions: Vec<u8>,
    characters: Vec<u8>,
    highest: u8,
    /// Empty, or one for each of the 256 bytes.
    ranges: Vec<(u8, u8)>,
}

impl From<Collation> for Saved {
    fn from(c: Collation) -> Saved {
        Saved { positions: c.positions.to_vec(), characters: c.characters, highest: c.highest, ranges: c.ranges }
    }
}

impl TryFrom<Saved> for Collation {
    type Error = String;

    fn try_from(s: Saved) -> Result<Collation, String> {
        let positions = s.positions.try_into().map_err(|_| "a collation has a position for each of 256 bytes".to_string())?;
        if !matches!(s.ranges.len(), 0 | 256) {
            return Err("a collation has a range for each of 256 bytes, or none".to_string());
        }
        Ok(Collation { positions, characters: s.characters, highest: s.highest, ranges: s.ranges })
    }
}

impl Collation {
    /// `places` has the characters for each position, from the first one on. All
    /// others follow in the order of their bytes. Fails with a character which is
    /// there more than once.
    pub fn new(places: &[Vec<u8>]) -> Result<Collation, u8> {
        let mut found: [Option<u8>; 256] = [None; 256];
        let (mut characters, mut highest) = (Vec::new(), 0);
        for place in places.iter().filter(|p| !p.is_empty()) {
            for &c in place {
                if found[c as usize].is_some() {
                    return Err(c);
                }
                // There are never more positions than characters.
                found[c as usize] = Some(characters.len() as u8);
                highest = c;
            }
            characters.push(place[0]);
        }
        let mut positions = [0; 256];
        for c in 0..=255u8 {
            positions[c as usize] = found[c as usize].unwrap_or_else(|| {
                highest = c;
                characters.push(c);
                (characters.len() - 1) as u8
            });
        }
        Ok(Collation { positions, characters, highest, ranges: Vec::new() })
    }

    /// [MF] The order of NATIVE"EBCDIC" with ASCII data (HRCDRHCDIR4I): the table of HRLHLHACHA01, with X"FF", which is HIGH-VALUE
    /// (HRLHLHCLANU014F004), as the highest character (HRLHLHPDF205). The bytes which the table has no single place for get that of code
    /// page 37, and a range which says that the place is open (design/mf-native-ebcdic.md).
    pub fn native_ebcdic() -> Collation {
        let mut positions = [0; 256];
        let mut ranges = Vec::with_capacity(256);
        for byte in 0..=255u8 {
            let place = match byte {
                // DC4, NAK, SUB, FS (IFS) and DEL in the table.
                0x14 => 0x3C,
                0x15 => 0x3D,
                0x1A => 0x3F,
                0x1C => 0x1C,
                0x7F => 0x07,
                0xFF => 0xFF,
                // These have no place in the table, and take those which X"14", X"15" and X"FF" left free.
                0xB0 => 0xB6,
                0xB1 => 0xB5,
                0xC9 => 0x41,
                _ => crate::charset::to_ebcdic(byte),
            };
            positions[byte as usize] = place;
            ranges.push(match byte {
                // The table prints it at X"4F", X"6A" and X"FA".
                b'|' => (0x4F, 0xFA),
                b'[' | b']' | b'^' | 0x80..=0xFE => (0x01, 0xFE),
                _ => (place, place),
            });
        }
        let mut characters = vec![0; 256];
        (0..=255u8).for_each(|byte| characters[positions[byte as usize] as usize] = byte);
        Collation { positions, characters, highest: 0xFF, ranges }
    }

    /// Whether it is that of [`Self::native_ebcdic`].
    pub fn is_native(&self) -> bool {
        !self.ranges.is_empty()
    }

    /// The lowest and the highest place which a byte can have by the pages.
    pub fn range(&self, byte: u8) -> (u8, u8) {
        self.ranges.get(byte as usize).copied().unwrap_or((self.position(byte), self.position(byte)))
    }

    /// Whether the pages give the byte one place.
    pub fn has_place(&self, byte: u8) -> bool {
        let (lowest, highest) = self.range(byte);
        lowest == highest
    }

    /// Whether `a` is before `b` wherever the pages let them be.
    pub fn before(&self, a: u8, b: u8) -> bool {
        self.range(a).1 < self.range(b).0
    }

    /// Whether the pages leave open which of two bytes is first.
    pub fn undecided(&self, a: u8, b: u8) -> bool {
        self.is_native() && a != b && !self.before(a, b) && !self.before(b, a)
    }

    /// Two bytes as a text names them: first the one without a place, or if neither has one, the smaller; so it is the same with the
    /// operands the other way round.
    fn told(&self, (a, b): (u8, u8)) -> (u8, u8) {
        match (self.has_place(a), self.has_place(b)) {
            (true, false) => (b, a),
            (false, true) => (a, b),
            _ => (a.min(b), a.max(b)),
        }
    }

    /// The order of two bytes is needed which is not decided: UDI084 of the running program, `Err` with the two as a text names them.
    pub fn ask(&self, pair: (u8, u8)) -> Result<(), (u8, u8)> {
        accepted().map_err(|_| self.told(pair))
    }

    /// From 0.
    pub fn position(&self, character: u8) -> u8 {
        self.positions[character as usize]
    }

    /// The first one at a position, if there are as many.
    pub fn character(&self, position: usize) -> Option<u8> {
        self.characters.get(position).copied()
    }

    /// HIGH-VALUE: the last one at the last position.
    pub fn highest(&self) -> u8 {
        self.highest
    }

    /// LOW-VALUE: the first one at the first position.
    pub fn lowest(&self) -> u8 {
        self.characters[0]
    }
}

/// What the policy of the running program decides for the place of a byte in the order of NATIVE"EBCDIC".
fn decided() -> Decision<'static> {
    crate::running::decide("UDI084", &Policy::default())
}

/// The point is reached: accepted, which is noted, or refused.
pub(crate) fn accepted() -> Result<(), Refusal> {
    decided().noted().map(|_code_page_37| ())
}

/// The text of a refusal at `place`, which [`accepted`] gave.
fn refused(place: &str) -> String {
    match decided() {
        Decision::Refuse(r) => r.with(place),
        Decision::Accept { .. } => unreachable!("UDI084 is accepted, so nothing is refused"),
    }
}

/// The way out which each text of the point has; the Java translation has it too.
const WAY_OUT: &str = "an alphabet which is STANDARD-1 as COLLATING SEQUENCE gives the order of ASCII instead";

fn order_place(byte: u8, other: u8) -> String {
    format!("not supported: the order of X\"{byte:02X}\" and X\"{other:02X}\" with NATIVE\"EBCDIC\", as no page gives X\"{byte:02X}\" one place (HRLHLHACHA01); {WAY_OUT}")
}

/// A sort, a merge or a function needs the order of two bytes: the text of the refusal, as `Cobol.Order` has it in Java.
pub fn no_place_text((byte, other): (u8, u8)) -> String {
    refused(&order_place(byte, other))
}

/// The same of a relation, or of a THRU.
pub fn no_place_in_relation_text(byte: u8, other: u8) -> String {
    refused(&format!("{}; of several values or THRU with one result, write first the one which is certain", order_place(byte, other)))
}

/// FUNCTION ORD of a byte without a place.
pub fn no_ord_text(byte: u8) -> String {
    refused(&format!("not supported: FUNCTION ORD of X\"{byte:02X}\" with NATIVE\"EBCDIC\", as no page gives it one place (HRLHLHACHA01); {WAY_OUT}"))
}

/// FUNCTION CHAR of a place which no page gives a byte for.
pub fn no_char_text(number: i128) -> String {
    refused(&format!("not supported: FUNCTION CHAR of {number} with NATIVE\"EBCDIC\", as no page tells which byte has this place (HRLHLHACHA01); {WAY_OUT}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The characters with a place in the table of HRLHLHACHA01 (Visual COBOL 11.0 ja), in its order. "." is at X"4B", and the braces at
    /// X"C0" and X"D0" (HRLHLHCLANU933).
    const TABLE: &str = "00010203097F0B0C0D0E0F101112130818191C1D1E1F0A171B05060716041415\
        1A202E3C282B2621242A293B2D2F2C255F3E3F603A2340273D22616263646566\
        6768696A6B6C6D6E6F7071727E737475767778797A7B4142434445464748497D\
        4A4B4C4D4E4F5051525C535455565758595A30313233343536373839";

    fn table() -> Vec<u8> {
        (0..TABLE.len() / 2).map(|i| u8::from_str_radix(&TABLE[2 * i..2 * i + 2], 16).unwrap()).collect()
    }

    /// NATIVE"EBCDIC" (HRCDRHCDIR4I, HRLHLHACHA01): 256 different places, the characters of the table in its order, and X"FF" behind all.
    #[test]
    fn places_of_native_ebcdic_hrlhlhacha01() {
        let c = Collation::native_ebcdic();
        let mut places: Vec<u8> = (0..=255).map(|b| c.position(b)).collect();
        places.sort_unstable();
        assert_eq!(places, (0..=255).collect::<Vec<u8>>());
        assert!((0..=255u8).all(|b| c.character(c.position(b) as usize) == Some(b)));
        assert_eq!((c.lowest(), c.highest(), c.position(0xFF)), (0, 0xFF, 0xFF));

        let mut table = table();
        assert_eq!(table.len(), 124);
        table.push(0xFF);
        for pair in table.windows(2) {
            assert!(c.position(pair[0]) < c.position(pair[1]) && c.before(pair[0], pair[1]), "{pair:02X?}");
        }
        let without: Vec<u8> = (0..=255).filter(|b| !c.has_place(*b)).collect();
        assert_eq!(without, (0..=255).filter(|b| !table.contains(b)).collect::<Vec<u8>>());
        assert_eq!([b'A', b'.', b'1', b' '].map(|b| c.position(b)), [0xC1, 0x4B, 0xF1, 0x40]);
    }

    /// What the table leaves open: `|`, which it has three times, the brackets, the caret and the bytes above X"7F" but X"FF".
    #[test]
    fn ranges_of_native_ebcdic_hrlhlhacha01() {
        let c = Collation::native_ebcdic();
        assert_eq!((c.range(b'|'), c.range(b'['), c.range(0x8A), c.range(b'A')), ((0x4F, 0xFA), (0x01, 0xFE), (0x01, 0xFE), (0xC1, 0xC1)));
        assert!((0..=255u8).all(|b| c.range(b).0 <= c.position(b) && c.position(b) <= c.range(b).1));
        for behind in [b' ', b'.', b'<', b'(', b'+'] {
            assert!(c.before(behind, b'|') && !c.undecided(behind, b'|'));
        }
        assert!(c.undecided(b'|', b'&') && c.undecided(b'[', b'A') && c.undecided(1, 0x8A) && c.undecided(b'[', b']'));
        assert!(c.before(0, b'[') && c.before(0xFE, 0xFF) && !c.undecided(b'[', b'['));
        // The byte without a place is told first, else the smaller one.
        assert_eq!([(b'A', b'['), (b'[', b'A'), (b']', b'['), (b'[', b']')].map(|p| c.told(p)), [(b'[', b'A'), (b'[', b'A'), (b'[', b']'), (b'[', b']')]);
        // Another order leaves nothing open.
        let other = Collation::new(&[b"AB".to_vec()]).unwrap();
        assert!(!other.is_native() && !other.undecided(b'A', b'B') && other.has_place(b'['));
    }

    /// As a compiled program has it.
    #[test]
    fn collations_are_saved_with_their_ranges() {
        for c in [Collation::native_ebcdic(), Collation::new(&[b"XY".to_vec()]).unwrap()] {
            assert_eq!(Collation::try_from(Saved::from(c.clone())), Ok(c.clone()));
            let mut saved = Saved::from(c);
            saved.ranges = vec![(0, 0); 3];
            assert!(Collation::try_from(saved).is_err());
        }
    }

    /// The point UDI084 refuses by default, names the bytes and has the way out.
    #[test]
    fn texts_of_the_point_udi084() {
        let c = Collation::native_ebcdic();
        assert_eq!(c.ask((b'A', b'[')), Err((b'[', b'A')));
        let text = no_place_in_relation_text(b'[', b'A');
        assert!(text.starts_with("not supported: the order of X\"5B\" and X\"41\" with NATIVE\"EBCDIC\", as no page gives X\"5B\" one place (HRLHLHACHA01); an alphabet which is STANDARD-1 as COLLATING SEQUENCE gives the order of ASCII instead; of several values or THRU with one result, write first the one which is certain (UDI084 "), "{text}");
        assert!(no_place_text((b'[', b'A')).contains("ASCII instead (UDI084 "));
        assert!(no_ord_text(b'[').starts_with("not supported: FUNCTION ORD of X\"5B\" with NATIVE\"EBCDIC\", as no page gives it one place (HRLHLHACHA01); an alphabet"));
        assert!(no_char_text(75).starts_with("not supported: FUNCTION CHAR of 75 with NATIVE\"EBCDIC\", as no page tells which byte has this place (HRLHLHACHA01); an alphabet"));
    }

    #[test]
    fn positions_of_characters() {
        let c = Collation::new(&[b"C".to_vec(), b"XY".to_vec(), vec![b'N', 0xFF, 0]]).unwrap();
        assert_eq!([b'C', b'X', b'Y', 0xFF, 1, b'A'].map(|x| c.position(x)), [0, 1, 1, 2, 3, 67]);
        assert_eq!((c.lowest(), c.highest()), (b'C', 0xFE));
        // Three of the 256 share a position with others.
        assert_eq!([0, 1, 3, 252, 253].map(|n| c.character(n)), [Some(b'C'), Some(b'X'), Some(1), Some(0xFE), None]);
        assert_eq!(Collation::new(&[b"AB".to_vec(), b"A".to_vec()]), Err(b'A'));

        // All are given, and the last ones share a position.
        let mut all: Vec<Vec<u8>> = (0..=253).map(|b| vec![b]).collect();
        all.push(vec![255, 254]);
        assert_eq!(Collation::new(&all).unwrap().highest(), 254);
        let same = Collation::new(&[]).unwrap();
        assert!((0..=255).all(|b| same.position(b) == b) && same.highest() == 255);
    }
}
