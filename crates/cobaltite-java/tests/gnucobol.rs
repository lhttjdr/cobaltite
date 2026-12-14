//! Programs by the rules of GnuCOBOL: they do the same in Java as with the
//! interpreter, and what Java has nothing for is refused by the name of the
//! rule.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, source, translated_together, with_files};

fn java(source: String) -> String {
    let classes = translated_together(&[source], Dialect::GnuCobol).unwrap();
    classes.into_iter().map(|c| c.source).collect()
}

#[test]
fn arithmetic() {
    let data = "01 A PIC S9(5)V99 VALUE 123.45.\n01 B PIC S9(3) VALUE 7.\n01 Z PIC S9(3) VALUE 0.\n01 R PIC S9(7)V9(4) VALUE 1.\n\
                01 S PIC S9(7) VALUE 2.\n01 Q PIC 9(4) VALUE 3.\n01 E PIC -(6)9.99.\n01 C PIC S99 COMP VALUE 12.\n01 D PIC S99 COMP-5 VALUE 100.\n\
                01 L PIC S9(18) VALUE 999999999999999999.\n01 V PIC S9(9)V9(9) VALUE 999999999.999999999.";
    let procedure = "
        COMPUTE R = A * B / 3. DISPLAY R.
        COMPUTE R ROUNDED = A / B. DISPLAY R.
        COMPUTE R S ROUNDED = A / B. DISPLAY R S.
        COMPUTE E = A / B. DISPLAY E.
        COMPUTE E ROUNDED = A / B. DISPLAY E.
        COMPUTE S ROUNDED = 10 / 4 * 3 + A * 15 / 100. DISPLAY S.
        IF A / 100 > 1.234 DISPLAY 'MORE'.
        COMPUTE R = V * V * V. DISPLAY R.
        COMPUTE S = V * V * L. DISPLAY S.
        COMPUTE R = A / B * 3. DISPLAY R. COMPUTE S = 10 / 3 * 3. DISPLAY S. COMPUTE S ROUNDED = 10 / 3 * 3. DISPLAY S.
        COMPUTE V = 1 / B + 1 / (A / B) - B / 9 / 7. DISPLAY V. COMPUTE E ROUNDED S = A / B - B / A. DISPLAY E S.
        COMPUTE V = 5. COMPUTE V = A / (B / Z). DISPLAY V. COMPUTE V = A / (Z / B). DISPLAY V. COMPUTE V = A / Z * B. DISPLAY V.
        COMPUTE S = A / (B / Z) ON SIZE ERROR DISPLAY 'ZERO' NOT ON SIZE ERROR DISPLAY S END-COMPUTE.
        COMPUTE S = A / (Z / B) ON SIZE ERROR DISPLAY 'ZERO' NOT ON SIZE ERROR DISPLAY S END-COMPUTE.
        COMPUTE S = A / (B / 3) ON SIZE ERROR DISPLAY 'ZERO' NOT ON SIZE ERROR DISPLAY S END-COMPUTE.
        COMPUTE Q = A / B * 1000000 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY Q END-COMPUTE.
        IF B / 3 = 2 DISPLAY 'TWO' ELSE DISPLAY 'NOT TWO'. IF B / 3 * 3 = B DISPLAY 'SAME' ELSE DISPLAY 'LESS'.
        IF 1.00 / 3 = 1 / 3 DISPLAY 'SAME' ELSE DISPLAY 'MORE'. IF A / B > B / A AND A / B < 18 DISPLAY 'BETWEEN'.
        COMPUTE S = FUNCTION INTEGER(A / B) + FUNCTION ABS(B / 3) * 3. DISPLAY S. COMPUTE R = FUNCTION MAX(A, 7.00) / B * B. DISPLAY R.
        COMPUTE V = L / B * L / L. DISPLAY V. COMPUTE D = 1000 / B * 3. DISPLAY D.
        MOVE 5 TO R S Q.
        DIVIDE B BY Z GIVING R. DISPLAY R.
        DIVIDE Z INTO R S. DISPLAY R S.
        DIVIDE B INTO R S. DISPLAY R S.
        COMPUTE R S = A / Z. DISPLAY R S.
        DIVIDE B BY Z GIVING S REMAINDER Q. DISPLAY S Q.
        DIVIDE 100 BY B GIVING S REMAINDER Q. DISPLAY S Q.
        DIVIDE A BY B GIVING R REMAINDER Q. DISPLAY R Q.
        DIVIDE A BY B GIVING S REMAINDER R. DISPLAY S R.
        DIVIDE B BY Z GIVING S ON SIZE ERROR DISPLAY 'ZERO' NOT ON SIZE ERROR DISPLAY S END-DIVIDE.
        COMPUTE S = A / B ON SIZE ERROR DISPLAY 'ZERO' NOT ON SIZE ERROR DISPLAY S END-COMPUTE.
        COMPUTE C = A. DISPLAY C. ADD 100 TO D. DISPLAY D.
        MOVE 70000 TO RETURN-CODE. DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE.
        DISPLAY LENGTH OF A FUNCTION LENGTH(A) D.
        STOP RUN.";
    check_groups_by("gc-arithmetic", &[vec![source("ARITH", data, procedure)]], &[], Dialect::GnuCobol);
    // A part of a text has to start at an integer.
    let parts = "MOVE 6 TO N. DISPLAY X(N / 3:N / 2). MOVE 7 TO N. DISPLAY X(N / 3:1). DISPLAY 'NO'.";
    let fails = "DISPLAY 'A'. IF 1 / N = 2 DISPLAY 'TWO'. DISPLAY 'NO'.";
    let sources = [source("PARTS", "01 N PIC 9.\n01 X PIC X(5) VALUE 'abcde'.", parts), source("BYZERO", "01 N PIC 9.", fails)];
    check_groups_by("gc-parts", &sources.map(|s| vec![s]), &[], Dialect::GnuCobol);
    let java = java(source("T", data, "DIVIDE B INTO S. COMPUTE R = A * B / 3. COMPUTE S = A / B * 3."));
    assert!(java.contains("a.divide(BigDecimal.valueOf(b), 40, RoundingMode.DOWN).multiply(BigDecimal.valueOf(3))"), "{java}");
    assert!(java.contains("if (b != 0) {\n            s = s / b;"), "{java}");
    assert!(java.contains("a.multiply(BigDecimal.valueOf(b)).divide(BigDecimal.valueOf(3), 4, RoundingMode.DOWN)"), "{java}");
}

#[test]
fn data_and_texts() {
    let data = "01 N PIC 9(3).\n01 X PIC X(3).\n01 G.\n 05 A PIC 99 COMP.\n 05 B PIC S99 COMP-5.\n 05 C PIC S9(5) COMP.\n 05 T PIC X OCCURS 3 TIMES INDEXED BY IX.\n\
                01 H PIC X(9).\n01 Y PIC X(12) VALUE 'ABABCABCAABB'.\n01 K1 PIC 99.\n01 K2 PIC 99.";
    let procedure = "
        DISPLAY N '[' X ']' A B C K1. MOVE 'x' TO T(IX). DISPLAY IX T(1). SET IX UP BY 1. DISPLAY IX.
        MOVE 12 TO A MOVE -5 TO B MOVE -77777 TO C MOVE G TO H. MOVE 0 TO A B C. MOVE H TO G. DISPLAY A B C T(1).
        MOVE ' F' TO X. COMPUTE N = FUNCTION NUMVAL-C('F12' X). DISPLAY N.
        INSPECT Y TALLYING K1 FOR ALL 'AB' K2 FOR ALL 'B' 'BC'. DISPLAY K1 K2.
        INSPECT Y REPLACING ALL 'BC' BY 'xy' FIRST 'AB' BY 'zz' LEADING 'A' BY '1' CHARACTERS BY '-' BEFORE 'C'. DISPLAY Y.
        STOP RUN.";
    check_groups_by("gc-data", &[vec![source("DATATEXT", data, procedure)]], &[], Dialect::GnuCobol);
}

/// Their names are the same only if their case is.
#[test]
fn programs() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. Main.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NAME PIC X(8) VALUE 'sub'.\n\
                PROCEDURE DIVISION.\nCALL 'sub'. CALL NAME. MOVE 'SUB' TO NAME. CALL NAME ON EXCEPTION DISPLAY 'NONE' END-CALL.\n\
                MOVE 'sub' TO NAME. CANCEL NAME. CALL NAME. STOP RUN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. sub.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9.\n\
               PROCEDURE DIVISION.\nADD 1 TO N. DISPLAY N. GOBACK.\n";
    check_groups_by("gc-programs", &[vec![main.into(), sub.into()]], &[], Dialect::GnuCobol);
    let errors = translated_together(&[main.replace("CALL 'sub'", "CALL 'Sub'"), sub.into()], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors[0].contains("CALL of Sub, which is not among"), "{errors:?}");
}

#[test]
fn records() {
    let copy = with_files(
        "COPYING",
        "SELECT F ASSIGN TO '@/in.dat'.\nSELECT G ASSIGN TO '@/out.txt' ORGANIZATION LINE SEQUENTIAL.",
        "FD F.\n01 R.\n 05 R1 PIC X(3).\n 05 R2 PIC 99.\nFD G.\n01 S PIC X(8).",
        "01 DONE PIC X VALUE 'N'.",
        "OPEN INPUT F OUTPUT G. PERFORM UNTIL DONE = 'Y' READ F AT END MOVE 'Y' TO DONE NOT AT END DISPLAY R1 R2 MOVE R TO S WRITE S END-READ\n\
         END-PERFORM. CLOSE F G. STOP RUN.",
    );
    check_groups_by("gc-records", &[vec![copy.clone()]], &[("in.dat", b"abc01def02")], Dialect::GnuCobol);
    assert!(java(copy).contains("CobolFile.fixed(\"F\", \"@/in.dat\", 5).onlyWhole();"));
}

#[test]
fn what_is_refused() {
    let refused = |source: String, expected: &str| {
        let errors = translated_together(&[source], Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == &format!("not supported in Java: {expected}")), "{errors:?}");
    };
    let numbers = "01 N PIC 9(4).\n01 M PIC 9(4) VALUE 3.\n01 P PIC 9(4)V99 COMP-5.";
    let depends = "a quotient whose decimals depend on the result of a function by the rule run.arithmetic = \"exact\"";
    refused(source("T", numbers, "COMPUTE N = FUNCTION NUMVAL('1.5') / M * 4."), depends);
    refused(source("T", numbers, "IF FUNCTION MAX(N 1.5) / M = 2 DISPLAY N."), depends);
    refused(source("T", numbers, "DISPLAY P."), "DISPLAY of P, which has decimals, by the rule run.display-comp-5 = \"as-integer\"");
    refused(source("T", numbers, "ACCEPT N."), "ACCEPT from the console by the rule run.accept = \"numbers\"");
    refused(source("T", "01 D COMP-2.", "MOVE 1 TO D."), "D by the rule run.floating-point = \"binary\"");
    let file = |select: &str, records: &str, procedure: &str| {
        with_files("T", &format!("SELECT F ASSIGN TO {select}."), &format!("FD F {records}"), "01 PATH PIC X(8).\n01 L PIC 99.", procedure)
    };
    let one = ".\n01 R PIC X(5).";
    refused(file("PATH", one, "OPEN OUTPUT F."), "the file F, whose name is in an item, by the rule run.files.assigned-name = \"item-or-name\"");
    refused(
        file("'F'", "RECORD VARYING FROM 2 TO 5 DEPENDING ON L.\n01 R PIC X(5).", "OPEN OUTPUT F. WRITE R."),
        "the file F by the rule run.files.length-of-record = \"alone\"",
    );
    refused(
        file("'F' ORGANIZATION LINE SEQUENTIAL", "RECORD VARYING FROM 2 TO 5 DEPENDING ON L.\n01 R PIC X(5).", "OPEN OUTPUT F. WRITE R."),
        "the length in an item for F by the rule run.files.too-large-length = \"cut\"",
    );
    refused(file("'F' ORGANIZATION RELATIVE", one, "OPEN OUTPUT F. WRITE R."), "the file F by the rule run.files.status = \"gnucobol\"");
    refused(
        file("'F'", one, "OPEN OUTPUT F. WRITE R AFTER ADVANCING 1 LINE. WRITE R."),
        "WRITE without ADVANCING by the rule run.files.write-without-advancing = \"same-line\"",
    );
    let sort = with_files(
        "T",
        "SELECT F ASSIGN TO 'F'.\nSELECT G ASSIGN TO 'G'.\nSELECT W ASSIGN TO 'W'.",
        "FD F.\n01 R PIC X(5).\nFD G.\n01 S PIC X(5).\nSD W.\n01 K PIC X(5).",
        "",
        "SORT W ASCENDING K USING F GIVING G.",
    );
    refused(sort, "SORT by the rule run.sort.missing-files = \"left-out\"");
    let cd = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nCOMMUNICATION SECTION.\nCD O FOR OUTPUT STATUS KEY IS S.\nPROCEDURE DIVISION.\nPURGE O.";
    refused(cd.into(), "the communication module, which O is for");
}

#[test]
fn names_for_devices() {
    let source = |name: &str, names: &str, procedure: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3).\nPROCEDURE DIVISION.\n{procedure}"
    );
    let named = source("DEVICES", "SYSIN IS INP SYSOUT IS OUTP SYSERR IS CONSOLE", "ACCEPT X FROM INP. DISPLAY X UPON OUTP. DISPLAY 'E' UPON CONSOLE. STOP RUN.");
    check_groups_by("devices", &[vec![named]], &[], Dialect::Ibm);
    for (names, procedure, why) in [
        ("UPSI-0 IS S", "SET S TO ON.", "not supported in Java: SET S TO ON"),
        ("UPSI-0 ON IS S", "IF S DISPLAY X.", "not supported in Java: a switch"),
        ("CLASS S IS 'A'", "IF X IS S DISPLAY X.", "not supported in Java: a class of characters from SPECIAL-NAMES"),
    ] {
        let errors = translated_together(&[source("T", names, procedure)], Dialect::Ibm).map(|_| ()).unwrap_err();
        assert!(errors[0].contains(why), "{errors:?}");
    }
}

#[test]
fn debugging_lines() {
    let source = |name: &str, mode: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X{mode}.\n\
         PROCEDURE DIVISION.\nM1.\nD   DISPLAY 'D'.\n    DISPLAY 'E'.\n    STOP RUN.\n"
    );
    let on = source("DLINES", " WITH DEBUGGING MODE");
    let displays = |text: &str| translated_together(&[text.to_string()], Dialect::Ibm).unwrap()[0].source.contains("\"D\"");
    assert!(displays(&on) && !displays(&source("NOLINES", "")));
    check_groups_by("debugging-lines", &[vec![on]], &[], Dialect::Ibm);
}

#[test]
fn corresponding() {
    let data = "01 A.\n 05 X PIC X(3) VALUE 'abc'.\n 05 N PIC 9(3) VALUE 123.\n 05 G.\n  10 P PIC X VALUE 'p'.\n  10 Q PIC 99V9 VALUE 45.6.\n 05 Z PIC X.\n\
                01 B.\n 05 N PIC 9(5) VALUE 1.\n 05 X PIC X(5).\n 05 G.\n  10 Q PIC 99V99 VALUE 2.\n  10 P PIC XX.\n01 C.\n 05 Y PIC X.";
    let procedure = "ADD CORR A TO B ROUNDED. DISPLAY N OF B ' ' Q OF B. SUBTRACT CORR A FROM B. DISPLAY N OF B ' ' Q OF B.\n\
                     MOVE CORR A TO B. DISPLAY N OF B X OF B Q OF B P OF B. MOVE CORR G OF B TO G OF A. DISPLAY G OF A. STOP RUN.";
    for (i, dialect) in [Dialect::GnuCobol, Dialect::Ibm].into_iter().enumerate() {
        check_groups_by(&format!("corresponding-{i}"), &[vec![source("CORRESP", data, procedure)]], &[], dialect);
    }
    let checked = "ADD CORR A TO B ON SIZE ERROR DISPLAY 'SE'.";
    let errors = translated_together(&[source("T", data, checked)], Dialect::Ibm).map(|_| ()).unwrap_err();
    assert!(errors[0].contains("not supported in Java: ADD CORR"), "{errors:?}");
    let optional = with_files("T", "SELECT OPTIONAL F ASSIGN TO 'f'.", "FD F.\n01 R PIC X.", "01 N PIC 9.", "OPEN INPUT F.");
    let errors = translated_together(&[optional], Dialect::Ibm).map(|_| ()).unwrap_err();
    assert!(errors[0].contains("not supported in Java: the OPTIONAL file F"), "{errors:?}");
}

#[test]
fn control_characters_in_lines() {
    let select = "SELECT F ASSIGN TO '@/out.txt' LINE SEQUENTIAL STATUS S. SELECT G ASSIGN TO '@/in.txt' LINE SEQUENTIAL STATUS S.";
    let procedure = "OPEN OUTPUT F. MOVE 'abc' TO R. WRITE R. DISPLAY S. MOVE X'610162' TO R. WRITE R. DISPLAY S. CLOSE F.\n\
                     OPEN INPUT G. PERFORM 5 TIMES READ G DISPLAY S END-PERFORM. CLOSE G. STOP RUN.";
    let text = with_files("T", select, "FD F.\n01 R PIC X(3).\nFD G.\n01 Q PIC X(3).", "01 S PIC XX.", procedure);
    let there: &[(&str, &[u8])] = &[("in.txt", b"a\x01c\na\tc\nabc\x00\nabc\n")];
    for (i, dialect) in [Dialect::GnuCobol, Dialect::Ibm].into_iter().enumerate() {
        check_groups_by(&format!("control-{i}"), &[vec![text.clone()]], there, dialect);
    }
}

#[test]
fn pages_and_lengths_of_files() {
    let refused = |fd: &str, procedure: &str, dialect, expected: &str| {
        let text = with_files("T", "SELECT F ASSIGN TO 'f'.", &format!("FD F {fd}"), "01 N PIC 9.", procedure);
        let errors = translated_together(&[text], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported in Java: {expected}"))), "{fd} {dialect:?} {errors:?}");
    };
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        refused("LINAGE 9.\n01 R PIC X.", "OPEN OUTPUT F.", dialect, "LINAGE for F");
        let more = "RECORD CONTAINS with more characters than in the records of F";
        refused("RECORD CONTAINS 5.\n01 R PIC X(3).", "OPEN OUTPUT F.", dialect, more);
    }
    let fewer = "records with fewer characters than RECORD CONTAINS has in F";
    refused("RECORD CONTAINS 5.\n01 R PIC X(3).\n01 Q PIC X(5).", "OPEN OUTPUT F.", Dialect::Ibm, fewer);
    refused(".\n01 R PIC X.", "WRITE R AT EOP MOVE 1 TO N.", Dialect::GnuCobol, "WRITE R");
}
