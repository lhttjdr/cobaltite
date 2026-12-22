      $SET NOKEYCHECK
      * NOKEYCHECK (HRCDRHCDIR3Z): F1 and F2 describe the same indexed
      * file with other keys. Where they match it is as with KEYCHECK;
      * the OPEN of F2, whose key has the same value twice, which gives
      * 39 with KEYCHECK, is refused, as the page does not tell what I/O
      * which names no key does with such a file; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOKEY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "NOKEY.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K1 FILE STATUS IS S1.
           SELECT F2 ASSIGN TO "NOKEY.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K2 FILE STATUS IS S2.
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1.
          02 K1 PIC XX.
          02 X1 PIC X.
       FD F2.
       01 R2.
          02 X2 PIC XX.
          02 K2 PIC X.
       WORKING-STORAGE SECTION.
       01 S1 PIC XX.
       01 S2 PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F1
           MOVE "AAX" TO R1
           WRITE R1
           MOVE "BBX" TO R1
           WRITE R1
           CLOSE F1
           OPEN INPUT F1
           READ F1 NEXT
           DISPLAY R1 " " S1
           CLOSE F1
           OPEN INPUT F2
           DISPLAY "F2 " S2
           STOP RUN.
