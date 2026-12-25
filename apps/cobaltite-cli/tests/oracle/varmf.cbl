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
      * answers of varmf.toml.
      * A RAW column comes into a PIC X host variable as hexadecimal
      * characters, into VARRAW and LONG VARRAW as its bytes, with
      * no conversion, by SELECT INTO, a cursor, a cursor variable
      * and RETURNING ... INTO, also in a group of a length item and
      * the data;
      * a VARRAW goes to the database as a RAW, of type 23 for DUMP
      * (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31; 23,
      * 4.1.2.15, 4.1.2.22).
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
       01 LR PIC X(10).
           EXEC SQL VAR LR IS LONG VARRAW(6) END-EXEC.
       01 RG.
          05 RG-LEN PIC S9(4) COMP-5.
          05 RG-ARR PIC X(4).
           EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
       01 LG.
          05 LG-LEN PIC S9(9) COMP-5.
          05 LG-ARR PIC X(6).
           EXEC SQL VAR LG IS LONG VARRAW(6) END-EXEC.
       01 CUR SQL-CURSOR.
       01 HX PIC X(8).
       01 DM PIC X(24).
       01 B1 PIC 999.
       01 B2 PIC 999.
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
             V VARCHAR2(10), R RAW(10), L LONG RAW) END-EXEC.
      * In: 3 bytes of VE and 2 of VR, the lowest byte first.
           MOVE X"0300" TO VE(1:2).
           MOVE "ABCDE" TO VE(3:5).
           MOVE X"02000102ABFF" TO VR.
           EXEC SQL INSERT INTO CBL_VARMF (ID, V, R) VALUES (1, :VE,
             :VR) END-EXEC.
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
      * The VARRAW as a RAW: DUMP tells type 23 and its 2 bytes.
           EXEC SQL SELECT DUMP(:VR) INTO :DM FROM DUAL END-EXEC.
           DISPLAY "DUMP [" DM "]".
           EXEC SQL INSERT INTO CBL_VARMF (ID, L) VALUES (4, :VR)
           END-EXEC.
           PERFORM SHOW-CODE.
      * Out: the lengths which SQLLIB writes, the lowest byte first.
      * The RAW into PIC X as hexadecimal characters.
           MOVE ALL "*" TO VE.
           EXEC SQL SELECT V, R INTO :VE, :HX FROM CBL_VARMF
             WHERE ID = 1 END-EXEC.
           PERFORM SHOW-CODE.
           IF VE(1:2) = X"0300"
             DISPLAY "VE [" VE(3:3) "]"
           END-IF.
           DISPLAY "R [" HX "]".
      * The RAW into VARRAW as its bytes: SELECT INTO, a cursor and a
      * cursor variable.
           MOVE ALL "*" TO VR.
           EXEC SQL SELECT R INTO :VR FROM CBL_VARMF WHERE ID = 1
           END-EXEC.
           PERFORM SHOW-VR.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT R FROM CBL_VARMF WHERE ID = 1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE ALL "*" TO VR.
           EXEC SQL FETCH C1 INTO :VR END-EXEC.
           PERFORM SHOW-VR.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT R FROM CBL_VARMF WHERE ID = 1;
             END;
           END-EXEC.
           MOVE ALL "*" TO VR.
           EXEC SQL FETCH :CUR INTO :VR END-EXEC.
           PERFORM SHOW-VR.
           EXEC SQL CLOSE :CUR END-EXEC.
      * RETURNING ... INTO the VARRAW: the bytes too (T0516).
           MOVE ALL "*" TO VR.
           EXEC SQL UPDATE CBL_VARMF SET ID = 1 WHERE ID = 1
             RETURNING R INTO :VR END-EXEC.
           PERFORM SHOW-VR.
      * The LONG RAW into LONG VARRAW as its bytes.
           MOVE ALL "*" TO LR.
           EXEC SQL SELECT L INTO :LR FROM CBL_VARMF WHERE ID = 4
           END-EXEC.
           COMPUTE B1 = FUNCTION ORD(LR(5:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LR(6:1)) - 1.
           IF LR(1:4) = X"02000000"
             DISPLAY "LR 2 [" B1 " " B2 "]"
           ELSE
             DISPLAY "LR ? [" B1 " " B2 "]"
           END-IF.
      * Groups of VARRAW and LONG VARRAW, a length item and the data,
      * get the bytes too (T0517).
           MOVE ALL "*" TO RG-ARR.
           EXEC SQL SELECT R INTO :RG FROM CBL_VARMF WHERE ID = 1
           END-EXEC.
           COMPUTE B1 = FUNCTION ORD(RG-ARR(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(RG-ARR(2:1)) - 1.
           MOVE RG-LEN TO SHOWN-N.
           DISPLAY "RG" SHOWN-N " [" B1 " " B2 "]".
           MOVE ALL "*" TO LG-ARR.
           EXEC SQL SELECT L INTO :LG FROM CBL_VARMF WHERE ID = 4
           END-EXEC.
           COMPUTE B1 = FUNCTION ORD(LG-ARR(1:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(LG-ARR(2:1)) - 1.
           MOVE LG-LEN TO SHOWN-N.
           DISPLAY "LG" SHOWN-N " [" B1 " " B2 "]".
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
       SHOW-VR.
           PERFORM SHOW-CODE.
           COMPUTE B1 = FUNCTION ORD(VR(3:1)) - 1.
           COMPUTE B2 = FUNCTION ORD(VR(4:1)) - 1.
           IF VR(1:2) = X"0200"
             DISPLAY "VR 2 [" B1 " " B2 "]"
           ELSE
             DISPLAY "VR ? [" B1 " " B2 "]"
           END-IF.
