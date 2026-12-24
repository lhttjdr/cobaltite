       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICN.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16 (.database file).
      * A PIC N host variable goes as an NVARCHAR2: CHARSET_PICN=
      * NCHAR_CHARSET, the default, converts the PIC N bind buffer by
      * the National Character Set of the server (Pro*COBOL Developer's
      * Guide 26, 14.8.5; Programmer's Guide 12.2, 4.9.6.2, 4-34). So
      * e-acute and U+1F600, which JA16SJIS does not have, reach the
      * database, and what a block gives back to it comes back whole.
      * PICX=VARCHAR2 (.args): with CHARF, OUT, which the block gives
      * a value, would be USQ048 at this database of another character
      * set than NLS_LANG (T0387), which this program is not about.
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
       01 IND PIC S9(4) COMP.
       01 OUT PIC X(20).
       01 LEN PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * e-acute, U+1F600 and U+3042.
           MOVE X'00E9D83DDE003042' TO TXT-HEX.
           EXEC SQL SELECT ASCIISTR(:TXT) INTO :OUT FROM DUAL END-EXEC.
           DISPLAY OUT.
      * Two bytes for each of the four of AL16UTF16.
           EXEC SQL SELECT LENGTHB(:TXT) INTO :LEN FROM DUAL END-EXEC.
           DISPLAY LEN.
      * In SQL of a block it is an NVARCHAR2 too, AL16UTF16 (4-32).
           EXEC SQL EXECUTE
               BEGIN
                 SELECT REGEXP_SUBSTR(DUMP(:TXT, 1016),
                     'AL16UTF16|AL32UTF8|JA16SJIS') INTO :OUT FROM DUAL;
               END;
           END-EXEC.
           DISPLAY OUT(1:9).
      * What a block gives back to it, U+0101 and e-acute.
           EXEC SQL EXECUTE
               BEGIN :TXT := UNISTR('\0101\00E9'); END;
           END-EXEC.
           IF TXT-HEX = X'010100E900200020'
               DISPLAY "GIVEN BACK"
           ELSE
               DISPLAY "NOT GIVEN BACK"
           END-IF.
      * NULL by its indicator.
           MOVE -1 TO IND.
           EXEC SQL SELECT NVL(ASCIISTR(:TXT:IND), 'NULL') INTO :OUT
               FROM DUAL
           END-EXEC.
           DISPLAY OUT(1:4).
           IF SQLCODE = 0 DISPLAY "SQLCODE 0" END-IF.
           STOP RUN.
