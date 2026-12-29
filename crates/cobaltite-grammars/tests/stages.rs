//! Runs the Java project's `.stage` tests for the COBOL, preprocessing,
//! directives, SQL and CICS grammars, tokenizing samples the way the
//! corresponding Java test suites do.
//!
//! These come from upstream Koopa, and live in `testdata/koopa`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_cobol::{SourceFormat, TabStops};
use cobaltite_core::data::Tag;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{BasicTokens, Source, TagAll};

fn test_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/koopa")
}

fn stage_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {}", dir.display(), e))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "stage").unwrap_or(false))
        .collect();
    v.sort();
    v
}

/// The folder has `at_least` so many files.
fn run(dir: &str, at_least: usize, grammars: &Grammars, key: &str, sample_source: &dyn Fn(&str) -> Box<dyn Source>) {
    let files = stage_files(&test_root().join(dir));
    assert!(files.len() >= at_least, "{dir}: only {} files of {at_least}", files.len());
    let suite = cobaltite_stage::SuiteOfStages::load(&files, &|r, t| cobaltite_kg::tokens(r, t)).unwrap();
    let report = cobaltite_stage::run_suite(&suite, grammars, key, sample_source).unwrap();
    for f in &report.failures {
        eprintln!("FAIL {}", f);
    }
    eprintln!("{}: {} passed, {} failed", dir, report.passed, report.failures.len());
    assert!(report.passed > 0 || !report.failures.is_empty(), "{dir}: no test ran");
    assert!(report.failures.is_empty(), "{} failures", report.failures.len());
}

/// With the maximum word length which Java had.
fn grammars() -> Arc<Grammars> {
    let words = cobaltite_grammars::words::CobolWords::default().with_max_length(31);
    Arc::new(cobaltite_grammars::build_grammars_from(&Default::default(), words).expect("the grammars load").0)
}

/// `BasicTokens.getNewSource("test", reader)`.
fn basic(sample: &str) -> Box<dyn Source> {
    BasicTokens::new_source(Some("test".into()), sample)
}

/// `CobolTokens.getNewSource(reader, project)` with a `BasicCobolProject` in
/// FREE format.
fn cobol(grammars: &Arc<Grammars>) -> impl Fn(&str) -> Box<dyn Source> + '_ {
    move |sample| {
        cobaltite_grammars::tokens::cobol_tokens(None, sample, SourceFormat::FREE, 1, TabStops::new(), grammars.clone())
    }
}

/// `TagAll(BasicTokens.getNewSource(null, reader), format)`.
fn directives(format: SourceFormat) -> impl Fn(&str) -> Box<dyn Source> {
    move |sample| Box::new(TagAll::new(BasicTokens::new_source(None, sample), &[format.tag()]))
}

#[test]
fn sql_stages() {
    run("test/sql/koopa/sql/grammar/test", 38, &grammars(), cobaltite_grammars::SQL, &basic);
}

#[test]
fn cics_stages() {
    run("test/cics/koopa/cics/grammar/test", 1, &grammars(), cobaltite_grammars::CICS, &basic);
}

#[test]
fn fixed_directives_stages() {
    let g = grammars();
    run(
        "test/cobol/koopa/cobol/grammar/directives/test/fixed",
        1,
        &g,
        cobaltite_grammars::DIRECTIVES,
        &directives(SourceFormat::FIXED),
    );
}

#[test]
fn free_directives_stages() {
    let g = grammars();
    run(
        "test/cobol/koopa/cobol/grammar/directives/test/free",
        1,
        &g,
        cobaltite_grammars::DIRECTIVES,
        &directives(SourceFormat::FREE),
    );
}

/// The Java suite uses `project.getGrammar()`, i.e. the COBOL grammar.
#[test]
fn preprocessing_stages() {
    let g = grammars();
    run("test/cobol/koopa/cobol/grammar/preprocessing/test", 1, &g, cobaltite_grammars::COBOL, &cobol(&g));
}

#[test]
fn cobol_stages() {
    let g = grammars();
    run("test/cobol/koopa/cobol/grammar/test", 79, &g, cobaltite_grammars::COBOL, &cobol(&g));
}

#[test]
fn grammars_link() {
    let (g, ids) = cobaltite_grammars::build_grammars();
    assert_eq!(g.behavior(ids.cobol).namespace(), "cobol");
    assert_eq!(g.behavior(ids.directives).namespace(), "cobol-directives");
    let _ = Tag::WORD;
}

#[test]
fn grammars_load_from_a_folder() {
    let sources = cobaltite_grammars::GrammarSources::from_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("kg")).unwrap();
    assert!(sources.cobol.name.ends_with("Cobol.kg") && sources.cobol.name != "Cobol.kg");
    let defaults = cobaltite_grammars::GrammarSources::default();
    assert_eq!(sources.sql.text.replace("\r\n", "\n"), defaults.sql.text.replace("\r\n", "\n"));
    cobaltite_grammars::build_grammars_from(&sources, Default::default()).unwrap();
}

#[test]
fn grammar_errors_name_the_rule_and_line() {
    let mut sources = cobaltite_grammars::GrammarSources::default();
    sources.cics.text = "grammar CICS extends CICSBase.\n\ndef cicsStatement =\n  foo @NOSUCHTAG _\nend\n".into();
    let e = cobaltite_grammars::build_grammars_from(&sources, Default::default()).err().unwrap().to_string();
    assert!(e.contains("CICS.kg:4") && e.contains("cicsStatement") && e.contains("NOSUCHTAG"), "{}", e);

    let mut sources = cobaltite_grammars::GrammarSources::default();
    sources.cics.text = "grammar CICS extends CICSBase.\n\ndef cicsStatement = undefinedRule end\n".into();
    let e = cobaltite_grammars::build_grammars_from(&sources, Default::default()).err().unwrap().to_string();
    assert!(e.contains("cics") && e.contains("cicsStatement") && e.contains("undefinedRule"), "{}", e);
}

/// A grammar of a user, which only has what is different.
#[test]
fn extending_a_grammar() {
    let build = |text: &str| {
        let mut sources = cobaltite_grammars::GrammarSources::default();
        sources.extensions.push(cobaltite_grammars::GrammarSource { name: "Our.kg".into(), text: text.into() });
        cobaltite_grammars::build_grammars_from(&sources, Default::default()).map(|(g, _)| g).map_err(|e| e.to_string())
    };
    let wrong = |text: &str| build(text).map(|_| ()).unwrap_err();
    assert!(build("grammar Our extends Cobol.\nextend def verb = 'FETCH-RATE' end\n").is_ok());
    let e = wrong("grammar Our extends Cobol.\n\nextend def vreb = 'FETCH-RATE' end\n");
    assert!(e.contains("Our.kg:3") && e.contains("there is no rule vreb in Cobol to extend"), "{e}");
    let e = wrong("grammar Our extends Cobal.\ndef a = NEXT end\n");
    assert!(e.contains("Our.kg:1") && e.contains("has to extend SQL"), "{e}");
    let e = wrong("grammar Our extends Cobol.\nextend private def verb = NEXT end\n");
    assert!(e.contains("cannot have modifiers"), "{e}");
}
