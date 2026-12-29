       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE68.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 5.
       01  T.
           03  E PIC X OCCURS 1 TO 5 TIMES DEPENDING ON N.
       01  U.
           03  F PIC X OCCURS 2 TO 5 TIMES DEPENDING ON N.
       01  W PIC X(5).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 'ABCDE' TO T.
           MOVE 'ABCDE' TO U.
           DISPLAY 'RULE run.occurs-count started'.
           MOVE 0 TO N.
           MOVE T TO W.
           DISPLAY 'RULE run.occurs-count zero-for-one'.
           MOVE 1 TO N.
           MOVE U TO W.
           DISPLAY 'RULE run.occurs-count up-to-maximum'.
           STOP RUN.
