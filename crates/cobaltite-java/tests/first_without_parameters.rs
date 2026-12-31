//! The first program of a run which has USING and is run without its parameters: it runs as `cobaltite run` runs it, up to the statement
//! which gets to one of them, in each statement which need not get to all of its operands. What a statement of these uses is asked for in
//! the order of the interpreter. That a parameter which was not given must not be used is in HRLHLHPDF620S001; that only what is used is asked
//! for is ours.

mod common;

use cobaltite_semantics::Dialect;
use common::*;

const DATA: &str = "01 W PIC X(4) VALUE 'wxyz'.
01 A PIC X(3) VALUE '---'.
01 B PIC X(8) VALUE 'x,y'.
01 C PIC 9(3) VALUE 5.
01 K PIC 9 VALUE 0.
01 ONE PIC 9 VALUE 1.
01 ST PIC XX.
01 TB.
 02 E PIC X(2) OCCURS 3 INDEXED BY IX.
01 P POINTER.
01 GW.
 02 GA PIC X VALUE 'g'.";
const LINKAGE: &str = "01 N PIC 9.\n01 T PIC XX.\n01 Q PIC 9(3).\n01 GL.\n 02 GA PIC X.\n 02 GN PIC X.";

const EACH: [Dialect; 3] = [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol];

/// A program with what is between its divisions: the files, more of the LINKAGE SECTION, and the names of USING.
fn program(name: &str, select: &str, files: &str, linkage: &str, using: &str, procedure: &str) -> String {
    with_files(name, select, files, DATA, procedure)
        .replacen("PROCEDURE DIVISION.", &format!("LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING {using}."), 1)
}

fn without_files(name: &str, statement: &str) -> String {
    without_files_of(name, LINKAGE, "N T Q GL", statement)
}

/// The same with other parameters, with a number of characters which are none, and a table of numbers.
fn with_parameters(name: &str, linkage: &str, using: &str, statement: &str) -> String {
    let more = "01 XT PIC X(3) VALUE 'abc'.\n01 X REDEFINES XT PIC 9(3).\n01 TN.\n 02 EN PIC 9 OCCURS 3.\nLINKAGE SECTION.";
    without_files_of(name, linkage, using, statement).replacen("LINKAGE SECTION.", more, 1)
}

fn without_files_of(name: &str, linkage: &str, using: &str, statement: &str) -> String {
    program(name, "", "", linkage, using, &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' GOBACK."))
        .replacen("INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\n", "", 1)
        .replacen("FILE SECTION.\n\n", "", 1)
}

/// How a program ends.
#[derive(Clone, Copy)]
enum Ends<'a> {
    /// With what it displayed.
    Well,
    /// For this parameter.
    Without(&'a str),
    /// With this text.
    With(&'a str),
    /// As this item has no number: Java does not name it.
    NoNumber(&'a str),
}

/// Java and the interpreter display this, and end so. `@` in a program is the folder of its files. Each program is checked alone, as the test
/// `three_ways` takes those which are checked together for one.
#[track_caller]
fn runs(what: &str, group: &[String], dialect: Dialect, expected: &str, ends: Ends) {
    let what = &format!("{what}-{dialect:?}");
    let groups = [group.to_vec()];
    check_groups_by(what, &groups, &[], dialect);
    let theirs = java_shown(&format!("{what}-shown"), &groups, dialect).concat();
    let text = match ends {
        Ends::Well => return assert_eq!(theirs, expected, "{what}: {}", group[0]),
        Ends::Without(name) => format!("{name} is used, but the program was called without it"),
        Ends::With(text) => text.to_string(),
        Ends::NoNumber(_) => "is not a number".to_string(),
    };
    let failure = theirs.strip_prefix(&format!("{expected}FAILED")).unwrap_or_else(|| panic!("{what}: Java shows {theirs}: {}", group[0]));
    assert!(failure.contains(&text), "{what}: Java tells {failure}: {}", group[0]);
    // The interpreter of these tests does not know the folder.
    if !group[0].contains('@') {
        let ours = interpreted_failure(group, dialect);
        let text = if let Ends::NoNumber(name) = ends { format!("{name} does not have a valid number in it") } else { text };
        assert!(ours.contains(&text), "{what}: the interpreter tells {ours}: {}", group[0]);
        // With its place.
        if matches!(ends, Ends::Without(_)) {
            assert_eq!(failure, ours, "{what}: {}", group[0]);
        }
    }
}

/// Statements of the program of [`without_files`], what is shown between `in` and `after`, and how it ends.
#[track_caller]
fn statements_run(what: &str, dialect: Dialect, statements: &[(&str, &str, Ends)]) {
    for (i, (statement, shown, ends)) in statements.iter().enumerate() {
        let after = if matches!(ends, Ends::Well) { "after\n" } else { "" };
        runs(&format!("{what}-{i}"), &[without_files("FIRST", statement)], dialect, &format!("in\n{shown}{after}"), *ends);
    }
}

/// UNSTRING gets to a receiver only if there is a piece for it, and to its delimiters only if it starts: an ON OVERFLOW of its POINTER is
/// before them.
#[test]
fn unstring_gets_to_a_parameter_only_with_a_piece_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in EACH {
        let mut statements = vec![
            ("UNSTRING W DELIMITED BY ',' INTO A T", "", Well),
            ("UNSTRING B DELIMITED BY ',' INTO A T", "", Without("T")),
            ("UNSTRING B DELIMITED BY ',' INTO A E(Q)", "", Without("Q")),
            ("UNSTRING T DELIMITED BY ',' INTO A", "", Without("T")),
            ("UNSTRING B DELIMITED BY ',' INTO A DELIMITER IN T", "", Without("T")),
            ("UNSTRING B DELIMITED BY ',' INTO A COUNT IN Q", "", Without("Q")),
            ("UNSTRING B DELIMITED BY ',' INTO A TALLYING IN Q", "", Without("Q")),
            ("UNSTRING W DELIMITED BY T INTO A POINTER K ON OVERFLOW DISPLAY 'of' END-UNSTRING", "of\n", Well),
            ("UNSTRING W DELIMITED BY T INTO A POINTER ONE ON OVERFLOW DISPLAY 'of' END-UNSTRING", "", Without("T")),
            ("UNSTRING W DELIMITED BY ',' INTO A POINTER Q", "", Without("Q")),
            ("UNSTRING B DELIMITED BY ',' INTO E(K) T", "", With("a subscript of E is 0")),
        ];
        // Where the items are is evaluated once at the beginning, for GnuCOBOL when their turn comes; its items can change what is read, which it
        // reads again for each of them.
        match dialect {
            Dialect::GnuCobol => statements.extend([
                ("UNSTRING W DELIMITED BY ',' INTO A E(Q)", "", Well),
                ("UNSTRING W DELIMITED BY T OR E(Q) INTO W A POINTER K ON OVERFLOW DISPLAY 'of' END-UNSTRING", "of\n", Well),
                ("UNSTRING W DELIMITED BY E(Q) INTO W A POINTER ONE ON OVERFLOW DISPLAY 'of' END-UNSTRING", "", Without("Q")),
            ]),
            _ => statements.extend([("UNSTRING W DELIMITED BY ',' INTO A E(Q)", "", Without("Q"))]),
        }
        statements_run("first-unstring", dialect, &statements);
    }
}

/// STRING takes its items in turn up to an overflow; its target and its POINTER are first, and the functions among the items by the rules of
/// Micro Focus and IBM.
#[test]
fn string_gets_to_a_parameter_only_without_an_overflow_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in EACH {
        let mut statements = vec![
            ("STRING 'abcdef' T DELIMITED BY SIZE INTO A", "", Well),
            ("STRING 'abcdef' T DELIMITED BY SIZE INTO A ON OVERFLOW DISPLAY 'ov' END-STRING", "ov\n", Well),
            ("STRING 'abcdef' DELIMITED BY SIZE W DELIMITED BY T INTO A", "", Well),
            ("STRING T DELIMITED BY SIZE INTO A POINTER K ON OVERFLOW DISPLAY 'ov' END-STRING", "ov\n", Well),
            ("STRING T 'a' DELIMITED BY SIZE INTO A", "", Without("T")),
            ("STRING 'a' T DELIMITED BY SIZE INTO A", "", Without("T")),
            ("STRING 'abc' T DELIMITED BY SIZE INTO A", "", Without("T")),
            ("STRING W DELIMITED BY T INTO A", "", Without("T")),
            ("STRING 'a' DELIMITED BY SIZE INTO T POINTER K", "", Without("T")),
            ("STRING 'a' DELIMITED BY SIZE INTO A POINTER Q", "", Without("Q")),
            ("STRING FUNCTION UPPER-CASE(T) DELIMITED BY SIZE INTO A POINTER K", "", Well),
            ("STRING E(K) T DELIMITED BY SIZE INTO A", "", With("a subscript of E is 0")),
        ];
        match dialect {
            Dialect::GnuCobol => statements.extend([
                ("STRING 'abcdef' FUNCTION UPPER-CASE(T) DELIMITED BY SIZE INTO A", "", Well),
                ("STRING 'abcdef' E(Q) DELIMITED BY SIZE INTO A", "", Well),
                ("STRING 'a' Q DELIMITED BY SIZE INTO T", "", Without("T")),
            ]),
            // The target is found before the items. Whether the two share storage is not asked, as neither is there.
            _ => statements.extend([
                ("STRING 'abcdef' FUNCTION UPPER-CASE(T) DELIMITED BY SIZE INTO A", "", Without("T")),
                ("STRING 'abcdef' E(Q) DELIMITED BY SIZE INTO A", "", Without("Q")),
                ("STRING 'a' Q DELIMITED BY SIZE INTO T", "", Without("T")),
            ]),
        }
        statements_run("first-string", dialect, &statements);
    }
}

/// A computation ends at its size error, so what is after a division by zero is not used; a target is found before its size is looked at.
#[test]
fn computing_gets_to_a_parameter_only_without_a_size_error_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in EACH {
        let mut statements = vec![
            ("COMPUTE C = 1 / K + Q ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
            ("DIVIDE 1 BY K GIVING C Q ON SIZE ERROR DISPLAY 'se' END-DIVIDE", "se\n", Well),
            ("DIVIDE 1 BY K GIVING C REMAINDER Q ON SIZE ERROR DISPLAY 'se' END-DIVIDE", "se\n", Well),
            ("COMPUTE C = Q / K ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", Without("Q")),
            ("DIVIDE K INTO Q ON SIZE ERROR DISPLAY 'se' END-DIVIDE", "", Without("Q")),
            ("ADD 1 TO ONE Q ON SIZE ERROR DISPLAY 'se' END-ADD", "", Without("Q")),
            ("ADD 999 TO C Q ON SIZE ERROR DISPLAY 'se' END-ADD", "", Without("Q")),
            ("COMPUTE Q = 99999 ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", Without("Q")),
            ("DIVIDE 9999 BY ONE GIVING Q REMAINDER C ON SIZE ERROR DISPLAY 'se' END-DIVIDE", "", Without("Q")),
            ("COMPUTE C = 6 / Q", "", Without("Q")),
            ("COMPUTE C = FUNCTION MAX(K, Q)", "", Without("Q")),
            ("DISPLAY FUNCTION UPPER-CASE(T)", "", Without("T")),
        ];
        match dialect {
            Dialect::GnuCobol => statements.extend([
                ("COMPUTE C = 1 / K + Q", "", Well),
                ("COMPUTE C = 0 ** K + Q ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", Without("Q")),
            ]),
            Dialect::MicroFocus => statements.extend([
                ("COMPUTE C = 0 ** K + Q ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
                ("COMPUTE C = 1 / K + Q", "", With("division by zero without ON SIZE ERROR")),
            ]),
            Dialect::Ibm => statements.extend([
                ("COMPUTE C = 1 / K + Q", "", With("division by zero")),
            ]),
            _ => {}
        }
        statements_run("first-size", dialect, &statements);
    }
}

/// What a condition or a loop does not come to is not used, and LENGTH looks at no byte.
#[test]
fn conditions_loops_and_calls_get_to_a_parameter_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in EACH {
        let statements = [
            ("PERFORM Q TIMES DISPLAY 'x' END-PERFORM", "", Without("Q")),
            ("PERFORM VARYING C FROM 1 BY 1 UNTIL C > Q DISPLAY 'x' END-PERFORM", "", Without("Q")),
            ("PERFORM VARYING C FROM 1 BY Q UNTIL C = 1 DISPLAY 'x' END-PERFORM", "", Well),
            ("PERFORM UNTIL T = 'ab' DISPLAY 'x' END-PERFORM", "", Without("T")),
            ("PERFORM WITH TEST AFTER UNTIL T = 'ab' DISPLAY 'x' END-PERFORM", "x\n", Without("T")),
            ("PERFORM WITH TEST AFTER VARYING C FROM 1 BY 1 UNTIL C > Q DISPLAY 'x' END-PERFORM", "x\n", Without("Q")),
            ("SET IX TO 1 SEARCH E WHEN E(IX) = T DISPLAY 'f' END-SEARCH", "", Without("T")),
            ("IF ONE = 1 OR E(Q) = 'a' DISPLAY 'yes' END-IF", "yes\n", Well),
            ("INSPECT W REPLACING ALL 'x' BY 'q' BEFORE INITIAL T", "", Without("T")),
            ("INSPECT W TALLYING C FOR ALL 'x' AFTER INITIAL T", "", Without("T")),
            ("CANCEL T", "", Without("T")),
            ("CALL T ON EXCEPTION DISPLAY 'ex' END-CALL", "", Without("T")),
            ("COMPUTE C = FUNCTION LENGTH(T) DISPLAY C", "002\n", Well),
            ("COMPUTE C = LENGTH OF T DISPLAY C", "002\n", Well),
        ];
        statements_run("first-others", dialect, &statements);
        // No byte of an argument is used if there is no such program.
        if dialect == Dialect::Ibm {
            statements_run("first-no-program", dialect, &[("CALL 'NOPE' USING T ON EXCEPTION DISPLAY 'ex' END-CALL", "ex\n", Well)]);
        }
    }
}

/// BY CONTENT copies the parameter (HRLHLHPDF620S001: it must not be referenced), also for a program which does not use the copy. Java makes
/// none then. Of Micro Focus a whole parameter is passed on as omitted instead, which Java refuses. CALLS-1386.
#[test]
fn a_copy_which_the_called_program_does_not_use_hrlhlhpdf620s001() {
    let called = without_files_of("NOUSE", "01 X PIC X.\n01 Y PIC XX.", "X Y", "DISPLAY 'called'");
    for dialect in EACH {
        for (i, (arguments, name)) in [("T(1:1)", "T"), ("T", "T"), ("W T(1:1)", "T"), ("T(1:1) Q(1:1)", "T")].into_iter().enumerate() {
            if arguments == "T" && dialect == Dialect::MicroFocus {
                continue;
            }
            let first = without_files("FIRST", &format!("CALL 'NOUSE' USING BY CONTENT {arguments}"));
            runs(&format!("first-copied-{i}"), &[first, called.clone()], dialect, "in\n", Ends::Without(name));
        }
        // What is there is copied, and the program called runs.
        let first = without_files("FIRST", "CALL 'NOUSE' USING BY CONTENT W");
        runs("first-copied-own", &[first, called.clone()], dialect, "in\nin\ncalled\nafter\nafter\n", Ends::Well);
    }
}

const SORTED: &str = "SELECT S ASSIGN TO '@/first.srt'.";
const SORT: &str = "SORT S ASCENDING KEY SR INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP";

/// The entry of the file F.
fn sequential(status: &str) -> String {
    format!("SELECT F ASSIGN TO '@/first.seq' ORGANIZATION SEQUENTIAL FILE STATUS {status}.")
}

/// A program with files, for some dialects: the entries of its files and their records, its statements, what is shown between `in` and
/// `after`, how it ends, and its paragraphs after GOBACK.
type FileCase<'a> = (&'a [Dialect], &'a str, &'a str, &'a str, &'a str, Ends<'a>, &'a str);

#[track_caller]
fn files_run(what: &str, declaratives: &str, programs: &[FileCase]) {
    for dialect in EACH {
        for (i, (dialects, select, files, statements, shown, ends, paragraphs)) in programs.iter().enumerate() {
            if !dialects.contains(&dialect) {
                continue;
            }
            let after = if matches!(ends, Ends::Well) { "after\n" } else { "" };
            let procedure = format!("{declaratives}DISPLAY 'in'.\n{statements}.\nDISPLAY 'after'.\nGOBACK.\n{paragraphs}");
            let source = program("FIRST", select, files, LINKAGE, "N T Q GL", &procedure);
            runs(&format!("{what}-{i}"), &[source], dialect, &format!("in\n{shown}{after}"), *ends);
        }
    }
}

/// READ INTO and RETURN INTO use their target only with a record, WRITE, REWRITE and RELEASE FROM their source in any case, also where the
/// file is not open.
#[test]
fn a_record_and_a_parameter_the_first_program_was_not_given_hrlhlhpdf620s001() {
    use Ends::*;
    let with_status = &sequential("ST");
    let record = "FD F.\n01 R PIC X(4).";
    let sorted_record = "SD S.\n01 SR PIC X(4).";
    files_run("first-records", "", &[
        (&EACH, with_status, record, "OPEN OUTPUT F WRITE R FROM W CLOSE F OPEN INPUT F READ F INTO T AT END DISPLAY 'end' END-READ", "", Without("T"), ""),
        (&EACH, with_status, record, "OPEN OUTPUT F CLOSE F OPEN INPUT F READ F INTO T AT END DISPLAY 'end' END-READ DISPLAY ST", "end\n10\n", Well, ""),
        (&EACH, with_status, record, "OPEN OUTPUT F CLOSE F OPEN INPUT F READ F INTO T(K:1) AT END DISPLAY 'end' END-READ", "end\n", Well, ""),
        (&EACH, with_status, record, "OPEN OUTPUT F WRITE R FROM W CLOSE F OPEN INPUT F READ F INTO T(K:1) AT END DISPLAY 'end' END-READ", "", Without("T"), ""),
        (&EACH, with_status, record, "OPEN INPUT F DISPLAY ST READ F INTO T", "35\n", Well, ""),
        (&EACH, with_status, record, "READ F INTO T", "", Well, ""),
        (&EACH, with_status, record, "OPEN OUTPUT F WRITE R FROM T", "", Without("T"), ""),
        (&EACH, with_status, record, "WRITE R FROM T", "", Without("T"), ""),
        (&EACH, with_status, record, "OPEN OUTPUT F WRITE R FROM W CLOSE F OPEN INPUT F WRITE R FROM T", "", Without("T"), ""),
        (&EACH, with_status, record, "OPEN OUTPUT F WRITE R FROM W CLOSE F OPEN I-O F READ F REWRITE R FROM T", "", Without("T"), ""),
        (&EACH, SORTED, sorted_record, SORT, "", Without("T"), "INP. RELEASE SR FROM T.\nOUTP. RETURN S AT END DISPLAY 'end' END-RETURN."),
        (&EACH, SORTED, sorted_record, SORT, "", Without("T"), "INP. MOVE 'wxyz' TO SR RELEASE SR.\nOUTP. RETURN S INTO T AT END DISPLAY 'end' END-RETURN."),
        (&EACH, SORTED, sorted_record, SORT, "end\n", Well, "INP. CONTINUE.\nOUTP. RETURN S INTO T AT END DISPLAY 'end' END-RETURN."),
    ]);
}

/// The parameters which the entry of a file names are used by its statements and not before. SORT by the rules of GnuCOBOL sets no FILE STATUS,
/// and for IBM the name in ASSIGN is no item.
#[test]
fn names_of_files_and_file_status_in_a_parameter_the_first_program_was_not_given_hrlhlhpdf620s001_hrlhlhpdf40e() {
    use Ends::*;
    let with_status = &sequential("ST");
    let with_parameter = &sequential("T");
    let record = "FD F.\n01 R PIC X(4).";
    files_run("first-status-and-names", "", &[
        (&EACH, with_parameter, record, "OPEN INPUT F", "", Without("T"), ""),
        (&EACH, with_parameter, record, "CONTINUE", "", Well, ""),
        (&[Dialect::MicroFocus, Dialect::GnuCobol], "SELECT F ASSIGN TO T ORGANIZATION SEQUENTIAL FILE STATUS ST.", record, "OPEN INPUT F", "", Without("T"), ""),
        (&[Dialect::Ibm], "SELECT F ASSIGN TO T ORGANIZATION SEQUENTIAL FILE STATUS ST.", record, "OPEN INPUT F DISPLAY ST", "35\n", Well, ""),
        (&EACH, "SELECT F ASSIGN TO T ORGANIZATION SEQUENTIAL FILE STATUS ST.", record, "CONTINUE", "", Well, ""),
        (&EACH, with_status, "FD F LINAGE IS Q LINES.\n01 R PIC X(4).", "CONTINUE", "", Well, ""),
        (&[Dialect::MicroFocus, Dialect::Ibm], "SELECT S ASSIGN TO '@/first.srt'.\nSELECT F ASSIGN TO '@/first.seq' ORGANIZATION SEQUENTIAL FILE STATUS T.\nSELECT G ASSIGN TO '@/first.two' ORGANIZATION SEQUENTIAL.", "SD S.\n01 SR PIC X(4).\nFD F.\n01 R PIC X(4).\nFD G.\n01 GR PIC X(4).", "SORT S ASCENDING KEY SR USING F GIVING G", "", Without("T"), ""),
        (&[Dialect::MicroFocus, Dialect::Ibm], "SELECT S ASSIGN TO '@/first.srt'.\nSELECT F ASSIGN TO '@/first.seq' ORGANIZATION SEQUENTIAL FILE STATUS T.\nSELECT G ASSIGN TO '@/first.two' ORGANIZATION SEQUENTIAL.", "SD S.\n01 SR PIC X(4).\nFD F.\n01 R PIC X(4).\nFD G.\n01 GR PIC X(4).", "OPEN OUTPUT G WRITE GR FROM W CLOSE G SORT S ASCENDING KEY SR USING G GIVING F", "", Without("T"), ""),
        (&[Dialect::GnuCobol], "SELECT S ASSIGN TO '@/first.srt'.\nSELECT F ASSIGN TO '@/first.seq' ORGANIZATION SEQUENTIAL FILE STATUS T.\nSELECT G ASSIGN TO '@/first.two' ORGANIZATION SEQUENTIAL.", "SD S.\n01 SR PIC X(4).\nFD F.\n01 R PIC X(4).\nFD G.\n01 GR PIC X(4).", "OPEN OUTPUT G WRITE GR FROM W CLOSE G SORT S ASCENDING KEY SR USING G GIVING F", "", Well, ""),
    ]);
    // The procedure of USE is not done if the status cannot be set.
    let declaratives = "DECLARATIVES.\nU1 SECTION.\nUSE AFTER ERROR PROCEDURE ON F.\nU1P.\nDISPLAY 'use'.\nEND DECLARATIVES.\nMAINS SECTION.\nMAINP.\n";
    files_run("first-use-status-and-names", declaratives, &[
        (&EACH, with_parameter, record, "OPEN INPUT F", "", Without("T"), ""),
        (&EACH, with_status, record, "OPEN INPUT F DISPLAY ST", "use\n35\n", Well, ""),
    ]);
}

/// The number of LINAGE is used at OPEN: `run` has made the file by then, Java has not, not yet, so only what is shown is compared
/// (HRLHLHPDF40E).
#[test]
fn linage_of_a_parameter_the_first_program_was_not_given_hrlhlhpdf620s001_hrlhlhpdf40e() {
    let missing = "Q is used, but the program was called without it";
    let folder = env!("CARGO_TARGET_TMPDIR");
    for dialect in EACH {
        let file = format!("SELECT F ASSIGN TO '{folder}/linage-{dialect:?}' ORGANIZATION SEQUENTIAL FILE STATUS ST.");
        let group = [program("PAGES", &file, "FD F LINAGE IS Q LINES.\n01 R PIC X(4).", LINKAGE, "N T Q GL", "DISPLAY 'in' OPEN OUTPUT F DISPLAY 'after' GOBACK.")];
        assert_eq!(interpreted_by(&group, dialect), "in\nFAILED");
        assert!(interpreted_failure(&group, dialect).contains(missing));
        let shown = java_shown(&format!("first-linage-{dialect:?}"), &[group.to_vec()], dialect).concat();
        assert!(shown.starts_with("in\nFAILED") && shown.contains(missing), "{dialect:?}: {shown}");
    }
}

/// OPEN does not use the RELATIVE KEY, and READ NEXT only sets it if there is a record.
#[test]
fn relative_key_in_a_parameter_the_first_program_was_not_given_hrlhlhpdf620s001() {
    use Ends::*;
    let relative = "SELECT F ASSIGN TO '@/first.rel' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY Q FILE STATUS ST.\nSELECT G ASSIGN TO '@/first.rel' ORGANIZATION RELATIVE ACCESS SEQUENTIAL.";
    let records = "FD F.\n01 R PIC X(4).\nFD G.\n01 GR PIC X(4).";
    files_run("first-relative-key", "", &[
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN INPUT F DISPLAY ST", "00\n", Well, ""),
        (&EACH, relative, records, "CONTINUE", "", Well, ""),
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN INPUT F READ F INVALID KEY DISPLAY 'inv' END-READ", "", Without("Q"), ""),
        (&EACH, relative, records, "READ F INVALID KEY DISPLAY 'inv' END-READ", "", Without("Q"), ""),
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN I-O F WRITE R FROM W INVALID KEY DISPLAY 'inv' END-WRITE", "", Without("Q"), ""),
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN INPUT F READ F NEXT AT END DISPLAY 'end' END-READ", "", Without("Q"), ""),
        (&EACH, relative, records, "OPEN OUTPUT G CLOSE G OPEN INPUT F READ F NEXT AT END DISPLAY 'end' END-READ DISPLAY ST", "end\n10\n", Well, ""),
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN INPUT F START F KEY > Q INVALID KEY DISPLAY 'inv' END-START", "", Without("Q"), ""),
        (&EACH, relative, records, "START F KEY > Q INVALID KEY DISPLAY 'inv' END-START", "", Without("Q"), ""),
        (&EACH, relative, records, "OPEN OUTPUT G WRITE GR FROM W CLOSE G OPEN I-O F DELETE F INVALID KEY DISPLAY 'inv' END-DELETE", "", Without("Q"), ""),
    ]);
}

/// What Java refuses in each program, not only in the first one: there these run (HRLHLHPDF620S001, HRLHLHPDF60L).
#[test]
fn what_java_does_not_translate_yet_hrlhlhpdf620s001_hrlhlhpdf60l() {
    let refused = |dialect: Dialect, source: String, shown: &str, words: &str| {
        let group = [source];
        assert_eq!(interpreted_by(&group, dialect), shown, "{dialect:?}: {}", group[0]);
        let errors = translated_together(&group, dialect).map(|_| ()).expect_err(&format!("{dialect:?} translates {}", group[0]));
        assert!(errors.len() == 1 && errors[0].starts_with(words), "{dialect:?}: {errors:?}: {}", group[0]);
    };
    refused(Dialect::Ibm, without_files("POWERS", "COMPUTE C = 0 ** K + Q ON SIZE ERROR DISPLAY 'se' END-COMPUTE"), "in\nse\nafter\n", "not supported in Java: an exponent which is not an integer literal from 1 to 100");
    for dialect in [Dialect::MicroFocus, Dialect::GnuCobol] {
        let call = without_files("PASSES", "CALL 'NOPE' USING T ON EXCEPTION DISPLAY 'ex' END-CALL");
        refused(dialect, call, "in\nex\nafter\n", "not supported in Java: passing on T, a formal parameter which can be omitted here");
    }
    for dialect in EACH {
        let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. HOLDSI.\nPROCEDURE DIVISION.\nIF ADDRESS OF T = NULL DISPLAY 'null' END-IF GOBACK.\nEND PROGRAM HOLDSI.\n";
        let outer = without_files("HOLDS", "CALL 'HOLDSI'").replacen("01 T PIC XX.", "01 T GLOBAL PIC XX.", 1);
        refused(dialect, format!("{outer}\n{inner}END PROGRAM HOLDS.\n"), "in\nnull\nafter\n", "not supported in Java: the address of T, a record of the LINKAGE SECTION of a program around this one");
    }
}

/// CALLS-870: a parameter of the first program gets the address of an item, and loses it.
#[test]
fn address_given_to_a_parameter_hrlhlhpdf620s001() {
    for dialect in EACH {
        let set = "SET ADDRESS OF T TO ADDRESS OF W MOVE 'q' TO T DISPLAY W STRING T 'r' DELIMITED BY SPACE INTO A DISPLAY A UNSTRING B DELIMITED BY ',' INTO T DISPLAY W";
        runs("first-address", &[without_files("SETS", set)], dialect, "in\nq yz\nqr-\nx yz\nafter\n", Ends::Well);
        runs("first-no-address", &[without_files("SETNULL", "SET ADDRESS OF T TO NULL DISPLAY T")], dialect, "in\n", Ends::With("is used, but it has no address"));
    }
}

/// A part of a parameter as an argument, a parameter in the programs contained in the first one, one whose length is in another, and the
/// groups of MOVE CORRESPONDING, JSON GENERATE and XML GENERATE (HRLHLHPDF60L for the CALL).
#[test]
fn arguments_contained_programs_and_groups_hrlhlhpdf620s001_hrlhlhpdf60l() {
    use Ends::*;
    let program_with = |name: &str, linkage: &str, using: &str, statement: &str| {
        program(name, "", "", linkage, using, &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' GOBACK.\nEND PROGRAM {name}."))
            .replacen("INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\n", "", 1)
            .replacen("FILE SECTION.\n\n", "", 1)
    };
    let sub = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nDISPLAY 'sub' GOBACK.\nEND PROGRAM {name}.\n");
    let containing = |name: &str, statement: &str| {
        let inner = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}I.\nPROCEDURE DIVISION.\nDISPLAY 'inner'\n{statement}\nGOBACK.\nEND PROGRAM {name}I.\n");
        program_with(name, "01 T GLOBAL PIC XX.\n01 Q PIC 9(3).", "T Q", &format!("CALL '{name}I'")).replacen(&format!("END PROGRAM {name}."), &format!("{inner}END PROGRAM {name}."), 1)
    };
    let depending = "01 Q PIC 9(3).\n01 V.\n 02 VE PIC X OCCURS 1 TO 5 DEPENDING ON Q.";
    let programs: Vec<(Vec<String>, &str, Ends)> = vec![
        (vec![program_with("PART1", LINKAGE, "N T Q GL", "CALL 'SUBP1' USING T(1:1)"), sub("SUBP1")], "in\n", Without("T")),
        (vec![program_with("PART2", LINKAGE, "N T Q GL", "IF W = 'other' CALL 'SUBP2' USING T(1:1) END-IF"), sub("SUBP2")], "in\nafter\n", Well),
        (vec![containing("HOLDS1", "IF 1 = 2 DISPLAY T END-IF")], "in\ninner\nafter\n", Well),
        (vec![containing("HOLDS2", "DISPLAY T")], "in\ninner\n", Without("T")),
        (vec![program_with("LONG1", depending, "Q V", "DISPLAY V")], "in\n", Without("V")),
        (vec![program_with("LONG2", depending, "Q V", "COMPUTE C = FUNCTION LENGTH(V)")], "in\n", Without("V")),
        (vec![program_with("CORR1", LINKAGE, "N T Q GL", "MOVE CORRESPONDING GW TO GL")], "in\n", Without("GL")),
        (vec![program_with("JSON1", LINKAGE, "N T Q GL", "JSON GENERATE B FROM GL")], "in\n", Without("GL")),
        (vec![program_with("XML1", LINKAGE, "N T Q GL", "XML GENERATE B FROM GL")], "in\n", Without("GL")),
    ];
    for dialect in EACH {
        for (i, (group, shown, ends)) in programs.iter().enumerate() {
            runs(&format!("first-groups-{i}"), group, dialect, shown, *ends);
        }
    }
}

/// What the interpreter displays with this description, and with what it ends if it fails.
fn interpreted_with(source: &str, toml: &str, dialect: Dialect) -> (String, Option<String>) {
    use cobaltite_interp::{description::Description, run_in, Described, Failure, World};
    let models = models_together(&[source.to_string()], dialect).unwrap();
    let programs = cobaltite_ir::join(models.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap()).collect());
    let mut described = Described::new(Description::parse(toml, "in.toml", std::path::Path::new("")).unwrap());
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut described), terminal: None };
    let failure = match run_in(&programs, world) {
        Ok(_) => None,
        Err(Failure::Program { text, .. }) => Some(text),
        Err(e) => panic!("{e}"),
    };
    (out.into_iter().map(char::from).collect(), failure)
}

/// A description which gives one of two parameters: the run ends at the statement which gets to the other one and goes on where none does;
/// with both it goes on (HRLHLHPDF620S001).
#[test]
fn description_gives_some_of_the_parameters_hrlhlhpdf620s001() {
    let missing = "T is used, but the program was called without it";
    let one = "format = 1\n[[parameters]]\nname = 'Q'\nvalue = 2\n";
    let both = &format!("{one}[[parameters]]\nname = 'T'\nvalue = 4\n");
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("first-described-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let source = |name: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC X(3) VALUE 'abc'.\n01 D PIC X(3) VALUE '7,8'.\n01 C PIC 9 VALUE 5.\n\
             LINKAGE SECTION.\n01 Q PIC 9.\n01 T GLOBAL PIC 9.\nPROCEDURE DIVISION USING Q T.\nDISPLAY 'in' Q.\n{statement}.\nGOBACK.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. INNERD.\nPROCEDURE DIVISION.\nDISPLAY T.\nGOBACK.\nEND PROGRAM INNERD.\nEND PROGRAM {name}.\n"
        )
    };
    let used = [
        ("STRING T DELIMITED BY SIZE INTO B END-STRING DISPLAY B", "4bc\n"),
        ("UNSTRING D DELIMITED BY ',' INTO B T END-UNSTRING DISPLAY T", "8\n"),
        ("COMPUTE C = 6 / Q + T ON SIZE ERROR DISPLAY 'se' END-COMPUTE DISPLAY C", "7\n"),
        ("IF Q = 2 DISPLAY T", "4\n"),
        ("CALL 'INNERD'", "4\n"),
    ];
    let mut cases: Vec<(&str, String, String, bool)> = Vec::new();
    for (i, (statement, shown)) in used.iter().enumerate() {
        cases.push((one, source(&format!("GIVEONE{i}"), statement), "in2\n".into(), true));
        cases.push((both, source(&format!("GIVETWO{i}"), statement), format!("in2\n{shown}"), false));
        cases.push((one, source(&format!("GIVEIF{i}"), &format!("IF Q = 1 {statement}")), "in2\n".into(), false));
    }
    cases.push((one, source("GIVEZERO", "COMPUTE C = 6 / (Q - 2) + T ON SIZE ERROR DISPLAY 'se' END-COMPUTE DISPLAY C"), "in2\nse\n5\n".into(), false));
    cases.push((one, source("GIVEFULL", "STRING 'abcd' T DELIMITED BY SIZE INTO B ON OVERFLOW DISPLAY 'ov' END-STRING"), "in2\nov\n".into(), false));
    for (toml, source, shown, fails) in &cases {
        assert_eq!(interpreted_with(source, toml, Dialect::MicroFocus), (shown.clone(), fails.then(|| missing.to_string())), "{source}");
    }
    for (what, toml) in [("one", one), ("both", both)] {
        let path = folder.join(format!("{what}.toml"));
        std::fs::write(&path, toml).unwrap();
        let of: Vec<_> = cases.iter().filter(|c| c.0 == toml).collect();
        let groups: Vec<Vec<String>> = of.iter().map(|c| vec![c.1.clone()]).collect();
        let shown = with_env("COBALTITE_INPUT", path.into_os_string(), || java_shown(&format!("first-described-{what}"), &groups, Dialect::MicroFocus));
        for ((_, source, expected, fails), theirs) in of.into_iter().zip(shown) {
            let is_right = if *fails { theirs.starts_with(&format!("{expected}FAILED")) && theirs.contains(missing) } else { theirs == *expected };
            assert!(is_right, "with {what}, Java shows {theirs}: {source}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// A parameter with a table, one of 2 bytes and one of 4 which two records describe with 10 (HRLHLHPDF620S001).
const PLACES: &str = "01 T PIC XX.\n01 TT.\n 02 TE PIC X(2) OCCURS 3.\n01 S PIC X(4).\n01 SX REDEFINES S.\n 02 SE PIC X(2) OCCURS 5.\n01 SY REDEFINES S.\n 02 SN PIC 99 OCCURS 5.";

/// The place in a parameter which control does not come to is not looked for: its subscript, or the start of its part, can be 0 there. One
/// which it comes to is looked for before its subscript.
#[test]
fn a_place_in_a_parameter_which_is_not_come_to_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in EACH {
        let statements = [
            ("IF K > 0 AND TE(K) = 'xx' DISPLAY 'yes' END-IF", "", Well),
            ("IF K > 0 AND T(K:1) = 'x' DISPLAY 'yes' END-IF", "", Well),
            ("IF K = 0 OR TE(K) = 'xx' DISPLAY 'yes' END-IF", "yes\n", Well),
            ("IF K = 0 OR T(K:1) = 'x' DISPLAY 'yes' END-IF", "yes\n", Well),
            ("IF K = 0 AND TE(K) = 'xx' DISPLAY 'yes' END-IF", "", Without("TT")),
            ("IF K = 0 AND T(K:1) = 'x' DISPLAY 'yes' END-IF", "", Without("T")),
            ("EVALUATE TRUE WHEN K = 0 DISPLAY 'zero' WHEN TE(K) = 'xx' DISPLAY 'x' END-EVALUATE", "zero\n", Well),
            ("PERFORM UNTIL K = 0 OR TE(K) = 'xx' DISPLAY 'x' END-PERFORM", "", Well),
            ("STRING 'abcdef' TE(K) DELIMITED BY SIZE INTO A", "", Well),
            ("STRING 'abcdef' T(K:1) DELIMITED BY SIZE INTO A", "", Well),
            ("STRING 'abcdef' DELIMITED BY SIZE W DELIMITED BY TE(K) INTO A", "", Well),
            ("STRING 'a' TE(K) DELIMITED BY SIZE INTO A", "", Without("TT")),
            ("STRING 'a' T(K:1) DELIMITED BY SIZE INTO A", "", Without("T")),
            ("UNSTRING W DELIMITED BY ',' INTO A TE(K)", "", Well),
            ("UNSTRING W DELIMITED BY ',' INTO A T(K:1)", "", Well),
            ("UNSTRING B DELIMITED BY ',' INTO A TE(K)", "", Without("TT")),
            ("COMPUTE C = 1 / K + EN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
            ("COMPUTE C = 1 / ONE + EN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", With("a subscript of EN is 0")),
        ];
        for (i, (statement, shown, ends)) in statements.iter().enumerate() {
            let after = if matches!(ends, Well) { "after\n" } else { "" };
            runs(&format!("first-places-{i}"), &[with_parameters("FIRST", PLACES, "T TT S", statement)], dialect, &format!("in\n{shown}{after}"), *ends);
        }
    }
}

/// What a statement evaluates before it gets to a parameter which is not there ends the run first.
#[test]
fn an_earlier_error_of_the_statement_is_told_before_the_parameter_hrlhlhpdf620s001() {
    use Ends::*;
    for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
        let subscript = With("a subscript of EN is 0");
        let number = NoNumber("X");
        let statements = [
            ("COMPUTE C = EN(K) + Q ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", subscript),
            ("DIVIDE EN(K) INTO Q", "", subscript),
            ("ADD X TO Q ON SIZE ERROR DISPLAY 'se' END-ADD", "", number),
            ("DIVIDE X BY Q GIVING C", "", number),
            ("DIVIDE X BY Q GIVING C REMAINDER K", "", number),
            ("COMPUTE C = Q + EN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", Without("Q")),
            ("COMPUTE C = X + EN(K)", "", number),
        ];
        for (i, (statement, shown, ends)) in statements.iter().enumerate() {
            runs(&format!("first-earlier-{i}"), &[with_parameters("FIRST", LINKAGE, "N T Q GL", statement)], dialect, &format!("in\n{shown}"), *ends);
        }
    }
}

/// With a description, all parameters are there, and the last has 4 bytes: a place beyond them, and a subscript which is 0, end the run only
/// where control comes to them, and after what the statement evaluates before.
#[test]
fn description_and_a_place_which_is_not_come_to_hrlhlhpdf620s001() {
    const BEYOND: Option<&str> = Some("SE goes up to byte 10, but the program was called with something of 4 bytes");
    const NUMBER: Option<&str> = Some("SN goes up to byte 10, but the program was called with something of 4 bytes");
    let toml = "format = 1\n[[parameters]]\nname = 'T'\nvalue = 'zz'\n[[parameters]]\nname = 'TT'\nrest = 'spaces'\n[parameters.values]\n'TE(1)' = 'aa'\n\
                [[parameters]]\nname = 'S'\nvalue = 'abcd'\n";
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("first-short-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("in.toml");
    std::fs::write(&path, toml).unwrap();
    // What is shown between `in` and `after`, and with what the run ends if it does not get to `after`.
    let statements: [(&str, &str, Option<&str>); 39] = [
        ("IF K > 0 AND TE(K) = 'xx' DISPLAY 'yes' END-IF", "", None),
        ("IF K > 0 AND T(K:1) = 'x' DISPLAY 'yes' END-IF", "", None),
        ("IF K = 0 AND TE(K) = 'xx' DISPLAY 'yes' END-IF", "", Some("a subscript of TE is 0")),
        ("IF K = 0 AND T(K:1) = 'x' DISPLAY 'yes' END-IF", "", Some("is not within its 2 characters")),
        ("STRING 'abcdef' TE(K) DELIMITED BY SIZE INTO A", "", None),
        ("STRING 'abcdef' T(K:1) DELIMITED BY SIZE INTO A", "", None),
        ("STRING 'a' TE(K) DELIMITED BY SIZE INTO A", "", Some("a subscript of TE is 0")),
        ("UNSTRING W DELIMITED BY ',' INTO A TE(K)", "", None),
        ("IF K > 0 AND SE(5) = 'xx' DISPLAY 'yes' END-IF", "", None),
        ("IF K > 0 AND SE(K) = 'xx' DISPLAY 'yes' END-IF", "", None),
        ("IF K = 0 AND SE(5) = 'xx' DISPLAY 'yes' END-IF", "", BEYOND),
        ("IF SE(ONE) = 'ab' DISPLAY 'yes' END-IF", "yes\n", None),
        ("STRING 'abcdef' SE(5) DELIMITED BY SIZE INTO A", "", None),
        ("STRING 'a' SE(5) DELIMITED BY SIZE INTO A", "", BEYOND),
        ("STRING 'a' DELIMITED BY SIZE INTO SE(5)", "", BEYOND),
        ("UNSTRING W DELIMITED BY ',' INTO A SE(5)", "", None),
        ("UNSTRING B DELIMITED BY ',' INTO A SE(5)", "", BEYOND),
        ("PERFORM UNTIL SE(5) = SPACES DISPLAY 'x' END-PERFORM", "", BEYOND),
        ("PERFORM UNTIL K = 0 OR SE(5) = SPACES DISPLAY 'x' END-PERFORM", "", None),
        ("PERFORM VARYING C FROM SN(5) BY 1 UNTIL C > 0 DISPLAY 'x' END-PERFORM", "", NUMBER),
        ("PERFORM VARYING C FROM 1 BY SN(5) UNTIL C = 1 DISPLAY 'x' END-PERFORM", "", None),
        ("PERFORM VARYING C FROM 1 BY SN(5) UNTIL C > 1 DISPLAY 'x' END-PERFORM", "x\n", NUMBER),
        ("COMPUTE C = 1 / K + SN(5) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", None),
        ("COMPUTE C = 1 / ONE + SN(5) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", NUMBER),
        ("COMPUTE SN(5) = 1 / K ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", None),
        ("COMPUTE SN(5) = 1 / ONE ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", NUMBER),
        ("DIVIDE 1 BY K GIVING C REMAINDER SN(5) ON SIZE ERROR DISPLAY 'se' END-DIVIDE", "se\n", None),
        ("DIVIDE 7 BY ONE GIVING C REMAINDER SN(5)", "", NUMBER),
        ("MOVE ONE TO K SE(K)", "", None),
        ("MOVE 5 TO K SE(K)", "", BEYOND),
        ("ADD 1 TO K SN(K)", "", None),
        ("MOVE EN(K) TO SN(5)", "", Some("a subscript of EN is 0")),
        ("MOVE W TO SE(1) SE(5)", "", BEYOND),
        // Whether these bytes are known is asked before the statement, but only of a place which there is.
        ("COMPUTE C = 1 / K + SN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", None),
        ("COMPUTE C = 1 / ONE + SN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", Some("a subscript of SN is 0")),
        ("COMPUTE C = 1 / K + EN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", None),
        ("STRING 'abcdef' SN(K) DELIMITED BY SIZE INTO A", "", None),
        ("STRING 'abcdef' DELIMITED BY SIZE W DELIMITED BY TE(K) INTO A", "", None),
        ("STRING 'a' DELIMITED BY SIZE W DELIMITED BY TE(K) INTO A", "", Some("a subscript of TE is 0")),
    ];
    for dialect in EACH {
        // The number which is added to is one.
        let sources: Vec<String> =
            statements.iter().enumerate().map(|(i, s)| with_parameters(&format!("SHORT{i}"), PLACES, "T TT S", &s.0.replace("ADD 1", "MOVE '01cd' TO S ADD 1"))).collect();
        let groups: Vec<Vec<String>> = sources.iter().map(|s| vec![s.clone()]).collect();
        let shown = with_env("COBALTITE_INPUT", path.clone().into_os_string(), || java_shown(&format!("first-short-{dialect:?}"), &groups, dialect));
        for ((source, (_, expected, fails)), theirs) in sources.iter().zip(&statements).zip(shown) {
            let expected = format!("in\n{expected}{}", if fails.is_none() { "after\n" } else { "" });
            let (ours, why) = interpreted_with(source, toml, dialect);
            assert_eq!(ours, expected, "{dialect:?}: the interpreter ends with {why:?}: {source}");
            match fails {
                None => assert_eq!((why, theirs.as_str()), (None, expected.as_str()), "{dialect:?}: {source}"),
                Some(text) => {
                    assert!(why.as_ref().is_some_and(|w| w.contains(text)), "{dialect:?}: the interpreter tells {why:?}: {source}");
                    assert!(theirs.starts_with(&format!("{expected}FAILED")) && theirs.contains(text), "{dialect:?}: Java shows {theirs}: {source}");
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// A part of a parameter whose length depends on an item: looked at where its comparison is evaluated, up to the occurrences which there are.
#[test]
fn a_part_of_a_parameter_with_a_table_which_varies_hrlhlhpdf602() {
    let statement = "IF K > 0 AND V(K:) = 'x' DISPLAY 'yes' END-IF IF V(2:) = 'ab' DISPLAY 'part' END-IF";
    let source = with_parameters("VARIES", "01 V.\n 02 VN PIC 9.\n 02 VE PIC X OCCURS 1 TO 3 DEPENDING ON VN.", "V", statement);
    let toml = "format = 1\n[[parameters]]\nname = 'V'\nrest = 'spaces'\n[parameters.values]\nVN = 2\n'VE(1)' = 'a'\n'VE(2)' = 'b'\n";
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("first-varies-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("in.toml");
    std::fs::write(&path, toml).unwrap();
    assert_eq!(interpreted_with(&source, toml, Dialect::MicroFocus), ("in\npart\nafter\n".to_string(), None));
    let shown = with_env("COBALTITE_INPUT", path.into_os_string(), || java_shown("first-varies", &[vec![source]], Dialect::MicroFocus));
    assert_eq!(shown, ["in\npart\nafter\n"]);
    let _ = std::fs::remove_dir_all(&folder);
}
