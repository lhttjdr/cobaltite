       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUS1.
      * A FILE STATUS which is a parameter; and STOP with a literal. The
      * last call is without the parameter: the OPEN is done, and the
      * run ends when the status is to be put there.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FS PIC XX VALUE "<>".
       01 SHORT PIC X VALUE "<".
       PROCEDURE DIVISION.
           CALL "SUB" USING FS
           DISPLAY "STATUS " FS
           STOP "WAITING FOR A LINE"
           STOP "AND ANOTHER"
           DISPLAY "GOES ON"
           CALL "SUB" USING SHORT
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM STATUS1.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "sub.dat"
               ORGANIZATION LINE SEQUENTIAL
               FILE STATUS IS LS.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       LINKAGE SECTION.
       01 LS PIC XX.
       PROCEDURE DIVISION USING LS.
           OPEN OUTPUT F
           DISPLAY "OPENED " LS
           CLOSE F
           OPEN INPUT F
           READ F
           DISPLAY "READ " LS
           CLOSE F
           GOBACK.
       END PROGRAM SUB.
