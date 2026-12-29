      * One program with two reports; only the group of R2 has a
      * procedure.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWOR.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1r.txt".
           SELECT F2 ASSIGN TO "f2r.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       FD F2 REPORT IS R2.
       WORKING-STORAGE SECTION.
       01 A PIC 99 VALUE 1.
       01 B PIC 99 VALUE 1.
       REPORT SECTION.
       RD R1
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
       RD R2
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D2 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE B.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DS SECTION.
           USE BEFORE REPORTING D2.
       DP.
           MOVE 7 TO B.
       END DECLARATIVES.
       MS SECTION.
       M1.
           OPEN OUTPUT F1 F2.
           INITIATE R1 R2.
           GENERATE D1.
           GENERATE D2.
           TERMINATE R1 R2.
           CLOSE F1 F2.
           STOP RUN.
