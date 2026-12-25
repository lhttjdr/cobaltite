       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLPCN.
      * A LONG into a PIC N host variable: with no row the SELECT finds
      * nothing (SQLCODE 1403); with a row it is refused, in Java as in
      * run, as Pro*COBOL gets it in the national character set
      * (Pro*COBOL Developer's Guide 26, 14.8.5 CHARSET_PICN,
      * GUID-974C52A4), which no conversion of a LONG gives (T0357,
      * through DBMS_SQL in Java).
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
       01 NB PIC N(4).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LPCN';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LPCN (K NUMBER, L LONG)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LPCN VALUES (1, 'AB') END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT L INTO :NB FROM CBL_SJIS_LPCN
             WHERE K = 9 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT L INTO :NB FROM CBL_SJIS_LPCN
             WHERE K = 1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_SJIS_LPCN END-EXEC.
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
