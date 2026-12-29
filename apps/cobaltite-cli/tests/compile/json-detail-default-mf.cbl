      * JSON PARSE WITH DETAIL of Micro Focus at the default level: it
      * runs as long as no message is due, and with one the run ends at
      * the statement, as no page tells where the messages go (UXJ030 of
      * docs/unspecified-behaviour.md).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONDEF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X(2).
       01 D PIC X(40).
       PROCEDURE DIVISION.
           MOVE '{"G":{"A":"xy"}}' TO D
           JSON PARSE D INTO G WITH DETAIL END-JSON
           DISPLAY G JSON-STATUS
           MOVE '{"G":{"A":"xyz"}}' TO D
           JSON PARSE D INTO G WITH DETAIL
             ON EXCEPTION DISPLAY 'NO MATCH'
           END-JSON
           DISPLAY 'GOES ON'
           STOP RUN.
