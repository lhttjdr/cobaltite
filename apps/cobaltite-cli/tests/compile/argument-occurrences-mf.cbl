      * A group BY REFERENCE with OCCURS DEPENDING ON above its
      * maximum: the program gets its storage, so the number is not
      * looked at (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 G.
          05 H PIC X VALUE "h".
          05 Q PIC X(4) OCCURS 1 TO 3 DEPENDING ON I.
       PROCEDURE DIVISION.
           CALL "ARGSUB" USING G.
           MOVE 4 TO I.
           DISPLAY "BEFORE".
           CALL "ARGSUB" USING G.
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
