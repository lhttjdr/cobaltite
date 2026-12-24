       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLKW.
      * A host table of texts which a block of PL/SQL uses whole, not
      * by its elements or methods: Pro*COBOL binds it as a PL/SQL
      * table (Pro*COBOL Programmer's Guide 10.2, 6-11). At a database
      * in JA16SJIS Java has a host table of texts as a local table of
      * the wrap of the block, of a type of its own, so that its texts
      * go as bytes (T0358), and refuses it before the block runs
      * (.java.out).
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
       01 ELEM PIC X(4) OCCURS 2 TIMES.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "AB" TO ELEM(1).
           MOVE "CD" TO ELEM(2).
           MOVE 0 TO N.
           EXEC SQL EXECUTE
             DECLARE
               T DBMS_SQL.VARCHAR2_TABLE;
             BEGIN
               T := :ELEM;
               :N := T.COUNT;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "COUNT" SHOWN-N.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
