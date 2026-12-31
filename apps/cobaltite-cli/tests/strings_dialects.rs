//! Positions with decimals, UNSTRING, NUMVAL with DECIMAL-POINT IS COMMA and the operands of STRING, UNSTRING and four functions by the
//! rules of IBM, ISO 1985, RM/COBOL and GnuCOBOL: `run.fractional-position`, `run.unstring`, `run.numval-comma` and
//! `run.string-operands`. Cases: STF-320 to STF-363 of design/cases/strings-dialects.tsv. Micro Focus: `strings_cases.rs`.
//!
//! IBM: the Language Reference of Enterprise COBOL 6.4 (SC27-8713-03) and its Programming Guide (SC27-8714-03). ISO 1985: X3.23-1985 and
//! X3.23a-1989. RM/COBOL: the Language Reference 12, with the pages of the PDF. GnuCOBOL: measured with cobc 3.2 by running the programs
//! below (docs/evidence/README.md#string-rules-of-other-dialects). RM/COBOL has no Java, whose signs it does not have.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

mod native;

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

/// A program with these items, separated by `. `, and statements.
fn program(data: &str, statements: &[&str]) -> String {
    let body: String = statements.iter().map(|l| format!("           {l}\n")).collect();
    let data: String = data.split(". ").map(|i| format!("       {}.\n", i.trim_end_matches('.'))).collect();
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n       MAIN-PARAGRAPH.\n{body}           STOP RUN.\n")
}

/// The same with DECIMAL-POINT IS COMMA.
fn with_comma(source: &str) -> String {
    source.replacen("       DATA DIVISION.\n", "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n       DATA DIVISION.\n", 1)
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("strings-dialects-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    fn cobaltite(&self, command: &str, dialect: &str, source: &str, more: &[&str]) -> Output {
        fs::write(self.0.join("m.cbl"), source).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--dialect", dialect, "m.cbl"]).args(more).current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    /// Compiled, if programs can be compiled here.
    fn compiled(&self, dialect: &str, source: &str, more: &[&str]) -> Option<Output> {
        let options = match native::options() {
            Ok(options) => options,
            Err(why) => {
                eprintln!("Skipped: compiled programs: {why}.");
                return None;
            }
        };
        let options: Vec<&str> = options.iter().map(String::as_str).chain(["-o", "program"]).chain(more.iter().copied()).collect();
        let made = self.cobaltite("compile", dialect, source, &options);
        Some(match made.status.success() {
            true => Command::new(self.0.join("program")).current_dir(&self.0).stdin(Stdio::null()).output().unwrap(),
            false => made,
        })
    }

    fn java(&self, dialect: &str, source: &str, more: &[&str]) -> Output {
        let folder = self.0.join("java");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let made = self.cobaltite("java", dialect, source, &[&["-o", "java"], more].concat());
        if !made.status.success() {
            return made;
        }
        let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-proc:none", "-encoding", "UTF-8", "-d"]).arg(&folder).args(&sources).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        Command::new("java").args(["-XX:-UsePerfData", "-cp"]).arg(&folder).arg("M").current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    /// What `run`, the compiled program and Java do; no Java for RM/COBOL.
    fn ways(&self, dialect: &str, source: &str, more: &[&str]) -> Vec<(&'static str, Output)> {
        let mut all = vec![("run", self.cobaltite("run", dialect, source, more))];
        all.extend(self.compiled(dialect, source, more).map(|o| ("compiled", o)));
        if dialect != "RM" {
            all.push(("java", self.java(dialect, source, more)));
        }
        all
    }

    #[track_caller]
    fn show(&self, dialect: &str, source: &str, expected: &str) {
        for (way, o) in self.ways(dialect, source, &[]) {
            assert!(o.status.success() && text(&o.stdout) == expected, "{dialect}, {way}: {}\n{source}", shown(&o));
        }
    }

    /// `run` and the compiled program show this, and Java refuses the program.
    #[track_caller]
    fn show_but_java(&self, dialect: &str, source: &str, expected: &str, message: &str) {
        for (way, o) in self.ways(dialect, source, &[]) {
            match way {
                "java" => assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains(message), "{dialect}, {way}: {}", shown(&o)),
                _ => assert!(o.status.success() && text(&o.stdout) == expected, "{dialect}, {way}: {}\n{source}", shown(&o)),
            }
        }
    }

    /// The run ends with this message, after it showed `before`.
    #[track_caller]
    fn stop(&self, dialect: &str, source: &str, more: &[&str], before: &str, message: &str) {
        for (way, o) in self.ways(dialect, source, more) {
            assert!(!o.status.success() && text(&o.stdout) == before && text(&o.stderr).contains(message), "{dialect}, {way}: {}\n{source}", shown(&o));
        }
    }

    /// The program is refused before it starts, with this message.
    #[track_caller]
    fn refused(&self, dialect: &str, source: &str, message: &str) {
        self.stop(dialect, source, &[], "", message);
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const LETTERS: &str = "01 A PIC X(6) VALUE \"ABCDEF\"";

/// "If the leftmost character position or the length value is a fixed-point noninteger, truncation occurs to create an integer. If either
/// is a floating-point noninteger, rounding occurs to create an integer" (p. 110 of SC27-8714-03).
#[test]
fn positions_with_decimals_ibm_sc27_8714_p110() {
    let f = Folder::new("ibm-positions");
    let data = format!("{LETTERS}. 01 N PIC 9V9 VALUE 2.6. 01 F COMP-2 VALUE 2.6E0. 01 W PIC 9V9 VALUE 1.5");
    let source = program(&data, &["DISPLAY A(N:1) A(1:N)", "DISPLAY A(F:1) A(1:F)", "DISPLAY A(W + W:1) A(5 / 2:1)", "DISPLAY A(FUNCTION NUMVAL(\"2.6\"):1)", "DISPLAY A(F * 2:1)"]);
    f.show("IBM", &source, "BAB\nCABC\nCB\nC\nE\n");
    // Cut to 0, which is no position.
    let source = program(&format!("{LETTERS}. 01 N PIC 9V9 VALUE 0.6"), &["DISPLAY \"NO\"", "DISPLAY A(N:1)"]);
    for (way, o) in f.ways("IBM", &source, &[]) {
        assert!(!o.status.success() && text(&o.stdout) == "NO\n", "{way}: {}", shown(&o));
        assert!(way == "java" || text(&o.stderr).contains("A(0:1) is not within its 6 characters"), "{way}: {}", shown(&o));
    }
}

/// No page tells to which side .5 is rounded: the point UAR023, which no level accepts. Others of the same item run.
#[test]
fn positions_ending_in_half_uar023_sc27_8714_p110() {
    let f = Folder::new("half");
    let source = program(&format!("{LETTERS}. 01 F COMP-2 VALUE 2.5E0"), &["DISPLAY A(F + 0.25:1)", "DISPLAY A(F:1)"]);
    let message = "not supported: a start or length of reference modification which is 2.5 in floating point";
    for more in [&[][..], &["--unspecified", "UAR023=unguaranteed"], &["--unspecified", "UAR023=measured"]] {
        f.stop("IBM", &source, more, "C\n", message);
        f.stop("IBM", &source, more, "C\n", "UAR023 unspecified.arithmetic.position-ending-in-half-ibm");
    }
}

/// A position "must result in a positive nonzero integer" (X3.23-1985, IV-23, general rule 4): the run stops and tells the value. One which
/// is computed with decimals and is an integer runs.
#[test]
fn positions_with_decimals_iso_iv_23() {
    let f = Folder::new("iso-positions");
    let data = format!("{LETTERS}. 01 N PIC 9V9 VALUE 2.6. 01 F COMP-2 VALUE 2.6. 01 W PIC 9V9 VALUE 1.5. 01 K PIC 9 VALUE 5");
    f.show("ISO:1985", &program(&data, &["DISPLAY A(K / 2 * 2:1)"]), "E\n");
    for (position, value) in [("K / 2:1", "2.5"), ("K / 3 * 3:1", "4.99999999999999"), ("N:1", "2.6"), ("1:N", "2.6"), ("F:1", "2.6"), ("5 / 2:1", "2.5"), ("8 / 3:1", "2.66666666666667")] {
        let source = program(&data, &["DISPLAY A(W + W:1) A(4 / 2:1)", &format!("DISPLAY A({position})")]);
        f.stop("ISO:1985", &source, &[], "CB\n", &format!("a start or length of reference modification is {value}, and has to be an integer (ANSI X3.23-1985, IV-23, general rule 4)"));
    }
}

/// "The evaluation must result in a positive integer" (Language Reference 12, PDF p. 199), and nothing is told of another: the point UAR024.
#[test]
fn positions_with_decimals_uar024_rm_p199() {
    let f = Folder::new("rm-positions");
    let source = program(&format!("{LETTERS}. 01 N PIC 9V9 VALUE 2.6. 01 W PIC 9V9 VALUE 1.5"), &["DISPLAY A(W + W:1)", "DISPLAY A(N:1)"]);
    for more in [&[][..], &["--unspecified", "UAR024=unguaranteed"], &["--unspecified", "UAR024=measured"]] {
        f.stop("RM", &source, more, "C\n", "not supported: a start or length of reference modification which is 2.6, as it has to be an integer");
        f.stop("RM", &source, more, "C\n", "UAR024 unspecified.arithmetic.position-with-decimals-rm");
    }
}

/// cobc 3.2 cuts each operand and each quotient, in floating point too.
#[test]
fn positions_with_decimals_as_cobc_3_2() {
    let f = Folder::new("gc-positions");
    let data = format!("{LETTERS}. 01 N PIC 9V9 VALUE 2.6. 01 F COMP-2 VALUE 2.6. 01 G COMP-1 VALUE 2.6. 01 W PIC 9V9 VALUE 1.5. 01 I PIC 9 VALUE 4. 01 K PIC 9 VALUE 5");
    let source = program(
        &data,
        &[
            "DISPLAY A(N:1) A(1:N) A(F:1) A(1:F) A(G:1)", "DISPLAY A(W + W:1) A(W * 2:1) A(I - W:1)", "DISPLAY A(FUNCTION SQRT(8) * 2:1)",
            "DISPLAY A(5 / 2:1) A(K / 2 * 2:1) A(I / N:1) A(- N + 4:1)", "DISPLAY A(F + F:1) A(N ** 2:1)",
        ],
    );
    f.show("GC", &source, "BABBABB\nBBC\nD\nBDBB\nDD\n");

    // Of these it takes the digits without the point (15, 6, 15) and reads outside the item.
    let literal = "not supported: a literal with decimals in a start or length of reference modification";
    f.refused("GC", &program(&data, &["DISPLAY \"NO\"", "DISPLAY A(1.5:1)"]), literal);
    f.refused("GC", &program(&data, &["DISPLAY \"NO\"", "DISPLAY A(N + 0.5:1)"]), literal);
    for usage in ["COMP", "COMP-3", "COMP-5"] {
        let source = program(&format!("{LETTERS}. 01 N PIC 9V9 {usage} VALUE 1.5"), &["DISPLAY \"NO\"", "DISPLAY A(N:1)"]);
        f.refused("GC", &source, "not supported: N, which has decimals and is not of USAGE DISPLAY, in a start or length of reference modification");
    }
}

const PIECES: &str = "01 S PIC X(5) VALUE \"ab,12\". 01 A PIC X(2). 01 D PIC 9(3)";

/// A function is taken apart as an alphanumeric item (IBM: SC27-8713-03, p. 498; ISO: X3.23a-1989, A-11, syntax rule 3); the pieces go
/// into items of USAGE DISPLAY which are not edited (IBM: p. 466; ISO: X3.23-1985, VI-136, syntax rule 3; RM/COBOL: PDF p. 448).
#[test]
fn unstring_ibm_sc27_8713_p466_p498_iso_vi_136_a_11_rm_p448() {
    let f = Folder::new("unstring");
    let function = program(PIECES, &["UNSTRING FUNCTION UPPER-CASE(S)", "    DELIMITED BY \",\" INTO A D", "DISPLAY A D"]);
    for dialect in ["IBM", "ISO:1985", "GC"] {
        f.show(dialect, &function, "AB012\n");
    }
    for dialect in ["IBM", "ISO:1985", "RM"] {
        for (item, message) in [("PIC 9(3) COMP-3", "N has to have USAGE DISPLAY here"), ("PIC 9(3) COMP", "N has to have USAGE DISPLAY here"), ("PIC ZZ9", "not supported: UNSTRING into the edited N")] {
            let source = program(&format!("{PIECES}. 01 N {item}"), &["DISPLAY \"NO\"", "UNSTRING S DELIMITED BY \",\" INTO A N"]);
            f.refused(dialect, &source, message);
        }
    }
    let source = program(&format!("{PIECES}. 01 N COMP-1"), &["DISPLAY \"NO\"", "UNSTRING S DELIMITED BY \",\" INTO A N"]);
    f.refused("IBM", &source, "N has to have USAGE DISPLAY here");
}

/// cobc 3.2: any USAGE, edited items, functions and literals; without DELIMITED BY as many characters as the item has bytes.
#[test]
fn unstring_as_cobc_3_2() {
    let f = Folder::new("gc-unstring");
    let split = "UNSTRING S DELIMITED BY \",\" INTO A N";
    for usage in ["PIC 9(3) COMP-3", "PIC 9(3) COMP", "PIC 9(3) COMP-5"] {
        f.show("GC", &program(&format!("{PIECES}. 01 N {usage}"), &[split, "MOVE N TO D", "DISPLAY A D"]), "ab012\n");
    }
    f.show("GC", &program(&format!("{PIECES}. 01 N PIC ZZ9. 01 E PIC X/X"), &[split, "UNSTRING S DELIMITED BY \",\" INTO E", "DISPLAY A N E"]), "ab 12a/b\n");
    for usage in ["COMP-1", "COMP-2"] {
        let data = format!("{PIECES}. 01 N {usage} VALUE 7");
        f.show_but_java("GC", &program(&data, &[split, "MOVE N TO D", "DISPLAY A D"]), "ab012\n", "UNSTRING into N, which is in floating point");
        // An empty piece is 0. Of other characters than digits cobc makes another number: 13444 of -3.4.
        f.show_but_java("GC", &program(&data, &["UNSTRING \",a\" DELIMITED BY \",\" INTO N", "MOVE N TO D", "DISPLAY D"]), "000\n", "UNSTRING into N, which is in floating point");
        let source = program(&data, &["DISPLAY \"A\"", "UNSTRING \"-3.4\" DELIMITED BY \",\" INTO N", "DISPLAY \"NO\""]);
        let ways = [Some(f.cobaltite("run", "GC", &source, &[])), f.compiled("GC", &source, &[])];
        for o in ways.into_iter().flatten() {
            assert!(!o.status.success() && text(&o.stdout) == "A\n" && text(&o.stderr).contains("not supported: UNSTRING of \"-3.4\" into N, which is in floating point"), "{}", shown(&o));
        }
    }
    let source = program(PIECES, &["UNSTRING FUNCTION TRIM(S) DELIMITED BY \",\"", "    INTO A D", "DISPLAY A D", "UNSTRING \"cd,34\" DELIMITED BY \",\" INTO A D", "DISPLAY A D"]);
    f.show("GC", &source, "ab012\ncd034\n");

    let data = "01 N PIC 9(5) COMP-3. 01 K PIC 9(5) COMP. 01 D PIC 9(5)";
    let source = program(data, &["UNSTRING \"123456789\" INTO N", "UNSTRING \"123456789\" INTO K", "MOVE N TO D DISPLAY D", "MOVE K TO D DISPLAY D"]);
    f.show("GC", &source, "00123\n01234\n");
    // With -std=mf COMP has 3 bytes.
    for (way, o) in f.ways("GC", &source, &["--rules", "GC", "--rules", "GC+MF"]) {
        match way {
            "java" => assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains("not supported in Java: K by the rule run.binary"), "{way}: {}", shown(&o)),
            _ => assert!(o.status.success() && text(&o.stdout) == "00123\n00123\n", "{way}: {}", shown(&o)),
        }
    }
}

/// The number times 100, of `call` with DECIMAL-POINT IS COMMA.
fn hundredfold(call: &str) -> String {
    with_comma(&program("01 D PIC 9(8)", &[&format!("COMPUTE D = 100 * FUNCTION {call}"), "DISPLAY D"]))
}

/// "A comma must be used in argument-1 rather than a decimal point" (SC27-8713-03, pp. 605, 609), "the functions of the comma and decimal
/// point in argument-1 are reversed" (p. 608); X3.23a-1989, A-58, argument rule 3, and A-59, argument rule 2.
#[test]
fn numval_with_a_comma_ibm_sc27_8713_p605_iso_a_58() {
    let f = Folder::new("numval");
    for dialect in ["IBM", "ISO:1985", "GC"] {
        f.show(dialect, &hundredfold("NUMVAL(\"1,5\")"), "00000150\n");
        f.show(dialect, &hundredfold("NUMVAL-C(\"1.234,5\")"), "00123450\n");
    }
    for dialect in ["IBM", "GC"] {
        f.show(dialect, &hundredfold("NUMVAL-F(\"1,5E+1\")"), "00001500\n");
    }
    for dialect in ["IBM", "ISO:1985"] {
        f.stop(dialect, &hundredfold("NUMVAL(\"1.5\")"), &[], "", "1.5");
    }
    // The tests are not in Java (pp. 651, 654, 655).
    let tests = |calls: &[&str]| {
        let mut all = Vec::new();
        for call in calls {
            all.push(format!("COMPUTE D = FUNCTION {call}"));
            all.push("DISPLAY D".to_string());
        }
        with_comma(&program("01 D PIC 9", &all.iter().map(String::as_str).collect::<Vec<_>>()))
    };
    let right = tests(&["TEST-NUMVAL(\"1,5\")", "TEST-NUMVAL(\"1.5\")", "TEST-NUMVAL-C(\"1.234,5\")"]);
    let float = tests(&["TEST-NUMVAL-F(\"1,5E+1\")"]);
    for dialect in ["IBM", "GC"] {
        f.show_but_java(dialect, &right, "0\n2\n0\n", "FUNCTION TEST-NUMVAL");
        f.show_but_java(dialect, &float, "0\n", "FUNCTION TEST-NUMVAL-F");
    }
}

/// cobc 3.2 passes over the points, and over each comma after the first.
#[test]
fn numval_passes_over_points_as_cobc_3_2() {
    let f = Folder::new("gc-numval");
    for (call, value) in [
        ("NUMVAL(\"1.5\")", "00001500"), ("NUMVAL(\"1.234.5\")", "01234500"), ("NUMVAL(\"1,234,5\")", "00000123"), ("NUMVAL-C(\"1,234.5\")", "00000123"),
        ("NUMVAL-F(\"1.5E+1\")", "00015000"),
    ] {
        f.show("GC", &hundredfold(call), &format!("{value}\n"));
    }
}

const ITEMS: &str = "01 G. 02 G1 PIC X(4) VALUE \"----\". 01 R PIC X(12) VALUE \"------------\". 01 P PIC 9 VALUE 1. 01 A PIC X(2). 01 Q PIC X. 01 C PIC 99. 01 N PIC 9(3) VALUE 123";

/// The target of STRING only has to be of USAGE DISPLAY (SC27-8713-03, p. 459; X3.23-1985, VI-131, syntax rules 2 to 4; RM/COBOL, PDF p. 441).
#[test]
fn string_into_a_group_ibm_p459_iso_vi_131_rm_p441() {
    let f = Folder::new("group");
    let source = program(ITEMS, &["STRING \"ab\" DELIMITED BY SIZE INTO G", "DISPLAY G"]);
    for dialect in ["IBM", "ISO:1985", "RM", "GC"] {
        f.show(dialect, &source, "ab--\n");
    }
}

/// What the pages forbid is an error of the check, and nothing runs.
#[test]
fn operands_of_string_ibm_p458_p466_p467_iso_vi_131_vi_136_rm_p441_p448() {
    let f = Folder::new("operands");
    let one = |statement: &str| program(ITEMS, &["DISPLAY \"NO\"", statement]);
    let string = "STRING \"ab\" DELIMITED BY SIZE INTO R POINTER P";
    let unstring = "UNSTRING R DELIMITED BY \"k\" INTO A POINTER P";
    let undelimited = "UNSTRING R INTO A DELIMITER IN Q COUNT IN C";
    for (dialect, statement, pages) in [
        ("IBM", string, &["P cannot hold 13, 1 more than the size of R, as the POINTER of STRING has to (SC27-8713-03, p. 458)"][..]),
        ("ISO:1985", string, &["the POINTER of STRING has to (X3.23-1985, VI-131, syntax rule 5)"]),
        ("RM", string, &["the POINTER of STRING has to (RM/COBOL Language Reference 12, PDF p. 441)"]),
        ("IBM", unstring, &["P cannot hold 13, 1 more than the size of R, as the POINTER of UNSTRING has to (SC27-8713-03, p. 466)"]),
        ("ISO:1985", unstring, &["the POINTER of UNSTRING has to (X3.23-1985, VI-136, syntax rule 5)"]),
        ("IBM", undelimited, &["DELIMITER IN Q is in an UNSTRING without DELIMITED BY, which it needs (SC27-8713-03, p. 467)", "COUNT IN C is in an UNSTRING"]),
        ("ISO:1985", undelimited, &["without DELIMITED BY, which it needs (X3.23-1985, VI-136, syntax rule 6)"]),
        ("RM", undelimited, &["without DELIMITED BY, which it needs (RM/COBOL Language Reference 12, PDF p. 448)"]),
        ("ISO:1985", "UNSTRING R(1:4) DELIMITED BY \",\" INTO A", &["R(1:4) has a reference modification, which what UNSTRING takes apart cannot have (X3.23-1985, VI-136, syntax rule 7)"]),
        ("RM", "UNSTRING R(1:4) DELIMITED BY \",\" INTO A", &["cannot have (RM/COBOL Language Reference 12, PDF p. 448)"]),
        ("ISO:1985", "STRING \"ab\" DELIMITED BY SIZE INTO R(2:3)", &["R(2:3) has a reference modification, which the target of STRING cannot have (X3.23-1985, VI-131, syntax rule 3)"]),
        ("RM", "STRING \"ab\" DELIMITED BY SIZE INTO R(2:3)", &["cannot have (RM/COBOL Language Reference 12, PDF p. 441)"]),
    ] {
        for page in pages {
            f.refused(dialect, &one(statement), page);
        }
    }
    // RM/COBOL tells no size of the POINTER of UNSTRING, and IBM forbids no part.
    f.show("RM", &program(ITEMS, &[unstring, "DISPLAY A"]).replace("------------", "abkdefghijkl"), "ab\n");
    f.show("IBM", &program(ITEMS, &["STRING \"ab\" DELIMITED BY SIZE INTO R(2:3)", "UNSTRING R(1:4) DELIMITED BY \"b\" INTO A", "DISPLAY R A"]), "-ab----------a\n");
}

/// REVERSE, UPPER-CASE, LOWER-CASE and TRIM of a number: SC27-8713-03, pp. 627, 663, 589 and 657; X3.23a-1989, A-67 and A-51, and for
/// UPPER-CASE the draft of 2010, 15.90.2.
#[test]
fn functions_of_a_number_ibm_p589_p627_p657_p663_iso_a_51_a_67() {
    let f = Folder::new("functions");
    for (dialect, name, page) in [
        ("IBM", "REVERSE", "SC27-8713-03, p. 627"), ("IBM", "UPPER-CASE", "SC27-8713-03, p. 663"), ("IBM", "LOWER-CASE", "SC27-8713-03, p. 589"), ("IBM", "TRIM", "SC27-8713-03, p. 657"),
        ("ISO:1985", "REVERSE", "X3.23a-1989, A-67"), ("ISO:1985", "UPPER-CASE", "ISO/IEC FCD 1989:20xx of 2010, 15.90.2"), ("ISO:1985", "LOWER-CASE", "X3.23a-1989, A-51"),
    ] {
        let message = format!("N is a number, but the argument of {name} has to be of letters or other characters ({page})");
        f.refused(dialect, &program(ITEMS, &["DISPLAY \"NO\"", &format!("DISPLAY FUNCTION {name}(N)")]), &message);
    }
}

/// cobc 3.2 takes all of them.
#[test]
fn operands_of_string_as_cobc_3_2() {
    let f = Folder::new("gc-operands");
    let source = program(
        ITEMS,
        &[
            "MOVE \"abcdefghijkl\" TO R", "UNSTRING R INTO A POINTER P", "DISPLAY A P", "UNSTRING R INTO A DELIMITER IN Q COUNT IN C", "DISPLAY A \"/\" Q \"/\" C",
            "DISPLAY FUNCTION REVERSE(N) FUNCTION TRIM(N)", "DISPLAY FUNCTION UPPER-CASE(N) FUNCTION LOWER-CASE(N)", "STRING \"xy\" DELIMITED BY SIZE INTO R(3:2)", "UNSTRING R(1:4) INTO G1", "DISPLAY G1",
        ],
    );
    f.show("GC", &source, "ab3\nab/ /02\n321123\n123123\nabxy\n");
    // Into edited and JUSTIFIED items it puts the characters as they are.
    for (item, size, shows) in [("PIC X/XX", 4, "abcd/\n"), ("PIC ZZ9", 3, "abc/\n"), ("PIC X(8) JUSTIFIED", 8, "abcdef--/\n")] {
        let data = format!("01 E {item}. 01 R REDEFINES E PIC X({size})");
        let source = program(&data, &["MOVE ALL \"-\" TO R", "STRING \"abcdef\" DELIMITED BY SIZE INTO E", "DISPLAY E \"/\""]);
        f.show_but_java("GC", &source, shows, "STRING into E, which is edited or JUSTIFIED");
    }
    let source = program("01 E PIC 9(4) COMP-3", &["DISPLAY \"NO\"", "STRING \"ab\" DELIMITED BY SIZE INTO E"]);
    f.refused("GC", &source, "E cannot be the target of STRING: not supported: a binary, packed, floating-point or national edited item there");
}

/// "It must not represent an edited data item; and it must not be described with the JUSTIFIED clause" (RM/COBOL, PDF p. 441). A number of
/// USAGE DISPLAY gets the characters.
#[test]
fn string_into_edited_items_rm_p441() {
    let f = Folder::new("rm-edited");
    for item in ["PIC X/XX", "PIC X(8) JUSTIFIED"] {
        let source = program(&format!("01 E {item}"), &["DISPLAY \"NO\"", "STRING \"ab\" DELIMITED BY SIZE INTO E"]);
        f.refused("RM", &source, "E cannot be the target of STRING: identifier-3 must be of USAGE DISPLAY, and neither edited nor JUSTIFIED (RM/COBOL Language Reference 12, PDF p. 441)");
    }
    f.show("RM", &program("01 E PIC 9(4) VALUE 0", &["STRING \"12\" DELIMITED BY SIZE INTO E", "DISPLAY E"]), "1200\n");
}

/// Its pages have the rule of IBM (ILE COBOL Language Reference 7.5, p. 56), but there are no storage rules for it.
#[test]
fn ile_cobol_has_no_storage_rules_ile_7_5_p56() {
    let f = Folder::new("ile");
    let source = program(&format!("{LETTERS}. 01 N PIC 9V9 VALUE 2.6"), &["DISPLAY A(N:1)"]);
    f.refused("ILE", &source, "The storage rules of IBM ILE COBOL are not known");
}

/// No chapter and no format of a function in the Language References 7.5, 8, 9 and 12.
#[test]
fn rm_cobol_has_no_functions() {
    let f = Folder::new("rm-functions");
    for call in ["REVERSE(A)", "UPPER-CASE(A)", "NUMVAL(\"1\")"] {
        let source = program(LETTERS, &["DISPLAY \"NO\"", &format!("DISPLAY FUNCTION {call}")]);
        f.refused("RM", &source, "which RM/COBOL does not have");
    }
}

/// The example of the guide after those of Micro Focus and on names of functions, the same in its three languages: what ran and is refused for IBM and ISO 1985, with the messages for IBM,
/// and the corrected program.
#[test]
fn the_guide_on_strings_of_other_dialects_ibm_p466_p467_p627_iso_vi_136_a_67() {
    let [english, chinese, japanese] = [
        include_str!("../../../docs/using/strings-functions.md"),
        include_str!("../../../docs/zh/using/strings-functions.md"),
        include_str!("../../../docs/ja/using/strings-functions.md"),
    ]
    .map(|page| {
        let blocks: Vec<String> = page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        let at = blocks.iter().rposition(|b| b.contains("UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS")).expect("the refused program of the other dialects");
        blocks[at..at + 4].to_vec()
    });
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [refused, messages, corrected, shows] = &english[..] else { panic!("{english:?}") };
    let [refused, corrected] = [refused, corrected].map(|p| p.replace("PROGRAM-ID. ORDERS.", "PROGRAM-ID. M."));
    let f = Folder::new("guide");
    assert_eq!(messages.lines().count(), 3);
    for message in messages.lines() {
        f.refused("IBM", &refused, message);
    }
    for page in ["(X3.23-1985, VI-136, syntax rule 6)", "(X3.23-1985, VI-136, syntax rule 5)", "(X3.23a-1989, A-67)"] {
        f.refused("ISO:1985", &refused, page);
    }
    // What it showed for IBM and ISO 1985 it still shows for GnuCOBOL, and the corrected one for all.
    f.show("GC", &refused, shows);
    for dialect in ["IBM", "ISO:1985", "GC"] {
        f.show(dialect, &corrected, shows);
    }
}
