      * The word DISK, KEYBOARD or DISPLAY before the name of a file
      * is ignored, also for the organization of the file; data items
      * can be qualified (HRLHLHPDF209).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT DSKLIT ASSIGN TO DISK "a.txt" "b.txt".
           SELECT DSPITEM ASSIGN TO DISPLAY N OF G.
           SELECT DSKDYN ASSIGN TO DYNAMIC DISK W.
           SELECT PLAIN ASSIGN TO N OF H
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD DSKLIT.
       01 R0 PIC X(4).
       FD DSPITEM.
       01 R1 PIC X(4).
       FD DSKDYN.
       01 R2 PIC X(4).
       FD PLAIN.
       01 R3 PIC X(4).
       WORKING-STORAGE SECTION.
       01 W PIC X(20) VALUE "item.txt".
       01 G.
          05 N PIC X(20) VALUE "n.txt".
       01 H.
          05 N PIC X(20) VALUE "h.txt".
       PROCEDURE DIVISION.
           OPEN OUTPUT DSKLIT
           MOVE "AB" TO R0 WRITE R0
           CLOSE DSKLIT
           OPEN OUTPUT DSPITEM
           MOVE "AB" TO R1 WRITE R1
           CLOSE DSPITEM
           OPEN OUTPUT DSKDYN
           MOVE "AB" TO R2 WRITE R2
           CLOSE DSKDYN
           OPEN OUTPUT PLAIN
           MOVE "AB" TO R3 WRITE R3
           CLOSE PLAIN
           DISPLAY "WRITTEN"
           STOP RUN.
