       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATXT.
      * Pro*COBOL with ORACA=YES: ORASTXTC holds the bytes which
      * CALL "SQLGLS" gives, here X'8790' of Shift_JIS for U+2252,
      * not X'81E0', the code of JA16SJIS, and ORASTXTL the number of
      * bytes of the text (Pro*COBOL Programmer's Guide 19, 8.4.5.8,
      * 8-22; 10.2, 8-16, 8-17): the same compiled as with run.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 ORACA.
          05 ORACAID PIC X(8).
          05 ORACABC PIC S9(9) COMP.
          05 ORACCHF PIC S9(9) COMP.
          05 ORADBGF PIC S9(9) COMP.
          05 ORAHCHF PIC S9(9) COMP.
          05 ORASTXTF PIC S9(9) COMP.
          05 ORASTXT.
             49 ORASTXTL PIC S9(4) COMP.
             49 ORASTXTC PIC X(70).
          05 ORASFNM.
             49 ORASFNML PIC S9(4) COMP.
             49 ORASFNMC PIC X(70).
          05 ORASLNR PIC S9(9) COMP.
          05 ORAHOC PIC S9(9) COMP.
          05 ORAMOC PIC S9(9) COMP.
          05 ORACOC PIC S9(9) COMP.
          05 ORANOR PIC S9(9) COMP.
          05 ORANPR PIC S9(9) COMP.
          05 ORANEX PIC S9(9) COMP.
           EXEC ORACLE OPTION (ORACA=YES) END-EXEC.
       01 TEXT-LEN PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 3 TO ORASTXTF.
           MOVE SPACES TO ORASTXTC.
           EXEC SQL INSERT INTO T VALUES ('áê') END-EXEC.
           MOVE ORASTXTL TO TEXT-LEN.
           DISPLAY "ORASTXTL " TEXT-LEN.
           IF ORASTXTC(24:2) = X'8790'
             DISPLAY "ORASTXTC WITH X'8790'"
           END-IF.
           IF ORASTXTC(26:45) = "')"
             DISPLAY "ORASTXTC ENDS AFTER THE TEXT"
           END-IF.
           STOP RUN.
