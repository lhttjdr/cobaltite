       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAROWDF.
      * Pro*COBOL: CALL "SQLROWIDGET" for the default runtime context,
      * with 0 BY VALUE, which the guide passes where the compiler
      * does not allow NULL, and OMITTED, which passes the null
      * address of NULL (Programmer's Guide 10.2, 4-27; Micro Focus
      * HRLHLHPDF804).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO.
       01 MY-ROWID SQL-ROWID.
       01 K PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           EXEC SQL ALLOCATE :MY-ROWID END-EXEC.
           EXEC SQL INSERT INTO T VALUES (:K) END-EXEC.
           CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT
                                    BY REFERENCE MY-ROWID.
           EXEC SQL UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID
           END-EXEC.
           IF SQLCODE = 0 DISPLAY "UPDATED"
           ELSE DISPLAY "UPDATE SQLCODE " SQLCODE END-IF.
           EXEC SQL SELECT K INTO :K FROM T WHERE K = 2 END-EXEC.
           CALL "SQLROWIDGET" USING OMITTED MY-ROWID.
           EXEC SQL DELETE FROM T WHERE ROWID = :MY-ROWID END-EXEC.
           IF SQLCODE = 0 DISPLAY "DELETED"
           ELSE DISPLAY "DELETE SQLCODE " SQLCODE END-IF.
           STOP RUN.
