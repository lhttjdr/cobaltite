       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAINDMA.
      * The indicator of an item of an ANSI descriptor is -2 where the
      * length of the value which is cut is too large for a 2-byte
      * integer (Pro*COBOL Programmer's Guide 10.2, 4-19, 5-3; "The
      * associated indicator value", 10-12), as for a static INTO
      * (indminus2.cbl): a LONG RAW of 32768 bytes by REF DATA with
      * REF INDICATOR, and by GET DESCRIPTOR of an item which keeps
      * it. The same with the answers of indminus2-ansi.toml (T0561).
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
       01 BIG PIC X(32768).
           EXEC SQL VAR BIG IS LONG RAW(32768) END-EXEC.
       01 RW PIC X(4).
           EXEC SQL VAR RW IS LONG RAW(4) END-EXEC.
       01 I1 PIC S9(4) COMP.
       01 I2 PIC S9(4) COMP.
       01 DYN PIC X(40) VALUE "SELECT L FROM CBL_INDMA".
       01 T24 PIC S9(9) COMP VALUE 24.
       01 L4 PIC S9(9) COMP VALUE 4.
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-R PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_INDMA';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_INDMA (ID NUMBER(4), L LONG RAW)
           END-EXEC.
           MOVE ALL "B" TO BIG.
           EXEC SQL INSERT INTO CBL_INDMA VALUES (1, :BIG) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           MOVE ALL "*" TO RW.
           MOVE 9 TO I1.
           EXEC SQL ALLOCATE DESCRIPTOR 'ref' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'ref' COUNT = 1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'ref' VALUE 1 TYPE = :T24,
             REF DATA = :RW, REF INDICATOR = :I1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'ref' END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "WARN [" SQLWARN0 SQLWARN1 "] RW [" RW "]".
           MOVE I1 TO SHOWN-N.
           DISPLAY "I1" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE ALL "*" TO RW.
           MOVE 9 TO I2.
           EXEC SQL ALLOCATE DESCRIPTOR 'get' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'get' COUNT = 1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'get' VALUE 1 TYPE = :T24,
             LENGTH = :L4 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'get' END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "WARN [" SQLWARN0 SQLWARN1 "]".
           EXEC SQL GET DESCRIPTOR 'get' VALUE 1 :RW = DATA,
             :I2 = INDICATOR END-EXEC.
           MOVE I2 TO SHOWN-N.
           DISPLAY "RW [" RW "] I2" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DROP TABLE CBL_INDMA END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           MOVE SQLERRD(3) TO SHOWN-R.
           DISPLAY "SQLCODE" SHOWN-N " ROWS" SHOWN-R.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
