       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE19.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(5) VALUE 70000.
       01  M PIC 9(5).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE N TO RETURN-CODE.
           MOVE RETURN-CODE TO M.
           MOVE 0 TO RETURN-CODE.
           IF M = 70000
               DISPLAY 'RULE run.return-code s9(9)-comp-5'
           ELSE IF M = 0
               DISPLAY 'RULE run.return-code s9(4)-binary'
           ELSE
               DISPLAY 'RULE run.return-code other'.
           STOP RUN.
