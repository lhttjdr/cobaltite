       IDENTIFICATION DIVISION.
       PROGRAM-ID. XPSAMPLE.
      * A comment line in the identification division.
       ENVIRONMENT DIVISION.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-COUNTER   PIC 9(4) VALUE 12.
       01 WS-NAME      PIC X(10) VALUE "KOOPA".
       01 WS-RATE      PIC 9V99 VALUE 3.25.
       PROCEDURE DIVISION.
       MAIN-PARA.
           DISPLAY "HELLO".
      * Comment between statements.
           MOVE 1 TO WS-COUNTER.
           ADD 2 TO WS-COUNTER.
           PERFORM SECOND-PARA.
           SERVICE WS-NAME WITH GUSTO.
           STOP RUN.
       SECOND-PARA.
           MOVE "WORLD" TO WS-NAME
           DISPLAY WS-NAME.
       THIRD-PARA.
           EXIT.
