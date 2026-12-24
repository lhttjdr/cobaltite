       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCURS.
      * Two cursor variables (Pro*COBOL Programmer's Guide 10.2, 6-23)
      * which one block opens, of NUMBER columns only, which Java reads
      * as REF CURSORs of the statement of that block (TO_REFCURSOR,
      * PL/SQL Packages and Types Reference 19, DBMS_SQL,
      * GUID-6006977D; T0357); the first is closed and a second block
      * opens it again. The second still gives its row, as in run: at
      * CLOSE Java closes the statement of the first block only where
      * no cursor variable has it any more (CobolDatabase close; a
      * block which opens it again without CLOSE: curvar-commit).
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
       01 C1 SQL-CURSOR.
       01 C2 SQL-CURSOR.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE :C1 END-EXEC.
           EXEC SQL ALLOCATE :C2 END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :C1 FOR SELECT 1 FROM DUAL;
               OPEN :C2 FOR SELECT 2 FROM DUAL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE :C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :C1 FOR SELECT 3 FROM DUAL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 0 TO N.
           EXEC SQL FETCH :C2 INTO :N END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "SECOND" SHOWN-N.
           MOVE 0 TO N.
           EXEC SQL FETCH :C1 INTO :N END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "FIRST" SHOWN-N.
           EXEC SQL CLOSE :C1 END-EXEC.
           EXEC SQL CLOSE :C2 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
