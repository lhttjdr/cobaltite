       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISGLMLONG.
      * A message of the database whose X'8790' comes after the 70
      * bytes which SQLERRMC has (Pro*COBOL Programmer's Guide 19,
      * 8.3.4.4, 8-11): only what SQLERRMC gets counts, so Java, which
      * gets the message as characters, does what run does (T0323).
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
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_GLML';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_GLML (T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_GLML VALUES
             (UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))) END-EXEC.
           EXEC SQL EXECUTE
             DECLARE
               V VARCHAR2(10);
             BEGIN
               SELECT T INTO V FROM CBL_SJIS_GLML;
               RAISE_APPLICATION_ERROR(-20001, RPAD('X', 80, 'X') || V);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SQLERRML TO SHOWN-N.
           DISPLAY "SQLERRML" SHOWN-N.
           DISPLAY "SQLERRMC " SQLERRMC(1:20) " " SQLERRMC(61:10).
           EXEC SQL DROP TABLE CBL_SJIS_GLML END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
