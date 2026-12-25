       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTTAB.
      * Pro*COBOL with host tables: a host table passed to a block of
      * PL/SQL is a PL/SQL table of INDEX BY BINARY_INTEGER, whose
      * elements 1 to n are :T(1) to :T(n) (Pro*COBOL Programmer's
      * Guide 10.2, 6-10 to 6-13). The interpreter of PL/SQL does the
      * same with and without the database (hosttab.interpreter,
      * hosttab.toml). SELECT INTO and FETCH into host tables, and an
      * INSERT of them, go to the database or to the answers with it.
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
       01 T-NAME PIC X(10) OCCURS 3 TIMES.
       01 N-NUM PIC S9(5) COMP OCCURS 3 TIMES.
       01 K-TAB PIC S9(4) COMP OCCURS 3 TIMES.
       01 V-TAB PIC X(10) OCCURS 3 TIMES.
       01 N PIC S9(5) COMP.
       01 I PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT K, V FROM CBL_HT ORDER BY K END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DROP TABLE CBL_HT END-EXEC.
           EXEC SQL CREATE TABLE CBL_HT (K NUMBER(4)
             CONSTRAINT CBL_HT_PK PRIMARY KEY, V VARCHAR2(10))
           END-EXEC.
      * Sending a host table: one INSERT for all its elements.
           MOVE 1 TO K-TAB(1). MOVE "ONE" TO V-TAB(1).
           MOVE 2 TO K-TAB(2). MOVE "TWO" TO V-TAB(2).
           MOVE 3 TO K-TAB(3). MOVE "THREE" TO V-TAB(3).
           EXEC SQL INSERT INTO CBL_HT (K, V) VALUES (:K-TAB, :V-TAB)
           END-EXEC.
           PERFORM SHOW-CODE.
      * SELECT INTO host tables: as many rows as the tables have.
           MOVE 0 TO K-TAB(1) K-TAB(2) K-TAB(3).
           MOVE SPACE TO V-TAB(1) V-TAB(2) V-TAB(3).
           EXEC SQL SELECT K, V INTO :K-TAB, :V-TAB FROM CBL_HT
             ORDER BY K END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
             MOVE K-TAB(I) TO SHOWN-N
             DISPLAY "SELECT " SHOWN-N " " V-TAB(I)
           END-PERFORM.
      * FETCH into host tables.
           MOVE 0 TO K-TAB(1) K-TAB(2) K-TAB(3).
           MOVE SPACE TO V-TAB(1) V-TAB(2) V-TAB(3).
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :K-TAB, :V-TAB END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C1 END-EXEC.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
             MOVE K-TAB(I) TO SHOWN-N
             DISPLAY "FETCH " SHOWN-N " " V-TAB(I)
           END-PERFORM.
      * A block reads and writes the elements of the table which the
      * FETCH gave: :V-TAB(2) := :V-TAB(1), and LENGTH(:V-TAB(3)).
           EXEC SQL EXECUTE
             BEGIN
               :V-TAB(2) := :V-TAB(1);
               :N := LENGTH(:V-TAB(3));
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "COPY " V-TAB(1) " " V-TAB(2) " " V-TAB(3) " "
             SHOWN-N.
      * A table of PIC X (CHARF) is a table of CHAR of the 10 bytes of
      * its element (Programmer's Guide 19c, 4.1.2.2, 6.6; T0387): a
      * value which OCI bound keeps its length, with its trailing blanks
      * (PICX=CHARF, 10.2, 14-25; T0352), so LENGTH(:T-NAME(3)) of
      * "CHARLIE" is 10; a copy from one element to another keeps it.
           MOVE "ALPHA" TO T-NAME(1).
           MOVE "BRAVO" TO T-NAME(2).
           MOVE "CHARLIE" TO T-NAME(3).
           EXEC SQL EXECUTE
             BEGIN
               :T-NAME(2) := :T-NAME(1);
               :N := LENGTH(:T-NAME(3));
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "CHAR " T-NAME(1) " " T-NAME(2) " " T-NAME(3) " "
             SHOWN-N.
      * A table of numbers is a table of NUMBER.
           MOVE 1 TO N-NUM(1). MOVE 2 TO N-NUM(2). MOVE 3 TO N-NUM(3).
           EXEC SQL EXECUTE
             BEGIN
               :N-NUM(2) := :N-NUM(1) + 10;
               :N := :N-NUM(2) * :N-NUM(3);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N-NUM(1) TO SHOWN-N. DISPLAY "NUM1" SHOWN-N.
           MOVE N-NUM(2) TO SHOWN-N. DISPLAY "NUM2" SHOWN-N.
           MOVE N-NUM(3) TO SHOWN-N. DISPLAY "NUM3" SHOWN-N.
           MOVE N TO SHOWN-N. DISPLAY "NUM " SHOWN-N.
      * The elements in a statement of SQL of the block: as a value,
      * and as the target of INTO.
           EXEC SQL EXECUTE
             BEGIN
               SELECT LENGTH(:T-NAME(2)) INTO :N FROM DUAL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N. DISPLAY "SEMI" SHOWN-N.
           EXEC SQL EXECUTE
             BEGIN
               SELECT 42 INTO :N-NUM(1) FROM DUAL;
               :N := :N-NUM(1) + 1;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N-NUM(1) TO SHOWN-N. DISPLAY "INTO" SHOWN-N.
           MOVE N TO SHOWN-N. DISPLAY "NEXT" SHOWN-N.
      * An element which the host table does not have: reading it is
      * NO_DATA_FOUND, writing it is ORA-06513 when the block gives
      * the table back, and none is given back then.
           EXEC SQL EXECUTE
             BEGIN :N := LENGTH(:T-NAME(4)); END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 9 TO N.
           EXEC SQL EXECUTE
             BEGIN :T-NAME(4) := :T-NAME(1); :N := 7; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N. DISPLAY "STILL" SHOWN-N.
           EXEC SQL DROP TABLE CBL_HT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
