      $SET APOST DIALECT"MF"
      * DIALECT"MF" of Server Express 2.2 (cyadir of 2.2 SP1): its list
      * has NOAPOST and QUOTE, so the APOST before it is undone.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       PROCEDURE DIVISION.
           DISPLAY "[" QUOTE "]"
           STOP RUN.
