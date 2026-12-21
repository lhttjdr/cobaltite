       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBBA.
      * A field of the EIB passed by CALL: reference modification
      * from 0 does not reach the bytes before it, as it is always
      * checked (CICS TS 5.3 APR SC34-7402-00, pp. 38-39).
       PROCEDURE DIVISION.
           CALL 'EIBBB' USING EIBTRNID
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBBA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBBB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9 VALUE 1.
       LINKAGE SECTION.
       01 T PIC X(4).
       PROCEDURE DIVISION USING T.
           DISPLAY T(K:4)
           MOVE 0 TO K
           DISPLAY T(K:4)
           GOBACK.
       END PROGRAM EIBBB.
