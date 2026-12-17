      * ENTRY of Micro Focus: HRLHLHPDF902 does not tell what happens
      * when control reaches the ENTRY statement from the statement
      * before it, nor do the other pages which were read, so that
      * fails: here in a paragraph which PERFORM executes, after a
      * statement of the same sentence.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "P"
           CALL "E1"
           CALL "P"
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO N
           IF N > 1
               PERFORM A
           END-IF
           DISPLAY "P " N
           GOBACK.
       A.
           DISPLAY "A" ENTRY "E1".
           DISPLAY "E1".
       B.
           DISPLAY "B".
       END PROGRAM P.
