       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST188.
      * PST188: PREPARE and EXECUTE of ALTER SESSION. Expected: EXECUTE
      * executes it, as it is no data definition statement (SQL Language
      * Reference 19, ch. 10; measured on Oracle Database Free 23.26:
      * docs/evidence/README.md, "Pro\*COBOL: what PREPARE does at the
      * database").
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 D PIC X(4).
       01 TXT PIC X(60).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE "ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY'" TO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL SELECT DECODE(TO_CHAR(DATE '2021-03-04'), '2021',
             'set', 'not') INTO :D FROM DUAL END-EXEC.
           DISPLAY D.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT DECODE(TO_CHAR(DATE '2021-03-04'), '2021',
             'set', 'not') INTO :D FROM DUAL END-EXEC.
           DISPLAY D.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
