       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISDBMS.
      * What Java reads through DBMS_SQL at a database in JA16SJIS
      * (T0357): a cursor with a LONG column, a bind variable and a
      * NUMBER and VARCHAR2 beside it, X'8790' and X'4182' in the LONG,
      * NULLs in the second row and NOT FOUND after it
      * (COLUMN_VALUE, PL/SQL Packages and Types Reference 19,
      * DBMS_SQL, GUID-4BD2A96C); a cursor variable with NUMBER,
      * CHAR and VARCHAR2 columns (TO_CURSOR_NUMBER, GUID-C105E213).
      * Pro*COBOL gets the bytes (Database Globalization Support Guide
      * 19, GUID-372A5104). Java refuses a cursor variable whose
      * VARCHAR2 column with X'4182' is beside a DATE: DBMS_SQL reads
      * only CHAR, VARCHAR2, LONG and NUMBER columns there (.java.out).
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
       01 CUR SQL-CURSOR.
       01 LOW PIC S9(4) COMP VALUE 1.
       01 NK PIC S9(4) COMP.
       01 CC PIC X(4).
       01 VV PIC X(4).
       01 VI PIC S9(4) COMP.
       01 LL PIC X(4).
       01 LI PIC S9(4) COMP.
       01 DD PIC X(20).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_DBMS';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_DBMS
             (K NUMBER, C CHAR(3), V VARCHAR2(10), L LONG)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_DBMS VALUES (1, 'AB',
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('87904182'))) END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_DBMS VALUES
             (2, 'CD', NULL, NULL) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT K, V, L FROM CBL_SJIS_DBMS WHERE K >= :LOW
             ORDER BY K END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 3 TIMES
             MOVE SPACES TO VV LL
             EXEC SQL FETCH C1 INTO :NK, :VV:VI, :LL:LI END-EXEC
             PERFORM SHOW-CODE
             IF SQLCODE = 0
               MOVE NK TO SHOWN-N
               DISPLAY "K" SHOWN-N
               MOVE VI TO SHOWN-N
               DISPLAY "V" SHOWN-N WITH NO ADVANCING
               MOVE VV TO BYTES
               PERFORM SHOW-BYTES
               MOVE LI TO SHOWN-N
               DISPLAY "L" SHOWN-N WITH NO ADVANCING
               MOVE LL TO BYTES
               PERFORM SHOW-BYTES
             END-IF
           END-PERFORM.
           EXEC SQL CLOSE C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT K, C, V FROM CBL_SJIS_DBMS
                 ORDER BY K;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 3 TIMES
             MOVE SPACES TO CC VV
             EXEC SQL FETCH :CUR INTO :NK, :CC, :VV:VI END-EXEC
             PERFORM SHOW-CODE
             IF SQLCODE = 0
               MOVE NK TO SHOWN-N
               DISPLAY "K" SHOWN-N
               DISPLAY "C" WITH NO ADVANCING
               MOVE CC TO BYTES
               PERFORM SHOW-BYTES
               MOVE VI TO SHOWN-N
               DISPLAY "V" SHOWN-N WITH NO ADVANCING
               MOVE VV TO BYTES
               PERFORM SHOW-BYTES
             END-IF
           END-PERFORM.
           EXEC SQL CLOSE :CUR END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT V, SYSDATE FROM CBL_SJIS_DBMS
                 WHERE K = 1;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO VV.
           EXEC SQL FETCH :CUR INTO :VV, :DD END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "V" WITH NO ADVANCING.
           MOVE VV TO BYTES.
           PERFORM SHOW-BYTES.
           EXEC SQL CLOSE :CUR END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_DBMS END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BYTES.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             COMPUTE SHOWN-B = FUNCTION ORD(BYTES(I:1)) - 1
             DISPLAY " " SHOWN-B WITH NO ADVANCING
           END-PERFORM.
           DISPLAY " ".
