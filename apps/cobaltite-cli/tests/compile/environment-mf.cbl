       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENVIRONMENT-MF.
      * Format 6 of ACCEPT for Micro Focus, ACCEPT ... FROM ENVIRONMENT,
      * with what DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE
      * set, and a variable which is not there, after which V is
      * undefined and not read.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NM PIC X(30).
       01 V PIC X(20).
       PROCEDURE DIVISION.
           MOVE "COBALTITE_NOT_THERE" TO NM
           MOVE "old" TO V
           ACCEPT V FROM ENVIRONMENT NM
               ON EXCEPTION DISPLAY "NOT THERE"
               NOT ON EXCEPTION DISPLAY "THERE [" V "]"
           END-ACCEPT
           DISPLAY "COBALTITE_TEST_X" UPON ENVIRONMENT-NAME
           DISPLAY "X1  " UPON ENVIRONMENT-VALUE
           MOVE "COBALTITE_TEST_X" TO NM
           ACCEPT V FROM ENVIRONMENT NM
               ON EXCEPTION DISPLAY "NOT THERE"
               NOT ON EXCEPTION DISPLAY "THERE [" V "]"
           END-ACCEPT
           STOP RUN.
