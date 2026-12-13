//! Measures the parser, and tells whether a change to it changes any result.
//!
//! - `parse_speed generate LINES` writes a made up program of about that many
//!   lines to stdout;
//! - `parse_speed time [FILE]..` parses these files, or else made up programs
//!   of several sizes, and prints how long it took;
//! - `parse_speed digest PATH..` prints a digest of everything which comes out
//!   of parsing each file, and each file in each folder. Do this with the parser
//!   from before and from after the change, and compare what they print;
//! - `parse_speed dump FILE` prints what `digest` takes the digest of.

use std::collections::hash_map::DefaultHasher;
use std::fmt::Write;
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use cobaltite_cobol::SourceFormat;
use cobaltite_core::data::{Replaced, TokenRef};
use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_grammars::dialects::DIALECTS;
use cobaltite_parser::{CobolParser, ParseResults, ParserConfig};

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
        ["time", files @ ..] => {
            let grammars = grammars();
            for file in files {
                time(&grammars, file, &cobaltite_core::util::read_source_file(Path::new(file)).unwrap());
            }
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
        _ => eprintln!("usage: parse_speed generate LINES | time [FILE].. | digest PATH.. | dump FILE"),
    }
}

fn grammars() -> Rc<Grammars> {
    Rc::new(cobaltite_grammars::build_grammars().0)
}

fn parse(grammars: &Rc<Grammars>, config: ParserConfig, file: Option<&Path>, text: &str) -> ParseResults {
    CobolParser::with_grammars(config, grammars.clone()).unwrap().parse_text(file, text)
}

fn time(grammars: &Rc<Grammars>, name: &str, text: &str) {
    let mut best = f64::MAX;
    let mut reading = f64::MAX;
    let mut valid = false;
    for _ in 0..5 {
        let parser = CobolParser::with_grammars(ParserConfig::default(), grammars.clone()).unwrap();
        let start = Instant::now();
        let project: Rc<dyn cobaltite_cobol::CobolProject> = Rc::new(cobaltite_cobol::StandardCobolProject::new());
        let mut tokens = cobaltite_parser::tokens::cobol_tokens(None, text, &project, parser.grammars());
        while tokens.next().is_some() {}
        reading = reading.min(start.elapsed().as_secs_f64());
        let start = Instant::now();
        valid = parse(grammars, ParserConfig::default(), None, text).valid;
        best = best.min(start.elapsed().as_secs_f64());
    }
    let lines = text.lines().count();
    let per_line = best * 1e6 / lines as f64;
    println!("{name}: {best:.3} s ({reading:.3} s for the tokens) for {lines} lines, {per_line:.0} us a line{}", if valid { "" } else { " (invalid)" });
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

fn dump(r: &ParseResults) -> String {
    let mut s = String::new();
    writeln!(s, "valid {} at {} in {:?}", r.valid, r.final_position, r.final_rule_stack).unwrap();
    writeln!(s, "{:?} {} {}", r.line_counts, r.preprocessed_directives, r.sql_includes).unwrap();
    writeln!(s, "problems {:?}", r.preprocessing_problems).unwrap();
    for (kind, messages) in [("error", &r.errors), ("warning", &r.warnings)] {
        for m in messages {
            writeln!(s, "{kind} {:?}: {}", m.token, m.text).unwrap();
        }
    }
    for u in &r.dialect_uses {
        writeln!(s, "use {} of {} {:?} {:?} {:?}", u.mark, u.mark.rule, u.first, u.last, u.within).unwrap();
    }
    if let Some(tree) = &r.tree {
        dump_tree(&mut s, tree, 0);
    }
    for t in r.tokens.iter().flatten() {
        dump_token(&mut s, t);
    }
    for (at, tree) in &r.token_trees {
        writeln!(s, "tree at {at}").unwrap();
        dump_tree(&mut s, tree, 0);
    }
    s
}

fn dump_tree(s: &mut String, tree: &Rc<Tree>, depth: usize) {
    write!(s, "{depth} ").unwrap();
    match tree.token() {
        Some(t) => dump_token(s, t),
        None => writeln!(s, "{tree}").unwrap(),
    }
    for child in tree.children() {
        dump_tree(s, &child, depth + 1);
    }
}

fn dump_token(s: &mut String, t: &TokenRef) {
    write!(s, "{t} skipped {}", t.is_skipped()).unwrap();
    for r in t.ranges() {
        write!(s, " {}({})-{}({})", r.start, r.start.column(), r.end, r.end.column()).unwrap();
        write!(s, "@{}-{}", r.start.position_in_file, r.end.position_in_file).unwrap();
    }
    let mut replaced: Option<&Rc<Replaced>> = t.replaced();
    while let Some(r) = replaced {
        write!(s, " for {}-{}", r.start, r.end).unwrap();
        replaced = r.context.as_ref();
    }
    s.push('\n');
}

// ---------------------------------------------------------------------------
// Made up programs
// ---------------------------------------------------------------------------

/// A program which looks like those of a bank or an insurer: many records,
/// and many paragraphs with nested statements, some with SQL or CICS.
fn generate(lines: usize) -> String {
    let mut s = String::from(HEAD);
    let mut count = HEAD.lines().count();
    let add = |s: &mut String, part: &str, n: usize| {
        s.push_str(&part.replace("NNNN", &format!("{n:04}")));
        part.lines().count()
    };
    let mut n = 0;
    while count < lines / 4 {
        count += add(&mut s, RECORD, n);
        n += 1;
    }
    count += add(&mut s, MIDDLE, 0);
    let records = n;
    let mut n = 0;
    while count < lines {
        let part = PARAGRAPHS[n % PARAGRAPHS.len()].replace("RRRR", &format!("{:04}", n % records.max(1)));
        count += add(&mut s, &part, n);
        n += 1;
    }
    s.push_str("       END PROGRAM MADEUP.\n");
    s
}

const HEAD: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MADEUP.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT IN-FILE ASSIGN TO INFILE
               ORGANIZATION IS SEQUENTIAL
               FILE STATUS IS WS-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD  IN-FILE
           LABEL RECORDS ARE STANDARD.
       01  IN-RECORD                    PIC X(200).
       WORKING-STORAGE SECTION.
       01  WS-STATUS                    PIC XX.
       01  WS-INDEX                     PIC S9(4) COMP.
       01  WS-TOTAL                     PIC S9(9)V99 COMP-3 VALUE ZERO.
       01  WS-TEXT                      PIC X(80) VALUE SPACES.
           EXEC SQL INCLUDE SQLCA END-EXEC.
";

const RECORD: &str = "
      * The record of customer NNNN.
       01  CUSTOMER-NNNN.
           05  CUST-ID-NNNN             PIC 9(8).
           05  CUST-NAME-NNNN           PIC X(30) VALUE SPACES.
           05  CUST-BALANCE-NNNN        PIC S9(7)V99 COMP-3.
           05  CUST-STATE-NNNN          PIC X.
               88  CUST-ACTIVE-NNNN     VALUE 'A' 'B'.
               88  CUST-CLOSED-NNNN     VALUE 'C' THRU 'F'.
           05  CUST-LINE-NNNN OCCURS 10 TIMES INDEXED BY IX-NNNN.
               10  LINE-AMOUNT-NNNN     PIC S9(5)V99 COMP-3.
               10  LINE-COUNT-NNNN      PIC S9(4) COMP.
           05  CUST-DATE-NNNN           PIC 9(8).
           05  CUST-DATE-R-NNNN REDEFINES CUST-DATE-NNNN.
               10  CUST-YEAR-NNNN       PIC 9(4).
               10  FILLER               PIC 9(4).
";

const MIDDLE: &str = "
       LINKAGE SECTION.
       01  LK-AREA                      PIC X(100).
       PROCEDURE DIVISION USING LK-AREA.
       MAIN-PARAGRAPH.
           OPEN INPUT IN-FILE
           PERFORM UNTIL WS-STATUS NOT = '00'
               READ IN-FILE
                   AT END MOVE '10' TO WS-STATUS
                   NOT AT END ADD 1 TO WS-TOTAL
               END-READ
           END-PERFORM
           CLOSE IN-FILE
           GOBACK.
";

const PARAGRAPHS: [&str; 5] = [
    "
       CHECK-CUSTOMER-NNNN.
           IF CUST-ACTIVE-RRRR AND CUST-BALANCE-RRRR > 0
               MOVE CUST-NAME-RRRR TO WS-TEXT
               IF CUST-YEAR-RRRR = 1999 OR 2000
                   ADD CUST-BALANCE-RRRR TO WS-TOTAL
                   IF WS-TOTAL > 1000
                       DISPLAY 'TOO MUCH ' CUST-ID-RRRR ' ' WS-TOTAL
                   ELSE
                       MOVE ZERO TO WS-TOTAL
                   END-IF
               ELSE
                   PERFORM CHECK-CUSTOMER-NNNN-EXIT
               END-IF
           ELSE
               MOVE SPACES TO WS-TEXT
               SET CUST-CLOSED-RRRR TO TRUE
           END-IF.
       CHECK-CUSTOMER-NNNN-EXIT.
           EXIT.
",
    "
      * Adds the lines up.
       ADD-LINES-NNNN.
           MOVE ZERO TO CUST-BALANCE-RRRR.
           PERFORM VARYING WS-INDEX FROM 1 BY 1
                   UNTIL WS-INDEX > 10
               COMPUTE CUST-BALANCE-RRRR ROUNDED =
                   CUST-BALANCE-RRRR
                   + LINE-AMOUNT-RRRR (WS-INDEX)
                   * LINE-COUNT-RRRR (WS-INDEX) / 100
                   ON SIZE ERROR
                       DISPLAY 'TOO LARGE'
               END-COMPUTE
           END-PERFORM.
           MULTIPLY 2 BY WS-TOTAL.
           SUBTRACT 1 FROM WS-TOTAL GIVING WS-INDEX.
           CALL 'SUBPROG' USING CUSTOMER-RRRR
               BY CONTENT WS-INDEX.
",
    "
       READ-CUSTOMER-NNNN SECTION.
       READ-CUSTOMER-NNNN-START.
           EXEC SQL
               SELECT NAME, BALANCE
                 INTO :CUST-NAME-RRRR, :CUST-BALANCE-RRRR
                 FROM CUSTOMER
                WHERE ID = :CUST-ID-RRRR
           END-EXEC.
           EVALUATE SQLCODE
               WHEN 0
                   CONTINUE
               WHEN 100
                   MOVE 'NOT FOUND' TO WS-TEXT
               WHEN OTHER
                   STRING 'SQL ERROR ' DELIMITED BY SIZE
                          CUST-ID-RRRR DELIMITED BY SIZE
                       INTO WS-TEXT
                   END-STRING
                   PERFORM CHECK-CUSTOMER-0000
           END-EVALUATE.
",
    "
       FIND-LINE-NNNN.
           SET IX-RRRR TO 1
           SEARCH CUST-LINE-RRRR
               AT END MOVE 'NOTHING' TO WS-TEXT
               WHEN LINE-AMOUNT-RRRR (IX-RRRR) = ZERO
                   MOVE LINE-COUNT-RRRR (IX-RRRR) TO WS-INDEX
           END-SEARCH
           INSPECT WS-TEXT REPLACING ALL 'A' BY 'B'
           MOVE CUST-NAME-RRRR (1:WS-INDEX) TO WS-TEXT (2:5)
           GO TO FIND-LINE-NNNN-EXIT.
       FIND-LINE-NNNN-EXIT.
           EXIT.
",
    "
       SHOW-CUSTOMER-NNNN.
           MOVE CUST-ID-RRRR TO WS-TEXT.
           MOVE FUNCTION UPPER-CASE (CUST-NAME-RRRR) TO WS-TEXT.
           EVALUATE TRUE
               WHEN CUST-ACTIVE-RRRR
                   DISPLAY 'ACTIVE ' WS-TEXT
               WHEN CUST-CLOSED-RRRR AND WS-TOTAL = 0
                   DISPLAY 'CLOSED ' WS-TEXT
               WHEN OTHER
                   IF WS-TOTAL IS NUMERIC AND (WS-INDEX = 1 OR 2)
                       DISPLAY 'WHAT IS IT ' WS-TEXT
                   END-IF
           END-EVALUATE.
           EXEC CICS SEND TEXT FROM(WS-TEXT) LENGTH(80) END-EXEC.
",
];
