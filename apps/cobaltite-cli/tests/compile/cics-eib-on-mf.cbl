       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBNA.
      * A program of the run which gets the EIB passes its parameter
      * on to DL/I: the routine gets the EIB, and what it reads of it
      * cannot be told (CICS TS 5.3 APR SC34-7402-00, pp. 38-39).
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'EIBNB' USING DFHEIBLK
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBNA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBNB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T PIC X(85).
       PROCEDURE DIVISION USING T.
           CALL 'CBLTDLI' USING T
           GOBACK.
       END PROGRAM EIBNB.
