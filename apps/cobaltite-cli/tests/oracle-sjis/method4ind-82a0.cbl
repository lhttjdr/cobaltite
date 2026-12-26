       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISM4IND.
      * Oracle dynamic SQL Method 4 at a database in JA16SJIS
      * (oracle/method4ind.cbl for AL32UTF8): the indicators at SELDI
      * and BNDDI are 2-byte integers, PIC S9(4) COMP with the rules of
      * IBM (Pro*COBOL Programmer's Guide 10.2, 5-3, 11-4, 11-8; T0632).
      * Three characters of two bytes into four bytes: two of them,
      * the indicator 6, the length in bytes, and SQLWARN1 (8-9;
      * T0645); a NULL -1; the word behind the indicators stays.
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
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 SELDVAR OCCURS 4 TIMES.
             10 SELDV PIC S9(9) COMP.
             10 SELDFMT PIC S9(9) COMP.
             10 SELDVLN PIC S9(9) COMP.
             10 SELDFMTL PIC S9(4) COMP.
             10 SELDVTYP PIC S9(4) COMP.
             10 SELDI PIC S9(9) COMP.
             10 SELDH-VNAME PIC S9(9) COMP.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDI-VNAME PIC S9(9) COMP.
             10 SELDI-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDI-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDFCLP PIC S9(9) COMP.
             10 SELDFCRCP PIC S9(9) COMP.
       01 BNDDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 BNDDVAR OCCURS 4 TIMES.
             10 BNDDV PIC S9(9) COMP.
             10 BNDDFMT PIC S9(9) COMP.
             10 BNDDVLN PIC S9(9) COMP.
             10 BNDDFMTL PIC S9(4) COMP.
             10 BNDDVTYP PIC S9(4) COMP.
             10 BNDDI PIC S9(9) COMP.
             10 BNDDH-VNAME PIC S9(9) COMP.
             10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDI-VNAME PIC S9(9) COMP.
             10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDFCLP PIC S9(9) COMP.
             10 BNDDFCRCP PIC S9(9) COMP.
      * The indicators, with a word behind them which nothing may touch.
       01 XSELDI.
          05 SEL-DI OCCURS 4 TIMES PIC S9(4) COMP.
          05 BEHIND PIC S9(4) COMP VALUE 99.
       01 XBNDDI. 05 BND-DI OCCURS 2 TIMES PIC S9(4) COMP.
       01 XSELDV. 05 SEL-DV OCCURS 4 TIMES PIC X(4).
       01 XBNDDV. 05 BND-DV OCCURS 2 TIMES PIC X(2).
       01 DYN PIC X(200).
       01 J PIC S9(4) COMP.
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
           IF SEL-DV(1) = X"82A082A2"
             DISPLAY "TWO CHARACTERS"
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
