       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLIM.
      * A program of transactions: it gets the messages with the I/O
      * PCB, and answers to the terminal and to the alternate PCB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 ISRT PIC X(4) VALUE 'ISRT'.
       01 MSG.
          05 MSG-LL PIC S9(4) COMP.
          05 MSG-ZZ PIC XX.
          05 MSG-TEXT PIC X(10).
       01 OUT1.
          05 OUT-LL PIC S9(4) COMP VALUE 7.
          05 OUT-ZZ PIC XX VALUE LOW-VALUES.
          05 OUT-TEXT PIC X(3).
       LINKAGE SECTION.
       01 IOPCB.
          05 IO-LTERM PIC X(8).
          05 FILLER PIC XX.
          05 IO-ST PIC XX.
          05 IO-DATE PIC S9(7) COMP-3.
          05 IO-TIME PIC S9(7) COMP-3.
          05 IO-SEQ PIC 9(9) COMP.
          05 IO-MOD PIC X(8).
          05 IO-USER PIC X(8).
          05 FILLER PIC X(24).
       01 ALTPCB.
          05 ALT-DEST PIC X(8).
          05 FILLER PIC XX.
          05 ALT-ST PIC XX.
       PROCEDURE DIVISION USING IOPCB ALTPCB.
           PERFORM UNTIL IO-ST = 'QC'
             MOVE SPACES TO MSG
             CALL 'CBLTDLI' USING GU IOPCB MSG
             IF IO-ST = SPACES
               DISPLAY IO-LTERM '|' IO-SEQ '|' IO-USER '|' IO-DATE
                 '|' IO-TIME '|' MSG-TEXT
               PERFORM UNTIL IO-ST NOT = SPACES
                 MOVE SPACES TO MSG
                 CALL 'CBLTDLI' USING GN IOPCB MSG
                 DISPLAY IO-ST '|' MSG-TEXT
               END-PERFORM
               MOVE IO-LTERM(6:1) TO OUT-TEXT(3:1)
               MOVE 'OK' TO OUT-TEXT(1:2)
               CALL 'CBLTDLI' USING ISRT IOPCB OUT1
               MOVE 'LG' TO OUT-TEXT(1:2)
               CALL 'CBLTDLI' USING ISRT ALTPCB OUT1
             END-IF
           END-PERFORM
           GOBACK.
