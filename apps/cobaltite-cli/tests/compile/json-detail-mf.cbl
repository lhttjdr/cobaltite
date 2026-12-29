      * JSON PARSE WITH DETAIL of Micro Focus with the point UXJ030
      * at unguaranteed: the sentences of the tables of JSON-STATUS
      * (XFDxownIyb4srCaYz71Jpw) and JSON-CODE
      * (fuBtLnZ~pzGPW_x~V7aQ5g of Visual COBOL 11.0) go to the
      * error output; no page tells where they go.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONDET.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X(2).
          05 T PIC X OCCURS 2.
       01 D PIC X(40).
       PROCEDURE DIVISION.
           MOVE '{"G":{"A":"xyz","B":1,"T":["a"]}}' TO D
           JSON PARSE D INTO G WITH DETAIL END-JSON
           DISPLAY JSON-STATUS
           MOVE '{"G":{"A":true}}' TO D
           JSON PARSE D INTO G WITH DETAIL
             ON EXCEPTION DISPLAY 'exception'
           END-JSON
           STOP RUN.
