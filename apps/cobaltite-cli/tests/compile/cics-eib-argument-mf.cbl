       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBAA.
      * The EIB passed by CALL to a program which is not for CICS:
      * what it reads of it has to be known (CICS TS 5.3 APR
      * SC34-7402-00, pp. 38-39), here EIBTRNID without
      * cics.transaction.
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'EIBAB' USING DFHEIBLK
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBAA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBAB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 E.
          05 FILLER PIC X(8).
          05 TR PIC X(4).
       PROCEDURE DIVISION USING E.
           DISPLAY TR
           GOBACK.
       END PROGRAM EIBAB.
