       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST160.
      * PST160: host variables which are parameters: called with one
      * item, then with another. Expected: each call uses the item it
      * was given, sent and fetched (G 10.2, 3-5 (a host variable passed
      * to a subprogram); Enterprise COBOL 6.4 Language Reference, p.
      * 320 (BY REFERENCE)).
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
       01 A PIC S9(4) COMP VALUE 1.
       01 B PIC S9(4) COMP VALUE 2.
       01 VA PIC X(5) VALUE SPACES.
       01 VB PIC X(5) VALUE SPACES.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS160'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS160 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS160 VALUES (1, 'one') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS160 VALUES (2, 'two') END-EXEC.
           CALL "PS160B" USING A VA.
           CALL "PS160B" USING B VB.
           DISPLAY VA "," VB ".".
           CALL "PS160B" USING A VB.
           DISPLAY VA "," VB ".".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS160 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       END PROGRAM PST160.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS160B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       LINKAGE SECTION.
       01 KEYNO PIC S9(4) COMP.
       01 TXT PIC X(5).
       PROCEDURE DIVISION USING KEYNO TXT.
           EXEC SQL SELECT V INTO :TXT FROM CBL_PS160 WHERE K = :KEYNO
             END-EXEC.
           EXIT PROGRAM.
       END PROGRAM PS160B.
