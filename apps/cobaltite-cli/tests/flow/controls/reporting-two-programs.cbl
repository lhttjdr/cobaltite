      * Two programs which both have a group D1 with a procedure.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTR.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1r.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       WORKING-STORAGE SECTION.
       01 A PIC 99 VALUE 1.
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
           MOVE 7 TO A.
       END DECLARATIVES.
       MS SECTION.
       M1.
           OPEN OUTPUT F1.
           INITIATE R1.
           GENERATE D1.
           TERMINATE R1.
           CLOSE F1.
           CALL "SECONDR".
           STOP RUN.
       END PROGRAM FIRSTR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECONDR.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1r.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F1 REPORT IS R1.
       WORKING-STORAGE SECTION.
       01 A PIC 99 VALUE 1.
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
           MOVE 7 TO A.
       END DECLARATIVES.
       MS SECTION.
       M1.
           OPEN OUTPUT F1.
           INITIATE R1.
           GENERATE D1.
           TERMINATE R1.
           CLOSE F1.
           GOBACK.
       END PROGRAM SECONDR.
