       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLIC.
      * CALL 'CBLTDLI' of a batch program, which gets its PCB with
      * ENTRY 'DLITCBL': with a count first, and with the name in an
      * item. A count which is not that of the rest ends the run.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GHU PIC X(4) VALUE 'GHU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 ISRT PIC X(4) VALUE 'ISRT'.
       01 REPL PIC X(4) VALUE 'REPL'.
       01 DLET PIC X(4) VALUE 'DLET'.
       01 AREA1 PIC X(20).
       01 FOUR PIC S9(9) COMP VALUE 4.
       01 THREE PIC S9(9) COMP-5 VALUE 3.
       01 DLI-NAME PIC X(8) VALUE 'CBLTDLI'.
       01 UNQ-CUST PIC X(9) VALUE 'CUST'.
       01 UNQ-ORDER PIC X(9) VALUE 'ORDER'.
       01 UNQ-NOTE PIC X(9) VALUE 'NOTE'.
       01 Q-CUST.
          05 FILLER PIC X(19) VALUE 'CUST    (CUSTNO  = '.
          05 Q-CUSTNO PIC X(3).
          05 FILLER PIC X VALUE ')'.
       01 Q-ORDER.
          05 FILLER PIC X(19) VALUE 'ORDER   (ORDNO   = '.
          05 Q-ORDNO PIC X(4).
          05 FILLER PIC X VALUE ')'.
       01 D-CUST.
          05 FILLER PIC X(21) VALUE 'CUST    *D(CUSTNO  = '.
          05 D-CUSTNO PIC X(3).
          05 FILLER PIC X VALUE ')'.
       LINKAGE SECTION.
       01 PCB.
          05 DBD PIC X(8).
          05 LEV PIC XX.
          05 ST PIC XX.
          05 PROC PIC X(4).
          05 FILLER PIC X(4).
          05 SEG PIC X(8).
          05 KFBL PIC 9(9) COMP.
          05 NSENS PIC 9(9) COMP.
          05 KFB PIC X(7).
       PROCEDURE DIVISION.
           ENTRY 'DLITCBL' USING PCB.
           DISPLAY DBD '|' LEV '|' ST '|' PROC '|' SEG '|' NSENS
           MOVE '001' TO Q-CUSTNO MOVE '0002' TO Q-ORDNO
           CALL 'CBLTDLI' USING REPL PCB AREA1
           DISPLAY ST
           CALL 'CBLTDLI' USING GHU PCB AREA1 Q-CUST Q-ORDER
           MOVE 'ZZZZ' TO AREA1(5:4)
           CALL 'CBLTDLI' USING REPL PCB AREA1
           DISPLAY ST
           MOVE '002' TO Q-CUSTNO
           CALL 'CBLTDLI' USING GHU PCB AREA1 Q-CUST UNQ-NOTE
           CALL 'CBLTDLI' USING DLET PCB AREA1
           DISPLAY ST
           MOVE '0009XXXX' TO AREA1
           CALL 'CBLTDLI' USING ISRT PCB AREA1 Q-CUST UNQ-ORDER
           DISPLAY ST '|' SEG '|' KFB(1:KFBL)
           MOVE '000NEW    ' TO AREA1
           CALL 'CBLTDLI' USING FOUR ISRT PCB AREA1 UNQ-CUST
           DISPLAY ST
           CALL 'CBLTDLI' USING THREE GU PCB AREA1
           DISPLAY SEG '|' AREA1(1:10)
           PERFORM UNTIL ST = 'GB'
             MOVE SPACES TO AREA1
             CALL DLI-NAME USING GN PCB AREA1
             IF ST NOT = 'GB' DISPLAY SEG '|' AREA1(1:10) END-IF
           END-PERFORM
           MOVE '001' TO D-CUSTNO
           CALL 'CBLTDLI' USING GU PCB AREA1 D-CUST UNQ-ORDER
           DISPLAY ST '|' AREA1(1:18)
           MOVE SPACES TO AREA1
           CALL 'CBLTDLI' USING GN PCB AREA1 'ORDER   *L '
           DISPLAY ST '|' AREA1(1:8)
           CALL 'CBLTDLI' USING GU PCB AREA1 'NOSUCH   '
           DISPLAY ST
           CALL 'CBLTDLI' USING GU PCB AREA1
             'CUST    (CNAME   >=BOB    )'
           DISPLAY ST '|' AREA1(1:10)
           CALL 'CBLTDLI' USING FOUR GU PCB AREA1
           DISPLAY 'not after a wrong count'
           GOBACK.
