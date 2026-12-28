      * The item after GIVING of the CALL has another type than what
      * comes back (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PTYPE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           CALL "PTYPS" GIVING R.
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM PTYPE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PTYPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC X(8) VALUE "abcdefgh".
       PROCEDURE DIVISION.
           GOBACK GIVING E(1:4).
       END PROGRAM PTYPS.
