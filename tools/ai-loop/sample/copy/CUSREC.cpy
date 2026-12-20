      * CUSREC: a customer as ORD007 SEARCH-CUSTOMER gives it.
       01  CUS-RECORD.
           05  CUS-ID            PIC X(6).
           05  CUS-NAME          PIC X(30).
           05  CUS-CITY          PIC X(20).
           05  CUS-CLASS         PIC X(1).
           88  CUS-GOLD      VALUE "G".
           88  CUS-SILVER    VALUE "S".
           88  CUS-STANDARD  VALUE "N".
           05  CUS-CREDIT        PIC S9(7)V99 COMP-3.
