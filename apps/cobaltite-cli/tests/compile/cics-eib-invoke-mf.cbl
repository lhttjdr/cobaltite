       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBVA.
      * A field of the EIB passed BY REFERENCE by INVOKE to a method:
      * what it reads of the EIB cannot be told, so all its fields
      * have to be known, and some never are (CICS TS 5.3 APR
      * SC34-7402-00, pp. 38-39). Refused before the method is
      * looked for.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A USAGE OBJECT REFERENCE.
       PROCEDURE DIVISION.
           DISPLAY 'before'
           INVOKE A 'balance' USING EIBTRNID
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBVA.
