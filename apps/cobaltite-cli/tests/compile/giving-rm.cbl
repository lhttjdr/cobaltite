      * RM/COBOL: GIVING of CALL and of the header is one more argument
      * BY REFERENCE after those of USING (LRM pp. 189-191, 283).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(3) VALUE 5.
       01 G PIC 9(3) VALUE 111.
       01 NAME PIC X(8) VALUE "SUB".
       PROCEDURE DIVISION.
           CALL "SUB" USING A GIVING G.
           DISPLAY "G " G.
           CALL NAME USING A RETURNING G.
           DISPLAY "G " G.
      * Without GIVING in the CALL, Y of SUB is not there.
           CALL "SUB" USING A.
           DISPLAY "G " G.
      * Without GIVING in the header, G is not changed.
           CALL "NOGIVE" USING A GIVING G.
           DISPLAY "G " G.
           CALL "FIRST" USING A GIVING G.
           DISPLAY "G " G.
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC 9(3).
       01 Y PIC 9(3).
       PROCEDURE DIVISION USING X GIVING Y.
           IF ADDRESS OF Y = NULL
               DISPLAY "NO Y"
           ELSE
               ADD X TO Y.
           EXIT PROGRAM.
       END PROGRAM SUB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOGIVE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC 9(3).
       PROCEDURE DIVISION USING X.
           MOVE 9 TO X.
           EXIT PROGRAM.
       END PROGRAM NOGIVE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRST.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC 9(3).
       01 Y PIC 9(3).
       PROCEDURE DIVISION GIVING Y USING X.
           MULTIPLY X BY 100 GIVING Y.
           EXIT PROGRAM.
       END PROGRAM FIRST.
