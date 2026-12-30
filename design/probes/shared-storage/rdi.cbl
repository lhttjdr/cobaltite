       IDENTIFICATION DIVISION.
       PROGRAM-ID. RDI.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO F1.
       DATA DIVISION.
       FILE SECTION.
       FD F1 GLOBAL.
       01 R1 PIC X(8).
       PROCEDURE DIVISION.
           OPEN OUTPUT F1
           MOVE "abcdefgh" TO R1
           WRITE R1
           CLOSE F1
           OPEN INPUT F1
           CALL "RDS" USING R1
           CLOSE F1
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RDS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           READ F1 INTO P(3:4) END-READ
           DISPLAY "[" P "]"
           GOBACK.
       END PROGRAM RDS.
       END PROGRAM RDI.
