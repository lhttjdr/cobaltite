       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S1 ASSIGN TO SORTWK01.
           SELECT I ASSIGN TO "srtin.dat".
           SELECT O ASSIGN TO "k4.dat".
       DATA DIVISION.
       FILE SECTION.
       SD S1.
       01 SR. 02 SK PIC X. 02 SV PIC X(4).
       FD I.
       01 IR PIC X(5).
       FD O.
       01 OR1 PIC X(5).
       WORKING-STORAGE SECTION.
       01 FS PIC XX VALUE "--".
       PROCEDURE DIVISION.
       M.
           SORT S1 ASCENDING KEY SK USING I GIVING O.
           DISPLAY "SORTED".
           STOP RUN.
