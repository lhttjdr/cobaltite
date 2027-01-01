//! Programs by the rules of Micro Focus, which have to do the same in Java as in the
//! interpreter.

mod common;
#[path = "../../cobaltite-interp/tests/unix_names/mod.rs"]
mod unix_names;

use common::{check_groups_by, interpreted_by, source, translated_together, with_files};
use cobaltite_semantics::Dialect;

fn check(what: &str, data: &str, procedure: &str) {
    check_groups_by(what, &[vec![source("MFPROG", data, procedure)]], &[], Dialect::MicroFocus);
}

/// `f` with the rules of Micro Focus on UNIX, for programs with line sequential files: their lines end by the
/// platform, and are not read or written without it (BKFHFHORGSS005).
fn on_unix<T>(f: impl FnOnce() -> T) -> T {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    common::with_rules(rules, f)
}

/// Data without a VALUE is spaces, also in numbers (run.data-without-value = "spaces").
#[test]
fn data_without_value() {
    let data = "01 G.\n   05 T PIC X(3).\n   05 N PIC 9(3).\n01 H PIC X(4).\n01 K PIC 9(2) COMP-3.";
    check("mf-spaces", data, "DISPLAY '[' G ']' '[' H ']'. MOVE 12 TO N. DISPLAY '[' G ']'. MOVE 5 TO K. DISPLAY K. STOP RUN.");
}

/// ARITHMETIC"MF": exact sums and products, with at most 40 digits from the first one which
/// is not zero, also in quotients (run.arithmetic = "40-digits").
#[test]
fn forty_digits() {
    let data = "01 A PIC S9(18) VALUE 123456789012345678.\n01 B PIC S9(18) VALUE -987654321098765432.\n\
                01 C PIC S9(3)V9(4) VALUE 7.25.\n01 Q PIC S9(5)V9(8).\n01 R PIC S9(18).\n01 X PIC S9(30)V9(8).\n\
                01 S PIC S9(4).\n01 M PIC S9(4).\n01 E PIC -9(18).9(8).";
    let procedure = "COMPUTE Q = 1 / 3. DISPLAY Q. COMPUTE Q ROUNDED = 2 / 3. DISPLAY Q. \
                     COMPUTE Q = C / 7 * 3. DISPLAY Q. COMPUTE X = A * B / 1000000000000. MOVE X TO E. DISPLAY E. \
                     COMPUTE R = A * B / A. DISPLAY R. COMPUTE X = (A * B * C) / (B * 3). MOVE X TO E. DISPLAY E. \
                     COMPUTE R = A * B ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY R END-COMPUTE. \
                     COMPUTE R = A + B - C * 4. DISPLAY R. \
                     DIVIDE 100 BY 7 GIVING S REMAINDER M. DISPLAY S ' ' M. \
                     DIVIDE C BY 3 GIVING S ROUNDED REMAINDER M. DISPLAY S ' ' M. \
                     COMPUTE Q = FUNCTION MOD(-11, 4) + FUNCTION REM(-11, 4). DISPLAY Q. \
                     COMPUTE X = FUNCTION SUM(A B C) / 9. MOVE X TO E. DISPLAY E. \
                     IF A * B / 7 > B THEN DISPLAY 'GREATER' ELSE DISPLAY 'NOT' END-IF. \
                     COMPUTE X = A * A / 7. MOVE X TO E. DISPLAY E. \
                     COMPUTE X = A * B * A / B / A. MOVE X TO E. DISPLAY E. \
                     COMPUTE X ROUNDED = A * B * A * B / (A * B * A). MOVE X TO E. DISPLAY E. \
                     IF A * A / 7 = 2177330088534894690990322417094.40 THEN DISPLAY 'CUT' ELSE DISPLAY 'ALL' END-IF. \
                     STOP RUN.";
    check("mf-forty", data, procedure);
}

/// DISPLAY of numbers by the rules of Micro Focus (run.display-numbers = "micro-focus"): the
/// digits, with a sign after them, or before them if it is leading.
#[test]
fn display_of_numbers() {
    let data = "01 Z1 PIC S9(3) VALUE -12.\n01 Z2 PIC 9(3)V99 VALUE 4.5.\n01 Z3 PIC S9(3) SIGN LEADING SEPARATE VALUE -7.\n\
                01 Z4 PIC S9(3) SIGN TRAILING SEPARATE VALUE 8.\n\
                01 B1 PIC S9(4) COMP VALUE -1234.\n01 B2 PIC 9(3) COMP-5 VALUE 999.\n01 B3 PIC S9(9) COMP-5 VALUE -5.\n\
                01 B4 PIC 9(2) COMP-X VALUE 77.\n01 P1 PIC 9(5)V99 COMP-3 VALUE 123.45.\n01 P2 PIC 9(4) COMP-3 VALUE 12.";
    check("mf-display", data, "DISPLAY Z1 ' ' Z2 ' ' Z3 ' ' Z4. DISPLAY B1 ' ' B2 ' ' B3. DISPLAY P1 ' ' P2. \
                                ADD 1 TO B2. DISPLAY B2. STOP RUN.");
}

/// DISPLAY of numbers with P by the rules of Micro Focus: they are converted to USAGE DISPLAY, of
/// the size after the conversion (HRLHLHPDF80D), and P is no character position of them
/// (HRLHLHPDF40G), so only the digits which are stored are shown, without the zeros which P stands
/// for and without a point, with the sign as for other numbers; a zoned one which is no number is
/// shown as it is.
#[test]
fn display_of_numbers_with_p_hrlhlhpdf80d_hrlhlhpdf40g() {
    let data = "01 A PIC 99PPP VALUE 12000.\n01 B PIC S99PP VALUE -1200.\n01 C PIC VPP99 VALUE .00045.\n\
                01 D PIC SVPP9 SIGN TRAILING SEPARATE VALUE -.007.\n01 L PIC S9PP SIGN LEADING SEPARATE VALUE 300.\n\
                01 E PIC S9(3)PP COMP VALUE -12300.\n01 F PIC PP99 COMP-5 VALUE .0012.\n01 G PIC 9PP COMP-3 VALUE 300.\n\
                01 H PIC S99P COMP-5 VALUE -120.\n01 W PIC 99PPP.";
    check("mf-display-p", data, "DISPLAY A ' ' B ' ' C ' ' D ' ' L. DISPLAY E ' ' F ' ' G ' ' H. DISPLAY '[' W ']'. \
                                  ADD 5000 TO A. SUBTRACT 300 FROM B. MOVE 0.0009 TO C. MOVE 0 TO D. \
                                  COMPUTE E = E * 2. MOVE 0.0099 TO F. MOVE 900 TO G. \
                                  DISPLAY A ' ' B ' ' C ' ' D. DISPLAY E ' ' F ' ' G ' ' H. STOP RUN.");
}

/// [MF] COMP-5 keeps the whole result while it fits its bytes, also with more digits than its PICTURE
/// (gor1gbCfj_mv7KpGDb7mTQ, e_tGrNvvqQi1SuyfwFUsHw: 163); only ON SIZE ERROR goes by the PICTURE. A
/// value beyond the bytes is undefined (yaGIFm~isanvDJYFRzN45g): see `size_error_undefined_yagifm`.
#[test]
fn comp_5_keeps_its_bytes() {
    let data = "01 U1 PIC 9(3) COMP-5 VALUE 999.\n01 U2 PIC 9(4) COMP-5 VALUE 3.\n01 S1 PIC S9(4) COMP-5 VALUE 9999.\n\
                01 S2 PIC S9(9) COMP-5 VALUE 999999999.\n01 D1 PIC S9(3)V9 COMP-5 VALUE 12.5.\n01 N PIC S9(9) VALUE -2.";
    check("mf-comp-5", data, "ADD 7000 TO U1. DISPLAY U1. SUBTRACT 5 FROM U2. DISPLAY U2. \
                              MOVE N TO U2. DISPLAY U2. ADD 20000 TO S1. DISPLAY S1. ADD 1000000000 TO S2. DISPLAY S2. \
                              COMPUTE D1 = D1 * 100. DISPLAY D1. \
                              ADD 1 TO U1 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY U1 END-ADD. \
                              MOVE 999 TO U1. ADD 1 TO U1 ON SIZE ERROR DISPLAY 'SIZE ' U1 END-ADD. \
                              COMPUTE U2 = N * 3 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY U2 END-COMPUTE. \
                              STOP RUN.");
}

/// A program and those it calls, each with its WORKING-STORAGE, LINKAGE and header.
fn program(name: &str, data: &str, linkage: &str, header: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION {header}.\n{procedure}\nEND PROGRAM {name}.\n"
    )
}

/// TRUNC"ACU", which DIALECT"ACU" sets (GUID-04C1CFF2; the notes of Visual COBOL 12.0): a MOVE to COMP-5 cuts the number to the digits of the
/// picture. Java does it with a local variable, one for each statement, as `run` does it with a packed number: in a MOVE, one of a function, one with
/// CORRESPONDING, and twice in one paragraph. Without the directive the items keep the number of their bytes.
#[test]
fn moves_to_comp_5_with_trunc_acu_guid_04c1cff2() {
    let data = "01 C PIC 9(3) COMP-5 VALUE 1.\n01 GA.\n  05 G1 PIC 9(3) COMP-5.\n01 HA.\n  05 G1 PIC 9(5).\n01 E PIC -9(5).";
    let main = "MOVE 12345 TO G1 OF HA MOVE G1 OF HA TO C MOVE C TO E DISPLAY E MOVE FUNCTION ABS(-12678) TO C MOVE C TO E DISPLAY E \
                MOVE CORRESPONDING HA TO GA MOVE G1 OF GA TO E DISPLAY E STOP RUN.";
    let source = program("ACUMOVE", data, "", "", main);
    for (source, shown) in [(format!("$SET TRUNC\"ACU\"\n{source}"), " 00345\n 00678\n 00345\n"), (source, " 12345\n 12678\n 12345\n")] {
        assert_eq!(interpreted_by(std::slice::from_ref(&source), Dialect::MicroFocus), shown);
        check_groups_by("trunc-acu", &[vec![source]], &[], Dialect::MicroFocus);
    }
}

/// Packed numbers without a VALUE are spaces (run.data-without-value = 32, HRCDRHCDIR2L), also
/// those given to a CALL, in a group of LINKAGE and in a table: MOVE and COMPUTE store into them
/// without reading what was there, and a program which is called reads the bytes of its parameter
/// only where it reads the parameter, as in the interpreter.
#[test]
fn packed_without_value() {
    let data = "01 AMT PIC S9(7)V99 COMP-3.\n01 AMT2 PIC S9(7)V99 COMP-3.\n01 G.\n   05 G1 PIC S9(5) COMP-3.\n   05 G2 PIC 9(3)V9 COMP-3.\n\
                01 T.\n   05 E PIC S9(3) COMP-3 OCCURS 3.\n01 I PIC 9 VALUE 2.\n01 D PIC -9(7).99.";
    let main = "CALL 'SETAMT' USING AMT MOVE AMT TO D DISPLAY D CALL 'MAYBEAMT' USING AMT2 MOVE AMT2 TO D DISPLAY D CALL 'SETGRP' USING G MOVE G1 TO D DISPLAY D DISPLAY G2 \
                MOVE 7 TO E (I) COMPUTE E (1) = E (I) * 2 MOVE E (1) TO D DISPLAY D MOVE E (2) TO D DISPLAY D INITIALIZE T MOVE E (3) TO D DISPLAY D STOP RUN.";
    let group = vec![
        program("PACKED", data, "", "", main),
        program("SETAMT", "", "01 P PIC S9(7)V99 COMP-3.", "USING P", "MOVE 5000.00 TO P GOBACK."),
        // It can read it, on a path which is not taken.
        program("MAYBEAMT", "01 F PIC 9 VALUE 0.", "01 P PIC S9(7)V99 COMP-3.", "USING P", "IF F = 1 ADD 1 TO P END-IF MOVE 9 TO P GOBACK."),
        program("SETGRP", "", "01 L.\n   05 L1 PIC S9(5) COMP-3.\n   05 L2 PIC 9(3)V9 COMP-3.", "USING L",
                "MOVE -12 TO L1 COMPUTE L2 = 1.5 * 3 GOBACK."),
    ];
    check_groups_by("mf-packed-without-value", &[group], &[], Dialect::MicroFocus);
}

/// The examples of docs/using/returning.md do in Java what `cobaltite run` does, which shows what the page has (HRLHLHPDF804).
#[test]
fn examples_of_the_guide_on_values_given_back_hrlhlhpdf804() {
    let guide = include_str!("../../../docs/using/returning.md").replace('\r', "");
    let sources: Vec<String> = guide.split("```").filter_map(|b| b.strip_prefix("cobol\n")).map(|b| b.lines().map(|l| format!("{}\n", l.trim_start())).collect()).collect();
    // The last one ends with a message: `call_cases.rs` of cobaltite-cli runs it.
    assert_eq!(sources.len(), 4);
    for (n, source) in sources.into_iter().take(3).enumerate() {
        let shown = common::interpreted_by(&[source.clone()], Dialect::MicroFocus);
        assert!(guide.contains(&format!("`{}`", shown.trim_end())), "{shown}");
        check_groups_by(&format!("mf-returning-guide-{n}"), &[vec![source]], &[], Dialect::MicroFocus);
    }
}

/// HRLHLHPDF804, HRLHLHPDF907: RETURN-CODE after a CALL without GIVING gets what the program gave back as by a MOVE, here integers
/// of any usage. What is no integer is in `given_back_without_giving_of_the_call_hrlhlhpdf804`.
#[test]
fn given_back_to_return_code_hrlhlhpdf804_hrlhlhpdf907() {
    let sources = |data: &str, procedure: &str| {
        let main = program("RM", "01 N PIC 9 VALUE 2.\n01 E PIC -9(10).", "", "", "CALL 'RS' USING N MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.");
        vec![main + &program("RS", data, "01 N PIC 9.", " USING N", procedure)]
    };
    let groups: Vec<(Vec<String>, i64)> = [
        ("01 I PIC S9(9) COMP VALUE -300.", "GOBACK GIVING I.", -300),
        ("01 I PIC X(4) COMP-X VALUE 301.", "GOBACK GIVING I.", 301),
        ("01 I PIC 9(4) VALUE 42.", "GOBACK GIVING I.", 42),
        ("01 I PIC S9(3) SIGN LEADING SEPARATE VALUE -43.", "GOBACK GIVING I.", -43),
        ("01 I PIC S9(7) COMP-3 VALUE -1234567.", "GOBACK GIVING I.", -1234567),
        ("01 I PIC S9(9) COMP-5 VALUE -47.", "EXIT PROGRAM GIVING I.", -47),
        ("01 G.\n   05 T PIC S9(9) COMP OCCURS 3.", "MOVE 48 TO T(2) GOBACK GIVING T(N).", 48),
        ("01 I PIC S9(9) COMP VALUE 49.\n01 D PIC 9(4) VALUE 50.", "IF N = 1 GOBACK GIVING I ELSE GOBACK GIVING D.", 50),
    ]
    .into_iter()
    .map(|(data, procedure, n)| (sources(data, procedure), n))
    .collect();
    for (group, n) in &groups {
        assert_eq!(common::interpreted_by(group, Dialect::MicroFocus), format!("{}{:010}\n", if *n < 0 { '-' } else { ' ' }, n.abs()));
    }
    let groups: Vec<Vec<String>> = groups.into_iter().map(|(g, _)| g).collect();
    for (k, group) in groups.into_iter().enumerate() {
        check_groups_by(&format!("mf-given-return-code-{k}"), &[group], &[], Dialect::MicroFocus);
    }
}

/// HRLHLHPDF804, HRLHLHPDF907: GIVING of GOBACK and EXIT PROGRAM puts a number into the
/// system area, which the program which called gets after GIVING or RETURNING of its CALL, or
/// else in its RETURN-CODE. A program which gives nothing puts its RETURN-CODE there.
#[test]
fn giving() {
    let data = "01 R PIC S9(9) COMP-5.\n01 U PIC 9(9) COMP-5.\n01 E PIC -9(10).";
    let main = "MOVE 3 TO RETURN-CODE EXIT PROGRAM GIVING 5 MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVEITEM' USING BY VALUE -5 RETURNING R MOVE R TO E DISPLAY E MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVEITEM' USING BY VALUE 7 MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVEITEM' USING BY VALUE -9 GIVING U MOVE U TO E DISPLAY E \
                CALL 'GIVENUM' GIVING R MOVE R TO E DISPLAY E \
                CALL 'GIVERC' RETURNING R MOVE R TO E DISPLAY E CALL 'GIVERC' MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'MAYBE' USING BY VALUE 1 GIVING R MOVE R TO E DISPLAY E \
                CALL 'MAYBE' USING BY VALUE 0 GIVING R MOVE R TO E DISPLAY E \
                CALL 'MAYBE' USING BY VALUE 2 MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'MAYBE' USING BY VALUE 0 MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'INNER' RETURNING R MOVE R TO E DISPLAY E MOVE RETURN-CODE TO E DISPLAY E \
                MOVE 0 TO RETURN-CODE STOP RUN.";
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\nGOBACK GIVING 42.\nEND PROGRAM INNER.\n";
    let first = program("M", data, "", "", main).replace("END PROGRAM M.\n", &format!("{inner}END PROGRAM M.\n"));
    let one = "01 L PIC S9(9) COMP-5.";
    let group = vec![
        first,
        program("GIVEITEM", "", one, "USING BY VALUE L", "ADD 1 TO L GOBACK GIVING L."),
        program("GIVENUM", "", "", "", "GOBACK GIVING 5."),
        program("GIVERC", "", "", "", "MOVE 6 TO RETURN-CODE GOBACK."),
        // Once with GIVING, then without it: then it is the RETURN-CODE again.
        program("MAYBE", "", one, "USING BY VALUE L", "MOVE 8 TO RETURN-CODE IF L > 0 EXIT PROGRAM GIVING L END-IF GOBACK."),
    ];
    check_groups_by("mf-giving", &[group], &[], Dialect::MicroFocus);
}

/// GIVING of EXIT PROGRAM takes an identifier with its qualifiers and subscripts, as that of
/// GOBACK (EXIT, format 4, HRLHLHPDF907; GOBACK, HRLHLHPDF908). G and H have items of the same names, so the
/// qualifier decides which one is given.
#[test]
fn exit_program_gives_a_qualified_item_hrlhlhpdf907() {
    let data = "01 E PIC -9(10).";
    let items = "01 I PIC 9 VALUE 3.\n\
                 01 G.\n   05 A PIC S9(9) COMP-5 VALUE 11.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 12.\n\
                 01 H.\n   05 A PIC S9(9) COMP-5 VALUE -21.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 22.";
    let operands = ["A OF G", "A IN H", "T OF H(2)", "T OF G(I)"];
    let numbers = [11, -21, 22, 33];
    let calls: String = (0..operands.len()).map(|n| format!("CALL 'XQ{n}' MOVE RETURN-CODE TO E DISPLAY E ")).collect();
    let mut group = vec![program("XQM", data, "", "", &format!("{calls}MOVE 0 TO RETURN-CODE STOP RUN."))];
    for (n, operand) in operands.iter().enumerate() {
        group.push(program(&format!("XQ{n}"), items, "", "", &format!("MOVE 33 TO T OF G(3) EXIT PROGRAM GIVING {operand}.")));
    }
    let expected: String = numbers.iter().map(|n: &i32| format!("{}{:010}\n", if *n < 0 { '-' } else { ' ' }, n.abs())).collect();
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected);
    check_groups_by("mf-exit-giving-qualified", &[group], &[], Dialect::MicroFocus);
}

/// HRLHLHPDF907, format 4: EXIT PROGRAM in a program which is not under the control of another one goes on with the next
/// statement, so nothing of its GIVING is evaluated: a wrong subscript is no error there. In a program which was called it is.
/// A constant-name (level 78) is an integer.
#[test]
fn exit_program_giving_without_a_caller_hrlhlhpdf907() {
    let data = "01 I PIC 9 VALUE 9.\n01 G.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 12.\n01 E PIC -9(4).\n78 K VALUE 42.";
    let sub = |name: &str, operand: &str| program(name, data, "", "", &format!("MOVE 2 TO I EXIT PROGRAM GIVING {operand}."));
    let main = "EXIT PROGRAM GIVING T(I) DISPLAY 'ON' EXIT PROGRAM GIVING T OF G(I) DISPLAY 'ON' EXIT PROGRAM GIVING K DISPLAY 'ON' \
                CALL 'XNA' MOVE RETURN-CODE TO E DISPLAY E CALL 'XNB' MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.";
    let group = vec![program("XNM", data, "", "", main), sub("XNA", "T(I)"), sub("XNB", "K")];
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "ON\nON\nON\n 0012\n 0042\n");
    check_groups_by("mf-exit-giving-uncalled", &[group], &[], Dialect::MicroFocus);
    let called = vec![program("XNW", data, "", "", "CALL 'XNX' DISPLAY 'NO' STOP RUN."), program("XNX", data, "", "", "EXIT PROGRAM GIVING T(I).")];
    let ours = common::interpreted_failure(&called, Dialect::MicroFocus);
    assert!(ours.contains("a subscript of T is 9, and has to be from 1 to 3"), "{ours}");
    check_groups_by("mf-exit-giving-called-wrong", &[called], &[], Dialect::MicroFocus);
}

/// "Continue with the next executable statement" (HRLHLHPDF907, format 4): in the program which runs first nothing which the operand needs
/// is done, be it the storage at the address in a pointer (6fVuN8Enwj7ZJXsKAYELdw) or a parameter which the run does not have. In a program which was called all of it is.
#[test]
fn exit_program_giving_evaluates_nothing_without_a_caller_hrlhlhpdf907() {
    let data = "01 G.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 12.\n01 TD TYPEDEF.\n   03 F1 PIC S9(9) COMP-5.\n01 N1 TD.\n01 P1 POINTER TD.\n01 E PIC -9(4).";
    let main = "SET P1 TO NULL EXIT PROGRAM GIVING P1::F1 DISPLAY 'ON' CALL 'XEB' MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.";
    let group = vec![
        program("XEM", data, "", "", main),
        program("XEB", data, "", "", "MOVE 31 TO F1 OF N1 SET P1 TO ADDRESS OF N1 EXIT PROGRAM GIVING P1::F1."),
    ];
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "ON\n 0031\n");
    check_groups_by("mf-exit-giving-nothing", &[group], &[], Dialect::MicroFocus);
    // GOBACK dereferences too, in a program which was called and in the one which runs first (HRLHLHPDF908).
    let back = program("XGD", data, "", "", "MOVE 33 TO F1 OF N1 SET P1 TO ADDRESS OF N1 GOBACK GIVING P1::F1.");
    common::check_exit_code("mf-goback-giving-dereferenced", &back, Dialect::MicroFocus, 33);
    let parameters = vec![program("XPM", data, "01 L PIC S9(9) COMP-5.\n01 I PIC 9.", "USING L I", "EXIT PROGRAM GIVING L DISPLAY 'ON' EXIT PROGRAM GIVING T(I) DISPLAY 'ON' STOP RUN.")];
    assert_eq!(common::interpreted_by(&parameters, Dialect::MicroFocus), "ON\nON\n");
    check_groups_by("mf-exit-giving-parameters", &[parameters], &[], Dialect::MicroFocus);
}

/// HRLHLHPDF907, HRLHLHPDF908: identifier-1 after GIVING or RETURNING, which are equivalent, can have reference modification.
/// Its bytes come back as those of an item of PICTURE X; a pointer as a pointer. The length can be computed.
#[test]
fn giving_a_part_of_an_item_hrlhlhpdf907_hrlhlhpdf908() {
    let items = "01 I PIC 99 VALUE 3.\n01 N PIC 99 VALUE 4.\n01 E PIC X(8) VALUE 'abcdefgh'.\n01 G.\n   05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.\n\
                 01 P USAGE POINTER.";
    for (n, statement) in ["GOBACK GIVING", "GOBACK RETURNING", "EXIT PROGRAM GIVING", "EXIT PROGRAM RETURNING"].into_iter().enumerate() {
        let operands = ["E(1:4)", "E(I:4)", "E(5:)", "E(I + 2:)", "E(2:N)", "T(2)(3:4)", "T OF G(I)(1:N)"];
        let calls: String = (0..operands.len()).map(|k| format!("CALL 'GP{n}{k}' {} R DISPLAY R ", if n % 2 == 0 { "GIVING" } else { "RETURNING" })).collect();
        let data = "01 R PIC X(4).\n01 Q USAGE POINTER.";
        let main = format!("{calls}CALL 'GP{n}P' GIVING Q IF Q = NULL DISPLAY 'NULL' END-IF MOVE 0 TO RETURN-CODE STOP RUN.");
        let mut group = vec![program(&format!("GP{n}M"), data, "", "", &main)];
        for (k, operand) in operands.iter().enumerate() {
            group.push(program(&format!("GP{n}{k}"), items, "", "", &format!("{statement} {operand}.")));
        }
        group.push(program(&format!("GP{n}P"), items, "", "", &format!("SET P TO NULL {statement} P.")));
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "abcd\ncdef\nefgh\nefgh\nbcde\nwxyz\nuvwx\nNULL\n", "{statement}");
        check_groups_by(&format!("mf-giving-part-{n}"), &[group], &[], Dialect::MicroFocus);
    }
    // Of another type and usage than the item of the CALL (HRLHLHPDF804), and a computed length which is not that of the system area.
    let wrong = |id: &str, result: &str, statement: &str| {
        vec![program(&format!("{id}M"), &format!("01 R {result}."), "", "", &format!("CALL '{id}' GIVING R DISPLAY 'NO' STOP RUN.")), program(id, items, "", "", &format!("{statement}."))]
    };
    let of = "after GIVING has to have the 4 bytes of the system area";
    let groups = [
        (wrong("GWA", "PIC S9(9) COMP-5", "GOBACK GIVING E(1:4)"), "R after RETURNING does not have its type and usage".to_string()),
        (wrong("GWB", "PIC X(4)", "GOBACK GIVING E(1:I)"), format!("E(1:I) {of}")),
        (wrong("GWC", "PIC X(4)", "EXIT PROGRAM GIVING E(I:)"), format!("E(I:) {of}")),
        (wrong("GWD", "PIC X(4)", "EXIT PROGRAM GIVING T(2)(1:I)"), format!("T(2)(1:I) {of}")),
    ];
    for (group, text) in &groups {
        let ours = common::interpreted_failure(group, Dialect::MicroFocus);
        assert!(ours.contains(text), "{text}: {ours}");
    }
    check_groups_by("mf-giving-part-wrong", &groups.map(|g| g.0), &[], Dialect::MicroFocus);
}

/// What the system gets of a part of an item or of a pointer HRLHLHPDFC06 does not tell, so GOBACK in the program which runs first refuses it
/// when it comes there (HRLHLHPDF908); EXIT PROGRAM goes on there and reads nothing (HRLHLHPDF907), also with a wrong length.
#[test]
fn giving_a_part_of_an_item_without_a_caller_hrlhlhpdfc06() {
    let data = "01 I PIC 99 VALUE 9.\n01 E PIC X(8) VALUE 'abcdefgh'.\n01 P USAGE POINTER.";
    for (n, (operand, shown)) in [("E(1:4)", "E(1:4)"), ("E(1:I)", "E(1:I)"), ("P", "P")].into_iter().enumerate() {
        let group = vec![program(&format!("GN{n}"), data, "", "", &format!("DISPLAY 'ON' GOBACK GIVING {operand}."))];
        // Nothing runs before the refusal.
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "FAILED");
        let ours = common::interpreted_failure(&group, Dialect::MicroFocus);
        assert!(ours.contains(&format!("not supported: {shown} after GIVING as the status of the run")), "{ours}");
        check_groups_by(&format!("mf-giving-first-{n}"), &[group], &[], Dialect::MicroFocus);
        let goes_on = vec![program(&format!("GO{n}"), data, "", "", &format!("EXIT PROGRAM GIVING {operand} DISPLAY 'ON' STOP RUN."))];
        assert_eq!(common::interpreted_by(&goes_on, Dialect::MicroFocus), "ON\n");
        check_groups_by(&format!("mf-giving-first-on-{n}"), &[goes_on], &[], Dialect::MicroFocus);
    }
}

/// HRLHLHPDFC06: GIVING or RETURNING of STOP RUN gives the system an integer or an item, and not RETURN-CODE, also in a program which
/// was called, or which has RETURNING in its header. ZERO stands for
/// a numeric literal (HRLHLHCLANU014F004), 0 is in an example (GUID-3F646409), and H"nn" (HRLHLHCLANU014F002) and a level 78 are integers.
/// GOBACK in the program which runs first does the same (HRLHLHPDF908), and EXIT PROGRAM with EXITPROGRAM"GOBACK" (GUID-4C982429).
#[test]
fn stop_run_giving_hrlhlhpdfc06() {
    let data = "01 I PIC 9 VALUE 2.\n01 G.\n   05 F PIC S9(9) COMP-5 VALUE 21.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 22.\n01 L PIC X(23).\n78 K VALUE 24.";
    let operands = [("7", 7), ("0", 0), ("ZERO", 0), ("ZEROES", 0), ("H\"07\"", 7), ("H\"0010\"", 16), ("K", 24), ("F", 21), ("F OF G", 21), ("T(I)", 25), ("T OF G(2)", 25), ("LENGTH OF L", 23), ("RETURN-CODE", 3)];
    for (n, (operand, code)) in operands.into_iter().enumerate() {
        let word = if n % 2 == 0 { "GIVING" } else { "RETURNING" };
        let source = |statement: &str| program("SG", data, "", "", &format!("MOVE 25 TO T(2) MOVE 3 TO RETURN-CODE DISPLAY 'A' {statement} {word} {operand} DISPLAY 'B'."));
        common::check_exit_code(&format!("mf-stop-giving-{n}"), &source("STOP RUN"), Dialect::MicroFocus, code);
        common::check_exit_code(&format!("mf-goback-giving-{n}"), &source("GOBACK"), Dialect::MicroFocus, code);
        let goes_back = format!("$SET EXITPROGRAM\"GOBACK\"\n{}", source("EXIT PROGRAM"));
        common::check_exit_code(&format!("mf-exit-goes-back-{n}"), &goes_back, Dialect::MicroFocus, code);
    }
    // With addresses of 8 bytes the area has 8 bytes, of which the system gets the low ones.
    let wide = "01 I PIC 9 VALUE 2.\n01 G.\n   05 T PIC S9(18) COMP-5 OCCURS 3 VALUE 22.";
    for (n, (operand, code)) in [("T(I)", 22), ("7", 7), ("LENGTH OF G", 24)].into_iter().enumerate() {
        for statement in ["STOP RUN", "GOBACK"] {
            let source = format!("$SET P64\n{}", program("SG", wide, "", "", &format!("DISPLAY 'A' {statement} GIVING {operand}.")));
            on_unix(|| common::check_exit_code(&format!("mf-stop-giving-8-{n}"), &source, Dialect::MicroFocus, code));
        }
    }
    // In a program which was called: the run ends, with neither RETURN-CODE.
    let main = program("SCM", "01 R PIC S9(9) COMP-5.", "", "", "MOVE 3 TO RETURN-CODE CALL 'SCS' RETURNING R DISPLAY 'NO' STOP RUN.");
    for (n, (header, linkage)) in [("", ""), ("RETURNING L", "01 L PIC S9(9) COMP-5.")].into_iter().enumerate() {
        let sub = program("SCS", "01 F PIC S9(9) COMP-5 VALUE 9.", linkage, header, "MOVE 5 TO RETURN-CODE DISPLAY 'IN' STOP RUN GIVING F.");
        common::check_exit_code(&format!("mf-stop-giving-called-{n}"), &format!("{main}{sub}"), Dialect::MicroFocus, 9);
        common::check_exit_code(&format!("mf-stop-giving-zero-{n}"), &format!("{main}{}", sub.replace("GIVING F.", "GIVING 0.")), Dialect::MicroFocus, 0);
    }
}

/// HRLHLHPDFC06: the item after GIVING has as many bytes as the status, S9(4), S9(9) or S9(18) by RTNCODE-SIZE (HRCDRHCDIR5S), also
/// where the area for a program which called has another size (HRLHLHPDF804). One which fits only one of the two runs there, and
/// ends the run in the other role.
#[test]
fn status_of_the_run_has_the_size_of_rtncode_size_hrlhlhpdfc06_hrcdrhcdir5s() {
    let data = "01 S PIC S9(4) COMP-5 VALUE 6.\n01 F PIC S9(9) COMP-5 VALUE 9.\n01 L PIC S9(18) COMP-5 VALUE 4294967304.";
    let source = |set: &str, statement: &str| format!("$SET {set}\n{}", program("SZ", data, "", "", &format!("DISPLAY 'A' {statement}.")));
    // The area for a caller has 4 bytes with NOP64 (HRCDRHCDIR92).
    let (two, eight, wide) = ("NOP64 RTNCODE-SIZE\"2\"", "NOP64 RTNCODE-SIZE\"8\"", "P64 RTNCODE-SIZE\"4\"");
    for (n, (set, operand, code)) in [(two, "S", 6), (two, "7", 7), ("NOP64", "F", 9), (eight, "L", 8), (eight, "4294967303", 7), (wide, "F", 9), ("P64", "L", 8)].into_iter().enumerate() {
        for (k, statement) in ["STOP RUN", "GOBACK"].into_iter().enumerate() {
            on_unix(|| common::check_exit_code(&format!("mf-status-size-{n}-{k}"), &source(set, &format!("{statement} GIVING {operand}")), Dialect::MicroFocus, code));
        }
    }
    // It fits only the area for a caller: a run which starts with it is refused before anything runs.
    for (n, (set, operand, bytes)) in [(two, "F", 2), (two, "70000", 2), (wide, "L", 4)].into_iter().enumerate() {
        let group = vec![source(set, &format!("GOBACK GIVING {operand}"))];
        on_unix(|| {
            assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "FAILED", "{set} {operand}");
            let ours = common::interpreted_failure(&group, Dialect::MicroFocus);
            assert!(ours.contains(&format!("the {bytes} bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)")), "{ours}");
            check_groups_by(&format!("mf-status-size-first-{n}"), &[group], &[], Dialect::MicroFocus);
        });
    }
    // It fits only the status: the program which was called ends the run there.
    for (n, (set, operand, bytes)) in [(two, "S", 4), (eight, "4294967303", 4), (wide, "F", 8)].into_iter().enumerate() {
        let main = format!("$SET {set}\n{}", program("SM", "", "", "", "CALL 'SZ' DISPLAY 'NO' STOP RUN."));
        let group = vec![format!("{main}{}", program("SZ", data, "", "", &format!("DISPLAY 'A' GOBACK GIVING {operand}.")))];
        on_unix(|| {
            let ours = common::interpreted_failure(&group, Dialect::MicroFocus);
            assert!(ours.contains(&format!("the {bytes} bytes of the system area")), "{ours}");
            check_groups_by(&format!("mf-status-size-called-{n}"), &[group], &[], Dialect::MicroFocus);
        });
    }
}

/// UCA041 with `unguaranteed`: the status is what a MOVE of the item to COMP-5 gives (HRLHLHPDFC06), in Java as in `cobaltite run`.
#[test]
fn status_of_the_run_not_comp_5_uca041_hrlhlhpdfc06() {
    let data = "01 I PIC 9 VALUE 5.\n01 B PIC S9(9) COMP VALUE 5.\n01 P PIC S9(7) COMP-3 VALUE 6.\n01 D PIC S9(4) VALUE 7.\n01 X PIC X(8) VALUE '00080009'.\n\
                01 C PIC X(4) COMP-X VALUE 10.\n01 G.\n   05 G1 PIC S9(9) COMP-5 VALUE 11.\n01 E PIC S9(2)V99 VALUE 12.75.\n01 F COMP-1 VALUE 13.\n\
                01 V PIC S9(7)V99 COMP-5 VALUE 14.50.\n01 W PIC S9(8)P COMP-5 VALUE 50.";
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UCA041=unguaranteed").unwrap();
    for (n, (operand, code)) in [("B", 5), ("P", 6), ("D", 7), ("X(1:4)", 8), ("X(I:4)", 9), ("C", 10), ("G", 11), ("E", 12), ("F", 13), ("V", 14), ("W", 50)].into_iter().enumerate() {
        for (k, statement) in ["STOP RUN GIVING", "GOBACK RETURNING"].into_iter().enumerate() {
            let source = program("SU", data, "", "", &format!("MOVE 3 TO RETURN-CODE DISPLAY 'A' {statement} {operand}."));
            common::with_rules(rules.clone(), || common::check_exit_code(&format!("mf-status-moved-{n}-{k}"), &source, Dialect::MicroFocus, code));
        }
    }
    // With a status of 2 and of 8 bytes, where the area has 4 or 8.
    for (n, (set, data, code)) in [("RTNCODE-SIZE\"2\"", "PIC S9(4) COMP", 14), ("RTNCODE-SIZE\"8\"", "PIC S9(18) COMP", 15), ("P64", "PIC X(8) COMP-X", 16)].into_iter().enumerate() {
        let source = format!("$SET {set}\n{}", program("SV", &format!("01 G.\n   05 B {data} VALUE {code}."), "", "", "DISPLAY 'A' GOBACK GIVING B."));
        let mut rules = rules.clone();
        rules.platform = Some(cobaltite_semantics::Platform::Unix);
        common::with_rules(rules, || common::check_exit_code(&format!("mf-status-moved-size-{n}"), &source, Dialect::MicroFocus, code));
    }
    // Refused before anything runs: with the text of `run` for GOBACK when it starts, and by the translation for STOP RUN and where a caller could not
    // get it for its size.
    for (n, level) in [None, Some("measured"), Some("UCA041=measured")].into_iter().enumerate() {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        if let Some(level) = level {
            rules.unspecified.take(level).unwrap();
        }
        common::with_rules(rules, || {
            let why = "not supported: B after GIVING as the status of the run, as it is not COMP-5";
            let short = "$SET RTNCODE-SIZE\"2\"\n".to_string() + &program("SX", "01 B PIC S9(4) COMP VALUE 5.", "", "", "DISPLAY 'A' GOBACK GIVING B.");
            let group = vec![program("SW", data, "", "", "DISPLAY 'A' GOBACK GIVING B.")];
            assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "FAILED");
            let ours = common::interpreted_failure(&group, Dialect::MicroFocus);
            assert!(ours.contains(why) && ours.contains("(UCA041 "), "{ours}");
            check_groups_by(&format!("mf-status-refused-{n}"), &[group.clone()], &[], Dialect::MicroFocus);
            let theirs = common::java_failures(&format!("mf-status-refused-text-{n}"), &[group], Dialect::MicroFocus);
            assert!(theirs.contains(ours.trim_end()), "{ours}\nin Java:\n{theirs}");
            for source in [program("SY", data, "", "", "DISPLAY 'A' STOP RUN GIVING B."), short] {
                let errors = common::translated_together(&[source], Dialect::MicroFocus).unwrap_err();
                assert!(errors.iter().any(|e| e.contains(why) && e.contains("(UCA041 ")), "{errors:?}");
            }
        });
    }
}

/// The size of the status by release: with RTNCODE-SIZE"2" the page of 2.3 has S9(9) COMP-5, that of 3.0 S9(4) (HRLHLHPDFC06).
#[test]
fn status_of_the_run_size_by_release_hrlhlhpdfc06() {
    let source = |picture: &str, statement: &str| format!("$SET RTNCODE-SIZE\"2\"\n{}", program("SR", &format!("01 F PIC {picture} COMP-5 VALUE 6."), "", "", &format!("DISPLAY 'A' {statement} GIVING F.")));
    for (n, (syntax, fits, wrong)) in [("MF:VC-2.3", "S9(9)", "S9(4)"), ("MF:VC-3.0", "S9(4)", "S9(9)")].into_iter().enumerate() {
        let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        common::with_rules(rules, || {
            for (k, statement) in ["STOP RUN", "GOBACK"].into_iter().enumerate() {
                common::check_exit_code(&format!("mf-status-release-{n}-{k}"), &source(fits, statement), Dialect::MicroFocus, 6);
            }
            let errors = common::translated_together(&[source(wrong, "STOP RUN")], Dialect::MicroFocus).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("bytes of the status of the run")), "{syntax}: {errors:?}");
        });
    }
    // RETURN-CODE is taken as without GIVING, in each of its sizes (GUID-82574520, HRCDRHCDIR5S).
    for (n, syntax) in ["MF:VC-2.3", "MF:VC-3.0"].into_iter().enumerate() {
        let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        common::with_rules(rules, || {
            for size in [2, 4, 8] {
                for (k, end) in ["GOBACK RETURNING", "STOP RUN GIVING"].into_iter().enumerate() {
                    let calls = format!("CALL 'SSUB' MOVE RETURN-CODE TO E DISPLAY E CALL 'SSUB' GIVING F DISPLAY F MOVE 6 TO RETURN-CODE {end} RETURN-CODE.");
                    let main = program("SREG", "01 F PIC S9(9) COMP-5.\n01 E PIC 9(4).", "", "", &calls);
                    let sub = program("SSUB", "", "", "", "MOVE 300 TO RETURN-CODE GOBACK RETURNING RETURN-CODE.");
                    let source = format!("$SET RTNCODE-SIZE\"{size}\"\n{main}{sub}");
                    assert_eq!(common::interpreted_by(&[source.clone()], Dialect::MicroFocus), "0300\n+0000000300\nENDED WITH 6");
                    common::check_exit_code(&format!("mf-status-register-{n}-{size}-{k}"), &source, Dialect::MicroFocus, 6);
                }
            }
        });
    }
    // S9(9) COMP-5, the usual status, before 3.0 with addresses of 8 bytes too.
    for (k, end) in ["GOBACK", "STOP RUN"].into_iter().enumerate() {
        let source = format!("$SET P64\n{}", program("SN", "01 F PIC S9(9) COMP-5 VALUE 7.", "", "", &format!("DISPLAY 'A' {end} GIVING F.")));
        let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.3")).clone();
        common::with_rules(rules, || common::check_exit_code(&format!("mf-status-release-usual-{k}"), &source, Dialect::MicroFocus, 7));
    }
    // Before 3.0 also an item with the length of the system area, 8 bytes with P64.
    let source = format!("$SET P64\n{}", program("SL", "01 L PIC S9(18) COMP-5 VALUE 4294967304.", "", "", "DISPLAY 'A' GOBACK GIVING L."));
    let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.3")).clone();
    common::with_rules(rules, || common::check_exit_code("mf-status-release-area", &source, Dialect::MicroFocus, 8));
}

/// The programs of docs/using/status.md: what is refused, and its remedies, which end with the status 4 (HRLHLHPDFC06, HRCDRHCDIR5S).
#[test]
fn examples_of_the_guide_on_the_status_hrlhlhpdfc06_hrcdrhcdir5s() {
    let guide = include_str!("../../../docs/using/status.md").replace('\r', "");
    let sources: Vec<String> = guide.split("```").filter_map(|b| b.strip_prefix("cobol\n")).map(|b| b.lines().map(|l| format!("{}\n", l.trim_start())).collect()).collect();
    // The last one is a test suite, which `cobaltite test` runs (apps/cobaltite-cli/tests/unit_test.rs).
    let [usage, through_return_code, size, _] = &sources[..] else { panic!("{} sources", sources.len()) };
    let remedies = [usage.replace("S9(9) COMP VALUE", "S9(9) COMP-5 VALUE"), through_return_code.clone(), size.replace("S9(9)", "S9(4)"), size.replace("RTNCODE-SIZE\"2\"", "RTNCODE-SIZE\"4\"")];
    for (n, source) in remedies.iter().enumerate() {
        common::check_exit_code(&format!("mf-status-guide-{n}"), source, Dialect::MicroFocus, 4);
    }
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UCA041=unguaranteed").unwrap();
    common::with_rules(rules, || common::check_exit_code("mf-status-guide-accepted", usage, Dialect::MicroFocus, 4));
    for (n, source) in [usage, size].into_iter().enumerate() {
        assert_eq!(common::interpreted_by(&[source.clone()], Dialect::MicroFocus), "FAILED");
        check_groups_by(&format!("mf-status-guide-refused-{n}"), &[vec![source.clone()]], &[], Dialect::MicroFocus);
    }
}

/// EXITPROGRAM"GOBACK" (GUID-4C982429): EXIT PROGRAM ends the run in the program which runs first, in Java as in `cobaltite run`, and reads
/// the item of its GIVING, so a wrong subscript is an error; with "ANSI" it goes on.
#[test]
fn exit_program_goes_back_guid_4c982429() {
    let data = "01 I PIC 9 VALUE 9.\n01 G.\n   05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 12.";
    for (n, (set, statement, expected)) in [
        ("GOBACK", "EXIT PROGRAM", "A\n"),
        ("GOBACK", "IF I = 9 EXIT PROGRAM END-IF", "A\n"),
        ("GOBACK", "EXIT PROGRAM GIVING 0", "A\n"),
        ("GOBACK", "EXIT PROGRAM GIVING T(I)", "A\nFAILED"),
        ("ANSI", "EXIT PROGRAM", "A\nB\n"),
        ("ANSI", "EXIT PROGRAM GIVING T(I)", "A\nB\n"),
    ]
    .into_iter()
    .enumerate()
    {
        let group = vec![format!("$SET EXITPROGRAM\"{set}\"\n{}", program(&format!("XG{n}"), data, "", "", &format!("DISPLAY 'A' {statement} DISPLAY 'B' STOP RUN.")))];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected, "{set}: {statement}");
        check_groups_by(&format!("mf-exit-goes-back-shown-{n}"), &[group], &[], Dialect::MicroFocus);
    }
}

/// GIVING of other items puts their bytes into the system area (HRLHLHPDF804): the item after
/// GIVING of the CALL gets them if it has the same type and usage, else the program ends, and
/// RETURN-CODE gets them as a MOVE of what was given. An item which is not a number is one of them (HRLHLHPDF907).
#[test]
fn giving_other_items() {
    let data = "01 B PIC S9(9) BINARY VALUE 258.\n01 D PIC S9(4) VALUE -12.\n01 P PIC S9(7) COMP-3 VALUE 1234567.\n\
                01 T PIC X(4) VALUE 'abcd'.\n01 F COMP-1 VALUE 1.5.\n01 R PIC S9(9) COMP-5.\n01 E PIC -9(10).\n01 Z PIC 9.\n01 G.\n   05 G1 PIC X.\n   05 G2 PIC X(3).";
    let main = "CALL 'GIVEB' GIVING B DISPLAY B CALL 'GIVEB' MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVED' GIVING D DISPLAY D CALL 'GIVED' MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVEP' GIVING P MOVE P TO E DISPLAY E CALL 'GIVEP' MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'GIVEF' GIVING F DISPLAY F \
                CALL 'GIVET' GIVING T DISPLAY T '|' CALL 'GIVEU' GIVING T DISPLAY T '|' IF T = 'u' DISPLAY 'SAME' END-IF \
                CALL 'GIVET' GIVING INTO G DISPLAY G '|' G2 '|' \
                MOVE 1 TO Z CALL 'MIXED' USING BY VALUE Z GIVING B DISPLAY B \
                MOVE 2 TO Z CALL 'MIXED' USING BY VALUE Z GIVING R DISPLAY R \
                MOVE 1 TO Z CALL 'MIXED' USING BY VALUE Z MOVE RETURN-CODE TO E DISPLAY E \
                MOVE 0 TO Z CALL 'MIXED' USING BY VALUE Z MOVE RETURN-CODE TO E DISPLAY E \
                MOVE 0 TO RETURN-CODE STOP RUN.";
    let sub = |name: &str, procedure: &str| program(name, "01 B PIC S9(9) BINARY VALUE 77777.\n01 D PIC S9(4) VALUE -345.\n\
        01 P PIC S9(7) COMP-3 VALUE -7654321.\n01 T PIC X(4) VALUE 'wxyz'.\n01 U PIC X(4) VALUE 'u'.\n01 F COMP-1 VALUE -0.25.", "01 L PIC 9.", "", procedure);
    let subs = || vec![
        sub("GIVET", "GOBACK GIVING T."),
        sub("GIVEU", "GOBACK GIVING U."),
        sub("GIVEB", "GOBACK GIVING B."),
        sub("GIVED", "GOBACK GIVING D."),
        sub("GIVEP", "GOBACK GIVING P."),
        sub("GIVEF", "GOBACK GIVING F."),
        program("MIXED", "01 B PIC S9(9) BINARY VALUE 99.", "01 L PIC 9.", "USING BY VALUE L",
                "MOVE 4 TO RETURN-CODE IF L = 1 GOBACK GIVING B END-IF IF L = 2 GOBACK GIVING 6 END-IF GOBACK."),
    ];
    let with = |id: &str, main: &str| {
        // Each group has programs of its own names, as all classes are in one folder.
        let all = [vec![program(id, data, "", "", main)], subs()].concat();
        all.into_iter().map(|s| s.replace("GIVE", &format!("G{id}")).replace("MIXED", &format!("M{id}"))).collect::<Vec<_>>()
    };
    let groups = [
        // Not of the same type and usage: the program ends, as in the interpreter.
        with("GIVM1", "CALL 'GIVET' GIVING R DISPLAY 'NO' STOP RUN."),
        with("GIVM2", "MOVE 2 TO Z CALL 'MIXED' USING BY VALUE Z GIVING B DISPLAY 'NO' STOP RUN."),
        with("GIVM4", "CALL 'GIVEB' GIVING T DISPLAY 'NO' STOP RUN."),
        // Characters which are no number, for RETURN-CODE.
        with("GIVM3", "CALL 'GIVET' DISPLAY 'NO' STOP RUN."),
        with("GIVM", main),
    ];
    check_groups_by("mf-giving-items", &groups, &[], Dialect::MicroFocus);
}

/// A CALL without GIVING gives RETURN-CODE what the program gave back, as a MOVE of it, whatever its type and usage, and that is
/// the status of the run, also where no program names RETURN-CODE (HRLHLHPDF804, HRLHLHPDFC06). Characters which are no number
/// end the run. GIV036 to GIV038 of design/cases/giving.tsv.
#[test]
fn given_back_without_giving_of_the_call_hrlhlhpdf804() {
    let main = |id: &str, sub: &str| program(id, "", "", "", &format!("CALL '{sub}' DISPLAY 'on' STOP RUN."));
    let shows = |id: &str, sub: &str| program(id, "", "", "", &format!("CALL '{sub}' DISPLAY RETURN-CODE STOP RUN."));
    let cases = [
        ("01 T PIC X(4) VALUE '0012'.", "GOBACK GIVING T.", Some(12)),
        ("01 T PIC X(8) VALUE '00120000'.", "GOBACK GIVING T(1:4).", Some(12)),
        ("01 T PIC X(8) VALUE '00120000'.", "EXIT PROGRAM GIVING T(1:4).", Some(12)),
        ("01 T PIC ZZZ9.", "MOVE 42 TO T GOBACK GIVING T.", Some(42)),
        ("01 T PIC 99/9.", "MOVE 123 TO T GOBACK GIVING T.", Some(123)),
        ("01 T COMP-1.", "MOVE 42 TO T GOBACK GIVING T.", Some(42)),
        ("01 T COMP-1.", "MOVE 12.9 TO T GOBACK GIVING T.", Some(12)),
        ("01 G.\n   05 U PIC X OCCURS 60 INDEXED BY IX.\n01 T USAGE INDEX.", "SET IX TO 52 SET T TO IX GOBACK GIVING T.", Some(52)),
        ("01 T PIC 9(4)P.", "MOVE 120 TO T GOBACK GIVING T.", Some(120)),
        ("01 T PIC 9(9) COMP-5.", "MOVE 4000000000 TO T GOBACK GIVING T.", Some(-294967296)),
        ("01 T PIC S9(9) COMP.", "MOVE 300 TO T GOBACK GIVING T.", Some(300)),
        ("01 T PIC X(4) VALUE 'wxyz'.", "GOBACK GIVING T.", None),
        ("01 T USAGE POINTER.", "SET T TO NULL GOBACK GIVING T.", None),
        ("01 T PIC X(4) VALUE '0012'.", "GOBACK GIVING ADDRESS OF T.", None),
    ];
    for (i, (item, end, code)) in cases.iter().enumerate() {
        let sub = program(&format!("NOMS{i}"), item, "", "", end);
        let Some(code) = code else {
            let (what, group) = (format!("mf-given-no-number-{i}"), [vec![main(&format!("NOMM{i}"), &format!("NOMS{i}")), sub]]);
            check_groups_by(&what, &group, &[], Dialect::MicroFocus);
            let shown = common::java_shown(&what, &group, Dialect::MicroFocus).remove(0);
            assert!(shown.starts_with("FAILED") && !shown.contains("not supported"), "{item} {end}: {shown}");
            continue;
        };
        for (what, first) in [("status", main(&format!("NOMM{i}"), &format!("NOMS{i}"))), ("shown", shows(&format!("NOMN{i}"), &format!("NOMS{i}")))] {
            let (what, group) = (format!("mf-given-{what}-{i}"), [vec![first, sub.clone()]]);
            check_groups_by(&what, &group, &[], Dialect::MicroFocus);
            let shown = common::java_shown(&what, &group, Dialect::MicroFocus).remove(0);
            assert!(shown.trim_end().ends_with(&format!("ENDED WITH {code}")), "{item} {end}: {shown}");
        }
    }
    // Two descriptions of one type and usage: the one which was given counts.
    let two = "01 A PIC 9(4) VALUE 1234.\n01 B PIC S99V99 VALUE -12.34.\n01 K PIC 9 VALUE 0.";
    let sub = program("NOMSTWO", two, "", "", "ADD 1 TO K IF K = 1 GOBACK GIVING A ELSE GOBACK GIVING B END-IF.");
    let first = program("NOMMTWO", "", "", "", "CALL 'NOMSTWO' DISPLAY RETURN-CODE CALL 'NOMSTWO' DISPLAY RETURN-CODE STOP RUN.");
    let group = [vec![first, sub]];
    check_groups_by("mf-given-two", &group, &[], Dialect::MicroFocus);
    let shown = common::java_shown("mf-given-two", &group, Dialect::MicroFocus).remove(0);
    assert!(shown.contains("+000001234\n-000000012\n") && shown.trim_end().ends_with("ENDED WITH -12"), "{shown}");
    // An object reference is no number either: run stops where it comes back, and Java, which has no bytes for it, refuses it before.
    let object = [main("NOMMOBJ", "NOMSOBJ"), program("NOMSOBJ", "01 T OBJECT REFERENCE.", "", "", "GOBACK GIVING T.")].map(|p| format!("$SET OOCTRL(+P)\n{p}"));
    let failure = common::interpreted_failure(&object, Dialect::MicroFocus);
    assert!(failure.contains("T does not have a valid number in it"), "{failure}");
    let errors = translated_together(&object, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["not supported in Java: GIVING of T, an object reference, which has no bytes in Java"]);
}

/// An item which is not a number after RETURNING of the CALL gets the one of the header, of the same description
/// (HRLHLHPDF804, HRLHLHPDF620S007, HRLHLHPDF620S008), with its bytes. Refused before the run: other descriptions, national
/// characters, object references, and more than the system area has (UCA022, HRLHLHDPF602), at each level.
#[test]
fn nonnumeric_items_of_headers_hrlhlhpdf804_hrlhlhpdf620s007_uca022() {
    let main = |id: &str, item: &str, sub: &str| program(id, &format!("01 R {item}."), "", "", &format!("CALL '{sub}' RETURNING R DISPLAY R '|' STOP RUN."));
    let sub = |id: &str, item: &str, set: &str| program(id, "01 W PIC X.", &format!("01 L {item}."), "RETURNING L", &format!("{set} GOBACK."));
    let group = ".\n   05 G1 PIC X.\n   05 G2 PIC X(3)";
    let pairs = [
        ("PIC X(4)", "PIC X(4)", "MOVE 'ab' TO L"),
        (group, "PIC X(4)", "MOVE 'abcd' TO L"),
        ("PIC X(4)", group, "MOVE 'abcd' TO L"),
        ("PIC X/XX", "PIC X/XX", "MOVE 'abc' TO L"),
        ("PIC -9.9", "PIC -9.9", "MOVE -1.5 TO L"),
    ];
    let groups: Vec<Vec<String>> = pairs.iter().enumerate().map(|(i, (to, from, set))| vec![main(&format!("NONM{i}"), to, &format!("NONS{i}")), sub(&format!("NONS{i}"), from, set)]).collect();
    check_groups_by("mf-returning-nonnumeric", &groups, &[], Dialect::MicroFocus);

    let refused = |to: &str, from: &str, level: Option<&str>, expected: &str| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        if let Some(level) = level {
            rules.unspecified.take(level).unwrap();
        }
        let group = [program("NONMR", &format!("01 R {to}."), "", "", "CALL 'NONSR' RETURNING R STOP RUN."), sub("NONSR", from, "CONTINUE")].map(|p| format!("$SET NOP64\n{p}"));
        let errors = common::with_rules(rules, || translated_together(&group, Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{to} {from} {level:?}: {errors:?}");
    };
    refused("PIC X(4)", "PIC 9(4)", None, "CALL of NONSR with BY VALUE or RETURNING where its header has something else");
    // For Micro Focus the lowering refuses national items; for NCHAR items see `nchar_items_refused_hrlhlhedbc0o`.
    refused("PIC N(2) USAGE NATIONAL", "PIC N(2) USAGE NATIONAL", None, "USAGE NATIONAL or DISPLAY-1, as they are only for IBM");
    refused("OBJECT REFERENCE", "OBJECT REFERENCE", None, "CALL of NONSR with R after RETURNING, which is an object reference");
    for level in [None, Some("measured"), Some("unguaranteed")] {
        refused("PIC X(5)", "PIC X(5)", level, "R after RETURNING, which is not a number and has 5 bytes, more than the 4 of the system area in which it comes back (HRLHLHPDF804, HRLHLHDPF602) (UCA022 ");
    }
}

/// The item of RETURNING of the header is the storage of the one of the CALL (HRLHLHDPF602, HRLHLHPDF307): Java copies it
/// before the CALL and after it. A program which does not set it finds its value and leaves it, also bytes which are no
/// number; one reads it first, called twice; and recursion.
#[test]
fn the_item_of_returning_is_that_of_the_call_hrlhlhdpf602_hrlhlhpdf307() {
    let data = "01 T PIC X(4) VALUE 'old'.\n01 E PIC X/XX.\n01 R PIC 9(5) VALUE 11.\n01 K PIC S9(5) COMP-3 VALUE -77.\n01 C PIC S9(9) COMP-5 VALUE 123.\n\
                01 X PIC X(5) VALUE 'a b'.\n01 Z REDEFINES X PIC 9(5).\n01 V.\n   05 V1 PIC X.\n   05 V2 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n\
                01 N PIC 9(3) VALUE 1.\n01 A PIC 9(3) VALUE 2.\n01 S PIC 9(3) VALUE 50.\n01 NAM PIC X(8) VALUE 'RSADDS'.";
    let main = "CALL 'RSKEEPT' RETURNING T DISPLAY '[' T ']' MOVE 'old' TO E CALL 'RSKEEPE' RETURNING E DISPLAY '[' E ']' \
                CALL 'RSKEEPK' RETURNING K IF K = -77 DISPLAY 'K kept' END-IF CALL 'RSKEEPC' RETURNING C IF C = 123 DISPLAY 'C kept' END-IF \
                CALL 'RSKEEPR' RETURNING Z DISPLAY '[' X ']' CALL 'RSADDS' USING A RETURNING R CALL NAM RETURNING R DISPLAY R \
                CALL 'RSSETT' RETURNING V MOVE 3 TO N DISPLAY '[' V ']' CALL 'RSDOWN' USING A RETURNING S DISPLAY S STOP RUN.";
    let keep = |id: &str, item: &str, procedure: &str| program(id, "01 W PIC X.", &format!("01 L {item}."), "RETURNING L", &format!("{procedure} GOBACK."));
    let down = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RSDOWN.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 K PIC 9(3).\nLINKAGE SECTION.\n01 P PIC 9(3).\n01 L PIC 9(3).\n\
                PROCEDURE DIVISION USING P RETURNING L.\nDISPLAY P ' ' L IF P = 0 GOBACK END-IF SUBTRACT 1 FROM P MOVE P TO K\n\
                CALL 'RSDOWN' USING P RETURNING K ADD K TO L DISPLAY L GOBACK.\nEND PROGRAM RSDOWN.\n";
    let group = vec![
        program("RSMAIN", data, "", "", main),
        keep("RSKEEPT", "PIC X(4)", "DISPLAY L"),
        keep("RSKEEPE", "PIC X/XX", "DISPLAY L"),
        keep("RSKEEPK", "PIC S9(5) COMP-3", "IF L = -77 DISPLAY 'K' END-IF"),
        keep("RSKEEPC", "PIC S9(9) COMP-5", ""),
        keep("RSKEEPR", "PIC 9(5)", ""),
        keep("RSSETT", "PIC X(4)", "MOVE 'wxyz' TO L"),
        program("RSADDS", "01 W PIC X.", "01 L PIC 9(5).\n01 P PIC 9(3).", "USING P RETURNING L", "ADD 1 TO L DISPLAY L GOBACK."),
        down.to_string(),
    ];
    let expected = "old \n[old ]\no/ld\n[o/ld]\nK\nK kept\nC kept\n[a b  ]\n00012\n00013\n00013\n[wxyz]\n002 050\n001 001\n000 000\n001\n051\n051\n";
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected);
    check_groups_by("mf-returning-storage", &[group], &[], Dialect::MicroFocus);
}

/// The same (HRLHLHDPF602, HRLHLHPDF307) where the called program sees more than the item. Its occurrence is found before the
/// CALL, whatever the program does to the subscript: EXTERNAL, or an argument BY REFERENCE, which it can also only read. The
/// same item after USING and RETURNING, and an EXTERNAL one which the program has too, are one storage in Java as well.
#[test]
fn the_occurrence_and_the_storage_of_returning_hrlhlhdpf602_hrlhlhpdf307() {
    let external = "01 X IS EXTERNAL.\n   05 I PIC 9.\n01 Y IS EXTERNAL.\n   05 YN PIC 9(3).";
    let data = format!("{external}\n01 G.\n   05 T PIC 9(3) OCCURS 3.\n01 J PIC 9 VALUE 2.\n01 N PIC 9(3) VALUE 5.\n01 K PIC S9(5) COMP-3 VALUE 5.\n01 A PIC 9(3) VALUE 2.");
    let main = "MOVE '001002003' TO G MOVE 2 TO I CALL 'RHNEXT' RETURNING T (I) DISPLAY G ' ' I \
                CALL 'RHSQ' USING J RETURNING T (J) DISPLAY G ' ' J CALL 'RHMOVE' USING J RETURNING T (J) DISPLAY G ' ' J \
                CALL 'RHBOTH' USING N RETURNING N DISPLAY N CALL 'RHPACK' USING K RETURNING K IF K = 8 DISPLAY 'K 8' END-IF \
                MOVE 1 TO YN CALL 'RHEXT' RETURNING YN DISPLAY YN CALL 'RHREC' USING A RETURNING A DISPLAY A STOP RUN.";
    let sub = |id: &str, item: &str, parameter: &str, procedure: &str| {
        let header = if parameter.is_empty() { "RETURNING L" } else { "USING P RETURNING L" };
        let linkage = if parameter.is_empty() { format!("01 L {item}.") } else { format!("01 L {item}.\n01 P {parameter}.") };
        program(id, external, &linkage, header, &format!("{procedure} GOBACK."))
    };
    // P and L of each call are one storage, K of the call before.
    let recursive = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RHREC.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 K PIC 9(3).\nLINKAGE SECTION.\n01 P PIC 9(3).\n01 L PIC 9(3).\n\
                     PROCEDURE DIVISION USING P RETURNING L.\nIF P = 0 MOVE 100 TO L GOBACK END-IF SUBTRACT 1 FROM P MOVE P TO K\n\
                     CALL 'RHREC' USING K RETURNING K ADD K TO L GOBACK.\nEND PROGRAM RHREC.\n";
    let group = vec![
        program("RHMAIN", &data, "", "", main),
        sub("RHNEXT", "PIC 9(3)", "", "ADD 1 TO I ADD 40 TO L"),
        sub("RHSQ", "PIC 9(3)", "PIC 9", "COMPUTE L = P * P"),
        sub("RHMOVE", "PIC 9(3)", "PIC 9", "MOVE 3 TO P ADD 1 TO L"),
        sub("RHBOTH", "PIC 9(3)", "PIC 9(3)", "MOVE 7 TO L DISPLAY P ADD 1 TO P DISPLAY L"),
        sub("RHPACK", "PIC S9(5) COMP-3", "PIC S9(5) COMP-3", "MOVE 7 TO L ADD 1 TO P"),
        sub("RHEXT", "PIC 9(3)", "", "ADD 1 TO L DISPLAY YN ADD 1 TO YN"),
        recursive.to_string(),
    ];
    let expected = "001042003 3\n001004003 2\n001005003 3\n007\n008\n008\nK 8\n002\n003\n101\n";
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected);
    check_groups_by("mf-returning-occurrence", &[group], &[], Dialect::MicroFocus);
    // A subscript out of range ends the program at the CALL, also if the called one does not use the item.
    let range = [
        program("RHRANGE", "01 G.\n   05 T PIC 9(3) OCCURS 3.\n01 J PIC 9 VALUE 4.", "", "", "DISPLAY 'START' CALL 'RHNONE' RETURNING T (J) DISPLAY 'NO' STOP RUN."),
        program("RHNONE", "01 W PIC X.", "01 L PIC 9(3).", "RETURNING L", "DISPLAY 'NO' GOBACK."),
    ];
    let shown = common::interpreted_by(&range, Dialect::MicroFocus);
    assert!(shown.starts_with("START\n") && shown.contains("FAILED"), "{shown}");
    check_groups_by("mf-returning-range", &[range.to_vec()], &[], Dialect::MicroFocus);
    // A program in another one changes the GLOBAL subscript: the element is that of the time of the CALL (HRLHLHDPF602).
    let inner = program("RHIN", "01 W PIC X.", "01 L PIC 9(3).", "RETURNING L", "ADD 1 TO I ADD 40 TO L GOBACK.");
    let outer = program("RHOUT", "01 I PIC 9 VALUE 2 GLOBAL.\n01 G VALUE ALL '0'.\n   05 T PIC 9(3) OCCURS 3.", "", "", &format!("CALL 'RHIN' RETURNING T (I) DISPLAY I G STOP RUN.\n{inner}"));
    assert_eq!(common::interpreted_by(&[outer.clone()], Dialect::MicroFocus), "3000040000\n");
    check_groups_by("mf-returning-contained", &[vec![outer]], &[], Dialect::MicroFocus);
}

/// A recursive program passes its own parameters on in other places (HRLHLHDPF602, HRLHLHPDFX02): its one object in Java has
/// to read all of them, and take each shared storage, before it gives them anything. The item of RETURNING as an argument
/// (RHR), and two parameters swapped, only read (RHSW) and changed, once with the same argument for both (RHSX).
#[test]
fn recursive_programs_pass_their_parameters_on_in_other_places_hrlhlhdpf602_hrlhlhpdfx02() {
    let recursive = |id: &str, header: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 K PIC 9(3).\n\
             LINKAGE SECTION.\n01 P PIC 9(3).\n01 L PIC 9(3).\nPROCEDURE DIVISION USING {header}.\n{procedure}\nGOBACK.\nEND PROGRAM {id}.\n"
        )
    };
    let returning = recursive("RHR", "P RETURNING L", "IF P = 0 MOVE 100 TO L GOBACK END-IF SUBTRACT 1 FROM P MOVE 50 TO K CALL 'RHR' USING L RETURNING K ADD K TO L");
    let main = program("RHRM", "01 A PIC 9(3) VALUE 1.", "", "", "CALL 'RHR' USING A RETURNING A DISPLAY A STOP RUN.");
    let swapped = |id: &str, change: &str| recursive(id, "P L", &format!("ADD 1 TO C {change} DISPLAY P ' ' L IF C < 3 CALL '{id}' USING L P END-IF DISPLAY P ' ' L"));
    let data = "01 N PIC 9(3) VALUE 1.\n01 M PIC 9(3) VALUE 2.";
    let read = program("RHSWM", data, "", "", "CALL 'RHSW' USING N M STOP RUN.");
    let changed = program("RHSXM", data, "", "", "CALL 'RHSX' USING N M CALL 'RHSX' USING N N DISPLAY N ' ' M STOP RUN.");
    let groups = [vec![main, returning], vec![read, swapped("RHSW", "")], vec![changed, swapped("RHSX", "ADD 10 TO P")]];
    let expected = [
        "100\n",
        "001 002\n002 001\n001 002\n001 002\n002 001\n001 002\n",
        "011 002\n012 011\n021 012\n021 012\n012 021\n021 012\n031 031\n031 031\n031 012\n",
    ];
    for (group, expected) in groups.iter().zip(expected) {
        assert_eq!(common::interpreted_by(group, Dialect::MicroFocus), expected);
    }
    check_groups_by("mf-recursive-parameters", &groups, &[], Dialect::MicroFocus);
}

/// A recursive program passes on a parameter which nothing else sees (L) to one which is shared (X, as the first CALL has N
/// twice): what the second call changes in it is there when that comes back, as they are one storage (HRLHLHPDF307,
/// HRLHLHPDFX02), though the frame of the first call is given back.
#[test]
fn recursive_programs_keep_what_a_shared_parameter_changed_hrlhlhpdf307_hrlhlhpdfx02() {
    let main = program("RHTM", "01 N PIC 9(3) VALUE 1.\n01 M PIC 9(3) VALUE 2.", "", "", "CALL 'RHT' USING N N M DISPLAY N ' ' M STOP RUN.");
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RHT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 0.\n\
               LOCAL-STORAGE SECTION.\n01 K PIC 9(3).\n01 J PIC 9(3).\nLINKAGE SECTION.\n01 X PIC 9(3).\n01 P PIC 9(3).\n01 L PIC 9(3).\n\
               PROCEDURE DIVISION USING X P L.\nADD 1 TO C ADD 1 TO X\n\
               IF C = 1 MOVE 50 TO K MOVE 60 TO J CALL 'RHT' USING L K J END-IF\nDISPLAY X ' ' P ' ' L GOBACK.\nEND PROGRAM RHT.\n";
    let group = vec![main, sub.to_string()];
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "003 050 060\n002 002 003\n002 003\n");
    check_groups_by("mf-recursive-passed-on", &[group], &[], Dialect::MicroFocus);
}

/// The program which runs first gives the system the area as a number (HRLHLHPDF907).
#[test]
fn giving_to_the_system() {
    let group = [program("FIRST", "01 R PIC S9(9) COMP-5.", "", "", "MOVE 3 TO RETURN-CODE GOBACK GIVING 7.")];
    let classes = translated_together(&group, Dialect::MicroFocus).unwrap();
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-exit-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut files = Vec::new();
    for (name, source) in cobaltite_java::runtime(&classes) {
        files.push(format!("{name}.java"));
        std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
    }
    for c in &classes {
        files.push(format!("{}.java", c.name));
        std::fs::write(folder.join(files.last().unwrap()), &c.source).unwrap();
    }
    let made = std::process::Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8"]).args(&files).current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let ran = std::process::Command::new("java").args(common::JAVA_FLAGS).arg(&classes[0].name).current_dir(&folder).output().unwrap();
    assert_eq!(ran.status.code(), Some(7), "{}", String::from_utf8_lossy(&ran.stderr));
    let _ = std::fs::remove_dir_all(&folder);
}

/// RTNCODE-SIZE"8" (HRCDRHCDIR5S), which P64 sets on UNIX (HRCDRHCDIR92): RETURN-CODE is PIC S9(18) COMP in 8
/// bytes, a long in Java, also where a program which is called gives it back through the system area of 8 bytes
/// (HRLHLHPDF804), as in the interpreter.
#[test]
fn return_code_of_eight_bytes_hrcdrhcdir5s() {
    let data = "01 R PIC S9(18) COMP-5.\n01 E PIC -9(18).";
    let main = "MOVE 123456789012345678 TO RETURN-CODE ADD 1 TO RETURN-CODE MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'SUB' MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'SUB' RETURNING R MOVE R TO E DISPLAY E \
                MOVE -3 TO RETURN-CODE CALL 'SUB' ADD RETURN-CODE TO R MOVE R TO E DISPLAY E \
                MOVE 0 TO RETURN-CODE STOP RUN.";
    let group = vec![
        format!("$SET P64\n{}", program("M", data, "", "", main)),
        format!("$SET P64\n{}", program("SUB", "", "", "", "MOVE 5000000000 TO RETURN-CODE GOBACK.")),
    ];
    on_unix(|| check_groups_by("mf-return-code-8", &[group], &[], Dialect::MicroFocus));
    // RTNCODE-SIZE"8" itself, on either platform; addresses then keep 4 bytes, and so does the system area, through
    // which a RETURN-CODE comes back as a MOVE to COMP-5 of 4 bytes (HRLHLHPDF804): its high bytes are cut.
    let alone = "MOVE 123456789012345678 TO RETURN-CODE ADD 1 TO RETURN-CODE MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.";
    let explicit = vec![format!("$SET RTNCODE-SIZE\"8\"\n{}", program("M", data, "", "", alone))];
    check_groups_by("mf-rtncode-size-8", &[explicit], &[], Dialect::MicroFocus);
    let four = "01 R PIC S9(9) COMP-5.\n01 E PIC -9(18).";
    let through = "CALL 'SUB' MOVE RETURN-CODE TO E DISPLAY E CALL 'SUB' RETURNING R MOVE R TO E DISPLAY E \
                   CALL 'GIVER' MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.";
    let area = vec![
        format!("$SET NOP64 RTNCODE-SIZE\"8\"\n{}", program("M", four, "", "", through)),
        format!("$SET NOP64 RTNCODE-SIZE\"8\"\n{}", program("SUB", "", "", "", "MOVE -5000000000 TO RETURN-CODE GOBACK.")),
        // Once with GIVING, so that its class keeps the system area, which then has the RETURN-CODE.
        format!("$SET NOP64 RTNCODE-SIZE\"8\"\n{}", program("GIVER", "01 N PIC 9 VALUE 0.", "", "", "MOVE 5000000000 TO RETURN-CODE IF N = 1 GOBACK GIVING 2 END-IF GOBACK.")),
    ];
    assert_eq!(common::interpreted_by(&area, Dialect::MicroFocus), "-000000000705032704\n-000000000705032704\n 000000000705032704\n");
    check_groups_by("mf-rtncode-size-8-area-4", &[area], &[], Dialect::MicroFocus);
}

/// A RETURN-CODE beyond 4 bytes without a platform stops the run in Java as in the interpreter, by a number, characters, a function and
/// SET (HRCDRHCDIR5S); a caller with 4 bytes gets the low ones of a RETURN-CODE of 8.
#[test]
fn return_code_of_a_size_not_told_hrcdrhcdir5s() {
    let data = "01 X PIC X(10) VALUE '5000000000'.\n01 V PIC S9(11)V99 VALUE 5000000000.5.";
    for (i, statement) in ["MOVE V TO RETURN-CODE", "MOVE X TO RETURN-CODE", "MOVE FUNCTION INTEGER(V) TO RETURN-CODE", "SET RETURN-CODE TO 5000000000"].iter().enumerate() {
        let source = vec![program("M", data, "", "", &format!("DISPLAY 'BEFORE' {statement} DISPLAY 'AFTER' STOP RUN."))];
        let why = "not supported: a RETURN-CODE which does not fit in 4 bytes, as addresses and RETURN-CODE have 8 bytes with P64";
        assert!(common::interpreted_failure(&source, Dialect::MicroFocus).contains(why), "{statement}");
        let failures = common::java_failures(&format!("mf-return-code-untold-{i}"), &[source], Dialect::MicroFocus);
        assert!(failures.contains(why), "{statement}: {failures}");
    }
    // What fits goes on.
    let fits = "MOVE '0000000007' TO X MOVE 7.9 TO V MOVE X TO RETURN-CODE IF RETURN-CODE = 7 DISPLAY 'X' END-IF MOVE V TO RETURN-CODE IF RETURN-CODE = 7 DISPLAY 'V' END-IF MOVE 0 TO RETURN-CODE STOP RUN.";
    let fits = vec![program("M", data, "", "", fits)];
    assert_eq!(common::interpreted_by(&fits, Dialect::MicroFocus), "X\nV\n");
    check_groups_by("mf-return-code-untold-fits", &[fits], &[], Dialect::MicroFocus);
    let caller = program("M", "01 E PIC -9(18).", "", "", "CALL 'SUB' MOVE RETURN-CODE TO E DISPLAY E MOVE 0 TO RETURN-CODE STOP RUN.");
    let low = vec![format!("$SET RTNCODE-SIZE\"4\"\n{caller}"), program("SUB", "", "", "", "MOVE 5000000000 TO RETURN-CODE GOBACK.")];
    on_unix(|| {
        assert_eq!(common::interpreted_by(&low, Dialect::MicroFocus), " 000000000705032704\n");
        check_groups_by("mf-return-code-4-of-8", &[low], &[], Dialect::MicroFocus);
    });
}

/// PERFORM VARYING RETURN-CODE without a platform: each round compares its value with 4 bytes, and one beyond them ends the run
/// (HRCDRHCDIR5S), in Java as in the interpreter.
#[test]
fn perform_varying_return_code_of_a_size_not_told_hrcdrhcdir5s() {
    let data = "01 V PIC S9(11)V99 VALUE 5000000000.5.\n01 M PIC S9(11)V99 VALUE 2147483646.75.\n01 T PIC 9 VALUE 0.\n01 E PIC -9(10).";
    let end = "MOVE RETURN-CODE TO E DISPLAY 'END ' E MOVE 0 TO RETURN-CODE STOP RUN. P. MOVE RETURN-CODE TO E DISPLAY T E.";
    let of = |varying: &str| vec![program("M", data, "", "", &format!("PERFORM P {varying}. {end}"))];
    let fits = [
        ("VARYING RETURN-CODE FROM 1 BY 1 UNTIL RETURN-CODE > 3", "0 0000000001\n0 0000000002\n0 0000000003\nEND  0000000004\n"),
        ("VARYING RETURN-CODE FROM 1.9 BY -1 UNTIL RETURN-CODE < 0", "0 0000000001\n0 0000000000\nEND -0000000001\n"),
        ("VARYING RETURN-CODE FROM M BY 1 UNTIL RETURN-CODE = 2147483647", "0 2147483646\nEND  2147483647\n"),
        ("WITH TEST AFTER VARYING RETURN-CODE FROM 1 BY 1 UNTIL RETURN-CODE > 1", "0 0000000001\n0 0000000002\nEND  0000000002\n"),
        ("VARYING T FROM 1 BY 1 UNTIL T > 2 AFTER RETURN-CODE FROM 5 BY 1 UNTIL RETURN-CODE > 5", "1 0000000005\n2 0000000005\nEND  0000000005\n"),
    ];
    for (i, (varying, expected)) in fits.iter().enumerate() {
        assert_eq!(common::interpreted_by(&of(varying), Dialect::MicroFocus), *expected, "{varying}");
        check_groups_by(&format!("mf-return-code-varying-{i}"), &[of(varying)], &[], Dialect::MicroFocus);
    }
    let why = "not supported: a RETURN-CODE which does not fit in 4 bytes, as addresses and RETURN-CODE have 8 bytes with P64";
    for (i, varying) in ["VARYING RETURN-CODE FROM V BY 1 UNTIL RETURN-CODE > 0", "VARYING RETURN-CODE FROM 2147483647 BY 1 UNTIL RETURN-CODE < 0", "WITH TEST AFTER VARYING RETURN-CODE FROM -2147483648 BY -1 UNTIL RETURN-CODE > 0"].iter().enumerate() {
        assert!(common::interpreted_failure(&of(varying), Dialect::MicroFocus).contains(why), "{varying}");
        let failures = common::java_failures(&format!("mf-return-code-varying-beyond-{i}"), &[of(varying)], Dialect::MicroFocus);
        assert!(failures.contains(why), "{varying}: {failures}");
    }
}

/// A CALL between programs whose RETURN-CODE differ in size, through the system area, is refused when it is made
/// (HRCDRHCDIR5S), in Java as in the interpreter; one which is not made does not stop the run.
#[test]
fn return_codes_of_other_sizes_hrcdrhcdir5s() {
    let main = |procedure: &str| format!("$SET P64\n{}", program("M", "01 F PIC 9 VALUE 0.", "", "", procedure));
    let sub = format!("$SET P64 RTNCODE-SIZE\"4\"\n{}", program("SUB", "", "", "", "MOVE 7 TO RETURN-CODE GOBACK."));
    let not_made = vec![main("DISPLAY 'BEFORE' IF F = 1 CALL 'SUB' END-IF DISPLAY 'AFTER' STOP RUN."), sub.clone()];
    on_unix(|| check_groups_by("mf-return-codes-not-made", &[not_made], &[], Dialect::MicroFocus));
    let made = vec![main("DISPLAY 'BEFORE' CALL 'SUB' DISPLAY 'AFTER' STOP RUN."), sub];
    let why = "M calls SUB, whose RETURN-CODE has 4 bytes and its own 8";
    let (interpreted, failures) = on_unix(|| {
        (common::interpreted_failure(&made, Dialect::MicroFocus), common::java_failures("mf-return-codes-made", &[made.clone()], Dialect::MicroFocus))
    });
    assert!(interpreted.contains(why), "{interpreted}");
    assert!(failures.contains(why), "{failures}");
    on_unix(|| check_groups_by("mf-return-codes-made-shown", &[made], &[], Dialect::MicroFocus));
}

/// Records of different lengths as Micro Focus has them (run.files.length-of-record =
/// "micro-focus"): a header of 128 bytes, and one before each record, of 4 bytes if records
/// can have 4095 or more. The files are compared as well.
#[test]
fn files_with_headers() {
    let select = "SELECT F ASSIGN TO '@/v.dat' ORGANIZATION SEQUENTIAL FILE STATUS FS.\n\
                  SELECT W ASSIGN TO '@/w.dat' ORGANIZATION SEQUENTIAL FILE STATUS FS.\n\
                  SELECT P ASSIGN TO '@/plain.dat' ORGANIZATION SEQUENTIAL FILE STATUS FS.";
    let files = "FD F RECORD VARYING FROM 2 TO 10 DEPENDING ON L.\n01 R PIC X(10).\n\
                 FD W RECORD VARYING FROM 1 TO 5000 DEPENDING ON L.\n01 RW PIC X(5000).\n\
                 FD P RECORD VARYING FROM 1 TO 10 DEPENDING ON L.\n01 RP PIC X(10).";
    let data = "01 FS PIC XX.\n01 L PIC 9(4).\n01 N PIC 9.";
    let procedure = "OPEN OUTPUT F. MOVE 'abc' TO R MOVE 3 TO L WRITE R. MOVE 'abcdefghij' TO R MOVE 10 TO L WRITE R. \
                     MOVE 'xy' TO R MOVE 2 TO L WRITE R. CLOSE F. \
                     OPEN I-O F. READ F. DISPLAY L ':' R. READ F. MOVE 'ABCDEFGHIJ' TO R REWRITE R. DISPLAY FS. CLOSE F. \
                     OPEN EXTEND F. MOVE 'last' TO R MOVE 4 TO L WRITE R. CLOSE F. \
                     OPEN INPUT F. PERFORM 5 TIMES READ F AT END DISPLAY 'END' NOT AT END DISPLAY L ':' R END-READ END-PERFORM. CLOSE F. \
                     OPEN OUTPUT W. MOVE ALL 'w' TO RW MOVE 4100 TO L WRITE RW. MOVE 'z' TO RW MOVE 1 TO L WRITE RW. CLOSE W. \
                     OPEN INPUT W. READ W. DISPLAY L RW(4099:2). READ W. DISPLAY L RW(1:3). CLOSE W. \
                     OPEN INPUT P. DISPLAY FS. \
                     OPEN EXTEND W. DISPLAY FS. STOP RUN.";
    let group = vec![with_files("HEADED", select, files, data, procedure)];
    check_groups_by("mf-headed", &[group], &[("plain.dat", b"no header here\n")], Dialect::MicroFocus);
}

/// RECORD CONTAINS with more characters than the records: with RECMODE"F" the file has records of one
/// length, that of the clause (run.files.record-contains = "fixed", HRCDRHCDIR5H, HRLHLHPDF40J), and WRITE
/// of a shorter record gives it what the record area has after the record.
#[test]
fn record_contains_more_than_the_records_hrcdrhcdir5h_hrlhlhpdf40j() {
    let select = "SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS FS.";
    let files = "FD F RECORD CONTAINS 6 CHARACTERS.\n01 R PIC X(4).\n01 Q PIC X(2).";
    let data = "01 FS PIC XX.\n01 W PIC X(8).";
    let procedure = "OPEN OUTPUT F. WRITE R FROM 'abcd'. MOVE 'yz' TO Q. WRITE Q. DISPLAY FS. CLOSE F.\n\
                     OPEN INPUT F. READ F INTO W. DISPLAY FS ' ' R '|' W '|'. READ F. DISPLAY FS ' ' Q R '|'. CLOSE F. STOP RUN.";
    let group = vec![with_files("CONTAINS", select, files, data, procedure)];
    check_groups_by("mf-record-contains", &[group], &[], Dialect::MicroFocus);
}

/// LINE SEQUENTIAL as Micro Focus has it (run.files.line-sequential = "micro-focus"): a NUL
/// before each control character, tabs to the next column after a multiple of 8, and REWRITE
/// of a line which is as long on disk.
#[test]
fn lines_of_micro_focus() {
    let select = "SELECT F ASSIGN TO '@/lines.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.\n\
                  SELECT G ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let files = "FD F.\n01 R PIC X(20).\nFD G.\n01 RG PIC X(20).";
    let data = "01 FS PIC XX.";
    let procedure = "OPEN OUTPUT F. MOVE 'one' TO R WRITE R. MOVE 'a' TO R MOVE X'01' TO R(2:1) MOVE 'b  ' TO R(3:) WRITE R. \
                     MOVE 'three' TO R WRITE R. CLOSE F. \
                     OPEN I-O F. READ F. MOVE 'ONE' TO R REWRITE R. DISPLAY FS. READ F. \
                     IF R(2:1) = X'01' DISPLAY 'NUL TAKEN AWAY' END-IF. READ F. MOVE 'three!' TO R REWRITE R. DISPLAY FS. CLOSE F. \
                     OPEN EXTEND F. MOVE 'four' TO R WRITE R. CLOSE F. \
                     OPEN INPUT F. PERFORM 5 TIMES READ F AT END DISPLAY 'END' NOT AT END DISPLAY '[' R ']' END-READ END-PERFORM. CLOSE F. \
                     OPEN INPUT G. READ G. DISPLAY '[' RG ']'. READ G. DISPLAY '[' RG ']'. CLOSE G. STOP RUN.";
    let group = vec![with_files("MFLINES", select, files, data, procedure)];
    on_unix(|| check_groups_by("mf-lines", &[group], &[("in.txt", b"a\tb\tc\n12345678\tx\n")], Dialect::MicroFocus));
}

/// Lines end with x"0D0A" on Windows and with x"0A" on UNIX (BKFHFHORGSS005): by `platform` of the rules, in Java
/// as in the interpreter, whichever machine runs the test. The file is read back in records of 3 bytes, which
/// show the end of the line, and the files the two write are compared byte for byte.
#[test]
fn line_ends_by_the_platform_bkfhfhorgss005() {
    use cobaltite_semantics::Platform;
    let select = "SELECT F ASSIGN TO '@/ends.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.\n\
                  SELECT B ASSIGN TO '@/ends.txt' ORGANIZATION SEQUENTIAL FILE STATUS FS.\n\
                  SELECT G ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let files = "FD F.\n01 R PIC X(4).\nFD B.\n01 RB PIC X(3).\nFD G.\n01 RG PIC X(4).";
    let data = "01 FS PIC XX.";
    for (platform, read) in [(Platform::Windows, "OPEN INPUT G. READ G. DISPLAY '[' RG ']' FS. READ G. DISPLAY '[' RG ']' FS. CLOSE G."), (Platform::Unix, "")] {
        let procedure = format!(
            "OPEN OUTPUT F. MOVE 'AB' TO R WRITE R. MOVE 'C' TO R WRITE R. CLOSE F. \
             OPEN INPUT B. READ B. IF RB(3:1) = X'0D' DISPLAY 'CR' END-IF. IF RB(3:1) = X'0A' DISPLAY 'LF' END-IF. CLOSE B. \
             {read} STOP RUN."
        );
        let group = vec![with_files("LINEENDS", select, files, data, &procedure)];
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(platform);
        common::with_rules(rules, || check_groups_by("mf-line-ends", &[group], &[("in.txt", b"AB\r\nC\n")], Dialect::MicroFocus));
    }
    // On UNIX a line read with x"0D0A" has a control character without a NUL before it, which ends the program as
    // not known, in Java as in the interpreter (HRRTRHRTSW0N). The file is where both find it.
    let crlf = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-crlf.txt", std::process::id()));
    std::fs::write(&crlf, b"AB\r\nC\n").unwrap();
    let select = format!("SELECT G ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.", crlf.display().to_string().replace('\\', "/"));
    let procedure = "DISPLAY 'BEFORE'. OPEN INPUT G. READ G. DISPLAY 'NOT HERE'. CLOSE G. STOP RUN.";
    let group = vec![with_files("CRLFUNIX", &select, "FD G.\n01 RG PIC X(4).", data, procedure)];
    on_unix(|| check_groups_by("mf-crlf-unix", &[group.clone()], &[], Dialect::MicroFocus));
    let failures = on_unix(|| common::java_failures("mf-crlf-unix-failure", &[group], Dialect::MicroFocus));
    assert!(failures.contains("not supported: reading G, as it is not known what Micro Focus does with a control character without a NUL"), "{failures}");
    let _ = std::fs::remove_file(&crlf);
}

/// Where the rules do not tell the platform, a line sequential file of Micro Focus is neither written nor read, in
/// Java as in the interpreter, whichever machine runs the test: its lines end by the platform (BKFHFHORGSS005). The
/// reason tells how to set `platform`.
#[test]
fn lines_without_platform_refused_bkfhfhorgss005() {
    let input = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-no-platform.txt", std::process::id()));
    std::fs::write(&input, b"AB\n").unwrap();
    let data = "01 FS PIC XX.";
    let write = with_files(
        "NOPLATW",
        "SELECT F ASSIGN TO '@/out.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.",
        "FD F.\n01 R PIC X(4).",
        data,
        "DISPLAY 'BEFORE'. OPEN OUTPUT F. MOVE 'AB' TO R WRITE R. DISPLAY 'NOT HERE'. CLOSE F. STOP RUN.",
    );
    let select = format!("SELECT G ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.", input.display().to_string().replace('\\', "/"));
    let read = with_files("NOPLATR", &select, "FD G.\n01 RG PIC X(4).", data, "DISPLAY 'BEFORE'. OPEN INPUT G. READ G. DISPLAY 'NOT HERE'. CLOSE G. STOP RUN.");
    let groups = [vec![write], vec![read]];
    check_groups_by("mf-no-platform", &groups, &[], Dialect::MicroFocus);
    let failures = common::java_failures("mf-no-platform-failures", &groups, Dialect::MicroFocus);
    let why = format!(
        "as Micro Focus ends lines with x\"0D0A\" on Windows and with x\"0A\" on UNIX (BKFHFHORGSS005), and the rules do not tell the platform: {}",
        cobaltite_semantics::Platform::HOW_TO_SET
    );
    for what in ["writing F", "reading G"] {
        assert!(failures.contains(&format!("not supported: {what}, {why}")), "{what}: {failures}");
    }
    let _ = std::fs::remove_file(&input);
}

/// Level 78: expressions, LENGTH OF and SIZE OF, in a PICTURE and in OCCURS.
#[test]
fn constants_of_level_78() {
    check("mf-78", "78 K1 VALUE 'A'.\n78 K2 VALUE 1 + 2 * 3.\n78 K3 VALUE 5 - 2.\n78 K4 VALUE 10 - (2 * 3).\n78 K5 VALUE 6 AND 3.\n\
                    78 K6 VALUE 6 AND NOT 3.\n78 K7 VALUE 6 EXCLUSIVE OR 3.\n78 K8 VALUE K2 * 2.\n\
                    78 K9 VALUE LENGTH OF \"AB\" + LENGTH OF 12.5 + SIZE OF ZERO.\n78 K10 VALUE 7 / 2.\n01 T PIC X(K2).\n\
                    01 G.\n 05 A PIC X(3).\n 05 B PIC 9(4) COMP.\n01 G9 PIC X.\n78 L1 VALUE LENGTH OF G.\n78 L2 VALUE SIZE OF A + L1 * 2.\n\
                    78 N VALUE 3.\n01 U.\n 05 E PIC X OCCURS N.\n01 V PIC 9(N) VALUE 123.",
          "DISPLAY K1 ' ' K2 ' ' K3 ' ' K4 ' ' K5 ' ' K6 ' ' K7 ' ' K8 ' ' K9 ' ' K10. MOVE ALL 'x' TO T DISPLAY T. \
           DISPLAY L1 ' ' L2. MOVE 'abc' TO U DISPLAY U ' ' E(N) ' ' V. STOP RUN.");
}

/// BINARY(n) and COMP-5(n) take n bytes; COMP-X keeps all the values of its bytes, in a group
/// too, and the bytes are in the order of the machine for COMP-5.
#[test]
fn binary_of_bytes_and_comp_x() {
    check("mf-binary-n", "01 G USAGE COMP(2).\n 05 A PIC 9(9).\n 05 B PIC 9 COMP.\n 05 C PIC 9(4) BINARY(3).\n 05 D PIC X(5) DISPLAY.\n\
                          01 C2 PIC S9(4) BINARY(3).\n01 X REDEFINES C2 PIC X(3).\n01 N PIC 9(2) COMP-5(4).\n01 E PIC -9(5).",
          "DISPLAY LENGTH OF G. MOVE -1234 TO C2 ADD 1 TO C2 MOVE C2 TO E DISPLAY E. MOVE 258 TO C2 IF X = X'000102' DISPLAY 'BE' END-IF. \
           MOVE 42 TO N MOVE N TO E DISPLAY E. MOVE 12345 TO C2 MOVE C2 TO E DISPLAY E. STOP RUN.");
    check("mf-comp-x", "01 X PIC X(2) COMP-X VALUE 513.\n01 Y PIC 9(3) COMP-X VALUE 255.\n01 E PIC -9(5).\n\
                        01 G.\n 05 GX PIC X(2) COMP-X VALUE 513.\n 05 GY PIC 9(3) COMP-X VALUE 255.\n 05 GZ PIC S9(3) COMP-5 VALUE 2.\n\
                        01 H REDEFINES G PIC X(6).",
          "MOVE X TO E DISPLAY E ADD 1 TO Y MOVE Y TO E DISPLAY E. MOVE GX TO E DISPLAY E ADD 1 TO GY MOVE GY TO E DISPLAY E \
           IF H(1:2) = X'0201' DISPLAY 'LITTLE' END-IF IF H(1:2) = X'0102' DISPLAY 'BIG' END-IF MOVE H TO G MOVE GZ TO E DISPLAY E \
           SUBTRACT 40000 FROM GZ MOVE GZ TO E DISPLAY E MOVE X'0304' TO H(1:2) MOVE GX TO E DISPLAY E. STOP RUN.");
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D PIC 9(10).\nLINKAGE SECTION.\n\
               01 P PIC 9(9) COMP-X.\nPROCEDURE DIVISION USING P.\nMOVE P TO D DISPLAY D\nGOBACK.\nEND PROGRAM S.\n".to_string();
    check_groups_by("mf-literal-to-comp-x", &[vec![source("M", "01 Z PIC X.", "CALL 'S' USING 42 CALL 'S' USING -1 STOP RUN."), sub]],
                    &[], Dialect::MicroFocus);
}

/// COMP-5 holds a number "to the largest binary number for which the allocated storage has space" (HRLHLHCLANU943,
/// gor1gbCfj_mv7KpGDb7mTQ), so that its Java type and the intermediate results have room for it (T0649), without a sign in 8
/// bytes too; the lowest numbers of 4 bytes have no counterpart with the other sign in an `int`.
#[test]
fn arithmetic_with_all_the_bytes_of_comp_5_hrlhlhclanu943() {
    let data = "01 H PIC S9(4) COMP-5.\n01 F PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n01 B PIC 9(18) COMP-5 VALUE 999999999999999999.\n\
                01 L PIC S9(9) COMP-5.\n01 G.\n 05 GB PIC 9(18) COMP-5.\n01 GX REDEFINES G PIC X(8).\n01 E PIC -(19)9.";
    let shown = ["ADD 1 H GIVING E", "MULTIPLY H BY H GIVING E", "ADD 1 F GIVING E", "MULTIPLY 2 BY F GIVING E", "MULTIPLY W BY 2 GIVING E", "COMPUTE E = H * W + H",
                 "COMPUTE E = F * F", "COMPUTE E = - L", "COMPUTE E = FUNCTION ABS(L)", "COMPUTE E = L * H"];
    let shown = shown.map(|s| format!("{s} DISPLAY E.\n")).concat();
    let procedure = format!(
        "MOVE 32767 TO H MOVE 2147483647 TO F MOVE 4294967295 TO W MOVE -2147483648 TO L. DISPLAY H DISPLAY F DISPLAY W DISPLAY L.\n{shown}\
         MOVE -2147483648 TO F DISPLAY F. IF W > F DISPLAY 'ABOVE' END-IF. MULTIPLY 9 BY B DISPLAY B. ADD B TO B. COMPUTE E = B / 10 DISPLAY E.\n\
         IF B > 999999999999999999 DISPLAY 'LARGE' END-IF. MOVE B TO GB MOVE 0 TO B MOVE GB TO B COMPUTE E = B - GB + 1 DISPLAY E.\n\
         MOVE HIGH-VALUES TO GX. COMPUTE E = GB / 10 DISPLAY E. STOP RUN."
    );
    let program = [source("WHOLE", data, &procedure)];
    let lines = |numbers: &[i64]| numbers.iter().map(|n| format!("{n:>20}\n")).collect::<String>();
    let expected = format!(
        "+32767\n+2147483647\n4294967295\n-2147483648\n{}-2147483648\nABOVE\n8999999999999999991\n{}LARGE\n{}",
        lines(&[32768, 1073676289, 2147483648, 4294967294, 8589934590, 140733193388032, 4611686014132420609, 2147483648, 2147483648, -70366596694016]),
        lines(&[1799999999999999998]),
        lines(&[1, 1844674407370955161])
    );
    assert_eq!(common::interpreted_by(&program, Dialect::MicroFocus), expected);
    check_groups_by("mf-comp-5-whole", &[program.to_vec()], &[], Dialect::MicroFocus);
}

/// Powers with ARITHMETIC"MF": the exact power cut to 40 digits; 0 to a power not above zero
/// is a size error.
#[test]
fn powers_of_forty_digits() {
    check("mf-powers", "01 N PIC 9(3) VALUE 0.\n01 M PIC S9(3)V99 VALUE 0.\n01 X PIC -9(3).99.\n01 A PIC S9(3) VALUE -3.\n\
                        01 Z PIC 9 VALUE 0.\n01 H PIC 9(38) VALUE 0.\n01 E PIC 9 VALUE 3.",
          "COMPUTE N = A ** 2 DISPLAY N. COMPUTE N = 10 ** 39 + 1 - 10 ** 39 DISPLAY N. COMPUTE N = 10 ** 41 + 1 - 10 ** 41 DISPLAY N. \
           COMPUTE N = 2 ** 3 ** 2 DISPLAY N. COMPUTE M = 2 ** -2 MOVE M TO X DISPLAY X. COMPUTE M = A ** E MOVE M TO X DISPLAY X. \
           COMPUTE N = Z ** -1 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N. COMPUTE N = Z ** Z ON SIZE ERROR DISPLAY 'SE' END-COMPUTE. \
           COMPUTE H = 7 ** 45 DISPLAY H. COMPUTE M ROUNDED = 3 ** -3 MOVE M TO X DISPLAY X. \
           COMPUTE N = Z ** -1 DISPLAY 'ON' N. COMPUTE N = Z ** 2 + 1 DISPLAY N. STOP RUN.");
}

/// TYPEDEF of groups and of elementary items.
#[test]
fn typedef() {
    check("mf-typedef", "01 STRUCT-1 TYPEDEF.\n   05 PART-1 PIC X(20).\n   05 PART-2 PIC X(10).\n01 USHORT PIC 9(4) COMP-5 TYPEDEF.\n\
                         01 A.\n   05 B STRUCT-1.\n   05 X USHORT.",
          "MOVE 'Hello' TO PART-1 OF B MOVE 42 TO X DISPLAY PART-1 OF B DISPLAY PART-2 OF B DISPLAY X. STOP RUN.");
}

/// TYPEDEF at level 77 on an elementary item, as at level 01 (HRLHLHEXAM02, HRLHLHEXAM01, prh2cp; the syntax rule of
/// HRLHLHPDF40P says 01; T0549, T0550): Java does what run does.
#[test]
fn typedef_at_level_77_hrlhlhexam02() {
    check("mf-typedef-77", "77 USHORT PIC 9(4) COMP-5 TYPEDEF.\n77 INT PIC S9(9) COMP-5 IS TYPEDEF.\n\
                            01 A.\n   05 X USHORT.\n   05 N USAGE INT.\n77 Y USAGE USHORT.",
          "MOVE 42 TO X MOVE 7 TO Y MOVE -5 TO N DISPLAY X DISPLAY Y DISPLAY N. STOP RUN.");
    // A TYPEDEF of level 05 is not translated, as it is not run.
    let level_05 = source("MFPROG", "01 G.\n   05 S PIC 9 TYPEDEF.\n01 X PIC 9.", "DISPLAY X. STOP RUN.");
    let errors = translated_together(&[level_05], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("TYPEDEF is only for an item of level 01 or 77, not of level 05")), "{errors:?}");
}

/// FDCLEAR (HRCDRHCDIR35): after each WRITE the record area has the value of DEFAULTBYTE, also
/// after one for a closed file; not for a file with SAME RECORD AREA.
#[test]
fn record_cleared_after_write() {
    let program = |id: &str, set: &str, same: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/fd.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\n\
             SELECT G ASSIGN TO '@/unused' ORGANIZATION LINE SEQUENTIAL.\n{same}DATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X(4).\n01 Q PIC X(2).\nFD G.\n01 RG PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F MOVE 'ABCD' TO R WRITE R DISPLAY '[' R ']' MOVE 'XY' TO Q WRITE Q \
             DISPLAY '[' R ']' CLOSE F WRITE R DISPLAY S '[' R ']' STOP RUN.\n"
        )
    };
    let groups = [
        vec![program("T1", "$SET FDCLEAR\n", "")],
        vec![program("T2", "$SET FDCLEAR\"1\" DEFAULTBYTE\"0\"\n", "")],
        vec![program("T3", "$SET FDCLEAR\n", "I-O-CONTROL.\nSAME RECORD AREA FOR F G.\n")],
    ];
    on_unix(|| check_groups_by("mf-fdclear", &groups, &[], Dialect::MicroFocus));
}

/// DECLARE (GUID-E7356F19) outside of parameterized sections.
#[test]
fn declare() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. DECL.\nPROCEDURE DIVISION.\nMAIN SECTION.\n    DECLARE D1 AS BINARY-LONG = 3\n    \
                   DISPLAY D1\n    DECLARE D2 AS BINARY-LONG = D1 * 4 + 1\n    DECLARE D4 AS BINARY-SHORT = D2 / 3\n    \
                   DISPLAY D2 ' ' D4\n    GOBACK.\n";
    check_groups_by("mf-declare", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

/// FDCLEAR for files with keys: the record area is cleared right after the WRITE, before
/// INVALID KEY, NOT INVALID KEY and the declaratives, but not when the key was invalid (HRLHLHPDFC0E).
#[test]
fn record_cleared_after_write_with_keys() {
    let program = |id: &str, organization: &str, status: &str, procedure: &str| {
        format!(
            "$SET FDCLEAR\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/{id}.dat' {organization}{status}.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R.\n 05 K PIC X(2).\n 05 V PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9(4).\n\
             PROCEDURE DIVISION.\n{procedure} STOP RUN.\n"
        )
    };
    let indexed = "ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K";
    let relative = "ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N";
    let phrases = "OPEN OUTPUT F MOVE 'k1abcd' TO R WRITE R INVALID KEY DISPLAY 'BAD[' R ']' \
                   NOT INVALID KEY DISPLAY 'OK[' R ']' END-WRITE \
                   MOVE 'k1efgh' TO R WRITE R INVALID KEY DISPLAY 'BAD[' R ']' NOT INVALID KEY DISPLAY 'OK[' R ']' END-WRITE \
                   MOVE 'k2ijkl' TO R WRITE R DISPLAY '[' R ']' CLOSE F.";
    let only_invalid = "OPEN OUTPUT F MOVE 'k1abcd' TO R WRITE R INVALID KEY DISPLAY 'BAD' END-WRITE DISPLAY '[' R ']' \
                        MOVE 'k1efgh' TO R WRITE R INVALID KEY DISPLAY 'BAD[' R ']' END-WRITE CLOSE F.";
    let relative_phrases = "OPEN OUTPUT F MOVE 1 TO N MOVE 'k1abcd' TO R WRITE R INVALID KEY DISPLAY 'BAD[' R ']' \
                            NOT INVALID KEY DISPLAY 'OK[' R ']' END-WRITE \
                            MOVE 'k1efgh' TO R WRITE R INVALID KEY DISPLAY 'BAD[' R ']' END-WRITE CLOSE F.";
    let groups = [
        vec![program("K1", indexed, "", phrases)],
        vec![program("K2", indexed, " FILE STATUS S", &format!("{phrases} DISPLAY S"))],
        vec![program("K3", indexed, "", only_invalid)],
        vec![program("K4", indexed, " FILE STATUS S", &format!("{only_invalid} DISPLAY S"))],
        vec![program("K5", relative, "", relative_phrases)],
    ];
    check_groups_by("mf-fdclear-keys", &groups, &[], Dialect::MicroFocus);
}

/// Parameterized sections (GUID-5F718DAC of Visual COBOL 9.0), with the examples of GUID-B798A606:
/// PERFORM with arguments and RETURNING, sections as functions, also inside the arguments of
/// others, default values, BY REFERENCE of an item and of a group, BY CONTENT, and a section
/// which performs itself.
#[test]
fn parameterized_sections() {
    let examples = [
        ("", "declare i0 as binary-long perform m2(3) returning i0 display \"i0 = \" i0\n\
              declare i1 as binary-long = m2(4) display \"i1 = \" i1 goback.\n\
              m2 section (i1 as binary-long) returning ret as binary-long.\ncompute ret = i1 + 1."),
        ("", "declare i1 as binary-long = m1() display \"i1 = \" i1\n\
              declare i2 as binary-long = m2(4) display \"i2 = \" i2 goback.\n\
              m1 section() returning ret as binary-long.\nmove 103 to ret.\n\
              m2 section(i1 as binary-long) returning ret as binary-long.\nadd 1 to i1 giving ret."),
        ("", "display a(b(3)) goback.\na section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 + 2.\n\
              b section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 3."),
        ("", "display a(b(3), b(5)) display a(b(3), c(5)) display a(b(3), 7) display a(8, c(5))\n\
              display a(8, 9 + c(5)) display b(a(8, 9 + c(5))) goback.\n\
              a section(i1 as binary-long, i2 as binary-long) returning ret as binary-long.\ncompute ret = i1 + i2.\n\
              b section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 3.\n\
              c section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 4."),
        ("", "declare i1 as binary-long = m2(4) display \"i1 = \" i1\n\
              compute i1 = m2() display \"i1 using optional param = \" i1 goback.\n\
              m2 section(i1 as binary-long = 998) returning ret as binary-long.\ncompute ret =i1 + 1."),
        ("01 n1 binary-long value 2.", "perform a(reference n1) display \"Value on exit = \" n1 goback.\n\
              a section(reference i1 as binary-long).\ndisplay \"value on entry = \" i1 move 999 to i1."),
        ("01 td typedef.\n03 pic x.\n03 n1 pic 9(4).\n03 pic x.\n03 x1 pic x(40).\n01 g1 td.",
         "move 1234 to n1 of g1. display \"value before = \" n1 of g1.\nperform a(reference g1).\n\
              display \"value on exit = \" n1 of g1. goback.\n\
              a section (reference g2 as td).\ndisplay \"value on entry = \" n1 of g2 move 999 to n1 of g2."),
        ("", "display fib(10) goback.\nfib section (n as binary-long) returning r as binary-long.\n\
              declare k as binary-long = n\nif n < 2 move n to r exit section end-if\n\
              compute r = fib(n - 1) + fib(n - 2)\nif k not = n display \"changed\" end-if."),
        ("01 n1 binary-long value 2.", "perform a(content n1) display n1 goback.\na section(reference i1 as binary-long).\nmove 5 to i1 display i1."),
        ("01 n1 binary-long value 2.", "if sq(n1) > 3 display \"big \" sq(3) else display \"small\" end-if goback.\n\
              sq section(i as binary-long) returning r as binary-long.\ndeclare k as binary-long\nadd 1 to k compute r = i * i + k."),
        // Control does not go on into a parameterized section.
        ("", "display \"before\".\na section(i1 as binary-long).\ndisplay i1."),
    ];
    let groups: Vec<Vec<String>> =
        examples.iter().enumerate().map(|(n, (data, procedure))| vec![source(&format!("PS{n}"), data, procedure)]).collect();
    check_groups_by("mf-sections", &groups, &[], Dialect::MicroFocus);
}

/// A parameter BY REFERENCE is the storage of its argument: the section sees what it changes by
/// the name of the argument too, also when the same record is passed twice, or a part of a record,
/// and also when it performs itself. The argument has the definition of the parameter.
#[test]
fn parameterized_section_with_its_argument_by_name() {
    let data = "01 n1 binary-long value 2.\n01 g.\n 05 g1 pic x(3) value 'abc'.\n 05 g2 pic 9(3) value 12.\n\
                01 td typedef.\n 03 t1 pic x(3).\n 03 t2 pic 9(3).\n01 t3 typedef pic x(3).\n01 tn typedef pic 9(3).";
    let examples = [
        "perform a(reference n1) display n1 goback.\na section(reference i1 as binary-long).\nmove 5 to i1 display n1 add 1 to n1 display i1.",
        "perform b(reference g1, reference g) display g goback.\nb section(reference x as t3, reference y as td).\n\
         move 'xyz' to x display t1 of y move 7 to t2 of y display g ' ' x.",
        "perform sx(reference g2, 3) display g goback.\nsx section(reference k as tn, m as binary-long).\n\
         add 1 to k display g2 ' ' k ' ' m if m > 0 perform sx(reference g2, m - 1) end-if display 'back ' m ' ' k ' ' g2.",
    ];
    let groups: Vec<Vec<String>> = examples.iter().enumerate().map(|(n, p)| vec![source(&format!("PSALIAS{n}"), data, p)]).collect();
    check_groups_by("mf-sections-shared", &groups, &[], Dialect::MicroFocus);
}

/// A parameterized section of a program inside another, whose items come after those of the
/// outer program: BY REFERENCE has to be of its own items.
#[test]
fn parameterized_section_of_a_nested_program() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PSOUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 o1 binary-long value 7.\n01 o2 pic x(3) value 'abc'.\nPROCEDURE DIVISION.\n\
                   call 'PSINNER' display o1 goback.\n\
                   IDENTIFICATION DIVISION.\nPROGRAM-ID. PSINNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 n1 binary-long value 2.\n01 n2 binary-long value 5.\nPROCEDURE DIVISION.\n\
                   perform a(reference n2) display n1 \" \" n2 goback.\n\
                   a section(reference i1 as binary-long).\nadd 10 to i1.\n\
                   END PROGRAM PSINNER.\nEND PROGRAM PSOUTER.\n";
    check_groups_by("mf-sections-nested", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

/// FASTINIT, the default: INITIALIZE gives the other elements of a table of groups the FILLER
/// items of the first one (the page FASTINIT).
#[test]
fn initialize_of_tables_with_filler() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).\n\
                01 N.\n  05 NO OCCURS 2.\n    10 FILLER PIC X.\n    10 NI OCCURS 2.\n      15 FILLER PIC X.\n      15 NX PIC X.\n\
                01 NV REDEFINES N PIC X(10).\n\
                01 W.\n  05 WE OCCURS 3.\n    10 FILLER PIC X VALUE '*'.\n    10 WX PIC 9.\n";
    let procedure = "MOVE 'abcdef' TO TV INITIALIZE T DISPLAY TV MOVE 'abcdefghij' TO NV INITIALIZE N DISPLAY NV \
                     MOVE 'x' TO TX(2) INITIALIZE TE(2) DISPLAY TV \
                     MOVE 'abcdefghij' TO NV INITIALIZE NO(2) DISPLAY NV MOVE 'abcdef' TO TV \
                     INITIALIZE T REPLACING ALPHANUMERIC BY 'z' DISPLAY TV \
                     INITIALIZE W DISPLAY W MOVE 7 TO WX(3) DISPLAY WX(3) STOP RUN.";
    check("mf-fastinit", data, procedure);
    // [MF] FASTINIT copies the FILLER items of the first element with the marks of undefined bytes, also over a shorter record
    // (run.files.rest-of-area = "undefined"): what the first has undefined is so in all, and a later one gets the value of the first,
    // through a nested table too (CHK-267, 268, 270, 271; HRLHLHPDF90B).
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.run.rest_of_area = Some(cobaltite_rules::RestOfArea::Undefined);
    common::with_rules(rules, || {
        let select = "SELECT F ASSIGN TO \"f.dat\".";
        let files = "FD F RECORD VARYING FROM 1 TO 6.\n01 G.\n 05 E OCCURS 3.\n  10 V PIC X.\n  10 FILLER PIC X.\n01 R2 PIC X(1).";
        let data = "";
        let procedure = "OPEN OUTPUT F MOVE \"aBcDeF\" TO G WRITE G MOVE \"X\" TO R2 WRITE R2 CLOSE F \
                         OPEN INPUT F READ F READ F INITIALIZE G DISPLAY \"[\" G \"]\" STOP RUN.";
        let group = vec![with_files("MFMARKS", select, files, data, procedure)];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "[      ]\n");
        check_groups_by("mf-fastinit-marks", &[group], &[], Dialect::MicroFocus);
        let files = "FD F RECORD VARYING FROM 4 TO 10.\n01 G.\n 05 O OCCURS 2.\n  10 FILLER PIC X.\n  10 I OCCURS 2.\n\
                     15 FILLER PIC X.\n   15 V PIC X.\n01 R2 PIC X(4).";
        let procedure = "OPEN OUTPUT F MOVE \"01x3\" TO G WRITE G MOVE \"01x3\" TO R2 WRITE R2 CLOSE F \
                         OPEN INPUT F READ F READ F INITIALIZE G DISPLAY \"[\" G \"]\" STOP RUN.";
        let group = vec![with_files("MFNESTED", select, files, data, procedure)];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "[01 1 01 1 ]\n");
        check_groups_by("mf-fastinit-nested", &[group], &[], Dialect::MicroFocus);
    });
}

/// NOFASTINIT, the default of Enterprise Developer 2.1 to 2.3 Update 2 (GUID-4ADDAE29 of each; FASTINIT from 3.0): there
/// INITIALIZE leaves the FILLER items of the other elements as they are, in Java as in the interpreter. T0399.
#[test]
fn initialize_of_tables_without_fastinit_2_3_guid_4addae29() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).\n";
    let procedure = "MOVE 'abcdef' TO TV INITIALIZE T DISPLAY TV MOVE 'abcdef' TO TV INITIALIZE TE(2) DISPLAY TV STOP RUN.";
    let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.3")).clone();
    common::with_rules(rules, || check("mf-nofastinit-2-3", data, procedure));
}

/// A program with a LOCAL-STORAGE SECTION is recursive (HRLHLHPDFX02, HRLHLHPDF306): each call has
/// its own LOCAL-STORAGE and parameters, and WORKING-STORAGE is shared.
#[test]
fn recursion_by_local_storage() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RECMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 N PIC 9(2) VALUE 4.\n01 R PIC 9(4).\nPROCEDURE DIVISION.\n\
         CALL 'RECF' USING N R\nDISPLAY R\nSTOP RUN.\nEND PROGRAM RECMAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. RECF.\nDATA DIVISION.\n\
         WORKING-STORAGE SECTION.\n01 CALLS PIC 9(2) VALUE 0.\n\
         LOCAL-STORAGE SECTION.\n01 L PIC 9(2).\n01 L1 PIC 9(2).\n\
         LINKAGE SECTION.\n01 K PIC 9(2).\n01 V PIC 9(4).\n\
         PROCEDURE DIVISION USING K V.\nADD 1 TO CALLS\n\
         IF K = 1\n  MOVE 1 TO V\n  DISPLAY CALLS\nELSE\n  \
         MOVE K TO L\n  SUBTRACT 1 FROM L GIVING L1\n  CALL 'RECF' USING L1 V\n  \
         MULTIPLY L BY V\nEND-IF\nDISPLAY K ' ' L\nGOBACK.\nEND PROGRAM RECF.\n";
    check_groups_by("mf-recursion", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

const FLOATS: &str = "01 F COMP-1.\n01 F2 COMP-1 VALUE 1.1.\n01 D COMP-2.\n01 D2 COMP-2 VALUE -1.1.\n01 N PIC S9(5)V999.\n01 V PIC S9(3)V9(4) VALUE 1.5.\n\
    01 I PIC 9(3).\n01 E PIC -(5)9.99.\n01 J PIC S99.\n01 C PIC 9(4)V99 COMP-3.\n01 B PIC S9(4) COMP.\n01 M PIC S9(4) COMP-5.\n01 L PIC S9(18).\n\
    01 BIG PIC 9(30) VALUE 1000000000000000000000000000.\n\
    01 G.\n 02 GF COMP-1 VALUE 0.\n 02 GD COMP-2 VALUE 1.5.\n 02 GX PIC X(3) VALUE 'x'.\n01 H.\n 02 HX PIC X(15).\n\
    01 T.\n 02 TD COMP-2 OCCURS 4 VALUE 0.25.\n 02 TF COMP-1 OCCURS 3 VALUE 0.";

/// COMP-1 and COMP-2 are binary, and DISPLAY shows them with an exponent (HRLHLHPDF402).
/// How they take part in operations and comparisons is not known, so here they are only moved and shown.
#[test]
fn floating_point() {
    let statements = [
        "DISPLAY F2 ' ' D2 ' ' GD ' ' TD(3) ' ' TF(1).
         MOVE 0.1 TO F D DISPLAY F ' ' D. MOVE 123456789 TO F D DISPLAY F ' ' D. MOVE -0.00001 TO F D DISPLAY F ' ' D.
         MOVE 99999.99999 TO F D DISPLAY F ' ' D. MOVE 16777217 TO F D DISPLAY F ' ' D. MOVE 9007199254740993 TO F D L DISPLAY F ' ' D.
         MOVE L TO F D DISPLAY F ' ' D. MOVE 1234567.25 TO F DISPLAY F. MOVE 1234567.75 TO F DISPLAY F. MOVE 0.0001 TO F D DISPLAY F ' ' D.
         MOVE BIG TO F D DISPLAY F ' ' D. MOVE ZERO TO F DISPLAY F.",
        "MOVE F2 TO D DISPLAY D. MOVE D2 TO F N E J I C B DISPLAY F ' ' N E J I C B. MOVE -70000.75 TO D MOVE D TO M B C I DISPLAY M B C I.
         MOVE V TO F D DISPLAY F ' ' D. MOVE J TO F D DISPLAY F ' ' D. MOVE D2 TO D DISPLAY D. MOVE D2 TO L DISPLAY L. MOVE 1.25E2 TO N DISPLAY N.",
        "COMPUTE N ROUNDED = 2 / 3 MOVE N TO D F DISPLAY D ' ' F. MOVE D TO N I E DISPLAY N I E. MOVE 1.5E-3 TO D DISPLAY D. MOVE 12345678901234567 TO D DISPLAY D.
         MOVE -0.5 TO F MOVE F TO I J DISPLAY I J. MOVE 0.995 TO D MOVE D TO E DISPLAY E.",
        "MOVE G TO H. IF H = G DISPLAY 'A' END-IF. MOVE 2 TO GD. IF H NOT = G DISPLAY 'B' END-IF. IF G > H DISPLAY 'C' END-IF.
         MOVE 1.00000005 TO F MOVE 1 TO F2 DISPLAY F ' ' F2. MOVE 0.1 TO D MOVE 0.1 TO D2 DISPLAY D ' ' D2.",
        "MOVE G TO H. MOVE 7 TO GD GF. DISPLAY GD ' ' GF. MOVE H TO G. DISPLAY GD ' ' GF GX. MOVE D2 TO H. MOVE H TO D. DISPLAY D.
         MOVE 4 TO J. MOVE 3 TO I. MOVE 1.5 TO TD(J) TF(I). DISPLAY TD(J) ' ' TF(I). INITIALIZE T G D2. DISPLAY TD(J) ' ' TF(3) ' ' GF ' ' GD GX ' ' D2.",
        "MOVE BIG TO D DISPLAY D. MOVE 1.0E38 TO D. DISPLAY D. MOVE D TO F. DISPLAY F. MOVE D TO L. DISPLAY L.",
    ];
    let one = |(i, s): (usize, &&str)| vec![source(&format!("MFFLOAT{i}"), FLOATS, &format!("{s} STOP RUN."))];
    check_groups_by("mf-floats", &statements.iter().enumerate().map(one).collect::<Vec<_>>(), &[], Dialect::MicroFocus);
}

/// Items of USAGE NCHAR and JAPANESE (HRLHLHEDBC0N) in a group which is used as a whole: their
/// characters are bytes of the group, which nothing else looks at.
#[test]
fn nchar_in_groups() {
    let data = "01 G.\n 05 A PIC X(2) VALUE 'ab'.\n 05 N PIC N(2) USAGE NCHAR.\n 05 J PIC N USAGE JAPANESE.\n 05 B PIC 9 VALUE 7.\n\
                01 T.\n 05 TN PIC N(2) USAGE NCHAR OCCURS 2.\n 05 TX PIC X VALUE 'z'.\n01 H PIC X(11).\n01 S.\n 05 SN PIC N(2) USAGE NCHAR.";
    let statements = [
        "DISPLAY '[' G ']'. MOVE G TO H. DISPLAY '[' H ']'. MOVE 'abcdefghijk' TO G. DISPLAY '[' G ']' A B. MOVE H TO G. DISPLAY '[' G ']'.",
        "DISPLAY '[' T ']'. MOVE '0123456789' TO T. DISPLAY '[' T ']' TX. IF G = H DISPLAY 'SAME' ELSE DISPLAY 'NOT'.",
        "MOVE 'wxyz' TO S. DISPLAY S. MOVE SPACES TO G. DISPLAY '[' G ']'. MOVE ALL 'q' TO T. DISPLAY '[' T ']'.",
    ];
    let one = |(i, s): (usize, &&str)| vec![source(&format!("MFNCHAR{i}"), data, &format!("{s} STOP RUN."))];
    check_groups_by("mf-nchar", &statements.iter().enumerate().map(one).collect::<Vec<_>>(), &[], Dialect::MicroFocus);
}

/// REMAINDER"1": the remainder is computed with the quotient as its item has it
/// (run.remainder = "stored-quotient"), also where the quotient is edited or ROUNDED.
#[test]
fn remainders() {
    let data = "01 Q PIC 9.\n01 QS PIC S9.\n01 QE PIC Z.\n01 R PIC S999.\n01 A PIC S9(3) VALUE -7.\n01 B PIC 9 VALUE 2.";
    check("mf-remainders", data, "DIVIDE A BY B GIVING Q REMAINDER R. DISPLAY Q ' ' R. DIVIDE 100 BY 3 GIVING Q REMAINDER R. DISPLAY Q ' ' R. \
                                  DIVIDE -100 BY 3 GIVING QS REMAINDER R. DISPLAY QS ' ' R. DIVIDE 100 BY 3 GIVING QE REMAINDER R. DISPLAY QE ' ' R. \
                                  DIVIDE 20 BY 3 GIVING Q ROUNDED REMAINDER R. DISPLAY Q ' ' R. STOP RUN.");
}

/// The addresses of parameters as the interpreter gives them: of one which a program only passes
/// on (the argument's), of each copy BY CONTENT or BY VALUE of a CALL (storage of its own, gone
/// after the call), and of the parameters of parameterized sections, BY REFERENCE (the
/// argument's) and BY CONTENT (the copy of each argument, the same each time).
#[test]
fn addresses_of_parameters_and_copies() {
    let shown = "01 Q POINTER.\n01 QN REDEFINES Q PIC 9(9) COMP-5.";
    let program = |name: &str, data: &str, header: &str, statements: &str| {
        format!("$SET NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{shown}\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\nEND PROGRAM {name}.\n")
    };
    let main = |name: &str, statements: &str, sections: &str| {
        program(name, "01 G PIC X(4) VALUE 'abcd'.\n01 H PIC X(4) VALUE 'efgh'.\n01 N PIC 9(9) COMP-5 VALUE 7.\n01 t4 typedef pic x(4).", "",
            &format!("SET Q TO ADDRESS OF G DISPLAY 'G ' QN SET Q TO ADDRESS OF H DISPLAY 'H ' QN\n{statements}\nDISPLAY G ' ' H STOP RUN.\n{sections}"))
    };
    let tells = |name: &str| {
        program(name, "LINKAGE SECTION.\n01 K.\n 05 K1 PIC XX.\n 05 K2 PIC XX.", " USING K",
            &format!("SET Q TO ADDRESS OF K DISPLAY '{name} ' QN ' ' K SET Q TO ADDRESS OF K2 DISPLAY QN MOVE 'zz' TO K2 GOBACK."))
    };
    let passes = |name: &str, to: &str| program(name, "LINKAGE SECTION.\n01 J PIC X(4).", " USING J", &format!("CALL '{to}' USING J DISPLAY '{name} ' J GOBACK."));
    let by_value = program("ADVS", "LINKAGE SECTION.\n01 K PIC 9(9) COMP-5.", " USING BY VALUE K", "SET Q TO ADDRESS OF K DISPLAY 'ADVS ' QN ' ' K GOBACK.");
    let section = "a section(reference k as t4).\nSET Q TO ADDRESS OF k DISPLAY 'a ' QN ' ' k MOVE 'yy' TO k.";
    let groups = vec![
        vec![main("ADPT", "CALL 'ADPM' USING G CALL 'ADPM' USING H", ""), passes("ADPM", "ADPS"), tells("ADPS")],
        vec![main("ADCT", "CALL 'ADCS' USING BY CONTENT G CALL 'ADCS' USING BY CONTENT 'wxyz' CALL 'ADCS' USING H CALL 'ADCS' USING BY CONTENT H", ""), tells("ADCS")],
        vec![main("ADVT", "CALL 'ADVS' USING BY VALUE N CALL 'ADVS' USING BY VALUE 9", ""), by_value],
        vec![main("ADST", "perform a(reference G) perform a(content H) perform 2 times perform a(content G) end-perform\n\
              perform a(reference H)", section)],
        vec![main("ADSC", "perform a(reference G) perform a(content H)", "a section(reference k as t4).\nCALL 'ADSS' USING k DISPLAY 'a ' k."), tells("ADSS")],
    ];
    check_groups_by("mf-addresses", &groups, &[], Dialect::MicroFocus);
}

/// RM (HRCDRHCDIR5R): indexes of 2 bytes, the sign trailing separate, characters to a numeric item as
/// to one justified right, line sequential files, and EXIT PROGRAM which closes the files of the
/// program, so that the second call can open the file again.
#[test]
fn rm() {
    let data = "01 N PIC S9(3) VALUE -12.\n01 I USAGE INDEX.\n01 M PIC 9(5).\n01 L1 PIC 9.\n01 L2 PIC 9.\n\
                01 T.\n    03 E PIC X OCCURS 3 INDEXED BY X.";
    let procedure = "MOVE 'AB' TO M MOVE LENGTH OF N TO L1 MOVE LENGTH OF I TO L2 DISPLAY L1 L2 M '|' UPON CONSOLE \
                     MOVE 'Q' TO E(3) SET X TO 3 SET I TO X SET X TO 1 SET X TO I \
                     IF E(X) = 'Q' DISPLAY 'found' UPON CONSOLE END-IF STOP RUN.";
    let top = format!(
        "$SET RM\nIDENTIFICATION DIVISION.\nPROGRAM-ID. RMTOP.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT G ASSIGN TO '@/rm.txt'.\nDATA DIVISION.\nFILE SECTION.\nFD G.\n01 RG PIC X.\nPROCEDURE DIVISION.\n\
         CALL 'RMSUB' USING 'A' CALL 'RMSUB' USING 'B' OPEN INPUT G READ G DISPLAY RG UPON CONSOLE \
         READ G AT END DISPLAY 'END' UPON CONSOLE END-READ CLOSE G STOP RUN.\nEND PROGRAM RMTOP.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. RMSUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/rm.txt'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nLINKAGE SECTION.\n01 L PIC X.\n\
         PROCEDURE DIVISION USING L.\nOPEN OUTPUT F WRITE R FROM L EXIT PROGRAM.\nEND PROGRAM RMSUB.\n"
    );
    let groups = [vec![format!("$SET RM\n{}", source("RMDATA", data, procedure))], vec![top]];
    on_unix(|| check_groups_by("mf-rm", &groups, &[], Dialect::MicroFocus));
}

/// RM-FILE-ERRORS (GUID-E8684D0C): "1" ends the run at a status greater than 2 despite FILE STATUS, "2" at an
/// invalid key too; a declarative, and for "2" an INVALID KEY phrase, comes first.
#[test]
fn rm_file_errors() {
    let program = |id: &str, set: &str, declaratives: &str, procedure: &str| {
        format!(
            "$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/{id}' ORGANIZATION INDEXED ACCESS RANDOM RECORD KEY K FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R.\n    03 K PIC X(2).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{declaratives}\
             {procedure}\n"
        )
    };
    let declared = "DECLARATIVES.\nUF SECTION. USE AFTER ERROR PROCEDURE ON F.\nU1. DISPLAY 'D' S.\nEND DECLARATIVES.\nMAIN SECTION.\nM1.\n";
    let missing = "OPEN INPUT F DISPLAY S STOP RUN.";
    let read = |phrase: &str| {
        format!("OPEN OUTPUT F MOVE 'AB' TO K WRITE R CLOSE F OPEN INPUT F MOVE 'XY' TO K READ F {phrase} DISPLAY S CLOSE F STOP RUN.")
    };
    let twice = |phrase: &str| format!("OPEN OUTPUT F MOVE 'AB' TO K WRITE R WRITE R {phrase} DISPLAY S CLOSE F STOP RUN.");
    let groups = [
        vec![program("RM1", "RM-FILE-ERRORS\"1\"", "", missing)],
        vec![program("RM2", "RM-FILE-ERRORS\"1\"", declared, missing)],
        vec![program("RM3", "RM-FILE-ERRORS\"1\"", "", &read(""))],
        vec![program("RM4", "RM-FILE-ERRORS\"2\"", "", &read(""))],
        vec![program("RM5", "RM-FILE-ERRORS\"2\"", "", &read("INVALID KEY DISPLAY 'I' END-READ"))],
        vec![program("RM6", "NORM-FILE-ERRORS", "", missing)],
        vec![program("RM7", "RM-FILE-ERRORS\"2\"", "", &twice("INVALID KEY DISPLAY 'I' END-WRITE"))],
        vec![program("RM8", "RM-FILE-ERRORS\"2\"", "", &twice(""))],
        vec![program("RM9", "RM-FILE-ERRORS\"2\"", declared, &twice(""))],
    ];
    check_groups_by("mf-rm-file-errors", &groups, &[], Dialect::MicroFocus);
}

/// SIGNDISCARD (GUID-FC4EC52A): MOVE of a signed numeric item of USAGE DISPLAY to a group is as to an alphanumeric
/// item.
#[test]
fn sign_discard() {
    let program = |id: &str, set: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 G.\n    03 G1 PIC X(3).\n    03 G2 PIC X(3).\n01 N PIC S9(3) VALUE -12.\n\
             01 L PIC S9(3) SIGN LEADING SEPARATE VALUE -12.\nPROCEDURE DIVISION.\n\
             MOVE N TO G DISPLAY '[' G ']' MOVE L TO G DISPLAY '[' G ']' STOP RUN.\n"
        )
    };
    let groups = [vec![program("SD1", "$SET SIGNDISCARD\n")], vec![program("SD2", "")]];
    check_groups_by("mf-sign-discard", &groups, &[], Dialect::MicroFocus);
}

/// DEFAULTBYTE (HRCDRHCDIR2L): each byte of the WORKING-STORAGE SECTION without a VALUE has this byte, also in the
/// index of a table.
#[test]
fn default_byte() {
    let program = |id: &str, set: &str| {
        format!(
            "$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 R.\n    03 X PIC X(2).\n    03 N PIC 9(2) COMP.\n    03 V PIC X VALUE 'v'.\n\
             01 T.\n    03 C PIC X OCCURS 2 INDEXED BY K.\n01 J USAGE INDEX.\n01 W PIC X(4) REDEFINES J.\nPROCEDURE DIVISION.\n\
             DISPLAY '[' R ']' SET J TO K DISPLAY '[' W ']' STOP RUN.\n"
        )
    };
    let groups = [vec![program("DB1", "DEFAULTBYTE\"65\"")], vec![program("DB2", "DEFAULTBYTE\"0\"")]];
    check_groups_by("mf-default-byte", &groups, &[], Dialect::MicroFocus);
}

/// CHECKDIV"ACOS" (HRCDRHCDIR1U): by zero the quotient and the remainder of DIVIDE get the dividend.
#[test]
fn division_by_zero_of_acos() {
    let program = "$SET CHECKDIV\"ACOS\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. ACOS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 A PIC 9(3) VALUE 125.\n01 Z PIC 9 VALUE 0.\n01 T PIC 9 VALUE 2.\n01 Q PIC 9(3).\n01 R PIC 9(3).\n01 B PIC 9(3) VALUE 7.\n\
                   PROCEDURE DIVISION.\nDIVIDE A BY Z GIVING Q REMAINDER R DISPLAY Q ' ' R DIVIDE Z INTO A GIVING Q ROUNDED DISPLAY Q \
                   DIVIDE Z INTO B DISPLAY B DIVIDE T INTO B DISPLAY B DIVIDE A BY T GIVING Q REMAINDER R DISPLAY Q ' ' R \
                   DIVIDE Z INTO A GIVING Q ON SIZE ERROR DISPLAY 'SE' END-DIVIDE DISPLAY Q STOP RUN.\n";
    check_groups_by("mf-acos", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

/// CHECKDIV"ANSI", the default, CHECKDIV"ISO2002" and NOCHECKDIV: a division by zero without ON SIZE ERROR has an
/// undefined result (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U), so Java refuses it when it happens,
/// with the text of the interpreter; divisions by other numbers, and those with ON SIZE ERROR, are as in the interpreter.
#[test]
fn division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a() {
    let program = |name: &str, set: &str, procedure: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9(3) VALUE 5.\n01 M PIC 9(3) VALUE 6.\n01 Z PIC 9 VALUE 0.\n01 T PIC 9 VALUE 2.\n\
             PROCEDURE DIVISION.\n{procedure} STOP RUN.\n"
        )
    };
    let fine = "DIVIDE 1 BY Z GIVING N ON SIZE ERROR DISPLAY 'SE' END-DIVIDE DIVIDE 4 BY T GIVING N DISPLAY N \
                COMPUTE N = 9 / T DISPLAY N DIVIDE 7 BY T GIVING N REMAINDER M DISPLAY N ' ' M DIVIDE T INTO N DISPLAY N";
    check_groups_by("mf-undefined-division", &[vec![program("UD0", "", fine)]], &[], Dialect::MicroFocus);
    let statements = ["COMPUTE N = 1 / Z", "DIVIDE Z INTO N", "DIVIDE 7 BY Z GIVING N REMAINDER M", "DIVIDE 1 BY Z GIVING N"];
    let sets = ["", "$SET CHECKDIV\"ISO2002\"\n", "$SET NOCHECKDIV\n", "$SET CHECKDIV\n"];
    let groups: Vec<Vec<String>> = statements
        .iter()
        .zip(sets)
        .enumerate()
        .map(|(i, (s, set))| vec![program(&format!("UD{}", i + 1), set, &format!("DISPLAY 'BEFORE' {s} DISPLAY 'AFTER'"))])
        .collect();
    let failures = common::java_failures("mf-undefined-division-refused", &groups, Dialect::MicroFocus);
    assert_eq!(failures.matches(cobaltite_runtime::UNDEFINED_DIVISION).count(), statements.len(), "{failures}");
}

/// NOPARAMCOUNTCHECK (HRCDRHCDIR51): the interpreter refuses a call with fewer arguments and a main program whose
/// parameters get no storage when they happen; Java checks neither, so programs with parameters are not translated.
/// Without parameters (also with a LINKAGE SECTION), or with PARAMCOUNTCHECK, they are as before (T0205).
#[test]
fn parameter_count_check_off_hrcdrhcdir51() {
    let program = |set: &str, linkage: &str, using: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. PC.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION{using}.\nDISPLAY 'PC' GOBACK.\n"
        )
    };
    let with = |set: &str, linkage: &str, using: &str| translated_together(&[program(set, linkage, using)], Dialect::MicroFocus).map(|_| ());
    let errors = with("$SET NOPARAMCOUNTCHECK\n", "LINKAGE SECTION.\n01 A PIC X.\n", " USING A").unwrap_err();
    assert!(errors.iter().any(|e| e == cobaltite_java::NO_PARAMETER_COUNT_CHECK), "{errors:?}");
    assert!(with("$SET NOPARAMCOUNTCHECK\n", "", "").is_ok());
    assert!(with("$SET NOPARAMCOUNTCHECK\n", "LINKAGE SECTION.\n01 A PIC X.\n", "").is_ok());
    assert!(with("$SET PARAMCOUNTCHECK\n", "LINKAGE SECTION.\n01 A PIC X.\n", " USING A").is_ok());
}

/// The run-time directives of T0216 in Java. STICKY-LINKAGE"2" (HRCDRHCDIR6S): a parameter which a call does not pass
/// keeps its link from the call before, which the field of the class keeps. COMP without a
/// value (HRCDRHCDIR1Z), whose case the interpreter refuses when it happens, is refused when it is translated, and
/// so is SET of a switch with SWITCH-TYPE"2" (HRCDRHCDIR6V) where the run has more than one program.
#[test]
fn run_time_directives_t0216() {
    let caller = "$SET STICKY-LINKAGE\"2\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SL1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 PARAM PIC X VALUE 'a'.\nPROCEDURE DIVISION.\nCALL 'SL2' USING PARAM\nCALL 'SL2'\nSTOP RUN.\n";
    let called = "$SET STICKY-LINKAGE\"2\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SL2.\nDATA DIVISION.\nLINKAGE SECTION.\n\
                  01 LINK-1 PIC X.\nPROCEDURE DIVISION USING LINK-1.\nDISPLAY LINK-1\nEXIT PROGRAM.\n";
    check_groups_by("mf-sticky-linkage-2", &[vec![caller.to_string(), called.to_string()]], &[], Dialect::MicroFocus);
    let errors_of = |sources: &[String]| translated_together(sources, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let comp = format!("$SET COMP\n{}", source("CP", "01 B PIC 99 COMP.", "ADD 1 TO B. STOP RUN."));
    assert!(errors_of(&[comp]).iter().any(|e| e == cobaltite_java::COMP_OVERFLOW));
    let set = "$SET SWITCH-TYPE\"2\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SW1.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
               SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.\nPROCEDURE DIVISION.\nSET S1 TO ON\nCALL 'SW2'\nSTOP RUN.\n";
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SW2.\nPROCEDURE DIVISION.\nEXIT PROGRAM.\n";
    // A link kept to a copy BY CONTENT, which the interpreter refuses at the call which would use it.
    let by_content = caller.replace("USING PARAM", "USING BY CONTENT PARAM");
    let errors = errors_of(&[by_content, called.to_string()]);
    assert!(errors.iter().any(|e| e == cobaltite_java::KEPT_COPY), "{errors:?}");
    // The same with STICKY-LINKAGE"1" and an ENTRY, which leaves the link of the parameter of the header.
    let caller = caller.replace("LINKAGE\"2\"", "LINKAGE\"1\"").replace("CALL 'SL2'\n", "CALL 'ENT'\n");
    let called = called.replace("LINKAGE\"2\"", "LINKAGE\"1\"") + "ENTRY 'ENT'\nDISPLAY 'ENT ' LINK-1\nEXIT PROGRAM.\n";
    let errors = errors_of(&[caller.replace("USING PARAM", "USING BY CONTENT PARAM"), called.clone()]);
    assert!(errors.iter().any(|e| e == cobaltite_java::KEPT_COPY_AT_ENTRY), "{errors:?}");
    // A copy which only another program gets is no reason to refuse it.
    let other_copy = caller.replace("STOP RUN", "CALL 'SL3' USING BY CONTENT PARAM\nSTOP RUN");
    let shows = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SL3.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X.\n\
                 PROCEDURE DIVISION USING P.\nDISPLAY 'SL3 ' P\nEXIT PROGRAM.\n";
    check_groups_by("mf-sticky-linkage-1", &[vec![other_copy, called, shows.to_string()]], &[], Dialect::MicroFocus);
    let expected = format!("not supported in Java: {}", cobaltite_java::ISO_SWITCHES);
    let errors = errors_of(&[set.to_string(), other.to_string()]);
    assert!(errors.iter().any(|e| *e == expected), "{errors:?}");
}

/// PERFORM-TYPE"OSVS" and those like it, and "RM" (HRCDRHCDIR53): the end which is reached comes back, whichever PERFORM is the innermost one.
/// The ends of a section and of its last paragraph are one place or two, by the release. What the interpreter refuses while the program
/// runs Java refuses at the same place.
#[test]
fn perform_type_hrcdrhcdir53() {
    let data = "01 N PIC 9 VALUE 0.\n01 F PIC X(8) VALUE SPACES.";
    let programs = [
        "M SECTION.\nM0.\nPERFORM S. DISPLAY 'BACK'. STOP RUN.\nS SECTION.\nS1.\nPERFORM S2.\nS2.\nDISPLAY 'S2'.",
        "M.\nPERFORM P THRU C. DISPLAY 'BACK'. STOP RUN.\nP.\nDISPLAY 'P'. PERFORM D. DISPLAY 'NO'.\nC.\nDISPLAY 'C'.\nD.\nDISPLAY 'D'. GO TO C.",
        // An empty paragraph has an end too, and what is not performed comes to it.
        "M.\nPERFORM P THRU C. DISPLAY 'BACK'. GO TO E.\nP.\nPERFORM D 3 TIMES. DISPLAY 'P'.\nC.\nD.\nADD 1 TO N. IF N = 3 GO TO C.\nE.\nDISPLAY N.",
        "M.\nPERFORM P VARYING N FROM 1 BY 1 UNTIL N > 3. DISPLAY 'BACK'. STOP RUN.\nP.\nPERFORM Q. DISPLAY 'NO'.\nQ.\nDISPLAY N. IF N < 9 GO TO P-END.\nP-END.\nDISPLAY 'END'. STOP RUN.",
        "M SECTION.\nM0.\nPERFORM S. DISPLAY 'BACK'. STOP RUN.\nS SECTION.\nS1.\nPERFORM S2. EXIT SECTION.\nS2.\nDISPLAY 'S2'.\nS3.\nDISPLAY 'NO'.",
        // Both end at the same place; and a third one.
        "M.\nPERFORM P THRU Q. DISPLAY 'BACK'. STOP RUN.\nP.\nDISPLAY 'P'. PERFORM Q. DISPLAY 'P2'.\nQ.\nDISPLAY 'Q'.",
        "M.\nPERFORM P THRU Q. DISPLAY 'BACK'. STOP RUN.\nP.\nDISPLAY 'P'. PERFORM R THRU Q. DISPLAY 'P2'.\nR.\nPERFORM Q. DISPLAY 'R'.\nQ.\nDISPLAY 'Q'.",
        // Executed again before it came back.
        "M.\nPERFORM P. DISPLAY 'BACK'. STOP RUN.\nP.\nADD 1 TO N. DISPLAY N. IF N < 3 GO TO M.\nR.\nDISPLAY 'NO'.",
    ];
    for (t, set) in ["PERFORM-TYPE\"OSVS\"", "PERFORM-TYPE\"ENTCOBOL\"", "PERFORM-TYPE\"RM\"", "PERFORM-TYPE\"OSVS\" STICKY-PERFORM"].into_iter().enumerate() {
        for (i, program) in programs.iter().enumerate() {
            let group = vec![format!("$SET {set}\n{}", source(&format!("PT{t}{i}"), data, program))];
            check_groups_by(&format!("perform-type-{t}-{i}"), &[group], &[], Dialect::MicroFocus);
        }
    }
    let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:SX-2.2")).clone();
    let group = vec![format!("$SET PERFORM-TYPE\"OSVS\"\n{}", source("PTOLD", data, programs[0]))];
    common::with_rules(rules, || check_groups_by("perform-type-old", &[group], &[], Dialect::MicroFocus));
    // Not yet: what performs without a PERFORM statement, and what starts elsewhere.
    for (what, procedure) in [
        ("DECLARATIVES", "DECLARATIVES.\nON-PF SECTION.\nUSE AFTER ERROR PROCEDURE ON PF.\nD1.\nCONTINUE.\nEND DECLARATIVES.\nM SECTION.\nM0.\nSTOP RUN."),
        ("ENTRY statements", "M.\nSTOP RUN.\nE.\nENTRY 'EPT'. DISPLAY 'E'. GOBACK."),
        ("parameterized sections", "display \"before\".\na section(i1 as binary-long).\ndisplay i1."),
    ] {
        let program = with_files("PTR", "SELECT PF ASSIGN TO 'ptr.dat'.", "FD PF.\n01 PR PIC X.", data, procedure);
        let errors = translated_together(&[format!("$SET PERFORM-TYPE\"RM\"\n{program}")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| *e == format!("not supported in Java yet: PERFORM-TYPE other than \"MF\" in a program with {what}")), "{what}: {errors:?}");
    }
}

/// UDT068 with `unguaranteed`: a binary item with a value which its PICTURE cannot have is NUMERIC (HRLHLHPDF60H names COMP, COMP-X and COMP-5
/// for the test), in Java as in `cobaltite run`. Its refusal is in `control_cases` of cobaltite-cli.
#[test]
fn numeric_class_of_binary_udt068_hrlhlhpdf60h() {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UDT068=unguaranteed").unwrap();
    let test = "IF B NUMERIC DISPLAY 'T' ELSE DISPLAY 'F' END-IF";
    let program = format!("$SET NOTRUNC\n{}", source("NCB", "01 B PIC S9(4) COMP-5.", &format!("MOVE 20000 TO B. {test}. MOVE 9999 TO B. {test}. STOP RUN.")));
    common::with_rules(rules, || {
        assert_eq!(common::interpreted_by(&[program.clone()], Dialect::MicroFocus), "T\nT\n");
        check_groups_by("numeric-class-of-binary", &[vec![program]], &[], Dialect::MicroFocus);
    });
}

/// With PERFORM-TYPE other than "MF" the interpreter goes back into a PERFORM which was left when the one around it came back
/// (HRCDRHCDIR53: "the return jump taken is the first reached"). Java has no way back there, and ends the run at that place.
#[test]
fn perform_type_left_within_another_hrcdrhcdir53() {
    let program = source("PTLEFT", "01 N PIC 9 VALUE 0.", "M.\nPERFORM P THRU C. DISPLAY 'BACK'. PERFORM E. GO TO D.\nP.\nPERFORM D. DISPLAY 'AFTER D'. STOP RUN.\nC.\nDISPLAY 'C'.\nD.\nDISPLAY 'D'. ADD 1 TO N. IF N = 1 GO TO C.\nE.\nDISPLAY 'E'.");
    let group = [format!("$SET PERFORM-TYPE\"OSVS\"\n{program}")];
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "D\nC\nBACK\nE\nD\nAFTER D\n");
    let shown = common::java_shown("perform-type-left", &[group.to_vec()], Dialect::MicroFocus).concat();
    assert!(shown.contains("D\nC\nBACK\nE\nD\n") && !shown.contains("AFTER D"), "{shown}");
    let theirs = common::java_failures("perform-type-left-text", &[group.to_vec()], Dialect::MicroFocus);
    assert!(theirs.contains("not supported in Java: a PERFORM which comes back after the one it was executed in"), "{theirs}");
}

/// COMP"UNPACKED" (T0603): `cobaltite run` refuses reading a COMP item whose digit or sign byte is not one of those of
/// RM/COBOL where it happens (UDI016; zms1742952256573, ldo1742952238637), which Java does not check: such a program is
/// refused when it is translated, before anything runs.
#[test]
fn comp_unpacked_is_refused_t0603_zms1742952256573() {
    let errors_of = |sources: &[String]| translated_together(sources, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let unpacked = format!("$SET COMP\"UNPACKED\"\n{}", source("CU", "01 B PIC S99 COMP VALUE 5.", "ADD 1 TO B. STOP RUN."));
    assert!(errors_of(&[unpacked]).iter().any(|e| e == cobaltite_java::COMP_UNPACKED));
}

/// COMMAND-LINE-LINKAGE (GUID-5C6BEF2F): the first program gets the command line as its parameter, but in Java a
/// program with parameters is not run first. Called by another program it is as without.
#[test]
fn command_line_linkage() {
    let called = "$SET COMMAND-LINE-LINKAGE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. CL2.\nDATA DIVISION.\nLINKAGE SECTION.\n\
                  01 P.\n    03 P-LEN PIC 9(4) COMP.\n    03 P-TEXT PIC X(8).\nPROCEDURE DIVISION USING P.\n\
                  DISPLAY P-LEN '[' P-TEXT(1:P-LEN) ']' GOBACK.\n";
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CL1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 A.\n    03 A-LEN PIC 9(4) COMP VALUE 3.\n    03 A-TEXT PIC X(8) VALUE 'abc'.\nPROCEDURE DIVISION.\n\
                  CALL 'CL2' USING A STOP RUN.\n";
    check_groups_by("mf-command-line-linkage", &[vec![caller.to_string(), called.to_string()]], &[], Dialect::MicroFocus);
    let errors = translated_together(&[called.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let expected = "not supported in Java: COMMAND-LINE-LINKAGE, as a program with parameters cannot be run first";
    assert!(errors.iter().any(|e| e == expected), "{errors:?}");
}

/// NCHAR: items of class NCHAR, PIC N, NCHAR-EDITED without a USAGE and USAGE NCHAR (HRLHLHEDBC0N, HRLHLHEDBC0O), are refused, as the Java
/// runtime has no DBCS items and so not the converting MOVE of the interpreter (HRLHLHEDBC0Y).
#[test]
fn nchar_items_refused_hrlhlhedbc0o() {
    let program = "$SET NCHAR\"2\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. NC.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 U PIC N(2) USAGE NCHAR.\n01 P PIC N(2).\n01 E PIC NBN0.\nPROCEDURE DIVISION.\nDISPLAY U P E STOP RUN.\n";
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let errors = translated_together(&[program.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    for name in ["U", "P", "E"] {
        let expected = format!("not supported in Java: {name}, which has DBCS characters");
        assert!(errors.iter().any(|e| *e == expected), "{errors:?}");
    }
}

/// A CALL with a call prototype of PIC N, which NSYMBOL"DBCS", the default, makes a DBCS item (HRCDRHCDIR8A): it fits, and Java refuses the item,
/// as any of DBCS characters. A DBCS literal for an alphanumeric parameter (HRLHLHDBCS01S014) is passed as in the interpreter.
#[test]
fn pic_n_and_call_prototypes_hrcdrhcdir8a_hrlhlhdbcs01s014() {
    let sub = program("DBSUB", "01 W PIC X.", "01 L PIC X(4).", "USING L", "IF L = X\"93FA967B\" DISPLAY 'two characters' END-IF GOBACK.");
    let main = |parameter: &str, argument: &str| {
        let prototype = format!("PROGRAM-ID. DBSUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION USING L.\nEND PROGRAM DBSUB.\n");
        let data = if argument == "D" { "01 D PIC N(4)." } else { "01 D PIC X(8)." };
        format!("$SET DBCS\"3\"\n{prototype}{}", program("DBMAIN", data, "", "", &format!("CALL 'DBSUB' USING {argument} STOP RUN.")))
    };
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let errors = translated_together(&[main("PIC N(2)", "D")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let groups = [vec![main("PIC X(4)", "N\"日本\""), sub]];
    let shown = common::interpreted_by(&groups[0], Dialect::MicroFocus);
    check_groups_by("mf-prototypes-dbcs", &groups, &[], Dialect::MicroFocus);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(errors.iter().any(|e| e == "not supported in Java: D, which has DBCS characters"), "{errors:?}");
    assert_eq!(shown, "two characters\n");
}

/// The point UDI007 in Java: on UNIX the page of DBCS gives NODBCS as the default (rhcdir2i of level 12, HRCDRHCDIR2I from 5.0 on),
/// while DIALECT"MF" sets DBCS"3" (rhcdirb7, HRCDRHCDIRB7), or at level 10 the default of MF does (cyadir of Object COBOL 4.1), on
/// Windows too, as at level 11 there (mcdire of Net Express 3.1). At level 11 on UNIX NODBCS is the default (cyadir of Server Express 1.0 to 2.2 SP1, DBCS and DIALECT), and not the point. By default a DBCS literal is refused when the program is lowered, so
/// before Java; at `unguaranteed`, and with DBCS"3" in the program at any level, Java shows what the interpreter shows; with
/// NODBCS the question does not come up, and the literal is refused for that.
#[test]
fn dbcs_default_on_unix_udi007_rhcdir2i_hrcdrhcdir2i_hrcdrhcdirb7() {
    let sub = program("DBNSUB", "01 W PIC X.", "01 L PIC X(4).", "USING L", "IF L = X\"93FA967B\" DISPLAY 'two characters' END-IF GOBACK.");
    let main = |set: &str| format!("{set}{}", program("DBNMAIN", "01 D PIC X(8).", "", "", "CALL 'DBNSUB' USING N\"日本\" STOP RUN."));
    // `MF:NE-3.1` is for Windows; the others are taken for UNIX, and 3.2 for both.
    let on_unix = |syntax: &str, level: Option<&str>| {
        let (syntax, windows) = syntax.strip_suffix(" on Windows").map_or((syntax, false), |s| (s, true));
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        rules.platform = Some(if windows { cobaltite_semantics::Platform::Windows } else { cobaltite_semantics::Platform::Unix });
        if let Some(level) = level {
            rules.unspecified.take(level).unwrap();
        }
        rules
    };
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let refused = |syntax: &str, level: Option<&str>, set: &str| {
        common::with_rules(on_unix(syntax, level), || translated_together(&[main(set), sub.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err()
    };
    let mut found = Vec::new();
    let at_11 = refused("MF:SX-2.2", Some("unguaranteed"), "");
    for (i, syntax) in ["MF:COBOL-3.2", "MF:LEVEL-12", "MF:VC-5.0", "MF:VC-11.0", "MF:COBOL-3.2 on Windows", "MF:NE-3.1 on Windows"].into_iter().enumerate() {
        let errors = [refused(syntax, None, ""), refused(syntax, Some("UDI007=measured"), ""), refused(syntax, Some("unguaranteed"), "$SET NODBCS\n")];
        for (j, (level, set)) in [(Some("UDI007=unguaranteed"), ""), (None, "$SET DBCS\"3\"\n")].into_iter().enumerate() {
            let group = vec![main(set), sub.clone()];
            let shown = common::with_rules(on_unix(syntax, level), || common::interpreted_by(&group, Dialect::MicroFocus));
            common::with_rules(on_unix(syntax, level), || check_groups_by(&format!("mf-udi007-{i}-{j}"), &[group.clone()], &[], Dialect::MicroFocus));
            found.push((format!("{syntax} {level:?} {set}"), shown));
        }
        for errors in &errors[..2] {
            assert!(errors.iter().any(|e| e.contains("give DBCS or NODBCS in the program") && e.contains("(UDI007 unspecified.directives.dbcs-default-2x")), "{syntax}: {errors:?}");
        }
        assert!(errors[2].iter().any(|e| e.contains("NODBCS is in effect")) && errors[2].iter().all(|e| !e.contains("UDI007")), "{syntax}: {errors:?}");
    }
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    cobaltite_rules::unspecified::take_reached();
    assert!(at_11.iter().any(|e| e.contains("NODBCS is in effect, the default on UNIX at level 11")) && at_11.iter().all(|e| !e.contains("UDI007")), "{at_11:?}");
    for (what, shown) in found {
        assert_eq!(shown, "two characters\n", "{what}");
    }
}

/// FUNCTION LENGTH of DBCS: Java does what the interpreter does or refuses before running
/// (docs/evidence/README.md#length-nchar-t0443). LENGTH of a DBCS item, which counts characters in the interpreter
/// (HRLHLHDBCS01S010), is refused with the item, as Java has no DBCS items. LENGTH of a DBCS literal is the point UNC020
/// (HRLHLHPDF70O), refused by default when the program is lowered, so before Java; at `unguaranteed` it is a number of
/// characters folded there, and Java shows what the interpreter shows.
#[test]
fn dbcs_length_unc020_hrlhlhpdf70o() {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let item = format!("$SET DBCS\"3\"\n{}", source("MFDBLEN1", "01 G PIC G(3) USAGE DISPLAY-1.\n01 L PIC 99.", "MOVE FUNCTION LENGTH(G) TO L DISPLAY L STOP RUN."));
    let item_errors = translated_together(&[item], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let literal = vec![format!("$SET DBCS\"3\"\n{}", source("MFDBLEN2", "01 L PIC 99.", "MOVE FUNCTION LENGTH(G\"日本\") TO L DISPLAY L STOP RUN."))];
    let literal_errors = translated_together(&literal, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UNC020=unguaranteed").unwrap();
    let shown = common::with_rules(rules.clone(), || common::interpreted_by(&literal, Dialect::MicroFocus));
    common::with_rules(rules, || check_groups_by("mf-unc020", &[literal.clone()], &[], Dialect::MicroFocus));
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(item_errors.iter().any(|e| e == "not supported in Java: G, which has DBCS characters"), "{item_errors:?}");
    assert!(literal_errors.iter().any(|e| e.contains("(UNC020 unspecified.national.length-of-dbcs-literal-mf")), "{literal_errors:?}");
    assert_eq!(shown, "02\n");
}

/// CURRENCY SIGN (HRLHLHPDF205): a currency string which is not its symbol, and a symbol in lower case, are edited as the interpreter
/// does it (`currency_strings` and `symbols_in_lower_case` in `currency_signs.rs` of cobaltite-interp; more in `mf_statements.rs`).
#[test]
fn currency_strings() {
    let of = |id: &str, clause: &str, picture: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{clause}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC {picture}.\nPROCEDURE DIVISION.\nMOVE 5 TO E DISPLAY '[' E ']' STOP RUN.\n"
        )
    };
    let groups = [
        (of("CSA", "CURRENCY SIGN IS 'EUR' WITH PICTURE SYMBOL 'Q'", "QQ9.99"), "[ EUR5.00]\n"),
        (of("CSB", "CURRENCY SIGN IS 'f'", "ff9.99"), "[ f5.00]\n"),
    ];
    for (program, expected) in &groups {
        assert_eq!(common::interpreted_by(std::slice::from_ref(program), Dialect::MicroFocus), *expected);
    }
    check_groups_by("mf-currency-sign", &groups.map(|(p, _)| vec![p]), &[], Dialect::MicroFocus);
}

/// DECLARE"1" (GUID-7A717371): an item of DECLARE keeps what it has from one PERFORM of its section to the next.
#[test]
fn declare_directive() {
    let program = "$SET DECLARE\"1\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. DD.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nM SECTION.\n    PERFORM S\n    PERFORM S\n    STOP RUN.\n\
                   S SECTION.\n    DECLARE X AS BINARY-LONG\n    ADD 1 TO N\n    IF N = 2\n        DISPLAY X\n    END-IF\n    MOVE 7 TO X.\n";
    check_groups_by("mf-declare-directive", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

/// SEQUENTIAL"ADVANCING" (HRCDRHCDIR5X): a sequential file is a line advancing file, as fhorgs of Net Express 3.1 has
/// it, with the same bytes as in the interpreter.
#[test]
fn sequential_advancing() {
    let select = "SELECT F ASSIGN TO '@/printed.txt'.";
    let files = "FD F.\n01 R PIC X(4).";
    let procedure = "OPEN OUTPUT F. MOVE 'AB' TO R WRITE R. MOVE 'C' TO R WRITE R AFTER 2. MOVE ' D' TO R WRITE R BEFORE 1. \
                     MOVE 'E' TO R WRITE R AFTER PAGE. WRITE R BEFORE PAGE. WRITE R AFTER 0. CLOSE F. \
                     OPEN EXTEND F. MOVE 'F' TO R WRITE R. CLOSE F. STOP RUN.";
    let group = vec![format!("$SET SEQUENTIAL\"ADVANCING\"\n{}", with_files("MFADV", select, files, "01 X PIC X.", procedure))];
    check_groups_by("mf-sequential-advancing", &[group], &[], Dialect::MicroFocus);
}

/// EXTINDEX of the books up to level 12 (cyadir of Object COBOL 4.1, 0107): the index names of the tables of an
/// EXTERNAL record are EXTERNAL; an index is a field of the class of its program, and so the program is refused.
#[test]
fn external_indexes() {
    let program = "$SET EXTINDEX\nIDENTIFICATION DIVISION.\nPROGRAM-ID. XI.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 R EXTERNAL.\n    05 E PIC X OCCURS 9 INDEXED BY IX.\nPROCEDURE DIVISION.\nSET IX TO 3 STOP RUN.\n";
    let rules = cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-12");
    let model = common::model_with(program, cobaltite_semantics::Options { rules, ..cobaltite_semantics::Options::of(Dialect::MicroFocus) });
    let errors = cobaltite_java::translate(&[&model], common::options()).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.text == "not supported in Java: the EXTERNAL index IX, with EXTINDEX"), "{:?}", errors.iter().map(|e| &e.text).collect::<Vec<_>>());
}

/// The figurative constant QUOTE with DIALECT"MF" of level 11 (cyadir of Server Express 2.0 and 2.2 SP1): its list has
/// NOAPOST and QUOTE, so an APOST before it is undone and one after it counts.
#[test]
fn quote_with_dialect_mf_of_level_11_cyadir() {
    for (i, syntax) in ["MF:SX-2.0", "MF:SX-2.2"].into_iter().enumerate() {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.syntax = Some(syntax.to_string());
        common::with_rules(rules, || {
            for (k, (set, quote)) in [("DIALECT\"MF\"", "\"\n"), ("APOST DIALECT\"MF\"", "\"\n"), ("DIALECT\"MF\" APOST", "'\n")].into_iter().enumerate() {
                let program = vec![format!("$SET {set}\n{}", source("QUOTEMF", "01 A PIC X.", "DISPLAY QUOTE STOP RUN."))];
                assert_eq!(common::interpreted_by(&program, Dialect::MicroFocus), quote, "{syntax}: {set}");
                check_groups_by(&format!("mf-dialect-mf-quote-{i}-{k}"), &[program], &[], Dialect::MicroFocus);
            }
        });
    }
}

/// LANGLEVEL"10" (HRCDRHCDIR4E) in Java: a data name of 30 characters runs, and a longer one, which it cuts, is refused with the
/// words of the interpreter.
#[test]
fn levels_of_micro_focus_hrcdrhcdir4e() {
    let of = |length: usize| {
        let name = "A".repeat(length);
        vec![format!("$SET LANGLEVEL\"10\"\n{}", source("LEVELS", &format!("01 {name} PIC X(2) VALUE 'ok'."), &format!("DISPLAY {name} STOP RUN.")))]
    };
    assert_eq!(common::interpreted_by(&of(30), Dialect::MicroFocus), "ok\n");
    check_groups_by("mf-langlevel-10", &[of(30)], &[], Dialect::MicroFocus);
    let errors = translated_together(&of(31), Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("of which only so many count with MF, MFLEVEL or LANGLEVEL \"10\" and below (HRCDRHCDIR4E)")), "{errors:?}");
}

/// Bit data items, which the interpreter executes, are refused in Java before anything is translated (HRLHLHPDF40Q).
#[test]
fn bit_items_are_refused_hrlhlhpdf40q() {
    let program = [source("BITS", "01 G. 05 A PIC 1(4) BIT.", "DISPLAY 'runs' STOP RUN.")];
    let errors = translated_together(&program, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported in Java yet: G, as A has USAGE BIT (HRLHLHPDF40Q)")), "{errors:?}");
}

/// The arguments of NUMVAL and NUMVAL-C in each of their formats (HRLHLHPDF735IMG,
/// HRLHLHPDF736IMG of HRLHLHPDF710; HRLHLHPDF738IMG, HRLHLHPDF739IMG of HRLHLHPDF711), which the
/// specs of `tests/diagrams/mf` of cobaltite-parser check in the run time of the interpreter.
#[test]
fn arguments_of_numval() {
    let data = "01 N PIC S9(5)V9(3) SIGN LEADING SEPARATE.";
    let shown = |f: &str, args: &[&str]| args.iter().map(|a| format!("COMPUTE N = FUNCTION {f}({a}). DISPLAY N. ")).collect::<String>();
    let procedure = shown("NUMVAL", &["' + 12.5 '", "'-.5'", "'12.'", "' 12 CR '", "'1.5DB'", "'12 +'"])
        + &shown("NUMVAL-C", &["' - $ 1,234.5 '", "'$1,2,3'", "'+.5'", "' $ 12 CR'", "'12,345-'", "'$.25 DB'"])
        + &shown("NUMVAL-C", &["'EUR 1,234.5' 'EUR'", "'EUR 7' 'EUR'"])
        + "STOP RUN.";
    check("mf-numval", data, &procedure);
}

/// Filename mapping of Micro Focus (run.files.variable-contents = "micro-focus"), the same in Java as in the
/// interpreter: `dd_` and the name, then `DD_` and it, and the name alone only for ASSIGN TO EXTERNAL, of which
/// what is after the last hyphen counts ("Filename Mapping" of mgfile, Server Express 4.0 SP2, Examples 1 and 2;
/// BKFHFHNAMEU002 of Enterprise Developer 11.0; HRLHLHPDF209); each element of the name before a `/`, on UNIX.
#[test]
fn filename_mapping() {
    let dir = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-mapping", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("in.txt");
    std::fs::write(&file, "abc\n").unwrap();
    std::env::set_var("dd_MFJMAP1", &file);
    std::env::set_var("DD_MFJMAP2", &file);
    std::env::set_var("MFJMAP3", &file);
    std::env::set_var("MFJMAP4", &file);
    std::env::set_var("dd_MFJDIR", &dir);
    let names = [("F", "'MFJMAP1'"), ("G", "'MFJMAP2'"), ("H", "'MFJMAP3'"), ("E", "EXTERNAL UT-MFJMAP4"), ("D", "'MFJDIR/in.txt'")];
    let select = names.iter().map(|(f, to)| format!("SELECT {f} ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.")).collect::<Vec<_>>();
    let files = names.iter().map(|(f, _)| format!("FD {f}.\n01 R{f} PIC X(3).")).collect::<Vec<_>>();
    let procedure = names
        .iter()
        .map(|(f, _)| format!("OPEN INPUT {f} DISPLAY S IF S = '00' READ {f} DISPLAY R{f} CLOSE {f} END-IF."))
        .collect::<Vec<_>>()
        .join(" ")
        + " STOP RUN.";
    let group = vec![with_files("MAPPED", &select.join("\n"), &files.join("\n"), "01 S PIC XX.", &procedure)];
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    common::with_rules(rules, || check_groups_by("mf-mapping", &[group], &[], Dialect::MicroFocus));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Filename mapping by the version, the same in Java as in the interpreter: Server Express 2.0 maps only the first
/// element, and writes `.` as `_` in the name of the variable (fhname of Server Express 2.0); the last version maps
/// every element and keeps `.` (BKFHFHNAMEU002).
#[test]
fn filename_mapping_by_version() {
    let dir = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-versions", std::process::id()));
    std::fs::create_dir_all(dir.join("MFJVSUB")).unwrap();
    std::fs::create_dir_all(dir.join("mapped")).unwrap();
    std::fs::write(dir.join("MFJVSUB").join("in.txt"), "sub\n").unwrap();
    std::fs::write(dir.join("mapped").join("in.txt"), "map\n").unwrap();
    std::fs::write(dir.join("dot.txt"), "dot\n").unwrap();
    std::env::set_var("dd_MFJVDIR", &dir);
    std::env::set_var("dd_MFJVSUB", dir.join("mapped"));
    std::env::set_var("dd_MFJV_PNT", dir.join("dot.txt"));
    let names = [("F", "'MFJVDIR/MFJVSUB/in.txt'"), ("G", "'MFJV.PNT'")];
    let select = names.iter().map(|(f, to)| format!("SELECT {f} ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.")).collect::<Vec<_>>();
    let files = names.iter().map(|(f, _)| format!("FD {f}.\n01 R{f} PIC X(3).")).collect::<Vec<_>>();
    let procedure = names
        .iter()
        .map(|(f, _)| format!("OPEN INPUT {f} DISPLAY S IF S = '00' READ {f} DISPLAY R{f} CLOSE {f} END-IF."))
        .collect::<Vec<_>>()
        .join(" ")
        + " STOP RUN.";
    for (label, syntax) in [("sx20", Some("MF:SX-2.0")), ("last", None)] {
        let group = vec![with_files("VERSIONS", &select.join("\n"), &files.join("\n"), "01 S PIC XX.", &procedure)];
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(cobaltite_semantics::Platform::Unix);
        rules.syntax = syntax.map(str::to_string);
        common::with_rules(rules, || check_groups_by(&format!("mf-versions-{label}"), &[group], &[], Dialect::MicroFocus));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Several paths in an environment variable, apart by `;` on UNIX too (複数パス, BKFHFHNAMES009 of Visual COBOL 2.3
/// Update 2), the same in Java as in the interpreter, at MF:VC-2.3-U2 and MF:VC-2.1: OPEN INPUT and EXTEND take the first path
/// where the file is, OPEN OUTPUT the first path (SEARCHONCREATE OFF, HRFLRHEXFH29); a file in none is made in the
/// first by OPTIONAL EXTEND, and INPUT of one which is not OPTIONAL gives 35. At MF:SX-2.2 OPEN OUTPUT looks for the
/// file too (3.3.1 of fhname of Server Express 2.2, in Japanese, and 2.0). An unmapped last element with `$` stays
/// (BKFHFHNAMEU002, HHFLCHNAME06).
#[test]
fn path_lists_bkfhfhnames009() {
    let names = [("F", "'DIR/f.txt'", ""), ("G", "'DIR/g.txt'", "OPTIONAL "), ("H", "'DIR/h.txt'", ""), ("A", "'@/a/f.txt'", ""), ("B", "'@/b/f.txt'", ""), ("X", "'@/$X'", "")];
    let select = names
        .iter()
        .map(|(f, to, optional)| format!("SELECT {optional}{f} ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S."))
        .collect::<Vec<_>>();
    let files = names.iter().map(|(f, ..)| format!("FD {f}.\n01 R{f} PIC X(3).")).collect::<Vec<_>>();
    let procedure = "DISPLAY 'dd_DIR' UPON ENVIRONMENT-NAME DISPLAY '@/a;@/b;' UPON ENVIRONMENT-VALUE \
                     OPEN INPUT F DISPLAY S READ F DISPLAY RF CLOSE F \
                     OPEN EXTEND F DISPLAY S WRITE RF FROM 'new' CLOSE F \
                     OPEN OUTPUT F DISPLAY S WRITE RF FROM 'out' CLOSE F \
                     OPEN INPUT A DISPLAY S READ A DISPLAY RA CLOSE A \
                     OPEN INPUT B DISPLAY S READ B DISPLAY RB READ B DISPLAY RB CLOSE B \
                     OPEN INPUT H DISPLAY S \
                     OPEN EXTEND G DISPLAY S WRITE RG FROM 'gee' CLOSE G \
                     OPEN INPUT X DISPLAY S READ X DISPLAY RX CLOSE X STOP RUN.";
    let there: &[(&str, &[u8])] = &[("a/keep", b""), ("b/f.txt", b"abc\n"), ("$X", b"dol\n")];
    for syntax in ["MF:VC-2.3-U2", "MF:VC-2.1", "MF:SX-2.2", "MF:OC-4.1"] {
        let group = vec![with_files("LISTS", &select.join("\n"), &files.join("\n"), "01 S PIC XX.", procedure)];
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(cobaltite_semantics::Platform::Unix);
        rules.syntax = Some(syntax.to_string());
        common::with_rules(rules, || check_groups_by("mf-path-lists", &[group], there, Dialect::MicroFocus));
    }
    // Object COBOL 4.1 (2.3.1, MFN-013): OPEN I-O of a file of a list which is in none makes it in the first path.
    let io_select = "SELECT F ASSIGN TO 'DIR/io.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.";
    let io_procedure = "DISPLAY 'dd_DIR' UPON ENVIRONMENT-NAME DISPLAY '@/a;@/b;' UPON ENVIRONMENT-VALUE \
                        OPEN I-O F DISPLAY S IF S = '00' WRITE RF FROM 'new' CLOSE F END-IF STOP RUN.";
    let io_group = vec![with_files("LISTIO", io_select, "FD F.\n01 RF PIC X(3).", "01 S PIC XX.", io_procedure)];
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    rules.syntax = Some("MF:OC-4.1".to_string());
    common::with_rules(rules, || check_groups_by("mf-list-io", &[io_group], &[], Dialect::MicroFocus));
}

/// OPEN of a file whose name is only spaces, from an item which was never set or the literal of two quotes (HRRTRHRTCF11): in
/// Java the message of the interpreter (UFI010, BKFHFHNAMES005), with COBDATA (HRENRHENVV01) and without it, and on Windows
/// before 2.3 too, where COBDATA is reserved.
#[test]
fn only_spaces_name_no_file_with_cobdata_hrenrhenvv01_bkfhfhnames005() {
    use cobaltite_semantics::Platform;
    let program = |to: &str| {
        let select = format!("SELECT F ASSIGN TO {to} FILE STATUS S.");
        vec![with_files("NONAME", &select, "FD F.\n01 R PIC X(3).", "01 S PIC XX.\n01 N PIC X(20).", "OPEN OUTPUT F DISPLAY S CLOSE F STOP RUN.")]
    };
    let (none, cobdata): (&[(&str, &str)], &[(&str, &str)]) = (&[], &[("COBDATA", ".")]);
    for (what, to, syntax, platform, env) in [
        ("mf-no-name", "N", "MF:VC-2.3-U2", Platform::Unix, none),
        ("mf-no-name-cobdata", "N", "MF:VC-2.3-U2", Platform::Unix, cobdata),
        ("mf-no-name-relative", "N ORGANIZATION RELATIVE", "MF:VC-2.3-U2", Platform::Unix, cobdata),
        ("mf-no-name-reserved", "N", "MF:VC-2.2-U2", Platform::Windows, cobdata),
        ("mf-no-name-quotes", "'\"\"'", "MF:VC-2.3-U2", Platform::Unix, cobdata),
    ] {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(platform);
        rules.syntax = Some(syntax.to_string());
        let (_, failures) = common::with_rules(rules, || common::java_run_with(what, &[program(to)], Dialect::MicroFocus, env));
        assert!(failures.contains("not supported: opening F, as its name is only spaces, and it is not known what the compiler does then"), "{what}: {failures}");
    }
}

/// What a path list refuses (BKFHFHNAMES009, BKFHFHNAMES010), COBDATA on Windows before 2.3 (HRENRHENVV01 of 2.1 to 2.2
/// Update 2), in Java with the words of the interpreter; and OPEN OUTPUT of a list where SEARCHONCREATE of a file handler
/// configuration file, which Java does not read, would give another path (HRFLRHEXFH29).
#[test]
fn path_lists_refused_bkfhfhnames009() {
    let program = |name: &str, to: &str, value: &str| {
        let select = format!("SELECT F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.");
        let procedure = format!(
            "DISPLAY 'dd_DIR' UPON ENVIRONMENT-NAME DISPLAY '{value}' UPON ENVIRONMENT-VALUE \
             OPEN OUTPUT F DISPLAY S CLOSE F STOP RUN."
        );
        vec![with_files(name, &select, "FD F.\n01 R PIC X(3).", "01 S PIC XX.", &procedure)]
    };
    let run = |what: &str, group: Vec<String>, syntax: &str, platform: Option<cobaltite_semantics::Platform>, env: &[(&str, &str)]| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = platform;
        rules.syntax = Some(syntax.to_string());
        // The runner tells on standard error why a program stopped.
        common::with_rules(rules, || common::java_run_with(what, &[group], Dialect::MicroFocus, env)).1
    };
    let unix = Some(cobaltite_semantics::Platform::Unix);
    let has = |failures: String, part: &str| assert!(failures.contains("not supported") && failures.contains(part), "{part}: {failures}");
    // The data folder of a run in Java of `what`, made with `files` in it, and the folder of that run (its current one).
    let made = |what: &str, files: &[&str]| {
        let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
        for file in files {
            let path = folder.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "abc\n").unwrap();
        }
        folder
    };
    has(run("mf-list-two", program("LTWO", "'DIR/DIR/f.txt'", "a;b"), "MF:VC-2.3-U2", unix, &[]), "both have several paths");
    has(run("mf-list-empty", program("LEMPTY", "'DIR/f.txt'", "a;;b"), "MF:VC-2.3-U2", unix, &[]), "with an empty one before the last");
    has(run("mf-list-lbr", program("LLBR", "'DIR/f.txt'", "a;l.lbr"), "MF:VC-2.3-U2", unix, &[]), "BKFHFHNAMES010");
    has(run("mf-list-cobdata", program("LCOBDATA", "'DIR'", "a;b"), "MF:VC-2.3-U2", unix, &[("COBDATA", "c")]), "of which a has no separator");
    // DIALECT"ACU" looks for a sub-path in COBDATA too (HRENRHENVV01).
    let acu = |name: &str| vec![format!("$SET DIALECT\"ACU\" DISPLAY\"CONSOLE\"\n$SET SIGN\"ASCII\"\n{}", program(name, "'DIR/f.txt'", "/a;/b")[0])];
    // Object COBOL 4.1 cannot take DIALECT"ACU": it came with 2.3 Update 1 (HRCDRHCDIR2P), so the ObjectCobol branch of
    // this refusal is reached only by a direct call with subpaths (mapping_of_cobol_3_2_bb243390044_15145_51 of
    // cobaltite-runtime); the ACU refusal itself is tested here at VC-2.3-U2.
    has(run("mf-list-acu", acu("LACU"), "MF:VC-2.3-U2", unix, &[("COBDATA", "/c")]), "DIALECT\"ACU\"");
    // A trailing empty entry where the file is only at the name without the list (f.txt in the current folder), by
    // OPEN OUTPUT of Server Express 2.2, which looks for the file (3.3.1 of fhname), as OPEN INPUT does.
    made("mf-list-unlisted", &["f.txt"]);
    has(run("mf-list-unlisted", program("LUNL", "'DIR/f.txt'", "@/a;@/c;"), "MF:SX-2.2", unix, &[]), "the list ends with an empty entry");
    // Level 12 may be Net Express 4.0, which makes the file of OPEN OUTPUT where it is, or 5.0, which makes it in the
    // first path.
    made("mf-list-either", &["java/b/f.txt"]);
    has(run("mf-list-either", program("LEITHER", "'DIR/f.txt'", "@/a;@/b"), "MF:LEVEL-12", unix, &[]), "is opened OUTPUT and is in");
    let windows = Some(cobaltite_semantics::Platform::Windows);
    has(run("mf-cobdata-reserved", program("LRES", "'out.txt'", "x"), "MF:VC-2.2-U2", windows, &[("COBDATA", "c")]), "HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2");
    let unknown = run("mf-cobdata-unknown", program("LRESU", "'out.txt'", "x"), "MF:VC-2.2-U2", None, &[("COBDATA", "c")]);
    has(unknown.clone(), "HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2");
    assert!(unknown.contains(cobaltite_semantics::Platform::HOW_TO_SET), "{unknown}");
    // The file is only in the second path, and a file handler configuration file is there.
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-list-search-{}", std::process::id())).join("java");
    std::fs::create_dir_all(folder.join("b")).unwrap();
    std::fs::write(folder.join("b").join("f.txt"), "abc\n").unwrap();
    let handler = folder.join("on.cfg");
    std::fs::write(&handler, "[XFH-DEFAULT]\nSEARCHONCREATE=ON\n").unwrap();
    let failures = run("mf-list-search", program("LSEARCH", "'DIR/f.txt'", "@/a;@/b"), "MF:VC-2.3-U2", unix, &[("EXTFH", handler.to_str().unwrap())]);
    assert!(failures.contains("not supported in Java") && failures.contains("HRFLRHEXFH29"), "{failures}");
    // In no path but at the name without the list, which the interpreter refuses with SEARCHONCREATE=ON (test
    // search_on_create_hrflrhexfh29 of cobaltite-interp) and makes in the first path without it.
    let folder = made("mf-list-search-unlisted", &["f.txt"]);
    let handler = folder.join("on.cfg");
    std::fs::write(&handler, "[XFH-DEFAULT]\nSEARCHONCREATE=ON\n").unwrap();
    let failures = run("mf-list-search-unlisted", program("LSEARCHU", "'DIR/f.txt'", "@/a;@/c;"), "MF:VC-2.3-U2", unix, &[("EXTFH", handler.to_str().unwrap())]);
    assert!(failures.contains("not supported in Java") && failures.contains("HRFLRHEXFH29"), "{failures}");
}

/// Where the platform is not known, the reason tells how to give it, in the words of the interpreter.
#[test]
fn platform_named_in_refusals() {
    for java in [include_str!("../src/CobolFile.java"), include_str!("../src/Cobol.java")] {
        assert!(java.contains(&format!("\"{}\"", cobaltite_semantics::Platform::HOW_TO_SET)));
    }
}

/// Where the file handler configuration file is, by the platform of the rules, as `where_the_file_is_bkfhfhcnfgu002` of
/// cobaltite-runtime: EXTFH; on UNIX `$COBDIR/etc/extfh.cfg` and then the one in the current folder, on Windows the other way
/// round (BKFHFHCNFGU002 of Visual COBOL 8.0; 6.1 of fhcnfg, Server Express 4.0 SP2). Which is read, the value of WRITETHRU
/// shows, which is refused (HRFLRHEXFH26). A COBDIR with several paths is refused where the file of one of them would count.
#[test]
fn where_the_handler_file_is_bkfhfhcnfgu002() {
    use cobaltite_semantics::Platform::{Unix, Windows};
    let what = "mf-handler-file";
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    let at = |name: &str| format!("{}/{name}", folder.display().to_string().replace('\\', "/"));
    // The runner tells on standard error why a program stopped.
    let run = |platform: Option<cobaltite_semantics::Platform>, files: &[&str], env: &[(&str, &str)]| {
        for file in files {
            let path = folder.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "[XFH-DEFAULT]\nWRITETHRU=no\n").unwrap();
        }
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = platform;
        let group = vec![source("HFILE", "", "DISPLAY 'ran' STOP RUN.")];
        common::with_rules(rules, || common::java_run_with(what, &[group], Dialect::MicroFocus, env)).1
    };
    let read = |ran: String, file: &str| {
        let told = format!("not supported: the line \"WRITETHRU=no\" of the file handler configuration file {file}, as");
        assert!(ran.contains(&told), "{file}: {ran}");
    };
    let (one, two) = (at("one"), at("two"));
    let one = one.as_str();
    let of_one = format!("{one}/etc/extfh.cfg");
    let both = ["extfh.cfg", "one/etc/extfh.cfg"];
    // A folder of a test on Windows has a drive letter, whose `:` parts the paths of UNIX.
    if cfg!(unix) {
        read(run(Some(Unix), &both, &[("COBDIR", one)]), &of_one);
        read(run(Some(Unix), &both[..1], &[("COBDIR", one)]), "extfh.cfg");
    }
    read(run(Some(Windows), &both, &[("COBDIR", one)]), "extfh.cfg");
    read(run(Some(Windows), &both[1..], &[("COBDIR", one)]), &of_one);
    read(run(None, &both[1..], &[("COBDIR", one)]), &of_one);
    let failures = run(None, &both, &[("COBDIR", one)]);
    assert!(failures.contains(&format!("not supported: there are the file handler configuration files extfh.cfg and {of_one}, and which counts depends on the platform")), "{failures}");
    assert!(failures.contains(cobaltite_semantics::Platform::HOW_TO_SET), "{failures}");
    // Several paths. On UNIX the file in COBDIR would come before the one here, on Windows after it.
    let (unix, windows) = (format!("{two}:{one}"), format!("{two};{one}"));
    let (unix, windows) = (unix.as_str(), windows.as_str());
    let refused = |ran: String, list: &str| {
        let told = format!("not supported: COBDIR has several paths, {list}, and there is {of_one}, but no page tells");
        assert!(ran.contains(&told) && ran.contains("BKFHFHCNFGU002"), "{list}: {ran}");
    };
    if cfg!(unix) {
        refused(run(Some(Unix), &both, &[("COBDIR", unix)]), unix);
        read(run(Some(Unix), &both[..1], &[("COBDIR", unix)]), "extfh.cfg");
    }
    refused(run(Some(Windows), &both[1..], &[("COBDIR", windows)]), windows);
    read(run(Some(Windows), &both, &[("COBDIR", windows)]), "extfh.cfg");
    let failures = run(Some(Windows), &[], &[("COBDIR", "c:\\a;c:\\b")]);
    assert!(failures.is_empty(), "{failures}");
}

/// COBFSTATCONV (HRCDRHCDIR1W) in Java as in the interpreter (`file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007` there): the
/// module which the environment variable COBFSTATCONV names is not called, so the run is refused before its first statement
/// where the variable is set, and where a program sets it (fhstat 4.6.1 of Object COBOL 4.1); without it the statuses are those
/// there are. CONVERTSTATUS of extfh.cfg is refused with and without the directive (HRFLRHEXFH0V, BKFHFHFSTAS007).
#[test]
fn file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007() {
    let program = |set: &str, name: &str, more: &str| {
        let procedure = format!("{more}OPEN INPUT F DISPLAY S STOP RUN.");
        set.to_string() + &with_files(name, "SELECT F ASSIGN TO 'none.dat' FILE STATUS S.", "FD F.\n01 R PIC X(10).", "01 S PIC XX.", &procedure)
    };
    let sets = "DISPLAY 'COBFSTATCONV' UPON ENVIRONMENT-NAME DISPLAY 'hoststat' UPON ENVIRONMENT-VALUE ";
    let with = "$SET COBFSTATCONV\n";
    // Without the variable: the same as the interpreter. A program without the directive can set it.
    let groups = [vec![program(with, "SCONV", "")], vec![program("", "SCONVN", sets)]];
    check_groups_by("mf-status-conversion", &groups, &[], Dialect::MicroFocus);
    // The runner tells on standard error why a program stopped.
    let run = |groups: &[Vec<String>], env: &[(&str, &str)]| common::java_run_with("mf-status-converter", groups, Dialect::MicroFocus, env).1;
    let told = |name: &str| format!("not supported: the environment variable COBFSTATCONV is hoststat, and {name} was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV");
    let variable = [("COBFSTATCONV", "hoststat")];
    let failures = run(&[vec![program(with, "SCONV", "")]], &variable);
    assert!(failures.contains(&told("SCONV")), "{failures}");
    // Also where only another program of the run has it, and where the program sets the variable.
    let failures = run(&[vec![program("", "SCONVM", ""), program(with, "SCONVO", "")]], &variable);
    assert!(failures.contains(&told("SCONVO")), "{failures}");
    let failures = run(&[vec![program(with, "SCONVS", sets)]], &[]);
    assert!(failures.contains(&told("SCONVS")), "{failures}");
    assert_eq!(run(&[vec![program("", "SCONVP", "")]], &variable), "");
    // A program translated separately from the one which starts the run asks for itself, at its start.
    let class = translated_together(&[program(with, "SCONV", "")], Dialect::MicroFocus).unwrap().remove(0);
    assert_eq!(class.source.matches("Cobol.Environment.convertsFileStatus(\"SCONV\");").count(), 2, "{}", class.source);
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-status-extfh-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (line, why) in [
        ("CONVERTSTATUS=hoststat", "as what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)"),
        ("ConvertStatus=hoststat", "as ConvertStatus is no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)"),
    ] {
        let file = folder.join("status.cfg");
        std::fs::write(&file, format!("[XFH-DEFAULT]\n{line}\n")).unwrap();
        let file = file.display().to_string().replace('\\', "/");
        for set in [with, ""] {
            let failures = run(&[vec![program(set, "SCONVF", "")]], &[("EXTFH", file.as_str())]);
            assert!(failures.contains(&format!("not supported: the line \"{line}\" of the file handler configuration file {file}, {why}")), "{failures}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// COBFSTATCONV (HRCDRHCDIR1W) in a program which is started without the main of a translated program, here by Java code, as one
/// translated separately is: `run` asks for the variable, of the computer and of the description of the input, before the
/// first statement. With main the description counts too.
#[test]
fn file_status_conversion_without_main_hrcdrhcdir1w() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-status-driver-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let program = |set: &str, name: &str| format!("{set}{}", source(name, "", "DISPLAY 'RAN' STOP RUN."));
    let mut names = Vec::new();
    for (set, name) in [("$SET COBFSTATCONV\n", "SCDRIVE"), ("", "SCPLAIN")] {
        let classes = translated_together(&[program(set, name)], Dialect::MicroFocus).unwrap();
        let class = classes[0].name.as_str();
        let driver = format!(
            "public class {class}Driver {{\n    public static void main(String[] args) {{\n        try {{\n            new {class}().run();\n        }} catch (Cobol.StopRun stop) {{\n        }} catch (RuntimeException e) {{\n            System.out.flush();\n            System.err.println(e.getMessage());\n            System.exit(3);\n        }}\n    }}\n}}\n"
        );
        // Each class of the runtime has the same text for both.
        for (name, text) in classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(cobaltite_java::runtime(&classes)) {
            std::fs::write(folder.join(format!("{name}.java")), text).unwrap();
        }
        std::fs::write(folder.join(format!("{class}Driver.java")), driver).unwrap();
        names.push(class.to_string());
    }
    let files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
    let made = std::process::Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8"]).args(&files).current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    for (name, value) in [("named", "\"hoststat\""), ("empty", "\"\""), ("unset", "false")] {
        std::fs::write(folder.join(format!("{name}.toml")), format!("format = 1\nenvironment = {{ COBFSTATCONV = {value} }}\n")).unwrap();
    }
    let run = |class: &str, variable: Option<&str>, description: Option<&str>| {
        let mut java = std::process::Command::new("java");
        java.args(common::JAVA_FLAGS).args(["-cp", "."]).arg(class).current_dir(&folder).stdin(std::process::Stdio::null());
        java.env_remove("COBALTITE_INPUT").env_remove("COBFSTATCONV").env_remove("EXTFH").env_remove("COBDIR").env_remove("COBCONFIGJVM");
        java.envs(variable.map(|v| ("COBFSTATCONV", v))).envs(description.map(|d| ("COBALTITE_INPUT", format!("{d}.toml"))));
        let out = java.output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n");
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let told = "not supported: the environment variable COBFSTATCONV is hoststat, and SCDRIVE was compiled with the directive COBFSTATCONV: ";
    for class in [names[0].clone(), format!("{}Driver", names[0])] {
        for (variable, description) in [(Some("hoststat"), None), (None, Some("named")), (Some(""), Some("named")), (Some("hoststat"), Some("unset"))] {
            let (code, out, errors) = run(&class, variable, description);
            assert!(code != Some(0) && out.is_empty() && errors.contains(told), "{class} {variable:?} {description:?}: {code:?} {out:?} {errors}");
        }
        for (variable, description) in [(None, None), (Some(""), None), (None, Some("empty")), (None, Some("unset"))] {
            assert_eq!(run(&class, variable, description), (Some(0), "RAN\n".into(), String::new()), "{class} {variable:?} {description:?}");
        }
    }
    // Without the directive no module is asked for.
    for class in [names[1].clone(), format!("{}Driver", names[1])] {
        assert_eq!(run(&class, Some("hoststat"), Some("named")), (Some(0), "RAN\n".into(), String::new()), "{class}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// IDXFORMAT and KEYCHECK of the file handler configuration file (HRFLRHEXFH15, HRFLRHEXFH1C of Visual COBOL 2.3) in a program which Java code
/// starts without the main of a translated program: they are read before the first statement, as main reads them. The file is that of a program
/// inside the second of two sources, and the tag is in Japanese. Java code can also start the second program, which the first one calls, start a
/// program again after it was refused, and start programs of two translations. A program of IBM does not read the file, nor what it calls.
#[test]
fn handler_file_without_main_hrflrhexfh15_hrflrhexfh1c() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-handler-driver-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let indexed = |name: &str, end: &str| {
        let select = "SELECT FA ASSIGN TO \"HDRIVE.IDX\" ORGANIZATION INDEXED RECORD KEY K.";
        with_files(name, select, "FD FA.\n01 R.\n02 K PIC XX.", "", &format!("OPEN OUTPUT FA CLOSE FA {end}"))
    };
    let outer = source("HDOUTER", "", "CALL \"HDINNER\" GOBACK.");
    let first = source("HDFIRST", "", "DISPLAY 'RAN' CALL \"HDOUTER\" STOP RUN.");
    let nested = format!("$SET NOKEYCHECK\n{outer}\n{}\nEND PROGRAM HDINNER.\nEND PROGRAM HDOUTER.\n", indexed("HDINNER", "GOBACK."));
    let mut classes = translated_together(&[first, nested], Dialect::MicroFocus).unwrap();
    let name_of = |classes: &[cobaltite_java::Class], has_main: bool| {
        classes.iter().find(|c| c.source.contains("static void main(") == has_main).expect("one has a main and one has none").name.clone()
    };
    let (class, second) = (name_of(&classes, true), name_of(&classes, false));
    let other = translated_together(&[indexed("HDOTHER", "DISPLAY 'OTHER' GOBACK.")], Dialect::MicroFocus).unwrap();
    let other_class = other[0].name.clone();
    // A program of IBM which calls one of Micro Focus, translated together.
    let ibm = common::model_by(&source("HDIBM", "", "DISPLAY 'IBM' CALL \"HDLATER\" GOBACK."), Dialect::Ibm);
    let later = common::model_by(&indexed("HDLATER", "DISPLAY 'LATER' GOBACK."), Dialect::MicroFocus);
    let mixed = cobaltite_java::translate(&[&ibm, &later], cobaltite_java::Options { files: vec!["ibm.cbl".into(), "later.cbl".into()], ..common::options() });
    let mixed = mixed.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>()).unwrap();
    let (ibm_class, later_class) = (name_of(&mixed, true), name_of(&mixed, false));
    classes.extend(other);
    classes.extend(mixed);
    // Starts each, and tells why it ended.
    let driver = |name: &str, started: &[String]| {
        let each = |s: &String| {
            format!(
                "        try {{\n            {s}.run();\n        }} catch (Cobol.StopRun stop) {{\n        }} catch (RuntimeException e) {{\n            System.out.flush();\n            System.err.println(e.getMessage());\n            code = 3;\n        }}\n"
            )
        };
        let all: String = started.iter().map(each).collect();
        let text = format!("public class {name} {{\n    public static void main(String[] args) {{\n        int code = 0;\n{all}        System.exit(code);\n    }}\n}}\n");
        std::fs::write(folder.join(format!("{name}.java")), text).unwrap();
    };
    let new = |class: &str| format!("new {class}()");
    driver("HandlerDriver", &[new(&class)]);
    driver("CalledDriver", &[format!("{second}.program")]);
    driver("AgainDriver", &[new(&class), new(&class)]);
    driver("OtherDriver", &[new(&other_class), new(&class)]);
    driver("IbmDriver", &[new(&ibm_class), format!("{later_class}.program")]);
    for (name, text) in classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(cobaltite_java::runtime(&classes)) {
        std::fs::write(folder.join(format!("{name}.java")), text).unwrap();
    }
    let files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
    let made = std::process::Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8"]).args(&files).current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let run = |class: &str, handler: &[u8]| {
        let _ = std::fs::remove_file(folder.join("HDRIVE.IDX"));
        std::fs::write(folder.join("extfh.cfg"), handler).unwrap();
        let mut java = std::process::Command::new("java");
        java.args(common::JAVA_FLAGS).args(["-Dfile.encoding=UTF-8", "-Dstderr.encoding=UTF-8", "-Dsun.stderr.encoding=UTF-8", "-cp", "."]).arg(class);
        java.current_dir(&folder).stdin(std::process::Stdio::null()).env_remove("COBALTITE_INPUT").env_remove("EXTFH").env_remove("COBDIR").env_remove("COBCONFIGJVM");
        let out = java.output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n");
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let opening = "not supported: opening FA, an indexed file, ";
    let format_3 = "[売上.dat]\nIDXFORMAT=3\n".as_bytes();
    let key_check = b"[XFH-DEFAULT]\nKEYCHECK=ON\n".as_slice();
    let told_format = format!("{opening}as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [売上.dat], ");
    let told_keys = format!("{opening}with NOKEYCHECK, as the file handler configuration file extfh.cfg has KEYCHECK=ON under [XFH-DEFAULT]. ");
    for (class, times) in [(class.as_str(), 1), ("HandlerDriver", 1), ("CalledDriver", 1), ("AgainDriver", 2)] {
        // In Shift_JIS the file cannot be read, as in run.
        let not_read = "the file handler configuration file extfh.cfg cannot be read: stream did not contain valid UTF-8";
        for (handler, told) in [(format_3, told_format.as_str()), (key_check, &told_keys), (b"[\x94\x84\x8f\xe3.dat]\nIDXFORMAT=8\n", not_read)] {
            let (code, out, errors) = run(class, handler);
            assert!(code != Some(0) && out.is_empty() && errors.matches(told).count() == times, "{class} {told}: {code:?} {out:?} {errors}");
            assert!(!folder.join("HDRIVE.IDX").exists(), "{class} {told}");
        }
    }
    let (code, out, errors) = run("OtherDriver", key_check);
    assert!((code, out.as_str(), errors.matches(&told_keys).count()) == (Some(3), "OTHER\n", 1), "{code:?} {out:?} {errors}");
    assert_eq!(run(&ibm_class, format_3), (Some(0), "IBM\nLATER\n".into(), String::new()));
    let (code, out, errors) = run("IbmDriver", format_3);
    assert!((code, out.as_str(), errors.matches(&told_format).count()) == (Some(3), "IBM\nLATER\n", 1), "{code:?} {out:?} {errors}");
    for (class, out) in [("CalledDriver", ""), ("HandlerDriver", "RAN\n"), (class.as_str(), "RAN\n"), ("AgainDriver", "RAN\nRAN\n"), ("OtherDriver", "OTHER\nRAN\n")] {
        assert_eq!(run(class, b"[XFH-DEFAULT]\nIDXFORMAT=8\n"), (Some(0), out.into(), String::new()), "{class}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// ASSIGN TO DYNAMIC: the value of the data item is the name of the file (HRLHLHPDF209; BKFHFHNAMES005,
/// HHFLCHNAME02 of Enterprise Developer 11.0), the same in Java as in the interpreter.
#[test]
fn assign_to_dynamic() {
    let select = "SELECT F ASSIGN TO DYNAMIC WS-NAME ORGANIZATION LINE SEQUENTIAL FILE STATUS S.";
    let files = "FD F.\n01 R PIC X(5).";
    let data = "01 S PIC XX.\n01 WS-NAME PIC X(200).";
    let procedure = "MOVE '@/dyn.txt' TO WS-NAME OPEN OUTPUT F DISPLAY S WRITE R FROM 'dyn' CLOSE F \
                     OPEN INPUT F READ F DISPLAY R CLOSE F \
                     MOVE '@/none.txt' TO WS-NAME OPEN INPUT F DISPLAY S STOP RUN.";
    let group = vec![with_files("DYN", select, files, data, procedure)];
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    common::with_rules(rules, || check_groups_by("mf-dynamic", &[group], &[], Dialect::MicroFocus));
}

/// COBDATA with DIALECT"ACU" in Java, as `with_cobdata` of cobaltite-runtime: a name with a sub-path is looked for in
/// the locations of COBDATA too ("RM/COBOL または ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てで
/// サブパスを使用できます", HRENRHENVV01), and one from the root is refused; without the dialect a sub-path is not.
#[test]
fn cobdata_subpaths() {
    let dir = unix_names::folder(&format!("cobaltite-java-mf-{}-cobdata", std::process::id()));
    std::fs::create_dir_all(dir.join("d")).unwrap();
    std::fs::write(dir.join("d").join("in.txt"), "abc\n").unwrap();
    let program = |name: &str, dialect: &str, to: &str| {
        let select = format!("SELECT F ASSIGN TO '{to}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.");
        let procedure = "OPEN INPUT F IF S = '00' READ F CLOSE F ELSE MOVE 9 TO RETURN-CODE END-IF STOP RUN.";
        vec![format!("{dialect}{}", with_files(name, &select, "FD F.\n01 R PIC X(3).", "01 S PIC XX.", procedure))]
    };
    let env = [("COBDATA", dir.to_str().unwrap())];
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    let acu = "$SET DIALECT\"ACU\"\n$SET SIGN\"ASCII\"\n";
    let (found, failures) = common::with_rules(rules.clone(), || {
        common::java_run_with("mf-cobdata-acu", &[program("CDACU", acu, "d/in.txt")], Dialect::MicroFocus, &env)
    });
    assert!(found, "{failures}");
    // The folder is not there then: the point UFI055.
    let (_, failures) = common::with_rules(rules.clone(), || {
        common::java_run_with("mf-cobdata-mf", &[program("CDMF", "", "d/in.txt")], Dialect::MicroFocus, &env)
    });
    assert!(failures.contains("(UFI055 "), "{failures}");
    let (_, failures) = common::with_rules(rules, || {
        common::java_run_with("mf-cobdata-root", &[program("CDROOT", acu, "/d/in.txt")], Dialect::MicroFocus, &env)
    });
    assert!(failures.contains("begins at the root") && failures.contains("HRENRHENVV01"), "{failures}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// JVM COBOL reads its run-time tuners from the Java properties file of COBCONFIGJVM, not from the configuration
/// file of COBCONFIG, which is for native COBOL (HRRTRHRTCF01); no page lists the names of those properties, so a
/// run with COBCONFIGJVM is refused before the program starts, and COBCONFIG is not read.
#[test]
fn configuration_of_jvm_cobol() {
    let group = vec![source("JVMCFG", "", "DISPLAY 'ran' STOP RUN.")];
    let (ended, failures) = common::java_run_with("mf-cobconfigjvm", &[group.clone()], Dialect::MicroFocus, &[("COBCONFIGJVM", "jvm.properties")]);
    assert!(!ended, "{failures}");
    assert!(failures.contains("not supported: COBCONFIGJVM names jvm.properties") && failures.contains("HRRTRHRTCF01"), "{failures}");
    // A COBCONFIG which would stop native COBOL with COBRT079 (HRERRHRERR1T) is not read.
    let wrong = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-cobconfig", std::process::id()));
    std::fs::write(&wrong, "set current_month=13\n").unwrap();
    let env = [("COBCONFIG", wrong.to_str().unwrap()), ("COBCONFIGJVM", "")];
    let (ended, failures) = common::java_run_with("mf-cobconfig", &[group], Dialect::MicroFocus, &env);
    let _ = std::fs::remove_file(&wrong);
    assert!(ended, "{failures}");
}

/// Files on the devices of Micro Focus, as in the interpreter: JVM COBOL uses the file handler of Micro Focus by
/// default (GUID-531C23B5), with its device names (HRRTRHRTCF1S; BKDNDNMIGRS006). :CI: is read a record at a time from
/// what ACCEPT reads, and stdout and :CO: are written in order with DISPLAY (15.2.1 of prdevc, Server Express 4.0
/// SP2). A printer is refused, and so is a name which means something else on the other platform when it is not
/// known (Table 14-1 of prdevc, Object COBOL 4.1).
#[test]
fn devices() {
    let select = "SELECT I ASSIGN TO ':CI:' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\n\
                  SELECT O ASSIGN TO 'stdout' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\n\
                  SELECT F ASSIGN TO ':CO:' FILE STATUS S.";
    let files = "FD I.\n01 R PIC X(10).\nFD O.\n01 P PIC X(10).\nFD F.\n01 Q PIC X(3).";
    let data = "01 A PIC X(10).\n01 S PIC XX.";
    let procedure = "OPEN INPUT I OUTPUT O F. READ I. ACCEPT A. DISPLAY 'D1'. WRITE P FROM R. DISPLAY '[' A ']'. \
                     WRITE Q FROM 'xyz'. DISPLAY ' fixed'. READ I. WRITE P FROM R. \
                     PERFORM 4 TIMES READ I AT END DISPLAY 'END' NOT AT END DISPLAY R END-READ END-PERFORM. CLOSE I O F. DISPLAY S. STOP RUN.";
    let group = vec![with_files("DEVICES", select, files, data, procedure)];
    on_unix(|| common::check_groups_with("mf-devices", &[group], &[], Dialect::MicroFocus, "one\ntwo\nthree\nfour\nlast"));
    let select = "SELECT O ASSIGN TO 'LPT1' ORGANIZATION LINE SEQUENTIAL.";
    let group = vec![with_files("PRINTER", select, "FD O.\n01 P PIC X(5).", "01 X PIC X.", "OPEN OUTPUT O. STOP RUN.")];
    let failures = common::java_failures("mf-printer", &[group], Dialect::MicroFocus);
    assert!(failures.contains("not supported: the file LPT1, as its name means something else on Windows"), "{failures}");
}

/// SWITCH-TYPE"1" (HRCDRHCDIR6V): each program has its own switches, which the class `CobolSwitches` of all programs
/// is not. So SET of a switch is refused where the run has more than one program; one program alone is as before.
#[test]
fn switches_of_each_program() {
    let set = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SW1.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
               SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.\nPROCEDURE DIVISION.\nSET S1 TO ON\n\
               IF S1-ON DISPLAY 'ON' END-IF\nCALL 'SW2'\nSTOP RUN.\n";
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SW2.\nPROCEDURE DIVISION.\nEXIT PROGRAM.\n";
    let errors = translated_together(&[set.to_string(), other.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let expected = "not supported in Java: SET of a switch where each program has switches of its own (SWITCH-TYPE\"1\" of Micro Focus) and the run has more than one program";
    assert!(errors.iter().any(|e| e == expected), "{errors:?}");
    let alone = set.replace("CALL 'SW2'\n", "");
    check_groups_by("mf-own-switches", &[vec![alone]], &[], Dialect::MicroFocus);
}

/// Pointer Dereferencing, the storage of the TYPEDEF of a pointer at its address (6fVuN8Enwj7ZJXsKAYELdw
/// of Visual COBOL 12.0, la9sNSuv1cVrJ577_SFSKA of 10.0), with the forms of Pointer Examples
/// (SxqxYvQ3NfNo9YB4zwNvCw of 10.0) and pointer coercion (USAGE, orn0QZ4XgkL2ETAB_kfGIw of 10.0).
#[test]
fn pointer_dereferencing() {
    let data = "01 TYPE1 TYPEDEF.\n   03 ARRAY1 PIC X(5) OCCURS 3.\n   03 BUFF1 PIC X(10).\n\
                01 TYPE2 TYPEDEF.\n   03 COMPONENT-1 PIC X(10).\n\
                01 N1 TYPE1.\n01 P1 POINTER TYPE1.\n01 G2 TYPE2.\n01 P2 POINTER TO TYPE1.";
    let procedure = "MOVE 'abcde' TO N1::ARRAY1(1). MOVE 'abcde' TO N1::ARRAY1(2)(2:4). MOVE 'abcdef' TO BUFF1 OF N1. \
                     SET P1 TO ADDRESS OF N1. DISPLAY P1::ARRAY1(2)(2:1). DISPLAY P1::BUFF1(3:2). DISPLAY P1::DATA(8:3). \
                     DISPLAY ARRAY1(2)(1:3) AT P1. DISPLAY ARRAY1(2) AT P1. DISPLAY BUFF1(3:2) AT P1. DISPLAY DATA(8:3) AT P1. \
                     MOVE 'XY' TO BUFF1(1:2) AT P1. DISPLAY BUFF1 OF N1. \
                     SET P2 AS TYPE2 TO ADDRESS OF G2. MOVE '0123456789' TO P2 AS TYPE2::COMPONENT-1. DISPLAY G2. \
                     SET P1 TO NULL. SET P1 TO P2. DISPLAY DATA(1:4) AT P1. STOP RUN.";
    check("mf-dereferencing", data, procedure);
    // Java has one area for TYPE1, which one statement cannot have at the addresses of two pointers.
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TWO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
               01 TYPE1 TYPEDEF.\n   03 BUFF1 PIC X(4).\n01 N1 TYPE1.\n01 N2 TYPE1.\n01 P1 POINTER TYPE1.\n01 P2 POINTER TYPE1.\n\
               PROCEDURE DIVISION.\nSET P1 TO ADDRESS OF N1 SET P2 TO ADDRESS OF N2\nMOVE P1::BUFF1 TO P2::BUFF1 STOP RUN.\n";
    let errors = translated_together(&[two.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let expected = "not supported in Java: TYPE1 at the addresses in two pointers in one statement, as Java has one area for it";
    assert!(errors.iter().any(|e| e == expected), "{errors:?}");
}

/// Format 5 of qualification with subscripts, each name with its own, from the highest name down
/// (General Rules for Format 5 of Qualification, MINrWe_o30Xc_kMAiR6GUg of Visual COBOL 10.0; the
/// examples of Uniqueness of Reference, rdKjEpNx2UUJISRjn3bDAA of 12.0).
#[test]
fn qualification_with_colons_and_subscripts() {
    let data = "01 TABLE2.\n   03 GRP1 OCCURS 3.\n      05 GRP2 OCCURS 3.\n         07 X1 PIC X(3).\n         07 X2 PIC X(3).\n01 I PIC 9 VALUE 1.";
    let procedure = "MOVE '456' TO TABLE2::GRP1(2)::GRP2(2)::X1. MOVE '789' TO TABLE2::GRP1::GRP2::X2(2, 2). \
                     MOVE 'ABC' TO TABLE2::GRP1(I + 2)::GRP2(I)::X2. \
                     DISPLAY X1 OF TABLE2(2, 2) X2 OF TABLE2(2 2) TABLE2::GRP1(3)::X2(1). STOP RUN.";
    check("mf-colons", data, procedure);
}

/// ARITHMETIC"OSVS" (HRLHLPDF603S005): the intermediate results of IBM VS COBOL for OS/VS, GC26-3857-3 Appendix D,
/// pp. 419-421 (run.arithmetic = "os-vs"): dmax decimals in a quotient and Figure 105 (pp. 420-421), the last
/// operation into the receiver itself (p. 420), and a single pair into a COMP item under TRUNC (p. 419).
#[test]
fn os_vs_arithmetic() {
    let data = "01 A PIC 9V99 VALUE 1.11.\n01 B PIC 9V99 VALUE 1.11.\n01 C PIC 9 VALUE 3.\n01 D PIC 9 VALUE 2.\n\
                01 X PIC 99V99.\n01 Y PIC 9V99.\n01 L PIC 9(18) VALUE 123456789012345678.\n01 Z PIC 9(18).\n\
                01 G PIC 9(9)V9(9) VALUE 0.000000001.\n01 H PIC 9(4)V9(9) VALUE 0.000000001.\n01 S PIC V9(18).\n\
                01 CB PIC 9 COMP VALUE 3.\n01 DB PIC 9 COMP VALUE 2.\n01 YB PIC 9V99 COMP VALUE 0.\n01 RB PIC 9V99 COMP VALUE 0.\n\
                01 DQ PIC 9V9(5) COMP VALUE 1.5.\n01 YP PIC 9(2)V9(16) COMP.\n01 P PIC S9(3)V9 COMP-3 VALUE -12.5.\n01 Q PIC S9(5)V99.";
    let procedure = "COMPUTE X = A * B / C * 100. DISPLAY X. COMPUTE Z = L * 1. DISPLAY Z. \
                     IF G * H = 0 DISPLAY 'CUT' ELSE DISPLAY 'KEPT' END-IF. COMPUTE S = G * H. DISPLAY S. \
                     COMPUTE Y ROUNDED = D / C. DISPLAY Y. COMPUTE Y = D / C + 0. DISPLAY Y. \
                     COMPUTE X = A ** 2 + 1. DISPLAY X. COMPUTE YB = DB / CB. DISPLAY YB. ADD DB TO YB. DISPLAY YB. \
                     COMPUTE YP = DQ ** 3. DISPLAY YP. DIVIDE DB BY CB GIVING YB REMAINDER RB. DISPLAY YB ' ' RB. \
                     ADD A B TO X. DISPLAY X. COMPUTE Q = P * A - D / C. DISPLAY Q. \
                     SUBTRACT A FROM P GIVING Q. DISPLAY Q. STOP RUN.";
    let source = format!("$SET ARITHMETIC\"OSVS\"\n{}", source("MFOSVS", data, procedure));
    check_groups_by("mf-os-vs", &[vec![source]], &[], Dialect::MicroFocus);
}

/// [MF] A size error without ON SIZE ERROR: "the value of those resultant-identifier(s) affected is undefined"
/// (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0, HRLHLHPDF60TU902), which ends the run in Java as in the
/// interpreter, with the same message; the documented cases keep their value: HOSTARITHMETIC cuts DISPLAY
/// and COMP-3 targets without `**` (HRCDRHCDIR8C), TRUNC cuts COMP to its picture (HRCDRHCDIR73,
/// e_tGrNvvqQi1SuyfwFUsHw: 13 + 150 gives 63), COMP-5 and COMP-X keep what fits their bytes (gor1gbCfj_mv7KpGDb7mTQ).
/// NOT ON SIZE ERROR alone is as no phrase (yaGIFm~isanvDJYFRzN45g, X~izEPBZ_fizqEGvwTzZCw), except that COMP-5 and
/// COMP-X then keep their value at a size error, which the 9s decide (gor1gbCfj_mv7KpGDb7mTQ).
/// NOTRUNC binary items, which Java does not translate (rules.rs), are tested in the interpreter only. Each program
/// ends at its last statement but STOP RUN.
#[test]
fn size_error_undefined_yagifm() {
    let undefined = "not supported: a size error without ON SIZE ERROR, ";
    let data = "01 D PIC 99 VALUE 13.\n01 P PIC 99 COMP-3 VALUE 13.\n01 B PIC 99 COMP VALUE 13.\n01 F PIC 99 COMP-5 VALUE 13.\n\
                01 X PIC 99 COMP-X VALUE 13.\n01 E PIC Z9.\n01 V PIC 9V9 VALUE 1.5.\n01 Q PIC 9.\n01 R PIC 9.\n01 N PIC 999.";
    // Name, directives, statements, and the reason in the message (none: no size error is undefined).
    let cases: [(&str, &str, &str, Option<&str>); 15] = [
        ("SEDISP", "", "ADD 150 TO D ON SIZE ERROR DISPLAY 'SE' END-ADD. DISPLAY D. ADD 150 TO D.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SEPACK", "", "COMPUTE P = P * 10.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SECONST", "", "COMPUTE D = 100.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SEDECS", "", "COMPUTE D = V * 70.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SEHOST", "$SET HOSTARITHMETIC\n", "ADD 150 TO D. DISPLAY D. COMPUTE P = P + 150. DISPLAY P. COMPUTE D = 100. DISPLAY D.", None),
        ("SEPOWER", "$SET HOSTARITHMETIC\n", "COMPUTE D = D ** 3.", Some("HOSTARITHMETIC cuts its high-order digits only")),
        ("SETRUNC", "$SET TRUNC\n", "ADD 150 TO B. DISPLAY B. ADD 150 TO F. DISPLAY F.", None),
        ("SEANSI", "$SET TRUNC\"ANSI\"\n", "ADD 150 TO B.", Some("binary target which holds the digits of its picture")),
        ("SECOMP5", "", "ADD 150 TO F. DISPLAY F. ADD 70000 TO F.", Some("does not fit the bytes of the target")),
        ("SECOMPX", "", "ADD 150 TO X. MOVE X TO N. DISPLAY N. ADD 100 TO X.", Some("does not fit the bytes of the target")),
        ("SEEDIT", "", "ADD 150 TO D GIVING E.", Some("numeric-edited or national target")),
        ("SEDIVIDE", "", "DIVIDE 7 INTO 50 GIVING Q REMAINDER R. DISPLAY Q R. DIVIDE 7 INTO 99 GIVING Q.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SECHECKED", "", "COMPUTE D = D * 100 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE. DISPLAY D.", None),
        ("SENOT", "", "ADD 1 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD. ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD.", Some("DISPLAY, COMP-3 or COMP-6 target")),
        ("SENOTX", "", "ADD 150 TO F NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD. DISPLAY F. ADD 250 TO X NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD. MOVE X TO N. DISPLAY N. ADD 1 TO X NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD. MOVE X TO N. DISPLAY N.", None),
    ];
    for (name, directives, statements, why) in cases {
        let program = format!("{directives}{}", source(name, data, &format!("{statements} DISPLAY 'END'. STOP RUN.")));
        let groups = [vec![program]];
        check_groups_by(name, &groups, &[], Dialect::MicroFocus);
        let failures = common::java_failures(name, &groups, Dialect::MicroFocus);
        match why {
            Some(why) => assert!(failures.contains(undefined) && failures.contains(why), "{name}: {failures}"),
            None => assert!(!failures.contains(undefined), "{name}: {failures}"),
        }
    }
}

/// SPZERO (HRCDRHCDIR64): the interpreter takes spaces in numeric items of USAGE DISPLAY as zeros in the statements
/// compiled with it (`spzero_*` in micro_focus.rs of cobaltite-interp); Java refuses the program. NOSPZERO, the
/// default, changes nothing.
#[test]
fn spzero_refused_hrcdrhcdir64() {
    let program = |set: &str| {
        format!(
            "$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SZ.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9(3) VALUE 5.\nPROCEDURE DIVISION.\nADD 1 TO N DISPLAY N STOP RUN.\n"
        )
    };
    let errors = translated_together(&[program("SPZERO")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let expected = format!("not supported in Java: {}", cobaltite_ir::SPACES_ZERO);
    assert!(errors.iter().any(|e| *e == expected), "{errors:?}");
    check_groups_by("mf-nospzero", &[vec![program("NOSPZERO")]], &[], Dialect::MicroFocus);
}

/// DBSPACE"MIXED" (HRCDRHCDIR2J) in Java, by its own `Cobol.compareMixed`, the same as `compare_mixed` of the interpreter:
/// in IF, EVALUATE and PERFORM UNTIL an alphanumeric item is equal to SPACE with spaces of one byte and DBCS spaces mixed,
/// and of two data items of different lengths the rest of the longer is compared with SPACE so. A comparison which the page
/// does not define (an order, a literal, a level 88) stops the program with the text of the interpreter where the rules
/// differ. The DBCS space is that of the code page of the source, Shift JIS here; Java has no DBCS items.
#[test]
fn dbspace_mixed_hrcdrhcdir2j() {
    let program = |name: &str, data: &str, statements: &str| format!("$SET DBSPACE\"MIXED\"\n{}", source(name, data, &format!("{statements} STOP RUN.")));
    let data = "01 X PIC X(6).\n   88 EMPTY VALUE SPACE.\n01 Y PIC X(4) VALUE 'AB'.\n01 I PIC 9 VALUE 0.\n\
                01 T.\n   05 E OCCURS 3 ASCENDING KEY K INDEXED BY J.\n      10 K PIC X(4).";
    let defined = "MOVE X\"208140208140\" TO X IF X = SPACE DISPLAY '1' END-IF IF X NOT = SPACES DISPLAY 'NO' END-IF \
                   EVALUATE X WHEN SPACE DISPLAY '2' END-EVALUATE EVALUATE TRUE WHEN X = SPACE DISPLAY '3' END-EVALUATE \
                   PERFORM UNTIL X = SPACE OR I = 5 ADD 1 TO I END-PERFORM DISPLAY I \
                   MOVE X\"414220208140\" TO X IF X = Y DISPLAY '5' END-IF IF Y NOT = X DISPLAY 'NO' END-IF \
                   MOVE 'AB' TO X IF X = 'AB' DISPLAY 'AB' END-IF IF X > SPACE DISPLAY 'GT' END-IF \
                   MOVE SPACES TO X IF EMPTY DISPLAY 'EMPTY' END-IF \
                   MOVE X\"208140208140\" TO X IF X >= SPACE DISPLAY 'GE' END-IF IF SPACE <= X DISPLAY 'LE' END-IF \
                   EVALUATE X WHEN SPACE THRU 'Z' DISPLAY 'IN' END-EVALUATE \
                   MOVE X\"414120204142202041432020\" TO T \
                   SEARCH ALL E AT END DISPLAY 'NONE' WHEN K(J) = 'AB' DISPLAY 'FOUND' END-SEARCH \
                   MOVE X\"414120204142202020202020\" TO T SET J TO 1 \
                   SEARCH E AT END DISPLAY 'NONE' WHEN K(J) = SPACE DISPLAY 'SP' END-SEARCH \
                   MOVE X\"208140204120\" TO X IF X = SPACE DISPLAY 'NO' ELSE DISPLAY '7' END-IF";
    let undefined = [
        "MOVE X\"208140208140\" TO X DISPLAY 'BEFORE' IF X > SPACE DISPLAY 'GT' END-IF DISPLAY 'AFTER'",
        "MOVE X\"208140208140\" TO X DISPLAY 'BEFORE' IF EMPTY DISPLAY 'EMPTY' END-IF DISPLAY 'AFTER'",
        "MOVE X\"208140208140\" TO X DISPLAY 'BEFORE' IF X <= SPACE DISPLAY 'LE' END-IF DISPLAY 'AFTER'",
        "MOVE X\"414120204142814041432020\" TO T DISPLAY 'BEFORE' SEARCH ALL E WHEN K(J) = 'AB' DISPLAY 'AB' END-SEARCH DISPLAY 'AFTER'",
        "MOVE X\"414120202081402041432020\" TO T DISPLAY 'BEFORE' SET J TO 1 SEARCH E WHEN K(J) = SPACE DISPLAY 'SP' END-SEARCH DISPLAY 'AFTER'",
        "MOVE X\"414220208140\" TO X DISPLAY 'BEFORE' IF X = 'AB' DISPLAY 'AB' END-IF DISPLAY 'AFTER'",
    ];
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let groups = [vec![program("MX0", data, defined)]];
    let shown = common::interpreted_by(&groups[0], Dialect::MicroFocus);
    check_groups_by("mf-dbspace-mixed", &groups, &[], Dialect::MicroFocus);
    let refused: Vec<Vec<String>> = undefined.iter().enumerate().map(|(i, s)| vec![program(&format!("MX{}", i + 1), data, s)]).collect();
    let interpreted = common::interpreted_failure(&refused[0], Dialect::MicroFocus);
    let failures = common::java_failures("mf-dbspace-mixed-refused", &refused, Dialect::MicroFocus);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert_eq!(shown, "1\n2\n3\n0\n5\nAB\nGT\nEMPTY\nGE\nLE\nIN\nFOUND\nSP\n7\n");
    assert!(interpreted.contains(cobaltite_runtime::MIXED_SPACES), "{interpreted}");
    assert_eq!(failures.matches(cobaltite_runtime::MIXED_SPACES).count(), undefined.len(), "{failures}");
}

/// UAR001 at `unguaranteed` (docs/unspecified-behaviour.md): COMP-1 and COMP-2 in arithmetic and comparisons with
/// ARITHMETIC"MF" are computed in the register of 40 digits (HRLHLPDF603S005) with the exact value of the item, and a
/// floating-point receiver gets the nearest binary number (HRLHLHDPF60R), in Java as in the interpreter. By default the
/// program is refused before Java gets it (`crates/cobaltite-interp/tests/micro_focus.rs`).
#[test]
fn floating_items_unguaranteed_uar001_hrlhlpdf603s005() {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UAR001=unguaranteed").unwrap();
    let data = "01 F COMP-2 VALUE 0.1.\n01 G COMP-1 VALUE 1.5.\n01 D COMP-2.\n01 N PIC 9(3)V9(4).\n01 I PIC 9.";
    // The double nearest to 0.1 is 0.10000000000000000555..., above it; three times that lies below the middle between two
    // doubles, whose lower one is 0.29999999999999998889...
    let procedure = "COMPUTE N = G * 3 + 0.25 DISPLAY N. IF G > 1.4 DISPLAY 'GT' END-IF. IF F > 0.1 DISPLAY 'ABOVE' END-IF.
                     ADD 1 TO G DISPLAY G. COMPUTE D = F * 3 DISPLAY D. COMPUTE D = 1 / 4 DISPLAY D. COMPUTE I = G * 3 DISPLAY I.
                     EVALUATE G WHEN 2.5 DISPLAY 'TWO AND A HALF' END-EVALUATE. SUBTRACT G FROM D DISPLAY D. STOP RUN.";
    let program = vec![source("MFUAR001", data, procedure)];
    let shown = common::with_rules(rules.clone(), || common::interpreted_by(&program, Dialect::MicroFocus));
    assert_eq!(shown, "0047500\nGT\nABOVE\n .25000000E 01\n .299999999999999989E 00\n .250000000000000000E 00\n7\nTWO AND A HALF\n-.225000000000000000E 01\n");
    common::with_rules(rules, || check_groups_by("mf-uar001", &[program], &[], Dialect::MicroFocus));
}

/// INVOKED in a call prototype, the point UCA017 (HRLHLHOOXT08, HRLHLHPDF604IMG): Java refuses the source before anything
/// is translated, as `run` does (`crates/cobaltite-interp/tests/micro_focus.rs`): by default with the refusal of the point,
/// and with `unguaranteed` the program after the prototype, which is never executed (HRLHLHPDF601), is translated.
#[test]
fn invoked_in_a_call_prototype_is_refused_as_by_run_uca017_hrlhlhooxt08() {
    let sources = "PROGRAM-ID. PROTO IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC 9(8) COMP-X.\n01 B PIC X(255).\n\
                   PROCEDURE DIVISION USING A B\n    INVOKED AS ==SHOW-BOX <a> <b>==.\nEND PROGRAM PROTO.\n\
                   IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n";
    let point = "(UCA017 unspecified.calls.invoked-in-call-prototype-mf, unknown:";
    let errors = translated_together(&[sources.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("INVOKED in the PROCEDURE DIVISION header of the call prototype PROTO") && e.contains(point)), "{errors:?}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UCA017=unguaranteed").unwrap();
    let translated = common::with_rules(rules, || translated_together(&[sources.to_string()], Dialect::MicroFocus)).map(|_| ());
    cobaltite_rules::unspecified::take_reached();
    assert_eq!(translated.err(), None);
}

/// INVOKED in the header of an ordinary program, or of a method of a class which is not external, which no format has
/// (HRLHLHOOXT08: "A method interface definition must be nested within an external class"): Java refuses the source
/// before anything is translated, with the error `run` gives (`crates/cobaltite-interp/tests/micro_focus.rs`).
#[test]
fn invoked_outside_a_method_of_an_external_class_is_refused_as_by_run_hrlhlhooxt08() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION\n    INVOKED AS ==SHOW-BOX <SELF>==.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n";
    let method = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n\
                  CLASS-ID. C1.\nOBJECT.\nMETHOD-ID. M1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC X.\n\
                  PROCEDURE DIVISION USING L1\n    INVOKED AS ==ADDIT <SELF> <L1>==.\n    EXIT METHOD.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS C1.\n";
    let rule = "the INVOKED phrase is in the header of a method interface definition, and \"a method interface definition must be nested \
                within an external class\" (HRLHLHOOXT08)";
    for (source, unit) in [(program, "the program T"), (method, "the method M1 of the class C1, which is not external")] {
        let errors = translated_together(&[source.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let error = format!("INVOKED in the PROCEDURE DIVISION header of {unit}: {rule}");
        assert!(errors.contains(&error), "{unit}: {errors:?}");
    }
}

/// The omitted-argument condition (HRLHLHPDF60L), which the interpreter executes, is not translated to Java yet: it is
/// refused with its page.
#[test]
fn omitted_argument_condition_is_not_translated_hrlhlhpdf60l() {
    let sources = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL 'S' USING OMITTED\n    STOP RUN.\nEND PROGRAM M.\n\
                   IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION USING X.\n\
                   IF X IS OMITTED DISPLAY 'O' END-IF\n    GOBACK.\nEND PROGRAM S.\n";
    let errors = translated_together(&[sources.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported in Java: the omitted-argument condition (HRLHLHPDF60L)")), "{errors:?}");
}

/// A formal parameter passed on whole where it can be omitted, which the interpreter passes on as omitted (HRLHLHPDF60L,
/// general rule 1c), is not translated to Java yet: in the first program, whose parameters can be left out, BY REFERENCE
/// and BY CONTENT, and a parameter whose ADDRESS OF is used, which a CALL need not give. A parameter which every CALL
/// gives, as the program uses it, is translated.
#[test]
fn omitted_parameter_passed_on_is_not_translated_hrlhlhpdf60l() {
    let program = |name: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION USING X.\n{statements}\n\
             GOBACK.\nEND PROGRAM {name}.\n"
        )
    };
    let called = program("S", "DISPLAY 'S'");
    let text = "not supported in Java: passing on X, a formal parameter which can be omitted here, as the program which is called then finds \
                it omitted (HRLHLHPDF60L, general rule 1c), which Java does not do yet";
    for (dialect, statements) in [
        (Dialect::MicroFocus, "CALL 'S' USING X"),
        (Dialect::MicroFocus, "CALL 'S' USING BY CONTENT X"),
        (Dialect::GnuCobol, "CALL 'S' USING X"),
    ] {
        let errors = translated_together(&[format!("{}{called}", program("M", statements))], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(text)), "{dialect:?} {statements}: {errors:?}");
    }
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL 'P'\n    STOP RUN.\nEND PROGRAM M.\n";
    let based = program("P", "IF ADDRESS OF X = NULL DISPLAY 'N' END-IF\n    CALL 'S' USING X");
    let errors = translated_together(&[format!("{main}{based}{called}")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(text)), "{errors:?}");
    let given = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\nPROCEDURE DIVISION.\n\
                 CALL 'P' USING A\n    STOP RUN.\nEND PROGRAM M.\n";
    let used = program("P", "DISPLAY X\n    CALL 'S' USING X\n    CALL 'S' USING BY CONTENT X");
    assert!(translated_together(&[format!("{given}{used}{called}")], Dialect::MicroFocus).is_ok());
}

/// The file-name mapping of COBOL 3.2 (ch 11, p. 51 of the System Reference Vol 1, B2433-90044: BB243390044.15145/51),
/// which the interpreter has (`crates/cobaltite-interp/tests/micro_focus_3_2_files.rs`), is not in CobolFile yet: a file of
/// MF:COBOL-3.2, or of level 10 alone, which may be 3.2, is refused before anything runs. So is an indexed file, whose OPEN
/// checks its keys only with the run-time tunable isam_open_key_check TRUE (ch 26, p. 19 of the System Reference Vol 2,
/// B2433-90046: BB243390046.15153/19), which JVM COBOL does not read (HRRTRHRTCF01): Java does not reach that OPEN.
#[test]
fn filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51() {
    let select = "SELECT F ASSIGN TO 'F32' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.";
    let indexed = "SELECT F ASSIGN TO 'K32' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K FILE STATUS S.";
    let groups = [
        [with_files("MAP32", select, "FD F.\n01 R PIC X(3).", "01 S PIC XX.", "OPEN INPUT F DISPLAY S STOP RUN.")],
        [with_files("KEY32", indexed, "FD F.\n01 R.\n   03 K PIC XX.", "01 S PIC XX.", "OPEN INPUT F DISPLAY S STOP RUN.")],
    ];
    for ((syntax, which), group) in [("MF:COBOL-3.2", ""), ("MF:LEVEL-10", ", which level 10 may have,")].into_iter().flat_map(|s| groups.iter().map(move |g| (s, g))) {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(cobaltite_semantics::Platform::Unix);
        rules.syntax = Some(syntax.to_string());
        let errors = common::with_rules(rules, || translated_together(group, Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        let error = format!(
            "not supported in Java: the file F, as the file-name mapping of COBOL 3.2 (ch 11, p. 51 of the System Reference Vol 1, \
             B2433-90044){which} is not translated to Java yet"
        );
        assert!(errors.iter().any(|e| e.contains(&error)), "{syntax}: {errors:?}");
    }
}

/// ASSIGN TO EXTERNAL with hyphens in Object COBOL 4.1, the same in Java as in the interpreter: mapped by what follows
/// the final hyphen ("only the last element of the filename following the final hyphen is significant", 2.3.2 of
/// fhname), by `dd_` and the name alone; one which nothing maps is refused, with the text of the interpreter.
#[test]
fn external_names_of_object_cobol_4_1() {
    let dir = std::env::temp_dir().join(format!("cobaltite-java-mf-{}-oc41", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("in.txt"), "abc\n").unwrap();
    std::env::set_var("dd_MFJOC1", dir.join("in.txt"));
    std::env::set_var("MFJOC2", dir.join("in.txt"));
    let names = [("F", "EXTERNAL UT-S-MFJOC1"), ("G", "EXTERNAL UT-MFJOC2")];
    let select = names.iter().map(|(f, to)| format!("SELECT {f} ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.")).collect::<Vec<_>>();
    let files = names.iter().map(|(f, _)| format!("FD {f}.\n01 R{f} PIC X(3).")).collect::<Vec<_>>();
    let procedure = names
        .iter()
        .map(|(f, _)| format!("OPEN INPUT {f} DISPLAY S IF S = '00' READ {f} DISPLAY R{f} CLOSE {f} END-IF."))
        .collect::<Vec<_>>()
        .join(" ")
        + " STOP RUN.";
    let group = vec![with_files("OC41EXT", &select.join("\n"), &files.join("\n"), "01 S PIC XX.", &procedure)];
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    rules.syntax = Some("MF:OC-4.1".to_string());
    common::with_rules(rules.clone(), || check_groups_by("mf-oc41-external", &[group], &[], Dialect::MicroFocus));
    // One with a hyphen which nothing maps is refused, with the same text as by the interpreter.
    let none = with_files("OC41NONE", "SELECT F ASSIGN TO EXTERNAL UT-S-NONE41 ORGANIZATION LINE SEQUENTIAL FILE STATUS S.", "FD F.\n01 R PIC X(3).", "01 S PIC XX.", "OPEN INPUT F DISPLAY S STOP RUN.");
    let (ours, theirs) = common::with_rules(rules, || {
        (common::interpreted_failure(&[none.clone()], Dialect::MicroFocus), common::java_failures("mf-oc41-external-none", &[vec![none.clone()]], Dialect::MicroFocus))
    });
    let refusal = |text: &str| {
        let (start, end) = ("not supported: the file UT-S-NONE41, ", "which does not tell which file is opened then");
        let at = text.find(start)?;
        text[at..].find(end).map(|e| text[at..at + e + end.len()].to_string())
    };
    assert!(refusal(&ours).is_some_and(|r| r.contains("no variable of NONE41 maps it")), "{ours}");
    assert_eq!(refusal(&ours), refusal(&theirs), "{theirs}");
    // Object COBOL 4.1 `$` (2.3.5), lists (2.3.1), EXTERNAL `$Z` (2.3.2) and status 35, MFN-006 to MFN-013.
    let oc41 = || {
        let mut r = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        r.platform = Some(cobaltite_semantics::Platform::Unix);
        r.syntax = Some("MF:OC-4.1".to_string());
        r
    };
    let selects = [
        "SELECT A ASSIGN TO '$F1' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT B ASSIGN TO '$F2' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT C ASSIGN TO '$NONE' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT D ASSIGN TO 'DIR/f.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT E ASSIGN TO 'DIR/g.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT X ASSIGN TO 'X/$y' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT W ASSIGN TO 'X$y' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT V ASSIGN TO 'Y$z' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
    ];
    let files_of = "FD A.\n01 RA PIC X(3).\nFD B.\n01 RB PIC X(3).\nFD C.\n01 RC PIC X(3).\nFD D.\n01 RD PIC X(3).\nFD E.\n01 RE PIC X(3).\nFD X.\n01 RX PIC X(3).\nFD W.\n01 RW PIC X(3).\nFD V.\n01 RV PIC X(3).";
    let procedure = "DISPLAY 'dd_F1' UPON ENVIRONMENT-NAME DISPLAY '@/f1.txt' UPON ENVIRONMENT-VALUE \
                     DISPLAY '$F2' UPON ENVIRONMENT-NAME DISPLAY '@/f2.txt' UPON ENVIRONMENT-VALUE \
                     DISPLAY 'dd_DIR' UPON ENVIRONMENT-NAME DISPLAY '@/a;@/b;' UPON ENVIRONMENT-VALUE \
                     DISPLAY 'dd_X' UPON ENVIRONMENT-NAME DISPLAY '@' UPON ENVIRONMENT-VALUE \
                     DISPLAY 'dd_X$y' UPON ENVIRONMENT-NAME DISPLAY '@/xy.txt' UPON ENVIRONMENT-VALUE \
                     DISPLAY 'dd_Y' UPON ENVIRONMENT-NAME DISPLAY '@' UPON ENVIRONMENT-VALUE \
                     OPEN INPUT A DISPLAY S IF S = '00' READ A DISPLAY RA CLOSE A END-IF \
                     OPEN INPUT W DISPLAY S IF S = '00' READ W DISPLAY RW CLOSE W END-IF \
                     OPEN INPUT V DISPLAY S \
                     OPEN INPUT B DISPLAY S IF S = '00' READ B DISPLAY RB CLOSE B END-IF \
                     OPEN INPUT X DISPLAY S IF S = '00' READ X DISPLAY RX CLOSE X END-IF \
                     OPEN INPUT C DISPLAY S \
                     OPEN I-O C DISPLAY S \
                     OPEN OUTPUT C DISPLAY S \
                     DELETE FILE C DISPLAY S \
                     OPEN INPUT D DISPLAY S IF S = '00' READ D DISPLAY RD CLOSE D END-IF \
                     OPEN OUTPUT D DISPLAY S IF S = '00' WRITE RD FROM 'out' CLOSE D END-IF \
                     OPEN EXTEND D DISPLAY S IF S = '00' CLOSE D END-IF \
                     OPEN I-O E DISPLAY S IF S = '00' WRITE RE FROM 'new' CLOSE E END-IF \
                     OPEN OUTPUT E DISPLAY S IF S = '00' WRITE RE FROM 'out' CLOSE E END-IF \
                     STOP RUN.";
    let group = vec![with_files("OC41MAP", &selects.join("\n"), files_of, "01 S PIC XX.", procedure)];
    let there: &[(&str, &[u8])] = &[("f1.txt", b"abc\n"), ("f2.txt", b"abc\n"), ("b/f.txt", b"abc\n"), ("$y", b"abc\n"), ("xy.txt", b"abc\n")];
    common::with_rules(oc41(), || check_groups_by("mf-oc41-map", &[group], there, Dialect::MicroFocus));
    // Indexed file with $ and no variable: OPEN INPUT and OUTPUT give 35, and no file is made.
    let indexed = with_files(
        "OC41IDX",
        "SELECT K ASSIGN TO '$KIDX' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KR FILE STATUS S.",
        "FD K.\n01 RKR.\n   03 KR PIC XX.",
        "01 S PIC XX.",
        "OPEN INPUT K DISPLAY S OPEN OUTPUT K DISPLAY S STOP RUN.",
    );
    common::with_rules(oc41(), || check_groups_by("mf-oc41-indexed", &[vec![indexed]], &[], Dialect::MicroFocus));
    // Refusals: the same words in Java as in the interpreter, each at its OPEN.
    let laboured = |what_name: &str, to: &str, vars: &[(&str, &str)], expected: &str| {
        let set: String = vars
            .iter()
            .map(|(n, v)| format!("DISPLAY '{n}' UPON ENVIRONMENT-NAME DISPLAY '{v}' UPON ENVIRONMENT-VALUE "))
            .collect();
        let source = with_files(
            what_name.to_uppercase().replace('-', "").as_str(),
            &format!("SELECT F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S."),
            "FD F.\n01 R PIC X(3).",
            "01 S PIC XX.",
            &format!("{set}OPEN INPUT F DISPLAY S STOP RUN."),
        );
        let (ours, theirs) = common::with_rules(oc41(), || {
            (common::interpreted_failure(&[source.clone()], Dialect::MicroFocus), common::java_failures(what_name, &[vec![source.clone()]], Dialect::MicroFocus))
        });
        assert!(ours.contains(expected), "{what_name}: interpreter: {ours}");
        assert!(theirs.contains(expected), "{what_name}: Java: {theirs}");
    };
    laboured("mf-oc41-forced-list", "'$F'", &[("dd_F", "a;b")], "whose environment variable dd_F is a;b: forcing the mapping with $ \"is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names\" (2.3.5 of fhname, Object COBOL 4.1)");
    laboured("mf-oc41-forced-pipe", "'$F'", &[("dd_F", "<ls")], "forcing the mapping with $ \"is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names\"");
    laboured("mf-oc41-forced-amp", "'$F'", &[("dd_F", "&/a&/b")], "split index and data-names\" (2.3.5 of fhname, Object COBOL 4.1)");
    laboured("mf-oc41-only-file1", "'$F'", &[("F", "x")], "with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then \"$F\" and does not search for F, while later pages look for F (HHFLCHNAME06, mgfile)");
    laboured("mf-oc41-dollar-alone", "'$'", &[], "with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as \"$file1\", which 2.3 takes as one element, and no page tells what $ before a separator or alone does");
    laboured("mf-oc41-dollar-path", "'$d/f'", &[], "no page tells what $ before a separator or alone does");
    laboured("mf-oc41-empty-before-last", "'DIR/f'", &[("dd_DIR", ";/b")], "whose environment variable for DIR has several paths, ;/b, with an empty one before the last: Object COBOL 4.1 gives the current folder there (2.3.1 of fhname), which is not done here");
    laboured("mf-oc41-cobdata-bare", "'F'", &[("dd_F", "a;b"), ("COBDATA", "/c")], "the pages do not tell whether COBDATA applies to the paths of a list (2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01)");
    // A list which ends with an empty entry where the file is only at the name without the element (MFN-035).
    let unlisted = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-oc41-unlisted-{}", std::process::id()));
    std::fs::create_dir_all(&unlisted).unwrap();
    std::fs::write(unlisted.join("f.txt"), "abc\n").unwrap();
    let source = with_files(
        "OC41UNL",
        "SELECT F ASSIGN TO 'DIR/f.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "FD F.\n01 R PIC X(3).",
        "01 S PIC XX.",
        "DISPLAY 'dd_DIR' UPON ENVIRONMENT-NAME DISPLAY '@/a;@/c;' UPON ENVIRONMENT-VALUE OPEN INPUT F DISPLAY S STOP RUN.",
    );
    let (_, failures) = common::with_rules(oc41(), || common::java_run_with("mf-oc41-unlisted", &[vec![source]], Dialect::MicroFocus, &[]));
    assert!(failures.contains("the list ends with an empty entry") && failures.contains("(2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009)"), "{failures}");
    let _ = std::fs::remove_dir_all(&unlisted);
    // A routine which names a file whose mapping gives status 35 (MFN-007): the refusal of both.
    let routine = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OC41ROUT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NM PIC X(20) VALUE '$ROUT'.\n\
                   01 M PIC X COMP-X VALUE 1.\n01 Z PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\nPROCEDURE DIVISION.\n\
                   CALL 'CBL_OPEN_FILE' USING NM M Z Z H\n    DISPLAY RETURN-CODE\n    STOP RUN.";
    let (ours, theirs) = common::with_rules(oc41(), || {
        (common::interpreted_failure(&[routine.to_string()], Dialect::MicroFocus), common::java_failures("mf-oc41-routine", &[vec![routine.to_string()]], Dialect::MicroFocus))
    });
    let part = "of a name which the mapping of file names gives no place, which is no file";
    assert!(ours.contains(part) && ours.contains("HRCLRHCALL3G"), "{ours}");
    assert!(theirs.contains(part) && theirs.contains("HRCLRHCALL3G"), "{theirs}");
    // Levels 1 to 9 keep their rules (MFN-050 to MFN-053), compared with the interpreter.
    let older = || {
        let mut r = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        r.platform = Some(cobaltite_semantics::Platform::Unix);
        r.syntax = Some("MF:LEVEL-9".to_string());
        r
    };
    let older_refusal = |what_name: &str, to: &str, vars: &[(&str, &str)], expected: &str| {
        let set: String = vars
            .iter()
            .map(|(n, v)| format!("DISPLAY '{n}' UPON ENVIRONMENT-NAME DISPLAY '{v}' UPON ENVIRONMENT-VALUE "))
            .collect();
        let source = with_files(
            "OC41OLD",
            &format!("SELECT F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S."),
            "FD F.\n01 R PIC X(3).",
            "01 S PIC XX.",
            &format!("{set}OPEN INPUT F DISPLAY S STOP RUN."),
        );
        let (ours, theirs) = common::with_rules(older(), || {
            (common::interpreted_failure(&[source.clone()], Dialect::MicroFocus), common::java_failures(what_name, &[vec![source.clone()]], Dialect::MicroFocus))
        });
        assert!(ours.contains(expected), "{what_name}: interpreter: {ours}");
        assert!(theirs.contains(expected), "{what_name}: Java: {theirs}");
    };
    older_refusal("mf-oc41-older-dollar", "'$G'", &[("dd_G", "x")], "with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)");
    older_refusal("mf-oc41-older-dollar-path", "'x/$y'", &[("dd_x", "/a")], "with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)");
    older_refusal("mf-oc41-older-list", "'DIR/f'", &[("dd_DIR", "/a;/b;")], "whose environment variable for DIR has several paths, /a;/b; (BKFHFHNAMES009)");
    older_refusal("mf-oc41-older-pipe", "'DIR/f'", &[("dd_DIR", "<ls")], "sets up a pipe");
    let older_select = [
        "SELECT F ASSIGN TO EXTERNAL UT-Z ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "SELECT G ASSIGN TO EXTERNAL UT-W ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
    ];
    let older_files = "FD F.\n01 RF PIC X(3).\nFD G.\n01 RG PIC X(3).";
    let older_procedure = "DISPLAY 'Z' UPON ENVIRONMENT-NAME DISPLAY '@/z.txt' UPON ENVIRONMENT-VALUE \
                           DISPLAY '$Z' UPON ENVIRONMENT-NAME DISPLAY '@/other.txt' UPON ENVIRONMENT-VALUE \
                           DISPLAY '$W' UPON ENVIRONMENT-NAME DISPLAY '@/w.txt' UPON ENVIRONMENT-VALUE \
                           OPEN INPUT F DISPLAY S IF S = '00' READ F DISPLAY RF CLOSE F END-IF \
                           OPEN INPUT G DISPLAY S IF S = '00' READ G DISPLAY RG CLOSE G END-IF STOP RUN.";
    let older_group = vec![with_files("OC41OLDEXT", &older_select.join("\n"), older_files, "01 S PIC XX.", older_procedure)];
    let older_there: &[(&str, &[u8])] = &[("z.txt", b"abc\n"), ("other.txt", b"xyz\n")];
    common::with_rules(older(), || check_groups_by("mf-oc41-older-ext", &[older_group], older_there, Dialect::MicroFocus));
    let _ = std::fs::remove_dir_all(&dir);
}

/// An ELSE or WHEN OTHER without statements is CONTINUE (COBCH1113, HRERRHSERRN6 of Enterprise Developer 2.3 and
/// 11.0), and THEN may be used instead of THAN (HRLHLHPDF60A), in Java as in the interpreter.
#[test]
fn empty_else_and_when_other_and_then_for_than_hrerrhserrn6_hrlhlhpdf60a() {
    let procedure = "IF A = 1 DISPLAY 'ONE' ELSE END-IF DISPLAY 'AFTER'. IF A = 2 DISPLAY 'TWO' ELSE.\n\
                     EVALUATE A WHEN 1 DISPLAY 'ONE' WHEN OTHER END-EVALUATE. EVALUATE A WHEN 2 DISPLAY 'TWO' WHEN OTHER.\n\
                     IF A GREATER THEN 1 DISPLAY 'G' END-IF IF A LESS THEN 2 DISPLAY 'X' END-IF. STOP RUN.";
    check("mf-empty-else", "01 A PIC 9 VALUE 2.", procedure);
}

/// DATE-COMPILED in a constant, the date the compilation started as YYYYMMDD (HRLHLHPDF40R of Visual COBOL 5.0 to
/// 11.0): the analysis which comes before the translation, in Java as in the interpreter. SOURCE_DATE_EPOCH fixes the date
/// (2024-12-25 in UTC), so that the two cannot see two days.
#[test]
fn date_compiled_in_a_constant_hrlhlhpdf40r() {
    std::env::set_var("SOURCE_DATE_EPOCH", "1735084800");
    check("mf-date-compiled", "78 D VALUE DATE-COMPILED.\n78 Y VALUE DATE-COMPILED / 10000.\n01 N PIC 9(8).", "MOVE D TO N DISPLAY N ' ' Y. STOP RUN.");
}

/// BINARY (n) with fewer bytes than its picture needs, the point UDT046 (HRLHLHPDF40Q): Java refuses the source before
/// anything is translated, with the refusal `run` gives (`crates/cobaltite-interp/tests/micro_focus.rs`), by default and
/// at `unguaranteed`, as no value is recorded.
#[test]
fn binary_with_fewer_bytes_than_its_picture_is_refused_as_by_run_udt046_hrlhlhpdf40q() {
    let program = source("MFPROG", "01 N PIC 9(3) BINARY(1).", "MOVE 1 TO N DISPLAY N. STOP RUN.");
    let point = "(UDT046 unspecified.data.binary-bytes-fewer-than-picture-mf, unknown:";
    for level in [None, Some("unguaranteed")] {
        let errors = at_level(level, || translated_together(&[program.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(
            errors.iter().any(|e| e.starts_with("not supported: N has USAGE BINARY(1), with fewer bytes than its picture needs") && e.contains(point) && e.ends_with("no level accepts it)")),
            "{level:?}: {errors:?}"
        );
    }
}

/// The translation with the policy `level` for every point (docs/unspecified-behaviour.md), or with the default.
fn at_level<T>(level: Option<&str>, f: impl FnOnce() -> T) -> T {
    let Some(level) = level else { return f() };
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take(level).unwrap();
    let out = common::with_rules(rules, f);
    cobaltite_rules::unspecified::take_reached();
    out
}

/// The points UDT047 and UDT048 (HRLHLHPDF40R): Java refuses a level 78 constant with NEXT or START OF an item outside
/// the LINKAGE SECTION and EXTERNAL records, and one with LENGTH OF an item with OCCURS, before anything is translated,
/// with the refusals `run` gives (`crates/cobaltite-interp/tests/micro_focus.rs`): where the procedure division uses it
/// and where a PICTURE uses it, by default and at `unguaranteed`.
#[test]
fn constants_with_offsets_outside_linkage_and_lengths_of_tables_are_refused_as_by_run_udt047_udt048_hrlhlhpdf40r() {
    let data = "01 W PIC X(5).\n78 W1 VALUE START OF W.\n01 T.\n 05 E PIC X OCCURS 3.\n78 L1 VALUE LENGTH OF E.";
    let offset = "(UDT047 unspecified.data.constant-offset-outside-linkage-mf, unknown:";
    let table = "(UDT048 unspecified.data.constant-length-of-table-mf, unknown:";
    for level in [None, Some("unguaranteed")] {
        for (more, procedure, name, point) in [
            ("", "DISPLAY W1.", "W1", offset),
            ("", "DISPLAY L1.", "L1", table),
            ("\n01 H PIC X(W1).", "DISPLAY H.", "W1", offset),
            ("\n01 H PIC X(L1).", "DISPLAY H.", "L1", table),
        ] {
            let program = source("MFPROG", &format!("{data}{more}"), &format!("{procedure} STOP RUN."));
            let errors = at_level(level, || translated_together(&[program], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
            assert!(
                errors.iter().any(|e| e.starts_with(&format!("not supported: {name}, a level 78 constant with")) && e.contains(point) && e.ends_with("no level accepts it)")),
                "{level:?} {more} {procedure}: {errors:?}"
            );
        }
    }
}

/// LEVEL78-PREC (chq1747658133654 of Visual COBOL 11.0): the operators of a level 78 in the order of arithmetic expressions, in
/// Java as in the interpreter, in statements, a PICTURE and OCCURS; and the refusal of the point UDT059 at each level.
#[test]
fn level_78_in_normal_order_chq1747658133654() {
    let data = "78 K1 VALUE 1 + 2 * 3.\n78 K2 VALUE 2 + 3 ** 2.\n78 K3 VALUE 1 B-OR 6 B-AND 3 + 1.\n01 T PIC X(K1).\n01 U.\n 05 E PIC X OCCURS K1.";
    let procedure = "MOVE ALL 'x' TO T U DISPLAY K1 ' ' K2 ' ' K3 ' ' T ' ' U. STOP RUN.";
    for (what, set, expected) in [("mf-78-order", "$SET LEVEL78-PREC\n", "7 11 5 xxxxxxx xxxxxxx\n"), ("mf-78-left", "", "9 25 4 xxxxxxxxx xxxxxxxxx\n")] {
        let group = vec![format!("{set}{}", source("MFPROG", data, procedure))];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected);
        check_groups_by(what, &[group], &[], Dialect::MicroFocus);
    }
    for level in [None, Some("unguaranteed"), Some("measured")] {
        for (more, procedure) in [("", "DISPLAY K."), ("\n01 H PIC X(K).", "DISPLAY H.")] {
            let program = format!("$SET LEVEL78-PREC\n{}", source("MFPROG", &format!("78 K VALUE 6 AND 3 + 1.{more}"), &format!("{procedure} STOP RUN.")));
            let errors = at_level(level, || translated_together(&[program], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
            let place = "not supported: K, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC";
            let point = "(UDT059 unspecified.data.constant-logical-order-mf, unknown:";
            assert!(errors.iter().any(|e| e.starts_with(place) && e.contains(point) && e.ends_with("no level accepts it)")), "{level:?} {procedure}: {errors:?}");
        }
    }
}

/// LENGTH OF and SIZE OF an item in a constant which a PICTURE after it uses, as `PIC X(L)` (HRLHLHPDF40R), in Java as
/// in the interpreter.
#[test]
fn length_of_an_item_in_a_picture_hrlhlhpdf40r() {
    let data = "01 G.\n 05 A PIC X(3).\n 05 B PIC 9(4) COMP.\n01 G9 PIC X.\n78 L VALUE LENGTH OF G.\n78 L2 VALUE SIZE OF A * 2.\n\
                01 H PIC X(L).\n01 K PIC X(L2).\n01 R.\n 05 C PIC X(2).\n 78 LC VALUE LENGTH OF C + 1.\n 05 D PIC X(LC).";
    check("mf-length-in-picture", data, "MOVE ALL 'x' TO H K D DISPLAY H '|' K '|' D '|' L ' ' LC. STOP RUN.");
}

/// ALPHASTART"n" (HRCDRHCDIR15, "integer: the number to be used"): the numbers in an ALPHABET clause count from n, so
/// that 67 is C with "0", B with "1" and A with "2", in Java as in the interpreter (T0507); those of a CLASS clause
/// count from 1 whatever it is (HRLHLHPDF205). (No @ here: the test harness puts a folder in its place.)
#[test]
fn alphabet_numbers_from_alphastart_hrcdrhcdir15() {
    let environment = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE A1.\n\
                       SPECIAL-NAMES. ALPHABET A1 IS 67 CLASS C1 IS 66 THRU 67.\nDATA DIVISION.";
    let data = "01 XA PIC X VALUE 'A'.\n01 XB PIC X VALUE 'B'.\n01 XC PIC X VALUE 'C'.";
    let procedure = "IF XA < XB AND XA < XC DISPLAY 'A'. IF XB < XA AND XB < XC DISPLAY 'B'. IF XC < XA AND XC < XB DISPLAY 'C'.
        IF XA IS C1 DISPLAY 'A C1'. IF XB IS C1 DISPLAY 'B C1'. IF XC IS C1 DISPLAY 'C C1'. STOP RUN.";
    for (start, first) in [("0", "C"), ("1", "B"), ("2", "A")] {
        let group = vec![format!("$SET ALPHASTART\"{start}\"\n{}", source("ASTART", data, procedure).replacen("DATA DIVISION.", environment, 1))];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), format!("{first}\nA C1\nB C1\n"), "ALPHASTART\"{start}\"");
        check_groups_by(&format!("mf-alphastart-{start}"), &[group], &[], Dialect::MicroFocus);
    }
}

/// DIALECT"RM" is refused in Java as in the interpreter, before anything is translated: before Enterprise Developer and
/// Visual COBOL 2.3 Update 1 (GUID-FFB75D4D; HRCDRHCDIR2P of 2.1 to 2.3), in 2.3 Update 1 by COMP"UNPACKED" of its list
/// (HRCDRHCDIR1Z), and later by what it changes besides (sjz1742952238557). See
/// `dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557` of cobaltite-interp.
#[test]
fn dialect_rm_refused_guid_ffb75d4d_sjz1742952238557() {
    let program = format!("$SET DIALECT\"RM\"\n{}", source("RMDIAL", "01 N PIC 9 VALUE 7.", "DISPLAY N. STOP RUN."));
    let before = "not supported: the option DIALECT\"RM\", which came with Enterprise Developer and Visual COBOL 2.3 Update 1 (GUID-FFB75D4D)";
    let unpacked = "not supported: the option DIALECT\"RM\", as it sets COMP\"UNPACKED\": not supported: the option COMP\"UNPACKED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 2";
    let beyond = "not supported: running a program with DIALECT\"RM\", as what it changes besides setting the directives of its list is not all done here";
    for (syntax, why) in [("MF:VC-2.3", before), ("MF:SX-4.0-SP2", before), ("MF:VC-2.3-U1", unpacked), ("MF:VC-3.0", beyond), ("MF", beyond)] {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.syntax = Some(syntax.to_string());
        let errors = common::with_rules(rules, || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{syntax}: {errors:?}");
    }
}

/// FILETYPE"21" in Java as in the interpreter: files which are not indexed keep their format (GUID-8F9ACEE9, GUID-D5474B13), and
/// FILE STATUS has the statuses of RM/COBOL (BKCGCGRMSCS003). An indexed file (HRCDRHCDIR37, nip1742952235334) is
/// opened in the programs of `indexed_cases.txt` of cobaltite-cli.
#[test]
fn filetype_21_guid_8f9acee9_nip1742952235334_bkcgcgrmscs003() {
    let program = |set: &str, name: &str, select: &str, statements: &str| {
        let files = "FD S.\n01 RS PIC X(4).\nFD L.\n01 RL PIC X(4).\nFD N.\n01 RN PIC X(4).\nFD F.\n01 R.\n    03 K PIC XX.\n    03 X PIC X.";
        let select = format!(
            "SELECT S ASSIGN TO '@/ft21-{name}-s'{select}.\nSELECT L ASSIGN TO '@/ft21-{name}-l' ORGANIZATION LINE SEQUENTIAL.\n\
             SELECT N ASSIGN TO '@/ft21-{name}-n' ORGANIZATION RELATIVE.\nSELECT F ASSIGN TO '@/ft21-{name}-f' ORGANIZATION INDEXED RECORD KEY K."
        );
        format!("{set}\n{}", with_files(name, &select, files, "01 ST PIC XX.", &format!("{statements} STOP RUN.")))
    };
    let three = "OPEN OUTPUT S L N MOVE 'SEQ' TO RS WRITE RS MOVE 'LIN' TO RL WRITE RL MOVE 'REL' TO RN WRITE RN CLOSE S L N
        OPEN INPUT S L N READ S READ L READ N DISPLAY RS RL RN CLOSE S L N.";
    let group = vec![program("$SET FILETYPE\"21\"", "FT21A", "", three)];
    check_groups_by("mf-filetype-21", &[group], &[], Dialect::MicroFocus);
    // The statuses of RM/COBOL: 35 for a file which is not there, as without the directive, and 93 for one which is open already.
    let twice = "OPEN INPUT S DISPLAY ST OPEN OUTPUT S DISPLAY ST OPEN INPUT T DISPLAY ST CLOSE S.";
    for (name, set) in [("FT21B", "$SET FILETYPE\"21\""), ("FT21C", "")] {
        let source = program(set, name, " FILE STATUS ST", twice);
        let source = source.replace("SELECT L ", &format!("SELECT T ASSIGN TO '@/ft21-{name}-s' FILE STATUS ST.\nSELECT L ")).replace("FD L.", "FD T.\n01 RT PIC X(4).\nFD L.");
        check_groups_by(&format!("mf-filetype-21-{name}"), &[vec![source]], &[], Dialect::MicroFocus);
    }
}

/// HHMXCHMIXL19 (rmz1742952253454 of 12.0): the call convention 1024 is refused in Java before anything is translated, by DEFAULTCALLS
/// (HRCDRHCDIR2M, which Micro Focus has for native COBOL only) and by a mnemonic name of CALL-CONVENTION in a CALL or a
/// header (HRLHLHPDF205), whether or not there is RETURNING, at each level of the points UCA018 to UCA021. The other
/// forms of DEFAULTCALLS change nothing here, and the program is translated and does what the interpreter does.
#[test]
fn call_convention_1024_refused_hhmxchmixl19_hrcdrhcdir2m() {
    let refused = "not supported in Java: the call convention 1024, by which the first parameter is the item of RETURNING (HHMXCHMIXL19); Micro Focus has DEFAULTCALLS for native COBOL only (HRCDRHCDIR2M)";
    let names = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RMCALL\n    CALL-CONVENTION 0 IS STD.\nDATA DIVISION.";
    let data = "01 R PIC X(3) VALUE 'abc'.";
    let plain = source("CONVM", data, "DISPLAY R. STOP RUN.");
    let named = source("CONVN", data, "CALL RMCALL 'CONVX' RETURNING R. STOP RUN.").replacen("DATA DIVISION.", names, 1);
    let header = "IDENTIFICATION DIVISION.\nPROGRAM-ID. CONVH.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(3).\nPROCEDURE DIVISION RMCALL RETURNING L.\n    MOVE 5 TO L.\n    GOBACK.\n".replacen("DATA DIVISION.", names, 1);
    for level in [None, Some("measured"), Some("unguaranteed")] {
        for program in [format!("$SET DEFAULTCALLS\"1024\"\n{plain}"), named.clone(), header.clone()] {
            let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
            if let Some(level) = level {
                rules.unspecified.take(level).unwrap();
            }
            let errors = common::with_rules(rules, || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(refused)), "{level:?}: {errors:?}\n{program}");
        }
    }
    for (i, set) in ["DEFAULTCALLS\"0\"", "DEFAULTCALLS", "NODEFAULTCALLS"].iter().enumerate() {
        let group = vec![format!("$SET {set}\n{plain}")];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "abc\n", "{set}");
        check_groups_by(&format!("mf-defaultcalls-{i}"), &[group], &[], Dialect::MicroFocus);
    }
}

/// A program which writes a line to each file of `clauses` (the name of the file and what follows it in SELECT), with the
/// line `set` before it; COBDATA (HRENRHENVV01) puts the files into the folder of the test.
fn printer_program(set: &str, clauses: &[(&str, &str)]) -> String {
    let select: String = clauses.iter().map(|(f, to)| format!("SELECT {f} {to}.\n")).collect();
    let files: String = clauses.iter().enumerate().map(|(i, (f, _))| format!("FD {f}.\n01 R{i} PIC X(4).\n")).collect();
    let writes: String = clauses.iter().enumerate().map(|(i, (f, _))| format!("OPEN OUTPUT {f} MOVE 'AB' TO R{i} WRITE R{i} CLOSE {f} ")).collect();
    let procedure = format!("DISPLAY 'COBDATA' UPON ENVIRONMENT-NAME DISPLAY '@' UPON ENVIRONMENT-VALUE {writes}STOP RUN.");
    format!("{set}\n{}", with_files("MFPRT", &select, &files, "01 W PIC X(20) VALUE 'byitem.txt'.", &procedure))
}

/// Sets LISTING, which the program does not declare, before the file PRTWORD is opened.
fn sets_listing(program: &str) -> String {
    let set = program.replace("OPEN OUTPUT PRTWORD", "MOVE 'set.txt' TO LISTING OPEN OUTPUT PRTWORD");
    assert_ne!(set, program);
    set
}

/// A word in ASSIGN which the program does not declare is an item which the compiler makes (HRLHLHPDF209; BKFHFHNAMES005), in
/// Java as in the interpreter: set, set again, and the file-name of the SELECT itself, which is no item (HRCDRHCDIR1E).
#[test]
fn an_undeclared_word_of_assign_is_an_item_hrlhlhpdf209_bkfhfhnames005() {
    let program = printer_program("", &[("DATAF", "ASSIGN TO MADE-NAME ORGANIZATION LINE SEQUENTIAL"), ("OWNNAME", "ASSIGN TO OWNNAME ORGANIZATION LINE SEQUENTIAL")]);
    let set = "MOVE 'one.txt' TO MADE-NAME OPEN OUTPUT DATAF MOVE 'CD' TO R0 WRITE R0 CLOSE DATAF MOVE 'two.txt' TO MADE-NAME DISPLAY LENGTH OF MADE-NAME OPEN OUTPUT DATAF";
    let changed = program.replace("OPEN OUTPUT DATAF", set);
    assert_ne!(changed, program);
    common::with_rules(unix_rules(None), || check_groups_by("mf-assign-undeclared", &[vec![changed]], &[], Dialect::MicroFocus));
}

/// A word which only ASSIGN has, in Java as in the interpreter: the point UFI027 (HRCDRHCDIR1D, HRLHLHPDF209), refused before
/// anything is translated, and the file of the word with `unguaranteed`; in 2.3 Update 1, 2.3 Update 2 and 6.0 that file by their page.
#[test]
fn a_word_which_only_assign_has_ufi027_hrcdrhcdir1d_hrlhlhpdf209() {
    let program = printer_program("", &[("DATAF", "ASSIGN TO ONLY-HERE ORGANIZATION LINE SEQUENTIAL")]);
    let of = |syntax: &str, level: Option<&str>| {
        let mut rules = unix_rules(level);
        rules.syntax = Some(syntax.to_string());
        rules
    };
    for level in [None, Some("UFI027=measured")] {
        let errors = common::with_rules(of("MF:VC-12.0", level), || translated_together(&[program.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: a file assigned to ONLY-HERE, ") && e.contains("(UFI027 unspecified.files.assigned-word-only, unknown:")), "{errors:?}");
    }
    for (what, rules) in [("ufi027", of("MF:VC-12.0", Some("UFI027=unguaranteed"))), ("2-3-u1", of("MF:VC-2.3-U1", None)), ("2-3-u2", of("MF:VC-2.3-U2", None)), ("6-0", of("MF:VC-6.0", None))] {
        common::with_rules(rules, || check_groups_by(&format!("mf-assign-only-{what}"), &[vec![program.clone()]], &[], Dialect::MicroFocus));
    }
    cobaltite_rules::unspecified::take_reached();
}

/// The size of an item which the compiler makes, in the levels before 10, in Java as in the interpreter: the point UFI032
/// (B2433-90044, 2.2.2 of fhname), refused before anything is translated, and PIC X(65) with `unguaranteed`.
#[test]
fn the_size_of_the_item_of_assign_before_level_10_ufi032_b2433_90044_fhname() {
    let program = printer_program("", &[("DATAF", "ASSIGN TO MADE-NAME")]);
    let changed = program.replace("OPEN OUTPUT DATAF MOVE 'AB' TO R0 WRITE R0 CLOSE DATAF", "MOVE 'a' TO MADE-NAME DISPLAY LENGTH OF MADE-NAME");
    assert_ne!(changed, program);
    let of = |level: Option<&str>| {
        let mut rules = unix_rules(level);
        rules.syntax = Some("MF:LEVEL-9".to_string());
        rules
    };
    for level in [None, Some("UFI032=measured")] {
        let errors = common::with_rules(of(level), || translated_together(&[changed.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: a file assigned to MADE-NAME, ") && e.contains("(UFI032 unspecified.files.assigned-item-size, unknown:")), "{errors:?}");
    }
    common::with_rules(of(Some("UFI032=unguaranteed")), || check_groups_by("mf-assign-item-size", &[vec![changed]], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
}

/// The rules of Micro Focus on UNIX, with this level of `--unspecified` if there is one.
fn unix_rules(level: Option<&str>) -> cobaltite_semantics::Rules {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    if let Some(level) = level {
        rules.unspecified.take(level).unwrap();
    }
    rules
}

/// ASSIGN TO PRINTER in Java: the same files with the same bytes as the interpreter writes
/// (`crates/cobaltite-interp/tests/mf_assign_printer.rs`): named after the SELECT by ASSIGN-PRINTER() (HRCDRHCDIR1E), with
/// the extension of PRINT-EXT (HRCDRHCDIR58), or by the clause (HRLHLHPDF209, HHFLCHFILE0F).
#[test]
fn assign_printer_names_the_file_hrcdrhcdir1e_hrcdrhcdir58() {
    let clauses = [("PRTOUT", "ASSIGN TO PRINTER"), ("PRT-TWO", "ASSIGN TO PRINTER"), ("PRTLIT", "ASSIGN TO PRINTER 'prseq.dat'"), ("PRTITEM", "ASSIGN TO PRINTER W"), ("PRTWORD", "ASSIGN TO PRINTER LISTING")];
    for (what, set) in [("name", "$SET ASSIGN-PRINTER()"), ("extension", "$SET ASSIGN-PRINTER\"\" PRINT-EXT\"PRN\"")] {
        let group = vec![sets_listing(&printer_program(set, &clauses))];
        common::with_rules(unix_rules(None), || check_groups_by(&format!("mf-assign-printer-{what}"), &[group], &[], Dialect::MicroFocus));
    }
}

/// The name after DISK, KEYBOARD or DISPLAY is that of the file and the word is ignored, so the organization is that of the other
/// clauses; an item can be qualified (HRLHLHPDF209). In Java as in the interpreter.
#[test]
fn a_name_after_a_device_in_assign_hrlhlhpdf209() {
    let clauses = [
        ("DSKLIT", "ASSIGN TO DISK 'a.txt' 'b.txt'"),
        ("DSKITEM", "ASSIGN TO DISK W"),
        ("KEYLIT", "ASSIGN TO KEYBOARD 'k.txt'"),
        ("DSPITEM", "ASSIGN TO DISPLAY N OF G"),
        ("DSPLINE", "ASSIGN TO DISPLAY 'l.txt' ORGANIZATION LINE SEQUENTIAL"),
        ("DSKDYN", "ASSIGN TO DYNAMIC DISK N OF H"),
        ("DSKEXT", "ASSIGN TO EXTERNAL DISK SYS-ONE"),
        ("PLAIN", "ASSIGN TO M OF H"),
    ];
    let items = "01 W PIC X(20) VALUE 'byitem.txt'.\n01 G.\n05 N PIC X(20) VALUE 'n.txt'.\n05 M PIC X(20) VALUE 'x.txt'.\n01 H.\n05 N PIC X(20) VALUE 'h.txt'.\n05 M PIC X(20) VALUE 'm.txt'.";
    let program = printer_program("", &clauses).replace("01 W PIC X(20) VALUE 'byitem.txt'.", items);
    assert!(program.contains("01 H."), "{program}");
    common::with_rules(unix_rules(None), || check_groups_by("mf-assign-device", &[vec![program]], &[], Dialect::MicroFocus));
}

/// KEYBOARD and DISPLAY before the name of a file in Server Express 4.0 SP2, whose pages disagree (prdevc, lhpdf209): Java refuses them
/// at the point UFI029 by default before anything is translated, and with `unguaranteed` writes the lines of the interpreter.
#[test]
fn keyboard_and_display_with_a_name_ufi029_prdevc_lhpdf209() {
    let program = printer_program("", &[("KEYLIT", "ASSIGN TO KEYBOARD 'k.txt'"), ("DSPITEM", "ASSIGN TO DISPLAY W ORGANIZATION SEQUENTIAL")]);
    let rules = |level: Option<&str>| {
        let mut rules = unix_rules(level);
        rules.syntax = Some("MF:SX-4.0-SP2".to_string());
        rules
    };
    let errors = common::with_rules(rules(None), || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
    cobaltite_rules::unspecified::take_reached();
    let place = "not supported: ASSIGN TO KEYBOARD or DISPLAY with the name of a file for KEYLIT";
    assert!(errors.iter().any(|e| e.starts_with(place) && e.contains("(UFI029 unspecified.files.assign-console-with-name, unknown:")), "{errors:?}");
    common::with_rules(rules(Some("UFI029=unguaranteed")), || check_groups_by("mf-assign-console", &[vec![program]], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
}

/// Of several names in an ASSIGN clause the first counts, and one after PRINTER can be qualified (HRLHLHPDF209), in Java as in
/// the interpreter.
#[test]
fn the_first_name_of_assign_counts_hrlhlhpdf209() {
    let clauses = [
        ("PRTQUAL", "ASSIGN TO PRINTER N OF G 'b.prt'"),
        ("PRTTWO", "ASSIGN TO PRINTER 'two.prt' N OF G"),
        ("DATLIT", "ASSIGN TO 'a.txt' 'b.txt' W ORGANIZATION LINE SEQUENTIAL"),
        ("DATITEM", "ASSIGN TO W 'b.txt' ORGANIZATION LINE SEQUENTIAL"),
        ("DATEXT", "ASSIGN TO EXTERNAL SYS-ONE SYS-TWO ORGANIZATION LINE SEQUENTIAL"),
    ];
    let items = "01 W PIC X(20) VALUE 'byitem.txt'.\n01 G.\n05 N PIC X(20) VALUE 'n.txt'.\n01 H.\n05 N PIC X(20) VALUE 'h.txt'.";
    let program = printer_program("", &clauses).replace("01 W PIC X(20) VALUE 'byitem.txt'.", items);
    assert!(program.contains("01 H."), "{program}");
    common::with_rules(unix_rules(None), || check_groups_by("mf-assign-several", &[vec![program]], &[], Dialect::MicroFocus));
}

/// ASSIGN TO PRINTER without a name with NOASSIGN-PRINTER, the default, in Java as in the interpreter: on UNIX the file LPT1
/// (15.2.3 of prdevc, Server Express 2.0), which dd_LPT1 maps (BKCGCGRMCIS002F004); on Windows, the device LST: (HRCDRHCDIR1E),
/// and where the platform is not known, refused before anything is translated.
#[test]
fn assign_printer_default_is_lpt1_on_unix_bkcgcgrmcis002f004() {
    let program = printer_program("", &[("PRTOUT", "ASSIGN TO PRINTER")]);
    let mapped = program.replace("'COBDATA'", "'dd_LPT1'").replace("'@'", "'@/spool.txt'");
    common::with_rules(unix_rules(None), || check_groups_by("mf-assign-printer-lpt1", &[vec![mapped]], &[], Dialect::MicroFocus));
    // LPT1 itself is a device where the test runs on Windows.
    if cfg!(unix) {
        common::with_rules(unix_rules(None), || check_groups_by("mf-assign-printer-named-lpt1", &[vec![program.clone()]], &[], Dialect::MicroFocus));
    }
    for (platform, why) in [(Some(cobaltite_semantics::Platform::Windows), "sends to the device LST: on Windows (HRCDRHCDIR1E), a printer, which is not done here"), (None, "and the platform is not known: ")] {
        let mut rules = unix_rules(None);
        rules.platform = platform;
        let errors = common::with_rules(rules, || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: ASSIGN TO PRINTER without the name of a file") && e.contains(why)), "{platform:?}: {errors:?}");
    }
}

/// What the interpreter refuses of ASSIGN TO PRINTER Java refuses before anything is translated: at the points UFI016 (the case of the letters; accepted with
/// `unguaranteed`, then with the files of the interpreter), UFI017 (HRLHLHPDF209) and UFI018 (HRCDRHCDIR58), which no
/// level accepts.
#[test]
fn assign_printer_unspecified_ufi016_hrcdrhcdir1e() {
    let refused = |set: &str, name: &str, level: Option<&str>, why: &str| {
        let program = printer_program(set, &[(name, "ASSIGN TO PRINTER")]);
        let errors = common::with_rules(unix_rules(level), || translated_together(&[program], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        cobaltite_rules::unspecified::take_reached();
        assert!(errors.iter().any(|e| e.starts_with("not supported: ASSIGN TO PRINTER ") && e.contains(why)), "{set} {name} {level:?}: {errors:?}");
    };
    refused("$SET ASSIGN-PRINTER()", "PrtOut", None, "(UFI016 unspecified.files.assign-printer-letter-case, unknown:");
    for level in [None, Some("unguaranteed")] {
        refused("$SET ASSIGN-PRINTER() ASSIGN\"EXTERNAL\"", "PRT-OUT", level, "(UFI017 unspecified.files.assign-printer-external-hyphen, unknown:");
        refused("$SET ASSIGN-PRINTER() PRINT-EXT\".PRN\"", "PRTOUT", level, "(UFI018 unspecified.files.assign-printer-print-ext, unknown:");
    }
    let group = vec![printer_program("$SET ASSIGN-PRINTER()", &[("PrtOut", "ASSIGN TO PRINTER")])];
    common::with_rules(unix_rules(Some("UFI016=unguaranteed")), || check_groups_by("mf-assign-printer-case", &[group], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
}

/// ASSIGN-PRINTER"filename" (HRCDRHCDIR1E) and several names after PRINTER, of which the first counts (HRLHLHPDF209), in Java as
/// in the interpreter.
#[test]
fn assign_printer_with_a_name_and_several_names_hrcdrhcdir1e_hrlhlhpdf209() {
    let clauses = [("PRTOUT", "ASSIGN TO PRINTER"), ("PRTLIT", "ASSIGN TO PRINTER 'first.dat' 'second.dat'"), ("PRTITEM", "ASSIGN TO PRINTER W 'second.dat'"), ("PRTWORD", "ASSIGN TO PRINTER LISTING SPOOLED")];
    let group = vec![sets_listing(&printer_program("$SET ASSIGN-PRINTER\"Out.prt\"", &clauses))];
    common::with_rules(unix_rules(None), || check_groups_by("mf-assign-printer-given", &[group], &[], Dialect::MicroFocus));
    let second = printer_program("$SET ASSIGN-PRINTER\"Out.prt\"", &[("PRTOUT", "ASSIGN TO PRINTER-1")]);
    let errors = common::with_rules(unix_rules(None), || translated_together(std::slice::from_ref(&second), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("which ASSIGN-PRINTER\"Out.prt\" gives") && e.contains("(UFI023 ")), "{errors:?}");
    common::with_rules(unix_rules(Some("UFI023=unguaranteed")), || check_groups_by("mf-assign-printer-given-1", &[vec![second]], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
}

/// ASSIGN TO PRINTER-1 in Java as in the interpreter: without a name the file LPT2 on UNIX, which dd_LPT2 maps (15.2.3 of prdevc),
/// with one as PRINTER (HRLHLHPDF209); on Windows and where the platform is not known, and with ASSIGN-PRINTER(), the point
/// UFI023 (HRCDRHCDIR1E), refused before anything is translated; `unguaranteed` names the file after the SELECT.
#[test]
fn assign_to_printer_1_prdevc_hrlhlhpdf209_ufi023_hrcdrhcdir1e() {
    let second = |set: &str| printer_program(set, &[("PRTOUT", "ASSIGN TO PRINTER-1")]);
    let mapped = second("").replace("'COBDATA'", "'dd_LPT2'").replace("'@'", "'@/spool.txt'");
    let named = printer_program("", &[("PRTLIT", "ASSIGN TO PRINTER-1 'prseq.dat'"), ("PRTITEM", "ASSIGN TO PRINTER-1 W"), ("PRTWORD", "ASSIGN TO PRINTER-1 LISTING")]);
    let named = sets_listing(&named);
    for (what, program) in [("lpt2", mapped), ("named", named)] {
        common::with_rules(unix_rules(None), || check_groups_by(&format!("mf-assign-printer-1-{what}"), &[vec![program]], &[], Dialect::MicroFocus));
    }
    let refused = |program: String, rules: cobaltite_semantics::Rules, why: &str| {
        let errors = common::with_rules(rules, || translated_together(&[program], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: ASSIGN TO PRINTER-1 ") && e.contains(why)), "{errors:?}");
    };
    for (platform, why) in [(Some(cobaltite_semantics::Platform::Windows), "goes to the device LPT2 on Windows (15.2.3 of prdevc), a printer, which is not done here"), (None, "and the platform is not known: ")] {
        refused(second(""), cobaltite_semantics::Rules { platform, ..unix_rules(None) }, why);
    }
    for level in [None, Some("UFI023=measured")] {
        refused(second("$SET ASSIGN-PRINTER()"), unix_rules(level), "(UFI023 unspecified.files.assign-printer-second, unknown:");
    }
    let group = vec![second("$SET ASSIGN-PRINTER()")];
    common::with_rules(unix_rules(Some("UFI023=unguaranteed")), || check_groups_by("mf-assign-printer-1-select", &[group], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
}

/// A program with the file F, line sequential, with these `clauses`, whose record R has 5 bytes, and with its FILE STATUS S.
#[cfg(unix)]
fn pipe_program(name: &str, to: &str, clauses: &str, procedure: &str) -> String {
    let select = format!("SELECT F ASSIGN TO {to} {clauses} FILE STATUS S.");
    with_files(name, &select, "FD F.\n01 R PIC X(5).", "01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 N PIC 9(6) VALUE 0.", &format!("{procedure} STOP RUN."))
}

/// Files whose name starts a process on UNIX in Java as in the interpreter (crates/cobaltite-interp/tests/mf_pipes.rs): what the
/// command gets of an output pipe (BKFHFHNAMES013), what an input pipe gives (BKFHFHNAMES014), both (BKFHFHNAMES015), by a
/// literal, by dd_ (HHFLCHNAME07) and for the printer (BKCGCGRMCIS002F004), a command with the variables of the program, the
/// status 9/042 of a broken pipe and OPEN after it (HRERRHRERR18).
#[cfg(unix)]
#[test]
fn pipes_bkfhfhnames013_bkfhfhnames014_bkfhfhnames015_hrerrhrerr18() {
    const LINES: &str = "ORGANIZATION LINE SEQUENTIAL";
    let sets = |variable: &str, value: &str| format!("DISPLAY '{variable}' UPON ENVIRONMENT-NAME DISPLAY \"{value}\" UPON ENVIRONMENT-VALUE ");
    let writes = "OPEN OUTPUT F DISPLAY S MOVE 'AB' TO R WRITE R DISPLAY S MOVE 'CD' TO R WRITE R DISPLAY S CLOSE F DISPLAY S";
    let reads = "OPEN INPUT F DISPLAY S PERFORM UNTIL S1 = '1' READ F NOT AT END DISPLAY R '|' S END-READ END-PERFORM CLOSE F DISPLAY S";
    let both = "OPEN I-O F DISPLAY S MOVE 'AB' TO R WRITE R DISPLAY S MOVE SPACES TO R READ F DISPLAY R S MOVE 'CD' TO R WRITE R MOVE 'EF' TO R WRITE R READ F DISPLAY R S READ F DISPLAY R S CLOSE F DISPLAY S";
    let until = "PERFORM UNTIL S1 = '9' OR N > 100000 ADD 1 TO N WRITE R END-PERFORM IF S1 = '9' AND S2 = X'2A' DISPLAY 'broken' ELSE DISPLAY 'not broken' END-IF";
    let programs = [
        pipe_program("PIPEA", "\">cat > @/a.txt\"", LINES, writes),
        pipe_program("PIPEB", "\">cat > @/b.txt\"", "", writes),
        pipe_program("PIPEC", "\"OUT\"", LINES, &format!("{}{writes}", sets("dd_OUT", ">cat > @/c.txt"))),
        pipe_program("PIPED", "\">cat > @/d.txt\"", LINES, &writes.replace("OUTPUT", "EXTEND")),
        pipe_program("PIPEE", "PRINTER", "", &format!("{}{writes}", sets("dd_LPT1", ">cat > @/e.txt"))),
        pipe_program("PIPEF", "\">printf %s $PIPED > @/f.txt; cat > /dev/null\"", LINES, &format!("{}{writes}", sets("PIPED", "given"))),
        pipe_program("PIPEG", "\"<printf 'one\\ntwo\\n'\"", LINES, reads),
        pipe_program("PIPEH", "\"<printf 'one  two  '\"", "", reads),
        pipe_program("PIPEI", "\"<yes\"", LINES, "OPEN INPUT F READ F DISPLAY R S CLOSE F DISPLAY S"),
        pipe_program("PIPEJ", "\"| cat\"", LINES, both),
        pipe_program("PIPEK", "\"| cat\"", "", both),
        pipe_program("PIPEL", "\">exit 5\"", LINES, &format!("OPEN OUTPUT F DISPLAY S MOVE 'AB' TO R {until} OPEN OUTPUT F DISPLAY S {until} CLOSE F DISPLAY S")),
        // More than a pipe holds before the first READ, and a command which writes without an end.
        pipe_program("PIPEX", "\"| cat\"", LINES, "OPEN I-O F MOVE 'ABCDE' TO R PERFORM 100000 TIMES WRITE R END-PERFORM PERFORM 100000 TIMES MOVE SPACES TO R READ F IF S = '00' AND R = 'ABCDE' ADD 1 TO N END-IF END-PERFORM DISPLAY N CLOSE F DISPLAY S"),
        pipe_program("PIPEY", "\"| yes\"", LINES, "OPEN I-O F READ F DISPLAY R S CLOSE F DISPLAY S"),
        // Left open: closed at the end, where nobody asks for the exit code.
        pipe_program("PIPEM", "\">cat > @/m.txt; exit 3\"", LINES, "OPEN OUTPUT F MOVE 'AB' TO R WRITE R DISPLAY S"),
    ];
    let groups: Vec<Vec<String>> = programs.into_iter().map(|p| vec![p]).collect();
    common::with_rules(unix_rules(None), || check_groups_by("mf-pipes", &groups, &[], Dialect::MicroFocus));
}

/// SORT in Java reads an input pipe with USING and writes an output pipe with GIVING, as in the interpreter (BKFHFHNAMES013,
/// BKFHFHNAMES014).
#[cfg(unix)]
#[test]
fn pipes_of_sort_bkfhfhnames013_bkfhfhnames014() {
    let select = "SELECT A ASSIGN TO \"<printf 'b\\na\\n'\" LINE SEQUENTIAL. SELECT B ASSIGN TO \">cat > @/b.txt\" LINE SEQUENTIAL.\n SELECT W ASSIGN TO 'w'.";
    let records = "FD A.\n01 RA PIC X(5).\nFD B.\n01 RB PIC X(5).\nSD W.\n01 RW PIC X(5).";
    let program = with_files("PIPESORT", select, records, "01 S PIC XX.", "SORT W ASCENDING KEY RW USING A GIVING B DISPLAY 'done' STOP RUN.");
    common::with_rules(unix_rules(None), || check_groups_by("mf-pipes-sort", &[vec![program]], &[], Dialect::MicroFocus));
}

/// A READ of a two-way pipe in Java (BKFHFHNAMES015): it waits for a slow command, and warns once with the words of the
/// interpreter; `| sort` without the marker (3.4.1.3 of fhname, Server Express 1.0 and 2.0) writes nothing, and only the time of
/// COBALTITE_PIPE_WAIT ends the READ.
#[cfg(unix)]
#[test]
fn pipes_wait_for_their_command_fhname_bkfhfhnames015() {
    const LINES: &str = "ORGANIZATION LINE SEQUENTIAL";
    let reads = "OPEN I-O F WRITE R FROM 'slow' MOVE SPACES TO R READ F DISPLAY R S CLOSE F DISPLAY S";
    let (slow, sort) = (pipe_program("PIPEZ", "\"| read a; sleep 3; echo $a\"", LINES, reads), pipe_program("PIPEZZ", "\"| sort\"", LINES, reads));
    common::with_rules(unix_rules(None), || check_groups_by("mf-pipes-slow", &[vec![slow.clone()]], &[], Dialect::MicroFocus));
    let failures = |program: &String, variable: &str, value: &str| {
        common::with_env(variable, value.into(), || common::with_rules(unix_rules(None), || common::java_failures("mf-pipes-wait", &[vec![program.clone()]], Dialect::MicroFocus)))
    };
    let warned = failures(&slow, "COBALTITE_PIPE_WARNING", "1");
    let warning = "warning: the command read a; sleep 3; echo $a of the file F has written nothing for 1 seconds; it may wait for the end of its input, which the marker X\"1A\" gives (BKFHFHNAMES015; on UNIX with UFI021=unguaranteed)";
    assert_eq!(warned.matches(warning).count(), 1, "{warned}");
    let ended = failures(&sort, "COBALTITE_PIPE_WAIT", "2");
    assert!(ended.contains("reading F: the command sort of the file F has written nothing for 2 seconds, the longest time which COBALTITE_PIPE_WAIT allows"), "{ended}");
    for (variable, value) in [("COBALTITE_PIPE_WAIT", "soon"), ("COBALTITE_PIPE_WAIT", "0"), ("COBALTITE_PIPE_WARNING", "soon")] {
        let refused = failures(&sort, variable, value);
        assert!(refused.contains(&format!("not supported: the file F, as {variable} is {value}, which is no number of seconds from 1 on")), "{refused}");
    }
}

/// What the interpreter refuses of these files Java refuses at the same place with the same words: UFI019 (another mode), UFI020
/// (the exit code at CLOSE), UFI021 (the marker which ends the input of a two-way pipe) and UFI022 (REWRITE on one), names and
/// organizations which cannot be a pipe (BKFHFHNAMES012), and pipes on Windows or where the platform is not known. What
/// `unguaranteed` accepts (UFI020, UFI021) does the same in both.
#[cfg(unix)]
#[test]
fn pipes_refused_ufi019_ufi020_ufi021_ufi022_bkfhfhnames012_bkfhfhnames015() {
    const LINES: &str = "ORGANIZATION LINE SEQUENTIAL";
    let marker = "OPEN I-O F WRITE R FROM 'Zeb' WRITE R FROM 'Ham' WRITE R FROM X'1A' PERFORM UNTIL EXIT READ F AT END EXIT PERFORM END-READ DISPLAY R END-PERFORM CLOSE F DISPLAY S";
    let (exit, sort) = (pipe_program("PIPEN", "\">cat > @/n.txt; exit 3\"", LINES, "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F DISPLAY S"), pipe_program("PIPEO", "\"| sort\"", LINES, marker));
    let mapped = "DISPLAY 'dd_OUT' UPON ENVIRONMENT-NAME DISPLAY '>cat' UPON ENVIRONMENT-VALUE OPEN OUTPUT F";
    let on = |platform| cobaltite_semantics::Rules { platform, ..unix_rules(None) };
    for (program, rules, expected) in [
        (pipe_program("PIPEP", "\">cat\"", LINES, "OPEN INPUT F"), unix_rules(None), "not supported: OPEN INPUT of the file F, whose name starts the command cat, for which it has to be opened OUTPUT (BKFHFHNAMES013) (UFI019 "),
        (pipe_program("PIPEQ", "\"<ls\"", LINES, "OPEN I-O F"), unix_rules(Some("unguaranteed")), "not supported: OPEN I-O of the file F, whose name starts the command ls, for which it has to be opened INPUT (BKFHFHNAMES014) (UFI019 "),
        (exit.clone(), unix_rules(None), "not supported: closing the file F, whose command cat > "),
        (exit.clone(), unix_rules(Some("UFI020=measured")), " ended with the exit code 3 (UFI020 "),
        (sort.clone(), unix_rules(None), "not supported: writing the end-of-file marker x\"1A\" to the file F, whose name starts the command sort (UFI021 "),
        (pipe_program("PIPER", "\"| cat\"", LINES, "OPEN I-O F MOVE 'AB' TO R WRITE R READ F REWRITE R"), unix_rules(Some("unguaranteed")), "not supported: REWRITE of a record of the file F, whose name starts the command cat (UFI022 "),
        (pipe_program("PIPES", "\"OUT/x\"", LINES, mapped), unix_rules(None), "sets up a pipe, >cat, for a name of several elements or with $"),
        (pipe_program("PIPET", "\">\"", LINES, "OPEN OUTPUT F"), unix_rules(None), "without a command after its first character"),
        (pipe_program("PIPEU", "\">cat\"", "ORGANIZATION RELATIVE", "OPEN OUTPUT F"), unix_rules(None), "whose name starts a process: its organization has to be LINE SEQUENTIAL or RECORD SEQUENTIAL (BKFHFHNAMES012)"),
        (pipe_program("PIPEV", "\">cat\"", LINES, "OPEN OUTPUT F"), on(Some(cobaltite_semantics::Platform::Windows)), "whose name starts a process, >cat (BKFHFHNAMES012), a command of Windows, which is not run here"),
        (pipe_program("PIPEW", "\"OUT\"", LINES, mapped), on(None), "a command of UNIX or of Windows, and the platform is not known: "),
    ] {
        let failures = common::with_rules(rules.clone(), || common::java_failures("mf-pipes-refused", &[vec![program.clone()]], Dialect::MicroFocus));
        assert!(failures.contains(expected), "{expected}: {failures}");
        // The files of the interpreter go to a folder of its own.
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-pipes-interpreted-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ours = common::with_rules(rules, || common::interpreted_failure(&[program.replace('@', &dir.display().to_string())], Dialect::MicroFocus));
        assert!(ours.contains(expected), "{expected}: {ours}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    for (what, program) in [("exit", exit), ("marker", sort)] {
        common::with_rules(unix_rules(Some("unguaranteed")), || check_groups_by(&format!("mf-pipes-accepted-{what}"), &[vec![program]], &[], Dialect::MicroFocus));
    }
    cobaltite_rules::unspecified::take_reached();
    cobaltite_interp::reached();
}

/// Items in a COMP-1 group with DIALECT"ACU", which sets COMP1"BINARY" (GUID-04C1CFF2, GUID-45C29E5B): S9(4) COMP of two bytes,
/// as with the interpreter, with or without a PICTURE, as the usage of a group is that of its items (RM/COBOL Language Reference 12, p. 141).
#[test]
fn comp_1_group_with_dialect_acu_guid_45c29e5b() {
    let data = "01 G COMP-1.\n   05 A PIC 9(8) VALUE 1234.\n   05 B VALUE 7.\n01 X REDEFINES G PIC X(4).\n01 E PIC -9(5).";
    let procedure = "    DISPLAY LENGTH OF G\n    IF X = X\"04D20007\" DISPLAY 'BYTES' END-IF\n    \
                     MOVE -5 TO A SUBTRACT 10 FROM B\n    MOVE A TO E DISPLAY E\n    MOVE B TO E DISPLAY E\n    \
                     IF X = X\"FFFBFFFD\" DISPLAY 'SIGNED' END-IF";
    let program = format!("$SET DIALECT\"ACU\" DISPLAY\"CONSOLE\" SIGN\"ASCII\"\n{}", source("ACUCOMP1", data, &format!("{procedure}\n    STOP RUN.")));
    check_groups_by("mf-acu-comp-1-group", &[vec![program]], &[], Dialect::MicroFocus);
}

/// The storage of DIALECT"RM" (binary items of 2, 4 and 8 bytes, BINARY (n) of n bytes, SYNCHRONIZED on even bytes; GUID-FFB75D4D,
/// sjz1742952238557; RM/COBOL Language Reference 12, pp. 139-140, 143) and BINARY (n) raised to a word by IBMCOMP
/// (HRLHLHPDF40Q) in Java: as with the interpreter. The point UDT050 is refused when it is translated.
#[test]
fn dialect_rm_storage_sjz1742952238557() {
    let rules = || {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml");
        cobaltite_semantics::Rules::load(&[file.to_string()], std::path::Path::new("")).unwrap()
    };
    let data = "01 G.\n 05 A PIC X VALUE 'a'.\n 05 B PIC S9(4) BINARY SYNC VALUE -2.\n 05 C PIC X(3) SYNC VALUE 'ccc'.\n\
                05 D PIC S9(5) COMP-3 SYNC RIGHT VALUE 123.\n 05 E PIC 9(5) COMP-4 VALUE 258.\n 05 F PIC 9(2) BINARY(1) VALUE 95.\n\
                05 H PIC S9(10) COMP-5 SYNC VALUE 1.\n 05 I PIC X VALUE 'i'.\n 05 K PIC 9(4) BINARY(3) VALUE 7.\n01 X REDEFINES G PIC X(30).";
    let procedure = "DISPLAY LENGTH OF G. IF X(3:2) = X'FFFE' DISPLAY 'B' END-IF. IF X(5:3) = 'ccc' DISPLAY 'C' END-IF. \
                     IF X(10:3) = X'00123C' DISPLAY 'D' END-IF. IF X(13:4) = X'00000102' DISPLAY 'E' END-IF. IF X(17:1) = X'5F' DISPLAY 'F' END-IF. \
                     IF X(27:1) = 'i' DISPLAY 'I' END-IF. ADD 1 TO B. ADD 4 TO F. MULTIPLY 70000 BY H. ADD 300 TO K. \
                     IF X(28:3) = X'000133' DISPLAY 'K' END-IF. DISPLAY B ' ' E ' ' F ' ' H ' ' K. IF D = 123 DISPLAY 'D2' END-IF. STOP RUN.";
    common::with_rules(rules(), || check_groups_by("mf-rm-storage", &[vec![source("RMSTORE", data, procedure)]], &[], Dialect::MicroFocus));
    let data = "01 R.\n 05 A PIC X.\n 05 G.\n  10 B PIC 9(4) BINARY SYNC.";
    let program = source("RMFILL", data, "DISPLAY A. STOP RUN.");
    let errors = common::with_rules(rules(), || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(UDT050 ")), "{errors:?}");
    // A redefinition which begins at the FILLER byte before the item (RM/COBOL Language Reference 12, p. 139).
    let program = source("RMRIGHT", "01 R.\n 05 A PIC X(3) SYNC RIGHT VALUE 'aaa'.\n 05 B REDEFINES A PIC X(4).", "DISPLAY B(2:3). STOP RUN.");
    let errors = common::with_rules(rules(), || translated_together(std::slice::from_ref(&program), Dialect::MicroFocus)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported in Java: B, which redefines an item with SYNCHRONIZED RIGHT and the FILLER byte before it")), "{errors:?}");
    let words = format!("$SET IBMCOMP\n{}", source("WORDS", "01 G.\n 05 N PIC 9(4) BINARY(1).\n 05 M PIC 9(5) COMP-5(3).\n01 X REDEFINES G PIC X(6).",
        "MOVE 258 TO N MOVE 70000 TO M ADD 1 TO M DISPLAY LENGTH OF G ' ' N ' ' M IF X(1:2) = X'0102' DISPLAY 'N' END-IF. STOP RUN."));
    check_groups_by("mf-ibmcomp-given-bytes", &[vec![words]], &[], Dialect::MicroFocus);
}

/// A program with the files F and G, assigned to `f` and `g`, with records of 5 bytes and the FILE STATUS S, which TELL displays.
fn one_path_program(head: &str, name: &str, to: (&str, &str), clauses: &str, procedure: &str) -> String {
    let select = format!("SELECT F ASSIGN TO {} {clauses} FILE STATUS S.\nSELECT G ASSIGN TO {} {clauses} FILE STATUS S.", to.0, to.1);
    let tell = "STOP RUN.\nTELL.\n    IF S1 = '9' AND S2 = X'41' DISPLAY '9/065' ELSE DISPLAY S END-IF.";
    format!("{head}\n{}", with_files(name, &select, "FD F.\n01 RF PIC X(5).\nFD G.\n01 RG PIC X(5).", "01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 K PIC 9(4).", &format!("{procedure} {tell}")))
}

/// Two files of a run unit open on one path in Java as in the interpreter (crates/cobaltite-interp/tests/mf_one_path.rs): only
/// two for INPUT are open together, any other OPEN has the status 9/065 and changes nothing (HRLHLHCPRO01U019, HRLHLHPDFA07,
/// BKFHFHSHAFS002, BKFHFHSHAFS012), for sequential, line sequential, relative and indexed files; after CLOSE it succeeds. A
/// device is no such path, and neither is an OPTIONAL file which is not there. AUTOLOCK keeps OUTPUT exclusive (HRCDRHCDIR1F).
#[test]
fn two_files_on_one_path_hrlhlhcpro01u019_hrlhlhpdfa07_bkfhfhshafs012() {
    let there = ("'@/there'", "'@/there'");
    let made = "OPEN OUTPUT F WRITE RF FROM 'one' WRITE RF FROM 'two' CLOSE F";
    let mut programs = Vec::new();
    for (i, clauses) in ["", "ORGANIZATION LINE SEQUENTIAL", "ORGANIZATION RELATIVE"].into_iter().enumerate() {
        let mut all = String::new();
        for first in ["INPUT", "OUTPUT", "I-O", "EXTEND"] {
            for second in ["INPUT", "OUTPUT", "I-O", "EXTEND"] {
                let close = if (first, second) == ("INPUT", "INPUT") { "CLOSE F G" } else { "CLOSE F" };
                all.push_str(&format!("{made} OPEN {first} F PERFORM TELL OPEN {second} G PERFORM TELL {close}\n    OPEN INPUT G PERFORM TELL READ G AT END DISPLAY 'NONE' NOT AT END DISPLAY RG END-READ CLOSE G\n    "));
            }
        }
        programs.push(one_path_program("", &format!("PATHA{i}"), there, clauses, &all));
    }
    let indexed = one_path_program("", "PATHB", there, "ORGANIZATION INDEXED RECORD KEY", &format!("{made} OPEN I-O F PERFORM TELL OPEN INPUT G PERFORM TELL CLOSE F OPEN INPUT G PERFORM TELL READ G DISPLAY RG"));
    let indexed = indexed.replacen("RECORD KEY", "RECORD KEY KF", 1).replacen("RECORD KEY FILE", "RECORD KEY KG FILE", 1);
    programs.push(indexed.replace("01 RF PIC", "01 RF.\n 05 KF PIC").replace("01 RG PIC", "01 RG.\n 05 KG PIC"));
    programs.push(one_path_program("", "PATHC", ("'@/none'", "'@/none'"), "", "OPEN INPUT F PERFORM TELL OPEN OUTPUT G PERFORM TELL").replace("SELECT F", "SELECT OPTIONAL F"));
    for (i, mode) in ["I-O", "EXTEND"].into_iter().enumerate() {
        programs.push(one_path_program("", &format!("PATHN{i}"), ("'@/made'", "'@/made'"), "", &format!("OPEN {mode} F PERFORM TELL OPEN OUTPUT G PERFORM TELL")).replace("SELECT F", "SELECT OPTIONAL F"));
    }
    // LOCKING of MS (HRLHLHDMSO01U913, HRLHLHDMSO01U914): EXCLUSIVE of the SELECT, and of the OPEN, and two for INPUT.
    let (ms, relative) = ("$SET MS\"2\"", "ORGANIZATION RELATIVE");
    programs.push(one_path_program(ms, "PATHL", there, &format!("{relative} LOCKING IS EXCLUSIVE"), &format!("{made} OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL")));
    programs.push(one_path_program(ms, "PATHM", there, relative, &format!("{made} OPEN NO LOCKING I-O F PERFORM TELL OPEN I-O G PERFORM TELL CLOSE F OPEN INPUT F PERFORM TELL OPEN INPUT G PERFORM TELL OPEN OUTPUT G PERFORM TELL")));
    programs.push(one_path_program(ms, "PATHO", there, "", &format!("{made} OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL")));
    programs.push(one_path_program("$SET AUTOLOCK", "PATHD", there, "", &format!("{made} OPEN INPUT F PERFORM TELL OPEN OUTPUT G PERFORM TELL OPEN INPUT G PERFORM TELL")));
    if cfg!(unix) {
        programs.push(one_path_program("", "PATHE", ("'/dev/null'", "'/dev/null'"), "", "OPEN OUTPUT F PERFORM TELL OPEN OUTPUT G PERFORM TELL"));
    }
    let groups: Vec<Vec<String>> = programs.into_iter().map(|p| vec![p]).collect();
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path", &groups, &[], Dialect::MicroFocus));
}

/// An EXTERNAL file whose programs differ in how it is shared, in Java as in the interpreter: AUTOLOCK (HRCDRHCDIR1F) and
/// LOCK MODE (HRLHLHPDF209) count only at an OPEN whose result depends on it, where it is refused. The second
/// program is one by itself, and with LOCK MODE one inside the first. LOCKING IS EXCLUSIVE of MS in one of them (HRLHLHPDF61F, HRLHLHPDF409) is refused before
/// the run, as LOCK MODE IS EXCLUSIVE.
#[test]
fn external_files_shared_in_two_ways_hrcdrhcdir1f_hrlhlhdmso01u913() {
    let source = |head: &str, name: &str, clauses: &str, procedure: &str| {
        one_path_program(head, name, ("'@/there'", "'@/there'"), &format!("ORGANIZATION RELATIVE {clauses}"), procedure).replace("FD F.", "FD F IS EXTERNAL.")
    };
    let made = |opens: &str| format!("OPEN OUTPUT F WRITE RF FROM 'one' CLOSE F {opens}");
    let main = |head: &str, name: &str, opens: &str| source(head, name, "", &made(opens));
    let autolock = "$SET AUTOLOCK";
    let around = |name: &str, other: &str, main: String, other_source: String| format!("{main}{other_source}END PROGRAM {other}.\nEND PROGRAM {name}.\n");
    let within = |name: &str, other: &str, opens: &str| around(name, other, source("", name, "LOCK MODE IS AUTOMATIC", &made(opens)), source("", other, "", "GOBACK."));
    let alone = |other: &str| format!("CALL '{other}' OPEN I-O F PERFORM TELL OPEN OUTPUT G PERFORM TELL CLOSE F OPEN INPUT F PERFORM TELL OPEN INPUT G PERFORM TELL");
    let groups = [vec![main(autolock, "PATHS", &alone("PATHT")), source("", "PATHT", "", "GOBACK.")], vec![within("PATHU", "PATHV", &alone("PATHV"))]];
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path-external", &groups, &[], Dialect::MicroFocus));
    // The other program was not called, so that both have locks for records in one way. In a JVM of its own, as the EXTERNAL file F of the others stays there.
    let one_way = [vec![within("PATHAA", "PATHAB", "OPEN I-O F OPEN I-O G PERFORM TELL")]];
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path-external-one-way", &one_way, &[], Dialect::MicroFocus));
    let both = "OPEN I-O F OPEN I-O G PERFORM TELL";
    const DIFFERS: &str = "which the file F of the same run unit has open I-O: AUTOLOCK, FILESHARE, MS or the LOCKING, LOCK MODE or SHARING clause is not the same in the programs which have the EXTERNAL file F, and no page tells which program counts; by one of them the status is 9/065, by another one both can have it open (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)";
    for (group, expected) in [
        (vec![main(autolock, "PATHW", &format!("CALL 'PATHX' {both}")), source("", "PATHX", "", "GOBACK.")], DIFFERS),
        (vec![within("PATHY", "PATHZ", &format!("CALL 'PATHZ' {both}"))], DIFFERS),
    ] {
        let failures = common::with_rules(unix_rules(None), || common::java_failures("mf-one-path-external-refused", &[group.clone()], Dialect::MicroFocus));
        assert!(failures.contains(expected), "{expected}: {failures}");
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-one-path-external-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sources: Vec<String> = group.iter().map(|s| s.replace('@', &dir.display().to_string())).collect();
        let ours = common::with_rules(unix_rules(None), || common::interpreted_failure(&sources, Dialect::MicroFocus));
        assert!(ours.contains(expected), "{expected}: {ours}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let ms = "$SET MS\"2\"";
    let locking = |first: &str, second: &str, procedure: &str| around("PATHE1", "PATHE2", source(ms, "PATHE1", first, &made(procedure)), source("", "PATHE2", second, "GOBACK."));
    const EXCLUSIVE: &str = "LOCKING IS EXCLUSIVE";
    for (first, second) in [("", EXCLUSIVE), (EXCLUSIVE, "")] {
        let errors = common::with_rules(unix_rules(None), || translated_together(&[locking(first, second, "CALL 'PATHE2'")], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported in Java: the EXTERNAL file F, as its description is not the same in all programs")), "{errors:?}");
    }
    let alike = |second: &str| [vec![locking(EXCLUSIVE, second, "CALL 'PATHE2' OPEN INPUT F PERFORM TELL OPEN INPUT G PERFORM TELL")]];
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path-external-exclusive", &alike(EXCLUSIVE), &[], Dialect::MicroFocus));
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path-external-lock-mode", &alike("LOCK MODE IS EXCLUSIVE"), &[], Dialect::MicroFocus));
}

/// What the interpreter refuses of these files Java refuses at the same OPEN with the same words: with AUTOLOCK and FILESHARE a relative file beside a
/// sequential one, which the table allows together, as they need locks for records (HRCDRHCDIR1F, HRCDRHCDIR36), and two sequential ones which do not describe
/// their records alike (HRLHLHPDFA07); in Object COBOL 4.1 the point UFI024 (same_proc_excl_detection), which `unguaranteed` accepts in both. Without FILE STATUS
/// the text has the number, 9/065. Two files of one kind have those locks in both (tests/mf_record_locks.rs), so that two relative ones with MS are open
/// together (HRLHLHDMSO01U913).
#[test]
fn two_files_on_one_path_refused_ufi024_hrcdrhcdir1f_hrcdrhcdir36() {
    let made = "OPEN OUTPUT F WRITE RF FROM 'one' CLOSE F OPEN INPUT F OPEN I-O G PERFORM TELL";
    let program = |head: &str, name: &str| one_path_program(head, name, ("'@/there'", "'@/there'"), "", made);
    let old = |level| cobaltite_semantics::Rules { syntax: Some("MF:OC-4.1".into()), ..unix_rules(level) };
    let records = |name: &str, clauses: &str, opens: &str| one_path_program("$SET MS\"2\"", name, ("'@/there'", "'@/there'"), &format!("ORGANIZATION RELATIVE {clauses}"), &format!("OPEN OUTPUT F WRITE RF FROM 'one' CLOSE F {opens} PERFORM TELL"));
    let bare = program("", "PATHJ").replacen("G ASSIGN TO '@/there'  FILE STATUS S", "G ASSIGN TO '@/there'", 1);
    let beside_relative = |source: String| source.replacen("G ASSIGN TO '@/there' ", "G ASSIGN TO '@/there' ORGANIZATION RELATIVE ", 1);
    const ALIKE: &str = "which the file F of the same run unit has open INPUT, and the two do not describe its records in the same way, in the ORGANIZATION, in whether their length varies, or in the length which all \
                         have: both can have it open (HRLHLHPDFA07), which is not done here then";
    for (program, rules, expected) in [
        (program("$SET AUTOLOCK", "PATHS").replace("01 RG PIC X(5)", "01 RG PIC X(10)"), unix_rules(None), ALIKE),
        (program("$SET AUTOLOCK", "PATHT").replacen("G ASSIGN TO '@/there' ", "G ASSIGN TO '@/there' ORGANIZATION LINE SEQUENTIAL ", 1), unix_rules(None), ALIKE),
        (beside_relative(program("$SET AUTOLOCK", "PATHF")), unix_rules(None), "which the file F of the same run unit has open INPUT: with AUTOLOCK or FILESHARE both can have it open (HRCDRHCDIR1F, HRCDRHCDIR36; HRLHLHPDFA07), with locks for each record, which are not done here"),

        (beside_relative(program("$SET FILESHARE", "PATHG")), unix_rules(Some("unguaranteed")), "with AUTOLOCK or FILESHARE both can have it open"),
        (program("", "PATHH"), old(None), "which the file F of the same run unit has open INPUT (UFI024 unspecified.files.one-path-in-run-unit, unknown:"),
        (program("", "PATHI"), old(Some("UFI024=measured")), "(UFI024 unspecified.files.one-path-in-run-unit, unknown:"),
        (bare, unix_rules(None), "failed with the status 9/065"),
    ] {
        let failures = common::with_rules(rules.clone(), || common::java_failures("mf-one-path-refused", &[vec![program.clone()]], Dialect::MicroFocus));
        assert!(failures.contains(expected), "{expected}: {failures}");
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-one-path-interpreted-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = [program.replace('@', &dir.display().to_string())];
        let ours = common::with_rules(rules, || common::interpreted_failure(&source, Dialect::MicroFocus));
        assert!(ours.contains(expected), "{expected}: {ours}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let both = [
        records("PATHP", "", "OPEN I-O F OPEN I-O G"),
        records("PATHQ", "LOCKING IS MANUAL", "OPEN INPUT F OPEN I-O G"),
        records("PATHR", "LOCKING IS EXCLUSIVE", "OPEN LOCKING IS AUTOMATIC I-O F OPEN LOCKING IS MANUAL I-O G"),
    ];
    common::with_rules(unix_rules(None), || check_groups_by("mf-one-path-records", &both.map(|p| vec![p]), &[], Dialect::MicroFocus));
    common::with_rules(old(Some("unguaranteed")), || check_groups_by("mf-one-path-accepted", &[vec![program("", "PATHK")]], &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
    cobaltite_interp::reached();
}

/// REWRITE and DELETE with sequential access of a relative record which another file deleted after the READ, in Java as in the interpreter
/// (crates/cobaltite-interp/tests/mf_one_path.rs): the point UFI028 (HRLHLHPDFB07, HRLHLHPDF80B; pp. 300-302 and 332 of SC27-8713-03), refused with
/// the same words by default and with `measured`; 23 with `unguaranteed`. In GnuCOBOL it is UFI030, with 00 as its measured value (cobc 3.2). The files are the same in the end.
#[test]
fn change_of_a_deleted_record_ufi028_ufi030_hrlhlhpdfb07_hrlhlhpdf80b() {
    let program = |name: &str, statement: &str| {
        let procedure = format!(
            "OPEN OUTPUT F WRITE RF FROM 'one' WRITE RF FROM 'two' WRITE RF FROM 'six' CLOSE F OPEN I-O F OPEN I-O G READ F MOVE 1 TO K DELETE G \
             PERFORM TELL {statement} PERFORM TELL READ F PERFORM TELL DISPLAY RF MOVE 1 TO K READ G PERFORM TELL CLOSE F CLOSE G"
        );
        one_path_program("", name, ("'@/there'", "'@/there'"), "ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K", &procedure)
            .replacen("ACCESS DYNAMIC RELATIVE KEY K", "ACCESS SEQUENTIAL", 1)
    };
    let of = |dialect: Dialect, level: Option<&str>| {
        let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
        level.into_iter().for_each(|level| rules.unspecified.take(level).unwrap());
        rules
    };
    let old = |level: Option<&str>| {
        let mut rules = cobaltite_semantics::Rules { syntax: Some("MF:OC-4.1".into()), ..unix_rules(Some("UFI024=unguaranteed")) };
        level.into_iter().for_each(|level| rules.unspecified.take(level).unwrap());
        rules
    };
    let groups = [vec![program("GONEA", "REWRITE RF FROM 'new'")], vec![program("GONEB", "DELETE F")]];
    common::with_rules(of(Dialect::GnuCobol, Some("UFI030=measured")), || check_groups_by("deleted-record-gnucobol", &groups, &[], Dialect::GnuCobol));
    common::with_rules(of(Dialect::Ibm, Some("UFI028=unguaranteed")), || check_groups_by("deleted-record-ibm", &groups, &[], Dialect::Ibm));
    common::with_rules(old(Some("UFI028=unguaranteed")), || check_groups_by("deleted-record-mf", &groups, &[], Dialect::MicroFocus));
    for (group, statement) in groups.iter().zip(["REWRITE", "DELETE"]) {
        for (level, of_gnucobol) in [(None, None), (Some("UFI028=measured"), Some("UFI030=unguaranteed"))] {
            for (rules, dialect) in [(of(Dialect::Ibm, level), Dialect::Ibm), (old(level), Dialect::MicroFocus), (of(Dialect::GnuCobol, of_gnucobol), Dialect::GnuCobol)] {
                let point = if dialect == Dialect::GnuCobol { "UFI030 unspecified.files.sequential-change-of-deleted-record-gc" } else { "UFI028 unspecified.files.sequential-change-of-deleted-record" };
                let expected = format!("not supported: {statement} of the record of the file F which was read last, as another file deleted it meanwhile ({point}, unknown:");
                let failures = common::with_rules(rules.clone(), || common::java_failures("deleted-record-refused", std::slice::from_ref(group), dialect));
                assert!(failures.contains(&expected), "{dialect:?}: {failures}");
                let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("deleted-record-interpreted-{}", std::process::id()));
                std::fs::create_dir_all(&dir).unwrap();
                let ours = common::with_rules(rules, || common::interpreted_failure(&[group[0].replace('@', &dir.display().to_string())], dialect));
                assert!(ours.contains(&expected), "{dialect:?}: {ours}");
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
    cobaltite_rules::unspecified::take_reached();
    cobaltite_interp::reached();
}

/// LOCK MODE, SHARING and WITH LOCK in Java as in the interpreter (crates/cobaltite-interp/tests/mf_one_path.rs; HRLHLHPDF209,
/// HRLHLHPDFA07, HRLHLHCPRO01U019): a file which is open once, with the phrases of READ for locks (HRLHLHPDFB03), COMMIT and ROLLBACK
/// (HRLHLHPDF808, HRLHLHPDFB06); 9/065 for two files on one path, also two for INPUT; the OPEN of a relative file beside a sequential one which the table allows
/// is refused with the same words, and so are UFI033 and UFI025, which `unguaranteed` gives 9/065. Two of one kind are open then (tests/mf_record_locks.rs).
#[test]
fn lock_mode_and_sharing_hrlhlhpdf209_hrlhlhpdfa07_hrlhlhpdfb03_ufi025() {
    let there = ("'@/there'", "'@/there'");
    let made = "OPEN OUTPUT F WRITE RF FROM 'one' WRITE RF FROM 'two' CLOSE F";
    let relative = |clauses: &str| format!("ORGANIZATION RELATIVE {clauses}");
    let opens = |name: &str, clauses: &str, first: &str, second: &str| one_path_program("", name, there, clauses, &format!("{made} OPEN {first} PERFORM TELL OPEN {second} PERFORM TELL"));
    let phrases = "OPEN I-O F READ F NEXT RECORD WITH KEPT LOCK DISPLAY RF COMMIT READ F WITH NO LOCK DISPLAY RF ROLLBACK UNLOCK F RECORDS PERFORM TELL CLOSE F";
    let many = "LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS";
    let mut programs = vec![
        one_path_program("", "LOCKA", there, many, &format!("{made} {phrases}")),
        one_path_program("", "LOCKB", there, &relative(many), &format!("{made} {phrases}")),
    ];
    for (i, (clauses, first, second)) in [
        ("LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G"),
        ("LOCK MODE IS AUTOMATIC", "INPUT F", "INPUT G"),
        ("LOCK MODE IS AUTOMATIC", "I-O F", "OUTPUT G"),
        ("SHARING WITH NO OTHER", "INPUT F", "INPUT SHARING WITH READ ONLY G"),
        ("", "INPUT F WITH LOCK", "INPUT G"),
        ("", "INPUT SHARING WITH ALL OTHER F", "INPUT G"),
        ("", "I-O SHARING WITH READ ONLY F", "INPUT G"),
        ("", "INPUT F", "INPUT SHARING WITH NO OTHER G"),
    ].into_iter().enumerate() {
        programs.push(opens(&format!("LOCKC{i}"), clauses, first, second));
        programs.push(opens(&format!("LOCKD{i}"), &relative(clauses), first, second));
    }
    programs.push(opens("LOCKG", &relative("LOCK MODE IS AUTOMATIC"), "I-O F", "I-O G"));
    for (i, (first, second)) in [("I-O F", "I-O G"), ("EXTEND F", "EXTEND G"), ("EXTEND F", "INPUT G"), ("INPUT F", "I-O G")].into_iter().enumerate() {
        programs.push(opens(&format!("LOCKN{i}"), "LOCK MODE IS AUTOMATIC", first, second));
    }
    programs.push(opens("LOCKE", "ORGANIZATION LINE SEQUENTIAL LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G"));
    let groups: Vec<Vec<String>> = programs.into_iter().map(|p| vec![p]).collect();
    common::with_rules(unix_rules(None), || check_groups_by("mf-lock-mode", &groups, &[], Dialect::MicroFocus));

    const LOCKS: &str = "with LOCK MODE IS MANUAL or AUTOMATIC, which RM sets too, or with SHARING both can have it open (HRLHLHPDF209, HRCDRHCDIR5R, HRLHLHCPRO01U019; HRLHLHPDFA07), with locks for each record, which are not done here";
    const POINT: &str = "(UFI025 unspecified.files.output-with-sharing, unknown:";
    let extend = |name: &str| opens(name, &relative("LOCK MODE IS AUTOMATIC"), "I-O F", "EXTEND SHARING WITH ALL OTHER G");
    let output = |name: &str| opens(name, "LOCK MODE IS AUTOMATIC SHARING WITH ALL OTHER", "OUTPUT F", "INPUT G");
    for (program, level, expected) in [
        (opens("LOCKF", "LOCK MODE IS MANUAL", "INPUT F", "I-O G").replacen("G ASSIGN TO '@/there' ", "G ASSIGN TO '@/there' ORGANIZATION RELATIVE ", 1), None, LOCKS),
        (opens("LOCKH", "", "I-O SHARING WITH READ ONLY F", "INPUT SHARING WITH ALL OTHER G"), None, "(UFI033 unspecified.files.shared-without-lock-mode, unknown:"),
        (extend("LOCKI"), None, POINT),
        (extend("LOCKJ"), Some("UFI025=measured"), POINT),
        (output("LOCKK"), None, POINT),
    ] {
        let failures = common::with_rules(unix_rules(level), || common::java_failures("mf-lock-mode-refused", &[vec![program.clone()]], Dialect::MicroFocus));
        assert!(failures.contains(expected), "{expected}: {failures}");
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-lock-mode-interpreted-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = [program.replace('@', &dir.display().to_string())];
        let ours = common::with_rules(unix_rules(level), || common::interpreted_failure(&source, Dialect::MicroFocus));
        assert!(ours.contains(expected), "{expected}: {ours}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let accepted = [vec![extend("LOCKL")], vec![output("LOCKM")]];
    common::with_rules(unix_rules(Some("unguaranteed")), || check_groups_by("mf-lock-mode-accepted", &accepted, &[], Dialect::MicroFocus));
    cobaltite_rules::unspecified::take_reached();
    cobaltite_interp::reached();
}

/// Changes of a relative and of an indexed file which other runs can have open are kept beside it until the last CLOSE of the run, which puts them into
/// the data file and removes the file beside it, in Java as in the interpreter: `check_groups_by` compares the files which both leave. A second
/// file which joined the records of the first, and which no other run can have open, can be closed after it (HRLHLHPDF209, HRLHLHPDFA07, BKFHFHSHAFS008).
#[test]
fn close_puts_changes_beside_a_file_into_it_hrlhlhpdf209_hrlhlhpdfa07_bkfhfhshafs008() {
    let there = ("'@/there'", "'@/there'");
    let made = "OPEN OUTPUT F WRITE RF FROM 'aone' WRITE RF FROM 'btwo' WRITE RF FROM 'cthre' CLOSE F";
    let changed = "OPEN I-O F PERFORM TELL READ F NEXT RECORD MOVE 'aONE' TO RF REWRITE RF PERFORM TELL READ F NEXT RECORD DELETE F RECORD PERFORM TELL";
    let read = "OPEN INPUT G PERFORM TELL READ G NEXT RECORD DISPLAY RG READ G NEXT RECORD DISPLAY RG CLOSE G PERFORM TELL";
    let runs = [
        format!("{made} {changed} CLOSE F PERFORM TELL {read}"),
        // Left open: the end of the run closes it.
        format!("{made} {changed}"),
        format!("{made} {changed} OPEN I-O G PERFORM TELL CLOSE F PERFORM TELL READ G NEXT RECORD DISPLAY RG CLOSE G PERFORM TELL {read}"),
        // The other order: G changes the file too and is closed first.
        format!("{made} {changed} OPEN I-O G PERFORM TELL READ G NEXT RECORD MOVE 'aGGGG' TO RG REWRITE RG PERFORM TELL CLOSE G PERFORM TELL CLOSE F PERFORM TELL {read}"),
        // Nothing is changed: nothing stays beside it.
        format!("{made} OPEN I-O F READ F NEXT RECORD CLOSE F PERFORM TELL"),
        // G has no SHARING, so it is closed as one which no other run can have open with it, before and after F, which is opened again between.
        format!("{made} OPEN INPUT SHARING WITH ALL OTHER F OPEN INPUT G PERFORM TELL CLOSE F OPEN INPUT SHARING WITH ALL OTHER F PERFORM TELL READ F NEXT RECORD DISPLAY RF CLOSE G PERFORM TELL CLOSE F PERFORM TELL"),
        format!("{made} OPEN INPUT SHARING WITH ALL OTHER F OPEN INPUT G PERFORM TELL CLOSE F PERFORM TELL READ G NEXT RECORD DISPLAY RG CLOSE G PERFORM TELL {read}"),
    ];
    let mut groups = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        let lock = if run.contains("SHARING") { "" } else { "LOCK MODE IS AUTOMATIC" };
        groups.push(vec![one_path_program("", &format!("BESIDER{i}"), there, &format!("ORGANIZATION RELATIVE ACCESS SEQUENTIAL {lock}"), run)]);
        let indexed = one_path_program("", &format!("BESIDEI{i}"), there, &format!("ORGANIZATION INDEXED ACCESS SEQUENTIAL RECORD KEY {lock}"), run);
        let indexed = indexed.replacen("RECORD KEY", "RECORD KEY KF", 1).replacen("RECORD KEY LOCK", "RECORD KEY KG LOCK", 1).replacen("RECORD KEY  FILE", "RECORD KEY KG FILE", 1);
        groups.push(vec![indexed.replace("01 RF PIC X(5)", "01 RF.\n 05 KF PIC X.\n 05 PIC X(4)").replace("01 RG PIC X(5)", "01 RG.\n 05 KG PIC X.\n 05 PIC X(4)")]);
    }
    // G is the file beside the data: there after a change, and gone after CLOSE.
    let look = "OPEN INPUT G PERFORM TELL CLOSE G";
    let seen = one_path_program("", "BESIDES", ("'@/there'", "'@/there.cobaltite-records'"), "ORGANIZATION RELATIVE LOCK MODE IS AUTOMATIC", &format!("{made} OPEN I-O F {look} READ F NEXT RECORD DELETE F RECORD {look} CLOSE F {look}"));
    let seen = seen.replacen("there.cobaltite-records' ORGANIZATION RELATIVE LOCK MODE IS AUTOMATIC", "there.cobaltite-records' ORGANIZATION LINE SEQUENTIAL", 1);
    groups.push(vec![seen]);
    for (i, group) in groups.iter().enumerate() {
        common::with_rules(unix_rules(None), || check_groups_by(&format!("mf-beside-{i}"), &[group.clone()], &[], Dialect::MicroFocus));
        // What the interpreter leaves, which is what Java leaves: only the data file.
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-beside-interpreted-{i}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shown = common::with_rules(unix_rules(None), || common::interpreted_by(&[group[0].replace('@', &dir.display().to_string())], Dialect::MicroFocus));
        assert!(!shown.contains("FAILED") && (i + 1 == groups.len() || !shown.lines().any(|l| l.starts_with(['3', '9']))), "{shown}\n{}", group[0]);
        if i + 1 == groups.len() {
            assert_eq!(shown.lines().collect::<Vec<_>>()[1..], ["00", "35"], "{shown}");
        }
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().file_name()).collect();
        assert_eq!(left, ["there"], "{}", group[0]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Call prototypes (HRLHLHPDF601, HRLHLHDPF602, HRLHLHPDF804): in Java, as in the interpreter, the prototype is not translated, and the CALL
/// takes BY VALUE and BY REFERENCE and the size of a literal from it, which can fill all bits of a parameter without a sign. The copies of
/// DELIMITED and of a binary item of another size BY VALUE or after RETURNING (HRCDRHCDIR7K) are not in Java yet, and are refused before
/// anything is translated, as is a CALL which does not fit (UCA030).
#[test]
fn call_prototypes_hrlhlhdpf602_hrlhlhpdf804_uca030() {
    let prototype = "PROGRAM-ID. PROTOSUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X1 PIC 9(4) COMP-5.\n01 X2 PIC XX.\n01 X3 PIC 9(8).\n\
                     PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2 X3.\n    DISPLAY 'NEVER'.\n    ENTRY 'PROTODEL' USING X2 DELIMITED.\n    ENTRY 'PROTORET' RETURNING X1.\nEND PROGRAM PROTOSUB.\n";
    let data = "01 A PIC 9(4) COMP-5 VALUE 17.\n01 B PIC X(4) VALUE 'abcd'.\n01 C PIC 9(8) VALUE 12345678.\n01 D PIC 9(9) COMP-5 VALUE 5.";
    let sub = program("PROTOSUB", "01 N PIC 9(5).", "01 X1 PIC 9(4) COMP-5.\n01 X2 PIC XX.\n01 X3 PIC 9(8).", "USING BY VALUE X1 BY REFERENCE X2 X3",
                      "MOVE X1 TO N DISPLAY N ' ' X2 ' ' X3 MOVE 0 TO X1 MOVE 'zz' TO X2 ADD 1 TO X3 GOBACK.");
    let main = |calls: &str| format!("{prototype}{}", program("PROTOMAIN", data, "", "", calls));
    let calls = "CALL 'PROTOSUB' USING A B C IF A = 17 DISPLAY 'kept ' B ' ' C END-IF CALL 'PROTOSUB' USING 99 B C CALL 'PROTOSUB' USING A BY CONTENT B C DISPLAY B ' ' C CALL 'PROTOSUB' USING 40000 B C STOP RUN.";
    // The program which is called in a source of its own, and after the others in the same one.
    let groups = [vec![main(calls), sub.clone()]];
    let shown = common::interpreted_by(&groups[0], Dialect::MicroFocus);
    assert_eq!(shown, "00017 ab 12345678\nkept zzcd 12345679\n00099 zz 12345679\n00017 zz 12345680\nzzcd 12345681\n40000 zz 12345681\n");
    check_groups_by("mf-prototypes", &groups, &[], Dialect::MicroFocus);
    let one = [vec![format!("{}{sub}", main(calls))]];
    assert_eq!(common::interpreted_by(&one[0], Dialect::MicroFocus), shown);
    check_groups_by("mf-prototypes-one-source", &one, &[], Dialect::MicroFocus);
    for call in ["CALL 'PROTODEL' USING B STOP RUN.", "CALL 'PROTOSUB' USING D B C STOP RUN.", "CALL 'PROTORET' RETURNING D STOP RUN."] {
        let errors = translated_together(&[main(call), sub.clone()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported in Java yet: a copy which the call prototype of a CALL asks for")), "{call}: {errors:?}");
    }
    let errors = translated_together(&[main("CALL 'PROTOSUB' USING A B STOP RUN."), sub], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("the CALL of PROTOSUB does not fit its call prototype: it has 2 arguments") && e.contains("(UCA030 ")), "{errors:?}");
}

/// CALL ... AS with a program prototype and with NESTED (HRLHLHPDF804): Java passes what the header tells, as the interpreter, and
/// calls the program which a program prototype names (HRLHLHPDFX02). An argument BY CONTENT which is described otherwise than the
/// parameter (HRLHLHPDF620S005) is not in Java yet, and one which does not conform is an error (HRLHLHPDF620S001).
#[test]
fn call_as_hrlhlhpdf804_hrlhlhpdfx02_hrlhlhpdf620s001_hrlhlhpdf620s005() {
    let linkage = "01 X1 PIC 9(4) COMP-5.\n01 X2 PIC XX.";
    let prototype = format!("PROGRAM-ID. ASNAME AS 'ASSUB' IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2.\nEND PROGRAM ASNAME.\n");
    let sub = program("ASSUB", "01 N PIC 9(5).", linkage, "USING BY VALUE X1 BY REFERENCE X2", "MOVE X1 TO N DISPLAY N ' ' X2 MOVE 'zz' TO X2 GOBACK.");
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ASNEST.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC XX.\nPROCEDURE DIVISION USING L.\nDISPLAY 'nested ' L GOBACK.\nEND PROGRAM ASNEST.\nEND PROGRAM ASMAIN.\n";
    let main = |calls: &str| {
        let main = program("ASMAIN", "01 A PIC 9(4) COMP-5 VALUE 17.\n01 B PIC XX VALUE 'ab'.\n01 W PIC X(5) VALUE 'wider'.", "", "", calls);
        let main = main.replacen("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    PROGRAM ASNAME.\nDATA DIVISION.", 1);
        format!("{prototype}{}", main.replacen("END PROGRAM ASMAIN.\n", nested, 1))
    };
    let calls = "CALL ASNAME USING A B DISPLAY B CALL 'ASSUB' AS ASNAME USING 9 BY CONTENT B DISPLAY B CALL ASNAME USING A 'cd' CALL 'ASNEST' AS NESTED USING B STOP RUN.";
    let groups = [vec![main(calls), sub.clone()]];
    assert_eq!(common::interpreted_by(&groups[0], Dialect::MicroFocus), "00017 ab\nzz\n00009 zz\nzz\n00017 cd\nnested zz\n");
    check_groups_by("mf-call-as", &groups, &[], Dialect::MicroFocus);
    let errors = |calls: &str| translated_together(&[main(calls), sub.clone()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let converted = errors("CALL ASNAME USING A BY CONTENT W STOP RUN.");
    assert!(converted.iter().any(|e| e.starts_with("not supported in Java yet: ") && e.contains("an argument BY CONTENT of CALL ... AS which is described otherwise than the parameter")), "{converted:?}");
    // Another number of arguments (HRLHLHPDF620S001): more are ignored, and the run ends where a parameter without one is used.
    let few = [vec![main("CALL ASNAME USING A DISPLAY 'back' STOP RUN."), sub.clone()]];
    assert_eq!(common::interpreted_by(&few[0], Dialect::MicroFocus), "FAILED");
    check_groups_by("mf-call-as-few", &few, &[], Dialect::MicroFocus);
    let failures = common::java_failures("mf-call-as-few-message", &few, Dialect::MicroFocus);
    assert!(failures.contains("X2 is used, but the program was called without it"), "{failures}");
    let short = program("ASSUB", "01 N PIC 9(5).", linkage, "USING BY VALUE X1 BY REFERENCE X2", "MOVE X1 TO N DISPLAY N GOBACK.");
    let groups = [vec![main("CALL ASNAME USING A CALL ASNAME USING A B W 'more' DISPLAY B STOP RUN."), short]];
    assert_eq!(common::interpreted_by(&groups[0], Dialect::MicroFocus), "00017\n00017\nab\n");
    check_groups_by("mf-call-as-number", &groups, &[], Dialect::MicroFocus);
}

const FEWER_LINKAGE: &str = "01 N PIC 9.\n01 T PIC XX.\n88 T-KNOWN VALUE 'ab' 'cd'.\n01 Q PIC 9(3).";

/// A CALL with fewer arguments than parameters (HRLHLHPDF620S001, HRLHLHPDF804): the program runs, and what AND, OR and IF leave out
/// needs no argument. The number is that of each CALL, also by a name in an item, and also when a recursive program comes back.
#[test]
fn fewer_arguments_tested_first_hrlhlhpdf620s001_hrlhlhpdf804() {
    let data = "01 A PIC 9 VALUE 1.\n01 B PIC XX VALUE 'ab'.\n01 PN PIC X(4) VALUE 'FEWS'.";
    let main = program("FEWM", data, "", "", "CALL 'FEWS' USING A MOVE 2 TO A CALL 'FEWS' USING A B DISPLAY B MOVE 1 TO A CALL PN USING A CALL 'FEWS' USING A STOP RUN.");
    let sub = program("FEWS", "01 W PIC XX.", FEWER_LINKAGE, "USING N T",
        "IF N > 1 AND T = 'ab' DISPLAY 'two ' T ELSE DISPLAY 'one' END-IF IF N = 1 OR T-KNOWN DISPLAY 'known' END-IF
         IF N > 1 EVALUATE T WHEN 'ab' DISPLAY 'first' WHEN 'cd' DISPLAY 'second' WHEN OTHER DISPLAY 'other' END-EVALUATE MOVE 'cd' TO T END-IF GOBACK.");
    let again = program("FEWRM", data, "", "", "CALL 'FEWR' USING A B DISPLAY 'end' STOP RUN.");
    let recursive = "IDENTIFICATION DIVISION.\nPROGRAM-ID. FEWR.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 K PIC 9.\nLINKAGE SECTION.\n01 N PIC 9.\n01 T PIC XX.\n\
                     PROCEDURE DIVISION USING N T.\nMOVE N TO K IF K = 1 MOVE 0 TO N CALL 'FEWR' USING N DISPLAY 'back ' T ELSE DISPLAY 'inner' END-IF GOBACK.\nEND PROGRAM FEWR.\n".to_string();
    let groups = [vec![main, sub], vec![again, recursive]];
    for (group, expected) in groups.iter().zip(["one\nknown\ntwo ab\nknown\nfirst\ncd\none\nknown\none\nknown\n", "inner\nback ab\nend\n"]) {
        assert_eq!(common::interpreted_by(group, Dialect::MicroFocus), expected);
    }
    check_groups_by("mf-fewer-arguments", &groups, &[], Dialect::MicroFocus);
}

/// The run ends at the statement or comparison which uses a parameter without an argument, with the words of the interpreter
/// (HRLHLHPDF620S001, HRLHLHPDF804), also when an earlier CALL gave one, and after a CALL of an entry point.
#[test]
fn fewer_arguments_end_the_run_hrlhlhpdf620s001_hrlhlhpdf804() {
    let uses = [
        ("T", "MOVE 'x' TO T"),
        ("T", "MOVE T TO W"),
        ("T", "DISPLAY 'T ' T"),
        ("T", "INITIALIZE T"),
        ("T", "ACCEPT T"),
        ("T", "INSPECT T TALLYING C FOR ALL 'a'"),
        ("T", "IF T = 'ab' DISPLAY 'yes' END-IF"),
        ("T", "IF N = 1 AND T-KNOWN DISPLAY 'yes' END-IF"),
        ("T", "EVALUATE T WHEN 'ab' DISPLAY 'a' WHEN 'cd' DISPLAY 'c' WHEN OTHER DISPLAY 'o' END-EVALUATE"),
        ("Q", "ADD 1 TO Q"),
        ("Q", "COMPUTE C = Q * 2"),
        ("Q", "GO TO P1 P2 DEPENDING ON Q. P1. DISPLAY 'p1'. P2. DISPLAY 'p2'"),
    ];
    let mut groups: Vec<Vec<String>> = Vec::new();
    for (i, (_, statement)) in uses.iter().enumerate() {
        let main = program(&format!("FEWU{i}"), "01 A PIC 9 VALUE 1.", "", "", &format!("CALL 'FEWV{i}' USING A DISPLAY 'back' STOP RUN."));
        let sub = program(&format!("FEWV{i}"), "01 W PIC XX.\n01 C PIC 9(3) VALUE 0.", FEWER_LINKAGE, "USING N T Q", &format!("DISPLAY 'in' {statement}. DISPLAY 'after' GOBACK."));
        groups.push(vec![main, sub]);
    }
    let mut expected: Vec<(&str, &str)> = uses.iter().map(|&(name, _)| (name, "in\nFAILED")).collect();
    let data = "01 A PIC 9 VALUE 1.\n01 B PIC XX VALUE 'ab'.";
    groups.push(vec![program("FEWEARLY", data, "", "", "CALL 'FEWLATE' USING A B CALL 'FEWLATE' USING A STOP RUN."), program("FEWLATE", "", FEWER_LINKAGE, "USING N T", "DISPLAY T GOBACK.")]);
    expected.push(("T", "ab\nFAILED"));
    groups.push(vec![program("FEWEM", data, "", "", "CALL 'FEWE' USING A CALL 'FEWX' DISPLAY 'back' STOP RUN."), program("FEWE", "", FEWER_LINKAGE, "USING N", "DISPLAY 'header ' N GOBACK. ENTRY 'FEWX'. DISPLAY 'entry' DISPLAY N GOBACK.")]);
    expected.push(("N", "header 1\nentry\nFAILED"));
    for (i, (group, (name, shown))) in groups.iter().zip(expected).enumerate() {
        assert_eq!(common::interpreted_by(group, Dialect::MicroFocus), shown, "{}", group[1]);
        let message = format!("{name} is used, but the program was called without it");
        let ours = common::interpreted_failure(group, Dialect::MicroFocus);
        assert!(ours.contains(&message), "{ours}");
        let failures = common::java_failures(&format!("mf-fewer-arguments-message-{i}"), std::slice::from_ref(group), Dialect::MicroFocus);
        assert!(failures.contains(&message), "{message}: {failures}");
    }
    check_groups_by("mf-fewer-arguments-used", &groups, &[], Dialect::MicroFocus);
}

/// Where control need not get to the parameter, or Java does not look, the CALL with fewer arguments is refused before anything is
/// translated (HRLHLHPDF620S001): the interpreter executes it.
#[test]
fn fewer_arguments_refused_where_nothing_checks_hrlhlhpdf620s001() {
    let main = program("FEWNM", "01 A PIC 9 VALUE 1.", "", "", "CALL 'FEWN' USING A STOP RUN.");
    let sub = |procedure: &str| program("FEWN", "01 W PIC X(4).\n01 C PIC 9(3) VALUE 0.", FEWER_LINKAGE, "USING N T Q", &format!("IF N > 1 {procedure} END-IF GOBACK."));
    let other = program("FEWO", "", "01 L PIC XX.", "USING L", "DISPLAY L GOBACK.");
    let within = sub("CALL 'FEWP'").replacen("01 T PIC XX.", "01 T IS GLOBAL PIC XX.", 1)
        .replacen("END PROGRAM FEWN.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. FEWP.\nPROCEDURE DIVISION.\nDISPLAY T GOBACK.\nEND PROGRAM FEWP.\nEND PROGRAM FEWN.\n", 1);
    for (name, sub) in [
        ("T", sub("CALL 'FEWO' USING T")),
        ("T", sub("STRING T DELIMITED BY SIZE INTO W")),
        ("Q", sub("COMPUTE C = Q + 1 ON SIZE ERROR DISPLAY 'e' END-COMPUTE")),
        ("Q", sub("COMPUTE C = 6 / Q")),
        ("Q", sub("PERFORM Q TIMES DISPLAY 'x' END-PERFORM")),
        ("T", within),
    ] {
        let group = [main.clone(), sub, other.clone()];
        assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), "", "{}", group[1]);
        let errors = translated_together(&group, Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let expected = format!("items which it uses, as {name} is used where Java does not find whether control gets to it");
        assert!(errors.iter().any(|e| e.starts_with("not supported in Java: ") && e.contains("CALL of FEWN with 1 of the ") && e.contains(&expected)), "{expected}: {errors:?}");
    }
}

/// Beside a class of the class library which can call programs (entryCallback, clentr09; SortedCollection), which would not set the number
/// of arguments, Java refuses a CALL with fewer arguments (HRLHLHPDF620S001) before anything is translated: the interpreter executes it.
/// With all arguments the same program is translated.
#[test]
fn fewer_arguments_refused_beside_callbacks_hrlhlhpdf620s001_clentr09() {
    let sub = program("FEWC", "", FEWER_LINKAGE, "USING N T", "IF N = 1 DISPLAY 'one' ELSE DISPLAY T END-IF GOBACK.");
    for (i, (class, create)) in [
        ("entryCallback IS CLASS 'entrycll'", "INVOKE entryCallback 'new' USING 'FEWC' RETURNING E"),
        ("SortedCollection IS CLASS 'srtdclln'", "INVOKE SortedCollection 'ofReferences' USING L RETURNING E"),
    ].into_iter().enumerate() {
        let main = |arguments: &str| {
            let data = "01 A PIC 9 VALUE 1.\n01 B PIC XX VALUE 'ab'.\n01 L PIC S9(9) COMP-5 VALUE 4.\n01 E OBJECT REFERENCE.";
            program(&format!("FEWCM{i}"), data, "", "", &format!("{create} CALL 'FEWC' USING {arguments} STOP RUN."))
                .replacen("DATA DIVISION.", &format!("ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {class}.\nDATA DIVISION."), 1)
        };
        let few = [main("A"), sub.clone()];
        assert_eq!(common::interpreted_by(&few, Dialect::MicroFocus), "one\n", "{class}");
        let errors = translated_together(&few, Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let expected = "CALL of FEWC with 1 of the 2 items which it uses, as the class library can call programs too";
        assert!(errors.iter().any(|e| e.starts_with("not supported in Java: ") && e.contains(expected)), "{class}: {errors:?}");
        check_groups_by(&format!("mf-fewer-arguments-callbacks-{i}"), &[vec![main("A B"), sub.clone()]], &[], Dialect::MicroFocus);
    }
}

/// HOST-NUMMOVE (HRCDRHCDIR8U) and HOST-NUMCOMPARE (HRCDRHCDIR8T), with "1" and "2" as without a value (cyadir of Object
/// COBOL 4.1 and Server Express 1.0 to 2.2 SP1): a MOVE of a numeric item of USAGE DISPLAY and a comparison with one stop
/// the program when its characters are not a valid number, with the message of the interpreter; valid numbers are moved and
/// compared as without the directives.
#[test]
fn host_nummove_and_host_numcompare_hrcdrhcdir8u_8t() {
    let program = |name: &str, set: &str, x: &str, procedure: &str| {
        let data = format!("01 X PIC X(3) VALUE '{x}'.\n01 N REDEFINES X PIC 9(3).\n01 T PIC X(3).\n01 M PIC 9(3).\n01 G.\n   05 GX PIC X(3).");
        format!("$SET {set}\n{}", source(name, &data, &format!("{procedure} STOP RUN.")))
    };
    let moves = "DISPLAY 'BEFORE' MOVE N TO T MOVE N TO M DISPLAY T ' ' M.";
    let compares = "DISPLAY 'BEFORE' IF N > 5 DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.";
    let moved = "not supported: moving N with HOST-NUMMOVE, as its characters are not a valid number";
    let compared = "not supported: comparing N with HOST-NUMCOMPARE, as its characters are not a valid number";
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut failing: Vec<(String, String, &str)> = Vec::new();
    let mut i = 0;
    for value in ["", "\"1\"", "\"2\""] {
        for (directive, good, statement, why) in [
            ("HOST-NUMMOVE", "123", moves, moved),
            ("HOST-NUMCOMPARE", "012", compares, compared),
        ] {
            let set = format!("{directive}{value}");
            let name = format!("HNV{i}");
            groups.push(vec![program(&name, &set, good, statement)]);
            i += 1;
            let name = format!("HNB{i}");
            let bad = program(&name, &set, "A1B", statement);
            groups.push(vec![bad.clone()]);
            failing.push((name, bad, why));
            i += 1;
        }
    }
    // An item in an arithmetic expression of the comparison counts; a comparison which the program does not make does
    // not stop it; HOST-NUMMOVE leaves comparisons alone, also a MOVE of characters to characters.
    for (directive, x, procedure, why) in [
        ("HOST-NUMCOMPARE", "A1B", "IF 1 < N + 1 DISPLAY 'Y' END-IF.", compared),
        ("HOST-NUMCOMPARE", "A1B", "IF N IS NUMERIC AND N > 5 DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.", ""),
        ("HOST-NUMMOVE", "A1B", "IF N = 'A1B' DISPLAY 'Y' END-IF.", ""),
        ("HOST-NUMMOVE", "A1B", "MOVE X TO T DISPLAY T.", ""),
        ("HOST-NUMMOVE", "A1B", "MOVE N TO G DISPLAY G.", moved),
        ("HOST-NUMMOVE", "123", "MOVE N TO G DISPLAY G.", ""),
    ] {
        let name = format!("HNE{i}");
        let source = program(&name, directive, x, procedure);
        groups.push(vec![source.clone()]);
        if !why.is_empty() {
            failing.push((name, source, why));
        }
        i += 1;
    }
    // A plain item which Java keeps as a number, not in an area, has only valid numbers: no guard is written and its
    // class NUMERIC is true (HRCDRHCDIR8U, HRCDRHCDIR8T).
    let plain = |name: &str, set: &str, procedure: &str| {
        let data = "01 N PIC 9(3) VALUE 100.\n01 M PIC 9(3).\n01 T PIC X(3).";
        format!("$SET {set}\n{}", source(name, data, &format!("{procedure} STOP RUN.")))
    };
    groups.push(vec![plain(&format!("HNP{i}"), "HOST-NUMMOVE", "MOVE N TO M DISPLAY M.")]);
    groups.push(vec![plain(&format!("HNP{}", i + 1), "HOST-NUMCOMPARE", "IF N > 5 DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.")]);
    assert_eq!(common::interpreted_by(&groups[0], Dialect::MicroFocus), "BEFORE\n123 123\n");
    assert_eq!(common::interpreted_by(&groups[1], Dialect::MicroFocus), "BEFORE\nFAILED");
    assert_eq!(common::interpreted_by(&groups[2], Dialect::MicroFocus), "BEFORE\nY\n");
    assert_eq!(common::interpreted_by(&groups[3], Dialect::MicroFocus), "BEFORE\nFAILED");
    assert_eq!(common::interpreted_by(&groups[13], Dialect::MicroFocus), "N\n");
    assert_eq!(common::interpreted_by(&groups[14], Dialect::MicroFocus), "Y\n");
    assert_eq!(common::interpreted_by(&groups[15], Dialect::MicroFocus), "A1B\n");
    assert_eq!(common::interpreted_by(&groups[16], Dialect::MicroFocus), "FAILED");
    assert_eq!(common::interpreted_by(&groups[17], Dialect::MicroFocus), "123\n");
    assert_eq!(common::interpreted_by(&groups[18], Dialect::MicroFocus), "100\n");
    assert_eq!(common::interpreted_by(&groups[19], Dialect::MicroFocus), "Y\n");
    check_groups_by("mf-host-num", &groups, &[], Dialect::MicroFocus);
    for (name, source, why) in &failing {
        let ours = common::interpreted_failure(std::slice::from_ref(source), Dialect::MicroFocus);
        assert!(ours.contains(*why), "{name}: {ours}");
    }
    let failure_groups: Vec<Vec<String>> = failing.iter().map(|(_, source, _)| vec![source.clone()]).collect();
    let failures = common::java_failures("mf-host-num-message", &failure_groups, Dialect::MicroFocus);
    for (name, _, why) in &failing {
        let prefix = format!("{}: ", name.to_ascii_lowercase());
        let line = failures.lines().find(|l| l.to_ascii_lowercase().starts_with(&prefix)).unwrap_or_else(|| panic!("{name} did not fail: {failures}"));
        assert!(line.contains(*why), "{name}: {line}");
    }
}

/// DIALECT"ANS85" of 2.1 to 4.0 sets COMS85 (HRCDRHCDIRB0), which changes nothing in a program without the communication module:
/// the same in Java as in the interpreter.
#[test]
fn dialect_ans85_with_coms85_hrcdrhcdirb0() {
    let program = format!("$SET DIALECT\"ANS85\"\n{}", source("ANSI85", "01 N PIC 9 VALUE 7.", "DISPLAY 'RAN ' N. STOP RUN."));
    for syntax in ["MF:VC-2.3-U2", "MF:VC-4.0"] {
        let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        common::with_rules(rules, || check_groups_by("mf-dialect-ans85-coms85", &[vec![program.clone()]], &[], Dialect::MicroFocus));
    }
}

/// Each contained program has a RETURN-CODE of its own (HRLHLHCLANU020), so that of the program around it, given to it as an argument
/// (HRLHLHPDF804), is changed there only by the parameter: the same in Java as in the interpreter. calls-436, calls-440 to
/// calls-456. Refused stays an argument which is given twice, as Java copies it.
#[test]
fn return_code_given_to_a_contained_program_hrlhlhpdf804_hrlhlhclanu020() {
    let nested = |body: &str| format!("$SET NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. RCN.\nPROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE CALL 'RCS' USING RETURN-CODE DISPLAY RETURN-CODE STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. RCS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) COMP.\nPROCEDURE DIVISION USING A.\n{body} GOBACK.\nEND PROGRAM RCS.\nEND PROGRAM RCN.\n");
    let same = |name: &str, sources: &[String]| check_groups_by(name, &[sources.to_vec()], &[], Dialect::MicroFocus);
    let own = nested("MOVE 5 TO A DISPLAY RETURN-CODE");
    assert!(common::interpreted_by(&[own.clone()], Dialect::MicroFocus).starts_with("+000000000\n"));
    same("mf-return-code-own", &[own]);
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RCT.\nPROCEDURE DIVISION.\nGOBACK GIVING 7.\nEND PROGRAM RCT.\n".to_string();
    same("mf-return-code-other", &[nested("CALL 'RCT' DISPLAY A"), other.clone()]);
    same("mf-return-code-other-set", &[nested("MOVE 5 TO A CALL 'RCT'"), other]);
    same("mf-return-code-stop", &[nested("MOVE 5 TO A STOP RUN")]);
    same("mf-return-code-contained", &[nested("DISPLAY 'in' MOVE 0 TO A")]);
    same("mf-return-code-read", &[nested("IF RETURN-CODE = 3 DISPLAY 'three' ELSE DISPLAY 'zero' END-IF")]);
    // A further contained program, and the same one called again.
    let further = nested("MOVE 5 TO A CALL 'RCU' GIVING N").replace("END PROGRAM RCS.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. RCU.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM RCU.\nEND PROGRAM RCS.\n");
    same("mf-return-code-further", &[further.replace("LINKAGE SECTION.", "WORKING-STORAGE SECTION.\n01 N PIC S9(9) COMP-5.\nLINKAGE SECTION.")]);
    // Twice, also for a program which is not contained. calls-442.
    let twice = |body: &str| format!("$SET NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. RCN.\nPROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE CALL 'RCS' USING RETURN-CODE RETURN-CODE STOP RUN.\nEND PROGRAM RCN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. RCS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) COMP.\n01 B PIC S9(9) COMP.\nPROCEDURE DIVISION USING A B.\n{body} GOBACK.\nEND PROGRAM RCS.\n");
    let errors = translated_together(&[twice("MOVE 5 TO A DISPLAY B")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported in Java: CALL: RCS gets RETURN-CODE BY REFERENCE twice, and Java copies it")), "{errors:?}");
    same("mf-return-code-twice-read", &[twice("DISPLAY A B")]);
    // By a name in an item. calls-455.
    let by_item = nested("ADD 1 TO A DISPLAY RETURN-CODE").replace("RCN.\nPROCEDURE", "RCN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P PIC X(8) VALUE 'RCS'.\nPROCEDURE");
    let by_item = by_item.replace("CALL 'RCS' USING RETURN-CODE DISPLAY RETURN-CODE", "CALL P USING RETURN-CODE");
    same("mf-return-code-by-item", &[by_item]);
}

/// The dialects of the IBM mainframe (HRCDRHCDIRB3, B5, B9, BC) and the signs of DISPSIGN"COMPAT" (GUID-D16C5A95): the same in
/// Java as in the interpreter, with the directives after DIALECT which take back what Java does not have. Without these it is
/// refused, and so are SIGN"EBCDIC", so that a number with a sign which is not separate is not shown without another DISPSIGN (UDI076), and a DISPLAY with
/// the file of OUTDD (HRCDRHCDIR4Z). With DISPSIGN"SEP" the sign is in front.
#[test]
fn mainframe_dialects_hrcdrhcdirb3_b5_b9_bc_guid_d16c5a95() {
    let data = "01 L PIC S9(3) SIGN LEADING SEPARATE VALUE -7.\n01 T PIC S9(3) SIGN TRAILING SEPARATE VALUE 7.\n01 B PIC 9(4) COMP VALUE 1234.\n\
                01 C PIC 9(4) COMP-5 VALUE 1234.\n01 K PIC 9(3) COMP-3 VALUE 45.\n01 V PIC 9(2)V9 COMP-3 VALUE 1.5.\n01 U PIC 9(3) VALUE 8.\n01 W PIC 9(3) COMP VALUE 9.";
    let show = "DISPLAY L ' ' T. DISPLAY B ' ' C ' ' K ' ' V ' ' U ' ' W. ADD 1 TO B. DISPLAY B. STOP RUN.";
    let with = |name: &str, set: &str, data: &str, procedure: &str| format!("$SET {set}\n{}", source(name, data, procedure));
    let of_java = "CHARSET\"ASCII\" NOMAPNAME TRUNC ARITHMETIC\"VSC2\"";
    let groups: Vec<Vec<String>> = ["VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "ENTCOBOL", "OS390"]
        .iter()
        .map(|d| vec![with(&format!("D{d}"), &format!("DIALECT\"{d}\" {of_java} NOOUTDD"), data, show)])
        .collect();
    assert_eq!(common::interpreted_by(&groups[5], Dialect::MicroFocus), "-007 007+\n1234 01234 045 015 008 009\n1235\n");
    check_groups_by("mf-mainframe-dialects", &groups, &[], Dialect::MicroFocus);
    // DISPSIGN"SEP" without a sign, and at 3.0, which has no DISPSIGN.
    let unsigned = with("SEPU", &format!("DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\" {of_java} NOOUTDD"), "01 U PIC 9(3) VALUE 8.\n01 W PIC 9(3) COMP-3 VALUE 9.", "DISPLAY U ' ' W. STOP RUN.");
    check_groups_by("mf-dispsign-sep-unsigned", &[vec![unsigned]], &[], Dialect::MicroFocus);
    let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-3.0")).clone();
    let old = with("OLD", &format!("DIALECT\"ENTCOBOL\" {of_java} NOOUTDD"), "01 Z PIC S9(3) VALUE -12.\n01 B PIC S9(4) COMP VALUE -1234.", "DISPLAY Z ' ' B. STOP RUN.");
    common::with_rules(rules, || {
        // The included sign as it is stored (release notes of Visual COBOL 3.0, 2879364).
        assert_eq!(common::interpreted_by(&[old.clone()], Dialect::MicroFocus), "01r -1234\n");
        check_groups_by("mf-mainframe-dialect-3-0", &[vec![old.clone()]], &[], Dialect::MicroFocus)
    });
    let refused = |set: &str, procedure: &str, why: &str| {
        let errors = translated_together(&[with("T", set, "01 Z PIC S9(3) VALUE -12.\n01 K PIC S9(3) COMP-3 VALUE -12.\n01 B PIC S9(4) COMP VALUE -1.\n01 N PIC S9(4) COMP-5 VALUE -1.", procedure)], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{set}: {errors:?}");
    };
    for why in ["CHARSET\"EBCDIC\"", "MAPNAME"] {
        refused("DIALECT\"ENTCOBOL\"", "DISPLAY Z UPON CONSOLE. STOP RUN.", why);
    }
    for dialect in ["ENTCOBOL", "OS390"] {
        let set = format!("DIALECT\"{dialect}\" {of_java} NOOUTDD").replace(" ARITHMETIC\"VSC2\"", "");
        refused(&set, "ADD 1 TO K. STOP RUN.", "run.arithmetic = \"limited-31\"; with ARITHMETIC\"VSC2\" it is translated");
        let set = format!("DIALECT\"{dialect}\" {of_java} NOOUTDD").replace(" TRUNC", "");
        refused(&set, "MOVE 1 TO B. STOP RUN.", "B by the rule run.binary = \"bytes\"; with TRUNC it is translated");
    }
    // DISPSIGN"SEP": the same items, with the sign in front.
    let signed = "01 Z PIC S9(3) VALUE -12.\n01 K PIC S9(3) COMP-3 VALUE -12.\n01 F PIC S9(3) SIGN LEADING VALUE 12.\n01 B PIC S9(4) COMP VALUE -1.\n01 N PIC S9(4) COMP-5 VALUE -1.";
    let sep = |name: &str, set: &str| with(name, set, signed, "DISPLAY Z ' ' K ' ' F ' ' B ' ' N. STOP RUN.");
    let shown = "-012 -012 +012 -0001 -00001\n";
    let source_with_sep = sep("SEPS", &format!("DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\" {of_java} NOOUTDD"));
    assert_eq!(common::interpreted_by(&[source_with_sep.clone()], Dialect::MicroFocus), shown);
    check_groups_by("mf-dispsign-sep", &[vec![source_with_sep]], &[], Dialect::MicroFocus);
    refused(&format!("DIALECT\"ENTCOBOL\" {of_java} SIGN\"EBCDIC\" NOOUTDD"), "DISPLAY Z. STOP RUN.", "signs in digits other than those of SIGN\"ASCII\"");
    for item in ["Z", "K", "B", "N"] {
        let why = format!("not supported: DISPLAY of {item} with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"");
        refused(&format!("DIALECT\"ENTCOBOL\" {of_java} NOOUTDD"), &format!("DISPLAY {item}. STOP RUN."), &why);
    }
    refused(&format!("DIALECT\"ENTCOBOL\" {of_java}"), "DISPLAY 'X'. STOP RUN.", "not supported: DISPLAY without UPON with OUTDD");
    // SIGN TRAILING SEPARATE with SEP, EXHIBIT, and READY TRACE with TRACE and without it (HRCDRHCDIR4Z, HRCDRHCDIR71).
    let after = translated_together(&[with("T", &format!("DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\" {of_java} NOOUTDD"), data, "DISPLAY T. STOP RUN.")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(after.iter().any(|e| e.contains("UDI077")), "{after:?}");
    refused(&format!("DIALECT\"ENTCOBOL\" {of_java}"), "EXHIBIT NAMED Z. STOP RUN.", "not supported: EXHIBIT with OUTDD");
    refused(&format!("DIALECT\"ENTCOBOL\" {of_java} TRACE"), "READY TRACE. STOP RUN.", "not supported");
    let traces = with("TRACES", &format!("DIALECT\"ENTCOBOL\" {of_java}"), "01 U PIC 9 VALUE 7.", "READY TRACE. DISPLAY U UPON CONSOLE. RESET TRACE. DISPLAY U UPON CONSOLE. STOP RUN.");
    check_groups_by("mf-outdd-traces", &[vec![traces]], &[], Dialect::MicroFocus);
    // run.display-numbers of a rule file holds after another directive, but not while there is a dialect of the mainframe.
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::MicroFocusSep);
    common::with_rules(rules, || {
        let groups = [vec![sep("SEPR", "TRUNC")], vec![sep("SEPM", &format!("DIALECT\"ENTCOBOL\" DIALECT\"MF\" {of_java}"))]];
        assert!(groups.iter().all(|g| common::interpreted_by(g, Dialect::MicroFocus) == shown));
        check_groups_by("mf-display-numbers-of-a-rule-file", &groups, &[], Dialect::MicroFocus);
        refused(&format!("DIALECT\"ENTCOBOL\" {of_java} NOOUTDD"), "DISPLAY K. STOP RUN.", "UDI076");
    });
}

/// ACCEPT with INDD (HRCDRHCDIR3O) reads a file in Java as in the interpreter: records of lines and of a fixed length, short and long
/// items (HRLHLHPDF801), called and nested programs, which go on in the same file, one with a SELECT on the same path, and no file at
/// all. What runs in full is in apps/cobaltite-cli/tests/mf_indd.rs.
#[test]
fn accept_with_indd_hrcdrhcdir3o() {
    let with = |name: &str, set: &str, data: &str, procedure: &str| format!("$SET {set}\n{}", source(name, data, procedure));
    let three = "01 A PIC X(5) VALUE '-----'.\n01 B PIC X(5).\n01 L PIC X(10).\n01 N PIC 9(4).\n01 E PIC ZZ.ZZ.\n01 G.\n   02 G1 PIC XX.\n   02 G2 PIC 99.\n01 T PIC X(6) VALUE '------'.";
    let show = "DISPLAY '<' A '><' B '><' L '><' N '><' E '><' G '><' T '>'.";
    let read = format!("ACCEPT A. ACCEPT B FROM SYSIN. ACCEPT L. ACCEPT N. ADD 1 TO N. ACCEPT E. ACCEPT G. ADD 1 TO G2. ACCEPT T(3:2). {show} STOP RUN.");
    let one = "01 X PIC X.";
    let main = "ACCEPT X. DISPLAY 'P' X. CALL 'CALLED'. CANCEL 'CALLED'. CALL 'CALLED'. ACCEPT X. DISPLAY 'P' X. STOP RUN.";
    let called = "ACCEPT X FROM SYSIN. DISPLAY 'S' X. EXIT PROGRAM.";
    let nested = format!("$SET INDD\"@/one\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. NESTS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{main}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. CALLED.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{called}\nEND PROGRAM CALLED.\nEND PROGRAM NESTS.\n");
    let selects = format!("$SET INDD\"@/one\"\n{}", with_files("SELECTS", "SELECT F ASSIGN TO '@/one' ORGANIZATION LINE SEQUENTIAL.", "FD F.\n01 R PIC X.", one, "OPEN INPUT F. ACCEPT X. READ F. DISPLAY X R. ACCEPT X. READ F. DISPLAY X R. STOP RUN."));
    let groups = [
        vec![with("LINES", "INDD\"@/lines 5 L\"", three, &read)],
        vec![with("FIXES", "INDD\"@/fixed 5 R\"", three, &read)],
        vec![with("CALLS", "INDD\"@/one\"", one, main), with("CALLED", "INDD\"@/one\"", one, called)],
        vec![nested],
        vec![selects],
        vec![with("MISSES", "INDD\"@/none\"", one, "DISPLAY 'BEFORE'. ACCEPT X. DISPLAY 'AFTER'. STOP RUN.")],
    ];
    let files: [(&str, &[u8]); 3] = [
        ("lines", b"first\nxy\nabcde\nfgh\n0042x\n12.50\nab12\nXY\n"),
        ("fixed", b"firstxy   abcdefgh  0042x12.50ab12 XY   "),
        ("one", b"1\n2\n3\n4\n5\n"),
    ];
    // The end of a line is of the platform (BKFHFHORGSS005).
    on_unix(|| check_groups_by("mf-indd", &groups, &files, Dialect::MicroFocus));
}

/// UDI078: the end of the file of INDD, which no page tells (HRCDRHCDIR3O): Java stops there with the text of the interpreter, and with
/// `unguaranteed` keeps what no record gave.
#[test]
fn accept_with_indd_hrcdrhcdir3o_udi078() {
    let text = format!("$SET INDD\"@/two 4\"\n{}", source("ENDS", "01 A PIC X(4) VALUE '----'.\n01 L PIC X(6) VALUE '++++++'.\n01 N PIC 9(3) VALUE 7.", "ACCEPT A. DISPLAY A. ACCEPT L. DISPLAY L. ACCEPT A. DISPLAY A. ACCEPT N. DISPLAY N. STOP RUN."));
    let files: [(&str, &[u8]); 1] = [("two", b"abcd\nef\n")];
    on_unix(|| check_groups_by("mf-indd-end", &[vec![text.clone()]], &files, Dialect::MicroFocus));
    let translated = translated_together(&[text.clone()], Dialect::MicroFocus).unwrap();
    assert!(translated.iter().any(|c| c.source.contains("\"UDI078\", \"refuse\"")));
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    rules.unspecified.take("UDI078=unguaranteed").unwrap();
    common::with_rules(rules, || check_groups_by("mf-indd-end-kept", &[vec![text]], &files, Dialect::MicroFocus));
}

/// DISPLAY with OUTDD (HRCDRHCDIR4Z) writes the file in Java as in the interpreter: lines, long text which goes on in the next ones and
/// WITH NO ADVANCING (HRLHLHPDF80D), called and nested programs, behind what is there. What runs in full is in
/// apps/cobaltite-cli/tests/mf_outdd.rs.
#[test]
fn display_with_outdd_hrcdrhcdir4z_hrlhlhpdf80d() {
    let with = |name: &str, set: &str, data: &str, procedure: &str| format!("$SET {set}\n{}", source(name, data, procedure));
    let one = "01 X PIC X(3) VALUE 'abc'.\n01 N PIC 9(3) COMP VALUE 7.\n01 L PIC X(24) VALUE ALL '1234567890'.";
    let main = "DISPLAY 'P ' X N. DISPLAY 'console' UPON CONSOLE. DISPLAY L. DISPLAY 'ab' WITH NO ADVANCING. CALL 'CALLED'. CANCEL 'CALLED'. CALL 'CALLED'. DISPLAY SPACE. DISPLAY 'last' UPON SYSOUT. STOP RUN.";
    let called = "DISPLAY 'S' X. EXIT PROGRAM.";
    let nested = format!("$SET OUTDD\"@/nested 10\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. NESTS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{main}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. CALLED.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{called}\nEND PROGRAM CALLED.\nEND PROGRAM NESTS.\n");
    let groups = [
        vec![with("CALLS", "OUTDD\"@/lines 10 L\"", one, main), with("CALLED", "OUTDD\"@/lines 10 L\"", one, called)],
        vec![with("PLAIN", "OUTDD\"@/new\"", one, "DISPLAY X. DISPLAY L L L L L L. STOP RUN.")],
        vec![nested],
        vec![with("NOPLACE", "OUTDD\"@/none/list\"", one, "DISPLAY 'BEFORE' UPON CONSOLE. DISPLAY X. DISPLAY 'AFTER' UPON CONSOLE. STOP RUN.")],
    ];
    on_unix(|| check_groups_by("mf-outdd", &groups, &[("lines", b"old\n"), ("nested", b"old\n")], Dialect::MicroFocus));
}

/// UDI079 and UDI030: a line which no DISPLAY ended when the run ends, and records of R, whose layout no page tells (HRCDRHCDIR4Z): Java does as the
/// interpreter at the default, and with `unguaranteed`.
#[test]
fn display_with_outdd_hrcdrhcdir4z_udi079_udi030() {
    let unended = format!("$SET OUTDD\"@/list\"\n{}", source("UNENDED", "01 X PIC X.", "DISPLAY 'one'. DISPLAY 'two' WITH NO ADVANCING. STOP RUN."));
    let records = format!("$SET OUTDD\"@/records 121 R\"\n{}", source("RECORDS", "01 T PIC X(122) VALUE ALL '1234567890'.", "DISPLAY T. DISPLAY 'x'. STOP RUN."));
    on_unix(|| check_groups_by("mf-outdd-unended", &[vec![unended.clone()]], &[], Dialect::MicroFocus));
    let errors = translated_together(&[records.clone()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("UDI030")), "{errors:?}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    rules.unspecified.take("unguaranteed").unwrap();
    common::with_rules(rules, || check_groups_by("mf-outdd-taken", &[vec![unended], vec![records]], &[], Dialect::MicroFocus));
}

/// `f` by the rules of this release of Micro Focus on UNIX, with this level for the points no manual settles.
fn on_unix_at<T>(syntax: &str, level: &str, f: impl FnOnce() -> T) -> T {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    rules.unspecified.take(level).unwrap();
    common::with_rules(rules, f)
}

/// A folder whose path has no element with the name of an environment variable, which the mapping would replace (BKFHFHNAMEU002): on Windows `tmp` of
/// CARGO_TARGET_TMPDIR is TMP, and no path there begins with `/`.
fn named_there(name: String) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).with_file_name("mf-there").join(name)
}

/// The programs stop in Java with the message of the interpreter, which has `why`. `@` stands for a folder with `files`.
fn stop_alike(what: &str, programs: &[String], files: &[(&str, &[u8])], why: &str) {
    let folder = named_there(format!("{what}-there-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let there = || files.iter().for_each(|(name, bytes)| std::fs::write(folder.join(name), bytes).unwrap());
    let programs: Vec<String> = programs.iter().map(|p| p.replace('@', &folder.display().to_string().replace('\\', "/"))).collect();
    there();
    let ours = common::interpreted_failure(&programs, Dialect::MicroFocus);
    assert!(ours.contains(why), "{ours}");
    there();
    let theirs = common::java_failures(what, &[programs], Dialect::MicroFocus);
    assert!(theirs.contains(ours.trim_end()), "{ours}\nin Java:\n{theirs}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The programs are refused with `why` when they are translated.
fn not_translated(programs: &[String], why: &str) {
    let errors = translated_together(programs, Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
}

/// The file of INDD (HRCDRHCDIR3O) in Java, further cases of design/cases/mf-indd.tsv: a last line without its end, a last record which is not
/// complete, a line longer than the record, another length or kind in a called program (HRLHLHPDF409), a file with a SELECT on the same path which
/// is open for OUTPUT (BKFHFHSHAFS012), an EXTERNAL file with the name of INDD, and the name mapped by the program (BKFHFHNAMEU002).
#[test]
fn records_and_other_files_with_indd_hrcdrhcdir3o_hrlhlhpdf409_bkfhfhshafs012_bkfhfhnameu002() {
    let with = |name: &str, set: &str, procedure: &str| format!("$SET {set}\n{}", source(name, "01 X PIC X.\n01 R PIC X(4).", procedure));
    let three = "PERFORM 3 TIMES ACCEPT R DISPLAY '<' R '>' END-PERFORM. STOP RUN.";
    let select = |id: &str, name: &str, path: &str, procedure: &str| {
        format!("$SET INDD\"@/one\"\n{}", with_files(id, &format!("SELECT {name} ASSIGN TO '@/{path}' ORGANIZATION LINE SEQUENTIAL."), &format!("FD {name} IS EXTERNAL.\n01 F PIC X."), "01 X PIC X.", procedure))
    };
    let read = |name: &str| format!("OPEN INPUT {name}. ACCEPT X. READ {name}. DISPLAY X F. ACCEPT X. DISPLAY X. CLOSE {name}. STOP RUN.");
    let mapped = "DISPLAY 'dd_SYSIN' UPON ENVIRONMENT-NAME. DISPLAY '@/other' UPON ENVIRONMENT-VALUE. ACCEPT X. DISPLAY X. STOP RUN.";
    let files: [(&str, &[u8]); 4] = [("lines", b"abcd\n\nhi"), ("fixed", b"abcdefghij"), ("one", b"1\n2\n"), ("other", b"9\n")];
    let groups = [
        vec![with("ENDLINE", "INDD\"@/lines 4 L\"", three)],
        vec![select("SAMEPATH", "G", "one", &read("G"))],
        vec![select("SAMENAME", "ONE", "other", &read("ONE"))],
        vec![with("MAPPED", "INDD", mapped)],
    ];
    on_unix(|| {
        check_groups_by("mf-indd-more", &groups, &files, Dialect::MicroFocus);
        let longer = with("LONGER", "INDD\"@/in 4 L\"", three);
        stop_alike("mf-indd-longer", &[longer], &[("in", b"ab\nabcdefg\n")], "with a line which is longer than the record");
        // A part record at the end is no end of the file (RT018, emrunt of Server Express 2.0).
        stop_alike("mf-indd-part", &[with("ENDFIX", "INDD\"@/fixed 4 R\"", three)], &files, "failed with the status 9/018");
        for value in ["72", "80 R"] {
            let programs = [with("ONECALLS", "INDD\"one\"", "ACCEPT X. CALL 'ONEHASIT'. STOP RUN."), with("ONEHASIT", &format!("INDD\"one {value}\""), "ACCEPT X. EXIT PROGRAM.")];
            not_translated(&programs, "not supported in Java: the EXTERNAL file one, as its description is not the same in all programs");
        }
        stop_alike("mf-indd-locked", &[select("LOCKED", "G", "one", "OPEN OUTPUT G. ACCEPT X. STOP RUN.")], &files, "9/065");
    });
    // The names in the environment.
    let folder = named_there(format!("mf-indd-env-there-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cards"), "7\n").unwrap();
    let program = with("BYNAME", "INDD", "ACCEPT X. IF X NOT = '7' MOVE 1 TO RETURN-CODE. STOP RUN.");
    for name in ["dd_SYSIN", "DD_SYSIN", "SYSIN"] {
        let ran = on_unix(|| common::java_run_with(&format!("mf-indd-env-{name}"), &[vec![program.clone()]], Dialect::MicroFocus, &[(name, folder.join("cards").to_str().unwrap())]));
        assert!(ran.0 && ran.1.is_empty(), "{name}: {ran:?}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// The file of OUTDD (HRCDRHCDIR4Z) in Java, further cases of design/cases/mf-outdd.tsv: another length in a called program (HRLHLHPDF409), one
/// without OUTDD, the name mapped by the program at the first DISPLAY (BKFHFHNAMEU002), a file with a SELECT on the same path which is open for OUTPUT
/// (BKFHFHSHAFS012), and INDD with it, with two names and with one.
#[test]
fn other_files_and_names_with_outdd_hrcdrhcdir4z_hrlhlhpdf409_bkfhfhshafs012_bkfhfhnameu002() {
    let with = |name: &str, set: &str, procedure: &str| format!("$SET {set}\n{}", source(name, "01 X PIC X.", procedure));
    let set = |path: &str| format!("DISPLAY 'dd_SYSOUT' UPON ENVIRONMENT-NAME. DISPLAY '@/{path}' UPON ENVIRONMENT-VALUE.");
    let files: [(&str, &[u8]); 2] = [("in", b"a\nb\n"), ("one", b"a\nb\n")];
    let groups = [
        vec![with("HASOUT", "OUTDD\"@/list\"", "DISPLAY 'P1'. CALL 'HASNONE'. DISPLAY 'P2'. STOP RUN."), with("HASNONE", "NOOUTDD", "DISPLAY 'S'. EXIT PROGRAM.")],
        vec![with("MAPSOUT", "OUTDD", &format!("{} DISPLAY 'zero'. {} DISPLAY 'one'. STOP RUN.", set("mapped"), set("unused")))],
        vec![with("COPIES", "INDD\"@/in\" OUTDD\"@/out\"", "ACCEPT X. DISPLAY X. ACCEPT X. DISPLAY X. STOP RUN.")],
    ];
    on_unix(|| {
        check_groups_by("mf-outdd-more", &groups, &files, Dialect::MicroFocus);
        let programs = [with("OUTCALLS", "OUTDD\"list\"", "DISPLAY 'P'. CALL 'OUTHASIT'. STOP RUN."), with("OUTHASIT", "OUTDD\"list 80\"", "DISPLAY 'S'. EXIT PROGRAM.")];
        not_translated(&programs, "not supported in Java: the EXTERNAL file list, as its description is not the same in all programs");
        let select = with_files("OUTLOCK", "SELECT G ASSIGN TO '@/list' ORGANIZATION LINE SEQUENTIAL.", "FD G.\n01 F PIC X.", "01 X PIC X.", "OPEN OUTPUT G. DISPLAY 'X'. STOP RUN.");
        stop_alike("mf-outdd-locked", &[format!("$SET OUTDD\"@/list\"\n{select}")], &[], "9/065");
        stop_alike("mf-outdd-one-name", &[with("ONENAME", "INDD\"@/one\" OUTDD\"@/one\"", "ACCEPT X. DISPLAY X. STOP RUN.")], &files, "9/065");
    });
    let folder = named_there(format!("mf-outdd-env-there-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["dd_SYSOUT", "DD_SYSOUT", "SYSOUT"] {
        let list = folder.join(name);
        let ran = on_unix(|| common::java_run_with(&format!("mf-outdd-env-{name}"), &[vec![with("TONAME", "OUTDD", "DISPLAY 'one'. STOP RUN.")]], Dialect::MicroFocus, &[(name, list.to_str().unwrap())]));
        assert!(ran.0 && ran.1.is_empty(), "{name}: {ran:?}");
        assert_eq!(std::fs::read(&list).unwrap(), b"one\n", "{name}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// Two runs at once in Java: both read all of the file of INDD (HRCDRHCDIR3O), and the second cannot write the file of OUTDD, which the first has
/// open (BKFHFHSHAFS012), with SHARE-OUTDD too, which is for the threads of one run (HRCDRHCDIR82).
#[test]
fn two_runs_at_once_with_indd_and_outdd_bkfhfhshafs012_hrcdrhcdir82() {
    for (n, set) in ["", " SHARE-OUTDD"].into_iter().enumerate() {
        let folder = named_there(format!("mf-two-runs-{n}-there-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("in"), "1\n2\n").unwrap();
        let there = folder.display().to_string().replace('\\', "/");
        let first = format!(
            "$SET INDD\"{there}/in\" OUTDD\"{there}/list\"{set}\n{}",
            with_files("FIRSTRUN", &format!("SELECT READY ASSIGN TO '{there}/ready' ORGANIZATION LINE SEQUENTIAL.\nSELECT GO-ON ASSIGN TO '{there}/go' ORGANIZATION LINE SEQUENTIAL FILE STATUS S."), "FD READY.\n01 R PIC X.\nFD GO-ON.\n01 G PIC X.", "01 X PIC X.\n01 S PIC XX.\n01 T PIC XX.",
                "ACCEPT X. DISPLAY X. OPEN OUTPUT READY. CLOSE READY. PERFORM WITH TEST AFTER UNTIL T = '00' OPEN INPUT GO-ON MOVE S TO T CLOSE GO-ON END-PERFORM. ACCEPT X. DISPLAY X. STOP RUN.")
        );
        let reads = format!("$SET INDD\"{there}/in\"\n{}", source("READSTOO", "01 X PIC X.", "ACCEPT X. IF X NOT = '1' MOVE 1 TO RETURN-CODE. ACCEPT X. IF X NOT = '2' MOVE 2 TO RETURN-CODE. STOP RUN."));
        let writes = format!("$SET OUTDD\"{there}/list\"{set}\n{}", source("WRITETOO", "01 X PIC X.", "DISPLAY 'other'. STOP RUN."));
        let run = |what: &str, program: &str| on_unix(|| common::java_run_with(&format!("mf-two-runs-{n}-{what}"), &[vec![program.to_string()]], Dialect::MicroFocus, &[]));
        std::thread::scope(|threads| {
            let one = threads.spawn(|| run("first", &first));
            while !folder.join("ready").exists() && !one.is_finished() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let others = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (run("reads", &reads), run("writes", &writes))));
            // Also after a failure, so that the first run ends.
            std::fs::write(folder.join("go"), "").unwrap();
            let one = one.join().unwrap();
            let (reads, writes) = others.unwrap();
            assert!(one.0 && one.1.is_empty(), "{one:?}");
            assert!(reads.0 && reads.1.is_empty(), "{reads:?}");
            assert!(writes.1.contains("9/065"), "{writes:?}");
        });
        assert_eq!(std::fs::read(folder.join("list")).unwrap(), b"1\n2\n");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

/// What is longer than a record of the files of INDD and OUTDD is dropped in Object COBOL 4.1 (cyadir, SYSIN), and from Net Express 3.0 and Server
/// Express 2.0 on goes on in the next line (HRLHLHPDF80D) or stops the ACCEPT: Java as the interpreter.
#[test]
fn longer_records_of_indd_and_outdd_by_release_cyadir_hrlhlhpdf80d() {
    let program = |id: &str, procedure: &str| format!("$SET INDD\"@/in 4 L\" OUTDD\"@/list 10 L\"\n{}", source(id, "01 R PIC X(4).\n01 L PIC X(6).", procedure));
    let written = "DISPLAY 'abcdefgh' 'ijklmn'. DISPLAY 'opqrstuv' WITH NO ADVANCING. DISPLAY 'wxyz'. DISPLAY '1234567890'. STOP RUN.";
    let read = "ACCEPT R. DISPLAY '<' R '>' UPON CONSOLE. ACCEPT R. DISPLAY '<' R '>' UPON CONSOLE. ACCEPT L. DISPLAY '<' L '>' UPON CONSOLE. STOP RUN.";
    let files: [(&str, &[u8]); 1] = [("in", b"abcdefg\nh\tij\nklmnop\nqrstuv")];
    for (n, syntax) in ["MF:OC-4.1", "MF:NE-3.0", "MF:SX-2.0", "MF:VC-12.0"].into_iter().enumerate() {
        on_unix_at(syntax, "refuse", || check_groups_by(&format!("mf-longer-{n}"), &[vec![program("WRITES", written)], vec![program("READS", read)]], &files, Dialect::MicroFocus));
    }
    // COBOL 3.2 and the levels before it have neither (system-reference-2-44 of COBOL for UNIX, MPE/iX 5.0).
    for syntax in ["MF:COBOL-3.2", "MF:LEVEL-9"] {
        let errors = on_unix_at(syntax, "refuse", || translated_together(&[program("WRITES", written)], Dialect::MicroFocus).map(|_| ()).unwrap_err());
        for name in ["INDD", "OUTDD"] {
            assert!(errors.iter().any(|e| e.contains(&format!("the option {name}")) && e.contains("which came with Object COBOL 4.1")), "{syntax}: {errors:?}");
        }
    }
}

/// UDI079 after a run-time error: Java tells the text which no DISPLAY ended and is not written (HRCDRHCDIR4Z), before the error, as the interpreter; with
/// `unguaranteed` it is a last line.
#[test]
fn an_unended_line_before_an_error_hrcdrhcdir4z_udi079() {
    let text = format!("$SET OUTDD\"@/list\"\n{}", source("BREAKS", "01 X PIC X.", "DISPLAY 'one'. DISPLAY 'two' WITH NO ADVANCING. CALL 'NOWHERE'. STOP RUN."));
    let lost = "of OUTDD (HRCDRHCDIR4Z), whose text \"two\" is not written (UDI079 ";
    for (n, level, is_told) in [(0, "refuse", true), (1, "measured", true), (2, "UDI079=unguaranteed", false)] {
        on_unix_at("MF:VC-12.0", level, || {
            check_groups_by(&format!("mf-outdd-breaks-{n}"), &[vec![text.clone()]], &[], Dialect::MicroFocus);
            let folder = named_there(format!("mf-outdd-breaks-{n}-there-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let program = text.replace('@', &folder.display().to_string().replace('\\', "/"));
            let told = common::java_failures(&format!("mf-outdd-breaks-told-{n}"), &[vec![program]], Dialect::MicroFocus);
            assert_eq!(told.contains(lost), is_told, "{level}: {told}");
            assert!(told.contains("NOWHERE") && told.find(lost) < told.find("NOWHERE"), "{level}: {told}");
            let _ = std::fs::remove_dir_all(&folder);
        });
    }
}

/// Java refuses with INDD and OUTDD what the interpreter refuses before anything runs: pointers and references to objects (HRCDRHCDIR3O), and an EXIT
/// PROGRAM with RM, as no page tells whether it closes external files.
#[test]
fn refused_with_indd_and_outdd_hrcdrhcdir3o_hrcdrhcdir4z() {
    let refused = |set: &str, data: &str, procedure: &str, why: &str| {
        let errors = translated_together(&[format!("$SET {set}\n{}", source("REFUSES", data, procedure))], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    };
    for (usage, why) in [
        ("USAGE POINTER", "P is a pointer, and cannot be used here"),
        ("USAGE PROCEDURE-POINTER", "P is a pointer, and cannot be used here"),
        ("USAGE OBJECT REFERENCE", "P is an object reference, which only SET, INVOKE and conditions can have"),
        ("PIC 1(4) BIT", "not supported: P here, as it has USAGE BIT (HRLHLHPDF40Q)"),
    ] {
        refused("INDD\"in\"", &format!("01 P {usage}."), "ACCEPT P. STOP RUN.", why);
    }
    for (set, statement) in [("RM INDD\"in\"", "ACCEPT X"), ("RM OUTDD\"out\"", "DISPLAY X UPON SYSOUT")] {
        refused(set, "01 X PIC X.", &format!("{statement}. EXIT PROGRAM."), "not supported: EXIT PROGRAM with RM in a program whose ACCEPT or DISPLAY uses the file of INDD or OUTDD");
    }
}

/// READY TRACE, RESET TRACE and ENTER with their full stop alone on a line end the IF before them: Micro Focus (HRLHLHDEBU08, HRLHLHDEBU09,
/// HRLHLHPDF901; nothing is done with NOTRACE, HRCDRHCDIR71) and IBM (Enterprise COBOL 6.4 Language Reference, pp. 698 and 699). With TRACE they
/// are refused. The sources are read by the dialect, as the command does, which `check_groups` does not.
#[test]
fn trace_and_enter_on_a_line_of_their_own_hrlhlhdebu08_hrlhlhdebu09_hrlhlhpdf901_hrcdrhcdir71() {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    let read_as = |name: &str, dialect: Dialect, format: SourceFormat, text: &str, line: &str| {
        let config = ParserConfig { format, executing: true, dialect: cobaltite_parser::Dialect::from_name(name), ..Default::default() };
        let read = CobolParser::new(config).unwrap().parse_string(text);
        assert!(read.valid, "{name} {line}: {:?}", read.errors);
        let model = cobaltite_semantics::analyze(&read.tree.unwrap(), cobaltite_semantics::Options::of(dialect));
        cobaltite_java::translate(&[&model], common::options()).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let program = |line: &str| source("TRACELINE", "01 U PIC 9 VALUE 7.", &format!("    IF U = 1\n    DISPLAY 'IN'\n    {line}\n    DISPLAY 'OUT'.\n    STOP RUN."));
    let translated = |name: &str, dialect: Dialect, set: &str, line: &str| read_as(name, dialect, SourceFormat::FREE, &(set.to_string() + &program(line)), line);
    // GnuCOBOL as measured with cobc 3.2, which has no ENTER.
    for (name, dialect, lines) in [("MF", Dialect::MicroFocus, 3), ("IBM", Dialect::Ibm, 3), ("GC", Dialect::GnuCobol, 2)] {
        for line in &["READY TRACE.", "RESET TRACE.", "ENTER COBOL."][..lines] {
            let classes = translated(name, dialect, "", line).unwrap_or_else(|e| panic!("{name} {line}: {e:?}"));
            assert_eq!(common::java_displayed("mf-trace-lines", &classes), "OUT\n", "{name} {line}");
        }
        // The header behind a tab, and over two lines.
        let split = program("READY TRACE.").replacen("PROCEDURE DIVISION.", "PROCEDURE\n    DIVISION.", 1);
        for (margin, text) in [("\t", program("READY TRACE.")), ("       ", split)] {
            let text: String = text.lines().map(|l| format!("{margin}{l}\n")).collect();
            let classes = read_as(name, dialect, SourceFormat::FIXED, &text, "READY TRACE.").unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(common::java_displayed("mf-trace-lines", &classes), "OUT\n", "{name} {text}");
        }
    }
    for line in ["READY TRACE.", "RESET TRACE."] {
        let errors = translated("MF", Dialect::MicroFocus, "$SET TRACE\n", line).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported: {}", line.trim_end_matches('.')))), "{line}: {errors:?}");
    }
}

/// Control literals (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0), hexadecimal literals with an odd number of digits
/// (HRLHLHCLANU014F001) and `< >` (fhfsha of Object COBOL 4.1.20).
#[test]
fn literals_8kfo6_dgq24rhrnihkkfrg_hrlhlhclanu014f001_fhfsha() {
    let data = "01 X1 PIC X(32).\n01 T PIC X(8) VALUE C\"\\ta\\\"b\\'\".\n01 F PIC X(4) VALUE x\"14142\".\n78 K VALUE LENGTH OF c\"\\n\\\\\".\n01 N PIC 9 VALUE 3.";
    let procedure = "DISPLAY c\"\\nAfter \\t\\tnew x\\bline\\\\\". MOVE c\"\\nAfter \\t\\tnew x\\bline\\\\\" TO X1. DISPLAY X1 '|' T '|' F '|' K. \
                     MOVE \"bmp\" & x\"0\" TO F. IF F(4:1) = LOW-VALUE DISPLAY 'null' END-IF. IF N < > 0 DISPLAY 'ne' END-IF. IF N < > 3 DISPLAY 'wrong' END-IF. STOP RUN.";
    check("mf-literals", data, procedure);
}

/// An alphanumeric literal without a character is one space (message 1010, emsynt of Server Express 4.0 SP2; COBCH1178, son1742953227627).
#[test]
fn literals_without_a_character_son1742953227627() {
    check("mf-empty-literals", r#"01 X PIC X(3) VALUE "".
01 V PIC X(3) VALUE ALL "".
01 T PIC X(5) VALUE "abcab".
78 K VALUE LENGTH OF "".
78 L VALUE LENGTH OF c"".
78 M VALUE "a" & "" & "b".
"#, r#"DISPLAY "[" "" "|" c"" "|" '' "|" X "|" V "|" M "]"
MOVE "" TO T(2:1) DISPLAY "[" T "]"
MOVE c"" TO X IF X = "" AND X = SPACES DISPLAY "same" END-IF
MOVE "abcab" TO T INSPECT T REPLACING ALL "b" BY "" DISPLAY "[" T "]"
MOVE SPACES TO T STRING "x" "" "y" DELIMITED BY SIZE INTO T DISPLAY "[" T "]"
DISPLAY K L.
STOP RUN."#);
}

/// [MF] CHAIN is refused in Java with its message, and the lowering errors of the other sources are still told.
#[test]
fn chain_refusal_keeps_lowering_errors_of_other_sources() {
    let chain = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CHAIN \"S\".\nEND PROGRAM M.\n".to_string();
    let bad = "identification division.\nprogram-id. G.\ndata division.\nlinkage section.\n01 A PIC S9(4).\nprocedure division giving A.\n    GOBACK.\nend program G.\n".to_string();
    let errors = translated_together(&[chain, bad], Dialect::MicroFocus).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported in Java: CHAIN is not executed yet")), "{errors:?}");
    assert!(errors.iter().any(|e| e.to_lowercase().contains("not supported: procedure division giving a.")), "{errors:?}");
}

/// A word which only ASSIGN has at 9.0 in Java: the message says that the compiler makes an item of PIC X(255) which
/// the program must set before OPEN, the ways out run at 9.0, and other releases keep the old text (UFI027;
/// eci1743705375553, HRLHLHPDF209; RAD-123, RAD-125 to RAD-131).
#[test]
fn a_word_which_only_assign_has_at_9_0_says_pic_x_255_eci1743705375553_hrlhlhpdf209() {
    let program = printer_program("", &[("DATAF", "ASSIGN TO ONLY-HERE ORGANIZATION LINE SEQUENTIAL")]);
    let of = |syntax: &str, level: Option<&str>| {
        let mut rules = unix_rules(level);
        rules.syntax = Some(syntax.to_string());
        rules
    };
    let text = "not supported: a file assigned to ONLY-HERE, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal \"ONLY-HERE\" in place of the word, declare ONLY-HERE and move the name to it before OPEN, or write EXTERNAL before ONLY-HERE (HRLHLHPDF209)";
    for syntax in ["MF:VC-9.0", "MF:LEVEL-22"] {
        for level in [None, Some("UFI027=measured")] {
            let errors = common::with_rules(of(syntax, level), || translated_together(&[program.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.starts_with(text) && e.contains("(UFI027 unspecified.files.assigned-word-only, unknown:")), "{syntax} {level:?}: {errors:?}");
        }
        common::with_rules(of(syntax, Some("UFI027=unguaranteed")), || check_groups_by(&format!("mf-assign-only-9-{}", syntax.replace(':', "-")), &[vec![program.clone()]], &[], Dialect::MicroFocus));
        cobaltite_rules::unspecified::take_reached();
    }
    // RAD-130: the other releases which refuse UFI027 keep the old text.
    for syntax in ["MF:VC-8.0", "MF:VC-10.0", "MF:VC-12.0"] {
        let errors = common::with_rules(of(syntax, None), || translated_together(&[program.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: a file assigned to ONLY-HERE, ") && e.contains("so that it never gets the name of a file") && e.contains("(UFI027 unspecified.files.assigned-word-only, unknown:")), "{syntax}: {errors:?}");
    }
    // RAD-125 to RAD-128: the literal, the declared item, EXTERNAL and $SET ASSIGN"EXTERNAL" at 9.0.
    let files = "FD DATAF.\n01 R PIC X(4).";
    let status = "01 S PIC XX.";
    let procedure = "DISPLAY 'COBDATA' UPON ENVIRONMENT-NAME DISPLAY '@' UPON ENVIRONMENT-VALUE OPEN OUTPUT DATAF MOVE 'AB' TO R WRITE R CLOSE DATAF DISPLAY 'STATUS ' S STOP RUN.";
    let ways = [
        with_files("MF9A", "SELECT DATAF ASSIGN TO \"MYFILE\" ORGANIZATION LINE SEQUENTIAL FILE STATUS S.", files, status, procedure),
        with_files("MF9B", "SELECT DATAF ASSIGN TO MYFILE ORGANIZATION LINE SEQUENTIAL FILE STATUS S.", files, "01 MYFILE PIC X(255).\n01 S PIC XX.", &procedure.replace("OPEN OUTPUT", "MOVE \"MYFILE\" TO MYFILE OPEN OUTPUT")),
        with_files("MF9C", "SELECT DATAF ASSIGN TO EXTERNAL MYFILE ORGANIZATION LINE SEQUENTIAL FILE STATUS S.", files, status, procedure),
        format!("$SET ASSIGN\"EXTERNAL\"\n{}", with_files("MF9D", "SELECT DATAF ASSIGN TO MYFILE ORGANIZATION LINE SEQUENTIAL FILE STATUS S.", files, status, procedure)),
    ];
    for (i, way) in ways.into_iter().enumerate() {
        common::with_rules(of("MF:VC-9.0", None), || check_groups_by(&format!("mf-assign-ways-9-{i}"), &[vec![way]], &[], Dialect::MicroFocus));
    }
}

/// `::` on pointers below 10.0 in Java: the message of text 5 names What's New 9.0, and at 10.0 the program prints AB
/// (GUID-66AAEFB6; RAD-132 to RAD-136).
#[test]
fn pointer_dereferencing_message_at_9_0_guid_66aaefb6() {
    let reason = "pointer dereferencing came with 10.0, level 23 (Cumulative Changes 12.0, p. 32); What's New 9.0 (GUID-66AAEFB6) names :: as a qualifier for data names and when dereferencing pointers, but no page of 9.0 gives its form";
    let of = |syntax: &str| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.syntax = Some(syntax.to_string());
        rules
    };
    let data = "01 T1 TYPEDEF.\n05 C1 PIC X(8).\n01 P1 POINTER T1.\n01 G1 T1.";
    let program = source("PTR9", data, "SET P1 TO ADDRESS OF G1 MOVE \"AB\" TO P1::C1 DISPLAY P1::C1 STOP RUN.");
    for syntax in ["MF:VC-9.0", "MF:VC-8.0", "MF:LEVEL-21", "MF:VC-2.3-U2"] {
        let errors = common::with_rules(of(syntax), || translated_together(&[program.clone()], Dialect::MicroFocus)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == &format!("P1::C1: {reason}")), "{syntax}: {errors:?}");
    }
    // At 10.0 Java translates and runs it, as the interpreter does.
    common::with_rules(of("MF:VC-10.0"), || check_groups_by("mf-ptr-9-0", &[vec![program.clone()]], &[], Dialect::MicroFocus));
}
