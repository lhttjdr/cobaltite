       IDENTIFICATION DIVISION.
       PROGRAM-ID. USNTX.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "USNTX" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.
       01 R PIC X(6).
       01 FR.
          05 FR-A PIC X(3).
          05 FR-B PIC X(3).
       01 T.
          05 E PIC XX OCCURS 3.
       01 PR.
          05 PP POINTER.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(4) VALUE "four".
       01 N PIC S9(4) COMP.
       01 MAPO.
          05 FLD PIC X(6).
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(4).
       01 LV PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * SET puts an address into PP, whose bytes are then defined
      * (READQ TS, p. 483 of SC34-7402-00).
           EXEC CICS WRITEQ TS QUEUE('USNT') FROM(W) END-EXEC.
           EXEC CICS READQ TS QUEUE('USNT') SET(PP) LENGTH(N) ITEM(1)
           END-EXEC.
           SET ADDRESS OF LV TO PP.
           DISPLAY LV.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * Exactly the bytes which WRITEQ TS sends are checked (p. 864):
      * with LENGTH they start at the item, or where a subscript or
      * reference modification says, and can go on past it.
      * SEND MAP sends the fields of the symbolic map.
           MOVE R(1:3) TO MAPO.
           EXEC CICS SEND MAP('M') FROM(MAPO) END-EXEC.
           MOVE 3 TO N.
           EXEC CICS WRITEQ TS QUEUE('USNT') FROM(FR-A) LENGTH(N)
           END-EXEC.
           DISPLAY "FR-A".
           MOVE 2 TO N.
           EXEC CICS WRITEQ TS QUEUE('USNT') FROM(R(2:1)) LENGTH(N)
           END-EXEC.
           DISPLAY "R(2:1)".
           MOVE 3 TO N.
           EXEC CICS WRITEQ TS QUEUE('USNT') FROM(E(1)) LENGTH(N)
           END-EXEC.
           DISPLAY "E(1)".
           MOVE 6 TO N.
           EXEC CICS WRITEQ TS QUEUE('USNT') FROM(FR-A) LENGTH(N)
           END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM USNTX.
