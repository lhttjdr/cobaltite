      * Enterprise COBOL 6.4 Language Reference, p. 165.
      * A call of a recursive program keeps its LOCAL-STORAGE and its
      * parameter after the call inside it came back, also as a program
      * in it sees them.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 3.
       PROCEDURE DIVISION.
           CALL "DOWN" USING N
           DISPLAY "N " N
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DOWN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC 9(2) VALUE 0 GLOBAL.
       LOCAL-STORAGE SECTION.
       01 M PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 K PIC 9 GLOBAL.
       PROCEDURE DIVISION USING K.
           IF K > 0
               COMPUTE M = K - 1
               CALL "DOWN" USING M
           END-IF
           CALL "INNER"
           DISPLAY "BACK " K " " M " " C
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           ADD 1 TO C
           DISPLAY "INNER " K " " C
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM DOWN.
