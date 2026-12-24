       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCURW.
      * An error at the FETCH of a cursor variable whose query, opened
      * by dynamic SQL in a block, has a function of its WITH: ORA-01476
      * in the function at the second row. Java reads the cursor
      * through DBMS_SQL (FETCH_ROWS, PL/SQL Packages and Types
      * Reference 19, DBMS_SQL, GUID-B086571D; T0357) and keeps the
      * line ORA-06512 of the function, which names no unit, as OCI
      * gives it, but not those of DBMS_SQL and of its own block, the
      * last ones (T0358).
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
       01 SHOWN-M PIC X(70).
       01 CUR SQL-CURSOR.
       01 TT PIC X(4).
       01 NN PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * Messages in English, the same bytes in every run.
           EXEC SQL ALTER SESSION SET NLS_LANGUAGE = AMERICAN END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CURW';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CURW (K NUMBER, T VARCHAR2(4))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_CURW VALUES (1, 'AB') END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_CURW VALUES (2, 'CD') END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR 'WITH FUNCTION F(N NUMBER) RETURN NUMBER'
                 || ' IS BEGIN RETURN 1 / N' || CHR(59) || ' END'
                 || CHR(59) || ' SELECT T, F(2 - K) FROM CBL_SJIS_CURW';
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 2 TIMES
             EXEC SQL FETCH :CUR INTO :TT, :NN END-EXEC
             PERFORM SHOW-MESSAGE
           END-PERFORM.
           EXEC SQL CLOSE :CUR END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_CURW END-EXEC.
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
