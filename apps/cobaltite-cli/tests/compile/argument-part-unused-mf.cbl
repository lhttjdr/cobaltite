      * A reference modification of an argument which the program does
      * not use: the run ends at the CALL (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 W PIC X(4) VALUE "wxyz".
       PROCEDURE DIVISION.
           CALL "ARGSUB" USING W(1:I + 1).
           MOVE 4 TO I.
           DISPLAY "BEFORE".
           CALL "ARGSUB" USING W(1:I + 1).
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM ARGMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGSUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           DISPLAY "CALLED".
           GOBACK.
       END PROGRAM ARGSUB.
