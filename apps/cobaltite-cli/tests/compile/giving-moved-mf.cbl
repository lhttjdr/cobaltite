      * RETURN-CODE after a CALL without GIVING gets what the program
      * gives back as by a MOVE (HRLHLHPDF804, HRLHLHPDF907), whatever
      * the usage of the item is, and as it was left this time.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MOVG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 99.
       01 W PIC X(4) VALUE "MOVA".
       PROCEDURE DIVISION.
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 14
               CALL "MOVA" USING N
               DISPLAY N " " RETURN-CODE
           END-PERFORM.
           MOVE 1 TO N.
           CALL W USING N.
           DISPLAY "W  " RETURN-CODE.
           CALL "MOVB".
           DISPLAY "B  " RETURN-CODE.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM MOVG.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MOVA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(9) COMP VALUE -300.
       01 BX PIC X(4) COMP-X VALUE 301.
       01 D PIC 9(4) VALUE 42.
       01 DS PIC S9(3) SIGN LEADING SEPARATE VALUE -43.
       01 P PIC S9(7) COMP-3 VALUE -1234567.
       01 V PIC S9(7)V99 COMP VALUE 12.99.
       01 X PIC X(4) VALUE "0044".
       01 E PIC X(8) VALUE "99004599".
       01 Z PIC ZZZ9 VALUE "  46".
       01 C5 PIC S9(9) COMP-5 VALUE 47.
       01 T PIC S9(9) COMP OCCURS 3.
       01 F COMP-1 VALUE 12.9.
       01 G.
          05 U PIC X OCCURS 60 INDEXED BY IX.
       01 XD USAGE INDEX.
       LINKAGE SECTION.
       01 N PIC 99.
       PROCEDURE DIVISION USING N.
           MOVE 48 TO T(2).
           SET IX TO 52.
           SET XD TO IX.
           EVALUATE N
               WHEN 1 GOBACK GIVING B
               WHEN 2 GOBACK GIVING BX
               WHEN 3 GOBACK GIVING D
               WHEN 4 GOBACK GIVING DS
               WHEN 5 GOBACK GIVING P
               WHEN 6 GOBACK GIVING V
               WHEN 7 GOBACK GIVING X
               WHEN 8 GOBACK GIVING E(3:4)
               WHEN 9 GOBACK GIVING Z
               WHEN 10 GOBACK GIVING C5
               WHEN 11 GOBACK GIVING T(2)
               WHEN 12 GOBACK GIVING F
               WHEN 13 GOBACK GIVING XD
           END-EVALUATE.
           MOVE 49 TO RETURN-CODE.
           GOBACK.
       END PROGRAM MOVA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MOVB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(9) COMP VALUE 50.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING B.
       END PROGRAM MOVB.
