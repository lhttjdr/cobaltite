       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBL.
      * A block of PL/SQL gives a VARRAW(4) host variable three bytes,
      * where its length field was 2 before it: the point USQ096
      * (Pro*COBOL Programmer's Guide 19c, 6.1.2; 10.2, 6-1, 6-8).
      * Before T0526 a RAW host variable in a block was refused.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 VR PIC X(6).
           EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE X"00020102ABFF" TO VR.
           EXEC SQL EXECUTE
             BEGIN
               :VR := UTL_RAW.CONCAT(:VR, HEXTORAW('03'));
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
