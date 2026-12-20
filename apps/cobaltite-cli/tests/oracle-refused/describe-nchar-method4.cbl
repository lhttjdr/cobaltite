       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANCHM4.
      * Pro*COBOL with a database, refused: DESCRIBE SELECT LIST into
      * the SQLDA of Method 4 of an NCHAR column, of which the guides
      * tell nothing for Method 4 (G 23, 11-8): NCHAR columns are an
      * Oracle extension of ANSI dynamic SQL (10.4), as oracle/ansinat
      * has them.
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
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 SELDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 SELDVAR OCCURS 3 TIMES.
             10 SELDV PIC S9(9) COMP.
             10 SELDFMT PIC S9(9) COMP.
             10 SELDVLN PIC S9(9) COMP.
             10 SELDFMTL PIC S9(4) COMP.
             10 SELDVTYP PIC S9(4) COMP.
             10 SELDI PIC S9(9) COMP.
             10 SELDH-VNAME PIC S9(9) COMP.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDI-VNAME PIC S9(9) COMP.
             10 SELDI-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDI-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDFCLP PIC S9(9) COMP.
             10 SELDFCRCP PIC S9(9) COMP.
       01 XSELDV. 05 SEL-DV OCCURS 3 TIMES PIC X(10).
       01 XSELDI. 05 SEL-DI OCCURS 3 TIMES PIC S9(9) COMP.
       01 XSELDHVNAME. 05 SEL-DH-VNAME OCCURS 3 TIMES PIC X(10).
       01 DYN-STATEMENT PIC X(60)
           VALUE "SELECT CAST('A' AS NCHAR(2)) N FROM DUAL".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE 3 TO SQLDNUM IN SELDSC.
           MOVE 10 TO SELDH-MAX-VNAMEL(1).
           CALL "SQLADR" USING SEL-DV(1) SELDV(1).
           CALL "SQLADR" USING SEL-DH-VNAME(1) SELDH-VNAME(1).
           CALL "SQLADR" USING SEL-DI(1) SELDI(1).
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL DESCRIBE SELECT LIST FOR S1 INTO SELDSC END-EXEC.
           DISPLAY SQLCODE.
           STOP RUN.
