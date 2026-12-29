       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST198.
      * PST198: OPEN of a cursor of a prepared CREATE TABLE, and of an
      * ALTER SESSION. Expected: 0: PREPARE made the table, and OPEN of
      * it does nothing more; OPEN executes the ALTER SESSION
      * (Programmer's Guide 10.2, 11-22; Precompilers 1.8, ch. 10;
      * Pro*COBOL 8.0.3, ch. 11).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 D PIC X(4).
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'CREATE TABLE CBL_PS198 (K NUMBER)'
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "close" E1.
           EXEC SQL PREPARE S2 FROM
             'ALTER SESSION SET NLS_DATE_FORMAT = ''YYYY''' END-EXEC.
           EXEC SQL DECLARE C2 CURSOR FOR S2 END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL SELECT TO_CHAR(DATE '2001-02-03') INTO :D FROM DUAL
             END-EXEC.
           DISPLAY D.
           EXEC SQL DROP TABLE CBL_PS198 END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
