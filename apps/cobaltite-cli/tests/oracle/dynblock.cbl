       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORADYNBL.
      * Pro*COBOL with a database: a block of dynamic SQL Method 2
      * with host tables without ARRAYLEN ... EXECUTE is executed once
      * for each element, as many times as the smallest table has
      * (G 10.2, 6-13, whose example this is). What a time gives back
      * goes to its elements, and an error stops it there. The same
      * with the answers of dynblock.toml.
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
       01 STMT PIC X(80).
       01 EMPNOTAB PIC S9(4) COMP OCCURS 5 TIMES.
       01 ENAMETAB PIC X(10) OCCURS 3 TIMES.
       01 MS PIC S9(4) COMP OCCURS 3 TIMES.
       01 DS PIC S9(4) COMP OCCURS 3 TIMES.
       01 N PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_DB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_DB (K NUMBER(4)
             CONSTRAINT CBL_DB_PK PRIMARY KEY, V VARCHAR2(10))
           END-EXEC.
      * The example of 6-13: 3 times, as ENAMETAB has 3 elements.
           MOVE 1111 TO EMPNOTAB(1).
           MOVE 2222 TO EMPNOTAB(2).
           MOVE 3333 TO EMPNOTAB(3).
           MOVE 4444 TO EMPNOTAB(4).
           MOVE 5555 TO EMPNOTAB(5).
           MOVE "MICKEY" TO ENAMETAB(1).
           MOVE "MINNIE" TO ENAMETAB(2).
           MOVE "GOOFY" TO ENAMETAB(3).
           MOVE SPACES TO STMT.
           STRING "BEGIN INSERT INTO CBL_DB (K, V)"
             " VALUES (:B1, :B2); END;" DELIMITED BY SIZE INTO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL EXECUTE S1 USING :EMPNOTAB, :ENAMETAB END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_DB END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ROWS" SHOWN-N.
      * What each time gives back.
           MOVE 1 TO MS(1). MOVE 2 TO MS(2). MOVE 3 TO MS(3).
           MOVE 0 TO DS(1) DS(2) DS(3).
           MOVE "BEGIN :D := :M * 2; END;" TO STMT.
           EXEC SQL PREPARE S2 FROM :STMT END-EXEC.
           EXEC SQL EXECUTE S2 USING :DS, :MS END-EXEC.
           PERFORM SHOW-CODE.
           MOVE DS(1) TO SHOWN-N. DISPLAY "DS(1)" SHOWN-N.
           MOVE DS(2) TO SHOWN-N. DISPLAY "DS(2)" SHOWN-N.
           MOVE DS(3) TO SHOWN-N. DISPLAY "DS(3)" SHOWN-N.
      * The second time has a key which is there: it stops there.
           MOVE 7 TO EMPNOTAB(1).
           MOVE 1111 TO EMPNOTAB(2).
           MOVE 8 TO EMPNOTAB(3).
           EXEC SQL EXECUTE S1 USING :EMPNOTAB, :ENAMETAB END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_DB END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ROWS" SHOWN-N.
           EXEC SQL DROP TABLE CBL_DB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
