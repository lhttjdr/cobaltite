       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) VALUE 0.
       01 T PIC S9(5)V99 COMP-3 VALUE 1.5.
       01 X PIC X(10) VALUE "ABC".
       01 TAB.
          05 E PIC 99 OCCURS 5.
       PROCEDURE DIVISION.
           DISPLAY "HELLO " X.
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5
               COMPUTE E(N) = N * N
               ADD E(N) TO T
           END-PERFORM.
           DISPLAY "T=" T " E4=" E(4) " TAB=" TAB.
           IF T > 50 DISPLAY "BIG" ELSE DISPLAY "SMALL" END-IF.
           EVALUATE TRUE
             WHEN N = 6 DISPLAY "SIX"
             WHEN OTHER DISPLAY "OTHER"
           END-EVALUATE.
           PERFORM P1 3 TIMES.
           DIVIDE 7 INTO T GIVING N REMAINDER T.
           DISPLAY N " " T " " X(2:2).
           MOVE 4 TO RETURN-CODE.
           STOP RUN.
       P1.
           DISPLAY "P1".
