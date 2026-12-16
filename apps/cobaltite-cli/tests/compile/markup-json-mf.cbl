      * JSON GENERATE and JSON PARSE by the rules of Micro Focus, as in
      * the tests of the interpreter (crates/cobaltite-interp/tests/
      * micro_focus.rs): a table, COMP-5, BOOLEAN, SUPPRESS, and the
      * codes of Micro Focus, 105 for true without CONVERTING and
      * JSON-STATUS 2 for what SUPPRESS leaves out.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GRP.
          05 Ac-No PIC X(6) VALUE 'SX1234'.
          05 Stuff PIC S99V9 OCCURS 2.
          05 Amt PIC 9(3) COMP-5 VALUE 42.
          05 Flag PIC X VALUE 'Y'.
             88 IS-ON VALUE 'Y' FALSE 'N'.
       01 D PIC X(200).
       01 I PIC 9(5).
       01 J PIC 9(5).
       01 S PIC X(9).
       PROCEDURE DIVISION.
       MAIN.
           MOVE 7.8 TO Stuff(1)
           MOVE -9 TO Stuff(2)
           JSON GENERATE D FROM GRP COUNT I
           DISPLAY D(1:I)
           JSON GENERATE D FROM GRP COUNT I
               CONVERTING Flag TO JSON BOOLEAN USING IS-ON
           DISPLAY D(1:I)
           JSON GENERATE S FROM GRP COUNT I
               ON EXCEPTION MOVE JSON-CODE TO J DISPLAY 'no ' J
               NOT ON EXCEPTION DISPLAY 'yes'
           END-JSON
           DISPLAY S '|' I
           MOVE '{"grp":{"X":1,"AC-NO":"AB","Flag":true}}' TO D
           JSON PARSE D INTO GRP END-JSON
           MOVE JSON-CODE TO I
           MOVE JSON-STATUS TO J
           DISPLAY I ' ' J ' ' Ac-No
           MOVE '{"GRP":{"Ac-No":"CD","Stuff":[1.5,2],"Amt":7,'
             TO D
           MOVE '"Flag":false}}' TO D(46:)
           JSON PARSE D INTO GRP SUPPRESS Amt
               CONVERTING Flag FROM JSON BOOLEAN USING IS-ON
           END-JSON
           MOVE JSON-CODE TO I
           MOVE JSON-STATUS TO J
           DISPLAY I ' ' J ' ' Ac-No Flag Amt ' ' Stuff(1) Stuff(2)
           STOP RUN.
