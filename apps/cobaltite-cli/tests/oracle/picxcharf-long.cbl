       IDENTIFICATION DIVISION.
       PROGRAM-ID. PICXCHARFLONG.
      * A PIC X of more than 2000 bytes, the most of a CHAR of SQL (SQL
      * Language Reference 23, "CHAR Data Type"), with PICX=CHARF, the
      * default, which sends it with its trailing blanks as a CHAR of
      * its size (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25; a
      * CHARF has up to 65535 bytes, 4-4): stored into a VARCHAR2 and
      * compared with a CHAR (T0352).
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
       01 BIG PIC X(2500).
       01 N PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_PICXL';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICXL (K NUMBER(4),
             V VARCHAR2(4000), C CHAR(3)) END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_PICXL MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           MOVE "AB" TO BIG.
           EXEC SQL INSERT INTO CBL_PICXL VALUES (1, :BIG, 'AB')
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT NVL(LENGTH(V), -1) INTO :N FROM CBL_PICXL
             WHERE K = 1 END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "STORED" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_PICXL
             WHERE C = :BIG END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "CHAR" SHOWN-N.
           EXEC SQL DROP TABLE CBL_PICXL END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
