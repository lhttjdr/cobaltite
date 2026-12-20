       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVSEND.
      * Pro*COBOL with a database: what EXEC SQL VAR sends (G 4-34 to
      * 4-38): NUMBER and VARNUM are numbers in the internal format of
      * Oracle (4-7, 4-8, Table 4-13 on 4-38), RAW and LONG RAW bytes,
      * which go into RAW and LONG RAW columns, into a VARCHAR2 as
      * hexadecimal characters, and compare with a RAW column, as
      * Sample Program 4 sends LONG RAW. The same with the
      * answers of varsend.toml.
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
       01 NUM PIC X(2).
           EXEC SQL VAR NUM IS NUMBER END-EXEC.
       01 VNUM PIC X(4).
           EXEC SQL VAR VNUM IS VARNUM END-EXEC.
       01 RW PIC X(4).
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       01 LRW PIC X(6).
           EXEC SQL VAR LRW IS LONG RAW END-EXEC.
       01 THE-ID PIC S9(4) COMP.
       01 HEX PIC X(16).
       01 TXT PIC X(20).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_VS';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_VS (ID NUMBER(4), R RAW(4),
             LR LONG RAW, TXT VARCHAR2(20)) END-EXEC.
      * 7 as NUMBER, 2767 as VARNUM (Table 4-13 on 4-38).
           MOVE X"C108" TO NUM.
           MOVE X"03C21C44" TO VNUM.
           MOVE X"0102ABFF" TO RW.
           MOVE X"00FF10203040" TO LRW.
           EXEC SQL INSERT INTO CBL_VS VALUES (:NUM, :RW, :LRW, :RW)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_VS (ID, TXT) VALUES (:VNUM, 'V')
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT ID, RAWTOHEX(R), TXT INTO :THE-ID, :HEX, :TXT
             FROM CBL_VS WHERE R = :RW END-EXEC.
           PERFORM SHOW-CODE.
           MOVE THE-ID TO SHOWN-N.
           DISPLAY "ROW" SHOWN-N " " HEX " " TXT.
           EXEC SQL SELECT TXT INTO :TXT FROM CBL_VS WHERE ID = :VNUM
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "VARNUM " TXT.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT LR FROM CBL_VS
             WHERE ID = :NUM END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :HEX END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "LONG RAW " HEX.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DROP TABLE CBL_VS END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
