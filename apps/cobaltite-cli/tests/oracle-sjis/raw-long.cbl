       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRAWLONG.
      * A VARCHAR2(4000) of 2999 bytes A and X'82', a first byte of
      * JA16SJIS at the end, and a NULL, at a database in JA16SJIS:
      * with NLS_LANG in the character set of the database Oracle
      * converts nothing (Database Globalization Support Guide 19,
      * GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31),
      * so the host variable gets the bytes as they are. Java gets
      * them from the server in pieces of DUMP, as a RAW of
      * UTL_RAW.CAST_TO_RAW has at most 2000 bytes (SQL Language
      * Reference 19, DUMP, GUID-A05793C9; T0334, T0337).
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
       01 BIG PIC X(3000).
       01 BIG-IND PIC S9(4) COMP.
       01 AS-N PIC 9(4) COMP.
       01 SHOWN-A PIC Z(3)9.
       01 SHOWN-I PIC -9.
       01 HEX-IN PIC X(4).
       01 HEX-OUT PIC X(8).
       01 HEX-DIGITS PIC X(16) VALUE "0123456789ABCDEF".
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 I PIC 9(4) COMP.
       01 H PIC 9(4) COMP.
       01 L PIC 9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RAWLONG';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RAWLONG
             (K NUMBER, T VARCHAR2(4000))
           END-EXEC.
           EXEC SQL EXECUTE
             DECLARE
               V VARCHAR2(4000);
             BEGIN
               V := UTL_RAW.CAST_TO_VARCHAR2(UTL_RAW.CONCAT(
                 UTL_RAW.CAST_TO_RAW(RPAD('A', 2999, 'A')),
                 HEXTORAW('82')));
               INSERT INTO CBL_SJIS_RAWLONG VALUES (1, V);
             END;
           END-EXEC.
           EXEC SQL SELECT LENGTHB(T) INTO :AS-N FROM CBL_SJIS_RAWLONG
             WHERE K = 1 END-EXEC.
           MOVE AS-N TO SHOWN-A.
           DISPLAY "STORED BYTES " SHOWN-A.
           EXEC SQL INSERT INTO CBL_SJIS_RAWLONG VALUES (2, NULL)
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ALL "*" TO BIG.
           EXEC SQL SELECT T INTO :BIG:BIG-IND FROM CBL_SJIS_RAWLONG
             WHERE K = 1 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 0 TO AS-N.
           INSPECT BIG TALLYING AS-N FOR ALL "A".
           MOVE AS-N TO SHOWN-A.
           MOVE BIG-IND TO SHOWN-I.
           MOVE BIG(2998:3) TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "ROW 1 A " SHOWN-A " END " HEX-OUT(1:6)
             " IND " SHOWN-I.
           MOVE ALL "*" TO BIG.
           EXEC SQL SELECT T INTO :BIG:BIG-IND FROM CBL_SJIS_RAWLONG
             WHERE K = 2 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BIG-IND TO SHOWN-I.
           DISPLAY "ROW 2 IND " SHOWN-I.
           EXEC SQL DROP TABLE CBL_SJIS_RAWLONG END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-HEX.
           MOVE SPACES TO HEX-OUT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE HEX-IN(I:1) TO PAIR-B
             DIVIDE PAIR-N BY 16 GIVING H REMAINDER L
             MOVE HEX-DIGITS(H + 1:1) TO HEX-OUT(I * 2 - 1:1)
             MOVE HEX-DIGITS(L + 1:1) TO HEX-OUT(I * 2:1)
           END-PERFORM.
