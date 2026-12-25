      $SET DBCS"3"
      * DBSPACE in a later $SET of Micro Focus 2.3, whose page has
      * "$SET: Any" (HRCDRHCDIR2J), compiled as it runs: it counts for
      * what is compiled after that $SET (HHBUCHCOMP08), the VALUE of
      * each data description and the MOVE of each statement. The DBCS
      * space is x"8140" in Shift JIS with DBSPACE, the default, and
      * x"2020" with NODBSPACE, with which a MOVE to a longer
      * alphanumeric item pads with x"20".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC N(2) VALUE N"“ú".
      $SET NODBSPACE
       01 B PIC N(2) VALUE N"“ú".
       01 C PIC N(2).
       01 X6 PIC X(6).
       PROCEDURE DIVISION.
           MOVE N"“ú" TO C
           DISPLAY A "|" B "|" C "|"
           MOVE C TO X6
           DISPLAY X6 "|"
      $SET DBSPACE
           MOVE SPACE TO C
           DISPLAY C "|"
           STOP RUN.
