//! The programs of the cobol85 test suite are correct, so the semantic model
//! should not find anything wrong in them, except for the placeholders
//! (`XXXXX084`) which have to be replaced before the programs can be compiled.
//!
//! Set `COBALTITE_GOLDEN=full` to check all programs. See `golden.rs` for how the
//! Java project is found.

use std::path::{Path, PathBuf};

use cobaltite_parser::{CobolParser, ParserConfig};
use cobaltite_semantics::{Certainty, Options, analyze};

fn suite() -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base).join("testsuite/cobol85");
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = here.ancestors().map(|d| d.join("koopa/testsuite/cobol85"));
    dirs.into_iter().find(|d| d.is_dir()).expect("cannot find the Java koopa project; set KOOPA_JAVA")
}

#[test]
fn no_problems_in_the_cobol85_suite() {
    let full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let dir = suite();
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    files.retain(|f| f.extension().is_some_and(|e| e == "CBL"));
    // NC211A has alternative lines, marked with a letter in the indicator
    // column, of which one set has to be removed before it can be compiled.
    files.retain(|f| f.file_stem().is_some_and(|n| n != "NC211A"));
    files.sort();
    let (mut items, mut without_layout, mut problems) = (0, 0, Vec::new());
    for file in files.iter().step_by(if full { 1 } else { 16 }) {
        let model = analyze(&parser.parse_file(file).unwrap().tree.unwrap(), Options::default());
        for p in &model.programs {
            items += p.items.len();
            without_layout += p.items.iter().filter(|i| i.layout.is_none()).count();
            let sure = p.issues.iter().filter(|i| i.certainty == Certainty::Sure && !i.text.starts_with("XXXXX"));
            problems.extend(sure.map(|i| format!("{}: {}", file.display(), i.text)));
        }
    }
    assert!(problems.is_empty(), "{:#?}", problems);
    assert!(items > 1000, "only {items} items");
    assert!(without_layout * 1000 < items, "{without_layout} of {items} items have no layout");
}
