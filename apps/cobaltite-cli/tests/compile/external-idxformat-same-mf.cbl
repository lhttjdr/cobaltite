      * EXTIDXA describes the EXTERNAL indexed file F without
      * IDXFORMAT, and EXTIDXB with IDXFORMAT"8", which is the same as
      * the default "0" (HRCDRHCDIR3N); without a file handler
      * configuration file the two are the same file, which EXTIDXB
      * opens; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTIDXA.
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
           DISPLAY "BEFORE"
           CALL "EXTIDXB"
           DISPLAY "AFTER"
           STOP RUN.
       END PROGRAM EXTIDXA.
