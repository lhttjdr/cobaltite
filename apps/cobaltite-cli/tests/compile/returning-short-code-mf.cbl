      * RETURN-CODE after a CALL without RETURNING of a program which
      * gives back fewer bytes than the system area: UCA050
      * (HRLHLHPDF907, HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOTAKES.
       PROCEDURE DIVISION.
           DISPLAY "started".
           CALL "GIVES2".
           DISPLAY "past the call".
           STOP RUN.
       END PROGRAM NOTAKES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           GOBACK RETURNING S.
       END PROGRAM GIVES2.
