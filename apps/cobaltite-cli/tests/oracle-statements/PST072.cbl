       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST072.
      * PST072: the same in release 19. Expected: open after COMMIT,
      * closed after ROLLBACK; the FETCH then is refused, as no page
      * says what it gives (19, Table 14-2 (CWH_SQL99), E.14; the FETCH:
      * docs/using/input/sql.md, USQ077).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS072'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS072 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS072 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS072 VALUES (2, 'b') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS072 VALUES (3, 'c') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR WITH HOLD FOR SELECT K FROM
             CBL_PS072 ORDER BY K END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "after commit" E1.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           IF SQLCODE < 0 DISPLAY "after rollback: closed" ELSE DISPLAY
             "after rollback: open" END-IF.
           MOVE N TO E1.
           DISPLAY "row" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS072 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
