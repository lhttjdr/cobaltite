       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRETR.
      * X'4182' of JA16SJIS, a first byte at the end, by the RETURNING
      * clause of an INSERT: a VARCHAR2, a CHAR, a NUMBER and a DATE
      * into PIC X, and a text of 2502 bytes with X'8790' at its
      * bytes 1000 and 1001, where two pieces of DUMP meet. With
      * NLS_LANG in the character set of the database Oracle converts
      * nothing
      * (Database Globalization Support Guide 19, GUID-372A5104), so
      * Pro*COBOL gets the bytes which the database has; Java gets them
      * as the pieces of DUMP (SQL Language Reference 19, DUMP,
      * GUID-A05793C9; T0353), as the driver would drop X'82' at the
      * end (GUID-B53EF51C).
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
       01 SHOWN-B PIC ZZ9.
       01 TXT PIC X(2).
       01 TXT2 PIC X(2).
       01 BACK-T PIC X(4).
       01 BACK-C PIC X(4).
       01 BACK-N PIC X(6).
       01 BACK-D PIC X(10).
       01 BIG PIC X(2600).
       01 BIG-IND PIC S9(4) COMP.
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RETR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RETR (T VARCHAR2(10),
             C CHAR(4), N NUMBER, D DATE, L VARCHAR2(4000))
           END-EXEC.
           MOVE X"4182" TO TXT.
           MOVE X"8790" TO TXT2.
           EXEC SQL INSERT INTO CBL_SJIS_RETR VALUES (:TXT, :TXT,
             12.5, DATE '2024-01-02', RPAD('A', 999, 'B') || :TXT2
             || RPAD('C', 1501, 'D'))
             RETURNING T, C, N, D, L
             INTO :BACK-T, :BACK-C, :BACK-N, :BACK-D, :BIG:BIG-IND
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BACK-T TO BYTES.
           DISPLAY "VARCHAR2" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE BACK-C TO BYTES.
           DISPLAY "CHAR" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           DISPLAY "NUMBER " BACK-N.
           DISPLAY "DATE " BACK-D.
           MOVE BIG(999:4) TO BYTES.
           DISPLAY "LONG TEXT AT 999" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE BIG(2500:4) TO BYTES.
           DISPLAY "LONG TEXT AT 2500" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE BIG-IND TO SHOWN-N.
           DISPLAY "INDICATOR" SHOWN-N.
           EXEC SQL DROP TABLE CBL_SJIS_RETR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BYTES.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             COMPUTE SHOWN-B = FUNCTION ORD(BYTES(I:1)) - 1
             DISPLAY " " SHOWN-B WITH NO ADVANCING
           END-PERFORM.
           DISPLAY " ".
