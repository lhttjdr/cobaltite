//! Programs by the rules of GnuCOBOL: they do the same in Java as with the
//! interpreter, and what Java has nothing for is refused by the name of the
//! rule.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, check_groups_with, interpreted_by, source, translated_together, with_files};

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
    // Each quotient in a position is cut; a position of 0 ends the run.
    let parts = "MOVE 6 TO N. DISPLAY X(N / 3:N / 2). MOVE 7 TO N. DISPLAY X(N / 3:1) X(N / 2 * 2 - 3:1). MOVE 1 TO N. DISPLAY X(N / 3:1). DISPLAY 'NO'.";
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

#[test]
fn accept() {
    let data = "01 N PIC 9(3).\n01 S PIC S9(3)V99.\n01 T PIC S9(3) SIGN TRAILING SEPARATE.\n01 P PIC S9(5)V9 COMP-3.\n01 B PIC 9(4) COMP.\n01 C PIC S9(4) COMP-5.\n01 E PIC ZZ,ZZ9.99-.\n\
                01 X PIC X(5).\n01 J PIC X(5) JUSTIFIED RIGHT.\n01 D PIC XX/XX.\n01 G.\n 05 K PIC 9.\n 05 V PIC X OCCURS 0 TO 5 DEPENDING ON K.\n01 H.\n 05 HN PIC 99.\n 05 HX PIC X(3).";
    let typed = ["1,234.567", "  -12.5 ", "+7", "", "- 3.25", ".5", "00012345678", "abcdefgh", "ab", "12345"];
    let items = ["N", "S", "T", "P", "B", "C", "E", "X", "J", "D", "X(2:3)"];
    let mut groups = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let shown = item.split('(').next().unwrap();
        // Characters end the program if this is a number.
        let count = if i < 7 { 7 } else { typed.len() + 2 };
        groups.push(vec![source(&format!("TYPED{i}"), data, &format!("MOVE 'vwxyz' TO X. PERFORM {count} TIMES ACCEPT {item} DISPLAY {shown} '|' END-PERFORM. STOP RUN."))]);
    }
    groups.push(vec![source("TYPEDN", data, "PERFORM 9 TIMES ACCEPT B END-PERFORM. DISPLAY 'NO'.")]);
    groups.push(vec![source("TYPEDG", data, "MOVE '5-----' TO G. PERFORM 8 TIMES ACCEPT X END-PERFORM. ACCEPT X. ACCEPT H. DISPLAY HN HX. MOVE 2 TO K. ACCEPT G. MOVE 5 TO K. DISPLAY G. STOP RUN.")]);
    check_groups_with("gc-accept", &groups, &[], Dialect::GnuCobol, &(typed.join("\n") + "\n"));
    let ends = ["1.2.3", "--1", "-", "1x", "123456789012345678901234567890123456789"];
    for (i, line) in ends.iter().enumerate() {
        let one = source(&format!("WRONG{i}"), data, "DISPLAY 'A'. ACCEPT P. DISPLAY 'NO'.");
        check_groups_with(&format!("gc-accept-{i}"), &[vec![one]], &[], Dialect::GnuCobol, line);
    }
}

const FLOATS: &str = "01 F COMP-1.\n01 F2 COMP-1 VALUE 1.1.\n01 D COMP-2.\n01 D2 COMP-2 VALUE -1.1.\n01 N PIC S9(5)V999.\n01 V PIC S9(3)V9(4) VALUE 1.5.\n\
    01 I PIC 9(3).\n01 E PIC -(5)9.99.\n01 J PIC S99.\n01 C PIC S9(4)V99 COMP-3.\n01 B PIC S9(4) COMP.\n01 M PIC S9(4) COMP-5.\n01 U PIC 9(4) COMP-5.\n01 L PIC S9(18).\n\
    01 BIG PIC 9(30) VALUE 1000000000000000000000000000.\n\
    01 G.\n 02 GF COMP-1.\n 02 GD COMP-2 VALUE 1.5.\n 02 GX PIC X(3) VALUE 'x'.\n01 H.\n 02 HX PIC X(15).\n\
    01 R.\n 02 RD COMP-2 VALUE 0.7.\n 02 RF COMP-1 OCCURS 2 VALUE 2.5.\n01 RB REDEFINES R.\n 02 B8 PIC S9(18) COMP-5.\n 02 B4 PIC S9(9) COMP-5 OCCURS 2.\n\
    01 T.\n 02 TD COMP-2 OCCURS 4 VALUE 0.25.\n 02 TF COMP-1 OCCURS 3.";

/// COMP-1 and COMP-2 are binary, and what is computed from them has all digits.
#[test]
fn floating_point() {
    let statements = [
        // Texts of numbers, also those which are just between two others.
        "DISPLAY F ' ' D ' ' F2 ' ' D2 ' ' GD ' ' RD ' ' RF(2) ' ' TD(3) TF(1).
         MOVE 0.1 TO F D DISPLAY F ' ' D. MOVE 123456789 TO F D DISPLAY F ' ' D. MOVE -0.00001 TO F D DISPLAY F ' ' D.
         MOVE 99999.99999 TO F D DISPLAY F ' ' D. MOVE 16777217 TO F D DISPLAY F ' ' D. MOVE 9007199254740993 TO F D L DISPLAY F ' ' D.
         MOVE L TO F D DISPLAY F ' ' D. MOVE 1234567.25 TO F DISPLAY F. MOVE 1234567.75 TO F DISPLAY F. MOVE 0.0001 TO F D DISPLAY F ' ' D.
         MOVE BIG TO F D DISPLAY F ' ' D. COMPUTE D = 1 / BIG / BIG * 1.23 DISPLAY D. MOVE ZERO TO F DISPLAY F.",
        // MOVE
        "MOVE F2 TO D DISPLAY D. MOVE D2 TO F N E J I C B DISPLAY F ' ' N E J I C B. MOVE D TO M DISPLAY M. MOVE -70000.75 TO D MOVE D TO M B C I U DISPLAY M B C I U.
         MOVE V TO F D DISPLAY F ' ' D. MOVE J TO F D DISPLAY F ' ' D. MOVE D2 TO D DISPLAY D. MOVE D2 TO L DISPLAY L. MOVE 1.25E2 TO N DISPLAY N.",
        // Arithmetic
        "COMPUTE D = 2 / 3 DISPLAY D. MOVE D TO N I E DISPLAY N I E. COMPUTE N ROUNDED = D DISPLAY N. COMPUTE E ROUNDED = D DISPLAY E.
         ADD 1 TO F2 DISPLAY F2. COMPUTE D = D + 0.1 DISPLAY D. SUBTRACT D FROM 1 GIVING D2 DISPLAY D2. MULTIPLY D BY D2 DISPLAY D2.
         DIVIDE 3 INTO D D2 F2 N DISPLAY D ' ' D2 ' ' F2 ' ' N. DIVIDE D INTO F2 N V DISPLAY F2 ' ' N ' ' V. DIVIDE D BY F2 GIVING D F N DISPLAY D ' ' F ' ' N.
         COMPUTE D F N ROUNDED E = V / F2 * 3 - D2 / (V + 0.50) DISPLAY D ' ' F ' ' N E. COMPUTE D = - (V / D) ** 2 DISPLAY D. COMPUTE I = D DISPLAY I.
         COMPUTE N = F2 / 3 + V / 7 / D DISPLAY N. COMPUTE D = BIG * BIG * BIG * D2 DISPLAY D. COMPUTE L = D DISPLAY L. ADD D2 F2 TO V N DISPLAY V N.
         ADD D2 F2 GIVING D N DISPLAY D N. MOVE 5 TO D. COMPUTE D = D / (N - N). DISPLAY D. MOVE 0 TO F. COMPUTE D = 1 / F. DISPLAY D. DIVIDE F INTO D N. DISPLAY D N.",
        "COMPUTE D = FUNCTION ABS(D2) / 3 + FUNCTION MAX(D2 V F2) / 7 - FUNCTION MIN(D2 1) / V + FUNCTION SUM(D2 V 1.10) / F2 + FUNCTION RANGE(D2 V) / 9 DISPLAY D.
         COMPUTE D = FUNCTION INTEGER(D2) / F2 + FUNCTION INTEGER-PART(D2) * 7 DISPLAY D. COMPUTE N = FUNCTION REM(D2 0.3) DISPLAY N. COMPUTE J = FUNCTION INTEGER(D2 / 3) DISPLAY J.
         MOVE 2 TO F. COMPUTE I = FUNCTION ORD-MAX(D2 V F) DISPLAY I. COMPUTE F = FUNCTION MAX(D2 V F) + FUNCTION ABS(F2) DISPLAY F.",
        // ON SIZE ERROR
        "MOVE 150 TO D MOVE 7 TO J. COMPUTE J = D ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-COMPUTE DISPLAY J.
         COMPUTE I = D ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-COMPUTE DISPLAY I.
         MOVE 7 TO F. COMPUTE F = BIG * BIG ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY F. COMPUTE D = BIG * BIG ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY D.
         COMPUTE F D = BIG * BIG * 2 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY F ' ' D. ADD 1 TO F ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY F END-ADD.
         COMPUTE D = 1 / I ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY D END-COMPUTE. MOVE 0 TO F. COMPUTE D = 1 / F ON SIZE ERROR DISPLAY 'ZERO' END-COMPUTE DISPLAY D.",
        // Groups, REDEFINES and tables
        "MOVE G TO H. MOVE 7 TO GD GF. DISPLAY GD GF. MOVE H TO G. DISPLAY GD GF GX. MOVE D2 TO H. MOVE H TO D. IF D = D2 DISPLAY 'SAME'. MOVE 'ABCD' TO H. MOVE H TO F. DISPLAY F.
         DISPLAY B8 ' ' B4(1). MOVE 1 TO B4(2). DISPLAY RF(2). MOVE 0.1 TO RD RF(1). DISPLAY B8 B4(1) RD RF(1). MOVE R TO T. DISPLAY TD(1) ' ' TD(2) ' ' TF(1).
         MOVE 4 TO J. MOVE 3 TO I. MOVE 1.5 TO TD(J) TF(I). ADD 0.5 TO TD(J) TF(I). DISPLAY TD(J) TF(I). INITIALIZE T G R D2. DISPLAY TD(J) TF(3) GF GD GX RD B8 D2.
         MOVE HIGH-VALUES TO G. DISPLAY GX. DISPLAY GD. DISPLAY 'NO'.",
        // Loops
        "PERFORM VARYING D FROM 0 BY 0.1 UNTIL D > 0.3 DISPLAY D END-PERFORM. PERFORM VARYING F FROM 1 BY -0.25 UNTIL F < 0 DISPLAY F END-PERFORM. DISPLAY F.
         MOVE 2.9 TO D. PERFORM FUNCTION INTEGER(D) TIMES DISPLAY 'TIMES' END-PERFORM. EVALUATE D WHEN 1 THRU 2.5 DISPLAY 'A' WHEN 2.9 DISPLAY 'B' END-EVALUATE.
         EVALUATE TRUE WHEN D = 3 DISPLAY 'A' WHEN OTHER DISPLAY 'C' END-EVALUATE. PERFORM VARYING I FROM 1 BY 1 UNTIL I > D DISPLAY I END-PERFORM.",
        // What ends the program.
        "DISPLAY 'A'. COMPUTE F = BIG * BIG. DISPLAY 'NO'.",
        "COMPUTE D = BIG * BIG. DISPLAY D. MOVE D TO F. DISPLAY 'NO'.",
        "MOVE HIGH-VALUES TO G. MOVE GF TO F. DISPLAY 'NO'.",
        "MOVE HIGH-VALUES TO G. IF GD = 1.5 DISPLAY 'NO' ELSE DISPLAY 'NO'.",
    ];
    let one = |(i, s): (usize, &&str)| vec![source(&format!("FLOAT{i}"), FLOATS, &format!("{s} STOP RUN."))];
    check_groups_by("gc-floats", &statements.iter().enumerate().map(one).collect::<Vec<_>>(), &[], Dialect::GnuCobol);
}

/// They do not have to be the same as another number, if that has decimals and
/// is not computed.
#[test]
fn comparing_floating_point() {
    let mut text = String::from("MOVE 1 TO D D2 N I MOVE 1.1 TO F MOVE 1.00000005 TO D.\n");
    let mut n = 0;
    for (a, others) in [("D", ["D2", "N", "1.0", "1", "I", "(D2 + 0)"]), ("F", ["F2", "1.1", "1.1000002", "D", "V", "FUNCTION MAX(F2 1)"])] {
        for b in others {
            for relation in ["=", "<", ">", "NOT =", "<=", ">="] {
                for (x, y) in [(a, b), (b, a)] {
                    n += 1;
                    text += &format!("IF {x} {relation} {y} DISPLAY '{n} YES' ELSE DISPLAY '{n} NO'.\n");
                }
            }
        }
    }
    text += "IF F POSITIVE AND D NOT NEGATIVE AND GF = ZERO DISPLAY 'YES'. IF IS-ONE DISPLAY 'ONE'. MOVE 2.0000001 TO LEVEL. IF IS-ONE DISPLAY 'ONE'. IF IS-TWO DISPLAY 'TWO'. STOP RUN.";
    let data = format!("{FLOATS}\n01 LEVEL COMP-1 VALUE 1.\n 88 IS-ONE VALUE 1.\n 88 IS-TWO VALUE 1.5 THRU 2.0.");
    check_groups_by("gc-float-conditions", &[vec![source("FLOATIF", &data, &text)]], &[], Dialect::GnuCobol);
}

/// As parameters, in records of files, and for each call.
#[test]
fn passing_floating_point() {
    let main = "MOVE 1.5 TO D. CALL 'SUB' USING D F2 G. DISPLAY D ' ' F2 ' ' GF ' ' GD. CALL 'SUB' USING BY CONTENT D F2 G. DISPLAY D ' ' F2 ' ' GF ' ' GD.
        CALL 'SUB' USING H TF(2) T. MOVE H TO D. DISPLAY D ' ' TF(2) ' ' TF(1) ' ' TD(2). CALL 'SUB' USING RD RF(2) R. DISPLAY RD ' ' RF(2) ' ' RF(1) ' ' B8. STOP RUN.";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 W COMP-2 VALUE 0.5.\nLINKAGE SECTION.\n01 PD COMP-2.\n01 PF COMP-1.\n\
               01 PG.\n 02 P1 COMP-1.\n 02 P2 COMP-2.\nPROCEDURE DIVISION USING PD PF PG.\nADD 0.1 TO W. ADD W PF TO PD. MOVE W TO PF. DIVIDE PD BY 3 GIVING P2. DISPLAY PD ' ' PF ' ' P1 ' ' P2.\nGOBACK.\n";
    let group = vec![source("FLOATMAIN", FLOATS, &main.replace("MOVE 1.5 TO D.", "MOVE 1.5 TO D. MOVE D TO H.")), sub.to_string()];
    let files = with_files(
        "FLOATFILE",
        "SELECT A ASSIGN TO '@/floats' FILE STATUS S.",
        "FD A.\n01 R.\n 02 X COMP-2.\n 02 Y COMP-1 OCCURS 2.\n 02 Z PIC X.",
        "01 S PIC XX.\n01 N PIC 99.",
        "OPEN OUTPUT A. PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5 COMPUTE X = N / 7 COMPUTE Y(1) = X * 3 MOVE N TO Y(2) MOVE 'z' TO Z WRITE R END-PERFORM. CLOSE A.
         OPEN INPUT A. PERFORM 5 TIMES READ A DISPLAY X ' ' Y(1) ' ' Y(2) Z S END-PERFORM. CLOSE A. STOP RUN.",
    );
    check_groups_by("gc-float-passed", &[group, vec![files]], &[], Dialect::GnuCobol);
}

/// What it looks like.
#[test]
fn floating_point_as_text() {
    let java = java(source("T", "01 F COMP-1 VALUE 1.5.\n01 D COMP-2.\n01 N PIC S9(3)V9.\n01 I PIC 9(3).", "MOVE 0.1 TO D. MOVE I TO D. MOVE D TO F. COMPUTE D = D / 3 + N.
        COMPUTE N = D / F. IF D > 0.5 DISPLAY D. IF D > I DISPLAY F. STOP RUN."));
    for expected in [
        "private float f = 1.5f;",
        "private double d;",
        "d = 0.09999999999999999;",
        "d = i;",
        "f = Cobol.toFloat(d);",
        "d = Cobol.toDouble(Cobol.quotient(Cobol.exact(d), BigDecimal.valueOf(3)).add(n));",
        "n = Cobol.truncate(Cobol.exact(d).divide(Cobol.exact(f), 1, RoundingMode.DOWN), 3, 1);",
        "if (Cobol.compareFloating(d, 0.5) > 0) {",
        "Cobol.outPrintln(Cobol.show(d));",
        "if (Cobol.exact(d).compareTo(BigDecimal.valueOf(i)) > 0) {",
    ] {
        assert!(java.contains(expected), "{expected}\n{java}");
    }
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
    // Sub is not sub: the run ends there, as there is no program Sub.
    check_groups_by("gc-programs-case", &[vec![main.replace("CALL 'sub'", "CALL 'Sub'"), sub.into()]], &[], Dialect::GnuCobol);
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
    check_groups_by("gc-records-cut-off", &[vec![copy.clone()]], &[("in.dat", b"abc01def")], Dialect::GnuCobol);
    // The line is long and wrapped.
    let text: String = java(copy).split_whitespace().collect();
    let made = "CobolFile.fixed(\"F\",\"@/in.dat\",5).asGnuCobol().onIndexedFile(true).opensDirectories().decidedBy(POINTS_OF_FILES);";
    // Behind a cut-off last record stays what the record of the program has.
    assert!(text.contains(made) && text.contains("f.over(rArea.text()).read()"), "{text}");
}

/// What is after a shorter record stays in the area, and goes to a relative
/// file as well.
#[test]
fn records_of_different_lengths() {
    let select = |how: &str| format!("SELECT F ASSIGN TO '@/#.dat' {how} STATUS S.");
    let clause = "FD F RECORD VARYING FROM 2 TO 9 DEPENDING ON L.";
    let records = ".\n01 R1.\n 05 K1 PIC X(2).\n 05 N1 PIC 9.\n01 R2.\n 05 K2 PIC X(2).\n 05 N2 PIC 9.\n 05 T2 PIC X(2).\n01 R3.\n 05 K3 PIC X(2).\n 05 T3 PIC X(7).";
    let data = "01 S PIC XX.\n01 L PIC S9(4).\n01 N PIC 9(3).\n01 I PIC X(9).\n01 J PIC X(9) JUSTIFIED RIGHT.";
    let show = "SHOW. MOVE ALL '=' TO R3. READ F NEXT INTO I AT END DISPLAY 'END' END-READ. DISPLAY S R3 '|' I '|' L N. READ F NEXT INTO J. DISPLAY S R3 '|' J '|' L N.";
    let fill = "OPEN OUTPUT F. MOVE ALL 'z' TO R3. MOVE 9 TO L. MOVE 4 TO N. MOVE 'cc3' TO R1. MOVE 3 TO L. WRITE R1. DISPLAY S. MOVE 5 TO L N. WRITE R2 FROM 'dd4tu'. DISPLAY S. ADD 1 TO N.";
    let written = "MOVE 99 TO L. WRITE R3 FROM 'ee7654321'. DISPLAY S. ADD 1 TO N. MOVE 'ff8' TO R1. MOVE 7 TO L. WRITE R1. DISPLAY S. MOVE -3 TO L. ADD 1 TO N. WRITE R1. DISPLAY S. MOVE 1 TO L. WRITE R3. DISPLAY S. CLOSE F.";
    let read = "OPEN INPUT F. PERFORM SHOW 3 TIMES. CLOSE F.";
    let changed = "OPEN I-O F. READ F NEXT. DISPLAY L. MOVE 'cc9' TO R1. REWRITE R1. DISPLAY S. READ F NEXT. MOVE 3 TO L. MOVE 'dd0' TO R1. REWRITE R1. DISPLAY S. READ F NEXT. MOVE 5 TO L. REWRITE R2. DISPLAY S. MOVE 99 TO L. REWRITE R3. DISPLAY S. CLOSE F.";
    let end = format!("CLOSE F. STOP RUN. {show}");
    let by_item = clause.trim_end_matches('.').to_string() + records;
    let hows = [
        "", "LINE SEQUENTIAL", "INDEXED ACCESS DYNAMIC RECORD KEY K1", "INDEXED RECORD KEY K3", "RELATIVE ACCESS DYNAMIC RELATIVE KEY N", "RELATIVE RELATIVE KEY N",
    ];
    let mut groups = Vec::new();
    for (i, how) in hows.iter().enumerate() {
        for (j, fd) in [by_item.clone(), format!("FD F{records}")].iter().enumerate() {
            let name = format!("LEN{i}{j}");
            // READ has no NEXT where that is the only one.
            let changed = if i == 1 { String::new() } else { format!("{changed} {read}") };
            let procedure = format!("{fill} {written} {read} {changed} {end}");
            groups.push(vec![with_files(&name, &select(how), fd, data, &procedure).replace('#', &name)]);
        }
    }
    // A table which ends where an item says, and
    // only one record which is used, with the rest from what was read.
    let first = "OPEN OUTPUT F. MOVE ALL '-' TO R3. MOVE 'aa1' TO R1. MOVE 1 TO N. WRITE R1. MOVE 2 TO N C. MOVE 'bb' TO K4. MOVE 'x' TO T4(2). WRITE R4. MOVE 3 TO N. WRITE R1 FROM 'cc3'. CLOSE F. STOP RUN.";
    let second = "OPEN OUTPUT F. MOVE 1 TO N. WRITE R3 FROM 'abcdefghi'. CLOSE F. MOVE SPACES TO R3. OPEN I-O F. READ F. MOVE 'x' TO K1. REWRITE R1. MOVE 2 TO N. WRITE R1. CLOSE F. STOP RUN.";
    let more = format!("{records}\n01 R4.\n 05 K4 PIC X(2).\n 05 C PIC 9.\n 05 T4 PIC X OCCURS 1 TO 5 DEPENDING ON C.");
    for (i, how) in ["", hows[4], hows[2]].iter().enumerate() {
        for (j, p) in [first, second].iter().enumerate().filter(|(j, _)| i > 0 || *j == 0) {
            let name = format!("AREA{i}{j}");
            groups.push(vec![with_files(&name, &select(how), &format!("FD F{more}"), data, p).replace('#', &name)]);
        }
    }
    check_groups_by("gc-lengths", &groups, &[], Dialect::GnuCobol);
}

#[test]
fn files_which_do_not_fit() {
    let select = "SELECT F ASSIGN TO '@/#' STATUS S.";
    let files = "FD F RECORD VARYING DEPENDING ON L.\n01 R PIC X(4).\n01 Q PIC X(2).";
    let data = "01 S PIC XX.\n01 L PIC 9(5).";
    let procedure = "OPEN INPUT F. DISPLAY S. MOVE 'wxyz' TO R. PERFORM 4 TIMES READ F DISPLAY S R L END-PERFORM. CLOSE F. DISPLAY S. OPEN I-O F. DISPLAY S. OPEN EXTEND F. DISPLAY S. STOP RUN.";
    let there: [(&str, &[u8]); 6] = [
        ("a", b"\0\x02\0\0ab\0\x06\0\0cdefgh\0\x01\0\0i"), ("b", b"\0\x05\0\0abcde"), ("c", b"\0\x02\0\0ab\0\x02\x01\0cd"),
        ("d", b"\0\x03\0\0ab"), ("e", b"\0"), ("f", b""),
    ];
    let one = |(name, _): &(&str, &[u8])| vec![with_files(&format!("FIT{}", name.to_uppercase()), select, files, data, procedure).replace('#', name)];
    check_groups_by("gc-fit", &there.iter().map(one).collect::<Vec<_>>(), &there, Dialect::GnuCobol);
}

/// ASSIGN TO an item, which can have another name each time.
#[test]
fn names_in_items() {
    let select = "SELECT F ASSIGN TO PATH STATUS S. SELECT G ASSIGN TO P2 LINE SEQUENTIAL STATUS S. SELECT K ASSIGN PATH INDEXED RECORD KEY KR STATUS S. SELECT W ASSIGN TO NO-ITEM.";
    let files = "FD F.\n01 R PIC X(3).\nFD G.\n01 Q PIC X(3).\nFD K.\n01 KR PIC X(3).\nSD W.\n01 WR PIC X(3).";
    let data = "01 PATH PIC X(200).\n01 PATHS.\n 05 P1 PIC X(200) VALUE '@/first'.\n 05 P2 PIC X(200) VALUE '@/second'.\n01 S PIC XX.";
    let procedure = "OPEN INPUT F. DISPLAY S. OPEN OUTPUT F. DISPLAY S. MOVE P1 TO PATH. OPEN OUTPUT F. DISPLAY S. WRITE R FROM 'one'. MOVE P2 TO PATH. OPEN OUTPUT F. DISPLAY S. WRITE R FROM 'abc'. CLOSE F.
        MOVE '@/third' TO PATH. OPEN INPUT F. DISPLAY S. OPEN OUTPUT F. WRITE R FROM 'two'. CLOSE F. MOVE LOW-VALUES TO PATH. STRING '@/first' DELIMITED BY SIZE INTO PATH. OPEN INPUT F. READ F. DISPLAY R S. CLOSE F.
        SORT W ASCENDING WR USING F GIVING G. OPEN INPUT G. READ G. DISPLAY Q. CLOSE G. MOVE '@/keyed' TO PATH. OPEN OUTPUT K. WRITE KR FROM 'key'. MOVE '@/none' TO PATH. OPEN INPUT K. DISPLAY S. CLOSE K. DISPLAY S.
        OPEN INPUT K. DISPLAY S. MOVE '@/keyed' TO PATH. OPEN INPUT K. READ K. DISPLAY KR S. CLOSE K. MOVE SPACES TO PATH. OPEN INPUT K. DISPLAY S. MOVE '@/a?b<' TO PATH. OPEN OUTPUT F. DISPLAY S.
        MOVE '@/first' TO PATH. MOVE X'0A' TO PATH(199:1). OPEN INPUT F. DISPLAY S. STOP RUN.";
    let text = with_files("NAMED", select, files, data, procedure);
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. NIN.\nPROCEDURE DIVISION.\nMOVE '@/nested' TO PATH. OPEN OUTPUT F. WRITE R FROM 'in '. CLOSE F. GOBACK.\nEND PROGRAM NIN.\nEND PROGRAM NOUT.\n";
    let outer = with_files(
        "NOUT", "SELECT F ASSIGN TO PATH.", "FD F GLOBAL.\n01 R PIC X(3).", "01 PATH PIC X(200) GLOBAL.", "CALL 'NIN'. OPEN INPUT F. READ F. DISPLAY R. STOP RUN.",
    );
    check_groups_by("gc-named", &[vec![text], vec![outer + inner]], &[], Dialect::GnuCobol);
}

/// DISPLAY shows COMP-5 as an integer, with all digits which its bytes can have.
#[test]
fn native_numbers() {
    let data = "01 A PIC 9(4)V99 COMP-5.\n01 B PIC S9(2)V9(2) COMP-5 VALUE -1.5.\n01 C PIC S9(10)V9(5) COMP-5 VALUE 12.34567.\n01 D PIC SV9(3) COMP-5 VALUE -.007.\n\
                01 G.\n 05 T PIC S9V9 COMP-5 OCCURS 3 TIMES VALUE 2.5.\n01 H.\n 05 E PIC S9(3)V9 COMP-5.\n01 HX REDEFINES H PIC X(2).\n01 N PIC 9 VALUE 2.\n01 Z PIC -(5)9.99.";
    let procedure = "MOVE 1234.56 TO A. DISPLAY A ' ' B ' ' C ' ' D. MOVE 0 TO A. DISPLAY A. MULTIPLY -2 BY T(N). DISPLAY T(1) T(N). DISPLAY G(1:2).
        MOVE 12.3 TO E. DISPLAY E. MOVE -12.3 TO E. DISPLAY E. MOVE HIGH-VALUES TO HX. DISPLAY E. ADD 1 TO E. DISPLAY E. MOVE B TO Z. DISPLAY Z. COMPUTE A ROUNDED = 10 / 3. DISPLAY A. DISPLAY C UPON SYSERR. STOP RUN.";
    check_groups_by("gc-native", &[vec![source("NATIVE", data, procedure)]], &[], Dialect::GnuCobol);
}

/// WRITE without ADVANCING in a file for a printer.
#[test]
fn lines_of_a_printer() {
    let select = "SELECT F ASSIGN TO '@/f#' STATUS S. SELECT V ASSIGN TO '@/v#'.";
    let files = "FD F.\n01 R PIC X(5).\n01 R3 PIC X(3).\nFD V RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 Q PIC X(6).";
    let data = "01 S PIC XX.\n01 L PIC 9.";
    let start = "OPEN OUTPUT F V.";
    let programs = [
        "WRITE R FROM 'a'. WRITE R AFTER ADVANCING 1 LINE. WRITE R FROM 'bb'. DISPLAY S.",
        "MOVE 'zzzzz' TO R. WRITE R3 FROM 'abc'. WRITE R FROM 'c' BEFORE ADVANCING 2 LINES. WRITE R FROM 'd'.",
        "WRITE R FROM 'a' AFTER ADVANCING PAGE. WRITE R FROM 'b'. WRITE R FROM 'c' BEFORE PAGE. WRITE R FROM 'd'. CLOSE F. OPEN EXTEND F. WRITE R FROM 'e'.",
        "WRITE R FROM 'a' AFTER ADVANCING 0 LINES. WRITE R FROM 'b'. CLOSE F. WRITE R FROM 'c'. DISPLAY S.",
        "MOVE 3 TO L. WRITE Q FROM 'abcdef' AFTER ADVANCING 1 LINE. MOVE 2 TO L. WRITE Q FROM 'ghijkl'. MOVE 6 TO L. WRITE Q FROM 'mn'.",
    ];
    let one = |(i, p): (usize, &&str)| {
        let procedure = format!("{start} {p} CLOSE V. STOP RUN.");
        vec![with_files(&format!("PRINT{i}"), select, files, data, &procedure).replace('#', &i.to_string())]
    };
    check_groups_by("gc-printer", &programs.iter().enumerate().map(one).collect::<Vec<_>>(), &[], Dialect::GnuCobol);
}

/// Files which are not there, records which are too short, and RETURN after the
/// end.
#[test]
fn sorted() {
    let select = "SELECT F ASSIGN TO '@/in' STATUS S. SELECT V ASSIGN TO '@/var'. SELECT X ASSIGN TO '@/none/x' STATUS S. SELECT G ASSIGN TO '@/out#' STATUS S.
        SELECT O ASSIGN TO '@/lengths#'. SELECT RE ASSIGN TO '@/rel#' RELATIVE. SELECT LI ASSIGN TO '@/lines#' LINE SEQUENTIAL. SELECT W ASSIGN TO 'W'. SELECT W9 ASSIGN TO 'W'.";
    let files = "FD F.\n01 F1 PIC X(4).\nFD V.\n01 V1 PIC X(2).\n01 V2 PIC X(6).\nFD X.\n01 X1 PIC X(6).\nFD G.\n01 G1 PIC X(8).\nFD O RECORD VARYING FROM 3 TO 8 DEPENDING ON L.\n01 O1 PIC X(8).
        FD RE.\n01 RE1 PIC X(3).\n01 RE2 PIC X(8).\nFD LI.\n01 LI1 PIC X(8).\nSD W.\n01 W1.\n 05 K PIC X(2).\n01 W2.\n 05 FILLER PIC X(2).\n 05 T PIC X(4).\nSD W9.\n01 W9R.\n 05 K9 PIC X(2).\n 05 T9 PIC X(6).";
    let data = "01 S PIC XX VALUE '--'.\n01 L PIC S9(3) VALUE 5.\n01 I PIC X(7).";
    let end = "STOP RUN. GIVE. MOVE ALL '-' TO W2. MOVE 'cc' TO K. RELEASE W1. RELEASE W2 FROM 'aaxyz'. RELEASE W1 FROM 'bb'.
        TAKE. PERFORM 6 TIMES RETURN W INTO I AT END DISPLAY 'END' NOT AT END DISPLAY K '|' T '|' I END-RETURN END-PERFORM.";
    let programs = [
        "SORT W ASCENDING K USING F X V GIVING X G RE LI. DISPLAY S.", "SORT W DESCENDING K INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE.",
        "SORT W DESCENDING K INPUT PROCEDURE GIVE GIVING O G RE. MOVE 99 TO L. SORT W DESCENDING K USING V GIVING O.",
        "MOVE 2 TO L. SORT W ASCENDING K USING V GIVING O. DISPLAY 'NO'.", "MOVE -2 TO L. SORT W ASCENDING K USING V GIVING O. DISPLAY 'NO'.",
        "OPEN INPUT F. SORT W ASCENDING K USING F V OUTPUT PROCEDURE TAKE. READ F. DISPLAY F1 S.", "MERGE W ASCENDING K USING V X V OUTPUT PROCEDURE TAKE.",
        "SORT W9 ASCENDING K9 USING F X V GIVING G. SORT W9 DESCENDING K9 USING G GIVING O LI. MERGE W ASCENDING K USING F V GIVING LI. DISPLAY 'NO'.",
    ];
    let one = |(i, p): (usize, &&str)| vec![with_files(&format!("SORTED{i}"), select, files, data, &format!("M1. {p} {end}")).replace('#', &i.to_string())];
    let there: [(&str, &[u8]); 2] = [("in", b"ddddaaaacc"), ("var", b"\0\x02\0\0aa\0\x06\0\0bbbbzz\0\x03\0\0ccc")];
    check_groups_by("gc-sorted", &programs.iter().enumerate().map(one).collect::<Vec<_>>(), &there, Dialect::GnuCobol);
}

/// What only differs for files with keys.
#[test]
fn keyed_files() {
    let select = "SELECT F ASSIGN TO '@/f' INDEXED ACCESS DYNAMIC RECORD KEY K ALTERNATE RECORD KEY A WITH DUPLICATES STATUS S.
        SELECT G ASSIGN TO '@/f' INDEXED RECORD KEY GK ALTERNATE RECORD KEY GA WITH DUPLICATES STATUS S.
        SELECT H ASSIGN TO '@/h' RELATIVE RELATIVE KEY N STATUS S. SELECT H2 ASSIGN TO '@/h' RELATIVE RELATIVE KEY M STATUS S.";
    let files = "FD F.\n01 R.\n 05 K PIC X(2).\n 05 A PIC X.\nFD G.\n01 Q.\n 05 GK PIC X(2).\n 05 GA PIC X.\nFD H.\n01 P PIC X(2).\nFD H2.\n01 P2 PIC X(2).";
    let data = "01 S PIC XX.\n01 N PIC 9 COMP-3.\n01 M PIC 99.";
    let procedure = "OPEN OUTPUT F. WRITE R FROM 'aax'. WRITE R FROM 'bbx'. DISPLAY S. WRITE R FROM 'aay'. DISPLAY S.
        CLOSE F. OPEN I-O F. MOVE 'x' TO A. READ F KEY A. DISPLAY S K. READ F NEXT. DISPLAY S K. MOVE 'zz' TO K. REWRITE R INVALID KEY DISPLAY 'NO'. DISPLAY S. DELETE F. DISPLAY S. CLOSE F.
        OPEN EXTEND G. WRITE Q FROM 'abx'. DISPLAY S. WRITE Q FROM 'aax'. DISPLAY S. CLOSE G.
        OPEN OUTPUT H. PERFORM 12 TIMES WRITE P FROM 'hh' DISPLAY S N END-PERFORM. CLOSE H. OPEN INPUT H. PERFORM 12 TIMES READ H DISPLAY S N END-PERFORM. CLOSE H.
        OPEN INPUT H2. PERFORM 13 TIMES READ H2 AT END DISPLAY 'END' END-READ END-PERFORM. DISPLAY S M. STOP RUN.";
    check_groups_by("gc-keyed", &[vec![with_files("KEYED", select, files, data, procedure)]], &[], Dialect::GnuCobol);
}

const FUNCTION_DATA: &str = "01 A PIC S9(5)V9(4) VALUE 2.\n01 B PIC S9(3)V99 COMP-3 VALUE -0.5.\n01 I PIC 9(3) VALUE 7.\n01 Z PIC 9 VALUE 0.
    01 D COMP-2 VALUE 0.7.\n01 F COMP-1 VALUE 3.\n01 R PIC S9(4)V9(34).\n01 R2 PIC S9(7)V9(9).\n01 E PIC -(6)9.9(6).\n01 X PIC X(12) VALUE ' 1.50'.";

/// With all digits which can be seen, and those which show after a quotient or
/// a product with many of them.
#[test]
fn functions_without_exact_result() {
    let calls = [
        "SQRT(A)", "SQRT(0.0001)", "SQRT(0)", "SQRT(D)", "EXP(B)", "EXP(5)", "EXP(-900)", "EXP10(B)", "EXP10(3)", "E", "PI", "LOG(A)", "LOG(1)", "LOG10(1000)",
        "LOG10(D)", "SIN(A)", "SIN(0)", "COS(B)", "TAN(I)", "ASIN(B)", "ASIN(1)", "ACOS(-1)", "ACOS(D)", "ATAN(A)", "ATAN(-1000000)", "MEAN(A B I)", "MEAN(D 1)",
        "MEDIAN(A B I)", "MEDIAN(A B I D)", "MIDRANGE(A B I D)", "VARIANCE(A B I)", "VARIANCE(5)", "STANDARD-DEVIATION(A B D)", "ANNUITY(0.01 I)",
        "ANNUITY(0 I)", "ANNUITY(D 3)", "PRESENT-VALUE(0.1 A B I)", "PRESENT-VALUE(D 1)", "NUMVAL-F(' -1.5E2')", "NUMVAL-F('1.23 E - 3 ')", "NUMVAL-F(X)", "NUMVAL-F('2.5-')",
        "NUMVAL-F('12345678901234567890123456789012345678E-30')", "NUMVAL(X)", "RANDOM(5)", "RANDOM", "RANDOM(18446744073709551615)", "SQRT(A / 3)", "SQRT(FUNCTION EXP(A))",
    ];
    let statements = |call: &&str| {
        format!(
            "COMPUTE R = FUNCTION {call} DISPLAY R. COMPUTE R = FUNCTION {call} / 7 * 1 DISPLAY R. COMPUTE R2 ROUNDED = (FUNCTION {call} / 3 - 1) * 1000 DISPLAY R2.
             COMPUTE E = FUNCTION {call} * B DISPLAY E. COMPUTE D = 1 / (FUNCTION {call} + 2) DISPLAY D. COMPUTE F = FUNCTION {call} DISPLAY F.
             IF FUNCTION {call} / 3 > 0.1 DISPLAY 'Y' ELSE DISPLAY 'N'. MOVE 0.7 TO D. MOVE 3 TO F.
"
        )
    };
    let all: String = calls.iter().enumerate().map(|(i, call)| format!("P{i}. {}", statements(call))).collect();
    check_groups_by("gc-approximated", &[vec![source("APPROXIMATED", FUNCTION_DATA, &(all + "STOP RUN."))]], &[], Dialect::GnuCobol);
}

/// What ends the program is not left out because of a division by zero after it.
/// And RANDOM is computed only once for each statement.
#[test]
fn functions_and_division_by_zero() {
    let one_each = [
        "COMPUTE A = FUNCTION SQRT(B) / Z.", "COMPUTE A = 1 / Z + FUNCTION SQRT(B).", "COMPUTE A = FUNCTION EXP(99999).", "COMPUTE A = FUNCTION LOG(Z).",
        "COMPUTE A = FUNCTION ASIN(1.5).", "COMPUTE A = FUNCTION ANNUITY(0.1 0).", "COMPUTE A = FUNCTION PRESENT-VALUE(-1 2).", "COMPUTE A = FUNCTION RANDOM(-1).",
        "COMPUTE A = FUNCTION NUMVAL-F('1E').", "COMPUTE A = FUNCTION NUMVAL-F('1-E2').", "COMPUTE A = FUNCTION NUMVAL-F('1E12345').", "COMPUTE A = FUNCTION NUMVAL(E) / Z.",
        "COMPUTE A = FUNCTION REM(I Z) ON SIZE ERROR DISPLAY 'S'.", "COMPUTE A = FUNCTION MOD(I Z) / Z ON SIZE ERROR DISPLAY 'S'.",
        "COMPUTE A = 1 / Z + FUNCTION REM(I Z) ON SIZE ERROR DISPLAY 'S'.", "COMPUTE A = FUNCTION SQRT(B) ON SIZE ERROR DISPLAY 'S'.",
    ];
    let mut groups: Vec<_> = one_each
        .iter()
        .enumerate()
        .map(|(i, s)| vec![source(&format!("FAIL{i}"), FUNCTION_DATA, &format!("{s} DISPLAY A."))])
        .collect();
    let seeded = "COMPUTE D = FUNCTION RANDOM(42). DISPLAY D.";
    let together = [
        "COMPUTE A = FUNCTION SQRT(I) / Z DISPLAY A. COMPUTE A B ROUNDED = I / FUNCTION SIN(Z) DISPLAY A B. COMPUTE A = I / FUNCTION SQRT(I) DISPLAY A.
         COMPUTE A B = I / FUNCTION SQRT(I / Z) DISPLAY A B. DIVIDE FUNCTION SQRT(4) INTO A B DISPLAY A B. DIVIDE FUNCTION SIN(0) INTO A B DISPLAY A B.",
        "COMPUTE A = 1 / FUNCTION SQRT(Z) ON SIZE ERROR DISPLAY 'S' NOT ON SIZE ERROR DISPLAY 'O' END-COMPUTE DISPLAY A.
         COMPUTE A = 10 / FUNCTION SQRT(I) ON SIZE ERROR DISPLAY 'S' NOT ON SIZE ERROR DISPLAY 'O' END-COMPUTE DISPLAY A.
         COMPUTE A B ROUNDED = 10000 / FUNCTION SQRT(I) ON SIZE ERROR DISPLAY 'S' NOT ON SIZE ERROR COMPUTE A = 1 / Z DISPLAY 'O' END-COMPUTE DISPLAY A B.
         DIVIDE FUNCTION LOG(1) INTO A B ON SIZE ERROR COMPUTE A = FUNCTION SQRT(5) / Z DISPLAY 'S' END-DIVIDE DISPLAY A B.
         COMPUTE A = FUNCTION REM(I 4) / 3 ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY A. COMPUTE A = FUNCTION REM(17 I) ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY A.
         COMPUTE A = FUNCTION MOD(17 I) / I ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY A. COMPUTE A = FUNCTION REM(17 I) / Z ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY A.",
        "COMPUTE A B = FUNCTION RANDOM * 100 DISPLAY A B. ADD FUNCTION RANDOM TO A B DISPLAY A B. COMPUTE A = 1 / FUNCTION RANDOM DISPLAY A.
         COMPUTE A = FUNCTION RANDOM / Z DISPLAY A. DIVIDE FUNCTION RANDOM INTO A B DISPLAY A B. DIVIDE FUNCTION RANDOM BY 0.3 GIVING A REMAINDER R DISPLAY A R.
         DIVIDE 5 BY FUNCTION RANDOM GIVING I REMAINDER R DISPLAY I R. DIVIDE FUNCTION RANDOM BY Z GIVING I REMAINDER R DISPLAY I R.
         COMPUTE A = I / FUNCTION RANDOM ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY A. COMPUTE I = FUNCTION INTEGER(FUNCTION RANDOM * 6) + 1 DISPLAY I.
         IF FUNCTION RANDOM > 0.5 DISPLAY 'Y' ELSE DISPLAY 'N'. MOVE FUNCTION RANDOM TO A B R. DISPLAY A B R. COMPUTE A = FUNCTION MAX(FUNCTION RANDOM 0.5) DISPLAY A.
         PERFORM VARYING I FROM 1 BY 1 UNTIL FUNCTION RANDOM > 0.9 DISPLAY I END-PERFORM. EVALUATE TRUE WHEN FUNCTION RANDOM < 0.3 DISPLAY 1 WHEN FUNCTION RANDOM < 0.5 DISPLAY 2 WHEN OTHER DISPLAY 3 END-EVALUATE.
         DISPLAY A. COMPUTE R = FUNCTION RANDOM DISPLAY R.",
        "COMPUTE A = FUNCTION NUMVAL(X) / I * 4 DISPLAY A. COMPUTE R = FUNCTION MAX(I 1.5 A) / 7 * 3 DISPLAY R. COMPUTE R = FUNCTION REM(D 0.2) / 3 + 1 DISPLAY R.
         COMPUTE R = FUNCTION RANGE(FUNCTION SQRT(2) D A) / 7 * 1 DISPLAY R. COMPUTE R = FUNCTION SUM(FUNCTION NUMVAL('1.500') FUNCTION MIN(A 7.00)) / 7 * 1 DISPLAY R.
         ADD FUNCTION MAX(I 1.5) TO A B DISPLAY A B. DIVIDE FUNCTION NUMVAL(X) INTO A B DISPLAY A B. DIVIDE FUNCTION MIN(A 1.5) INTO D DISPLAY D.
         COMPUTE R = FUNCTION ABS(FUNCTION NUMVAL('-2.50') / 3) * FUNCTION INTEGER(FUNCTION EXP(3)) DISPLAY R. IF FUNCTION MAX(I 1.5) / I = 1 DISPLAY 'Y'.
         PERFORM FUNCTION SQRT(9) TIMES DISPLAY 'T' END-PERFORM. DIVIDE FUNCTION EXP(3) BY 0.3 GIVING I REMAINDER R DISPLAY I R.",
    ];
    for (i, s) in together.iter().enumerate() {
        groups.push(vec![source(&format!("ZERO{i}"), FUNCTION_DATA, &format!("{seeded} {s} STOP RUN."))]);
    }
    check_groups_by("gc-functions-zero", &groups, &[], Dialect::GnuCobol);
    // Without a seed it is the same each time.
    let random = "COMPUTE R = FUNCTION RANDOM DISPLAY R. COMPUTE R = FUNCTION RANDOM DISPLAY R.";
    check_groups_by("gc-random", &[vec![source("ANY", FUNCTION_DATA, random)]], &[], Dialect::GnuCobol);
}

/// Functions of whole tables, powers whose exponent is not an integer literal, and how DISPLAY
/// shows what a function of numbers gives.
#[test]
fn tables_powers_and_shown_numbers() {
    let data = format!(
        "{FUNCTION_DATA}\n01 T.\n 02 V PIC S9V9 OCCURS 5.\n01 G.\n 02 H OCCURS 3.\n  03 K PIC 99 OCCURS 2.\n01 N PIC 9 VALUE 3.\n01 W.\n 02 U PIC S99 OCCURS 1 TO 4 DEPENDING ON N.\n\
         01 M PIC S9 VALUE -2.\n01 Q PIC 9V9 VALUE 0.5.\n01 L PIC S9(18) VALUE -999999999999999999."
    );
    let fill = "MOVE 1.5 TO V(1) MOVE -2.5 TO V(2) MOVE 0.5 TO V(3) MOVE 1.5 TO V(4) MOVE 3 TO V(5).
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE I TO K(I, 1) COMPUTE K(I, 2) = 10 - I END-PERFORM. MOVE 7 TO U(1) MOVE -4 TO U(2) MOVE 9 TO U(3) MOVE 1 TO U(4).";
    let tables = "COMPUTE R = FUNCTION SUM(V(ALL)) DISPLAY R. COMPUTE R = FUNCTION SUM(1 V(ALL) A) DISPLAY R. COMPUTE R = FUNCTION MAX(V(ALL)) DISPLAY R.
        COMPUTE R = FUNCTION MIN(V(ALL) B) DISPLAY R. COMPUTE R = FUNCTION RANGE(V(ALL)) DISPLAY R. COMPUTE R = FUNCTION MEAN(V(ALL)) DISPLAY R.
        COMPUTE R = FUNCTION MEDIAN(V(ALL)) DISPLAY R. COMPUTE R = FUNCTION MIDRANGE(V(ALL)) DISPLAY R. COMPUTE R = FUNCTION VARIANCE(V(ALL)) DISPLAY R.
        COMPUTE R = FUNCTION STANDARD-DEVIATION(V(ALL)) DISPLAY R. COMPUTE I = FUNCTION ORD-MAX(V(ALL)) DISPLAY I. COMPUTE I = FUNCTION ORD-MIN(V(ALL)) DISPLAY I.
        COMPUTE R = FUNCTION SUM(K(ALL, 2)) DISPLAY R. COMPUTE R = FUNCTION SUM(K(2, ALL)) DISPLAY R. COMPUTE I = FUNCTION ORD-MAX(K(ALL, ALL)) DISPLAY I.
        COMPUTE R = FUNCTION SUM(U(ALL)) DISPLAY R. MOVE 4 TO N. COMPUTE R = FUNCTION MAX(U(ALL)) DISPLAY R. COMPUTE R = FUNCTION SUM(V(ALL)) / 3 DISPLAY R.
        IF FUNCTION SUM(V(ALL)) > 3 DISPLAY 'MORE'. MOVE 3 TO N.";
    let powers = "MOVE 2 TO A. COMPUTE R = A ** Q DISPLAY R. COMPUTE R = A ** M DISPLAY R. COMPUTE R = M ** N DISPLAY R. COMPUTE R = M ** M DISPLAY R.
        COMPUTE R = Z ** Z DISPLAY R. COMPUTE R = Z ** M DISPLAY R. COMPUTE R = B ** N DISPLAY R. COMPUTE R = 1.5 ** I DISPLAY R. COMPUTE R = (A + 1) ** (Q * 3) DISPLAY R.
        MOVE 7 TO R. COMPUTE R = M ** Q DISPLAY R. COMPUTE R = 1 / Z + M ** Q DISPLAY R. COMPUTE R2 ROUNDED = A ** 0.5 * 1000 DISPLAY R2. COMPUTE D = A ** Q DISPLAY D.
        IF A ** Q > 1.4 DISPLAY 'ROOT'. COMPUTE E = A ** I / 3 DISPLAY E.";
    let shown = "DISPLAY FUNCTION SUM(A B). DISPLAY FUNCTION SUM(I I). DISPLAY FUNCTION MAX(A B I). DISPLAY FUNCTION MIN(B A). DISPLAY FUNCTION ABS(B).
        DISPLAY FUNCTION ABS(M). DISPLAY FUNCTION ABS(D). DISPLAY FUNCTION SQRT(2). DISPLAY FUNCTION PI. DISPLAY FUNCTION INTEGER-OF-DATE(20240101).
        DISPLAY FUNCTION DATE-OF-INTEGER(1). DISPLAY FUNCTION DAY-OF-INTEGER(40). DISPLAY FUNCTION RANDOM(3). DISPLAY FUNCTION ORD-MAX(A B I).
        DISPLAY FUNCTION MOD(-7 3). DISPLAY FUNCTION REM(7.5 2). DISPLAY FUNCTION SUM(L L). DISPLAY FUNCTION SUM(L 1). DISPLAY FUNCTION INTEGER(B).
        DISPLAY FUNCTION SUM(V(ALL)) ' ' FUNCTION MEAN(1 2 4). DISPLAY FUNCTION SUM(0.10 0.20). DISPLAY FUNCTION SUM(Z Z). DISPLAY FUNCTION MEAN(L 1).";
    let groups = [tables, powers, shown]
        .iter()
        .enumerate()
        .map(|(i, p)| vec![source(&format!("TPS{i}"), &data, &format!("{fill} {p} STOP RUN."))])
        .collect::<Vec<_>>();
    check_groups_by("gc-tables-powers", &groups, &[], Dialect::GnuCobol);
    // What ends the program.
    let ends = ["MOVE 0 TO N. COMPUTE R = FUNCTION SUM(U(ALL)). DISPLAY R.", "COMPUTE R = 10 ** 9999999. DISPLAY R.", "COMPUTE R = 2 ** L. DISPLAY R."];
    let groups = ends.iter().enumerate().map(|(i, p)| vec![source(&format!("END{i}"), &data, p)]).collect::<Vec<_>>();
    check_groups_by("gc-tables-powers-end", &groups, &[], Dialect::GnuCobol);
}

/// The subscript ALL in PRESENT-VALUE and in what DISPLAY shows of a function, MEDIAN there,
/// and powers with ON SIZE ERROR, where zero to the power of zero is one, but a size error.
#[test]
fn shown_arguments_and_checked_powers() {
    let data = format!(
        "{FUNCTION_DATA}\n01 T.\n 02 V PIC S9V9 OCCURS 5.\n01 G.\n 02 H OCCURS 3.\n  03 K PIC 99 OCCURS 2.\n01 N PIC 9 VALUE 3.\n01 W.\n 02 U PIC S99 OCCURS 1 TO 4 DEPENDING ON N.\n\
         01 M PIC S9 VALUE -2.\n01 Q PIC 9V9 VALUE 0.5.\n01 S PIC 99."
    );
    let fill = "MOVE 1.5 TO V(1) MOVE -2.5 TO V(2) MOVE 0.5 TO V(3) MOVE 1.5 TO V(4) MOVE 3 TO V(5).
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE I TO K(I, 1) COMPUTE K(I, 2) = 10 - I END-PERFORM. MOVE 7 TO U(1) MOVE -4 TO U(2) MOVE 9 TO U(3) MOVE 1 TO U(4). MOVE 7 TO I.";
    let shown = "DISPLAY FUNCTION MAX(V(ALL)). DISPLAY FUNCTION MIN(1 V(ALL) B). DISPLAY FUNCTION MAX(K(ALL, ALL)). DISPLAY FUNCTION MIN(K(2, ALL)).
        DISPLAY FUNCTION MAX(U(ALL)) ' ' FUNCTION MIN(U(ALL)). DISPLAY FUNCTION MEDIAN(V(ALL)). DISPLAY FUNCTION MEDIAN(U(ALL)). MOVE 4 TO N.
        DISPLAY FUNCTION MEDIAN(U(ALL)). DISPLAY FUNCTION MEDIAN(A B I). DISPLAY FUNCTION MEDIAN(A B I Z). DISPLAY FUNCTION MEDIAN(B 2 A).
        DISPLAY FUNCTION MEDIAN(D F A). DISPLAY FUNCTION MEDIAN(0.50 Q 1). DISPLAY FUNCTION MEDIAN(1 V(ALL) 2). DISPLAY FUNCTION MAX(V(ALL) FUNCTION ABS(M)).
        COMPUTE R = FUNCTION PRESENT-VALUE(0.1 V(ALL)) DISPLAY R. COMPUTE R = FUNCTION PRESENT-VALUE(Q V(ALL) 2 K(ALL, 1)) DISPLAY R.
        COMPUTE R2 = FUNCTION PRESENT-VALUE(B U(ALL)) DISPLAY R2.";
    let powers = "COMPUTE R = Z ** Z ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY R.
        COMPUTE R = A ** Q ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-COMPUTE DISPLAY R.
        MOVE 7 TO R. COMPUTE R = M ** Q ON SIZE ERROR DISPLAY 'NONE' END-COMPUTE DISPLAY R.
        COMPUTE R R2 = Z ** Z + 1 ON SIZE ERROR DISPLAY 'BOTH' END-COMPUTE DISPLAY R ' ' R2.
        COMPUTE S = 10 ** (Q * 6) ON SIZE ERROR DISPLAY 'LARGE' END-COMPUTE DISPLAY S.
        COMPUTE S = Z ** Z * 100 ON SIZE ERROR DISPLAY 'BOTH' END-COMPUTE DISPLAY S.
        COMPUTE S = (A + 1) ** (Q * 2) ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-COMPUTE DISPLAY S.
        COMPUTE D = D ** 0.5 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY D.
        COMPUTE S = FUNCTION ABS(M) ** Z ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY S.
        COMPUTE S = Z ** Q ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY S.
        COMPUTE R = Z ** M ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY R.
        COMPUTE S = 1 / Z + Z ** Z ON SIZE ERROR DISPLAY 'ZERO' END-COMPUTE DISPLAY S.
        COMPUTE S = FUNCTION RANDOM * 0 + Z ** Z ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY S.";
    let groups = [shown, powers]
        .iter()
        .enumerate()
        .map(|(i, p)| vec![source(&format!("SCP{i}"), &data, &format!("{fill} {p} STOP RUN."))])
        .collect::<Vec<_>>();
    check_groups_by("gc-shown-powers", &groups, &[], Dialect::GnuCobol);
}

/// The class with the functions is only there if it is needed.
#[test]
fn how_functions_look() {
    let made = |statement: &str| translated_together(&[source("T", FUNCTION_DATA, statement)], Dialect::GnuCobol).unwrap().remove(0);
    let c = made("COMPUTE A = FUNCTION SQRT(B) / I. COMPUTE R = FUNCTION MEAN(A B). COMPUTE A ROUNDED = 100 * FUNCTION SIN(A).");
    for line in [
        "a = Functions.sqrt(b).divide(Functions.divisor(BigDecimal.valueOf(i)), 4, RoundingMode.DOWN);",
        "} catch (Functions.DivisionByZero e) {",
        "r = Cobol.truncate(Functions.mean(a.setScale(4), b.setScale(2)), 4, 34);",
        "a = BigDecimal.valueOf(100).multiply(Functions.sin(a)).setScale(4, RoundingMode.HALF_UP);",
    ] {
        assert!(c.source.contains(line), "{line}
{}", c.source);
    }
    // Its own code needs Functions only where a function has no exact result; the runtime of a program with a main
    // has it anyway, as main reads the description of the input with the classes of EXEC SQL (T0461).
    assert!(c.uses_functions);
    assert!(!made("COMPUTE A = FUNCTION ABS(B) / I.").uses_functions);
    let names = |c| cobaltite_java::runtime(&[c]).iter().map(|r| r.0).collect::<Vec<_>>();
    assert_eq!(names(c), ["CobolSql", "CobolDescription", "CobolDatabase", "Unspecified", "Cobol", "HexFloat", "Functions"]);
}

/// COMP-5 without a sign in 8 bytes, with and without decimals, holds more than a `long` of Java (T0649).
#[test]
fn unsigned_comp_5_of_8_bytes() {
    let data = "01 P PIC 9(16)V99 COMP-5 VALUE 1234567890123456.78.\n01 N PIC 9(18) COMP-5 VALUE 999999999999999999.\n01 T.\n 05 E PIC 9(18) COMP-5 OCCURS 2.\n01 X PIC 9(20).";
    let procedure = "DISPLAY P. DISPLAY N. MOVE N TO E(1) E(2). ADD 1 TO E(2). COMPUTE X = E(1) + E(2). DISPLAY X. IF E(2) > E(1) DISPLAY 'MORE'. MULTIPLY 9 BY N. ADD N TO N. MOVE N TO X. DISPLAY X. STOP RUN.";
    check_groups_by("gc-unsigned-8", &[vec![source("UNSIGNED8", data, procedure)]], &[], Dialect::GnuCobol);
}

#[test]
fn what_is_refused() {
    let refused = |source: String, expected: &str| {
        let errors = translated_together(&[source], Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == &format!("not supported in Java: {expected}")), "{errors:?}");
    };
    let table = "01 T.\n02 E PIC 9 OCCURS 5.";
    refused(source("T", table, "DISPLAY T(FUNCTION INTEGER(FUNCTION RANDOM * 4) + 1:1)."), "FUNCTION RANDOM in a subscript, a position or a length");
    refused(source("T", table, "DISPLAY FUNCTION MEDIAN(E(1) FUNCTION RANDOM E(3))."), "DISPLAY of FUNCTION MEDIAN of FUNCTION RANDOM");
    let cd = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nCOMMUNICATION SECTION.\nCD O FOR OUTPUT STATUS KEY IS S.\nPROCEDURE DIVISION.\nPURGE O.";
    refused(cd.into(), "the communication module, which O is for");
    refused(source("T", "01 X PIC X.", "DISPLAY FUNCTION EXCEPTION-STATUS."), "a function for exceptions");
    refused(source("T", "01 X PIC X.", "DISPLAY FUNCTION MODULE-ID."), "a function for the program itself");
}

/// Java has the rules for SORT only as one of the compilers does.
#[test]
fn rules_of_both_compilers() {
    let refused = |text: &str, change: fn(&mut cobaltite_semantics::Rules), expected: &str| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::GnuCobol)).clone();
        change(&mut rules);
        let options = cobaltite_java::Options { utf8: true, ..Default::default() };
        let model = common::model_with(text, cobaltite_semantics::Options { rules: rules.into(), ..cobaltite_semantics::Options::of(Dialect::GnuCobol) });
        let errors = cobaltite_java::translate(&[&model], options).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.text.ends_with(expected)), "{errors:?}");
    };
    let files = with_files(
        "T",
        "SELECT F ASSIGN TO 'F' RELATIVE. SELECT W ASSIGN TO 'W'.",
        "FD F.\n01 R PIC X(5).\nSD W.\n01 K PIC X(5).",
        "",
        "SORT W ASCENDING K USING F GIVING F.",
    );
    refused(&files, |r| r.run.sorts_whole_area = Some(false), "SORT by the rule run.sort.records = \"as-released\"");
}

#[test]
fn names_for_devices() {
    let source = |name: &str, names: &str, procedure: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3).\nPROCEDURE DIVISION.\n{procedure}"
    );
    let named = source("DEVICES", "SYSIN IS INP SYSOUT IS OUTP SYSERR IS CONSOLE", "ACCEPT X FROM INP. DISPLAY X UPON OUTP. DISPLAY 'E' UPON CONSOLE. STOP RUN.");
    check_groups_by("devices", &[vec![named]], &[], Dialect::Ibm);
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
    let checked = "MOVE 99999 TO N OF B ADD CORR A TO B ON SIZE ERROR DISPLAY 'SE' END-ADD DISPLAY N OF B ' ' Q OF B. STOP RUN.";
    check_groups_by("corresponding-checked", &[vec![source("CHECKED", data, checked)]], &[], Dialect::Ibm);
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
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        let data = "01 N PIC 9.\nREPORT SECTION.\nRD Q PAGE 10.\n01 D TYPE DE LINE PLUS 1.\n 03 COLUMN 1 PIC 9 SOURCE N.";
        let procedure = "OPEN OUTPUT F. INITIATE Q. GENERATE D. TERMINATE Q.";
        let text = with_files("T", "SELECT F ASSIGN TO 'f'.", "FD F REPORT IS Q.", data, procedure);
        // Reports are translated: see `reports.rs`.
        translated_together(&[text], dialect).unwrap_or_else(|e| panic!("{e:?}"));
    }
    // Only a SORT file is still refused with them: see `lengths_by_record_contains` for the others.
    let sort = |fd: &str, expected: &str| {
        let text = with_files("T", "SELECT F ASSIGN TO 'f'.", &format!("SD F {fd}"), "01 N PIC 9.", "STOP RUN.");
        let errors = translated_together(&[text], Dialect::Ibm).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported in Java: {expected}"))), "{fd} {errors:?}");
    };
    sort("RECORD CONTAINS 5.\n01 R PIC X(3).", "RECORD CONTAINS with more characters than in the records of F");
    sort("RECORD CONTAINS 5.\n01 R PIC X(3).\n01 Q PIC X(5).", "records with fewer characters than RECORD CONTAINS has in F");
    // A file without records is refused before Java, by the lowering.
    let text = with_files("T", "SELECT F ASSIGN TO 'f'.", "FD F RECORD CONTAINS 5.", "01 N PIC 9.", "OPEN OUTPUT F. CLOSE F. STOP RUN.");
    let errors = translated_together(&[text], Dialect::Ibm).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("F has no records")), "{errors:?}");
}

/// RECORD CONTAINS with more characters than a record has. For IBM all records have the length of
/// the clause, and WRITE of a shorter one gives the file what the record area has after it; for
/// GnuCOBOL each record keeps its own length. The storage for the records is as long as the clause,
/// and READ fills it. As `lengths_by_record_contains` of the interpreter's tests, and REWRITE too.
/// SC27-8713-03 (Enterprise COBOL 6.4 Language Reference), pp. 186-187: format 1 of the RECORD clause gives
/// "the number of bytes contained in each record in the file".
#[test]
fn lengths_by_record_contains() {
    let data = "01 S PIC XX.\n01 W PIC X(9).";
    let one = "OPEN OUTPUT F. WRITE R FROM 'abc'. DISPLAY S. CLOSE F. OPEN INPUT F. MOVE ALL '-' TO W. READ F INTO W.\n\
               DISPLAY S ' ' R '|' W '|'. CLOSE F. OPEN I-O F. READ F. MOVE 'xyz' TO R. REWRITE R. DISPLAY S. CLOSE F.\n\
               OPEN INPUT F. READ F. DISPLAY S ' ' R. CLOSE F. STOP RUN.";
    // Not REWRITE: a LINE SEQUENTIAL file is not opened I-O (refused in Java).
    let lines = "OPEN OUTPUT F. WRITE R FROM 'abc'. DISPLAY S. CLOSE F. OPEN INPUT F. MOVE ALL '-' TO W. READ F INTO W.\n\
                 DISPLAY S ' ' R '|' W '|'. CLOSE F. STOP RUN.";
    let two = "OPEN OUTPUT F. WRITE Q FROM 'defgh'. WRITE R FROM 'abc'. CLOSE F.\n\
               OPEN INPUT F. READ F INTO W. DISPLAY W '|'. READ F INTO W. DISPLAY W '|' Q '|'. CLOSE F. STOP RUN.";
    let cases = [
        ("", "RECORD CONTAINS 5 CHARACTERS.\n01 R PIC X(3).", one),
        ("ORGANIZATION LINE SEQUENTIAL", "RECORD 5.\n01 R PIC X(3).", lines),
        ("ORGANIZATION RELATIVE", "RECORD 5.\n01 R PIC X(3).", one),
        ("", "RECORD 5.\n01 R PIC X(3).\n01 Q PIC X(5).", two),
        ("", "RECORD 2 TO 3.\n01 R PIC X(3).", one),
    ];
    for (i, dialect) in [Dialect::GnuCobol, Dialect::Ibm].into_iter().enumerate() {
        let group = cases.iter().enumerate().map(|(n, (kind, fd, procedure))| {
            let select = format!("SELECT F ASSIGN TO '@/f{n}' {kind} FILE STATUS S.");
            with_files(&format!("CONTAINS{n}"), &select, &format!("FD F {fd}"), data, procedure)
        });
        let groups: Vec<Vec<String>> = group.map(|g| vec![g]).collect();
        check_groups_by(&format!("record-contains-{i}"), &groups, &[], dialect);
    }
}

/// LINAGE: lines on logical pages, END-OF-PAGE and LINAGE-COUNTER. Only
/// GnuCOBOL goes on after numbers of lines which are not valid, and has an end
/// of a page without LINAGE, which is never reached.
#[test]
fn pages() {
    let select = "SELECT F ASSIGN TO '@/f#' STATUS S. SELECT G ASSIGN TO '@/g#' STATUS S. SELECT H ASSIGN TO '@/h#' STATUS S.";
    let files = "FD F LINAGE 5 FOOTING 4 TOP 1 BOTTOM 2.\n01 R PIC X(5).\nFD G LINAGE N LINES FOOTING M TOP T.\n01 Q PIC X(4).\nFD H.\n01 P PIC X(3).";
    let data = "01 S PIC XX.\n01 N PIC 99 VALUE 4.\n01 M PIC 99 VALUE 3.\n01 T PIC 9 VALUE 2.\n01 I PIC 99.\n01 C PIC 99.";
    let programs = [
        "OPEN OUTPUT F. PERFORM VARYING I FROM 1 BY 1 UNTIL I > 12 WRITE R FROM I AT EOP DISPLAY 'EOP ' LINAGE-COUNTER OF F
            NOT AT EOP DISPLAY 'LINE ' LINAGE-COUNTER OF F END-WRITE END-PERFORM. CLOSE F.",
        "OPEN OUTPUT F. WRITE R FROM 'a' AFTER 2 LINES. WRITE R FROM 'b' BEFORE ADVANCING 1 LINE. WRITE R FROM 'c' AFTER 0 LINES.
            WRITE R FROM 'd' AFTER 3 LINES END-OF-PAGE DISPLAY 'END' END-WRITE. WRITE R FROM 'e' AFTER PAGE.
            WRITE R FROM 'f' BEFORE PAGE. MOVE LINAGE-COUNTER IN F TO C. DISPLAY C. IF LINAGE-COUNTER OF F = 1 DISPLAY 'TOP'. CLOSE F.",
        "OPEN OUTPUT G. WRITE Q FROM 'x'. MOVE 6 TO N. MOVE 1 TO T. WRITE Q FROM 'y' AFTER ADVANCING 4 LINES.
            WRITE Q FROM 'z' AFTER PAGE. DISPLAY LINAGE-COUNTER OF G. WRITE Q FROM 'w' AFTER 6 LINES AT EOP DISPLAY 'EOP G' END-WRITE.
            DISPLAY LINAGE-COUNTER OF G. CLOSE G.",
    ];
    let more = [
        "MOVE 0 TO N. OPEN OUTPUT G. DISPLAY S. WRITE Q FROM 'x'. DISPLAY S. CLOSE G. MOVE 2 TO N. OPEN OUTPUT G.
            MOVE 0 TO N. WRITE Q FROM 'x' AFTER PAGE. DISPLAY S. WRITE Q FROM 'y' BEFORE 1 LINE. DISPLAY S. CLOSE G.",
        "OPEN OUTPUT H. WRITE P FROM 'a' AT EOP DISPLAY 'EOP' NOT AT EOP DISPLAY 'NOT EOP' END-WRITE. CLOSE H.",
    ];
    let one = |(i, p): (usize, &&str)| {
        let procedure = format!("{p} STOP RUN.");
        vec![with_files(&format!("PAGES{i}"), select, files, data, &procedure).replace('#', &i.to_string())]
    };
    let ibm: Vec<_> = programs.iter().enumerate().map(one).collect();
    check_groups_by("pages-ibm", &ibm, &[], Dialect::Ibm);
    let gc: Vec<_> = programs.iter().chain(&more).enumerate().map(one).collect();
    check_groups_by("pages-gc", &gc, &[], Dialect::GnuCobol);
}

/// Numbers BY VALUE, and numeric literals as arguments.
#[test]
fn passing_values() {
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC S9(9) COMP-5.\n01 Y PIC 9(4) COMP-5.\n01 Z COMP-2.\n01 V PIC S9(18) COMP-5.\n01 W PIC S9(9) COMP-5.\n\
        PROCEDURE DIVISION USING BY VALUE X Y Z V BY REFERENCE W.\nDISPLAY X ' ' Y ' ' Z ' ' V ' ' W. ADD 1 TO X Y Z.\nMOVE 4 TO RETURN-CODE.\nGOBACK.\n";
    let data = "01 N PIC S9(9) COMP-5 VALUE -7.\n01 H PIC 9(4) COMP-5 VALUE 300.\n01 D COMP-2 VALUE 1.5.\n01 L PIC S9(18) COMP-5 VALUE 12345678901.";
    let main = "CALL 'SUB' USING BY VALUE N H D L BY REFERENCE N. DISPLAY N H D. CALL 'SUB' USING BY VALUE -3 H D 1.50 BY CONTENT 12. CALL 'SUB' USING BY VALUE LENGTH OF N 70006 D 99999999999 BY REFERENCE -5 RETURNING NOTHING. DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE. STOP RUN.";
    check_groups_by("gc-values", &[vec![source("VALUES", data, main), sub.to_string()]], &[], Dialect::GnuCobol);
    let refused = |call: &str, expected: &str| {
        let errors = translated_together(&[source("T", &format!("{data}\n01 P PIC 9(3) COMP-3 VALUE 1."), call), sub.to_string()], Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == &format!("not supported in Java: {expected}")), "{errors:?}");
    };
    refused("CALL 'SUB' USING BY VALUE P H D L BY REFERENCE N.", "CALL with P BY VALUE, which is not described as the parameter");
    // RETURNING gets the RETURN-CODE of the program, and that of the one which calls stays.
    let data = format!("{data}\n01 S PIC S99 VALUE 0.\n01 F COMP-2.");
    let main = "MOVE 9 TO RETURN-CODE. CALL 'SUB' USING BY VALUE N H D L BY REFERENCE N RETURNING N. DISPLAY N ' ' RETURN-CODE. \
        CALL 'SUB' USING BY VALUE N H D L BY REFERENCE N RETURNING S. DISPLAY S. \
        CALL 'SUB' USING BY VALUE N H D L BY REFERENCE N RETURNING F. DISPLAY F. MOVE 0 TO RETURN-CODE. STOP RUN.";
    check_groups_by("gc-returning", &[vec![source("GIVEN", &data, main), sub.to_string()]], &[], Dialect::GnuCobol);
}

/// A pointer has the area of a record and a place in it (see tests/pointers.rs).
#[test]
fn pointers() {
    let data = "01 P USAGE POINTER.\n01 X PIC X VALUE 'A'.";
    let procedure = "SET P TO ADDRESS OF X. IF P = ADDRESS OF X DISPLAY 'SAME' END-IF. DISPLAY X.";
    check_groups_by("gc-pointers", &[vec![source("GCPTR", data, procedure)]], &[], Dialect::GnuCobol);
    check_groups_by("ibm-pointers", &[vec![source("IBMPTR", data, procedure)]], &[], Dialect::Ibm);
}

/// DISPLAY of MAX and MIN with RANDOM among the arguments shows the one which was found, as the
/// interpreter computes them again from the same random numbers; RANDOM goes on after them.
#[test]
fn shown_arguments_of_random() {
    let data = "01 A PIC S9V99 VALUE 0.5.\n01 R PIC 9V9(6).";
    let procedure = "DISPLAY FUNCTION MAX(FUNCTION RANDOM, A, FUNCTION RANDOM). DISPLAY FUNCTION MIN(FUNCTION RANDOM, A).
        COMPUTE R = FUNCTION RANDOM. DISPLAY R. DISPLAY FUNCTION MAX(FUNCTION RANDOM(3), FUNCTION RANDOM).
        COMPUTE R = FUNCTION RANDOM. DISPLAY R.";
    check_groups_by("shown-random", &[vec![source("SHOWNRND", data, procedure)]], &[], Dialect::GnuCobol);
}

/// INSPECT counts the digits of a number with a sign, without it, also of one
/// with more digits than a `long` has.
#[test]
fn inspected_signed_numbers() {
    let data = "01 S PIC S9(5) VALUE -12345.\n01 B PIC S9(20) VALUE -50000000000000000005.\n01 N PIC 99 VALUE 0.\n01 M PIC 99 VALUE 0.";
    let procedure = "INSPECT S TALLYING N FOR ALL '-' M FOR ALL '5'. DISPLAY N M.
        MOVE ZERO TO M INSPECT B TALLYING M FOR ALL '5' ALL '0' BEFORE '5'. DISPLAY M. STOP RUN.";
    check_groups_by("gc-inspect-signed", &[vec![source("SIGNED", data, procedure)]], &[], Dialect::GnuCobol);
}

/// Numbers whose characters are not digits are read as the interpreter reads them, by
/// `run.invalid-zoned`: with the last four bits of each for GnuCOBOL, and else the program ends.
#[test]
fn numbers_which_are_not_digits() {
    let data = "01 X PIC X(3).\n01 N REDEFINES X PIC 9(3).\n01 Y PIC X(3).\n01 SN REDEFINES Y PIC S9(3).\n\
                01 Z PIC X(4).\n01 LS REDEFINES Z PIC S9(3) SIGN LEADING SEPARATE.\n01 D PIC S9(4) SIGN LEADING SEPARATE.";
    let cases = [
        "MOVE 'AB1' TO X. COMPUTE D = N. DISPLAY D. IF N = 121 DISPLAY 'EQUAL'.",
        "MOVE ' 1 ' TO X. COMPUTE D = N + 1. DISPLAY D.",
        "MOVE '1?2' TO X. COMPUTE D = N * 2. DISPLAY D.",
        "MOVE '12}' TO Y. COMPUTE D = SN. DISPLAY D.",
        "MOVE '12:' TO Y. IF SN > 125 DISPLAY 'MORE'.",
        "MOVE '*012' TO Z. COMPUTE D = LS. DISPLAY D.",
        "MOVE '-1A2' TO Z. ADD LS TO D. DISPLAY D.",
        "MOVE '12p' TO Y. MOVE '-012' TO Z. COMPUTE D = SN + LS. DISPLAY D.",
    ];
    for (dialect, by) in [(Dialect::GnuCobol, "GC"), (Dialect::Ibm, "IB"), (Dialect::MicroFocus, "MF")] {
        let groups: Vec<_> = cases.iter().enumerate().map(|(n, c)| vec![source(&format!("ZONED{by}{n}"), data, &format!("{c} STOP RUN."))]).collect();
        check_groups_by(&format!("zoned-{by}"), &groups, &[], dialect);
    }
}

/// run.zoned-moves = "by-characters" (cobc 3.2, measured 2026-12-23; `zoned_moves` and `zoned_moves_to_characters` of
/// the interpreter's tests): Java moves the value of a zoned number whose characters are digits, as the interpreter, and
/// to binary items also of one whose characters are not, and to items of characters the digits.
/// Where the interpreter moves the characters of a zoned number which are not digits, keeps a space where the sign is,
/// makes a sign which is not valid valid in the source, or keeps a negative zero, Java refuses with a text of its own; to numeric edited and
/// packed items, and to a target over the source, both refuse with the same text.
#[test]
fn zoned_moves() {
    let data = "01 X3 PIC X(3).\n01 U3 REDEFINES X3 PIC 999.\n01 XS PIC X(3).\n01 S3 REDEFINES XS PIC S999.\n\
                01 A4 PIC 9999.\n01 S4 PIC S9999 SIGN LEADING SEPARATE.\n01 B4 PIC S9(4) BINARY.\n01 Z4 PIC ZZZ9.\n\
                01 P4 PIC S9(4) COMP-3.\n01 X5 PIC X(5).\n01 XE PIC XBXXX.\n01 XL PIC X(4).\n\
                01 LS REDEFINES XL PIC S999 SIGN LEADING SEPARATE.\n01 S9 PIC S999.\n\
                01 OV PIC X(4).\n01 OS REDEFINES OV PIC S999.\n01 OW REDEFINES OV PIC 9999.";
    let cases = [
        "MOVE '123' TO X3. MOVE U3 TO A4 S4 Z4 P4 X5. DISPLAY A4 ' ' S4 ' ' Z4 ' ' P4 ' ' X5.",
        "MOVE '12y' TO XS. MOVE S3 TO A4 S4 Z4 P4 X5 B4. DISPLAY A4 ' ' S4 ' ' Z4 ' ' P4 ' ' X5 ' ' B4.",
        "MOVE '1?2' TO X3. MOVE U3 TO B4. DISPLAY B4. MOVE '12:' TO XS. MOVE S3 TO B4. DISPLAY B4 ' ' XS.",
        // cobc 3.2 gives 1 29.
        "MOVE '12y' TO XS. MOVE S3 TO XE. DISPLAY XE ' ' XS. MOVE '123' TO X3. MOVE U3 TO XE. DISPLAY XE.",
        "MOVE '-012' TO XL. MOVE LS TO S9 XE. DISPLAY S9 ' ' XE.",
    ];
    let groups: Vec<_> = cases.iter().enumerate().map(|(n, c)| vec![source(&format!("ZMOVE{n}"), data, &format!("{c} STOP RUN."))]).collect();
    check_groups_by("gc-zoned-moves", &groups, &[], Dialect::GnuCobol);
    let refused = [
        ("MOVE '12A' TO X3. MOVE U3 TO A4.", "whose characters are not all digits, to A4"),
        ("MOVE '12:' TO XS. MOVE S3 TO S4.", "whose characters are not all digits, to S4"),
        ("MOVE '12A' TO X3. MOVE U3 TO Z4.", "a numeric edited item"),
        ("MOVE '1?2' TO X3. MOVE U3 TO P4.", "a packed item"),
        // The interpreter moves 120 and makes the source 120, as cobc 3.2 does.
        ("MOVE '12:' TO XS. MOVE S3 TO X5.", "whose characters are not all digits, to X5"),
        // The interpreter moves 1 A2, as cobc 3.2 does; Java's characters of the number have 1 12.
        ("MOVE '1A2' TO XS. MOVE S3 TO XE.", "whose characters are not all digits, to XE"),
        // The interpreter moves 12 and the space, as cobc 3.2 does; Java's characters of the number have 120.
        ("MOVE '12 ' TO X3. MOVE U3 TO X5.", "whose characters are not all digits, to X5"),
        // The interpreter moves 00p, as cobc 3.2 does; Java's value has no sign.
        ("MOVE '-000' TO XL. MOVE LS TO S9.", "which is a negative zero, to S9"),
        ("MOVE '123 ' TO OV. MOVE OS TO OW.", "shares bytes with it"),
    ];
    let groups: Vec<_> = refused
        .iter()
        .enumerate()
        .map(|(n, (c, _))| vec![source(&format!("ZREF{n}"), data, &format!("DISPLAY 'BEFORE'. {c} DISPLAY 'AFTER'. STOP RUN."))])
        .collect();
    let failures = common::java_failures("gc-zoned-moves-refused", &groups, Dialect::GnuCobol);
    assert_eq!(failures.matches("not supported in Java: a MOVE of ").count(), 6, "{failures}");
    assert_eq!(failures.matches(cobaltite_runtime::ZONED_OVERLAP).count(), 1, "{failures}");
    for (n, (_, what)) in refused.iter().enumerate() {
        let text = match *what {
            "a numeric edited item" | "a packed item" => cobaltite_runtime::zoned_move_text(what),
            other => other.to_string(),
        };
        let count = refused.iter().filter(|(_, w)| *w == *what).count();
        assert_eq!(failures.matches(&text).count(), count, "{n} {what}: {failures}");
    }
}

/// T0462: a minus sign right after a closing quote concatenates for GnuCOBOL (cobc 3.2 displays `AB`
/// and `ABC`, measured 2026-12-25), in Java as with the interpreter.
#[test]
fn a_minus_sign_after_a_closing_quote() {
    let procedure = "DISPLAY 'A'-'B'. DISPLAY 'A'-'B'-'C'. MOVE 'A'-'B' TO B. DISPLAY B '|'. STOP RUN.";
    check_groups_by("gc-minus", &[vec![source("MINUS", "01 B PIC X(4).", procedure)]], &[], Dialect::GnuCobol);
}

/// T0480: for GnuCOBOL, a minus sign with a space after it concatenates too, `C- 2` subtracts and
/// `C=5` compares (cobc 3.2 displays `AB`, `ABCD`, `0003` and `Y`, measured 2026-12-25), also with `C-` at the end of a line, in Java as
/// with the interpreter; ZERO in a concatenation expression is refused when the program is
/// translated, as when it is lowered for the interpreter.
#[test]
fn a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation() {
    let data = "01 B PIC X(4).\n01 C PIC 9 VALUE 5.\n01 A PIC 9(4).\n01 H PIC XX.";
    let procedure = "DISPLAY 'A'- 'B'. DISPLAY 'AB'-'C'- 'D'. MOVE 'A'- 'B' TO B. DISPLAY B '|'.\n\
                     MOVE 'A' & HIGH-VALUE TO H. DISPLAY H(1:1).\n\
                     COMPUTE A = C- 2. DISPLAY A. COMPUTE A = C-\n1. DISPLAY A. IF C=5 DISPLAY 'Y' END-IF. STOP RUN.";
    check_groups_by("gc-minus-space", &[vec![source("MINUSSP", data, procedure)]], &[], Dialect::GnuCobol);
    for joined in ["'A' & ZERO", "'A'-ZEROES", "ZERO & 'A'"] {
        let program = source("ZEROCAT", "", &format!("DISPLAY {joined}.\nSTOP RUN."));
        let errors = translated_together(&[program], Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("is numeric, and a concatenation expression of GnuCOBOL joins only literals of the same category")), "{joined}: {errors:?}");
    }
}

/// A MOVE to several items reads an item without a subscript or reference modification again for each of them, measured with
/// cobc 3.2 (`cobc -x -free`): CALLS-603 to 605 of design/cases/calls.tsv.
#[test]
fn a_plain_sender_is_read_again_for_each_item() {
    let program = |data: &str, linkage: &str, procedure: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n{linkage}PROCEDURE DIVISION.\n{procedure} STOP RUN.\n")
    };
    let data = "01 X.\n 05 X1 PIC X(2) VALUE 'ab'.\n 05 X2 PIC X(6) VALUE 'cdefgh'.\n01 Y PIC X(8).";
    let linkage = "LINKAGE SECTION.\n01 B PIC X(6).\n";
    let redefined = "01 X PIC X(8) VALUE 'abcdefgh'.\n01 R REDEFINES X.\n 05 FILLER PIC XX.\n 05 B PIC X(6).\n01 Y PIC X(8).";
    for (what, source, shown) in [
        ("read-again", program(data, linkage, "SET ADDRESS OF B TO ADDRESS OF X2. MOVE X TO B Y. DISPLAY Y '/' X."), "ababcdef/ababcdef"),
        ("read-again-back", program(data, linkage, "SET ADDRESS OF B TO ADDRESS OF X2. MOVE B TO X Y. DISPLAY Y '/' X."), "efgh    /cdefgh  "),
        ("read-again-redefined", program(redefined, "", "MOVE X TO B Y. DISPLAY Y '/' X."), "ababcdef/ababcdef"),
    ] {
        assert_eq!(interpreted_by(&[source.clone()], Dialect::GnuCobol).trim_end_matches('\n'), shown, "{what}");
        check_groups_by(what, &[vec![source]], &[], Dialect::GnuCobol);
    }
}
