       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACOMP5MF.
      * With the rules of Micro Focus a number goes into a COMP-5
      * host variable by its bytes, also beyond its PICTURE: an
      * INTEGER "is a signed, 2-byte, 4-byte, or 8-byte binary
      * number" (Pro*COBOL Programmer's Guide 10.2, 4-5, 4-31), and
      * COMP-5 holds what its storage has space for
      * (HRLHLHCLANU943). In and out by INSERT, SELECT INTO, a
      * FETCH into a table and a block (T0647). An item without a
      * sign is "a 2 or 4 byte unsigned integer" (readme of
      * Pro*COBOL 8.0.5, w28.htm).
      * The same with the answers of comp5mf.toml.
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
       01 H PIC S9(4) COMP-5.
       01 F PIC S9(9) COMP-5.
       01 D PIC S9(18) COMP-5.
       01 HT-TAB.
          05 HT PIC S9(4) COMP-5 OCCURS 2.
       01 U PIC 9(4) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 ROW-TEXT PIC X(40).
       01 SHOWN-N PIC -(19)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_COMP5MF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_COMP5MF (ID NUMBER(4) NOT NULL,
             A NUMBER, B NUMBER, C NUMBER) END-EXEC.
           EXEC SQL INSERT INTO CBL_COMP5MF VALUES
             (1, 32767, 2147483647, 9223372036854775807) END-EXEC.
      * In: what SELECT INTO put there goes back.
           EXEC SQL SELECT A, B, C INTO :H, :F, :D FROM CBL_COMP5MF
             WHERE ID = 1 END-EXEC.
           PERFORM SHOW-ALL.
           MOVE -32768 TO H.
           EXEC SQL INSERT INTO CBL_COMP5MF VALUES
             (2, :H, :F, :D) END-EXEC.
           EXEC SQL SELECT A, B, C INTO :H, :F, :D FROM CBL_COMP5MF
             WHERE ID = 2 END-EXEC.
           PERFORM SHOW-ALL.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT A FROM CBL_COMP5MF ORDER BY ID END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :HT END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE HT(1) TO SHOWN-N.
           DISPLAY "HT(1) " SHOWN-N.
           MOVE HT(2) TO SHOWN-N.
           DISPLAY "HT(2) " SHOWN-N.
           MOVE 1 TO H.
           EXEC SQL EXECUTE
             BEGIN :H := :H + 12344; END;
           END-EXEC.
           MOVE H TO SHOWN-N.
           DISPLAY "H " SHOWN-N.
           EXEC SQL INSERT INTO CBL_COMP5MF VALUES
             (3, 65535, 4294967295, 0) END-EXEC.
           EXEC SQL SELECT A, B INTO :U, :W FROM CBL_COMP5MF
             WHERE ID = 3 END-EXEC.
           PERFORM SHOW-UNSIGNED.
           MOVE 40000 TO U.
           MOVE 3000000000 TO W.
           EXEC SQL INSERT INTO CBL_COMP5MF VALUES
             (4, :U, :W, 0) END-EXEC.
      * As the database has them.
           EXEC SQL SELECT TO_CHAR(A) || ' ' || TO_CHAR(B)
             INTO :ROW-TEXT FROM CBL_COMP5MF WHERE ID = 4 END-EXEC.
           DISPLAY "SENT " ROW-TEXT(1:16).
           EXEC SQL SELECT A, B INTO :U, :W FROM CBL_COMP5MF
             WHERE ID = 4 END-EXEC.
           PERFORM SHOW-UNSIGNED.
           EXEC SQL DROP TABLE CBL_COMP5MF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-UNSIGNED.
           MOVE U TO SHOWN-N.
           DISPLAY "U " SHOWN-N.
           MOVE W TO SHOWN-N.
           DISPLAY "W " SHOWN-N.
       SHOW-ALL.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE " SHOWN-N.
           MOVE H TO SHOWN-N.
           DISPLAY "H " SHOWN-N.
           MOVE F TO SHOWN-N.
           DISPLAY "F " SHOWN-N.
           MOVE D TO SHOWN-N.
           DISPLAY "D " SHOWN-N.
