      * Parameterized sections of Visual COBOL 9.0 (GUID-5F718DAC):
      * a section which performs itself, BY REFERENCE and BY CONTENT,
      * a default, DECLARE, and sections as functions.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N1 BINARY-LONG VALUE 2.
       01 R1 BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN SECTION.
           DISPLAY FIB(15)
           PERFORM FIB(7) RETURNING R1
           DISPLAY R1
           PERFORM SETIT(REFERENCE N1)
           DISPLAY N1
           PERFORM SETIT(CONTENT N1)
           DISPLAY N1
           DECLARE D1 AS BINARY-LONG = PLUS(3) + PLUS()
           DISPLAY D1
           GOBACK.
       FIB SECTION (N AS BINARY-LONG) RETURNING R AS BINARY-LONG.
           DECLARE K AS BINARY-LONG = N
           IF N < 2
               MOVE N TO R
               EXIT SECTION
           END-IF
           COMPUTE R = FIB(N - 1) + FIB(N - 2)
           IF K NOT = N
               DISPLAY "CHANGED"
           END-IF.
       SETIT SECTION (REFERENCE I AS BINARY-LONG).
           ADD 40 TO I.
       PLUS SECTION (P AS BINARY-LONG = 10)
               RETURNING Q AS BINARY-LONG.
           COMPUTE Q = P + 1.
