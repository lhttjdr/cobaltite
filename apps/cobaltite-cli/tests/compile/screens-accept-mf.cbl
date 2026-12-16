      * ACCEPT on the screen by the rules of Micro Focus: the keys come
      * from the description, and CRT STATUS tells which one ended it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TYPED.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CRT STATUS IS STATUS-OF-KEYS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE 'ABCD'.
       01 N PIC 9(5) VALUE 0.
       01 E PIC ZZZ99.99 VALUE ZERO.
       01 G.
          05 A PIC X(2) VALUE SPACE.
          05 FILLER PIC X.
          05 B PIC 99 VALUE 0.
       01 STATUS-OF-KEYS.
          05 K1 PIC 9.
          05 K2 PIC 99 COMP-X.
          05 K3 PIC 99 COMP-X.
       PROCEDURE DIVISION.
           ACCEPT X AT 0101.
           DISPLAY X AT 0201 K1 K2.
           ACCEPT N AT 0301.
           ACCEPT E AT 0401.
           DISPLAY N AT 0501 E.
           ACCEPT G AT 0601.
           DISPLAY A AT 0701 B.
           ACCEPT G AT 0801.
           DISPLAY A AT 0901 B.
           ACCEPT X AT 1001 WITH AUTO.
           ACCEPT X AT 1101 WITH UPPER.
           ACCEPT X AT 1201 WITH SECURE.
           MOVE SPACE TO X.
           ACCEPT X AT 1301 WITH REQUIRED.
           ACCEPT X AT 1401 WITH PROMPT '.'.
           DISPLAY X AT 1501.
           STOP RUN.
