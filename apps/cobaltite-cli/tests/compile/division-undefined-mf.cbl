      * CHECKDIV"ANSI", the default of Micro Focus: a division by zero
      * without ON SIZE ERROR goes on "with an undefined result"
      * (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U), so
      * it is refused when it happens, compiled as with run (T0205).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3) VALUE 5.
       01 M PIC 9(3) VALUE 6.
       01 Z PIC 9 VALUE 0.
       01 T PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DIVIDE 1 BY Z GIVING N ON SIZE ERROR DISPLAY "SE" END-DIVIDE
           DIVIDE 7 BY T GIVING N REMAINDER M
           DISPLAY N " " M
           COMPUTE N = 999 + 1
           DISPLAY N
           COMPUTE N = 9 / Z
           DISPLAY "AFTER"
           STOP RUN.
