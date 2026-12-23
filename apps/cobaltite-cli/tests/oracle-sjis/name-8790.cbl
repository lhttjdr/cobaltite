       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISNAME.
      * A column whose name is X'8790' of JA16SJIS, in a database in
      * JA16SJIS, described by DESCRIBE OUTPUT into an ANSI descriptor
      * (DYNAMIC=ANSI, name-8790.args): with NLS_LANG in the character
      * set of the database Oracle converts nothing (Database
      * Globalization Support Guide 19, GUID-372A5104), and NAME has
      * the bytes of the client character set (Pro*COBOL Programmer's
      * Guide 12.2, 4.9, 4-31).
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
       01 STMT PIC X(40) VALUE "SELECT * FROM CBL_SJIS_NAME".
       01 SDSC PIC X(10) VALUE "SDSC".
       01 SEL-INDEX PIC S9(9) COMP VALUE 1.
       01 SELNAME PIC X(10).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_NAME';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'CREATE TABLE CBL_SJIS_NAME ("'
                 || UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))
                 || '" NUMBER)';
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE DESCRIPTOR :SDSC WITH MAX 5 END-EXEC.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S1 USING DESCRIPTOR :SDSC END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO SELNAME.
           EXEC SQL GET DESCRIPTOR :SDSC VALUE :SEL-INDEX
             :SELNAME = NAME END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE SELNAME
             WHEN X"8790" DISPLAY "NAME X'8790'"
             WHEN X"81E0" DISPLAY "NAME X'81E0'"
             WHEN OTHER DISPLAY "NAME OTHER BYTES"
           END-EVALUATE.
           EXEC SQL DEALLOCATE DESCRIPTOR :SDSC END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_NAME END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
