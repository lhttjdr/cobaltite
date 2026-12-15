      * GIVING ADDRESS OF of a CALL of Micro Focus sets the address of a
      * record to what GIVING ADDRESS OF of GOBACK put into the system
      * area. BY VALUE with SIZE passes a literal in so many bytes. The
      * item after GIVING needs the type and usage of what was given back,
      * which the last CALL does not have.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(9) BINARY.
       01 R PIC S9(9) COMP-5.
       01 T PIC X(4).
       01 E PIC -9(4).
       LINKAGE SECTION.
       01 L PIC X(4).
       PROCEDURE DIVISION.
           CALL "GIVEADDR" GIVING ADDRESS OF L.
           DISPLAY L.
           CALL "GIVETEXT" USING BY VALUE 1 GIVING INTO T.
           DISPLAY T.
           CALL "GIVETEXT" USING BY VALUE 0 GIVING R.
           MOVE R TO E.
           DISPLAY E.
           CALL "SIZED" USING BY VALUE 300 SIZE 2 -7 SIZE 1.
           CALL "GIVETEXT" USING BY VALUE 1 GIVING B.
           DISPLAY "NOT HERE".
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
       PROGRAM-ID. GIVETEXT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "wxyz".
       LINKAGE SECTION.
       01 F PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING BY VALUE F.
           IF F = 1
               GOBACK GIVING K
           END-IF.
           GOBACK GIVING 9.
       END PROGRAM GIVETEXT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC -9(4).
       LINKAGE SECTION.
       01 X PIC S9(4) COMP-5.
       01 Y PIC S9(2) COMP-5.
       PROCEDURE DIVISION USING BY VALUE X Y.
           MOVE X TO E.
           DISPLAY E.
           MOVE Y TO E.
           DISPLAY E.
           GOBACK.
       END PROGRAM SIZED.
