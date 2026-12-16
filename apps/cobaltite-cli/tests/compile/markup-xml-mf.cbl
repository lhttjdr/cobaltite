      * XML GENERATE and XML PARSE by the rules of Micro Focus, as in
      * the tests of the interpreter (crates/cobaltite-interp/tests/
      * micro_focus.rs): COMP-5, the element hex. for LOW-VALUES with
      * XML-CODE 0, and the events of XMLPARSE(XMLSS).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. XMLMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GRP.
          05 Ac-No PIC X(6) VALUE 'SX1234'.
          05 Amt PIC 9(3) COMP-5 VALUE 42.
       01 D PIC X(200).
       01 I PIC 9(5).
       01 J PIC 9(5).
       01 S PIC X(9).
       PROCEDURE DIVISION.
       MAIN.
           XML GENERATE D FROM GRP COUNT I
           DISPLAY D(1:I)
           XML GENERATE S FROM GRP COUNT I
               ON EXCEPTION MOVE XML-CODE TO J DISPLAY 'no ' J
               NOT ON EXCEPTION DISPLAY 'yes'
           END-XML
           MOVE LOW-VALUES TO Ac-No
           XML GENERATE D FROM GRP COUNT I
           MOVE XML-CODE TO J
           DISPLAY D(1:I) ' ' J
           MOVE '<a x="1">hi<b/></a>' TO D
           XML PARSE D PROCESSING PROCEDURE P
           MOVE XML-CODE TO J
           DISPLAY J
           STOP RUN.
       P.
           DISPLAY FUNCTION TRIM(XML-EVENT) '|' XML-TEXT '|'.
