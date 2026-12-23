       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNCV.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16 (.database file).
      * Cursor variables which PL/SQL opens, fetched into PIC N: their
      * first FETCH defines the columns which it puts into PIC N in the
      * national character set, as OPEN does for a cursor, since
      * CHARSET_PICN=NCHAR_CHARSET, the default, defines the PIC N
      * buffer by the National Character Set (Pro*COBOL Developer's
      * Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2, 4-34; a
      * cursor variable is fetched "as you would from a static
      * cursor", Programmer's Guide 10.2, 6-25). So e-acute, U+0101
      * and U+1F600, which JA16SJIS does not have, come whole: from a
      * block, in two FETCHes, with a column into PIC X beside, and
      * from a stored procedure, again after the block opens it anew.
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
       01 CUR1 SQL-CURSOR.
       01 CUR2 SQL-CURSOR.
       01 TXT PIC N(4).
       01 TXT-HEX REDEFINES TXT PIC X(8).
       01 OUT PIC X(4).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_PICNCV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICNCV (V VARCHAR2(20)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PICNCV
               VALUES (TO_CHAR(UNISTR('\00E9\0101')))
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE
                 'CREATE OR REPLACE PROCEDURE CBL_PICNCV_OPEN'
                 || '(C IN OUT SYS_REFCURSOR) IS BEGIN'
                 || ' OPEN C FOR SELECT V FROM CBL_PICNCV; END;';
             END;
           END-EXEC.
           EXEC SQL ALLOCATE :CUR1 END-EXEC.
           EXEC SQL ALLOCATE :CUR2 END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR1 FOR
                 SELECT TO_CHAR(UNISTR('\00E9\D83D\DE00')), 'AB'
                 FROM DUAL
                 UNION ALL
                 SELECT TO_CHAR(UNISTR('\0101\00E9')), 'CD' FROM DUAL
                 ORDER BY 2;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR1 INTO :TXT, :OUT END-EXEC.
           IF TXT-HEX = X'00E9D83DDE000020'
               DISPLAY "BLOCK ROW 1 WHOLE " OUT(1:2)
           ELSE
               DISPLAY "BLOCK ROW 1 NOT WHOLE"
           END-IF.
           EXEC SQL FETCH :CUR1 INTO :TXT, :OUT END-EXEC.
           IF TXT-HEX = X'010100E900200020'
               DISPLAY "BLOCK ROW 2 WHOLE " OUT(1:2)
           ELSE
               DISPLAY "BLOCK ROW 2 NOT WHOLE"
           END-IF.
           EXEC SQL FETCH :CUR1 INTO :TXT, :OUT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE :CUR1 END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               CBL_PICNCV_OPEN(:CUR2);
             END;
           END-EXEC.
           MOVE SPACES TO TXT-HEX.
           EXEC SQL FETCH :CUR2 INTO :TXT END-EXEC.
           IF TXT-HEX = X'00E9010100200020'
               DISPLAY "PROCEDURE WHOLE"
           ELSE
               DISPLAY "PROCEDURE NOT WHOLE"
           END-IF.
           EXEC SQL CLOSE :CUR2 END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR1 FOR SELECT 'EF', V FROM CBL_PICNCV;
             END;
           END-EXEC.
           MOVE SPACES TO TXT-HEX.
           EXEC SQL FETCH :CUR1 INTO :OUT, :TXT END-EXEC.
           IF TXT-HEX = X'00E9010100200020'
               DISPLAY "OPENED AGAIN WHOLE " OUT(1:2)
           ELSE
               DISPLAY "OPENED AGAIN NOT WHOLE"
           END-IF.
           EXEC SQL CLOSE :CUR1 END-EXEC.
           EXEC SQL FREE :CUR1 END-EXEC.
           EXEC SQL FREE :CUR2 END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP PROCEDURE CBL_PICNCV_OPEN';
             END;
           END-EXEC.
           EXEC SQL DROP TABLE CBL_PICNCV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
