//! Pointers: items with the address of data, or of a program.

/// How one is kept. Its length is that of the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pointer {
    /// The first byte is the last one of the address.
    pub is_little: bool,
    /// It is the address of a program: PROCEDURE-POINTER and the like.
    pub of_program: bool,
}

impl Pointer {
    pub fn get(&self, bytes: &[u8]) -> u64 {
        let add = |n: u64, b: &u8| n << 8 | *b as u64;
        if self.is_little { bytes.iter().rev().fold(0, add) } else { bytes.iter().fold(0, add) }
    }

    /// Gives whether it fits.
    pub fn put(&self, bytes: &mut [u8], address: u64) -> bool {
        let all = address.to_be_bytes();
        let Some(start) = all.len().checked_sub(bytes.len()) else {
            let more = bytes.len() - all.len();
            let (zeros, rest) = if self.is_little { bytes.split_at_mut(all.len()) } else { bytes.split_at_mut(more) };
            let (zeros, rest) = if self.is_little { (rest, zeros) } else { (zeros, rest) };
            zeros.fill(0);
            return self.put(rest, address);
        };
        if all[..start].iter().any(|b| *b != 0) {
            return false;
        }
        bytes.copy_from_slice(&all[start..]);
        if self.is_little {
            bytes.reverse();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes() {
        let (big, little) = (Pointer { is_little: false, of_program: false }, Pointer { is_little: true, of_program: false });
        let mut four = [9; 4];
        assert!(big.put(&mut four, 0x1020));
        assert_eq!(four, [0, 0, 0x10, 0x20]);
        assert!(!big.put(&mut four, 1 << 32));
        assert_eq!(big.get(&four), 0x1020);
        let mut eight = [9; 8];
        assert!(little.put(&mut eight, 0x1020));
        assert_eq!(eight, [0x20, 0x10, 0, 0, 0, 0, 0, 0]);
        assert_eq!(little.get(&eight), 0x1020);
    }
}
