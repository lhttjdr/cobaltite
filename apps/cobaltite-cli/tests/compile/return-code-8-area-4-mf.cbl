      $SET RTNCODE-SIZE"8"
      * RTNCODE-SIZE"8" without P64 (HRCDRHCDIR5S): RETURN-CODE has 8
      * bytes, the system area 4, as addresses (HRLHLHPDF804). A
      * program which is called gives its RETURN-CODE back through the
      * area, as a MOVE to COMP-5 of 4 bytes: the high bytes are cut.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(9) COMP-5.
       01 E PIC -9(18).
       PROCEDURE DIVISION.
           CALL "SUB".
           MOVE RETURN-CODE TO E.
           DISPLAY E.
           CALL "SUB" RETURNING R.
           MOVE R TO E.
           DISPLAY E.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       PROCEDURE DIVISION.
           MOVE -5000000000 TO RETURN-CODE.
           GOBACK.
       END PROGRAM SUB.
