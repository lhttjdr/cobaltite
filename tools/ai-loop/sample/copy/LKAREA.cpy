      * LKAREA: the items the batch passes to the called programs.
       01  LK-REASON         PIC X(4).
       01  LK-RESULT.
           05  LK-SUBTOTAL   PIC S9(7)V99 COMP-3.
           05  LK-TAX        PIC S9(7)V99 COMP-3.
           05  LK-FREIGHT    PIC S9(7)V99 COMP-3.
           05  LK-TOTAL      PIC S9(7)V99 COMP-3.
       01  LK-DISCOUNT       PIC S9(7)V99 COMP-3.
       01  LK-STOCK.
           05  LK-SHORT      PIC X.
           05  LK-SHORT-COUNT PIC 99.
       01  LK-AMOUNT         PIC S9(7)V99 COMP-3.
       01  LK-TAXABLE        PIC S9(7)V99 COMP-3.
       01  LK-CLASS          PIC X(1).
       01  LK-STATE          PIC X(2).
       01  LK-CUST-ID        PIC X(6).
       01  LK-FOUND          PIC X.
       01  LK-CUST-NAME      PIC X(30).
       01  LK-SQLCODE        PIC S9(9) COMP.
       01  LK-ITEM           PIC X(6).
       01  LK-QTY            PIC 9(3).
       01  LK-ORDER-ID       PIC X(8).
       01  LK-TOTAL-QTY      PIC 9(4) COMP.
       01  LK-AUDIT-SEQ      PIC 9(4) VALUE 0.
       01  LK-AUDIT-TEXT     PIC X(60).
       01  LK-REPORT-IN.
           05  LK-RPT-ORDER    PIC X(8).
           05  LK-RPT-NAME     PIC X(30).
           05  LK-RPT-AMOUNT   PIC S9(7)V99 COMP-3.
           05  LK-RPT-STATUS   PIC X(1).
           05  LK-RPT-REASON   PIC X(4).
       01  LK-REPORT-OUT     PIC X(100).
       01  LK-MONEY-TEXT     PIC X(16).
       01  LK-MESSAGE-CODE   PIC X(4).
       01  LK-MESSAGE-TEXT   PIC X(40).
       01  LK-DIGIT          PIC 9.
