      * Behaviour no manual settles in XML GENERATE of Micro Focus
      * (docs/unspecified-behaviour.md, UXJ004): an element with
      * nothing in it, of which HRLHLHPDFC0G does not tell how it is
      * written. It is decided when the program is lowered, and the
      * compiled program refuses it with the text of the interpreter,
      * also at the level unguaranteed, which has no choice for it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. XMLUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GRP.
          05 Ac-No PIC X(6) VALUE 'SX1234'.
       01 D PIC X(200).
       PROCEDURE DIVISION.
           DISPLAY 'before'
           XML GENERATE D FROM GRP WITH ATTRIBUTES
           DISPLAY 'after'
           STOP RUN.
