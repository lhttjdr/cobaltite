       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATXTBK.
      * Blocks of PL/SQL which give host variables longer texts: cut
      * with no exception, and the indicator gets the length (Pro*COBOL
      * Programmer's Guide 26, 6.1.3.2).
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
       01 TX PIC X(5) VALUE "xyz".
       01 VC.
          05 VC-LEN PIC S9(4) COMP VALUE 0.
          05 VC-ARR PIC X(4) VALUE SPACES.
           EXEC SQL VAR VC IS VARCHAR(4) END-EXEC.
       01 I1 PIC S9(4) COMP VALUE 0.
       01 I2 PIC S9(4) COMP VALUE 0.
       01 SHOWN PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               :TX := 'abcdef';
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           EXEC SQL EXECUTE
             BEGIN
               :TX:I1 := 'ABCDEFGH';
               :VC:I2 := '123456789';
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
      * One which fits sets the indicator to 0.
           EXEC SQL EXECUTE
             BEGIN
               :TX:I1 := 'fit';
               :VC:I2 := '12';
             END;
           END-EXEC.
           PERFORM SHOW-ALL.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-ALL.
           MOVE SQLCODE TO SHOWN.
           DISPLAY "SQLCODE" SHOWN " [" TX "] [" VC-ARR(1:2) "]".
           MOVE I1 TO SHOWN.
           DISPLAY "I1" SHOWN.
           MOVE I2 TO SHOWN.
           DISPLAY "I2" SHOWN.
           MOVE VC-LEN TO SHOWN.
           DISPLAY "VC" SHOWN.
