       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTNUM.
      * Pro*COBOL with a database: Numbers into and out of host
      * variables of each USAGE, at the limits, below 0 and with
      * decimals (Programmer's Guide 10.2, 4-5, 4-12 to 4-14, 4-31).
      * Rows of design/cases/procobol-host-variables.tsv. The rows are
      * read back by queries of the database, as text. Only the
      * database decides whether it can delete from the first query:
      * without it the program is refused there.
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
       01 N01-A PIC S9(4) COMP.
       01 N01-B PIC S9(9) COMP.
       01 N01-D PIC S9(18) COMP.
       01 N02-A PIC S9(5)V99 COMP-3.
       01 N02-B PIC S9(4) COMP-3.
       01 N02-D PIC SV9(3) COMP-3.
       01 N02-E PIC S9(18) PACKED-DECIMAL.
       01 N03-A PIC S9(3)V99 SIGN LEADING SEPARATE.
       01 N03-B PIC S9(3)V99 SIGN TRAILING SEPARATE.
       01 N03-D PIC S9(3)V99.
       01 N03-E PIC S9(3)V99 SIGN LEADING.
       01 N03-F PIC 9(3)V99.
       01 N04-A COMP-1.
       01 N04-B COMP-2.
       01 N04-X COMP-1.
       01 N04-Y COMP-2.
       01 N10-A PIC S9(4) COMP.
       01 N10-B PIC S9(9) COMP.
       01 N10-D PIC S9(18) COMP.
       01 N10-I PIC S9(4) COMP.
       01 N17-A PIC S9(18) COMP-3.
       01 N17-B PIC S9(18) COMP.
       01 N17-D PIC S9(18).
       01 N17-E PIC S9(16)V99 COMP-3.
       01 N17-Z PIC -(16)9.99.
       01 N21-A PIC X(8).
       01 N24-A PIC S9(5)V99 COMP-3 VALUE 10.50.
       01 N24-F COMP-2 VALUE 10.5E0.
       01 N24-N PIC S9(4) COMP.
       01 M10-A PIC X(8) VARYING.
       01 M10-B PIC X(5).
       01 M21-A PIC 9(4) COMP VALUE 9999.
       01 M21-B PIC 9(9) COMP.
       01 M28-G.
           05 M28-GK PIC S9(4) COMP.
           05 M28-GV PIC X(4).
           EXEC SQL DECLARE M28C1 CURSOR FOR SELECT K, V FROM CBL_M28
               END-EXEC.
       01 N11-A PIC S9(3)V99 COMP-3.
       01 N11-B PIC S9(3)V99 COMP-3.
       01 N11-D PIC S9(3)V99 COMP-3.
       01 M07-A PIC S9(3)V99 COMP-3.
           EXEC SQL VAR M07-A IS DECIMAL(5,2) END-EXEC.
       01 M07-B PIC S9(3)V99 SIGN LEADING SEPARATE.
           EXEC SQL VAR M07-B IS DISPLAY(5,2) END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * n01: S9(4), S9(9), S9(18) COMP sent, limits and negatives
      * (10.2 4-5, 4-12).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N01 (A NUMBER, B NUMBER, D NUMBER)
             END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE -9999 TO N01-A. MOVE 999999999 TO N01-B. MOVE
               -999999999999999999 TO N01-D.
           EXEC SQL INSERT INTO CBL_N01 VALUES (:N01-A, :N01-B, :N01-D)
             END-EXEC.
           PERFORM SHOW.
           MOVE 0 TO N01-A. MOVE -1 TO N01-B. MOVE 1 TO N01-D.
           EXEC SQL INSERT INTO CBL_N01 VALUES (:N01-A, :N01-B, :N01-D)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE N01-R CURSOR FOR SELECT A||' '||B||' '||D
             FROM CBL_N01 ORDER BY A END-EXEC.
           EXEC SQL OPEN N01-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N01-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N01-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N01 END-EXEC.
      * n02: COMP-3 with and without V sent, even number of digits,
      * negative, zero (10.2 4-5, 4-12).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N02'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N02 (I NUMBER, A NUMBER, B NUMBER,
             D NUMBER, E NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE -12345.67 TO N02-A. MOVE 1234 TO N02-B. MOVE -0.005 TO
               N02-D. MOVE 123456789012345678 TO N02-E.
           EXEC SQL INSERT INTO CBL_N02 VALUES (1, :N02-A, :N02-B,
             :N02-D, :N02-E) END-EXEC.
           PERFORM SHOW.
           MOVE 0.01 TO N02-A. MOVE -1 TO N02-B. MOVE 0 TO N02-D. MOVE
               -1 TO N02-E.
           EXEC SQL INSERT INTO CBL_N02 VALUES (2, :N02-A, :N02-B,
             :N02-D, :N02-E) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE N02-R CURSOR FOR SELECT
             A||' '||B||' '||D||' '||E FROM CBL_N02 ORDER BY I END-EXEC.
           EXEC SQL OPEN N02-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N02-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N02-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N02 END-EXEC.
      * n03: DISPLAY in the four signs and without a sign, sent (10.2
      * 4-12, 4-13).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N03'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N03 (I NUMBER, A NUMBER, B NUMBER,
             D NUMBER, E NUMBER, F NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE -123.45 TO N03-A N03-B N03-D N03-E. MOVE 543.21 TO
               N03-F.
           EXEC SQL INSERT INTO CBL_N03 VALUES (1, :N03-A, :N03-B,
             :N03-D, :N03-E, :N03-F) END-EXEC.
           PERFORM SHOW.
           MOVE 0.05 TO N03-A N03-B N03-D N03-E N03-F.
           EXEC SQL INSERT INTO CBL_N03 VALUES (2, :N03-A, :N03-B,
             :N03-D, :N03-E, :N03-F) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE N03-R CURSOR FOR SELECT
             A||' '||B||' '||D||' '||E||' '||F FROM CBL_N03 ORDER BY I
             END-EXEC.
           EXEC SQL OPEN N03-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N03-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N03-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N03 END-EXEC.
      * n04: COMP-1 and COMP-2 sent and fetched (10.2 4-5, 4-12).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N04'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N04 (A NUMBER, B NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE -2.5 TO N04-A. MOVE 0.125 TO N04-B.
           EXEC SQL INSERT INTO CBL_N04 VALUES (:N04-A, :N04-B)
             END-EXEC.
           PERFORM SHOW.
           MOVE 0 TO N04-X N04-Y.
           EXEC SQL SELECT A, B INTO :N04-X, :N04-Y FROM CBL_N04
             END-EXEC.
           PERFORM SHOW.
           MOVE N04-X TO N-ED. DISPLAY "#" N-ED.
           MOVE N04-Y TO N-ED. DISPLAY "#" N-ED.
           EXEC SQL DECLARE N04-R CURSOR FOR SELECT A||' '||B FROM
             CBL_N04 END-EXEC.
           EXEC SQL OPEN N04-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N04-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N04-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N04 END-EXEC.
      * n10: a fraction fetched into COMP is cut, both signs (10.2 4-5
      * INTEGER: the digits after the point are truncated).
           EXEC SQL SELECT 12.9, -12.9, 0.99 INTO :N10-A, :N10-B,
             :N10-D:N10-I FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE N10-A TO I-ED. DISPLAY "#" I-ED.
           MOVE N10-B TO I-ED. DISPLAY "#" I-ED.
           MOVE N10-D TO I-ED. DISPLAY "#" I-ED.
           MOVE N10-I TO I-ED. DISPLAY "#" I-ED.
      * n17: an 18-digit number fetched into COMP-3, COMP, DISPLAY
      * (10.2 4-12).
           EXEC SQL SELECT 987654321098765432, -987654321098765432,
             987654321098765432, -9876543210987654.32 INTO :N17-A,
             :N17-B, :N17-D, :N17-E FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE N17-A TO I-ED. DISPLAY "#" I-ED.
           MOVE N17-B TO I-ED. DISPLAY "#" I-ED.
           MOVE N17-D TO I-ED. DISPLAY "#" I-ED.
           MOVE N17-E TO N17-Z. DISPLAY "#" N17-Z.
      * n21: PIC X of digits sent to a NUMBER column, with blanks, and
      * no number (10.2 4-7).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N21'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N21 (A NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE "12.5" TO N21-A.
           EXEC SQL INSERT INTO CBL_N21 VALUES (:N21-A) END-EXEC.
           PERFORM SHOW.
           MOVE " -7 " TO N21-A.
           EXEC SQL INSERT INTO CBL_N21 VALUES (:N21-A) END-EXEC.
           PERFORM SHOW.
           MOVE "1E2" TO N21-A.
           EXEC SQL INSERT INTO CBL_N21 VALUES (:N21-A) END-EXEC.
           PERFORM SHOW.
           MOVE "ABC" TO N21-A.
           EXEC SQL INSERT INTO CBL_N21 VALUES (:N21-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE N21-R CURSOR FOR SELECT A FROM CBL_N21 ORDER
             BY 1 END-EXEC.
           EXEC SQL OPEN N21-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N21-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N21-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N21 END-EXEC.
      * n24: a number sent equals what the column has, in WHERE (10.2
      * 4-5).
           EXEC SQL SELECT COUNT(*) INTO :N24-N FROM DUAL WHERE 10.5 =
             :N24-A AND 10.5 = :N24-F END-EXEC.
           PERFORM SHOW.
           MOVE N24-N TO I-ED. DISPLAY "#" I-ED.
      * m10: a number fetched into VARYING; into X with exactly its
      * length (10.2 4-14, 4-21).
           EXEC SQL SELECT -12.5, -12.5 INTO :M10-A, :M10-B FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" M10-A-ARR(1:5) "][" M10-B "]".
           MOVE M10-A-LEN TO I-ED. DISPLAY "#" I-ED.
      * m21: unsigned COMP sent and fetched (10.2 4-13 note 4; readme
      * 8.0.5).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_M21'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_M21 (A NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_M21 VALUES (:M21-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT A INTO :M21-B FROM CBL_M21 END-EXEC.
           PERFORM SHOW.
           MOVE M21-B TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE M21-R CURSOR FOR SELECT A FROM CBL_M21
             END-EXEC.
           EXEC SQL OPEN M21-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH M21-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE M21-R END-EXEC.
           EXEC SQL DROP TABLE CBL_M21 END-EXEC.
      * m28: a group in the VALUES of a MERGE or SET of UPDATE is not
      * meant; a group in INTO of a FETCH (10.2 4-17).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_M28'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_M28 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_M28 VALUES (1,'v1') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL OPEN M28C1 END-EXEC.
           EXEC SQL FETCH M28C1 INTO :M28-G END-EXEC.
           PERFORM SHOW.
           DISPLAY M28-GV.
           MOVE M28-GK TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_M28 END-EXEC.
      * n11: a number with more decimals fetched into COMP-3 (10.2 4-5
      * DECIMAL (significant digits lost: truncated); measured by
      * OCI).
           EXEC SQL SELECT 1.005, 1.999, -1.999 INTO :N11-A, :N11-B,
             :N11-D FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE N11-A TO N-ED. DISPLAY "#" N-ED.
           MOVE N11-B TO N-ED. DISPLAY "#" N-ED.
           MOVE N11-D TO N-ED. DISPLAY "#" N-ED.
      * m07: VAR IS DECIMAL(5,2) and DISPLAY(5,2): rounded by the
      * scale (10.2 4-35: 3.456 becomes 3.46).
           EXEC SQL SELECT 3.456, -3.456 INTO :M07-A, :M07-B FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           MOVE M07-A TO N-ED. DISPLAY "#" N-ED.
           MOVE M07-B TO N-ED. DISPLAY "#" N-ED.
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
