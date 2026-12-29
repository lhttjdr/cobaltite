      * The remedy of docs/using/compiled.md: all programs write the
      * EXTERNAL file with ADVANCING (Enterprise COBOL 6.4 Language
      * Reference, p. 474).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "OPEN"
           WRITE R FROM "aaaa"
               AFTER ADVANCING 1 LINE
           CALL "S"
           WRITE R FROM "cccc"
               AFTER ADVANCING 1 LINE
           CLOSE F
           DISPLAY "END"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           WRITE R FROM "bbbb" AFTER ADVANCING 1 LINE
           WRITE R FROM "eeee"
               AFTER ADVANCING 1 LINE
           GOBACK.
       END PROGRAM S.
