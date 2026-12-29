       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
      * STRING and UNSTRING evaluate the subscripts and the like of
      * their operands once, before they change anything (IBM Language
      * Reference of 6.4, p. 487 and 498): each case changes one.
      * tests/string_subscripts.rs has what each dialect shows.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  I PIC 9.
       01  R PIC X(8).
       01  RR REDEFINES R.
           02 FILLER PIC X.
           02 J PIC 9.
           02 FILLER PIC X(6).
       01  LETTERS PIC X(4) VALUE "abcd".
       01  A-TABLE REDEFINES LETTERS.
           02 A PIC X OCCURS 4 TIMES.
       01  V.
           02 VE PIC X OCCURS 1 TO 4 TIMES DEPENDING ON J.
       01  T.
           02 C PIC X OCCURS 4 TIMES.
       01  N.
           02 M PIC 99 OCCURS 4 TIMES.
       01  X PIC XX.
       01  S PIC X(7).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE "-2------" TO R
           STRING "33" A(J) DELIMITED BY SIZE INTO R
           DISPLAY "001 " R
           MOVE "-2------" TO R
           STRING "33" DELIMITED BY SIZE "xcxbx" DELIMITED BY A(J)
               INTO R
           DISPLAY "002 " R
           MOVE "-2------" TO R
           STRING "xcxb" DELIMITED BY A(J) "4" DELIMITED BY SIZE
               INTO R
           DISPLAY "003 " R
           MOVE "-2------" TO R
           MOVE "01020904" TO N
           STRING "3" DELIMITED BY SIZE INTO R WITH POINTER M(J)
           DISPLAY "004 " R " " N
           MOVE "-2------" TO R
           STRING "33" LETTERS(J:1) DELIMITED BY SIZE INTO R
           DISPLAY "005 " R
           MOVE "-4------" TO R
           MOVE "abcd" TO V
           MOVE "-2------" TO R
           STRING "33" V DELIMITED BY SIZE INTO R
           DISPLAY "006 " R
           MOVE 2 TO I
           MOVE "0000" TO T
           MOVE "3,4,1,2" TO S
           UNSTRING S DELIMITED BY "," INTO I C(I) C(I)
           DISPLAY "007 " I " " T
           MOVE 2 TO I
           MOVE "0000" TO T
           MOVE "3,xy" TO S
           UNSTRING S DELIMITED BY "," OR SPACE
               INTO I DELIMITER IN C(I) X
           DISPLAY "008 " I " " T " " X
           MOVE 2 TO I
           MOVE "00000000" TO N
           MOVE "3,xy" TO S
           UNSTRING S DELIMITED BY "," OR SPACE
               INTO I COUNT IN M(I) X
           DISPLAY "009 " I " " N " " X
           MOVE 2 TO I
           MOVE "0000" TO T
           MOVE "00000000" TO N
           MOVE "3,xy;" TO S
           UNSTRING S DELIMITED BY "," OR ";"
               INTO I X DELIMITER IN C(I) COUNT IN M(I)
           DISPLAY "010 " I " " T " " N " " X
           MOVE 2 TO I
           MOVE "00010900" TO N
           MOVE "3,xy" TO S
           UNSTRING S DELIMITED BY "," INTO I WITH POINTER M(I)
           DISPLAY "011 " I " " N
           MOVE 2 TO I
           MOVE "00010900" TO N
           MOVE "3,xy" TO S
           UNSTRING S DELIMITED BY "," INTO I TALLYING IN M(I)
           DISPLAY "012 " I " " N
           MOVE 2 TO I
           MOVE "0000" TO T
           MOVE "3,4" TO S
           UNSTRING S DELIMITED BY "," INTO I T(I:1)
           DISPLAY "013 " I " " T
           MOVE 2 TO I
           MOVE "3b4" TO S
           MOVE "0000" TO T
           UNSTRING S DELIMITED BY A(I) INTO I C(1)
           DISPLAY "014 " I " " T
           STOP RUN.
