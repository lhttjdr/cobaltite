       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAGLS.
      * Pro*COBOL: CALL "SQLGLS" gives the text of the last statement
      * with the bytes of the source, here X'8790' of Shift_JIS for
      * U+2252, not X'81E0', the code of JA16SJIS (Pro*COBOL
      * Programmer's Guide 10.2, 8-16, 8-17; 12.2, 4-33; Database
      * Globalization Support Guide 19, GUID-372A5104): the same
      * compiled as with run.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 STMT PIC X(80).
       01 STMT-LEN PIC S9(9) COMP VALUE 80.
       01 FC PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL INSERT INTO T VALUES ('áê') END-EXEC.
           CALL "SQLGLS" USING STMT STMT-LEN FC.
           DISPLAY "STMT-LEN " STMT-LEN " FC " FC.
           IF STMT(24:2) = X'8790'
             DISPLAY "SQLGLS WITH X'8790'"
           END-IF.
           MOVE 24 TO STMT-LEN.
           MOVE SPACES TO STMT.
           CALL "SQLGLS" USING STMT STMT-LEN FC.
           DISPLAY "STMT-LEN " STMT-LEN.
           IF STMT(24:2) = SPACES
             DISPLAY "CUT BEFORE A CHARACTER"
           END-IF.
           STOP RUN.
