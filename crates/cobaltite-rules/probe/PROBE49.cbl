       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE49.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       OBJECT-COMPUTER.
           ANY-COMPUTER
           PROGRAM COLLATING SEQUENCE IS TURNED.
       SPECIAL-NAMES.
           ALPHABET TURNED IS 'B' 'A'.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  T.
           05  E PIC X OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 'BCA' TO T.
           SORT E ON ASCENDING KEY E.
           IF T = 'BAC'
               DISPLAY 'RULE run.sort.tables by-sequence'
           ELSE IF T = 'ABC'
               DISPLAY 'RULE run.sort.tables native'
           ELSE
               DISPLAY 'RULE run.sort.tables other'.
           STOP RUN.
