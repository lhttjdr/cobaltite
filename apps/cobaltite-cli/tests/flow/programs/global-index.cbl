      * An index-name which only the contained program names.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T GLOBAL VALUE "ABC".
          05 E PIC X OCCURS 3 INDEXED BY IX.
       PROCEDURE DIVISION.
           SET IX TO 1.
           CALL "INNI".
           DISPLAY E(IX).
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNI.
       PROCEDURE DIVISION.
           SET IX UP BY 1.
           GOBACK.
       END PROGRAM INNI.
       END PROGRAM OUTI.
