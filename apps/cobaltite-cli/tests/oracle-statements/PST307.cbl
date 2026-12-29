       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST307.
      * PST307: DESCRIBE of a prepared INSERT after COMMIT, with
      * MODE=ANSI.
      * Expected: refused where it runs (USQ127): with MODE=ANSI no page
      * says that the statement needs no other PREPARE, nor what it
      * gives without (Programmer's Guide 10.2, 9-10, E-55).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS307'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS307 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'in' END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS307 (K) VALUES (:A)' END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DESCRIBE INPUT S1 USING DESCRIPTOR 'in' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "describe" E1.
           EXEC SQL GET DESCRIPTOR 'in' :N = COUNT END-EXEC.
           MOVE N TO E1.
           DISPLAY "count" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS307 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
