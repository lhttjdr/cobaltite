       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE56.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PROBE WITH DEBUGGING MODE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(3) VALUE 0.
       01  C PIC X(30) VALUE SPACES.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DEBUG-SECTION SECTION.
           USE FOR DEBUGGING ON FIRST-PARAGRAPH.
       DEBUG-PARAGRAPH.
           ADD 1 TO N.
           IF N = 2
               MOVE DEBUG-CONTENTS TO C.
       END DECLARATIVES.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           PERFORM FIRST-PARAGRAPH THRU SECOND-PARAGRAPH 2 TIMES.
           IF N = 0
               DISPLAY 'NOT MEASURED, DEBUGGING IS SWITCHED OFF'
           ELSE IF C = 'PERFORM LOOP'
               DISPLAY 'RULE run.debug-item cause'
           ELSE IF C = 'FALL THROUGH'
               DISPLAY 'RULE run.debug-item last-statement'
           ELSE
               DISPLAY 'RULE run.debug-item other'.
           STOP RUN.
       FIRST-PARAGRAPH.
           EXIT.
       SECOND-PARAGRAPH.
           EXIT.
