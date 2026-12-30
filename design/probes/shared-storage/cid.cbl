       IDENTIFICATION DIVISION.
       PROGRAM-ID. CID.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R1.
          05 PT USAGE POINTER.
       01 R2 REDEFINES R1 PIC X(8).
       01 W1 PIC X(8).
       LINKAGE SECTION.
       01 E.
          05 E1 PIC X(8).
       PROCEDURE DIVISION.
           EXEC CICS ADDRESS EIB(PT) END-EXEC
           SET ADDRESS OF E TO PT
           MOVE R2 TO W1
           DISPLAY "ran"
           GOBACK.
