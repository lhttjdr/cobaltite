      * Which of its ends a program comes to is only known when it
      * comes back: the item given back has another size than that
      * after RETURNING (HRLHLHPDF907, HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY "started".
           CALL "GIVES3" RETURNING A.
           DISPLAY "past the call".
           STOP RUN.
       END PROGRAM SIZES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           IF S = "ab" GOBACK RETURNING S.
           GOBACK RETURNING 1.
       END PROGRAM GIVES3.
