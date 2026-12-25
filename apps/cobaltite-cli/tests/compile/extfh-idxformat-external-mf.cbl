      * EXTIDXA describes the EXTERNAL indexed file F without
      * IDXFORMAT and does not open it; EXTIDXB describes it with
      * IDXFORMAT"8" and opens it. The file handler configuration file
      * has IDXFORMAT=3 (HRFLRHEXFH15), and no page tells which program's
      * directive an EXTERNAL file is opened with (HRCDRHCDIR3N,
      * HRLHLHPDF409): the run is refused when it starts; compiled as
      * with run.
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
