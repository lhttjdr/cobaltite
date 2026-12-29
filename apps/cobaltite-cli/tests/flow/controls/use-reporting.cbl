      * A USE BEFORE REPORTING procedure gives its group what it shows.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BEFORES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "r1.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       WORKING-STORAGE SECTION.
       01 A PIC 99 VALUE 1.
       01 B PIC 99.
       01 C PIC 99.
       REPORT SECTION.
       RD R1
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DS SECTION.
           USE BEFORE REPORTING D1.
       DP.
           MOVE 7 TO B.
           MOVE B TO A.
       END DECLARATIVES.
       MS SECTION.
       M1.
           MOVE 3 TO C.
           DISPLAY C.
           OPEN OUTPUT F1.
           INITIATE R1.
           GENERATE D1.
           TERMINATE R1.
           CLOSE F1.
           STOP RUN.
