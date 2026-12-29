       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTNULL-IN-TAB.
      * Pro*COBOL with a database: a host table of VARCHAR2 of which an
      * element goes into a block as NULL. A parameter OUT or IN OUT
      * and an assignment return the NULL, which fills the element with
      * blanks; a block which only reads the table, or gives it or an
      * element to a parameter IN, returns none. So too a single item
      * beside a host table and beside a cursor variable. A block which
      * only gives an element a value has the table as OUT, so that the
      * elements before it come back NULL too. Rows of
      * design/cases/procobol-host-variables.tsv. Only the database
      * decides whether it can delete from the first query: without it
      * the program is refused there.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 T PIC X(4) OCCURS 2 TIMES.
       01 TI PIC S9(4) COMP OCCURS 2 TIMES.
       01 V PIC X(4).
       01 I PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 CV SQL-CURSOR.
       01 ED PIC -(4)9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_TIN(A DBMS_SQL.VARCHAR2_TABLE) IS '
             || 'BEGIN NULL; END;';
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_TIO(A IN OUT DBMS_SQL.VARCHAR2_TABLE) IS '
             || 'BEGIN NULL; END;';
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_EIN(A VARCHAR2) IS BEGIN NULL; END;';
               EXECUTE IMMEDIATE 'CREATE OR REPLACE PROCEDURE '
             || 'CBL_NULL_EIO(A IN OUT VARCHAR2) IS BEGIN NULL; END;';
             END;
           END-EXEC.
           EXEC SQL ALLOCATE :CV END-EXEC.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN SELECT NVL(LENGTH(:T:TI(2)), 7) INTO :N
               FROM DUAL; END;
           END-EXEC.
           DISPLAY "read  " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN :T:TI(2) := NULL; END;
           END-EXEC.
           DISPLAY "assign" WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_TIN(:T:TI); END;
           END-EXEC.
           DISPLAY "tabin " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_TIO(:T:TI); END;
           END-EXEC.
           DISPLAY "tabio " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_EIN(:T:TI(2)); END;
           END-EXEC.
           DISPLAY "elin  " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_EIO(:T:TI(2)); END;
           END-EXEC.
           DISPLAY "elio  " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_TIN(:T:TI); CBL_NULL_EIN(:V:I); END;
           END-EXEC.
           DISPLAY "both  " WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN CBL_NULL_TIN(:T:TI); CBL_NULL_EIO(:V:I); END;
           END-EXEC.
           DISPLAY "bothio" WITH NO ADVANCING.
           PERFORM SHOW.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN OPEN :CV FOR SELECT 1 FROM DUAL;
               CBL_NULL_EIN(:V:I); END;
           END-EXEC.
           DISPLAY "cursor" WITH NO ADVANCING.
           PERFORM SHOW.
           EXEC SQL CLOSE :CV END-EXEC.
           PERFORM FILL-ITEMS.
           EXEC SQL EXECUTE
             BEGIN OPEN :CV FOR SELECT 1 FROM DUAL;
               CBL_NULL_EIO(:V:I); END;
           END-EXEC.
           DISPLAY "curio " WITH NO ADVANCING.
           PERFORM SHOW.
           EXEC SQL CLOSE :CV END-EXEC.
           EXEC SQL FREE :CV END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_NULL_TIN END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_NULL_TIO END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_NULL_EIN END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_NULL_EIO END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       FILL-ITEMS.
           MOVE "aa" TO T(1). MOVE 0 TO TI(1).
           MOVE "zz" TO T(2). MOVE -1 TO TI(2).
           MOVE "vv" TO V. MOVE -1 TO I.
           MOVE 0 TO N.
       SHOW.
           DISPLAY " [" T(1) "][" T(2) "][" V "]" WITH NO ADVANCING.
           MOVE TI(2) TO ED. DISPLAY ED WITH NO ADVANCING.
           MOVE I TO ED. DISPLAY ED WITH NO ADVANCING.
           MOVE N TO ED. DISPLAY ED WITH NO ADVANCING.
           MOVE SQLCODE TO ED. DISPLAY ED.
