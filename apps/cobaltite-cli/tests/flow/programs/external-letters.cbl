      * EXTERNAL records whose literals differ by the letters are two:
      * what the called program sets does not come back.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(3) EXTERNAL AS "rec".
       PROCEDURE DIVISION.
           MOVE "abc" TO R.
           CALL "SUB".
           DISPLAY R.
           STOP RUN.
       END PROGRAM LETTER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Q PIC X(3) EXTERNAL AS "REC".
       PROCEDURE DIVISION.
           MOVE "xyz" TO Q.
           DISPLAY Q.
           GOBACK.
       END PROGRAM SUB.
