//! Runs the Java project's `.stage` tests for the KG and stage grammars.

use std::path::PathBuf;

/// The Java project: `KOOPA_JAVA`, or a `koopa` folder next to one of this
/// crate's ancestors (which also works from git worktrees).
fn java_test_dir(rel: &str) -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base).join(rel);
    }
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in here.ancestors() {
        let candidate = dir.join("koopa");
        if candidate.join("test").is_dir() && candidate.join("src").is_dir() {
            return candidate.join(rel);
        }
    }
    panic!("cannot find the Java koopa project; set KOOPA_JAVA");
}

fn stage_files(dir: &PathBuf) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {}", dir.display(), e))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "stage").unwrap_or(false))
        .collect();
    v.sort();
    v
}

fn run(dir: &str, grammars: &cobaltite_core::grammar::Grammars, key: &str) {
    let files = stage_files(&java_test_dir(dir));
    let suite = cobaltite_stage::SuiteOfStages::load(&files, &|r, t| cobaltite_kg::tokens(r, t)).unwrap();
    let report = cobaltite_stage::run_suite(&suite, grammars, key, &|s| cobaltite_kg::tokens("", s)).unwrap();
    for f in &report.failures {
        eprintln!("FAIL {}", f);
    }
    eprintln!("{}: {} passed, {} failed", dir, report.passed, report.failures.len());
    assert!(report.failures.is_empty());
}

#[test]
fn kg_grammar_stages() {
    run("test/dsl/koopa/dsl/kg/grammar/test", &cobaltite_kg::kg_grammars(), "kg");
}

#[test]
fn stage_grammar_stages() {
    run("test/dsl/koopa/dsl/stage/grammar/test", &cobaltite_stage::stage_grammars(), "stage");
}
