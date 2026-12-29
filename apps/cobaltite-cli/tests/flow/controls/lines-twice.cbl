      * A GENERATE which prints two lines, once and in a loop.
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
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
          05 LINE PLUS 1.
             10 COLUMN 5 PIC 99 SOURCE A.
       PROCEDURE DIVISION.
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
