       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORABNDDV.
      * NLS_LANG AL32UTF8, the character set of the database, which
      * keeps the bytes of a host variable as they are (Database
      * Globalization Support Guide 19, GUID-372A5104), also X'FF',
      * which is no character of it: here from the data buffer of a
      * bind variable of Method 4, of the external datatype VARCHAR2
      * (1) (Pro*COBOL Programmer's Guide 10.2, Table 11-2 on 11-12).
      * Java sends them as an oracle.sql.CHAR of AL32UTF8 (T0323).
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
       01 BNDDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 BNDDVAR OCCURS 1 TIMES.
             10 BNDDV PIC S9(9) COMP.
             10 BNDDFMT PIC S9(9) COMP.
             10 BNDDVLN PIC S9(9) COMP.
             10 BNDDFMTL PIC S9(4) COMP.
             10 BNDDVTYP PIC S9(4) COMP.
             10 BNDDI PIC S9(9) COMP.
             10 BNDDH-VNAME PIC S9(9) COMP.
             10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDI-VNAME PIC S9(9) COMP.
             10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDFCLP PIC S9(9) COMP.
             10 BNDDFCRCP PIC S9(9) COMP.
       01 BND-DI PIC S9(9) COMP.
       01 BND-DV PIC X(4).
       01 BND-DH-VNAME PIC X(10).
       01 BND-DI-VNAME PIC X(10).
       01 DYN-STATEMENT PIC X(80).
       01 HEX PIC X(8).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_BNDDV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_BNDDV (K NUMBER(4), V VARCHAR2(6))
           END-EXEC.
      * Only the database knows this statement (lobvarchar.cbl).
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_BNDDV MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           MOVE "INSERT INTO CBL_BNDDV (V) VALUES (:V)"
             TO DYN-STATEMENT.
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           MOVE 1 TO SQLDNUM IN BNDDSC.
           MOVE 10 TO BNDDH-MAX-VNAMEL(1) BNDDI-MAX-VNAMEL(1).
           MOVE 0 TO BNDDFMTL(1) BND-DI.
           MOVE SPACES TO BND-DH-VNAME BND-DI-VNAME.
           CALL "SQLADR" USING BND-DV BNDDV(1).
           CALL "SQLADR" USING BND-DH-VNAME BNDDH-VNAME(1).
           CALL "SQLADR" USING BND-DI BNDDI(1).
           CALL "SQLADR" USING BND-DI-VNAME BNDDI-VNAME(1).
           EXEC SQL DESCRIBE BIND VARIABLES FOR S1 INTO BNDDSC
           END-EXEC.
           MOVE SQLDFND IN BNDDSC TO SQLDNUM IN BNDDSC.
           MOVE 1 TO BNDDVTYP(1).
           MOVE 4 TO BNDDVLN(1).
           MOVE X'E38182FF' TO BND-DV.
           EXEC SQL EXECUTE S1 USING DESCRIPTOR BNDDSC END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)) INTO :HEX
             FROM CBL_BNDDV END-EXEC.
           DISPLAY "METHOD 4 " HEX.
           EXEC SQL DROP TABLE CBL_BNDDV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
