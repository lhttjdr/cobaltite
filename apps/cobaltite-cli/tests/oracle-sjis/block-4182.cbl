       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLKR.
      * X'4182' of JA16SJIS, a first byte at the end, which a block of
      * PL/SQL gives back in a host variable, by SELECT INTO and by an
      * assignment of the stored text with X'8790' after it. Pro*COBOL
      * gets the bytes (Database Globalization Support Guide 19,
      * GUID-372A5104); Java gets them as UTL_RAW.CAST_TO_RAW of the
      * variable of its wrap of the block (PL/SQL Packages and Types
      * Reference 19, UTL_RAW, GUID-E837A246; T0353), as the driver
      * would drop X'82' at the end (GUID-B53EF51C).
      * BACK-1 goes as a CHAR of its 4 bytes (Pro*COBOL Programmer's
      * Guide 19c, 4.1.2.2; T0387), blank-padded, so RTRIM keeps the
      * assignment within the 4 bytes of BACK-2. As a CHAR, Oracle
      * Database Free 23.26.4 drops the first byte alone at the end:
      * SELECT INTO gives X'41' blank-padded. Java refuses the block
      * before it runs (.java.out; not yet, T0387): JDBC has no CHAR
      * bind of a size in bytes.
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
       01 BACK-1 PIC X(4).
       01 BACK-2 PIC X(4).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_BLKR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_BLKR (T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_BLKR VALUES
             (UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "XXXX" TO BACK-1 BACK-2.
           EXEC SQL EXECUTE
             BEGIN
               SELECT T INTO :BACK-1 FROM CBL_SJIS_BLKR;
               :BACK-2 := UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))
                 || RTRIM(:BACK-1);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE BACK-1 TO BYTES.
           DISPLAY "SELECT INTO" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE BACK-2 TO BYTES.
           DISPLAY "ASSIGNED" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           EXEC SQL DROP TABLE CBL_SJIS_BLKR END-EXEC.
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
