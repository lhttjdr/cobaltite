      * Items after a table with OCCURS DEPENDING ON in JSON GENERATE,
      * JSON PARSE and XML GENERATE of Micro Focus with NOODOSLIDE, the
      * default: they stay behind the room for all occurrences
      * (HRLHLHPDF40F of Enterprise Developer 2.1), and a table without
      * occurrences is [] (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0).
      * The last number is not in the range of OCCURS (general rule 4b).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONODO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) COMP-5 VALUE 2.
       01 G.
          05 T PIC X OCCURS 1 TO 4 DEPENDING ON N.
          05 K PIC X(2).
          05 S.
             10 P PIC X OCCURS 1 TO 2 DEPENDING ON N.
          05 Z PIC 9(2).
       01 R REDEFINES G PIC X(10).
       01 D PIC X(80).
       01 I PIC 9(3).
       PROCEDURE DIVISION.
           MOVE ALL '.' TO R
           MOVE '{"G":{"Z":42,"T":["a","b"],"K":"kk","S":{"P":["p"]}}}'
             TO D
           JSON PARSE D INTO G END-JSON
           MOVE JSON-STATUS TO I
           DISPLAY I ' ' R
           JSON GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           XML GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE 0 TO N
           JSON GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE 5 TO N
           JSON GENERATE D FROM G COUNT I
           DISPLAY 'GOES ON'
           STOP RUN.
