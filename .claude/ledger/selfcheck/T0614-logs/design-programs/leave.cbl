       IDENTIFICATION DIVISION.
       PROGRAM-ID. LEAVE1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-P.
           PERFORM D. DISPLAY "BACK".
       AGAIN.
           ADD 1 TO N. DISPLAY "N " N.
           IF N < 3 PERFORM D DISPLAY "BACK2".
           IF N = 3 GO TO D.
           STOP RUN.
       D. DISPLAY "D". IF N < 2 GO TO AGAIN.
       E. DISPLAY "E". STOP RUN.
