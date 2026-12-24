      * Describes the EXTERNAL indexed file without IDXFORMAT and opens
      * it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTIDXB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "EXTIDX.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "AAX" TO R
           WRITE R
           CLOSE F
           DISPLAY "OPENED IN B"
           GOBACK.
       END PROGRAM EXTIDXB.
