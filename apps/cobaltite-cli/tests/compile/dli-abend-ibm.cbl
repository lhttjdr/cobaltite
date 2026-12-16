       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLIE.
      * A status which the program does not get ends it. The PCBs come
      * with ENTRY 'DLITCBL'.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1 PIC X(20).
       LINKAGE SECTION.
       01 IOPCB PIC X(64).
       01 PCB PIC X(43).
       PROCEDURE DIVISION.
           ENTRY 'DLITCBL' USING IOPCB PCB
           EXEC DLI GU SEGMENT(CUST) INTO(AREA1) END-EXEC
           DISPLAY DIBSTAT '|' AREA1(1:10)
           EXEC DLI GU SEGMENT(NOSUCH) INTO(AREA1) END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
