      * An item two programs below: by its GLOBAL name, and as a
      * parameter of a parameter.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       01 X PIC 9.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           MOVE 1 TO X.
           CALL "MID1".
           CALL "MID2" USING X.
           DISPLAY G X.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MID1.
       PROCEDURE DIVISION.
           CALL "DEEP".
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEEP.
       PROCEDURE DIVISION.
           ADD 1 TO G.
           GOBACK.
       END PROGRAM DEEP.
       END PROGRAM MID1.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MID2.
       DATA DIVISION.
       LINKAGE SECTION.
       01 M PIC 9.
       PROCEDURE DIVISION USING M.
           CALL "LOW" USING M.
           GOBACK.
       END PROGRAM MID2.
       END PROGRAM OUTP.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO L.
           GOBACK.
       END PROGRAM LOW.
