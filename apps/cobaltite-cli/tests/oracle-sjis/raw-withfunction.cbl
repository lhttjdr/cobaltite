       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRWF.
      * A query with a function of its WITH (plsql_declarations, SQL
      * Language Reference 19, SELECT, GUID-CFA006CA), by dynamic SQL,
      * at a database in JA16SJIS: Java wraps each query in a WITH so
      * that the server gives the bytes of CHAR data, and Oracle takes
      * no plsql_declarations there: refused in Java
      * (raw-withfunction.java.out, T0337); run and compiled get it.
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
       01 K-N PIC S9(9) COMP.
       01 SAL-N PIC S9(9) COMP.
       01 DK-N PIC S9(9) COMP.
       01 TXT PIC X(4).
       01 LOC PIC X(10).
       01 STMT PIC X(120).
       01 HEX-IN PIC X(4).
       01 HEX-OUT PIC X(8).
       01 HEX-DIGITS PIC X(16) VALUE "0123456789ABCDEF".
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 I PIC 9(4) COMP.
       01 H PIC 9(4) COMP.
       01 L PIC 9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "WITH FUNCTION F(X VARCHAR2) RETURN VARCHAR2 IS "
             "BEGIN RETURN X; END; "
             "SELECT F(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))) "
             "FROM DUAL"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO TXT.
           EXEC SQL FETCH C1 INTO :TXT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "ROW " HEX-OUT.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-HEX.
           MOVE SPACES TO HEX-OUT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE HEX-IN(I:1) TO PAIR-B
             DIVIDE PAIR-N BY 16 GIVING H REMAINDER L
             MOVE HEX-DIGITS(H + 1:1) TO HEX-OUT(I * 2 - 1:1)
             MOVE HEX-DIGITS(L + 1:1) TO HEX-OUT(I * 2:1)
           END-PERFORM.
