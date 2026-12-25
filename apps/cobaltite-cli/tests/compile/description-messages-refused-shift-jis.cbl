      * A message of `communication` with a character which Shift_JIS
      * has two codes for (X'81BE' and X'879B') is refused, naming it,
      * before the program gets it (GUID-12D27CD2; atcomm of Server
      * Express 4.0 SP2).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MCSREF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(20).
       COMMUNICATION SECTION.
       CD INQ FOR INPUT
           SYMBOLIC QUEUE IS IN-QUEUE
           TEXT LENGTH IS IN-LEN
           STATUS KEY IS IN-STATUS.
       PROCEDURE DIVISION.
           DISPLAY "STARTED".
           MOVE "ORDERS" TO IN-QUEUE.
           RECEIVE INQ MESSAGE INTO X.
           DISPLAY "RECEIVED".
           STOP RUN.
