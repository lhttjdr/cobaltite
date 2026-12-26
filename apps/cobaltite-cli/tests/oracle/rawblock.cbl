       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBK.
      * Host variables of EXEC SQL VAR ... IS RAW, LONG RAW, VARRAW and
      * LONG VARRAW in blocks of PL/SQL (T0526): bound as a RAW and
      * given back as bytes, with no conversion (Pro*COBOL Programmer's
      * Guide 10.2, Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22). The
      * length field has the maximum before a block which gives a value
      * (6-1, 6-8), and the number of bytes after it (4-8). A NULL sets
      * the indicator to -1 and leaves the host variable (6-2). A VARRAW
      * which a block only reads keeps all of its data.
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
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 RG.
          05 RG-LEN PIC S9(4) COMP.
          05 RG-ARR PIC X(4).
           EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
       01 LG.
          05 LG-LEN PIC S9(9) COMP.
          05 LG-ARR PIC X(4).
           EXEC SQL VAR LG IS LONG VARRAW(4) END-EXEC.
       01 RW PIC X(4).
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       01 LR PIC X(4).
           EXEC SQL VAR LR IS LONG RAW(4) END-EXEC.
       01 HX PIC X(20).
       01 I1 PIC S9(4) COMP.
       01 I2 PIC S9(4) COMP.
       01 SHOWN PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * IN: the bytes are read as they are.
           MOVE 4 TO RG-LEN.
           MOVE "ABCD" TO RG-ARR.
           MOVE "WXYZ" TO RW.
           EXEC SQL EXECUTE
             BEGIN
               :HX := RAWTOHEX(:RG) || '|' || RAWTOHEX(:RW);
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * IN of two bytes: the other two of the data stay.
           MOVE 2 TO RG-LEN.
           EXEC SQL EXECUTE
             BEGIN
               :HX := RAWTOHEX(:RG);
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * Arguments of functions which only read it.
           EXEC SQL EXECUTE
             BEGIN
               :HX := RAWTOHEX(UTL_RAW.REVERSE(:RG)) || '|' ||
                 UTL_RAW.COMPARE(:RG, HEXTORAW('4142'));
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * IN of no bytes, which is NULL for PL/SQL: no value comes back.
           MOVE 0 TO RG-LEN.
           EXEC SQL EXECUTE
             BEGIN
               :HX := NVL(RAWTOHEX(:RG), 'EMPTY');
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * IN OUT.
           MOVE 4 TO RG-LEN.
           EXEC SQL EXECUTE
             BEGIN
               :RG := UTL_RAW.CONCAT(UTL_RAW.SUBSTR(:RG, 3, 2),
                 UTL_RAW.SUBSTR(:RG, 1, 2));
               :RW := UTL_RAW.REVERSE(:RW);
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * OUT.
           MOVE 4 TO LG-LEN.
           MOVE SPACES TO LG-ARR LR.
           EXEC SQL EXECUTE
             BEGIN
               :LG := HEXTORAW('31323334');
               :LR := HEXTORAW('35363738');
             END;
           END-EXEC.
           MOVE LG-LEN TO SHOWN.
           DISPLAY "LG" SHOWN " [" LG-ARR "] LR [" LR "]".
      * NULL in and out, with indicators.
           MOVE -1 TO I1.
           EXEC SQL EXECUTE
             BEGIN
               :HX := NVL(RAWTOHEX(:RW:I1), 'NULL');
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           MOVE 0 TO I1.
           MOVE 9 TO I2.
           EXEC SQL EXECUTE
             BEGIN
               :RW:I1 := NULL;
               :RG:I2 := HEXTORAW('61626364');
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           MOVE I1 TO SHOWN.
           DISPLAY "I1" SHOWN.
           MOVE I2 TO SHOWN.
           DISPLAY "I2" SHOWN.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-ALL.
           MOVE SQLCODE TO SHOWN.
           DISPLAY "SQLCODE" SHOWN.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
           MOVE RG-LEN TO SHOWN.
           DISPLAY "RG" SHOWN " [" RG-ARR "] RW [" RW "] HX [" HX "]".
