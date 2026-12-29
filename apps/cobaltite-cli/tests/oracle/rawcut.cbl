       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWCT.
      * A RAW longer than its host variable of EXEC SQL VAR ... IS
      * VARRAW, RAW or LONG VARRAW is cut to the bytes which fit:
      * "If a value is truncated when fetched into a host variable,
      * no error is generated. In all cases a WARNING will be
      * signalled", and the indicator gets "the original length of
      * the column value" (Pro*COBOL Programmer's Guide 10.2, 4-18,
      * 4-19; Table 4-9 on 4-31). Four bytes are no truncation. The
      * same with the answers of rawcut.toml (T0518).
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
       01 VR PIC X(6).
           EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
       01 RG.
          05 RG-LEN PIC S9(4) COMP.
          05 RG-ARR PIC X(4).
           EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
       01 RW PIC X(4).
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       01 LG.
          05 LG-LEN PIC S9(9) COMP.
          05 LG-ARR PIC X(4).
           EXEC SQL VAR LG IS LONG VARRAW(4) END-EXEC.
       01 I1 PIC S9(4) COMP.
       01 I2 PIC S9(4) COMP.
       01 I3 PIC S9(4) COMP.
       01 I4 PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-R PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RAWCUT';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RAWCUT (R RAW(10), L LONG RAW)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_RAWCUT VALUES
             (HEXTORAW('4142434445'), HEXTORAW('4142434445')) END-EXEC.
           PERFORM SHOW-CODE.
      * Five bytes for four: each cut, the indicators 5, SQLWARN.
           MOVE ALL "*" TO VR RG RW LG.
           EXEC SQL SELECT R, R, R, L INTO :VR:I1, :RG:I2, :RW:I3,
             :LG:I4 FROM CBL_RAWCUT END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "WARN [" SQLWARN0 SQLWARN1 "]".
           IF (VR(1:2) = X"0004" OR VR(1:2) = X"0400")
             AND VR(3:4) = "ABCD"
             DISPLAY "VR [ABCD]"
           ELSE
             DISPLAY "VR ?"
           END-IF.
           MOVE RG-LEN TO SHOWN-N.
           DISPLAY "RG" SHOWN-N " [" RG-ARR "]".
           DISPLAY "RW [" RW "]".
           MOVE LG-LEN TO SHOWN-N.
           DISPLAY "LG" SHOWN-N " [" LG-ARR "]".
           PERFORM SHOW-INDICATORS.
      * Four bytes: no truncation, the indicator 0.
           EXEC SQL UPDATE CBL_RAWCUT SET R = HEXTORAW('57585960')
             WHERE R IS NOT NULL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 9 TO I3.
           EXEC SQL SELECT R INTO :RW:I3 FROM CBL_RAWCUT END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "RW [" RW "]".
           MOVE I3 TO SHOWN-N.
           DISPLAY "I3" SHOWN-N.
           EXEC SQL DROP TABLE CBL_RAWCUT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           MOVE SQLERRD(3) TO SHOWN-R.
           DISPLAY "SQLCODE" SHOWN-N " ROWS" SHOWN-R.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
       SHOW-INDICATORS.
           MOVE I1 TO SHOWN-N.
           DISPLAY "I1" SHOWN-N.
           MOVE I2 TO SHOWN-N.
           DISPLAY "I2" SHOWN-N.
           MOVE I3 TO SHOWN-N.
           DISPLAY "I3" SHOWN-N.
           MOVE I4 TO SHOWN-N.
           DISPLAY "I4" SHOWN-N.
