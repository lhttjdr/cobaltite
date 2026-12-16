//! The characters of a run unit: ASCII, or EBCDIC for Micro Focus `CHARSET"EBCDIC"`.
//!
//! With EBCDIC the data and the literals of the programs are EBCDIC, as on the mainframe, and
//! they are converted to ASCII only where they leave the program: for DISPLAY, from ASCII for
//! ACCEPT, and for names which are given to the system (prnals 8.11 of Server Express 2.0). The
//! calling and the called program must have the same CHARSET (the same section), so it is one for
//! the run unit, and what the runtime itself makes, as spaces for padding or the digits of a
//! number, is in it.
//!
//! The code pages are those of `MFCODESET"0437"`, the default: EBCDIC CCSID 37 and the PC code
//! page 437. The table is the one of IBM CDRA for them, package `002501B5`, of the files
//! `01B50025.S-RC-D` (437 to 37) and `002501B5.S-RC-D` (37 to 437), variant `S-RC-D` (round trip,
//! the CDRA default). They come from `cdctables.zip` of IBM (SHA-256
//! `983a0e9edd3201162a9f4bf010d572cffd6723448313c1f6ef6989f7caa5ec2b`), whose `002501B5.zip` has
//! SHA-256 `ce472c22361660b9860708524d1467a06c06d343296118c16e157b3394caf1fc`; downloaded
//! 2026-12-17. Only the ASCII half, 0x00 to 0x7F, is taken for now; the other bytes are refused
//! where they would be converted.

use std::cell::Cell;

/// The characters of a run unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Charset {
    #[default]
    Ascii,
    Ebcdic,
}

thread_local! {
    static RUN: Cell<Charset> = const { Cell::new(Charset::Ascii) };
    static VIEWED: Cell<bool> = const { Cell::new(false) };
}

/// Sets the characters of the run unit, before it starts.
pub fn set(charset: Charset) {
    RUN.with(|c| c.set(charset));
}

/// The characters of the run unit.
pub fn run() -> Charset {
    RUN.with(|c| c.get())
}

/// Whether the run unit is EBCDIC.
pub fn ebcdic() -> bool {
    run() == Charset::Ebcdic
}

/// 437 to 37, of `01B50025.S-RC-D`, for 0x00 to 0x7F.
const TO_EBCDIC: [u8; 128] = [
    0x00, 0x01, 0x02, 0x03, 0x37, 0x2D, 0x2E, 0x2F, 0x16, 0x05, 0x25, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0xB6, 0xB5, 0x32, 0x26, 0x18, 0x19, 0x1C, 0x27, 0x07, 0x1D, 0x1E, 0x1F,
    0x40, 0x5A, 0x7F, 0x7B, 0x5B, 0x6C, 0x50, 0x7D, 0x4D, 0x5D, 0x5C, 0x4E, 0x6B, 0x60, 0x4B, 0x61,
    0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0x7A, 0x5E, 0x4C, 0x7E, 0x6E, 0x6F,
    0x7C, 0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6,
    0xD7, 0xD8, 0xD9, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xBA, 0xE0, 0xBB, 0xB0, 0x6D,
    0x79, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96,
    0x97, 0x98, 0x99, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xC0, 0x4F, 0xD0, 0xA1, 0x3F,
];

/// The other way, of `002501B5.S-RC-D`, which is the inverse of it; 0xFF where an EBCDIC byte is
/// not of the ASCII half (0xFF is no image of it).
const TO_ASCII: [u8; 256] = {
    let mut table = [0xFF; 256];
    let mut i = 0;
    while i < 128 {
        table[TO_EBCDIC[i] as usize] = i as u8;
        i += 1;
    }
    table
};

/// The EBCDIC byte of an ASCII one, if it is of 0x00 to 0x7F.
pub fn to_ebcdic(b: u8) -> Option<u8> {
    TO_EBCDIC.get(b as usize).copied()
}

/// The ASCII byte of an EBCDIC one, if that is of 0x00 to 0x7F.
pub fn to_ascii(b: u8) -> Option<u8> {
    match TO_ASCII[b as usize] {
        0xFF => None,
        a => Some(a),
    }
}

/// All EBCDIC bytes as ASCII ones, those which are not of the ASCII half as 0x80 to 0xFF in
/// their order, so that it is one to one, and [`EBCDIC_OF`] gives them back.
const ASCII_OF: [u8; 256] = {
    let mut table = TO_ASCII;
    let (mut i, mut next) = (0, 0x80);
    while i < 256 {
        if table[i] == 0xFF {
            table[i] = next as u8;
            next += 1;
        }
        i += 1;
    }
    table
};

const EBCDIC_OF: [u8; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        table[ASCII_OF[i] as usize] = i as u8;
        i += 1;
    }
    table
};

/// Bytes of an EBCDIC run unit as ASCII ones, to use what is written for ASCII with them; those
/// not of the ASCII half become 0x80 to 0xFF, which are no digits, letters or signs, and
/// [`from_ascii_view`] gives them back as they were.
pub fn ascii_view(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|&b| ASCII_OF[b as usize]).collect()
}

/// The other way of [`ascii_view`].
pub fn from_ascii_view(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|&b| EBCDIC_OF[b as usize]).collect()
}

/// Runs `f` with the run unit taken to have these characters, as the compiler does for what it
/// computes of a program; they are as before after it, also if it panics.
pub fn within<R>(charset: Charset, f: impl FnOnce() -> R) -> R {
    within_viewed(charset, viewed(), f)
}

fn within_viewed<R>(charset: Charset, is_viewed: bool, f: impl FnOnce() -> R) -> R {
    struct Again(Charset, bool);
    impl Drop for Again {
        fn drop(&mut self) {
            set(self.0);
            VIEWED.with(|v| v.set(self.1));
        }
    }
    let _again = Again(run(), viewed());
    set(charset);
    VIEWED.with(|v| v.set(is_viewed));
    f()
}

/// Runs what is written for ASCII with the run unit taken as ASCII, for bytes of
/// [`ascii_view`]; it is as before after it, also if it panics.
pub fn as_ascii<R>(f: impl FnOnce() -> R) -> R {
    within_viewed(Charset::Ascii, viewed() || ebcdic(), f)
}

/// Whether it runs in [`as_ascii`] for an EBCDIC run unit: then the bytes are of
/// [`ascii_view`], and what only Micro Focus with ASCII does is not done.
pub fn viewed() -> bool {
    VIEWED.with(|v| v.get())
}

/// An ASCII byte in the characters of the run unit; for those the runtime makes itself, which
/// are all of the ASCII half.
pub fn local(b: u8) -> u8 {
    match run() {
        Charset::Ascii => b,
        Charset::Ebcdic => TO_EBCDIC[(b & 0x7F) as usize],
    }
}

/// Bytes of the run unit as ASCII, for DISPLAY and names; the index of the first one which is
/// not of the ASCII half if one is not.
pub fn to_ascii_bytes(bytes: &[u8]) -> Result<Vec<u8>, usize> {
    match run() {
        Charset::Ascii => Ok(bytes.to_vec()),
        Charset::Ebcdic => bytes.iter().enumerate().map(|(i, &b)| to_ascii(b).ok_or(i)).collect(),
    }
}

/// ASCII bytes in the characters of the run unit, for ACCEPT; the index of the first one which is
/// not of the ASCII half if one is not.
pub fn from_ascii_bytes(bytes: &[u8]) -> Result<Vec<u8>, usize> {
    match run() {
        Charset::Ascii => Ok(bytes.to_vec()),
        Charset::Ebcdic => bytes.iter().enumerate().map(|(i, &b)| to_ebcdic(b).ok_or(i)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for b in 0..128u8 {
            assert_eq!(to_ascii(to_ebcdic(b).unwrap()), Some(b));
        }
        assert_eq!(to_ebcdic(0x80), None);
        assert_eq!(to_ascii(0x41), None);
    }

    #[test]
    fn view_is_one_to_one() {
        let all: Vec<u8> = (0..=255).collect();
        let view = ascii_view(&all);
        let mut sorted = view.clone();
        sorted.sort();
        assert_eq!(sorted, all);
        assert_eq!(from_ascii_view(&view), all);
        assert_eq!(ascii_view(&[0xF1, 0xC1, 0x40]), [b'1', b'A', b' ']);
        assert!(ascii_view(&[0x41])[0] >= 0x80);
    }

    #[test]
    fn as_ascii_comes_back() {
        set(Charset::Ebcdic);
        assert!(as_ascii(|| !ebcdic() && viewed()));
        assert!(!viewed());
        assert!(ebcdic());
        set(Charset::Ascii);
    }

    #[test]
    fn characters_of_the_manual() {
        // HRLHLHACHA01: space, digits, letters, signs of zoned numbers.
        assert_eq!(to_ebcdic(b' '), Some(0x40));
        assert_eq!(to_ebcdic(b'0'), Some(0xF0));
        assert_eq!(to_ebcdic(b'A'), Some(0xC1));
        assert_eq!(to_ebcdic(b'a'), Some(0x81));
        assert_eq!(to_ebcdic(b'{'), Some(0xC0));
        assert_eq!(to_ebcdic(b'}'), Some(0xD0));
        assert_eq!(to_ebcdic(b'+'), Some(0x4E));
        assert_eq!(to_ebcdic(b'-'), Some(0x60));
        assert_eq!(to_ebcdic(b'"'), Some(0x7F));
    }
}
