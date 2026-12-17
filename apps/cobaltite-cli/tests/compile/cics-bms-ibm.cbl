       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSB.
      * SEND MAP with the macros of the mapset in cics-bms-ibm.bms,
      * which the description names: the screen as BMS builds it.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  M1I.
           02  FILLER      PIC X(12).
           02  NAMEL       PIC S9(4) COMP.
           02  NAMEF       PIC X.
           02  NAMEI       PIC X(5).
           02  TOWNL       PIC S9(4) COMP.
           02  TOWNF       PIC X.
           02  TOWNI       PIC X(5).
           02  CODEG       OCCURS 2.
               03  CODEL   PIC S9(4) COMP.
               03  CODEF   PIC X.
               03  CODEI   PIC X(3).
       01  M1O REDEFINES M1I.
           02  FILLER      PIC X(12).
           02  FILLER      PIC X(2).
           02  NAMEA       PIC X.
           02  NAMEO       PIC X(5).
           02  FILLER      PIC X(2).
           02  TOWNA       PIC X.
           02  TOWNO       PIC X(5).
           02  CODEGO      OCCURS 2.
               03  FILLER  PIC X(2).
               03  CODEA   PIC X.
               03  CODEO   PIC X(3).
       PROCEDURE DIVISION.
           MOVE LOW-VALUES TO M1O
           MOVE 'Bob' TO NAMEO
           MOVE '12' TO CODEO(2)
           EXEC CICS SEND MAP('M1') MAPSET('S') ERASE END-EXEC
           MOVE LOW-VALUES TO M1I
           MOVE -1 TO CODEL(1)
           MOVE 'Ann' TO TOWNO
           EXEC CICS SEND MAP('M1') MAPSET('S') DATAONLY CURSOR
           END-EXEC
           PERFORM 3 TIMES
               EXEC CICS SEND MAP('L') MAPSET('S') MAPONLY ACCUM
               END-EXEC
           END-PERFORM
           EXEC CICS SEND PAGE END-EXEC
           EXEC CICS RETURN END-EXEC.
