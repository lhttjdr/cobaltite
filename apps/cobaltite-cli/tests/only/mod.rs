//! What a test finds by a name in a page of the guide has to be there once: of two with one name the test would take the first, and be right only by the order of the page.

/// The only one of `found`; `what` is the name which was looked for.
pub fn only<T>(found: impl IntoIterator<Item = T>, what: &str) -> T {
    let mut found = found.into_iter();
    let first = found.next().unwrap_or_else(|| panic!("no {what}"));
    assert!(found.next().is_none(), "{what} is in the page twice");
    first
}
