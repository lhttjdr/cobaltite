      * RETURN-CODE without a platform (HRCDRHCDIR5S): 9 digits with a
      * warning, and a value beyond 4 bytes stops the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNTOLD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(10) VALUE "0000000007".
       01 X PIC X(10) VALUE "5000000000".
       01 C PIC X(18).
       PROCEDURE DIVISION.
           MOVE S TO RETURN-CODE.
           DISPLAY "RC " RETURN-CODE.
           MOVE RETURN-CODE TO C.
           DISPLAY C.
           MOVE X TO RETURN-CODE.
           DISPLAY "AFTER".
           STOP RUN.
