      * 漢字項目 (PIC N)。空白は X"8140"、長さは文字数。
       IDENTIFICATION DIVISION.
       PROGRAM-ID. KANJI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PLACE-N PIC N(4) VALUE N"日本".
       01 PLACE-X REDEFINES PLACE-N PIC X(8).
       01 EMPTY-N PIC N(2).
       01 EMPTY-X REDEFINES EMPTY-N PIC X(4).
       01 SHOWN-LEN PIC 99.
       PROCEDURE DIVISION.
           IF PLACE-X = X"93FA967B81408140"
               DISPLAY "VALUE IS PADDED"
           END-IF.
           IF EMPTY-X = LOW-VALUES
               DISPLAY "NO VALUE IS LOW"
           END-IF.
           IF PLACE-N = N"日本"
               DISPLAY "EQUAL WITH PADDING"
           END-IF.
           MOVE N"東京都" TO PLACE-N.
           INSPECT PLACE-N REPLACING ALL N"京" BY N"西".
           IF PLACE-X = X"938C90BC93738140"
               DISPLAY "REPLACED BY CHARACTER"
           END-IF.
           MOVE FUNCTION LENGTH(PLACE-N) TO SHOWN-LEN.
           DISPLAY "LENGTH " SHOWN-LEN.
           STOP RUN.
