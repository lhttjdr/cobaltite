      * EXTIDXG has the GLOBAL indexed file F, without IDXFORMAT, and
      * does not open it; the program EXTIDXN in it opens it. The file
      * handler configuration file has IDXFORMAT=3, a format which is
      * not done here (HRFLRHEXFH15): the run is refused when it starts,
      * before its first statement; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTIDXG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "EXTIDX.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K.
       DATA DIVISION.
       FILE SECTION.
       FD F IS GLOBAL.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           CALL "EXTIDXN"
           DISPLAY "AFTER"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTIDXN.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "AAX" TO R
           WRITE R
           CLOSE F
           DISPLAY "OPENED IN N"
           GOBACK.
       END PROGRAM EXTIDXN.
       END PROGRAM EXTIDXG.
