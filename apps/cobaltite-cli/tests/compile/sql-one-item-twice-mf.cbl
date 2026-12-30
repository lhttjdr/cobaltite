      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLTWICE.
      * One item for two parameters of a CALL, each with an indicator
      * (iaq1742951816041 of Visual COBOL 12.0), and an element of a
      * table moved to an item for SQL (iwu1742952492283).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP-5 VALUE 4.
       01 IA PIC S9(4) COMP-5 VALUE 1.
       01 IB PIC S9(4) COMP-5 VALUE -1.
       01 I PIC 9 VALUE 2.
       01 NM PIC X(5) VALUE 'P'.
       01 G.
          05 GA PIC S9(4) COMP-5 VALUE 1.
          05 GB PIC S9(4) COMP-5 VALUE 2.
       01 STOCK.
          05 QTY PIC S9(4) COMP-5 OCCURS 3.
          05 QTY-IND PIC S9(4) COMP-5 OCCURS 3.
       01 QTY-ONE PIC S9(4) COMP-5.
       01 IND-ONE PIC S9(4) COMP-5.
       PROCEDURE DIVISION.
           EXEC SQL CALL P(:N:IA, :N:IB INOUT) END-EXEC
           IF N = 5 AND IA = 1 AND IB = 0 DISPLAY 'SECOND' END-IF
           MOVE 4 TO N MOVE -1 TO IB
           EXEC SQL CALL P(:G, :N:IA, :N:IB INOUT) END-EXEC
           IF N = 6 AND IA = 1 AND IB = 0 DISPLAY 'GROUP' END-IF
           EXEC SQL DECLARE C1 CURSOR FOR CALL :NM (:G, :N:IA)
           END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           EXEC SQL FETCH C1 INTO :N:IB END-EXEC
           IF N = 8 DISPLAY 'NAMED' END-IF
           EXEC SQL CLOSE C1 END-EXEC
           MOVE 11 TO QTY(1) MOVE 22 TO QTY(2)
           MOVE 0 TO QTY-IND(1) QTY-IND(2)
           MOVE QTY(I) TO QTY-ONE
           MOVE QTY-IND(I) TO IND-ONE
           EXEC SQL INSERT INTO T VALUES (:QTY-ONE:IND-ONE) END-EXEC
           IF SQLCODE = 7 DISPLAY 'ELEMENT' END-IF
           EXEC SQL SELECT K INTO :QTY-ONE:IND-ONE FROM T END-EXEC
           MOVE QTY-ONE TO QTY(I)
           IF QTY(1) = 11 AND QTY(2) = 33 DISPLAY 'BACK' END-IF
           STOP RUN.
