       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE59.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A.
           05  N PIC 9.
           05  T PIC X OCCURS 1 TO 4 DEPENDING ON N.
           05  E PIC X(3).
       01  B.
           05  C.
               10  M PIC 9.
               10  U PIC X OCCURS 1 TO 4 DEPENDING ON M.
           05  F PIC X(3).
       01  D.
           05  K PIC 9.
           05  V PIC X OCCURS 1 TO 4 DEPENDING ON K.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 4 TO N M K.
           MOVE 'P' TO T (1) U (1).
           MOVE 'Q' TO T (2) U (2).
           MOVE 'R' TO T (3) U (3).
           MOVE 'S' TO T (4) U (4).
           MOVE 'XYZ' TO E F.
           MOVE 2 TO N M.
           MOVE '4ABCD' TO D.
           MOVE 1 TO K.
           MOVE '4EFGH' TO D.
           IF E = 'XYZ' AND F = 'XYZ'
               DISPLAY 'RULE storage.after-variable-table stays'
           ELSE IF E NOT = 'RSX' OR F NOT = 'RSX'
               DISPLAY 'RULE storage.after-variable-table other'
           ELSE IF V (4) = 'H'
               DISPLAY 'RULE storage.after-variable-table moves'
           ELSE IF V (4) = 'D'
               DISPLAY 'RULE storage.after-variable-table '
                   'moves-as-gnucobol'
           ELSE
               DISPLAY 'RULE storage.after-variable-table other'.
           STOP RUN.
