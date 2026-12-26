       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWTT.
      * Host tables of EXEC SQL VAR ... IS RAW, VARRAW and LONG VARRAW
      * in blocks of PL/SQL (T0656): PL/SQL tables of RAW (Pro*COBOL
      * Programmer's Guide 10.2, 6-10 to 6-13, Table 6-1 on 6-11), whose
      * elements go and come as bytes, with no conversion (Table 4-9 on
      * 4-31). A table which a block only reads keeps all of its data.
      * ARRAYLEN tells how many elements go (6-12).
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
       01 RT.
          05 RW PIC X(4) OCCURS 3.
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       01 VT.
          05 RV OCCURS 3.
             10 RV-LEN PIC S9(4) COMP.
             10 RV-ARR PIC X(4).
           EXEC SQL VAR RV IS VARRAW(4) END-EXEC.
       01 LT.
          05 LV OCCURS 3.
             10 LV-LEN PIC S9(9) COMP.
             10 LV-ARR PIC X(4).
           EXEC SQL VAR LV IS LONG VARRAW(4) END-EXEC.
       01 AT-S.
          05 RA PIC X(4) OCCURS 3 VALUE "****".
           EXEC SQL VAR RA IS RAW(4) END-EXEC.
       01 NA PIC S9(9) COMP VALUE 2.
           EXEC SQL ARRAYLEN RA (NA) END-EXEC.
       01 HX PIC X(20).
       01 J PIC S9(4) COMP.
       01 SHOWN PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE "ABCD" TO RW(1).
           MOVE "EFGH" TO RW(2).
           MOVE X"82A0FF00" TO RW(3).
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
             MOVE 4 TO RV-LEN(J)
             MOVE "IJKL" TO RV-ARR(J)
             MOVE 4 TO LV-LEN(J)
             MOVE "MNOP" TO LV-ARR(J)
           END-PERFORM.
      * IN, with an element of two bytes: the rest of it stays.
           MOVE 2 TO RV-LEN(2).
           EXEC SQL EXECUTE
             BEGIN
               :HX := RAWTOHEX(:RW(3)) || '|' || RAWTOHEX(:RV(2));
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * OUT and IN OUT.
           MOVE 4 TO RV-LEN(2).
           EXEC SQL EXECUTE
             BEGIN
               :RW(2) := UTL_RAW.REVERSE(:RW(1));
               :RV(3) := UTL_RAW.CONCAT(HEXTORAW('616263'),
                 UTL_RAW.SUBSTR(:RV(1), 4, 1));
               :LV(1) := UTL_RAW.CONCAT(UTL_RAW.SUBSTR(:LV(2), 3, 2),
                 HEXTORAW('3132'));
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           IF RW(3) = X"82A0FF00" DISPLAY "BYTES".
      * ARRAYLEN: two elements.
           EXEC SQL EXECUTE
             BEGIN
               BEGIN
                 :HX := RAWTOHEX(:RA(3));
               EXCEPTION WHEN NO_DATA_FOUND THEN
                 :HX := RAWTOHEX(:RA(2)) || 'NO';
               END;
               :RA(1) := HEXTORAW('5A5A5A5A');
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           DISPLAY "RA [" RA(1) RA(2) RA(3) "]".
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-ALL.
           MOVE SQLCODE TO SHOWN.
           DISPLAY "SQLCODE" SHOWN " HX [" HX "]".
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
           DISPLAY "RW [" RW(1) RW(2) "]".
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
             MOVE RV-LEN(J) TO SHOWN
             DISPLAY "RV" SHOWN " [" RV-ARR(J) "]"
             MOVE LV-LEN(J) TO SHOWN
             DISPLAY "LV" SHOWN " [" LV-ARR(J) "]"
           END-PERFORM.
