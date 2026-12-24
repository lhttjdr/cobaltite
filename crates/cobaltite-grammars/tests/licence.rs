//! `testdata/koopa/test` (upstream Koopa's grammar tests) holds no line with a mark of the COBOL 85
//! test suite (NIST CCVS85): "NOT FOR DISTRIBUTION", "CCVS", an identification area such as
//! `NC2154.2`, the name of a suite program such as `NC211A`, or a comment naming one such as
//! `# Errors in NC211`. Copied suite text without any of these marks is not found by this test.
//! The suite has no licence and its programs say "NOT FOR DISTRIBUTION"
//! (docs/evidence/README.md#nist-suite-and-copybooks-licence); tests that need its programs read them
//! from the suite folder at test time (apps/cobaltite-cli/tests/nist.rs).

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/koopa")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// The identification area of a CCVS85 program line: the first five characters of the
/// program name and the suite version 4.2, as `NC2154.2` in NC215A.
fn is_ccvs_ident(word: &str) -> bool {
    let b = word.as_bytes();
    b.len() == 8 && b[..2].iter().all(u8::is_ascii_uppercase) && b[2..5].iter().all(u8::is_ascii_digit) && &b[5..] == b"4.2"
}

/// Two capital letters and three digits, as the suite names its programs and copybooks
/// (`NC211`, `KP004`); `letter` also takes a sixth capital letter (`NC211A`, `IF401M`).
fn is_suite_name(word: &str, letter: bool) -> bool {
    let word = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
    let word = word.strip_suffix(".CBL").unwrap_or(word);
    let b = word.as_bytes();
    let head = b.len() >= 5 && b[..2].iter().all(u8::is_ascii_uppercase) && b[2..5].iter().all(u8::is_ascii_digit);
    head && (b.len() == 6 && b[5].is_ascii_uppercase() || b.len() == 5 && !letter)
}

/// A line that marks suite text. A comment (after `#`) naming a program or copybook marks it;
/// in test text only a full program name does, as `IF401` (a word starting with a verb) and
/// `COPY KP004` are names, not text of the suite.
fn marks_suite_text(line: &str) -> bool {
    let upper = line.to_ascii_uppercase();
    let comment = line.find('#').map(|i| &line[i..]).unwrap_or("");
    upper.contains("NOT FOR DISTRIBUTION")
        || upper.contains("CCVS")
        || line.split_whitespace().any(|w| is_ccvs_ident(w) || is_suite_name(w, true))
        || comment.split_whitespace().any(|w| is_suite_name(w, false))
}

/// docs/evidence/README.md#nist-suite-and-copybooks-licence: no line under test/ marks suite text
/// (README.md names the suite, which is no text of it).
#[test]
fn testdata_koopa_holds_no_ccvs85_text() {
    let root = root();
    let mut all = Vec::new();
    files(&root.join("test"), &mut all);
    all.sort();
    assert!(all.len() > 100, "expected the Koopa tests in {}", root.display());
    let mut found = Vec::new();
    for path in &all {
        let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let rel = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            if marks_suite_text(line) {
                found.push(format!("{rel}: {line}"));
            }
        }
    }
    assert_eq!(found, Vec::<String>::new(), "CCVS85 text in testdata/koopa");
}

/// Lines of the shapes of those removed from testdata/koopa (the NC215A excerpt; NC205A in
/// ContinuationOfLines.sample; NC211A and NC238A in Conditions.stage) are found.
#[test]
fn removed_fragments_would_be_found() {
    for line in [
        // Made-up lines of the same shapes, not the removed text.
        "000100 IDENTIFICATION DIVISION.                                         AB1234.2",
        "000200 CCVS-LIKE NAME.",
        "# Split picture string (AB123A). ###",
        "# Errors in AB123",
        "# From AB123A.CBL",
        "+[ CD456M ]",
    ] {
        assert!(marks_suite_text(line), "{line}");
    }
    for line in ["+[ IF401 ]", "+[ COPY KP004", "# Issue #15:", "+[ NOT QTY > MAX-QTY OR QTY = MAX-QTY AND BALANCE-1 ZERO ]"] {
        assert!(!marks_suite_text(line), "{line}");
    }
}

/// The NC215A excerpt of upstream Koopa (sources/test/All.NC215A.sample) is not kept.
#[test]
fn nc215a_sample_is_not_kept() {
    assert!(!root().join("test/cobol/koopa/cobol/sources/test/All.NC215A.sample").exists());
}
