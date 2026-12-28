      * An argument BY REFERENCE which the called program reads and
      * writes: in the caller the CALL does.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PASSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION.
           MOVE 1 TO A.
           CALL "INNER" USING A.
           DISPLAY A.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC 9.
       PROCEDURE DIVISION USING P.
           ADD 1 TO P.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM PASSES.
