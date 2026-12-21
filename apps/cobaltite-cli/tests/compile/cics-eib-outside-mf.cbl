       IDENTIFICATION DIVISION.
       PROGRAM-ID. EIBOA.
      * The EIB passed BY REFERENCE by CALL to a routine which is not
      * a program of the run: what it reads of the EIB cannot be told,
      * so all its fields have to be known, and some never are (CICS
      * TS 5.3 APR SC34-7402-00, pp. 38-39). A name which is nothing
      * reads nothing; BY CONTENT the routine gets a copy.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NM PIC X(8).
       PROCEDURE DIVISION.
           DISPLAY 'before'
           CALL 'GONE' USING DFHEIBLK
               ON EXCEPTION DISPLAY 'nothing'
           END-CALL
           CALL 'EXTR' USING BY CONTENT EIBTRNID
           DISPLAY 'content'
           MOVE 'EXTR' TO NM
           CALL NM USING DFHEIBLK
           DISPLAY 'no'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM EIBOA.
