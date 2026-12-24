       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLKC.
      * A host table of PIC X with the default PICX=CHARF, which a
      * block of PL/SQL sets to X'4182' of JA16SJIS, a first byte at
      * the end. Pro*COBOL binds it as a PL/SQL table of CHAR of the 4
      * bytes of its element (Pro*COBOL Programmer's Guide 19c, 4.1.2.2,
      * 6.6; T0387). Oracle Database Free 23.26.4 then gives back X'41'
      * blank-padded: the first byte alone at the end is dropped. Java
      * refuses a host table of CHARF in a block before it runs, at any
      * database, as the JDBC driver binds it as one of VARCHAR2
      * (.java.out, T0358).
      * NULL; keeps the text of the block apart from the one which
      * Cobaltite bound as CHAR(2000) before T0387: Oracle shares that
      * cursor, whose larger bind gives ORA-06502 here (USQ051).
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
       01 SHOWN-B PIC ZZ9.
       01 ELEM PIC X(4) OCCURS 2 TIMES.
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "AB" TO ELEM(1).
           MOVE "CD" TO ELEM(2).
           EXEC SQL EXECUTE
             BEGIN
               :ELEM(1) := UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'));
               NULL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ELEM(1) TO BYTES.
           DISPLAY "ELEMENT 1" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BYTES.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             COMPUTE SHOWN-B = FUNCTION ORD(BYTES(I:1)) - 1
             DISPLAY " " SHOWN-B WITH NO ADVANCING
           END-PERFORM.
           DISPLAY " ".
