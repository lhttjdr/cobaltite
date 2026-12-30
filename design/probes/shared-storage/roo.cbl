       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1.dat".
           SELECT F2 ASSIGN TO "f2.dat".
       I-O-CONTROL.
           SAME RECORD AREA FOR F1 F2.
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1 PIC X(4).
       FD F2.
       01 S1 PIC X(80).
       WORKING-STORAGE SECTION.
       01 W1 PIC X(4).
       01 W2 PIC X(8).
       01 W3 REDEFINES W2 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F2
           MOVE ALL "x" TO S1
           CALL "SUB8" USING R1
           CALL "SUB8" USING W3
           CALL "SUB8" USING W1
           GOBACK.
       END PROGRAM ROO.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB8.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY "[" P "]"
           GOBACK.
       END PROGRAM SUB8.
