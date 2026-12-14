       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE48.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       OBJECT-COMPUTER.
           ANY-COMPUTER
           PROGRAM COLLATING SEQUENCE IS TURNED.
       SPECIAL-NAMES.
           ALPHABET TURNED IS 'B' 'A'.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           COMPUTE N = FUNCTION ORD('B').
           IF N = 1
               DISPLAY 'RULE run.ord-and-char by-sequence'
           ELSE
               DISPLAY 'RULE run.ord-and-char native'.
           STOP RUN.
