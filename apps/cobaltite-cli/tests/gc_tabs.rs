//! A tab in a source of GnuCOBOL: spaces up to the next stop, in literals too. Rows SRL-010 to SRL-019,
//! SRL-021, SRL-022 and SRL-024 of `design/cases/source-characters.tsv`. What the programs show was measured with cobc 3.2 (`-std=default`, `ibm` and `mf` alike,
//! `-ftab-width` for `--tab-length`), but for `--tab-stops`, which cobc does not have.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

mod native;
mod only;

const HEAD: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n";

/// Literals with one tab and with two, behind a character of two bytes, and two on a line.
const SHORT: &str = "       01 A PIC X(12) VALUE \"A\tB\".\n       PROCEDURE DIVISION.\n           DISPLAY A \"|\".\n           DISPLAY 'q\tr' \"a\t\tb\" \"|\".\n           DISPLAY \"\u{e9}\tU|\".\n           STOP RUN.\n";

/// What [`SHORT`] shows where a tab stays.
const KEPT: &str = "A\tB         |\nq\tra\t\tb|\n\u{e9}\tU|\n";

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gc-tabs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn cobaltite(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(dir).stdin(Stdio::null()).output().unwrap()
}

fn ends_well(what: &str, o: &Output) -> String {
    assert!(o.status.success(), "{what}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// `t.cbl` in the folder shows this with `run`, compiled and in Java.
fn shows(dir: &Path, options: &[&str], expected: &str) {
    let of = |command: &[&str]| cobaltite(dir, &[command, options, &["t.cbl"]].concat());
    assert_eq!(ends_well("run", &of(&["run"])), expected, "run {options:?}");
    match native::options() {
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            ends_well("compile", &of(&[&["compile", "-o", "made"], &native[..]].concat()));
            let o = Command::new(dir.join("made")).current_dir(dir).stdin(Stdio::null()).output().unwrap();
            assert_eq!(ends_well("compiled", &o), expected, "compiled {options:?}");
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let java = dir.join("java");
    let _ = fs::remove_dir_all(&java);
    fs::create_dir_all(&java).unwrap();
    ends_well("java", &of(&["java", "-o", "java"]));
    let files: Vec<PathBuf> = fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).collect();
    let made = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(&files).current_dir(dir).output().unwrap();
    ends_well("javac", &made);
    let o = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", "java", "T"]).current_dir(dir).stdin(Stdio::null()).output().unwrap();
    assert_eq!(ends_well("java", &o), expected, "java {options:?}");
}

/// SRL-010, fixed format: VALUE, MOVE, DISPLAY, `'`, two literals on a line, a literal behind `&`, the argument of LENGTH, a comparison, a
/// tab between words and in a comment line, X"09", and a line whose text the tabs move behind column 72.
#[test]
fn literals_in_fixed_format() {
    let dir = folder("fixed");
    let program = "       01 A PIC X(12) VALUE \"A\tB\".
       01 N PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY A \"|\".
           MOVE \"X\tY\t\tZ\" TO A.
           DISPLAY A \"|\".
           DISPLAY 'q\tr' \"a\tb\" \"|\".
           MOVE FUNCTION LENGTH(\"X\tY\") TO N.
           DISPLAY N.
           MOVE X\"41\" & \"\tQ\" TO A.
           DISPLAY A \"|\".
           DISPLAY \"\u{e9}\tU|\".
           IF A = \"A  \tQ\" DISPLAY \"same\" ELSE DISPLAY \"other\".
\t   DISPLAY\t\"in\tarea\" \"|\".
      *\tcomment
           DISPLAY X\"41094F\" \"|\".
           DISPLAY \"to\tcolumn 72, behind which nothing counts\t|\"\t\"gone\"
           DISPLAY \"|\".
           STOP RUN.
";
    fs::write(dir.join("t.cbl"), [HEAD, program].concat()).unwrap();
    let expected = "A  B        |\nX      Y    |\nq   ra   b|\n0008\nA       Q   |\n\u{e9}  U|\nother\nin     area|\nA\tO|\n\
                    to  column 72, behind which nothing counts  |\n|\n";
    shows(&dir, &["--dialect", "GC"], expected);
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-011, free format: the stops are those of the columns of the line there too.
#[test]
fn literals_in_free_format() {
    let dir = folder("free");
    let program = "IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X(12) VALUE \"A\tB\".
01 N PIC 9(4).
PROCEDURE DIVISION.
    DISPLAY A \"|\".
    MOVE \"X\tY\t\tZ\" TO A.
    DISPLAY A \"|\".
    DISPLAY 'q\tr' \"a\tb\" \"|\".
    MOVE FUNCTION LENGTH(\"X\tY\") TO N.
    DISPLAY N.
    DISPLAY \"\u{e9}\tU|\".
\t   DISPLAY\t\"in\tarea\" \"|\".
    STOP RUN.
";
    fs::write(dir.join("t.cbl"), program).unwrap();
    shows(&dir, &["--dialect", "GC", "--format", "FREE"], "A B         |\nX     Y     |\nq  ra   b|\n0007\n\u{e9} U|\nin     area|\n");
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-012: `--tab-length` is `-ftab-width` of cobc. SRL-014: a tab goes to the stops of `--tab-stops`, 40, 50 and 60 columns from the
/// start of the line. The rule is the same; the values are counted from it, as cobc has no such option.
#[test]
fn literals_with_other_stops() {
    let dir = folder("stops");
    fs::write(dir.join("t.cbl"), [HEAD, SHORT].concat()).unwrap();
    let gc = ["--dialect", "GC"];
    let with = |more: &[&'static str], expected: &str| shows(&dir, &[&gc[..], more].concat(), expected);
    with(&[], "A  B        |\nq   ra           b|\n\u{e9}  U|\n");
    with(&["--tab-length", "4"], "A  B        |\nq   ra       b|\n\u{e9}  U|\n");
    with(&["--tab-length", "1"], "A B         |\nq ra  b|\n\u{e9} U|\n");
    let stops = format!("A{}B|\nq{}ra{}b|\n\u{e9}{}U|\n", " ".repeat(10), " ".repeat(19), " ".repeat(15), " ".repeat(18));
    with(&["--tab-stops", "40,50,60"], &stops);
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-013: a copybook, COPY REPLACING, whose pseudo-text is compared after the tabs of both are spaces, REPLACE, whose new text has the
/// spaces of the line where it is written, and both lines of a continued literal.
#[test]
fn literals_of_copybooks_replace_and_continued_lines() {
    let dir = folder("copy");
    let program = "       01 L PIC X(70).
       COPY \"T1.cpy\".
       COPY \"T1.cpy\" REPLACING K BY LONGK.
       COPY \"T1.cpy\" REPLACING ==\"A\tB\"== BY ==\"M\tN\"== K BY KM.
       REPLACE ==XX== BY ==\"P\tQ\"==.
       PROCEDURE DIVISION.
           DISPLAY K LONGK KM \"|\".
           DISPLAY XX \"|\".
           MOVE \"long literal continued to column 72, here a tab: \t   e
      -    \"gh\tij\" TO L.
           DISPLAY L \"|\".
           STOP RUN.
";
    fs::write(dir.join("t.cbl"), [HEAD, program].concat()).unwrap();
    fs::write(dir.join("T1.cpy"), "       01 K PIC X(12) VALUE \"A\tB\".\n").unwrap();
    let expected = format!("{0}{0}{0}|\nP   Q|\n{1:<70}|\n", "A  B        ", "long literal continued to column 72, here a tab:       gh  ij");
    shows(&dir, &["--dialect", "GC", "--preprocess", "-I", "."], &expected);
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-015: x"09" stays for the default dialect, IBM and ISO 1985, whose manuals do not tell of a tab in a source
/// (docs/evidence/README.md#tabs-in-a-source). SRL-022 and SRL-024 are defects, known and not corrected yet: RM/COBOL has spaces up to columns
/// 8, 12 and on to 72 (User's Guide 12, p. 150), and ACUCOBOL-GT up to the next stop of 8 columns (Reference Manual 8.1.3, pp. 2-10 and 2-11).
/// Who corrects one moves it out of this test. NetCOBOL and Hitachi, which are not executed: SRL-020 and SRL-023 (cobaltite-backend).
#[test]
fn other_dialects_keep_the_tab() {
    let dir = folder("others");
    fs::write(dir.join("t.cbl"), [HEAD, SHORT].concat()).unwrap();
    shows(&dir, &["--dialect", "IBM"], KEPT);
    let settled = [&[][..], &["--dialect", "ISO", "--rules", "ISO1985"]];
    let defects = [&["--dialect", "RM"][..], &["--dialect", "ACU", "--rules", "MF"]];
    for dialect in settled.into_iter().chain(defects) {
        assert_eq!(ends_well("run", &cobaltite(&dir, &[&["run"], dialect, &["t.cbl"]].concat())), KEPT, "{dialect:?}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-016: the program of docs/using/other-results.md, the same in the three languages.
#[test]
fn the_guide_on_a_tab_in_a_literal() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let blocks = pages.map(|p| {
        let all: Vec<String> = p.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        let at = only::only(all.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. TABBED.")), "PROGRAM-ID. TABBED.").0;
        [all[at].clone(), all[at + 1].clone()]
    });
    assert!(blocks[0] == blocks[1] && blocks[0] == blocks[2]);
    let [program, shown] = &blocks[0];
    assert!(program.contains("\"A\tB\""));
    let dir = folder("guide");
    fs::write(dir.join("t.cbl"), program.replace("TABBED", "T")).unwrap();
    shows(&dir, &["--dialect", "GC"], shown);
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-017: behind a tab in a literal `check`, `lint` and the graph name the place in the file: NOPE is the 26th character of its line, and
/// the literal the 20th to the 24th.
#[test]
fn places_behind_a_tab_are_those_of_the_file() {
    let dir = folder("places");
    let line = "           DISPLAY \"a\tb\" NOPE.\n";
    assert_eq!(line.find("NOPE"), Some(25));
    fs::write(dir.join("t.cbl"), format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n{line}           STOP RUN.\n")).unwrap();
    for command in ["check", "lint"] {
        let o = cobaltite(&dir, &[command, "--json", "--dialect", "GC", "t.cbl"]);
        let all: Value = serde_json::from_slice(&o.stdout).unwrap();
        let found: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"] == "NOPE is not defined").map(|d| &d["position"]).collect();
        let [place] = found[..] else { panic!("{command}: {all}") };
        assert_eq!((&place["line"], &place["column"], &place["end_column"]), (&4.into(), &26.into(), &29.into()), "{command}");
    }
    fs::write(dir.join("t.cbl"), [HEAD, SHORT].concat()).unwrap();
    fs::write(dir.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"gc\"\n").unwrap();
    ends_well("analyze", &cobaltite(&dir, &["analyze", "--project", ".", "--compress", "none", "-o", "graph"]));
    let manifest: Value = serde_json::from_str(&fs::read_to_string(dir.join("graph/manifest.json")).unwrap()).unwrap();
    let warnings = &manifest["units"]["t.cbl"]["warnings"];
    assert!(warnings.as_array().is_none_or(|w| w.is_empty()), "{warnings}");
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-018: the formatter writes the spaces, so a literal which it moves keeps its value; the program shows the same with every
/// `--tab-length` afterwards.
#[test]
fn the_formatter_writes_the_spaces() {
    let dir = folder("format");
    let program = "       01 A PIC X(12) VALUE \"A\tB\".\n       PROCEDURE DIVISION.\n      *\tcomment\n             DISPLAY    \"p\tq|\".\n           DISPLAY A \"|\".\n           STOP RUN.\n";
    fs::write(dir.join("t.cbl"), [HEAD, program].concat()).unwrap();
    let expected = "p      q|\nA  B        |\n";
    let run = |more: &[&str]| ends_well("run", &cobaltite(&dir, &[&["run", "--dialect", "GC"], more, &["t.cbl"]].concat()));
    assert_eq!(run(&[]), expected);
    let told = "a tab in a literal becomes the spaces which the compiler reads for it, on line 5, 8; write X\"09\" where a tab is meant\n";
    let o = cobaltite(&dir, &["format", "--check", "--dialect", "GC", "t.cbl"]);
    assert!(o.status.code() == Some(1) && String::from_utf8_lossy(&o.stderr).contains(told), "{}", String::from_utf8_lossy(&o.stderr));
    let o = cobaltite(&dir, &["format", "--dialect", "GC", "t.cbl"]);
    ends_well("format", &o);
    assert!(String::from_utf8_lossy(&o.stderr).contains(told), "{}", String::from_utf8_lossy(&o.stderr));
    // Told in the guide, in each language.
    for page in [include_str!("../../../docs/using/formatter.md"), include_str!("../../../docs/zh/using/formatter.md"), include_str!("../../../docs/ja/using/formatter.md")] {
        assert!(page.contains("a tab in a literal becomes the spaces which the compiler reads for it"), "{}", &page[..60]);
    }
    let formatted = fs::read_to_string(dir.join("t.cbl")).unwrap();
    assert!(formatted.contains("           DISPLAY \"p      q|\"") && formatted.contains("VALUE \"A  B\""), "{formatted}");
    assert_eq!(run(&[]), expected);
    assert_eq!(run(&["--tab-length", "4"]), expected);
    fs::remove_dir_all(&dir).unwrap();
}

/// SRL-019: in a source of Pro*COBOL the tab of a COBOL literal is spaces at each level of USQ052, and one in a literal of EXEC SQL is still
/// asked for (USQ052, `input.rs::pro_cobol_tab_in_a_literal_usq052_hrcdrhcdirce`). SRL-021: one between words of the block is not, also
/// with `--tab-length 4`, where its stop is another one than that of 8 columns.
#[test]
fn literals_beside_exec_sql() {
    let dir = folder("sql");
    let program = |sql: &str| {
        format!("{HEAD}           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 A PIC X(12) VALUE \"A\tB\".\n       PROCEDURE DIVISION.\n           DISPLAY A \"|\".\n           EXEC SQL DELETE FROM T WHERE N = '{sql}' END-EXEC.\n           STOP RUN.\n")
    };
    fs::write(dir.join("in.toml"), "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE N = 'C D'\"\nsqlcode = 0\n").unwrap();
    let run = |more: &[&str]| cobaltite(&dir, &[&["run", "--dialect", "GC", "--preprocess", "--sql", "oracle", "--input", "in.toml"], more, &["t.cbl"]].concat());
    fs::write(dir.join("t.cbl"), program("C D")).unwrap();
    for level in ["refuse", "measured", "unguaranteed"] {
        assert_eq!(ends_well(level, &run(&["--unspecified", &format!("USQ052={level}")])), "A  B        |\n", "{level}");
    }
    let between = program("C D").replace("DELETE FROM T WHERE", "DELETE FROM T\tWHERE");
    let line = between.lines().find(|l| l.contains('\t') && l.contains("EXEC")).unwrap();
    // Column 34: the next stop is 36 with 4, and 40 with 8.
    assert_eq!(line.find('\t'), Some(33));
    fs::write(dir.join("t.cbl"), between).unwrap();
    let o = run(&["--tab-length", "4"]);
    assert!(ends_well("between words", &o) == "A  B        |\n" && !String::from_utf8_lossy(&o.stderr).contains("USQ052"), "{}", String::from_utf8_lossy(&o.stderr));
    fs::write(dir.join("t.cbl"), program("C\tD")).unwrap();
    let o = run(&[]);
    assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("(USQ052 "), "{}", String::from_utf8_lossy(&o.stderr));
    fs::remove_dir_all(&dir).unwrap();
}
