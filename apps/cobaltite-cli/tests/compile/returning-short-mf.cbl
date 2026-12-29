      * EXIT PROGRAM and GOBACK RETURNING of an item with as many
      * characters as the value needs (HRLHLHPDF907), taken by one
      * of its size, and an integer by an item of one byte, as in
      * the example HRLHLHEXAM03.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAKES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2).
       01 B PIC X.
       PROCEDURE DIVISION.
           CALL "GIVES" RETURNING A.
           DISPLAY A "<".
           CALL "GIVES" RETURNING A.
           DISPLAY A "<".
           CALL "GIVES1" RETURNING B.
           IF B = X"01" DISPLAY "one".
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM TAKES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           IF S = "cd" EXIT PROGRAM RETURNING S.
           MOVE "cd" TO S.
           GOBACK RETURNING S.
       END PROGRAM GIVES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES1.
       PROCEDURE DIVISION.
           EXIT PROGRAM RETURNING 1.
       END PROGRAM GIVES1.
