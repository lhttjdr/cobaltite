      * Control literals (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0), X"..." with an odd number of digits
      * (HRLHLHCLANU014F001, message 1080) and < > with a space (fhfsha of Object COBOL 4.1.20).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(8) VALUE C"\ta\"b".
       01 N PIC 9 VALUE 3.
       78 K VALUE LENGTH OF c"\n\\".
       PROCEDURE DIVISION.
           DISPLAY c"\nAfter \t\tnew x\bline\\"
           DISPLAY X '|' K
           DISPLAY 'AB' & x"0" & x"141"
           IF N < > 0 DISPLAY 'ne' END-IF
           IF N < > 3 DISPLAY 'wrong' END-IF
           STOP RUN.
