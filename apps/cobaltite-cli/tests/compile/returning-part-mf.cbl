      * A part of an item after RETURNING and GIVING of a CALL:
      * reference modification is allowed where an alphanumeric item is
      * (HRLHLHCLANU045F005), and CALL does not say otherwise
      * (HRLHLHPDF804). Only the part is set. Where it starts counts as
      * before the CALL (ANSI X3.23-1985, 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       01 I PIC 9 VALUE 2.
       01 G.
          05 E PIC X(6) OCCURS 3.
       01 H.
          05 H1 PIC X(3) VALUE "123".
          05 H2 PIC X(5) VALUE "45678".
       01 D PIC 9(6) VALUE 111111.
       PROCEDURE DIVISION.
           CALL "HEADPART" USING J RETURNING T(2:4).
           DISPLAY T " " J.
           MOVE ALL "-" TO T MOVE 3 TO J.
           CALL "HEADPART" USING J RETURNING T(J:4).
           DISPLAY T " " J.
           MOVE ALL "-" TO T MOVE 2 TO J.
           CALL "GIVEPART" USING J GIVING T(J:4).
           DISPLAY T " " J.
           MOVE ALL "-" TO T.
           CALL "GIVEPART" USING J GIVING T(5:).
           DISPLAY T.
           MOVE ALL "-" TO G MOVE 3 TO J.
           CALL "GIVETWO" USING I J GIVING INTO E(I)(J:4).
           DISPLAY G " " I J.
           CALL "HEADPART" USING J RETURNING H(3:4).
           DISPLAY H1 " " H2.
           CALL "GIVENUM" GIVING D(2:4).
           DISPLAY D.
           STOP RUN.
       END PROGRAM PARTS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HEADPART.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       01 LV PIC X(4).
       PROCEDURE DIVISION USING N RETURNING LV.
           MOVE 5 TO N.
           MOVE "wxyz" TO LV.
           GOBACK.
       END PROGRAM HEADPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           MOVE 5 TO N.
           GOBACK GIVING K.
       END PROGRAM GIVEPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVETWO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 M PIC 9.
       01 N PIC 9.
       PROCEDURE DIVISION USING M N.
           MOVE 1 TO M MOVE 1 TO N.
           GOBACK GIVING K.
       END PROGRAM GIVETWO.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVENUM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "2345".
       PROCEDURE DIVISION.
           GOBACK GIVING K.
       END PROGRAM GIVENUM.
