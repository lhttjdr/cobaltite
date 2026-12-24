//! What the test data of this crate may hold, by its licence.
//!
//! The COBOL 85 test suite of NIST (CCVS85) is not a work of the US Government and has no
//! licence; its programs say "CCVS85 4.2 COPY - NOT FOR DISTRIBUTION"
//! (docs/evidence/README.md#nist-suite-and-copybooks-licence). Tests which use its programs read them
//! from the suite at test time (`golden.rs`, `nist_programs_match_java`).

use std::fs;
use std::path::{Path, PathBuf};

fn files(folder: &Path, all: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, all);
        } else {
            all.push(path);
        }
    }
}

/// docs/evidence/README.md#nist-suite-and-copybooks-licence: no program of CCVS85, and no output which
/// holds its text, is in `tests/data` or `tests/golden`.
#[test]
fn test_data_holds_no_program_of_the_nist_suite() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut all = Vec::new();
    for folder in ["data", "golden"] {
        files(&tests.join(folder), &mut all);
    }
    assert!(all.len() > 10, "the test data is not where it was: {all:?}");
    let marked: Vec<_> = all
        .iter()
        .filter(|path| {
            // As ISO-8859-1, as the tests read them.
            let text: String = fs::read(path).unwrap().iter().map(|b| *b as char).collect();
            text.contains("NOT FOR DISTRIBUTION") || text.contains("CCVS85")
        })
        .collect();
    assert!(marked.is_empty(), "programs of the NIST suite (or their text) in the test data: {marked:?}");
}
