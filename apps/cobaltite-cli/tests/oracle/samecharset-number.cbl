       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORABYTE9.
      * NLS_LANG AL32UTF8, the character set of the database, which
      * keeps X'E38182FF' of UTL_RAW as it is (GUID-372A5104). A
      * numeric host variable takes the number which its characters
      * write; one which is not ASCII is in no number, so
      * X'FF', which is none of AL32UTF8, is ORA-03400 as X'E38182' is
      * (Programmer's Guide 10.2, 4-31; design/probes/procobol-sqlca/
      * oci-18.txt), with `run`, compiled and in Java, which gets the
      * bytes by getBytes of the JDBC driver (docs/evidence/sql.md
      * #jdbc-bytes). PHV-259.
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
       01 NUM PIC S9(4) COMP VALUE 7.
       01 S-ED PIC -(5)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * Only the database decides whether it can delete from this.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_BYTES9';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_BYTES9 (V VARCHAR2(6)) END-EXEC.
           EXEC SQL INSERT INTO CBL_BYTES9 VALUES (
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')))
             END-EXEC.
           EXEC SQL SELECT V INTO :NUM FROM CBL_BYTES9 END-EXEC.
           MOVE SQLCODE TO S-ED. DISPLAY "# " S-ED WITH NO ADVANCING.
           MOVE NUM TO S-ED. DISPLAY " " S-ED.
           EXEC SQL DROP TABLE CBL_BYTES9 END-EXEC.
           STOP RUN.
