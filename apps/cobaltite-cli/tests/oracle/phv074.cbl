       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV074.
      * Pro*COBOL with a database: a table of groups with a table of
      * groups of indicators. Rows of design/cases/procobol-host-
      * variables.tsv. The rows are read back by queries of the
      * database, as text. Only the database decides whether it can
      * delete from the first query: without it the program is refused
      * there.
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
       01 T18-TG.
           05 T18-E OCCURS 3 TIMES.
           10 T18-EK PIC S9(4) COMP.
           10 T18-EV PIC X(3).
       01 T18-TGI.
           05 T18-EI OCCURS 3 TIMES.
           10 T18-EKI PIC S9(4) COMP.
           10 T18-EVI PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * t18: a table of groups with a table of groups of indicators
      * (10.2 7-15, 7-16).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_T18'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_T18 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 1 TO T18-EK(1). MOVE 2 TO T18-EK(2). MOVE 3 TO
               T18-EK(3).
           MOVE "a" TO T18-EV(1). MOVE "b" TO T18-EV(2). MOVE "c" TO
               T18-EV(3).
           MOVE 0 TO T18-EKI(1) T18-EKI(2) T18-EKI(3) T18-EVI(1)
               T18-EVI(3). MOVE -1 TO T18-EVI(2).
           EXEC SQL INSERT INTO CBL_T18 (K, V) VALUES (:T18-E:T18-EI)
             END-EXEC.
           PERFORM SHOW.
           MOVE "zzz" TO T18-EV(1) T18-EV(2) T18-EV(3). MOVE 5 TO
               T18-EVI(1) T18-EVI(2) T18-EVI(3).
           EXEC SQL SELECT K, V INTO :T18-E:T18-EI FROM CBL_T18 ORDER BY
             K DESC END-EXEC.
           PERFORM SHOW.
           DISPLAY T18-EV(1) T18-EV(2) T18-EV(3).
           MOVE T18-EK(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE T18-EK(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE T18-EK(3) TO I-ED. DISPLAY "#" I-ED.
           MOVE T18-EVI(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE T18-EVI(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE T18-EVI(3) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE T18-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_T18 ORDER BY K END-EXEC.
           EXEC SQL OPEN T18-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH T18-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE T18-R END-EXEC.
           EXEC SQL DROP TABLE CBL_T18 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
