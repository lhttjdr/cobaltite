      * COMP of RM/COBOL: a digit in each byte, and a byte for the sign
      * (User's Guide 12, pp. 461-462); COMP-6 two digits in each byte
      * (Language Reference Manual 12, p. 144). The rules for executing
      * programs which RM/COBOL does not have are those of GnuCOBOL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMPRM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC S9(3)V9 COMP VALUE -12.5.
          05 B PIC 9(2) COMP VALUE 7.
          05 C PIC 9(3) COMP-6 VALUE 123.
          05 E PIC X VALUE "*".
       01 H REDEFINES G PIC X(10).
       PROCEDURE DIVISION.
           DISPLAY H.
           ADD 1 TO A. MOVE 345 TO B. ADD 900 TO C.
           DISPLAY H.
           SUBTRACT 1000 FROM A
               ON SIZE ERROR DISPLAY "SIZE" END-SUBTRACT.
           COMPUTE C = B * 2.
           DISPLAY H.
           IF A NUMERIC AND B NUMERIC AND C NUMERIC DISPLAY "NUM" END-IF.
           MOVE ALL "A" TO H.
           IF A NUMERIC DISPLAY "NUM2" ELSE DISPLAY "NOT2" END-IF.
           STOP RUN.
