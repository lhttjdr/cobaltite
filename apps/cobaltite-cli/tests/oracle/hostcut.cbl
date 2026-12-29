       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTCUT.
      * Pro*COBOL with a database: a number with more decimals fetched
      * into the DISPLAY forms.
      * Rows of design/cases/procobol-host-variables.tsv. The rows are
      * read back by queries of the database, as text. Only the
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
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 N12-A PIC S9(3)V99 SIGN LEADING SEPARATE.
       01 N12-B PIC S9(3)V99 SIGN TRAILING SEPARATE.
       01 N12-D PIC S9(3)V99.
       01 N12-E PIC S9(3)V99 SIGN LEADING.
       01 N12-F PIC 9(3)V99.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * n12: the same into the DISPLAY forms: cut with the sign before
      * the digits, rounded else (design/probes/procobol-
      * sqlca/oci-13.txt).
           EXEC SQL SELECT 1.999, -1.999, 1.999, -1.999, 1.999 INTO
             :N12-A, :N12-B, :N12-D, :N12-E, :N12-F FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE N12-A TO N-ED. DISPLAY "#" N-ED.
           MOVE N12-B TO N-ED. DISPLAY "#" N-ED.
           MOVE N12-D TO N-ED. DISPLAY "#" N-ED.
           MOVE N12-E TO N-ED. DISPLAY "#" N-ED.
           MOVE N12-F TO N-ED. DISPLAY "#" N-ED.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
