-- P22 of T1260: does asking the database to parse the CALL itself (the SQL CALL statement) tell the modes of its
-- parameters, and does it accept a function which only SQL has (DECODE, VSIZE)? design/procobol-calls-and-nulls.md,
-- "The mode of a parameter".
SET SERVEROUTPUT ON FEEDBACK ON SQLBLANKLINES ON
SELECT BANNER_FULL FROM V$VERSION;
CREATE OR REPLACE PROCEDURE P(A NUMBER, B VARCHAR2) IS
BEGIN
  DBMS_OUTPUT.PUT_LINE('P ran with ' || A || B);
END;
/
CREATE OR REPLACE PROCEDURE P_OUT(A OUT NUMBER, B OUT VARCHAR2) IS
BEGIN
  A := 5; B := 'x';
END;
/
CREATE OR REPLACE PROCEDURE P_INOUT(A IN OUT NUMBER, B IN VARCHAR2) IS
BEGIN
  A := A + 1;
END;
/
CREATE OR REPLACE FUNCTION P_F(A NUMBER) RETURN NUMBER IS
BEGIN
  RETURN A * 2;
END;
/
DECLARE
  PROCEDURE ASK(WHAT VARCHAR2, T VARCHAR2) IS
    C INTEGER := DBMS_SQL.OPEN_CURSOR;
  BEGIN
    DBMS_SQL.PARSE(C, T, DBMS_SQL.NATIVE); DBMS_SQL.CLOSE_CURSOR(C); DBMS_OUTPUT.PUT_LINE(WHAT || ': compiles');
  EXCEPTION WHEN OTHERS THEN DBMS_SQL.CLOSE_CURSOR(C); DBMS_OUTPUT.PUT_LINE(WHAT || ': ' || SQLERRM);
  END;
BEGIN
  ASK('sql CALL IN, DECODE expression', 'CALL P(DECODE(1, 1, 2), TO_CHAR(0))');
  ASK('sql CALL IN, VSIZE expression', 'CALL P(VSIZE(1), TO_CHAR(0))');
  ASK('sql CALL IN, binds', 'CALL P(:1, :2)');
  ASK('sql CALL OUT, expressions', 'CALL P_OUT(TO_NUMBER(''0''), TO_CHAR(0))');
  ASK('sql CALL OUT, binds', 'CALL P_OUT(:1, :2)');
  ASK('sql CALL OUT, first expression second bind', 'CALL P_OUT(TO_NUMBER(''0''), :1)');
  ASK('sql CALL OUT, first bind second expression', 'CALL P_OUT(:1, TO_CHAR(0))');
  ASK('sql CALL INOUT, expression', 'CALL P_INOUT(TO_NUMBER(''0''), TO_CHAR(0))');
  ASK('sql CALL INOUT, binds', 'CALL P_INOUT(:1, :2)');
  ASK('plsql CALL statement with DECODE', 'BEGIN CALL P(DECODE(1, 1, 2), ''x''); END;');
  ASK('plsql CALL statement OUT expression', 'DECLARE N NUMBER; S VARCHAR2(9); BEGIN CALL P_OUT(TO_NUMBER(''0''), S); END;');
  ASK('plsql CALL statement OUT variables', 'DECLARE N NUMBER; S VARCHAR2(9); BEGIN CALL P_OUT(N, S); END;');
  ASK('sql CALL DECODE with bind', 'CALL P(DECODE(1, 1, 2), :1)');
  ASK('sql CALL literal at OUT with bind', 'CALL P_OUT(1, :1)');
  ASK('sql CALL function with INTO', 'CALL P_F(:1) INTO :2');
  ASK('sql CALL function with DECODE and INTO', 'CALL P_F(DECODE(1, 1, 2)) INTO :2');
  ASK('sql CALL wrong name', 'CALL NOSUCH(:1)');
  ASK('sql CALL wrong number of arguments', 'CALL P(:1)');
  ASK('sql CALL INOUT with literal second', 'CALL P_INOUT(:1, ''x'')');
  ASK('sql CALL INOUT with first bind at OUT', 'CALL P_OUT(:1, :2)');
END;
/
PROMPT the question of DECODE as the code asks it today, with a variable for :1
DECLARE
  C INTEGER := DBMS_SQL.OPEN_CURSOR;
BEGIN
  DBMS_SQL.PARSE(C, 'DECLARE COBALTITE_B1 VARCHAR2(32767); BEGIN P(DECODE(1, 1, 2), COBALTITE_B1); END;', DBMS_SQL.NATIVE);
  DBMS_SQL.CLOSE_CURSOR(C);
  DBMS_OUTPUT.PUT_LINE('today question: compiles');
EXCEPTION WHEN OTHERS THEN DBMS_SQL.CLOSE_CURSOR(C); DBMS_OUTPUT.PUT_LINE('today question: ' || SQLERRM);
END;
/
DROP FUNCTION P_F;
DROP PROCEDURE P;
DROP PROCEDURE P_OUT;
DROP PROCEDURE P_INOUT;
EXIT
