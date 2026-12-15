       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPORT1.
      * The report writer of Micro Focus: pages end with empty lines in
      * place of a form feed. Headings, detail lines with a control break,
      * sums and page breaks.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PRINTED ASSIGN TO "report.txt".
       DATA DIVISION.
       FILE SECTION.
       FD PRINTED REPORT IS SALES.
       WORKING-STORAGE SECTION.
       01 REGION PIC X(4).
       01 AMOUNT PIC 999.
       01 I PIC 99.
       REPORT SECTION.
       RD SALES
           CONTROL IS REGION
           PAGE LIMIT IS 12 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.
       01 TYPE IS PAGE HEADING.
          05 LINE 1.
             10 COLUMN 1 PIC X(5) VALUE "SALES".
             10 COLUMN 20 PIC Z9 SOURCE PAGE-COUNTER.
       01 ONE-SALE TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 3 PIC X(4) SOURCE REGION GROUP INDICATE.
             10 COLUMN 10 PIC ZZ9 SOURCE AMOUNT.
       01 TYPE IS CONTROL FOOTING REGION.
          05 LINE PLUS 1.
             10 COLUMN 3 PIC X(6) VALUE "TOTAL".
             10 TOTAL COLUMN 10 PIC ZZZ9 SUM AMOUNT.
       01 TYPE IS PAGE FOOTING.
          05 LINE 11.
             10 COLUMN 1 PIC X(3) VALUE "END".
       PROCEDURE DIVISION.
           OPEN OUTPUT PRINTED
           INITIATE SALES
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
               IF I < 6 MOVE "EAST" TO REGION ELSE MOVE "WEST" TO REGION
               END-IF
               COMPUTE AMOUNT = I * 7
               GENERATE ONE-SALE
           END-PERFORM
           TERMINATE SALES
           CLOSE PRINTED
           DISPLAY "DONE"
           STOP RUN.
