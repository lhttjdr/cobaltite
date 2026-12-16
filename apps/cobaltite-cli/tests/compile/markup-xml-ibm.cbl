      * XML GENERATE and XML PARSE by the rules of IBM, as in the
      * tests of the interpreter (crates/cobaltite-interp/tests/
      * markup.rs): attributes, namespaces, the declaration, NAME,
      * TYPE and SUPPRESS with tables, and the processing procedure
      * of XML PARSE: each event, -1 in XML-CODE, an exception, a
      * document in two parts, and an XML PARSE in a program which
      * the processing procedure of another one calls. The last one
      * puts a code into XML-CODE which ends the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. XMLS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 DOC PIC X(512).
       01 N PIC 9(9) BINARY.
       01 G.
          05 A PIC X(3) VALUE 'aaa'.
          05 B.
             10 C PIC X(3) VALUE 'ccc'.
             10 D PIC X(3) VALUE 'ddd'.
          05 E PIC X(3) VALUE 'eee'.
       01 Greeting.
          05 msg PIC X(80) VALUE 'Hello, world!'.
       01 NS PIC X(20) VALUE 'http://example'.
       01 NP PIC X(5) VALUE 'pre'.
       01 Msg2.
          02 Msg-Severity PIC 9 VALUE 1.
          02 Msg-Date PIC 9999/99/99 VALUE '2012/04/12'.
          02 Msg-Text PIC X(50) VALUE 'Sell everything!'.
       01 SG.
          02 SensitiveInfo.
             03 SSN PIC X(11) VALUE '123-45-6789'.
          02 Aarray VALUE SPACES.
             03 AA PIC AAA OCCURS 5.
          02 Barray VALUE SPACES.
             03 BB PIC XXX OCCURS 5.
          02 Carray VALUE ZEROS.
             03 CC PIC 999 OCCURS 5.
       01 IN-DOC PIC X(70).
       01 SEGS.
          02 PIC X(20) VALUE '<a><b>one</b><c>two '.
          02 PIC X(20) VALUE 'three</c></a>'.
       01 REDEFINES SEGS.
          02 SEG PIC X(20) OCCURS 2.
       01 SI PIC 9 VALUE 1.
       01 WRONG PIC X(20) VALUE '<a><b></a>'.
       PROCEDURE DIVISION.
       MAIN.
           XML GENERATE DOC FROM G COUNT N
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM G COUNT N WITH ATTRIBUTES
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM Greeting COUNT N WITH ENCODING 1208
               WITH XML-DECLARATION
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM Greeting COUNT N NAMESPACE IS NS
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM Greeting COUNT N NAMESPACE IS NS
               NAMESPACE-PREFIX IS NP
           DISPLAY DOC(1:N)
           MOVE '1:' TO NP
           XML GENERATE DOC FROM Greeting NAMESPACE IS NS
               NAMESPACE-PREFIX IS NP
               ON EXCEPTION DISPLAY 'no ' XML-CODE
           END-XML
           XML GENERATE DOC FROM Msg2 COUNT N WITH ATTRIBUTES
               NAME OF Msg2 IS 'Message' Msg-Severity IS 'Severity'
               Msg-Date IS 'Date' Msg-Text IS 'Text'
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM Msg2 COUNT N WITH ATTRIBUTES
               TYPE OF Msg-Severity IS ATTRIBUTE
               Msg-Date IS ATTRIBUTE Msg-Text IS ELEMENT
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM Msg2 COUNT N
               TYPE OF Msg-Severity IS CONTENT Msg-Date IS CONTENT
               SUPPRESS Msg-Text
           DISPLAY DOC(1:N)
           MOVE 'abc' TO AA(1)
           MOVE 123 TO CC(3)
           XML GENERATE DOC FROM SG COUNT N SUPPRESS SensitiveInfo
               EVERY NONNUMERIC ELEMENT WHEN SPACE
               EVERY NUMERIC ELEMENT WHEN ZERO
           END-XML
           DISPLAY DOC(1:N)
           XML GENERATE DOC FROM CC(3) COUNT N
           DISPLAY DOC(1:N)
           MOVE '<?xml version="1.0"?><msg type="short">' TO IN-DOC
           MOVE 'Hello, World!</msg>' TO IN-DOC(40:)
           XML PARSE IN-DOC PROCESSING PROCEDURE EVENTS
               ON EXCEPTION DISPLAY 'no'
               NOT ON EXCEPTION DISPLAY 'ok ' XML-CODE
           END-XML
           XML PARSE IN-DOC PROCESSING PROCEDURE FIRST-ONE THRU LAST-ONE
               ON EXCEPTION DISPLAY 'no ' XML-CODE
               NOT ON EXCEPTION DISPLAY 'ok'
           END-XML
           XML PARSE WRONG PROCESSING PROCEDURE EXCEPTIONS
               ON EXCEPTION DISPLAY 'no ' XML-CODE
           END-XML
           XML PARSE SEG(SI) PROCESSING PROCEDURE PARTS
           XML PARSE IN-DOC PROCESSING PROCEDURE CALLING
           XML PARSE IN-DOC PROCESSING PROCEDURE FIVE
           STOP RUN.
       EVENTS.
           DISPLAY XML-EVENT XML-TEXT.
       FIRST-ONE.
           IF XML-EVENT NOT = 'START-OF-ELEMENT' GO TO LAST-ONE.
           DISPLAY XML-TEXT
           MOVE -1 TO XML-CODE.
       LAST-ONE.
           EXIT.
       EXCEPTIONS.
           IF XML-EVENT = 'EXCEPTION'
               DISPLAY XML-CODE
               MOVE 0 TO XML-CODE
           END-IF.
       PARTS.
           DISPLAY XML-EVENT(1:18) XML-INFORMATION XML-TEXT '|'
           IF XML-EVENT = 'END-OF-INPUT' AND SI = 1
               ADD 1 TO SI
               MOVE 1 TO XML-CODE
           END-IF.
       CALLING.
           IF XML-EVENT = 'START-OF-ELEMENT'
               CALL 'INNER'
           END-IF.
       FIVE.
           MOVE 5 TO XML-CODE.
       END PROGRAM XMLS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 INNER-DOC PIC X(20) VALUE '<in>x</in>'.
       PROCEDURE DIVISION.
           XML PARSE INNER-DOC PROCESSING PROCEDURE SHOW
           GOBACK.
       SHOW.
           DISPLAY 'inner ' XML-EVENT.
       END PROGRAM INNER.
