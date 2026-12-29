      * The points of INDICATING at unguaranteed (UXJ032, UXJ034,
      * UXJ039 and UXJ041, rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL
      * 11.0): JSON-STATUS has 64 for the null and 8 for the short
      * array, whose missing occurrences are not null, and 2 for the
      * name of the indicator.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONACC.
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
           MOVE 'ab' TO G(1:2)
           MOVE '{"G":{"A":[null],"N":"q","B":"b"}}' TO D
           JSON PARSE D INTO G
             INDICATING A NULL 'Y' AND 'N' IN N
             SUPPRESS N
           END-JSON
           MOVE JSON-STATUS TO K
           DISPLAY G ' ' K
           STOP RUN.
