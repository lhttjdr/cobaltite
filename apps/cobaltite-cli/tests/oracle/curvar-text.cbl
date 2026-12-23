       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACVTEXT.
      * A DATE, RAW, LONG RAW, BINARY_FLOAT and BINARY_DOUBLE of a
      * cursor variable which a block opens, fetched into character host
      * variables: its first FETCH defines the columns as texts, so that
      * Oracle converts them as for any character host variable, a DATE
      * with the NLS formats of the session (Pro*COBOL Programmer's
      * Guide 10.2, 4-36; 23, 4.12), RAW and LONG RAW as hexadecimal
      * characters (23, 4.13.5), BINARY_FLOAT 1.5 as 1.5E+000. Java,
      * whose JDBC driver does not define the columns of a cursor
      * variable again, gives the same texts (convertedCell).
      * The same for BINARY_FLOAT and BINARY_DOUBLE of a cursor and of
      * SELECT INTO. The same with the answers of curvar-text.toml.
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
       01 CUR SQL-CURSOR.
       01 D PIC X(24).
       01 R PIC X(10).
       01 BF PIC X(24).
       01 BD PIC X(24).
       01 DN PIC X(24).
       01 DN-IND PIC S9(4) COMP.
       01 NB PIC X(24).
       01 NB-IND PIC S9(4) COMP.
       01 R-IND PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL ALTER SESSION SET NLS_DATE_FORMAT =
             'YYYY-MM-DD HH24:MI:SS' END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT
                 TO_DATE('2026-12-23 13:45:07',
                   'YYYY-MM-DD HH24:MI:SS'),
                 HEXTORAW('0102AB'), TO_BINARY_FLOAT(1.5),
                 TO_BINARY_DOUBLE(0.1), CAST(NULL AS DATE) FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :D, :R, :BF, :BD, :DN:DN-IND
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "D1  [" D "]"
           DISPLAY "R1  [" R "]"
           DISPLAY "BF1 [" BF "]"
           DISPLAY "BD1 [" BD "]"
           MOVE DN-IND TO SHOWN-N.
           DISPLAY "DN1" SHOWN-N.
           EXEC SQL CLOSE :CUR END-EXEC.
      * Another format and language of the session, and the values which
      * are no numbers.
           EXEC SQL ALTER SESSION SET NLS_DATE_FORMAT = 'DD-MON-YYYY'
             NLS_DATE_LANGUAGE = 'AMERICAN' END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT DATE '2026-12-23', BINARY_FLOAT_NAN,
                 BINARY_DOUBLE_INFINITY, TO_BINARY_FLOAT(-2.5),
                 CAST(NULL AS BINARY_FLOAT), CAST(NULL AS RAW(2))
                 FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :D, :BF, :BD, :DN, :NB:NB-IND,
             :R:R-IND END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "D2  [" D "]"
           DISPLAY "BF2 [" BF "]"
           DISPLAY "BD2 [" BD "]"
           DISPLAY "BF3 [" DN "]"
           MOVE NB-IND TO SHOWN-N.
           DISPLAY "NB2" SHOWN-N.
           MOVE R-IND TO SHOWN-N.
           DISPLAY "NR2" SHOWN-N.
           EXEC SQL CLOSE :CUR END-EXEC.
      * LONG RAW, which oracle.rs defines as a LONG.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_CVT_LR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_CVT_LR (L LONG RAW) END-EXEC.
           EXEC SQL INSERT INTO CBL_CVT_LR VALUES (HEXTORAW('ABCD'))
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT L FROM CBL_CVT_LR;
             END;
           END-EXEC.
           MOVE SPACES TO R.
           EXEC SQL FETCH :CUR INTO :R END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "LR  [" R "]"
           EXEC SQL CLOSE :CUR END-EXEC.
           EXEC SQL FREE :CUR END-EXEC.
           EXEC SQL DROP TABLE CBL_CVT_LR END-EXEC.
      * A cursor and SELECT INTO: the same texts.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT TO_BINARY_FLOAT(1.5), TO_BINARY_DOUBLE(0.1),
             CAST(NULL AS BINARY_DOUBLE)
             FROM DUAL END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :BF, :BD, :NB:NB-IND END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "BF4 [" BF "]"
           DISPLAY "BD4 [" BD "]"
           MOVE NB-IND TO SHOWN-N.
           DISPLAY "NB4" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SPACES TO BF.
           EXEC SQL SELECT TO_BINARY_FLOAT(-0.75) INTO :BF FROM DUAL
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "BF5 [" BF "]"
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
