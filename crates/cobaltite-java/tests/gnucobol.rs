//! Programs by the rules of GnuCOBOL: they do the same in Java as with the
//! interpreter, and what Java has nothing for is refused by the name of the
//! rule.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, check_groups_with, source, translated_together, with_files};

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
    refused(source("T", "01 P PIC 9(16)V99 COMP-5.", "DISPLAY P."), "the PICTURE of P");
    refused(source("T", "01 D COMP-2.", "MOVE 1 TO D."), "D by the rule run.floating-point = \"binary\"");
    let cd = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nCOMMUNICATION SECTION.\nCD O FOR OUTPUT STATUS KEY IS S.\nPROCEDURE DIVISION.\nPURGE O.";
    refused(cd.into(), "the communication module, which O is for");
}

/// Java has the rules for files and for SORT only as one of the compilers does.
#[test]
fn rules_of_both_compilers() {
    let refused = |text: &str, change: fn(&mut cobaltite_semantics::Rules), expected: &str| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::GnuCobol)).clone();
        change(&mut rules);
        let options = cobaltite_java::Options { rules: rules.into(), ..common::options(Dialect::GnuCobol) };
        let errors = cobaltite_java::translate(&[&common::model_by(text, Dialect::GnuCobol)], options).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.text.ends_with(expected)), "{errors:?}");
    };
    let files = with_files(
        "T",
        "SELECT F ASSIGN TO 'F' RELATIVE. SELECT W ASSIGN TO 'W'.",
        "FD F.\n01 R PIC X(5).\nSD W.\n01 K PIC X(5).",
        "",
        "SORT W ASCENDING K USING F GIVING F.",
    );
    refused(&files, |r| r.run.keeps_rest_of_area = Some(false), "the file F by the rule run.files.rest-of-area = \"spaces\"");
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
        let data = "01 N PIC 9.\nREPORT SECTION.\nRD Q PAGE 10.\n01 D TYPE DE LINE PLUS 1.\n 03 COLUMN 1 PIC 9 SOURCE N.";
        let procedure = "OPEN OUTPUT F. INITIATE Q. GENERATE D. TERMINATE Q.";
        let text = with_files("T", "SELECT F ASSIGN TO 'f'.", "FD F REPORT IS Q.", data, procedure);
        let errors = translated_together(&[text], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported in Java: REPORT for F")), "{errors:?}");
    }
    let fewer = "records with fewer characters than RECORD CONTAINS has in F";
    refused("RECORD CONTAINS 5.\n01 R PIC X(3).\n01 Q PIC X(5).", "OPEN OUTPUT F.", Dialect::Ibm, fewer);
    refused(".\n01 R PIC X.", "WRITE R AT EOP MOVE 1 TO N.", Dialect::GnuCobol, "WRITE R");
}
