       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTNULL-IN.
      * Pro*COBOL with a database: a VARCHAR2 host variable which goes
      * into a block or CALL as NULL. A parameter OUT or IN OUT and an
      * assignment return the NULL, which fills it with blanks; one
      * which the block only reads, or a parameter IN, returns none.
      * Rows of design/cases/procobol-host-variables.tsv. Only the
      * database decides whether it can delete from the first query:
      * without it the program is refused there.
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
       01 V PIC X(4).
       01 I PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 ED PIC -(4)9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_IN(A VARCHAR2) IS BEGIN NULL; END;';
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_IO(A IN OUT VARCHAR2) IS BEGIN NULL; END;';
             END;
           END-EXEC.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL EXECUTE
             BEGIN SELECT NVL(LENGTH(:V:I), 7) INTO :N
             FROM DUAL; END;
           END-EXEC.
           DISPLAY "read  " WITH NO ADVANCING.
           PERFORM SHOW.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL EXECUTE
             BEGIN :V:I := NULL; END;
           END-EXEC.
           DISPLAY "assign" WITH NO ADVANCING.
           PERFORM SHOW.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_IN(:V:I); END;
           END-EXEC.
           DISPLAY "in    " WITH NO ADVANCING.
           PERFORM SHOW.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_IO(:V:I); END;
           END-EXEC.
           DISPLAY "inout " WITH NO ADVANCING.
           PERFORM SHOW.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL CALL CBL_NULL_IN(:V:I) END-EXEC.
           DISPLAY "callin" WITH NO ADVANCING.
           PERFORM SHOW.
           MOVE "zz" TO V. MOVE -1 TO I. MOVE 0 TO N.
           EXEC SQL CALL CBL_NULL_IO(:V:I) END-EXEC.
           DISPLAY "callio" WITH NO ADVANCING.
           PERFORM SHOW.
           EXEC SQL DROP PROCEDURE CBL_NULL_IN END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_NULL_IO END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           DISPLAY " [" V "]" WITH NO ADVANCING.
           MOVE I TO ED. DISPLAY ED WITH NO ADVANCING.
           MOVE N TO ED. DISPLAY ED WITH NO ADVANCING.
           MOVE SQLCODE TO ED. DISPLAY ED.
