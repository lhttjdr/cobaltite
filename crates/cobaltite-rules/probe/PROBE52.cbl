       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE52.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-SECTION SECTION 50.
       MAIN-PARAGRAPH.
           PERFORM SWITCH-SECTION.
           PERFORM SWITCH-SECTION.
           IF N = 2
               DISPLAY 'RULE run.independent-segments initial'
           ELSE IF N = 1
               DISPLAY 'RULE run.independent-segments as-left'
           ELSE
               DISPLAY 'RULE run.independent-segments other'.
           STOP RUN.
       SWITCH-SECTION SECTION 51.
       SWITCH-START.
           GO TO SWITCH-FIRST.
       SWITCH-FIRST.
           ADD 1 TO N.
           ALTER SWITCH-START TO PROCEED TO SWITCH-END.
       SWITCH-END.
           EXIT.
