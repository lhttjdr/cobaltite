       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLWF.
      * A LONG with X'4182' from a query with a function of its WITH
      * (plsql_declarations, SQL Language Reference 19, SELECT,
      * GUID-CFA006CA), by dynamic SQL. Java does not read it through
      * DBMS_SQL in a block of its own, whose lines ORA-06512 could
      * not be told from those of the function (T0358), and refuses
      * the LONG at the FETCH: the driver gives it only as characters,
      * from which the server drops X'82' at the end (GUID-B53EF51C;
      * .java.out).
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
       01 SHOWN-B PIC ZZ9.
       01 STMT PIC X(120).
       01 BACK PIC X(4).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LWF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LWF (K NUMBER, L LONG)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LWF VALUES
             (1, UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "WITH FUNCTION F(X NUMBER) RETURN NUMBER IS "
             "BEGIN RETURN X; END; "
             "SELECT L FROM CBL_SJIS_LWF WHERE F(K) = 1"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO BACK.
           EXEC SQL FETCH C1 INTO :BACK END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "LONG" WITH NO ADVANCING.
           MOVE BACK TO BYTES.
           PERFORM SHOW-BYTES.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_LWF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BYTES.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             COMPUTE SHOWN-B = FUNCTION ORD(BYTES(I:1)) - 1
             DISPLAY " " SHOWN-B WITH NO ADVANCING
           END-PERFORM.
           DISPLAY " ".
