      $SET FILETYPE"0"
      * FILETYPE"0" sets IDXFORMAT"0" at once (HRCDRHCDIR37), which
      * wins over the IDXFORMAT=3 of the file handler configuration
      * file (HRFLRHEXFH15) as IDXFORMAT"0" given does: the indexed
      * file is written and read; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FT0EXTF.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "FTYPE0.IDX"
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
