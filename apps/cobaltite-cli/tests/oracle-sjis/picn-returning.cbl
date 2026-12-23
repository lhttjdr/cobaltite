       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISPICR.
      * RETURNING of an NVARCHAR2 into PIC N, at a database in JA16SJIS,
      * which lacks U+00E9: Pro*COBOL gets it in the national character
      * set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26,
      * 14.8.5), with run and compiled as an NVARCHAR2 bind, in Java as
      * a VARCHAR of the national form of use, so the character is not
      * replaced. NLS_NCHAR is AL16UTF16.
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
       01 SHOWN-N PIC -(8)9.
       01 NTXT PIC N(2).
       01 NTXT-HEX REDEFINES NTXT PIC X(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_PICR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_PICR (N NVARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_PICR VALUES (UNISTR('A'))
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL UPDATE CBL_SJIS_PICR SET N = UNISTR('\00E9')
             RETURNING N INTO :NTXT END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE NTXT-HEX
             WHEN X"00E90020" DISPLAY "RETURNED U+00E9"
             WHEN OTHER DISPLAY "RETURNED OTHER CHARACTERS"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_PICR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
