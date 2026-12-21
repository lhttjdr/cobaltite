//! `testdata/koopa/test` (upstream Koopa's grammar tests) holds no line with "NOT FOR
//! DISTRIBUTION", "CCVS" or a CCVS85 identification area (`NC2154.2`) beyond the lines listed
//! here. Fragments of the COBOL 85 test suite without these marks are not found by this test;
//! the known ones are listed in testdata/koopa/README.md. The suite has no licence and its programs say
//! "NOT FOR DISTRIBUTION" (docs/evidence.md#nist-suite-and-copybooks-licence); tests that need
//! its programs read them from the suite folder at test time (apps/cobaltite-cli/tests/nist.rs).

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

/// Lines still kept, each waiting for a decision: (file under testdata/koopa, line text).
const KNOWN: &[(&str, &str)] = &[
    // NC205A 004500 and 004600: a picture string split over a continuation line.
    ("test/cobol/koopa/cobol/sources/test/ContinuationOfLines.sample", "004500                        PIC S9(                                   NC2054.2"),
    ("test/cobol/koopa/cobol/sources/test/ContinuationOfLines.sample", "004600-                              6)V9(6).                           NC2054.2"),
];

/// docs/evidence.md#nist-suite-and-copybooks-licence: no line under test/ with the marks above, but
/// for KNOWN (README.md names the suite, which is no text of it).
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
            let upper = line.to_ascii_uppercase();
            if upper.contains("NOT FOR DISTRIBUTION") || upper.contains("CCVS") || line.split_whitespace().any(is_ccvs_ident) {
                found.push((rel.clone(), line.to_string()));
            }
        }
    }
    let known: Vec<(String, String)> = KNOWN.iter().map(|(f, l)| (f.to_string(), l.to_string())).collect();
    assert_eq!(found, known, "CCVS85 text in testdata/koopa");
}

/// The NC215A excerpt of upstream Koopa (sources/test/All.NC215A.sample) is not kept.
#[test]
fn nc215a_sample_is_not_kept() {
    assert!(!root().join("test/cobol/koopa/cobol/sources/test/All.NC215A.sample").exists());
}
