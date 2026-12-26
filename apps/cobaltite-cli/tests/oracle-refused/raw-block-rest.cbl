       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBR.
      * A block of PL/SQL gives a VARRAW(4) host variable two bytes: it
      * gets them, but no page tells what the rest of its data gets, the
      * point USQ078 (Pro*COBOL Programmer's Guide 10.2, 4-8, 4-18). run
      * ends where the program uses the rest; compiled and Java are
      * refused at the block (T0541, T0526).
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
           MOVE X"000441424344" TO VR.
           EXEC SQL EXECUTE
             BEGIN
               :VR := HEXTORAW('3132');
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED [" VR "]".
           STOP RUN.
