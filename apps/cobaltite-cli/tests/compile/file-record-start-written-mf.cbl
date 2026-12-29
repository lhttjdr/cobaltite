      * What a program does not move into the record area is written
      * as it starts, with the byte of DEFAULTBYTE (HRLHLHCPRO01U052).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RECWRIT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "recwrit.dat"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R.
          05 NAME-OF PIC X(4).
          05 REST PIC X(4).
       WORKING-STORAGE SECTION.
       01 W PIC X(8).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABCD" TO NAME-OF.
           WRITE R.
           CLOSE F.
           MOVE ALL "-" TO R.
           OPEN INPUT F.
           READ F INTO W.
           CLOSE F.
           IF W(5:4) = SPACES DISPLAY "SPACES" END-IF.
           IF W(5:4) = LOW-VALUES DISPLAY "LOW" END-IF.
           DISPLAY W(1:4).
           STOP RUN.
