       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSICHARF.
      * The TYPE of an item of an ANSI descriptor decides how its PIC X
      * goes (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-12, Table 11-2
      * on 11-12): CHARF (96) with its trailing blanks as a CHAR, which
      * Oracle compares blank-padded with a CHAR column; VARCHAR2 (1)
      * without them, compared nonpadded (4-23; SQL Language Reference
      * 23, "Blank-Padded and Nonpadded Comparison Semantics"; T0352).
      * SQLERRD(3) counts the rows which the UPDATE finds.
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
       01 SHOWN-T PIC 99.
       01 BDSC PIC X(6) VALUE "BNDDSC".
       01 DYN-STATEMENT PIC X(60).
       01 TYP PIC S9(4) COMP.
       01 LEN PIC S9(9) COMP VALUE 5.
       01 DAT PIC X(5).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_AC';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_AC (K NUMBER(4), C3 CHAR(3),
             V VARCHAR2(5)) END-EXEC.
           EXEC SQL INSERT INTO CBL_AC VALUES (1, 'AB', 'AB') END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_AC MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR :BDSC END-EXEC.
           EXEC SQL SET DESCRIPTOR :BDSC COUNT = 1 END-EXEC.
           MOVE "AB" TO DAT.
           MOVE "UPDATE CBL_AC SET K = K WHERE C3 = :A"
             TO DYN-STATEMENT.
           PERFORM BOTH.
           MOVE "UPDATE CBL_AC SET K = K WHERE V = :A"
             TO DYN-STATEMENT.
           PERFORM BOTH.
           EXEC SQL DEALLOCATE DESCRIPTOR :BDSC END-EXEC.
           EXEC SQL DROP TABLE CBL_AC END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       BOTH.
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           MOVE 96 TO TYP.
           PERFORM ONE.
           MOVE 1 TO TYP.
           PERFORM ONE.
       ONE.
           EXEC SQL SET DESCRIPTOR :BDSC VALUE 1
             TYPE = :TYP, LENGTH = :LEN, DATA = :DAT END-EXEC.
           EXEC SQL EXECUTE S1 USING DESCRIPTOR :BDSC END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           MOVE TYP TO SHOWN-T.
           DISPLAY "TYPE " SHOWN-T " ROWS" SHOWN-N.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
