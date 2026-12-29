      * A program which calls itself without its parameter: the
      * argument is looked at before the program is found to be
      * called again.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X VALUE "w".
       PROCEDURE DIVISION.
           DISPLAY "A"
           CALL "S"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X.
       PROCEDURE DIVISION USING K.
           DISPLAY "S"
           CALL "S" USING K
           GOBACK.
       END PROGRAM S.
