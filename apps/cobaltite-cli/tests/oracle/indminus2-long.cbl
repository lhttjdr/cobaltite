       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAINDML.
      * A value cut for its host variable whose length is too large
      * for the indicator, a 2-byte integer, sets the indicator to
      * -2: "Oracle assigned a truncated column value to the host
      * variable, but could not assign the original length of the
      * column value to the indicator variable because the number was
      * too large" (Pro*COBOL Programmer's Guide 10.2, 5-3; 4-19),
      * here a LONG of 32768 characters (indminus2.cbl a LONG RAW),
      * with SQLWARN (4-18). The same with the answers of
      * indminus2-long.toml. Java refuses the bind: the JDBC driver
      * takes by setString only less than 32766 characters (ORA-17157,
      * docs/translation/java.md; T0544).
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
       01 BIG PIC X(32768).
       01 RW PIC X(4).
       01 I1 PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-R PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_INDM2T';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_INDM2T (ID NUMBER(4), C LONG)
           END-EXEC.
           MOVE ALL "C" TO BIG.
           EXEC SQL INSERT INTO CBL_INDM2T VALUES (1, :BIG) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ALL "*" TO RW.
           MOVE 9 TO I1.
           EXEC SQL SELECT C INTO :RW:I1 FROM CBL_INDM2T END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "WARN [" SQLWARN0 SQLWARN1 "] RW [" RW "]".
           MOVE I1 TO SHOWN-N.
           DISPLAY "I1" SHOWN-N.
           EXEC SQL DROP TABLE CBL_INDM2T END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           MOVE SQLERRD(3) TO SHOWN-R.
           DISPLAY "SQLCODE" SHOWN-N " ROWS" SHOWN-R.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
