      * EXHIBIT CHANGED which was executed before the CANCEL of its
      * program is the point URR067 (HRLHLHPDF906).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXCANCEL.
       PROCEDURE DIVISION.
           CALL "SHOWS".
           CANCEL "SHOWS".
           CALL "SHOWS".
           DISPLAY "past the statement".
           STOP RUN.
       END PROGRAM EXCANCEL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 7.
       PROCEDURE DIVISION.
           EXHIBIT CHANGED NAMED A.
           GOBACK.
       END PROGRAM SHOWS.
