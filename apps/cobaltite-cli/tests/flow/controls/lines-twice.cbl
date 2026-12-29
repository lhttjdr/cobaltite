      * A GENERATE which prints two lines, once and in a loop; the first
      * one prints the heading of the page before.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "r1.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       WORKING-STORAGE SECTION.
       01 A PIC 99 VALUE 7.
       01 LC PIC 99.
       REPORT SECTION.
       RD R1
           PAGE LIMIT IS 22 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 19 FOOTING 20.
       01 TYPE IS PAGE HEADING.
          05 LINE 1.
             10 COLUMN 1 PIC X VALUE "H".
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
          05 LINE PLUS 1.
             10 COLUMN 5 PIC 99 SOURCE A.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DS SECTION.
           USE BEFORE REPORTING D1.
       DP.
           MOVE 8 TO A.
       END DECLARATIVES.
       MS SECTION.
       M1.
           OPEN OUTPUT F1.
           INITIATE R1.
           GENERATE D1.
           PERFORM 2 TIMES
               GENERATE D1
           END-PERFORM.
           MOVE LINE-COUNTER TO LC.
           DISPLAY LC.
           TERMINATE R1.
           CLOSE F1.
           STOP RUN.
