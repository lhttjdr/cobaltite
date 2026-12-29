      * A literal without a character is one space (message 1010 of
      * Server Express 4.0 SP2, COBCH1178, son1742953227627).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPTYLIT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(3) VALUE "".
       01 V PIC X(3) VALUE ALL "".
       01 T PIC X(5) VALUE "abcab".
       78 K VALUE LENGTH OF "".
       78 L VALUE LENGTH OF c"".
       78 M VALUE "a" & "" & "b".
       PROCEDURE DIVISION.
           DISPLAY "[" "" "|" c"" "|" '' "|" X "|" V "|" M "]"
           MOVE "" TO T(2:1) DISPLAY "[" T "]"
           MOVE c"" TO X
           IF X = "" AND X = SPACES DISPLAY "same" END-IF
           MOVE "abcab" TO T
           INSPECT T REPLACING ALL "b" BY "" DISPLAY "[" T "]"
           MOVE SPACES TO T
           STRING "x" "" "y" DELIMITED BY SIZE INTO T
           DISPLAY "[" T "]"
           DISPLAY K L
           STOP RUN.
