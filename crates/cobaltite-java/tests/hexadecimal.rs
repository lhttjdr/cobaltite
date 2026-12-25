//! COMP-1 and COMP-2 of IBM, which are hexadecimal, and what it computes in
//! floating point: the same in Java as with the interpreter.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_all, check_groups, interpreted_by, source, translated, translated_together, with_files, with_rules};

/// The bytes of F, F2, D and D2 are also numbers.
const DATA: &str = "01 R.\n 02 F COMP-1 VALUE 1.1E0.\n 02 F2 COMP-1 VALUE -300.25E0.\n 02 D COMP-2 VALUE 0.7E0.\n 02 D2 COMP-2 VALUE ZERO.\n\
    01 RB REDEFINES R.\n 02 B1 PIC S9(9) COMP-5.\n 02 B2 PIC S9(9) COMP-5.\n 02 B3 PIC S9(18) COMP-5.\n 02 B4 PIC S9(18) COMP-5.\n\
    01 X COMP-2 VALUE -1.25E-2.\n01 Y COMP-1 VALUE 2.5E0.\n01 A PIC S9(5)V99 VALUE 1.5.\n01 C PIC S9(3)V9(5) COMP-3 VALUE -2.\n01 I PIC 9(3) VALUE 3.\n\
    01 N PIC S9(4) COMP-5 VALUE 0.\n01 U PIC 9(4) COMP-5 VALUE 0.\n01 L PIC SV9(12) VALUE 0.\n01 W PIC S9(18) VALUE 0.\n01 E PIC -(5)9.99.\n01 P PIC ZZ9PP.\n\
    01 G.\n 02 GF COMP-1.\n 02 GD COMP-2 VALUE 1.5E0.\n 02 GX PIC X(3) VALUE 'x'.\n01 H.\n 02 HX PIC X(15).\n\
    01 T.\n 02 TD COMP-2 OCCURS 4 VALUE 0.25E0.\n 02 TF COMP-1 OCCURS 3.";

const SHOW: &str = "DISPLAY F ' ' F2 ' ' D ' ' D2 ' ' B1 ' ' B2 ' ' B3 ' ' B4.";

/// Each of them is a program.
fn check(what: &str, all: &[&str]) {
    let one = |(i, s): (usize, &&str)| vec![source(&format!("HEX{i}"), DATA, &format!("{} STOP RUN.", s.replace("SHOW.", SHOW)))];
    check_groups(what, &all.iter().enumerate().map(one).collect::<Vec<_>>(), &[]);
}

#[test]
fn moves() {
    check("hex-moves", &[
        "SHOW. MOVE 0.1 TO F D SHOW. MOVE 16777217 TO F D SHOW. MOVE -118.625 TO F D SHOW. MOVE 15.9999999999999999 TO F D SHOW. MOVE 1.5E70 TO F D SHOW.
         MOVE -5.4E-79 TO F D SHOW. MOVE ZERO TO F D SHOW. MOVE 7.2E75 TO D2 MOVE 99999999.9 TO F2 SHOW.",
        // 9 digits of COMP-1 and 18 of COMP-2, which are always rounded.
        "MOVE 0.1 TO F D MOVE F TO L DISPLAY L MOVE D TO L DISPLAY L. MOVE F2 TO A C I N W E DISPLAY A C I N W E. MOVE -1.256E0 TO D MOVE D TO E A I DISPLAY E A I.
         MOVE 123456.5E0 TO D MOVE D TO A N U I P DISPLAY A N U I P. MOVE 1.0E40 TO D MOVE D TO W N U A DISPLAY W N U A. MOVE 1.5E30 TO A DISPLAY A.",
        "MOVE A TO F D MOVE C TO F2 D2 SHOW. MOVE 123456789012345678 TO W MOVE W TO F D SHOW. MOVE D TO F2 MOVE F2 TO D2 SHOW. MOVE I TO F D SHOW.",
        "DISPLAY X ' ' Y ' ' GF ' ' TD(4) TF(3). MOVE 1.0E-50 TO X. DISPLAY X. MOVE 123456789.1234 TO Y. DISPLAY Y.",
    ]);
}

#[test]
fn arithmetic() {
    check("hex-arithmetic", &[
        "COMPUTE D = 1 / 3 COMPUTE F = 2 / 3 SHOW. COMPUTE A = D DISPLAY A. COMPUTE D ROUNDED = D * 3 SHOW. COMPUTE I = 3.0E0 * 2.5 DISPLAY I. COMPUTE E = F DISPLAY E.
         ADD 0.5 TO F D SUBTRACT 1 FROM D MULTIPLY 2 BY D DIVIDE 4 INTO F SHOW. ADD D F GIVING F2 D2 A C SHOW. DISPLAY A C. DIVIDE D BY 7 GIVING D2 F2 N L SHOW. DISPLAY N L.
         ADD F TO A C I DISPLAY A C I. COMPUTE D2 F2 A = - (A / C + F) * D - 1.25 SHOW. DISPLAY A. COMPUTE D2 A = 5 SHOW. COMPUTE D2 F2 = D SHOW. COMPUTE P = 12399.0E0 DISPLAY P.",
        "COMPUTE D = D ** 2 SHOW. COMPUTE D = Y ** 0.5 SHOW. COMPUTE A = 2 ** 0.5 DISPLAY A. COMPUTE D = Y ** -3 SHOW. COMPUTE D = X ** 3.0E0 SHOW. COMPUTE D = X ** 0.5 SHOW. COMPUTE D = D2 ** D2 SHOW.",
        "MOVE 7.0E75 TO D COMPUTE D2 = 1 / D / D SHOW. MOVE 1.0E-70 TO D COMPUTE D2 = D * D SHOW.",
        "MOVE -1.0E20 TO D COMPUTE D2 = FUNCTION EXP(D) SHOW. COMPUTE D2 = FUNCTION EXP10(D) SHOW. COMPUTE D2 = 1.0E20 ** D SHOW. COMPUTE D2 = 1.0E20 ** (- D) ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE SHOW.",
        // What ends the program.
        "DISPLAY 'A'. MOVE 7.0E75 TO D. COMPUTE D = D * D. DISPLAY 'NO'.",
        "DISPLAY 'A'. COMPUTE D = D / D2. DISPLAY 'NO'.",
        "DISPLAY 'A'. COMPUTE D = D2 ** -1. DISPLAY 'NO'.",
    ]);
}

#[test]
fn size_errors() {
    check("hex-size-errors", &[
        "MOVE 7.0E75 TO D. COMPUTE D2 = D * D ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-COMPUTE SHOW.
         COMPUTE A = D ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY A. COMPUTE D2 A F = D + 1 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE SHOW. DISPLAY A.
         ADD 1.5E0 TO A I ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FITS' END-ADD DISPLAY A I.",
        "COMPUTE D = D / D2 ON SIZE ERROR DISPLAY 'ZERO' END-COMPUTE. COMPUTE D = D2 ** D2 ON SIZE ERROR DISPLAY 'NONE' END-COMPUTE. COMPUTE D = X ** 0.5 ON SIZE ERROR DISPLAY 'NONE' END-COMPUTE SHOW.
         COMPUTE N = 32767.0E0 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY N. COMPUTE N = 32768.0E0 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY N.
         COMPUTE U = 65535.0E0 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY U. COMPUTE U = 65535.5E0 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY U.",
        "MOVE 0 TO E. COMPUTE E = 99999.99E0 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY E. COMPUTE E = 1.0E6 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY E.
         COMPUTE I = FUNCTION INTEGER(Y) * 2 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY I END-COMPUTE. MOVE 1.0E60 TO Y.
         COMPUTE I = FUNCTION INTEGER(Y) * 2 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY I END-COMPUTE.",
        // An invalid argument is no size error.
        "COMPUTE D = FUNCTION SQRT(X) ON SIZE ERROR DISPLAY 'NO' END-COMPUTE. DISPLAY 'NO'.",
    ]);
}

#[test]
fn functions() {
    let one = |f: &str| format!("COMPUTE D = FUNCTION {f} COMPUTE F = FUNCTION {f} COMPUTE A = FUNCTION {f} SHOW. DISPLAY A.\n");
    let all = [
        "SQRT(2)", "SQRT(Y)", "EXP(1)", "EXP(X)", "EXP10(Y)", "LOG(Y)", "LOG(0.001)", "LOG10(I)", "SIN(Y)", "COS(-3)", "TAN(100000)", "ASIN(X)", "ASIN(-1)", "ACOS(0.5)",
        "ATAN(Y)", "ATAN(-0.3)", "PI", "MEAN(1 2 4)", "MEDIAN(Y X A 7)", "MEDIAN(3 Y X)", "MIDRANGE(Y X A 7)", "VARIANCE(Y X A 7)", "STANDARD-DEVIATION(Y X A 7)", "ANNUITY(0.01 36)",
        "ANNUITY(0 12)", "PRESENT-VALUE(.1 100 200 300)", "ABS(X)", "MAX(Y 1)", "MIN(Y X)", "SUM(X Y A)", "RANGE(X Y A)", "REM(F2 Y)", "INTEGER(X)", "INTEGER-PART(F2)", "ORD-MAX(X Y A)",
        "ORD-MIN(X Y A)",
    ];
    let text: String = all.iter().map(|f| one(f)).collect();
    check("hex-functions", &[
        &text,
        "COMPUTE A = FUNCTION INTEGER(FUNCTION SQRT(8)) / 4 + FUNCTION SUM(FUNCTION INTEGER(Y) 1) DISPLAY A. PERFORM FUNCTION INTEGER(Y) TIMES DISPLAY 'TIMES' END-PERFORM.",
        "DISPLAY 'A'. COMPUTE D = FUNCTION LOG(D2). DISPLAY 'NO'.",
        "DISPLAY 'A'. COMPUTE D = FUNCTION EXP(1000). DISPLAY 'NO'.",
    ]);
}

/// The subscript ALL in a function which is computed in floating point: for an item in floating
/// point, or for a function which always is, also of items in fixed point.
#[test]
fn whole_tables() {
    let data = format!("{DATA}\n01 K.\n 02 KN PIC S9V99 OCCURS 3.\n 02 KK OCCURS 2.\n  03 KM PIC 99 OCCURS 2.\n01 M PIC 9 VALUE 4.\n01 V.\n 02 VD COMP-2 OCCURS 1 TO 4 DEPENDING ON M.");
    let fill = "MOVE 4 TO M MOVE 1.5E0 TO TF(1) MOVE -2.25E0 TO TF(2) MOVE 1.0E-1 TO TF(3) MOVE 3.5E0 TO TD(2) MOVE -1.0E-1 TO TD(4)
        MOVE 1.25 TO KN(1) MOVE -3 TO KN(2) MOVE 0.07 TO KN(3) MOVE 1 TO KM(1, 1) MOVE 2 TO KM(1, 2) MOVE 30 TO KM(2, 1) MOVE 4 TO KM(2, 2)
        MOVE 1.0E0 TO VD(1) MOVE 2.0E0 TO VD(2) MOVE 4.0E0 TO VD(3) MOVE 8.0E0 TO VD(4).";
    let one = |f: &str| format!("COMPUTE D = FUNCTION {f} COMPUTE A = FUNCTION {f} SHOW. DISPLAY A.\n");
    let all = [
        "SUM(TD(ALL))", "SUM(TF(ALL) 1 TD(ALL))", "SUM(TD(ALL) A / C)", "MAX(TF(ALL) A)", "MIN(X TD(ALL))", "RANGE(TF(ALL))", "MEAN(TD(ALL) 1)", "MEAN(KN(ALL))",
        "MEDIAN(TF(ALL) TD(ALL))", "MEDIAN(KN(ALL) I * 2)", "MIDRANGE(KM(ALL, ALL))", "VARIANCE(TF(ALL))", "STANDARD-DEVIATION(KM(ALL, 2) TD(ALL))",
        "SUM(VD(ALL))", "MEAN(KN(ALL) Y)", "SUM(KN(ALL) D)", "MAX(KM(2, ALL) F)",
    ];
    let mut text: String = all.iter().map(|f| one(f)).collect();
    text += "COMPUTE I = FUNCTION ORD-MAX(TF(ALL) TD(ALL)) DISPLAY I. COMPUTE I = FUNCTION ORD-MIN(TD(ALL) X) DISPLAY I. COMPUTE I = FUNCTION ORD-MAX(KN(ALL) D) DISPLAY I.
        COMPUTE A = FUNCTION SUM(TD(ALL)) * 2 + 1 DISPLAY A. MOVE 2 TO M. COMPUTE D = FUNCTION SUM(VD(ALL)) SHOW.
        IF FUNCTION MAX(TD(ALL)) > 3 DISPLAY 'MORE' END-IF. COMPUTE D = FUNCTION SQRT(FUNCTION MEAN(TD(ALL))) SHOW.";
    let programs = [format!("{fill} {text}"), format!("{fill} MOVE 0 TO M. COMPUTE D = FUNCTION SUM(VD(ALL)). DISPLAY 'NO'.")];
    let programs = programs.iter().enumerate().map(|(i, p)| source(&format!("HEXALL{i}"), &data, &format!("{} STOP RUN.", p.replace("SHOW.", SHOW))));
    check_all("hex-whole-tables", &programs.collect::<Vec<_>>());
}

#[test]
fn conditions() {
    let mut text = String::from("MOVE 0.1 TO F D MOVE 2.5 TO D2.\n");
    for (a, b) in [("F", "D"), ("F", "0.1"), ("D", ".1E0"), ("D", "0.1"), ("D2", "Y"), ("D2", "2.5"), ("A", "1.5E0"), ("I", "D"), ("X", "ZERO"), ("D + 0", "1 / 10")] {
        for relation in ["=", "<", ">", "NOT =", "<=", ">="] {
            for (x, y) in [(a, b), (b, a)] {
                text += &format!("IF {x} {relation} {y} DISPLAY 'YES' ELSE DISPLAY 'NO'.\n");
            }
        }
    }
    check("hex-conditions", &[
        &text,
        "IF X NEGATIVE AND Y POSITIVE DISPLAY 'YES'. EVALUATE Y WHEN 1 THRU 2.4E0 DISPLAY 'A' WHEN 2.5 DISPLAY 'B' END-EVALUATE.
         PERFORM VARYING D FROM 0 BY 0.1 UNTIL D > 0.3 DISPLAY D END-PERFORM. PERFORM VARYING F FROM 1 BY -0.25 UNTIL F < 0 DISPLAY F END-PERFORM SHOW.",
    ]);
}

/// Also bytes which are no result of anything, as their first digits are zero.
#[test]
fn bytes() {
    check("hex-bytes", &[
        "MOVE G TO H. MOVE 7 TO GD GF. DISPLAY GD GF. MOVE H TO G. DISPLAY GD GF GX. MOVE D TO GD. MOVE G TO H. MOVE 0 TO GD. MOVE H TO G. DISPLAY GD.
         MOVE 'ABCDEFGHIJKL' TO R SHOW. MOVE 4 TO I. MOVE 1.5 TO TD(I). ADD 0.5 TO TD(I) TF(2). DISPLAY TD(I) TF(2) TD(1). INITIALIZE T G R. DISPLAY TD(I) TF(3) GF GD GX. SHOW.",
        "MOVE 4096 TO B1 MOVE 1048643 TO B2 MOVE 4096 TO B3 SHOW. IF F = F2 DISPLAY 'SAME'. MOVE F TO F2 MOVE D TO D2 SHOW. ADD 1 TO F2 D2 SHOW. MOVE D TO A DISPLAY A. MULTIPLY 1 BY F SHOW.",
        "MOVE 128 TO B1 MOVE 128 TO B3 SHOW. IF F = 0 AND D = ZERO DISPLAY 'ZERO'. MOVE F TO F2 MOVE D TO D2 SHOW.",
    ]);
}

/// As parameters, in records of files, and for each call.
#[test]
fn passed() {
    let main = "MOVE 1.5 TO D. CALL 'SUB' USING D F2 G. SHOW. DISPLAY GF GD. CALL 'SUB' USING BY CONTENT D F2 G. SHOW. DISPLAY GF GD. CALL 'SUB' USING TD(2) TF(2) T. DISPLAY TD(1) TD(2) TF(2). STOP RUN.";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 V COMP-2.\n01 W COMP-2 VALUE 0.5E0.\nLINKAGE SECTION.\n01 PD COMP-2.\n01 PF COMP-1.\n\
               01 PG.\n 02 P1 COMP-1.\n 02 P2 COMP-2.\nPROCEDURE DIVISION USING PD PF PG.\nADD 0.1 TO W V. ADD W PF TO PD. MOVE W TO PF. DIVIDE PD BY 3 GIVING P2. DISPLAY PD PF P2 V.\nGOBACK.\n";
    let files = with_files(
        "HEXFILE",
        "SELECT A ASSIGN TO '@/floats' FILE STATUS S.",
        "FD A.\n01 R.\n 02 X COMP-2.\n 02 Y COMP-1 OCCURS 2.\n 02 Z PIC X.",
        "01 S PIC XX.\n01 N PIC 99.",
        "OPEN OUTPUT A. PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5 COMPUTE X = N / 7 COMPUTE Y(1) = X * -3 MOVE N TO Y(2) MOVE 'z' TO Z WRITE R END-PERFORM. CLOSE A.
         OPEN INPUT A. PERFORM 5 TIMES READ A DISPLAY X Y(1) Y(2) Z S END-PERFORM. CLOSE A. STOP RUN.",
    );
    check_groups("hex-passed", &[vec![source("HEXMAIN", DATA, &main.replace("SHOW.", SHOW)), sub.into()], vec![files]], &[]);
}

/// What it looks like, and that the class is there only if it is needed.
#[test]
fn as_text() {
    let data = "01 F COMP-1 VALUE 0.1E0.\n01 D COMP-2.\n01 N PIC S9(3)V9 VALUE 0.\n01 I PIC 9(3) VALUE 0.";
    let class = translated(&source("T", data, "MOVE 0.1 TO D. MOVE I TO D. MOVE D TO F. COMPUTE D = D / 3 + N. COMPUTE F = D * 2. MOVE F TO N. IF D > 0.5 DISPLAY D F. STOP RUN.")).unwrap();
    for expected in [
        "private HexFloat f = HexFloat.shortOf(\"0.1\");",
        "private HexFloat d = HexFloat.ZERO;",
        "d = HexFloat.of(\"0.1\");",
        "d = HexFloat.of(i);",
        "f = d.toShort();",
        "d = d.dividedBy(HexFloat.of(3)).plus(HexFloat.of(n));",
        "f = d.times(HexFloat.of(2)).toShort();",
        "if (d.compareTo(HexFloat.of(\"0.5\")) > 0) {",
        "Cobol.outPrintln(d.show(17) + f.show(8));",
    ] {
        assert!(class.source.contains(expected), "{expected}\n{}", class.source);
    }
    assert!(class.uses_floats);
    assert!(cobaltite_java::runtime(&[class]).iter().any(|(name, _)| *name == "HexFloat"));
    // The code of a program without such floating point does not need HexFloat; its runtime has it anyway, as main
    // reads the description of the input with the classes of EXEC SQL (T0461).
    assert!(!translated(&source("T", "01 N PIC 9.", "ADD 1 TO N.")).unwrap().uses_floats);
    let binary = translated_together(&[source("T", "01 D COMP-2.", "MOVE 1 TO D.")], Dialect::GnuCobol).unwrap().remove(0);
    assert!(!binary.uses_floats);
}

#[test]
fn random_and_numval_f() {
    let seeded = |i: usize, s: &&str| source(&format!("RN{i}"), DATA, &format!("COMPUTE D = FUNCTION RANDOM(42) DISPLAY D. {s} STOP RUN."));
    let programs = [
        "COMPUTE D F A = FUNCTION RANDOM DISPLAY D F A. COMPUTE A ROUNDED = FUNCTION RANDOM * 100 DISPLAY A. ADD FUNCTION RANDOM TO D A DISPLAY D A.
         COMPUTE D = FUNCTION RANDOM(I) DISPLAY D. COMPUTE D = FUNCTION RANDOM(123456789012345678) DISPLAY D. COMPUTE D = FUNCTION RANDOM(0) DISPLAY D.
         COMPUTE D = FUNCTION RANDOM(FUNCTION INTEGER(D * 100)) DISPLAY D. COMPUTE I = FUNCTION INTEGER(FUNCTION RANDOM * 6) + 1 DISPLAY I. MOVE FUNCTION RANDOM TO D A. DISPLAY D A.
         IF FUNCTION RANDOM > 0.5 DISPLAY 'Y' ELSE DISPLAY 'N'. COMPUTE A = 3 / FUNCTION RANDOM ON SIZE ERROR DISPLAY 'S' NOT ON SIZE ERROR DISPLAY 'O' END-COMPUTE DISPLAY A.
         DIVIDE FUNCTION RANDOM BY 0.3 GIVING I REMAINDER A DISPLAY I A. DIVIDE 5 BY FUNCTION RANDOM GIVING I REMAINDER A DISPLAY I A. COMPUTE D = FUNCTION RANDOM DISPLAY D.",
        "COMPUTE D = FUNCTION NUMVAL-F(' -1.5E2') DISPLAY D. COMPUTE A = FUNCTION NUMVAL-F('1.23 e - 1 ') DISPLAY A. COMPUTE F = FUNCTION NUMVAL-F('+ 2.5') DISPLAY F.
         COMPUTE D = FUNCTION NUMVAL-F('9.9E74') DISPLAY D. COMPUTE D = FUNCTION NUMVAL-F('1E-78') DISPLAY D. COMPUTE D = FUNCTION NUMVAL-F('0E99') DISPLAY D.",
        "COMPUTE D = FUNCTION NUMVAL-F('2.5-') DISPLAY D.", "COMPUTE D = FUNCTION NUMVAL-F('1E76') DISPLAY D.", "COMPUTE D = FUNCTION NUMVAL-F('1E-79') DISPLAY D.", "COMPUTE D = FUNCTION NUMVAL-F('1234567890123456789') DISPLAY D.",
        "COMPUTE D = FUNCTION NUMVAL-F('1-E2') ON SIZE ERROR DISPLAY 'S'.", "COMPUTE D = FUNCTION RANDOM(-1) DISPLAY D.", "COMPUTE D = FUNCTION RANDOM(I / 2) DISPLAY D.",
    ];
    check_all("hex-random", &programs.iter().enumerate().map(|(i, s)| seeded(i, s)).collect::<Vec<_>>());
    check_all("hex-random-first", &[source("ANY", DATA, "COMPUTE D = FUNCTION RANDOM DISPLAY D. COMPUTE D = FUNCTION RANDOM DISPLAY D.")]);
}

#[test]
fn what_is_refused() {
    for (statement, expected) in [
        ("COMPUTE D = FUNCTION ABS(A / C) ON SIZE ERROR DISPLAY 'S'.", "a division in fixed point in a FUNCTION"),
        ("COMPUTE A = FUNCTION INTEGER(D) / I ON SIZE ERROR DISPLAY 'S'.", "a division in fixed point with a FUNCTION"),
    ] {
        let errors = translated(&source("T", DATA, statement)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported in Java: {expected}"))), "{statement}: {errors:?}");
    }
}

/// IBM with the size errors of ISO 1985 (`--rules IBM,ISO1985`): a target of an arithmetic statement without ON SIZE
/// ERROR is undefined at a size error (`run.size-error-decimal` "undefined"). Run ends the program only when a size
/// error happens; the Java translation refuses such a statement of hexadecimal floating point when it translates it,
/// as its code for hexadecimal floating point does not check the stores (statements.rs `compute`). A limit of the Java
/// translation, not a point of the registry: UAR008 is retired for it (ledger T0361).
#[test]
fn size_error_without_phrase_with_hexadecimal_floating_point_is_not_yet_in_java() {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::Ibm)).clone();
    rules.run.decimal_size_errors = Some(cobaltite_rules::SizeErrors::Undefined);
    let program = source("T", DATA, "COMPUTE A = D * 2. DISPLAY 'DONE'. STOP RUN.");
    with_rules(rules, || {
        let ran = interpreted_by(std::slice::from_ref(&program), Dialect::Ibm);
        assert!(ran.contains("DONE") && !ran.contains("FAILED"), "{ran}");
        let errors = translated_together(&[program], Dialect::Ibm).map(|_| ()).unwrap_err();
        let expected = "not supported in Java: a size error without ON SIZE ERROR, whose value is undefined, with hexadecimal floating point";
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    });
}
