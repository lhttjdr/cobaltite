//! A parse which takes over what it can from the one before a change gives
//! exactly the same as one which starts from nothing.
//!
//! `COBALTITE_CHANGES` is the number of changes to make to each program, and
//! `COBALTITE_CHANGES_START` picks others than the usual ones. With
//! `COBALTITE_CHANGES_ALL`, each program of the COBOL 85 test suite gets changed.

#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;
#[path = "common/dump.rs"]
mod dump;
#[path = "common/edits.rs"]
mod edits;
#[path = "common/made_up.rs"]
mod made_up;
#[path = "common/programs.rs"]
mod programs;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::{CobolParser, KeptParse, ParserConfig, SourceFormat, DIALECTS};
use dump::dump;
use edits::Editor;
use programs::{FREE, PREPROCESSED};

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// The COBOL 85 test suite, in the Java project.
fn test_suite() -> PathBuf {
    let java = std::env::var("KOOPA_JAVA").map(PathBuf::from).unwrap_or_else(|_| folder("../../../koopa"));
    java.join("testsuite/cobol85")
}

fn number(variable: &str, usual: u64) -> u64 {
    std::env::var(variable).map_or(usual, |n| n.parse().expect("a number"))
}

fn configs() -> Vec<ParserConfig> {
    let all = || ParserConfig { keep_tokens: true, ..ParserConfig::default() };
    let preprocessing = ParserConfig { preprocessing: true, copybook_paths: vec![folder("tests/copybooks"), test_suite()], ..all() };
    vec![
        ParserConfig { strict: DIALECTS.first().copied(), ..preprocessing.clone() },
        all(),
        ParserConfig { format: SourceFormat::VARIABLE, ..preprocessing.clone() },
        ParserConfig { format: SourceFormat::FREE, ..preprocessing },
    ]
}

/// The first lines which differ.
fn difference(a: &str, b: &str) -> String {
    let pairs = a.lines().map(Some).chain([None]).zip(b.lines().map(Some).chain([None]));
    pairs.enumerate().find(|(_, (a, b))| a != b).map_or("the length".into(), |(i, (a, b))| format!("line {i}:\n  {a:?}\n  {b:?}"))
}

#[derive(Default, Debug)]
struct Counts {
    changes: usize,
    valid: usize,
    reused: usize,
    units: usize,
}

/// Changes a program many times, and compares both parses each time.
fn change(grammars: &Arc<Grammars>, config: ParserConfig, file: Option<&Path>, program: &str, changes: u64, start: u64) -> Counts {
    let parser = CobolParser::with_grammars(config, grammars.clone()).unwrap();
    let mut kept = KeptParse::default();
    let mut editor = Editor::new(program, start);
    parser.parse_again(file, &editor.text, &mut kept);
    let mut is_valid = true;
    let mut counts = Counts::default();
    for i in 0..changes {
        let before = editor.text.clone();
        let text = editor.edit(is_valid);
        let whole = parser.parse_text(file, text);
        let again = parser.parse_again(file, text, &mut kept);
        let (a, b) = (dump(&whole), dump(&again));
        if a != b {
            let folder = std::env::temp_dir();
            std::fs::write(folder.join("before.cbl"), &before).unwrap();
            std::fs::write(folder.join("after.cbl"), text).unwrap();
            panic!("change {i} from {start} of {file:?} ({}), {}", folder.display(), difference(&a, &b));
        }
        is_valid = whole.valid;
        let (reused, units) = kept.counts();
        counts.changes += 1;
        counts.valid += usize::from(is_valid);
        counts.reused += reused;
        counts.units += units;
    }
    counts
}

fn sum(mut counts: Counts, rest: impl IntoIterator<Item = Counts>) -> Counts {
    for c in rest {
        counts.changes += c.changes;
        counts.valid += c.valid;
        counts.reused += c.reused;
        counts.units += c.units;
    }
    counts
}

/// The parser recurses deeply.
fn with_large_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(64 << 20).spawn(f).unwrap().join().unwrap();
}

/// PROGID-COMMENT (HRCDRHCDIR94) makes the header behind the program name a comment, also of a program behind another one, whose own text
/// stays the same.
#[test]
fn a_directive_which_makes_a_header_a_comment_hrcdrhcdir94() {
    with_large_stack(|| {
        let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
        let dialect = cobaltite_parser::Dialect::from_name("MF");
        let parser = CobolParser::with_grammars(ParserConfig { keep_tokens: true, dialect, ..ParserConfig::default() }, grammars).unwrap();
        let program = |first: &str| format!("{first}\n       PROGRAM-ID. X.\n       END PROGRAM X.\n       PROGRAM-ID. A. PROCEDURE DIVISION.\n           DISPLAY 'RAN'.\n       END PROGRAM A.\n");
        let mut kept = KeptParse::default();
        for (first, is_header) in [("      * NONE", true), ("      $SET PROGID-COMMENT", false), ("      * NONE", true)] {
            let text = program(first);
            let again = parser.parse_again(None, &text, &mut kept);
            assert_eq!(difference(&dump(&again), &dump(&parser.parse_text(None, &text))), "the length", "{first}");
            assert_eq!(again.to_xml(false).contains("<procedureDivision>"), is_header, "{first}");
        }
    });
}

#[test]
fn changes_to_small_programs() {
    with_large_stack(|| {
        let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
        let (changes, start) = (number("COBALTITE_CHANGES", 150), number("COBALTITE_CHANGES_START", 1));
        let made_up = made_up::generate(150);
        let copybook = made_up.split_inclusive('\n').skip(20).take(30).collect::<String>();
        let mut cases = Vec::new();
        for (i, config) in configs().into_iter().enumerate() {
            let free = config.format == SourceFormat::FREE;
            let programs: [&str; 3] = if free { [FREE, FREE, FREE] } else { [PREPROCESSED, &made_up, &copybook] };
            for (j, (program, name)) in programs.iter().zip([None, Some("X.CBL"), Some("X.CPY")]).enumerate() {
                let start = start * 100 + (10 * i + j) as u64;
                cases.push((config.clone(), name, *program, start));
            }
        }
        let ran = parallel::each(&cases, || (), |_, (config, name, program, start)| change(&grammars, config.clone(), name.map(Path::new), program, changes, *start));
        let counts = sum(Counts::default(), ran);
        println!("{counts:?}");
        assert!(counts.valid * 4 > counts.changes, "{counts:?}");
        assert!(counts.reused * 2 > counts.units, "{counts:?}");
    });
}

#[test]
fn changes_to_the_test_suite() {
    with_large_stack(|| {
        let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
        let (changes, start) = (number("COBALTITE_CHANGES", 8), number("COBALTITE_CHANGES_START", 1));
        let mut files: Vec<PathBuf> = std::fs::read_dir(test_suite()).unwrap().map(|f| f.unwrap().path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("cbl")));
        files.sort();
        let step = if std::env::var("COBALTITE_CHANGES_ALL").is_ok() { 1 } else { 23 };
        let cases: Vec<(usize, ParserConfig)> = files.iter().enumerate().step_by(step).map(|(i, _)| (i, configs().swap_remove(i % 2))).collect();
        let ran = parallel::each(&cases, || (), |_, (i, config)| {
            let text = cobaltite_core::util::read_source_file(&files[*i]).unwrap();
            change(&grammars, config.clone(), Some(files[*i].as_path()), &text, changes, start * 1000 + *i as u64)
        });
        let counts = sum(Counts::default(), ran);
        println!("{counts:?}");
        assert!(counts.reused * 2 > counts.units, "{counts:?}");
    });
}
