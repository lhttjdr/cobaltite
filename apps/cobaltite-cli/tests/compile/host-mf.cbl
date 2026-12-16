      $SET BYTE-MODE-MOVE NODYNAM MAPNAME ZWB SYSPUNCH"80"
      * BYTE-MODE-MOVE (HRCDRHCDIR8G): a MOVE to an item which starts
      * within the source moves one byte after the other. NODYNAM
      * (HRCDRHCDIR8O): CANCEL does nothing. MAPNAME (HRCDRHCDIR8X): the
      * names of the outermost programs and of CALL with a literal are
      * those of OS/VS COBOL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
           05 X PIC X(6) VALUE "ABCDEF".
           05 Y PIC X(2) VALUE "YZ".
       PROCEDURE DIVISION.
           MOVE X(1:4) TO X(3:4)
           DISPLAY X
           MOVE X(1:2) TO G(2:5)
           DISPLAY G
           MOVE G(2:7) TO G(1:7)
           DISPLAY G
           CALL "1ST-PROGRAM-OF-ALL"
           CANCEL "AST0PROG"
           CALL "AST0PROG"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. 1ST-PROGRAM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO K
           DISPLAY "CALLED " K
           EXIT PROGRAM.
       END PROGRAM 1ST-PROGRAM.
