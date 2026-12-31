//! When STRING, UNSTRING and INSPECT TALLYING evaluate the subscripts, the reference modification, the lengths and the functions of their operands,
//! where the statement itself changes what they depend on: rule `run.string-subscripts`. Cases: design/cases/string-subscripts.tsv. And INSPECT
//! with TRAILING and of a function: design/cases/inspect.tsv.
//!
//! Once, before anything is changed: IBM (Language Reference of 6.4, SC27-8713-03, p. 487 for STRING, pp. 498 and 499 for
//! UNSTRING), ISO 1985 (XVII-68, change 33; XVII-69, change 34) and Micro Focus (HRLHLHPDFC0B, rule 22 with the mark ANS85;
//! OLDSTRSUB of Object COBOL 4.1, whose default is NOOLDSTRSUB). GnuCOBOL evaluates each when its turn comes: measured with cobc
//! 3.2, `-std=default`, `ibm` and `mf`, by running the same program.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;

const PROGRAM: &str = include_str!("compile/string-subscripts.cbl");

const LINKAGE: &str = include_str!("compile/string-subscripts-linkage.cbl");

const ONCE: &str = "001 33b-----\n\
002 33xcx---\n\
003 xcx4----\n\
004 -3------ 01030904\n\
005 33b-----\n\
006 33ab----\n\
007 3 0100\n\
008 3 0,00 xy\n\
009 3 00010000 xy\n\
010 3 0;00 00020000 xy\n\
011 3 00030900\n\
012 3 00020900\n\
013 3 0400\n\
014 3 4000\n\
";

/// What the program shows which cobc 3.2 makes.
const IN_TURN: &str = "001 33c-----\n\
002 33x-----\n\
003 xcx4----\n\
004 -3------ 01030904\n\
005 33c-----\n\
006 33abc---\n\
007 3 0010\n\
008 3 0,00 xy\n\
009 3 00010000 xy\n\
010 3 00;0 00000200 xy\n\
011 3 00030900\n\
012 3 00011000\n\
013 3 0040\n\
014 3 4000\n\
";

/// The program with these cases only.
fn only(cases: &[&str]) -> String {
    let (head, rest) = PROGRAM.split_once("       MAIN-PARAGRAPH.\n").unwrap();
    let (body, end) = rest.split_at(rest.find("           STOP RUN.").unwrap());
    let mut out = format!("{head}       MAIN-PARAGRAPH.\n");
    let mut found = 0;
    // A case ends with its DISPLAY.
    let mut case = String::new();
    for line in body.lines() {
        case += line;
        case.push('\n');
        if let Some(id) = line.trim_start().strip_prefix("DISPLAY \"") {
            if cases.contains(&&id[..3]) {
                out += &case;
                found += 1;
            }
            case.clear();
        }
    }
    assert_eq!(found, cases.len(), "{cases:?}");
    out + end
}

/// The lines of these cases.
fn lines(all: &str, cases: &[&str]) -> String {
    all.lines().filter(|l| cases.contains(&&l[..3])).map(|l| format!("{l}\n")).collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("string-subscripts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    fn cobaltite(&self, command: &str, dialect: &str, source: &str, more: &[String]) -> Output {
        fs::write(self.0.join("m.cbl"), source).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--dialect", dialect, "m.cbl"]).args(more).current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    /// Compiled, if programs can be compiled here.
    fn compiled(&self, dialect: &str, source: &str) -> Option<Output> {
        let options = match native::options() {
            Ok(options) => options,
            Err(why) => {
                eprintln!("Skipped: compiled programs: {why}.");
                return None;
            }
        };
        let made = self.cobaltite("compile", dialect, source, &[options, &["-o".to_string(), "program".to_string()]].concat());
        Some(match made.status.success() {
            true => Command::new(self.0.join("program")).current_dir(&self.0).stdin(Stdio::null()).output().unwrap(),
            false => made,
        })
    }

    fn java(&self, dialect: &str, source: &str) -> Output {
        let folder = self.0.join("java");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let made = self.cobaltite("java", dialect, source, &["-o".to_string(), "java".to_string()]);
        if !made.status.success() {
            return made;
        }
        let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-proc:none", "-encoding", "UTF-8", "-d"]).arg(&folder).args(&sources).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        Command::new("java").args(["-XX:-UsePerfData", "-cp"]).arg(Path::new(&folder)).arg("M").current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    /// `run`, compiled and Java show this.
    #[track_caller]
    fn all_show(&self, dialect: &str, source: &str, expected: &str) {
        let ways = [Some(self.cobaltite("run", dialect, source, &[])), self.compiled(dialect, source), Some(self.java(dialect, source))];
        for (way, o) in ["run", "compiled", "java"].iter().zip(ways) {
            let Some(o) = o else { continue };
            assert!(o.status.success() && text(&o.stdout) == expected, "{dialect}, {way}: {}", shown(&o));
        }
    }

    /// Each way shows nothing and stops for the subscript of PART.
    #[track_caller]
    fn all_stop(&self, dialect: &str, source: &str) {
        let ways = [Some(self.cobaltite("run", dialect, source, &[])), self.compiled(dialect, source), Some(self.java(dialect, source))];
        for (way, o) in ["run", "compiled", "java"].iter().zip(ways) {
            let Some(o) = o else { continue };
            let told = text(&o.stderr).contains("a subscript of PART is 0, and has to be from 1 to 3");
            assert!(!o.status.success() && o.stdout.is_empty() && told, "{dialect}, {way}: {}", shown(&o));
        }
    }

    /// The same where there is no Java, as for RM/COBOL, whose signs it does not have.
    #[track_caller]
    fn show_without_java(&self, dialect: &str, source: &str, expected: &str) {
        for (way, o) in ["run", "compiled"].iter().zip([Some(self.cobaltite("run", dialect, source, &[])), self.compiled(dialect, source)]) {
            let Some(o) = o else { continue };
            assert!(o.status.success() && text(&o.stdout) == expected, "{dialect}, {way}: {}", shown(&o));
        }
    }

    /// The program is refused before it starts, with this message.
    #[track_caller]
    fn refused(&self, o: &Output, message: &str) {
        assert!(o.status.code() == Some(1) && o.stdout.is_empty() && text(&o.stderr).contains(message), "{message}: {}", shown(o));
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn evaluated_once_ibm_sc27_8713_p487_iso_xvii_68_mf_hrlhlhpdfc0b() {
    let f = Folder::new("once");
    for dialect in ["IBM", "ISO:1985", "MF"] {
        f.all_show(dialect, PROGRAM, ONCE);
    }
}

/// The same where what is changed is an item of LINKAGE at the address of the subscript.
#[test]
fn evaluated_once_through_an_address_ibm_sc27_8713_p487_mf_hrlhlhpdfc0b() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       \
01 A VALUE \"abcd\".\n          02 P PIC X OCCURS 4.\n       01 G VALUE \"2---\".\n          02 I PIC 9.\n          02 FILLER PIC X(3).\n       \
01 T VALUE \"0000\".\n          02 C PIC 9 OCCURS 4.\n       01 S PIC X(7) VALUE \"3,4,1,2\".\n       LINKAGE SECTION.\n       01 B PIC X(4).\n       01 N PIC 9.\n       \
PROCEDURE DIVISION.\n       MAIN-PARAGRAPH.\n           SET ADDRESS OF B TO ADDRESS OF G\n           SET ADDRESS OF N TO ADDRESS OF I\n           \
STRING \"3\" P(I) P(I) DELIMITED BY SIZE INTO B\n           DISPLAY G\n           MOVE 2 TO I\n           \
UNSTRING S DELIMITED BY \",\" INTO N C(I) C(I)\n           DISPLAY I T\n           STOP RUN.\n";
    let f = Folder::new("address");
    for dialect in ["IBM", "MF"] {
        f.all_show(dialect, program, "3bb-\n30100\n");
    }
}

/// In Java the texts are joined and the pieces cut before anything is changed, so what depends on that is refused.
#[test]
fn in_turn_as_cobc_3_2() {
    let f = Folder::new("in-turn");
    let run = f.cobaltite("run", "GC", PROGRAM, &[]);
    assert!(run.status.success() && text(&run.stdout) == IN_TURN, "{}", shown(&run));
    if let Some(o) = f.compiled("GC", PROGRAM) {
        assert!(o.status.success() && text(&o.stdout) == IN_TURN, "{}", shown(&o));
    }
    let in_java = ["003", "004", "007", "011", "012", "013", "014"];
    let o = f.java("GC", &only(&in_java));
    assert!(o.status.success() && text(&o.stdout) == lines(IN_TURN, &in_java), "{}", shown(&o));
    for case in ["001", "002", "005", "006"] {
        f.refused(&f.java("GC", &only(&[case])), "STRING into R, which is also one of the items it uses");
    }
    for (case, item) in [("008", "C"), ("009", "M"), ("010", "C")] {
        // The third one has its fields after the one which changes the subscript.
        if case == "010" {
            let o = f.java("GC", &only(&[case]));
            assert!(o.status.success() && text(&o.stdout) == lines(IN_TURN, &[case]), "{}", shown(&o));
        } else {
            f.refused(&f.java("GC", &only(&[case])), &format!("UNSTRING with {item}, whose place it changes"));
        }
    }
}

/// A function is evaluated with the subscripts: "and function-identifiers" (p. 487). A DELIMITED phrase of several items.
#[test]
fn functions_and_phrases_of_several_items_sc27_8713_p487() {
    let f = Folder::new("functions");
    let one = only(&["001"]);
    let function = one.replace("\"33\" A(J) D", "\"33\"\n               FUNCTION UPPER-CASE(A(J)) D");
    let several = one.replace("\"33\" A(J) DELIMITED BY SIZE", "\"33\" DELIMITED BY SIZE \"xb\" \"yc\"\n               DELIMITED BY A(J)");
    assert!(function != one && several != one);
    for dialect in ["IBM", "MF"] {
        f.all_show(dialect, &function, "001 33B-----\n");
        f.all_show(dialect, &several, "001 33xyc---\n");
    }
    let o = f.cobaltite("run", "GC", &function, &[]);
    assert!(o.status.success() && text(&o.stdout) == "001 33C-----\n", "{}", shown(&o));
    if let Some(o) = f.compiled("GC", &function) {
        assert!(o.status.success() && text(&o.stdout) == "001 33C-----\n", "{}", shown(&o));
    }
    // cobc finds the delimiter once before the first item of the phrase, which is not done here.
    let message = "not supported: STRING with several items before DELIMITED BY A, whose place this STRING can change";
    f.refused(&f.cobaltite("run", "GC", &several, &[]), message);
    f.refused(&f.cobaltite("compile", "GC", &several, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
    f.refused(&f.java("GC", &several), message);
    // It evaluates a function once for the phrase, also in the first one: measured, 33yc---- for this program.
    let phrase = |items: &str| only(&["001"]).replace("\"33\" A(J) DELIMITED BY SIZE", &format!("{items}\n               DELIMITED BY FUNCTION LOWER-CASE(A(J))"));
    let several = phrase("\"33b\" \"ycb\"");
    let message = "not supported: STRING with several items before DELIMITED BY a function, whose value this STRING can change";
    f.refused(&f.cobaltite("run", "GC", &several, &[]), message);
    f.refused(&f.cobaltite("compile", "GC", &several, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
    f.refused(&f.java("GC", &several), message);
    for dialect in ["IBM", "MF"] {
        f.all_show(dialect, &several, "001 33yc----\n");
    }
    f.all_show("GC", &phrase("\"33b\""), "001 33------\n");
}

/// Items of LINKAGE which are other storage than what the statement changes: nothing is refused. The first statement is the INSPECT
/// TALLYING of GnuCOBOL, the second one its STRING with several items before a DELIMITED BY, the others are those which RM/COBOL has no rule
/// for. cobc 3.2 shows the same, measured.
#[test]
fn ordinary_linkage_items_are_not_refused_sc27_8713_p487_hrlhlhpdfc0b() {
    let f = Folder::new("linkage");
    for dialect in ["IBM", "ISO:1985", "MF", "GC"] {
        f.all_show(dialect, LINKAGE, "-b-\n3bzbcd-21\n");
    }
    // RM/COBOL has no rule for the names of a CALL, so this is the called program alone, which ends before it uses its parameters.
    let (_, called) = LINKAGE.split_once("       END PROGRAM M.\n").unwrap();
    let called = called.replace("PROGRAM-ID. SUB", "PROGRAM-ID. M").replace("       END PROGRAM SUB.\n", "");
    let alone = called.replace("       SUB-PARAGRAPH.\n", "       SUB-PARAGRAPH.\n           DISPLAY I\n           IF I = 2 STOP RUN.\n");
    assert_ne!(alone, called);
    f.show_without_java("RM", &alone, "2\n");
}

/// The same storage by ADDRESS OF: what cobc finds once is refused here.
#[test]
fn storage_at_an_address_is_refused_as_cobc_3_2_finds_it_once() {
    let f = Folder::new("based");
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       \
01 G VALUE \"1---\".\n          02 I PIC 9.\n          02 FILLER PIC X(3).\n       01 T VALUE \";,\".\n          02 E PIC X OCCURS 2.\n       \
01 S PIC X(4) VALUE \"A;A,\".\n       LINKAGE SECTION.\n       01 B PIC X(4).\n       01 N PIC 9.\n       \
PROCEDURE DIVISION.\n       MAIN-PARAGRAPH.\n           SET ADDRESS OF B TO ADDRESS OF G\n           SET ADDRESS OF N TO ADDRESS OF G\n           \
DISPLAY \"NO\"\n           STATEMENT\n           STOP RUN.\n";
    for (statement, message) in [
        (
            "STRING \"2\" DELIMITED BY SIZE\n               \"a;\" \"b;\" DELIMITED BY E(I) INTO B",
            "not supported: STRING with several items before DELIMITED BY E, whose place this STRING can change",
        ),
        ("INSPECT S TALLYING N FOR ALL \"A\" N FOR ALL E(I)", "not supported: INSPECT TALLYING with E in a phrase after one whose counter changes it"),
    ] {
        let source = source.replace("STATEMENT\n           STOP", &format!("{statement}\n           STOP"));
        f.refused(&f.cobaltite("run", "GC", &source, &[]), message);
        f.refused(&f.cobaltite("compile", "GC", &source, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
        f.refused(&f.java("GC", &source), message);
    }
}

/// What is held are the items which an expression uses, with their decimals, not its result: `J / 2` of 3 is no position, as it is
/// none in a MOVE. cobc 3.2 evaluates each when its turn comes, measured by running the first program.
#[test]
fn subscripts_which_are_computed_sc27_8713_p498_iso_xvii_69_mf_hrlhlhpdfc0b() {
    let f = Folder::new("computed");
    let data = "01 S PIC X(3) VALUE \"2,x\". 01 J PIC 9 VALUE 4. 01 R PIC 9V9 VALUE 1.5. 01 X PIC X VALUE \"2\". 01 L PIC X(4) VALUE \"----\"";
    let clear = "MOVE \"----\" TO L";
    let split = "UNSTRING S DELIMITED BY \",\" INTO";
    let source = program(
        data,
        &[
            split, "    J L(J / 2:1)", "DISPLAY J L", clear, split, "    R L(R * 2:1)", "DISPLAY L", clear, "MOVE 4 TO R", split,
            "    R L(FUNCTION MAX(R 1):1)", "DISPLAY L", clear, "MOVE 6 TO J", split, "    J L(FUNCTION INTEGER(J / 2):1)", "DISPLAY L",
        ],
    );
    for dialect in ["IBM", "ISO:1985", "MF"] {
        f.all_show(dialect, &source, "2-x--\n--x-\n---x\n--x-\n");
    }
    f.all_show("GC", &source, "2x---\n---x\n-x--\nx---\n");

    let source = program(data, &["MOVE 1 TO J", split, "    J L(J / 2:1)", "DISPLAY \"NO\""]);
    let integer = "a start or length of reference modification is 0.5, and has to be an integer (ANSI X3.23-1985, IV-23, general rule 4)";
    for (dialect, message) in [("ISO:1985", integer), ("MF", "L(0:1) is not within its 4 characters")] {
        let ways = [("run", Some(f.cobaltite("run", dialect, &source, &[]))), ("compiled", f.compiled(dialect, &source)), ("java", Some(f.java(dialect, &source)))];
        for (way, o) in ways {
            let Some(o) = o else { continue };
            assert!(!o.status.success() && o.stdout.is_empty(), "{dialect}, {way}: {}", shown(&o));
            assert!(way == "java" || text(&o.stderr).contains(message), "{dialect}, {way}: {}", shown(&o));
        }
    }

    // A position is made an integer, which is kept.
    let data = data.replace("X PIC X VALUE \"2\"", "X PIC X VALUE \"3\"") + ". 01 T. 02 E PIC X OCCURS 4";
    let source = program(&data, &[split, "    X L(FUNCTION NUMVAL(X):1)", "DISPLAY X L"]);
    for dialect in ["IBM", "ISO:1985", "MF"] {
        f.all_show(dialect, &source, "2--x-\n");
    }

    // The text which NUMVAL gets is kept: E(3) is that of before the statement (design/cases/evaluate-when.tsv, WHN-141).
    let source = program(&data, &["MOVE \"----\" TO T", split, "    X E(FUNCTION NUMVAL(X))", "DISPLAY X T"]);
    for dialect in ["IBM", "ISO:1985", "MF"] {
        f.all_show(dialect, &source, "2--x-\n");
    }
}

/// The text of NUMVAL is an own item of the called program, and the statement changes an item of LINKAGE: nothing is refused, as the two
/// are not the same storage. cobc 3.2 shows the same, measured.
#[test]
fn a_function_with_decimals_beside_linkage_items_sc27_8713_p498_mf_hrlhlhpdfc0b() {
    let f = Folder::new("linkage-function");
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       \
01 S PIC X(3) VALUE \"3,x\".\n       01 A PIC 9 VALUE 0.\n       PROCEDURE DIVISION.\n       MAIN-PARAGRAPH.\n           \
CALL \"SUB\" USING S A\n           STOP RUN.\n       END PROGRAM M.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       \
DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC X VALUE \"2\".\n       01 L PIC X(4) VALUE \"----\".\n       \
LINKAGE SECTION.\n       01 LS PIC X(3).\n       01 LA PIC 9.\n       PROCEDURE DIVISION USING LS LA.\n       SUB-PARAGRAPH.\n           \
UNSTRING LS DELIMITED BY \",\" INTO LA\n               L(FUNCTION NUMVAL(X):1)\n           DISPLAY LA L\n           EXIT PROGRAM.\n       \
END PROGRAM SUB.\n";
    for dialect in ["IBM", "ISO:1985", "MF", "GC"] {
        f.all_show(dialect, source, "3-x--\n");
    }
}

/// A position which the statement changes, with P in its PICTURE or with 19 digits: `run` and the compiled program keep it as the item is,
/// Java has no local variable for it and refuses it. With P the position is 10 before the statement and 20 after it, with 19 digits 1 and 2.
#[test]
fn positions_with_p_or_19_digits_sc27_8713_p498_iso_xvii_69_mf_hrlhlhpdfc0b() {
    let f = Folder::new("scaled");
    let split = "UNSTRING S DELIMITED BY \",\" INTO X";
    let scaled = "01 S PIC X(3) VALUE \"2,x\". 01 X PIC X VALUE \"1\". 01 I REDEFINES X PIC 9P. 01 L PIC X(20) VALUE \"--------------------\"";
    let scaled = program(scaled, &[split, "    L(I:1)", "DISPLAY X L"]);
    let long = program("01 S PIC X(3) VALUE \"2,x\". 01 X PIC 9(19) VALUE 1. 01 L PIC X(4) VALUE \"----\"", &[split, "    L(X:1)", "DISPLAY X L"]);
    let message = "not supported in Java: a subscript, a position or a length which the statement changes, of an item with P in its PICTURE";
    // IBM and ISO 1985 have at most 18 digits.
    for (dialect, source, shows) in [
        ("IBM", &scaled, "2---------x----------\n"),
        ("ISO:1985", &scaled, "2---------x----------\n"),
        ("MF", &scaled, "2---------x----------\n"),
        ("MF", &long, "0000000000000000002x---\n"),
    ] {
        f.show_without_java(dialect, source, shows);
        f.refused(&f.java(dialect, source), message);
    }
    // GnuCOBOL evaluates it when its turn comes, so nothing is kept (measured with cobc 3.2).
    f.all_show("GC", &scaled, "2-------------------x\n");
    f.all_show("GC", &long, "0000000000000000002-x--\n");
}

/// The RM/COBOL Language Reference of 8.0, chapter 6, does not tell when: refused only where it matters.
#[test]
fn rm_cobol_has_no_rule() {
    let f = Folder::new("rm");
    let program = only(&["007"]);
    let message = "there is no rule for run.string-subscripts";
    f.refused(&f.cobaltite("run", "RM", &program, &[]), message);
    f.refused(&f.cobaltite("compile", "RM", &program, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
    f.refused(&f.java("RM", &program), message);
    let without = program.replace("INTO I C(I) C(I)", "INTO I C(1) C(2)");
    assert_ne!(without, program);
    let o = f.cobaltite("run", "RM", &without, &[]);
    assert!(o.status.success() && text(&o.stdout) == "007 3 4100\n", "{}", shown(&o));
}

/// A program with these items and statements.
fn program(data: &str, statements: &[&str]) -> String {
    let body: String = statements.iter().map(|l| format!("           {l}\n")).collect();
    let data: String = data.split(". ").map(|i| format!("       {}.\n", i.trim_end_matches('.'))).collect();
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n       MAIN-PARAGRAPH.\n{body}           STOP RUN.\n")
}

/// INSPECT TALLYING evaluates subscripts "only once as the first operation": X3.23-1985, VI-96, rule 4; Enterprise COBOL 6.4
/// Language Reference, p. 360; HRLHLHPDF90C; RM/COBOL Language Reference of 8.0, p. 6-100, rule 4. cobc 3.2, measured, does one
/// phrase after the other.
#[test]
fn inspect_tallying_iso_vi_96_ibm_p360_mf_hrlhlhpdf90c_rm_p6_100() {
    let f = Folder::new("inspect");
    let data = "01 S PIC X(6) VALUE \"AABBBC\". 01 I PIC 9 VALUE 1. 01 M PIC 9 VALUE 0. 01 C VALUE \"00000\". 02 N PIC 9 OCCURS 5. 01 A VALUE \"CZBAA\". 02 P PIC X OCCURS 5";
    let counter = program(data, &["INSPECT S TALLYING I FOR ALL \"A\" N(I) FOR ALL \"B\"", "DISPLAY C I"]);
    let third = program(data, &["INSPECT S TALLYING N(I) FOR ALL \"B\" I FOR ALL \"A\"", "    N(I) FOR ALL \"C\"", "DISPLAY C I"]);
    let pattern = program(data, &["INSPECT S TALLYING I FOR ALL \"A\" M FOR ALL P(I)", "DISPLAY I M"]);
    // The last one has only single characters, which Java counts one by one.
    let before = program(data, &["INSPECT S TALLYING I FOR ALL \"A\"", "    M FOR ALL \"B\" BEFORE P(I)", "DISPLAY I M"]);
    for (source, shows) in [(&counter, "300003\n"), (&third, "400003\n"), (&pattern, "31\n"), (&before, "33\n")] {
        for dialect in ["IBM", "ISO:1985", "MF"] {
            f.all_show(dialect, source, shows);
        }
        f.show_without_java("RM", source, shows);
    }
    f.all_show("GC", &counter, "003003\n");
    f.all_show("GC", &third, "301003\n");
    // cobc looks for P(3), which is not done here.
    let message = "not supported: INSPECT TALLYING with P in a phrase after one whose counter changes it";
    for source in [&pattern, &before] {
        f.refused(&f.cobaltite("run", "GC", source, &[]), message);
        f.refused(&f.cobaltite("compile", "GC", source, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
        f.refused(&f.java("GC", source), message);
    }
}

/// INSPECT with TALLYING and REPLACING: "Subscripting associated with any identifier in the format 2 statement is evaluated only once
/// before executing the format 1 statement" (X3.23-1985, VI-99, rule 15; RM/COBOL Language Reference of 8.0). For IBM and Micro Focus
/// it is "only once as the first operation in the execution of the INSPECT statement" (Enterprise COBOL 6.4 Language Reference, p. 360;
/// HRLHLHPDF90C), whichever its format. The contents are those after the counting, as of two statements. cobc 3.2, measured by
/// running this program with `-std=default`, `ibm`, `mf` and `cobol85`, does one statement after the other.
#[test]
fn inspect_tallying_and_replacing_iso_vi_99_ibm_p360_mf_hrlhlhpdf90c() {
    let f = Folder::new("inspect-both");
    let data = "01 I PIC 9. 01 T VALUE \"ABxxABxx\". 02 E PIC X(4) OCCURS 2. 01 S PIC X(6). 01 A VALUE \"BCZxQ\". 02 P PIC X OCCURS 5. 01 C VALUE \"00000\". 02 N PIC 9 OCCURS 5";
    let count = "INSPECT S TALLYING I FOR ALL \"A\"";
    let mut statements = vec!["MOVE 1 TO I", "INSPECT E(I) TALLYING I FOR ALL \"A\"", "    REPLACING ALL \"x\" BY \"Z\"", "DISPLAY T I"];
    for replacing in [
        "    REPLACING ALL \"x\" BY P(I)",
        "    REPLACING ALL P(I) BY \"9\"",
        "    REPLACING ALL \"A\" BY \"9\" BEFORE P(I)",
        "    REPLACING ALL \"x\" BY A(I:1)",
        "    REPLACING ALL \"x\" BY I",
        "    N(I) FOR ALL \"B\" REPLACING ALL \"x\" BY P(I)",
    ] {
        statements.extend(["MOVE \"AAxABB\" TO S", "MOVE 1 TO I", count, replacing, "DISPLAY S I"]);
    }
    statements.push("DISPLAY C");
    let source = program(data, &statements);
    let once = "ABZZABxx2\nAABABB4\nAAxA994\n99x9BB4\nAABABB4\nAA4ABB4\nAABABB4\n20000\n";
    for dialect in ["IBM", "ISO:1985", "MF"] {
        f.all_show(dialect, &source, once);
    }
    f.show_without_java("RM", &source, once);
    f.all_show("GC", &source, "ABxxABZZ2\nAAxABB4\nAA9ABB4\n99xABB4\nAAxABB4\nAA4ABB4\nAAxABB4\n00020\n");

    // "is subscripted or is a function-identifier": it would be evaluated before the counting, which is not done.
    let function = |operand: &str| program(data, &["DISPLAY \"NO\"", "MOVE \"AAxABB\" TO S", "MOVE 1 TO I", count, "    REPLACING ALL \"x\" BY", operand]);
    let source = function("    FUNCTION LOWER-CASE(P(I))");
    let message = "not supported: INSPECT with TALLYING and REPLACING, with a function after REPLACING which depends on a counter";
    f.refused(&f.cobaltite("run", "MF", &source, &[]), message);
    f.refused(&f.cobaltite("compile", "MF", &source, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
    f.refused(&f.java("MF", &source), message);
    // One which does not depend on it runs.
    f.all_show("MF", &function("    FUNCTION LOWER-CASE(P(1))").replace("           STOP RUN.", "           DISPLAY S\n           STOP RUN."), "NO\nAAbABB\n");
}

/// [MF] Format 5 of HRLHLHPDF90C: those which follow each other up to the end. That they have to end there is in the pages of the
/// extension which it is from: "If the rightmost character is not comp-value, then counter is not incremented"
/// (TnbI2WyBZwb62_BIGhsACg of ACUCOBOL-GT 9.2.5; for REPLACING also GUID-86484959 and jDnDALhUG4jkf8wMGJ4Yug of Visual COBOL 11.0).
#[test]
fn inspect_trailing_hrlhlhpdf90c_format_5() {
    let f = Folder::new("trailing");
    let data = "01 S PIC X(7) VALUE \"0A000B0\". 01 U PIC X(5) VALUE \"AB\". 01 V PIC X(5) VALUE \"A00B\". 01 W PIC X(6) VALUE \"0AB000\". 01 K PIC S9(3) VALUE -100. 01 X PIC X(3) VALUE \"AB0\". 01 N PIC 9 VALUE 0";
    let source = program(
        data,
        &[
            "INSPECT S TALLYING N FOR TRAILING \"0\" DISPLAY N",
            "MOVE 0 TO N",
            "INSPECT U TALLYING N FOR TRAILING SPACE DISPLAY N",
            "MOVE 0 TO N",
            "INSPECT V TALLYING N FOR TRAILING \"0\" DISPLAY N",
            "INSPECT K TALLYING N FOR TRAILING X(3:1) DISPLAY N",
            "INSPECT W REPLACING TRAILING \"0\" BY \"-\" DISPLAY W",
            "INSPECT V REPLACING TRAILING \"0\" BY \"-\"",
            "DISPLAY V \"/\"",
        ],
    );
    let shows = "1\n3\n0\n2\n0AB---\nA00B /\n";
    f.all_show("MF", &source, shows);
    f.all_show("MF:VC-2.1", &source, shows);
    f.all_show("GC", &source, shows);

    let single = "has to be a single character (HRLHLHPDF90C, format 5)";
    let alone = "not supported: INSPECT with TRAILING and also BEFORE, AFTER or another phrase";
    for (statement, message) in [
        ("INSPECT S TALLYING N FOR TRAILING \"B0\"", single),
        ("INSPECT S TALLYING N FOR TRAILING X", single),
        ("INSPECT S TALLYING N FOR TRAILING X(1:N)", single),
        ("INSPECT S REPLACING TRAILING \"B0\" BY \"xy\"", single),
        ("INSPECT S TALLYING N FOR TRAILING \"0\" BEFORE \"B\"", alone),
        ("INSPECT S REPLACING TRAILING \"0\" BY \"1\" AFTER \"B\"", alone),
        ("INSPECT S TALLYING N FOR TRAILING \"0\" ALL \"A\"", alone),
        ("INSPECT S TALLYING N FOR ALL \"A\"\n               REPLACING TRAILING \"0\" BY \"1\"", alone),
    ] {
        let source = program(data, &["DISPLAY \"NO\"", statement]);
        f.refused(&f.cobaltite("run", "MF", &source, &[]), message);
        f.refused(&f.cobaltite("compile", "MF", &source, &["--emit-llvm".into(), "-o".into(), "x".into()]), message);
        f.refused(&f.java("MF", &source), message);
    }

    // No format of these has it: IBM (6.4, pp. 353 to 355), ISO 1985 (VI-94), RM/COBOL 8.0 (p. 6-97), Net Express 5.1 (lhpdf90c).
    let source = program(data, &["DISPLAY \"NO\"", "INSPECT S TALLYING N FOR TRAILING \"0\""]);
    for (dialect, more) in [("IBM", &[][..]), ("ISO:1985", &[]), ("RM", &[]), ("MF:NE-5.1", &["--rules".to_string(), "MF".to_string()])] {
        f.refused(&f.cobaltite("run", dialect, &source, more), "not supported: TRAILING \"0\"");
    }
}

/// cobc 3.2 takes any number of characters, BEFORE and AFTER and other phrases with TRAILING: measured by running this program,
/// the same with `-std=default`, `ibm` and `mf`.
#[test]
fn inspect_trailing_as_cobc_3_2() {
    let f = Folder::new("trailing-gc");
    let data = "01 V PIC X(8) VALUE \"AABCDADA\". 01 W PIC X(7) VALUE \"00A0:00\". 01 Z PIC X(3) VALUE \"000\". 01 B PIC X(5) VALUE \"00B00\". 01 R PIC X(6) VALUE \"DADADA\". 01 N PIC 9 VALUE 0. 01 M PIC 9 VALUE 0";
    let source = program(
        data,
        &[
            "INSPECT V TALLYING N FOR TRAILING \"DA\"",
            "INSPECT W TALLYING M FOR TRAILING \"0\" BEFORE \":\"",
            "DISPLAY N M",
            "MOVE 0 TO N M",
            "INSPECT W TALLYING N FOR TRAILING \"0\" AFTER \"A\"",
            "INSPECT Z TALLYING M FOR TRAILING \"00\"",
            "DISPLAY N M",
            "MOVE 0 TO N M",
            "INSPECT Z TALLYING N FOR CHARACTERS AFTER \"0\"",
            "    M FOR TRAILING \"0\"",
            "DISPLAY N M",
            "MOVE 0 TO N M",
            "INSPECT B TALLYING N FOR TRAILING \"0\" M FOR TRAILING \"B\"",
            "DISPLAY N M",
            "INSPECT V REPLACING TRAILING \"DA\" BY \"xy\" DISPLAY V",
            "INSPECT Z REPLACING TRAILING \"00\" BY \"12\" DISPLAY Z",
            "INSPECT B REPLACING TRAILING \"0\" BY \"x\" \"B\" BY \"y\"",
            "DISPLAY B",
            "INSPECT R REPLACING ALL \"AD\" BY \"xy\" TRAILING \"A\" BY \"z\"",
            "DISPLAY R",
        ],
    );
    f.all_show("GC", &source, "21\n21\n21\n20\nAABCxyxy\n012\n00Bxx\nDxyxyz\n");
}

/// The item of INSPECT TALLYING "is a sending data item", and "a function-identifier" is evaluated once at the start (HRLHLHPDF90C;
/// Enterprise COBOL 6.4 Language Reference, p. 360; X3.23a-1989, A-18, for VI-96). cobc 3.2 shows the same, measured. A function is
/// no receiving item, so REPLACING has none.
#[test]
fn inspect_tallying_of_a_function_hrlhlhpdf90c_ibm_p360_iso_a_18() {
    let f = Folder::new("inspect-function");
    let data = "01 S PIC X(4) VALUE \"abAc\". 01 T PIC X(6) VALUE \"A B\". 01 N PIC 9 VALUE 0. 01 M PIC 9 VALUE 0";
    let upper = program(data, &["INSPECT FUNCTION UPPER-CASE(S)", "    TALLYING N FOR ALL \"A\" M FOR ALL \"B\" ALL \"C\"", "DISPLAY N M"]);
    for dialect in ["IBM", "ISO:1985", "MF", "GC"] {
        f.all_show(dialect, &upper, "22\n");
    }
    // As long as what TRIM leaves.
    let trim = program(data, &["INSPECT FUNCTION TRIM(T) TALLYING N FOR CHARACTERS", "DISPLAY N"]);
    for dialect in ["IBM", "MF", "GC"] {
        f.all_show(dialect, &trim, "3\n");
    }
    for more in ["REPLACING ALL \"A\" BY \"x\"", "CONVERTING \"A\" TO \"x\"", "TALLYING N FOR ALL \"A\" REPLACING ALL \"A\" BY \"x\""] {
        let source = program(data, &["DISPLAY \"NO\"", "INSPECT FUNCTION UPPER-CASE(S)", more]);
        f.refused(&f.cobaltite("run", "MF", &source, &[]), "not supported: FUNCTION UPPER-CASE(S)");
        f.refused(&f.java("MF", &source), "not supported: FUNCTION UPPER-CASE(S)");
    }
}

/// The examples of docs/using/string-subscripts.md, the same in the three languages: what each dialect shows, the two statements
/// instead, and the setting in a rule file.
#[test]
fn the_guide() {
    let examples = [
        include_str!("../../../docs/using/string-subscripts.md"),
        include_str!("../../../docs/zh/using/string-subscripts.md"),
        include_str!("../../../docs/ja/using/string-subscripts.md"),
    ]
    .map(|page| page.replace('\r', "").split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>());
    assert!(examples[0] == examples[1] && examples[0] == examples[2]);
    let [program, instead, inspect, replacing, no_room] = &examples[0][..] else { panic!("{examples:?}") };
    let program = program.replace("PROGRAM-ID. COLUMNS.", "PROGRAM-ID. M.");
    let statement = "           UNSTRING TEXT-IN DELIMITED BY \",\" INTO N PART(N)\n";
    assert_eq!(program.matches(statement).count(), 1);
    let instead = program.replace(statement, instead);
    let f = Folder::new("guide");
    for (dialect, shows) in [("IBM", "3 ABC------\n"), ("ISO:1985", "3 ABC------\n"), ("MF", "3 ABC------\n"), ("GC", "3 ------ABC\n")] {
        f.all_show(dialect, &program, shows);
        f.all_show(dialect, &instead, "3 ------ABC\n");
    }
    let inspect = inspect.replace("PROGRAM-ID. COUNTS.", "PROGRAM-ID. M.");
    for (dialect, shows) in [("IBM", "3 200\n"), ("ISO:1985", "3 200\n"), ("MF", "3 200\n"), ("GC", "3 002\n")] {
        f.all_show(dialect, &inspect, shows);
    }
    f.show_without_java("RM", &inspect, "3 200\n");
    let replacing = replacing.replace("PROGRAM-ID. LETTERS.", "PROGRAM-ID. M.");
    for (dialect, shows) in [("IBM", "3 AAPB\n"), ("ISO:1985", "3 AAPB\n"), ("MF", "3 AAPB\n"), ("GC", "3 AARB\n")] {
        f.all_show(dialect, &replacing, shows);
    }
    f.show_without_java("RM", &replacing, "3 AAPB\n");
    // A subscript which is 0 before the statement.
    let zero = program.replace("01  N PIC 9 VALUE 1.", "01  N PIC 9 VALUE 0.");
    assert_ne!(zero, program);
    for dialect in ["IBM", "ISO:1985", "MF"] {
        let ways = [("run", Some(f.cobaltite("run", dialect, &zero, &[]))), ("compiled", f.compiled(dialect, &zero)), ("java", Some(f.java(dialect, &zero)))];
        for (way, o) in ways {
            let Some(o) = o else { continue };
            assert!(!o.status.success() && o.stdout.is_empty(), "{dialect}, {way}: {}", shown(&o));
            assert!(way == "java" || text(&o.stderr).contains("a subscript of PART is 0, and has to be from 1 to 3"), "{dialect}, {way}: {}", shown(&o));
        }
    }
    f.all_show("GC", &zero, "3 ------ABC\n");
    // An operand which is not there: the statement does not come to it, or does, as the page tells (CALLS-1221, 1222, 1725 to 1727).
    let no_room = no_room.replace("PROGRAM-ID. NO-ROOM.", "PROGRAM-ID. M.");
    let changed = |from: &str, to: &str| {
        assert_eq!(no_room.matches(from).count(), 1, "{from}");
        no_room.replace(from, to)
    };
    let room = changed("R PIC X(3).", "R PIC X(7).");
    let function = changed("STRING TEXT-IN PART(K) DELIMITED", "STRING TEXT-IN FUNCTION UPPER-CASE(PART(K))\n               DELIMITED");
    for dialect in ["IBM", "ISO:1985", "MF", "GC"] {
        f.all_show(dialect, &no_room, "NO ROOM abc\nabc pqr\n");
        f.all_stop(dialect, &room);
    }
    ["IBM", "ISO:1985", "MF"].iter().for_each(|dialect| f.all_stop(dialect, &function));
    f.all_show("GC", &function, "NO ROOM abc\nabc pqr\n");
    fs::write(f.0.join("own.toml"), "format = 1\nname = 'own'\nextends = ['IBM']\n[run]\nstring-subscripts = \"in-turn\"\n").unwrap();
    let o = f.cobaltite("run", "IBM", &program, &["--rules".into(), "own.toml".into()]);
    assert!(o.status.success() && text(&o.stdout) == "3 ------ABC\n", "{}", shown(&o));
}
