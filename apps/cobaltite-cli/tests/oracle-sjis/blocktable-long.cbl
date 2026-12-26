       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLKL.
      * A host table of VARCHAR2 in a block of PL/SQL whose elements
      * have 16384 bytes, more than the 8000 characters of JA16SJIS
      * with which run binds shorter ones, so that it binds them with
      * 16383 characters (T0569; before, DPI-1019). Java sends the
      * elements as the hexadecimal characters of their bytes, two for
      * each, in a VARCHAR2 of PL/SQL of at most 32767 bytes (PL/SQL
      * Language Reference 19, VARCHAR2): the 16384th in a second one.
      * The last byte given is the second of a character of two.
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
       01 SHOWN-N PIC -(8)9.
       01 ELEM PIC X(16384) OCCURS 2 TIMES.
       01 N PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ALL "A" TO ELEM(1).
           MOVE "B" TO ELEM(2).
           MOVE 0 TO N.
           EXEC SQL EXECUTE
             BEGIN
               :N := LENGTH(:ELEM(1));
               :ELEM(2) := RPAD('c', 16382, 'd') ||
                 TO_CHAR(UNISTR('\3042'));
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "LENGTH" SHOWN-N.
           IF ELEM(1) = ALL "A" DISPLAY "THE SAME".
           IF ELEM(2)(1:2) = "cd" AND ELEM(2)(16382:1) = "d"
              AND ELEM(2)(16383:2) = X"82A0" DISPLAY "GIVEN".
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
