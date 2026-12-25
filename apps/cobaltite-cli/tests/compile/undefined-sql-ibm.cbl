       IDENTIFICATION DIVISION.
       PROGRAM-ID. USQLA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "USQLA" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 VR.
          49 VR-L PIC S9(4) COMP.
          49 VR-T PIC X(4).
       01 FR.
          05 FR-A PIC X(3).
          05 FR-B PIC X(3).
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
          05 SQLEXT.
             10 SQLSTATE PIC X(5).
       01 S PIC XX.
       01 L PIC 9.
       01 N PIC S9(4) COMP VALUE 7.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE 1 TO VR-L.
           MOVE "A" TO VR-T.
           MOVE 3 TO L.
           WRITE VR.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * Input host variables are checked where they are read: of a
      * VARCHAR as many characters as its length says (Pro*COBOL
      * Programmer's Guide 10.2, 2-5 and 4-21).
           EXEC SQL INSERT INTO T VALUES (:VR) END-EXEC.
           DISPLAY "SENT " SQLCODE.
      * An output host variable gets defined bytes, and COMMIT, which
      * puts nothing into storage, forgets no marks.
           EXEC SQL SELECT NAME INTO :FR-B FROM CUST WHERE N = :N
           END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           DISPLAY FR-B.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           EXEC SQL COMMIT END-EXEC.
           MOVE 2 TO VR-L.
           EXEC SQL INSERT INTO T VALUES (:VR) END-EXEC.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM USQLA.
