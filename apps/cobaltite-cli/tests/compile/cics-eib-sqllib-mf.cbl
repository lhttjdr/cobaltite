       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBSA.
      * A field of the EIB passed BY REFERENCE to a routine of the
      * SQLLIB of Pro*COBOL: what it reads of the EIB cannot be told
      * (CICS TS 5.3 APR SC34-7402-00, pp. 38-39).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 L PIC S9(9) COMP.
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'SQLGLM' USING EIBTRNID L L
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBSA.
