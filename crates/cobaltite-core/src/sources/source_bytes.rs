//! The bytes of the characters of a source which the encoding it is read in has more than one code
//! for, as the reader found them ([`crate::util::read_source_file_checked`]).
//!
//! Decoding loses them: in Shift_JIS (CP932) ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊
//! X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension), and both of each are one
//! character of Unicode. For Micro Focus and IBM the two codes are two characters (T0281,
//! docs/evidence/micro-focus.md#two-code-characters): a literal keeps the code of the source, and REPLACING and
//! names compare codes. So the reader records the code of every such character by its place, which
//! the tokens keep through continuation, COPY and REPLACING ([`crate::data::Token::ranges`]).

use std::sync::Arc;

use crate::data::{Position, Token};

/// The codes of one file: of each of its characters which more than one sequence of bytes of the
/// encoding stands for, the bytes it had, by its place in the decoded text (`position_in_file`, in
/// characters from 1, as [`crate::sources::LineSplitter`] counts them). Every such character is
/// recorded, also where its code is the one which encoding it back gives, so that a character
/// which is not recorded is one whose code is not known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharCodes {
    /// The encoding the file was read in, as it was named; `None` for the default, UTF-8.
    encoding: Option<String>,
    /// Sorted by place. Empty bytes: the decoder gave the character together with others, so that
    /// its own bytes are not known.
    codes: Vec<(i32, Box<[u8]>)>,
    /// How its lines end, where not all alike (T0411).
    endings: crate::sources::line_endings::Mixed,
}

impl CharCodes {
    pub(crate) fn new(encoding: Option<&str>, codes: Vec<(i32, Box<[u8]>)>) -> CharCodes {
        debug_assert!(codes.windows(2).all(|w| w[0].0 < w[1].0));
        CharCodes { encoding: encoding.map(str::trim).filter(|e| !e.is_empty()).map(str::to_string), codes, endings: Default::default() }
    }

    /// With how the lines of the file end ([`crate::sources::line_endings::mixed_in`]).
    pub(crate) fn with_endings(mut self, endings: crate::sources::line_endings::Mixed) -> CharCodes {
        self.endings = endings;
        self
    }

    /// How the lines of the file end, where not all alike: what the points USR001 and USR002 decide (T0411).
    pub fn endings(&self) -> &crate::sources::line_endings::Mixed {
        &self.endings
    }

    /// The encoding the file was read in, as it was named; `None` for the default, UTF-8.
    pub fn encoding(&self) -> Option<&str> {
        self.encoding.as_deref()
    }

    /// The bytes of the character at a place, if it is one of those recorded and its bytes are known.
    pub fn bytes_at(&self, position_in_file: i32) -> Option<&[u8]> {
        let i = self.codes.binary_search_by_key(&position_in_file, |(at, _)| *at).ok()?;
        Some(&self.codes[i].1).filter(|b| !b.is_empty()).map(|b| &**b)
    }

    /// Whether a character is recorded at a place, its bytes known or not.
    pub fn is_recorded(&self, position_in_file: i32) -> bool {
        self.codes.binary_search_by_key(&position_in_file, |(at, _)| *at).is_ok()
    }

    /// The characters recorded, in order: their places, and their bytes (empty where not known).
    pub fn iter(&self) -> impl Iterator<Item = (i32, &[u8])> {
        self.codes.iter().map(|(at, b)| (*at, &**b))
    }

    /// Those of [`CharCodes::iter`] whose places are from `from` to `to`, both included.
    pub fn within(&self, from: i32, to: i32) -> impl Iterator<Item = (i32, &[u8])> {
        let start = self.codes.partition_point(|(at, _)| *at < from);
        let end = self.codes.partition_point(|(at, _)| *at <= to).max(start);
        self.codes[start..end].iter().map(|(at, b)| (*at, &**b))
    }

    pub fn is_empty(&self) -> bool {
        self.codes.is_empty()
    }
}

/// The [`CharCodes`] of the files of a parse, the source and the members it includes, by their
/// resource names (those of [`Position::resource_name`]: [`crate::sources::canonical_name`] of the
/// file). Text which was not read from a file, as from an editor, has none: its codes are not known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceBytes {
    files: Vec<(Option<Arc<str>>, CharCodes)>,
}

impl SourceBytes {
    /// Adds the codes of a file. A file read more than once (a copybook copied twice) is recorded the
    /// first time; the reader gives the same each time.
    pub fn add(&mut self, resource: Option<&str>, codes: CharCodes) {
        if !self.files.iter().any(|(r, _)| r.as_deref() == resource) {
            self.files.push((resource.map(Arc::from), codes));
        }
    }

    /// Adds those of another parse, as [`SourceBytes::add`] does.
    pub fn extend(&mut self, other: SourceBytes) {
        for (resource, codes) in other.files {
            self.add(resource.as_deref(), codes);
        }
    }

    /// The codes of a file, if it was read.
    pub fn of(&self, resource: Option<&str>) -> Option<&CharCodes> {
        self.files.iter().find(|(r, _)| r.as_deref() == resource).map(|(_, c)| c)
    }

    /// The files which were read, by their resource names.
    pub fn files(&self) -> impl Iterator<Item = (Option<&str>, &CharCodes)> {
        self.files.iter().map(|(r, c)| (r.as_deref(), c))
    }

    /// The bytes of the character at a place, if it is recorded and they are known.
    pub fn bytes_at(&self, at: &Position) -> Option<&[u8]> {
        self.of(at.resource_name())?.bytes_at(at.position_in_file)
    }

    /// The characters recorded in the places of a token, in the order of its ranges: their places and
    /// bytes (empty where not known). Two tokens of the same text are the same characters only if
    /// these bytes are equal too (T0281: two codes are two characters). A character in whose place others were
    /// put too ([`crate::data::tokens::put_around`]) is there once.
    pub fn codes_in(&self, token: &Token) -> Vec<(Position, &[u8])> {
        let mut found: Vec<(Position, &[u8])> = Vec::new();
        for range in token.ranges() {
            let Some(codes) = self.of(range.start.resource_name()) else { continue };
            let (from, to) = (range.start.position_in_file, range.end.position_in_file);
            for (at, bytes) in codes.within(from, to) {
                let place = range.start.offset_by(at - from);
                if !found.last().is_some_and(|(p, _)| is_same_place(p, &place)) {
                    found.push((place, bytes));
                }
            }
        }
        found
    }

    pub fn is_empty(&self) -> bool {
        self.files.iter().all(|(_, c)| c.is_empty())
    }

    /// The code of each character of the tokens, in order: the encoding of its file and its bytes,
    /// where they are recorded; one for each character, or none for all those of a token whose
    /// ranges do not have its characters one for one (one which was made, not read). Characters which share
    /// a place have none: only one of them was read there ([`crate::data::tokens::put_around`]).
    pub fn char_codes<'a>(&'a self, tokens: &[impl std::ops::Deref<Target = Token>]) -> Vec<CharCode<'a>> {
        let mut found = Vec::new();
        for t in tokens {
            let places: i32 = t.ranges().iter().map(|r| r.len()).sum();
            if usize::try_from(places).ok() != Some(t.len()) {
                found.extend(std::iter::repeat_n(None, t.len()));
                continue;
            }
            let mut before: Option<&Position> = None;
            for r in t.ranges() {
                let shares = before.is_some_and(|p| is_same_place(p, &r.start));
                if let Some(last) = found.last_mut().filter(|_| shares) {
                    *last = None;
                }
                let file = self.of(r.start.resource_name());
                for at in r.start.position_in_file..=r.end.position_in_file {
                    let is_shared = shares && at == r.start.position_in_file;
                    found.push(file.filter(|_| !is_shared).and_then(|f| f.bytes_at(at).map(|b| (f.encoding(), b))));
                }
                before = Some(&r.end);
            }
        }
        found
    }

    /// Whether two texts which are equal as text are the same characters (T0281: two codes of one
    /// character are two characters): no character has a known code on both sides, from files read
    /// in the same encoding, which differs. Where a code is not known (text not read from a file has
    /// only the character of Unicode), or the files were read in different encodings, whose codes
    /// cannot be compared, the text decides; so it does where the counts differ (as upper case can make).
    pub fn same_codes(a: &[CharCode], b: &[CharCode]) -> bool {
        a.len() != b.len()
            || a.iter().zip(b).all(|(x, y)| match (x, y) {
                (Some((ex, bx)), Some((ey, by))) => ex != ey || bx == by,
                _ => true,
            })
    }

    /// [`SourceBytes::same_codes`] of the characters of two sets of tokens.
    pub fn same_characters(&self, a: &[impl std::ops::Deref<Target = Token>], b: &[impl std::ops::Deref<Target = Token>]) -> bool {
        SourceBytes::same_codes(&self.char_codes(a), &self.char_codes(b))
    }
}

fn is_same_place(a: &Position, b: &Position) -> bool {
    a.position_in_file == b.position_in_file && a.resource_name() == b.resource_name()
}

/// The code of a character as [`SourceBytes::char_codes`] gives it: the encoding of its file (`None`
/// for UTF-8) and its bytes; `None` where they are not known.
pub type CharCode<'a> = Option<(Option<&'a str>, &'a [u8])>;
