      $SET P64
      * P64 on UNIX sets RTNCODE-SIZE"8" (HRCDRHCDIR92, HRCDRHCDIR5S):
      * RETURN-CODE is PIC S9(18) COMP in 8 bytes. A program which is
      * called gives it back through the system area, of 8 bytes with
      * P64 (HRLHLHPDF804). The run ends with RETURN-CODE 5.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(18) COMP-5.
       01 E PIC -9(18).
       PROCEDURE DIVISION.
           MOVE 123456789012345678 TO RETURN-CODE.
           ADD 1 TO RETURN-CODE.
           MOVE RETURN-CODE TO E.
           DISPLAY E.
           CALL "SUB".
           MOVE RETURN-CODE TO E.
           DISPLAY E.
           CALL "SUB" RETURNING R.
           MOVE R TO E.
           DISPLAY E.
           MOVE 5 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       PROCEDURE DIVISION.
           MOVE -5000000000 TO RETURN-CODE.
           GOBACK.
       END PROGRAM SUB.
