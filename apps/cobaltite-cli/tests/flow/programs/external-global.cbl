      * An EXTERNAL item which the contained program uses by its GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 IS EXTERNAL IS GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO X.
           CALL "INY".
           DISPLAY X.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INY.
       PROCEDURE DIVISION.
           ADD 1 TO X.
           GOBACK.
       END PROGRAM INY.
       END PROGRAM OUTY.
