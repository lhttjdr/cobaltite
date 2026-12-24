      * IDXFORMAT=3 in the file handler configuration file
      * (HRFLRHEXFH15) refuses only a run which opens an indexed file:
      * this one declares one but opens only the sequential file, and
      * runs; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTFHNON.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S ASSIGN TO "EXTFHN.SEQ".
           SELECT F ASSIGN TO "EXTFHN.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K.
       DATA DIVISION.
       FILE SECTION.
       FD S.
       01 RS PIC XXX.
       FD F.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT S
           MOVE "SEQ" TO RS
           WRITE RS
           CLOSE S
           OPEN INPUT S
           READ S
           DISPLAY RS
           CLOSE S
           STOP RUN.
