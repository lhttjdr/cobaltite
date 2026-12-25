       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVARMF.
      * With the rules of Micro Focus (little-endian) the length
      * field of EXEC SQL VAR ... IS VARCHAR, VARRAW and LONG VARCHAR
      * is in the order of the bytes of the machine: "Oracle libraries
      * expect binary numbers to be stored in Little Endian format
      * (machine format)" (Pro*COBOL Programmer's Guide 19c, F.1.2,
      * GUID-5EBBE48C). A host variable of PIC X(n) holds it as its
      * first bytes, a group as a COMP-5 item of 2 or 4 bytes
      * (4.1.2.11, 4.1.2.19, 4.1.2.22; VAR, 4-39). The same with the
      * answers of varmf.toml. The RAW column is read back by
      * RAWTOHEX.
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
       01 VE PIC X(7).
           EXEC SQL VAR VE IS VARCHAR(5) END-EXEC.
       01 VR PIC X(6).
           EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
       01 VG.
          05 VG-LEN PIC S9(4) COMP-5.
          05 VG-ARR PIC X(5).
           EXEC SQL VAR VG IS VARCHAR(5) END-EXEC.
       01 LV.
          05 LV-LEN PIC S9(9) COMP-5.
          05 LV-ARR PIC X(6).
           EXEC SQL VAR LV IS LONG VARCHAR(6) END-EXEC.
       01 HX PIC X(8).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_VARMF';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_VARMF (ID NUMBER(4) NOT NULL,
             V VARCHAR2(10), R RAW(10)) END-EXEC.
      * In: 3 bytes of VE and 2 of VR, the lowest byte first.
           MOVE X"0300" TO VE(1:2).
           MOVE "ABCDE" TO VE(3:5).
           MOVE X"02000102ABFF" TO VR.
           EXEC SQL INSERT INTO CBL_VARMF VALUES (1, :VE, :VR)
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 2 TO VG-LEN.
           MOVE "XYZ" TO VG-ARR.
           EXEC SQL INSERT INTO CBL_VARMF (ID, V) VALUES (2, :VG)
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 4 TO LV-LEN.
           MOVE "LONGER" TO LV-ARR.
           EXEC SQL INSERT INTO CBL_VARMF (ID, V) VALUES (3, :LV)
           END-EXEC.
           PERFORM SHOW-CODE.
      * Out: the lengths which SQLLIB writes, the lowest byte first.
           MOVE ALL "*" TO VE.
           EXEC SQL SELECT V, RAWTOHEX(R) INTO :VE, :HX FROM CBL_VARMF
             WHERE ID = 1 END-EXEC.
           PERFORM SHOW-CODE.
           IF VE(1:2) = X"0300"
             DISPLAY "VE [" VE(3:3) "]"
           END-IF.
           DISPLAY "R [" HX "]".
           EXEC SQL SELECT V INTO :VE FROM CBL_VARMF WHERE ID = 3
           END-EXEC.
           IF VE(1:2) = X"0400"
             DISPLAY "VE [" VE(3:4) "]"
           END-IF.
           EXEC SQL SELECT V INTO :VG FROM CBL_VARMF WHERE ID = 1
           END-EXEC.
           MOVE VG-LEN TO SHOWN-N.
           DISPLAY "VG" SHOWN-N " [" VG-ARR(1:VG-LEN) "]".
           EXEC SQL SELECT V INTO :LV FROM CBL_VARMF WHERE ID = 2
           END-EXEC.
           MOVE LV-LEN TO SHOWN-N.
           DISPLAY "LV" SHOWN-N " [" LV-ARR(1:LV-LEN) "]".
           EXEC SQL DROP TABLE CBL_VARMF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
