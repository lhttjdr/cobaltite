      * The element after GIVING ends in an OCCURS DEPENDING ON: its
      * subscript counts as it was before the CALL (ANSI X3.23-1985,
      * 4.3.8, page IV-18), and all its bytes are set, whatever the number
      * of occurrences is: "the maximum length is used"
      * (HRLHLHPDF620S007).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GSUBDEP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T OCCURS 3.
             10 N PIC 9.
             10 C PIC X OCCURS 1 TO 3 DEPENDING ON K.
       01 R REDEFINES G PIC X(12).
       01 K PIC 9.
       01 I PIC 9.
       PROCEDURE DIVISION.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 3 TO K.
           CALL "DEPA" USING I GIVING T(I).
           DISPLAY R " " I.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 1 TO K.
           CALL "DEPA" USING I GIVING T(I).
           DISPLAY R " " I.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 3 TO K.
           CALL "DEPB" USING I K GIVING T(I).
           DISPLAY R " " I K.
           STOP RUN.
       END PROGRAM GSUBDEP.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEPA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(4) VALUE "7abc".
       LINKAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION USING A.
           MOVE 3 TO A.
           GOBACK GIVING V.
       END PROGRAM DEPA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEPB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(4) VALUE "7abc".
       LINKAGE SECTION.
       01 A PIC 9.
       01 B PIC 9.
       PROCEDURE DIVISION USING A B.
           MOVE 3 TO A MOVE 1 TO B.
           GOBACK GIVING V.
       END PROGRAM DEPB.
