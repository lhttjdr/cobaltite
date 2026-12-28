      * The records of one file have the same storage.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RECORDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "RECORDS.DAT".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R1 PIC X(4).
       01 R2 PIC X(4).
       WORKING-STORAGE SECTION.
       01 W PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABCD" TO R1.
           MOVE R2 TO W.
           MOVE "EFGH" TO R2.
           WRITE R1.
           CLOSE F.
           OPEN I-O F.
           READ F.
           MOVE "IJKL" TO R2.
           REWRITE R1.
           CLOSE F.
           STOP RUN.
