//! STRING, UNSTRING and INSPECT. The characters are bytes, or the positions of
//! UTF-16 for national ones.

use std::ops::Range;

/// Puts `text` into `target` from the position `at` on (from 0). Gives where
/// it got to, and whether all of it fitted.
pub fn append<T: Copy>(target: &mut [T], at: usize, text: &[T]) -> (usize, bool) {
    let n = text.len().min(target.len() - at);
    target[at..at + n].copy_from_slice(&text[..n]);
    (at + n, n == text.len())
}

/// What is before the delimiter, or everything if it is not there.
pub fn before<'a, T: PartialEq>(text: &'a [T], delimiter: &[T]) -> &'a [T] {
    &text[..find(text, delimiter).unwrap_or(text.len())]
}

fn find<T: PartialEq>(text: &[T], what: &[T]) -> Option<usize> {
    if what.is_empty() { None } else { text.windows(what.len()).position(|w| w == what) }
}

/// A delimiter of UNSTRING.
#[derive(Clone, Debug)]
pub struct Delimiter<T> {
    pub text: Vec<T>,
    /// Several of them, one after the other, count as one.
    pub all: bool,
}

/// A piece which UNSTRING found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: Range<usize>,
    /// Which one ended it. `None` at the end of the text.
    pub delimiter: Option<usize>,
    /// Where to go on.
    pub next: usize,
}

/// The piece which starts at `from`.
pub fn next_piece<T: PartialEq>(text: &[T], from: usize, delimiters: &[Delimiter<T>]) -> Piece {
    let starts = |at: usize, d: &Delimiter<T>| !d.text.is_empty() && text[at..].starts_with(&d.text);
    for at in from..text.len() {
        if let Some(i) = delimiters.iter().position(|d| starts(at, d)) {
            let d = &delimiters[i];
            let mut next = at + d.text.len();
            while d.all && starts(next, d) {
                next += d.text.len();
            }
            return Piece { text: from..at, delimiter: Some(i), next };
        }
    }
    Piece { text: from..text.len(), delimiter: None, next: text.len() }
}

/// What a phrase of INSPECT looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Search {
    Characters,
    All,
    Leading,
    First,
    /// Those which follow each other up to the end of where it looks.
    Trailing,
}

/// Where the first of those is which follow each other up to the end of the region of [`Search::Trailing`]: the end, if
/// there is none.
fn trailing<T: PartialEq>(text: &[T], p: &Phrase<T>) -> usize {
    let (length, mut at) = (p.pattern.len(), p.region.end);
    while length > 0 && at >= p.region.start + length && text[at - length..at] == p.pattern[..] {
        at -= length;
    }
    at
}

/// A phrase of INSPECT TALLYING or REPLACING.
#[derive(Clone, Debug)]
pub struct Phrase<T> {
    pub search: Search,
    /// Empty for [`Search::Characters`].
    pub pattern: Vec<T>,
    /// Where to look, see [`region`].
    pub region: Range<usize>,
}

/// The part of a text which BEFORE and AFTER leave. Without the text of
/// BEFORE it is all of it, without that of AFTER nothing.
pub fn region<T: PartialEq>(text: &[T], before: Option<&[T]>, after: Option<&[T]>) -> Range<usize> {
    let end = before.and_then(|b| find(text, b)).unwrap_or(text.len());
    let start = match after {
        None => 0,
        Some(a) => find(text, a).map_or(text.len(), |at| at + a.len()),
    };
    start.min(end)..end
}

/// Finds what the phrases look for: pairs of a phrase and a position. The
/// first phrase which applies at a position takes its characters.
pub fn inspect<T: PartialEq>(text: &[T], phrases: &[Phrase<T>]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    // Where the next one of LEADING has to be.
    let mut leading: Vec<usize> = phrases.iter().map(|p| p.region.start).collect();
    let mut done = vec![false; phrases.len()];
    let ends: Vec<usize> = phrases.iter().map(|p| if p.search == Search::Trailing { trailing(text, p) } else { 0 }).collect();
    let mut at = 0;
    while at < text.len() {
        let hit = phrases.iter().enumerate().find_map(|(i, p)| {
            let length = if p.search == Search::Characters { 1 } else { p.pattern.len() };
            let fits = length > 0 && at >= p.region.start && at + length <= p.region.end;
            let applies = fits
                && match p.search {
                    Search::Characters => true,
                    // Only compares where it can apply: see `unknown::Symbol`.
                    Search::Leading if leading[i] != at => false,
                    Search::First if done[i] => false,
                    Search::Trailing => at >= ends[i] && (at - ends[i]) % length == 0,
                    _ => text[at..].starts_with(&p.pattern),
                };
            applies.then_some((i, length))
        });
        match hit {
            None => at += 1,
            Some((i, length)) => {
                found.push((i, at));
                done[i] = true;
                at += length;
                leading[i] = at;
            }
        }
    }
    found
}

/// As [`inspect`], but looks for one phrase after the other, each in what the
/// others left. This is how GnuCOBOL does it.
pub fn inspect_by_phrase<T: PartialEq>(text: &[T], phrases: &[Phrase<T>]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut taken = vec![false; text.len()];
    for (i, p) in phrases.iter().enumerate() {
        let length = if p.search == Search::Characters { 1 } else { p.pattern.len() };
        if p.search == Search::Trailing {
            // From the end: what another phrase has taken is passed over, and anything else ends it.
            let mut end = p.region.end;
            while length > 0 && end >= p.region.start + length && text[end - length..end] == p.pattern[..] {
                let here = end - length..end;
                if taken[here.clone()].contains(&true) {
                    end -= 1;
                } else {
                    found.push((i, here.start));
                    taken[here].fill(true);
                    end -= length;
                }
            }
            continue;
        }
        let mut at = p.region.start;
        while length > 0 && at + length <= p.region.end {
            let here = at..at + length;
            let is_free = !taken[here.clone()].contains(&true);
            if is_free && (p.search == Search::Characters || text[here.clone()] == p.pattern[..]) {
                found.push((i, at));
                taken[here].fill(true);
                at += length;
                if p.search == Search::First {
                    break;
                }
            } else if p.search == Search::Leading {
                break;
            } else {
                at += 1;
            }
        }
    }
    found
}

/// INSPECT CONVERTING: each character of `from` becomes the one of `to` at
/// the same position.
pub fn convert<T: Copy + PartialEq>(text: &mut [T], from: &[T], to: &[T]) {
    for b in text {
        if let Some(i) = from.iter().position(|f| f == b) {
            *b = to[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces() {
        let d = |text: &str, all| Delimiter { text: text.into(), all };
        let delimiters = [d(",", false), d(" ", true)];
        let text = b"A,,CC  D";
        let (mut at, mut found) = (0, Vec::new());
        while at < text.len() {
            let p = next_piece(text, at, &delimiters);
            found.push((String::from_utf8(text[p.text.clone()].to_vec()).unwrap(), p.delimiter));
            at = p.next;
        }
        assert_eq!(found, [("A".into(), Some(0)), ("".into(), Some(0)), ("CC".into(), Some(1)), ("D".into(), None)]);
    }

    fn counted(text: &[u8], phrases: &[(Search, &str, Range<usize>)]) -> Vec<usize> {
        let all: Vec<Phrase<u8>> =
            phrases.iter().map(|(s, p, r)| Phrase { search: *s, pattern: p.as_bytes().into(), region: r.clone() }).collect();
        let found = inspect(text, &all);
        (0..all.len()).map(|i| found.iter().filter(|f| f.0 == i).count()).collect()
    }

    #[test]
    fn inspecting() {
        let text = b"ABCABCABC ";
        assert_eq!(counted(text, &[(Search::All, "A", 0..10), (Search::All, "BC", 0..5)]), [3, 1]);
        // What was taken does not count any more. GnuCOBOL 3.2 has 2
        // characters left here.
        assert_eq!(counted(text, &[(Search::Leading, "ABC", 0..10), (Search::Characters, "", 0..10)]), [3, 1]);
        assert_eq!(counted(text, &[(Search::Leading, "B", 1..10), (Search::First, "C", 0..10)]), [1, 1]);
        assert_eq!(counted(b"AAAA", &[(Search::All, "AAA", 0..4)]), [1]);
        // Only those at the end of where it looks (HRLHLHPDF90C, format 5; TnbI2WyBZwb62_BIGhsACg of ACUCOBOL-GT 9.2.5).
        assert_eq!(counted(b"0A000B0", &[(Search::Trailing, "0", 0..7)]), [1]);
        assert_eq!(counted(b"A00B ", &[(Search::Trailing, "0", 0..5)]), [0]);
        assert_eq!(counted(b"A00B ", &[(Search::Trailing, "0", 0..3)]), [2]);
        assert_eq!(counted(b"000", &[(Search::Trailing, "0", 1..3)]), [2]);
        assert_eq!(counted(b"", &[(Search::Trailing, "0", 0..0)]), [0]);
    }

    /// Measured with cobc 3.2: from the end, what another phrase has taken is passed over, and anything else ends it.
    #[test]
    fn trailing_by_phrase_as_cobc_3_2() {
        let counted = |text: &[u8], phrases: &[(Search, &str, Range<usize>)]| -> Vec<usize> {
            let all: Vec<Phrase<u8>> =
                phrases.iter().map(|(s, p, r)| Phrase { search: *s, pattern: p.as_bytes().into(), region: r.clone() }).collect();
            let found = inspect_by_phrase(text, &all);
            (0..all.len()).map(|i| found.iter().filter(|f| f.0 == i).count()).collect()
        };
        assert_eq!(counted(b"AABCDADA", &[(Search::Trailing, "DA", 0..8)]), [2]);
        assert_eq!(counted(b"000", &[(Search::Trailing, "00", 0..3)]), [1]);
        assert_eq!(counted(b"000", &[(Search::Characters, "", 1..3), (Search::Trailing, "0", 0..3)]), [2, 1]);
        assert_eq!(counted(b"00B00", &[(Search::Trailing, "0", 0..5), (Search::Trailing, "B", 0..5)]), [2, 0]);
        assert_eq!(counted(b"AAAAA", &[(Search::Characters, "", 4..5), (Search::Trailing, "AA", 0..5)]), [1, 2]);
        assert_eq!(counted(b"AAAAAA", &[(Search::Characters, "", 4..6), (Search::Trailing, "AAA", 0..6)]), [2, 1]);
        assert_eq!(counted(b"AAAAA", &[(Search::Trailing, "AA", 0..5), (Search::All, "A", 0..5)]), [2, 1]);
    }

    #[test]
    fn regions() {
        let r = |b: Option<&str>, a: Option<&str>| region(b"AXBYC", b.map(str::as_bytes), a.map(str::as_bytes));
        assert_eq!((r(None, None), r(Some("Y"), None), r(None, Some("X"))), (0..5, 0..3, 2..5));
        assert_eq!((r(Some("Q"), None), r(None, Some("Q"))), (0..5, 5..5));
        assert_eq!(r(Some("X"), Some("Y")), 1..1);
    }
}
