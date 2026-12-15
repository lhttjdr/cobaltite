//! The order of characters which a program gives with ALPHABET.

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
}

/// A [`Collation`] as compiled programs have it.
#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    positions: Vec<u8>,
    characters: Vec<u8>,
    highest: u8,
}

impl From<Collation> for Saved {
    fn from(c: Collation) -> Saved {
        Saved { positions: c.positions.to_vec(), characters: c.characters, highest: c.highest }
    }
}

impl TryFrom<Saved> for Collation {
    type Error = String;

    fn try_from(s: Saved) -> Result<Collation, String> {
        let positions = s.positions.try_into().map_err(|_| "a collation has a position for each of 256 bytes".to_string())?;
        Ok(Collation { positions, characters: s.characters, highest: s.highest })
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
        Ok(Collation { positions, characters, highest })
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

#[cfg(test)]
mod tests {
    use super::*;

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
