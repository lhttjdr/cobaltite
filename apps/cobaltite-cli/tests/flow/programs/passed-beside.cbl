      * What is passed is at the same place of its own storage as I, which
      * is of the program around it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTQ.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO I.
           CALL "MIDQ".
           DISPLAY I.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIDQ.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 L PIC 9 VALUE 5.
       01 T.
          05 E PIC S9(9) COMP-5 OCCURS 3.
       PROCEDURE DIVISION.
           CALL "DEEPQ" USING L GIVING E(I).
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEEPQ.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LL PIC 9.
       PROCEDURE DIVISION USING LL.
           ADD 1 TO I.
           DISPLAY LL.
           GOBACK GIVING 7.
       END PROGRAM DEEPQ.
       END PROGRAM MIDQ.
       END PROGRAM OUTQ.
