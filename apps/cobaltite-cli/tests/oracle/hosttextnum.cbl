       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTTEXTNUM.
      * Pro*COBOL with a database: texts of digits fetched into numbers,
      * texts which are none, and columns of types which Oracle does not
      * convert to a number (Programmer's Guide 10.2, 4-31, 4-32). Rows
      * PHV-015, 142, 143, 250, 251, 254 and 258 to 262 of design/cases/
      * procobol-host-variables.tsv. Only the database decides whether
      * it can delete from the first query: without it the program is
      * refused there.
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
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 B PIC S9(4) COMP VALUE 7.
       01 P PIC S9(3)V99 COMP-3 VALUE 7.
       01 D PIC S9(3)V99 SIGN LEADING SEPARATE VALUE 7.
       01 F COMP-2 VALUE 7.
       01 T PIC S9(4) COMP OCCURS 3 VALUE 7.
       01 I PIC S9(4) COMP VALUE 7.
       01 K PIC 9.
       01 S-ED PIC -(5)9.
       01 N-ED PIC -(5)9.99.
       01 F-ED PIC -(5)9.999.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL DECLARE C CURSOR FOR
             SELECT T FROM (SELECT 1 K, '21' T FROM DUAL UNION ALL
             SELECT 2, '22' FROM DUAL) ORDER BY K END-EXEC.
           EXEC SQL DECLARE E CURSOR FOR
             SELECT DATE'2026-12-29' FROM DUAL END-EXEC.
           EXEC SQL SELECT '1234', '-1.5', ' 12 ', '1.5'
             INTO :B, :P, :D, :F FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '1E3', '1.999', '.5', '+5'
             INTO :B, :P, :D, :F FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT CAST('42' AS VARCHAR2(5)) INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '5.', '1E+2', '1E-1', '1e3'
             INTO :B, :P, :D, :F FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT N'12', CHR(9) || '8', '9' || CHR(9),
             CAST(CHR(10) || '6' AS NVARCHAR2(5))
             INTO :B, :P, :D, :F FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE 7 TO B P D F I.
      * No number: the item and its indicator stay.
           EXEC SQL SELECT '10F' INTO :B:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT ' ' INTO :P:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '1,5' INTO :D:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '0x10' INTO :F:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '- 5' INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '.' INTO :P:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '5' || CHR(0) INTO :D:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '5-' INTO :B:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '1E' INTO :F:I FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '5' || CHR(13) INTO :D:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
      * Full-width digits, and a full-width space.
           EXEC SQL SELECT TO_CHAR(UNISTR('\FF11')) INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT TO_CHAR(UNISTR('5\3000')) INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
      * A number too large, as one of a NUMBER.
           EXEC SQL SELECT '1000' INTO :P:I FROM DUAL END-EXEC.
           PERFORM SHOW.
      * Other types: each has its name in the message.
           EXEC SQL SELECT DATE'2026-12-29' INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW-MESSAGE.
           EXEC SQL SELECT HEXTORAW('1234') INTO :P:I FROM DUAL
             END-EXEC.
           PERFORM SHOW-MESSAGE.
           EXEC SQL SELECT TO_BLOB(HEXTORAW('31')) INTO :D:I FROM DUAL
             END-EXEC.
           PERFORM SHOW-MESSAGE.
           EXEC SQL SELECT TO_CLOB('12') INTO :F:I FROM DUAL END-EXEC.
           PERFORM SHOW-MESSAGE.
           EXEC SQL SELECT BFILENAME('D', 'F') INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW-MESSAGE.
      * The type decides, also for a NULL and without a row, and before
      * a host variable gets anything.
           EXEC SQL SELECT CAST(NULL AS DATE) INTO :B:I FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT SYSDATE INTO :B:I FROM DUAL WHERE 1 = 0
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT 5, SYSDATE INTO :B, :P FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL OPEN E END-EXEC.
           EXEC SQL FETCH E INTO :B END-EXEC.
           PERFORM SHOW.
           EXEC SQL CLOSE E END-EXEC.
      * A host table: the rows before the one which is no number.
           EXEC SQL SELECT T INTO :T FROM (SELECT 1 K, '1' T FROM DUAL
             UNION ALL SELECT 2, 'x' FROM DUAL
             UNION ALL SELECT 3, '3' FROM DUAL) ORDER BY K END-EXEC.
           MOVE SQLCODE TO S-ED. DISPLAY "# " S-ED WITH NO ADVANCING.
           MOVE SQLERRD(3) TO S-ED. DISPLAY " rows " S-ED.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 3
             MOVE T(K) TO S-ED DISPLAY "# " S-ED
           END-PERFORM.
      * A text which is none: the host variables before it have theirs.
           EXEC SQL SELECT 5, '10F', 6 INTO :B, :P, :D FROM DUAL
             END-EXEC.
           PERFORM SHOW.
      * A cursor.
           EXEC SQL OPEN C END-EXEC.
           PERFORM 3 TIMES
             EXEC SQL FETCH C INTO :B END-EXEC
             PERFORM SHOW
           END-PERFORM.
           EXEC SQL CLOSE C END-EXEC.
      * A session with a decimal comma.
           EXEC SQL ALTER SESSION SET NLS_NUMERIC_CHARACTERS = ',.'
             END-EXEC.
           EXEC SQL SELECT '1,5' INTO :P FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT '2.5' INTO :P FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO S-ED. DISPLAY "# " S-ED WITH NO ADVANCING.
           MOVE B TO S-ED. DISPLAY " " S-ED WITH NO ADVANCING.
           MOVE P TO N-ED. DISPLAY " " N-ED WITH NO ADVANCING.
           MOVE D TO N-ED. DISPLAY " " N-ED WITH NO ADVANCING.
           MOVE F TO F-ED.
           DISPLAY " " F-ED WITH NO ADVANCING.
           MOVE I TO S-ED. DISPLAY " " S-ED.
       SHOW-MESSAGE.
           PERFORM SHOW.
           DISPLAY "# " SQLERRMC(1:SQLERRML).
