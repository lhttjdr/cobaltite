      * A program file with the byte order mark of UTF-8 is a program in
      * UTF-8, whatever the encoding of the sources (SOURCE-ENCODING,
      * GUID-8D8BB85B of Visual COBOL 11.0): compiled, its literals are the
      * bytes of UTF-8, as run gives them.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BOMUTF8.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(6) VALUE '漢字'.
       PROCEDURE DIVISION.
           DISPLAY A '|'.
           DISPLAY '漢字'.
           STOP RUN.
