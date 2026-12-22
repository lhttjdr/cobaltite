      $SET CHARSET"EBCDIC"
      * CHARSET"EBCDIC" (HRCDRHCDIR1T): a text of the description of
      * the input with characters beyond ASCII is refused before the
      * program starts, as which characters of code page 437 (prnals
      * 8.11 of Server Express 2.0) they are is not known.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLSR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY 'STARTED'
           CALL 'SUB' USING A
           DISPLAY A
           STOP RUN.
