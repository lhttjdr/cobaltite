      * A part is alphanumeric (HRLHLHCLANU045F005): a number
      * which is given back has not its type and usage (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTTYPE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "GIVEBIN" GIVING T(2:4).
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM PARTTYPE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEBIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC S9(9) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY "CALLED".
           GOBACK GIVING K.
       END PROGRAM GIVEBIN.
