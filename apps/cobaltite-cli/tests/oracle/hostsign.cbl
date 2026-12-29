       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTSIGN.
      * Pro*COBOL with a database: -1/3 into a DISPLAY item without
      * decimals keeps the sign (design/probes/procobol-
      * sqlca/oci-9.txt). PHV-231.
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
          05 D PIC S9(3) SIGN LEADING SEPARATE.
       01 X REDEFINES G PIC X(4).
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL SELECT -1 / 3 INTO :D FROM DUAL END-EXEC.
           DISPLAY "[" X "]".
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
