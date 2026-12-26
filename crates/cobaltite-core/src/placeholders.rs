//! Placeholders in parentheses, as `(TAG)` in `WS-(TAG)-X`, which COPY REPLACING or REPLACE had to fill in and did not (HRLHLHCOMP02 and
//! HRLHLHCOMP03 of Visual COBOL 11.0). Once these are done, the hyphens around one are minus signs, and `WS-(TAG)-X` is no name.

use crate::data::{Tag, TokenRef};

/// The placeholder of the first `-(TAG)-X` in `tokens`, written without blanks, as `(TAG)`.
pub fn unfilled(tokens: &[TokenRef]) -> Option<String> {
    (0..tokens.len()).find_map(|i| unfilled_at_start(&tokens[i..]))
}

/// The same, where `tokens` start with it.
pub fn unfilled_at_start(tokens: &[TokenRef]) -> Option<String> {
    let is_part = |t: &TokenRef| t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || matches!(t.text(), "-" | "_");
    let has_text = |i: usize, text: &str| tokens.get(i).is_some_and(|t| t.text() == text);
    if !(has_text(0, "-") && has_text(1, "(")) {
        return None;
    }
    let length = tokens[2..].iter().take_while(|t| is_part(t)).count();
    let tag: String = tokens[2..2 + length].iter().map(|t| t.text()).collect();
    let end = 2 + length;
    let is_one = tag.chars().any(|c| c.is_alphabetic())
        && has_text(end, ")")
        && has_text(end + 1, "-")
        && tokens.get(end + 2).is_some_and(|t| t.has_any_tag(&[Tag::WORD, Tag::NUMBER]))
        && tokens[..end + 3].windows(2).all(|w| are_joined(&w[0], &w[1]));
    is_one.then(|| format!("({tag})"))
}

/// Whether nothing is between two tokens of a source.
pub fn are_joined(a: &TokenRef, b: &TokenRef) -> bool {
    a.end().resource() == b.start().resource() && a.end().position_in_file + 1 == b.start().position_in_file
}

/// What a message says about one.
pub fn advice(placeholder: &str) -> String {
    format!("{placeholder} looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it")
}
