       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNSIGNED.
      * Pro*COBOL: "unsigned comp will be treated as a 2 or 4 byte
      * unsigned integer" (readme of 8.0.5, w28.htm), so 65535 and
      * 4294967295 come and go as they are; 8 bytes to the most of a
      * signed INTEGER (G 10.2, 4-5) (T0647).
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
