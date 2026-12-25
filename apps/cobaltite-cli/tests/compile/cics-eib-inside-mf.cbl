       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBIA.
      * A part of the EIB passed by CALL which does not start at one
      * of its fields: which fields the program called reads is not
      * told from there (CICS TS 5.3 APR SC34-7402-00, pp. 38-39).
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'EIBIB' USING DFHEIBLK(10:3)
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBIA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBIB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T PIC X(3).
       PROCEDURE DIVISION USING T.
           DISPLAY T
           GOBACK.
       END PROGRAM EIBIB.
