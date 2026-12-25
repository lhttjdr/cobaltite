      * The names in the area of a CD are read in the encoding of the
      * source, EUC-JP (atcomm of Server Express 4.0 SP2: PIC X(12));
      * bytes which are no character of it are refused.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MCSNAMES.
       DATA DIVISION.
       COMMUNICATION SECTION.
       CD INQ FOR INPUT
           SYMBOLIC QUEUE IS IN-QUEUE
           MESSAGE COUNT IS IN-COUNT
           STATUS KEY IS IN-STATUS.
       PROCEDURE DIVISION.
           MOVE "ºı√Ì" TO IN-QUEUE.
           ACCEPT INQ COUNT.
           DISPLAY "UNKNOWN " IN-STATUS.
           MOVE "ORDERS" TO IN-QUEUE.
           ACCEPT INQ COUNT.
           DISPLAY "KNOWN " IN-STATUS.
           MOVE X"8EFF" TO IN-QUEUE.
           ACCEPT INQ COUNT.
           DISPLAY "NOT HERE".
           STOP RUN.
