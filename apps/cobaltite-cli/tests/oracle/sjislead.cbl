       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLEAD.
      * Every byte X'81' to X'9F' and X'E0' to X'FC' of JA16SJIS,
      * the first bytes and X'85', X'86', X'EB', X'EC', X'EF', which
      * are no character, before each byte which cannot follow a first
      * byte, X'00' to X'3F', X'7F', X'FD' to X'FF', and A: X'xxyy41',
      * from host variables in JA16SJIS (NLS_LANG, sjislead.database)
      * to a database in AL32UTF8, which converts them (Database
      * Globalization Support Guide 19, GUID-372A5104; Pro*COBOL
      * Programmer's Guide 12.2, 4.9, 4-31; T0335). Shown is what the
      * database stores, grouped: PAIR where the two bytes are one
      * U+FFFD, APART where the first is U+FFFD and the next its own
      * character, else the bytes stored; with the first bytes which
      * give it. Not with the interpreter of PL/SQL, which refuses
      * U+FFFD (sql/interpreted.rs); the end of a text is in sjisend.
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
       01 H3 PIC X(3).
       01 RES PIC X(16).
       01 CNT PIC S9(9).
       01 LEADS PIC X(200).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJISLEAD';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJISLEAD
             (W CHAR(1), L NUMBER(3), T NUMBER(3), V VARCHAR2(10))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT L, V FROM CBL_SJISLEAD MODEL
             DIMENSION BY (L) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           PERFORM VARYING L FROM 129 BY 1 UNTIL L > 252
             IF L < 160 OR L > 223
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
                 FROM CBL_SJISLEAD))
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
           EXEC SQL DROP TABLE CBL_SJISLEAD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       ONE-LEAD.
           MOVE L TO PAIR-N.
           MOVE "C" TO W.
           PERFORM VARYING T FROM 0 BY 1 UNTIL T > 255
             IF T < 64 OR T = 127 OR T > 252
               MOVE PAIR-B TO H3(1:1)
               MOVE T TO PAIR-N
               MOVE PAIR-B TO H3(2:1)
               MOVE "A" TO H3(3:1)
               MOVE L TO PAIR-N
               EXEC SQL INSERT INTO CBL_SJISLEAD
                 VALUES (:W, :L, :T, :H3)
               END-EXEC
               PERFORM CHECK-CODE
             END-IF
           END-PERFORM.
       CHECK-CODE.
           IF SQLCODE NOT = 0
             MOVE SQLCODE TO SHOWN-N
             DISPLAY "SQLCODE" SHOWN-N " " W " " L " " T
           END-IF.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
