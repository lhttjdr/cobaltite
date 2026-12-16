      * DISPLAY on the screen by the rules of GnuCOBOL. The statements
      * are cases of tools/screens/cases.txt, one or two of each of its
      * groups which only display: p (the console after the screen),
      * w and x (places at the edges, a line or a column alone), a and
      * e (attributes, colours and erasing), f (figurative constants,
      * characters which control, SIZE) and n (a group, literals).
      * Left out: the cases which display functions, not compiled yet,
      * and binary numbers, which the screens of cobc do not take.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G6.
          02 A6 PIC S99 VALUE -42.
          02 B6 PIC X(3) VALUE 'b'.
          02 FILLER PIC X(2) VALUE 'ff'.
       01 N9 PIC 9 VALUE 2.
       PROCEDURE DIVISION.
      * p1
           DISPLAY 'AB' AT 0305. DISPLAY 'CD'.
      * w1, w4
           DISPLAY 'ABCDEF' AT 0378.
           DISPLAY 'N' AT 0199.
      * x3, x4
           DISPLAY 'x' AT 0304. DISPLAY 'yy' LINE 7.
           DISPLAY 'yy' COL 7.
      * a3, a4
           DISPLAY 'A' AT 0117 WITH FOREGROUND-COLOR 2.
           DISPLAY 'A' AT 0119 WITH BACKGROUND-COLOR 2.
           DISPLAY 'A' AT 0121 WITH FOREGROUND-COLOR 12
               BACKGROUND-COLOR 1.
           DISPLAY 'A' AT 0123 WITH HIGHLIGHT BLINK REVERSE-VIDEO
               UNDERLINE.
           DISPLAY 'A' AT 0127 WITH BEEP.
      * e1, e4
           DISPLAY 'ABCDEF' AT 0901.
           DISPLAY 'x' AT 0903 WITH ERASE LINE.
           DISPLAY 'ABCDEF' AT 1001. DISPLAY 'ABCDEF' AT 1101.
           DISPLAY 'y' AT 1103 WITH ERASE EOL BACKGROUND-COLOR 4
               HIGHLIGHT.
      * f1, f4, f6, f9, f10
           DISPLAY 'ABCDEF' AT 1201. DISPLAY SPACE AT 1203.
           DISPLAY 'ABCDEF' AT 1301. DISPLAY X'0001' AT 1303.
           DISPLAY 'ABCDEF' AT 1401. DISPLAY ALL 'xy' AT 1403 SIZE 5.
           DISPLAY X'4109420A43' AT 1503. DISPLAY 'b' WITH HIGHLIGHT.
           DISPLAY SPACES AT 1603 WITH SIZE 10 REVERSE-VIDEO.
      * n6, n8, x9
           DISPLAY G6 AT 2001. DISPLAY '|' UPON CRT.
           DISPLAY 5 AT 2101. DISPLAY 1.50 AT 2121. DISPLAY +5 AT 2141.
           DISPLAY 'abc' AT 2203 SIZE N9. DISPLAY 'b' HIGHLIGHT.
      * e7: the screen is blank again at the end.
           DISPLAY 'x' AT 0303 WITH BLANK SCREEN FOREGROUND-COLOR 6
               BACKGROUND-COLOR 1.
           DISPLAY 'GHI' AT 0401. DISPLAY 'j' AT 0501 BLANK SCREEN.
           DISPLAY 'k' AT 0601.
           STOP RUN.
