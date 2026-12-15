       IDENTIFICATION DIVISION.
       PROGRAM-ID. ACCEPTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 L PIC X(20).
       01 N PIC 9(5).
       PROCEDURE DIVISION.
           ACCEPT L.
           DISPLAY "[" L "]".
           ACCEPT N.
           DISPLAY N.
           ACCEPT L FROM SYSIN.
           DISPLAY "[" L "]" WITH NO ADVANCING.
           DISPLAY " ERR" UPON SYSERR.
           DISPLAY " ".
           STOP RUN.
