       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISEND.
      * Each first byte of JA16SJIS, X'81' to X'9F' and X'E0' to X'FC'
      * but X'85', X'86', X'EB', X'EC' and X'EF', which are no
      * character, at the end of a text, after A: X'41xx', from
      * host variables in JA16SJIS (NLS_LANG, sjisend.database) to a
      * database in AL32UTF8, which converts them (Database
      * Globalization Support Guide 19, GUID-372A5104; Pro*COBOL
      * Programmer's Guide 12.2, 4.9, 4-31; T0335). Shown is what the
      * database stores, grouped, with the bytes which give it: a
      * first byte is dropped. The interpreter of PL/SQL, which takes
      * the characters of the host variables, gives the same
      * (sjisend.interpreter); a first byte alone is in sjiscut.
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
       01 DB-SET PIC X(8).
       01 K PIC S9(9).
       01 W PIC X.
       01 L PIC 9(4) COMP.
       01 T PIC 9(4) COMP.
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 H2 PIC X(2).
       01 RES PIC X(16).
       01 CNT PIC S9(9).
       01 LEADS PIC X(200).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJISEND';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJISEND
             (W CHAR(1), L NUMBER(3), T NUMBER(3), V VARCHAR2(10))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT L, V FROM CBL_SJISEND MODEL
             DIMENSION BY (L) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           PERFORM VARYING L FROM 129 BY 1 UNTIL L > 252
             IF (L < 160 OR L > 223) AND L NOT = 133 AND L NOT = 134
               AND L NOT = 235 AND L NOT = 236 AND L NOT = 239
               PERFORM ONE-LEAD
             END-IF
           END-PERFORM.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE GROUPS CURSOR FOR
             SELECT W, R, COUNT(*),
               LISTAGG(DISTINCT TO_CHAR(L, 'FM0X'), ' ')
                 WITHIN GROUP (ORDER BY TO_CHAR(L, 'FM0X'))
             FROM (SELECT W, L,
                 CASE
                   WHEN S = 'EFBFBD41' AND W = 'C' THEN 'PAIR'
                   WHEN W = 'C' AND S = 'EFBFBD'
                     || CASE WHEN T >= 253 THEN 'EFBFBD'
                        ELSE TO_CHAR(T, 'FM0X') END || '41'
                     THEN 'APART'
                   ELSE S END R
               FROM (SELECT W, L, T,
                   NVL(RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)), 'NULL') S
                 FROM CBL_SJISEND))
             GROUP BY W, R ORDER BY W, R
           END-EXEC.
           EXEC SQL OPEN GROUPS END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
             EXEC SQL FETCH GROUPS INTO :W, :RES, :CNT, :LEADS
             END-EXEC
             IF SQLCODE = 0
               MOVE CNT TO SHOWN-N
               DISPLAY W " " RES SHOWN-N " " LEADS(1:FUNCTION
                 LENGTH(FUNCTION TRIM(LEADS)))
             END-IF
           END-PERFORM.
           EXEC SQL CLOSE GROUPS END-EXEC.
           EXEC SQL DROP TABLE CBL_SJISEND END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       ONE-LEAD.
           MOVE L TO PAIR-N.
           MOVE "A" TO H2(1:1). MOVE PAIR-B TO H2(2:1).
           MOVE "A" TO W. MOVE 0 TO T.
           EXEC SQL INSERT INTO CBL_SJISEND VALUES (:W, :L, :T, :H2)
           END-EXEC.
           PERFORM CHECK-CODE.
       CHECK-CODE.
           IF SQLCODE NOT = 0
             MOVE SQLCODE TO SHOWN-N
             DISPLAY "SQLCODE" SHOWN-N " " W " " L " " T
           END-IF.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
