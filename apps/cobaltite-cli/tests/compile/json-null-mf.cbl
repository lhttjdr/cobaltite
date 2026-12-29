      * null in JSON of Micro Focus: INDICATING, CONVERTING and
      * IGNORING (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw of
      * Visual COBOL 11.0) and the subscript ALL
      * (ap9ZLBEBQgJvQ8RYDXbucA). A condition-name with a subscript
      * (IBM SC27-8713-03, p. 71).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONNULL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X(3).
          05 N PIC X.
             88 N-NULL VALUE 'Y' FALSE 'N'.
          05 M PIC X.
          05 B PIC 9(2).
          05 T OCCURS 2.
             10 E PIC X.
             10 I PIC X.
                88 I-NULL VALUE 'Y' FALSE 'N'.
       01 W.
          05 PIC X VALUE '<'.
          05 V PIC X VALUE '-'.
          05 PIC X VALUE '>'.
       01 ACT.
          02 B1 OCCURS 2.
             04 C1 PIC 9.
       01 D PIC X(120).
       01 K PIC 9(3).
       PROCEDURE DIVISION.
           MOVE 'a' TO A
           MOVE 'N' TO N
           MOVE 'Y' TO M
           MOVE 0 TO B
           MOVE 'xNyY' TO G(8:4)
           JSON GENERATE D FROM G COUNT K
             INDICATING A IS JSON NULL USING N-NULL
             ALSO A NULL 'Y' IN M ALSO E NULL I-NULL(2)
             CONVERTING B TO JSON NULL USING SPACE
             ALSO B TO JSON NULL USING ZERO
           END-JSON
           DISPLAY D(1:K)
           MOVE ALL '-' TO G
           MOVE '{"G":{"A":null,"B":null,"T":[{"E":null},{}]}}' TO D
           JSON PARSE D INTO G
             INDICATING A NULL N-NULL ALSO A NULL '1' AND '0' IN M
             ALSO B NULL 'y' AND 'n' IN V
             ALSO E NULL I-NULL(1)
             CONVERTING B NULL ZERO
           END-JSON
           DISPLAY G W
           MOVE '{"G":{"B":7,"T":[{"E":"e"},null]}}' TO D
           JSON PARSE D INTO G
             INDICATING A NULL N-NULL
             ALSO T NULL 'Y' AND 'N' IN I
             IGNORING NULL FOR ALL
           END-JSON
           DISPLAY G
           MOVE '{"G":{"A":null,"N":"n","M":"m","B":1,"T":null}}' TO D
           JSON PARSE D INTO G
             IGNORING NULL FOR A ALSO JSON NULL FOR T
           END-JSON
           MOVE JSON-STATUS TO K
           DISPLAY G ' ' K
           MOVE '12' TO ACT
           MOVE SPACES TO D
           JSON GENERATE D FROM B1(ALL) COUNT K NAME B1 OMITTED
           DISPLAY D(1:K)
           MOVE '00' TO ACT
           JSON PARSE D INTO B1(ALL) NAME B1 OMITTED
           DISPLAY 'ACT ' ACT
           MOVE 'aYbN' TO G(8:4)
           JSON GENERATE D FROM T(1) COUNT K
             CONVERTING I TO JSON BOOLEAN USING I-NULL(1)
           DISPLAY D(1:K)
           STOP RUN.
