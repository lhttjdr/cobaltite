       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASQLROWS.
      * Pro*COBOL with a database: An error in a row of host tables, a
      * number too large for its host variable, and where the error of
      * the first row comes (Programmer's Guide 10.2, 4-31, 5-9, 7-6,
      * 8-6 to 8-9). Rows of design/cases/procobol-host-variables.tsv.
      * The rows are read back by queries of the database, as text.
      * Only the database decides whether it can delete from the first
      * query: without it the program is refused there.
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
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 E01-T.
           05 E01-TV PIC S9(4) COMP OCCURS 2 TIMES.
           EXEC SQL DECLARE E01C1 CURSOR FOR SELECT 12 / (4 - LEVEL)
               FROM DUAL CONNECT BY LEVEL < 7 END-EXEC.
       01 E02-T.
           05 E02-TV PIC S9(4) COMP OCCURS 3 TIMES.
           EXEC SQL DECLARE E02C1 CURSOR FOR SELECT 12 / (LEVEL - 1)
               FROM DUAL CONNECT BY LEVEL < 4 END-EXEC.
           EXEC SQL DECLARE E02C2 CURSOR FOR SELECT 12 / (3 - LEVEL)
               FROM DUAL CONNECT BY LEVEL < 4 END-EXEC.
       01 E03-T.
           05 E03-TV PIC S9(4) COMP OCCURS 3 TIMES.
       01 E04-T.
           05 E04-TV PIC S9(4) COMP OCCURS 3 TIMES.
       01 E04-CV SQL-CURSOR.
       01 E05-T.
           05 E05-TV PIC S9(4) COMP OCCURS 3 TIMES.
           EXEC SQL DECLARE E05C1 CURSOR FOR SELECT CASE LEVEL WHEN 2
               THEN 70000 ELSE LEVEL END FROM DUAL CONNECT BY LEVEL < 4
               END-EXEC.
           EXEC SQL DECLARE E05C2 CURSOR FOR SELECT LEVEL FROM DUAL
               CONNECT BY LEVEL < 4 END-EXEC.
       01 E06-A PIC S9(3)V99 COMP-3 VALUE 1.5.
       01 E06-B PIC S9(3) VALUE 2.
       01 E06-E PIC S9(3) SIGN LEADING SEPARATE VALUE 3.
       01 E07-A PIC S9(4) COMP VALUE 5.
       01 E07-B PIC S9(9) COMP VALUE 6.
       01 E07-E PIC S9(18) COMP VALUE 7.
       01 E08-K PIC S9(4) COMP VALUE 1.
       01 E08-J PIC S9(4) COMP VALUE 1.
       01 E08-V PIC X(4) VALUE "zz".
       01 E08-I PIC S9(4) COMP VALUE 77.
       01 E08-I2 PIC S9(4) COMP VALUE 77.
       01 E08-I3 PIC S9(4) COMP VALUE 77.
       01 E09-K PIC S9(4) COMP.
       01 E09-Z PIC X VALUE "x".
           EXEC SQL DECLARE E09C1 CURSOR FOR SELECT 12 / (LEVEL - 1)
               FROM DUAL CONNECT BY LEVEL < 4 ORDER BY 1 END-EXEC.
           EXEC SQL DECLARE E09C2 CURSOR FOR SELECT SUM(1 / (LEVEL - 1))
               FROM DUAL CONNECT BY LEVEL < 4 END-EXEC.
           EXEC SQL DECLARE E09C3 CURSOR FOR SELECT TO_NUMBER(:E09-Z)
               FROM DUAL END-EXEC.
           EXEC SQL DECLARE E10C1 CURSOR FOR SELECT NOSUCH FROM DUAL
               END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * e01: an error in a row of the second FETCH: the running total
      * and the rows before it (10.2 7-6, 8-6).
           EXEC SQL OPEN E01C1 END-EXEC.
           EXEC SQL FETCH E01C1 INTO :E01-TV END-EXEC.
           PERFORM SHOW.
           MOVE E01-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E01-TV(2) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E01C1 INTO :E01-TV END-EXEC.
           PERFORM SHOW.
           MOVE E01-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E01-TV(2) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E01C1 INTO :E01-TV END-EXEC.
      * No row had an error: SQLERRD(3) is undefined (10.2 8-9, USQ118).
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
      * e02: an error in the first row of a FETCH into tables, and in
      * the third (10.2 7-6, 8-8).
           MOVE 9 TO E02-TV(1). MOVE 9 TO E02-TV(2). MOVE 9 TO
               E02-TV(3).
           EXEC SQL OPEN E02C1 END-EXEC.
           EXEC SQL FETCH E02C1 INTO :E02-TV END-EXEC.
           PERFORM SHOW.
           EXEC SQL OPEN E02C2 END-EXEC.
           EXEC SQL FETCH E02C2 INTO :E02-TV END-EXEC.
           PERFORM SHOW.
           MOVE E02-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E02-TV(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE E02-TV(3) TO I-ED. DISPLAY "#" I-ED.
      * e03: an error in row 2 of SELECT INTO tables (10.2 7-6, 8-8).
           MOVE 9 TO E03-TV(1). MOVE 9 TO E03-TV(2). MOVE 9 TO
               E03-TV(3).
           EXEC SQL SELECT 12 / (2 - LEVEL) INTO :E03-TV FROM DUAL
             CONNECT BY LEVEL < 4 END-EXEC.
           PERFORM SHOW.
           MOVE E03-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E03-TV(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE E03-TV(3) TO I-ED. DISPLAY "#" I-ED.
      * e04: an error in row 2 of a FETCH of a cursor variable into
      * tables (10.2 6-25, 7-6).
           MOVE 9 TO E04-TV(1). MOVE 9 TO E04-TV(2). MOVE 9 TO
               E04-TV(3).
           EXEC SQL ALLOCATE :E04-CV END-EXEC.
           EXEC SQL EXECUTE BEGIN OPEN :E04-CV FOR SELECT 12 / (2 -
             LEVEL) FROM DUAL CONNECT BY LEVEL < 4; END; END-EXEC.
           EXEC SQL FETCH :E04-CV INTO :E04-TV END-EXEC.
           PERFORM SHOW.
           MOVE E04-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E04-TV(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE E04-TV(3) TO I-ED. DISPLAY "#" I-ED.
      * e05: a number too large in row 2 of tables; the cursor opened
      * again (10.2 4-31, 7-6; measured).
           MOVE 9 TO E05-TV(1). MOVE 9 TO E05-TV(2). MOVE 9 TO
               E05-TV(3).
           EXEC SQL OPEN E05C1 END-EXEC.
           EXEC SQL FETCH E05C1 INTO :E05-TV END-EXEC.
           PERFORM SHOW.
           MOVE E05-TV(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE E05-TV(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE E05-TV(3) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL CLOSE E05C1 END-EXEC.
           EXEC SQL OPEN E05C1 END-EXEC.
           EXEC SQL FETCH E05C1 INTO :E05-TV END-EXEC.
           PERFORM SHOW.
           EXEC SQL CLOSE E05C1 END-EXEC.
      * e06: a number too large for COMP-3 and DISPLAY: the items stay
      * (10.2 4-31, 8-24; measured).
           EXEC SQL SELECT 1000 INTO :E06-A FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLERRMC(1:SQLERRML).
           MOVE E06-A TO N-ED. DISPLAY "#" N-ED.
           EXEC SQL SELECT 1000 INTO :E06-B FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E06-B TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT -1000 INTO :E06-E FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E06-E TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 999.99 INTO :E06-A FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E06-A TO N-ED. DISPLAY "#" N-ED.
      * e07: a number too large for COMP: the low-order bytes where a
      * doubleword holds it (10.2 4-31; measured).
           EXEC SQL SELECT 65543 INTO :E07-A FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLERRMC(1:SQLERRML).
           MOVE E07-A TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 4294967298 INTO :E07-B FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E07-B TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 1E19 INTO :E07-E FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E07-E TO I-ED. DISPLAY "#" I-ED.
      * e08: the columns before and after the number which is too
      * large, and their indicators (measured).
           EXEC SQL SELECT 5, 70000, 'ab' INTO :E08-K:E08-I,
             :E08-J:E08-I2, :E08-V:E08-I3 FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           MOVE E08-K TO I-ED. DISPLAY "#" I-ED.
           MOVE E08-I TO I-ED. DISPLAY "#" I-ED.
           MOVE E08-I2 TO I-ED. DISPLAY "#" I-ED.
           MOVE E08-I3 TO I-ED. DISPLAY "#" I-ED.
           DISPLAY E08-V.
      * e09: with PREFETCH=0 an error of the first row comes with
      * FETCH, not with OPEN, then ORA-01002 (10.2 5-9, 5-10, 14-26;
      * measured).
           EXEC ORACLE OPTION (PREFETCH=0) END-EXEC.
           EXEC SQL OPEN E09C1 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C1 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C1 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL OPEN E09C2 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C2 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C2 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL OPEN E09C3 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C3 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL FETCH E09C3 INTO :E09-K END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
      * e10: an error of the text of the query comes with OPEN (10.2
      * 5-9).
           EXEC SQL OPEN E10C1 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
