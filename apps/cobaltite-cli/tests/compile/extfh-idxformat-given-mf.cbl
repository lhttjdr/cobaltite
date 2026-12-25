      $SET IDXFORMAT"8"
      * IDXFORMAT"8" of the program, which is the same as the default,
      * wins over the IDXFORMAT=3 of the file handler configuration
      * file (HRCDRHCDIR3N, HRFLRHEXFH15): the indexed file is written
      * and read; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTFHGIV.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "EXTFH.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "AAX" TO R
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F NEXT
           DISPLAY R
           CLOSE F
           STOP RUN.
