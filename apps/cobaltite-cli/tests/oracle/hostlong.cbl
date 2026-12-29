       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTLONG.
      * Pro*COBOL with a database: a NUMBER of 39 or 40 digits, as 1/3
      * and AVG have (SQL Language Reference 10.2, 2-10), into numeric
      * host variables (Programmer's Guide 10.2, 4-5, 4-31). PHV-217
      * to PHV-222, PHV-224, PHV-232.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 E PIC -(6)9.9(4).
       01 W8 PIC X(8).
       01 A PIC S9(4) COMP.
       01 B PIC S9(3)V9(4) COMP-3.
       01 D PIC S9(5)V99.
       01 F PIC S9(5)V99 SIGN LEADING SEPARATE.
       01 G PIC S9(5)V99 SIGN TRAILING SEPARATE.
       01 H PIC S9V9(4) COMP-3 VALUE 5.
       01 U PIC 9(3) VALUE 5.
       01 UB PIC 9(4) COMP VALUE 5.
       01 IND PIC S9(4) COMP.
       01 VP PIC S9(3)V99 COMP-3.
           EXEC SQL VAR VP IS DECIMAL(5,2) END-EXEC.
       01 VD PIC S9(3)V99 SIGN LEADING SEPARATE.
           EXEC SQL VAR VD IS DISPLAY(5,2) END-EXEC.
       01 TB PIC S9(3)V99 COMP-3 OCCURS 2.
       01 TA PIC S9(4) COMP OCCURS 2.
       01 CV SQL-CURSOR.
       01 N18 PIC S9(18) COMP VALUE 5.
       01 P18 PIC S9(18) COMP-3 VALUE 5.
       01 STMT PIC X(100).
       01 F2 COMP-2.
       01 X PIC X(14).
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * SELECT INTO: decimals beyond the item are cut, and rounded in a
      * DISPLAY whose sign is not before its digits.
           EXEC SQL SELECT 1 / 3, 12 / 7, -1 / 3 INTO :A, :B, :D
             FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE A TO E. DISPLAY "#" E.
           MOVE B TO E. DISPLAY "#" E.
           MOVE D TO E. DISPLAY "#" E.
      * AVG of 1, 2 and 2; no truncated text, so the indicator is 0.
           MOVE 9 TO IND.
           EXEC SQL SELECT AVG(V), 2 / 3 INTO :F:IND, :D FROM
             (SELECT 1 V FROM DUAL UNION ALL SELECT 2 FROM DUAL
              UNION ALL SELECT 2 FROM DUAL) END-EXEC.
           PERFORM SHOW.
           MOVE F TO E. DISPLAY "#" E.
           MOVE IND TO E. DISPLAY "#" E.
           MOVE D TO E. DISPLAY "#" E.
           EXEC SQL SELECT -12 / 7, 2 / 3, -12 / 7, 1E-20 / 3 INTO
             :A, :B, :G, :H FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE A TO E. DISPLAY "#" E.
           MOVE B TO E. DISPLAY "#" E.
           MOVE G TO E. DISPLAY "#" E.
           MOVE H TO E. DISPLAY "#" E.
      * Cut to 0, a number below 0 is 0 for a COMP without a sign; for
      * a DISPLAY it is ORA-24355.
           EXEC SQL SELECT -1 / 3 INTO :UB FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE UB TO E. DISPLAY "#" E.
           EXEC SQL SELECT -12 / 7 INTO :U FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE U TO E. DISPLAY "#" E.
      * The scale of VAR rounds (4-35).
           EXEC SQL SELECT 2 / 3, -2 / 3 INTO :VP, :VD FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           MOVE VP TO E. DISPLAY "#" E.
           MOVE VD TO E. DISPLAY "#" E.
      * FETCH into host tables.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K / 3, 12 * K / 7 FROM
             (SELECT LEVEL K FROM DUAL CONNECT BY LEVEL < 3) ORDER BY K
             END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :TB, :TA END-EXEC.
           PERFORM SHOW.
           MOVE TB(1) TO E. DISPLAY "#" E.
           MOVE TB(2) TO E. DISPLAY "#" E.
           MOVE TA(1) TO E. DISPLAY "#" E.
           MOVE TA(2) TO E. DISPLAY "#" E.
           EXEC SQL CLOSE C1 END-EXEC.
      * A cursor variable.
           EXEC SQL ALLOCATE :CV END-EXEC.
           EXEC SQL EXECUTE BEGIN OPEN :CV FOR SELECT 2 / 3 FROM DUAL;
             END; END-EXEC.
           EXEC SQL FETCH :CV INTO :B END-EXEC.
           PERFORM SHOW.
           MOVE B TO E. DISPLAY "#" E.
           EXEC SQL CLOSE :CV END-EXEC.
      * RETURNING and CALL give what a query does; a block with OUT and
      * IN OUT rounds (PL/SQL User's Guide 10.2, 3-3).
           EXEC SQL CREATE TABLE CBL_LONG (V NUMBER) END-EXEC.
           EXEC SQL INSERT INTO CBL_LONG VALUES (1 / 3)
             RETURNING V, V * 4 INTO :D, :A END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE D TO E. DISPLAY "#" E.
           MOVE A TO E. DISPLAY "#" E.
           EXEC SQL DROP TABLE CBL_LONG END-EXEC.
           MOVE 1 TO B.
           EXEC SQL EXECUTE BEGIN :B := :B / 3; :A := -12 / 7;
             :D := 1.999; END; END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE B TO E. DISPLAY "#" E.
           MOVE A TO E. DISPLAY "#" E.
           MOVE D TO E. DISPLAY "#" E.
           MOVE "CREATE OR REPLACE FUNCTION CBL_LONG_F RETURN NUMBER IS
      -      " BEGIN RETURN 2 / 3; END;" TO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           EXEC SQL CALL CBL_LONG_F() INTO :D END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE D TO E. DISPLAY "#" E.
           EXEC SQL DROP FUNCTION CBL_LONG_F END-EXEC.
      * Too large (4-31, 8-24): the low-order bytes in an INTEGER where
      * 8 bytes hold the number, else the item as it was.
           EXEC SQL SELECT 196630 / 3 INTO :A FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE A TO E. DISPLAY "#" E.
           EXEC SQL SELECT 1E30 / 3 INTO :N18 FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE N18 TO E. DISPLAY "#" E.
           EXEC SQL SELECT 1E30 / 3 INTO :P18 FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE P18 TO E. DISPLAY "#" E.
      * For what needs all the digits: ROUND, or a text.
           EXEC SQL SELECT ROUND(1 / 3, 10),
             TO_CHAR(1 / 3, 'FM0.9999999999') INTO :F2, :X FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           MOVE F2 TO E. DISPLAY "#" E.
           DISPLAY "[" X "]".
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " W8.
