      * The SCREEN SECTION by the rules of Micro Focus, with CONTROL,
      * whose words change those of the clauses when it runs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME PIC X(5) VALUE 'SMITH'.
       01 AMOUNT PIC 9(3)V99 VALUE 12.5.
       01 T PIC X(3) VALUE 'old'.
       01 C PIC 9 VALUE 2.
       01 K PIC X(60) VALUE SPACES.
       01 U PIC X(4) VALUE 'ab'.
       SCREEN SECTION.
       01 S1 FOREGROUND-COLOR C.
          05 BLANK SCREEN.
          05 LINE 2 COLUMN 3 VALUE 'Name:'.
          05 S-NAME COLUMN PLUS 2 PIC X(5) USING NAME.
          05 VALUE '<'.
          05 LINE PLUS 2 COLUMN 3 VALUE 'Amount'.
          05 S-AMOUNT COL 10 PIC ZZ9.99 USING AMOUNT.
          05 LINE 6 PIC X(3) TO T.
          05 LINE 7 VALUE 'End'.
       01 S2 CONTROL K.
          05 LINE 15 COLUMN 1 PIC X(4) USING U UPPER.
          05 LINE 16 COLUMN 1 VALUE 'C'.
       PROCEDURE DIVISION.
           DISPLAY S1.
           ACCEPT S1.
           DISPLAY NAME AT 1001 AMOUNT AT 1101 T AT 1201.
           ACCEPT S1.
           DISPLAY NAME AT 1001 AMOUNT AT 1101 T AT 1201.
           DISPLAY S-AMOUNT.
           DISPLAY S1 AT 0201.
           DISPLAY S2.
           ACCEPT S2.
           DISPLAY U AT 1801.
           MOVE 'NO UPPER' TO K.
           ACCEPT S2.
           DISPLAY U AT 1901.
           MOVE 'SECURE HIGHLIGHT FCOLOR=3 BCOLOR IS BLUE' TO K.
           ACCEPT S2.
           DISPLAY U AT 2001.
           MOVE 'FCOLOR 16' TO K.
           DISPLAY S2.
           STOP RUN.
