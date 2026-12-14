       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE47.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       OBJECT-COMPUTER.
           ANY-COMPUTER
           PROGRAM COLLATING SEQUENCE IS TURNED.
       SPECIAL-NAMES.
           ALPHABET TURNED IS 'B' 'A'.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           CALL 'PROBE47I'.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE47I.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A PIC X VALUE 'A'.
       01  B PIC X VALUE 'B'.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF A < B
               DISPLAY 'RULE run.collating-sequence own'
           ELSE
               DISPLAY 'RULE run.collating-sequence inherited'.
           EXIT PROGRAM.
       END PROGRAM PROBE47I.
       END PROGRAM PROBE47.
