       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(8) VALUE "ABCDEFGH".
       01 N PIC S9(8) COMP VALUE 0.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(8).
       PROCEDURE DIVISION.
           ADD 1 TO N
           IF N = 1
              EXEC CICS LINK PROGRAM("LNK") COMMAREA(W) END-EXEC
              DISPLAY "[" W "]"
           ELSE
              MOVE DFHCOMMAREA(3:6) TO W(1:6)
           END-IF
           GOBACK.
