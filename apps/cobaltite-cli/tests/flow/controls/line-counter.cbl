      * A line is printed at its LINE clause, inside of the entry.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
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
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
       PROCEDURE DIVISION.
           OPEN OUTPUT F1.
           INITIATE R1.
           PERFORM 2 TIMES
               GENERATE D1
           END-PERFORM.
           MOVE LINE-COUNTER TO LC.
           DISPLAY LC.
           TERMINATE R1.
           CLOSE F1.
           STOP RUN.
