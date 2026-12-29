       IDENTIFICATION DIVISION.
       PROGRAM-ID. ULNNA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "ULNAM" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(4) VALUE "four".
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * The name of the program is in bytes which the shorter record
      * left undefined (Language Reference of 6.4, p. 429; LINK,
      * PROGRAM option, p. 391 of SC34-7402).
           DISPLAY "BEFORE".
           EXEC CICS LINK PROGRAM(R) COMMAREA(W) END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ULNNA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ULNNB.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CB PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "B " CB.
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ULNNB.
