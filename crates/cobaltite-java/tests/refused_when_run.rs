//! What `cobaltite run` refuses while a program runs ends the run in Java too, at the same place and with the same words: a parameter
//! which the first program was not given, a condition which cannot be evaluated, an argument BY VALUE which does not fit, a number of
//! LINAGE which is none, and USE FOR DEBUGGING which is wrong.

mod common;

use cobaltite_semantics::Dialect;
use common::*;

fn program(name: &str, data: &str, linkage: &str, using: &str, statements: &str) -> String {
    let linkage = if linkage.is_empty() { String::new() } else { format!("LINKAGE SECTION.\n{linkage}\n") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'wxyz'.\n{data}\n{linkage}PROCEDURE DIVISION{using}.\n{statements}\nEND PROGRAM {name}.\n")
}

/// Both display `shown`, and end with this text.
#[track_caller]
fn ends_with(what: &str, group: &[String], dialect: Dialect, shown: &str, text: &str) {
    ends_with_texts(what, group, dialect, shown, text, text);
}

/// The same where Java has other words.
#[track_caller]
fn ends_with_texts(what: &str, group: &[String], dialect: Dialect, shown: &str, text: &str, in_java: &str) {
    assert_eq!(interpreted_by(group, dialect), format!("{shown}FAILED"), "{what}: {}", group[0]);
    let ours = interpreted_failure(group, dialect);
    assert!(ours.contains(text), "{what}: the interpreter tells {ours}");
    let groups = [group.to_vec()];
    check_groups_by(what, &groups, &[], dialect);
    let theirs = java_failures(&format!("{what}-text"), &groups, dialect);
    assert!(theirs.contains(in_java), "{what}: Java tells {theirs}");
}

const LINKAGE: &str = "01 N PIC 9.\n01 T PIC XX.\n88 T-KNOWN VALUE 'ab' 'cd'.\n01 Q PIC 9(3).";
const DIALECTS: [Dialect; 2] = [Dialect::MicroFocus, Dialect::Ibm];

/// The first program of a run has no arguments, if no description of the input gives them: it runs up to the statement or comparison
/// which uses a parameter (HRLHLHPDF620S001).
#[test]
fn first_program_without_its_parameters_hrlhlhpdf620s001() {
    let uses = [
        ("T", "MOVE 'x' TO T"),
        ("T", "MOVE T TO W"),
        ("T", "DISPLAY 'T ' T"),
        ("T", "INITIALIZE T"),
        ("Q", "ADD 1 TO Q"),
        ("N", "IF N = 1 DISPLAY 'yes' END-IF"),
        ("N", "IF N = 1 CONTINUE END-IF"),
        ("T", "IF W = 'wxyz' AND T-KNOWN DISPLAY 'yes' END-IF"),
        ("T", "EVALUATE T WHEN 'ab' DISPLAY 'a' WHEN OTHER DISPLAY 'o' END-EVALUATE"),
    ];
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        for (i, (name, statement)) in uses.iter().enumerate() {
            let source = program(&format!("FIRST{d}{i}"), "", LINKAGE, " USING N T Q", &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' GOBACK."));
            ends_with(&format!("first-{d}-{i}"), &[source], dialect, "in\n", &format!("{name} is used, but the program was called without it"));
        }
    }
    // For IBM a CALL uses it; for Micro Focus the program which is called finds it omitted, see below.
    let main = program("FIRSTC", "", LINKAGE, " USING N T", "DISPLAY 'in' CALL 'FIRSTD' USING T GOBACK.");
    let sub = program("FIRSTD", "", "01 L PIC XX.", " USING L", "DISPLAY 'sub' GOBACK.");
    ends_with("first-call", &[main.clone(), sub.clone()], Dialect::Ibm, "in\n", "T is used, but the program was called without it");
    // Both in one source.
    ends_with("first-call-one", &[format!("{main}{sub}")], Dialect::Ibm, "in\n", "T is used, but the program was called without it");
}

/// The same program runs to its end where control does not get to a parameter, and with a CALL which gives them all
/// (HRLHLHPDF620S001).
#[test]
fn first_program_which_does_not_use_its_parameters_hrlhlhpdf620s001() {
    let statements = "IF W = 'other' AND T = 'ab' DISPLAY T END-IF IF W = 'wxyz' OR N = 1 DISPLAY 'or' END-IF IF W = 'other' MOVE 1 TO N DISPLAY N END-IF DISPLAY 'end' GOBACK.";
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        let source = program(&format!("IDLE{d}"), "", LINKAGE, " USING N T Q", statements);
        assert_eq!(interpreted_by(std::slice::from_ref(&source), dialect), "or\nend\n");
        let main = program(&format!("GIVE{d}"), "01 A PIC 9 VALUE 7.\n01 B PIC XX VALUE 'ab'.", "", "", &format!("CALL 'GIVEN{d}' USING A B STOP RUN."));
        let sub = program(&format!("GIVEN{d}"), "", LINKAGE, " USING N T", "DISPLAY N T GOBACK.");
        assert_eq!(interpreted_by(&[main.clone(), sub.clone()], dialect), "7ab\n");
        check_groups_by(&format!("first-idle-{d}"), &[vec![source], vec![main, sub]], &[], dialect);
    }
}

/// ADDRESS OF a parameter which the first program was not given is null, in SET and in a condition, as it looks at none of its bytes; what is
/// in the parameter ends the run, and so does a subscript which is one (HRLHLHPDF620S001, HRLHLHPDF60L).
#[test]
fn address_of_a_parameter_the_first_program_was_not_given_hrlhlhpdf620s001_hrlhlhpdf60l() {
    let linkage = format!("{LINKAGE}\n01 G.\n 02 E PIC X OCCURS 9.");
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        let of = |name: &str, statements: &str| program(&format!("{name}{d}"), "01 P POINTER.", &linkage, " USING N T Q G", &format!("DISPLAY 'in'\n{statements}\nDISPLAY 'after' GOBACK."));
        let set = of("ADDRSET", "SET P TO ADDRESS OF T IF P = NULL DISPLAY 'null' END-IF");
        let compared = of("ADDRIF", "IF ADDRESS OF T = NULL DISPLAY 'null' END-IF IF W = 'wxyz' AND ADDRESS OF G NOT = NULL DISPLAY 'there' END-IF");
        for source in [&set, &compared] {
            assert_eq!(interpreted_by(std::slice::from_ref(source), dialect), "in\nnull\nafter\n", "{source}");
        }
        check_groups_by(&format!("first-address-{d}"), &[vec![set], vec![compared]], &[], dialect);
        let subscript = of("ADDRSUB", "SET P TO ADDRESS OF E(N)");
        ends_with(&format!("first-address-subscript-{d}"), &[subscript], dialect, "in\n", "N is used, but the program was called without it");
    }
}

/// Statements which control does not get to use no parameter, also those which need not get to all of their operands where it does; those are in
/// first_without_parameters.rs (HRLHLHPDF620S001, HRLHLHPDF60L).
#[test]
fn first_program_whose_parameter_nothing_checks_hrlhlhpdf620s001_hrlhlhpdf60l() {
    let sub = |i: usize| program(&format!("NOCHECKS{i}"), "", "01 L PIC XX.", " USING L", "DISPLAY 'sub' GOBACK.");
    let groups: Vec<Vec<String>> = ["STRING T DELIMITED BY SIZE INTO W", "COMPUTE N = 6 / Q", "CALL 'NOCHECKS2' USING T(1:1)"]
        .into_iter()
        .enumerate()
        .map(|(i, statement)| vec![program(&format!("NOCHECK{i}"), "", LINKAGE, " USING N T Q", &format!("DISPLAY 'in' IF W = 'other' {statement} END-IF DISPLAY 'end' GOBACK.")), sub(i)])
        .collect();
    for group in &groups {
        assert_eq!(interpreted_by(group, Dialect::MicroFocus), "in\nend\n", "{}", group[0]);
    }
    check_groups_by("first-unchecked", &groups, &[], Dialect::MicroFocus);
}

/// A condition is evaluated also where nothing depends on it, so what cannot be evaluated ends the run (HRLHLHPDF90A).
#[test]
fn if_with_nothing_to_do_evaluates_its_condition_hrlhlhpdf90a() {
    let data = "01 G.\n 02 E PIC 9 OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 0.\n01 X PIC XX VALUE 'ab'.\n01 XN REDEFINES X PIC 99.";
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        for (i, (statement, text)) in [
            ("IF E(I) = 1 CONTINUE END-IF", ""),
            ("IF E(I) = 1 CONTINUE ELSE CONTINUE END-IF", ""),
            ("IF E(I) = 1 EXIT PROGRAM.", ""),
            ("IF XN = 1 CONTINUE END-IF", "XN does not have a valid number in it"),
        ].into_iter().enumerate() {
            // For Micro Focus the characters of XN count as digits (HRCDRHCDIR8T).
            if dialect == Dialect::MicroFocus && text.starts_with("XN") {
                continue;
            }
            let source = program(&format!("NOTHING{d}{i}"), data, "", "", &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' STOP RUN."));
            assert_eq!(interpreted_by(std::slice::from_ref(&source), dialect), "in\nFAILED", "{statement}");
            check_groups_by(&format!("nothing-{d}-{i}"), &[vec![source]], &[], dialect);
        }
    }
    // One which cannot fail is left out.
    let class = translated(&program("NOTHINGS", "", "", "", "IF W = 'ab' CONTINUE END-IF STOP RUN.")).unwrap();
    assert!(!class.source.contains("if (") || class.source.contains("// Nothing."), "{}", class.source);
}

/// An argument BY VALUE has to be described as the parameter (HRLHLHPDF804): else the run ends at the CALL, if it is executed.
#[test]
fn by_value_not_described_as_the_parameter_hrlhlhpdf804() {
    let data = "01 B PIC S9(4) COMP VALUE 300.\n01 K PIC 9 VALUE 1.\n01 NAM PIC X(8).";
    let main = |name: &str, calls: &str| program(name, data, "", "", &format!("DISPLAY 'in'\n{calls}\nDISPLAY 'after' STOP RUN."));
    let sub = |name: &str, use_it: &str| program(name, "", "01 X PIC S9(5) COMP-5.", " USING BY VALUE X", &format!("{use_it} GOBACK."));
    let text = "B is passed BY VALUE, but is not described as the parameter X";
    for (i, use_it) in ["DISPLAY 'sub'", "DISPLAY X"].into_iter().enumerate() {
        let group = [main(&format!("VALM{i}"), &format!("CALL 'VALS{i}' USING BY VALUE B")), sub(&format!("VALS{i}"), use_it)];
        ends_with(&format!("by-value-{i}"), &group, Dialect::MicroFocus, "in\n", text);
        let group = [main(&format!("VALN{i}"), &format!("MOVE 'VALT{i}' TO NAM CALL NAM USING BY VALUE B")), sub(&format!("VALT{i}"), use_it)];
        ends_with(&format!("by-value-item-{i}"), &group, Dialect::MicroFocus, "in\n", text);
        let group = [main(&format!("VALE{i}"), &format!("CALL 'VALF{i}' USING BY VALUE B ON EXCEPTION DISPLAY 'none' END-CALL")), sub(&format!("VALF{i}"), use_it)];
        ends_with(&format!("by-value-exception-{i}"), &group, Dialect::MicroFocus, "in\n", text);
        // Their ways are not the same: BY VALUE and BY REFERENCE.
        let group = [main(&format!("VALA{i}"), &format!("CALL 'VALB{i}' USING B")), sub(&format!("VALB{i}"), use_it)];
        ends_with(&format!("by-reference-{i}"), &group, Dialect::MicroFocus, "in\n", &format!("B is passed BY REFERENCE or BY CONTENT, but VALB{i} has the parameter X BY VALUE"));
        let group = [main(&format!("VALC{i}"), &format!("MOVE 'VALD{i}' TO NAM CALL NAM USING BY VALUE B")), sub(&format!("VALD{i}"), use_it).replacen("BY VALUE X", "X", 1)];
        ends_with(&format!("by-value-reference-{i}"), &group, Dialect::MicroFocus, "in\n", &format!("B is passed BY VALUE, but VALD{i} has the parameter X BY REFERENCE"));
        let group = vec![main(&format!("VALI{i}"), &format!("IF K = 2 CALL 'VALJ{i}' USING BY VALUE B END-IF")), sub(&format!("VALJ{i}"), use_it)];
        assert_eq!(interpreted_by(&group, Dialect::MicroFocus), "in\nafter\n");
        check_groups_by(&format!("by-value-not-executed-{i}"), &[group], &[], Dialect::MicroFocus);
    }
}

/// For IBM what a program returns is moved where it goes back, so an item which it did not set, whose bytes are no number, ends the run
/// at its GOBACK (Enterprise COBOL 6.5 Language Reference, CALL, RETURNING phrase, p. 332).
#[test]
fn returning_an_item_which_was_not_set() {
    let main = |name: &str, item: &str| program(name, &format!("01 R {item}."), "", "", &format!("DISPLAY 'in'\nCALL '{name}S' RETURNING R\nDISPLAY 'after' STOP RUN."));
    let sub = |name: &str, item: &str, statements: &str| program(&format!("{name}S"), "", &format!("01 L {item}."), " RETURNING L", statements);
    for (i, (item, statements, line, bytes)) in [
        ("PIC 9(4)", "IF W = 'other' MOVE 1 TO L END-IF\nGOBACK.", 11, "00000000"),
        ("PIC S9(3) COMP-3", "IF W = 'other' MOVE 1 TO L END-IF\nGOBACK.", 11, "0000"),
    ].into_iter().enumerate() {
        let name = format!("UNSET{i}");
        let group = [main(&name, item), sub(&name, item, statements)];
        ends_with(&format!("unset-{i}"), &group, Dialect::Ibm, "in\n", &format!("source1.cbl:{line}:1: L does not have a valid number in it, but X\"{bytes}\""));
    }
    // One which no statement sets: Java refuses the program before anything runs.
    let group = [main("UNSETN", "PIC 9(4)"), sub("UNSETN", "PIC 9(4)", "GOBACK.")];
    assert_eq!(interpreted_by(&group, Dialect::Ibm), "in\nFAILED");
    let errors = translated_together(&group, Dialect::Ibm).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["not supported in Java: CALL with RETURNING of UNSETNS, which does not set what it returns"]);
    // One which was set comes back.
    let groups = [("SETA", "PIC S9(4) COMP", "MOVE 5 TO L GOBACK."), ("SETB", "PIC 9(4)", "MOVE 7 TO L GOBACK.")].map(|(name, item, statements)| vec![main(name, item), sub(name, item, statements)]);
    for group in &groups {
        assert_eq!(interpreted_by(group, Dialect::Ibm), "in\nafter\n");
    }
    check_groups_by("unset-not", &groups, &[], Dialect::Ibm);
}

/// The numbers of LINAGE are read by OPEN OUTPUT and by a WRITE which goes to the next page (HRLHLHPDF40E), in the order LINAGE, FOOTING,
/// TOP, BOTTOM: the first which is no number ends the run. A WRITE to a file which is not open has status 48, as no page begins.
#[test]
fn linage_without_a_valid_number_hrlhlhpdf40e() {
    let source = |name: &str, statements: &str| {
        with_files(name, &format!("SELECT F ASSIGN TO '{}/linage-{name}' FILE STATUS S.", env!("CARGO_TARGET_TMPDIR")), "FD F LINAGE IS A LINES WITH FOOTING AT B LINES AT TOP C LINES AT BOTTOM D.\n01 R PIC X(4).", "01 A PIC 99.\n01 B PIC 99.\n01 C PIC 99.\n01 D PIC 99.\n01 S PIC XX.\n01 X PIC XX VALUE 'ab'.\n01 XN REDEFINES X PIC 99.", statements)
    };
    for (i, (statements, name)) in [
        ("DISPLAY 'in' OPEN OUTPUT F. STOP RUN.", "A"),
        ("DISPLAY 'in' MOVE 9 TO A. OPEN OUTPUT F. STOP RUN.", "B"),
        ("DISPLAY 'in' MOVE 9 TO A B. OPEN OUTPUT F. STOP RUN.", "C"),
        ("DISPLAY 'in' MOVE 9 TO A B. MOVE 0 TO C. OPEN OUTPUT F. STOP RUN.", "D"),
    ].into_iter().enumerate() {
        ends_with_texts(&format!("linage-{i}"), &[source(&format!("LINAGE{i}"), statements)], Dialect::Ibm, "in\n", &format!("{name} does not have a valid number in it"), "is not a number");
    }
    let of_xn = |name: &str, statements: &str| source(name, statements).replace("LINAGE IS A", "LINAGE IS XN");
    let opened = "MOVE '03' TO X. MOVE 2 TO B. MOVE 0 TO C D. OPEN OUTPUT F. MOVE 'ab' TO X. WRITE R. WRITE R. DISPLAY 'in' S.";
    for (i, turns) in ["WRITE R", "WRITE R AFTER ADVANCING PAGE", "WRITE R AFTER ADVANCING B LINES"].into_iter().enumerate() {
        let program = of_xn(&format!("LINAGEN{i}"), &format!("{opened} {turns}. DISPLAY 'on'. STOP RUN."));
        ends_with_texts(&format!("linage-next-{i}"), &[program], Dialect::Ibm, "in00\n", "XN does not have a valid number in it", "is not a number");
    }
    let goes_on = [source("LINAGENO", "WRITE R. DISPLAY S. STOP RUN."), of_xn("LINAGEON", &format!("{opened} WRITE R AFTER ADVANCING 0 LINES. DISPLAY S. CLOSE F. STOP RUN."))];
    for (program, shown) in goes_on.iter().zip(["48\n", "in00\n00\n"]) {
        assert_eq!(interpreted_by(&[program.clone()], Dialect::Ibm), shown);
    }
    check_groups_by("linage-stays", &goes_on.map(|p| vec![p]), &[], Dialect::Ibm);
}

/// USE FOR DEBUGGING which is wrong is refused before anything is executed, with the words of `cobaltite run`, though Java leaves out
/// the sections which are right (Enterprise COBOL 6.5 Language Reference, DEBUGGING declarative).
#[test]
fn use_for_debugging_which_is_wrong() {
    let source = |on: &str, statements: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. DEBUGS.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\nPROCEDURE DIVISION.\nDECLARATIVES.\nDS SECTION. USE FOR DEBUGGING ON {on}.\nD1. DISPLAY 'debug'.\nEND DECLARATIVES.\n{statements}\n")
    };
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        for (on, statements, text) in [
            ("M1 M1", "M1. STOP RUN.", "there are several USE FOR DEBUGGING for M1"),
            ("D1", "M1. STOP RUN.", "D1 is in a section for debugging itself"),
            ("M1", "M1. PERFORM D1.", "as it is in a section with USE FOR DEBUGGING"),
        ] {
            let source = source(on, statements);
            let ours = cobaltite_ir::lower(&model_by(&source, dialect), cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).expect_err(on);
            let ours: Vec<String> = ours.into_iter().map(|e| e.text).collect();
            assert!(ours.iter().any(|e| e.contains(text)), "{ours:?}");
            assert_eq!(translated_together(&[source], dialect).map(|_| ()).expect_err(on), ours);
        }
        check_groups_by("debugging-left-out", &[vec![source("M1", "M1. DISPLAY 'in'. STOP RUN.")]], &[], dialect);
    }
}

/// Of two errors in one statement both tell the one which `cobaltite run` finds first: a place, with its subscripts, before the next one, and
/// a number when it is read (HRLHLHPDF620S001).
#[test]
fn first_of_two_errors_with_a_parameter_hrlhlhpdf620s001() {
    let data = "01 G.\n 02 E PIC 9 OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 0.\n01 X PIC XX VALUE 'ab'.\n01 XN REDEFINES X PIC 99.\n01 Y PIC 99.";
    let missing = "is used, but the program was called without it";
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        for (i, (statement, text)) in [
            ("MOVE E(I) TO T", "a subscript of E is 0"),
            ("IF E(I) = T DISPLAY 'x' END-IF", "a subscript of E is 0"),
            ("IF E(I) = N DISPLAY 'x' END-IF", "a subscript of E is 0"),
            ("IF E(I) + N = 1 DISPLAY 'x' END-IF", "a subscript of E is 0"),
            ("ADD E(I) TO Q", "a subscript of E is 0"),
            ("DISPLAY E(I) T", "a subscript of E is 0"),
            ("EVALUATE E(I) + N WHEN 1 DISPLAY 'a' WHEN 2 DISPLAY 'b' WHEN OTHER DISPLAY 'o' END-EVALUATE", "a subscript of E is 0"),
            ("MOVE W(I:1) TO T", "W"),
            ("ADD XN TO Q", "XN does not have a valid number in it"),
            ("MOVE XN TO Y Q", "XN does not have a valid number in it"),
            // The other order.
            ("MOVE XN TO Q", "Q is used"),
            ("MOVE T TO E(I)", "T is used"),
            ("IF T = E(I) DISPLAY 'x' END-IF", "T is used"),
            ("DISPLAY T E(I)", "T is used"),
        ].into_iter().enumerate() {
            // For Micro Focus the characters of XN count as digits (HRCDRHCDIR8T).
            if dialect == Dialect::MicroFocus && text.starts_with("XN") {
                continue;
            }
            let what = format!("first-of-two-{d}-{i}");
            // The first program, and one which is called without arguments.
            let first = vec![program(&format!("TWO{d}{i}"), data, LINKAGE, " USING N T Q", &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' GOBACK."))];
            let called = vec![
                program(&format!("TWOM{d}{i}"), "", "", "", &format!("CALL 'TWOS{d}{i}' STOP RUN.")),
                program(&format!("TWOS{d}{i}"), data, LINKAGE, " USING N T Q", &format!("DISPLAY 'in'\n{statement}\nDISPLAY 'after' GOBACK.")),
            ];
            for (n, group) in [first, called].into_iter().enumerate() {
                let ours = interpreted_failure(&group, dialect);
                assert!(ours.contains(text) && ours.contains(missing) == text.ends_with("is used"), "{statement}: {ours}");
                assert_eq!(interpreted_by(&group, dialect), "in\nFAILED", "{statement}");
                check_groups_by(&format!("{what}-{n}"), &[group.clone()], &[], dialect);
                let theirs = java_failures(&format!("{what}-{n}-text"), &[group], dialect);
                match text.ends_with("is used") {
                    true => assert!(theirs.contains(&format!("{} {missing}", text.trim_end_matches(" is used"))), "{statement}: {theirs}"),
                    false => assert!(!theirs.contains(missing), "{statement}: {theirs}"),
                }
            }
        }
    }
}

/// How many occurrences a group has (HRLHLHPDF40F) is found before a part of it which can end behind it (HRLHLHEXAM04): a count which is no
/// number is told, and not that the argument is too short. CALLS-1387.
#[test]
fn occurrences_before_a_part_behind_the_argument_hrlhlhpdf40f_hrlhlhexam04() {
    let called = |part: &str| program("BEHINDS", "", "01 L.\n 03 C PIC 9.\n 03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON C.", " USING L", &format!("DISPLAY 'in' DISPLAY L{part} GOBACK."));
    let main = |value: &str| program("BEHINDM", &format!("01 R PIC XX VALUE '{value}'."), "", "", "CALL 'BEHINDS' USING R STOP RUN.");
    let is_no_number = ("C does not have a valid number in it", "is not a number");
    ends_with_texts("behind-count", &[main("bx"), called("(5:4)")], Dialect::MicroFocus, "in\n", is_no_number.0, is_no_number.1);
    ends_with("behind-end", &[main("1x"), called("(5:4)")], Dialect::MicroFocus, "in\n", "L goes up to byte 8, but the program was called with something of 2 bytes");
    assert_eq!(interpreted_by(&[main("1x"), called("(2:1)")], Dialect::MicroFocus), "in\nx\n");
    check_groups_by("behind-within", &[vec![main("1x"), called("(2:1)")]], &[], Dialect::MicroFocus);
}

/// A subscript which the statement itself sets is looked at when its receiver has its turn, so that only the missing parameter is told
/// (HRLHLHPDF620S001), as docs/using/calls.md has it.
#[test]
fn subscript_which_the_statement_sets_before_a_parameter_hrlhlhpdf620s001() {
    let data = "01 G.\n 02 E PIC 9 OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 0.";
    let source = program("SETSFIRST", data, "01 T PIC XX.", " USING T", "DISPLAY 'in'\nMOVE 1 TO I E(I) T\nDISPLAY 'after' GOBACK.");
    ends_with_texts("sets-first", &[source], Dialect::MicroFocus, "in\n", "T is used, but the program was called without it", "T is used, but the program was called without it");
}

/// The arguments of a CALL are looked at in their order: a subscript before an argument which does not fit, and one after it not
/// (HRLHLHPDF804).
#[test]
fn first_of_two_errors_of_a_call_hrlhlhpdf804() {
    let data = "01 G.\n 02 E PIC 9 OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 0.\n01 B PIC S9(4) COMP VALUE 3.\n01 NAM PIC X(8).";
    let not = "B is passed BY VALUE, but is not described as the parameter X";
    for (d, dialect) in DIALECTS.into_iter().enumerate() {
        for (i, (using, header, text, in_java)) in [
            ("E(I) BY VALUE B", "P BY VALUE X", "a subscript of E is 0", "out of bounds"),
            ("BY CONTENT E(I) BY VALUE B", "P BY VALUE X", "a subscript of E is 0", "a subscript of E is 0"),
            ("BY VALUE B BY REFERENCE E(I)", "BY VALUE X BY REFERENCE P", not, not),
            // The copies are made before all of them.
            ("BY VALUE B BY CONTENT E(I)", "BY VALUE X BY REFERENCE P", "a subscript of E is 0", "a subscript of E is 0"),
        ].into_iter().enumerate() {
            let sub = program(&format!("ORDS{d}{i}"), "", "01 P PIC 9.\n01 X PIC S9(5) COMP-5.", &format!(" USING {header}"), "DISPLAY 'sub' GOBACK.");
            for (n, call) in [format!("CALL 'ORDS{d}{i}'"), format!("MOVE 'ORDS{d}{i}' TO NAM CALL NAM")].into_iter().enumerate() {
                let main = program(&format!("ORDM{d}{i}{n}"), data, "", "", &format!("DISPLAY 'in'\n{call} USING {using}\nDISPLAY 'after' STOP RUN."));
                ends_with_texts(&format!("order-{d}-{i}-{n}"), &[main, sub.clone()], dialect, "in\n", text, in_java);
            }
        }
    }
    // IBM: a parameter which the first program was not given, after an argument which does not fit, and before it.
    let sub = |name: &str, header: &str| program(name, "", "01 P PIC XX.\n01 X PIC S9(5) COMP-5.", &format!(" USING {header}"), "DISPLAY 'sub' GOBACK.");
    for (i, (using, header, text)) in [
        ("BY VALUE B BY REFERENCE T", "BY VALUE X BY REFERENCE P", not),
        ("T BY VALUE B", "P BY VALUE X", "T is used, but the program was called without it"),
    ].into_iter().enumerate() {
        let main = program(&format!("ORDT{i}"), data, "01 T PIC XX.", " USING T", &format!("DISPLAY 'in'\nCALL 'ORDU{i}' USING {using}\nDISPLAY 'after' GOBACK."));
        ends_with(&format!("order-missing-{i}"), &[main, sub(&format!("ORDU{i}"), header)], Dialect::Ibm, "in\n", text);
    }
}

/// READ INTO, whose phrase is not done at the end of the file, and a contained program which is not called use no parameter
/// (HRLHLHPDF620S001).
#[test]
fn first_program_whose_parameter_a_read_or_a_contained_program_uses_hrlhlhpdf620s001() {
    let file = format!("SELECT OPTIONAL F ASSIGN TO '{}/read-into-first'.", env!("CARGO_TARGET_TMPDIR"));
    let read = with_files("READFIRST", &file, "FD F.\n01 R PIC XX.", "", "DISPLAY 'in' OPEN INPUT F READ F INTO T AT END DISPLAY 'end' END-READ CLOSE F GOBACK.");
    let read = read.replacen("PROCEDURE DIVISION.", "LINKAGE SECTION.\n01 T PIC XX.\nPROCEDURE DIVISION USING T.", 1);
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNERFIRST.\nPROCEDURE DIVISION.\nIF T = 'ab' DISPLAY 'ab' END-IF GOBACK.\nEND PROGRAM INNERFIRST.\n";
    let outer = program("OUTERFIRST", "", "01 T GLOBAL PIC XX.", " USING T", "DISPLAY 'in' IF W = 'other' CALL 'INNERFIRST' END-IF DISPLAY 'end' GOBACK.")
        .replacen("END PROGRAM OUTERFIRST.", &format!("{inner}END PROGRAM OUTERFIRST."), 1);
    for (what, source) in [("read-into", read), ("contained", outer)] {
        assert_eq!(interpreted_by(std::slice::from_ref(&source), Dialect::MicroFocus), "in\nend\n", "{what}");
        check_groups_by(&format!("first-{what}"), &[vec![source]], &[], Dialect::MicroFocus);
    }
}

/// EXIT PROGRAM GIVING of the first program goes on and reads nothing (HRLHLHPDF907), so a parameter there is not missed.
#[test]
fn exit_program_giving_a_parameter_in_the_first_program_hrlhlhpdf907() {
    let source = program("GIVEFIRST", "", "01 L PIC S9(9) COMP-5.", " USING L", "DISPLAY 'in' EXIT PROGRAM GIVING L. DISPLAY 'after' STOP RUN.");
    assert_eq!(interpreted_by(std::slice::from_ref(&source), Dialect::MicroFocus), "in\nafter\n");
    check_groups_by("giving-first", &[vec![source]], &[], Dialect::MicroFocus);
}

/// For IBM RETURNING of national digits which the program never sets (Enterprise COBOL 6.5 Language Reference, p. 332).
#[test]
fn returning_national_digits_which_were_not_set() {
    let item = "PIC 9(4) USAGE NATIONAL";
    let group = [
        program("NATM", &format!("01 R {item}."), "", "", "DISPLAY 'in'\nCALL 'NATS' RETURNING R\nDISPLAY 'after' STOP RUN."),
        program("NATS", "", &format!("01 L {item}."), " RETURNING L", "GOBACK."),
    ];
    assert_eq!(interpreted_by(&group, Dialect::Ibm), "in\nFAILED");
    assert!(interpreted_failure(&group, Dialect::Ibm).contains("L does not have a valid number in it"));
    match translated_together(&group, Dialect::Ibm) {
        // A number with USAGE NATIONAL has no Java type: refused before anything runs.
        Err(errors) => assert!(errors.iter().all(|e| e.starts_with("not supported in Java: ")), "{errors:?}"),
        Ok(_) => ends_with("unset-national", &group, Dialect::Ibm, "in\n", "L does not have a valid number in it"),
    }
}

/// Beside a class of the class library which can call programs (entryCallback, clentr09) the number of arguments is not known when it
/// calls the first program: Java refuses the start if that uses a parameter; the interpreter executes the program (HRLHLHPDF620S001).
#[test]
fn first_program_with_parameters_beside_callbacks_hrlhlhpdf620s001_clentr09() {
    let source = program("BACKFIRST", "01 E OBJECT REFERENCE.", "01 T PIC XX.", " USING T", "DISPLAY 'in' INVOKE entryCallback 'new' USING 'BACKFIRST' RETURNING E IF W = 'other' DISPLAY T END-IF DISPLAY 'end' GOBACK.")
        .replacen("DATA DIVISION.", "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    entryCallback IS CLASS 'entrycll'.\nDATA DIVISION.", 1);
    assert_eq!(interpreted_by(std::slice::from_ref(&source), Dialect::MicroFocus), "in\nend\n");
    let shown = java_shown("first-callbacks", &[vec![source]], Dialect::MicroFocus).concat();
    assert!(shown.contains("not supported in Java: T, which the program was called without, is used, and the class library can call programs too") && !shown.contains("in\n"), "{shown}");
}

/// The first program which is called by itself and is RECURSIVE: the interpreter starts it without arguments, and Java has `main` for
/// it and does the same. Called by a program after it: the interpreter starts it without arguments; Java writes no `main` for it, not
/// yet (HRLHLHPDF620S001).
#[test]
fn first_program_which_is_called_has_no_main_hrlhlhpdf620s001() {
    let missing = "T is used, but the program was called without it";
    let again = program("AGAINFIRST RECURSIVE", "01 A PIC XX VALUE 'zz'.\n01 K PIC 9 VALUE 0.", "01 T PIC XX.", " USING T", "DISPLAY 'in' IF K = 0 MOVE 1 TO K CALL 'AGAINFIRST' USING A END-IF DISPLAY T GOBACK.")
        .replace("END PROGRAM AGAINFIRST RECURSIVE.", "END PROGRAM AGAINFIRST.");
    ends_with("first-called-by-itself", &[again], Dialect::Ibm, "in\nin\nzz\n", missing);
    let first = program("CALLEDFIRST", "", "01 T PIC XX.", " USING T", "DISPLAY 'in' MOVE 'ab' TO T DISPLAY T GOBACK.");
    let second = program("CALLSFIRST", "01 A PIC XX.", "", "", "CALL 'CALLEDFIRST' USING A STOP RUN.");
    let group = [first, second];
    assert_eq!(interpreted_by(&group, Dialect::Ibm), "in\nFAILED");
    assert!(interpreted_failure(&group, Dialect::Ibm).contains(missing));
    let classes = translated_together(&group, Dialect::Ibm).unwrap();
    assert!(!classes[0].source.contains("public static void main("), "{}", classes[0].source);
}

/// RETURNING which does not fit, in a CALL which is not executed: the interpreter goes on, Java refuses the program, not yet
/// (Enterprise COBOL 6.5 Language Reference, p. 332; HRLHLHPDF804).
#[test]
fn returning_which_does_not_fit_in_a_call_not_executed_hrlhlhpdf804() {
    for dialect in DIALECTS {
        let group = [
            program("NOTRUN", "01 R PIC X(4).", "", "", "DISPLAY 'in' IF W = 'other' CALL 'NOTRUNS' RETURNING R END-IF DISPLAY 'after' STOP RUN."),
            program("NOTRUNS", "", "01 L PIC X(6).", " RETURNING L", "MOVE 'abc' TO L GOBACK."),
        ];
        assert_eq!(interpreted_by(&group, dialect), "in\nafter\n");
        let errors = translated_together(&group, dialect).map(|_| ()).unwrap_err();
        assert_eq!(errors, ["not supported in Java: CALL of NOTRUNS with BY VALUE or RETURNING where its header has something else"]);
    }
}

/// [MF] A part of a LINKAGE item as an argument is the storage from there on. Where that is shorter than the parameter, Java stops at
/// the CALL, and run where the program uses what is not there (HRLHLHCLANU045F005, HRLHLHDPF602).
#[test]
fn part_of_linkage_item_shorter_than_the_parameter_hrlhlhclanu045f005_hrlhlhdpf602() {
    let main = program("PARTA", "01 N PIC 9(4) COMP-5 VALUE 3.", "", "", "CALL 'PARTB' USING W N GOBACK.");
    let passes = program("PARTB", "", "01 L PIC X.\n01 N PIC 9(4) COMP-5.", " USING L N", "DISPLAY 'in' CALL 'PARTC' USING L(2:N) GOBACK.");
    let uses = program("PARTC", "", "01 K PIC X(20).", " USING K", "DISPLAY K GOBACK.");
    let there = "but the program was called with something of 3 bytes";
    let in_java = "not supported in Java: CALL with a part of an item after which there are only 3 bytes, for a parameter of 20";
    ends_with_texts("part-shorter", &[main, passes, uses], Dialect::MicroFocus, "in\n", there, in_java);
}
