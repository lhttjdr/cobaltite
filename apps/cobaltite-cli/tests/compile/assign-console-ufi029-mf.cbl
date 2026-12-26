      * KEYBOARD or DISPLAY before the name of a file: line sequential
      * by prdevc of Server Express 4.0 SP2, ignored by its lhpdf209,
      * the point UFI029, here at unguaranteed.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT KEYLIT ASSIGN TO KEYBOARD "k.txt".
           SELECT DSPITEM ASSIGN TO DISPLAY W
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD KEYLIT.
       01 R0 PIC X(4).
       FD DSPITEM.
       01 R1 PIC X(4).
       WORKING-STORAGE SECTION.
       01 W PIC X(20) VALUE "n.txt".
       PROCEDURE DIVISION.
           OPEN OUTPUT KEYLIT
           MOVE "AB" TO R0 WRITE R0
           CLOSE KEYLIT
           OPEN OUTPUT DSPITEM
           MOVE "AB" TO R1 WRITE R1
           CLOSE DSPITEM
           DISPLAY "WRITTEN"
           STOP RUN.
