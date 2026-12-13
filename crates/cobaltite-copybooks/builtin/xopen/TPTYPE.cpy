      *> The type of a record sent through XATMI, as OpenTP1 has it.
      *> Comes with Cobaltite, for when there is no file for it.
      *> As in TPINTRO of the XATMI specification of X/Open.
           05 REC-TYPE           PIC X(8).
              88 X-OCTET         VALUE "X_OCTET".
              88 X-COMMON        VALUE "X_COMMON".
           05 SUB-TYPE           PIC X(16).
           05 LEN                PIC S9(9) COMP-5.
              88 NO-LENGTH       VALUE 0.
           05 TPTYPE-STATUS      PIC S9(9) COMP-5.
              88 TPTYPEOK        VALUE 0.
              88 TPTRUNCATE      VALUE 1.
