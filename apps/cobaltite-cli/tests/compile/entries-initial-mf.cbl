      * ENTRY of Micro Focus: an initial program starts in its initial
      * state each time it is called (HRLHLHCPRO01U042), as after a
      * CANCEL, so its entry points cannot be called after it came back
      * (HRPGRHPROG03): the CALL of E1 fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "P"
           CALL "E1"
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P IS INITIAL.
       PROCEDURE DIVISION.
           DISPLAY "P"
           GOBACK.
       ENTRY "E1".
           DISPLAY "E1"
           GOBACK.
       END PROGRAM P.
