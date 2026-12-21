       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBDA.
      * A field of the EIB passed by CALL to a program which takes
      * the address of its parameter: SET ... DOWN BY 8 from
      * EIBTRNID reaches EIBTIME, so all fields of the EIB have to
      * be known (CICS TS 5.3 APR SC34-7402-00, pp. 38-39); here
      * EIBTIME and EIBDATE are not.
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'EIBDB' USING EIBTRNID
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBDA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBDB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PQ POINTER.
       LINKAGE SECTION.
       01 T PIC X(4).
       01 X PIC X(12).
       PROCEDURE DIVISION USING T.
           SET PQ TO ADDRESS OF T
           SET PQ DOWN BY 8
           SET ADDRESS OF X TO PQ
           DISPLAY X
           GOBACK.
       END PROGRAM EIBDB.
