       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLOBW3.
      * LOB WRITE of X'822041' with AMOUNT 2 into a CLOB of a database
      * in JA16SJIS, with NLS_LANG in JA16SJIS. The AMOUNT counts
      * characters (Pro*COBOL Programmer's Guide 10.2, 13-17): the
      * buffer is read as two, X'8220', a first byte with a byte which
      * cannot follow it, and A, so all three bytes are sent
      * (nls::bytes_of_sent_chars, T0454). Measured (T0471): the
      * database gives ORA-22921, the buffer being shorter than the
      * amount, and stores nothing. Java refuses the WRITE, as it
      * would send X'8220' as U+FFFD (lobwrite-822041.java.out).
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
       01 CL SQL-CLOB.
       01 VBUF PIC X(12) VARYING.
       01 AMT PIC S9(9) COMP.
       01 N PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LW3';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LW3 (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LW3 VALUES (1, EMPTY_CLOB())
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_SJIS_LW3 WHERE K = 1
             FOR UPDATE END-EXEC.
           MOVE X"822041" TO VBUF-ARR.
           MOVE 3 TO VBUF-LEN.
           MOVE 2 TO AMT.
           EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :CL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           DISPLAY "AMOUNT" SHOWN-N.
           EXEC SQL SELECT DBMS_LOB.GETLENGTH(C) INTO :N
             FROM CBL_SJIS_LW3 WHERE K = 1 END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "LENGTH" SHOWN-N.
           EXEC SQL DROP TABLE CBL_SJIS_LW3 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
