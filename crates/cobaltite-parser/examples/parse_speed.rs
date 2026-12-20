//! Measures the parser, and tells whether a change to it changes any result.
//!
//! - `parse_speed generate LINES` writes a made up program of about that many
//!   lines to stdout;
//! - `parse_speed generate-sql LINES` does so for a program full of SQL;
//! - `parse_speed write-sql DIR` writes the made up programs with SQL which
//!   `time sql` parses to files in that folder, for `digest`;
//! - `parse_speed time sql` parses made up programs with SQL: more statements,
//!   more conditions in one `WHERE`, and subqueries nested deeper;
//! - `parse_speed generate-unterminated PARAGRAPHS` writes such a program, see below;
//! - `parse_speed time unterminated` parses made up programs whose `EXEC SQL`
//!   statements have no `END-EXEC`;
//! - `parse_speed generate-copies COPIES` writes a program which copies a 150-line
//!   copybook that many times (150 `05` fields, about 19 words each), for measuring
//!   memory; its copybook is the text of `copies_copybook` in `tests/common/made_up.rs`;
//! - `parse_speed time copies` does so for the program of 200 copies, with the
//!   copybook in a temporary folder;
//! - `parse_speed time [FILE]..` parses these files, or else made up programs
//!   of several sizes, and prints how long it took, also after a small change;
//! - `parse_speed digest PATH..` prints a digest of everything which comes out
//!   of parsing each file, and each file in each folder. Do this with the parser
//!   from before and from after the change, and compare what they print;
//! - `parse_speed write-corpus DIR PROGRAMS LINES` writes a made up repository of that many
//!   Pro*COBOL programs for Micro Focus of about that many lines each, with shared copybooks, to
//!   measure a scan of a whole repository (`tests/common/corpus.rs`);
//! - `parse_speed write-cics DIR PROGRAMS` writes that many EXEC CICS programs of several kinds,
//!   and the program they link to (`tests/common/cics_corpus.rs`);
//! - `parse_speed dump FILE` prints what `digest` takes the digest of.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use cobaltite_cobol::SourceFormat;
use cobaltite_core::grammar::Grammars;
use cobaltite_grammars::dialects::DIALECTS;
use cobaltite_parser::{CobolParser, KeptParse, ParseResults, ParserConfig};

#[path = "../tests/common/cics_corpus.rs"]
mod cics_corpus;
#[path = "../tests/common/corpus.rs"]
mod corpus;
#[path = "../tests/common/dump.rs"]
mod dump;
#[path = "../tests/common/made_up.rs"]
mod made_up;
#[path = "../tests/common/made_up_sql.rs"]
mod made_up_sql;

use dump::dump;
use made_up::{copies_copybook, generate, generate_copies};
use made_up_sql::{generate_long_where, generate_nested, generate_sql, generate_sql_paragraph, generate_unterminated};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["generate", lines] => print!("{}", generate(lines.parse().expect("a number of lines"))),
        ["time"] => {
            let grammars = grammars();
            for lines in [1_000, 2_000, 4_000, 8_000, 15_000, 30_000] {
                time(&grammars, &format!("{lines} lines"), &generate(lines));
            }
        }
        ["generate-sql", lines] => print!("{}", generate_sql(lines.parse().expect("a number of lines"))),
        ["generate-unterminated", paragraphs] => print!("{}", generate_unterminated(paragraphs.parse().expect("a number of paragraphs"))),
        ["generate-copies", copies] => print!("{}", generate_copies(copies.parse().expect("a number of copies"))),
        ["time", "copies"] => time_copies(&grammars()),
        ["time", "sql"] => {
            let grammars = grammars();
            for n in 0..4 {
                time(&grammars, &format!("paragraph {n} of SQL"), &generate_sql_paragraph(n));
            }
            for lines in [250, 500, 1_000, 2_000] {
                time(&grammars, &format!("{lines} lines of SQL"), &generate_sql(lines));
            }
            for conditions in [10, 20, 40, 80, 160] {
                time(&grammars, &format!("{conditions} conditions in a WHERE"), &generate_long_where(conditions));
            }
            for depth in [1, 2, 3, 4, 5, 6] {
                time(&grammars, &format!("{depth} nested subqueries"), &generate_nested(depth));
            }
        }
        ["time", "unterminated"] => {
            let grammars = grammars();
            for paragraphs in [250, 500, 1_000, 2_000] {
                time(&grammars, &format!("{paragraphs} statements without END-EXEC"), &generate_unterminated(paragraphs));
            }
        }
        ["time", files @ ..] => {
            let grammars = grammars();
            for file in files {
                time(&grammars, file, &cobaltite_core::util::read_source_file(Path::new(file)).unwrap());
            }
        }
        ["write-sql", dir] => write_sql(Path::new(dir)),
        ["write-corpus", dir, programs, lines] => {
            let written = corpus::write_corpus(Path::new(dir), programs.parse().expect("a number of programs"), lines.parse().expect("a number of lines"));
            println!("{written} lines");
        }
        ["write-cics", dir, programs] => {
            let written = cics_corpus::write_cics(Path::new(dir), programs.parse().expect("a number of programs"));
            println!("{written} lines");
        }
        ["digest", paths @ ..] => digest(paths),
        ["dump", file] => {
            let grammars = grammars();
            let text = cobaltite_core::util::read_source_file(Path::new(file)).unwrap();
            for (name, config) in configs() {
                println!("==== {name}");
                print!("{}", dump(&parse(&grammars, config, Some(Path::new(file)), &text)));
            }
        }
        _ => eprintln!("usage: parse_speed generate LINES | generate-sql LINES | generate-copies COPIES | generate-unterminated PARAGRAPHS | write-sql DIR | write-corpus DIR PROGRAMS LINES | write-cics DIR PROGRAMS | time sql | time unterminated | time copies | time [FILE].. | digest PATH.. | dump FILE"),
    }
}

/// Parses the program of 200 copies of the copybook, from a temporary folder which `COPY CUSTREC.`
/// finds: the program of `generate-copies 200`, after feedback C6.
fn time_copies(grammars: &Arc<Grammars>) {
    let dir = std::env::temp_dir().join(format!("cobaltite-parse-speed-copies-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("CUSTREC.CPY"), copies_copybook()).unwrap();
    let text = generate_copies(200);
    let config = || ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], ..Default::default() };
    let grammars_2 = grammars.clone();
    let best = time_it(|| parse(&grammars_2, config(), Some(&dir.join("MEM.CBL")), &text).valid);
    println!("200 copies: {:.3} s for {} lines{}", best.0, text.lines().count(), if best.1 { "" } else { " (invalid)" });
    let _ = std::fs::remove_dir_all(&dir);
}

/// The shortest of five runs, and whether all were valid.
fn time_it(mut run: impl FnMut() -> bool) -> (f64, bool) {
    let mut best = f64::MAX;
    let mut valid = true;
    for _ in 0..5 {
        let start = Instant::now();
        valid &= run();
        best = best.min(start.elapsed().as_secs_f64());
    }
    (best, valid)
}

fn grammars() -> Arc<Grammars> {
    Arc::new(cobaltite_grammars::build_grammars().0)
}

fn parse(grammars: &Arc<Grammars>, config: ParserConfig, file: Option<&Path>, text: &str) -> ParseResults {
    CobolParser::with_grammars(config, grammars.clone()).unwrap().parse_text(file, text)
}

fn time(grammars: &Arc<Grammars>, name: &str, text: &str) {
    let mut best = f64::MAX;
    let mut reading = f64::MAX;
    let mut valid = false;
    for _ in 0..5 {
        let parser = CobolParser::with_grammars(ParserConfig::default(), grammars.clone()).unwrap();
        let start = Instant::now();
        let project: Rc<dyn cobaltite_cobol::CobolProject> = Rc::new(cobaltite_cobol::StandardCobolProject::new());
        let mut tokens = cobaltite_parser::tokens::cobol_tokens(None, text, &project, parser.grammars(), None, false);
        while tokens.next().is_some() {}
        reading = reading.min(start.elapsed().as_secs_f64());
        let start = Instant::now();
        valid = parse(grammars, ParserConfig::default(), None, text).valid;
        best = best.min(start.elapsed().as_secs_f64());
    }
    let parser = CobolParser::with_grammars(ParserConfig::default(), grammars.clone()).unwrap();
    let mut kept = KeptParse::default();
    let start = Instant::now();
    parser.parse_again(None, text, &mut kept);
    let first = start.elapsed().as_secs_f64();
    let mut again = f64::MAX;
    for n in 0..5 {
        let text = with_line(text, n);
        let start = Instant::now();
        let results = parser.parse_again(None, &text, &mut kept);
        again = again.min(start.elapsed().as_secs_f64());
        valid &= results.valid;
    }
    let (reused, units) = kept.counts();
    let lines = text.lines().count();
    let per_line = best * 1e6 / lines as f64;
    println!("{name}: {best:.3} s ({reading:.3} s for the tokens) for {lines} lines, {per_line:.0} us a line{}", if valid { "" } else { " (invalid)" });
    println!("  {first:.3} s when keeping what is found, {again:.3} s after a change ({reused} of {units} units used again)");
}

/// Adds a statement, after a line with a period in the last third.
fn with_line(text: &str, n: usize) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let from = (lines.len() * 2 / 3 + n).min(lines.len());
    if let Some(i) = lines[from..].iter().position(|l| l.ends_with('.')) {
        lines.insert(from + i + 1, "           CONTINUE.");
    }
    lines.join("\n")
}

// ---------------------------------------------------------------------------
// Comparing
// ---------------------------------------------------------------------------

fn configs() -> Vec<(&'static str, ParserConfig)> {
    let all = || ParserConfig { keep_tokens: true, ..ParserConfig::default() };
    vec![
        ("fixed", all()),
        ("preprocessed", ParserConfig { preprocessing: true, strict: DIALECTS.first().copied(), ..all() }),
        ("free", ParserConfig { format: SourceFormat::FREE, strict: DIALECTS.last().copied(), ..all() }),
    ]
}

fn digest(paths: &[&str]) {
    let grammars = grammars();
    let mut files = Vec::new();
    for path in paths {
        find_files(Path::new(path), &mut files);
    }
    files.sort();
    for file in files {
        let Ok(text) = cobaltite_core::util::read_source_file(&file) else { continue };
        for (name, config) in configs() {
            // As it is, and with a part of it gone, for what comes out of
            // text with errors.
            for (what, text) in [("whole", text.clone()), ("damaged", damage(&text))] {
                let parse = AssertUnwindSafe(|| parse(&grammars, config.clone(), Some(&file), &text));
                let Ok(results) = catch_unwind(parse) else {
                    println!("{:16} panic {name} {what} {}", "-", file.display());
                    continue;
                };
                let mut hasher = DefaultHasher::new();
                dump(&results).hash(&mut hasher);
                let valid = if results.valid { "valid" } else { "invalid" };
                println!("{:016x} {valid} {name} {what} {}", hasher.finish(), file.display());
            }
        }
    }
}

fn find_files(path: &Path, files: &mut Vec<PathBuf>) {
    if !path.is_dir() {
        files.push(path.to_path_buf());
        return;
    }
    for entry in std::fs::read_dir(path).unwrap().flatten() {
        let path = entry.path();
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if path.is_dir() || ["cbl", "cob", "cpy", "copy", "pco"].contains(&extension.as_str()) {
            find_files(&path, files);
        }
    }
}

/// The text without every 37th word.
fn damage(text: &str) -> String {
    let mut words = 0;
    text.split_inclusive(' ')
        .filter(|w| {
            words += usize::from(!w.trim().is_empty());
            w.trim().is_empty() || w.contains('\n') || words % 37 != 0
        })
        .collect()
}

/// The programs of `time sql`, each to a file of its own.
fn write_sql(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let write = |name: String, text: String| std::fs::write(dir.join(name), text).unwrap();
    for n in 0..4 {
        write(format!("paragraph{n}.cbl"), generate_sql_paragraph(n));
    }
    for lines in [250, 500, 1_000, 2_000] {
        write(format!("lines{lines}.cbl"), generate_sql(lines));
    }
    for conditions in [10, 20, 40, 80, 160] {
        write(format!("conditions{conditions}.cbl"), generate_long_where(conditions));
    }
    for depth in [1, 2, 3, 4, 5, 6] {
        write(format!("nested{depth}.cbl"), generate_nested(depth));
    }
}
