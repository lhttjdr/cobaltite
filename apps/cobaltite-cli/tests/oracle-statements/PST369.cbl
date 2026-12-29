       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST369.
      * PST369: EXECUTE ... USING a single item and a host table, with
      * --unspecified USQ134=unguaranteed.
      * Expected: one row, of the first element of the table, with the
      * warning (Programmer's Guide 10.2, 9-11, E-30, 7-10).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 TABS.
          05 VS PIC X(10) OCCURS 2.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS369'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS369 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS369 VALUES (:A, :B)' END-EXEC.
           MOVE 7 TO N.
           MOVE "a" TO VS(1).
           MOVE "b" TO VS(2).
           EXEC SQL EXECUTE S1 USING :N, :VS END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS369
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS369 WHERE K
             = 7 AND V LIKE 'a%' END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "first" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS369 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
