//! Programs in other ones, and parameters which are the same storage as
//! something else.

mod common;

use common::{check_groups, source, translated_together};

const LOG: &str = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '@/NAME.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.\n";

/// A program; `more` is what PROGRAM-ID has after the name, and `inside`
/// the programs in it.
fn program(name: &str, more: &str, data: &str, using: &str, procedure: &str, inside: &[String]) -> String {
    let using = if using.is_empty() { String::new() } else { format!(" USING {using}") };
    let data = if data.contains("SECTION.") { data.to_string() } else { format!("WORKING-STORAGE SECTION.\n{data}") };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}{more}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{using}.\n{procedure}\n{}END PROGRAM {name}.\n",
        inside.concat()
    )
}

fn inner(name: &str, data: &str, procedure: &str) -> String {
    program(name, "", data, "", procedure, &[])
}

/// With parameters.
fn with(name: &str, linkage: &str, using: &str, procedure: &str) -> String {
    program(name, "", &format!("LINKAGE SECTION.\n{linkage}"), using, procedure, &[])
}

fn with_log(program: String, file: &str) -> String {
    program.replacen("DATA DIVISION.", &format!("{}DATA DIVISION.", LOG.replace("NAME", file)), 1)
}

const GLOBALS: &str = "01 N PIC 9(3) GLOBAL VALUE 5.
01 G GLOBAL.
 05 G-NAME PIC X(5) VALUE 'ANN'.
  88 IS-ANN VALUE 'ANN'.
 05 G-T OCCURS 3 TIMES INDEXED BY IX.
  10 G-A PIC 99 VALUE 1.
  10 G-B PIC X(2) VALUE 'b'.
01 MODE-OF PIC X GLOBAL VALUE 'A'.
 88 IS-B VALUE 'B'.
01 OWN PIC X(3) VALUE 'own'.";

#[test]
fn nested() {
    let groups = vec![
        vec![program("N1", "", GLOBALS, "", "A. CALL 'N1A'. DISPLAY N G OWN. CALL 'N1A'. DISPLAY N G OWN. SET IX TO 2. CALL 'N1B'. SET IX UP BY 1. DISPLAY G-A(IX). IF IS-B DISPLAY 'B'. CALL 'N1B'. DISPLAY G.",
            &[
                inner("N1A", "01 OWN PIC 9(3) VALUE 0.", "A. ADD 1 TO OWN N. MOVE OWN TO G-A(2). DISPLAY 'IN ' OWN N. IF IS-ANN MOVE 'BOB' TO G-NAME ELSE SET IS-ANN TO TRUE. PERFORM B. B. DISPLAY 'B' G-NAME."),
                inner("N1B", "01 X PIC 9.", "IF IS-B INITIALIZE G ELSE SET IS-B TO TRUE. ADD 7 TO G-A(IX). SET IX TO 1. PERFORM VARYING X FROM 1 BY 1 UNTIL X > 3 DISPLAY G-T(X) END-PERFORM."),
            ])],
        // Programs which see others, or have the same name as others.
        vec![program("N2", "", "01 D PIC 99 GLOBAL VALUE 0.", "", "CALL 'N2A'. CALL 'N2C'. CALL 'N2X'. DISPLAY D.",
            &[
                program("N2A", "", "01 E PIC 99 GLOBAL VALUE 10.", "", "ADD 1 TO D E. CALL 'N2B'. CALL 'N2C'. CALL 'N2X'. DISPLAY 'A' D E.", &[
                    inner("N2B", "01 F PIC 9 VALUE 1.", "ADD 1 TO D E F. CALL 'N2C'. DISPLAY 'B' D E F."),
                    inner("N2X", "01 F PIC 9 VALUE 1.", "DISPLAY 'X IN A ' E."),
                ]),
                program("N2C", " COMMON", "01 E PIC 99 VALUE 50.", "", "ADD 1 TO D E. DISPLAY 'C' D E. CALL 'N2X'.", &[]),
            ]),
            program("N2X", "", "01 E PIC 99 VALUE 70.", "", "ADD 1 TO E. DISPLAY 'X ' E.", &[])],
        // RETURN-CODE is one for all of them.
        vec![program("N3", "", "01 E PIC 99.", "", "MOVE 3 TO RETURN-CODE. CALL 'N3A'. DISPLAY RETURN-CODE. CALL 'N3Y'. DISPLAY RETURN-CODE. CALL 'N3Z'. DISPLAY RETURN-CODE. MOVE 0 TO RETURN-CODE.",
            &[inner("N3A", "01 E PIC 99.", "DISPLAY RETURN-CODE. ADD 2 TO RETURN-CODE. CALL 'N3Y'. DISPLAY RETURN-CODE.")]),
            inner("N3Y", "01 E PIC 99.", "ADD 4 TO RETURN-CODE."), inner("N3Z", "01 E PIC 99.", "DISPLAY 'Z'.")],
        // Data which start anew.
        vec![program("N4", "", "01 T PIC 9 GLOBAL VALUE 0.", "", "PERFORM 2 TIMES CALL 'N4A' CALL 'N4B' CALL 'N4C' END-PERFORM. CANCEL 'N4C' 'NONE'. CALL 'N4C'. CALL 'N4Z'. CALL 'N4Z'. CANCEL 'N4Z'. CALL 'N4Z'.",
            &[
                program("N4A", " INITIAL", "01 E PIC 99 VALUE 1.", "", "ADD 1 TO E T. DISPLAY 'A' E T.", &[]),
                inner("N4B", "LOCAL-STORAGE SECTION.\n01 E PIC 99 VALUE 1.", "ADD 1 TO E. DISPLAY 'B' E."),
                inner("N4C", "01 E PIC 99 VALUE 1.", "ADD 1 TO E. DISPLAY 'C' E."),
            ]),
            program("N4Z", "", "01 E PIC 99 GLOBAL VALUE 1.", "", "ADD 1 TO E. CALL 'N4Y'.", &[inner("N4Y", "01 H PIC 99 VALUE 1.", "ADD 1 TO H. DISPLAY 'Z' E H.")])],
        // A loop whose variable the program in it changes.
        vec![program("N5", "", "01 I PIC 99 GLOBAL.\n01 S PIC 999 GLOBAL VALUE 0.\n01 J PIC 99.", "",
            "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5 CALL 'N5A' DISPLAY I END-PERFORM. PERFORM VARYING J FROM 1 BY 1 UNTIL J > 2 CALL 'N5B' DISPLAY J END-PERFORM. DISPLAY S.",
            &[
                inner("N5A", "01 J PIC 9.", "IF I = 2 MOVE 4 TO I. PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3 ADD J TO S END-PERFORM."),
                inner("N5B", "01 J PIC 9.", "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD I TO S END-PERFORM."),
            ])],
        // Parameters which are GLOBAL, and paragraphs with the same names.
        vec![program("N6", "", "01 A PIC 9(3) VALUE 7.\n01 B PIC X(4) VALUE 'abcd'.", "", "CALL 'N6A' USING A B. DISPLAY A B.", &[
            program("N6A", "", "LINKAGE SECTION.\n01 X PIC 9(3) GLOBAL.\n01 Y GLOBAL.\n 05 Y1 PIC X.\n 05 Y2 PIC X(3).", "X Y", "P1. PERFORM P2. CALL 'N6B'. DISPLAY X Y. P2. DISPLAY 'P2'.", &[
                inner("N6B", "01 Q PIC 9.", "P1. ADD 1 TO X. MOVE 'Z' TO Y2. PERFORM P2. P2. DISPLAY 'INNER P2' Y1."),
            ])])],
        // Views on data of the program around it.
        vec![program("N7", "", "01 A PIC 9(4) GLOBAL VALUE 1234.\n01 R REDEFINES A GLOBAL.\n 05 R1 PIC 99.\n 05 R2 PIC 99.\n01 Z PIC 9(3) GLOBAL VALUE 12.\n01 O GLOBAL.\n 05 O1 PIC X(2) VALUE 'ab'.\n 05 O2 PIC 9(2) VALUE 5.", "",
            "CALL 'N7A'. DISPLAY A. IF Z NUMERIC DISPLAY 'NUMBER'.", &[inner("N7A", "01 T PIC X(4).", "ADD 1 TO R1. DISPLAY R2 A. MOVE 'x' TO T(1:1). MOVE SPACES TO O. DISPLAY O1 '|'. MOVE 9 TO O2. DISPLAY O2. IF Z NUMERIC ADD 1 TO Z.")])],
    ];
    check_groups("nested", &groups, &[]);
}

#[test]
fn files() {
    let file = "FILE SECTION.\nFD F GLOBAL.\n01 R.\n 05 R1 PIC X(3).\n 05 R2 PIC 9(3).\nWORKING-STORAGE SECTION.\n01 FS PIC XX GLOBAL.\n01 N PIC 9(3) GLOBAL VALUE 0.";
    let log = |name: &str, more: &str| {
        let data = "FILE SECTION.\nFD F.\n01 R PIC X(9).\nWORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 N PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 M PIC X(5).";
        with_log(program(name, more, data, "M", "IF N = 0 OPEN EXTEND F IF FS NOT = '00' DISPLAY FS OPEN OUTPUT F. ADD 1 TO N. WRITE R FROM M. DISPLAY N FS.", &[]), name)
    };
    let caller = |name: &str, procedure: &str| source(name, "01 A PIC X(5) VALUE 'one'.\n01 W PIC X(8).", procedure);
    let groups = vec![
        vec![with_log(program("F1", "", file, "", "OPEN OUTPUT F. CALL 'F1A'. MOVE 'abc' TO R1. MOVE 12 TO R2. WRITE R. CLOSE F. OPEN INPUT F. CALL 'F1B' 2 . DISPLAY N FS.", &[
            inner("F1A", "01 W PIC X(6) VALUE 'xyz007'.", "WRITE R FROM W. WRITE R FROM 'uvw008'."),
            inner("F1B", "01 W PIC X(6).", "PERFORM UNTIL FS NOT = '00' READ F AT END DISPLAY 'END' NOT AT END ADD R2 TO N DISPLAY R1 END-READ END-PERFORM. CLOSE F."),
        ]).replace(" 2 .", "."), "F1")],
        // What is left open is closed.
        vec![caller("F2", "CALL 'F2S' USING A. CALL 'F2S' USING A. CANCEL 'F2S'. CALL 'F2S' USING A. MOVE 'F2S' TO W. CANCEL W. CALL W USING A. MOVE 'F2Z' TO W. CANCEL W. MOVE 'F2' TO W. DISPLAY 'LAST'. CANCEL W. DISPLAY 'NO'."), log("F2S", "")],
        vec![caller("F3", "CALL 'F3S' USING A. CALL 'F3S' USING A."), log("F3S", " INITIAL")],
        // Of a program in it.
        vec![caller("F4", "CALL 'F4S' USING A. CALL 'F4S' USING A. CANCEL 'F4S'. CALL 'F4S' USING A."),
            program("F4S", "", "LINKAGE SECTION.\n01 X PIC X(5).", "X", "CALL 'F4T' USING X.", &[log("F4T", "")])],
    ];
    check_groups("nested-files", &groups, &[]);
}

#[test]
fn shared() {
    let data = "01 A PIC 9(3) VALUE 5.\n01 B PIC 9(3) VALUE 7.\n01 G.\n 05 G1 PIC X(3) VALUE 'abc'.\n 05 G2 PIC 9(3) VALUE 12.\n 05 G-T PIC 9(3) OCCURS 3 TIMES VALUE 1.\n01 I PIC 9 VALUE 2.\n01 R PIC X(6) VALUE '123456'.\n01 R-PARTS REDEFINES R.\n 05 RA PIC 9(3).\n 05 RB PIC 9(3).";
    let xy = "01 X PIC 9(3).\n01 Y PIC 9(3).";
    let groups = vec![
        // The same twice.
        vec![source("S1", data, "CALL 'S1A' USING A A. DISPLAY A. CALL 'S1A' USING A B. DISPLAY A B. CALL 'S1A' USING BY CONTENT A BY REFERENCE A. DISPLAY A. CALL 'S1A' USING G2 G2. DISPLAY G. CALL 'S1A' USING G-T(I) G-T(2). DISPLAY G. CALL 'S1A' USING G-T(1) G-T(3). DISPLAY G."),
            with("S1A", xy, "X Y", "ADD 1 TO X. DISPLAY X Y. ADD X TO Y. DISPLAY X Y. MOVE 2 TO X.")],
        // A group and an item in it.
        vec![source("S2", data, "CALL 'S2A' USING G G2. DISPLAY G. CALL 'S2A' USING G A. DISPLAY G A. CALL 'S2A' USING G G-T(I). DISPLAY G."),
            with("S2A", "01 X.\n 05 X1 PIC X(3).\n 05 X2 PIC 9(3).\n 05 XT PIC 9(3) OCCURS 3 TIMES.\n01 Y PIC 9(3).", "X Y", "ADD 1 TO Y. DISPLAY X2 XT(2). ADD 5 TO X2 XT(2). MOVE 'z' TO X1. DISPLAY Y. MOVE ZERO TO Y. DISPLAY X.")],
        // Pieces of other sizes, and several descriptions.
        vec![source("S3", data, "CALL 'S3A' USING R RB. DISPLAY R. CALL 'S3A' USING R(1:2) R(2:). DISPLAY R. CALL 'S3A' USING G1 R. DISPLAY G1 R."),
            with("S3A", "01 X PIC XX.\n01 Y PIC X(3).\n01 Z REDEFINES Y.\n 05 Z1 PIC X.\n 05 Z2 PIC XX.", "X Y", "MOVE '98' TO X. DISPLAY X Y. MOVE '7' TO Z1. DISPLAY X Y Z2. MOVE X TO Z2. DISPLAY X Y.")],
        // Through several programs.
        vec![source("S4", data, "CALL 'S4A' USING A A B. DISPLAY A B."),
            with("S4A", &format!("{xy}\n01 Z PIC 9(3)."), "X Y Z", "CALL 'S4B' USING Y X. DISPLAY X Y. CALL 'S4B' USING Z X. DISPLAY X Y Z."),
            with("S4B", xy, "X Y", "ADD 1 TO X. ADD X TO Y. DISPLAY X Y.")],
        // What the program, or one which it calls, also has as GLOBAL.
        vec![program("S5", "", "01 A PIC 9(3) GLOBAL VALUE 5.\n01 G GLOBAL.\n 05 G1 PIC X(3) VALUE 'abc'.\n 05 G2 PIC X(3) VALUE 'def'.\n01 N PIC 9(3) VALUE 1.", "",
            "CALL 'S5A' USING A. DISPLAY A. CALL 'S5A' USING N. DISPLAY A N. CALL 'S5B' USING G2. DISPLAY G. CALL 'S5C' USING A. DISPLAY A.", &[
                with("S5A", "01 X PIC 9(3).", "X", "ADD 1 TO X. DISPLAY X A. ADD 10 TO A. DISPLAY X A."),
                with("S5B", "01 X PIC X(3).", "X", "MOVE 'xyz' TO X. DISPLAY G. MOVE SPACES TO G. DISPLAY X '|'. MOVE 'q' TO G2(2:1). DISPLAY X '|'."),
                with("S5C", "01 X PIC 9(3).", "X", "CALL 'S5D'. DISPLAY X. MOVE 1 TO X. CALL 'S5D'. DISPLAY X."),
                program("S5D", " COMMON", "01 Z PIC 9.", "", "ADD 100 TO A. DISPLAY A.", &[]),
            ])],
        // In a loop, whose variable has another name.
        vec![source("S6", data, "CALL 'S6A' USING I I."),
            with("S6A", "01 X PIC 9.\n01 Y PIC 9.", "X Y", "PERFORM VARYING X FROM 1 BY 1 UNTIL X > 6 DISPLAY X Y ADD 1 TO Y END-PERFORM. DISPLAY Y.")],
        // Records of a file.
        vec![common::with_files("S7", "SELECT F ASSIGN TO '@/s7.txt' ORGANIZATION LINE SEQUENTIAL.", "FD F.\n01 Q.\n 05 Q1 PIC X(3).\n 05 Q2 PIC 9(3).", "01 E PIC X.",
            "OPEN OUTPUT F. MOVE 'abc' TO Q1. MOVE 1 TO Q2. CALL 'S7A' USING Q Q2. WRITE Q. CLOSE F. OPEN INPUT F. READ F. CALL 'S7A' USING Q Q2. DISPLAY Q."),
            with("S7A", "01 X PIC X(6).\n01 Y PIC 9(3).", "X Y", "ADD 1 TO Y. DISPLAY X. MOVE 'zzz050' TO X. ADD 1 TO Y.")],
    ];
    check_groups("shared", &groups, &[]);
}

#[test]
fn what_is_taken_only_once() {
    let several = |statement: &str| translated_together(&[source("M", "01 T PIC 9 OCCURS 3 TIMES VALUE 1.\n01 I PIC 9 VALUE 2.\n01 B PIC 9.", statement)], Default::default());
    // The subscript is that of before (p. 429 of the Language Reference of Enterprise COBOL 6.4), in a variable.
    let code = &several("MOVE T(I) TO I B.").unwrap()[0].source;
    assert!(code.contains("int sent = "), "{code}");
    // Nothing is taken before where no item changes it.
    let code = &several("MOVE T(1) TO T(2) T(3). MOVE I TO I B.").unwrap()[0].source;
    assert!(!code.contains(" sent = "), "{code}");
    let float = [source("M", "01 T COMP-2 OCCURS 3 TIMES.\n01 I PIC 9 VALUE 2.\n01 B COMP-2.", "MOVE T(I) TO I B.")];
    let code = &translated_together(&float, Default::default()).unwrap()[0].source;
    assert!(code.contains("var sent = "), "{code}");
}

/// INITIALIZE with an item after BY, in a program inside, of a GLOBAL table of the program around it: each
/// occurrence gets it ("INITIALIZE statement", p. 352 of the Language Reference of Enterprise COBOL 6.4;
/// T0152). GnuCOBOL 3.2 (`cobc -std=ibm`) displays `wwww|`.
#[test]
fn initialize_global_table_by_item() {
    let group = vec![program("NIG", "", "01 GT GLOBAL.\n 05 GE PIC XX OCCURS 2.\n01 W PIC XX GLOBAL VALUE 'ww'.", "", "MOVE ALL '*' TO GT. CALL 'NIGA'. DISPLAY GT '|'. STOP RUN.",
        &[inner("NIGA", "", "INITIALIZE GT REPLACING ALPHANUMERIC BY W. GOBACK.")])];
    assert_eq!(common::interpreted_by(&group, cobaltite_semantics::Dialect::Ibm).lines().collect::<Vec<_>>(), ["wwww|"]);
    check_groups("initialize global table", &[group], &[]);
}
