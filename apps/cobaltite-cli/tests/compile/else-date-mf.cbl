       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
      * An ELSE and a WHEN OTHER without statements do nothing
      * (COBCH1113, HRERRHSERRN6); DATE-COMPILED in a level 78
      * constant is the date of the compilation (HRLHLHPDF40R).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 D VALUE DATE-COMPILED.
       01 N PIC 9(8) VALUE 3.
       PROCEDURE DIVISION.
           IF N = 3 DISPLAY "THEN" ELSE END-IF
           IF N = 4 DISPLAY "NOT" ELSE.
           EVALUATE N WHEN 4 DISPLAY "NOT" WHEN OTHER END-EVALUATE
           MOVE D TO N
           IF N > 20240000 AND N < 99991232 DISPLAY "DATED"
           END-IF
           STOP RUN.
