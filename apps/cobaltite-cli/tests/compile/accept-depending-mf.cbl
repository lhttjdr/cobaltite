       IDENTIFICATION DIVISION.
       PROGRAM-ID. ACCEPTG.
      * ACCEPT from the console and from COMMAND-LINE sets the greatest
      * length of a group with the number of occurrences in it: a
      * receiving item (HRLHLHPDF40F).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B.
          03 G.
             05 N PIC 9.
             05 E PIC X OCCURS 1 TO 5 DEPENDING ON N.
       PROCEDURE DIVISION.
           MOVE "5zzzzz" TO G.
           MOVE 2 TO N.
           ACCEPT G.
           MOVE 5 TO N.
           DISPLAY "[" G "]".
           MOVE "5zzzzz" TO G.
           MOVE 2 TO N.
           ACCEPT G FROM COMMAND-LINE.
           MOVE 5 TO N.
           DISPLAY "[" G "]".
           STOP RUN.
