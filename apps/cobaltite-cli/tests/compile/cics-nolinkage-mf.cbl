       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOLKA.
      * CICSECM(LINKAGE=NO): CALL passes the arguments as they are;
      * a program with parameters which CICS enters by LINK is
      * refused (CICS TS 5.3 APG SC34-7401-00, pp. 89, 91;
      * HRCORHCPRE04).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4) VALUE 'in'.
       01 PE POINTER.
       LINKAGE SECTION.
       01 MY-EIB.
          05 FILLER PIC X(8).
          05 MY-TRNID PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ADDRESS EIB(PE) END-EXEC
           SET ADDRESS OF MY-EIB TO PE
           CALL 'NOLKB' USING MY-EIB A
           DISPLAY A
           EXEC CICS LINK PROGRAM('NOLKB') COMMAREA(A) END-EXEC
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM NOLKA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOLKB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHEIBLK.
          05 FILLER PIC X(8).
          05 EIBTRNID PIC X(4).
       01 X PIC X(4).
       PROCEDURE DIVISION USING DFHEIBLK X.
       B1.
           EXEC CICS HANDLE CONDITION ERROR(B9) END-EXEC
           DISPLAY X ' ' EIBTRNID
           MOVE 'done' TO X
           GOBACK.
       B9.
           GOBACK.
       END PROGRAM NOLKB.
