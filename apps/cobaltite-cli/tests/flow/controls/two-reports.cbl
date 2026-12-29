      * Two reports whose DETAIL shows the same item; the control of
      * each is an item of its own.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPORT2.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "r1.txt".
           SELECT F2 ASSIGN TO "r2.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       FD F2 REPORT IS R2.
       WORKING-STORAGE SECTION.
       01 A PIC 99.
       01 C1 PIC 9.
       01 C2 PIC 9.
       01 SEEN PIC 9 VALUE 0.
       REPORT SECTION.
       RD R1
           CONTROL IS C1
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D1 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
       01 TYPE IS CONTROL FOOTING C1.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 9 SOURCE C1.
       RD R2
           CONTROL IS C2
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 D2 TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 99 SOURCE A.
       01 FOOT2 TYPE IS CONTROL FOOTING C2.
          05 LINE PLUS 1.
             10 COLUMN 1 PIC 9 SOURCE C2.
       PROCEDURE DIVISION.
       DECLARATIVES.
       BEFORE-FOOT SECTION.
           USE BEFORE REPORTING FOOT2.
       BEFORE-1.
           MOVE 1 TO SEEN.
       END DECLARATIVES.
       MAIN SECTION.
       M1.
           OPEN OUTPUT F1 F2.
           INITIATE R1 R2.
           MOVE 1 TO C1 C2.
           MOVE 7 TO A.
           GENERATE D1.
           GENERATE D2.
           TERMINATE R1.
           TERMINATE R2.
           CLOSE F1 F2.
           STOP RUN.
