//! [MF] The routines of the run-time library which Cobaltite executes (`cobaltite_rules::libraries::executed`): CBL_TOUPPER and
//! CBL_TOLOWER, the logic routines and X"F4", X"F5" (HRCLRHCALL53, HRCLRHCALL52, HRCLRHCALL0E, HRCLRHCALL74, HRCLRHCALL75;
//! design/mf-library-text-logic.md). The interpreter and compiled programs give the places of the arguments, and store what
//! comes of it. `CobolLibrary.java` has the same rules.

use std::ops::Range;

use cobaltite_rules::libraries::{shown, Does, Executed, Usage};
use cobaltite_rules::unspecified::{registry, Policy};

/// Where the argument of a parameter other than the length is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub start: usize,
    /// The bytes of the item.
    pub size: usize,
    /// Those from its start to the end of the storage which it is in.
    pub room: usize,
}

/// The parameter which gets bytes, where they start in it, and these. What it has before and behind them stays, also not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub which: usize,
    pub start: usize,
    pub bytes: Vec<u8>,
}

/// Where a text in an argument ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// At a space outside quotation marks, or at x"00" anywhere, as a name of a file does ([`crate::byte_files`]).
    Name,
    Null,
    Space,
}

impl End {
    /// How many of these bytes the text has, with the one which ends it, if that can be told from them: `is_all` tells that
    /// nothing comes behind them. A quotation mark is only looked at with the byte behind it, as two together are one.
    fn within(self, bytes: &[u8], starts: &dyn Fn(&[u8]) -> Vec<bool>, is_all: bool) -> Option<usize> {
        let byte = match self {
            End::Null => 0,
            End::Space => b' ',
            End::Name => {
                let starts = starts(bytes);
                let is = |i: usize, b: u8| bytes.get(i) == Some(&b) && starts.get(i).copied().unwrap_or(true);
                let (mut i, mut is_quoted) = (0, false);
                while i < bytes.len() {
                    if is(i, b'"') {
                        if is_quoted && i + 1 == bytes.len() && !is_all {
                            return None;
                        }
                        if is_quoted && is(i + 1, b'"') {
                            i += 1;
                        } else {
                            is_quoted = !is_quoted;
                        }
                    } else if is(i, 0) || is(i, b' ') && !is_quoted {
                        return Some(i + 1);
                    }
                    i += 1;
                }
                return None;
            }
        };
        bytes.iter().position(|b| *b == byte).map(|i| i + 1)
    }
}

/// A text of an argument up to its end, with the byte which ends it, or its `most` bytes if none does. It is looked at from the left,
/// in what is known, so that what is behind the end need not be known; a byte before the end which is not is refused by `read`
/// (design/mf-library-memory.md). `read` gives the bytes from a place on, as many as asked for, and `known` those from a place on,
/// at most so many, up to the first which is not known or undefined. `starts` as [`crate::byte_files::Caller::starts`].
pub fn text_up_to(
    end: End,
    most: usize,
    read: &dyn Fn(usize, usize) -> Result<Vec<u8>, String>,
    known: &dyn Fn(usize, usize) -> Vec<u8>,
    starts: &dyn Fn(&[u8]) -> Vec<bool>,
) -> Result<Vec<u8>, String> {
    let mut seen = Vec::new();
    loop {
        seen.extend(known(seen.len(), most - seen.len()));
        let is_all = seen.len() == most;
        if let Some(count) = end.within(&seen, starts, is_all).or(is_all.then_some(most)) {
            return read(0, count);
        }
        // Refused here, unless a level takes what is there.
        seen.extend(read(seen.len(), 1)?);
    }
}

/// Whether this routine, of those which [`execute`] does, reads the bytes which it changes (`Marks::put_back` of [`crate::undefined`]): all but X"F4" and X"F5".
pub fn puts_back(e: &Executed) -> bool {
    !matches!(e.does, Does::Pack | Does::Unpack)
}

/// Executes a CALL whose arguments have no fault (`Executed::fault`), but for the store: `at` has a place for each parameter
/// but the length, and `length` its number. `read` gives bytes of a parameter, from a place on as many as it is asked for, as
/// [`crate::byte_files::Caller::read`]. `leads`: see `cobaltite_rules::libraries::leads`. All which is refused is found before anything is changed.
pub fn execute(
    e: &Executed,
    at: &[At],
    length: Option<i128>,
    read: &dyn Fn(usize, usize, usize) -> Result<Vec<u8>, String>,
    leads: &dyn Fn() -> Option<Vec<u8>>,
    policy: &Policy,
) -> Result<Changed, String> {
    let sizes = checked_sizes(e, at, length)?;
    let decide = |code: &str, what: &str| registry().decide(code, policy).noted().map(|_| ()).map_err(|r| r.with(&place(e, what)));
    if e.does.is_text() {
        // "No size checking is done": a length over the end of the item changes the bytes behind it (BKPPPPLIBRS092).
        let bytes = read(0, 0, sizes[0])?;
        let leads = if bytes.is_ascii() { Some(Vec::new()) } else { leads() };
        let (bytes, has_kept) = in_case(bytes, e.does == Does::Upper, leads.as_deref());
        if has_kept {
            decide("UCA042", in_character(leads.is_some()))?;
        }
        return Ok(Changed { which: 0, start: 0, bytes });
    }
    if e.does == Does::Not {
        return Ok(Changed { which: 0, start: 0, bytes: read(0, 0, sizes[0])?.into_iter().map(|b| !b).collect() });
    }
    let (first, second) = (range(&at[0], sizes[0]), range(&at[1], sizes[1]));
    let overlaps = first.start < second.end && second.start < first.end;
    if overlaps && first != second {
        decide("UCA044", OVERLAP)?;
    }
    Ok(match e.does {
        // "The least significant bit of each byte": the first one becomes bit 7 (HRCLRHCALL74).
        Does::Pack => Changed { which: 0, start: 0, bytes: vec![read(1, 0, 8)?.iter().fold(0, |byte, b| byte << 1 | b & 1)] },
        Does::Unpack => {
            let byte = read(0, 0, 1)?[0];
            Changed { which: 1, start: 0, bytes: (0..8).map(|i| byte >> (7 - i) & 1).collect() }
        }
        _ => {
            let (source, mut target) = (read(0, 0, sizes[0])?, read(1, 0, sizes[1])?);
            // From the left, on what is there then: of a target which begins in the source, the source has the new bytes.
            let behind = second.start.checked_sub(first.start).filter(|d| (1..source.len()).contains(d));
            for i in 0..target.len() {
                let from = match behind {
                    Some(d) if i >= d => target[i - d],
                    _ => source[i],
                };
                target[i] = logic(e.does, from, target[i]);
            }
            Changed { which: 1, start: 0, bytes: target }
        }
    })
}

/// What a refusal says after the name of the routine; the points of the registry have the same texts in Java.
pub fn in_character(is_encoding_told: bool) -> &'static str {
    match is_encoding_told {
        true => "with a character of two bytes whose second byte is a letter of ASCII",
        false => "with a letter behind a byte above 127, in bytes which are not UTF-8: it can be the second byte of a character, as of Shift_JIS, and --encoding tells it",
    }
}
pub const OVERLAP: &str = "with two arguments which overlap without being the same storage";

/// The place of a refusal.
pub fn place(e: &Executed, what: &str) -> String {
    format!("not supported: CALL {} {what} ({})", shown(e.routine.name), e.routine.page)
}

/// How many bytes of each are used, all within the storage which it is in.
fn checked_sizes(e: &Executed, at: &[At], length: Option<i128>) -> Result<Vec<usize>, String> {
    let of = |p: &cobaltite_rules::libraries::Parameter| p.bytes.map(i128::from).or(length).expect("a routine without fixed sizes has a length");
    let parameters = e.parameters.iter().filter(|p| p.usage != Usage::Length);
    parameters
        .zip(at)
        .map(|(p, a)| {
            let n = of(p);
            if n < 0 {
                return Err(place(e, &format!("with the length {n}, and no page tells what a negative one does")));
            }
            if p.bytes.is_some() && n > a.size as i128 {
                return Err(format!("not supported: {}", e.shorter(p)));
            }
            if n > a.room as i128 {
                return Err(place(e, &format!("with the length {n}, more than the {} bytes from the start of {} to the end of the storage which it is in, and what is behind that storage is not used yet", a.room, p.name)));
            }
            Ok(n as usize)
        })
        .collect()
}

fn range(at: &At, size: usize) -> Range<usize> {
    at.start..at.start + size
}

/// Only the letters of ASCII change, not a byte above 127 (BKPPPPLIBRS092). The second byte of a character of two stays too, and
/// it is told whether there was one which would have changed as a letter. Without `leads` nothing tells which bytes begin one: in
/// bytes which are not UTF-8 each letter behind a byte above 127 can be a second byte.
fn in_case(mut bytes: Vec<u8>, is_upper: bool, leads: Option<&[u8]>) -> (Vec<u8>, bool) {
    let changed = |b: u8| if is_upper { b.to_ascii_uppercase() } else { b.to_ascii_lowercase() };
    let (mut i, mut has_kept) = (0, false);
    let Some(leads) = leads else {
        // The length can end within a character of UTF-8.
        let is_utf8 = std::str::from_utf8(&bytes).map_or_else(|e| e.error_len().is_none(), |_| true);
        let mut before = 0;
        for b in &mut bytes {
            let new = changed(*b);
            if new != *b && !is_utf8 && before > 127 {
                has_kept = true;
            } else {
                *b = new;
            }
            before = *b;
        }
        return (bytes, has_kept);
    };
    while i < bytes.len() {
        let b = bytes[i];
        if leads.contains(&b) {
            has_kept |= bytes.get(i + 1).is_some_and(|&second| changed(second) != second);
            i += 2;
            continue;
        }
        bytes[i] = changed(b);
        i += 1;
    }
    (bytes, has_kept)
}

/// The truth tables of the pages: the target for the bits 00, 01, 10 and 11 of source and target.
fn logic(does: Does, source: u8, target: u8) -> u8 {
    match does {
        Does::And => source & target,
        Does::Or => source | target,
        Does::Xor => source ^ target,
        Does::Eq => !(source ^ target),
        Does::Imp => !source | target,
        Does::Upper | Does::Lower | Does::Not | Does::Pack | Does::Unpack => unreachable!("it has no source and target"),
        _ => unreachable!("see `byte_files`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::libraries::{executed, Library};

    /// The routine on `memory`, with arguments at these places of it: the memory after it.
    fn call(name: &str, memory: &[u8], at: &[(usize, usize)], length: Option<i128>, policy: &Policy) -> Result<Vec<u8>, String> {
        let e = executed(Some(Library::MicroFocus), name).unwrap();
        let at: Vec<At> = at.iter().map(|&(start, size)| At { start, size, room: memory.len() - start }).collect();
        let read = |which: usize, from: usize, n: usize| Ok::<Vec<u8>, String>(memory[at[which].start + from..at[which].start + from + n].to_vec());
        let changed = execute(e, &at, length, &read, &|| Some(vec![0x83]), policy)?;
        let mut out = memory.to_vec();
        let start = at[changed.which].start + changed.start;
        out[start..start + changed.bytes.len()].copy_from_slice(&changed.bytes);
        Ok(out)
    }

    fn strict() -> Policy {
        Policy::default()
    }

    /// HRCLRHCALL1E, 3I, 5H, 1T, 2Q and 3F: the low four bits are the truth table.
    #[test]
    fn truth_tables() {
        for (name, result) in [("CBL_AND", 0x01), ("CBL_OR", 0x07), ("CBL_XOR", 0x06), ("CBL_EQ", 0xF9), ("CBL_IMP", 0xFD)] {
            assert_eq!(call(name, &[3, 5], &[(0, 1), (1, 1)], Some(1), &strict()), Ok(vec![3, result]), "{name}");
        }
        assert_eq!(call("CBL_IMP", &[5, 3], &[(0, 1), (1, 1)], Some(1), &strict()), Ok(vec![5, 0xFB]));
        assert_eq!(call("CBL_NOT", &[5, 5], &[(0, 2)], Some(1), &strict()), Ok(vec![0xFA, 5]));
        assert_eq!(call("CBL_XOR", &[5], &[(0, 1), (0, 1)], Some(1), &strict()), Ok(vec![0]));
    }

    /// HRCLRHCALL74 and HRCLRHCALL75.
    #[test]
    fn bits_and_bytes() {
        let bits = [9, 1, 3, 2, 0, 1, 0, 1, 1];
        assert_eq!(call("X\"F4\"", &bits, &[(0, 1), (1, 8)], None, &strict()).map(|m| m[0]), Ok(0b1100_1011));
        let byte = [0xB3, 9, 9, 9, 9, 9, 9, 9, 9];
        assert_eq!(call("X\"F5\"", &byte, &[(0, 1), (1, 8)], None, &strict()), Ok(vec![0xB3, 1, 0, 1, 1, 0, 0, 1, 1]));
    }

    /// HRCLRHCALL53, BKPPPPLIBRS092: only the letters of ASCII within the length change, over the end of the item too.
    #[test]
    fn letters() {
        assert_eq!(call("CBL_TOUPPER", b"ab1d", &[(0, 4)], Some(3), &strict()), Ok(b"AB1d".to_vec()));
        assert_eq!(call("CBL_TOLOWER", b"AB", &[(0, 2)], Some(0), &strict()), Ok(b"AB".to_vec()));
        assert_eq!(call("CBL_TOUPPER", b"a\xE9", &[(0, 2)], Some(1), &strict()), Ok(b"A\xE9".to_vec()));
        assert_eq!(call("CBL_TOUPPER", b"a\xE9b", &[(0, 3)], Some(3), &strict()), Ok(b"A\xE9B".to_vec()));
        assert_eq!(call("CBL_TOUPPER", b"abcd", &[(0, 2)], Some(3), &strict()), Ok(b"ABCd".to_vec()));
        for (n, why) in [(-1, "no page tells"), (4, "is not used yet")] {
            assert!(call("CBL_TOUPPER", b"abc", &[(0, 3)], Some(n), &strict()).unwrap_err().contains(why), "{n}");
        }
        assert_eq!(in_case(b"a\x83ab\xB1c".to_vec(), true, Some(&[0x83])), (b"A\x83aB\xB1C".to_vec(), true));
        // A second byte which is no letter, or one which stays anyway, and a first byte at the end.
        for kept in [&b"\x83\x83a"[..], b"\x83Aa", b"a\x83"] {
            assert!(!in_case(kept.to_vec(), true, Some(&[0x83])).1, "{kept:?}");
        }
        // No encoding: X"8341", and half-width katakana before X"8361"; UTF-8, also one which the length cuts, has no such letter.
        for (bytes, is_upper, new, has_kept) in [
            (&b"\x83AA"[..], false, &b"\x83Aa"[..], true),
            (b"\xB1\x83aa", true, b"\xB1\x83aA", true),
            (b"\x83Aa", true, b"\x83AA", false),
            (b"\xC3\xA9a", true, b"\xC3\xA9A", false),
            (b"\xC3\xA9a\xC3", true, b"\xC3\xA9A\xC3", false),
        ] {
            assert_eq!(in_case(bytes.to_vec(), is_upper, None), (new.to_vec(), has_kept), "{bytes:02X?}");
        }
    }

    /// MLM-111, 120, 121, 126, 132, 151, 152 (HRCLRHCALL0A, HRCLRHCALL4D): of a text what is behind its end is not read, and a byte before
    /// it which is not known is.
    #[test]
    fn a_text_ends_where_it_is_known() {
        // `known`: so many bytes of the item are.
        let text = |end: End, item: &[u8], known: usize| {
            let read = |from: usize, n: usize| if from + n <= known { Ok(item[from..from + n].to_vec()) } else { Err("not known".to_string()) };
            text_up_to(end, item.len(), &read, &|from, most| item[from..known.min(from + most)].to_vec(), &|b| vec![true; b.len()]).ok()
        };
        for (end, item, known, found) in [
            (End::Name, &b"a.dat ??"[..], 6, Some(&b"a.dat "[..])),
            (End::Name, b"a.dat???", 5, None),
            (End::Name, b"a.dat\0??", 6, Some(b"a.dat\0")),
            (End::Name, b"a.dat", 5, Some(b"a.dat")),
            (End::Name, b"\"a b\" ??", 6, Some(b"\"a b\" ")),
            // Its first space, and its closing quotation mark, which another one could follow.
            (End::Name, b"\"a b\" ??", 3, None),
            (End::Name, b"\"a b\" ??", 5, None),
            (End::Name, b"\"a b\"", 5, Some(b"\"a b\"")),
            (End::Name, b"\"a\"\"b\" ?", 7, Some(b"\"a\"\"b\" ")),
            (End::Name, b"\"ab\0???", 4, Some(b"\"ab\0")),
            (End::Null, b"a b\0??", 4, Some(b"a b\0")),
            (End::Null, b"a b???", 3, None),
            (End::Space, b"a\"\0 ?", 4, Some(b"a\"\0 ")),
            (End::Name, b"", 0, Some(b"")),
        ] {
            assert_eq!(text(end, item, known).as_deref(), found, "{end:?} {item:?} {known}");
        }
        // A level which takes what is there: the text goes on behind it.
        let taken = text_up_to(End::Name, 4, &|from, n| Ok(b"ab c"[from..from + n].to_vec()), &|_, _| Vec::new(), &|b| vec![true; b.len()]);
        assert_eq!(taken, Ok(b"ab ".to_vec()));
    }

    /// HRCLRHCALL1E: overlapping storage is a point; the same storage is not.
    #[test]
    fn overlap() {
        assert!(call("CBL_OR", &[1, 2, 4], &[(0, 2), (1, 2)], Some(2), &strict()).unwrap_err().contains("UCA044"));
        assert_eq!(call("CBL_OR", &[1, 2, 4], &[(0, 1), (1, 1)], Some(1), &strict()), Ok(vec![1, 3, 4]));
        // Accepted, the second byte of the source is what the first one of the target became.
        let accepted = Policy::all(cobaltite_rules::unspecified::Level::Unguaranteed);
        assert_eq!(call("CBL_OR", &[1, 2, 4], &[(0, 2), (1, 2)], Some(2), &accepted), Ok(vec![1, 3, 7]));
        assert_eq!(call("CBL_OR", &[1, 2, 4], &[(1, 2), (0, 2)], Some(2), &accepted), Ok(vec![3, 6, 4]));
    }
}
