       IDENTIFICATION DIVISION.
       PROGRAM-ID. UN5.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO F1.
           SELECT F2 ASSIGN TO F2.
       I-O-CONTROL.
           SAME RECORD AREA FOR F1 F2.
       DATA DIVISION.
       FILE SECTION.
       FD F1 RECORD VARYING FROM 2 TO 8.
       01 R1 PIC XX.
       01 R2 PIC X(8).
       FD F2.
       01 S1 PIC X(8).
       WORKING-STORAGE SECTION.
       01 PT USAGE POINTER.
       LINKAGE SECTION.
       01 L PIC X(8).
       PROCEDURE DIVISION.
           OPEN OUTPUT F1
           MOVE "abcdefgh" TO R2
           WRITE R2
           WRITE R1
           CLOSE F1
           OPEN INPUT F1
           READ F1 END-READ
           READ F1 END-READ
           CALL "SHOW" USING S1
           GOBACK.
       END PROGRAM UN5.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY "[" P "]"
           GOBACK.
       END PROGRAM SHOW.
