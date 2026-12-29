       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE63.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           COMPUTE N = FUNCTION TEST-NUMVAL-F('1.5-').
           IF N = 0
               DISPLAY 'RULE run.numval-f-sign before-or-after'
           ELSE
               COMPUTE N = FUNCTION TEST-NUMVAL-F('1.5E3')
               IF N = 0
                   DISPLAY 'RULE run.numval-f-sign before'
               ELSE
                   DISPLAY
                       'RULE run.numval-f-sign before-and-in-exponent'.
           STOP RUN.
