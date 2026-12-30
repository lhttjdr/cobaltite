//! Binary items whose bytes hold more than their PICTURE, put there without a number being stored: by REDEFINES, a
//! MOVE to their group, READ, or a program which describes them otherwise (T0650). TRUNC of Micro Focus
//! (HRCDRHCDIR73) and TRUNC(STD) of IBM cut what is stored, not what is read: `cobaltite run` reads all the bytes, and
//! so has Java to.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, interpreted_by, java_failures, source, translated, translated_together, with_files};

const ALL: [(Dialect, &str); 3] = [(Dialect::Ibm, "ibm"), (Dialect::MicroFocus, "mf"), (Dialect::GnuCobol, "gc")];

/// Checks that Java does what the interpreter does, and that both do this.
fn check(what: &str, program: &[String], dialect: Dialect, expected: &str) {
    assert_eq!(interpreted_by(program, dialect), expected, "{what}");
    check_groups_by(what, &[program.to_vec()], &[], dialect);
}

/// Numbers as `E PIC -(17)9` shows them.
fn lines(numbers: &[i64]) -> String {
    numbers.iter().map(|n| format!("{n:>18}\n")).collect()
}

fn subprogram(name: &str, data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING {using}.\n{procedure}\n"
    )
}

/// REDEFINES and a MOVE to the group: read with all the bytes, cut to the PICTURE when it is stored in COMP.
#[test]
fn redefined_and_in_a_group_hrcdrhcdir73() {
    let data = "01 A PIC 9(9) COMP VALUE 0.\n01 AX REDEFINES A PIC X(4).\n01 G.\n 05 S PIC S9(9) COMP.\n 05 H PIC 9(4) COMP.\n 05 T PIC S9(4) COMP OCCURS 2.\n\
                01 B PIC 9(9) COMP VALUE 0.\n01 D PIC 9(9) VALUE 0.\n01 E PIC -(17)9.";
    let procedure = "MOVE HIGH-VALUES TO AX MOVE A TO E DISPLAY E. MULTIPLY A BY 2 GIVING E DISPLAY E. COMPUTE E = A - 1 DISPLAY E.\n\
                     MOVE A TO B MOVE B TO E DISPLAY E. MOVE A TO D MOVE D TO E DISPLAY E.\n\
                     IF A > 999999999 DISPLAY 'LARGE' END-IF. IF A > B DISPLAY 'ABOVE' END-IF.\n\
                     MOVE HIGH-VALUES TO G. MOVE S TO E DISPLAY E. MOVE H TO E DISPLAY E. MOVE T(2) TO E DISPLAY E.\n\
                     ADD 1 H GIVING E DISPLAY E. ADD 1 TO H ON SIZE ERROR DISPLAY 'SE' END-ADD. MOVE H TO E DISPLAY E.\n\
                     MOVE X'7FFFFFFF' TO AX ADD 1 A GIVING E DISPLAY E.\n\
                     MOVE 7 TO A H MOVE A TO E DISPLAY E MOVE H TO E DISPLAY E. STOP RUN.";
    let expected = [
        lines(&[4294967295, 8589934590, 4294967294, 294967295, 294967295]),
        "LARGE\nABOVE\n".into(),
        lines(&[-1, 65535, -1, 65536]),
        "SE\n".into(),
        lines(&[65535, 2147483648, 7, 7]),
    ];
    for (dialect, by) in ALL {
        check(&format!("filled-redefines-{by}"), &[source("FILLED", data, procedure)], dialect, &expected.concat());
    }
}

/// What DISPLAY and a MOVE to characters show of them (for Micro Focus the MOVE is the point UAR013: NUM-293 of
/// design/cases/move-arithmetic.tsv), and 8 bytes without a sign, which are more than a `long`.
#[test]
fn shown_and_in_eight_bytes_hrcdrhcdir73() {
    let data = "01 A PIC 9(9) COMP VALUE 0.\n01 AX REDEFINES A PIC X(4).\n01 H PIC S9(4) COMP VALUE 0.\n01 HX REDEFINES H PIC X(2).\n\
                01 V PIC 9(2)V99 COMP VALUE 0.\n01 VX REDEFINES V PIC X(2).\n\
                01 L PIC 9(18) COMP VALUE 0.\n01 LX REDEFINES L PIC X(8).\n01 X PIC X(20).\n01 E PIC -(17)9.";
    let procedure = "MOVE HIGH-VALUES TO AX LX. MOVE X'7FFF' TO HX VX. DISPLAY A. DISPLAY H. DISPLAY V. DISPLAY L.@MOVE@\n\
                     MOVE X'8000' TO HX. DISPLAY H. IF L > 999999999999999999 DISPLAY 'LARGE' END-IF.\n\
                     COMPUTE E = L / 1000 DISPLAY E. MOVE L TO E DISPLAY E. MOVE 5 TO L DISPLAY L. STOP RUN.";
    for (dialect, by) in ALL {
        let moved = if by == "mf" { "" } else { " MOVE A TO X DISPLAY X." };
        let program = vec![source("SHOWN", data, &procedure.replace("@MOVE@", moved))];
        assert!(interpreted_by(&program, dialect).contains(&("LARGE\n".to_string() + &lines(&[18446744073709551]))), "{by}");
        check_groups_by(&format!("filled-shown-{by}"), &[program], &[], dialect);
    }
}

/// A record which is read, by the program itself and by one in it.
#[test]
fn read_from_a_file_hrcdrhcdir73() {
    let select = "SELECT F ASSIGN TO '@/f' ORGANIZATION SEQUENTIAL.\nSELECT O ASSIGN TO '@/f' ORGANIZATION SEQUENTIAL.";
    let files = "FD O.\n01 OX PIC X(6).\nFD F GLOBAL.\n01 R.\n 05 N PIC 9(9) COMP.\n 05 H PIC 9(4) COMP.";
    let fill = "OPEN OUTPUT O MOVE HIGH-VALUES TO OX WRITE OX CLOSE O. OPEN INPUT F.";
    let show = "MOVE N TO E DISPLAY E. ADD 1 H GIVING E DISPLAY E. CLOSE F. STOP RUN.";
    let data = "01 E PIC -(17)9.";
    let alone = with_files("READS", select, files, data, &format!("{fill} READ F. {show}"));
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\nREAD F. GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM OUTER.\n";
    let nested = with_files("OUTER", select, files, data, &format!("{fill} CALL 'INNER'. {show}")) + "\n" + inner;
    for (dialect, by) in ALL {
        check_groups_by(&format!("filled-read-{by}"), &[vec![alone.clone()], vec![nested.clone()]], &[], dialect);
    }
}

/// The LINKAGE SECTION, whose bytes the caller describes otherwise, and an item given BY REFERENCE to a program which
/// describes it otherwise; the same description on both sides, where one item is filled.
#[test]
fn passed_to_a_program_hrcdrhcdir73() {
    let main = source(
        "CALLER",
        "01 G PIC X(4).\n01 N PIC 9(9) COMP VALUE 1.\n01 M PIC 9(9) COMP VALUE 1.\n01 MX REDEFINES M PIC X(4).\n01 E PIC -(17)9.",
        "MOVE HIGH-VALUES TO G CALL 'SHOWS' USING G.\n\
         CALL 'FILLS' USING N MOVE N TO E DISPLAY E.\n\
         MOVE HIGH-VALUES TO MX CALL 'SHOWS' USING M. MOVE M TO E DISPLAY E.\n\
         CALL 'SHOWS' USING BY CONTENT N. MOVE N TO E DISPLAY E. MOVE 3 TO N CALL 'SHOWS' USING N. MOVE N TO E DISPLAY E. STOP RUN.",
    );
    let shows = subprogram("SHOWS", "01 E PIC -(17)9.", "01 P PIC 9(9) COMP.", "P", "MOVE P TO E DISPLAY E. SUBTRACT 1 FROM P GIVING E DISPLAY E. MOVE 2 TO P. GOBACK.");
    let fills = subprogram("FILLS", "", "01 P PIC X(4).", "P", "MOVE HIGH-VALUES TO P. GOBACK.");
    let expected = lines(&[4294967295, 4294967294, 4294967295, 4294967295, 4294967294, 2, 4294967295, 4294967294, 4294967295, 3, 2, 2]);
    for (dialect, by) in ALL {
        check(&format!("filled-passed-{by}"), &[main.clone(), shows.clone(), fills.clone()], dialect, &expected);
    }
}

/// RENAMES, an EXTERNAL record which another program describes otherwise, where a pointer says, and what RETURNING gives.
#[test]
fn filled_in_other_ways_hrcdrhcdir73() {
    let renamed = source(
        "RENAMED",
        "01 G.\n 05 N PIC 9(9) COMP.\n 05 M PIC 9(9) COMP.\n 66 BOTH RENAMES N THRU M.\n01 E PIC -(17)9.",
        "MOVE HIGH-VALUES TO BOTH. MOVE N TO E DISPLAY E. ADD 1 M GIVING E DISPLAY E. STOP RUN.",
    );
    let shares = source("SHARES", "01 SHARED EXTERNAL.\n 05 N PIC 9(9) COMP.\n01 E PIC -(17)9.", "MOVE 1 TO N CALL 'SETS'. MOVE N TO E DISPLAY E. STOP RUN.");
    let sets = source("SETS", "01 SHARED EXTERNAL.\n 05 X PIC X(4).", "MOVE HIGH-VALUES TO X. GOBACK.");
    let based = "IDENTIFICATION DIVISION.\nPROGRAM-ID. BASED.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4).\n01 E PIC -(17)9.\n\
                 LINKAGE SECTION.\n01 L.\n 05 N PIC 9(9) COMP.\nPROCEDURE DIVISION.\n\
                 MOVE HIGH-VALUES TO X SET ADDRESS OF L TO ADDRESS OF X. MOVE N TO E DISPLAY E. STOP RUN.\n";
    for (dialect, by) in ALL {
        check(&format!("filled-renames-{by}"), &[renamed.clone()], dialect, &lines(&[4294967295, 4294967296]));
        check(&format!("filled-external-{by}"), &[shares.clone(), sets.clone()], dialect, &lines(&[4294967295]));
        check(&format!("filled-based-{by}"), &[based.to_string()], dialect, &lines(&[4294967295]));
    }
    let gets = source("GETS", "01 N PIC 9(9) COMP VALUE 1.\n01 E PIC -(17)9.", "CALL 'GIVES' RETURNING N. MOVE N TO E DISPLAY E. STOP RUN.");
    // What the program called returns is stored into N as a number, and so cut to its PICTURE; here with REDEFINES in the
    // program called, or with a parameter from a program which described it otherwise.
    let returning = |linkage: &str, procedure: &str| {
        subprogram("GIVES", "", linkage, "P", procedure).replace("DIVISION USING P", "DIVISION RETURNING P")
    };
    let gives = returning("01 P PIC 9(9) COMP.\n01 PX REDEFINES P PIC X(4).", "MOVE HIGH-VALUES TO PX. GOBACK.");
    check("filled-returning", &[gets.clone(), gives], Dialect::Ibm, &lines(&[294967295]));
    let gives = returning("01 P PIC 9(9) COMP.", "CALL 'FILLS' USING P. GOBACK.");
    let fills = subprogram("FILLS", "", "01 Q PIC X(4).", "Q", "MOVE HIGH-VALUES TO Q. GOBACK.");
    check("filled-returning-field", &[gets, gives, fills], Dialect::Ibm, &lines(&[294967295]));
}

/// Micro Focus: the item of RETURNING of the program is the one of the CALL, the same storage (HRLHLHDPF602, T0661), so that
/// nothing is stored after the call and all the bytes come back, also where Java copies them.
#[test]
fn returned_in_the_same_storage_hrlhlhdpf602() {
    let gets = source("GETS", "01 N PIC 9(9) COMP VALUE 1.\n01 E PIC -(17)9.", "CALL 'GIVES' RETURNING N. MOVE N TO E DISPLAY E. STOP RUN.");
    let returning = |linkage: &str, procedure: &str| {
        subprogram("GIVES", "", linkage, "P", procedure).replace("DIVISION USING P", "DIVISION RETURNING P")
    };
    let gives = returning("01 P PIC 9(9) COMP.\n01 PX REDEFINES P PIC X(4).", "MOVE HIGH-VALUES TO PX. GOBACK.");
    check("filled-returning-mf", &[gets.clone(), gives], Dialect::MicroFocus, &lines(&[4294967295]));
    let gives = returning("01 P PIC 9(9) COMP.", "CALL 'FILLS' USING P. GOBACK.");
    let fills = subprogram("FILLS", "", "01 Q PIC X(4).", "Q", "MOVE HIGH-VALUES TO Q. GOBACK.");
    check("filled-returning-field-mf", &[gets, gives, fills], Dialect::MicroFocus, &lines(&[4294967295]));
}

/// Micro Focus: an item without a VALUE has spaces (HRCDRHCDIR2L), which can be more than its PICTURE until it is set.
#[test]
fn without_a_value_hrcdrhcdir2l() {
    let data = "01 N PIC 9(8) COMP.\n01 M PIC 9(8) COMP.\n01 L PIC 9(18) COMP.\n01 E PIC -(17)9.";
    let procedure = "ADD 1 N GIVING E DISPLAY E. MOVE N TO M MOVE M TO E DISPLAY E. COMPUTE E = L / 1000 DISPLAY E. MOVE 4 TO N L ADD N L GIVING E DISPLAY E. STOP RUN.";
    let expected = lines(&[538976289, 38976288, 2314885530818453, 8]);
    check("filled-no-value", &[source("NOVALUE", data, procedure)], Dialect::MicroFocus, &expected);
    // The VALUE of a group gives its bytes to the numbers in it.
    let data = "01 G VALUE HIGH-VALUES.\n 05 N PIC 9(9) COMP.\n01 E PIC -(17)9.";
    check("filled-group-value", &[source("GVALUE", data, "MOVE N TO E DISPLAY E. MOVE 4 TO N MOVE N TO E DISPLAY E. STOP RUN.")], Dialect::MicroFocus, &lines(&[4294967295, 4]));
}

/// IBM: an intermediate result has the digits which the PICTUREs give (Programming Guide, "Intermediate results and
/// arithmetic precision"), so that such an item can have none: a size error, or the end of the run without ON SIZE
/// ERROR. GnuCOBOL computes with any size.
#[test]
fn intermediate_results_of_filled_items() {
    let data = "01 H PIC 9(4) COMP VALUE 0.\n01 HX REDEFINES H PIC X(2).\n01 L PIC 9(18) COMP VALUE 0.\n01 LX REDEFINES L PIC X(8).\n\
                01 Q PIC 9(18) VALUE 0.\n01 R PIC 9(18) VALUE 0.\n01 E PIC -(17)9.";
    let fill = "MOVE HIGH-VALUES TO HX LX.";
    let shown = "MOVE Q TO E DISPLAY E MOVE R TO E DISPLAY E.";
    let checked = format!(
        "{fill} COMPUTE Q = (L + 1) / 1000 ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-COMPUTE. {shown}\n\
         MULTIPLY H BY H GIVING Q R ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-MULTIPLY. {shown}\n\
         MOVE 3 TO H COMPUTE Q R = H * H ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-COMPUTE. {shown} STOP RUN."
    );
    let checked = [source("CHECKED", data, &checked)];
    let ibm = ["SE\n", &lines(&[0, 0]), "SE\n", &lines(&[0, 0]), "OK\n", &lines(&[9, 9])].concat();
    let gc = ["OK\n", &lines(&[18446744073709551, 0]), "OK\n", &lines(&[4294836225, 4294836225]), "OK\n", &lines(&[9, 9])].concat();
    check("filled-size-error-ibm", &checked, Dialect::Ibm, &ibm);
    check("filled-size-error-gc", &checked, Dialect::GnuCobol, &gc);
    let unchecked = |name: &str, s: &str| [source(name, data, &format!("{fill} DISPLAY 'BEFORE'. {s}. DISPLAY 'AFTER'. {shown} STOP RUN."))];
    for (name, s) in [("ONE", "COMPUTE Q = (L + 1) / 1000"), ("SEVERAL", "MULTIPLY H BY H GIVING Q R")] {
        let program = unchecked(name, s);
        check(&format!("filled-too-large-{name}"), &program, Dialect::Ibm, "BEFORE\nFAILED");
        check_groups_by(&format!("filled-large-{name}"), &[program.to_vec()], &[], Dialect::GnuCobol);
    }
}

/// ADD, SUBTRACT and MULTIPLY without GIVING compute with the target and the value of the operands, which can be such an
/// item: by the rules of IBM the result has too many digits just as well.
#[test]
fn without_giving_intermediate_results_are_limited_too() {
    let data = "01 H PIC 9(4) COMP VALUE 0.\n01 HX REDEFINES H PIC X(2).\n01 L PIC 9(18) COMP VALUE 0.\n01 LX REDEFINES L PIC X(8).\n\
                01 A PIC 9(4) VALUE 9999.\n01 B PIC 9(18) VALUE 1.\n01 C PIC 9(8) VALUE 5.\n01 E PIC -(17)9.";
    let fill = "MOVE HIGH-VALUES TO HX LX.";
    let shown = "MOVE A TO E DISPLAY E MOVE B TO E DISPLAY E MOVE C TO E DISPLAY E.";
    for (name, s) in [("MULTIPLY", "MULTIPLY H BY A"), ("ADD", "ADD L TO B"), ("SUBTRACT", "SUBTRACT L FROM B")] {
        let program = [source(&format!("X{name}"), data, &format!("{fill} DISPLAY 'BEFORE'. {s}. {shown} STOP RUN."))];
        check(&format!("filled-no-giving-{name}"), &program, Dialect::Ibm, "BEFORE\nFAILED");
        check_groups_by(&format!("filled-no-giving-gc-{name}"), &[program.to_vec()], &[], Dialect::GnuCobol);
    }
    // A target with a size error keeps its value, and the others are stored.
    let checked = format!(
        "{fill} MULTIPLY H BY A C ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-MULTIPLY. {shown}\n\
         ADD L TO B ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-ADD. {shown}\n\
         MOVE 2 TO H L. ADD H L TO A B ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-ADD. {shown} STOP RUN."
    );
    let expected = ["SE\n", &lines(&[9999, 1, 327675]), "SE\n", &lines(&[9999, 1, 327675]), "SE\n", &lines(&[9999, 5, 327675])].concat();
    check("filled-no-giving-checked", &[source("XCHECKED", data, &checked)], Dialect::Ibm, &expected);
}

/// Functions which give an argument, or compute with it, give all of its bytes, while an intermediate result has the
/// digits of its PICTURE.
#[test]
fn functions_of_filled_items() {
    let data = "01 H PIC 9(4) COMP VALUE 0.\n01 HX REDEFINES H PIC X(2).\n01 L PIC 9(18) COMP VALUE 0.\n01 LX REDEFINES L PIC X(8).\n\
                01 T.\n 05 N PIC 9(4) COMP OCCURS 3.\n01 D PIC 9V9(11) VALUE 0.\n01 Q PIC 9(9) VALUE 0.\n01 E PIC -(17)9.";
    let fill = "MOVE HIGH-VALUES TO HX LX T.";
    let shown = |e: &str| format!("COMPUTE Q = {e} ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR MOVE Q TO E DISPLAY E END-COMPUTE.\n");
    let all = [
        ("FUNCTION ABS(H) * 3", None, Some(196605)),
        ("FUNCTION MAX(H 1) * 3", None, Some(196605)),
        ("FUNCTION MIN(H H) * 3", None, Some(196605)),
        ("FUNCTION INTEGER-PART(H) * 3", None, Some(196605)),
        // An argument which is computed has the digits of the PICTURE as well.
        ("FUNCTION MIN(H * H, 1)", None, Some(1)),
        // With one more digit there is room.
        ("FUNCTION ABS(H) + 1", Some(65536), Some(65536)),
        ("FUNCTION SUM(H H)", Some(131070), Some(131070)),
        ("FUNCTION SUM(N(ALL))", Some(196605), Some(196605)),
        ("FUNCTION RANGE(H 5)", Some(65530), Some(65530)),
        ("FUNCTION MOD(H 7)", Some(1), Some(1)),
    ];
    let statements: String = all.iter().map(|(e, _, _)| shown(e)).collect();
    let program = [source("FUNCTIONS", data, &format!("{fill} {statements} STOP RUN."))];
    let expected = |of: &dyn Fn(&(&str, Option<i64>, Option<i64>)) -> Option<i64>| all.iter().map(|a| of(a).map_or("SE\n".to_string(), |n| lines(&[n]))).collect::<String>();
    check("filled-functions-ibm", &program, Dialect::Ibm, &expected(&|a| a.1));
    check("filled-functions-gc", &program, Dialect::GnuCobol, &expected(&|a| a.2));
    let unchecked = [source("ENDS", data, &format!("{fill} DISPLAY 'BEFORE'. COMPUTE Q = FUNCTION ABS(H) * 3. DISPLAY Q. STOP RUN."))];
    check("filled-functions-unchecked", &unchecked, Dialect::Ibm, "BEFORE\nFAILED");
    // Each step of a sum has 30 digits by the rules of IBM, here 19 before the point: L has 20 when it is filled.
    for f in ["SUM", "RANGE"] {
        let steps = format!("{fill} DISPLAY 'BEFORE'. {} MOVE 5 TO L. {}", shown(&format!("FUNCTION {f}(L D)")), shown(&format!("FUNCTION {f}(L D)")));
        let checked = [source("STEPS", data, &format!("{steps} STOP RUN."))];
        check(&format!("filled-steps-{f}"), &checked, Dialect::Ibm, &format!("BEFORE\nSE\n{}", lines(&[5])));
        // The last of them are carried, "and the program continues running" (Enterprise COBOL 6.5 Programming Guide, pp. 837-840):
        // 18446744073709551615 without its first digit, of which Q has the last 9.
        let unchecked = format!("{fill} MOVE 5 TO L. COMPUTE Q = FUNCTION {f}(L D). DISPLAY Q. MOVE HIGH-VALUES TO LX. COMPUTE Q = FUNCTION {f}(L D). DISPLAY Q. STOP RUN.");
        check(&format!("filled-steps-unchecked-{f}"), &[source("STEPSEND", data, &unchecked)], Dialect::Ibm, "000000005\n709551615\n");
        // Where the run goes on after a size error, it is refused without ON SIZE ERROR (ARITHMETIC"VSC2", HRCDRHCDIR1A).
        let ignored = format!("$SET ARITHMETIC\"VSC2\"\n{}", source("STEPSMF", data, &unchecked));
        let errors = translated_together(&[ignored], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let expected = format!("FUNCTION {f} of a binary item whose bytes hold more than its PICTURE, which can have more than 19 digits before the point, without ON SIZE ERROR");
        assert!(errors.iter().any(|e| e.contains(&expected)), "{errors:?}");
        // NOT ON SIZE ERROR alone is as no phrase for Micro Focus (yaGIFm~isanvDJYFRzN45g).
        let alone = format!("COMPUTE Q = FUNCTION {f}(L D) NOT ON SIZE ERROR DISPLAY 'OK' END-COMPUTE. STOP RUN.");
        let alone = format!("$SET ARITHMETIC\"VSC2\"\n{}", source("STEPSNOT", data, &format!("{fill} {alone}")));
        let errors = translated_together(&[alone], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let expected = "NOT ON SIZE ERROR without ON SIZE ERROR, which is as without the phrase by these rules, with ALL subscripts, **, hexadecimal floating point, or SUM or RANGE of a binary item whose bytes hold more than its PICTURE";
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    }
}

/// By the rules of IBM the quotient of DIVIDE with REMAINDER carries 30 digits (Enterprise COBOL 6.5 Programming Guide, pp. 837, 839, 840;
/// Language Reference, p. 347). The Java cuts it only where the numbers can give more: 18 digits by one with 12 decimals give 30, and
/// with 13 there are 31. Not by the rules of GnuCOBOL, which have all digits. What the programs show: NUM-710 to NUM-719 of
/// `design/cases/move-arithmetic.tsv`.
#[test]
fn quotients_with_remainder_are_cut_only_where_they_can_be_too_long() {
    let data = "01 A PIC 9(18) VALUE 1.\n01 B PIC V9(12) VALUE .1.\n01 C PIC V9(13) VALUE .1.\n01 D PIC 9(3)V99 VALUE 1.\n\
                01 Q PIC 9(18).\n01 V PIC 9(9)V99.\n01 R PIC 9(9)V9(9).";
    let java = |division: &str, dialect| {
        let whole = |phrase: &str| source("CUTS", data, &format!("DIVIDE {division} REMAINDER R {phrase} END-DIVIDE. STOP RUN."));
        ["", "ON SIZE ERROR DISPLAY 'SE'"].map(|phrase| translated_together(&[whole(phrase)], dialect).unwrap().remove(0).source.matches("HexFloat.carried").count())
    };
    // The quotient, the product and the difference.
    let all = [
        ("A BY B GIVING Q", 0),
        ("A BY C GIVING Q", 3),
        ("A BY D GIVING V", 0),
        ("A BY 7 GIVING V", 0),
        ("A BY 0.0000000000001 GIVING Q", 3),
        ("A BY 5.0000000000000 GIVING Q", 2),
        ("D BY C GIVING V", 0),
    ];
    for (division, count) in all {
        assert_eq!(java(division, Dialect::Ibm), [count; 2], "{division}");
        assert_eq!(java(division, Dialect::GnuCobol), [0; 2], "{division}");
    }
}

/// ARITHMETIC"OSVS" and "VSC2" of Micro Focus (HRCDRHCDIR1A) limit intermediate results too, but a size error without ON
/// SIZE ERROR ends no run: nothing is stored.
#[test]
fn arithmetic_of_the_mainframe_stores_nothing_hrcdrhcdir1a() {
    let data = "01 H PIC 9(4) COMP VALUE 0.\n01 HX REDEFINES H PIC X(2).\n01 Q PIC 9(9) VALUE 7.\n01 R PIC 9(9) VALUE 7.\n\
                01 A PIC 9(4) VALUE 9999.\n01 C PIC 9(8) VALUE 5.\n01 Z PIC 9 VALUE 2.\n01 E PIC -(17)9.";
    let set = |arithmetic: &str, name: &str, s: &str| format!("$SET ARITHMETIC\"{arithmetic}\"\n{}", source(name, data, &format!("MOVE HIGH-VALUES TO HX. {s} STOP RUN.")));
    let osvs = |name: &str, s: &str| set("OSVS", name, s);
    let shown = "MOVE Q TO E DISPLAY E MOVE R TO E DISPLAY E.";
    let several = osvs("SEVERAL", &format!("COMPUTE Q R = H * H. {shown} COMPUTE Q R = H * H / 1000. {shown} MOVE 3 TO H. COMPUTE Q R = H * H. {shown}"));
    check("filled-osvs", &[several], Dialect::MicroFocus, &lines(&[7, 7, 7, 7, 9, 9]));
    // With one receiver the last operation stores into it, but H * H is still an intermediate result.
    let one = osvs("ONE", &format!("COMPUTE Q = H * H / 1000. {shown} MOVE 100 TO H. COMPUTE Q = H * H / 1000. {shown}"));
    check("filled-osvs-one", &[one], Dialect::MicroFocus, &lines(&[7, 7, 10, 7]));
    // A function, and stores without GIVING: H * A has 8 digits, H * C has 12.
    let others = "COMPUTE Q = FUNCTION ABS(H) * 3. MULTIPLY H BY A C.";
    let alone = "MULTIPLY H BY A.";
    let show_all = "MOVE Q TO E DISPLAY E MOVE A TO E DISPLAY E MOVE C TO E DISPLAY E.";
    let vsc2 = set("VSC2", "VSCTWO", &format!("{others} {show_all} {alone} {show_all} MOVE 2 TO H. MOVE 3 TO A. {others} {alone} {show_all}"));
    check("filled-vsc2", &[vsc2], Dialect::MicroFocus, &lines(&[7, 9999, 327675, 7, 9999, 327675, 6, 12, 655350]));
    // A division by zero is undefined and ends the run (HRCDRHCDIR1U), so it matters what comes first.
    let divide = "COMPUTE Q R = H * H / Z.";
    let divided = osvs("DIVIDED", &format!("{divide} {shown} MOVE 0 TO Z. {divide} {shown} MOVE 4 TO H. MOVE 2 TO Z. {divide} {shown} MOVE 0 TO Z. {divide} {shown}"));
    check("filled-osvs-divided", &[divided], Dialect::MicroFocus, &(lines(&[7, 7, 7, 7, 8, 8]) + "FAILED"));
    // The quotient alone: 65535 / 2 has more digits than H, 65535 / 9 has not.
    let quotient = "COMPUTE R = H / Z.";
    let quotients = osvs("QUOTIENTS", &format!("{quotient} {shown} MOVE 9 TO Z. {quotient} {shown} MOVE 0 TO Z. {quotient} {shown}"));
    check("filled-osvs-quotient", &[quotients], Dialect::MicroFocus, &(lines(&[7, 7, 7, 7281]) + "FAILED"));
}

/// In a table, in PERFORM TIMES and VARYING and in EVALUATE; GLOBAL and set by a program in this one; from RETURN; as a
/// RELATIVE KEY.
#[test]
fn in_other_statements_hrcdrhcdir73() {
    let data = "01 T.\n 05 N PIC 9(4) COMP OCCURS 3.\n01 K PIC 9(4) COMP VALUE 0.\n01 KX REDEFINES K PIC X(2).\n\
                01 W PIC 9(9) COMP VALUE 0.\n01 WX REDEFINES W PIC X(4).\n01 C PIC 9(9) VALUE 0.\n01 D PIC 9 VALUE 0.\n01 E PIC -(17)9.";
    let procedure = "MOVE HIGH-VALUES TO T. MOVE N(3) TO E DISPLAY E. ADD 1 N(2) GIVING E DISPLAY E.\n\
                     MOVE X'2711' TO KX. PERFORM K TIMES ADD 1 TO C END-PERFORM. MOVE C TO E DISPLAY E.\n\
                     PERFORM VARYING K FROM 1 BY 1 UNTIL K > 3 ADD K TO C END-PERFORM. MOVE C TO E DISPLAY E.\n\
                     MOVE X'FFFE' TO KX. PERFORM VARYING C FROM K BY 1 UNTIL C > 65536 ADD 1 TO D END-PERFORM. MOVE D TO E DISPLAY E.\n\
                     EVALUATE K WHEN 5534 DISPLAY 'CUT' WHEN 65534 DISPLAY 'ALL' WHEN OTHER DISPLAY 'OTHER' END-EVALUATE.\n\
                     MOVE HIGH-VALUES TO WX. EVALUATE W WHEN 1 DISPLAY 'ONE' WHEN 4294967295 DISPLAY 'LONG' WHEN OTHER DISPLAY 'OTHER' END-EVALUATE. STOP RUN.";
    let expected = lines(&[65535, 65536, 10001, 10007, 3]) + "ALL\nLONG\n";
    let global = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G GLOBAL.\n 05 N PIC 9(9) COMP VALUE 1.\n\
                  01 E PIC -(17)9.\nPROCEDURE DIVISION.\nCALL 'INNER'. MOVE N TO E DISPLAY E. STOP RUN.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC -(17)9.\nPROCEDURE DIVISION.\n\
                  MOVE HIGH-VALUES TO G. ADD 1 N GIVING E DISPLAY E. GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM OUTER.\n";
    let sorted = with_files(
        "SORTED",
        "SELECT W ASSIGN TO 'W'.",
        "SD W.\n01 WR.\n 05 WK PIC 9(9) COMP.",
        "01 X PIC X(4).\n01 E PIC -(17)9.",
        "MAIN-LINE.\nSORT W ASCENDING WK INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. STOP RUN.\n\
         GIVE.\nMOVE HIGH-VALUES TO X. RELEASE WR FROM X. MOVE LOW-VALUES TO X. RELEASE WR FROM X.\n\
         TAKE.\nPERFORM 2 TIMES RETURN W AT END DISPLAY 'END' NOT AT END MOVE WK TO E DISPLAY E END-RETURN END-PERFORM.",
    );
    let relative = with_files(
        "RELKEY",
        "SELECT F ASSIGN TO '@/r' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K FILE STATUS FS.",
        "FD F.\n01 R PIC X(3).",
        "01 K PIC 9(9) COMP VALUE 1.\n01 KX REDEFINES K PIC X(4).\n01 FS PIC XX.\n01 E PIC -(17)9.",
        "OPEN OUTPUT F. MOVE 'one' TO R. WRITE R. DISPLAY FS. CLOSE F. OPEN INPUT F. MOVE HIGH-VALUES TO KX.\n\
         READ F INVALID KEY DISPLAY 'NONE' FS END-READ. MOVE K TO E DISPLAY E. MOVE 1 TO K. READ F INVALID KEY DISPLAY 'NONE' FS END-READ. DISPLAY R. CLOSE F. STOP RUN.",
    );
    for (dialect, by) in ALL {
        check(&format!("filled-statements-{by}"), &[source("STATEMENTS", data, procedure)], dialect, &expected);
        check(&format!("filled-global-{by}"), &[global.to_string()], dialect, &lines(&[4294967296, 4294967295]));
        check(&format!("filled-return-{by}"), &[sorted.clone()], dialect, &lines(&[0, 4294967295]));
        let folder = std::env::temp_dir().join(format!("cobaltite-filled-relative-{by}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let ours = relative.replace('@', &folder.display().to_string().replace('\\', "/"));
        assert_eq!(interpreted_by(&[ours], dialect), format!("00\nNONE23\n{}one\n", lines(&[4294967295])), "{by}");
        std::fs::remove_dir_all(&folder).unwrap();
        check_groups_by(&format!("filled-relative-{by}"), &[vec![relative.clone()]], &[], dialect);
    }
}

/// BINARY (n) of Micro Focus has n bytes, up to 16 (HRLHLHPDF40Q): one of more than 8 is a `BigDecimal` in any case, but
/// it is cut when it is stored in an item with the same PICTURE. 16 bytes without a sign whose highest bit is set are no
/// negative number: both end the run where it is read, not where it is stored (T0655).
#[test]
fn more_than_eight_bytes_hrlhlhpdf40q() {
    let program = |name: &str, pic: &str, n: usize| {
        let data = format!("01 N PIC {pic} BINARY({n}).\n01 NX REDEFINES N PIC X({n}).\n01 M PIC {pic} BINARY({n}) VALUE 0.\n01 E PIC -(17)9.");
        source(name, &data, "MOVE HIGH-VALUES TO NX. IF N > 9999 DISPLAY 'LARGE' END-IF. MOVE N TO M. MOVE M TO E DISPLAY E. STOP RUN.")
    };
    // 4722366482869645213695
    check("filled-nine-bytes", &[program("NINE", "9(4)", 9)], Dialect::MicroFocus, &("LARGE\n".to_string() + &lines(&[3695])));
    check("filled-sixteen-bytes", &[program("SIXTEEN", "S9(4)", 16)], Dialect::MicroFocus, &lines(&[-1]));
    let filled = program("ALLBITS", "9(4)", 16);
    // COMP-5 (16) gets all its bits by a MOVE of a negative number (HRLHLHCLANU943) or by a large result.
    let data = "01 C PIC 9(9) COMP-5(16) VALUE 0.\n01 S PIC S9(4) VALUE -1.\n01 W PIC 9(38) VALUE 99999999999999999999999999999999999999.\n01 E PIC -(17)9.";
    let read = "IF C > 0 DISPLAY 'POS' ELSE DISPLAY 'NEG' END-IF.";
    let stored = |name: &str, s: &str| source(name, data, &format!("{s} DISPLAY 'STORED'. MOVE 7 TO C. ADD 1 TO C. MOVE C TO E DISPLAY E. {s} {read} STOP RUN."));
    let programs = [stored("LITERAL", "MOVE -1 TO C."), stored("ITEM", "MOVE S TO C."), stored("LARGE", "COMPUTE C = W + W.")];
    check("filled-all-bits", &[filled.clone()], Dialect::MicroFocus, "FAILED");
    for (i, p) in programs.iter().enumerate() {
        check(&format!("filled-all-bits-stored-{i}"), &[p.clone()], Dialect::MicroFocus, &format!("STORED\n{}FAILED", lines(&[8])));
    }
    let groups: Vec<Vec<String>> = std::iter::once(filled).chain(programs).map(|p| vec![p]).collect();
    let failures = java_failures("filled-all-bits-told", &groups, Dialect::MicroFocus);
    assert_eq!(failures.matches(cobaltite_runtime::HIGHEST_BIT).count(), groups.len(), "{failures}");
}

/// COMP, COMP-5 and COMP-X of 19 to 38 digits and X(9) to X(16) (HRLHLHCLANU935, HRLHLHCLANU943) in Java: MOVE, arithmetic, the
/// size error, DISPLAY and the order of the bytes as with the interpreter, and 2 ** 127 or more refused where it is read.
#[test]
fn binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943() {
    let data = "01 A PIC 9(38) COMP-X VALUE 0.\n01 B PIC 9(20) COMP-5 VALUE 0.\n01 C PIC S9(21) COMP VALUE 0.\n01 D PIC X(9) COMP-X VALUE 0.\n\
                01 F PIC S9(38) COMP-5 VALUE -99999999999999999999999999999999999999.\n01 G PIC X(9) COMP-5 VALUE 4722366482869645213695.\n\
                01 S PIC S9(19)V99 COMP-5 VALUE 0.\n01 W PIC 9(38) VALUE 12345678901234567890123456789012345678.\n01 N PIC 9(38).\n\
                01 R.\n 05 RA PIC 9(38) COMP-X.\n 05 RB PIC 9(20) COMP-5.\n 05 RC PIC S9(21) COMP.\n01 RX REDEFINES R PIC X(34).";
    let procedure = "MOVE W TO A. ADD 1 TO A. MOVE A TO N. DISPLAY N. MOVE 258 TO B. DISPLAY B. DISPLAY F. DISPLAY G. SUBTRACT 1 FROM G. MOVE G TO D. MOVE D TO N. DISPLAY N.\n\
                     MOVE 99999999999999999999 TO B. ADD 1 TO B ON SIZE ERROR DISPLAY 'SE' END-ADD. MOVE B TO N. DISPLAY N. ADD 1 TO B. MOVE B TO N. DISPLAY N.\n\
                     MOVE 99999999999999999999999999999999999999 TO A. ADD 1 TO A ON SIZE ERROR DISPLAY 'SE' END-ADD.\n\
                     MOVE 1234567890123456789012 TO C. MOVE C TO N. DISPLAY N. COMPUTE S = 12345678901234567.89 * -100. COMPUTE N = S * -1. DISPLAY N.\n\
                     MOVE 258 TO RA RB RC. IF RX(15:2) = X'0102' AND RX(17:2) = X'0201' AND RX(33:2) = X'0102' DISPLAY 'ORDER' END-IF. STOP RUN.";
    let expected = "12345678901234567890123456789012345679\n000000000000000000258\n-099999999999999999999999999999999999999\n4722366482869645213695\n\
                    00000000000000004722366482869645213694\nSE\n00000000000000000099999999999999999999\n00000000000000000100000000000000000000\nSE\n\
                    00000000000000000234567890123456789012\n00000000000000000001234567890123456789\nORDER\n";
    check("filled-long", &[source("LONG", data, procedure)], Dialect::MicroFocus, expected);

    // Without a sign in 16 bytes: stored, passed by a CALL, and refused where it is read.
    let fills = subprogram("FILLS", "", "01 P PIC X(16).", "P", "MOVE HIGH-VALUES TO P. GOBACK.");
    let mut ended = Vec::new();
    for (i, item) in ["X(16) COMP-X", "X(16) COMP-5", "9(38) COMP-X", "9(37) COMP-5", "9(38) COMP"].into_iter().enumerate() {
        let data = format!("01 C PIC {item} VALUE 0.\n01 E PIC -(17)9.");
        let taken = "ADD 5 TO C. MOVE C TO E. DISPLAY E. CALL 'FILLS' USING C. DISPLAY 'BACK'. MOVE C TO E. DISPLAY 'NOT'. STOP RUN.";
        let program = vec![source("LONGCALL", &data, taken), fills.clone()];
        check(&format!("filled-long-call-{i}"), &program, Dialect::MicroFocus, &format!("{}BACK\nFAILED", lines(&[5])));
        ended.push(program);
    }
    let failures = java_failures("filled-long-told", &ended, Dialect::MicroFocus);
    assert_eq!(failures.matches(cobaltite_runtime::HIGHEST_BIT).count(), ended.len(), "{failures}");
}

/// A CALL passes the bytes of such an item, BY REFERENCE and BY CONTENT, and gets them back: only what reads it as a number
/// ends the run (HRLHLHPDF40Q, T0655). So does a CALL with a group which has them, though no statement names them.
#[test]
fn sixteen_bytes_through_a_call_hrlhlhpdf40q() {
    let sees = subprogram("SEES", "", "01 P PIC X(16).", "P", "DISPLAY 'IN'. IF P = HIGH-VALUES DISPLAY 'ALL' END-IF. GOBACK.");
    let fills = subprogram("FILLS", "", "01 P PIC X(16).", "P", "MOVE HIGH-VALUES TO P. GOBACK.");
    let stored = "MOVE -1 TO C. CALL 'SEES' USING C. CALL 'SEES' USING BY CONTENT C. MOVE 7 TO C. CALL 'SEES' USING C. STOP RUN.";
    let given = [source("GIVES", "01 C PIC 9(9) COMP-5(16) VALUE 0.", stored), sees];
    check("filled-call-gives", &given, Dialect::MicroFocus, "IN\nALL\nIN\nALL\nIN\n");
    let mut ended = Vec::new();
    for (i, pic) in ["9(9) COMP-5(16)", "9(4) BINARY(16)"].into_iter().enumerate() {
        let data = format!("01 C PIC {pic} VALUE 0.\n01 E PIC -(17)9.");
        let taken = "CALL 'FILLS' USING C. DISPLAY 'BACK'. MOVE 5 TO C. MOVE C TO E DISPLAY E. CALL 'FILLS' USING C. MOVE C TO E. DISPLAY 'NOT'. STOP RUN.";
        let taken = vec![source("TAKES", &data, taken), fills.clone()];
        check(&format!("filled-call-takes-{i}"), &taken, Dialect::MicroFocus, &format!("BACK\n{}FAILED", lines(&[5])));
        // With the same description on both sides: the program which is called starts, and reads it.
        let reads = subprogram("READS", "01 E PIC -(17)9.", &format!("01 P PIC {pic}."), "P", "DISPLAY 'IN'. MOVE P TO E. DISPLAY E. GOBACK.");
        let read = "MOVE 6 TO C. CALL 'READS' USING C. CALL 'FILLS' USING C. CALL 'READS' USING C. DISPLAY 'NOT'. STOP RUN.";
        let read = vec![source("PASSES", &data, read), fills.clone(), reads];
        check(&format!("filled-call-passes-{i}"), &read, Dialect::MicroFocus, &format!("IN\n{}IN\nFAILED", lines(&[6])));
        ended.extend([taken, read]);
    }
    let failures = java_failures("filled-call-told", &ended, Dialect::MicroFocus);
    assert_eq!(failures.matches(cobaltite_runtime::HIGHEST_BIT).count(), ended.len(), "{failures}");

    let group = |x: &str, value: &str| format!("01 {x}G.\n 05 {x}C PIC 9(9) COMP-5(16){value}.\n 05 {x}N PIC 9(4) BINARY(16){value}.\n 05 {x}X PIC X.");
    let main = "MOVE 'a' TO GX. CALL 'GROUPS' USING GG. DISPLAY GX. CALL 'FILLG' USING GG. DISPLAY GX. CALL 'GROUPS' USING GG. DISPLAY GX. STOP RUN.";
    let groups = [
        source("MAING", &group("G", " VALUE 0"), main),
        subprogram("GROUPS", "", &group("L", ""), "LG", "DISPLAY LX. MOVE 'b' TO LX. GOBACK."),
        subprogram("FILLG", "", "01 P PIC X(33).", "P", "MOVE HIGH-VALUES TO P. MOVE 'c' TO P(33:1). GOBACK."),
    ];
    check("filled-call-groups", &groups, Dialect::MicroFocus, "a\nb\nc\nc\nb\n");
}

/// A key of SORT, an argument of a function and a subscript read the number, and so end the run (HRLHLHPDF40Q, T0655).
#[test]
fn sixteen_bytes_read_elsewhere_hrlhlhpdf40q() {
    let sorted = with_files(
        "SORTWIDE",
        "SELECT W ASSIGN TO 'W'.",
        "SD W.\n01 WR.\n 05 WK PIC 9(9) COMP-5(16).",
        "01 X PIC X(16).",
        "MAIN-LINE.\nDISPLAY 'BEFORE'. SORT W ASCENDING WK INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. STOP RUN.\n\
         GIVE.\nMOVE HIGH-VALUES TO X. RELEASE WR FROM X. MOVE LOW-VALUES TO X. RELEASE WR FROM X.\n\
         TAKE.\nDISPLAY 'NOT'. PERFORM 2 TIMES RETURN W AT END DISPLAY 'END' END-RETURN END-PERFORM.",
    );
    let data = "01 C PIC 9(9) COMP-5(16) VALUE 0.\n01 T.\n 05 X PIC X OCCURS 3 VALUE 'x'.\n01 E PIC -(17)9.";
    let read = |name: &str, s: &str| source(name, data, &format!("MOVE 2 TO C. {s} MOVE -1 TO C. DISPLAY 'BEFORE'. {s} DISPLAY 'NOT'. STOP RUN."));
    let programs = [
        (sorted, "BEFORE\nFAILED".to_string()),
        (read("FUNCTIONW", "MOVE FUNCTION MAX(C 1) TO E DISPLAY E."), format!("{}BEFORE\nFAILED", lines(&[2]))),
        (read("SUBSCRIPTW", "DISPLAY X(C)."), "x\nBEFORE\nFAILED".to_string()),
    ];
    for (i, (p, expected)) in programs.iter().enumerate() {
        check(&format!("filled-elsewhere-{i}"), &[p.clone()], Dialect::MicroFocus, expected);
    }
    let groups: Vec<Vec<String>> = programs.into_iter().map(|(p, _)| vec![p]).collect();
    let failures = java_failures("filled-elsewhere-told", &groups, Dialect::MicroFocus);
    assert_eq!(failures.matches(cobaltite_runtime::HIGHEST_BIT).count(), groups.len(), "{failures}");
}

/// INSPECT TALLYING and UNSTRING TALLYING end the run where the counter has no room: that of COMP is its PICTURE, that of
/// COMP-5 its PICTURE for Micro Focus (HRLHLHCLANU943) and its bytes for IBM.
#[test]
fn counters_which_are_full_hrlhlhclanu943() {
    let count = |name: &str, pic: &str, start: &str| {
        let data = format!("01 X PIC X(3) VALUE 'AAB'.\n01 C PIC {pic} VALUE 0.\n01 E PIC -(17)9.");
        [source(name, &data, &format!("MOVE {start} TO C. INSPECT X TALLYING C FOR ALL 'A'. MOVE C TO E DISPLAY E. STOP RUN."))]
    };
    let ended = "FAILED".to_string();
    for (name, pic, start, mf, ibm) in [
        ("FITS", "S9(9) COMP-5", "999999997", lines(&[999999999]), lines(&[999999999])),
        ("PICTURE", "S9(9) COMP-5", "999999998", ended.clone(), lines(&[1000000000])),
        ("LAST", "S9(9) COMP-5", "2147483645", ended.clone(), lines(&[2147483647])),
        ("BYTES", "S9(9) COMP-5", "2147483646", ended.clone(), ended.clone()),
        ("SHORT", "S9(4) COMP-5", "9998", ended.clone(), lines(&[10000])),
        ("LOW", "S9(9) COMP-5", "-2147483648", ended.clone(), lines(&[-2147483646])),
        ("UNSIGNED", "9(9) COMP-5", "4294967294", ended.clone(), ended.clone()),
        ("EIGHT", "9(18) COMP-5", "99999999999999997", lines(&[99999999999999999]), lines(&[99999999999999999])),
    ] {
        let program = count(name, pic, start);
        check(&format!("filled-tally-mf-{name}"), &program, Dialect::MicroFocus, &mf);
        check(&format!("filled-tally-ibm-{name}"), &program, Dialect::Ibm, &ibm);
    }
    // COMP which is filled has no room for any count, also none.
    let data = "01 X PIC X(5) VALUE 'A,B,C'.\n01 C PIC 9(9) COMP VALUE 0.\n01 CX REDEFINES C PIC X(4).\n01 P PIC X.\n01 Q PIC X.\n01 E PIC -(17)9.";
    let unstring = "UNSTRING X DELIMITED BY ',' INTO P Q TALLYING IN C. MOVE C TO E DISPLAY E.";
    let program = [source("FULL", data, &format!("{unstring} MOVE HIGH-VALUES TO CX. {unstring} STOP RUN."))];
    // With a POINTER which is not in the text the statement does nothing, also not to that counter.
    let data = format!("{data}\n01 N PIC 99 VALUE 9.");
    let pointed = "UNSTRING X DELIMITED BY ',' INTO P Q WITH POINTER N TALLYING IN C ON OVERFLOW DISPLAY 'OV' END-UNSTRING. MOVE C TO E DISPLAY E.";
    let outside = [source("OUTSIDE", &data, &format!("MOVE HIGH-VALUES TO CX. {pointed} MOVE 1 TO N. {pointed} STOP RUN."))];
    for (dialect, by) in ALL {
        check(&format!("filled-tally-full-{by}"), &program, dialect, &(lines(&[2]) + "FAILED"));
        check(&format!("filled-tally-outside-{by}"), &outside, dialect, &format!("OV\n{}FAILED", lines(&[4294967295])));
    }
}

/// POINTER of STRING and UNSTRING, GO TO DEPENDING ON and OCCURS DEPENDING ON with items which are a `long` or more in Java:
/// a number which is not in the text, or is none of the procedures, does nothing.
#[test]
fn long_items_as_positions_hrcdrhcdir73() {
    for (n, pic) in [(4, "9(9) COMP"), (8, "9(18) COMP"), (2, "9(4) COMP"), (4, "9(9) COMP-5"), (8, "9(18) COMP-5")] {
        let data = format!(
            "01 P PIC {pic} VALUE 0.\n01 PX REDEFINES P PIC X({n}).\n01 T PIC X(8) VALUE ALL '.'.\n01 U PIC X(5) VALUE 'A,B,C'.\n01 V PIC X.\n\
             01 K PIC 9(9) COMP VALUE 0.\n01 KX REDEFINES K PIC X(4).\n01 W.\n 05 I PIC X OCCURS 1 TO 5 DEPENDING ON K INDEXED BY J.\n01 E PIC -(17)9."
        );
        let string = "STRING 'AB' DELIMITED BY SIZE INTO T WITH POINTER P ON OVERFLOW DISPLAY 'OV' NOT ON OVERFLOW DISPLAY T END-STRING";
        let plain = "STRING 'XY' DELIMITED BY SIZE INTO T WITH POINTER P";
        let unstring = "UNSTRING U DELIMITED BY ',' INTO V WITH POINTER P ON OVERFLOW DISPLAY 'OV ' V END-UNSTRING";
        let is_filled = "IF PX = HIGH-VALUES DISPLAY 'KEPT' END-IF";
        let procedure = format!(
            "START-IT.\nMOVE 3 TO P {string} DISPLAY T. {plain}. DISPLAY T. MOVE 3 TO P {unstring}. IF P = 5 DISPLAY 'FIVE' END-IF.\n\
             MOVE HIGH-VALUES TO PX {string} {is_filled}. {plain}. {unstring} {is_filled}. DISPLAY T.\n\
             GO TO ONE TWO DEPENDING ON P. DISPLAY 'NONE'. MOVE 2 TO P. GO TO ONE TWO DEPENDING ON P. DISPLAY 'NONE'.\n\
             ONE.\nDISPLAY 'ONE'.\nTWO.\nDISPLAY 'TWO'.\n\
             MOVE LOW-VALUES TO KX MOVE 5 TO K MOVE 'VWXYZ' TO W MOVE 3 TO K SET J TO 1. SEARCH I AT END DISPLAY 'END' WHEN I(J) = 'X' DISPLAY 'FOUND' END-SEARCH.\n\
             SET J TO 1. SEARCH I AT END DISPLAY 'END' WHEN I(J) = 'Z' DISPLAY 'FOUND' END-SEARCH. STOP RUN."
        );
        for (dialect, by) in ALL {
            let what = format!("filled-positions-{by}-{}", pic.replace(['(', ')', ' '], ""));
            let program = vec![source("POSITIONS", &data, &procedure)];
            let shown = interpreted_by(&program, dialect);
            assert!(shown.matches("KEPT\n").count() == 2 && shown.ends_with("NONE\nTWO\nFOUND\nEND\n"), "{what}: {shown}");
            check_groups_by(&what, &[program], &[], dialect);
        }
    }
    // A subscript whose last bits are those of an occurrence is still none.
    let data = "01 L PIC 9(18) COMP VALUE 0.\n01 LX REDEFINES L PIC X(8).\n01 T VALUE 'ABC'.\n 05 I PIC X OCCURS 3.";
    let program = [source("NOPLACE", data, "MOVE 2 TO L DISPLAY I(L). MOVE X'0000000100000001' TO LX. DISPLAY I(L). STOP RUN.")];
    for (dialect, by) in ALL {
        check(&format!("filled-subscript-{by}"), &program, dialect, "B\nFAILED");
    }
    // A pointer which is in the text, and gets a position for which its PICTURE has no room. IBM refuses it before the run.
    let data = "01 P PIC 9 COMP VALUE 0.\n01 PX REDEFINES P PIC X.\n01 T PIC X(20) VALUE ALL '.'.";
    let string = "STRING 'AB' DELIMITED BY SIZE INTO T WITH POINTER P. DISPLAY T.";
    let program = [source("SMALL", data, &format!("MOVE X'FF' TO PX. {string} MOVE X'0C' TO PX. {string} STOP RUN."))];
    check("filled-small-pointer", &program, Dialect::GnuCobol, &format!("{}\nFAILED", ".".repeat(20)));
}

/// All others keep the type of their PICTURE, which such an item has not.
#[test]
fn only_filled_items_have_the_type_of_their_bytes() {
    let class = |data: &str, more: &str| translated(&source("TYPES", data, &format!("ADD 1 TO COUNTER. DISPLAY COUNTER. {more} STOP RUN."))).unwrap().source;
    let plain = class("01 COUNTER PIC 9(9) COMP VALUE 0.", "");
    assert!(plain.contains("int counter") && !plain.contains("long counter"), "{plain}");
    let filled = class("01 COUNTER PIC 9(9) COMP VALUE 0.\n01 X.\n 05 Y PIC X(4).\n01 Z REDEFINES X.\n 05 W PIC 9(9) COMP.", "MOVE HIGH-VALUES TO Y. IF W > 5 DISPLAY 'LARGE' END-IF.");
    assert!(filled.contains("int counter") && filled.contains("long w("), "{filled}");
}

/// Programs translated separately: a CALL of a program which is not among those given does what it does in a run without
/// it, so that a class never gives a number to one which was translated with another level of a point such as USQ097. The
/// parameter of a program has the type of its bytes whoever calls it.
#[test]
fn translated_separately() {
    let main = source("APART", "01 N PIC 9(9) COMP VALUE 1.", "CALL 'OTHER' USING N ON EXCEPTION DISPLAY 'NONE' END-CALL. CALL 'OTHER' USING N. DISPLAY 'AFTER'. STOP RUN.");
    let other = subprogram("OTHER", "", "01 P PIC 9(9) COMP.", "P", "ADD 1 TO P. GOBACK.");
    for (dialect, by) in ALL {
        check(&format!("filled-apart-{by}"), &[main.clone()], dialect, "NONE\nFAILED");
        let alone = translated_together(&[other.clone()], dialect).unwrap().remove(0).source;
        let together = translated_together(&[main.clone(), other.clone()], dialect).unwrap().remove(1).source;
        for class in [alone, together] {
            assert!(["long p;", "long p =", "long p()"].iter().any(|field| class.contains(field)), "{class}");
        }
    }
}
