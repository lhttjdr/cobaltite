      $SET CHARSET"EBCDIC"
      * LINK and XCTL to programs which only the description tells of,
      * with CHARSET"EBCDIC" (HRCDRHCDIR1T): what they set in the
      * COMMAREA is EBCDIC, as all data; a missing one is PGMIDERR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LINKE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CA.
          05 CT PIC X(4).
          05 CN PIC S9(3).
          05 CP PIC S9(3) COMP-3.
       01 CX REDEFINES CA PIC X(9).
       01 R PIC S9(8) COMP.
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM('ELSEPGM') COMMAREA(CA) END-EXEC
           IF CX = X'C1C24040F0F1D2012D' DISPLAY 'LINKED' END-IF
           DISPLAY CT
           EXEC CICS LINK PROGRAM('GONE') RESP(R) END-EXEC
           IF R = 27 DISPLAY 'PGMIDERR' END-IF
           EXEC CICS XCTL PROGRAM('OTHER') COMMAREA(CA) END-EXEC
           DISPLAY 'not after'.
