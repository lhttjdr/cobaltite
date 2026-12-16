      * DISPLAY on the screen by the rules of Micro Focus: the places,
      * what is shown and how, and the console on the same screen.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PIC 9(4) VALUE 0305.
       01 L PIC 99 VALUE 2.
       01 Q.
          05 QL PIC 99 VALUE 1.
          05 QC PIC 99 VALUE 4.
       01 N PIC 9(3)V99 VALUE 1.5.
       01 S PIC S99 VALUE -12.
       01 G.
          05 A PIC X(2) VALUE 'AA'.
          05 FILLER PIC X(3) VALUE '???'.
          05 B PIC 9 OCCURS 2 VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY 'before'.
           DISPLAY 'AB' AT 0102.
           DISPLAY 'AB' AT 001012.
           DISPLAY 'AB' AT P.
           DISPLAY 'AB' AT Q.
           DISPLAY 'AB' AT LINE L COLUMN 30.
           DISPLAY (L + 1, 3) 'CD'.
           DISPLAY 'E' AT 0000 'F' 'G' AT 0201.
           DISPLAY N AT 0601 S AT 0701.
           DISPLAY '-----------' AT 0801 G AT 0801.
           DISPLAY G AT 0901 MODE IS BLOCK.
           DISPLAY 'ABCDE' AT 1001 'FGHIJ' AT 1101 'KLMNO' AT 1201.
           DISPLAY ALL X'01' AT 1102.
           DISPLAY 'X' AT 1003 WITH ERASE EOL.
           DISPLAY 'Y' AT 1202 WITH BLANK LINE.
           DISPLAY 'Z' AT 1301 WITH HIGHLIGHT REVERSE-VIDEO
               FOREGROUND-COLOR 4 BACKGROUND-COLOR 2 BELL.
           DISPLAY ALL 'ab' AT 1478 WITH SIZE 7.
           DISPLAY 'ABCDE' AT 1601 WITH SIZE 3 'X'.
           DISPLAY 'after'.
           DISPLAY 'and' UPON CRT.
           STOP RUN.
