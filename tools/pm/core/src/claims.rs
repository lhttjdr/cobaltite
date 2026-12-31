//! Do two claims have a path in common?

/// Patterns as in the ledger: `*` within a name, `**` for any number of folders. A folder claims all in it.
pub(crate) fn overlap(a: &str, b: &str) -> bool {
    let (a, b) = (parts(a), parts(b));
    paths(&a, &b)
}

fn parts(pattern: &str) -> Vec<&str> {
    let mut parts: Vec<_> = pattern
        .trim()
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    // What stands without a pattern at its end can be a folder: whoever has the folder has what is in it.
    if parts.last() != Some(&"**") {
        parts.push("**");
    }
    parts
}

fn paths(a: &[&str], b: &[&str]) -> bool {
    match (a, b) {
        ([], []) => true,
        (["**", rest @ ..], other) | (other, ["**", rest @ ..]) => {
            (0..=other.len()).any(|n| paths(rest, &other[n..]))
        }
        ([x, a @ ..], [y, b @ ..]) => names(x.as_bytes(), y.as_bytes()) && paths(a, b),
        _ => false,
    }
}

fn names(a: &[u8], b: &[u8]) -> bool {
    match (a, b) {
        ([], []) => true,
        ([b'*', rest @ ..], other) | (other, [b'*', rest @ ..]) => {
            (0..=other.len()).any(|n| names(rest, &other[n..]))
        }
        ([x, a @ ..], [y, b @ ..]) => x == y && names(a, b),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::overlap;

    #[test]
    fn claims_with_a_path_in_common() {
        for (a, b, common) in [
            ("crates/java/**", "crates/java/src/a.rs", true),
            ("crates/java/**", "crates/java", true),
            ("crates/java", "crates/java/src", true),
            ("crates/java/", "crates/java-x/a", false),
            ("crates/*/src/a.rs", "crates/java/**", true),
            ("crates/*/src/a.rs", "crates/java/tests/**", false),
            ("docs/*.md", "docs/a.md", true),
            ("docs/a*.md", "docs/*b.md", true),
            ("docs/a*.md", "docs/b*.md", false),
            ("**/README.md", "docs/zh/README.md", true),
            ("**", "x", true),
        ] {
            assert_eq!((overlap(a, b), overlap(b, a)), (common, common), "{a} {b}");
        }
    }
}
