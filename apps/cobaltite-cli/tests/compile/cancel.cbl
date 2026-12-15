       IDENTIFICATION DIVISION.
       PROGRAM-ID. CANCELS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME PIC X(8) VALUE "SUB".
       PROCEDURE DIVISION.
           CALL NAME.
           CALL NAME.
           CANCEL NAME.
           CALL NAME.
           CANCEL "SUB".
           CALL "SUB".
           MOVE "NOSUCH" TO NAME.
           CALL NAME ON EXCEPTION DISPLAY "NO NOSUCH"
           END-CALL.
           CANCEL NAME.
           MOVE "ALTERS" TO NAME.
           CALL NAME.
           CALL NAME.
           CANCEL NAME.
           CALL NAME.
           MOVE "WRITES" TO NAME.
           CALL NAME.
           CALL NAME.
           CANCEL "WRITES".
           CALL NAME.
           CALL "OUTER".
           CALL "OUTER".
           CANCEL "OUTER".
           CALL "OUTER".
           MOVE "NOSUCH" TO NAME.
           CALL NAME.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM CANCELS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNTER PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO COUNTER.
           DISPLAY "SUB " COUNTER.
           GOBACK.
       END PROGRAM SUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ALTERS.
       PROCEDURE DIVISION.
       FIRST-ONE.
           GO TO SECOND-ONE.
       SECOND-ONE.
           DISPLAY "ALTERS SECOND".
           ALTER FIRST-ONE TO PROCEED TO THIRD-ONE.
           GOBACK.
       THIRD-ONE.
           DISPLAY "ALTERS THIRD".
           GOBACK.
       END PROGRAM ALTERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WRITES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "written.txt"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(10).
       WORKING-STORAGE SECTION.
       01 TIMES PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO TIMES.
           IF TIMES = 1
               OPEN OUTPUT F
           END-IF.
           MOVE "LINE" TO R.
           MOVE TIMES TO R(6:1).
           WRITE R.
           DISPLAY "WRITES " TIMES.
           GOBACK.
       END PROGRAM WRITES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TIMES PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO TIMES.
           CALL "INNER".
           DISPLAY "OUTER " TIMES.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TIMES PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO TIMES.
           DISPLAY "INNER " TIMES.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
