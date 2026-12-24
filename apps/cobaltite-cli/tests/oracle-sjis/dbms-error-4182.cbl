       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLERR.
      * An error at the FETCH of a cursor with a LONG, which Java reads
      * through DBMS_SQL in a block of its own (FETCH_ROWS, PL/SQL
      * Packages and Types Reference 19, DBMS_SQL, GUID-B086571D;
      * T0357): ORA-01476 of the second row. SQLERRMC and SQLERRML are
      * those of OCI, which runs the query itself, without the lines
      * ORA-06512 of the block of DBMS_SQL.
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
       01 SHOWN-B PIC ZZ9.
       01 NK PIC S9(4) COMP.
       01 LL PIC X(4).
       01 QQ PIC S9(4) COMP.
       01 SHOWN-M PIC X(70).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * Messages in English, the same bytes in every run.
           EXEC SQL ALTER SESSION SET NLS_LANGUAGE = AMERICAN END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LERR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LERR (K NUMBER, L LONG)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LERR VALUES (1, 'AB') END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LERR VALUES (2, 'CD') END-EXEC.
           PERFORM SHOW-CODE.
      * A function of the user whose error has a line ORA-06512 of its
      * own, which OCI gives too and Java keeps.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'CREATE OR REPLACE FUNCTION'
                 || ' CBL_SJIS_LF'
                 || '(K NUMBER) RETURN NUMBER IS BEGIN'
                 || ' RETURN 1 / (K - 2)' || CHR(59) || ' END'
                 || CHR(59);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT K, L, 1 / (K - 2) FROM CBL_SJIS_LERR
           END-EXEC.
           EXEC SQL DECLARE C2 CURSOR FOR
             SELECT K, L, CBL_SJIS_LF(K) FROM CBL_SJIS_LERR
           END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 2 TIMES
             EXEC SQL FETCH C1 INTO :NK, :LL, :QQ END-EXEC
             PERFORM SHOW-MESSAGE
           END-PERFORM.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 2 TIMES
             EXEC SQL FETCH C2 INTO :NK, :LL, :QQ END-EXEC
             PERFORM SHOW-MESSAGE
           END-PERFORM.
           EXEC SQL CLOSE C2 END-EXEC.
           EXEC SQL DROP FUNCTION CBL_SJIS_LF END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_LERR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-MESSAGE.
           PERFORM SHOW-CODE.
           MOVE SQLERRML TO SHOWN-N.
           DISPLAY "SQLERRML" SHOWN-N.
           MOVE SPACES TO SHOWN-M.
           IF SQLCODE NOT = 0
             MOVE SQLERRMC TO SHOWN-M
           END-IF.
           DISPLAY "SQLERRMC " SHOWN-M.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
