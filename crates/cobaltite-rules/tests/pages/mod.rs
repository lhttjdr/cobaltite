//! The IDs of the pages of the manuals in a text; the forms are told in `manual_pages.rs`. Shared with `design_cases.rs`.

use std::collections::BTreeSet;

/// The ID of a page at the start of `rest`, which follows no letter, digit or `_`.
fn id_at(rest: &[char]) -> Option<String> {
    let is_word = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
    let starts = |prefix: &str| rest.iter().take(prefix.len()).copied().eq(prefix.chars());
    let ends_at = |n: usize| !rest.get(n).is_some_and(is_word);
    let text = |n: usize| rest[..n].iter().collect::<String>();
    if starts("GUID-") {
        let digits = rest[5..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
        return (digits >= 8).then(|| format!("GUID-{}", text(13)[5..].to_ascii_uppercase()));
    }
    if ["HR", "BK", "HH", "HCOM"].iter().any(|p| starts(p)) {
        let n = rest.iter().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).count();
        return (n >= 8 && ends_at(n) && rest.get(n) != Some(&'…')).then(|| text(n));
    }
    if starts("PCBL") || starts("TCPI") {
        let digits = rest[4..].iter().take_while(|c| c.is_ascii_digit()).count();
        return (digits == 4 && ends_at(8)).then(|| text(8));
    }
    let letters = rest.iter().take_while(|c| c.is_ascii_lowercase()).count();
    let digits = rest.iter().skip(letters).take_while(|c| c.is_ascii_digit()).count();
    (letters == 3 && digits == 13 && rest[3] == '1' && ends_at(16)).then(|| text(16))
}

/// The IDs of pages in a text.
pub fn ids(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    (0..chars.len()).filter(|&i| i == 0 || !is_word(chars[i - 1])).filter_map(|i| id_at(&chars[i..])).collect()
}
