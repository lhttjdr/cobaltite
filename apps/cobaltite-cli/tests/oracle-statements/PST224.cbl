       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST224.
      * PST224: a DECLARE CURSOR which control never passes, before the
      * OPEN in the source. Expected: the cursor opens: DECLARE is no
      * executable statement, and only its place counts (Programmer's
      * Guide 10.2, 5-10, 2-5).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS224'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS224 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS224 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS224 VALUES (2, 'b') END-EXEC.
           GO TO USING-IT.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM CBL_PS224 ORDER
             BY K END-EXEC.
           USING-IT.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "row" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS224 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
