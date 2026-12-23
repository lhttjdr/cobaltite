       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAROWNL.
      * Pro*COBOL: CALL "SQLROWIDGET" for the default runtime context
      * with the figurative constant NULL, as the guide shows it
      * (Programmer's Guide 10.2, 4-27), which cobc 3.2 passes as a
      * null address. MY-ROWID has no VALUE: it starts null.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 MY-ROWID SQL-ROWID.
       01 K PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           EXEC SQL ALLOCATE :MY-ROWID END-EXEC.
           EXEC SQL INSERT INTO T VALUES (:K) END-EXEC.
           CALL "SQLROWIDGET" USING NULL MY-ROWID.
           EXEC SQL UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID
           END-EXEC.
           IF SQLCODE = 0 DISPLAY "UPDATED"
           ELSE DISPLAY "UPDATE SQLCODE " SQLCODE END-IF.
           STOP RUN.
