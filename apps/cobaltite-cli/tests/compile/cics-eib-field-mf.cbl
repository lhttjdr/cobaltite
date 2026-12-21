       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBFA.
      * A whole field of the EIB passed by CALL: what the program
      * called reads through it is checked from that field on
      * (CICS TS 5.3 APR SC34-7402-00, pp. 38-39). EIBFB reads
      * EIBTRNID, which is told; EIBFC reads the 4 bytes after it
      * too, EIBTASKN, which is not.
       PROCEDURE DIVISION.
           CALL 'EIBFB' USING EIBTRNID
           CALL 'EIBFC' USING EIBTRNID
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBFA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBFB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T.
          05 F PIC X(4).
          05 N PIC X(4).
       PROCEDURE DIVISION USING T.
           DISPLAY F
           GOBACK.
       END PROGRAM EIBFB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBFC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T.
          05 F PIC X(4).
          05 N PIC X(4).
       PROCEDURE DIVISION USING T.
           DISPLAY N
           GOBACK.
       END PROGRAM EIBFC.
