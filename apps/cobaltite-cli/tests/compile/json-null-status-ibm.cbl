      * JSON-STATUS after a null for an item with INDICATING: no page
      * tells it (UXJ033; JSON PARSE in the Language Reference
      * of Enterprise COBOL 6.4, p. 386). The statement
      * runs, and the program ends where it reads the register.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONSTI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X.
          05 N PIC X.
       01 D PIC X(40).
       PROCEDURE DIVISION.
           MOVE 'a-' TO G
           MOVE '{"G":{"A":null}}' TO D
           JSON PARSE D INTO G
             INDICATING A NULL 'Y' AND 'N' IN N
           END-JSON
           DISPLAY 'parsed ' G
           DISPLAY 'status ' JSON-STATUS
           DISPLAY 'GOES ON'
           STOP RUN.
