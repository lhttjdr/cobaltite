       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANLS.
      * The text of host variables is in the character set of NLS_LANG,
      * here JA16SJIS, as the source is in Shift_JIS (nls.args). The
      * same with the answers of nls.toml, which tell NLS_LANG too.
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
       01 K PIC S9(4).
       01 NAME PIC X(10).
       01 BACK PIC X(10).
       01 SHORT PIC X(3).
       01 IND PIC S9(4) COMP.
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_NLS';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_NLS (K NUMBER(4),
             NAME VARCHAR2(20)) END-EXEC.
           PERFORM SHOW-CODE.
      * The bytes of the literal, in JA16SJIS, are two characters.
           MOVE 1 TO K. MOVE "‚ “ú" TO NAME.
           EXEC SQL INSERT INTO CBL_NLS VALUES (:K, :NAME) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT LENGTH(RTRIM(NAME)) INTO :N FROM CBL_NLS
             WHERE K = 1 END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "LENGTH" SHOWN-N.
      * Back in the bytes of JA16SJIS.
           EXEC SQL SELECT RTRIM(NAME) INTO :BACK FROM CBL_NLS
             WHERE K = 1 END-EXEC.
           IF BACK = X'82A093FA202020202020'
             DISPLAY "THE SAME BYTES"
           END-IF.
           PERFORM SHOW-CODE.
      * A literal of the statement, and a host variable in WHERE.
           EXEC SQL SELECT K INTO :N FROM CBL_NLS
             WHERE RTRIM(NAME) = '‚ “ú' END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BY THE LITERAL" SHOWN-N.
           EXEC SQL SELECT K INTO :N FROM CBL_NLS
             WHERE RTRIM(NAME) = RTRIM(:NAME) END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BY THE HOST VARIABLE" SHOWN-N.
      * Too long for SHORT: the indicator has the bytes of JA16SJIS.
           EXEC SQL SELECT RTRIM(NAME) INTO :SHORT:IND FROM CBL_NLS
             WHERE K = 1 END-EXEC.
           MOVE IND TO SHOWN-N.
           DISPLAY "INDICATOR" SHOWN-N.
           IF SHORT = X'82A020'
             DISPLAY "CUT BEFORE A CHARACTER"
           END-IF.
           IF SHORT = X'82A093'
             DISPLAY "CUT IN A CHARACTER"
           END-IF.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_NLS END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3) " " SQLWARN1.
