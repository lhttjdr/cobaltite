       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASJIS.
      * Pro*COBOL: SQLERRMC and CALL "SQLGLM" have the message of an
      * error in bytes of the character set of NLS_LANG, here JA16SJIS
      * (Pro*COBOL Programmer's Guide 12.2, 4-33; 19, 8.3.4.4, 8-11;
      * 10.2, 8-9, 8-10): the same compiled as with run.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 MSG PIC X(100).
       01 MAX-SIZE PIC S9(9) COMP VALUE 100.
       01 MSG-LEN PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL DELETE FROM T END-EXEC.
           DISPLAY "SQLERRML " SQLERRML.
           IF SQLERRMC(1:3) = X'4182A0' AND
              SQLERRMC(66:5) = X'82A082A020'
             DISPLAY "SQLERRMC IN JA16SJIS"
           END-IF.
           CALL "SQLGLM" USING MSG MAX-SIZE MSG-LEN.
           DISPLAY "MSG-LEN " MSG-LEN.
           IF MSG(80:3) = X'82A020'
             DISPLAY "SQLGLM IN JA16SJIS"
           END-IF.
           MOVE 10 TO MAX-SIZE.
           CALL "SQLGLM" USING MSG MAX-SIZE MSG-LEN.
           DISPLAY "MSG-LEN " MSG-LEN.
           IF MSG(1:10) = X'4182A082A082A082A020'
             DISPLAY "CUT BEFORE A CHARACTER"
           END-IF.
           STOP RUN.
