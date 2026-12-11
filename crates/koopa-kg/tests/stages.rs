//! Runs the Java project's `.stage` tests for the KG and stage grammars.

use std::path::PathBuf;

fn java_test_dir(rel: &str) -> PathBuf {
    let base = std::env::var("KOOPA_JAVA").unwrap_or_else(|_| "../../../koopa".into());
    PathBuf::from(base).join(rel)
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

fn run(dir: &str, grammars: &koopa_core::grammar::Grammars, key: &str) {
    let files = stage_files(&java_test_dir(dir));
    let suite = koopa_stage::SuiteOfStages::load(&files, &|r, t| koopa_kg::tokens(r, t)).unwrap();
    let report = koopa_stage::run_suite(&suite, grammars, key, &|s| koopa_kg::tokens("", s)).unwrap();
    for f in &report.failures {
        eprintln!("FAIL {}", f);
    }
    eprintln!("{}: {} passed, {} failed", dir, report.passed, report.failures.len());
    assert!(report.failures.is_empty());
}

#[test]
fn kg_grammar_stages() {
    run("test/dsl/koopa/dsl/kg/grammar/test", &koopa_kg::kg_grammars(), "kg");
}

#[test]
fn stage_grammar_stages() {
    run("test/dsl/koopa/dsl/stage/grammar/test", &koopa_stage::stage_grammars(), "stage");
}
