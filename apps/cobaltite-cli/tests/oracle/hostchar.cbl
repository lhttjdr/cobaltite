       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTCHAR.
      * Pro*COBOL with a database: Texts and dates into and out of PIC
      * X and VARYING, cut and whole, and their indicators
      * (Programmer's Guide 10.2, 4-4, 4-18 to 4-25, 4-31, 5-2 to 5-4,
      * 8-9). Rows of design/cases/procobol-host-variables.tsv. The
      * rows are read back by queries of the database, as text. Only
      * the database decides whether it can delete from the first
      * query: without it the program is refused there.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 C03-A PIC X(12) VALUE "ABC".
       01 C04-A PIC X(5) VALUE "zzzzz".
       01 C04-I PIC S9(4) COMP VALUE 9.
       01 C07-A PIC X(5) VALUE "zzzzz".
       01 C07-I PIC S9(4) COMP VALUE 9.
       01 C08-A PIC X(10) VARYING.
       01 C09-A PIC X(5) VARYING.
       01 C09-I PIC S9(4) COMP VALUE 9.
       01 C13-A PIC X(4).
       01 C13-B PIC X(4).
       01 C14-A PIC X(9).
       01 C14-B PIC X(12).
       01 C14-D PIC X(7).
       01 C14-I PIC S9(4) COMP VALUE 5.
       01 C15-A PIC X(9) VALUE "29-DEC-26".
       01 C15-B PIC X(9) VALUE "YESTERDAY".
       01 P21-A PIC X(4) VALUE "zzzz".
       01 P21-I PIC S9(4) COMP.
       01 I03-K PIC S9(4) COMP.
       01 I03-V PIC X(4).
       01 I03-I PIC S9(4) COMP.
       01 I03-J PIC S9(4) COMP.
       01 I08-K PIC S9(4) COMP.
       01 I08-V PIC X(4).
       01 I08-I PIC S9(4) COMP.
       01 I08-J PIC S9(4) COMP.
       01 I09-K PIC S9(4) COMP.
       01 I09-V PIC X(4).
       01 I09-I PIC S9(4) COMP.
       01 I09-J PIC S9(4) COMP.
       01 I11-G.
           05 I11-A PIC X(2) VALUE "aa".
           05 I11-B PIC S9(4) COMP VALUE 5.
           05 I11-D PIC X(2) VALUE "dd".
       01 I11-GI PIC S9(4) COMP OCCURS 2 TIMES.
       01 I12-K PIC S9(4) COMP.
       01 I12-V PIC X(4).
       01 I12-I PIC S9(4) COMP.
       01 I12-J PIC S9(4) COMP.
       01 I14-V PIC X(2).
       01 I14-I PIC S9(4) COMP-5 VALUE 9.
       01 I14-J PIC S9(4) BINARY VALUE 9.
       01 M01-K PIC S9(4) COMP.
       01 M01-V PIC X(4).
       01 M01-I PIC S9(4) COMP.
       01 M01-J PIC S9(4) COMP.
       01 C01-A PIC X(8) VALUE "SALES".
       01 C01-B PIC X(8) VALUE SPACES.
       01 C11-A PIC X(8) VALUE "SALES".
       01 C11-V PIC X(10) VARYING.
       01 C11-N PIC S9(4) COMP.
       01 M22-A PIC X(4000) VALUE ALL "a".
       01 M22-B PIC X(4000).
       01 M22-N PIC S9(9) COMP.
       01 I02-K PIC S9(4) COMP.
       01 I02-V PIC X(4).
       01 I02-I PIC S9(4) COMP.
       01 I02-J PIC S9(4) COMP.
       01 I07-K PIC S9(4) COMP.
       01 I07-V PIC X(4).
       01 I07-I PIC S9(4) COMP.
       01 I07-J PIC S9(4) COMP.
       01 I07-P PIC S9(3)V99 COMP-3 VALUE 1.5.
       01 I13-A PIC X(5) VARYING.
       01 I13-I PIC S9(4) COMP.
       01 P17-A PIC N(4).
       01 P17-I PIC S9(4) COMP.
       01 M02-K PIC S9(4) COMP.
       01 M02-V PIC X(4).
       01 M02-I PIC S9(4) COMP.
       01 M02-J PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * c03: PIC X longer than the column (10.2 4-4: Oracle generates
      * an error).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C03'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C03 (V VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_C03 VALUES (:C03-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE C03-R CURSOR FOR SELECT COUNT(*) FROM
             CBL_C03 END-EXEC.
           EXEC SQL OPEN C03-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C03-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C03-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C03 END-EXEC.
      * c04: PIC X fetched: shorter is filled with blanks, longer is
      * cut with the length in the indicator (10.2 4-4, 4-19, 8-9).
           EXEC SQL SELECT 'ab' INTO :C04-A:C04-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C04-A "]".
           MOVE C04-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 'abcdefg' INTO :C04-A:C04-I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C04-A "]".
           MOVE C04-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 'x' INTO :C04-A:C04-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C04-A "]".
           MOVE C04-I TO I-ED. DISPLAY "#" I-ED.
      * c07: CHAR(10) column cut only of its blanks (10.2 4-4 (longer
      * than declared: truncated); measured by OCI).
           EXEC SQL SELECT CAST('ab' AS CHAR(10)) INTO :C07-A:C07-I FROM
             DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C07-A "]".
           MOVE C07-I TO I-ED. DISPLAY "#" I-ED.
      * c08: VARYING sent: the length field counts, blanks too; 0 is
      * NULL (10.2 4-21, 4-25; SQL Reference, Nulls).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C08'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C08 (I NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "ab  cd" TO C08-A-ARR. MOVE 4 TO C08-A-LEN.
           EXEC SQL INSERT INTO CBL_C08 VALUES (1, :C08-A) END-EXEC.
           PERFORM SHOW.
           MOVE 0 TO C08-A-LEN.
           EXEC SQL INSERT INTO CBL_C08 VALUES (2, :C08-A) END-EXEC.
           PERFORM SHOW.
           MOVE 10 TO C08-A-LEN.
           EXEC SQL INSERT INTO CBL_C08 VALUES (3, :C08-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE C08-R CURSOR FOR SELECT
             '['||V||'] '||NVL(TO_CHAR(LENGTHB(V)),'-') FROM CBL_C08
             ORDER BY I END-EXEC.
           EXEC SQL OPEN C08-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C08-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C08-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C08 END-EXEC.
      * c09: VARYING fetched: length, cut, trailing blank (10.2 4-21,
      * 4-25, 4-19).
           MOVE "zzzzz" TO C09-A-ARR.
           EXEC SQL SELECT 'ab' INTO :C09-A:C09-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C09-A-ARR(1:2) "]".
           MOVE C09-A-LEN TO I-ED. DISPLAY "#" I-ED.
           MOVE C09-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 'abcdefg' INTO :C09-A:C09-I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C09-A-ARR "]".
           MOVE C09-A-LEN TO I-ED. DISPLAY "#" I-ED.
           MOVE C09-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT 'ab ' INTO :C09-A:C09-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE C09-A-LEN TO I-ED. DISPLAY "#" I-ED.
           MOVE C09-I TO I-ED. DISPLAY "#" I-ED.
      * c13: LOW-VALUE and other bytes in PIC X, sent and fetched
      * (10.2 4-4: the number of bytes of the variable).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C13'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C13 (V VARCHAR2(4)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE X"41004200" TO C13-A.
           EXEC SQL INSERT INTO CBL_C13 VALUES (:C13-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT V INTO :C13-B FROM CBL_C13 END-EXEC.
           PERFORM SHOW.
           IF C13-A = C13-B DISPLAY "same".
           EXEC SQL DECLARE C13-R CURSOR FOR SELECT
             RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)) FROM CBL_C13 END-EXEC.
           EXEC SQL OPEN C13-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C13-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C13-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C13 END-EXEC.
      * c14: DATE fetched into PIC X(9), X(12), X(7) with an indicator
      * (10.2 4-31, 4-32, 4-34).
           EXEC SQL SELECT DATE '2026-12-29', DATE '2026-12-29', DATE
             '2026-12-29' INTO :C14-A, :C14-B, :C14-D:C14-I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C14-A "][" C14-B "][" C14-D "]".
           MOVE C14-I TO I-ED. DISPLAY "#" I-ED.
      * c15: PIC X sent to a DATE column, right and wrong (10.2 4-31,
      * 4-32).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C15'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C15 (D DATE) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_C15 VALUES (:C15-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_C15 VALUES (:C15-B) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE C15-R CURSOR FOR SELECT
             TO_CHAR(D,'YYYY-MM-DD HH24:MI:SS') FROM CBL_C15 END-EXEC.
           EXEC SQL OPEN C15-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C15-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C15-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C15 END-EXEC.
      * p21: trailing blanks of a VARCHAR2 column into PIC X; an all-
      * blank value (10.2 4-4).
           EXEC SQL SELECT '  ' INTO :P21-A:P21-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" P21-A "]".
           MOVE P21-I TO I-ED. DISPLAY "#" I-ED.
      * i03: NULL fetched with an indicator: -1, the PIC X keeps its
      * value (10.2 4-4, 4-18).
           MOVE "zz" TO I03-V. MOVE 9 TO I03-I.
           EXEC SQL SELECT 1, NULL INTO :I03-K, :I03-V:I03-I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" I03-V "]".
           MOVE I03-K TO I-ED. DISPLAY "#" I-ED.
           MOVE I03-I TO I-ED. DISPLAY "#" I-ED.
      * i08: UPDATE SET with an indicator of -1 (10.2 4-18, 5-2).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I08'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I08 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_I08 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_I08 VALUES (2,'v2') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "zz" TO I08-V. MOVE -1 TO I08-I. MOVE 2 TO I08-K.
           EXEC SQL UPDATE CBL_I08 SET V = :I08-V:I08-I WHERE K = :I08-K
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE I08-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_I08 ORDER BY K END-EXEC.
           EXEC SQL OPEN I08-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH I08-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE I08-R END-EXEC.
           EXEC SQL DROP TABLE CBL_I08 END-EXEC.
      * i09: indicator in WHERE: IS NULL tests it, = finds nothing
      * (10.2 5-4; 4-19 says an error at run time).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I09'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I09 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_I09 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_I09 VALUES (2,'v2') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "v1" TO I09-V. MOVE -1 TO I09-I.
           EXEC SQL SELECT K INTO :I09-K FROM CBL_I09 WHERE K = 1 AND
             :I09-V:I09-I IS NULL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT K INTO :I09-K FROM CBL_I09 WHERE V =
             :I09-V:I09-I END-EXEC.
           PERFORM SHOW.
           EXEC SQL DELETE FROM CBL_I09 WHERE V = :I09-V:I09-I END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT K INTO :I09-K FROM CBL_I09 WHERE K = 1 AND
             :I09-V:I09-J IS NOT NULL END-EXEC.
           PERFORM SHOW.
           EXEC SQL DROP TABLE CBL_I09 END-EXEC.
      * i11: a group with a table of indicators (10.2 4-20).
           EXEC SQL SELECT 'abc', NULL, 'x' INTO :I11-G:I11-GI FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" I11-A I11-D "]".
           MOVE I11-GI(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE I11-GI(2) TO I-ED. DISPLAY "#" I-ED.
      * i12: no row: host variable and indicator keep their values
      * (10.2 8-7).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I12'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I12 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_I12 VALUES (1,'v1') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "zz" TO I12-V. MOVE 9 TO I12-I.
           EXEC SQL SELECT V INTO :I12-V:I12-I FROM CBL_I12 WHERE K = 99
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" I12-V "]".
           MOVE I12-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_I12 END-EXEC.
      * i14: the indicator as COMP-5 and BINARY (10.2 4-19; Table
      * 4-6).
           EXEC SQL SELECT 'abcd', NULL INTO :I14-V:I14-I, :I14-V:I14-J
             FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE I14-I TO I-ED. DISPLAY "#" I-ED.
           MOVE I14-J TO I-ED. DISPLAY "#" I-ED.
      * m01: the word INDICATOR, with and without spaces (10.2 4-19).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_M01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_M01 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 1 TO M01-K. MOVE "ab" TO M01-V. MOVE -1 TO M01-I.
           EXEC SQL INSERT INTO CBL_M01 VALUES (:M01-K, :M01-V INDICATOR
             :M01-I) END-EXEC.
           PERFORM SHOW.
           MOVE 2 TO M01-K. MOVE 5 TO M01-I.
           EXEC SQL INSERT INTO CBL_M01 VALUES (:M01-K, :M01-V
             INDICATOR:M01-I) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT 'x', NULL INTO :M01-V INDICATOR :M01-I,
             :M01-K INDICATOR :M01-J FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE M01-I TO I-ED. DISPLAY "#" I-ED.
           MOVE M01-J TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE M01-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_M01 ORDER BY K END-EXEC.
           EXEC SQL OPEN M01-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH M01-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE M01-R END-EXEC.
           EXEC SQL DROP TABLE CBL_M01 END-EXEC.
      * c01: PIC X sent, CHARF (10.2 4-4, 4-24: trailing blanks stay
      * in VARCHAR2, CHAR is filled).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C01 (I NUMBER, V VARCHAR2(10), C
             CHAR(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_C01 VALUES (1, :C01-A, :C01-A)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_C01 VALUES (2, :C01-B, :C01-B)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE C01-R CURSOR FOR SELECT
             '['||V||'] '||LENGTHB(V)||' ['||C||']' FROM CBL_C01 ORDER
             BY I END-EXEC.
           EXEC SQL OPEN C01-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C01-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C01-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C01 END-EXEC.
      * c11: PIC X in WHERE against CHAR and VARCHAR2 columns, CHARF
      * (10.2 14-25; SQL Reference 10.2, blank-padded and nonpadded
      * comparison).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C11'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C11 (C CHAR(10), V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_C11 VALUES ('SALES','SALES')
             END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "SALES" TO C11-V-ARR. MOVE 5 TO C11-V-LEN.
           EXEC SQL SELECT COUNT(*) INTO :C11-N FROM CBL_C11 WHERE C =
             :C11-A END-EXEC.
           PERFORM SHOW.
           MOVE C11-N TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT COUNT(*) INTO :C11-N FROM CBL_C11 WHERE V =
             :C11-A END-EXEC.
           PERFORM SHOW.
           MOVE C11-N TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT COUNT(*) INTO :C11-N FROM CBL_C11 WHERE V =
             :C11-V END-EXEC.
           PERFORM SHOW.
           MOVE C11-N TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL SELECT COUNT(*) INTO :C11-N FROM CBL_C11 WHERE C =
             :C11-V END-EXEC.
           PERFORM SHOW.
           MOVE C11-N TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_C11 END-EXEC.
      * m22: a text of 32767 bytes to a CLOB column and of 4000 to
      * VARCHAR2 (10.2 4-4; SQL Reference).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_M22'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_M22 (V VARCHAR2(4000)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_M22 VALUES (:M22-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT V INTO :M22-B FROM CBL_M22 END-EXEC.
           PERFORM SHOW.
           IF M22-A = M22-B DISPLAY "same".
           EXEC SQL DECLARE M22-R CURSOR FOR SELECT LENGTH(V) FROM
             CBL_M22 END-EXEC.
           EXEC SQL OPEN M22-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH M22-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE M22-R END-EXEC.
           EXEC SQL DROP TABLE CBL_M22 END-EXEC.
      * i02: an indicator below -1 sent (10.2 4-18 names -1 and >=0
      * only).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I02'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I02 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 1 TO I02-K. MOVE "ab" TO I02-V. MOVE -2 TO I02-I.
           EXEC SQL INSERT INTO CBL_I02 VALUES (:I02-K, :I02-V:I02-I)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE I02-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_I02 ORDER BY K END-EXEC.
           EXEC SQL OPEN I02-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH I02-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE I02-R END-EXEC.
           EXEC SQL DROP TABLE CBL_I02 END-EXEC.
      * i07: NULL number with an indicator: the number is left (10.2
      * 4-18 (indeterminate)).
           MOVE 7 TO I07-K.
           EXEC SQL SELECT NULL, NULL INTO :I07-K:I07-I, :I07-P:I07-J
             FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE I07-I TO I-ED. DISPLAY "#" I-ED.
           MOVE I07-J TO I-ED. DISPLAY "#" I-ED.
           MOVE I07-K TO I-ED. DISPLAY "#" I-ED.
           MOVE I07-P TO N-ED. DISPLAY "#" N-ED.
      * i13: VARYING: NULL fetched with an indicator (10.2 4-18, 4-25;
      * the length measured by OCI).
           MOVE "zzzzz" TO I13-A-ARR. MOVE 5 TO I13-A-LEN.
           EXEC SQL SELECT NULL INTO :I13-A:I13-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" I13-A-ARR "]".
           MOVE I13-I TO I-ED. DISPLAY "#" I-ED.
           MOVE I13-A-LEN TO I-ED. DISPLAY "#" I-ED.
      * p17: PIC N fetched and sent (10.2 4-12, 4-30).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_P17'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_P17 (A NVARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT N'ab' INTO :P17-A FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_P17 VALUES (:P17-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT N'abcdef' INTO :P17-A:P17-I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           MOVE P17-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE P17-R CURSOR FOR SELECT LENGTH(A) FROM
             CBL_P17 END-EXEC.
           EXEC SQL OPEN P17-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH P17-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE P17-R END-EXEC.
           EXEC SQL DROP TABLE CBL_P17 END-EXEC.
      * m02: a space between a host variable and its indicator, in
      * INTO and in VALUES (10.2 4-19 (appended to its host
      * variable)).
           EXEC SQL SELECT 'x' INTO :M02-V :M02-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
      * After an error SQLERRD(3) is undefined (10.2 8-9, USQ118).
           MOVE 0 TO R-ED.
           IF SQLCODE NOT < 0 MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
