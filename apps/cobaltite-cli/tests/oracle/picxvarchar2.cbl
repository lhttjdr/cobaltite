       IDENTIFICATION DIVISION.
       PROGRAM-ID. PICXVARCHAR2.
      * PICX=VARCHAR2 (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25):
      * CHARF, the default, sends a PIC X host variable with its
      * trailing blanks, as a CHAR, which Oracle compares blank-padded
      * with a CHAR (SQL Language Reference 23, "Blank-Padded and
      * Nonpadded Comparison Semantics"); VARCHAR2 sends it without
      * them, so that one of only blanks is NULL (T0352).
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
       01 NAME PIC X(5).
       01 N PIC S9(4).
       01 L PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_PICXV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICXV
             (K NUMBER(4), V VARCHAR2(10), C CHAR(10))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_PICXV MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           MOVE "AB" TO NAME.
           EXEC SQL INSERT INTO CBL_PICXV VALUES (1, :NAME, :NAME)
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO NAME.
           EXEC SQL INSERT INTO CBL_PICXV VALUES (2, :NAME, NULL)
           END-EXEC.
           PERFORM SHOW-CODE.
      * The lengths which are stored, NULL as -1.
           EXEC SQL SELECT NVL(LENGTH(V), -1) INTO :L FROM CBL_PICXV
             WHERE K = 1 END-EXEC.
           MOVE L TO SHOWN-N.
           DISPLAY "STORED 1" SHOWN-N.
           EXEC SQL SELECT NVL(LENGTH(V), -1) INTO :L FROM CBL_PICXV
             WHERE K = 2 END-EXEC.
           MOVE L TO SHOWN-N.
           DISPLAY "STORED 2" SHOWN-N.
      * AB with its blanks equals AB of a CHAR(10) only blank-padded.
           MOVE "AB" TO NAME.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_PICXV
             WHERE C = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "CHAR" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_PICXV
             WHERE V = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "VARCHAR2" SHOWN-N.
      * A block has the blanks too.
           EXEC SQL EXECUTE
             BEGIN
               :L := LENGTH(:NAME);
             END;
           END-EXEC.
           MOVE L TO SHOWN-N.
           DISPLAY "BLOCK" SHOWN-N.
           EXEC SQL DROP TABLE CBL_PICXV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
