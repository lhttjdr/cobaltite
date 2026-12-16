      * Concatenation expressions of literals and constants of Micro Focus
      * (HRLHLHCLANU014F006) are one literal, also when compiled.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOINED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 K VALUE "KL".
       01 A PIC X(6).
       PROCEDURE DIVISION.
           DISPLAY "AB" & "CD".
           MOVE "X" & SPACE & "Y" TO A.
           DISPLAY A "|".
           DISPLAY "A" & K & "B".
           DISPLAY QUOTE & "Q" & QUOTE & LOW-VALUE & HIGH-VALUE.
           IF "AB" & "C" = "ABC" DISPLAY "YES".
           STOP RUN.
