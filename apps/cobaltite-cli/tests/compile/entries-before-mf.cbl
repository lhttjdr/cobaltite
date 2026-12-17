      * ENTRY of Micro Focus: an entry point can be called only after
      * the program itself was (HRPGRHPROG03), so this CALL fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "E1"
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY "E1".
           DISPLAY "E1"
           GOBACK.
       END PROGRAM P.
