       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(8) VALUE "ABCDEFGH".
       LINKAGE SECTION.
       01 L PIC X(8).
       01 M PIC X(8).
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO ADDRESS OF W
           SET ADDRESS OF M TO ADDRESS OF W
           MOVE L(1:2) TO M(3:2)
           DISPLAY "[" W "]"
           MOVE L(1:6) TO M(3:6)
           DISPLAY "[" W "]"
           GOBACK.
