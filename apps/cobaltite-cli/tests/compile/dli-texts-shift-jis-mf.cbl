       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLISJ.
      * The segments and messages of ims are in the bytes of Shift_JIS,
      * the encoding of the source, as its literals (GUID-12D27CD2):
      * GN gives a segment of 10 bytes, GU finds one by its key as the
      * program has it, with ソ X'835C' and 表 X'955C', compared byte
      * by byte, and the message has LL 14.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 AREA1 PIC X(10).
       01 Q-CUST.
          05 FILLER PIC X(19) VALUE 'CUST    (CUSTNO  = '.
          05 Q-KEY PIC X(4) VALUE '表02'.
          05 FILLER PIC X VALUE ')'.
       01 MSG.
          05 MSG-LL PIC S9(4) COMP.
          05 MSG-ZZ PIC XX.
          05 MSG-TEXT PIC X(10).
       LINKAGE SECTION.
       01 IOPCB.
          05 FILLER PIC X(10).
          05 IO-ST PIC XX.
          05 FILLER PIC X(52).
       01 PCB.
          05 DBD PIC X(8).
          05 LEV PIC XX.
          05 ST PIC XX.
          05 PROC PIC X(4).
          05 FILLER PIC X(4).
          05 SEG PIC X(8).
          05 KFBL PIC 9(9) COMP.
          05 NSENS PIC 9(9) COMP.
          05 KFB PIC X(4).
       PROCEDURE DIVISION USING IOPCB PCB.
           CALL 'CBLTDLI' USING GN PCB AREA1
           IF ST = SPACES AND AREA1 = '表01日本語' DISPLAY 'GN 1' END-IF
           CALL 'CBLTDLI' USING GU PCB AREA1 Q-CUST
           IF ST = SPACES AND AREA1 = '表02ソ表' AND KFB = '表02'
               DISPLAY 'GU 2'
           END-IF
           CALL 'CBLTDLI' USING GU IOPCB MSG
           IF IO-ST = SPACES AND MSG-LL = 14
               AND MSG-TEXT = '日本語ソ表'
               DISPLAY 'MESSAGE 14'
           END-IF
           GOBACK.
