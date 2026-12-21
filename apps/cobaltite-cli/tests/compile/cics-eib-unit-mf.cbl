       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBUA.
      * A field of the EIB passed BY REFERENCE to a unit test routine:
      * what it reads of the EIB cannot be told (CICS TS 5.3 APR
      * SC34-7402-00, pp. 38-39). Refused before what else is checked.
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'MFU_ASSERT_FAIL_Z' USING EIBTRNID
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBUA.
