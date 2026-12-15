       IDENTIFICATION DIVISION.
       PROGRAM-ID. RCMA.
      * A program at link level 2 is the one whose storage has the
      * COMMAREA of link level 1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1 PIC X(4) VALUE 'abcd'.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X.
       PROCEDURE DIVISION.
           IF EIBCALEN = 0
               DISPLAY 'A again'
               GOBACK
           END-IF
           DISPLAY 'A'
           EXEC CICS LINK PROGRAM('RCMB') COMMAREA(AREA1) END-EXEC
           DISPLAY 'A after B'
           GOBACK.
       END PROGRAM RCMA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. RCMB.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY 'B ' DFHCOMMAREA
           EXEC CICS LINK PROGRAM('RCMA') END-EXEC
           GOBACK.
       END PROGRAM RCMB.
