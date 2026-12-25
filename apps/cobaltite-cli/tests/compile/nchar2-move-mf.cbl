      $SET NCHAR"2"
      * NCHAR"2" of Micro Focus, in Shift JIS, compiled as it runs: a
      * MOVE from alphanumeric to NCHAR (HRLHLHEDBC0Y G1, G4) keeps the
      * DBCS characters, makes x"20" a DBCS space (HRCDRHCDIR4J), and
      * stops the program at any other character of one byte, as no
      * manual has the table; NCHAR-EDITED with B and 0 (HRLHLHEDBC0N),
      * JUSTIFIED NCHAR (G5), NCHAR to alphanumeric (G2).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(6) VALUE "“ú –{ ".
       01 G.
          05 GX PIC X(2) VALUE "‚ ".
          05 GY PIC X(2) VALUE SPACES.
       01 N PIC N(4).
       01 M PIC N(2).
       01 J PIC N(3) JUSTIFIED.
       01 E PIC NBN0.
       01 L PIC X(6).
       01 B PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           MOVE X TO N
           DISPLAY N "|"
           MOVE G TO M
           DISPLAY M "|"
           MOVE "–{ " TO N
           DISPLAY N "|"
           MOVE M TO J
           DISPLAY J "|"
           MOVE X TO E
           DISPLAY E "|"
           MOVE M TO L
           DISPLAY L "|"
           MOVE B TO M
           DISPLAY "not reached"
           STOP RUN.
