      * An item which is not COMP-5: EXIT PROGRAM goes on in the program
      * which runs first, and a CALL gets it (HRLHLHPDF907, HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. USAGEM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(9) COMP VALUE 1.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING B.
           DISPLAY "ON".
           CALL "USAGES" GIVING B.
           MOVE B TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM USAGEM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. USAGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC S9(9) COMP VALUE 258.
       PROCEDURE DIVISION.
           GOBACK GIVING C.
       END PROGRAM USAGES.
