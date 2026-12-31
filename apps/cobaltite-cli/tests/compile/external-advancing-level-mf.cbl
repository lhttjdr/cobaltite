      * An EXTERNAL file which one program writes with ADVANCING and
      * another one without, in Micro Focus, V: UFI052 with
      * unguaranteed, as AFTER ADVANCING 1 LINE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT B ASSIGN TO "OUTF".
           SELECT F ASSIGN TO "OUTF".
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL RECORDING MODE V.
       01 R PIC X(4).
       FD B.
       01 BR.
          05 B1 PIC X(1).
          05 B2 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "OPEN"
           WRITE R FROM "aaaa"
           CALL "S"
           WRITE R FROM "cccc"
           CLOSE F
           OPEN INPUT B
           PERFORM 4 TIMES
               READ B
               IF B1 = X"0A" DISPLAY "[" B2 "]" END-IF
           END-PERFORM
           CLOSE B
           DISPLAY "END"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "OUTF".
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL RECORDING MODE V.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           WRITE R FROM "bbbb" AFTER 1
           WRITE R FROM "eeee"
           GOBACK.
       END PROGRAM S.
