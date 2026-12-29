//! Two operands of a statement which share storage. Micro Focus ("Overlapping Operands", HRLHLHDPF60RU031) and IBM ("Overlapping
//! operands", pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4) call the result undefined: the point URR061, asked
//! before the statement changes anything, and only where a byte is really shared.

use std::ops::Range;

use cobaltite_rules::unspecified::{registry, Policy};

/// How two operands can share storage without it being the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allows {
    Nothing,
    /// The two are one place: a MOVE of an item to itself, or an item which is computed from itself.
    Itself,
    /// [IBM] A MOVE of characters: to an item which starts where they do, or which gets one character all over, see [`fills`].
    Characters,
    /// [MF] A MOVE of characters to an item which starts within them: BYTE-MODE-MOVE tells what it does (HRCDRHCDIR8G), see
    /// [`crate::forward_overlap`].
    ByteMode,
    /// [IBM] The same for a MOVE of a copy of the characters. The copy does not have what is there when they go one by one, so an item
    /// which gets one character all over is filled with it: [`fills_from_copy`].
    Fill,
    /// [MF] A MOVE of a copy of characters, to an item which starts within them: as a MOVE of the characters themselves if they are still
    /// those of the copy, and else a refusal of its own, as BYTE-MODE-MOVE tells what is moved there, so that it is not the point:
    /// [`within_copy`].
    Copy,
}

/// The codes by which compiled programs name them.
impl Allows {
    pub const ALL: [Allows; 6] = [Allows::Nothing, Allows::Itself, Allows::Characters, Allows::ByteMode, Allows::Fill, Allows::Copy];

    pub fn code(self) -> u32 {
        Allows::ALL.iter().position(|a| *a == self).expect("is one of all") as u32
    }
}

/// Whether two places which start at `a` and `b` in the same storage share a byte, and that is not allowed. `sent` gives the first
/// characters of the sender.
pub fn is_undefined(allows: Allows, a: &Range<usize>, b: &Range<usize>, sent: impl FnOnce(usize) -> Vec<u8>) -> bool {
    if a.start >= b.end || b.start >= a.end || a.is_empty() || b.is_empty() {
        return false;
    }
    match allows {
        Allows::Nothing => true,
        Allows::Itself => a != b,
        Allows::Characters | Allows::Fill => a.start != b.start && !(a.start < b.start && b.len() <= a.len() && fills(&sent(b.start - a.start))),
        Allows::ByteMode => a.start >= b.start,
        Allows::Copy => false,
    }
}

/// [IBM] How far behind the start of the characters at `a`, of which a copy is sent, the item at `b` starts if they go there one by one: one
/// character fills it, as the first ones of the copy, `sent`, up to there are all the same; or the point was accepted and the characters are
/// still those of the copy (`is_changed`), so that the copy changes nothing.
pub fn fills_from_copy(allows: Allows, a: &Range<usize>, b: &Range<usize>, sent: &[u8], is_changed: impl FnOnce() -> bool) -> Option<usize> {
    let is_within = allows == Allows::Fill && !b.is_empty() && a.start < b.start && b.start < a.end;
    (is_within && (b.len() <= a.len() && fills(&sent[..b.start - a.start]) || !is_changed())).then(|| b.start - a.start)
}

/// [MF] How far behind the start of the bytes of `name` at `a`, of which a copy is sent, the item at `b` starts within them: it gets them
/// one by one, with what is there then. `is_changed`: whether they are no longer those of the copy, as an earlier receiver really shares
/// their storage. Then a copy does not have what is there, and the text why no level accepts it is the error.
pub fn within_copy(allows: Allows, a: &Range<usize>, b: &Range<usize>, name: &str, is_changed: impl FnOnce() -> bool) -> Result<Option<usize>, String> {
    match allows == Allows::Copy && a.start < b.start && b.start < a.end && !b.is_empty() {
        true if is_changed() => Err(copy_text(name)),
        true => Ok(Some(b.start - a.start)),
        false => Ok(None),
    }
}

pub fn copy_text(name: &str) -> String {
    format!("not supported: a MOVE from {name}, of which a copy is sent, to an item which starts within it")
}

/// Why a copy of `size` characters does not do for the part of an item `name` which starts at `start` and is `length` long: nothing is cut.
pub fn copy_too_short(name: &str, start: i128, length: usize, size: usize) -> String {
    format!("not supported yet: {name}({start}:{length}) is longer than the copy of {size} characters which this statement needs of it")
}

/// [IBM] Whether a MOVE of characters to an item which starts right after these first ones of them fills it with one character: they
/// are all the same (APAR PI92022, "overlapping MOVE to initialize").
pub fn fills(before: &[u8]) -> bool {
    before.iter().all(|c| *c == before[0])
}

/// What the point URR061 decides, for a statement of which two operands share storage: nothing where it is accepted, after its warning.
pub fn undefined(statement: &str, a: &str, b: &str, policy: &Policy) -> Result<(), String> {
    registry().decide("URR061", policy).noted().map(|_| ()).map_err(|r| r.with(&text(statement, a, b)))
}

/// What the point URR068 decides, for a STRING whose item is a part of the target and whose delimiter comes or goes as its characters move.
pub fn unsettled_delimiter(item: &str, policy: &Policy) -> Result<(), String> {
    registry().decide("URR068", policy).noted().map(|_| ()).map_err(|r| r.with(&delimiter_text(item)))
}

pub fn delimiter_text(item: &str) -> String {
    format!("not supported: STRING of {item} into itself where the characters which are moved change where its delimiter is, as no page tells whether it is looked for before they are moved")
}

pub fn text(statement: &str, a: &str, b: &str) -> String {
    format!("not supported: {statement} with {a} and {b}, which share storage, as the manual calls the result undefined")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HRLHLHDPF60RU031; Enterprise COBOL 6.4 Language Reference, pp. 326 and 327.
    #[test]
    fn only_a_shared_byte_counts() {
        let is = |allows, a, b| is_undefined(allows, &a, &b, |n| b"  cdefgh"[..n].to_vec());
        assert!(!is(Allows::Nothing, 0..2, 2..4) && !is(Allows::Nothing, 2..4, 0..2) && !is(Allows::Nothing, 0..0, 0..2));
        assert!(is(Allows::Nothing, 0..3, 2..4) && is(Allows::Nothing, 0..2, 0..2));
        assert!(!is(Allows::Itself, 0..2, 0..2) && is(Allows::Itself, 0..2, 0..3));
        assert!(!is(Allows::Characters, 0..3, 0..8) && is(Allows::Characters, 2..8, 0..8));
        // Two blanks in front, and a `c` behind them.
        assert!(!is(Allows::Characters, 0..8, 2..8) && is(Allows::Characters, 0..8, 3..8));
        // Longer than the sender: blanks from elsewhere fill the rest.
        assert!(is(Allows::Characters, 0..6, 2..9));
        // A copy: the same, and then it is filled.
        assert!(!is(Allows::Fill, 0..3, 0..8) && !is(Allows::Fill, 0..8, 2..8) && is(Allows::Fill, 0..8, 3..8) && is(Allows::Fill, 2..8, 0..8));
        let filled = |allows, b, sent: &[u8], is_changed| fills_from_copy(allows, &(0..4), &b, sent, || is_changed);
        assert_eq!(filled(Allows::Fill, 1..4, b"1234", true), Some(1));
        assert_eq!(filled(Allows::Fill, 2..4, b"1134", true), Some(2));
        assert_eq!(filled(Allows::Fill, 2..4, b"1234", true), None);
        assert_eq!(filled(Allows::Fill, 1..6, b"1234", true), None);
        assert_eq!(filled(Allows::Fill, 1..6, b"1234", false), Some(1));
        assert_eq!(filled(Allows::Fill, 0..4, b"1234", false), None);
        assert_eq!(filled(Allows::Characters, 1..4, b"1234", false), None);
        assert!(!is(Allows::Copy, 0..8, 2..8));
        assert_eq!(copy_too_short("L", 1, 4, 1), "not supported yet: L(1:4) is longer than the copy of 1 characters which this statement needs of it");
        let refused = |allows, a, b| within_copy(allows, &a, &b, "P", || true).is_err();
        assert!(refused(Allows::Copy, 0..4, 1..6) && !refused(Allows::Copy, 0..4, 0..6) && !refused(Allows::Copy, 1..4, 0..6));
        assert!(!refused(Allows::Copy, 0..4, 4..6) && !refused(Allows::Copy, 0..4, 1..1) && !refused(Allows::ByteMode, 0..4, 1..6));
        // That they might be one storage is no reason to stop: only what was really changed is.
        assert_eq!(within_copy(Allows::Copy, &(0..4), &(1..6), "P", || false), Ok(Some(1)));
        assert_eq!(within_copy(Allows::Copy, &(0..4), &(0..6), "P", || false), Ok(None));
        assert!(!is(Allows::ByteMode, 0..8, 2..8) && is(Allows::ByteMode, 2..8, 0..8) && is(Allows::ByteMode, 0..6, 0..8));
    }
}
