      * ASSIGN TO DISK FROM: the file has the name which is in the
      * item when it is opened (HRLHLHPDF209).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DISKFROM.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO DISK FROM N OF G.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 G.
          05 N PIC X(20) VALUE "first.dat".
       01 H.
          05 N PIC X(20) VALUE "other.dat".
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "second.dat" TO N OF G.
           MOVE "AB" TO R WRITE R.
           CLOSE F.
           OPEN OUTPUT F.
           MOVE "CD" TO R WRITE R.
           CLOSE F.
           MOVE "first.dat" TO N OF G.
           OPEN INPUT F.
           READ F.
           DISPLAY R.
           CLOSE F.
           STOP RUN.
