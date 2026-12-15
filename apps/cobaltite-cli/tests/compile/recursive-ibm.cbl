       IDENTIFICATION DIVISION.
       PROGRAM-ID. RECMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(9) COMP VALUE 5.
       01 R PIC S9(9) COMP.
       01 L PIC S9(9) COMP-5 VALUE 300.
       01 C PIC X VALUE "c".
       01 H PIC 9(4) COMP VALUE 7.
       PROCEDURE DIVISION.
           CALL "FACT" USING BY VALUE N RETURNING R.
           DISPLAY "5! = " R.
           CALL "FACT" USING BY VALUE 6 RETURNING R.
           DISPLAY "6! = " R.
           CALL "BYVAL" USING BY VALUE L C H 12.
           DISPLAY "L " L " C " C " H " H.
           CALL "DEPTH" USING N.
           DISPLAY "N " N " RC " RETURN-CODE.
           STOP RUN.
       END PROGRAM RECMAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. FACT RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CALLS PIC 9(4) VALUE 0.
       LOCAL-STORAGE SECTION.
       01 M PIC S9(9) COMP.
       01 SEEN PIC X(5) VALUE "fresh".
       LINKAGE SECTION.
       01 K PIC S9(9) COMP.
       01 F PIC S9(9) COMP.
       PROCEDURE DIVISION USING BY VALUE K RETURNING F.
           ADD 1 TO CALLS.
           DISPLAY "FACT " K " " SEEN " " CALLS " " F.
           MOVE "used" TO SEEN.
           IF K <= 1
               MOVE 1 TO F
           ELSE
               COMPUTE M = K - 1
               CALL "FACT" USING BY VALUE M RETURNING F
               COMPUTE F = F * K
           END-IF.
           DISPLAY "FACT " K " " SEEN " " M " " F.
           GOBACK.
       END PROGRAM FACT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. BYVAL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 B PIC S9(9) COMP.
       01 X PIC X.
       01 Y PIC 9(4) COMP-5.
       01 Z PIC S9(9) COMP.
       PROCEDURE DIVISION USING BY VALUE B X Y Z.
           DISPLAY "B " B " X " X " Y " Y " Z " Z.
           MOVE 1 TO B Y Z.
           MOVE "x" TO X.
           GOBACK.
       END PROGRAM BYVAL.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEPTH IS RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTAL PIC 9(4) VALUE 0.
       LOCAL-STORAGE SECTION.
       01 MINE PIC S9(9) COMP VALUE 0.
       LINKAGE SECTION.
       01 D PIC S9(9) COMP.
       PROCEDURE DIVISION USING D.
           ADD 1 TO TOTAL.
           IF D > 0
               COMPUTE MINE = D - 1
               CALL "DEPTH" USING MINE
           END-IF.
           DISPLAY "DEPTH " D " " MINE " " TOTAL.
           ADD 100 TO D.
           MOVE TOTAL TO RETURN-CODE.
           GOBACK.
       END PROGRAM DEPTH.
