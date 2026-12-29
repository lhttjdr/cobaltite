       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTTEXTCURSOR.
      * Pro*COBOL with a database: a DATE fetched into a number from a
      * cursor and a cursor variable. OPEN is no error, each FETCH into
      * the number is ORA-00932, and the cursor stays at its row: a
      * FETCH into a text gets it (Programmer's Guide 10.2, 4-31; design
      * /probes/procobol-sqlca/oci-18.txt). Row PHV-264 of design/cases/
      * procobol-host-variables.tsv. Only the database decides whether
      * it can delete from the first query.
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
       01 B PIC S9(4) COMP VALUE 7.
       01 I PIC S9(4) COMP VALUE 7.
       01 X PIC X(9) VALUE "-".
       01 CV SQL-CURSOR.
       01 S-ED PIC -(5)9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL DECLARE C CURSOR FOR
             SELECT DATE'2026-12-20' + LEVEL FROM DUAL
             CONNECT BY LEVEL <= 3 END-EXEC.
           EXEC SQL DECLARE N CURSOR FOR
             SELECT CAST(NULL AS DATE) FROM DUAL WHERE 1 = 0 END-EXEC.
           EXEC SQL OPEN C END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH C INTO :B:I END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH C INTO :B:I END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH C INTO :X END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH C INTO :B:I END-EXEC.
           PERFORM SHOW.
           PERFORM 3 TIMES
             EXEC SQL FETCH C INTO :X END-EXEC
             PERFORM SHOW
           END-PERFORM.
           EXEC SQL CLOSE C END-EXEC.
      * Without a row.
           EXEC SQL OPEN N END-EXEC.
           PERFORM SHOW.
           PERFORM 2 TIMES
             EXEC SQL FETCH N INTO :B:I END-EXEC
             PERFORM SHOW
           END-PERFORM.
           EXEC SQL CLOSE N END-EXEC.
      * A cursor variable.
           EXEC SQL ALLOCATE :CV END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CV FOR SELECT DATE'2026-12-20' + LEVEL D FROM DUAL
                 CONNECT BY LEVEL <= 2;
             END;
           END-EXEC.
           PERFORM SHOW.
           PERFORM 2 TIMES
             EXEC SQL FETCH :CV INTO :B:I END-EXEC
             PERFORM SHOW
           END-PERFORM.
           EXEC SQL FETCH :CV INTO :X END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH :CV INTO :B:I END-EXEC.
           PERFORM SHOW.
           PERFORM 2 TIMES
             EXEC SQL FETCH :CV INTO :X END-EXEC
             PERFORM SHOW
           END-PERFORM.
           EXEC SQL CLOSE :CV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO S-ED. DISPLAY "# " S-ED WITH NO ADVANCING.
           MOVE B TO S-ED. DISPLAY " " S-ED WITH NO ADVANCING.
           MOVE I TO S-ED. DISPLAY " " S-ED " " X.
