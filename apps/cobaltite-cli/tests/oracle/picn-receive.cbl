       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNR.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16 (.database file).
      * What a PIC N host variable gets comes in the national
      * character set: CHARSET_PICN=NCHAR_CHARSET, the default, defines
      * the PIC N buffer by the National Character Set (Pro*COBOL
      * Developer's Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2,
      * 4-34). So e-acute and U+1F600 of a VARCHAR2, which JA16SJIS
      * does not have (it makes e-acute "e"), come whole with SELECT
      * INTO, FETCH and RETURNING.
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
       01 TXT PIC N(4).
       01 TXT-HEX REDEFINES TXT PIC X(8).
       01 OUT PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_PICNR END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICNR (V VARCHAR2(20)) END-EXEC.
      * SELECT INTO: e-acute and U+1F600 of a VARCHAR2.
           EXEC SQL SELECT TO_CHAR(UNISTR('\00E9\D83D\DE00'))
               INTO :TXT FROM DUAL
           END-EXEC.
           IF TXT-HEX = X'00E9D83DDE000020'
               DISPLAY "SELECT WHOLE"
           ELSE
               DISPLAY "SELECT NOT WHOLE"
           END-IF.
      * FETCH: U+0101 and e-acute into PIC N, a text into PIC X.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT TO_CHAR(UNISTR('\0101\00E9')), 'AB' FROM DUAL
           END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :TXT, :OUT END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           IF TXT-HEX = X'010100E900200020'
               DISPLAY "FETCH WHOLE"
           ELSE
               DISPLAY "FETCH NOT WHOLE"
           END-IF.
           DISPLAY OUT(1:2).
      * A column of VARCHAR2(2 CHAR), with e-acute and U+1F600, which
      * PIC N holds in three UTF-16 codes: defined with its size in
      * bytes, as oracle.rs and Java do, it is not cut.
           EXEC SQL DROP TABLE CBL_PICNC END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICNC (V VARCHAR2(2 CHAR)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PICNC
               VALUES (TO_CHAR(UNISTR('\00E9\D83D\DE00')))
           END-EXEC.
           MOVE SPACES TO TXT-HEX.
           EXEC SQL SELECT V INTO :TXT FROM CBL_PICNC END-EXEC.
           IF TXT-HEX = X'00E9D83DDE000020'
               DISPLAY "COLUMN WHOLE"
           ELSE
               DISPLAY "COLUMN NOT WHOLE"
           END-IF.
           EXEC SQL DROP TABLE CBL_PICNC END-EXEC.
      * RETURNING ... INTO PIC N.
           EXEC SQL INSERT INTO CBL_PICNR
               VALUES (TO_CHAR(UNISTR('\00E9')))
               RETURNING V INTO :TXT
           END-EXEC.
           IF TXT-HEX = X'00E9002000200020'
               DISPLAY "RETURNING WHOLE"
           ELSE
               DISPLAY "RETURNING NOT WHOLE"
           END-IF.
           IF SQLCODE = 0 DISPLAY "SQLCODE 0" END-IF.
           EXEC SQL DROP TABLE CBL_PICNR END-EXEC.
           STOP RUN.
