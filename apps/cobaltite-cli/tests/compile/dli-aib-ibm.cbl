       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLIA.
      * CALL 'AIBTDLI', which finds the PCB by its name and gives its
      * address, and ROLB and CHKP with the I/O PCB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GHU PIC X(4) VALUE 'GHU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 DLET PIC X(4) VALUE 'DLET'.
       01 CHKP PIC X(4) VALUE 'CHKP'.
       01 ROLB PIC X(4) VALUE 'ROLB'.
       01 AREA1 PIC X(20).
       01 Q-CUST.
          05 FILLER PIC X(19) VALUE 'CUST    (CUSTNO  = '.
          05 Q-CUSTNO PIC X(3).
          05 FILLER PIC X VALUE ')'.
       01 AIB.
          05 AIBID PIC X(8) VALUE 'DFSAIB'.
          05 AIBLEN PIC 9(9) COMP VALUE 128.
          05 AIBSFUNC PIC X(8).
          05 AIBRSNM1 PIC X(8).
          05 FILLER PIC X(16).
          05 AIBOALEN PIC 9(9) COMP VALUE 20.
          05 AIBOAUSE PIC 9(9) COMP.
          05 FILLER PIC X(12).
          05 AIBRETRN PIC 9(9) COMP.
          05 AIBREASN PIC 9(9) COMP.
          05 FILLER PIC X(4).
          05 AIBRSA1 USAGE POINTER.
          05 FILLER PIC X(48).
       LINKAGE SECTION.
       01 IOPCB.
          05 FILLER PIC X(10).
          05 IO-ST PIC XX.
          05 FILLER PIC X(52).
       01 PCB.
          05 DBD PIC X(8).
          05 LEV PIC XX.
          05 ST PIC XX.
          05 FILLER PIC X(8).
          05 SEG PIC X(8).
       01 BY-AIB.
          05 AIB-DBD PIC X(8).
          05 AIB-LEV PIC XX.
          05 FILLER PIC X(10).
          05 AIB-SEG PIC X(8).
       PROCEDURE DIVISION USING IOPCB PCB.
           MOVE 'SHOP' TO AIBRSNM1
           CALL 'AIBTDLI' USING GN AIB AREA1
           DISPLAY AIBRETRN '|' AIBOAUSE '|' AREA1(1:10)
           SET ADDRESS OF BY-AIB TO AIBRSA1
           DISPLAY AIB-DBD '|' AIB-LEV '|' AIB-SEG
           MOVE 'OTHER' TO AIBRSNM1
           CALL 'AIBTDLI' USING GN AIB AREA1
           DISPLAY AIBRETRN '|' AIBREASN
           MOVE '001' TO Q-CUSTNO
           CALL 'CBLTDLI' USING GHU PCB AREA1 Q-CUST
           CALL 'CBLTDLI' USING DLET PCB AREA1
           CALL 'CBLTDLI' USING ROLB IOPCB
           CALL 'CBLTDLI' USING GU PCB AREA1 Q-CUST
           DISPLAY ST '|' AREA1(1:10)
           CALL 'CBLTDLI' USING CHKP IOPCB 'CHK2    '
           DISPLAY IO-ST
           CALL 'CBLTDLI' USING GN PCB AREA1
           DISPLAY ST '|' AREA1(1:10)
           GOBACK.
