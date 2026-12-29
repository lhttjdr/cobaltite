      * SET TO ENTRY of an entry point: by a literal, by a name in an
      * item, of the second one and after a CANCEL and a new CALL. Where
      * the program was not called before, the pointer has the address of
      * the error procedure (HRLHLHPDFC03, HRPGRHPROG03): only a CALL
      * through it ends the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EPMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 EARLY USAGE PROCEDURE-POINTER.
       01 P USAGE PROCEDURE-POINTER.
       01 Q USAGE PROCEDURE-POINTER.
       01 NAMED PIC X(8) VALUE "EPONE".
       PROCEDURE DIVISION.
           SET EARLY TO ENTRY "EPONE"
           CALL "EPSUB"
           SET P TO ENTRY "EPONE"
           SET Q TO ENTRY NAMED
           IF P = Q DISPLAY "SAME" END-IF
           IF P NOT = EARLY DISPLAY "NOT THE EARLY ONE" END-IF
           CALL P
           MOVE "EPTWO" TO NAMED
           SET Q TO ENTRY NAMED
           CALL Q
           SET Q TO ENTRY "EPSUB"
           CALL Q
           CANCEL "EPSUB"
           CALL "EPSUB"
           SET P TO ENTRY "EPONE"
           CALL P
           CALL EARLY
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM EPMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EPSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "SUB " N
           GOBACK.
       ENTRY "EPONE".
           ADD 1 TO N
           DISPLAY "ONE " N
           GOBACK.
       ENTRY "EPTWO".
           ADD 1 TO N
           DISPLAY "TWO " N
           GOBACK.
       END PROGRAM EPSUB.
