      * GIVING of Micro Focus with addresses of 8 bytes, as on a 64-bit
      * system: GOBACK GIVING ADDRESS OF puts an address of 8 bytes into
      * the system area, and an item after GIVING has its 8 bytes.
      * A literal BY VALUE has 8 bytes too. RETURN-CODE is set from the
      * area when CALL has no GIVING.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC S9(18) COMP-5.
       01 E PIC -9(4).
       LINKAGE SECTION.
       01 L PIC X(4).
       PROCEDURE DIVISION.
           CALL "GIVEADDR" GIVING ADDRESS OF L.
           DISPLAY L.
           CALL "SUB" USING BY VALUE 0 GIVING D.
           MOVE D TO E.
           DISPLAY E.
           CALL "SUB" USING BY VALUE 1.
           MOVE RETURN-CODE TO E.
           DISPLAY E.
           CALL "SUB" USING BY VALUE 2 GIVING D.
           MOVE D TO E.
           DISPLAY E.
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEADDR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(4) VALUE "abcd".
       PROCEDURE DIVISION.
           GOBACK GIVING ADDRESS OF W.
       END PROGRAM GIVEADDR.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(18) COMP-5 VALUE -6.
       LINKAGE SECTION.
       01 F PIC S9(18) COMP-5.
       PROCEDURE DIVISION USING BY VALUE F.
           IF F = 0
               GOBACK GIVING N
           END-IF.
           IF F = 1
               GOBACK GIVING 42
           END-IF.
           MOVE -17 TO RETURN-CODE.
           GOBACK.
       END PROGRAM SUB.
