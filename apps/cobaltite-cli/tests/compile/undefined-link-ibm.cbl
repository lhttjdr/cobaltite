       IDENTIFICATION DIVISION.
       PROGRAM-ID. ULNKA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "ULINK" FILE STATUS IS S.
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
      * LINK passes the COMMAREA as CALL BY REFERENCE passes an item
      * (LINK, COMMAREA option, p. 391 of SC34-7402): the rest of R,
      * which the shorter record left undefined, is used here.
           EXEC CICS LINK PROGRAM('ULNKB') COMMAREA(R) END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ULNKA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ULNKB.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CB PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "B " CB.
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ULNKB.
