      * The number of occurrences has to be from integer-1 to integer-2
      * of OCCURS where JSON GENERATE uses the table, also of a table at
      * the end of the group (HRLHLHPDF40F of Enterprise Developer 2.1,
      * general rule 4b).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONRANG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) COMP-5 VALUE 2.
       01 G.
          05 T PIC X OCCURS 2 TO 4 DEPENDING ON N VALUE 't'.
       01 D PIC X(80).
       01 I PIC 9(3).
       PROCEDURE DIVISION.
           JSON GENERATE D FROM G COUNT I
           DISPLAY D(1:I)
           MOVE 1 TO N
           JSON GENERATE D FROM G COUNT I
           DISPLAY 'after'
           STOP RUN.
