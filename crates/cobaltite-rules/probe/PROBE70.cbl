       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE70.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  S PIC X(3) VALUE '3,4'.
       01  I PIC 9 VALUE 2.
       01  T VALUE '0000'.
           02 C PIC X OCCURS 4.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           UNSTRING S DELIMITED BY ',' INTO I C(I)
           IF T = '0400'
               DISPLAY 'RULE run.string-subscripts once'
           ELSE IF T = '0040'
               DISPLAY 'RULE run.string-subscripts in-turn'
           ELSE
               DISPLAY 'RULE run.string-subscripts other'.
           STOP RUN.
