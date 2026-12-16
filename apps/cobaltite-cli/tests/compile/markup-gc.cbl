      * JSON GENERATE and XML GENERATE by the rules of GnuCOBOL (it
      * does nothing for the two PARSE statements, which are refused).
      * The statements are cases of crates/cobaltite-interp/tests/
      * markup/cobc.txt, with the names of its groups: p/attr-xml and
      * p/attrctl-xml (attributes, characters for hex.), p/case-json
      * (names), p/decl-xml and s/d5-xml (the declaration, and too
      * little room), p/s3-json, q/deep4-json and q/deep4-xml
      * (SUPPRESS of all, and deep groups), q/cnt4-xml (COUNT which is
      * too small) and v/v4-xml (SUPPRESS WHEN). Tables are refused,
      * as cobc 3.2 does not take them into account.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MARKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 OUT PIC X(300).
       01 SMALL PIC X(34).
       01 N PIC 9(5).
       01 F PIC 9 COMP-5.
       01 Grp.
          05 Aa PIC X(3) VALUE 'a1'.
          05 Bb.
             10 Cc PIC 9(3) VALUE 7.
             10 Dd PIC X(3) VALUE SPACES.
          05 Ee PIC X(4) VALUE 'q"&<'.
       01 ctl.
          05 a PIC X(3) VALUE X'014100'.
          05 b PIC X(3) VALUE X'090D0A'.
          05 c PIC X(3) VALUE "'>/".
          05 d PIC 9(3)V9 VALUE 1.
       01 gRp3.
          05 a-B_c PIC X VALUE 'a'.
          05 1x PIC X VALUE 'b'.
          05 xMl-a PIC X VALUE 'b'.
       01 deep.
          05 da.
             10 db.
                15 dc.
                   20 de PIC X VALUE ' '.
                   20 df PIC X VALUE ' '.
       01 g.
          05 ga.
             10 gb PIC X VALUE '1'.
             10 gb2 PIC X VALUE '3'.
          05 gc.
             10 gd PIC X VALUE '2'.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM CLEAN
           XML GENERATE OUT FROM Grp COUNT IN N WITH ATTRIBUTES
               ON EXCEPTION DISPLAY 'exc ' XML-CODE
               NOT ON EXCEPTION DISPLAY 'ok ' XML-CODE
           END-XML
           PERFORM SHOW
           XML GENERATE OUT FROM ctl COUNT IN N WITH ATTRIBUTES
               ON EXCEPTION DISPLAY 'exc ' XML-CODE
               NOT ON EXCEPTION DISPLAY 'ok ' XML-CODE
           END-XML
           PERFORM SHOW
           JSON GENERATE OUT FROM gRp3 COUNT IN N
           PERFORM SHOW
           XML GENERATE OUT FROM Aa COUNT IN N WITH XML-DECLARATION
           PERFORM SHOW
           MOVE ALL '?' TO SMALL
           XML GENERATE SMALL FROM Aa COUNT IN N WITH XML-DECLARATION
               ON EXCEPTION DISPLAY 'exc ' XML-CODE
               NOT ON EXCEPTION DISPLAY 'ok ' XML-CODE
           END-XML
           DISPLAY N SMALL '|'
           JSON GENERATE OUT FROM Grp COUNT IN N SUPPRESS Aa Bb Ee
           PERFORM SHOW
           JSON GENERATE OUT FROM deep COUNT IN N SUPPRESS db
           PERFORM SHOW
           XML GENERATE OUT FROM deep COUNT IN N SUPPRESS db
           PERFORM SHOW
           XML GENERATE OUT FROM Grp COUNT IN F
           DISPLAY F OUT(1:100) '|'
           MOVE SPACE TO gb
           XML GENERATE OUT FROM g COUNT IN N TYPE OF gb IS ELEMENT
               SUPPRESS gb WHEN SPACE gd WHEN SPACE
           PERFORM SHOW
           STOP RUN.
       SHOW.
           DISPLAY N OUT(1:120) '|'
           PERFORM CLEAN.
       CLEAN.
           MOVE ALL '?' TO OUT
           MOVE 999 TO N.
