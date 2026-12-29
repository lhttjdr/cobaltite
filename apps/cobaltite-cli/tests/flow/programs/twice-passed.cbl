      * One item passed for two parameters: what is written by one of them is read by the other (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           CALL "INNER" USING A A.
           DISPLAY A.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       LINKAGE SECTION.
       01 F1 PIC 9.
       01 F2 PIC 9.
       PROCEDURE DIVISION USING F1 F2.
           MOVE 1 TO F1.
           DISPLAY F2.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM TWICE.
