      *> What TPRETURN of XATMI gives, as OpenTP1 has it.
      *> Comes with Cobaltite, for when there is no file for it.
      *> As in TPINTRO of the XATMI specification of X/Open.
           05 TP-RETURN-VAL      PIC S9(9) COMP-5.
              88 TPSUCCESS       VALUE 0.
              88 TPFAIL          VALUE 1.
           05 APPL-CODE          PIC S9(9) COMP-5.
