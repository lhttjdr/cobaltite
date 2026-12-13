      *> The outcome of a call of the TX interface, as OpenTP1 has it.
      *> Comes with Cobaltite, for when there is no file for it.
      *> As in TXINTRO of the TX specification of X/Open.
           05 TX-STATUS          PIC S9(9) COMP-5.
              88 TX-NOT-SUPPORTED       VALUE 1.
              88 TX-OK                  VALUE 0.
              88 TX-OUTSIDE             VALUE -1.
              88 TX-ROLLBACK            VALUE -2.
              88 TX-MIXED               VALUE -3.
              88 TX-HAZARD              VALUE -4.
              88 TX-PROTOCOL-ERROR      VALUE -5.
              88 TX-ERROR               VALUE -6.
              88 TX-FAIL                VALUE -7.
              88 TX-EINVAL              VALUE -8.
              88 TX-COMMITTED           VALUE -9.
              88 TX-NO-BEGIN            VALUE -100.
              88 TX-ROLLBACK-NO-BEGIN   VALUE -102.
              88 TX-MIXED-NO-BEGIN      VALUE -103.
              88 TX-HAZARD-NO-BEGIN     VALUE -104.
              88 TX-COMMITTED-NO-BEGIN  VALUE -109.
