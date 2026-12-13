       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE30.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  P PIC X(8) VALUE 'NOSUCHPG'.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           CALL P
               ON EXCEPTION
                   DISPLAY 'NOT FOUND, WHICH IS RIGHT'
               NOT ON EXCEPTION
                   MOVE 1 TO N
           END-CALL.
           IF N = 1
               DISPLAY 'RULE run.on-exception-after-display of-display'
           ELSE
               DISPLAY 'RULE run.on-exception-after-display of-call'.
           STOP RUN.
