       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBXA.
      * A field of the EIB as the COMMAREA of LINK and XCTL of a
      * program which the description tells of: it reads none of its
      * arguments, so it needs no field of the EIB (CICS TS 5.3 APR
      * SC34-7402-00, pp. 38-39).
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM('SUB') COMMAREA(EIBTRNID) END-EXEC
           DISPLAY 'linked'
           EXEC CICS XCTL PROGRAM('SUB') COMMAREA(EIBTRNID) END-EXEC
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBXA.
