      * The name of a program in an item: SET reads it, and the address
      * which the pointer gets is that of the program.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE PROCEDURE-POINTER.
       01 N PIC X(8).
       PROCEDURE DIVISION.
           MOVE "S" TO N.
           SET P TO ADDRESS OF PROGRAM N.
           CALL P.
           STOP RUN.
       END PROGRAM NAMES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "S".
           GOBACK.
       END PROGRAM S.
