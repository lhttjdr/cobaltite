      * Records behind a CD, as long as its area, which SEND takes the
      * text from and ACCEPT fills: they are not the CD.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CDRECS.
       DATA DIVISION.
       COMMUNICATION SECTION.
       CD I FOR INPUT.
       01 IREC.
          02 IHEAD PIC X(6).
          02 IREST PIC X(81).
       CD B FOR I-O.
       01 BREC.
          02 BDATE PIC 9(6).
          02 BREST PIC X(27).
       CD O FOR OUTPUT
           DESTINATION COUNT IS OCNT
           TEXT LENGTH IS OLEN
           STATUS KEY IS OSTAT
           SYMBOLIC DESTINATION IS ODEST.
       PROCEDURE DIVISION.
           MOVE 1 TO OCNT.
           MOVE 6 TO OLEN.
           MOVE "ORDERS" TO ODEST.
           MOVE 123456 TO BDATE.
           SEND O FROM BREC WITH EMI.
           DISPLAY OSTAT.
           ACCEPT IREC FROM DATE.
           DISPLAY IHEAD.
           STOP RUN.
