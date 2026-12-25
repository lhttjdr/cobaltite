       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCHARF.
      * PICX=CHARF, the default, sends a PIC X host variable with its
      * trailing blanks as a CHAR (Pro*COBOL Programmer's Guide 10.2,
      * 4-23, 14-25), which Oracle compares blank-padded with a CHAR
      * column and nonpadded with a VARCHAR2 one (SQL Language
      * Reference 23, "Blank-Padded and Nonpadded Comparison
      * Semantics"), at a database in JA16SJIS with NLS_LANG in
      * JA16SJIS, where the bytes go as they are (GUID-372A5104): Java
      * sends them as a RAW in UTL_RAW.CAST_TO_VARCHAR2 (T0350), cast
      * to CHAR (T0352), also X'8790', which the JDBC driver would
      * make X'81E0'.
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
       01 DB-SET PIC X(8).
       01 X PIC X(5).
       01 NAME PIC X(6).
       01 N PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CHARF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CHARF (K NUMBER(4),
             C3 CHAR(3), C CHAR(4), V VARCHAR2(10)) END-EXEC.
      * C3 'AB ', C X'82A042' and a blank, V X'82A042'; then X'8790'.
           EXEC SQL INSERT INTO CBL_SJIS_CHARF VALUES (1, 'AB',
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('82A042')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('82A042'))) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_SJIS_CHARF VALUES (2, NULL,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('879042')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('879042'))) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "AB" TO X.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_SJIS_CHARF
             WHERE C3 = :X END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ASCII CHAR" SHOWN-N.
           MOVE X"82A042" TO NAME.
           PERFORM COMPARE.
           MOVE X"879042" TO NAME.
           PERFORM COMPARE.
      * Stored into a VARCHAR2, X'8790' keeps its bytes and its three
      * blanks.
           EXEC SQL INSERT INTO CBL_SJIS_CHARF (K, V) VALUES (3, :NAME)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_SJIS_CHARF
             WHERE K = 3 AND RAWTOHEX(UTL_RAW.CAST_TO_RAW(V))
             = '879042202020' END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "STORED" SHOWN-N.
           EXEC SQL DROP TABLE CBL_SJIS_CHARF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       COMPARE.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_SJIS_CHARF
             WHERE C = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "CHAR" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_SJIS_CHARF
             WHERE V = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "VARCHAR2" SHOWN-N.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
