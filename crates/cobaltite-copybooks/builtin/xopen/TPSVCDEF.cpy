      *> The settings of a call of the XATMI interface, as OpenTP1 has
      *> it. Comes with Cobaltite, for when there is no file for it.
      *> As in TPINTRO of the XATMI specification of X/Open.
           05 COMM-HANDLE        PIC S9(9) COMP-5.
           05 TPBLOCK-FLAG       PIC S9(9) COMP-5.
              88 TPBLOCK         VALUE 0.
              88 TPNOBLOCK       VALUE 1.
           05 TPTRAN-FLAG        PIC S9(9) COMP-5.
              88 TPTRAN          VALUE 0.
              88 TPNOTRAN        VALUE 1.
           05 TPREPLY-FLAG       PIC S9(9) COMP-5.
              88 TPREPLY         VALUE 0.
              88 TPNOREPLY       VALUE 1.
           05 TPTIME-FLAG        PIC S9(9) COMP-5.
              88 TPTIME          VALUE 0.
              88 TPNOTIME        VALUE 1.
           05 TPSIGRSTRT-FLAG    PIC S9(9) COMP-5.
              88 TPNOSIGRSTRT    VALUE 0.
              88 TPSIGRSTRT      VALUE 1.
           05 TPGETANY-FLAG      PIC S9(9) COMP-5.
              88 TPGETHANDLE     VALUE 0.
              88 TPGETANY        VALUE 1.
           05 TPSENDRECV-FLAG    PIC S9(9) COMP-5.
              88 TPSENDONLY      VALUE 0.
              88 TPRECVONLY      VALUE 1.
           05 TPNOCHANGE-FLAG    PIC S9(9) COMP-5.
              88 TPCHANGE        VALUE 0.
              88 TPNOCHANGE      VALUE 1.
           05 TPSERVICETYPE-FLAG PIC S9(9) COMP-5.
              88 TPREQRSP        VALUE 0.
              88 TPCONV          VALUE 1.
           05 SERVICE-NAME       PIC X(15).
