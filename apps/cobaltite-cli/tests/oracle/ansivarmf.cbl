       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSIVARMF.
      * With the rules of Micro Focus (little-endian) and DYNAMIC=ANSI
      * the length field of the DATA of a PIC X(n) of TYPE VARCHAR
      * (9), VARRAW (15) and LONG VARCHAR (94) is in the order of the
      * bytes of the machine: "Oracle libraries expect binary numbers
      * to be stored in Little Endian format (machine format)"
      * (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C). In
      * by DATA and REF DATA, out by REF DATA of a FETCH and by GET
      * DESCRIPTOR. The same with the answers of ansivarmf.toml. The
      * RAW column is read back by RAWTOHEX. TYPE and LENGTH come from
      * COMP and COMP-5 items (Table 4-6 on 4-12; T0643).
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
       01 DYN PIC X(80).
       01 T9 PIC S9(9) COMP VALUE 9.
       01 T15 PIC S9(9) COMP-5 VALUE 15.
       01 T94 PIC S9(9) COMP VALUE 94.
       01 T96 PIC S9(4) COMP-5 VALUE 96.
       01 L8 PIC S9(9) COMP-5 VALUE 8.
       01 VE PIC X(7).
       01 VR PIC X(6).
       01 LV PIC X(10).
       01 VO PIC X(7).
       01 LZ PIC X(10).
       01 LO PIC X(10).
       01 HX PIC X(8).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_ANSIVARMF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_ANSIVARMF (ID NUMBER(4) NOT NULL,
             V VARCHAR2(10), R RAW(10)) END-EXEC.
      * In: 3 bytes of VE by DATA, 2 of VR by REF DATA and 4 of LV by
      * DATA, the lowest byte of each length first.
           MOVE X"0300" TO VE(1:2).
           MOVE "ABCDE" TO VE(3:5).
           MOVE X"02000102ABFF" TO VR.
           EXEC SQL ALLOCATE DESCRIPTOR 'in' END-EXEC.
           MOVE "INSERT INTO CBL_ANSIVARMF VALUES (1, :V, :R)" TO DYN.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' COUNT = 2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' VALUE 1 TYPE = :T9,
             DATA = :VE END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' VALUE 2 TYPE = :T15,
             REF DATA = :VR END-EXEC.
           EXEC SQL EXECUTE S1 USING DESCRIPTOR 'in' END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X"04000000" TO LV(1:4).
           MOVE "LONGER" TO LV(5:6).
           MOVE "INSERT INTO CBL_ANSIVARMF (ID, V) VALUES (2, :V)"
             TO DYN.
           EXEC SQL PREPARE S2 FROM :DYN END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' COUNT = 1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' VALUE 1 TYPE = :T94,
             DATA = :LV END-EXEC.
           EXEC SQL EXECUTE S2 USING DESCRIPTOR 'in' END-EXEC.
           PERFORM SHOW-CODE.
      * Out: the lengths which SQLLIB writes, the lowest byte first.
           MOVE "SELECT V, RAWTOHEX(R) FROM CBL_ANSIVARMF WHERE ID = 1"
             TO DYN.
           EXEC SQL PREPARE S3 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C3 CURSOR FOR S3 END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 2 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T9,
             REF DATA = :VO END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T96,
             LENGTH = :L8, REF DATA = :HX END-EXEC.
           MOVE ALL "*" TO VO.
           EXEC SQL OPEN C3 END-EXEC.
           EXEC SQL FETCH C3 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           IF VO(1:2) = X"0300"
             DISPLAY "VO [" VO(3:3) "]"
           END-IF.
           DISPLAY "R [" HX "]".
           EXEC SQL CLOSE C3 END-EXEC.
           MOVE "SELECT V FROM CBL_ANSIVARMF WHERE ID = 2" TO DYN.
           EXEC SQL PREPARE S4 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C4 CURSOR FOR S4 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 1 END-EXEC.
           MOVE LOW-VALUES TO LZ.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T94,
             DATA = :LZ END-EXEC.
           MOVE ALL "*" TO LO.
           EXEC SQL OPEN C4 END-EXEC.
           EXEC SQL FETCH C4 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 1 :LO = DATA END-EXEC.
           IF LO(1:4) = X"04000000"
             DISPLAY "LO [" LO(5:4) "]"
           END-IF.
           EXEC SQL CLOSE C4 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'in' END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL DROP TABLE CBL_ANSIVARMF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
