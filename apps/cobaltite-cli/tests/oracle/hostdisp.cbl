       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTDISP.
      * Pro*COBOL with a database: numbers with more decimals, too
      * large, and below 0, into the kinds of DISPLAY (Programmer's
      * Guide 10.2, 4-12; Error Messages 10.2, ORA-24353, ORA-24355;
      * design/probes/procobol-sqlca/oci-13.txt). PHV-013, PHV-239 to
      * PHV-241.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 G.
          05 A PIC S9(3) SIGN LEADING SEPARATE VALUE 5.
          05 B PIC S9(3) SIGN TRAILING SEPARATE VALUE 5.
          05 C PIC S9(3) VALUE 5.
          05 D PIC S9(3) SIGN LEADING VALUE 5.
          05 E PIC 9(3) VALUE 5.
       01 X REDEFINES G.
          05 XA PIC X(4).
          05 XB PIC X(4).
          05 XC PIC X(3).
          05 XD PIC X(3).
          05 XE PIC X(3).
       01 L PIC -(5)9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * One statement for all: cut in the first, rounded in the others.
           EXEC SQL SELECT 2.5, -2.5, 2.5, -2.5, 2.5 INTO
             :A, :B, :C, :D, :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " XA XB XC XD XE.
      * Below one unit: 0, but from 0.9995; the sign stays.
           EXEC SQL SELECT -0.9999 INTO :A FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XA "]".
           EXEC SQL SELECT -0.9994 INTO :B FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XB "]".
           EXEC SQL SELECT -0.9 INTO :C FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XC "]".
           EXEC SQL SELECT -0.5 INTO :D FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XD "]".
           EXEC SQL SELECT 0.51 INTO :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XE "]".
           EXEC SQL SELECT 0.9995 INTO :C FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XC "]".
           EXEC SQL SELECT -0.9999 INTO :B FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XB "]".
      * Too large, also only as it is rounded.
           EXEC SQL SELECT 1000 INTO :A FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XA "]".
           EXEC SQL SELECT 999.9 INTO :A FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XA "]".
           EXEC SQL SELECT 1000 INTO :B FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XB "]".
           EXEC SQL SELECT 999.5 INTO :B FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XB "]".
           EXEC SQL SELECT 1000 INTO :C FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XC "]".
           EXEC SQL SELECT 999.5 INTO :C FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XC "]".
           EXEC SQL SELECT 99.5 INTO :D FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XD "]".
           EXEC SQL SELECT 1000 INTO :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XE "]".
      * Below 0 without a sign.
           EXEC SQL SELECT -1.5 INTO :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XE "]".
           EXEC SQL SELECT -0.4 INTO :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XE "]".
           EXEC SQL SELECT -1000 INTO :E FROM DUAL END-EXEC.
           MOVE SQLCODE TO L. DISPLAY L " " SQLERRMC(1:9) " [" XE "]".
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
