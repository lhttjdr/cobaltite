      * A subscript out of range beside a group BY REFERENCE whose
      * OCCURS DEPENDING ON is above its maximum: the number is not
      * looked at, the run ends for the subscript
      * (ANSI X3.23-1985 IV-18, HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 T.
          05 E PIC X(4) OCCURS 3 VALUE "abcd".
       01 G.
          05 H PIC X VALUE "h".
          05 Q PIC X(4) OCCURS 1 TO 3 DEPENDING ON I.
       PROCEDURE DIVISION.
           CALL "ARGSUB" USING G E(I).
           MOVE 4 TO I.
           DISPLAY "BEFORE".
           CALL "ARGSUB" USING G E(I).
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM ARGMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGSUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       01 L PIC X(4).
       PROCEDURE DIVISION USING K L.
           IF K = L DISPLAY "SAME" ELSE DISPLAY "CALLED" END-IF.
           GOBACK.
       END PROGRAM ARGSUB.
