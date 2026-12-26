       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNSIGN8.
      * As sql-oracle-unsigned-mf.cbl, with one more than the most of a
      * signed INTEGER in 8 bytes, which the readme does not name:
      * refused before anything is shown (T0647).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 U PIC 9(4) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 B PIC 9(18) COMP-5.
       01 SHOWN PIC -(19)9.
       PROCEDURE DIVISION.
           EXEC SQL SELECT A, B, C INTO :U, :W, :B FROM T END-EXEC.
           MOVE U TO SHOWN.
           DISPLAY "U " SHOWN.
           MOVE W TO SHOWN.
           DISPLAY "W " SHOWN.
           MOVE B TO SHOWN.
           DISPLAY "B " SHOWN.
           EXEC SQL INSERT INTO T VALUES (:U, :W, :B) END-EXEC.
           DISPLAY "SENT " SQLCODE.
           STOP RUN.
