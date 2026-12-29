      * The remedy of docs/using/compiled.md: with a description of the
      * input which has [cics] the program is executed.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY "A".
           DISPLAY DFHCOMMAREA.
           GOBACK.
       END PROGRAM A.
