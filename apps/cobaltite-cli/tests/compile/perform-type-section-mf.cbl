      $SET PERFORM-TYPE"OSVS"
      * The ends of a section and of its last paragraph are
      * separate places (HRCDRHCDIR53): the PERFORM of S2 comes back.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       M SECTION.
       M0.
           PERFORM S2
           DISPLAY "BACK FROM S2"
           STOP RUN.
       M1.
           PERFORM S
           DISPLAY "BACK FROM S"
           STOP RUN.
       S SECTION.
       S1.
           DISPLAY "S1".
       S2.
           ADD 1 TO N
           DISPLAY "S2 " N
           IF N = 1 GO TO M1.
       Z SECTION.
       Z1.
           DISPLAY "Z1".
