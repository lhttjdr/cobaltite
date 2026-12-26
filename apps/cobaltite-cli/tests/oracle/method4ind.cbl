       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAM4IND.
      * Oracle dynamic SQL Method 4: the indicators at SELDI and BNDDI
      * are 2-byte integers, "buffers that store indicator-variable
      * values" (Pro*COBOL Programmer's Guide 10.2, 11-8; 5-3; PIC
      * S9(4) in Figure 11-1 on 11-4): a cut text sets its length (5-3;
      * for Method 4, and in bytes, inferred: 11-8 has "a positive
      * integer"), a NULL -1, and what is behind them stays; a
      * NULL bind variable is NULL though the next indicator is 0. The
      * SQLDA is the 64-bit one, with addresses of S9(18) and
      * SELDFILL1, SELDFILL2 (26, Figure 11-1), COMP-5 (11-3).
      * Three characters of three bytes in AL32UTF8 (method4ind.
      * database); the same with the answers of method4ind.toml (T0632).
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
       01 SELDSC.
          05 SQLDNUM PIC S9(9) COMP-5.
          05 SQLDFND PIC S9(9) COMP-5.
          05 SELDVAR OCCURS 4 TIMES.
             10 SELDV PIC S9(18) COMP-5.
             10 SELDFMT PIC S9(18) COMP-5.
             10 SELDVLN PIC S9(9) COMP-5.
             10 SELDFMTL PIC S9(4) COMP-5.
             10 SELDVTYP PIC S9(4) COMP-5.
             10 SELDI PIC S9(18) COMP-5.
             10 SELDH-VNAME PIC S9(18) COMP-5.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP-5.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP-5.
             10 SELDFILL1 PIC S9(9) COMP-5.
             10 SELDI-VNAME PIC S9(18) COMP-5.
             10 SELDI-MAX-VNAMEL PIC S9(4) COMP-5.
             10 SELDI-CUR-VNAMEL PIC S9(4) COMP-5.
             10 SELDFILL2 PIC S9(9) COMP-5.
             10 SELDFCLP PIC S9(18) COMP-5.
             10 SELDFCRCP PIC S9(18) COMP-5.
       01 BNDDSC.
          05 SQLDNUM PIC S9(9) COMP-5.
          05 SQLDFND PIC S9(9) COMP-5.
          05 BNDDVAR OCCURS 4 TIMES.
             10 BNDDV PIC S9(18) COMP-5.
             10 BNDDFMT PIC S9(18) COMP-5.
             10 BNDDVLN PIC S9(9) COMP-5.
             10 BNDDFMTL PIC S9(4) COMP-5.
             10 BNDDVTYP PIC S9(4) COMP-5.
             10 BNDDI PIC S9(18) COMP-5.
             10 BNDDH-VNAME PIC S9(18) COMP-5.
             10 BNDDH-MAX-VNAMEL PIC S9(4) COMP-5.
             10 BNDDH-CUR-VNAMEL PIC S9(4) COMP-5.
             10 BNDDFILL1 PIC S9(9) COMP-5.
             10 BNDDI-VNAME PIC S9(18) COMP-5.
             10 BNDDI-MAX-VNAMEL PIC S9(4) COMP-5.
             10 BNDDI-CUR-VNAMEL PIC S9(4) COMP-5.
             10 BNDDFILL2 PIC S9(9) COMP-5.
             10 BNDDFCLP PIC S9(18) COMP-5.
             10 BNDDFCRCP PIC S9(18) COMP-5.
      * The indicators, with a word behind them which nothing may touch.
       01 XSELDI.
          05 SEL-DI OCCURS 4 TIMES PIC S9(4) COMP-5.
          05 BEHIND PIC S9(4) COMP-5 VALUE 99.
       01 XBNDDI. 05 BND-DI OCCURS 2 TIMES PIC S9(4) COMP-5.
       01 XSELDV. 05 SEL-DV OCCURS 4 TIMES PIC X(4).
       01 XBNDDV. 05 BND-DV OCCURS 2 TIMES PIC X(2).
       01 DYN PIC X(200).
       01 J PIC S9(4) COMP-5.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO DYN.
           STRING "SELECT TO_CHAR(UNISTR('\3042\3044\3046')), "
                  "NVL(:A, 'NULL'), NVL(:B, 'NULL'), "
                  "TO_CHAR(NULL) FROM DUAL"
             DELIMITED BY SIZE INTO DYN.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           MOVE 2 TO SQLDNUM IN BNDDSC.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 2
             MOVE 0 TO BNDDFMTL(J)
             MOVE 1 TO BNDDVTYP(J)
             MOVE 2 TO BNDDVLN(J)
             CALL "SQLADR" USING BND-DV(J) BNDDV(J)
             CALL "SQLADR" USING BND-DI(J) BNDDI(J)
           END-PERFORM.
           MOVE 4 TO SQLDNUM IN SELDSC.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
             MOVE 0 TO SELDFMTL(J)
             MOVE 1 TO SELDVTYP(J)
             MOVE 4 TO SELDVLN(J)
             MOVE 88 TO SEL-DI(J)
             CALL "SQLADR" USING SEL-DV(J) SELDV(J)
             CALL "SQLADR" USING SEL-DI(J) SELDI(J)
           END-PERFORM.
           MOVE ALL "*" TO XSELDV.
      * The first bind variable is NULL, the second is not.
           MOVE "AA" TO BND-DV(1).
           MOVE -1 TO BND-DI(1).
           MOVE "BB" TO BND-DV(2).
           MOVE 0 TO BND-DI(2).
           EXEC SQL OPEN C1 USING DESCRIPTOR BNDDSC END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL FETCH C1 USING DESCRIPTOR SELDSC END-EXEC.
           PERFORM SHOW-CODE.
      * The cut text warns, as in any FETCH (8-9; T0645).
           DISPLAY "WARN [" SQLWARN0 SQLWARN1 "]".
           IF SEL-DV(1) = X"E3818220"
             DISPLAY "ONE CHARACTER"
           END-IF.
           DISPLAY "[" SEL-DV(2) "] [" SEL-DV(3) "] [" SEL-DV(4) "]".
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
             MOVE SEL-DI(J) TO SHOWN-N
             DISPLAY "SEL-DI" SHOWN-N
           END-PERFORM.
           MOVE BEHIND TO SHOWN-N.
           DISPLAY "BEHIND" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
