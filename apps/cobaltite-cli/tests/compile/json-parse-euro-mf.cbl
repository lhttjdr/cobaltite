      * JSON PARSE of Micro Focus of the euro, three bytes of UTF-8,
      * into an alphanumeric item, with the point UXJ029 at
      * unguaranteed: it is X"80" in windows-1252, the encoding of the
      * source, so that the text fits (docs/unspecified-behaviour.md).
      * No page tells it, only that the text is UTF-8
      * (rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JSONEURO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 A PIC X(3).
       01 D PIC X(40).
       01 I PIC 9(3).
       PROCEDURE DIVISION.
           MOVE
           X"7B2254223A7B2241223A22E282AC3430227D7D"
             TO D
           JSON PARSE D INTO T END-JSON
           MOVE JSON-STATUS TO I
           DISPLAY I
           IF A = X"803430" DISPLAY 'one byte' END-IF
           STOP RUN.
