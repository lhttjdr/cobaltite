      * The length of a part of an item after RETURNING and GIVING of a
      * CALL is only known when the program is executed. It counts as
      * before the CALL, as where the part starts does, whatever the
      * program does to both (ANSI X3.23-1985, 4.3.8, page IV-18), and
      * has to be that of what is given back (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTLEN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 G.
          05 E PIC X(6) OCCURS 3.
       01 I PIC 9 VALUE 2.
       01 J PIC 9 VALUE 3.
       01 N PIC 9 VALUE 4.
       01 NAM PIC X(8) VALUE "GIVEPART".
       PROCEDURE DIVISION.
           CALL "HEADPART" USING J N RETURNING T(J:N).
           DISPLAY T " " J N.
           MOVE ALL "-" TO T MOVE 2 TO J MOVE 4 TO N.
           CALL "GIVEPART" USING J N GIVING T(J:N).
           DISPLAY T " " J N.
           MOVE ALL "-" TO T MOVE 5 TO J.
           CALL "GIVEPART" USING J N GIVING T(J:).
           DISPLAY T " " J N.
           MOVE ALL "-" TO T MOVE 4 TO J MOVE 3 TO N.
           CALL NAM USING J N GIVING T(J - 1:N + 1).
           DISPLAY T " " J N.
           MOVE ALL "-" TO G MOVE 3 TO J MOVE 4 TO N.
           CALL "GIVEPART" USING J N GIVING INTO E(I)(J:N).
           DISPLAY G " " J N.
           MOVE ALL "-" TO T MOVE 0 TO N.
           CALL "NOWHERE" GIVING T(J:N)
               ON EXCEPTION DISPLAY "NONE"
           END-CALL.
           DISPLAY T.
           STOP RUN.
       END PROGRAM PARTLEN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HEADPART.
       DATA DIVISION.
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       01 LV PIC X(4).
       PROCEDURE DIVISION USING JX NX RETURNING LV.
           DISPLAY "CALLED".
           MOVE 1 TO JX.
           MOVE 2 TO NX.
           MOVE "wxyz" TO LV.
           GOBACK.
       END PROGRAM HEADPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       PROCEDURE DIVISION USING JX NX.
           DISPLAY "CALLED".
           MOVE 1 TO JX.
           MOVE 2 TO NX.
           GOBACK GIVING K.
       END PROGRAM GIVEPART.
