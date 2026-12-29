      * Without a description of the input nothing is executed: the
      * message is that of the first program, which has no EXEC CICS.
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
