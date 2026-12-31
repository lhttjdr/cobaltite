       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(8) VALUE "ABCDEFGH".
       01 Y PIC X(8) VALUE "12345678".
       PROCEDURE DIVISION.
           CALL "SUB1" USING X Y
           DISPLAY "[" X "][" Y "]"
           CALL "SUB1" USING X X
           DISPLAY "[" X "]"
           GOBACK.
       END PROGRAM PAR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB1.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC X(8).
       01 Q PIC X(8).
       PROCEDURE DIVISION USING P Q.
           MOVE P(1:4) TO Q(2:4)
           GOBACK.
       END PROGRAM SUB1.
