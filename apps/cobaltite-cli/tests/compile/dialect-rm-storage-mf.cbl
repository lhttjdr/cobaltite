      * Storage of DIALECT"RM" (GUID-FFB75D4D, sjz1742952238557): words
      * of 2, 4 and 8 bytes, BINARY (n) of n bytes, SYNCHRONIZED on even
      * bytes with a FILLER byte for odd lengths (RM/COBOL Language
      * Reference 12, pp. 139-140, 143), INDEX without the clause too.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X VALUE "a".
          05 B PIC S9(4) BINARY SYNC VALUE -2.
          05 C PIC X(3) SYNC VALUE "ccc".
          05 D PIC S9(5) COMP-3 SYNC RIGHT VALUE 123.
          05 E PIC 9(5) COMP-4 VALUE 258.
          05 F PIC 9(2) BINARY(1) VALUE 95.
          05 H PIC S9(10) COMP-5 SYNC VALUE 1.
          05 I PIC X VALUE "i".
          05 J INDEX.
          05 K PIC 9(4) BINARY(3) VALUE 7.
       01 X REDEFINES G PIC X(35).
       01 T.
          05 R OCCURS 3.
             10 RA PIC X.
             10 RB PIC S9(4) BINARY SYNC.
             10 RC PIC X(2).
       01 TX REDEFINES T PIC X(18).
       PROCEDURE DIVISION.
           DISPLAY LENGTH OF G " " LENGTH OF T.
           IF X(3:2) = X"FFFE" DISPLAY "B" END-IF.
           IF X(5:3) = "ccc" DISPLAY "C" END-IF.
           IF X(10:3) = X"00123C" DISPLAY "D" END-IF.
           IF X(13:4) = X"00000102" DISPLAY "E" END-IF.
           IF X(17:1) = X"5F" DISPLAY "F" END-IF.
           IF X(27:1) = "i" DISPLAY "I" END-IF.
           IF X(33:3) = X"000007" DISPLAY "K" END-IF.
           ADD 1 TO B. ADD 4 TO F. MULTIPLY 70000 BY H. ADD 300 TO K.
           ADD 65536 TO E.
           IF X(3:2) = X"FFFF" DISPLAY "B2" END-IF.
           IF X(17:1) = X"63" DISPLAY "F2" END-IF.
           IF X(13:4) = X"00010102" DISPLAY "E2" END-IF.
           IF X(33:3) = X"000133" DISPLAY "K2" END-IF.
           DISPLAY B " " E " " F " " H " " K.
           IF D = 123 DISPLAY "D2" END-IF.
           MOVE ALL "-" TO TX. MOVE 258 TO RB(3).
           IF TX(15:2) = X"0102" DISPLAY "T" END-IF.
           STOP RUN.
