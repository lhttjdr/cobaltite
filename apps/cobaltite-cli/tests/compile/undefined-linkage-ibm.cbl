       IDENTIFICATION DIVISION.
       PROGRAM-ID. LMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(6).
       PROCEDURE DIVISION.
           CALL "LSUB" USING W.
           DISPLAY W.
           STOP RUN.
       END PROGRAM LMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSUB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "LINKED" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       LINKAGE SECTION.
       01 K PIC X(6).
       PROCEDURE DIVISION USING K.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * No marks are carried into LINKAGE, which is the caller's storage:
      * the MOVE is the error ("READ statement notes" of 6.4).
           MOVE R TO K.
           DISPLAY "NOT HERE".
           GOBACK.
       END PROGRAM LSUB.
