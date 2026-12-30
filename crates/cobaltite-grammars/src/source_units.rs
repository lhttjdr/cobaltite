//! Whether a source unit begins in a text, by its words alone: for a text which the grammar does not read to its end.

use cobaltite_core::data::Data;

use crate::decimal_comma::pieces;
use crate::long_words::UNITS;

/// Whether the heading of a source unit is in `source`: IDENTIFICATION DIVISION, or the paragraph with the name of a program, class,
/// function, interface or method. It is one only at the start or behind a period. Elsewhere the word is a data-name or a special
/// register, and in a comment, a literal or from EXEC to END-EXEC it is no word of COBOL.
pub fn begins_unit(source: &[Data]) -> bool {
    let words = pieces(source);
    let (mut can_begin, mut is_other) = (true, false);
    for (k, (word, _)) in words.iter().enumerate() {
        is_other |= matches!(word.as_str(), "EXEC" | "EXECUTE");
        let is_header = matches!(word.as_str(), "IDENTIFICATION" | "ID") && words.get(k + 1).is_some_and(|(next, _)| next == "DIVISION");
        if can_begin && !is_other && (is_header || UNITS.contains(&word.as_str())) {
            return true;
        }
        is_other &= word != "END-EXEC";
        can_begin = word == ".";
    }
    false
}
