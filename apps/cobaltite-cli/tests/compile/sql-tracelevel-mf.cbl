      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TRACELVL.
      * T0624: SET TRACELEVEL of OpenESQL writes no trace, which one
      * warning tells after the program (dkf1742952517148 of Visual
      * COBOL 12.0), and SET of a host variable is NONE without a
      * connection (dvh1742952516867).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 H PIC X(5).
       01 C PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL SET TRACELEVEL 2 END-EXEC
           EXEC SQL SET TRACELEVEL 6 END-EXEC
           EXEC SQL SET :H = CURRENT DATABASE END-EXEC
           MOVE SQLCODE TO C
           DISPLAY C '|' H
           STOP RUN.
