       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE62.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  X PIC X(3) VALUE '1:2'.
       01  N REDEFINES X PIC 9(3).
       01  Y PIC X(3) VALUE '12}'.
       01  S REDEFINES Y PIC S9(3).
       01  M PIC S9(4) VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           DISPLAY 'RULE run.invalid-zoned started'.
           COMPUTE M = N + S.
           IF M = 69
               DISPLAY 'RULE run.invalid-zoned low-four-bits'
           ELSE
               DISPLAY 'RULE run.invalid-zoned other'.
           STOP RUN.
