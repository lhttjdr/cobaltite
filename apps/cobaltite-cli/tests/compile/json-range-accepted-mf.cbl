      * With URR060 accepted JSON GENERATE, XML GENERATE and JSON PARSE
      * take a number of occurrences below integer-1 of OCCURS as it is;
      * one above integer-2 ends the run all the same (HRLHLHPDF40F of
      * Enterprise Developer 2.1, general rule 4b).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONACC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) COMP-5 VALUE 1.
       01 G.
          05 T PIC X OCCURS 2 TO 4 DEPENDING ON N VALUE 't'.
          05 K PIC X VALUE 'k'.
       01 H.
          05 U PIC X OCCURS 2 TO 4 DEPENDING ON N VALUE 'u'.
       01 D PIC X(80).
       01 I PIC 9(3).
       PROCEDURE DIVISION.
           JSON GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE 0 TO N
           JSON GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE 1 TO N
           XML GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE '{"G":{"T":["x"]}}' TO D
           JSON PARSE D INTO G
           DISPLAY 'parsed ' T(1) K
           JSON GENERATE D FROM H COUNT I
           DISPLAY D(1:I)
           MOVE 5 TO N
           JSON GENERATE D FROM G COUNT I
           DISPLAY 'NOT HERE'
           STOP RUN.
