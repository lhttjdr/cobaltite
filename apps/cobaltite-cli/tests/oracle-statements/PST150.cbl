       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST150.
      * PST150: a parameter which is an element of a table, a group
      * whose items are host variables, an indicator. Expected: each is
      * the item given in this call (G 10.2, 3-5 (a host variable passed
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
       01 TAB.
             05 ELEM PIC S9(4) COMP OCCURS 3 TIMES.
       01 REC.
             05 KEYNO PIC S9(4) COMP.
             05 TXT PIC X(4).
             05 IND PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS150'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS150 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           MOVE 11 TO ELEM(1).
           MOVE 22 TO ELEM(2).
           MOVE 33 TO ELEM(3).
           EXEC SQL INSERT INTO CBL_PS150 VALUES (22, 'two') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS150 VALUES (33, NULL) END-EXEC.
           MOVE SPACES TO TXT.
           CALL "PS150B" USING ELEM(2) REC.
           MOVE KEYNO TO E1.
           DISPLAY "key" E1.
           DISPLAY TXT ".".
           MOVE IND TO E1.
           DISPLAY "ind" E1.
           CALL "PS150B" USING ELEM(3) REC.
           MOVE KEYNO TO E1.
           DISPLAY "key" E1.
           MOVE IND TO E1.
           DISPLAY "ind" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS150 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       END PROGRAM PST150.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS150B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       LINKAGE SECTION.
       01 WANTED PIC S9(4) COMP.
       01 REC.
          05 KEYNO PIC S9(4) COMP.
          05 TXT PIC X(4).
          05 IND PIC S9(4) COMP.
       PROCEDURE DIVISION USING WANTED REC.
           EXEC SQL SELECT K, V INTO :KEYNO, :TXT:IND FROM CBL_PS150
             WHERE K = :WANTED END-EXEC.
           EXIT PROGRAM.
       END PROGRAM PS150B.
