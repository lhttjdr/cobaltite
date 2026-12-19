       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANULL.
      * Pro*COBOL with a database: a block of PL/SQL which gives back
      * NULL. With an indicator the indicator is -1 (G 6-2, 6-9);
      * without one it is ORA-01405 (14-30). The same with the answers
      * of null.toml.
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
       01 N PIC S9(9).
       01 COMM PIC S9(5)V99.
       01 COMM-IND PIC S9(4) COMP.
       01 STMT PIC X(80).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-IND PIC -9.
       01 SHOWN-COMM PIC -(5)9.99.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * With an indicator: the host variable is left, the indicator -1.
           MOVE 12.5 TO COMM. MOVE 0 TO COMM-IND. MOVE 7 TO N.
           EXEC SQL EXECUTE
             BEGIN
               :COMM:COMM-IND := NULL;
               :N := :N + 1;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE COMM-IND TO SHOWN-IND.
           MOVE N TO SHOWN-N.
           MOVE COMM TO SHOWN-COMM.
           DISPLAY "IND" SHOWN-IND " N" SHOWN-N " COMM" SHOWN-COMM.
      * A value again: the indicator is 0.
           EXEC SQL EXECUTE
             BEGIN
               :COMM:COMM-IND := 3.25;
             END;
           END-EXEC.
           MOVE COMM-IND TO SHOWN-IND.
           MOVE COMM TO SHOWN-COMM.
           DISPLAY "IND" SHOWN-IND " COMM" SHOWN-COMM.
      * Without an indicator: ORA-01405.
           EXEC SQL EXECUTE
             BEGIN
               :COMM := NULL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * A block of dynamic SQL, method 2 (G 9-22).
           MOVE "BEGIN :A := NULL; END;" TO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           MOVE 0 TO COMM-IND.
           EXEC SQL EXECUTE S1 USING :COMM:COMM-IND END-EXEC.
           PERFORM SHOW-CODE.
           MOVE COMM-IND TO SHOWN-IND.
           DISPLAY "IND" SHOWN-IND.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
