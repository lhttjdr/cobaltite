       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAUNSAFENULLEXIT.
      * Pro*COBOL with a database: a NULL without an indicator with
      * UNSAFE_NULL=YES leaves the item "undefined" (10.2, 5-4), so it
      * is not the exit status of the run. ONI-045 of
      * design/cases/openesql-null.tsv.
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
       01 N7 PIC S9(9) COMP-5 VALUE 7.
       01 C-ED PIC -(6)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT NULL INTO :N7 FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED.
           DISPLAY "# " C-ED.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           GOBACK RETURNING N7.
