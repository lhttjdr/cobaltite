       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSIRAWGETA.
      * A RAW column fetched into ANSI descriptor items without DATA,
      * of TYPE VARRAW (15), RAW (23), LONG RAW (24) and LONG VARRAW
      * (95), is kept as its bytes, as the TYPE is "the external type
      * of your host variable" (Pro*COBOL Programmer's Guide 10.2,
      * 10-12), whose RAW takes no conversion (Table 4-9 on 4-31);
      * GET DESCRIPTOR DATA then gives those bytes to host variables
      * of EXEC SQL VAR ... IS RAW and the like (10-4). An item of
      * LENGTH 1 keeps the first byte, with the INDICATOR 2 and
      * SQLWARN1 (10-12). The next FETCH of the cursor into PIC X
      * host variables gets the hexadecimal characters (note 3).
      * The same with TYPE_CODE=ANSI (the .args), where the TYPE is
      * the negative of the Oracle code, as ANSI has none (10-3).
      * Before T0525 the items kept the hexadecimal characters.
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
       01 DYN PIC X(400).
       01 T15 PIC S9(9) COMP VALUE -15.
       01 T23 PIC S9(9) COMP VALUE -23.
       01 T24 PIC S9(9) COMP VALUE -24.
       01 T95 PIC S9(9) COMP VALUE -95.
       01 L1 PIC S9(9) COMP VALUE 1.
       01 L2 PIC S9(9) COMP VALUE 2.
       01 VR.
          05 VR-LEN PIC S9(4) COMP-5.
          05 VR-ARR PIC X(2).
           EXEC SQL VAR VR IS VARRAW(2) END-EXEC.
       01 RW PIC X(2).
           EXEC SQL VAR RW IS RAW(2) END-EXEC.
       01 LW PIC X(2).
           EXEC SQL VAR LW IS LONG RAW(2) END-EXEC.
       01 LV.
          05 LV-LEN PIC S9(9) COMP-5.
          05 LV-ARR PIC X(2).
           EXEC SQL VAR LV IS LONG VARRAW(2) END-EXEC.
       01 R1 PIC X(1).
           EXEC SQL VAR R1 IS RAW(1) END-EXEC.
       01 IND PIC S9(4) COMP.
       01 X1 PIC X(4).
       01 X2 PIC X(4).
       01 X3 PIC X(4).
       01 X4 PIC X(4).
       01 X5 PIC X(4).
       01 B1 PIC 999.
       01 B2 PIC 999.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO DYN.
           STRING "SELECT HEXTORAW('0102'), HEXTORAW('0304'), "
                  "HEXTORAW('0506'), HEXTORAW('0708'), "
                  "HEXTORAW('090A') FROM DUAL "
                  "UNION ALL SELECT HEXTORAW('C1C2'), "
                  "HEXTORAW('C3C4'), HEXTORAW('C5C6'), "
                  "HEXTORAW('C7C8'), HEXTORAW('ABFF') FROM DUAL"
             DELIMITED BY SIZE INTO DYN.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 5 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T15,
             LENGTH = :L2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T23,
             LENGTH = :L2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 3 TYPE = :T24,
             LENGTH = :L2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 4 TYPE = :T95,
             LENGTH = :L2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 5 TYPE = :T23,
             LENGTH = :L1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "SQLWARN1 " SQLWARN1.
           MOVE ALL "*" TO VR RW LW LV R1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 1 :VR = DATA END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2 :RW = DATA END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 3 :LW = DATA END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 4 :LV = DATA END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 5 :R1 = DATA,
             :IND = INDICATOR END-EXEC.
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
           COMPUTE B1 = FUNCTION ORD(R1) - 1.
           MOVE IND TO SHOWN-N.
           DISPLAY "R1 [" B1 "] IND" SHOWN-N.
      * The second row into PIC X host variables: the hexadecimal
      * characters (note 3), also after the FETCH into RAW items.
           MOVE ALL "*" TO X1 X2 X3 X4 X5.
           EXEC SQL FETCH C1 INTO :X1, :X2, :X3, :X4, :X5 END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "X [" X1 " " X2 " " X3 " " X4 " " X5 "]".
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
