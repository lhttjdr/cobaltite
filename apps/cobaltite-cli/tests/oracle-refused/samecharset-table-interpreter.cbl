       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATABIN.
      * NLS_LANG AL32UTF8 (samecharset-table.database), the character
      * set of the database: Oracle converts nothing and keeps the bytes
      * as they are (Database Globalization Support Guide 19,
      * GUID-372A5104), also X'FF', which is no character of it. A
      * block of PL/SQL binds a host table to a PL/SQL table (Pro*COBOL
      * Programmer's Guide 10.2, 6-10 to 6-13): its elements go to the
      * block and come back as the bytes of the connection, which is in
      * that set (12.2, 4-33, 4-34), as those of a host variable do.
      * PICX=VARCHAR2 (samecharset-table.args): a table of VARCHAR2
      * (6-11, Table 6-1). Java gets the elements as characters from
      * the JDBC driver and refuses X'FF', whose bytes it does not know.
      * Its own table, CBL_TBYTESI, not the one of samecharset-table,
      * which another test runs at the same time and which drops it.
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
       01 V-TAB PIC X(6) OCCURS 2 TIMES.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_TBYTESI';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_TBYTESI (K NUMBER(4),
             V VARCHAR2(6)) END-EXEC.
           EXEC SQL INSERT INTO CBL_TBYTESI VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF'))) END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_TBYTESI MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
      * The first element from the table, the second from the program:
      * the block sets the first, and the second comes back as it went.
           MOVE SPACES TO V-TAB(1).
           MOVE X'E38182E38184' TO V-TAB(2).
           EXEC SQL EXECUTE
             BEGIN
               SELECT V INTO :V-TAB(1) FROM CBL_TBYTESI;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           IF V-TAB(1) = X'E38182FF2020'
             DISPLAY "FROM THE TABLE SAME"
           ELSE
             DISPLAY "FROM THE TABLE OTHER"
           END-IF.
           IF V-TAB(2) = X'E38182E38184'
             DISPLAY "FROM THE PROGRAM SAME"
           ELSE
             DISPLAY "FROM THE PROGRAM OTHER"
           END-IF.
           EXEC SQL DROP TABLE CBL_TBYTESI END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
