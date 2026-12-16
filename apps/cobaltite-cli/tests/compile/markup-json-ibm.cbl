      * JSON GENERATE and JSON PARSE by the rules of IBM, as in the
      * tests of the interpreter (crates/cobaltite-interp/tests/
      * markup.rs): tables, one with DEPENDING ON and one inside an
      * occurrence which the statement gives, NULL, BOOLEAN and
      * INDICATING, SUPPRESS and NAME, and each JSON-CODE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GRP.
          05 Ac-No PIC AA9999 VALUE 'SX1234'.
          05 MORE.
             10 Stuff PIC S99V9 OCCURS 2.
          05 SSN PIC 999/99/9999 VALUE SPACE.
       01 D PIC X(250).
       01 I PIC 9(5).
       01 S PIC X(9).
       01 A.
          02 B PIC X(9) VALUE 'x'.
       01 NB.
          02 B-data PIC X(10).
          02 B-ind PIC X.
          02 OK PIC X.
             88 IS-OK VALUE 'T' FALSE 'F'.
       01 ACT.
          02 TOP OCCURS 3.
             03 B1 OCCURS 2.
                04 C1.
                   05 M1 PIC 9.
                   05 D1 OCCURS 2.
                      06 N1 PIC 9.
       01 NM PIC 9.
       01 SOME-DATA.
          02 MSG OCCURS 0 TO 5 DEPENDING ON NM.
             04 UID PIC 9999.
             04 TXT PIC X(5).
       01 CA.
          02 CB PIC X(3).
          02 CC PIC 9(2)V9.
          02 CD PIC 9 OCCURS 2.
       01 T PIC X(250).
       PROCEDURE DIVISION.
       MAIN.
           MOVE 7.8 TO Stuff(1)
           MOVE -9 TO Stuff(2)
           JSON GENERATE D FROM GRP COUNT I
           DISPLAY D(1:I)
           JSON GENERATE D FROM GRP COUNT I NAME OF Stuff IS 'Value'
               SUPPRESS SSN
           DISPLAY D(1:I)
           JSON GENERATE D FROM GRP COUNT I SUPPRESS Ac-No MORE SSN
           DISPLAY D(1:I)
           JSON GENERATE S FROM A COUNT I
               ON EXCEPTION DISPLAY 'no ' JSON-CODE
               NOT ON EXCEPTION DISPLAY 'yes'
           END-JSON
           DISPLAY S '|' I
           MOVE SPACE TO NB
           JSON GENERATE D FROM NB COUNT I
               CONVERTING B-data TO JSON NULL USING SPACE
               SUPPRESS B-ind OK
           DISPLAY D(1:I)
           MOVE 'Y' TO B-ind
           JSON GENERATE D FROM NB COUNT I
               INDICATING B-data IS JSON NULL USING 'Y' IN B-ind
               SUPPRESS OK
           DISPLAY D(1:I)
           MOVE 'T' TO OK
           JSON GENERATE D FROM NB COUNT I
               CONVERTING OK TO JSON BOOLEAN USING IS-OK
               SUPPRESS B-data B-ind
           DISPLAY D(1:I)
           MOVE ALL 'z' TO NB
           MOVE '{"NB":{"B-data":null}}' TO T
           JSON PARSE T INTO NB
               INDICATING B-data IS JSON NULL USING 'Y' AND 'N'
               IN B-ind
           END-JSON
           DISPLAY B-data B-ind
           MOVE ALL 'z' TO NB
           MOVE '{"NB":{"B-data":null,"OK":false}}' TO T
           JSON PARSE T INTO NB
               CONVERTING B-data FROM JSON NULL USING SPACE
               ALSO OK FROM JSON BOOLEAN USING IS-OK
           END-JSON
           DISPLAY '|' B-data '|' OK
           MOVE ZEROS TO ACT
           MOVE SPACES TO T
           STRING '[{"C1":{"M1":1,"D1":[{"N1":3},{"N1":4}]}},'
                  '{"C1":{"M1":2,"D1":[{"N1":5},{"N1":6}]}}]'
                  DELIMITED BY SIZE INTO T
           JSON PARSE T INTO B1(2) NAME B1 IS OMITTED END-JSON
           DISPLAY ACT
           JSON GENERATE D FROM B1(2) COUNT I NAME B1 IS OMITTED
           DISPLAY D(1:I)
           MOVE SPACES TO GRP T
           STRING '{"GRP":{"Ac-No":"SX1234","MORE":'
                  '{"Stuff":[7.8,-9.0]},"SSN":"987654321"}}'
                  DELIMITED BY SIZE INTO T
           JSON PARSE T INTO GRP
           DISPLAY GRP ' ' JSON-CODE ' ' JSON-STATUS
           MOVE 4 TO NM
           MOVE 1 TO UID(4)
           MOVE 'old' TO TXT(4)
           MOVE SPACES TO T
           STRING '{"some-data":{"msg":[{"uid":10,"txt":"Hello"},'
                  '{"uid":11,"txt":"World"},{"uid":12,"txt":"!"}]}}'
                  DELIMITED BY SIZE INTO T
           JSON PARSE T INTO SOME-DATA
           DISPLAY SOME-DATA ' ' JSON-STATUS
           JSON GENERATE D FROM SOME-DATA COUNT I
           DISPLAY D(1:I)
           MOVE 2 TO NM
           JSON GENERATE D FROM SOME-DATA COUNT I
           DISPLAY D(1:I)
           MOVE '{"CA":{"CB":"x","CC":1.5,"CD":[1,2]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"cb":"x","CD":[1,2]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x","CC":1.5,"CD":[1,2],"E":1}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x","CC":1.5,"CD":[1]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x","CC":1.5,"CD":[1,null]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x","CC":123.5,"CD":[1,2]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"wxyz","CC":1.5,"CD":[1,2]}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x"' TO T
           PERFORM CODES
           MOVE ' ' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x"}} x' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":"x","CB":"y"}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":1.5}}' TO T
           PERFORM CODES
           MOVE '{"X":{"CB":"x"}}' TO T
           PERFORM CODES
           MOVE '{"CA":{"CB":true}}' TO T
           PERFORM CODES
           MOVE '[1]' TO T
           PERFORM CODES
           STOP RUN.
       CODES.
           MOVE '---01100' TO CA
           JSON PARSE T INTO CA
               ON EXCEPTION DISPLAY 'E' WITH NO ADVANCING
               NOT ON EXCEPTION DISPLAY 'N' WITH NO ADVANCING
           END-JSON
           DISPLAY JSON-CODE '/' JSON-STATUS ' ' CA.
