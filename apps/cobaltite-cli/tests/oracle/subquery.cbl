       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASUBQ.
      * Pro*COBOL with a database: a subquery as the table of INSERT,
      * UPDATE and DELETE (G E-23, E-40, E-64), whose clauses the notes
      * on updatable views do not judge (SQL Language Reference 23,
      * CREATE VIEW): the database decides whether its rows can be
      * changed. Without a database these are refused, so there is no
      * subquery.toml.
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
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SUB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SUB (A NUMBER(4), B NUMBER(4))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SUB VALUES (1, 10) END-EXEC.
           EXEC SQL INSERT INTO CBL_SUB VALUES (2, 20) END-EXEC.
           EXEC SQL INSERT INTO CBL_SUB VALUES (3, 30) END-EXEC.
           EXEC SQL COMMIT END-EXEC.
      * FOR UPDATE in the subquery.
           EXEC SQL DELETE FROM (SELECT A FROM CBL_SUB WHERE A = 1
             FOR UPDATE) END-EXEC.
           PERFORM SHOW-CODE.
      * FOR READ ONLY and WITH READ ONLY.
           EXEC SQL DELETE FROM (SELECT A FROM CBL_SUB FOR READ ONLY)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DELETE FROM (SELECT A FROM CBL_SUB WITH READ ONLY)
           END-EXEC.
           PERFORM SHOW-CODE.
      * MODEL.
           EXEC SQL DELETE FROM (SELECT A FROM CBL_SUB MODEL
             DIMENSION BY (A) MEASURES (B) RULES (B[1] = 0)) END-EXEC.
           PERFORM SHOW-CODE.
      * What is left.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_SUB END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "COUNT" SHOWN-N.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_SUB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
      * After an error SQLERRD(3) is undefined (G 10.2, 8-9).
           IF SQLCODE < 0
             DISPLAY "SQLCODE" SHOWN-N
           ELSE
             DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3)
           END-IF.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
