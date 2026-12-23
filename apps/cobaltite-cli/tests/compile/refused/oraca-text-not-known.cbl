       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAUNK.
      * Pro*COBOL with ORACA=YES: with X'8790' and X'81E0', the two
      * codes of U+2252 in Shift_JIS, in one statement, the bytes
      * which ORASTXTC holds are not known (Pro*COBOL Programmer's
      * Guide 19, 8.4.5.8, 8-22). run marks it not known; a compiled
      * program, which cannot, stops at the statement, as it reads it.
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
       PROCEDURE DIVISION.
           MOVE 3 TO ORASTXTF.
           DISPLAY "STARTED".
           EXEC SQL INSERT INTO T VALUES ('áêÅ‡') END-EXEC.
           DISPLAY ORASTXTC.
           STOP RUN.
