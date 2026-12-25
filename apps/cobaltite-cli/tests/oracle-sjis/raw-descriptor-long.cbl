       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRAWDESC.
      * A RAW column beside a LONG column at a database in JA16SJIS,
      * fetched by dynamic SQL into ANSI descriptor items without
      * DATA (DYNAMIC=ANSI, raw-descriptor-long.args): the item of
      * TYPE RAW (23) keeps the bytes of the RAW (Pro*COBOL
      * Programmer's Guide 10.2, 10-12; Table 4-9 on 4-31), which GET
      * DESCRIPTOR DATA gives to a host variable of EXEC SQL VAR ... IS
      * RAW, and the NULL of the LONG sets its REF INDICATOR to -1. Java
      * reads a LONG through DBMS_SQL only where each column is CHAR,
      * VARCHAR2, LONG, NUMBER or FLOAT, so this query keeps the wrap
      * of SQL of other queries and gets the same bytes (T0525).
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
       01 STMT PIC X(40) VALUE "SELECT L, R FROM CBL_SJIS_RAWDESC".
       01 T23 PIC S9(9) COMP VALUE 23.
       01 T96 PIC S9(9) COMP VALUE 96.
       01 L2 PIC S9(9) COMP VALUE 2.
       01 L4 PIC S9(9) COMP VALUE 4.
       01 RW PIC X(2).
           EXEC SQL VAR RW IS RAW(2) END-EXEC.
       01 IND PIC S9(4) COMP.
       01 B1 PIC 999.
       01 B2 PIC 999.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RAWDESC';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RAWDESC (L LONG, R RAW(2))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_RAWDESC VALUES
             (NULL, HEXTORAW('0102')) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE D1 CURSOR FOR S1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T96,
             LENGTH = :L4, REF INDICATOR = :IND END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T23,
             LENGTH = :L2 END-EXEC.
           EXEC SQL OPEN D1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL FETCH D1 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ALL "*" TO RW.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2 :RW = DATA END-EXEC.
           PERFORM SHOW-CODE.
           MOVE IND TO SHOWN-N.
           COMPUTE B1 = FUNCTION ORD(RW(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(RW(2:1)) - 1.
           DISPLAY "IND" SHOWN-N " RW [" B1 " " B2 "]".
           EXEC SQL CLOSE D1 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_RAWDESC END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
