      $SET CASE
      * With CASE two programs differ only by the letters of their
      * names: the CALL changes its argument by the one written so.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. "LETTERS".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9.
       PROCEDURE DIVISION.
           MOVE 1 TO X.
           CALL "sub" USING X.
           DISPLAY X.
           STOP RUN.
       END PROGRAM "LETTERS".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC 9.
       PROCEDURE DIVISION USING P.
           ADD 1 TO P.
           EXIT PROGRAM.
       END PROGRAM "sub".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. "SUB".
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC 9.
       PROCEDURE DIVISION USING P.
           DISPLAY P.
           EXIT PROGRAM.
       END PROGRAM "SUB".
