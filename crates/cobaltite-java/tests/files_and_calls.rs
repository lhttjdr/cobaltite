//! Programs with files, and programs which call each other: they have to
//! display and write the same in Java as with the interpreter.

mod common;

use common::{check_group_started_by, check_groups, check_groups_by, interpreted_by, interpreted_failure, java_failures, java_shown, model_by, options, translated_together, with_files};
use cobaltite_semantics::Dialect;

fn subprogram(name: &str, data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    let using = if using.is_empty() { String::new() } else { format!(" USING {using}") };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{using}.\n{procedure}\n"
    )
}

fn main_program(name: &str, data: &str, procedure: &str) -> String {
    common::source(name, data, procedure)
}

const VARYING: &str = "FD F RECORD VARYING FROM 2 TO 8 DEPENDING ON L.\n01 R PIC X(8).\n01 S PIC X(2).";
const IN: &str = "SELECT F ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL.";
const CUSTOMER: &str = "FD F.\n01 R.\n 05 R-NAME PIC X(6).\n 05 R-AGE PIC 99.\n 05 R-PAY PIC S9(3)V99.";

/// All kinds of numbers, tables and groups.
const ALL: &str = "01 ALL-KINDS.
 05 A PIC 9(3) VALUE 12.
 05 B PIC S9(3)V9 VALUE -1.5.
 05 C PIC S9(5)V99 COMP-3 VALUE -123.45.
 05 D PIC 9(4) COMP-3 VALUE 77.
 05 E PIC S9(4) COMP VALUE -2.
 05 F1 PIC S9(9) COMP-5 VALUE 123456.
 05 G PIC S9(3) SIGN LEADING SEPARATE VALUE -7.
 05 H PIC S9(3)V9 SIGN TRAILING SEPARATE VALUE 7.5.
 05 H2 PIC S9(3) SIGN LEADING VALUE -42.
 05 T OCCURS 2 TIMES.
  10 T-NAME PIC X(3) VALUE 'AB'.
  10 T-NUMBER PIC 9(2) OCCURS 3 TIMES VALUE 5.
 05 U PIC S9(3) COMP-3 OCCURS 2 TIMES VALUE 9.
 05 I1 PIC S9(11) COMP VALUE -12345678901.
 05 J1 PIC ZZ9.99- VALUE ' 12.50-'.
 05 K PIC X(4) VALUE 'END'.";

const ODO: &str = "FD F.\n01 R.\n 05 K PIC X.\n 05 M PIC 9.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON M.";
const ODO_USED: &str = "OPEN OUTPUT F. MOVE 'a' TO K MOVE 5 TO M MOVE ALL 'x' TO T(1) T(2) T(3) T(4) T(5) WRITE R. MOVE 'b' TO K MOVE 2 TO M MOVE 'y' TO T(2) WRITE R.
    MOVE 'c3z' TO W MOVE 4 TO M WRITE R FROM W. CLOSE F. OPEN I-O F. READ F. MOVE 'w' TO T(1). REWRITE R. CLOSE F.
    OPEN INPUT F. PERFORM 4 TIMES READ F AT END DISPLAY 'END' NOT AT END DISPLAY R '|' END-READ END-PERFORM. CLOSE F.";

#[test]
fn files() {
    let mut n = 0;
    let mut one = |select: &str, files: &str, data: &str, procedure: &str| {
        n += 1;
        vec![with_files(&format!("F{n}"), select, files, data, procedure)]
    };
    let status = "SELECT F ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let none = "SELECT F ASSIGN TO '@/none.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let eof = "01 EOF PIC X VALUE 'N'.\n 88 AT-END VALUE 'Y'.\n01 N PIC 9(3) VALUE 0.\n01 FS PIC XX.\n01 W VALUE SPACES.\n 05 W1 PIC X(4).\n 05 W2 PIC X(12).";
    let with_length = eof.replace("01 N ", "01 L PIC 99.\n01 N ");
    let out = |name: &str, more: &str| format!("SELECT F ASSIGN TO '@/{name}'{more}.");
    let groups = [
        // The usual loop.
        one(IN, CUSTOMER, eof, "A. OPEN INPUT F. PERFORM UNTIL AT-END READ F AT END MOVE 'Y' TO EOF NOT AT END PERFORM B END-READ END-PERFORM.
            CLOSE F. DISPLAY 'READ ' N. STOP RUN. B. ADD 1 TO N. DISPLAY R-NAME '|' R-AGE. IF R-PAY > 1 DISPLAY 'PAID ' R-NAME."),
        one(IN, CUSTOMER, eof, "A. OPEN INPUT F. B. READ F AT END GO TO C. ADD R-AGE TO N. GO TO B. C. CLOSE F. DISPLAY N."),
        // The FILE STATUS tells about the end and about errors.
        one(status, CUSTOMER, eof, "OPEN INPUT F. DISPLAY FS. PERFORM UNTIL FS NOT = '00' READ F IF FS = '00' ADD 1 TO N DISPLAY R-NAME END-IF END-PERFORM.
            DISPLAY N FS. READ F. DISPLAY FS. CLOSE F. DISPLAY FS. CLOSE F. DISPLAY FS."),
        one(none, CUSTOMER, eof, "OPEN INPUT F. DISPLAY FS. READ F AT END DISPLAY 'END' NOT AT END DISPLAY 'NO' END-READ DISPLAY FS."),
        one(none, "FD F.\n01 R PIC X(9).", "01 FS.\n 05 FS1 PIC 9.\n 05 FS2 PIC 9.", "OPEN INPUT F. IF FS1 = 3 DISPLAY 'NONE ' FS2. READ F AT END DISPLAY 'END'. DISPLAY FS1 FS2."),
        // Without one they end the program.
        one(&out("none.txt", ""), CUSTOMER, eof, "DISPLAY 1. OPEN INPUT F. DISPLAY 2."),
        one(IN, CUSTOMER, eof, "READ F AT END DISPLAY 'NO'. DISPLAY 2."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. PERFORM 9 TIMES READ F DISPLAY R-NAME END-PERFORM."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. PERFORM 9 TIMES READ F NOT AT END DISPLAY R-NAME END-READ END-PERFORM."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. PERFORM 9 TIMES READ F AT END DISPLAY 'END' END-READ END-PERFORM."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. OPEN INPUT F."),
        // READ ... INTO, also if nothing else uses the record.
        one(IN, CUSTOMER, eof, "OPEN INPUT F. READ F INTO W. DISPLAY W1 '|' W2 '|'. READ F INTO W1 AT END DISPLAY 'NO' END-READ DISPLAY W1 '|' W2 '|'."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. READ F INTO W. DISPLAY W1 '|' W2 '|' R-NAME '|' R-AGE."),
        one(IN, CUSTOMER, eof, "OPEN INPUT F. PERFORM 9 TIMES READ F AT END DISPLAY 'END' STOP RUN NOT AT END ADD 1 TO N DISPLAY N END-READ END-PERFORM."),
        // Records whose length depends on an item.
        one(&out("odo.txt", " ORGANIZATION LINE SEQUENTIAL"), ODO, eof, &ODO_USED.replace("OPEN I-O F. READ F. MOVE 'w' TO T(1). REWRITE R. CLOSE F.", "")),
        one(&out("odo.dat", ""), ODO, eof, ODO_USED),
        one(&out("odo.rel", " ORGANIZATION RELATIVE"), ODO, eof, ODO_USED),
        one(&out("odo.idx", " ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K"), ODO, eof, &ODO_USED.replace("READ F", "READ F NEXT")),
        // Lines which are too long, empty, or have no end.
        one("SELECT F ASSIGN TO '@/odd.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.", "FD F.\n01 R PIC X(5).", eof,
            "OPEN INPUT F. PERFORM UNTIL FS = '10' READ F NOT AT END DISPLAY FS '<' R '>' END-READ END-PERFORM."),
        // Writing, and reading it again.
        one(&out("a.txt", " ORGANIZATION LINE SEQUENTIAL"), "FD F.\n01 R PIC X(10).", eof, "OPEN OUTPUT F. MOVE 'ONE' TO R. WRITE R. MOVE SPACES TO R. WRITE R.
            WRITE R FROM 'TWO'. WRITE R FROM W. DISPLAY R '|'. CLOSE F. OPEN EXTEND F. WRITE R FROM 'THREE'. CLOSE F.
            OPEN INPUT F. PERFORM 5 TIMES READ F DISPLAY R '|' END-PERFORM. CLOSE F."),
        one(&out("b.txt", ""), "FD F.\n01 R.\n 05 R1 PIC X(5).\n 05 R2 PIC 9(3).", eof, "OPEN OUTPUT F. MOVE 'ONE' TO R1 MOVE 7 TO R2 WRITE R. WRITE R FROM 'TWO  008'. CLOSE F.
            OPEN I-O F. READ F. ADD 1 TO R2. REWRITE R. READ F. DISPLAY R1 R2. MOVE 'X' TO R1. REWRITE R. CLOSE F. OPEN INPUT F. PERFORM 2 TIMES READ F DISPLAY R END-PERFORM."),
        // Nothing closes it.
        one(&out("c.txt", " ORGANIZATION LINE SEQUENTIAL"), "FD F.\n01 R PIC X(10).", eof, "A. OPEN OUTPUT F. PERFORM B. B. WRITE R FROM 'LEFT OPEN'. STOP RUN."),
        // A record which nothing else uses, and one of several.
        one(&out("d.txt", " ORGANIZATION LINE SEQUENTIAL"), "FD F.\n01 R PIC X(10).\n01 S PIC X(20).\n01 T.\n 05 T1 PIC X.\n 05 T2 PIC 9.", eof,
            "OPEN OUTPUT F. MOVE 'ABCDEFGHIJKL' TO W. WRITE R FROM W. WRITE S FROM W. WRITE S FROM 'HEADING'. MOVE 'A' TO T1 MOVE 2 TO T2 WRITE T. CLOSE F."),
        // For a printer.
        one(&out("e.txt", " ORGANIZATION LINE SEQUENTIAL").replace(" ORGANIZATION LINE SEQUENTIAL", ""), "FD F.\n01 R PIC X(8).", eof,
            "OPEN OUTPUT F. WRITE R FROM 'TITLE' AFTER ADVANCING PAGE. WRITE R FROM 'A' AFTER 2 LINES. WRITE R FROM 'B'. MOVE 3 TO N.
            WRITE R FROM 'C' BEFORE ADVANCING N LINES. WRITE R FROM 'D' AFTER 0 LINES. WRITE R FROM 'E' BEFORE PAGE. CLOSE F."),
        // Records of different lengths, which an item gets and gives.
        one(&out("v1.dat", " FILE STATUS FS"), VARYING, &with_length, "OPEN OUTPUT F. MOVE 'abcdefgh' TO R. MOVE 3 TO L. WRITE R. DISPLAY FS. MOVE 8 TO L WRITE R. MOVE 5 TO L. WRITE S FROM 'XY'. DISPLAY R. MOVE 1 TO L WRITE R. DISPLAY FS.
            MOVE 9 TO L WRITE R. DISPLAY FS. CLOSE F. MOVE 9 TO L. WRITE R. DISPLAY FS. OPEN I-O F. READ F. DISPLAY L R(1:L) '|'. MOVE 'zz' TO R. REWRITE R. DISPLAY FS. READ F INTO W. DISPLAY L W. MOVE 2 TO L. REWRITE R. DISPLAY FS. CLOSE F.
            MOVE 0 TO L. OPEN INPUT F. PERFORM 4 TIMES READ F AT END DISPLAY 'END' L NOT AT END DISPLAY L R(1:L) '|' S '|' END-READ END-PERFORM."),
        one(&out("v2.dat", ""), VARYING, &with_length, "OPEN OUTPUT F. MOVE 'abcdefgh' TO R. MOVE 3 TO L. WRITE R. MOVE 8 TO L WRITE R. CLOSE F. OPEN INPUT F. PERFORM VARYING L FROM 1 BY 1 UNTIL L > 4 READ F DISPLAY L END-PERFORM.
            CLOSE F. MOVE 12 TO L. OPEN OUTPUT F. WRITE R. DISPLAY 'NO'."),
        one(&out("v3.txt", " ORGANIZATION LINE SEQUENTIAL"), VARYING, &with_length, "OPEN OUTPUT F. MOVE 'abcdefgh' TO R. MOVE 3 TO L. WRITE R. MOVE 8 TO L WRITE R. MOVE SPACES TO R WRITE R. CLOSE F. OPEN INPUT F. PERFORM 4 TIMES READ F AT END DISPLAY 'END' NOT AT END DISPLAY L R '|' END-READ END-PERFORM."),
        one("SELECT F ASSIGN TO '@/odd.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.", VARYING, &with_length, "OPEN INPUT F. PERFORM UNTIL FS = '10' READ F NOT AT END DISPLAY FS L '<' R '>' END-READ END-PERFORM."),
        one(&out("v4.rel", " ORGANIZATION RELATIVE"), VARYING, &with_length, "OPEN OUTPUT F. MOVE 'abcdefgh' TO R. MOVE 3 TO L. WRITE R. MOVE 8 TO L WRITE R. CLOSE F. OPEN I-O F. READ F. DISPLAY L R(1:L) '|'. MOVE 6 TO L MOVE 'new' TO R. REWRITE R. CLOSE F. OPEN INPUT F. PERFORM 2 TIMES READ F DISPLAY L R(1:L) '|' END-PERFORM."),
        one(&out("v5.idx", " ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY S FILE STATUS FS"), VARYING, &with_length, "OPEN I-O F. OPEN OUTPUT F. CLOSE F. OPEN I-O F. MOVE 'abcdefgh' TO R. MOVE 3 TO L. WRITE R. MOVE 'bb' TO S. MOVE 8 TO L WRITE R INVALID KEY DISPLAY 'NO'. MOVE 1 TO L WRITE R INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY 'NO'. DISPLAY FS.
            MOVE 'ab' TO S. READ F. DISPLAY L R(1:L) '|'. MOVE 5 TO L. MOVE SPACES TO R(4:). REWRITE R INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY 'GOOD'. READ F NEXT. DISPLAY L R(1:L). CLOSE F. OPEN INPUT F. PERFORM 2 TIMES READ F NEXT DISPLAY L R(1:L) '|' END-PERFORM."),
        one(&out("v6.dat", ""), "FD F RECORD VARYING DEPENDING ON L.\n01 R.\n 05 K PIC X(2).\n 05 T PIC 9(2) OCCURS 1 TO 4 DEPENDING ON N.", &eof.replace("01 N ", "01 L PIC 9(4) COMP.\n01 N "),
            "OPEN OUTPUT F. MOVE 'aa' TO K. MOVE 4 TO N. MOVE 12 TO T(1) T(2). MOVE 34 TO T(3) T(4). MOVE 6 TO L WRITE R. MOVE 2 TO N. MOVE 10 TO L. WRITE R. CLOSE F. OPEN INPUT F. MOVE 1 TO N. READ F INTO W. DISPLAY L W '|'. MOVE 3 TO N. READ F INTO W. DISPLAY L W '|'."),
        one(&out("v7.txt", " ORGANIZATION LINE SEQUENTIAL"), "FD F.\n01 R.\n 05 K PIC X(2).\n 05 T PIC X OCCURS 1 TO 4 DEPENDING ON N.", eof, "MOVE 4 TO N. OPEN OUTPUT F. WRITE R FROM 'abcdef'. CLOSE F. OPEN INPUT F. MOVE 2 TO N. READ F INTO W. DISPLAY W '|'."),
        // A shorter record than that which is named gets spaces.
        one(&out("v8.dat", " FILE STATUS FS"), "FD F RECORDING MODE V.\n01 R PIC X(3).\n01 S PIC X(6).", &eof.replace("01 N ", "01 X.\n 05 XT PIC X OCCURS 1 TO 8 DEPENDING ON N.\n01 N "),
            "MOVE 8 TO N. MOVE ALL 'q' TO X. OPEN OUTPUT F. WRITE S FROM X. MOVE 2 TO N. WRITE S FROM X. CLOSE F. OPEN INPUT F. PERFORM 2 TIMES READ F DISPLAY S '|' END-PERFORM."),
        // Records of different lengths.
        one(&out("f.txt", " FILE STATUS FS"), "FD F RECORDING MODE V.\n01 R PIC X(3).\n01 S PIC X(6).", &eof.replace("01 N ", "01 X PIC X(6).\n01 N "),
            "OPEN OUTPUT F. WRITE R FROM 'AB'. WRITE S FROM 'CDEFGH'. CLOSE F. OPEN INPUT F. PERFORM UNTIL FS NOT = '00' READ F INTO X DISPLAY FS X '|' END-PERFORM."),
        // Several descriptions of a record: with a header and a trailer, and
        // of different lengths.
        one(IN, "FD F.\n01 R.\n 05 R-KIND PIC X.\n 05 FILLER PIC X(12).\n01 CUSTOMER.\n 05 C-NAME PIC X(6).\n 05 C-AGE PIC 99.\n 05 C-PAY PIC S9(3)V99.", eof,
            "OPEN INPUT F. PERFORM UNTIL AT-END READ F AT END MOVE 'Y' TO EOF NOT AT END IF R-KIND = 'B' DISPLAY R ELSE ADD C-AGE TO N DISPLAY C-NAME C-PAY END-IF END-READ END-PERFORM.
            CLOSE F. DISPLAY N."),
        one(&out("h.txt", " ORGANIZATION LINE SEQUENTIAL"), "FD F.\n01 HEAD.\n 05 H-KIND PIC X.\n 05 H-DATE PIC 9(8).\n01 LINE-RECORD.\n 05 L-KIND PIC X.\n 05 L-ITEM PIC X(10).\n 05 L-COUNT PIC 9(3) OCCURS 2 TIMES.\n01 FOOT.\n 05 F-KIND PIC X.\n  88 IS-FOOT VALUE 'F'.\n 05 F-TOTAL PIC 9(5).", eof,
            "OPEN OUTPUT F. MOVE 'H' TO H-KIND. MOVE 20240229 TO H-DATE. WRITE HEAD. MOVE SPACES TO LINE-RECORD. MOVE 'L' TO L-KIND MOVE 'SCREW' TO L-ITEM MOVE 5 TO L-COUNT(1) MOVE 7 TO L-COUNT(2).
            WRITE LINE-RECORD. MOVE 'F' TO F-KIND MOVE 12 TO F-TOTAL. WRITE FOOT. CLOSE F. OPEN INPUT F. PERFORM UNTIL AT-END READ F AT END MOVE 'Y' TO EOF NOT AT END
            EVALUATE TRUE WHEN H-KIND = 'H' DISPLAY 'DATE ' H-DATE WHEN IS-FOOT DISPLAY 'TOTAL ' F-TOTAL WHEN OTHER DISPLAY L-ITEM L-COUNT(1) L-COUNT(2) END-EVALUATE END-READ END-PERFORM."),
        one(&out("i.bin", " FILE STATUS FS"), "FD F.\n01 SHORT.\n 05 S-KIND PIC X.\n 05 S-NUMBER PIC S9(5) COMP-3.\n01 LONGER.\n 05 L-KIND PIC X.\n 05 L-NUMBER PIC S9(9) COMP.\n 05 L-TEXT PIC X(9).", eof,
            "OPEN OUTPUT F. MOVE 'S' TO S-KIND MOVE -77 TO S-NUMBER WRITE SHORT. MOVE 'L' TO L-KIND MOVE -5 TO L-NUMBER MOVE 'TEXT' TO L-TEXT WRITE LONGER. CLOSE F.
            OPEN I-O F. READ F. DISPLAY S-KIND S-NUMBER. ADD 1 TO S-NUMBER. REWRITE SHORT. DISPLAY FS. READ F INTO W. DISPLAY L-KIND L-NUMBER L-TEXT W1(1:1). CLOSE F.
            OPEN INPUT F. READ F. DISPLAY S-NUMBER."),
        // All kinds of items in a record.
        one(&out("g.bin", ""), &format!("FD F.\n{}", ALL.replace(" VALUE -12345678901", "").replace(" VALUE ' 12.50-'", "").replace("01 ALL-KINDS", "01 R").split(" VALUE").map(strip_value).collect::<String>()),
            &ALL.replace("05 ", "05 W-").replace("10 ", "10 W-"),
            "OPEN OUTPUT F. WRITE R FROM ALL-KINDS. MOVE 1 TO W-A W-T-NUMBER(2 3) W-U(2). MOVE -5 TO W-B W-C W-E W-F1 W-G W-H. WRITE R FROM ALL-KINDS. CLOSE F.
            OPEN INPUT F. PERFORM 2 TIMES READ F PERFORM SHOW END-PERFORM. STOP RUN.
            SHOW. DISPLAY A D E F1 G C '|' T-NAME(2) T-NUMBER(1 2) T-NUMBER(2 3) U(1) U(2) I1 J1 K. ADD B TO C. ADD H TO C. DISPLAY C."),
    ];
    let files: [(&str, &[u8]); 2] = [
        ("in.txt", b"ANNA  3112345\r\nBOB   07000\nCARLOS4500150\n"),
        ("odd.txt", b"ABCDEFGH\n\nX\r\nABCDE\r\nLAST"),
    ];
    check_groups("files", &groups, &files);
}

/// Declaratives after errors: the rest of the statement is left out then.
#[test]
fn declaratives() {
    let mut n = 0;
    let mut one = |select: &str, files: &str, procedure: &str| {
        n += 1;
        vec![with_files(&format!("D{n}"), select, files, "01 FS PIC XX.\n01 N PIC 9 VALUE 0.", procedure)]
    };
    let none = "SELECT F ASSIGN TO '@/none.txt' ORGANIZATION LINE SEQUENTIAL.";
    let status = "SELECT F ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let new = "SELECT F ASSIGN TO '@/m.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let keyed = "SELECT F ASSIGN TO '@/k.idx' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K FILE STATUS FS.";
    let keyed_alone = "SELECT F ASSIGN TO '@/l.idx' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K.";
    let record = "FD F.\n01 R PIC X(13).";
    let with_key = "FD F.\n01 R.\n 05 K PIC X(2).\n 05 V PIC X(3).";
    let on_f = |body: &str, main: &str| format!("DECLARATIVES.\nERR SECTION. USE AFTER ERROR PROCEDURE ON F.\n{body}\nEND DECLARATIVES.\nM SECTION.\n{main}");
    let by_key = "OPEN OUTPUT F. MOVE 'AA' TO K MOVE 'one' TO V. WRITE R. WRITE R. WRITE R INVALID KEY DISPLAY 'DUPLICATE'. CLOSE F.
        OPEN I-O F. MOVE 'BB' TO K. READ F. READ F INVALID KEY DISPLAY 'NONE' NOT INVALID KEY DISPLAY 'NO'. START F KEY = K.
        DELETE F RECORD. REWRITE R. MOVE 'AA' TO K. READ F NOT INVALID KEY DISPLAY V. READ F NEXT. READ F NEXT AT END DISPLAY 'END'.
        CLOSE F. STOP RUN.";
    let groups = [
        // Without a FILE STATUS the program goes on after the declarative.
        one(none, record, &on_f("E1. ADD 1 TO N. DISPLAY 'ERROR ' N.",
            "OPEN INPUT F. DISPLAY 'ON'. READ F AT END DISPLAY 'END' NOT AT END DISPLAY 'NO'. DISPLAY 'READ'. CLOSE F. DISPLAY 'CLOSED'. STOP RUN.")),
        // The end of the file is an error without AT END.
        one(status, record, &on_f("E1. DISPLAY 'DECLARED ' FS.",
            "OPEN INPUT F. PERFORM 4 TIMES READ F NOT AT END DISPLAY R END-READ END-PERFORM. READ F AT END DISPLAY 'END'. CLOSE F. STOP RUN.")),
        // For modes, also after CLOSE.
        one(new, record, "DECLARATIVES.\nIN-ERR SECTION. USE AFTER ERROR PROCEDURE ON INPUT.\nI1. DISPLAY 'INPUT ' FS.\n\
            OUT-ERR SECTION. USE AFTER ERROR PROCEDURE ON OUTPUT.\nO1. DISPLAY 'OUTPUT ' FS.\nEND DECLARATIVES.\nM SECTION.\n\
            OPEN INPUT F. OPEN OUTPUT F. READ F. CLOSE F. READ F. OPEN EXTEND F. CLOSE F. WRITE R. DISPLAY FS. STOP RUN."),
        // With jumps, and performed by the program as well.
        one(none, record, &on_f("E1. ADD 1 TO N. IF N > 1 GO TO E8. DISPLAY 'FIRST'. E2. DISPLAY 'SECOND'. E8. DISPLAY 'ERROR ' N.",
            "OPEN INPUT F. OPEN INPUT F. PERFORM ERR. STOP RUN.")),
        // It must not be needed again before it has come to its end.
        one(none, record, &on_f("E1. DISPLAY 'ERROR'. READ F.", "OPEN INPUT F. DISPLAY 'NOT'.")),
        // Invalid keys without INVALID KEY.
        one(keyed, with_key, &on_f("E1. DISPLAY 'KEY ' FS.", by_key)),
        one(keyed_alone, with_key, &on_f("E1. DISPLAY 'KEY ' K.", by_key)),
        // A loop which performs a paragraph.
        one(status, record, &on_f("E1. EXIT.", "PERFORM VARYING N FROM 1 BY 1 UNTIL N > 2 PERFORM P END-PERFORM. STOP RUN.\nP. DISPLAY N.")),
    ];
    check_groups("declaratives", &groups, &[("in.txt", b"ONE\nTWO\nTHREE\n")]);
}

/// GLOBAL declaratives of programs around the one of the file, one and two
/// programs further out.
#[test]
fn global_declaratives() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTERG.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT F ASSIGN TO '@/none.txt' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F IS GLOBAL.\n01 R PIC X(13).\n\
        WORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0 GLOBAL.\nPROCEDURE DIVISION.\nDECLARATIVES.\n\
        ERR SECTION. USE GLOBAL AFTER STANDARD ERROR PROCEDURE ON INPUT.\nE1. ADD 1 TO N. DISPLAY 'GLOBAL ' N.\nEND DECLARATIVES.\n\
        M SECTION.\nM1. CALL 'INNERG'. DISPLAY 'BACK ' N. OPEN INPUT F. DISPLAY 'OUTER ' N. STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. INNERG.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT G ASSIGN TO '@/none2.txt' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD G.\n01 Q PIC X(5).\n\
        PROCEDURE DIVISION.\nOPEN INPUT G. DISPLAY 'INNER ' N. CALL 'DEEPER'. GOBACK.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. DEEPER.\nPROCEDURE DIVISION.\nOPEN INPUT F. DISPLAY 'DEEPER ' N. GOBACK.\n\
        END PROGRAM DEEPER.\nEND PROGRAM INNERG.\nEND PROGRAM OUTERG.\n";
    check_groups("global-declaratives", &[vec![program.to_string()]], &[]);
}

/// STOP RUN in a called program closes the files which are open in the run unit, those of the caller too, so that they have
/// what was written (HRLHLHPDFC06), and the run ends with the RETURN-CODE of the program which has it. calls-311, calls-312 and
/// calls-334 of design/cases/calls.tsv.
#[test]
fn stop_run_with_open_files_of_the_caller_hrlhlhpdfc06() {
    let select = |to: &str| format!("SELECT F ASSIGN TO '@/{to}.txt' ORGANIZATION LINE SEQUENTIAL.");
    let caller = |name: &str, called: &str| {
        let statements = format!("MOVE 9 TO RETURN-CODE. OPEN OUTPUT F. MOVE 'one' TO R. WRITE R. CALL '{called}'. DISPLAY 'no'. GOBACK.");
        with_files(name, &select(name), "FD F.\n01 R PIC X(5).", "", &statements)
    };
    let plain = subprogram("STOPPLAIN", "", "", "", "DISPLAY 'S'. MOVE 4 TO RETURN-CODE. STOP RUN.");
    let with_file = with_files("STOPFILE", &select("called"), "FD F.\n01 R PIC X(5).", "", "OPEN OUTPUT F. MOVE 'two' TO R. WRITE R. MOVE 4 TO RETURN-CODE. STOP RUN.");
    let groups = [vec![caller("OPENA", "STOPPLAIN"), plain], vec![caller("OPENB", "STOPFILE"), with_file]];
    // The files of both, too.
    for dialect in [Dialect::MicroFocus, Dialect::GnuCobol, Dialect::Ibm] {
        check_groups_by("stop-open-files", &groups, &[], dialect);
    }
}

/// EXTERNAL data and files, which two programs share: the data described in
/// another way, the file with its record.
#[test]
fn externals() {
    let select = |status: &str| format!("SELECT E ASSIGN TO '@/ext.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS {status}.");
    let fd = "FD E IS EXTERNAL.\n01 ER PIC X(6).";
    let main = with_files("EXTM", &select("S"), fd, "01 X IS EXTERNAL.\n 05 XA PIC X(3).\n 05 XN PIC 9(3).\n01 S PIC XX.",
        "MOVE 'abc' TO XA. MOVE 12 TO XN. OPEN OUTPUT E. MOVE 'first' TO ER. WRITE ER. CALL 'EXTS'.
        DISPLAY XA ' ' XN ' ' S ' ' ER. WRITE ER FROM 'third'. CLOSE E. DISPLAY S. STOP RUN.");
    let sub = with_files("EXTS", &select("T"), fd, "01 X IS EXTERNAL.\n 05 XW PIC X(6).\n01 T PIC XX VALUE 'no'.",
        "DISPLAY XW ' ' T. MOVE 'zyx999' TO XW. DISPLAY ER. WRITE ER FROM 'second'. DISPLAY T. GOBACK.");
    check_groups("externals", &[vec![main, sub]], &[]);
}

/// What is after the literal of a VALUE clause.
fn strip_value(text: &str) -> &str {
    if text.starts_with(" '") || text.starts_with(' ') && text[1..].starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
        let end = text.find(".\n").or_else(|| text.rfind('.')).unwrap_or(text.len());
        &text[end..]
    } else {
        text
    }
}

#[test]
fn calls() {
    let add = |name: &str| {
        subprogram(name, "01 TIMES-CALLED PIC 9 VALUE 0.", "01 X PIC 9(3).\n01 Y PIC 9(3).\n01 Z PIC 9(5).", "X Y Z",
            "ADD 1 TO TIMES-CALLED. COMPUTE Z = X + Y. DISPLAY 'CALL ' TIMES-CALLED. GOBACK.")
    };
    let numbers = "01 A PIC 9(3) VALUE 5.\n01 B PIC 9(3) VALUE 7.\n01 R PIC 9(5) VALUE 0.\n01 I PIC 9(3).\n01 TX PIC X(5) VALUE '00042'.\n01 LONGER PIC X(8) VALUE '123  xyz'.";
    let person = "01 P.\n 05 P-NAME PIC X(5) VALUE 'ANN'.\n 05 P-AGE PIC 99 VALUE 31.\n 05 P-PAY PIC S9(5)V99 COMP-3 VALUE -1.25.\n 05 P-T PIC 9 OCCURS 3 TIMES VALUE 1.";
    let linkage = "01 Q.\n 05 Q-NAME PIC X(5).\n 05 Q-AGE PIC 99.\n 05 Q-PAY PIC S9(5)V99 COMP-3.\n 05 Q-T PIC 9 OCCURS 3 TIMES.";
    let groups = vec![
        vec![main_program("A1", numbers, "CALL 'S1' USING A B R. DISPLAY R. MOVE 10 TO A. CALL 'S1' USING A B R. DISPLAY R A B."), add("S1")],
        // Jumps from the phrases of a statement.
        vec![main_program("B1", numbers, "A0. CALL 'Z1' NOT ON EXCEPTION GO TO C. DISPLAY 'NO'. B0. DISPLAY 'NO'. C. DISPLAY 'C'."), subprogram("Z1", "", "", "", "GOBACK.")],
        // It does not change what it gets BY CONTENT.
        vec![main_program("A2", numbers, "CALL 'S2' USING BY CONTENT A BY REFERENCE B R. DISPLAY A B R. CALL 'S2' USING BY CONTENT '012' B BY REFERENCE R. DISPLAY R B."),
            subprogram("S2", "", "01 X PIC 9(3).\n01 Y PIC 9(3).\n01 Z PIC 9(5).", "X Y Z", "ADD 1 TO X Y. ADD X Y TO Z.")],
        // Groups.
        vec![main_program("A3", person, "CALL 'S3' USING P. DISPLAY P-NAME P-AGE P-T(1) P-T(2) P-T(3). IF P-PAY = 9.75 DISPLAY 'PAID'. DISPLAY P-PAY."),
            subprogram("S3", "", linkage, "Q", "DISPLAY Q-NAME '|' Q-AGE '|' Q-PAY. MOVE 'BOB' TO Q-NAME. ADD 1 TO Q-AGE. ADD 11 TO Q-PAY. MOVE 7 TO Q-T(2). EXIT PROGRAM.")],
        // As other kinds of items, and only a part of it.
        vec![main_program("A4", numbers, "CALL 'S4' USING TX LONGER. DISPLAY TX '|' LONGER '|'."),
            subprogram("S4", "", "01 X PIC 9(5).\n01 Y PIC X(3).", "X Y", "ADD 1 TO X. DISPLAY Y. MOVE 'Z' TO Y.")],
        // It comes back from inside, and stops all.
        vec![main_program("A5", numbers, "MOVE 1 TO I. CALL 'S5' USING I. MOVE 2 TO I. CALL 'S5' USING I. MOVE 3 TO I. CALL 'S5' USING I. DISPLAY 'NO'."),
            subprogram("S5", "01 N PIC 9 VALUE 0.", "01 K PIC 9(3).", "K", "A. ADD 1 TO N. PERFORM B. DISPLAY 'AFTER B ' N. B. DISPLAY 'B ' K. IF K = 2 GOBACK. IF K = 3 STOP RUN.")],
        // Jumps in it, and it ends after the last paragraph.
        vec![main_program("A6", numbers, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 CALL 'S6' USING I END-PERFORM DISPLAY I."),
            subprogram("S6", "", "01 K PIC 9(3).", "K", "A. PERFORM B THRU C. DISPLAY 'A'. GO TO D. B. IF K = 2 GO TO D. C. DISPLAY 'C'. D. DISPLAY 'D' K.")],
        // Called by several, and through others.
        vec![main_program("A7", numbers, "CALL 'S7' USING A. CALL 'T7' USING A. CALL 'S7' USING A. DISPLAY A."),
            subprogram("S7", "01 N PIC 9(3) VALUE 0.", "01 K PIC 9(3).", "K", "ADD 1 TO N. ADD N TO K. DISPLAY N K."),
            subprogram("T7", "", "01 L PIC 9(3).", "L", "DISPLAY 'T' L. CALL 'S7' USING L. DISPLAY 'T' L.")],
        // With NODYNAM CANCEL does nothing to S8, which CALL with a literal made a part of A8,
        // but it does to S16, which CALL with an item loaded. A long name is cut after 8
        // characters, and a dynamic call finds it so.
        vec![main_program("A16", "01 W PIC X(8) VALUE 's16'.\n01 L PIC X(20) VALUE 'LONG-NAME-OTHER'.", "CALL W. CALL W. CANCEL 'S16'. CALL W. CALL L."),
            subprogram("S16", "01 N PIC 9 VALUE 0.", "", "", "ADD 1 TO N. DISPLAY 'S' N."),
            subprogram("LONG-NAME-OF-PROGRAM", "", "", "", "DISPLAY 'LONG'.")],
        // A name in an item finds the program in A17 by its own name, and the one outside by
        // the name of its module, which is the same.
        vec!["IDENTIFICATION DIVISION.\nPROGRAM-ID. A17.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(20) VALUE 'S170LONG'.\nPROCEDURE DIVISION.
CALL W. MOVE 's17-long-name' TO W. CALL W. CALL W. MOVE 'S170LONG' TO W. CANCEL W. CALL W. MOVE 's17-long-name' TO W. CANCEL W. CALL W.
IDENTIFICATION DIVISION.\nPROGRAM-ID. S170LONG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nADD 1 TO N. DISPLAY 'INNER ' N.
END PROGRAM S170LONG.\nEND PROGRAM A17.\n".to_string(),
            subprogram("S17-LONG-NAME", "01 N PIC 9 VALUE 0.", "", "", "ADD 1 TO N. DISPLAY 'OUTER ' N.")],
        // Anew with CANCEL and INITIAL.
        vec![main_program("A8", numbers, "CALL 'S8'. CALL 'S8'. CANCEL 'S8'. CALL 'S8'. CALL 'T8'. CALL 'T8' NOT ON EXCEPTION DISPLAY 'CALLED' END-CALL."),
            subprogram("S8", "01 N PIC 9 VALUE 0.", "", "", "ADD 1 TO N. DISPLAY 'S' N."),
            subprogram("T8", "01 N PIC 9 VALUE 0.", "", "", "ADD 1 TO N. DISPLAY 'T' N.").replace("PROGRAM-ID. T8", "PROGRAM-ID. T8 INITIAL")],
        // RETURN-CODE comes back.
        vec![main_program("A9", numbers, "CALL 'S9' USING A. DISPLAY RETURN-CODE. MOVE 0 TO A. CALL 'S9' USING A. DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE."),
            subprogram("S9", "", "01 K PIC 9(3).", "K", "MOVE K TO RETURN-CODE.")],
        // A variable of a loop, which the program changes.
        vec![main_program("A10", numbers, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5 CALL 'S10' USING I DISPLAY I END-PERFORM."),
            subprogram("S10", "", "01 K PIC 9(3).", "K", "IF K = 2 MOVE 4 TO K.")],
        // Files in the one which is called, and left open.
        vec![main_program("A11", numbers, "CALL 'S11' USING TX. CALL 'S11' USING LONGER. STOP RUN."),
            with_files("S11", "SELECT F ASSIGN TO '@/log.txt' ORGANIZATION LINE SEQUENTIAL.", "FD F.\n01 R PIC X(9).", "01 OPENED PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 M PIC X(5).",
                "IF OPENED = 0 OPEN OUTPUT F MOVE 1 TO OPENED. WRITE R FROM M.").replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING M.")],
        // A parameter with several descriptions, of which the first one need not be used.
        vec![main_program("A13", "01 D PIC 9(8) VALUE 20240229.\n01 E.\n 05 E1 PIC X(3) VALUE 'ABC'.\n 05 E2 PIC 9(2) VALUE 12.",
            "CALL 'S13' USING D E. DISPLAY D E. CALL 'S13' USING BY CONTENT D BY REFERENCE E. DISPLAY D E."),
            subprogram("S13", "", "01 X PIC 9(8).\n01 X-PARTS REDEFINES X.\n 05 X-YEAR PIC 9(4).\n 05 X-REST PIC X(4).\n01 Y PIC X(5).\n01 Z REDEFINES Y.\n 05 Z1 PIC X(3).\n 05 Z2 PIC 99.", "X Y",
                "DISPLAY X-YEAR '|' X-REST '|' Z2. ADD 1 TO X-YEAR. ADD 1 TO Z2. MOVE 'Z' TO Y(1:1).")],
        vec![main_program("A14", numbers, "CALL 'S14' USING A TX. DISPLAY A TX. MOVE 'AB' TO TX. CALL 'S14' USING A TX."),
            subprogram("S14", "", "01 X PIC 9(3).\n01 Y PIC 9(5).\n01 Y-TEXT REDEFINES Y PIC X(5).", "X Y", "IF X NUMERIC ADD 1 TO X. IF Y NUMERIC ADD 1 TO Y ELSE DISPLAY 'NONE ' Y Y-TEXT.")],
        // By the name in an item, also one which is not there.
        vec![main_program("C1", "01 NAME-OF PIC X(8).\n01 A PIC 9(3) VALUE 5.", "A. MOVE 'C1A' TO NAME-OF. CALL NAME-OF USING A. DISPLAY A. MOVE 'c1b' TO NAME-OF. CALL NAME-OF USING A ON EXCEPTION DISPLAY 'NO' END-CALL DISPLAY A.
                MOVE 'C1X' TO NAME-OF. PERFORM B. CALL NAME-OF ON EXCEPTION GO TO C. DISPLAY 'NO'. B. CALL NAME-OF USING A ON EXCEPTION DISPLAY 'NONE ' NAME-OF. C. DISPLAY 'C'. MOVE 'C1A' TO NAME-OF CALL NAME-OF USING BY CONTENT A NOT ON EXCEPTION DISPLAY 'CALLED ' A END-CALL.
                MOVE SPACES TO NAME-OF CALL NAME-OF. DISPLAY 'NO'."),
            subprogram("C1A", "", "01 X PIC 9(3).", "X", "ADD 1 TO X. DISPLAY 'A' X."),
            subprogram("C1B", "01 N PIC 9 VALUE 0.", "01 X PIC X(2).", "X", "ADD 1 TO N. DISPLAY 'B' X N. MOVE '77' TO X. CALL 'C1C'. GOBACK."),
            subprogram("C1C", "", "", "", "DISPLAY 'C'.")],
        vec![main_program("C2", "01 NAME-OF PIC X(8) VALUE 'C2'.", "DISPLAY 'C2'. CALL NAME-OF ON EXCEPTION DISPLAY 'NO' END-CALL DISPLAY 'NO'.")],
        // LOCAL-STORAGE is new for each call.
        vec![main_program("C3", numbers, "PERFORM 2 TIMES CALL 'D3' USING A END-PERFORM. DISPLAY A."),
            subprogram("D3", "01 N PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 L PIC 9 VALUE 3.\n01 M PIC S9(3)V9.\n01 LX PIC X(9) VALUE '; // \" = '.\n01 T PIC 9 OCCURS 3 TIMES VALUE 2.\n01 G.\n 05 G1 PIC X(3) VALUE 'ABC'.\n 05 G2 PIC 9 OCCURS 2 TIMES VALUE 4.
01 H.\n 05 FILLER PIC X(3) VALUE '123'.\n01 HT REDEFINES H.\n 05 H1 PIC 9 OCCURS 3 TIMES.\n01 P PIC X(4) VALUE 'PQRS'.\n01 PP REDEFINES P.\n 05 P1 PIC X.\n 05 P2 PIC X(3).",
                "01 X PIC 9(3).", "X", "MOVE 1.5 TO M. ADD 1 TO N L M T(2) G2(1) X. MOVE N TO G1 H1(2) P1. DISPLAY N L M T(1) T(2) G H1(1) H1(2) P P2 LX. MOVE 'Z' TO LX P. MOVE 9 TO M.")],
        // All of a table, also what its group does not have at the moment.
        vec![main_program("E1", "01 N PIC 9 VALUE 2.\n01 G.\n 05 T PIC 9 OCCURS 1 TO 5 DEPENDING ON N VALUE 1.", "CALL 'E2' USING G. DISPLAY G. MOVE 5 TO N. DISPLAY G. MOVE 3 TO N. CALL 'E2' USING BY CONTENT G. DISPLAY G."),
            subprogram("E2", "", "01 X.\n 05 Y PIC 9 OCCURS 5 TIMES.", "X", "DISPLAY Y(1) Y(3). MOVE 7 TO Y(2) Y(4).")],
        // The parts of a table, and a part of an item.
        vec![main_program("A12", person, "CALL 'S12' USING P-T(2) P-NAME(2:2). DISPLAY P-T(1) P-T(2)."),
            subprogram("S12", "", "01 K PIC 9.\n01 M PIC XX.", "K M", "DISPLAY K M. MOVE 8 TO K.")],
    ];
    check_groups("calls", &groups, &[]);
}

#[test]
fn what_it_looks_like() {
    let main = main_program("MAIN-PROGRAM", "01 WS-PRICE PIC 9(5)V99 VALUE 10.\n01 WS-TAX PIC 9(5)V99 VALUE 0.", "CALL 'TAX' USING WS-PRICE WS-TAX. DISPLAY WS-TAX.");
    let tax = subprogram("TAX", "", "01 PRICE PIC 9(5)V99.\n01 TAX-AMOUNT PIC 9(5)V99.", "PRICE TAX-AMOUNT", "COMPUTE TAX-AMOUNT = PRICE * 0.19.");
    let classes = translated_together(&[main, tax], Default::default()).unwrap();
    let expected = "
        Tax tax = Tax.program;
        tax.price = price;
        tax.taxAmount = this_tax;
        tax.run();
        this_tax = tax.taxAmount;"
        .replace("this_tax", "tax");
    let java = &classes[0].source;
    // The program and its item have the same name, so one of them gets another.
    assert!(java.contains("Tax tax2 = Tax.program;") && java.contains("tax2.run();"), "{expected}\n\n{java}");
    assert!(!java.contains("tax2.price;"), "what it does not change is not taken back:\n{java}");
    assert!(!classes[1].source.contains("main("), "{}", classes[1].source);

    let menu = main_program("MENU", "01 WS-CHOICE PIC X(8) VALUE 'PRINTOUT'.", "CALL WS-CHOICE ON EXCEPTION DISPLAY 'NONE'.");
    let report = subprogram("PRINTOUT", "LOCAL-STORAGE SECTION.\n01 LS-PAGE PIC 99 VALUE 1.\n01 LS-TOTALS.\n 05 LS-TOTAL PIC 99 VALUE 0.", "", "", "ADD 1 TO LS-PAGE LS-TOTAL.");
    let classes = translated_together(&[menu, report], Default::default()).unwrap();
    let expected = r#"
        String called = Cobol.programName(choice, "WS-CHOICE");
        switch (Cobol.calledName(called, true)) {
            case "PRINTOUT" -> {
                Printout.program.run();
            }
            case "MENU" -> throw new IllegalStateException(called + " cannot be called here");
            default -> {"#;
    assert!(classes[0].source.contains(expected), "{}", classes[0].source);
    // With a description of the input a program which is not given ends the run, also with ON EXCEPTION (T0461).
    let default = classes[0].source.split_once("            default -> {").unwrap().1;
    let undescribed = default.find("if (CobolDescription.given())").filter(|_| default.contains("there is no program"));
    assert!(undescribed.is_some_and(|at| at < default.find("Cobol.outPrintln(\"NONE\");").unwrap()), "{}", classes[0].source);
    let expected = "
    private void startLocalStorage() {
        page = 1;
        totals = new Totals();
    }

    void run() {
        startLocalStorage();";
    assert!(classes[1].source.contains(expected), "{}", classes[1].source);
}

/// How a program which is called with a literal and NODYNAM was called is kept by its class,
/// as long as the program is there, not by all of the JVM.
#[test]
fn how_programs_were_called() {
    let main = main_program("M18", "01 W PIC X(8) VALUE 'S18'.", "CALL 'S18'. CALL W. CANCEL 'S18'.");
    let called = subprogram("S18", "", "", "", "DISPLAY 'S'.");
    let classes = translated_together(&[main, called], Default::default()).unwrap();
    let (m, s) = (&classes[0].source, &classes[1].source);
    assert!(m.contains("S18.calledDynamically = Cobol.calledAs(\"S18\", S18.calledDynamically, false);"), "{m}");
    assert!(m.contains("S18.calledDynamically = Cobol.calledAs(\"S18\", S18.calledDynamically, true);"), "{m}");
    assert!(m.contains("if (Boolean.TRUE.equals(S18.calledDynamically))"), "{m}");
    assert!(s.contains("    static Boolean calledDynamically;"), "{s}");
}

#[test]
fn what_is_refused() {
    let refused = |sources: &[String], expected: &str| {
        let errors = translated_together(sources, Default::default()).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    let data = "01 A PIC 9 VALUE 1.\n01 P PIC X(8) VALUE 'S'.\n01 G.\n 05 G1 PIC X.\n 05 G2 PIC X(9).";
    let s = |linkage: &str, using: &str, procedure: &str| subprogram("S", "", linkage, using, procedure);
    let main = |procedure: &str| main_program("M", data, procedure);
    let two = "01 X PIC X.\n01 Y PIC X.";
    // Java makes no calls of IMS or IBM MQ, which the interpreter makes with a description of the input.
    refused(&[main("CALL 'CBLTDLI' USING A.")], "CALL of CBLTDLI, which is not among the given programs");
    refused(&[main("CALL 'MQCONN' USING A.")], "CALL of MQCONN, which is not among the given programs");
    refused(&[main("CALL P ON EXCEPTION MOVE 1 TO A NOT ON EXCEPTION DISPLAY 'B' END-CALL."), s("", "", "GOBACK.")], "with both ON EXCEPTION and NOT ON EXCEPTION");
    refused(&[main("CALL P."), s("01 X PIC X(8).", "X", "CALL X.")], "called again before it came back");
    refused(&[main("CALL 'S' USING A."), s(two, "X Y", "STRING X DELIMITED BY SIZE INTO Y.")], "with 1 of the 2 items");
    refused(&[main("CALL 'S' USING A."), s("01 X PIC X(3).", "X", "DISPLAY X.")], "shorter than X");
    refused(&[main("CALL 'S'."), s("", "", "CALL 'M'.")], "called again before it came back");
    // USE FOR DEBUGGING is left out, as without the switch for debugging; also without DEBUGGING MODE.
    let file = |files: &str, procedure: &str| with_files("F", IN, files, "01 N PIC 9.", procedure);
    let declaring = file("FD F.\n01 R PIC X.", "DECLARATIVES.\nDBG SECTION. USE FOR DEBUGGING ON M.\nEND DECLARATIVES.\nM SECTION. OPEN INPUT F.");
    let translated = |sources: &[String]| translated_together(sources, Default::default()).map(|_| ()).unwrap_or_else(|e| panic!("{e:?}"));
    translated(&[declaring]);
    let debugging = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n\
                     PROCEDURE DIVISION.\nDECLARATIVES.\nDX SECTION. USE FOR DEBUGGING ON ALL PROCEDURES.\nD1. EXIT.\nEND DECLARATIVES.\nM SECTION. STOP RUN.\n";
    translated(&[debugging.into()]);
    refused(&[main("EXEC CICS RETURN END-EXEC.")], "not supported in Java: EXEC CICS");
    refused(&[main("EXEC DLI CHKP ID('C1') END-EXEC.")], "not supported in Java: EXEC DLI");
}

/// CALL of a program which is not given (CALL, HRLHLHPDF902): ON EXCEPTION or ON OVERFLOW is done, and
/// without one the run ends, as in the interpreter, which says "there is no program". The translation
/// notes it, as a description of the input could tell the interpreter of such a program.
#[test]
fn call_of_a_program_not_given_hrlhlhpdf902() {
    let data = "01 A PIC X(4) VALUE 'abcd'.\n01 N PIC 9 VALUE 0.";
    let main = main_program(
        "M",
        data,
        "CALL 'NOPE' ON EXCEPTION DISPLAY 'NONE' END-CALL. CALL 'NOPE' USING A ON OVERFLOW DISPLAY 'OVER' END-CALL. \
         CALL 'NOPE' USING BY CONTENT A N ON EXCEPTION ADD 1 TO N NOT ON EXCEPTION DISPLAY 'NOT' END-CALL. DISPLAY N. \
         CALL 'S' USING A. DISPLAY A. IF N = 2 CALL 'NOPE' USING A END-CALL END-IF. DISPLAY 'NOT HERE'. CALL 'NOPE'. DISPLAY 'END'. STOP RUN.",
    );
    let called = subprogram("S", "", "01 X PIC X(4).", "X", "MOVE 'wxyz' TO X. GOBACK.");
    check_groups("not-given", &[vec![main.clone(), called.clone()]], &[]);
    let notes = translated_together(&[main, called], Default::default()).unwrap().iter().flat_map(|c| c.notes.clone()).map(|n| n.text).collect::<Vec<_>>();
    assert!(notes.iter().any(|n| n.contains("CALL of NOPE, which is not among the given programs, does what cobaltite run does")), "{notes:?}");
    // With EXEC SQL, which can leave bytes unknown, the items given are checked first, as in the interpreter.
    let java = |procedure: &str| {
        let source = main_program("Q", "01 H PIC X(4).\n01 G.\n 05 G1 PIC X(4).", procedure);
        translated_together(&[source], Dialect::MicroFocus).unwrap().remove(0).source
    };
    let with_sql = java("EXEC SQL SELECT 'a' INTO :H FROM DUAL END-EXEC. CALL 'NOPE' USING H G.");
    assert_eq!(with_sql.matches("Cobol.checkUnknown(").count(), 1, "{with_sql}");
    assert!(!java("CALL 'NOPE' USING H G.").contains("Cobol.checkUnknown("));
}

/// A program of the tests of `cobaltite compile`, in free format, without the sequence and indicator
/// areas.
fn fixture(name: &str) -> String {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let line = |l: &str| match l.get(6..7) {
        Some("*") => format!("*>{}", &l[7..]),
        Some("$") => l[6..].to_string(),
        _ => l.get(7..).unwrap_or_default().to_string(),
    };
    fixed.lines().map(line).collect::<Vec<_>>().join("\n") + "\n"
}

/// [MF] The item after RETURNING or GIVING of a CALL is the one which its subscripts name before the program runs, whatever that does to
/// them (ANSI X3.23-1985, 4.3.8, page IV-18). For IBM it is found when the program has come back, by the rules of MOVE (Enterprise COBOL
/// 6.4 Language Reference, pages 323 and 401), and so does cobc 3.2 (measured).
/// Also in a CALL without arguments, where the subscript is GLOBAL or EXTERNAL, and for a group with an OCCURS DEPENDING ON.
/// The programs of the tests of `cobaltite compile`, with what they show.
#[test]
fn subscript_of_the_item_after_returning_ansi_1985_iv_18() {
    let all = [
        ("giving-subscript-mf", Dialect::MicroFocus),
        ("giving-subscript-global-mf", Dialect::MicroFocus),
        ("giving-subscript-depending-mf", Dialect::MicroFocus),
        ("returning-subscript-ibm", Dialect::Ibm),
        ("returning-subscript-gc", Dialect::GnuCobol),
    ];
    for (name, dialect) in all {
        let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.shows", env!("CARGO_MANIFEST_DIR"));
        let shows = std::fs::read_to_string(path).unwrap();
        let expected: String = shows.lines().filter(|l| !l.starts_with("exit")).map(|l| format!("{l}\n")).collect();
        assert_eq!(common::interpreted_by(&[fixture(name)], dialect), expected, "{name}");
        check_groups_by(name, &[vec![fixture(name)]], &[], dialect);
    }
    // A subscript which is wrong before the CALL ends the run there, though the program would set a right one. The message is that of run.
    let name = "giving-subscript-wrong-mf";
    assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), "A\nFAILED");
    check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
    let failures = java_failures(name, &[vec![fixture(name)]], Dialect::MicroFocus);
    assert!(failures.contains(":13:5: a subscript of T is 0, and has to be from 1 to 3"), "{failures}");
    // Not yet in Java: the address of an item of the LINKAGE SECTION as an argument, and elements which an OCCURS DEPENDING ON makes shorter.
    let refused = [
        ("returning-address-mf", Dialect::MicroFocus, "not supported in Java: ADDRESS OF L"),
        ("returning-address-ibm", Dialect::Ibm, "not supported in Java: ADDRESS OF L"),
        ("returning-address-header-mf", Dialect::MicroFocus, "not supported in Java: ADDRESS OF L"),
        ("returning-address-header-none-mf", Dialect::MicroFocus, "not supported in Java: ADDRESS OF L"),
        ("returning-subscript-depending-ibm", Dialect::Ibm, "not supported in Java: T, as its place or length depends on an OCCURS DEPENDING ON which is not at the end"),
    ];
    for (name, dialect, expected) in refused {
        let errors = translated_together(&[fixture(name)], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == expected), "{name}: {errors:?}");
    }
}

/// The arguments of a CALL are found before the program is entered (HRLHLHPDF804), and what is copied before it is looked for, whether
/// the program uses them or not: a subscript (ANSI X3.23-1985 4.3.8, page IV-18) or a part out of range ends the run at the CALL. The
/// first CALL has them in range and is executed.
#[test]
fn argument_out_of_range_which_the_program_does_not_use_hrlhlhpdf804() {
    let source = |set: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. ARGOUT. DATA DIVISION. WORKING-STORAGE SECTION. 01 T. 05 E PIC X(4) OCCURS 3 VALUE 'abcd'. 01 I PIC 9 VALUE 2. 01 W PIC X(4) VALUE 'wxyz'. 01 U. 05 V PIC S9(9) COMP OCCURS 3 VALUE 1.
01 G. 05 H PIC X VALUE 'h'. 05 Q PIC X(4) OCCURS 1 TO 3 DEPENDING ON I.
PROCEDURE DIVISION. {statement} DISPLAY 'BEFORE ' E(2) MOVE {set} TO I {statement} DISPLAY 'AFTER' STOP RUN.
END PROGRAM ARGOUT.
IDENTIFICATION DIVISION. PROGRAM-ID. UNUSED. DATA DIVISION. LINKAGE SECTION. 01 K PIC X(4). 01 M PIC X(4). PROCEDURE DIVISION USING K M. DISPLAY 'CALLED' GOBACK.
END PROGRAM UNUSED.
IDENTIFICATION DIVISION. PROGRAM-ID. SETS. DATA DIVISION. LINKAGE SECTION. 01 K PIC X(4). PROCEDURE DIVISION USING K. DISPLAY 'CALLED' MOVE 'new' TO K GOBACK.
END PROGRAM SETS.
IDENTIFICATION DIVISION. PROGRAM-ID. READS. DATA DIVISION. LINKAGE SECTION. 01 K PIC X. PROCEDURE DIVISION USING K. DISPLAY 'CALLED ' K GOBACK.
END PROGRAM READS.
IDENTIFICATION DIVISION. PROGRAM-ID. BYVAL. DATA DIVISION. LINKAGE SECTION. 01 K PIC S9(9) COMP. PROCEDURE DIVISION USING BY VALUE K. DISPLAY 'CALLED' GOBACK.
END PROGRAM BYVAL.
"
        )
    };
    let cases = [
        ("4", "CALL 'UNUSED' USING E(I) W"),
        ("0", "CALL 'UNUSED' USING W E(I)"),
        ("4", "CALL 'UNUSED' USING BY CONTENT E(I) W"),
        ("5", "CALL 'UNUSED' USING W E(1)(I:1)"),
        ("4", "CALL 'UNUSED' USING W E(1)(1:I + 1)"),
        ("4", "CALL 'SETS' USING E(I)"),
        ("4", "CALL 'SETS' USING W E(I)"),
        ("4", "CALL 'BYVAL' USING BY VALUE V(I)"),
        ("4", "CALL 'NONE' USING BY CONTENT E(I) ON EXCEPTION DISPLAY 'NONE' END-CALL"),
        // OCCURS DEPENDING ON above its maximum in what is copied (HRLHLHPDF40F), and a part after the occurrences which are there. The group
        // BY REFERENCE is its storage, whatever the number is.
        ("4", "CALL 'UNUSED' USING BY CONTENT G W"),
        ("1", "CALL 'UNUSED' USING G(9:1) W"),
    ];
    for (what, dialect) in [("argout-ibm", Dialect::Ibm), ("argout-mf", Dialect::MicroFocus)] {
        let groups: Vec<Vec<String>> = cases.iter().map(|(set, statement)| vec![source(set, statement)]).collect();
        for (group, (_, statement)) in groups.iter().zip(&cases) {
            let shown = common::interpreted_by(group, dialect);
            assert!(shown.contains("BEFORE") && shown.contains("FAILED") && !shown.contains("AFTER"), "{dialect:?} {statement}: {shown}");
            assert_eq!(shown.matches("CALLED").count() + shown.matches("NONE").count(), 1, "{dialect:?} {statement}: {shown}");
        }
        for (n, group) in groups.into_iter().enumerate() {
            check_groups_by(&format!("{what}-{n}"), &[group], &[], dialect);
        }
    }
}

/// A subscript out of range beside a group BY REFERENCE whose OCCURS DEPENDING ON is above its maximum, in either order: the program gets the
/// storage of the group (HRLHLHPDF804), so only the subscript ends the run (ANSI X3.23-1985, 4.3.8, page IV-18).
#[test]
fn number_of_occurrences_of_an_argument_by_reference_is_not_looked_at_hrlhlhpdf804() {
    for name in ["argument-order-mf", "argument-order-count-mf"] {
        assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), "CALLED\nBEFORE\nFAILED", "{name}");
        check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
        let failures = java_failures(name, &[vec![fixture(name)]], Dialect::MicroFocus);
        assert!(failures.contains("a subscript of E is 4, and has to be from 1 to 3") && !failures.contains("occurrences in G"), "{name}: {failures}");
    }
    let name = "argument-occurrences-mf";
    assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), "CALLED\nBEFORE\nCALLED\nAFTER\n");
    check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
}

/// [MF] A part of an item after RETURNING and GIVING of a CALL (HRLHLHPDF804, HRLHLHCLANU045F005): only it is set, and where it starts
/// counts as before the CALL (ANSI X3.23-1985, 4.3.8, page IV-18). The programs of the tests of `cobaltite compile`, with what they show.
#[test]
fn part_of_the_item_after_returning_hrlhlhpdf804() {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/returning-part-mf.shows", env!("CARGO_MANIFEST_DIR"));
    let expected: String = std::fs::read_to_string(path).unwrap().lines().filter(|l| !l.starts_with("exit")).map(|l| format!("{l}\n")).collect();
    assert_eq!(common::interpreted_by(&[fixture("returning-part-mf")], Dialect::MicroFocus), expected);
    check_groups_by("returning-part-mf", &[vec![fixture("returning-part-mf")]], &[], Dialect::MicroFocus);
    // What is wrong ends the run before or after the program, as in the interpreter.
    for (name, shown) in [("returning-part-start-mf", "A\nFAILED"), ("returning-part-type-mf", "A\nCALLED\nFAILED")] {
        assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), shown, "{name}");
        check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
    }
    // Another size is found when it is translated; the call convention 1024 is for native COBOL only (HRCDRHCDIR2M).
    let size = "not supported in Java: CALL of GIVEPART with BY VALUE or RETURNING where its header has something else";
    for (name, expected) in [("returning-part-size-mf", size), ("returning-part-1024-mf", cobaltite_java::CALL_CONVENTION_1024)] {
        let errors = translated_together(&[fixture(name)], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == expected), "{name}: {errors:?}");
    }
}

/// [MF] The length of such a part is only known when the program is executed: it and the start count as before the CALL (ANSI X3.23-1985,
/// 4.3.8, page IV-18), and it has to be that of what is given back (HRLHLHPDF804), not more than the system area has (UCA022).
#[test]
fn length_of_the_part_after_returning_hrlhlhpdf804() {
    let name = "returning-part-length-mf";
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.shows", env!("CARGO_MANIFEST_DIR"));
    let expected: String = std::fs::read_to_string(path).unwrap().lines().filter(|l| !l.starts_with("exit")).map(|l| format!("{l}\n")).collect();
    assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), expected);
    check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
    for (name, text) in [
        ("returning-part-length-far-mf", "T(5:6) is not within its 8 characters"),
        ("returning-part-length-none-mf", "T(5:0) is not within its 8 characters"),
        ("returning-part-length-zero-mf", "GIVEPART gives back 4 bytes, but T after RETURNING has 0"),
        ("returning-part-length-size-mf", "GIVEPART gives back 4 bytes, but T after RETURNING has 3"),
        ("returning-part-length-header-mf", "HEADPART gives back LV, which is not described as T"),
        ("returning-part-length-uca022-mf", "T after RETURNING, which is not a number and has 9 bytes, more than the 4 of the system area"),
    ] {
        assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), "A\nFAILED", "{name}");
        check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
        let failures = java_failures(name, &[vec![fixture(name)]], Dialect::MicroFocus);
        assert!(failures.contains(text), "{name}: {failures}");
    }
}

/// [MF] ENTRY of Micro Focus (HRLHLHPDF902, HRPGRHPROG03 of Visual COBOL 11.0): the programs with
/// ENTRY statements of the tests of `cobaltite compile`, which do the same compiled as with `run`, do
/// the same in Java, and fail with the same messages.
#[test]
fn micro_focus_entry_points() {
    let before = |entry: &str| format!("CALL of the entry point {entry} before P itself was called, which an entry point can only be after (HRPGRHPROG03)");
    let reached = "not supported: control reaches ENTRY E1 from the statement before it, which none of the pages which were read tells of (HRLHLHPDF902, HRPGRHPROG03)";
    let all = [("entries-mf", before("E2")), ("entries-before-mf", before("E1")), ("entries-initial-mf", before("E1")), ("entries-falling-mf", reached.to_string())];
    for (name, failure) in &all {
        check_groups_by(name, &[vec![fixture(name)]], &[], Dialect::MicroFocus);
        let failures = java_failures(name, &[vec![fixture(name)]], Dialect::MicroFocus);
        assert!(failures.contains(failure.as_str()), "{name}: {failures}");
    }
    // Where it happened, as the interpreter tells it: the CALL in line 6, column 5 of the source in
    // free form, which `fixture` makes.
    let interpreted = common::interpreted_failure(&[fixture("entries-before-mf")], Dialect::MicroFocus);
    assert_eq!(interpreted, format!("{}:6:5: {}", common::source_name(0), before("E1")));
    let failures = java_failures("entries-before-located", &[vec![fixture("entries-before-mf")]], Dialect::MicroFocus).replace("\r\n", "\n");
    assert!(failures.contains(&format!(": {interpreted}\n")), "{failures}");
    // "This directive is supported for native COBOL only" (MAPNAME, HRCDRHCDIR8X of Visual COBOL 11.0).
    let errors = translated_together(&[fixture("entries-mapname-mf")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e == "not supported in Java: MAPNAME, which Micro Focus has for native COBOL only"), "{errors:?}");
}

/// [MF] "When translating to JVM COBOL, the ENTRY statement is not allowed in a nested block of
/// statements, such as in an IF statement without its end" (HRLHLHPDF902 of Visual COBOL 11.0, in
/// other words). NEXT SENTENCE before an ENTRY statement in the same sentence would go on after it.
#[test]
fn micro_focus_entry_points_which_are_refused() {
    let refused = |procedure: &str, expected: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    GOBACK.\n{procedure}\n");
        let errors = translated_together(&[source], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == expected), "{errors:?}");
    };
    refused("A.\n    IF N = 0\n        ENTRY \"E1\"\n    END-IF\n    GOBACK.", "not supported in Java: ENTRY in a block of statements in another statement, which JVM COBOL does not allow (HRLHLHPDF902)");
    refused("A.\n    IF N = 0 NEXT SENTENCE END-IF ENTRY \"E1\".\n    GOBACK.", "not supported in Java: NEXT SENTENCE before an ENTRY statement in the same sentence");
}

/// BY VALUE and RETURNING by the rules of IBM: the items are described as the parameters.
#[test]
fn values_and_returning() {
    let data = "01 N PIC S9(9) COMP VALUE -7.\n01 H PIC 9(4) COMP VALUE 300.\n01 C PIC X VALUE 'c'.\n01 T PIC X(3) VALUE 'xyz'.\n01 R PIC S9(5)V99 COMP-3 VALUE 1.\n01 TX PIC X(5) VALUE 'old'.\n01 G.\n 05 G1 PIC X(2) VALUE 'G1'.\n 05 G2 PIC S9(3) VALUE 1.\n01 NAME-OF PIC X(8) VALUE 'V2'.";
    let with_returning = |name: &str, linkage: &str, using: &str, returning: &str, body: &str| {
        let from = if using.is_empty() { "PROCEDURE DIVISION.".to_string() } else { format!("PROCEDURE DIVISION USING {using}.") };
        let all = subprogram(name, "01 TIMES-CALLED PIC 9 VALUE 0.", linkage, using, body);
        assert!(all.contains(&from), "{all}");
        all.replace(&from, &format!("{} RETURNING {returning}.", from.trim_end_matches('.')))
    };
    let groups = vec![
        vec![main_program("V1", data, "CALL 'V2' USING BY VALUE N H C BY REFERENCE T. DISPLAY N H C T. CALL 'V2' USING BY VALUE 12 H 'q' BY REFERENCE T. CALL NAME-OF USING BY VALUE LENGTH OF T H T(2:1) BY REFERENCE T. CALL 'V2' USING BY VALUE ZERO H SPACE BY REFERENCE T. DISPLAY T."),
            subprogram("V2", "", "01 X PIC S9(9) COMP.\n01 Y PIC 9(4) COMP.\n01 V PIC X.\n01 W PIC X(3).", "BY VALUE X Y V BY REFERENCE W", "DISPLAY X Y V W. ADD 1 TO X Y. MOVE V TO W. MOVE 'z' TO V. DISPLAY X Y V W.")],
        vec![main_program("V3", data, "MOVE 3 TO RETURN-CODE. CALL 'V4' USING BY VALUE N RETURNING R. DISPLAY R. CALL 'V5' RETURNING TX. DISPLAY TX '|'. CALL 'V5' RETURNING TX. DISPLAY TX '|'. CALL 'V6' USING N RETURNING G. DISPLAY G1 G2 N. DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE."),
            with_returning("V4", "01 X PIC S9(9) COMP.\n01 Y PIC S9(5)V99 COMP-3.", "BY VALUE X", "Y", "COMPUTE Y = X * 1.25. MOVE 9 TO RETURN-CODE."),
            with_returning("V5", "01 Y PIC X(5).", "", "Y", "ADD 1 TO TIMES-CALLED. MOVE TIMES-CALLED TO Y."),
            with_returning("V6", "01 X PIC S9(9) COMP.\n01 Y.\n 05 Y1 PIC X(2).\n 05 Y2 PIC S9(3).", "X", "Y", "MOVE 'ab' TO Y1. MOVE X TO Y2. ADD 1 TO X.")],
        vec![main_program("V7", data, "CALL 'V8' USING BY CONTENT LENGTH OF T."), subprogram("V8", "", "01 X PIC 9(9) COMP.", "X", "DISPLAY X.")],
    ];
    check_groups("values", &groups, &[]);

    let refused = |call: &str, sub: String, expected: &str| {
        let errors = translated_together(&[main_program("T", data, call), sub], Dialect::Ibm).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == &format!("not supported in Java: {expected}")), "{errors:?}");
    };
    let sub = || subprogram("SUB", "", "01 X PIC S9(9) COMP.", "BY VALUE X", "DISPLAY X.");
    let not = "CALL of SUB with BY VALUE or RETURNING where its header has something else";
    refused("CALL 'SUB' USING BY VALUE N RETURNING R.", sub(), not);
    // What is not passed as the header has it ends the run at the CALL.
    for (i, (call, text)) in [
        ("CALL 'SUB' USING N.", "N is passed BY REFERENCE or BY CONTENT, but SUB has the parameter X BY VALUE"),
        ("CALL 'SUB' USING BY VALUE H.", "H is passed BY VALUE, but is not described as the parameter X"),
    ].into_iter().enumerate() {
        let group = vec![main_program(&format!("ATCALL{i}"), data, call), sub()];
        assert!(interpreted_failure(&group, Dialect::Ibm).contains(text), "{call}");
        check_groups(&format!("values-at-call-{i}"), &[group.clone()], &[]);
        let theirs = java_failures(&format!("values-at-call-{i}-text"), &[group], Dialect::Ibm);
        assert!(theirs.contains(text), "{call}: {theirs}");
    }
    refused("CALL 'SUB' USING OMITTED.", subprogram("SUB", "", "01 X PIC 9.", "X", "CONTINUE."), "CALL with OMITTED or NULL, which pass a null address");
}

/// NOADV and VLR of IBM, as in `crates/cobaltite-interp/tests/options.rs`.
#[test]
fn options_of_files() {
    let printer = with_files(
        "NOADV",
        "SELECT F ASSIGN TO '@/noadv.txt' FILE STATUS S.",
        "FD F.\n01 R PIC X(5).",
        "01 S PIC XX.",
        "OPEN OUTPUT F. WRITE R FROM 'XABCD' AFTER ADVANCING 1 LINE. WRITE R FROM ' EF'. WRITE R FROM 'YGH' BEFORE PAGE. CLOSE F. DISPLAY S.",
    );
    let lengths = |name: &str| {
        with_files(
            name,
            &format!("SELECT W ASSIGN TO '@/{name}.dat' FILE STATUS S.\nSELECT V ASSIGN TO '@/{name}.dat' FILE STATUS S."),
            "FD W RECORD VARYING FROM 1 TO 80 DEPENDING ON L.\n01 WR PIC X(80).\nFD V RECORD VARYING IN SIZE FROM 10 TO 50 DEPENDING ON L RECORDING MODE V.\n01 R20 PIC X(20).\n01 R50 PIC X(50).",
            "01 S PIC XX.\n01 L PIC 99.",
            "OPEN OUTPUT W. MOVE ALL 'x' TO WR. MOVE 5 TO L. WRITE WR. MOVE 15 TO L. WRITE WR. MOVE 40 TO L. WRITE WR. MOVE 70 TO L. WRITE WR. CLOSE W.
             OPEN INPUT V. PERFORM 4 TIMES READ V DISPLAY S ' ' L END-PERFORM. CLOSE V.",
        )
    };
    // The same for a relative file.
    let keyed = |name: &str| {
        with_files(
            name,
            &format!("SELECT W ASSIGN TO '@/{name}.dat' ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY K FILE STATUS S.\n\
                      SELECT V ASSIGN TO '@/{name}.dat' ORGANIZATION RELATIVE ACCESS SEQUENTIAL FILE STATUS S."),
            "FD W RECORD VARYING FROM 1 TO 80 DEPENDING ON L.\n01 WR PIC X(80).\nFD V RECORD VARYING IN SIZE FROM 10 TO 50 DEPENDING ON L.\n01 R20 PIC X(20).\n01 R50 PIC X(50).",
            "01 S PIC XX.\n01 L PIC 99.\n01 K PIC 9.",
            "OPEN OUTPUT W. MOVE ALL 'x' TO WR. MOVE 1 TO K. MOVE 5 TO L. WRITE WR. MOVE 2 TO K. MOVE 15 TO L. WRITE WR.
             MOVE 3 TO K. MOVE 40 TO L. WRITE WR. MOVE 4 TO K. MOVE 70 TO L. WRITE WR. CLOSE W.
             OPEN INPUT V. PERFORM 4 TIMES READ V DISPLAY S ' ' L END-PERFORM. CLOSE V.",
        )
    };
    check_groups("options of files", &[
        vec![format!("       CBL NOADV\n{printer}")],
        vec![format!("       CBL VLR(COMPAT)\n{}", lengths("VLRC"))],
        vec![lengths("VLRS")],
        vec![format!("       CBL VLR(COMPAT)\n{}", keyed("KVLRC"))],
        vec![keyed("KVLRS")],
    ], &[]);
}

/// What follows a record which is shorter than the area is undefined ("READ statement notes" in
/// the Language Reference of 6.4): Java ends a program which uses it where the interpreter does,
/// by the rules of `cobaltite_ir::undefined`.
#[test]
fn undefined_rest_of_area() {
    let program = |name: &str, procedure: &str| {
        let write = "OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. MOVE 'DEFGHI' TO R. MOVE 6 TO L. WRITE R. CLOSE F. OPEN I-O F. READ F.";
        with_files(
            name,
            &format!("SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S."),
            "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\n01 G.\n 05 G1 PIC X(3).\n 05 G2 PIC 9(3).",
            "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 N PIC 9(3).\n01 N6 PIC 9(6).\n01 J PIC X(3) JUSTIFIED RIGHT.\n01 TB.\n 05 TE PIC X(6) OCCURS 2.\n01 GL PIC X(6) GLOBAL.\n01 EX PIC X(6) EXTERNAL.",
            &format!("{write} DISPLAY S ' ' L ' ' R(1:L).\n{procedure}\nCLOSE F. DISPLAY 'END'."),
        )
    };
    let all = [
        // The undefined part is used.
        ("UMOVE", "MOVE R(4:2) TO W. DISPLAY W(3:1) '|'. DISPLAY W."),
        ("UGROUP", "MOVE G TO W. DISPLAY W(1:3) '|'. DISPLAY W."),
        ("UADD", "ADD G2 TO N. DISPLAY 'NO'."),
        ("UIF", "IF R(1:1) = 'A' AND G2 = 0 DISPLAY 'NO' END-IF."),
        ("UWRITE", "MOVE 6 TO L. REWRITE R. DISPLAY 'NO'."),
        ("USHORT", "MOVE G TO S W. DISPLAY S '|'. DISPLAY W."),
        // MOVE carries what is undefined to the receiving item, also through others, into a table, and
        // with JUSTIFIED from the right (pp. 174, 198, 403 of the Language Reference of 6.4).
        ("UCHAIN", "MOVE ALL '-' TO TB. MOVE R TO W. MOVE W TO TE(2). DISPLAY TE(2)(1:3) '|' TE(1) '|'. IF TE(2) = SPACES DISPLAY 'NO' END-IF."),
        ("UJUST", "MOVE R TO J. DISPLAY 'MOVED'. DISPLAY J."),
        ("DCARRY", "MOVE R TO W. MOVE 'XYZ' TO W(4:3). DISPLAY W '|'."),
        // A group to a number is a group move: the bytes go there as they are ("Group moves", p. 405 of the
        // Language Reference of 6.4), also those which are not digits, and the marks with them.
        ("UNUMBER", "MOVE G TO N N6. DISPLAY N(1:3) '|'. DISPLAY N6."),
        ("DNUMBERG", "MOVE 'ABC123' TO R. MOVE G TO N6. DISPLAY N6(1:6) '|'. MOVE '123456' TO R. MOVE G TO N6. ADD 1 TO N6. DISPLAY N6 '|'."),
        // REWRITE FROM and INITIALIZE are MOVEs, which carry the marks ("FROM phrase", pp. 304, 432; "INITIALIZE
        // statement", p. 352 of the Language Reference of 6.4): the record is written with the part
        // which the length tells.
        ("UFROM", "MOVE R TO W. MOVE 6 TO L. REWRITE R FROM W. DISPLAY 'NO'."),
        ("DFROM", "MOVE R TO W. MOVE 3 TO L. REWRITE R FROM W. DISPLAY S."),
        ("UINIT", "MOVE R TO W. INITIALIZE J REPLACING ALPHANUMERIC BY W. DISPLAY 'MOVED'. DISPLAY J."),
        // Also into each occurrence of a table (T0152: Java once had no subscript there).
        ("UINITT", "MOVE R TO W. INITIALIZE TB REPLACING ALPHANUMERIC BY W. DISPLAY 'MOVED'. DISPLAY TE(2)."),
        // Something is put there first, or only the record is used.
        ("DMOVE", "MOVE 'XY' TO R(4:2). MOVE R(1:5) TO W. DISPLAY W '|'. MOVE 'Z' TO R(6:1). DISPLAY R '|'."),
        ("DNUMBER", "MOVE 7 TO G2. ADD G2 TO N. DISPLAY G N. IF R(1:1) = 'B' OR G2 = 7 DISPLAY 'YES' END-IF."),
        ("DWRITE", "MOVE 3 TO L. REWRITE R. DISPLAY S. READ F. DISPLAY S L R."),
        ("DINIT", "INITIALIZE G. DISPLAY G '|'."),
        // Characters truncated on the right are not used (pp. 403, 405 of the Language Reference of 6.4).
        ("DSHORT", "MOVE R TO S G1. DISPLAY S '|' G1 '|'. MOVE G TO S. DISPLAY S '|'."),
        // ACCEPT forgets only the marks of its item (`cobaltite_ir::undefined::stored_into`). STRING,
        // UNSTRING and INSPECT check all they use, and a program with them carries no marks (p. 461
        // of the Language Reference of 6.4). No marks are carried into EXTERNAL or GLOBAL items.
        ("UACCEPT", "ACCEPT S FROM DATE. DISPLAY R(4:3) '|'."),
        ("UACCEPTW", "MOVE R TO W. ACCEPT S FROM DATE. DISPLAY W '|'."),
        ("USTRING", "STRING 'x' DELIMITED BY SIZE INTO W. MOVE G TO W. DISPLAY W '|'."),
        ("DACCEPT", "ACCEPT R FROM DATE. IF R(6:1) = SPACE DISPLAY 'S' ELSE DISPLAY 'OK' END-IF."),
        ("USTRINGW", "MOVE R TO W. DISPLAY 'NO'. STRING 'X' DELIMITED BY SIZE INTO W. DISPLAY W."),
        ("USTRINGR", "STRING R DELIMITED BY SIZE INTO W. DISPLAY 'NO'."),
        ("USTRINGI", "STRING 'X' DELIMITED BY SIZE INTO R. DISPLAY 'NO'."),
        ("UUNSTRING", "UNSTRING R INTO S W. DISPLAY 'NO'."),
        ("UTALLY", "INSPECT R TALLYING N FOR ALL 'A'. DISPLAY 'NO'."),
        ("UREPLACE", "MOVE R TO W. DISPLAY 'NO'. INSPECT W REPLACING ALL 'A' BY 'B'. DISPLAY W."),
        ("UGLOBAL", "MOVE R TO GL. DISPLAY 'NO'."),
        ("UEXTERNAL", "MOVE R TO EX. DISPLAY 'NO'."),
        ("DSTRING", "MOVE 'ABCDEF' TO R. STRING 'XY' DELIMITED BY SIZE INTO R. DISPLAY R '|'."),
        // The part of R is not there, and UNSTRING has no piece for it.
        ("DPLACE", "MOVE 'ABCDEF' TO R. MOVE 0 TO N. MOVE 'XY' TO S. UNSTRING S DELIMITED BY ',' INTO W R(N:1). DISPLAY W '|' R '|'."),
        ("DINSPECT", "MOVE 'ABCDEF' TO R. INSPECT R REPLACING ALL 'A' BY 'B'. DISPLAY R '|'."),
    ];
    let mut groups: Vec<Vec<String>> = all.iter().map(|(name, procedure)| vec![program(name, procedure)]).collect();
    // WRITE FROM to the record of a file with records of one length ("FROM phrase", p. 473 of the Language
    // Reference of 6.4): the record gets the marks, and all of it is written.
    let to_other = |name: &str, procedure: &str, external: &str| {
        let write = "OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. CLOSE F. OPEN INPUT F. READ F. MOVE R TO W.";
        with_files(
            name,
            &format!("SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S.\nSELECT O ASSIGN TO '@/{name}.out' FILE STATUS S."),
            &format!("FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nFD O{external}.\n01 OREC PIC X(6)."),
            "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).",
            &format!("{write} OPEN OUTPUT O.\n{procedure}\nCLOSE O. CLOSE F. DISPLAY 'END'."),
        )
    };
    let other = [
        ("UWFROM", "WRITE OREC FROM W. DISPLAY 'NO'.", ""),
        ("DWFROM", "MOVE 'XYZ' TO W(4:3). WRITE OREC FROM W. DISPLAY S. WRITE OREC FROM W(1:3). DISPLAY S.", ""),
        // Not into an EXTERNAL record, which other programs use: there WRITE FROM uses the sending item.
        ("UWEXT", "WRITE OREC FROM W(1:3). DISPLAY S. WRITE OREC FROM W. DISPLAY 'NO'.", " IS EXTERNAL"),
    ];
    groups.extend(other.iter().map(|(name, procedure, external)| vec![to_other(name, procedure, external)]));
    // What SET takes from a pointer (p. 443) and from the name after ENTRY (p. 445).
    let of_set = |name: &str, procedure: &str| {
        let write = "OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. CLOSE F. OPEN INPUT F. READ F.";
        with_files(
            name,
            &format!("SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S."),
            "FD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.\n01 R PIC X(8).\n01 G.\n 05 G1 PIC X(4).\n 05 FP POINTER.\n01 H.\n 05 H1 PIC X(4).\n 05 FN PIC X(4).",
            "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 P POINTER.\n01 PP PROCEDURE-POINTER.",
            &format!("{write}\n{procedure}\nCLOSE F. DISPLAY 'END'."),
        )
    };
    let sets = [
        ("USETIN", "SET P TO FP. DISPLAY 'NO'."),
        ("USETENTR", "SET PP TO ENTRY FN. DISPLAY 'NO'."),
        ("DSETIN", "SET FP TO ADDRESS OF W. SET P TO FP. IF P = ADDRESS OF W DISPLAY 'YES' END-IF."),
        ("DSETALL", "ALLOCATE 4 CHARACTERS RETURNING FP. SET P TO FP. IF P NOT = NULL DISPLAY 'YES' END-IF."),
        ("USETKEEP", "SET P TO ADDRESS OF W. DISPLAY 'YES'. DISPLAY R."),
    ];
    groups.extend(sets.iter().map(|(name, procedure)| vec![of_set(name, procedure)]));
    check_groups("undefined rest of area", &groups, &[]);
    // A subprogram does not carry marks into its LINKAGE items: the MOVE is the error.
    let main = main_program("ULMAIN", "01 W PIC X(6).", "CALL 'ULSUB' USING W. DISPLAY W. STOP RUN.");
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ULSUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
               SELECT F ASSIGN TO '@/ULSUB.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
               FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
               LINKAGE SECTION.\n01 K PIC X(6).\nPROCEDURE DIVISION USING K.\n\
               OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. CLOSE F. OPEN INPUT F. READ F.\n\
               MOVE R TO K. DISPLAY 'MOVED'. CLOSE F. GOBACK.\n";
    check_groups("undefined moved to linkage", &[vec![main, sub.to_string()]], &[]);
    // Nor into its own WORKING-STORAGE, kept until the next call, as a program which can go back:
    // the CALL in its caller forgets all marks.
    let main = main_program("UKMAIN", "", "CALL 'UKSUB'. CALL 'UKSUB'. STOP RUN.");
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. UKSUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
               SELECT F ASSIGN TO '@/UKSUB.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
               FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
               01 W PIC X(6).\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n\
               IF N = 0 MOVE 1 TO N\n\
               OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F OPEN INPUT F READ F\n\
               MOVE R TO W DISPLAY 'MOVED' CLOSE F ELSE DISPLAY W '|' END-IF. GOBACK.\n";
    check_groups("undefined kept between calls", &[vec![main, sub.to_string()]], &[]);
    // The same with the called program first, as `ksub.cbl kmain.cbl`: Java starts with KMAIN,
    // which nobody calls, and KSUB, which can go back to it, carries no marks either.
    let main = main_program("KMAIN", "", "CALL 'KSUB'. CALL 'KSUB'. STOP RUN.");
    let sub = sub.replace("UKSUB", "KSUB");
    let shown = check_group_started_by("undefined kept between calls, called first", &[sub, main], "Kmain", 1);
    assert!(shown.ends_with("FAILED") && !shown.contains('|'), "{shown:?}");
}

/// A CALL uses its arguments, BY REFERENCE and BY CONTENT ("CALL statement", pp. 320 and 321 of the
/// Language Reference of 6.4): passing bytes which READ left undefined is the error. After it only
/// the marks of the arguments are forgotten. RELEASE ... FROM is a MOVE and then the RELEASE
/// ("RELEASE statement", p. 430): the MOVE uses its sending item, and the marks stay after it.
#[test]
fn undefined_passed_and_released() {
    let main = |name: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
             01 W PIC X(3) VALUE 'XYZ'.\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. CLOSE F. OPEN INPUT F. READ F.\n{procedure}\nSTOP RUN.\n"
        )
    };
    let sub = |name: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 K PIC X(3).\nPROCEDURE DIVISION USING K.\nDISPLAY 'CALLED ' K. GOBACK.\n")
    };
    let calls = [
        ("UPASSR", "CALL 'UPASSRS' USING R. DISPLAY 'NO'."),
        ("UPASSC", "CALL 'UPASSCS' USING BY CONTENT R. DISPLAY 'NO'."),
        ("UPASSW", "CALL 'UPASSWS' USING W. DISPLAY W '|'. DISPLAY R(3:2)."),
        ("UPASSB", "CALL 'UPASSBS' USING BY CONTENT R(1:3). DISPLAY R(4:1)."),
    ];
    let groups: Vec<Vec<String>> = calls.iter().map(|(name, procedure)| vec![main(name, procedure), sub(&format!("{name}S"))]).collect();
    check_groups("undefined passed by call", &groups, &[]);
    // A part of the record whose length the parameter has goes on with `run` (p. 320: "the same number of character positions"). Java
    // does not ask yet how far the program called reaches: it uses the whole record, and stops at the CALL.
    let part = [main("UPASSP", "CALL 'UPASSPS' USING R(1:3). DISPLAY R(1:3) '|'. DISPLAY R."), sub("UPASSPS")];
    let shown = java_shown("undefined part passed by call", &[part.to_vec()], Dialect::default());
    let stops = cobaltite_ir::undefined::message("F", "F");
    assert!(!shown[0].contains("CALLED") && shown[0].contains(&stops), "{shown:?}");
    // STRING in a program called forgets only the marks of its own storage, not those of its caller.
    let callee = "IDENTIFICATION DIVISION.\nPROGRAM-ID. UKEPTS.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT G ASSIGN TO '@/UKEPTS.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                  FD G RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 GR PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n\
                  PROCEDURE DIVISION.\nSTRING 'X' DELIMITED BY SIZE INTO W. DISPLAY 'DONE'. GOBACK.\n";
    let caller = main("UKEPT", "CALL 'UKEPTS'. DISPLAY R(1:3) '|'. DISPLAY R.");
    check_groups("undefined kept by callee", &[vec![caller, callee.to_string()]], &[]);
    // Nor does a program called without such a file, also not at the end of the INPUT PROCEDURE of its SORT.
    let callee = "IDENTIFICATION DIVISION.\nPROGRAM-ID. UKSRTS.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT W ASSIGN TO 'w'.\n\
                  DATA DIVISION.\nFILE SECTION.\nSD W.\n01 SR.\n 05 SK PIC X(3).\nPROCEDURE DIVISION.\nM SECTION. M1.\n\
                  SORT W ASCENDING KEY SK INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. GOBACK.\n\
                  GIVE SECTION. G1. RELEASE SR FROM 'XYZ'.\nTAKE SECTION. T1. RETURN W AT END DISPLAY 'NONE' NOT AT END DISPLAY SR END-RETURN.\n";
    let caller = main("UKSRT", "CALL 'UKSRTS'. DISPLAY R(1:3) '|'. DISPLAY R.");
    check_groups("undefined kept by callee with SORT", &[vec![caller, callee.to_string()]], &[]);
    let sorted = |name: &str, release: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S.\nSELECT W ASSIGN TO 'w'.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nSD W.\n01 SR.\n 05 SK PIC X(3).\n 05 SREST PIC X(3).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\nPROCEDURE DIVISION.\nM SECTION. M1.\n\
             OPEN OUTPUT F. MOVE 'ABC' TO R. MOVE 3 TO L. WRITE R. CLOSE F.\n\
             SORT W ASCENDING KEY SK INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. STOP RUN.\n\
             GIVE SECTION. G1. OPEN INPUT F. READ F. {release} CLOSE F.\n\
             TAKE SECTION. T1. RETURN W AT END DISPLAY 'NONE' NOT AT END DISPLAY SR '|' END-RETURN.\n"
        )
    };
    let releases = [("URELR", "RELEASE SR FROM R."), ("DRELP", "RELEASE SR FROM R(1:3)."), ("URELD", "RELEASE SR FROM R(1:3). DISPLAY R.")];
    let groups: Vec<Vec<String>> = releases.iter().map(|(name, release)| vec![sorted(name, release)]).collect();
    check_groups("undefined released", &groups, &[]);
}

/// The rest of the record area after a shorter record is undefined ("READ statement notes" in the
/// Language Reference of 6.4) and followed only in the program's own record areas: a READ which
/// gives a shorter record of a parent's GLOBAL file in a contained program, or of an EXTERNAL file,
/// ends the run as `run` ends it (`ir::undefined::refused_short`); one as long as the area does not.
#[test]
fn undefined_global_and_external_reads() {
    let program = |name: &str, kind: &str, record: &str, read: &str, inner: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT {name}F ASSIGN TO '@/{name}.dat'.\nDATA DIVISION.\nFILE SECTION.\n\
             FD {name}F IS {kind} RECORD VARYING FROM 3 TO 6.\n01 R PIC X(6).\n01 R3 PIC X(3).\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT {name}F. MOVE 'ABCDEF' TO R. WRITE {record}. CLOSE {name}F. OPEN INPUT {name}F.\n{read}\nCLOSE {name}F. STOP RUN.\n{inner}END PROGRAM {name}.\n"
        )
    };
    let inner = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}I.\nPROCEDURE DIVISION.\nREAD {name}F. DISPLAY R '|'. GOBACK.\nEND PROGRAM {name}I.\n");
    let groups = vec![
        vec![program("UGLOBR", "GLOBAL", "R3", "CALL 'UGLOBRI'.", &inner("UGLOBR"))],
        vec![program("DGLOBR", "GLOBAL", "R", "CALL 'DGLOBRI'.", &inner("DGLOBR"))],
        vec![program("UEXTR", "EXTERNAL", "R3", "READ UEXTRF. DISPLAY R '|'.", "")],
        vec![program("DEXTR", "EXTERNAL", "R", "READ DEXTRF. DISPLAY R '|'.", "")],
    ];
    check_groups("undefined global and external reads", &groups, &[]);
}

/// A run in which a program takes the address of a LINKAGE item ("ADDRESS OF", p. 19 of the Language
/// Reference of 6.4) and a CALL passes an item of a record which READ can leave shorter ("READ
/// statement notes") BY REFERENCE is refused, as `run` refuses it (`ir::undefined::refused_calls`).
#[test]
fn addresses_kept_of_passed_records_are_refused() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. UADDR.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                SELECT F ASSIGN TO '@/UADDR.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
                PROCEDURE DIVISION.\nCALL 'UADDRS' USING R. STOP RUN.\n";
    let sub = subprogram("UADDRS", "01 P USAGE POINTER.", "01 K PIC X(3).", "K", "SET P TO ADDRESS OF K. GOBACK.");
    let errors = translated_together(&[main.to_string(), sub], Dialect::Ibm).map(|_| ()).unwrap_err();
    let expected = "not supported in Java: R is passed BY REFERENCE, and a program of the run takes the address of a LINKAGE item";
    assert!(errors.iter().any(|e| e.starts_with(expected)), "{errors:?}");
}

/// An index item given to another program, as IC106A and IC207A do: its bytes go there.
#[test]
fn passed_indexes() {
    let table = "01 T VALUE 'ABCDEFGHIJ'.\n 05 E PIC X OCCURS 10 INDEXED BY IN1.";
    let main = main_program(
        "IDXMAIN",
        &format!("77 IDN1 USAGE IS INDEX.\n{table}"),
        "SET IN1 TO 6. SET IDN1 TO IN1. CALL 'IDXSUB' USING IDN1 T. SET IN1 TO IDN1. DISPLAY E(IN1). STOP RUN.",
    );
    let sub = subprogram("IDXSUB", "", &format!("77 X USAGE IS INDEX.\n{}", table.replace("VALUE 'ABCDEFGHIJ'", "").replace("IN1", "IN2")), "X T",
        "SET IN2 TO X. DISPLAY E(IN2). SET IN2 UP BY 2. SET X TO IN2. GOBACK.");
    for (i, dialect) in [Dialect::Ibm, Dialect::GnuCobol].into_iter().enumerate() {
        check_groups_by(&format!("passed-indexes-{i}"), &[vec![main.clone(), sub.clone()]], &[], dialect);
    }
}

/// IBM: the environment variable of a file has PATH or DSN (pp. 143-145 of SC27-8713-03): a path opens the
/// file there, a data set and options which are not valid give 98.
#[test]
fn variables_which_allocate_files_of_ibm() {
    let folder = std::env::temp_dir().join(format!("cobaltite-java-{}-allocation", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("q1").display().to_string().replace('\\', "/");
    let absolute = if path.starts_with('/') { path } else { format!("/{path}") };
    std::env::set_var("JALLOCQ1", format!("PATH({absolute})"));
    std::env::set_var("JALLOCQ2", "DSN(A.B.C),SHR");
    std::env::set_var("JALLOCV1", format!("PATH({absolute})"));
    let select = "SELECT Q1 ASSIGN TO JALLOCQ1 STATUS S.\nSELECT Q2 ASSIGN TO JALLOCQ2 STATUS S.\n\
                  SELECT V1 ASSIGN TO JALLOCV1 ORGANIZATION INDEXED RECORD KEY VK STATUS S.";
    let files = "FD Q1.\n01 R1 PIC X(3).\nFD Q2.\n01 R2 PIC X(3).\nFD V1.\n01 VR.\n 02 VK PIC X(3).";
    let procedure = "OPEN OUTPUT Q1 DISPLAY S WRITE R1 FROM 'abc' CLOSE Q1 OPEN INPUT Q1 READ Q1 DISPLAY S R1 CLOSE Q1\n\
                     OPEN INPUT Q2 DISPLAY S OPEN OUTPUT V1 DISPLAY S STOP RUN.";
    let program = with_files("ALLOCJ", select, files, "01 S PIC XX.", procedure);
    check_groups_by("allocation-ibm", &[vec![program]], &[], Dialect::Ibm);
    let _ = std::fs::remove_dir_all(&folder);
}

/// [MF] A unit test routine (GUID-D6AC86CD) outside a test suite which `cobaltite test --java` runs:
/// the pages tell only what it does in a test case which the runner calls, as in the interpreter.
#[test]
fn unit_test_routines_outside_a_test_suite() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    CALL \"MFU_ASSERT_FAIL_Z\" USING BY REFERENCE z\"X\"\n    STOP RUN.\n".to_string();
    let errors = translated_together(&[source], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let expected = "not supported in Java: CALL \"MFU_ASSERT_FAIL_Z\" outside `cobaltite test`, as the pages tell only what it does in a test case which the Micro Focus Unit Testing Framework runs (GUID-D6AC86CD)";
    assert!(errors.iter().any(|e| e == expected), "{errors:?}");
}

/// What the program does in the interpreter with the description of the input `toml`, read from `path`: what it
/// displays, and the message if it fails, or the refusal of the description.
fn interpreted_with_description(source: &str, dialect: Dialect, toml: &str, path: &std::path::Path) -> (String, Option<String>) {
    use cobaltite_interp::description::Description;
    use cobaltite_interp::{run_in, Described, Failure, World};
    let folder = path.parent().unwrap();
    let description = match Description::parse(toml, &path.display().to_string(), folder) {
        Ok(d) => d,
        Err(e) => return (String::new(), Some(e.to_string())),
    };
    let models = common::models_together(&[source.to_string()], dialect).unwrap();
    let lowered = models.iter().map(|m| {
        cobaltite_ir::lower(m, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()))
    });
    let programs = cobaltite_ir::join(lowered.collect());
    let mut described = Described::new(description);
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

/// T0479: with a description of the input a program in Java finds its files as `cobaltite run` and compiled programs
/// do (docs/using/input/README.md, the keys `files` and `other-files`): `files` places a file by the name to which it
/// is assigned, from the folder of the description, in that case or in other ASCII case; without `other-files` a
/// file which it does not place ends the run when it is opened ("opening a file which is not in it is an error"),
/// after what the program did before; with `other-files = "environment"` such a file is found by its name, as
/// without a description. What is wrong in `files` is refused before the program starts. The same programs run in
/// the interpreter and in Java, started with the description in COBALTITE_INPUT, display the same and end alike.
#[test]
fn files_which_the_description_places_docs_using_input() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("described-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("data")).unwrap();
    // Records of 5 bytes, as ORGANIZATION SEQUENTIAL has them: line sequential files of Micro Focus need the platform.
    std::fs::write(folder.join("data").join("cust.dat"), "ONE  TWO  ").unwrap();
    let select = "SELECT F ASSIGN TO 'custin' ORGANIZATION SEQUENTIAL.\n\
                  SELECT G ASSIGN TO 'absentg.txt' ORGANIZATION SEQUENTIAL FILE STATUS S.";
    let files = "FD F.\n01 R PIC X(5).\nFD G.\n01 Q PIC X(5).";
    let procedure = "OPEN INPUT F READ F DISPLAY R CLOSE F DISPLAY 'BEFORE' OPEN INPUT G DISPLAY S DISPLAY 'AFTER' STOP RUN.";
    let program = with_files("DESCF", select, files, "01 S PIC XX.", procedure);
    let not_placed = |name: &str| format!("the description of the input does not tell where the file {name} is");
    let placed = "[files]\nCUSTIN = \"data/cust.dat\"\n";
    // The description, the dialect, what is displayed, and the message of the refusal.
    let cases: [(&str, &str, Dialect, &str, Option<String>); 7] = [
        ("space-in-literal", placed, Dialect::MicroFocus, "ONE  \nBEFORE\n", Some(not_placed("absentg.txt"))),
        ("placed", "[files]\nCUSTIN = \"data/cust.dat\"\n\"absentg.txt\" = \"data/absent.txt\"\n", Dialect::MicroFocus, "ONE  \nBEFORE\n35\nAFTER\n", None),
        ("placed-default", "[files]\ncustin = \"data/cust.dat\"\n\"absentg.txt\" = \"data/absent.txt\"\n", Dialect::default(), "ONE  \nBEFORE\n35\nAFTER\n", None),
        ("not-placed", placed, Dialect::MicroFocus, "ONE  \nBEFORE\n", Some(not_placed("absentg.txt"))),
        ("other-files", "other-files = \"environment\"\n[files]\nCUSTIN = \"data/cust.dat\"\n", Dialect::MicroFocus, "ONE  \nBEFORE\n35\nAFTER\n", None),
        ("no-files", "", Dialect::MicroFocus, "", Some(not_placed("custin"))),
        ("not-a-text", "[files]\nCUSTIN = 5\n", Dialect::MicroFocus, "", Some("files.CUSTIN must be a text".into())),
    ];
    for (i, (what, toml, dialect, out, refused)) in cases.into_iter().enumerate() {
        let path = folder.join(format!("{what}.toml"));
        let toml = format!("format = 1\n{toml}");
        std::fs::write(&path, &toml).unwrap();
        // Spaces at the end of the literal are not in the name (design/files.md), so the description places it, and the message has none.
        let program = if what == "space-in-literal" { program.replace("'custin'", "'custin '").replace("'absentg.txt'", "'absentg.txt '") } else { program.clone() };
        let (ours, failure) = interpreted_with_description(&program, dialect, &toml, &path);
        assert_eq!(ours, out, "{what}: the interpreter, which ends with {failure:?}");
        assert_eq!(failure.is_some(), refused.is_some(), "{what}: the interpreter ends with {failure:?}");
        if let (Some(failure), Some(refused)) = (&failure, &refused) {
            assert!(failure.contains(refused.as_str()), "{what}: the interpreter ends with {failure}");
        }
        let group = vec![vec![program.clone()]];
        let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown(&format!("described-files-{i}"), &group, dialect)).remove(0);
        match &failure {
            None => assert_eq!(shown, out, "{what}: Java"),
            // The same message as the interpreter's, after what it displayed.
            Some(failure) => assert!(shown.starts_with(&format!("{out}FAILED")) && shown.contains(failure.as_str()), "{what}: Java shows {shown}"),
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// T0479: the refusal of a file which the description does not place also where the message of a failed operation
/// names the file (`located` of cobaltite run, `place` in Java): a READ of such a file which was never opened ends
/// with the refusal, not with the status 47. A file which the description places is the file of its path, also where
/// its name is a device of Micro Focus without the description (":CO", HRRTRHRTCF1S): it is written, not shown. The
/// same programs run in the interpreter and in Java, with the description in COBALTITE_INPUT (docs/using/input/README.md).
#[test]
fn placed_devices_and_unplaced_failures_docs_using_input() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("described-failures-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("data")).unwrap();
    let ran = |what: &str, program: &str, dialect: Dialect, toml: &str| {
        let path = folder.join(format!("{what}.toml"));
        let toml = format!("format = 1\n{toml}");
        std::fs::write(&path, &toml).unwrap();
        let ours = interpreted_with_description(program, dialect, &toml, &path);
        let group = vec![vec![program.to_string()]];
        let theirs = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown(&format!("described-{what}"), &group, dialect)).remove(0);
        (ours, theirs)
    };
    // A READ of a file which was never opened, without FILE STATUS.
    let select = "SELECT F ASSIGN TO 'custin' ORGANIZATION SEQUENTIAL.\nSELECT G ASSIGN TO 'absentg.txt' ORGANIZATION SEQUENTIAL.";
    let files = "FD F.\n01 R PIC X(5).\nFD G.\n01 Q PIC X(5).";
    let program = with_files("DESCR", select, files, "", "DISPLAY 'BEFORE' READ G DISPLAY 'AFTER' STOP RUN.");
    let expected = "the description of the input does not tell where the file absentg.txt is";
    let ((out, failure), shown) = ran("unopened", &program, Dialect::default(), "[files]\ncustin = \"data/cust.dat\"\n");
    assert_eq!(out, "BEFORE\n", "the interpreter, which ends with {failure:?}");
    assert!(failure.as_deref().is_some_and(|f| f.contains(expected)), "the interpreter ends with {failure:?}");
    assert!(shown.starts_with("BEFORE\nFAILED") && shown.contains(expected), "Java shows {shown}");
    // A device of Micro Focus which the description places.
    let program = with_files("DESCD", "SELECT H ASSIGN TO ':CO' ORGANIZATION SEQUENTIAL.", "FD H.\n01 HR PIC X(5).", "", "OPEN OUTPUT H WRITE HR FROM 'abc' CLOSE H DISPLAY 'DONE' STOP RUN.");
    let written = folder.join("data").join("co.dat");
    let path = folder.join("device.toml");
    let toml = "format = 1\n[files]\n\":CO\" = \"data/co.dat\"\n";
    std::fs::write(&path, toml).unwrap();
    let (out, failure) = interpreted_with_description(&program, Dialect::MicroFocus, toml, &path);
    assert_eq!((out.as_str(), failure.as_deref()), ("DONE\n", None), "the interpreter");
    assert_eq!(std::fs::read(&written).unwrap(), b"abc  ", "the interpreter");
    std::fs::remove_file(&written).unwrap();
    let group = vec![vec![program]];
    let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown("described-device", &group, Dialect::MicroFocus)).remove(0);
    assert_eq!(shown, "DONE\n", "Java");
    assert_eq!(std::fs::read(&written).unwrap(), b"abc  ", "Java");
    let _ = std::fs::remove_dir_all(&folder);
}

/// T0461: main reads the description of the input whenever one is given, also for a program without EXEC SQL,
/// parameters, files or STOP with a literal (docs/using/input/README.md). A CALL of a program which is not given
/// then ends the run, also with ON EXCEPTION, as the interpreter ends it when nothing in the description tells of the
/// program (`calls`), with a literal and with an item; a key which Java refuses (`calls`) is refused before anything
/// is executed. Without a description ON EXCEPTION is done, as before. The same programs run in the interpreter and
/// in Java, with the description in COBALTITE_INPUT.
#[test]
fn description_without_sql_files_or_stop_docs_using_input() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("described-plain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let literal = main_program("DESCL", "", "DISPLAY 'A'. CALL 'ABSENT' ON EXCEPTION DISPLAY 'NONE' END-CALL. DISPLAY 'Z'. STOP RUN.");
    let item = main_program("DESCI", "01 N PIC X(8) VALUE 'ABSENT'.", "DISPLAY 'A'. CALL N ON EXCEPTION DISPLAY 'NONE' END-CALL. DISPLAY 'Z'. STOP RUN.");
    let undescribed = "there is no program \"ABSENT\", and nothing about it in the description of the input";
    for (i, program) in [literal, item].iter().enumerate() {
        let group = vec![vec![program.clone()]];
        // Without a description.
        assert_eq!(common::java_shown(&format!("described-plain-none-{i}"), &group, Dialect::MicroFocus).remove(0), "A\nNONE\nZ\n");
        // With one which tells nothing of the program.
        let path = folder.join("empty.toml");
        let toml = "format = 1\nname = \"plain\"\n";
        std::fs::write(&path, toml).unwrap();
        let (out, failure) = interpreted_with_description(program, Dialect::MicroFocus, toml, &path);
        assert!(out == "A\n" && failure.as_deref().is_some_and(|f| f.contains(undescribed)), "the interpreter: {out:?} {failure:?}");
        let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown(&format!("described-plain-empty-{i}"), &group, Dialect::MicroFocus)).remove(0);
        assert!(shown.starts_with("A\nFAILED") && shown.contains(undescribed), "Java shows {shown}");
        // With one which tells of it, a key which Java refuses before the program starts.
        let path = folder.join("calls.toml");
        let toml = "format = 1\ncalls = [{ program = 'ABSENT', missing = true }]\n";
        std::fs::write(&path, toml).unwrap();
        let (out, failure) = interpreted_with_description(program, Dialect::MicroFocus, toml, &path);
        assert_eq!((out.as_str(), failure), ("A\nNONE\nZ\n", None), "the interpreter");
        let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown(&format!("described-plain-calls-{i}"), &group, Dialect::MicroFocus)).remove(0);
        assert!(shown.starts_with("FAILED") && shown.contains("calls is not taken by a program translated to Java"), "Java shows {shown}");
    }
    // The date and the time are the `now` of the description (`Time::now`, docs/using/input/README.md): stopped at a
    // moment they are that moment; without `now` a program which asks for them ends there. Wrong values are refused
    // before the program starts.
    let no_now = "the program needs the date or time, but there is no `now` in the description of the input";
    let asking = [
        "ACCEPT D FROM DATE",
        "ACCEPT D FROM DATE YYYYMMDD",
        "ACCEPT D FROM DAY",
        "ACCEPT D FROM TIME",
        "ACCEPT D FROM DAY-OF-WEEK",
        "MOVE FUNCTION CURRENT-DATE TO C",
        "MOVE FUNCTION WHEN-COMPILED TO C",
        "COMPUTE N = FUNCTION SECONDS-PAST-MIDNIGHT",
        "COMPUTE N = FUNCTION YEAR-TO-YYYY(24)",
    ];
    let cases = [
        ("no-now", "", None),
        ("stopped", "now = 2024-12-31T08:30:05.257+01:00\n", None),
        ("stopped-z", "now = 2026-01-02T23:59:60Z\n", None),
        ("local", "now = 2024-12-31T08:30:00\n", Some("now must have a date, a time, and the difference to Greenwich")),
        ("text", "now = \"later\"\n", Some("now must be a date and time, or \"computer\"")),
    ];
    for (what, now, refused) in cases {
        let path = folder.join(format!("{what}.toml"));
        let toml = format!("format = 1\n{now}");
        std::fs::write(&path, &toml).unwrap();
        for (i, asks) in asking.iter().enumerate() {
            let program = main_program("DESCT", "01 D PIC X(8).\n01 C PIC X(21).\n01 N PIC 9(5)V99.", &format!("DISPLAY 'A'. {asks}. DISPLAY D C N. STOP RUN."));
            let (out, failure) = interpreted_with_description(&program, Dialect::GnuCobol, &toml, &path);
            let group = vec![vec![program]];
            let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown(&format!("described-time-{what}-{i}"), &group, Dialect::GnuCobol)).remove(0);
            match (refused, &failure) {
                (Some(refused), _) => {
                    assert!(out.is_empty() && failure.as_deref().is_some_and(|f| f.contains(refused)), "{what} {asks}: the interpreter: {out:?} {failure:?}");
                    assert!(shown.starts_with("FAILED") && shown.contains(refused), "{what} {asks}: Java shows {shown}");
                }
                (None, Some(failure)) => {
                    assert!(out == "A\n" && failure.contains(no_now), "{what} {asks}: the interpreter: {out:?} {failure:?}");
                    assert!(shown.starts_with("A\nFAILED") && shown.contains(no_now), "{what} {asks}: Java shows {shown}");
                }
                (None, None) => assert_eq!(shown, out, "{what} {asks}: Java"),
            }
        }
    }
    // `now = "computer"`: the time of the computer, as without a description; `tick` is not taken yet.
    let program = main_program("DESCC", "01 D PIC 9(8).", "ACCEPT D FROM DATE YYYYMMDD. IF D > 20000101 DISPLAY 'LATER' END-IF. STOP RUN.");
    let group = vec![vec![program]];
    let path = folder.join("computer.toml");
    std::fs::write(&path, "format = 1\nnow = \"computer\"\n").unwrap();
    let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown("described-time-computer", &group, Dialect::GnuCobol)).remove(0);
    assert_eq!(shown, "LATER\n");
    let path = folder.join("tick.toml");
    std::fs::write(&path, "format = 1\nnow = 2024-12-31T08:30:00Z\ntick = 1\n").unwrap();
    let shown = common::with_env("COBALTITE_INPUT", path.clone().into_os_string(), || common::java_shown("described-time-tick", &group, Dialect::GnuCobol)).remove(0);
    assert!(shown.starts_with("FAILED") && shown.contains("tick is not taken by a program translated to Java"), "Java shows {shown}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// A parameter with OCCURS UNBOUNDED ends where its argument does, a shorter view of a longer EXTERNAL record (cobc 3.2 takes one):
/// STRING, which need not get to all its operands, does not read what is behind it either.
#[test]
fn unbounded_tables_end_with_the_view_of_an_external_record() {
    let main = main_program("UNBX", "01 X PIC X(12) EXTERNAL.", "MOVE '3ABCDEFGHIJK' TO X. CALL 'UNBY'. STOP RUN.");
    let view = main_program("UNBY", "01 X PIC X(6) EXTERNAL.", "CALL 'UNBZ' USING X. GOBACK.");
    let sub = subprogram("UNBZ", "01 W PIC X(4).", "01 L.\n 03 N PIC 9.\n 03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.", "L",
        "DISPLAY L. STRING E(9) DELIMITED BY SIZE INTO W. DISPLAY W. GOBACK.");
    let all = [main, view, sub];
    assert_eq!(common::interpreted_by(&all, Dialect::GnuCobol).lines().next(), Some("3ABC"));
    let interpreted = common::interpreted_failure(&all, Dialect::GnuCobol);
    assert!(interpreted.contains("E goes up to byte 10, but the program was called with something of 6 bytes"), "{interpreted}");
    let failures = java_failures("unbounded-external-view", &[all.to_vec()], Dialect::GnuCobol);
    assert!(failures.contains("a record is used up to byte 10 of its storage, which has only 6 bytes"), "{failures}");
}

/// Tables with a greatest number of occurrences, and other parameters whose address is used, end where they did: a parameter
/// is within its argument, also in a shorter view of an EXTERNAL record, in an occurrence of an EXTERNAL record with OCCURS
/// (HRLHLHPDF40F), and at an address which a program with a shorter view gave: the storage is that of the whole record.
#[test]
fn other_parameters_have_all_of_their_argument_in_external_records() {
    let main = main_program("ORDX", "01 X PIC X(12) EXTERNAL.", "MOVE 'ABCDEFGHIJKL' TO X. CALL 'ORDY'. DISPLAY X. STOP RUN.");
    let view = main_program("ORDY", "01 X PIC X(6) EXTERNAL.", "CALL 'ORDZ' USING X. GOBACK.");
    let sub = subprogram("ORDZ", "01 P POINTER.\n01 W PIC X(4).", "01 L.\n 03 E PIC X OCCURS 6.\n01 M PIC X(6).", "L",
        "SET P TO ADDRESS OF L. SET ADDRESS OF M TO P. STRING E(5) E(6) DELIMITED BY SIZE INTO W. DISPLAY W '/' M. MOVE 'z' TO E(6). GOBACK.");
    let shorter = [main, view, sub];
    assert_eq!(common::interpreted_by(&shorter, Dialect::GnuCobol), "EF  /ABCDEF\nABCDEzGHIJKL\n");
    let main = main_program("ADRX", "01 X PIC X(12) EXTERNAL.\n01 P POINTER.\n01 N PIC 99 VALUE 9.\nLINKAGE SECTION.\n01 L PIC X(12).\n01 U.\n 03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.",
        "MOVE 'ABCDEFGHIJKL' TO X. CALL 'ADRY' USING P. SET ADDRESS OF L TO P. SET ADDRESS OF U TO P. DISPLAY U. CALL 'ADRZ' USING L. DISPLAY X. STOP RUN.");
    let gives = subprogram("ADRY", "01 X PIC X(6) EXTERNAL.", "01 P POINTER.", "P", "SET P TO ADDRESS OF X. GOBACK.");
    let sub = subprogram("ADRZ", "01 Q POINTER.", "01 L PIC X(12).", "L", "SET Q TO ADDRESS OF L. DISPLAY L. MOVE 'z' TO L(12:1). GOBACK.");
    let address = [main, gives, sub];
    assert_eq!(common::interpreted_by(&address, Dialect::GnuCobol), "ABCDEFGHI\nABCDEFGHIJKL\nABCDEFGHIJKz\n");
    common::check_groups_by("external-views", &[shorter.to_vec(), address.to_vec()], &[], Dialect::GnuCobol);
    let main = main_program("OCCX", "01 X PIC X(4) OCCURS 3 EXTERNAL.", "MOVE 'ABCD' TO X(1). MOVE 'EFGH' TO X(2). MOVE 'IJKL' TO X(3). CALL 'OCCY' USING X(3). DISPLAY X(1) X(2) X(3). STOP RUN.");
    let sub = subprogram("OCCY", "01 P POINTER.", "01 L PIC X(4).\n01 M PIC X(4).", "L", "SET P TO ADDRESS OF L. SET ADDRESS OF M TO P. DISPLAY L M. MOVE 'zz' TO M. GOBACK.");
    // Without it each CALL unlinks the records which are no parameters (HRCDRHCDIR6S), which Java does not have.
    let occurs = [main, sub].map(|p| format!("$SET STICKY-LINKAGE\"2\"\n{p}"));
    assert_eq!(common::interpreted_by(&occurs, Dialect::MicroFocus), "IJKLIJKL\nABCDEFGHzz  \n");
    common::check_groups_by("external-occurrences", &[occurs.to_vec()], &[], Dialect::MicroFocus);
}

/// [MF] An EXTERNAL file which only one of two programs writes with ADVANCING. To a list device a WRITE without it is as AFTER ADVANCING
/// 1 LINE (HRLHLHPDFC0E). For a record sequential file of variable format no page tells it: UFI052, refused before the run, and written so
/// with `unguaranteed`. The programs and what they show are those of the compiled ones.
#[test]
fn external_file_with_one_advancing_program_ufi052_hrlhlhpdfc0e() {
    let read = |name: &str| std::fs::read_to_string(format!("{}/../../apps/cobaltite-cli/tests/compile/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap().replace("\r\n", "\n");
    let name = "external-advancing-printer-mf";
    let rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    let (shown, errors) = common::with_rules(rules, || common::java_ran(name, &[fixture(name)], Dialect::MicroFocus));
    let expected: String = read(&format!("{name}.shows")).lines().take_while(|l| *l != "END").map(|l| format!("{l}\n")).collect();
    assert!(shown.starts_with(&(expected + "END")), "{name}: {shown}\n{errors}");
    assert!(!errors.contains("UFI052"), "{name}: {errors}");
    // The program without the phrase of this one describes variable format: Java refuses before the run, at the default level and with UFI052
    // unguaranteed (HRLHLHPDFC0E). With fixed format there and variable format in the other, `unguaranteed` translates it: FILES-1237 and 1238.
    let errors = translated_together(&[fixture("external-advancing-level-mf")], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(!errors.is_empty() && errors.iter().all(|e| e.contains("whether it is written with ADVANCING is not the same in all programs (UFI052 ")), "{errors:?}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UFI052=unguaranteed").unwrap();
    let errors = common::with_rules(rules, || translated_together(&[fixture("external-advancing-level-mf")], Dialect::MicroFocus).map(|_| ()).unwrap_err());
    assert!(!errors.is_empty() && errors.iter().all(|e| e.contains("not supported in Java: the EXTERNAL file F, as whether it is written with ADVANCING is not the same in all programs")), "{errors:?}");
}

/// Numbers of EXTERNAL records, which cannot have a VALUE (HRLHLHPDF409; Enterprise COBOL 6.4 Programming Guide, p. 608): DISPLAY, INSPECT and
/// ACCEPT use their characters, as for other items without a value, and only what uses the number ends the run.
#[test]
fn external_numbers_without_a_value_hrlhlhpdf409() {
    for (name, dialect) in [("external-numbers-without-value-ibm", Dialect::Ibm), ("external-numbers-without-value-mf", Dialect::MicroFocus)] {
        check_groups_by(name, &[vec![fixture(name)]], &[], dialect);
        let failures = java_failures(name, &[vec![fixture(name)]], dialect);
        assert!(failures.contains("is not a number"), "{name}: {failures}");
    }
}

/// [MF] EXTERNAL records of the WORKING-STORAGE SECTION start with the byte of DEFAULTBYTE (HRCDRHCDIR2L), also with INIT-BY-TYPE
/// (GUID-FC6FFD2F), and keep what they have after CANCEL (HRLHLHCPRO01U961).
#[test]
fn external_records_start_with_defaultbyte_hrcdrhcdir2l() {
    for (name, number) in [("external-start-mf", "08224"), ("external-start-defaultbyte-mf", "00000"), ("external-start-by-type-mf", "08224")] {
        let group = [vec![fixture(name)]];
        check_groups_by(name, &group, &[], Dialect::MicroFocus);
        assert_eq!(common::java_shown(name, &group, Dialect::MicroFocus), [format!("FIRST\n{number}\nLATER\nBUSY\n")]);
    }
}

/// [MF] An object reference of an EXTERNAL record or of the record area of a file is null at first (HRLHLHPDF40R).
#[test]
fn object_references_of_external_and_file_records_are_null_hrlhlhpdf40r() {
    for (name, shown) in [
        ("external-object-reference-mf", "XO NULL\nO NULL\nSPACES\nP NOT NULL\nLATER\n"),
        ("file-record-object-reference-mf", "O NULL\nSPACES\nP NOT NULL\n"),
    ] {
        let group = [vec![fixture(name)]];
        check_groups_by(name, &group, &[], Dialect::MicroFocus);
        assert_eq!(common::java_shown(name, &group, Dialect::MicroFocus), [shown.to_string()]);
    }
}

/// [MF] DEFAULTBYTE is for a source file (HRCDRHCDIR2L): of two programs which set another one, that which runs first makes the EXTERNAL
/// record of both.
#[test]
fn external_record_of_two_programs_with_another_defaultbyte_hrcdrhcdir2l() {
    let source = |set: &str, name: &str, own: &str, last: &str| {
        format!(
            "{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 STATE EXTERNAL PIC X(4).\n       \
             01 {own} EXTERNAL PIC X(2).\n       PROCEDURE DIVISION.\n           IF STATE = SPACES DISPLAY \"{name} STATE\" END-IF.\n           \
             IF {own} = SPACES DISPLAY \"{name} SPACES\" END-IF.\n           IF {own} = LOW-VALUES DISPLAY \"{name} LOW\" END-IF.\n           {last}.\n       END PROGRAM {name}.\n"
        )
    };
    let group = vec![source("", "TWOFIRST", "ONE", "CALL \"TWOLATER\" STOP RUN"), source("$SET DEFAULTBYTE\"0\"\n", "TWOLATER", "TWO", "GOBACK")];
    let expected = "TWOFIRST STATE\nTWOFIRST SPACES\nTWOLATER STATE\nTWOLATER LOW\n";
    assert_eq!(common::interpreted_by(&group, Dialect::MicroFocus), expected);
    check_groups_by("two-defaultbytes", &[group], &[], Dialect::MicroFocus);
}

/// [MF] The record area of a file starts with the byte of DEFAULTBYTE, and has it again after CANCEL (HRLHLHCPRO01U052), also with
/// INIT-BY-TYPE, which is for the WORKING-STORAGE SECTION.
#[test]
fn file_records_start_with_defaultbyte_hrlhlhcpro01u052() {
    for (name, number) in [("file-record-start-mf", "08224"), ("file-record-start-defaultbyte-mf", "00000"), ("file-record-start-by-type-mf", "08224")] {
        let group = [vec![fixture(name)]];
        check_groups_by(name, &group, &[], Dialect::MicroFocus);
        assert_eq!(common::java_shown(name, &group, Dialect::MicroFocus), [format!("FIRST\n{number}\nNEW\nBUSY\nNEW\n")]);
    }
}

/// A program with DECLARATIVES which another one calls: nothing can extend its class, so that javac does not warn of "this" in the
/// field of the section (`-Xlint:all -Werror`). ours: how the Java is written.
#[test]
fn class_with_declaratives_is_final() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. DCLMAIN. PROCEDURE DIVISION. CALL 'DCLSUB' STOP RUN.
END PROGRAM DCLMAIN.
IDENTIFICATION DIVISION. PROGRAM-ID. DCLSUB. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO '@/none.dat' FILE STATUS ST.
DATA DIVISION. FILE SECTION. FD F. 01 R PIC X. WORKING-STORAGE SECTION. 01 ST PIC XX.
PROCEDURE DIVISION. DECLARATIVES. E SECTION. USE AFTER ERROR PROCEDURE ON F. E1. DISPLAY 'D ' ST. END DECLARATIVES.
M SECTION. M1. OPEN INPUT F GOBACK.
END PROGRAM DCLSUB.
".to_string();
    for (name, dialect) in [("dclfin-ibm", Dialect::Ibm), ("dclfin-mf", Dialect::MicroFocus)] {
        let classes = translated_together(&[source.clone()], dialect).unwrap();
        let header = |class: &str| classes.iter().find(|c| c.name.eq_ignore_ascii_case(class)).unwrap().source.lines().find(|l| l.starts_with("public ")).unwrap().to_string();
        assert!(header("DCLSUB").starts_with("public final class "), "{}", header("DCLSUB"));
        assert!(header("DCLMAIN").starts_with("public class "), "{}", header("DCLMAIN"));
        check_groups_by(name, &[vec![source.clone()]], &[], dialect);
    }
}

/// LINAGE-COUNTER of a GLOBAL file in a contained program (HRLHLHPDF40E, HRLHLHPDF40A), which writes to the file; where no other
/// statement there uses the file, Java says so.
#[test]
fn linage_counter_of_a_global_file_hrlhlhpdf40e_hrlhlhpdf40a() {
    let source = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"@/lin.dat\" ORGANIZATION SEQUENTIAL.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F GLOBAL LINAGE 20.\n01 R PIC X(6).\nPROCEDURE DIVISION.\nOPEN OUTPUT F WRITE R FROM 'a' CALL 'S' DISPLAY LINAGE-COUNTER CLOSE F STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n{statements} GOBACK.\nEND PROGRAM S.\nEND PROGRAM M.\n"
        )
    };
    let writes = [vec![source("WRITE R FROM 'b' DISPLAY LINAGE-COUNTER IF LINAGE-COUNTER = 3 DISPLAY 'three' END-IF")]];
    check_groups_by("linage-global", &writes, &[], Dialect::MicroFocus);
    assert!(common::java_shown("linage-global", &writes, Dialect::MicroFocus)[0].contains("three"));
    let errors = translated_together(&[source("DISPLAY LINAGE-COUNTER")], Dialect::MicroFocus).map(|_| ()).unwrap_err().join("\n");
    assert!(errors.contains("not supported in Java: LINAGE-COUNTER of a file of another program, which no other statement here uses"), "{errors}");
}

/// The examples and messages of docs/using/java-calls.md, which are the same in the three languages: the record of an EXTERNAL file
/// (HRLHLHPDF409), and an index-name as an argument of a contained program (HRLHLHPDF804) with its remedy.
/// They are for a RETURN-CODE of 4 bytes, as the guide says; without a platform and NOP64 its CALL is refused (HRCDRHCDIR5S).
#[test]
fn examples_of_the_guide_on_calls_in_java_hrlhlhpdf409_hrlhlhpdf804() {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Windows);
    common::with_rules(rules, examples_of_the_guide);
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL 'S' USING RETURN-CODE STOP RUN.\n";
    let errors = translated_together(&[program.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err().join("\n");
    assert!(errors.contains("not supported: RETURN-CODE as an argument BY REFERENCE, as addresses and RETURN-CODE have 8 bytes with P64"), "{errors}");
}

fn examples_of_the_guide() {
    let blocks = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(str::to_string).collect() };
    let page = include_str!("../../../docs/using/java-calls.md");
    let messages = |page: &str| -> Vec<String> { page.split("| `not supported in Java: ").skip(1).map(|m| m.split('`').next().unwrap().to_string()).collect() };
    let (all, told) = (blocks(page), messages(page));
    for other in [include_str!("../../../docs/zh/using/java-calls.md"), include_str!("../../../docs/ja/using/java-calls.md")] {
        assert_eq!((&all, &told), (&blocks(other), &messages(other)));
    }
    let [_, record, shown, code, remedy, within, through] = &all[..] else { panic!("{} blocks", all.len()) };
    // The sources in fixed format, without the columns before the text.
    let text = |b: &str| b.lines().skip(1).map(|l| format!("{}\n", l.get(7..).unwrap_or_default())).collect::<String>();
    let record = [vec![text(record).replace("NEWS.DAT", "@/NEWS.DAT")]];
    check_groups_by("guide-java-calls", &record, &[], Dialect::MicroFocus);
    assert_eq!(common::java_shown("guide-java-calls", &record, Dialect::MicroFocus), [shown.trim_start().to_string()]);

    // A MOVE to an item which a pointer puts within the sender (HRCDRHCDIR8G): the message, and both remedies.
    let within = text(within);
    let stop = page.split("`not supported: ").nth(1).map(|m| format!("not supported: {}", m.split('`').next().unwrap())).unwrap();
    let (shown, failures) = common::java_ran("guide-java-calls-within", &[within.clone()], Dialect::MicroFocus);
    assert!(shown == "FAILED" && failures.contains(&stop), "{shown}{failures}");
    let moved = "    MOVE LINE-1 TO B\n";
    assert!(within.contains(moved));
    for (what, source, shown) in [("bytes", format!("$SET BYTE-MODE-MOVE\n{within}"), "abababab"), ("through", within.replace(moved, &text(through)), "ababcdef")] {
        for page in [page, include_str!("../../../docs/zh/using/java-calls.md"), include_str!("../../../docs/ja/using/java-calls.md")] {
            assert!(page.contains(&stop) && page.contains(&format!("`{shown}`")), "{what}");
        }
        let what = format!("guide-java-calls-within-{what}");
        check_groups_by(&what, &[vec![source.clone()]], &[], Dialect::MicroFocus);
        assert_eq!(common::java_shown(&what, &[vec![source]], Dialect::MicroFocus), [format!("{shown}\n")]);
    }

    let refused = |source: String| translated_together(&[source], Dialect::MicroFocus).map(|_| ()).unwrap_err().join("\n");
    let is_told = |errors: &str, message: &str| {
        let mut rest = errors;
        message.split('…').all(|part| rest.find(part).map(|at| rest = &rest[at + part.len()..]).is_some())
    };
    let [twice, invoked, contained, again, linage, address, passing, set, given] = &told[..] else { panic!("{told:?}") };
    let errors = refused(text(code));
    assert!(is_told(&errors, contained), "{errors}");
    let both = text(code).replace("USING PLACE", "USING PLACE PLACE").replace("USING N.", "USING N O.").replace("SET PLACE TO 3", "MOVE 3 TO O");
    let errors = refused(both.replace("01 N PIC S9(9) COMP-5.", "01 N PIC S9(9) COMP-5. 01 O PIC S9(9) COMP-5."));
    assert!(is_told(&errors, again), "{errors}");
    let call = "    CALL \"ADDONE\" USING PLACE\n";
    assert!(text(code).contains(call));
    check_groups_by("guide-java-calls-copy", &[vec![text(code).replace(call, &text(remedy))]], &[], Dialect::MicroFocus);
    // RETURN-CODE of a contained program is its own for Micro Focus (HRLHLHCLANU020), so that it can be the argument.
    let register = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE CALL 'S' USING RETURN-CODE DISPLAY RETURN-CODE STOP RUN.\n\
                    IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) COMP.\nPROCEDURE DIVISION USING A.\nADD 1 TO A MOVE 7 TO RETURN-CODE DISPLAY A GOBACK.\nEND PROGRAM S.\nEND PROGRAM MAIN.\n";
    check_groups_by("guide-java-calls-register", &[vec![register.to_string()]], &[], Dialect::MicroFocus);
    // An index-name is refused by the same message, and its copy made with SET.
    let index = |call: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 CODE-NOW PIC S9(9) COMP-5.\n01 T GLOBAL.\n05 E PIC X OCCURS 4 INDEXED BY IX.\nPROCEDURE DIVISION.\nSET IX TO 2 {call} STOP RUN.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) COMP-5.\nPROCEDURE DIVISION USING A.\nSET IX TO 3 DISPLAY A GOBACK.\nEND PROGRAM S.\nEND PROGRAM MAIN.\n")
    };
    let errors = refused(index("CALL 'S' USING IX"));
    assert!(is_told(&errors, contained) && errors.contains("S gets IX BY REFERENCE"), "{errors}");
    check_groups_by("guide-java-calls-index", &[vec![index("SET CODE-NOW TO IX CALL 'S' USING CODE-NOW")]], &[], Dialect::MicroFocus);
    let counter = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"lin.dat\" ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\n\
                   FD F LINAGE 20.\n01 R PIC X(6).\nPROCEDURE DIVISION.\nOPEN OUTPUT F CALL 'S' USING LINAGE-COUNTER CLOSE F STOP RUN.\nEND PROGRAM M.\n\
                   IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(2).\nPROCEDURE DIVISION USING A.\nMOVE X'0009' TO A GOBACK.\nEND PROGRAM S.\n";
    let errors = refused(counter.to_string());
    assert!(is_told(&errors, linage), "{errors}");
    // A GLOBAL record of LINKAGE in a contained program, and the remedy.
    let linkage = |outer: &str, inner: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(4) VALUE 'ABCD'.\n01 P USAGE POINTER GLOBAL.\nLINKAGE SECTION.\n01 L PIC X(4) GLOBAL.\n\
                 PROCEDURE DIVISION.\nSET ADDRESS OF L TO ADDRESS OF X {outer} CALL 'S' DISPLAY L STOP RUN.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n{inner} GOBACK.\nEND PROGRAM S.\nEND PROGRAM M.\n")
    };
    let passes_on = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(4).\nPROCEDURE DIVISION USING A.\nCALL 'U' USING A GOBACK.\nEND PROGRAM T.\n\
                     IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q USAGE POINTER.\nLINKAGE SECTION.\n01 B PIC X(4).\nPROCEDURE DIVISION USING B.\nSET Q TO ADDRESS OF B GOBACK.\nEND PROGRAM U.\n";
    for (inner, message) in [("SET P TO ADDRESS OF L", address), ("CALL 'T' USING L", passing), ("SET ADDRESS OF L TO P", set)] {
        let errors = refused(linkage("", inner) + if inner.starts_with("CALL") { passes_on } else { "" });
        assert!(is_told(&errors, message), "{errors}");
    }
    let remedied = linkage("SET P TO ADDRESS OF L", "IF P = NULL DISPLAY 'null' ELSE DISPLAY 'set' END-IF");
    check_groups_by("guide-java-calls-address", &[vec![remedied]], &[], Dialect::MicroFocus);
    let object = |main: &str, sub: &str| {
        format!("$SET OOCTRL(+P)\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X OBJECT REFERENCE.\n01 Y OBJECT REFERENCE.\nPROCEDURE DIVISION.\n{main} STOP RUN.\nEND PROGRAM M.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\n{sub} GOBACK.\nEND PROGRAM S.\n")
    };
    let two = "LINKAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\nPROCEDURE DIVISION USING A B.\nSET A TO NULL IF B = NULL DISPLAY 'null' END-IF";
    let errors = refused(object("CALL 'S' USING X X", two));
    assert!(is_told(&errors, twice), "{errors}");
    check_groups_by("guide-java-calls-object", &[vec![object("SET Y TO X CALL 'S' USING X Y", two)]], &[], Dialect::MicroFocus);
    // That of INVOKE has the same words; it is seen in `object_references_given_twice_are_refused_hrlhlhpdf804`.
    assert_eq!(invoked, &twice.replace("CALL", "INVOKE"));
    let errors = refused(object("CALL 'S'", "WORKING-STORAGE SECTION.\n01 T OBJECT REFERENCE.\nPROCEDURE DIVISION.\nGOBACK GIVING T."));
    assert!(is_told(&errors, given), "{errors}");
}

/// RETURNING of a CALL into an edited item: "the rules for the MOVE statement are used" (Enterprise COBOL for z/OS 6.5 Language Reference, CALL,
/// RETURNING phrase, p. 332), so its characters are edited once more (docs/using/calls.md). For Micro Focus both are the same storage (HRLHLHDPF602).
#[test]
fn edited_item_of_returning_hrlhlhdpf602() {
    for (name, dialect, shown) in [("POSE", Dialect::Ibm, "ab  |"), ("POSF", Dialect::MicroFocus, "ab c|")] {
        let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC XXBX.\nPROCEDURE DIVISION.\nCALL '{name}S' RETURNING R\nDISPLAY R '|'\nSTOP RUN.\nEND PROGRAM {name}.\n");
        let sub = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC XXBX.\nPROCEDURE DIVISION RETURNING L.\nMOVE 'abc' TO L\nGOBACK.\nEND PROGRAM {name}S.\n");
        let group = vec![main, sub];
        assert_eq!(interpreted_by(&group, dialect).trim_end(), shown, "{name}");
        check_groups_by(&format!("positions-edited-{name}"), &[group], &[], dialect);
    }
    // The remedy: both items without editing, and an edited one in the program called.
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. POSG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL 'POSGS' RETURNING R\nDISPLAY R '|'\nSTOP RUN.\nEND PROGRAM POSG.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. POSGS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC XXBX.\nLINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION RETURNING L.\nMOVE 'abc' TO E\nMOVE E TO L\nGOBACK.\nEND PROGRAM POSGS.\n";
    let group = vec![main.to_string(), sub.to_string()];
    assert_eq!(interpreted_by(&group, Dialect::Ibm).trim_end(), "ab c|");
    check_groups_by("positions-edited-remedy", &[group], &[], Dialect::Ibm);
}

/// The same rules for each kind of edited item, for IBM (Enterprise COBOL 6.5 Language Reference, p. 332): a subscript which the first
/// characters of the item are is evaluated once, before they come back. A numeric-edited item gets the number which it shows.
#[test]
fn edited_items_of_returning_for_ibm() {
    let main = |name: &str, data: &str, call: &str, shown: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nCALL '{name}S' RETURNING {call}\nDISPLAY {shown} '|'\nSTOP RUN.\nEND PROGRAM {name}.\n")
    };
    let sub = |name: &str, data: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}S.\nDATA DIVISION.\nLINKAGE SECTION.\n{data}\nPROCEDURE DIVISION RETURNING L.\n{statement}\nGOBACK.\nEND PROGRAM {name}S.\n")
    };
    let of_edited = "01 G VALUE '1   xy z'.\n   02 T PIC XXBX OCCURS 2.\n01 GX REDEFINES G.\n   02 I PIC 9.\n   02 FILLER PIC X(7).";
    let of_binary = "01 G VALUE X'00010007'.\n   02 T PIC S9(4) COMP OCCURS 2.\n01 GX REDEFINES G.\n   02 I PIC S9(4) COMP.\n   02 FILLER PIC XX.";
    let programs = [
        ("POSH", main("POSH", of_edited, "T(I)", "G"), sub("POSH", "01 L PIC XXBX.", "MOVE '2bc' TO L"), "2b  xy z|"),
        ("POSI", main("POSI", of_binary, "T(I)", "T(1) ' ' T(2)"), sub("POSI", "01 L PIC S9(4) COMP.\n01 LX REDEFINES L PIC XX.", "MOVE X'0002' TO LX"), "0002 0007|"),
        ("POSJ", main("POSJ", "01 R PIC ZZ9.", "R", "R"), sub("POSJ", "01 L PIC ZZ9.\n01 LX REDEFINES L PIC XXX.", "MOVE ' 42' TO LX"), " 42|"),
        ("POSK", main("POSK", "01 R PIC ZZ9.", "R", "R"), sub("POSK", "01 L PIC ZZ9.", "MOVE 5 TO L"), "  5|"),
    ];
    for (name, main, sub, shown) in programs {
        let group = vec![main, sub];
        assert_eq!(interpreted_by(&group, Dialect::Ibm).trim_end(), shown, "{name}");
        check_groups_by(&format!("positions-edited-{name}"), &[group], &[], Dialect::Ibm);
    }
    // Java does not edit national characters, so it does not translate what would edit them again.
    let main = main("POSN", "01 R PIC NNBN USAGE NATIONAL.", "R", "R");
    let sub = sub("POSN", "01 L PIC NNBN USAGE NATIONAL.\n01 LX REDEFINES L PIC N(4) USAGE NATIONAL.", "MOVE N'abcd' TO LX");
    let model = |s: &String| model_by(s, Dialect::Ibm);
    let models = [model(&main), model(&sub)];
    let failed = cobaltite_java::translate(&models.iter().collect::<Vec<_>>(), options()).expect_err("a refusal");
    let told: Vec<String> = failed.iter().map(|e| format!("{}:{}: {}", e.position.line, e.position.column, e.text)).collect();
    assert_eq!(told, ["7:1: not supported in Java: MOVE to the national-edited item R"]);
}

/// Characters which are no digits stay where a MOVE to the group puts them, also one in a program called, or in one which that calls: a MOVE to
/// a group is one of characters, and an argument BY REFERENCE is the same storage (Enterprise COBOL 6.4 Language Reference, pp. 320, 405).
#[test]
fn characters_which_are_no_digits_stay_in_a_group() {
    let data = "01 G.\n   05 N PIC 9(4) VALUE 0.\n   05 K PIC S9(5) COMP-3 VALUE 0.\n01 H.\n   05 T PIC S9(3) SIGN LEADING SEPARATE OCCURS 2 VALUE 0.";
    for (d, dialect) in [Dialect::GnuCobol, Dialect::Ibm, Dialect::MicroFocus].into_iter().enumerate() {
        let main = main_program(&format!("CHRM{d}"), data, &format!("MOVE ALL '1A' TO H\nDISPLAY H '|'\nCALL 'CHRB{d}' USING G H\nDISPLAY G '|' H '|'\nSTOP RUN."));
        let between = subprogram(&format!("CHRB{d}"), "", "01 P PIC X(7).\n01 Q PIC X(8).", "P Q", &format!("CALL 'CHRS{d}' USING Q P\nGOBACK."));
        let last = subprogram(&format!("CHRS{d}"), "", "01 Q PIC X(8).\n01 P PIC X(7).", "Q P", "MOVE 'x1y2z3+-' TO Q\nMOVE ALL '1A' TO P\nGOBACK.");
        let group = vec![main, between, last];
        assert_eq!(interpreted_by(&group, dialect).trim_end(), "1A1A1A1A|\n1A1A1A1|x1y2z3+-|", "{dialect:?}");
        check_groups_by(&format!("no-digits-group-{d}"), &[group], &[], dialect);
    }
}

/// A number with a sign is compared with characters, and moved to them, by its own characters without the sign, also if they are no digits
/// (Enterprise COBOL 6.4 Language Reference, pp. 276, 403).
#[test]
fn characters_of_signed_numbers_which_are_no_digits() {
    let data = "01 G.\n   05 S PIC S9(3) SIGN LEADING SEPARATE.\n   05 L PIC S9(3) SIGN LEADING.\n01 X PIC X(4).";
    let test = "MOVE 'A1B2C3D' TO G\nIF S = '1B2' DISPLAY 'separate' END-IF\nIF L = 'C3D' DISPLAY 'leading' END-IF\nMOVE S TO X\nDISPLAY X '|'\nMOVE L TO X\nDISPLAY X '|'\nDISPLAY G\nSTOP RUN.";
    for (d, dialect) in [Dialect::Ibm, Dialect::MicroFocus].into_iter().enumerate() {
        let group = vec![main_program(&format!("CHRN{d}"), data, test)];
        assert_eq!(interpreted_by(&group, dialect).trim_end(), "separate\nleading\n1B2 |\nC3D |\nA1B2C3D", "{dialect:?}");
        check_groups_by(&format!("no-digits-signed-{d}"), &[group], &[], dialect);
    }
}

/// POINTER of STRING and UNSTRING whose characters are no digits stays as it is where the statement does nothing (cobc 3.2).
#[test]
fn pointer_which_is_no_number_stays() {
    let data = "01 G.\n   05 T PIC S9(3) SIGN LEADING.\n01 X PIC X(4) VALUE 'wxyz'.";
    let test = "MOVE SPACES TO G\nUNSTRING 'ab' INTO X POINTER T ON OVERFLOW DISPLAY 'over' END-UNSTRING\nDISPLAY G '|' X\n\
                STRING 'ab' DELIMITED BY SIZE INTO X POINTER T ON OVERFLOW DISPLAY 'over' END-STRING\nDISPLAY G '|' X\nSTOP RUN.";
    let group = vec![main_program("CHRP", data, test)];
    assert_eq!(interpreted_by(&group, Dialect::GnuCobol).trim_end(), "over\n   |wxyz\nover\n   |wxyz");
    check_groups_by("no-digits-pointer", &[group], &[], Dialect::GnuCobol);
}

/// A program in another one writes a record of its GLOBAL file which OCCURS DEPENDING ON makes shorter: the file gets the whole record area, as
/// from the program with the file, whether the area has several records or this one alone (HRLHLHPDFC0E; Enterprise COBOL 6.4 Language
/// Reference, p. 187).
#[test]
fn a_short_record_of_the_program_around_gives_its_area_hrlhlhpdfc0e() {
    let program = |name: &str, records: &str| {
        let write = "MOVE 2 TO N. MOVE 'AA' TO R. WRITE R.";
        let outer = with_files(
            name,
            &format!("SELECT F ASSIGN TO '@/{name}.txt'."),
            &format!("FD F GLOBAL RECORD CONTAINS 8 CHARACTERS.\n{records}01 R.\n 05 C PIC X OCCURS 1 TO 8 DEPENDING ON N."),
            "01 N PIC 9 GLOBAL VALUE 8.",
            &format!("MOVE ALL 'x' TO R. OPEN OUTPUT F. CALL 'WITHIN'. {write} CLOSE F. STOP RUN."),
        );
        format!("{outer}IDENTIFICATION DIVISION.\nPROGRAM-ID. WITHIN.\nPROCEDURE DIVISION.\n{write} EXIT PROGRAM.\nEND PROGRAM WITHIN.\nEND PROGRAM {name}.\n")
    };
    let groups = [vec![program("ALONEREC", "")], vec![program("BESIDEREC", "01 R1 PIC X(4).\n")]];
    for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
        check_groups_by(&format!("short-record-around-{dialect:?}"), &groups, &[], dialect);
    }
}
