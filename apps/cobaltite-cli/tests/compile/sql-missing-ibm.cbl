       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLMISS.
      * The SQLCA is a parameter, which the program is not called with:
      * the run ends only when a statement uses it, after it has put the
      * row into X.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION.
           CALL 'SQLSUB2' USING OMITTED A
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLSUB2.
       DATA DIVISION.
       LINKAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLSTATE PIC X(5).
       01 X PIC X(3).
       PROCEDURE DIVISION USING SQLCA X.
           EXEC SQL SELECT A INTO :X FROM T END-EXEC
           DISPLAY 'NOT HERE'
           GOBACK.
       END PROGRAM SQLSUB2.
       END PROGRAM SQLMISS.
