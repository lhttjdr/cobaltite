       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSIRAW.
      * A RAW column fetched into the DATA of an ANSI descriptor item
      * of TYPE VARRAW (15), RAW (23), LONG RAW (24) and LONG VARRAW
      * (95) comes as its bytes, with no conversion (Pro*COBOL
      * Programmer's Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15,
      * 4.1.2.22), with the Oracle codes of TYPE_CODE=ORACLE, the
      * default (Table 10-3 on 10-9); later FETCHes of the same cursor
      * into PIC X host variables and into items of CHARF (96) get the
      * hexadecimal characters again (note 3). Before T0519 the RAW
      * items got those characters too.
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
       01 T15 PIC S9(9) COMP VALUE 15.
       01 T23 PIC S9(9) COMP VALUE 23.
       01 T24 PIC S9(9) COMP VALUE 24.
       01 T95 PIC S9(9) COMP VALUE 95.
       01 T96 PIC S9(9) COMP VALUE 96.
       01 L2 PIC S9(9) COMP VALUE 2.
       01 L4 PIC S9(9) COMP VALUE 4.
       01 VR PIC X(6).
       01 RW PIC X(2).
       01 LW PIC X(2).
       01 LV PIC X(8).
       01 H1 PIC X(4).
       01 H2 PIC X(4).
       01 H3 PIC X(4).
       01 H4 PIC X(4).
       01 X1 PIC X(4).
       01 X2 PIC X(4).
       01 X3 PIC X(4).
       01 X4 PIC X(4).
       01 B1 PIC 999.
       01 B2 PIC 999.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO DYN.
           STRING "SELECT HEXTORAW('0102'), HEXTORAW('0304'), "
                  "HEXTORAW('0506'), HEXTORAW('0708') FROM DUAL "
                  "UNION ALL SELECT HEXTORAW('090A'), "
                  "HEXTORAW('0B0C'), HEXTORAW('0D0E'), "
                  "HEXTORAW('ABFF') FROM DUAL "
                  "UNION ALL SELECT HEXTORAW('C1C2'), "
                  "HEXTORAW('C3C4'), HEXTORAW('C5C6'), "
                  "HEXTORAW('C7C8') FROM DUAL"
             DELIMITED BY SIZE INTO DYN.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 4 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T15,
             REF DATA = :VR END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T23,
             LENGTH = :L2, REF DATA = :RW END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 3 TYPE = :T24,
             LENGTH = :L2, REF DATA = :LW END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 4 TYPE = :T95,
             REF DATA = :LV END-EXEC.
           MOVE ALL "*" TO VR RW LW LV.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           COMPUTE B1 = FUNCTION ORD(VR(3:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(VR(4:1)) - 1.
           IF VR(1:2) = X"0200"
             DISPLAY "VR 2 [" B1 " " B2 "]"
           ELSE
             DISPLAY "VR ? [" B1 " " B2 "]"
           END-IF.
           COMPUTE B1 = FUNCTION ORD(RW(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(RW(2:1)) - 1.
           DISPLAY "RW [" B1 " " B2 "]".
           COMPUTE B1 = FUNCTION ORD(LW(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LW(2:1)) - 1.
           DISPLAY "LW [" B1 " " B2 "]".
           COMPUTE B1 = FUNCTION ORD(LV(5:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LV(6:1)) - 1.
           IF LV(1:4) = X"02000000"
             DISPLAY "LV 2 [" B1 " " B2 "]"
           ELSE
             DISPLAY "LV ? [" B1 " " B2 "]"
           END-IF.
      * The second row into PIC X host variables: the hexadecimal
      * characters (note 3), also after the FETCH into RAW items.
           MOVE ALL "*" TO X1 X2 X3 X4.
           EXEC SQL FETCH C1 INTO :X1, :X2, :X3, :X4 END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "X [" X1 " " X2 " " X3 " " X4 "]".
      * The third row into CHARF items: the hexadecimal characters.
           EXEC SQL ALLOCATE DESCRIPTOR 'chr' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'chr' COUNT = 4 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'chr' VALUE 1 TYPE = :T96,
             LENGTH = :L4, REF DATA = :H1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'chr' VALUE 2 TYPE = :T96,
             LENGTH = :L4, REF DATA = :H2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'chr' VALUE 3 TYPE = :T96,
             LENGTH = :L4, REF DATA = :H3 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'chr' VALUE 4 TYPE = :T96,
             LENGTH = :L4, REF DATA = :H4 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'chr' END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "H [" H1 " " H2 " " H3 " " H4 "]".
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'chr' END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
