//! Made up programs full of embedded SQL, to see how the time to parse it
//! grows: with the number of statements, with the number of conditions in
//! one `WHERE`, and with how deep subqueries are nested.

/// A program of about that many lines, its paragraphs all `EXEC SQL`: cursors,
/// long `WHERE` clauses with `AND` and `OR` in parentheses, and subqueries.
pub fn generate_sql(lines: usize) -> String {
    let mut s = String::from(HEAD);
    let mut n = 0;
    while s.lines().count() < lines {
        s.push_str(&PARAGRAPHS[n % PARAGRAPHS.len()].replace("NNNN", &format!("{n:04}")));
        n += 1;
    }
    s.push_str("       END PROGRAM MADEUP.\n");
    s
}

/// A program of that many paragraphs, each with an `EXEC SQL` whose `END-EXEC` is missing, as when it
/// stands past column 72 of a fixed-format line which the compiler reads as a longer one. Each of these
/// statements is then read up to the end of the source.
pub fn generate_unterminated(paragraphs: usize) -> String {
    let mut s = String::from(HEAD);
    for n in 0..paragraphs {
        s.push_str(&format!(
            "       P{n:05}.\n           EXEC SQL UPDATE CUSTOMER SET WS-STATE = 'A'\n               WHERE ID = :WS-ID\n           MOVE 1 TO WS-ID.\n"
        ));
    }
    s.push_str("       END PROGRAM MADEUP.\n");
    s
}

/// A program with only the paragraph of this number.
pub fn generate_sql_paragraph(n: usize) -> String {
    format!("{HEAD}{}       END PROGRAM MADEUP.\n", PARAGRAPHS[n % PARAGRAPHS.len()].replace("NNNN", "0000"))
}

/// A program with one `SELECT` of which the `WHERE` has that many conditions,
/// joined by `AND` and `OR`, some of them in parentheses.
pub fn generate_long_where(conditions: usize) -> String {
    let mut s = String::from(HEAD);
    s.push_str("       LONG-WHERE.\n           EXEC SQL\n               SELECT NAME INTO :WS-TEXT FROM CUSTOMER\n                WHERE ID > 0\n");
    for i in 0..conditions {
        let condition = match i % 4 {
            0 => format!("                  AND BALANCE > {i}\n"),
            1 => format!("                  AND (STATE = 'A' OR STATE = 'B{}')\n", i % 10),
            2 => format!("                   OR (KIND = {i} AND NAME LIKE 'N%')\n"),
            _ => format!("                  AND AMOUNT BETWEEN {i} AND :WS-TOTAL\n"),
        };
        s.push_str(&condition);
    }
    s.push_str("           END-EXEC.\n       END PROGRAM MADEUP.\n");
    s
}

/// A program with one `SELECT` with subqueries nested that deep in its `WHERE`.
pub fn generate_nested(depth: usize) -> String {
    let mut s = String::from(HEAD);
    s.push_str("       NESTED.\n           EXEC SQL\n               SELECT NAME INTO :WS-TEXT FROM CUSTOMER T0\n");
    for i in 0..depth {
        let indent = " ".repeat(16 + 2 * i);
        s.push_str(&format!(
            "{indent}WHERE (T{i}.STATE = 'A' OR T{i}.KIND = {i})\n{indent}  AND T{i}.ID IN\n{indent}  (SELECT T{j}.ID FROM ORDERS T{j}\n",
            j = i + 1
        ));
    }
    let indent = " ".repeat(16 + 2 * depth);
    s.push_str(&format!("{indent}WHERE T{depth}.AMOUNT > 0\n"));
    s.push_str(&format!("{}{}\n", " ".repeat(16), ")".repeat(depth)));
    s.push_str("           END-EXEC.\n       END PROGRAM MADEUP.\n");
    s
}

const HEAD: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MADEUP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-TEXT                      PIC X(80) VALUE SPACES.
       01  WS-TOTAL                     PIC S9(9)V99 COMP-3 VALUE ZERO.
       01  WS-ID                        PIC S9(9) COMP.
       01  WS-NAME                      PIC X(30).
       01  WS-STATE                     PIC X.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       PROCEDURE DIVISION.
";

const PARAGRAPHS: [&str; 4] = [
    "
       DECLARE-NNNN.
           EXEC SQL
               DECLARE C-NNNN CURSOR WITH HOLD FOR
                SELECT C.ID, C.NAME, C.BALANCE
                  FROM CUSTOMER C
                 WHERE (C.STATE = 'A' OR C.STATE = 'B')
                   AND C.BALANCE > :WS-TOTAL
                   AND C.ID IN (SELECT O.CUST_ID FROM ORDERS O
                                 WHERE O.AMOUNT > 100
                                   AND (O.KIND = 'X' OR O.KIND = 'Y'
                                        OR (O.KIND = 'Z' AND O.FLAG = 1)))
                   AND NOT EXISTS (SELECT 1 FROM CLOSED K
                                    WHERE K.ID = C.ID AND K.DAY > CURRENT DATE)
                 ORDER BY C.ID
           END-EXEC.
",
    "
       FETCH-NNNN.
           EXEC SQL OPEN C-NNNN END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
               EXEC SQL
                   FETCH C-NNNN INTO :WS-ID, :WS-NAME, :WS-TOTAL
               END-EXEC
               IF SQLCODE = 0
                   DISPLAY WS-NAME
               END-IF
           END-PERFORM.
           EXEC SQL CLOSE C-NNNN END-EXEC.
",
    "
       SELECT-NNNN.
           EXEC SQL
               SELECT NAME, STATE
                 INTO :WS-NAME, :WS-STATE
                 FROM CUSTOMER
                WHERE ID = :WS-ID
                  AND (STATE = 'A' OR STATE = 'B' OR STATE = 'C')
                  AND BALANCE BETWEEN 0 AND :WS-TOTAL
                  AND (NAME LIKE 'A%' OR NAME LIKE 'B%'
                       OR (NAME LIKE 'C%' AND BALANCE > 10))
                  AND NOT (STATE = 'X' AND BALANCE < 0)
                  AND KIND IN (1, 2, 3, 5, 8, 13)
           END-EXEC.
",
    "
       UPDATE-NNNN.
           EXEC SQL
               UPDATE CUSTOMER C
                  SET BALANCE = BALANCE +
                      (SELECT SUM(O.AMOUNT) FROM ORDERS O
                        WHERE O.CUST_ID = C.ID
                          AND (O.KIND = 'X' OR O.KIND = 'Y'))
                WHERE C.ID = :WS-ID
                  AND (C.STATE = 'A' OR (C.STATE = 'B' AND C.BALANCE > 0))
           END-EXEC.
           IF SQLCODE NOT = 0
               DISPLAY 'UPDATE FAILED ' WS-ID
           END-IF.
",
];
