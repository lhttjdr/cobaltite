      * ORDHEAD: the header of an order, copied by the batch and tests.
       01  ORD-HEADER.
           05  ORD-ID            PIC X(8).
           05  ORD-CUST-ID       PIC X(6).
           05  ORD-STATE         PIC X(2).
           05  ORD-CLASS         PIC X(1).
           05  ORD-DATE          PIC X(8).
           05  ORD-TOTAL         PIC S9(7)V99 COMP-3.
           05  ORD-STATUS        PIC X(1).
           88  ORD-OK        VALUE "O".
           88  ORD-REJECTED  VALUE "R".
