      * The receiver of JSON GENERATE in the room of a table for
      * occurrences which it does not have: no page settles whether that
      * room is a part of the group (HRLHLHPDF40F of Enterprise
      * Developer 2.1, UXJ031 of docs/unspecified-behaviour.md).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONROOM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
       01 G.
          05 T PIC X(20) OCCURS 1 TO 4 DEPENDING ON N.
          05 K PIC X.
       01 R REDEFINES G.
          05 PIC X(20).
          05 D PIC X(60).
          05 PIC X.
       PROCEDURE DIVISION.
           MOVE SPACES TO R
           JSON GENERATE D FROM G
           DISPLAY 'after'
           STOP RUN.
