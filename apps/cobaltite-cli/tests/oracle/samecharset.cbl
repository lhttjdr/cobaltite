       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASAME.
      * NLS_LANG AL32UTF8, the character set of the database
      * (samecharset.database): Oracle converts nothing (Database
      * Globalization Support Guide 19, GUID-372A5104). U+FFFD from the
      * database is refused (oracle-refused/samecharset-fffd.cbl), but
      * not in the text of the statement which the ORACA gets (8-19).
      * The source has ASCII only (GUID-E8EED541), so the statement
      * with U+FFFD is that of EXECUTE IMMEDIATE.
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
       01 ORACA.
          05 ORACAID PIC X(8).
          05 ORACABC PIC S9(9) COMP.
          05 ORACCHF PIC S9(9) COMP.
          05 ORADBGF PIC S9(9) COMP.
          05 ORAHCHF PIC S9(9) COMP.
          05 ORASTXTF PIC S9(9) COMP.
          05 ORASTXT.
             49 ORASTXTL PIC S9(4) COMP.
             49 ORASTXTC PIC X(70).
          05 ORASFNM.
             49 ORASFNML PIC S9(4) COMP.
             49 ORASFNMC PIC X(70).
          05 ORASLNR PIC S9(9) COMP.
          05 ORAHOC PIC S9(9) COMP.
          05 ORAMOC PIC S9(9) COMP.
          05 ORACOC PIC S9(9) COMP.
          05 ORANOR PIC S9(9) COMP.
          05 ORANPR PIC S9(9) COMP.
          05 ORANEX PIC S9(9) COMP.
           EXEC ORACLE OPTION (ORACA=YES) END-EXEC.
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 SHOWN-N PIC -(8)9.
       01 STMT PIC X(60) VALUE SPACES.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 1 TO ORASTXTF.
           STRING "DELETE FROM CBL_NO_SUCH_TABLE WHERE A = '"
             X"EFBFBD" "'" DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           IF ORASTXTC(1:11) = "DELETE FROM"
             DISPLAY "THE ORACA HAS THE TEXT"
           END-IF.
           IF ORASTXTC(42:3) = X"EFBFBD"
             DISPLAY "THE ORACA HAS U+FFFD"
           END-IF.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
