//! Runs the Java project's `.stage` tests for the COBOL, preprocessing,
//! directives, SQL and CICS grammars, tokenizing samples the way the
//! corresponding Java test suites do.
//!
//! The Java project is found via `KOOPA_JAVA`, or as a `koopa` folder next
//! to one of this crate's ancestors.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use koopa_cobol::{SourceFormat, TabStops};
use koopa_core::data::Tag;
use koopa_core::grammar::Grammars;
use koopa_core::sources::{BasicTokens, Source, TagAll};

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

fn run(dir: &str, grammars: &Grammars, key: &str, sample_source: &dyn Fn(&str) -> Box<dyn Source>) {
    let files = stage_files(&java_root().join(dir));
    let suite = koopa_stage::SuiteOfStages::load(&files, &|r, t| koopa_kg::tokens(r, t)).unwrap();
    let report = koopa_stage::run_suite(&suite, grammars, key, sample_source).unwrap();
    for f in &report.failures {
        eprintln!("FAIL {}", f);
    }
    eprintln!("{}: {} passed, {} failed", dir, report.passed, report.failures.len());
    assert!(report.failures.is_empty(), "{} failures", report.failures.len());
}

fn grammars() -> Rc<Grammars> {
    Rc::new(koopa_grammars::build_grammars().0)
}

/// `BasicTokens.getNewSource("test", reader)`.
fn basic(sample: &str) -> Box<dyn Source> {
    BasicTokens::new_source(Some("test".into()), sample)
}

/// `CobolTokens.getNewSource(reader, project)` with a `BasicCobolProject` in
/// FREE format.
fn cobol(grammars: &Rc<Grammars>) -> impl Fn(&str) -> Box<dyn Source> + '_ {
    move |sample| {
        koopa_grammars::tokens::cobol_tokens(None, sample, SourceFormat::FREE, 1, TabStops::new(), grammars.clone())
    }
}

/// `TagAll(BasicTokens.getNewSource(null, reader), format)`.
fn directives(format: SourceFormat) -> impl Fn(&str) -> Box<dyn Source> {
    move |sample| Box::new(TagAll::new(BasicTokens::new_source(None, sample), &[format.tag()]))
}

#[test]
fn sql_stages() {
    run("test/sql/koopa/sql/grammar/test", &grammars(), koopa_grammars::SQL, &basic);
}

#[test]
fn cics_stages() {
    run("test/cics/koopa/cics/grammar/test", &grammars(), koopa_grammars::CICS, &basic);
}

#[test]
fn fixed_directives_stages() {
    let g = grammars();
    run(
        "test/cobol/koopa/cobol/grammar/directives/test/fixed",
        &g,
        koopa_grammars::DIRECTIVES,
        &directives(SourceFormat::FIXED),
    );
}

#[test]
fn free_directives_stages() {
    let g = grammars();
    run(
        "test/cobol/koopa/cobol/grammar/directives/test/free",
        &g,
        koopa_grammars::DIRECTIVES,
        &directives(SourceFormat::FREE),
    );
}

/// The Java suite uses `project.getGrammar()`, i.e. the COBOL grammar.
#[test]
fn preprocessing_stages() {
    let g = grammars();
    run("test/cobol/koopa/cobol/grammar/preprocessing/test", &g, koopa_grammars::COBOL, &cobol(&g));
}

#[test]
fn cobol_stages() {
    let g = grammars();
    run("test/cobol/koopa/cobol/grammar/test", &g, koopa_grammars::COBOL, &cobol(&g));
}

#[test]
fn grammars_link() {
    let (g, ids) = koopa_grammars::build_grammars();
    assert_eq!(g.behavior(ids.cobol).namespace(), "cobol");
    assert_eq!(g.behavior(ids.directives).namespace(), "cobol-directives");
    let _ = Tag::WORD;
}

#[test]
fn grammars_load_from_a_folder() {
    let sources = koopa_grammars::GrammarSources::from_dir(java_root().join("src")).unwrap();
    assert!(sources.cobol.name.ends_with("Cobol.kg") && sources.cobol.name != "Cobol.kg");
    let defaults = koopa_grammars::GrammarSources::default();
    assert_eq!(sources.sql.text.replace("\r\n", "\n"), defaults.sql.text.replace("\r\n", "\n"));
    koopa_grammars::build_grammars_from(&sources, Default::default()).unwrap();
}

#[test]
fn grammar_errors_name_the_rule_and_line() {
    let mut sources = koopa_grammars::GrammarSources::default();
    sources.cics.text = "grammar CICS extends CICSBase.\n\ndef cicsStatement =\n  foo @NOSUCHTAG _\nend\n".into();
    let e = koopa_grammars::build_grammars_from(&sources, Default::default()).err().unwrap().to_string();
    assert!(e.contains("CICS.kg:4") && e.contains("cicsStatement") && e.contains("NOSUCHTAG"), "{}", e);

    let mut sources = koopa_grammars::GrammarSources::default();
    sources.cics.text = "grammar CICS extends CICSBase.\n\ndef cicsStatement = undefinedRule end\n".into();
    let e = koopa_grammars::build_grammars_from(&sources, Default::default()).err().unwrap().to_string();
    assert!(e.contains("cics") && e.contains("cicsStatement") && e.contains("undefinedRule"), "{}", e);
}
