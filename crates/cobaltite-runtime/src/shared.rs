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
}

/// The codes by which compiled programs name them.
impl Allows {
    pub const ALL: [Allows; 4] = [Allows::Nothing, Allows::Itself, Allows::Characters, Allows::ByteMode];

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
        Allows::Characters => a.start != b.start && !(a.start < b.start && b.len() <= a.len() && fills(&sent(b.start - a.start))),
        Allows::ByteMode => a.start >= b.start,
    }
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
        assert!(!is(Allows::ByteMode, 0..8, 2..8) && is(Allows::ByteMode, 2..8, 0..8) && is(Allows::ByteMode, 0..6, 0..8));
    }
}
