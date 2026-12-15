       IDENTIFICATION DIVISION.
       PROGRAM-ID. VARYING.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "DATA.VAR" FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD IS VARYING IN SIZE FROM 2 TO 12 CHARACTERS
               DEPENDING ON L.
       01 R PIC X(12).
       WORKING-STORAGE SECTION.
       01 ST PIC XX.
       01 L PIC 99.
       01 I PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           PERFORM VARYING I FROM 1 BY 3 UNTIL I > 14
               MOVE "ABCDEFGHIJKL" TO R
               MOVE I TO L
               WRITE R
               DISPLAY "WRITE " L " " ST
           END-PERFORM.
           DISPLAY "STATUS " ST.
           CLOSE F.
           OPEN INPUT F.
           PERFORM UNTIL ST(1:1) NOT = "0"
               MOVE SPACES TO R
               READ F AT END DISPLAY "END " ST
               NOT AT END DISPLAY L " " R "| " ST
           END-PERFORM.
           DISPLAY "STATUS " ST.
           CLOSE F.
           OPEN I-O F.
           READ F.
           MOVE "ZZZZ" TO R.
           MOVE 4 TO L.
           REWRITE R.
           DISPLAY "REWRITE " ST.
           DISPLAY "STATUS " ST.
           CLOSE F.
           STOP RUN.
