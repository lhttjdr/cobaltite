//! Made up programs, as large as one likes.

/// A program which looks like those of a bank or an insurer: many records,
/// and many paragraphs with nested statements, some with SQL or CICS.
pub fn generate(lines: usize) -> String {
    let mut s = String::from(HEAD);
    let mut count = HEAD.lines().count();
    let add = |s: &mut String, part: &str, n: usize| {
        s.push_str(&part.replace("NNNN", &format!("{n:04}")));
        part.lines().count()
    };
    let mut n = 0;
    while count < lines / 4 {
        count += add(&mut s, RECORD, n);
        n += 1;
    }
    count += add(&mut s, MIDDLE, 0);
    let records = n;
    let mut n = 0;
    while count < lines {
        let part = PARAGRAPHS[n % PARAGRAPHS.len()].replace("RRRR", &format!("{:04}", n % records.max(1)));
        count += add(&mut s, &part, n);
        n += 1;
    }
    s.push_str("       END PROGRAM MADEUP.\n");
    s
}

const HEAD: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MADEUP.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT IN-FILE ASSIGN TO INFILE
               ORGANIZATION IS SEQUENTIAL
               FILE STATUS IS WS-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD  IN-FILE
           LABEL RECORDS ARE STANDARD.
       01  IN-RECORD                    PIC X(200).
       WORKING-STORAGE SECTION.
       01  WS-STATUS                    PIC XX.
       01  WS-INDEX                     PIC S9(4) COMP.
       01  WS-TOTAL                     PIC S9(9)V99 COMP-3 VALUE ZERO.
       01  WS-TEXT                      PIC X(80) VALUE SPACES.
           EXEC SQL INCLUDE SQLCA END-EXEC.
";

const RECORD: &str = "
      * The record of customer NNNN.
       01  CUSTOMER-NNNN.
           05  CUST-ID-NNNN             PIC 9(8).
           05  CUST-NAME-NNNN           PIC X(30) VALUE SPACES.
           05  CUST-BALANCE-NNNN        PIC S9(7)V99 COMP-3.
           05  CUST-STATE-NNNN          PIC X.
               88  CUST-ACTIVE-NNNN     VALUE 'A' 'B'.
               88  CUST-CLOSED-NNNN     VALUE 'C' THRU 'F'.
           05  CUST-LINE-NNNN OCCURS 10 TIMES INDEXED BY IX-NNNN.
               10  LINE-AMOUNT-NNNN     PIC S9(5)V99 COMP-3.
               10  LINE-COUNT-NNNN      PIC S9(4) COMP.
           05  CUST-DATE-NNNN           PIC 9(8).
           05  CUST-DATE-R-NNNN REDEFINES CUST-DATE-NNNN.
               10  CUST-YEAR-NNNN       PIC 9(4).
               10  FILLER               PIC 9(4).
";

const MIDDLE: &str = "
       LINKAGE SECTION.
       01  LK-AREA                      PIC X(100).
       PROCEDURE DIVISION USING LK-AREA.
       MAIN-PARAGRAPH.
           OPEN INPUT IN-FILE
           PERFORM UNTIL WS-STATUS NOT = '00'
               READ IN-FILE
                   AT END MOVE '10' TO WS-STATUS
                   NOT AT END ADD 1 TO WS-TOTAL
               END-READ
           END-PERFORM
           CLOSE IN-FILE
           GOBACK.
";

const PARAGRAPHS: [&str; 5] = [
    "
       CHECK-CUSTOMER-NNNN.
           IF CUST-ACTIVE-RRRR AND CUST-BALANCE-RRRR > 0
               MOVE CUST-NAME-RRRR TO WS-TEXT
               IF CUST-YEAR-RRRR = 1999 OR 2000
                   ADD CUST-BALANCE-RRRR TO WS-TOTAL
                   IF WS-TOTAL > 1000
                       DISPLAY 'TOO MUCH ' CUST-ID-RRRR ' ' WS-TOTAL
                   ELSE
                       MOVE ZERO TO WS-TOTAL
                   END-IF
               ELSE
                   PERFORM CHECK-CUSTOMER-NNNN-EXIT
               END-IF
           ELSE
               MOVE SPACES TO WS-TEXT
               SET CUST-CLOSED-RRRR TO TRUE
           END-IF.
       CHECK-CUSTOMER-NNNN-EXIT.
           EXIT.
",
    "
      * Adds the lines up.
       ADD-LINES-NNNN.
           MOVE ZERO TO CUST-BALANCE-RRRR.
           PERFORM VARYING WS-INDEX FROM 1 BY 1
                   UNTIL WS-INDEX > 10
               COMPUTE CUST-BALANCE-RRRR ROUNDED =
                   CUST-BALANCE-RRRR
                   + LINE-AMOUNT-RRRR (WS-INDEX)
                   * LINE-COUNT-RRRR (WS-INDEX) / 100
                   ON SIZE ERROR
                       DISPLAY 'TOO LARGE'
               END-COMPUTE
           END-PERFORM.
           MULTIPLY 2 BY WS-TOTAL.
           SUBTRACT 1 FROM WS-TOTAL GIVING WS-INDEX.
           CALL 'SUBPROG' USING CUSTOMER-RRRR
               BY CONTENT WS-INDEX.
",
    "
       READ-CUSTOMER-NNNN SECTION.
       READ-CUSTOMER-NNNN-START.
           EXEC SQL
               SELECT NAME, BALANCE
                 INTO :CUST-NAME-RRRR, :CUST-BALANCE-RRRR
                 FROM CUSTOMER
                WHERE ID = :CUST-ID-RRRR
           END-EXEC.
           EVALUATE SQLCODE
               WHEN 0
                   CONTINUE
               WHEN 100
                   MOVE 'NOT FOUND' TO WS-TEXT
               WHEN OTHER
                   STRING 'SQL ERROR ' DELIMITED BY SIZE
                          CUST-ID-RRRR DELIMITED BY SIZE
                       INTO WS-TEXT
                   END-STRING
                   PERFORM CHECK-CUSTOMER-0000
           END-EVALUATE.
",
    "
       FIND-LINE-NNNN.
           SET IX-RRRR TO 1
           SEARCH CUST-LINE-RRRR
               AT END MOVE 'NOTHING' TO WS-TEXT
               WHEN LINE-AMOUNT-RRRR (IX-RRRR) = ZERO
                   MOVE LINE-COUNT-RRRR (IX-RRRR) TO WS-INDEX
           END-SEARCH
           INSPECT WS-TEXT REPLACING ALL 'A' BY 'B'
           MOVE CUST-NAME-RRRR (1:WS-INDEX) TO WS-TEXT (2:5)
           GO TO FIND-LINE-NNNN-EXIT.
       FIND-LINE-NNNN-EXIT.
           EXIT.
",
    "
       SHOW-CUSTOMER-NNNN.
           MOVE CUST-ID-RRRR TO WS-TEXT.
           MOVE FUNCTION UPPER-CASE (CUST-NAME-RRRR) TO WS-TEXT.
           EVALUATE TRUE
               WHEN CUST-ACTIVE-RRRR
                   DISPLAY 'ACTIVE ' WS-TEXT
               WHEN CUST-CLOSED-RRRR AND WS-TOTAL = 0
                   DISPLAY 'CLOSED ' WS-TEXT
               WHEN OTHER
                   IF WS-TOTAL IS NUMERIC AND (WS-INDEX = 1 OR 2)
                       DISPLAY 'WHAT IS IT ' WS-TEXT
                   END-IF
           END-EVALUATE.
           EXEC CICS SEND TEXT FROM(WS-TEXT) LENGTH(80) END-EXEC.
",
];

/// The copybook which [`generate_copies`] copies: 150 lines, about 19 words each, as in the
/// report of memory use (feedback C6).
#[allow(dead_code)]
pub fn copies_copybook() -> String {
    let mut s = String::new();
    for i in 1..=150 {
        s.push_str(&format!("           05 CUST-FIELD-{i:03} PIC X(10) VALUE 'ABC DEF' OCCURS 2 TIMES INDEXED BY IX-{i:03}.\n"));
    }
    s
}

/// A program with that copybook copied that many times: `COPY CUSTREC.` looks for
/// `CUSTREC.cpy` from [`copies_copybook`] in the folder of copybooks. 200 copies of it are 578,000
/// words, about 1.1 KB for each after COPY.
#[allow(dead_code)]
pub fn generate_copies(copies: usize) -> String {
    let mut s = String::from(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MEM.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n",
    );
    for n in 1..=copies {
        s.push_str(&format!("       01 REC-{n:03}.\n           COPY CUSTREC.\n"));
    }
    s.push_str("       PROCEDURE DIVISION.\n           STOP RUN.\n");
    s
}
