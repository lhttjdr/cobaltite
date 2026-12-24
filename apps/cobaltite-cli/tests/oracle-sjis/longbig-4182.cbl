       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLBIG.
      * A LONG of 40000 bytes, made in PL/SQL from a CLOB, into PIC
      * X(4). Java reads a LONG through DBMS_SQL as a VARCHAR2 of PL/SQL
      * of at most 32767 bytes, and refuses a longer one by the
      * actual_length of COLUMN_VALUE (PL/SQL Packages and Types
      * Reference 19, DBMS_SQL, GUID-4BD2A96C) before it takes any
      * byte (T0357, .java.out).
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
       01 BACK PIC X(40100).
       01 BACK-IND PIC S9(4) COMP.
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * A LONG of more than 32767 bytes: the text of a view (TEXT of
      * USER_VIEWS), made with a comment of 40000 bytes, as neither
      * PL/SQL nor a bind variable of JDBC takes so many bytes.
           EXEC SQL EXECUTE
             DECLARE
               C CLOB;
             BEGIN
               DBMS_LOB.CREATETEMPORARY(C, TRUE);
               DBMS_LOB.APPEND(C, 'CREATE OR REPLACE VIEW CBL_SJIS_LBV'
                 || ' AS SELECT 1 A FROM DUAL /* ');
               FOR J IN 1 .. 4 LOOP
                 DBMS_LOB.APPEND(C, RPAD('A', 10000, 'A'));
               END LOOP;
               DBMS_LOB.APPEND(C, ' */');
               EXECUTE IMMEDIATE C;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO BACK.
           EXEC SQL SELECT TEXT INTO :BACK:BACK-IND FROM USER_VIEWS
             WHERE VIEW_NAME = 'CBL_SJIS_LBV' END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BACK-IND TO SHOWN-N.
           DISPLAY "INDICATOR" SHOWN-N.
           DISPLAY "LONG" WITH NO ADVANCING.
           MOVE BACK TO BYTES.
           PERFORM SHOW-BYTES.
           DISPLAY "AT 40001" WITH NO ADVANCING.
           MOVE BACK(40001:4) TO BYTES.
           PERFORM SHOW-BYTES.
           EXEC SQL DROP VIEW CBL_SJIS_LBV END-EXEC.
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
