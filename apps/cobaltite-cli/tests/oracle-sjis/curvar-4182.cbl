       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCURV.
      * A cursor variable whose VARCHAR2 column has X'4182' of
      * JA16SJIS, a first byte at the end. Pro*COBOL gets the bytes
      * (Database Globalization Support Guide 19, GUID-372A5104). The
      * driver gives the column only as characters, from which the
      * server drops X'82' at the end (GUID-B53EF51C), and the query
      * is in the block, so Java makes the cursor one of DBMS_SQL in
      * the block (TO_CURSOR_NUMBER, PL/SQL Packages and Types
      * Reference 19, GUID-C105E213) and reads each text as a RAW
      * (T0357). The first row has a NULL.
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
       01 BACK PIC X(4).
       01 BACK-IND PIC S9(4) COMP.
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CURV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CURV
             (K NUMBER, T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_CURV VALUES (1, NULL)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_CURV VALUES
             (2, UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT T FROM CBL_SJIS_CURV ORDER BY K;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL FETCH :CUR INTO :BACK:BACK-IND END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BACK-IND TO SHOWN-N.
           DISPLAY "INDICATOR" SHOWN-N.
           MOVE SPACES TO BACK.
           EXEC SQL FETCH :CUR INTO :BACK END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BACK TO BYTES.
           DISPLAY "FETCHED" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           EXEC SQL CLOSE :CUR END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_CURV END-EXEC.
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
