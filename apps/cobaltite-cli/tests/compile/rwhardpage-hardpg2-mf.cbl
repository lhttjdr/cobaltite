      $SET RWHARDPAGE
      * RWHARDPAGE of Micro Focus (HRCDRHCDIR5T), compiled as it runs:
      * after the last line of a page a form feed in place of the empty
      * lines up to its end; with TERMPAGE, the default, the last page
      * is still filled
      * (HRCDRHCDIR6Y).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HARDPG2.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PRINTED ASSIGN TO "hardpg2.txt".
       DATA DIVISION.
       FILE SECTION.
       FD PRINTED REPORT IS LISTING.
       WORKING-STORAGE SECTION.
       01 I PIC 99.
       REPORT SECTION.
       RD LISTING
           PAGE LIMIT IS 10 LINES
           HEADING 1 FIRST DETAIL 3 LAST DETAIL 7 FOOTING 8.
       01 TYPE IS PAGE HEADING.
          05 LINE 1.
             10 COLUMN 1 PIC X(4) VALUE "HEAD".
             10 COLUMN 10 PIC Z9 SOURCE PAGE-COUNTER.
       01 ONE-LINE TYPE IS DETAIL.
          05 LINE PLUS 1.
             10 COLUMN 3 PIC Z9 SOURCE I.
       01 TYPE IS PAGE FOOTING.
          05 LINE 9.
             10 COLUMN 1 PIC X(3) VALUE "END".
       PROCEDURE DIVISION.
           OPEN OUTPUT PRINTED
           INITIATE LISTING
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
               GENERATE ONE-LINE
           END-PERFORM
           TERMINATE LISTING
           CLOSE PRINTED
           DISPLAY "DONE"
           STOP RUN.
