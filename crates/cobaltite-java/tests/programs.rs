//! Programs which have to do the same in Java as with the interpreter, what
//! the code looks like, and what is refused.

mod common;

use common::{check_all, source, translated};

const N: &str = "01 N PIC 9(3) VALUE 0.\n01 M PIC S9(3)V99 VALUE 0.\n01 I PIC 99 VALUE 0.\n01 J PIC 99 VALUE 0.\n\
                 01 B PIC S9(9) COMP VALUE 0.\n01 X PIC X(5) VALUE SPACES.";
const TABLE: &str = "01 T VALUE 'ABCDEF'.\n 05 R OCCURS 2 INDEXED BY K.\n  10 C PIC X OCCURS 3.\n01 I PIC 9 VALUE 2.\n01 N PIC 99 VALUE 0.";
const GROUP: &str = "01 G.\n 05 A PIC X(3) VALUE 'AB'.\n 05 FILLER PIC X VALUE '-'.\n 05 D PIC 9(2) VALUE 7.\n\
                     01 H.\n 05 H1 PIC X(2) VALUE 'XY'.\n 05 H2.\n  10 H3 PIC X(4) VALUE 'Z'.";

/// Data and statements.
const PROGRAMS: &[(&str, &str)] = &[
    // Arithmetic.
    (N, "COMPUTE N = 1500 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N."),
    (N, "COMPUTE N = 1500 DISPLAY N. SUBTRACT 7 FROM N GIVING N. DISPLAY N. SUBTRACT 900 FROM N. DISPLAY N."),
    (N, "COMPUTE M ROUNDED = 2 / 3 DISPLAY M. COMPUTE M ROUNDED = -2 / 3 DISPLAY M. COMPUTE M = -2 / 3 DISPLAY M."),
    (N, "COMPUTE M = - (2 + 1) * 2 ** 3 DISPLAY M. MOVE 5 TO N COMPUTE M = - (N - 7) * - N DISPLAY M."),
    (N, "DIVIDE -7 BY 2 GIVING M REMAINDER N DISPLAY M ' ' N. DIVIDE 17 BY 5 GIVING N REMAINDER I DISPLAY N I."),
    (N, "MOVE 123 TO N DIVIDE N BY 10 GIVING N REMAINDER I DISPLAY N I. DIVIDE N BY 0.7 GIVING M REMAINDER I DISPLAY M I."),
    (N, "MOVE 5 TO N MOVE 1 TO M ADD 1 N TO N M DISPLAY N M."),
    (N, "DIVIDE 1 BY I GIVING N ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-DIVIDE."),
    (N, "MOVE 3 TO I DIVIDE 10 BY I GIVING M ROUNDED ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' M END-DIVIDE."),
    (N, "MOVE 999 TO N ADD 1 TO N I ON SIZE ERROR DISPLAY 'SE' NOT SIZE ERROR DISPLAY 'OK' END-ADD DISPLAY N I."),
    (N, "MOVE 999 TO N ADD 2 TO N DISPLAY N. MULTIPLY 999 BY N DISPLAY N. MOVE -5 TO N DISPLAY N."),
    (N, "COMPUTE N = 10 / 4 * 4 DISPLAY N. COMPUTE N = 10 * 4 / 4 DISPLAY N. COMPUTE M = 10 / 4 + N DISPLAY M."),
    (N, "MOVE 999999999 TO B ADD 1 TO B DISPLAY B. MOVE 99999 TO B COMPUTE B = B * B DISPLAY B."),
    (N, "DIVIDE 1 BY N GIVING M. DISPLAY 'NO'."),
    ("01 A PIC S9(17)V9 COMP-3 VALUE -12345678901234567.8.\n01 C PIC S9(18) VALUE 0.\n01 D PIC S9(4) COMP-5 VALUE 0.",
     "COMPUTE C = A * 3 DISPLAY C. COMPUTE A ROUNDED = C / 7 DISPLAY A. ADD 32767 2 TO D IF D < 0 DISPLAY 'WRAPS'."),
    ("01 A PIC 9(2)V9(6) VALUE 0.\n01 C PIC V99 VALUE 0.\n01 D PIC 9(8) VALUE 16219491.",
     "MOVE D TO A DISPLAY A. COMPUTE A = D * 2 DISPLAY A. MOVE D TO C DISPLAY C."),
    // Conditions.
    (N, "MOVE 5 TO N MOVE 9 TO I IF N = 1 OR 5 DISPLAY 1. IF NOT (N > 1 AND < 5) DISPLAY 2.
         IF N NOT = 5 OR I = 9 AND M IS ZERO DISPLAY 3 ELSE DISPLAY 4. IF M + 1.5 > N / 4 DISPLAY 5. IF N IS NEGATIVE DISPLAY 6."),
    (N, "MOVE 'AB' TO X IF X = 'AB' DISPLAY 1. IF X = 'AB   ' DISPLAY 2. IF X < 'ABA' DISPLAY 3. IF SPACES < X DISPLAY 4.
         IF X = SPACES OR ALL 'A' DISPLAY 5. IF X > LOW-VALUES AND < HIGH-VALUES DISPLAY 6. MOVE 7 TO N IF N = '007' DISPLAY 7.
         IF X IS ALPHABETIC DISPLAY 8. IF X IS NUMERIC DISPLAY 9. MOVE '00012' TO X IF X IS NUMERIC DISPLAY 10."),
    ("01 T.\n 05 E PIC 9 OCCURS 3 VALUE 0.\n  88 OK VALUE 1 THRU 3 7.\n01 S PIC X(3) VALUE 'AB'.\n 88 NONE VALUE SPACES.\n 88 SOME VALUES 'A' THRU 'B' 'X'.",
     "IF SOME DISPLAY 1. SET OK(2) TO TRUE SET NONE TO TRUE MOVE 4 TO E(1) MOVE 7 TO E(3)
      IF OK(2) AND OK(3) AND NOT OK(1) AND NONE AND NOT SOME DISPLAY E(1) E(2) E(3) '|' S '|' END-IF."),
    (N, "PERFORM VARYING N FROM 0 BY 1 UNTIL N > 7 EVALUATE N ALSO TRUE WHEN ZERO ALSO ANY DISPLAY 'ZERO' WHEN 1 ALSO N > 5
         DISPLAY 'NEVER' WHEN 2 ALSO TRUE WHEN 3 THRU 4 ALSO N < 4 DISPLAY '2-3' WHEN NOT 5 ALSO NOT N = 6 DISPLAY 'NOT 5'
         WHEN OTHER DISPLAY 'OTHER' END-EVALUATE END-PERFORM."),
    (N, "PERFORM 4 TIMES ADD 1 TO I EVALUATE I WHEN 1 WHEN 2 DISPLAY 'A' WHEN 3 EXIT PERFORM WHEN OTHER DISPLAY 'B' END-EVALUATE END-PERFORM
         MOVE 'B' TO X EVALUATE X WHEN 'A' DISPLAY 'NO' WHEN 'B ' DISPLAY 'YES' END-EVALUATE."),
    (N, "IF N = 0 IF I = 1 DISPLAY 1 ELSE DISPLAY 2 ELSE DISPLAY 3. IF N = 1 NEXT SENTENCE ELSE IF I = 0 DISPLAY 4 IF J = 0 DISPLAY 5."),
    // PERFORM and jumps.
    (N, "PERFORM B VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 3. DISPLAY '|' I J. PERFORM C THRU D 2 TIMES.
         DISPLAY '.'. STOP RUN. B. DISPLAY I J ' ' NO ADVANCING. C. DISPLAY 'C' NO ADVANCING. D. DISPLAY 'D' NO ADVANCING."),
    (N, "MOVE 1 TO I PERFORM WITH TEST AFTER UNTIL I > 1 DISPLAY I ADD 5 TO I END-PERFORM
         PERFORM UNTIL EXIT ADD 1 TO I IF I = 8 EXIT PERFORM CYCLE END-IF DISPLAY I IF I > 8 EXIT PERFORM END-IF END-PERFORM."),
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 AFTER J FROM 1 BY 1 UNTIL J > 3 IF J = 2 EXIT PERFORM CYCLE END-IF
         IF I = 3 EXIT PERFORM END-IF DISPLAY I J END-PERFORM PERFORM VARYING I FROM 98 BY 1 UNTIL I = 1 DISPLAY I END-PERFORM."),
    (N, "PERFORM VARYING I FROM 9 BY -4 UNTIL I = 5 DISPLAY I END-PERFORM DISPLAY I MOVE 2 TO N
         PERFORM N TIMES ADD 1 TO N PERFORM 2 TIMES DISPLAY N END-PERFORM END-PERFORM."),
    (N, "PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I = 3 DISPLAY I END-PERFORM DISPLAY I."),
    (N, "A. MOVE 2 TO I. GO TO B C D DEPENDING ON I. B. DISPLAY 'B'. C. DISPLAY 'C'. IF I = 2 NEXT SENTENCE ELSE DISPLAY 'NO'.
         DISPLAY 'D' NO ADVANCING. EXIT PARAGRAPH. DISPLAY 'NO'. D. DISPLAY 'D'."),
    (N, "MOVE 0 TO N. A. ADD 1 TO N PERFORM B. DISPLAY 'NO'. B. IF N < 900 GO TO A. DISPLAY N. STOP RUN."),
    (N, "A. PERFORM B THRU B-EXIT 3 TIMES. STOP RUN. B. ADD 1 TO N. IF N = 2 GO TO B-EXIT. DISPLAY N. B-EXIT. EXIT."),
    (N, "A. PERFORM B. DISPLAY 'BACK'. STOP RUN. B. ADD 1 TO N. IF N = 2 GO TO B-EXIT. GO TO B. B-EXIT. EXIT. C. DISPLAY 'ON'."),
    (N, "A. PERFORM B 2 TIMES. DISPLAY 'NO'. B. ADD 1 TO N DISPLAY N. IF N = 2 GO TO FAIL. C. DISPLAY 'NO'. FAIL. DISPLAY 'FAIL' STOP RUN."),
    (N, "A. ADD 1 TO N. IF N < 5 GO TO A. DISPLAY N."),
    // Only one of the variables is used elsewhere, or the outer loop looks at the inner variable.
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 2 DISPLAY I J END-PERFORM DISPLAY I."),
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 2 DISPLAY I J END-PERFORM DISPLAY J."),
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 OR J > 5 AFTER J FROM 1 BY 1 UNTIL J > 2 DISPLAY I J END-PERFORM."),
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 2 DISPLAY I J END-PERFORM."),
    (N, "COMPUTE N = FUNCTION LENGTH(N) + 1 DISPLAY N."),
    // What is performed changes the variable, which then has no room for it.
    (N, "PERFORM B VARYING I FROM 1 BY 1 UNTIL I > 5. DISPLAY I. STOP RUN. B. ADD 1 TO N DISPLAY I. IF N < 9 ADD 4 TO I."),
    // There is a jump in what is never executed.
    (N, "A. DISPLAY 'A'. STOP RUN. B. IF N = 0 GO TO A. DISPLAY 'NO'."),
    // This loop has one counter, also when it comes to itself again.
    (N, "A. PERFORM B. DISPLAY 'END'. STOP RUN. B. ADD 1 TO N. DISPLAY N. IF N < 4 PERFORM B 3 TIMES."),
    (N, "A. PERFORM B. DISPLAY 'END'. STOP RUN. B. ADD 1 TO N. DISPLAY N. IF N < 4 PERFORM N TIMES DISPLAY 'C' PERFORM B END-PERFORM."),
    (N, "PERFORM 3000000000 TIMES ADD 1 TO N IF N > 4 EXIT PERFORM END-IF END-PERFORM DISPLAY N."),
    // To leave the start early is not to leave the program.
    (N, "IF N = 0 GO TO A. DISPLAY 'NO'. A. DISPLAY 'A'."),
    (N, "IF N = 1 GO TO A. DISPLAY 'STOP' STOP RUN. A. DISPLAY 'NO'."),
    (N, "IF N = 0 DISPLAY 'STOP' STOP RUN. DISPLAY 'NO'. A. DISPLAY 'NO'."),
    (N, "IF N = 0 GO TO A. DISPLAY 'NO'. A. ADD 1 TO N DISPLAY N. B. IF N < 3 GO TO A. DISPLAY 'B'."),
    (N, "S1 SECTION. DISPLAY 1. PERFORM S2. PERFORM P2. GO TO E. S2 SECTION. DISPLAY 2. P1. DISPLAY 3. P2. DISPLAY 4. IF N = 0 ADD 1 TO N
         EXIT SECTION. DISPLAY 'N'. S3 SECTION. E. DISPLAY 5."),
    (N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 PERFORM P END-PERFORM. DISPLAY I. STOP RUN.
         P. PERFORM VARYING I FROM I BY 1 UNTIL I > 2 DISPLAY I END-PERFORM."),
    (N, "IF N = 0 DISPLAY 1 STOP RUN END-IF. DISPLAY 2."),
    // Tables, parts and groups.
    (TABLE, "SET K TO 1 SET K UP BY 1 DISPLAY C(K, I) C(K - 1 I + 1). MOVE 3 TO I C(1 I) DISPLAY I C(1 1) C(1 3)."),
    (TABLE, "MOVE 4 TO I DISPLAY C(1 I)."),
    (TABLE, "PERFORM VARYING K FROM 1 BY 1 UNTIL K > 2 PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 IF C(K I) = 'E' ADD I TO N END-IF
             END-PERFORM END-PERFORM DISPLAY N."),
    (N, "MOVE 'ABCDE' TO X MOVE 2 TO I DISPLAY X(I:2) '|' X(I + 1:) '|' X(4:1). MOVE 'ZZZ' TO X(2:2) DISPLAY X. MOVE SPACE TO X(5:1)
         DISPLAY X '|'. IF X(1:1) = 'A' AND X(2:3) NOT = 'AAA' DISPLAY 'OK'. MOVE X(2:3) TO X DISPLAY X '|'. DISPLAY X(I:6)."),
    (GROUP, "DISPLAY G '|' H '|'. MOVE G TO H DISPLAY H1 '|' H3 '|'. MOVE SPACES TO H DISPLAY H '|'. IF H = SPACES DISPLAY 'EMPTY'.
             MOVE 'QWERTYUIOP' TO H2 DISPLAY H3. INITIALIZE G DISPLAY G '|'. MOVE 12 TO D IF G(5:2) = '12' DISPLAY 'D'."),
    ("01 Q.\n 05 FILLER PIC X(8) VALUE 'ALFA0012'.\n 05 FILLER PIC X(8) VALUE 'BETA0345'.\n01 R REDEFINES Q.\n 05 L OCCURS 2.\n  10 LN PIC X(4).\n  10 LV PIC 99V99.",
     "DISPLAY LN(2) LV(2) LN(1) LV(1)."),
    ("01 Q VALUE 'JANFEBMAR'.\n 05 FILLER PIC X(9).\n01 R REDEFINES Q.\n 05 MON PIC X(3) OCCURS 3.\n01 W VALUE '010203'.\n 05 V PIC 99 OCCURS 3.",
     "DISPLAY MON(2) V(3). ADD V(1) V(2) TO V(3) DISPLAY V(3)."),
    // MOVE and editing.
    (N, "MOVE 42 TO N MOVE N TO X DISPLAY X '|'. MOVE 'ABCDEFG' TO X DISPLAY X. MOVE '12' TO N DISPLAY N. MOVE '123' TO X MOVE X TO N
         DISPLAY N. MOVE QUOTE TO X DISPLAY X. MOVE ALL 'AB' TO X DISPLAY X. MOVE ZERO TO X DISPLAY X. MOVE 1234.567 TO M DISPLAY M."),
    ("01 E PIC ZZ,ZZ9.99-.\n01 F PIC XXBXX/X.\n01 O PIC $$,$$9.\n01 P PIC 9(4) BLANK ZERO.\n01 R PIC X(6) JUSTIFIED RIGHT.\n01 Y PIC X(3) VALUE 'A'.",
     "MOVE -1234.5 TO E DISPLAY E. ADD 1 2 GIVING E DISPLAY E. MOVE 'ABCDE' TO F DISPLAY F. MOVE 1234 TO O DISPLAY O. MOVE 0 TO P
      DISPLAY P '|'. MOVE 5 TO P DISPLAY P '|'. MOVE 'ABC' TO R DISPLAY R '|'. MOVE Y TO R DISPLAY R '|'. MOVE 'ABCDEFGH' TO R DISPLAY R."),
    (N, "DISPLAY 'A\"B\\' ZERO SPACE 12 -3.50 N ' ' M ' ' I. DISPLAY 'x' 'y' NO ADVANCING. DISPLAY '--------------------'."),
];

#[test]
fn programs() {
    let named = |(i, (data, procedure)): (usize, &(&str, &str))| source(&format!("T{i}"), data, procedure);
    check_all("programs", &PROGRAMS.iter().enumerate().map(named).collect::<Vec<_>>());
}

#[track_caller]
fn has(data: &str, procedure: &str, expected: &[&str]) {
    let java = translated(&source("T", data, procedure)).unwrap().source;
    for e in expected {
        assert!(java.contains(e), "{e}\n\n{java}");
    }
}

#[test]
fn what_it_looks_like() {
    has(N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 10 DISPLAY I END-PERFORM.", &["for (int i = 1; i <= 10; i++) {"]);
    has(N, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 10 CONTINUE END-PERFORM DISPLAY I.", &["for (i = 1; i <= 10; i++) {"]);
    has(N, "MOVE 1 TO I ADD 1 TO I. ADD I TO B.", &["i = (i + 1) % 100;", "b = (b + i) % 1000000000;"]);
    has(N, "MOVE 'AB' TO X IF X NOT = 'AB' DISPLAY X.", &["x = \"AB\";", "if (!x.equals(\"AB\")) {", "Cobol.pad(x, 5)"]);
    has(
        "01 WS-CUST.\n 05 CUST-ID PIC 9(5) VALUE 1.\n 05 CUST-TYPE PIC X VALUE 'A'.\n  88 VIP VALUE 'V'.",
        "IF VIP OR CUST-ID = 1 DISPLAY 'X'.",
        &["if (cust.isVip() || cust.id == 1) {", "boolean isVip() {", "return type.equals(\"V\");"],
    );
    // No machinery for the usual ways to leave a paragraph.
    let java = translated(&source("T", N, "A. PERFORM B THRU B-EXIT. STOP RUN. B. IF N = 0 GO TO B-EXIT. DISPLAY N. B-EXIT. EXIT."));
    let java = java.unwrap().source;
    assert!(!java.contains("Paragraph") && !java.contains("StopRun"), "{java}");
}

#[test]
fn comments_are_kept() {
    let java = translated(&source(
        "T",
        "*> The number.\n01 N PIC 9 VALUE 1. *> at first",
        "*> Starts.\nA.\n*> Shows it.\nDISPLAY N *> now\n  .\n*> Never */ \\u.\nB. IF N = 1 *> why\n  DISPLAY 'B'\n*> otherwise\n  ELSE DISPLAY 'C'.",
    ))
    .unwrap()
    .source;
    for c in ["The number.", "at first", "Starts.", "// Shows it.", "now", "Never * / \\ u.", "why", "otherwise"] {
        assert!(java.contains(c), "{c}\n\n{java}");
    }
}

#[test]
fn notes() {
    let notes = |procedure: &str| -> Vec<String> {
        translated(&source("T", N, procedure)).unwrap().notes.into_iter().map(|n| n.text).collect()
    };
    assert_eq!(notes("ADD 1 TO N."), ["N can lose the first digits of a large number here"]);
    assert_eq!(notes("SUBTRACT 1 FROM N."), [
        "N has no sign, so a negative number loses it here",
        "N can lose the first digits of a large number here"
    ]);
    assert!(notes("MOVE I TO N. COMPUTE B = I * J.").is_empty());
    let is_again = |procedure: &str| notes(procedure).iter().any(|n| n == cobaltite_java::AGAIN);
    assert!(is_again("A. PERFORM B. STOP RUN. B. IF N = 0 PERFORM B."));
    assert!(is_again("A. PERFORM B. B. IF N = 0 GO TO A."));
    assert!(!is_again("A. PERFORM B. PERFORM B 2 TIMES. STOP RUN. B. DISPLAY N."));
}

#[test]
fn what_is_refused() {
    let refused = |data: &str, procedure: &str, expected: &str| {
        let errors = translated(&source("T", data, procedure)).map(|c| c.source).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused(N, "CALL 'X'.", "CALL of X, which is not among the given programs");
    refused(N, "IF N IS NUMERIC DISPLAY N.", "whether N is NUMERIC");
    refused("01 A PIC 9(4) VALUE 0.\n01 B REDEFINES A PIC X(4).", "ADD 1 TO A DISPLAY B.", "B REDEFINES A, and both are used");
    refused(GROUP, "MOVE HIGH-VALUES TO G.", "this constant for G");
    refused("01 G.\n 05 A PIC S9(3) SIGN LEADING VALUE 1.", "DISPLAY G.", "a group with this item is used as a whole");
    refused("01 X PIC X(9).", "MOVE '中文' TO X.", "characters other than ASCII");
    refused(N, "S SECTION. A. IF N = 0 EXIT SECTION. B. DISPLAY N.", "EXIT SECTION");
    let table = "01 N PIC 9 VALUE 2.\n01 G.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON N VALUE 'A'.\n01 X PIC X(5).";
    refused(table, "DISPLAY G.", "whose length depends on an item");
    refused(table, "MOVE G TO X.", "whose length depends on an item");
    refused(table, "MOVE 'ABC' TO G.", "whose length depends on an item");
    refused(table, "INITIALIZE G.", "whose length depends on an item");
    refused(table, "IF G = 'AA' DISPLAY N.", "whose length depends on an item");
    refused("01 X PIC X(5).", "ACCEPT X.", "not supported in Java: ACCEPT X");
    refused("01 X PIC X(5).", "DISPLAY FUNCTION UPPER-CASE(X).", "functions");
    refused("01 X PIC X(5).", "MOVE FUNCTION TRIM(X) TO X.", "functions");
    refused("01 X PIC X(5).", "IF FUNCTION UPPER-CASE(X) = 'A' DISPLAY X.", "functions");
    refused("01 X PIC X(5).\n01 N PIC 99.", "COMPUTE N = FUNCTION NUMVAL(X) + 1.", "functions");
    refused("01 N PIC 99.", "IF FUNCTION MOD(N 2) = 0 DISPLAY N.", "functions");
    // GnuCOBOL has exact intermediate results: 10, and not 8.
    let model = common::model(&source("T", N, "COMPUTE N = 10 / 4 * 4."));
    let options = cobaltite_java::Options { dialect: cobaltite_semantics::Dialect::GnuCobol, ..common::OPTIONS };
    let errors = cobaltite_java::translate(&[&model], options).map(|_| ()).unwrap_err();
    assert!(errors[0].text.contains("another compiler"), "{errors:?}");
    // Everything which is not supported is found at once.
    refused(N, "CALL 'X'. IF N IS NUMERIC DISPLAY N.", "whether N is NUMERIC");
}

/// COPY is still in the tree after preprocessing.
#[test]
fn copybooks() {
    let folder = std::env::temp_dir().join(format!("cobaltite-java-copybooks-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("SHOWS.cpy"), "DISPLAY 'copied'.\n").unwrap();
    let config = cobaltite_parser::ParserConfig {
        format: cobaltite_parser::SourceFormat::FREE,
        preprocessing: true,
        copybook_paths: vec![folder.clone()],
        ..Default::default()
    };
    let parser = cobaltite_parser::CobolParser::new(config).unwrap();
    let translated = |copybook: &str| {
        let results = parser.parse_string(&common::source("COPIES", "", &format!("COPY {copybook}.\nSTOP RUN.")));
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Default::default());
        let classes = cobaltite_java::translate(&[&model], common::OPTIONS);
        classes.map(|c| c[0].source.clone()).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let shows = translated("SHOWS").unwrap();
    assert!(shows.contains("copied"), "{shows}");
    assert!(translated("MISSING").is_err_and(|e| e[0].contains("COPY MISSING")));
    std::fs::remove_dir_all(&folder).unwrap();
}
