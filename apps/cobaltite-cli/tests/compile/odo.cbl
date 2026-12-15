       IDENTIFICATION DIVISION.
       PROGRAM-ID. ODO.
      * OCCURS DEPENDING ON: groups whose length changes, items after a
      * table, which move with it, and a table in a table.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N        PIC 99 VALUE 3.
       01 M        PIC 99 VALUE 2.
       01 I        PIC 99.
       01 J        PIC 99.
       01 REC.
          05 HEAD  PIC X(3) VALUE "<<<".
          05 ROW   OCCURS 1 TO 5 DEPENDING ON N.
             10 KEY-1 PIC X.
             10 CELL  PIC 9 OCCURS 1 TO 4 DEPENDING ON M.
          05 TAIL  PIC X(3) VALUE ">>>".
       01 FLAT.
          05 ITEM  PIC X OCCURS 0 TO 9 DEPENDING ON N.
       01 COPY-1   PIC X(40).
       01 LETTERS  PIC X(5) VALUE "ABCDE".
       PROCEDURE DIVISION.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
               MOVE LETTERS(I:1) TO KEY-1(I)
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > M
                   COMPUTE CELL(I, J) = I + J
               END-PERFORM
           END-PERFORM
           MOVE ">>>" TO TAIL
           DISPLAY "1 [" REC "]"
           MOVE 4 TO M
           MOVE ">>>" TO TAIL
           DISPLAY "2 [" REC "]"
           MOVE 1 TO N
           MOVE REC TO COPY-1
           DISPLAY "3 [" COPY-1 "]"
           MOVE 5 TO N
           INITIALIZE COPY-1(N:M)
           DISPLAY "4 [" COPY-1 "]"
           MOVE ALL "-" TO REC
           DISPLAY "4 [" REC "]"
           MOVE "XYZ" TO TAIL
           MOVE 2 TO N M
           DISPLAY "5 [" REC(4:3) "] [" TAIL "]"
           MOVE ALL "*" TO FLAT
           DISPLAY "6 [" FLAT "]"
           MOVE 0 TO N
           DISPLAY "7 [" FLAT "]"
           MOVE 9 TO N
           MOVE "123456789" TO FLAT
           IF FLAT = "123456789" DISPLAY "8 EQUAL" END-IF
           MOVE 2 TO N
           MOVE SPACES TO FLAT
           MOVE 9 TO N
           DISPLAY "9 [" FLAT "]"
           MOVE 6 TO N
           DISPLAY "10 [" REC "]"
           STOP RUN.
