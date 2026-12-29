       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTLONG4.
      * Pro*COBOL with a database: a NUMBER of 39 or 40 digits, and
      * one of a few, in an SQLDA (Programmer's Guide 10.2, 4-5, 11-7,
      * 11-12, 11-14). PHV-222, PHV-228.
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
       01 E PIC -(6)9.9(4).
       01 C-ED PIC -(6)9.
       01 A PIC S9(4) COMP.
       01 B PIC S9(3)V9(4) COMP-3.
       01 B2 PIC S9(3)V9(4) COMP-3.
       01 FMT PIC X(6) VALUE "07.+04".
       01 STMT PIC X(50) VALUE
           "SELECT 2 / 3, -12 / 7, 1.99999 FROM DUAL".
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
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * DECIMAL (7), rounded with USQ128=unguaranteed; INTEGER (3) is
      * cut.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE 3 TO SQLDNUM IN SELDSC.
           MOVE 0 TO SELDI(1) SELDI(2) SELDI(3) SELDFMTL(2).
           MOVE 7 TO SELDVTYP(1) SELDVTYP(3).
           MOVE 4 TO SELDVLN(1) SELDVLN(3).
           MOVE 6 TO SELDFMTL(1) SELDFMTL(3).
           CALL "SQLADR" USING FMT SELDFMT(1).
           CALL "SQLADR" USING FMT SELDFMT(3).
           CALL "SQLADR" USING B SELDV(1).
           CALL "SQLADR" USING B2 SELDV(3).
           MOVE 3 TO SELDVTYP(2). MOVE 2 TO SELDVLN(2).
           CALL "SQLADR" USING A SELDV(2).
           EXEC SQL FETCH C1 USING DESCRIPTOR SELDSC END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE B TO E. DISPLAY "#" E.
           MOVE A TO E. DISPLAY "#" E.
           MOVE B2 TO E. DISPLAY "#" E.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
