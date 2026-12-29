       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGSQLDADEC.
      * Pro*COBOL with a database: a number with more decimals than
      * the format of a DECIMAL in an SQLDA, the point USQ128
      * (Programmer's Guide 10.2, 11-14 against 4-5). PHV-228.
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
       01 B PIC S9(3)V9(4) COMP-3.
       01 FMT PIC X(6) VALUE "07.+04".
       01 STMT PIC X(50) VALUE
           "SELECT 1.99999 FROM DUAL".
       01 SELDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 SELDVAR OCCURS 1 TIMES.
             10 SELDV PIC S9(9) COMP.
             10 SELDFMT PIC S9(9) COMP.
             10 SELDVLN PIC S9(9) COMP.
             10 SELDFMTL PIC S9(4) COMP.
             10 SELDVTYP PIC S9(4) COMP.
             10 SELDI PIC S9(9) COMP.
             10 SELDH-VNAME PIC S9(9) COMP.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE 1 TO SQLDNUM IN SELDSC. MOVE 0 TO SELDI(1).
           MOVE 7 TO SELDVTYP(1). MOVE 4 TO SELDVLN(1).
           MOVE 6 TO SELDFMTL(1).
           CALL "SQLADR" USING FMT SELDFMT(1).
           CALL "SQLADR" USING B SELDV(1).
           EXEC SQL FETCH C1 USING DESCRIPTOR SELDSC END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
