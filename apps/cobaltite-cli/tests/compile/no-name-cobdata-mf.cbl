      * An item of ASSIGN which was never set names no file, also with
      * COBDATA (HRENRHENVV01), whose folder is not opened in its
      * place: OPEN ends the run (BKFHFHNAMES005), with FILE STATUS
      * too, compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NONAME.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO FILE-NAME FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 FILE-NAME PIC X(20).
       01 S PIC XX.
       PROCEDURE DIVISION.
           DISPLAY "before"
           OPEN OUTPUT F
           DISPLAY "after " S
           STOP RUN.
