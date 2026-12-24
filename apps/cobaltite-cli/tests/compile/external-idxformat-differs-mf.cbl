      * EXTIDXA describes the EXTERNAL indexed file F without
      * IDXFORMAT and opens it; EXTIDXB describes it with IDXFORMAT"3",
      * another format (HRCDRHCDIR3N). No page tells which program's
      * directive an EXTERNAL file is opened with (HRLHLHPDF409): the
      * CALL of EXTIDXB is refused, as other differences in the
      * descriptions of an EXTERNAL file are; compiled as with run.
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
           OPEN OUTPUT F
           MOVE "AAX" TO R
           WRITE R
           CLOSE F
           DISPLAY "BEFORE"
           CALL "EXTIDXB"
           DISPLAY "AFTER"
           STOP RUN.
       END PROGRAM EXTIDXA.
