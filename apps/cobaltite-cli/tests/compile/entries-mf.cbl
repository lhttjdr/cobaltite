      * ENTRY of Micro Focus (HRLHLHPDF902 of Visual COBOL 11.0): a CALL
      * of the name of an entry point goes on at the next executable
      * statement after the ENTRY statement, also after another
      * statement of its sentence and in a paragraph, and from there on
      * as control goes; a CALL of a name in an item finds it too. An
      * entry point can be called only after the program itself, and
      * not after a CANCEL since (HRPGRHPROG03): the last CALL fails.
      * Run, compiled and in Java the same.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAMED PIC X(8).
       PROCEDURE DIVISION.
           CALL "P"
           CALL "E1"
           DISPLAY RETURN-CODE
           CALL "E2"
           MOVE "E1" TO NAMED
           CALL NAMED
           MOVE "E3" TO NAMED
           CALL NAMED
           CALL "P"
           CANCEL "P"
           CALL "E2"
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "P " N
           GOBACK.
       ENTRY "E1".
           ADD 1 TO N
           DISPLAY "E1 " N
           MOVE 7 TO RETURN-CODE
           GOBACK.
       FIRST-PARAGRAPH.
           DISPLAY "NEVER" GOBACK ENTRY "E2".
           DISPLAY "E2 " N.
       SECOND-PARAGRAPH.
           DISPLAY "THEN"
           GOBACK.
       ENTRY "E3".
           DISPLAY "E3".
       END PROGRAM P.
