       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANLSS.
      * The language and territory of the session are those of NLS_LANG
      * of the description (nlssession.database), JAPANESE_JAPAN, and
      * not those of the environment of the process or of the JVM
      * (Database Globalization Support Guide 19, GUID-86A29834,
      * GUID-7ADAF88C). SQLERRMC and SQLERRML, and SQLGLM, are in bytes
      * of JA16SJIS (Pro*COBOL Programmer's Guide 19, 8.3.4.4, 8-11).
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
       01 V PIC X(30).
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       01 MSG PIC X(200).
       01 MAX-SIZE PIC S9(9) COMP VALUE 200.
       01 MSG-LEN PIC S9(9) COMP.
       01 ML PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT VALUE INTO :V FROM NLS_SESSION_PARAMETERS
             WHERE PARAMETER = 'NLS_LANGUAGE' END-EXEC.
           DISPLAY "LANGUAGE " V.
           EXEC SQL SELECT VALUE INTO :V FROM NLS_SESSION_PARAMETERS
             WHERE PARAMETER = 'NLS_TERRITORY' END-EXEC.
           DISPLAY "TERRITORY " V.
      * The date format of the territory JAPAN.
           EXEC SQL SELECT TO_CHAR(DATE '2026-12-23') INTO :V FROM DUAL
           END-EXEC.
           DISPLAY "DATE " V.
      * A message of the database in Japanese, in bytes of JA16SJIS.
           EXEC SQL SELECT 1 INTO :N FROM CBL_NO_SUCH_TABLE END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SQLERRML TO ML.
           CALL "SQLGLM" USING MSG MAX-SIZE MSG-LEN.
           IF MSG-LEN > 70 AND ML NOT > 70 AND ML > 68
             DISPLAY "SQLERRML 69 OR 70 OF A LONGER MESSAGE"
           END-IF.
           IF SQLERRMC(1:ML) = MSG(1:ML)
             DISPLAY "SQLERRMC IS THE START OF SQLGLM"
           END-IF.
      * The first character after "ORA-00942: " in JA16SJIS.
           IF SQLERRMC(1:11) = "ORA-00942: " AND SQLERRMC(12:1) > X'80'
             DISPLAY "NOT ASCII AFTER THE CODE"
           END-IF.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
