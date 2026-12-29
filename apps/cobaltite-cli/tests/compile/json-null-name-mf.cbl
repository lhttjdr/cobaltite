      * A point of INDICATING which the text reaches (UXJ041,
      * rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0), refused.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONNAM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X OCCURS 2.
          05 N PIC X OCCURS 2.
          05 B PIC X.
       01 D PIC X(60).
       01 K PIC 9(3).
       PROCEDURE DIVISION.
           MOVE '--' TO G(3:2)
           DISPLAY 'before'
           MOVE '{"G":{"A":["x","y"],"N":"q"}}' TO D
           JSON PARSE D INTO G
             INDICATING A NULL 'Y' AND 'N' IN N
           END-JSON
           DISPLAY 'after'
           STOP RUN.
