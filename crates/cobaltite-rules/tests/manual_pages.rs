//! The pages of the manuals of Micro Focus which docs/compatibility.md and its details in
//! docs/compatibility-notes.md cite (in English, Chinese and Japanese) are each named by a test
//! or by the code: what they tell is pinned there. A page which only says where something comes
//! from, with nothing which a test can show, is in `manual_pages_exempt.tsv`, with the reason.
//!
//! A page is named by its ID: `HR…` and `BK…` as they are, and `GUID-` with the first 8 hexadecimal
//! digits of the GUID, as the docs mostly write them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const EXEMPT: &str = "manual_pages_exempt.tsv";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The IDs of pages in a text.
fn ids(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = BTreeSet::new();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut i = 0;
    while i < chars.len() {
        if i > 0 && is_word(chars[i - 1]) {
            i += 1;
            continue;
        }
        let rest: String = chars[i..chars.len().min(i + 64)].iter().collect();
        if let Some(hex) = rest.strip_prefix("GUID-") {
            let digits: String = hex.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            if digits.len() >= 8 {
                out.insert(format!("GUID-{}", &digits[..8].to_ascii_uppercase()));
            }
        } else if rest.starts_with("HR") || rest.starts_with("BK") {
            let word: String = rest.chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect();
            let after = rest.chars().nth(word.chars().count());
            if word.len() >= 8 && !after.is_some_and(is_word) {
                out.insert(word);
            }
        }
        i += 1;
    }
    out
}

/// Those in the files under `folder`, but for the list of exemptions and what is built.
fn ids_below(folder: &Path, out: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != "node_modules" {
                ids_below(&path, out);
            }
        } else if name != EXEMPT {
            if let Ok(bytes) = fs::read(&path) {
                out.extend(ids(&String::from_utf8_lossy(&bytes)));
            }
        }
    }
}

/// The exemptions: an ID, a tab and why.
fn exempt() -> BTreeMap<String, String> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(EXEMPT)).unwrap();
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let (id, why) = line.split_once('\t').unwrap_or((line, ""));
        assert!(!why.trim().is_empty(), "{EXEMPT}: {id} has no reason");
        assert!(out.insert(id.to_string(), why.to_string()).is_none(), "{EXEMPT}: {id} is there twice");
    }
    out
}

#[test]
fn cited_pages_are_tested() {
    let docs = [
        "docs/compatibility.md",
        "docs/zh/compatibility.md",
        "docs/ja/compatibility.md",
        "docs/compatibility-notes.md",
        "docs/zh/compatibility-notes.md",
        "docs/ja/compatibility-notes.md",
    ];
    let cited: BTreeSet<String> = docs.iter().flat_map(|d| ids(&fs::read_to_string(root().join(d)).unwrap())).collect();
    let mut named = BTreeSet::new();
    ids_below(&root().join("crates"), &mut named);
    ids_below(&root().join("apps"), &mut named);
    let exempt = exempt();
    let missing: Vec<&String> = cited.iter().filter(|id| !named.contains(*id) && !exempt.contains_key(*id)).collect();
    assert!(missing.is_empty(), "pages which docs/compatibility.md cites, but no test or code names, nor {EXEMPT}: {missing:?}");
    let stale: Vec<&String> = exempt.keys().filter(|id| named.contains(*id) || !cited.contains(*id)).collect();
    assert!(stale.is_empty(), "in {EXEMPT}, but named by a test or the code, or no longer cited: {stale:?}");
}

#[test]
fn ids_of_pages() {
    let text = "HRCDRHCDIR4E, GUID-134d0d5e-BF9B and (GUID-9B910ADC); not XHRLHLHPDF60A, HRX or GUID-12";
    let found: Vec<String> = ids(text).into_iter().collect();
    assert_eq!(found, ["GUID-134D0D5E", "GUID-9B910ADC", "HRCDRHCDIR4E"]);
}
