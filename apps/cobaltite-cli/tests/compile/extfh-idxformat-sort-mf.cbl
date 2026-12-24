      * IDXFORMAT=3 in the file handler configuration file
      * (HRFLRHEXFH15): SORT USING opens the indexed file, so the run
      * is refused when it starts, as with OPEN; compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTFHSRT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S ASSIGN TO "EXTFH.SEQ".
           SELECT F ASSIGN TO "EXTFH.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K.
           SELECT W ASSIGN TO "SORTWK".
       DATA DIVISION.
       FILE SECTION.
       FD S.
       01 RS PIC XXX.
       FD F.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       SD W.
       01 RW PIC XXX.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           SORT W ON ASCENDING KEY RW USING F GIVING S
           DISPLAY "SORTED"
           STOP RUN.
