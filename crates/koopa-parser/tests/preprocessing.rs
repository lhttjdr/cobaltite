//! Runs the Java project's preprocessing samples (`*.ppsample`, see
//! `PreprocessingSourceTest`): lines starting with `<` are the input, lines
//! starting with `>` the expected text after preprocessing, in FREE format.
//! Copybooks are looked up next to the sample.
//!
//! The Java project is found via `KOOPA_JAVA`, or as a `koopa` folder next
//! to one of this crate's ancestors.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use koopa_cobol::{CobolProject, SourceFormat, StandardCobolProject};
use koopa_core::Data;

fn java_root() -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in here.ancestors() {
        let candidate = dir.join("koopa");
        if candidate.join("test").is_dir() && candidate.join("src").is_dir() {
            return candidate;
        }
    }
    panic!("cannot find the Java koopa project; set KOOPA_JAVA");
}

fn sample(path: &Path) -> (String, String) {
    let text = std::fs::read_to_string(path).unwrap();
    let (mut input, mut expected) = (String::new(), String::new());
    for line in text.lines() {
        if let Some(l) = line.strip_prefix('<') {
            input.push_str(l);
            input.push('\n');
        } else if let Some(l) = line.strip_prefix('>') {
            expected.push_str(l);
            expected.push('\n');
        }
    }
    (input, expected)
}

/// Samples whose expectation the Java implementation does not meet either:
/// SQLINCLUDE.CPY ends in an empty line, which shows up in the output.
const JAVA_DIFFERS: &[&str] = &["SqlInclude.ppsample"];

#[test]
fn preprocessing_samples() {
    let dir = java_root().join("test/cobol/koopa/cobol/parser/preprocessing/test");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {}", dir.display(), e))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e.eq_ignore_ascii_case("ppsample")).unwrap_or(false))
        .collect();
    files.sort();
    assert!(files.len() >= 20, "expected the Java samples in {}", dir.display());

    let grammars = Rc::new(koopa_grammars::build_grammars().0);
    let mut project = StandardCobolProject::new();
    project.set_default_format(SourceFormat::FREE);
    project.set_default_preprocessing(true);
    let project: Rc<dyn CobolProject> = Rc::new(project);

    let mut failures = Vec::new();
    for file in &files {
        let (input, expected) = sample(file);
        let mut source = koopa_parser::tokens::cobol_tokens(Some(file), &input, &project, &grammars);
        let mut actual = String::new();
        while let Some(d) = source.next() {
            if let Data::Token(t) = d {
                actual.push_str(t.text());
            }
        }
        // The copybooks may have CRLF line endings (git autocrlf), which
        // end up in the token stream; the samples assume LF (Java gives the
        // same CRs).
        let actual = actual.replace("\r\n", "\n");
        let name = file.file_name().unwrap().to_string_lossy();
        if JAVA_DIFFERS.contains(&&*name) {
            // Check the inclusion happened, as Java does.
            if actual.contains("EXEC SQL") || !actual.contains("MOVE 33 TO ZZZ.") {
                failures.push(format!("{}: not expanded:\n{}", file.display(), actual));
            }
            continue;
        }
        if actual != expected {
            failures.push(format!("{}:\n--- expected\n{}--- actual\n{}", file.display(), expected, actual));
        }
    }
    for f in &failures {
        eprintln!("FAIL {}", f);
    }
    assert!(failures.is_empty(), "{} of {} samples failed", failures.len(), files.len());
}
