       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST032.
      * PST032: the SQLCA EXTERNAL in two programs. Expected: one area:
      * the caller sees the error of the called one (G 10.2, 2-20).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA EXTERNAL.
             05 SQLCAID PIC X(8).
             05 SQLCABC PIC S9(9) COMP.
             05 SQLCODE PIC S9(9) COMP.
             05 SQLERRM.
                49 SQLERRML PIC S9(4) COMP.
                49 SQLERRMC PIC X(70).
             05 SQLERRP PIC X(8).
             05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP.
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
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS032'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS032 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS032 VALUES (1, 'a') END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "first" E1.
           CALL "PS032B".
           MOVE SQLCODE TO E1.
           DISPLAY "caller" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS032 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       END PROGRAM PST032.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS032B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA EXTERNAL.
              05 SQLCAID PIC X(8).
              05 SQLCABC PIC S9(9) COMP.
              05 SQLCODE PIC S9(9) COMP.
              05 SQLERRM.
                 49 SQLERRML PIC S9(4) COMP.
                 49 SQLERRMC PIC X(70).
              05 SQLERRP PIC X(8).
              05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP.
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
       PROCEDURE DIVISION.
           EXEC SQL INSERT INTO CBL_PS032 VALUES (1, 'b') END-EXEC.
           EXIT PROGRAM.
       END PROGRAM PS032B.
