      * The file handler configuration file which EXTFH names
      * (BKFHFHCNFGU002) has IDXFORMAT=3, a format which is not done
      * here (HRFLRHEXFH15): as the program opens an indexed file, the
      * run is refused when it starts, before its first statement;
      * compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTFHIDX.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S ASSIGN TO "EXTFH.SEQ".
           SELECT F ASSIGN TO "EXTFH.IDX"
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
           DISPLAY "BEFORE"
           OPEN OUTPUT F
           DISPLAY "AFTER"
           STOP RUN.
