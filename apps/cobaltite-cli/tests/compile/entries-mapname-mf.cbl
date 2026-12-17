      $SET MAPNAME
      * ENTRY of Micro Focus with MAPNAME (HRCDRHCDIR8X): the names of
      * entry points change as those of programs and of CALL with a
      * literal, cut to 8 characters with each hyphen a 0.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "P"
           CALL "ENTRY0PO"
           CALL "ENTRY-POINT-ONE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY "ENTRY-POINT-ONE".
           DISPLAY "ONE"
           GOBACK.
       END PROGRAM P.
