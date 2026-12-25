       IDENTIFICATION DIVISION.
       PROGRAM-ID. KMAIN.
       PROCEDURE DIVISION.
           CALL "KSUB".
           CALL "KSUB".
           STOP RUN.
       END PROGRAM KMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. KSUB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "KEPT" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           IF N = 0
               MOVE 1 TO N
               OPEN OUTPUT F
               MOVE "ABC" TO R
               MOVE 3 TO L
               WRITE R
               CLOSE F
               OPEN INPUT F
               READ F
      * KSUB can go back to KMAIN, whose next CALL forgets all marks,
      * also those of W, which keeps its contents until then: no marks
      * are carried, and the MOVE is the error ("READ statement notes").
               MOVE R TO W
               DISPLAY "NOT HERE"
               CLOSE F
           ELSE
               DISPLAY W "|"
           END-IF.
           GOBACK.
       END PROGRAM KSUB.
