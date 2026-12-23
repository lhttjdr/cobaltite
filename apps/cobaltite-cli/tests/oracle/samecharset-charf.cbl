       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACHARF.
      * PICX=CHARF, the default, sends a PIC X host variable with its
      * trailing blanks as a CHAR (Pro*COBOL Programmer's Guide 10.2,
      * 4-23, 14-25), which Oracle compares blank-padded with a CHAR
      * column and nonpadded with a VARCHAR2 one (SQL Language
      * Reference 23, "Blank-Padded and Nonpadded Comparison
      * Semantics"). Here NLS_LANG is AL32UTF8 (samecharset-charf
      * .database), the character set of the database, so the bytes of
      * a text which is not ASCII go as they are: Java sends them by
      * setCHAR, which the JDBC driver binds as no fixed CHAR, so it
      * casts them to CHAR in the text of the statement (T0352). The
      * elements of a host table go the same (14-25).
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
       01 X PIC X(5).
       01 NAME PIC X(6).
       01 NAMES PIC X(6) OCCURS 2 TIMES.
       01 KS PIC S9(4) COMP OCCURS 2 TIMES.
       01 N PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_CHARF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_CHARF (K NUMBER(4), C3 CHAR(3),
             C CHAR(5), V VARCHAR2(10)) END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_CHARF MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
      * C3 'AB ', C X'E3818242' and a blank, V X'E3818242'.
           EXEC SQL INSERT INTO CBL_CHARF VALUES (1, 'AB',
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E3818242')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E3818242'))) END-EXEC.
           PERFORM SHOW-CODE.
      * AB of PIC X(5) with its blanks is AB of CHAR(3).
           MOVE "AB" TO X.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_CHARF
             WHERE C3 = :X END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ASCII CHAR" SHOWN-N.
      * X'E3818242' with two blanks, which go as they are.
           MOVE X"E3818242" TO NAME.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_CHARF
             WHERE C = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BYTES CHAR" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_CHARF
             WHERE V = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BYTES VARCHAR2" SHOWN-N.
      * Stored into a VARCHAR2, it keeps its blanks: 6 bytes.
           EXEC SQL INSERT INTO CBL_CHARF (K, V) VALUES (2, :NAME)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT LENGTHB(V) INTO :N FROM CBL_CHARF
             WHERE K = 2 END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "STORED" SHOWN-N.
      * The elements of a host table: 6 bytes each.
           MOVE 3 TO KS(1). MOVE 4 TO KS(2).
           MOVE X"E3818242" TO NAMES(1).
           MOVE "AB" TO NAMES(2).
           EXEC SQL INSERT INTO CBL_CHARF (K, V) VALUES (:KS, :NAMES)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT SUM(LENGTHB(V)) INTO :N FROM CBL_CHARF
             WHERE K > 2 END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "TABLE" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_CHARF
             WHERE K > 2 AND V = :NAME END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "TABLE SAME" SHOWN-N.
           EXEC SQL DROP TABLE CBL_CHARF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
