       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENVIRONMENT-UNDEFINED-MF.
      * Without the variable ACCEPT ... FROM ENVIRONMENT leaves the
      * item undefined (HRLHLHPDF801): a use of it ends the program.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NM PIC X(30) VALUE "COBALTITE_NOT_THERE".
       01 V PIC X(20) VALUE "old".
       PROCEDURE DIVISION.
           ACCEPT V FROM ENVIRONMENT NM
               ON EXCEPTION DISPLAY "NOT THERE"
           END-ACCEPT
           MOVE "new" TO V(1:3)
           DISPLAY V(1:3)
           DISPLAY V
           STOP RUN.
