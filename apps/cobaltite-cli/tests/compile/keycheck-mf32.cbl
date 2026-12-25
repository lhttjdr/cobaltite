      * COBOL 3.2 (ch 26, p. 19 of the System Reference Vol 2,
      * B2433-90046): with isam_open_key_check FALSE, the default, keys
      * are not verified at OPEN: the OPEN of F2, whose key has the same
      * value twice, is refused, compiled as with run (T0527).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEY32.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "KEY32.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K1 FILE STATUS IS S1.
           SELECT F2 ASSIGN TO "KEY32.IDX"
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
