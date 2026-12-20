      * ORDLINE: the lines of an order, at most two.
       01  ORD-LINES.
           05  ORD-LINE-COUNT    PIC 99.
           05  ORD-LINE OCCURS 2 TIMES.
           10  LINE-ITEM     PIC X(6).
           10  LINE-QTY      PIC 9(3).
           10  LINE-PRICE    PIC S9(5)V99 COMP-3.
           10  LINE-CATEGORY PIC X(2).
           10  LINE-AMOUNT   PIC S9(7)V99 COMP-3.
