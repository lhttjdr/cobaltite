       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRAWCUR.
      * CHAR and VARCHAR2 columns with X'4182' (a first byte of
      * JA16SJIS at the end), X'82' and X'8790', at a database in
      * JA16SJIS, fetched by a cursor FOR UPDATE OF with CURRENT OF,
      * by a query with two columns of one name and by SELECT *: with
      * NLS_LANG in the character set of the database Oracle converts
      * nothing (Database Globalization Support Guide 19,
      * GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
      * Java wraps each query so that the server gives the bytes by
      * UTL_RAW.CAST_TO_RAW (PL/SQL Packages and Types Reference 19,
      * UTL_RAW, GUID-E837A246), FOR UPDATE after it (T0334, T0337).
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
       01 KEY-N PIC S9(4) COMP.
       01 SHOWN-K PIC Z9.
       01 TXT PIC X(4).
       01 FIX PIC X(4).
       01 TXT-2 PIC X(4).
       01 T-HEX PIC X(8).
       01 HEX-IN PIC X(4).
       01 HEX-OUT PIC X(8).
       01 HEX-DIGITS PIC X(16) VALUE "0123456789ABCDEF".
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 I PIC 9(4) COMP.
       01 H PIC 9(4) COMP.
       01 L PIC 9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RAWCUR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RAWCUR
             (K NUMBER, T VARCHAR2(10), C CHAR(4))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_RAWCUR VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('82'))) END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_RAWCUR VALUES (2,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790')), 'AB')
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT K, T, C FROM CBL_SJIS_RAWCUR ORDER BY K
             FOR UPDATE OF T
           END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 2 TIMES
             MOVE SPACES TO TXT FIX
             EXEC SQL FETCH C1 INTO :KEY-N, :TXT, :FIX END-EXEC
             PERFORM SHOW-CODE
             MOVE TXT TO HEX-IN
             PERFORM SHOW-HEX
             MOVE HEX-OUT TO T-HEX
             MOVE FIX TO HEX-IN
             PERFORM SHOW-HEX
             MOVE KEY-N TO SHOWN-K
             DISPLAY "FETCHED " SHOWN-K " " T-HEX " " HEX-OUT
             IF KEY-N = 1
               EXEC SQL UPDATE CBL_SJIS_RAWCUR SET K = 11
                 WHERE CURRENT OF C1 END-EXEC
               PERFORM SHOW-CODE
             END-IF
           END-PERFORM.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SPACES TO TXT TXT-2.
           EXEC SQL SELECT A.T, B.T INTO :TXT, :TXT-2
             FROM CBL_SJIS_RAWCUR A, CBL_SJIS_RAWCUR B
             WHERE A.K = 11 AND B.K = 2 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           MOVE HEX-OUT TO T-HEX.
           MOVE TXT-2 TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "TWO T " T-HEX " " HEX-OUT.
           MOVE SPACES TO TXT FIX.
           EXEC SQL SELECT * INTO :KEY-N, :TXT, :FIX
             FROM CBL_SJIS_RAWCUR WHERE K = 11 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           MOVE HEX-OUT TO T-HEX.
           MOVE FIX TO HEX-IN.
           PERFORM SHOW-HEX.
           MOVE KEY-N TO SHOWN-K.
           DISPLAY "ALL " SHOWN-K " " T-HEX " " HEX-OUT.
           EXEC SQL DROP TABLE CBL_SJIS_RAWCUR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-HEX.
           MOVE SPACES TO HEX-OUT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE HEX-IN(I:1) TO PAIR-B
             DIVIDE PAIR-N BY 16 GIVING H REMAINDER L
             MOVE HEX-DIGITS(H + 1:1) TO HEX-OUT(I * 2 - 1:1)
             MOVE HEX-DIGITS(L + 1:1) TO HEX-OUT(I * 2:1)
           END-PERFORM.
