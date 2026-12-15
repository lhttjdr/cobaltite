       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSD.
      * A program for CICS has to be called with the EIB and DFHCOMMAREA
      * first.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4) VALUE 'abcd'.
       PROCEDURE DIVISION.
           EXEC CICS ENQ RESOURCE(A) END-EXEC
           CALL 'CICSE' USING A
           GOBACK.
       END PROGRAM CICSD.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSE.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CB PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY CB
           GOBACK.
       END PROGRAM CICSE.
