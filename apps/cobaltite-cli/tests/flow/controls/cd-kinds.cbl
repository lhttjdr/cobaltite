      * The three kinds of a CD: with names for some fields, and with a
      * record behind the CD which describes the area again.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CDKINDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(8) VALUE "HELLO".
       COMMUNICATION SECTION.
       CD I FOR INPUT
           SYMBOLIC QUEUE IS IQ
           SYMBOLIC SOURCE IS ISRC
           TEXT LENGTH IS ILEN
           STATUS KEY IS ISTAT
           MESSAGE COUNT IS ICNT.
       CD O FOR OUTPUT
           DESTINATION COUNT IS OCNT
           TEXT LENGTH IS OLEN
           STATUS KEY IS OSTAT
           ERROR KEY IS OERR
           SYMBOLIC DESTINATION IS ODEST.
       CD B FOR I-O.
       01 BREC.
          02 BDATE PIC 9(6).
          02 BREST PIC X(27).
       PROCEDURE DIVISION.
           MOVE "ORDERS" TO IQ.
           MOVE "T1" TO ISRC.
           ENABLE INPUT I WITH KEY "KEY1".
           ENABLE INPUT TERMINAL I WITH KEY "KEY1".
           MOVE 1 TO OCNT.
           MOVE 5 TO OLEN.
           MOVE "ORDERS" TO ODEST.
           SEND O FROM X WITH EMI.
           DISPLAY OSTAT.
           ACCEPT I MESSAGE COUNT.
           DISPLAY ICNT ISTAT.
           RECEIVE I MESSAGE INTO X.
           DISPLAY X ILEN ISTAT.
           MOVE SPACES TO BREC.
           PURGE B.
           DISPLAY BREST.
           STOP RUN.
