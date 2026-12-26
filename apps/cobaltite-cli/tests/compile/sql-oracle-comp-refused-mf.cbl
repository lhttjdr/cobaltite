       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMPREF.
      * As sql-oracle-comp-whole-mf.cbl without a level: the point
      * USQ097 is refused, before anything is shown (T0648).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 H PIC S9(4) COMP.
       01 F PIC S9(9) COMP.
       01 U PIC 9(4) COMP-5.
       01 X PIC X(4).
       01 I PIC S9(4) COMP.
       01 SHOWN PIC -(10)9.
       PROCEDURE DIVISION.
           EXEC SQL SELECT A, B, C, D INTO :H, :F, :X:I, :U FROM T
             END-EXEC.
           MOVE H TO SHOWN.
           DISPLAY "H " SHOWN.
           MOVE F TO SHOWN.
           DISPLAY "F " SHOWN.
           MOVE I TO SHOWN.
           DISPLAY "I " SHOWN " " X.
           MOVE U TO SHOWN.
           DISPLAY "U " SHOWN.
           STOP RUN.
