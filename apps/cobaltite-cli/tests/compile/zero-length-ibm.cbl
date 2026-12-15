       CBL SSRANGE(ZLEN)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ZEROLEN.
      * SSRANGE(ZLEN): reference modification of length 0 is an item of
      * no characters. Its start has to be within the item anyway.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "ABCDE".
       01 L PIC 9 VALUE 0.
       01 Y PIC X(3) VALUE "xyz".
       01 N PIC 9(3) VALUE 7.
       01 S PIC X(6) VALUE ALL "*".
       01 P PIC 9 VALUE 1.
       01 C PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "[" X(2:L) "]"
           MOVE X(2:L) TO Y
           DISPLAY "[" Y "]"
           MOVE "Q" TO X(3:L)
           DISPLAY X
           IF X(1:L) = SPACES DISPLAY "SPACES" END-IF
           IF X(1:L) < "A" DISPLAY "LESS" END-IF
           MOVE X(1:L) TO N
           DISPLAY N
           STRING "AB" X(4:L) "C" DELIMITED BY SIZE INTO S
               WITH POINTER P
           DISPLAY S " " P
           INSPECT X(5:L) TALLYING C FOR ALL "E"
           DISPLAY C
           DISPLAY "[" FUNCTION UPPER-CASE("abc")(2:L) "]"
           MOVE 6 TO P
           DISPLAY X(P:L)
           STOP RUN.
