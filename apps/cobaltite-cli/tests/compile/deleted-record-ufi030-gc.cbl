      * UFI030: REWRITE with sequential access of a record which
      * another file deleted after the READ. pp. 300-302 of
      * SC27-8713-03 have 43 for a READ which failed and 23 for a
      * record named by a key. measured gives 00 (cobc).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "gone.dat" ORGANIZATION RELATIVE
               ACCESS SEQUENTIAL FILE STATUS S.
           SELECT G ASSIGN TO "gone.dat" ORGANIZATION RELATIVE
               ACCESS DYNAMIC RELATIVE KEY K FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 K PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           WRITE RF FROM "ONE"
           WRITE RF FROM "TWO"
           CLOSE F
           OPEN I-O F
           OPEN I-O G
           READ F
           MOVE 1 TO K
           DELETE G
           DISPLAY "DELETED " S
           REWRITE RF FROM "NEW"
           DISPLAY "CHANGED " S
           READ F
           DISPLAY "NEXT " RF " " S
           CLOSE F
           CLOSE G
           STOP RUN.
