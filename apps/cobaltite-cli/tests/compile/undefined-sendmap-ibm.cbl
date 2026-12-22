       IDENTIFICATION DIVISION.
       PROGRAM-ID. USMAP.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "USMAP" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 MAPO.
          05 FLD PIC X(6).
       01 MAPF.
          05 FILLER PIC X(3).
          05 FO PIC X(3).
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
      * SEND MAP sends the fields of its symbolic map, which the MOVE
      * filled with the bytes which READ left undefined.
           MOVE R(1:3) TO MAPO.
           EXEC CICS SEND MAP('M') FROM(MAPO) END-EXEC.
           DISPLAY "SENT".
      * Only the named fields are sent, not FILLER (dfhp4_sendmap): a
      * FILLER prefix with undefined bytes is not checked.
           MOVE R(4:3) TO MAPF(1:3).
           MOVE "xyz" TO FO.
           EXEC CICS SEND MAP('M') FROM(MAPF) END-EXEC.
           DISPLAY "SENT FILLER".
           MOVE R TO MAPO.
           EXEC CICS SEND MAP('M') FROM(MAPO) END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM USMAP.
