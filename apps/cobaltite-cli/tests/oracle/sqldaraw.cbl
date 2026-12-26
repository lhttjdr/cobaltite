       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASQLDARAW.
      * Oracle dynamic SQL Method 4: a RAW column fetched into buffers
      * whose SELDVTYP is VARRAW (15), RAW (23), LONG RAW (24) or LONG
      * VARRAW (95) gets its bytes, in the formats of EXEC SQL VAR
      * (Pro*COBOL Programmer's Guide 10.2, Table 11-2 on 11-12, with
      * the length field in SELDVLN, its note 2), as a RAW takes no
      * conversion (Table 4-9 on 4-31), and SELDVTYP determines "how
      * Oracle data is converted when stored in the data buffers"
      * (11-7); the next FETCH, with SELDVTYP
      * VARCHAR2 (1), gets the hexadecimal characters (note 3). The
      * SQLDA is COMP-5 with the rules of Micro Focus (11-3). Before
      * T0525 the RAW buffers got the hexadecimal characters.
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
             10 SELDV PIC S9(9) COMP-5.
             10 SELDFMT PIC S9(9) COMP-5.
             10 SELDVLN PIC S9(9) COMP-5.
             10 SELDFMTL PIC S9(4) COMP-5.
             10 SELDVTYP PIC S9(4) COMP-5.
             10 SELDI PIC S9(9) COMP-5.
             10 SELDH-VNAME PIC S9(9) COMP-5.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP-5.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP-5.
             10 SELDI-VNAME PIC S9(9) COMP-5.
             10 SELDI-MAX-VNAMEL PIC S9(4) COMP-5.
             10 SELDI-CUR-VNAMEL PIC S9(4) COMP-5.
             10 SELDFCLP PIC S9(9) COMP-5.
             10 SELDFCRCP PIC S9(9) COMP-5.
       01 XSELDI. 05 SEL-DI OCCURS 4 TIMES PIC S9(4) COMP-5.
       01 VR.
          05 VR-LEN PIC S9(4) COMP-5.
          05 VR-ARR PIC X(2).
       01 RW PIC X(2).
       01 LW PIC X(2).
       01 LV.
          05 LV-LEN PIC S9(9) COMP-5.
          05 LV-ARR PIC X(2).
       01 X1 PIC X(4).
       01 X2 PIC X(4).
       01 X3 PIC X(4).
       01 X4 PIC X(4).
       01 DYN PIC X(400).
       01 J PIC S9(4) COMP-5.
       01 B1 PIC 999.
       01 B2 PIC 999.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO DYN.
           STRING "SELECT HEXTORAW('0102'), HEXTORAW('0304'), "
                  "HEXTORAW('0506'), HEXTORAW('0708') FROM DUAL "
                  "UNION ALL SELECT HEXTORAW('C1C2'), "
                  "HEXTORAW('C3C4'), HEXTORAW('C5C6'), "
                  "HEXTORAW('ABFF') FROM DUAL"
             DELIMITED BY SIZE INTO DYN.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 4 TO SQLDNUM IN SELDSC.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
             MOVE 0 TO SELDFMTL(J) SEL-DI(J)
             CALL "SQLADR" USING SEL-DI(J) SELDI(J)
           END-PERFORM.
           MOVE 15 TO SELDVTYP(1).
           MOVE 4 TO SELDVLN(1).
           CALL "SQLADR" USING VR SELDV(1).
           MOVE 23 TO SELDVTYP(2).
           MOVE 2 TO SELDVLN(2).
           CALL "SQLADR" USING RW SELDV(2).
           MOVE 24 TO SELDVTYP(3).
           MOVE 2 TO SELDVLN(3).
           CALL "SQLADR" USING LW SELDV(3).
           MOVE 95 TO SELDVTYP(4).
           MOVE 6 TO SELDVLN(4).
           CALL "SQLADR" USING LV SELDV(4).
           MOVE ALL "*" TO VR RW LW LV.
           EXEC SQL FETCH C1 USING DESCRIPTOR SELDSC END-EXEC.
           PERFORM SHOW-CODE.
           MOVE VR-LEN TO SHOWN-N.
           COMPUTE B1 = FUNCTION ORD(VR-ARR(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(VR-ARR(2:1)) - 1.
           DISPLAY "VR" SHOWN-N " [" B1 " " B2 "]".
           COMPUTE B1 = FUNCTION ORD(RW(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(RW(2:1)) - 1.
           DISPLAY "RW [" B1 " " B2 "]".
           COMPUTE B1 = FUNCTION ORD(LW(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LW(2:1)) - 1.
           DISPLAY "LW [" B1 " " B2 "]".
           MOVE LV-LEN TO SHOWN-N.
           COMPUTE B1 = FUNCTION ORD(LV-ARR(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LV-ARR(2:1)) - 1.
           DISPLAY "LV" SHOWN-N " [" B1 " " B2 "]".
      * The second row as VARCHAR2 (1): the hexadecimal characters.
           MOVE 1 TO SELDVTYP(1) SELDVTYP(2) SELDVTYP(3) SELDVTYP(4).
           MOVE 4 TO SELDVLN(1) SELDVLN(2) SELDVLN(3) SELDVLN(4).
           CALL "SQLADR" USING X1 SELDV(1).
           CALL "SQLADR" USING X2 SELDV(2).
           CALL "SQLADR" USING X3 SELDV(3).
           CALL "SQLADR" USING X4 SELDV(4).
           MOVE ALL "*" TO X1 X2 X3 X4.
           EXEC SQL FETCH C1 USING DESCRIPTOR SELDSC END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "X [" X1 " " X2 " " X3 " " X4 "]".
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
